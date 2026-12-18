// gl_shims.cpp - the OpenGL shims of the drawing units and the log of what reaches OpenGL (round 10, helper, 2026-12-18;
// src/rust/notes/gl_trace.md). Not original source. The 64-bit builds only (GL_SHIMS, modern/gl_shims.h).
//
// [Debug] GlTrace=1 (off by default; off, each shim tests one flag): a hash of every call the drawing units make into
// OpenGL, per game frame, in agent\gltrace.txt (GlTraceFile). GrTrace (modern/gr_trace.cpp) hashes what the game asks
// the back end for; this hashes what the back end makes of it.
//
// What a call contributes (FNV-1a 64; floats by their bits; never a pointer or an OpenGL name):
//   - its kind and value arguments;
//   - glDrawArrays / glDrawElements: the indexes, and for each vertex the draw reads, the bytes of the enabled client
//     arrays. A texture coordinate array counts only while its unit has GL_TEXTURE_2D on: gr_opengl_tmapper leaves the
//     coordinates of untextured vertices unset. Also the content hash of the texture bound to each textured unit;
//   - glTexImage2D / glTexSubImage2D: level, sizes, formats and the pixels, read as OpenGL reads them (each row at the
//     GL_UNPACK_ALIGNMENT stride);
//   - a texture by a number given at its first bind since the epoch (a save load), not by its OpenGL name: the names
//     depend on what the menu had loaded;
//   - glVertexPointer and its like: the layout, not the pointer (the bytes are hashed at the draw).
// Not covered: results read back (glReadPixels, glGetIntegerv, glGetString: the call only), the wgl* calls and the
// swap, what modern/ draws itself, and the driver's work. Under [Display] Renderer=Vulkan no call comes here.
//
// The texture, array and unit state is followed from the program's start; records are written from the first epoch on.
// File format: as modern/gr_trace.cpp's, "# gltrace 1" first, then E / F / C lines. Keys: GlTraceLast=N (default
// StateTraceLast), GlTraceDumpFrom / GlTraceDumpTo (C lines: each call, its hash and readable arguments).
#include "modern/gl_shims.h"

#ifdef GL_SHIMS

#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include <stdlib.h>
#include "modern/modern.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif

extern gl_active_texture_proc gl_active_texture_arb, gl_client_active_texture_arb;   // vsdk/gr_opengl.cpp

#ifdef FIXED_BUILD

static int glt_on = -1;         // -1: the key not read yet; 0 off; 1 on

enum glt_kind { T_STATE, T_MATRIX, T_TEXPARAM, T_BIND, T_UPLOAD, T_DELETE, T_POINTER, T_DRAW, T_IMMEDIATE, T_CLEAR,
                T_QUERY, T_COUNT };
static const char *const glt_names[T_COUNT] = {
    "state", "matrix", "texparam", "bind", "upload", "delete", "pointer", "draw", "immediate", "clear", "query"
};

#define GLT_H0 1469598103934665603ull
#define GLT_PRIME 1099511628211ull
#define GLT_UNITS 2

struct glt_array { bool on; GLint size; GLenum type; GLsizei stride; const unsigned char *p; };
struct glt_texture { unsigned long long content; int id, epoch; };

static FILE *glt_file;
static int glt_last, glt_dump_from, glt_dump_to, glt_epoch_seen;
static unsigned long long glt_frame_h, glt_call_h, glt_kind_h[T_COUNT];
static int glt_calls, glt_kind_n[T_COUNT];
static bool glt_rec, glt_dumping;       // this call is recorded / also written as a C line
static char glt_det[512];
static int glt_detn;

static glt_array glt_vertex, glt_color, glt_tc[GLT_UNITS];
static bool glt_tex2d[GLT_UNITS];
static GLuint glt_bound[GLT_UNITS];
static int glt_unit, glt_client_unit, glt_unpack = 4, glt_next_id, glt_id_epoch = -1;
// Indexed by OpenGL name (the game gives them out from 1, one per bitmap slot). C memory, never a container: the game's
// operator new allocates from the current mempool, so a node made at a bind while a pool was current lay in that pool and
// was gone once the pool was emptied (a crash on two scenes, 2026-12-18; src/rust/notes/gl_trace.md).
static glt_texture *glt_textures;
static GLuint glt_textures_n;

static void h_bytes(unsigned long long &h, const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (; n >= 8; n -= 8, b += 8) {
        unsigned long long w;
        memcpy(&w, b, 8);
        h = (h ^ w) * GLT_PRIME;
        h ^= h >> 29;
    }
    for (; n; n--, b++)
        h = (h ^ *b) * GLT_PRIME;
}
static void c_bytes(const void *p, size_t n) { if (glt_rec) h_bytes(glt_call_h, p, n); }
static void c_i(int v) { c_bytes(&v, sizeof v); }

static void det(const char *fmt, ...)
{
    if (!glt_dumping || glt_detn >= (int)sizeof glt_det - 1)
        return;
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(glt_det + glt_detn, sizeof glt_det - 1 - glt_detn, fmt, ap);
    va_end(ap);
    glt_detn = n < 0 ? (int)sizeof glt_det - 1 : glt_detn + n;
    glt_det[glt_detn] = 0;
}

static void glt_frame_reset()
{
    glt_frame_h = GLT_H0;
    glt_calls = 0;
    memset(glt_kind_n, 0, sizeof glt_kind_n);
    for (int k = 0; k < T_COUNT; k++)
        glt_kind_h[k] = GLT_H0;
}

static void glt_init()
{
    glt_on = 0;
    if (!modern_host() || modern_ini_int("Debug", "GlTrace", 0) == 0)
        return;
    glt_last = modern_ini_int("Debug", "GlTraceLast", modern_ini_int("Debug", "StateTraceLast", 0));
    glt_dump_from = modern_ini_int("Debug", "GlTraceDumpFrom", -1);
    glt_dump_to = modern_ini_int("Debug", "GlTraceDumpTo", -1);
    char name[MAX_PATH], path[MAX_PATH], dir[MAX_PATH];
    modern_ini_str("Debug", "GlTraceFile", "agent\\gltrace.txt", name, sizeof name);
    if (name[0] && name[1] == ':')
        _snprintf(path, MAX_PATH, "%s", name);
    else {
        _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
        dir[MAX_PATH - 1] = 0;
        CreateDirectoryA(dir, NULL);
        _snprintf(path, MAX_PATH, "%s\\%s", modern_dir(), name);
    }
    path[MAX_PATH - 1] = 0;
    glt_file = fopen(path, "w");
    if (!glt_file) {
        modern_log("gl trace: cannot write %s", path);
        return;
    }
    setvbuf(glt_file, NULL, _IOFBF, 1 << 20);
    fprintf(glt_file, "# gltrace 1\n");
    modern_log("gl trace: %s", path);
    glt_frame_reset();
    glt_on = 1;
}

static bool glt_window() { return exp_repro_epochs > 0 && !(glt_last > 0 && exp_repro_frame > glt_last); }

static void begin(const char *name)
{
    glt_rec = glt_window();
    glt_dumping = glt_rec && exp_repro_frame >= glt_dump_from && exp_repro_frame <= glt_dump_to;
    glt_call_h = GLT_H0;
    glt_detn = 0;
    glt_det[0] = 0;
    c_bytes(name, strlen(name));
    det(" %s", name);
}

static void end(int kind)
{
    if (!glt_rec)
        return;
    h_bytes(glt_frame_h, &glt_call_h, 8);
    h_bytes(glt_kind_h[kind], &glt_call_h, 8);
    glt_kind_n[kind]++;
    if (glt_dumping)
        fprintf(glt_file, "C %d %d %s %016llx%s\n", exp_repro_frame, glt_calls, glt_names[kind], glt_call_h, glt_det);
    glt_calls++;
}

static void ints(const char *name, int kind, int n, ...)
{
    begin(name);
    va_list ap;
    va_start(ap, n);
    for (int k = 0; k < n; k++) {
        int v = va_arg(ap, int);
        c_i(v);
        det(" %x", v);
    }
    va_end(ap);
    end(kind);
}

static void reals(const char *name, int kind, int pname, int n, const double *v)
{
    begin(name);
    c_i(pname);
    c_bytes(v, n * sizeof *v);
    det(" %x", pname);
    for (int k = 0; k < n; k++)
        det(" %.9g", v[k]);
    end(kind);
}

// The texture an OpenGL name stands for; its number is given at the first bind of an epoch.
static glt_texture &tex(GLuint name)
{
    if (name >= glt_textures_n) {
        GLuint n = (name + 1024) & ~1023u;
        glt_texture *p = (glt_texture *)realloc(glt_textures, n * sizeof *p);
        if (!p)
            abort();
        memset(p + glt_textures_n, 0, (n - glt_textures_n) * sizeof *p);
        glt_textures = p;
        glt_textures_n = n;
    }
    glt_texture &t = glt_textures[name];
    if (t.id == 0 || t.epoch != exp_repro_epochs) {
        if (glt_id_epoch != exp_repro_epochs) {
            glt_id_epoch = exp_repro_epochs;
            glt_next_id = 0;
        }
        t.epoch = exp_repro_epochs;
        t.id = ++glt_next_id;
    }
    return t;
}

static int type_size(GLenum type) { return type == GL_FLOAT ? 4 : type == GL_UNSIGNED_BYTE ? 1 : 2; }

static void upload(const char *name, GLint level, GLint internal, GLint x, GLint y, GLsizei w, GLsizei h, GLenum format,
                   GLenum type, const GLvoid *pixels)
{
    begin(name);
    int v[8] = { level, internal, x, y, w, h, (int)format, (int)type };
    int px = type == GL_UNSIGNED_BYTE ? (format == GL_RGB ? 3 : 4) : 2;
    size_t row = (size_t)w * px, stride = (row + glt_unpack - 1) / glt_unpack * glt_unpack;
    unsigned long long ph = GLT_H0;
    h_bytes(ph, v, sizeof v);
    for (int r = 0; pixels && r < h; r++)
        h_bytes(ph, (const unsigned char *)pixels + r * stride, row);
    glt_texture &t = tex(glt_bound[glt_unit]);
    if (level == 0 && x == 0 && y == 0)
        t.content = GLT_H0;             // the content: every upload since level 0's last one
    h_bytes(t.content, &ph, 8);
    c_i(t.id);
    c_bytes(&ph, 8);
    det(" tex %d level %d internal %x %dx%d format %x type %x pixels %016llx", t.id, level, internal, w, h, format, type,
        ph);
    end(T_UPLOAD);
}

// The arrays a draw reads, each hashed over the vertices in the order they are read.
static void draw_arrays(GLsizei count, GLint first, const unsigned short *idx)
{
    struct { const char *label; const glt_array *a; } arr[2 + GLT_UNITS] = {
        { "v", &glt_vertex }, { "c", &glt_color }, { "t0", &glt_tc[0] }, { "t1", &glt_tc[1] } };
    for (int k = 0; k < 2 + GLT_UNITS; k++) {
        const glt_array *a = arr[k].a;
        if (!a->on || !a->p || (k >= 2 && !glt_tex2d[k - 2]))
            continue;
        size_t el = (size_t)a->size * type_size(a->type), stride = a->stride ? (size_t)a->stride : el;
        unsigned long long h = GLT_H0;
        for (int i = 0; i < count; i++)
            h_bytes(h, a->p + (idx ? idx[i] : first + i) * stride, el);
        c_i(k);
        c_bytes(&h, 8);
        det(" %s:%08x", arr[k].label, (unsigned)(h ^ (h >> 32)));
        if (k == 0 && count > 0 && a->type == GL_FLOAT) {
            const float *f = (const float *)(a->p + (idx ? idx[0] : first) * stride);
            det(" (%g,%g,%g)", f[0], f[1], f[2]);
        }
    }
    for (int u = 0; u < GLT_UNITS; u++)
        if (glt_tex2d[u]) {
            glt_texture &t = tex(glt_bound[u]);
            c_bytes(&t.content, 8);
            det(" tex%d %d:%08x", u, t.id, (unsigned)(t.content ^ (t.content >> 32)));
        }
}

// ---- one function per entry point, before the call --------------------------------------------------------------------

static void glt_glAlphaFunc(GLenum func, GLclampf ref) { double v = ref; reals("AlphaFunc", T_STATE, func, 1, &v); }
static void glt_glArrayElement(GLint i)
{
    begin("ArrayElement");
    if (glt_rec)
        draw_arrays(1, i, NULL);
    end(T_IMMEDIATE);
}
static void glt_glBegin(GLenum mode) { ints("Begin", T_IMMEDIATE, 1, mode); }
static void glt_glBindTexture(GLenum, GLuint texture)
{
    glt_bound[glt_unit] = texture;
    if (glt_window())                   // numbered by the binds of the recorded frames only
        ints("BindTexture", T_BIND, 2, glt_unit, tex(texture).id);
}
static void glt_glBlendFunc(GLenum s, GLenum d) { ints("BlendFunc", T_STATE, 2, s, d); }
static void glt_glClear(GLbitfield mask) { ints("Clear", T_CLEAR, 1, mask); }
static void glt_glClearDepth(GLclampd depth) { reals("ClearDepth", T_STATE, 0, 1, &depth); }
static void glt_glColor4ub(GLubyte r, GLubyte g, GLubyte b, GLubyte a) { ints("Color4ub", T_IMMEDIATE, 4, r, g, b, a); }
static void glt_glColor4ubv(const GLubyte *v) { ints("Color4ubv", T_IMMEDIATE, 4, v[0], v[1], v[2], v[3]); }
static void pointer(const char *name, glt_array &a, int unit, GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    a.size = size;
    a.type = type;
    a.stride = stride;
    a.p = (const unsigned char *)p;
    ints(name, T_POINTER, 4, unit, size, type, stride);
}
static void glt_glColorPointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    pointer("ColorPointer", glt_color, 0, size, type, stride, p);
}
static void glt_glVertexPointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    pointer("VertexPointer", glt_vertex, 0, size, type, stride, p);
}
static void glt_glTexCoordPointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    pointer("TexCoordPointer", glt_tc[glt_client_unit], glt_client_unit, size, type, stride, p);
}
static void glt_glCullFace(GLenum mode) { ints("CullFace", T_STATE, 1, mode); }
static void glt_glDeleteTextures(GLsizei n, const GLuint *textures)
{
    for (int k = 0; k < n; k++) {
        glt_texture *t = textures[k] < glt_textures_n ? &glt_textures[textures[k]] : NULL;
        ints("DeleteTextures", T_DELETE, 1, t && t->epoch == exp_repro_epochs ? t->id : 0);    // 0: not bound since the epoch
        if (t)
            memset(t, 0, sizeof *t);
    }
}
static void glt_glDepthFunc(GLenum func) { ints("DepthFunc", T_STATE, 1, func); }
static void glt_glDepthMask(GLboolean flag) { ints("DepthMask", T_STATE, 1, flag); }
static void glt_glDepthRange(GLclampd n, GLclampd f) { double v[2] = { n, f }; reals("DepthRange", T_STATE, 0, 2, v); }
static void enable(const char *name, GLenum cap, bool on)
{
    if (cap == GL_TEXTURE_2D)
        glt_tex2d[glt_unit] = on;
    ints(name, T_STATE, 2, cap, cap == GL_TEXTURE_2D ? glt_unit : 0);
}
static void glt_glDisable(GLenum cap) { enable("Disable", cap, false); }
static void glt_glEnable(GLenum cap) { enable("Enable", cap, true); }
static void client_state(const char *name, GLenum array, bool on)
{
    if (array == GL_VERTEX_ARRAY)
        glt_vertex.on = on;
    else if (array == GL_COLOR_ARRAY)
        glt_color.on = on;
    else if (array == GL_TEXTURE_COORD_ARRAY)
        glt_tc[glt_client_unit].on = on;
    ints(name, T_STATE, 2, array, glt_client_unit);
}
static void glt_glDisableClientState(GLenum array) { client_state("DisableClientState", array, false); }
static void glt_glEnableClientState(GLenum array) { client_state("EnableClientState", array, true); }
static void glt_glDrawArrays(GLenum mode, GLint first, GLsizei count)
{
    begin("DrawArrays");
    c_i(mode);
    c_i(first);
    c_i(count);
    det(" mode %x first %d count %d", mode, first, count);
    if (glt_rec)
        draw_arrays(count, first, NULL);
    end(T_DRAW);
}
static void glt_glDrawElements(GLenum mode, GLsizei count, GLenum type, const GLvoid *indices)
{
    begin("DrawElements");
    c_i(mode);
    c_i(count);
    c_i(type);
    det(" mode %x count %d", mode, count);
    if (glt_rec && type == GL_UNSIGNED_SHORT && indices && count > 0) {
        unsigned long long h = GLT_H0;
        h_bytes(h, indices, count * sizeof(unsigned short));
        c_bytes(&h, 8);
        det(" idx:%08x", (unsigned)(h ^ (h >> 32)));
        draw_arrays(count, 0, (const unsigned short *)indices);
    }
    end(T_DRAW);
}
static void glt_glEnd() { ints("End", T_IMMEDIATE, 0); }
static void glt_glFinish() { ints("Finish", T_QUERY, 0); }
static void glt_glFogf(GLenum pname, GLfloat param) { double v = param; reals("Fogf", T_STATE, pname, 1, &v); }
static void glt_glFogfv(GLenum pname, const GLfloat *p)
{
    double v[4] = { p[0], 0, 0, 0 };
    int n = pname == GL_FOG_COLOR ? 4 : 1;
    for (int k = 1; k < n; k++)
        v[k] = p[k];
    reals("Fogfv", T_STATE, pname, n, v);
}
static void glt_glFogi(GLenum pname, GLint param) { ints("Fogi", T_STATE, 2, pname, param); }
static void glt_glGetIntegerv(GLenum pname, GLint *) { ints("GetIntegerv", T_QUERY, 1, pname); }
static void glt_glHint(GLenum target, GLenum mode) { ints("Hint", T_STATE, 2, target, mode); }
static void glt_glLoadIdentity() { ints("LoadIdentity", T_MATRIX, 0); }
static void glt_glMatrixMode(GLenum mode) { ints("MatrixMode", T_MATRIX, 1, mode); }
static void glt_glOrtho(GLdouble l, GLdouble r, GLdouble b, GLdouble t, GLdouble n, GLdouble f)
{
    double v[6] = { l, r, b, t, n, f };
    reals("Ortho", T_MATRIX, 0, 6, v);
}
static void glt_glPixelStorei(GLenum pname, GLint param)
{
    if (pname == GL_UNPACK_ALIGNMENT && param > 0)
        glt_unpack = param;
    ints("PixelStorei", T_STATE, 2, pname, param);
}
static void glt_glPushMatrix() { ints("PushMatrix", T_MATRIX, 0); }
static void glt_glReadBuffer(GLenum mode) { ints("ReadBuffer", T_QUERY, 1, mode); }
static void glt_glReadPixels(GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type, GLvoid *)
{
    ints("ReadPixels", T_QUERY, 6, x, y, w, h, format, type);
}
static void glt_glRecti(GLint x1, GLint y1, GLint x2, GLint y2) { ints("Recti", T_IMMEDIATE, 4, x1, y1, x2, y2); }
static void glt_glTexEnvi(GLenum target, GLenum pname, GLint param)
{
    ints("TexEnvi", T_TEXPARAM, 4, glt_unit, target, pname, param);
}
static void glt_glTexImage2D(GLenum, GLint level, GLint internal, GLsizei w, GLsizei h, GLint, GLenum format, GLenum type,
                             const GLvoid *pixels)
{
    upload("TexImage2D", level, internal, 0, 0, w, h, format, type, pixels);
}
static void glt_glTexSubImage2D(GLenum, GLint level, GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type,
                                const GLvoid *pixels)
{
    upload("TexSubImage2D", level, 0, x, y, w, h, format, type, pixels);
}
static void glt_glTexParameteri(GLenum target, GLenum pname, GLint param)
{
    ints("TexParameteri", T_TEXPARAM, 4, glt_unit, target, pname, param);
}
static void glt_glVertex2i(GLint x, GLint y) { ints("Vertex2i", T_IMMEDIATE, 2, x, y); }
static void glt_glVertex3f(GLfloat x, GLfloat y, GLfloat z)
{
    double v[3] = { x, y, z };
    reals("Vertex3f", T_IMMEDIATE, 0, 3, v);
}
static void glt_glViewport(GLint x, GLint y, GLsizei w, GLsizei h) { ints("Viewport", T_MATRIX, 4, x, y, w, h); }
static void glt_gl_active_texture_arb(GLenum unit)
{
    glt_unit = (int)(unit - GL_TEXTURE0_ARB) & (GLT_UNITS - 1);
    ints("ActiveTexture", T_STATE, 1, unit);
}
static void glt_gl_client_active_texture_arb(GLenum unit)
{
    glt_client_unit = (int)(unit - GL_TEXTURE0_ARB) & (GLT_UNITS - 1);
    ints("ClientActiveTexture", T_STATE, 1, unit);
}

extern "C" void gl_trace_frame(void)
{
    if (glt_on < 0)
        glt_init();
    if (glt_on <= 0)
        return;
    if (glt_window()) {
        if (exp_repro_epochs != glt_epoch_seen) {
            glt_epoch_seen = exp_repro_epochs;
            fprintf(glt_file, "E %d\n", exp_repro_epochs);
        }
        fprintf(glt_file, "F %d h %016llx n %d", exp_repro_frame, glt_frame_h, glt_calls);
        for (int k = 0; k < T_COUNT; k++)
            if (glt_kind_n[k])
                fprintf(glt_file, " | %s %d %08x", glt_names[k], glt_kind_n[k],
                        (unsigned)(glt_kind_h[k] ^ (glt_kind_h[k] >> 32)));
        fputc('\n', glt_file);
        fflush(glt_file);       // every frame: the run may end by the process being stopped
    }
    glt_frame_reset();
}

#define GLT(record) \
    if (glt_on) { \
        if (glt_on < 0) \
            glt_init(); \
        if (glt_on > 0) \
            record; \
    }
#else   // not FIXED_BUILD: the shims only pass the calls on
#define GLT(record)
extern "C" void gl_trace_frame(void) {}
#endif

// ---- the shims ----------------------------------------------------------------------------------------------------------
// The game's viewport and read-back go through the host's scaling (modern/display.cpp).
static inline void call_glViewport(GLint x, GLint y, GLsizei w, GLsizei h) { modern_gl_viewport(x, y, w, h); }
static inline void call_glReadPixels(GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type, GLvoid *pixels)
{
    modern_gl_read_pixels(x, y, w, h, format, type, pixels);
}
#define glViewport call_glViewport
#define glReadPixels call_glReadPixels
#define GL_SHIM_DEFINE(name, params, args) \
    extern "C" void gl_shim_##name params \
    { \
        GLT(glt_##name args) \
        name args; \
    }
GL_SHIM_VOID_ENTRIES(GL_SHIM_DEFINE)

extern "C" const GLubyte *gl_shim_glGetString(GLenum name)
{
#ifdef FIXED_BUILD
    if (glt_on > 0)
        ints("GetString", T_QUERY, 1, name);
#endif
    return glGetString(name);
}

#endif // GL_SHIMS
