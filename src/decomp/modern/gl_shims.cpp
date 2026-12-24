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
//
// The recorder for check mode (round 11, 2026-12-19; gl_shims.h has the interface, gl_trace.md the rules): per thread, the
// C++ side's calls are made and recorded, then the Rust side's are matched against the record and answered from it, and
// none of them reaches OpenGL or the log.
//
// Round 15 stage 1 (harness, 2026-12-23; src/rust/notes/harness_r15.md): under RUST_HOST_GL the Rust shims feed the Rust GlTrace
// writer themselves (host_gl.rs, after gl_shim_pre_*, which keeps the C++ writer's record and the recorder's) and gl_trace_frame
// is theirs, this file's being cpp_gl_trace_frame. Under RUST_GL_TRACE_RETIRED (link-build --retire gl_trace, with host_gl) this
// whole file is compiled out, the check-mode recorder with it (it serves --rust-check only).
#include "modern/gl_shims.h"

#if defined(RUST_GL_TRACE_RETIRED) && !defined(RUST_HOST_GL_RETIRED)
#error "--retire gl_trace needs host_gl in the list too: the C++ host's shims are recorded by this file"
#endif
#if defined(GL_SHIMS) && !defined(RUST_GL_TRACE_RETIRED)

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

static int glt_on = -1;         // the log. -1: the key not read yet; 0 off; 1 on
#ifdef RUST_GL_TRACE
// The Rust writer (src/rust/pathfinding/src/gl_trace.rs; [Debug] RustTraces 1 or 2): fed the calls that reach OpenGL, after
// the C++ writer's record (never a replay's, which the C++ log skips too).
static bool glt_rs;
extern "C" {
int rs_gl_trace_init(int dual);
void rs_gl_trace_frame(void);
void rs_gl_trace_glGetString(GLenum name);
#define GL_RS_DECLARE(name, params, args) void rs_gl_trace_##name params;
GL_SHIM_VOID_ENTRIES(GL_RS_DECLARE)
#undef GL_RS_DECLARE
}
#endif
// The one test of a shim: -1 the keys not read yet; 0 nothing to do; else bits: 1 the log, 2 the state is followed (the
// recorder needs the arrays set before a comparison begins).
static int gls_active = -1;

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

struct gls_state {
    glt_array vertex, color, tc[GLT_UNITS];
    bool tex2d[GLT_UNITS];
    GLuint bound[GLT_UNITS];
    int unit, client_unit, unpack;
};
static gls_state gls_real = { {}, {}, {}, {}, {}, 0, 0, 4 };   // what OpenGL has
static gls_state *S = &gls_real;        // what this call reads and changes: the real one, or a replay's copy
static int glt_next_id, glt_id_epoch = -1;

// ---- the recorder: one context per thread and suspend depth ------------------------------------------------------------
#define GLS_MAX_REC 65536
#define GLS_DEPTH 8
struct gls_rec {
    const char *name;           // NULL: the followed state after a resume (its bytes at blob)
    unsigned long long h;
    size_t blob, nblob;         // the answer (glGetIntegerv, glReadPixels, glGetString), or the state
    double v[6];                // the first arguments, for the message
    int nv;
};
struct gls_ctx {
    int mode, depth;            // 0 off, 1 recording, 2 replaying; nested begins
    gls_rec *recs;
    size_t n, cap, pos, states; // states: how many of the n are states
    unsigned long long over;    // calls past GLS_MAX_REC: counted only
    unsigned char *blob;
    size_t nblob, capblob;
    gls_state start, shadow;
    int diffs;
    char first[400];
};
static thread_local gls_ctx *gls_stack[GLS_DEPTH + 1];
static thread_local int gls_level, gls_lost;

static gls_ctx *gls_cx;         // this call's context when a mode is on (OpenGL is called from the game thread only)
static int gls_m;               // this call's mode
static long gls_ri;             // replay: the matched record, -1 none
static gls_rec gls_call;        // the call being hashed for the recorder

static gls_ctx *gls_get()
{
    gls_ctx *&c = gls_stack[gls_level];
    if (!c && !(c = (gls_ctx *)calloc(1, sizeof *c)))
        abort();
    return c;
}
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
static void c_log(const void *p, size_t n) { if (glt_rec) h_bytes(glt_call_h, p, n); }      // the log only
static void c_rec(const void *p, size_t n) { if (gls_m) h_bytes(gls_call.h, p, n); }        // the recorder only
static void c_bytes(const void *p, size_t n) { c_log(p, n); c_rec(p, n); }
static void c_shown(double v) { if (gls_m && gls_call.nv < 6) gls_call.v[gls_call.nv++] = v; }
static void c_i(int v) { c_bytes(&v, sizeof v); c_shown(v); }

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
#ifdef RUST_GL_TRACE
    int rust_traces = modern_rust_traces();
    if (rust_traces >= 1)
        glt_rs = rs_gl_trace_init(rust_traces == 2) > 0;
    if (rust_traces == 1)
        return;                 // the Rust writer only
#endif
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

static void gls_init()
{
    glt_init();
#ifdef RUST_GL_TRACE
    gls_active = (glt_on > 0 || glt_rs ? 1 : 0) | (gls_active > 0 ? gls_active : 0);
#else
    gls_active = (glt_on > 0 ? 1 : 0) | (gls_active > 0 ? gls_active : 0);
#endif
#if defined(RUST_GL_BACKEND_CHECK) || defined(RUST_BITMAPS_CHECK) || defined(RUST_LEVELRENDER_CHECK) || defined(RUST_CA_MESH_CHECK)
    gls_active |= 2;
#endif
}

static void *gls_grow(void *p, size_t *cap, size_t need, size_t unit)
{
    if (need <= *cap)
        return p;
    size_t c = *cap ? *cap : 256;
    while (c < need)
        c *= 2;
    p = realloc(p, c * unit);
    if (!p)
        abort();
    *cap = c;
    return p;
}
static size_t gls_blob(gls_ctx *c, const void *p, size_t n)
{
    c->blob = (unsigned char *)gls_grow(c->blob, &c->capblob, c->nblob + n, 1);
    memcpy(c->blob + c->nblob, p, n);
    c->nblob += n;
    return c->nblob - n;
}
// The states noted at this place of the record: the replay takes them over.
static void gls_take_states(gls_ctx *c)
{
    for (; c->pos < c->n && !c->recs[c->pos].name; c->pos++)
        memcpy(&c->shadow, c->blob + c->recs[c->pos].blob, sizeof c->shadow);
}

// First in every shim whose call anyone follows: whose state it is.
static void gls_enter()
{
    gls_ctx *c = gls_stack[gls_level];
    gls_m = c ? c->mode : 0;
    gls_cx = c;
    gls_ri = -1;
    S = &gls_real;
    if (gls_m == 2) {
        gls_take_states(c);
        S = &c->shadow;
    }
}

static int gls_text(char *out, size_t cap, const gls_rec *r)
{
    int n = snprintf(out, cap, "%s(", r->name);
    for (int k = 0; k < r->nv && n < (int)cap; k++)
        n += snprintf(out + n, cap - n, "%s%.9g", k ? ", " : "", r->v[k]);
    if (n < (int)cap)
        n += snprintf(out + n, cap - n, ")");
    return n;
}
static void gls_diff(gls_ctx *c, size_t i, const char *what, const gls_rec *cpp, const gls_rec *rs)
{
    if (c->diffs++)
        return;
    char a[170] = "none", b[170] = "none";
    if (cpp)
        gls_text(a, sizeof a, cpp);
    if (rs)
        gls_text(b, sizeof b, rs);
    snprintf(c->first, sizeof c->first, "gl call #%u %s: C++ %s, Rust %s", (unsigned)i, what, a, b);
}

static void gls_record()
{
    gls_ctx *c = gls_cx;
    if (c->n >= GLS_MAX_REC) {
        c->over++;
        return;
    }
    c->recs = (gls_rec *)gls_grow(c->recs, &c->cap, c->n + 1, sizeof *c->recs);
    c->recs[c->n++] = gls_call;
}
static void gls_match()
{
    gls_ctx *c = gls_cx;
    if (c->pos >= c->n) {
        if (!c->over)
            gls_diff(c, c->pos, "extra", NULL, &gls_call);
        return;
    }
    const gls_rec *at = &c->recs[c->pos];
    if (at->h == gls_call.h && !strcmp(at->name, gls_call.name)) {
        gls_ri = (long)c->pos++;
        return;
    }
    if (!strcmp(at->name, gls_call.name)) {
        gls_diff(c, c->pos, "other arguments or data", at, &gls_call);
        gls_ri = (long)c->pos++;
        return;
    }
    for (size_t k = c->pos + 1; k < c->n && k < c->pos + 32; k++)
        if (c->recs[k].name && c->recs[k].h == gls_call.h && !strcmp(c->recs[k].name, gls_call.name)) {
            for (; c->pos < k; c->pos++)
                if (c->recs[c->pos].name)
                    gls_diff(c, c->pos, "left out", &c->recs[c->pos], &gls_call);
            gls_ri = (long)c->pos++;
            return;
        }
    gls_diff(c, c->pos, "extra", at, &gls_call);
}
// The answer of a call: noted after the real call, given back in the replay (zeros when nothing matches).
static void gls_note(const void *p, size_t n)
{
    if (gls_m != 1 || !gls_cx->n || gls_cx->over || !p)
        return;
    size_t at = gls_blob(gls_cx, p, n);
    gls_rec *r = &gls_cx->recs[gls_cx->n - 1];
    r->blob = at;
    r->nblob = n;
}
static void gls_answer(void *p, size_t n)
{
    if (gls_m != 2 || !p)
        return;
    const gls_rec *r = gls_ri >= 0 ? &gls_cx->recs[gls_ri] : NULL;
    size_t k = r ? (r->nblob < n ? r->nblob : n) : 0;
    if (k)
        memcpy(p, gls_cx->blob + r->blob, k);
    memset((unsigned char *)p + k, 0, n - k);
}

extern "C" int gl_shim_mode(void) { gls_ctx *c = gls_stack[gls_level]; return c ? c->mode : 0; }
extern "C" int gl_shim_rec_count(void) { gls_ctx *c = gls_stack[gls_level]; return c ? (int)(c->n - c->states + c->over) : 0; }
extern "C" void gl_shim_track(void)
{
    if (gls_active < 0)
        gls_init();
    gls_active |= 2;
}
static void gls_clear(gls_ctx *c)
{
    c->mode = c->depth = 0;
    c->n = c->pos = c->states = c->nblob = 0;
    c->over = 0;
    c->diffs = 0;
    c->first[0] = 0;
}
extern "C" void gl_shim_rec_begin(void)
{
    gls_ctx *c = gls_get();
    if (c->mode) {
        c->depth++;
        return;
    }
    gl_shim_track();
    gls_clear(c);
    c->start = gls_real;
    c->mode = 1;
}
extern "C" void gl_shim_rec_end(void)
{
    gls_ctx *c = gls_get();
    if (c->depth > 0)
        c->depth--;
    else if (c->mode == 1)
        c->mode = 0;
}
extern "C" void gl_shim_replay_begin(void)
{
    gls_ctx *c = gls_get();
    if (c->mode) {
        c->depth++;
        return;
    }
    c->shadow = c->start;
    c->pos = 0;
    c->diffs = 0;
    c->first[0] = 0;
    c->mode = 2;
}
extern "C" int gl_shim_replay_end(char *why, int cap)
{
    gls_ctx *c = gls_get();
    if (why && cap > 0)
        why[0] = 0;
    if (c->depth > 0) {
        c->depth--;
        return 0;
    }
    if (c->mode != 2)
        return 0;
    for (; c->pos < c->n; c->pos++)
        if (c->recs[c->pos].name)
            gls_diff(c, c->pos, "left out", &c->recs[c->pos], NULL);
    int d = c->diffs;
    if (why && cap > 0)
        snprintf(why, cap, "%s%s", c->first, c->over ? " (more calls than the record holds: the rest not compared)" : "");
    gls_clear(c);
    return d;
}
extern "C" void gl_shim_rec_abandon(void) { gls_clear(gls_get()); }
extern "C" void gl_shim_suspend(void)
{
    if (gls_level >= GLS_DEPTH)
        gls_lost++;             // too deep: the calls stay in the outer record
    else
        gls_level++;
}
extern "C" void gl_shim_resume(void)
{
    if (gls_lost > 0) {
        gls_lost--;
        return;
    }
    if (gls_level <= 0)
        return;
    if (gls_stack[gls_level])
        gls_clear(gls_stack[gls_level]);
    gls_level--;
    gls_ctx *c = gls_stack[gls_level];
    if (c && c->mode == 1 && c->n < GLS_MAX_REC) {      // what the suspended calls left
        gls_rec r = {};
        r.blob = gls_blob(c, &gls_real, sizeof gls_real);
        c->recs = (gls_rec *)gls_grow(c->recs, &c->cap, c->n + 1, sizeof *c->recs);
        c->recs[c->n++] = r;
        c->states++;
    }
}

// ---- one call -----------------------------------------------------------------------------------------------------------
static void begin(const char *name)
{
    glt_rec = glt_on > 0 && gls_m != 2 && glt_window();
    if (gls_m) {
        gls_call.name = name;
        gls_call.h = GLT_H0;
        gls_call.nv = 0;
        gls_call.blob = gls_call.nblob = 0;
    }
    glt_dumping = glt_rec && exp_repro_frame >= glt_dump_from && exp_repro_frame <= glt_dump_to;
    glt_call_h = GLT_H0;
    glt_detn = 0;
    glt_det[0] = 0;
    c_bytes(name, strlen(name));
    det(" %s", name);
}

static bool wanted() { return glt_rec || gls_m; }

static void end(int kind)
{
    if (gls_m == 1)
        gls_record();
    else if (gls_m == 2)
        gls_match();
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
    for (int k = 0; k < n; k++) {
        static const unsigned long long nan_bits = 0x7ff8000000000000ull;       // every NaN alike
        c_bytes(v[k] != v[k] ? (const void *)&nan_bits : &v[k], sizeof *v);
        c_shown(v[k]);
    }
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
    size_t row = (size_t)w * px, stride = (row + S->unpack - 1) / S->unpack * S->unpack;
    unsigned long long ph = GLT_H0;
    h_bytes(ph, v, sizeof v);
    if (glt_on > 0 || gls_m)
        for (int r = 0; pixels && r < h; r++)
            h_bytes(ph, (const unsigned char *)pixels + r * stride, row);
    if (gls_m) {
        int named = pixels != NULL;
        c_rec(&S->bound[S->unit], sizeof(GLuint));
        c_rec(&named, sizeof named);
        c_rec(&ph, 8);
        c_shown(S->bound[S->unit]);
        for (int k = 0; k < 5; k++)
            c_shown(v[k]);              // level, internal format, x, y, width
    }
    if (glt_on > 0 && gls_m != 2) {
        glt_texture &t = tex(S->bound[S->unit]);
        if (level == 0 && x == 0 && y == 0)
            t.content = GLT_H0;         // the content: every upload since level 0's last one
        h_bytes(t.content, &ph, 8);
        c_log(&t.id, sizeof t.id);
        c_log(&ph, 8);
        det(" tex %d level %d internal %x %dx%d format %x type %x pixels %016llx", t.id, level, internal, w, h, format,
            type, ph);
    }
    end(T_UPLOAD);
}

// The arrays a draw reads, each hashed over the vertices in the order they are read.
static void draw_arrays(GLsizei count, GLint first, const unsigned short *idx)
{
    struct { const char *label; const glt_array *a; } arr[2 + GLT_UNITS] = {
        { "v", &S->vertex }, { "c", &S->color }, { "t0", &S->tc[0] }, { "t1", &S->tc[1] } };
    for (int k = 0; k < 2 + GLT_UNITS; k++) {
        const glt_array *a = arr[k].a;
        if (!a->on || !a->p || (k >= 2 && !S->tex2d[k - 2]))
            continue;
        size_t el = (size_t)a->size * type_size(a->type), stride = a->stride ? (size_t)a->stride : el;
        unsigned long long h = GLT_H0;
        for (int i = 0; i < count; i++) {
            const unsigned char *p = a->p + (idx ? idx[i] : first + i) * stride;
            unsigned f[4];
            if (a->type == GL_FLOAT && el <= sizeof f) {        // every NaN alike
                memcpy(f, p, el);
                for (int c = 0; c < a->size; c++)
                    if ((f[c] & 0x7fffffff) > 0x7f800000)
                        f[c] = 0x7fc00000;
                p = (const unsigned char *)f;
            }
            h_bytes(h, p, el);
        }
        c_bytes(&k, sizeof k);
        c_bytes(&h, 8);
        det(" %s:%08x", arr[k].label, (unsigned)(h ^ (h >> 32)));
        if (k == 0 && count > 0 && a->type == GL_FLOAT) {
            const float *f = (const float *)(a->p + (idx ? idx[0] : first) * stride);
            det(" (%g,%g,%g)", f[0], f[1], f[2]);
        }
    }
    for (int u = 0; u < GLT_UNITS; u++)
        if (S->tex2d[u]) {
            c_rec(&S->bound[u], sizeof(GLuint));
            if (!glt_rec)
                continue;
            glt_texture &t = tex(S->bound[u]);
            c_log(&t.content, 8);
            det(" tex%d %d:%08x", u, t.id, (unsigned)(t.content ^ (t.content >> 32)));
        }
}

// ---- one function per entry point, before the call --------------------------------------------------------------------

static void glt_glAlphaFunc(GLenum func, GLclampf ref) { double v = ref; reals("AlphaFunc", T_STATE, func, 1, &v); }
static void glt_glArrayElement(GLint i)
{
    begin("ArrayElement");
    if (wanted())
        draw_arrays(1, i, NULL);
    end(T_IMMEDIATE);
}
static void glt_glBegin(GLenum mode) { ints("Begin", T_IMMEDIATE, 1, mode); }
static void glt_glBindTexture(GLenum, GLuint texture)
{
    S->bound[S->unit] = texture;
    begin("BindTexture");
    if (!wanted())
        return;
    c_i(S->unit);
    c_rec(&texture, sizeof texture);
    c_shown(texture);
    if (glt_rec) {                      // numbered by the binds of the recorded frames only
        int id = tex(texture).id;
        c_log(&id, sizeof id);
        det(" %x %x", S->unit, id);
    }
    end(T_BIND);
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
    pointer("ColorPointer", S->color, 0, size, type, stride, p);
}
static void glt_glVertexPointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    pointer("VertexPointer", S->vertex, 0, size, type, stride, p);
}
static void glt_glTexCoordPointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    pointer("TexCoordPointer", S->tc[S->client_unit], S->client_unit, size, type, stride, p);
}
static void glt_glCullFace(GLenum mode) { ints("CullFace", T_STATE, 1, mode); }
static void glt_glDeleteTextures(GLsizei n, const GLuint *textures)
{
    for (int k = 0; k < n; k++) {
        glt_texture *t = gls_m != 2 && textures[k] < glt_textures_n ? &glt_textures[textures[k]] : NULL;
        int id = t && t->epoch == exp_repro_epochs ? t->id : 0;     // 0: not bound since the epoch
        begin("DeleteTextures");
        c_log(&id, sizeof id);
        c_rec(&textures[k], sizeof textures[k]);
        c_shown(textures[k]);
        det(" %x", id);
        end(T_DELETE);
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
        S->tex2d[S->unit] = on;
    ints(name, T_STATE, 2, cap, cap == GL_TEXTURE_2D ? S->unit : 0);
}
static void glt_glDisable(GLenum cap) { enable("Disable", cap, false); }
static void glt_glEnable(GLenum cap) { enable("Enable", cap, true); }
static void client_state(const char *name, GLenum array, bool on)
{
    if (array == GL_VERTEX_ARRAY)
        S->vertex.on = on;
    else if (array == GL_COLOR_ARRAY)
        S->color.on = on;
    else if (array == GL_TEXTURE_COORD_ARRAY)
        S->tc[S->client_unit].on = on;
    ints(name, T_STATE, 2, array, S->client_unit);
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
    if (wanted())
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
    if (wanted() && type == GL_UNSIGNED_SHORT && indices && count > 0) {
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
// GL_VIEWPORT and GL_SCISSOR_BOX: four values.
static size_t query_size(GLenum pname) { return pname == 0x0BA2 || pname == 0x0C10 ? 4 * sizeof(GLint) : sizeof(GLint); }
static void glt_glGetIntegerv(GLenum pname, GLint *out)
{
    ints("GetIntegerv", T_QUERY, 1, pname);
    gls_answer(out, query_size(pname));
}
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
        S->unpack = param;
    ints("PixelStorei", T_STATE, 2, pname, param);
}
static void glt_glPushMatrix() { ints("PushMatrix", T_MATRIX, 0); }
static void glt_glReadBuffer(GLenum mode) { ints("ReadBuffer", T_QUERY, 1, mode); }
static size_t image_size(GLsizei w, GLsizei h, GLenum format, GLenum type)
{
    int px = type == GL_UNSIGNED_BYTE ? (format == GL_RGBA || format == 0x80E1 ? 4 : format == GL_RGB || format == 0x80E0 ? 3 : 1)
           : type == GL_FLOAT || type == 0x1405 ? 4 : 2;
    size_t row = (size_t)w * px;
    return w > 0 && h > 0 ? ((row + 3) & ~(size_t)3) * (h - 1) + row : 0;       // GL_PACK_ALIGNMENT 4, its start value
}
static void glt_glReadPixels(GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type, GLvoid *out)
{
    ints("ReadPixels", T_QUERY, 6, x, y, w, h, format, type);
    gls_answer(out, image_size(w, h, format, type));
}
static void glt_glRecti(GLint x1, GLint y1, GLint x2, GLint y2) { ints("Recti", T_IMMEDIATE, 4, x1, y1, x2, y2); }
static void glt_glTexEnvi(GLenum target, GLenum pname, GLint param)
{
    ints("TexEnvi", T_TEXPARAM, 4, S->unit, target, pname, param);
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
    ints("TexParameteri", T_TEXPARAM, 4, S->unit, target, pname, param);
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
    S->unit = (int)(unit - GL_TEXTURE0_ARB) & (GLT_UNITS - 1);
    ints("ActiveTexture", T_STATE, 1, unit);
}
static void glt_gl_client_active_texture_arb(GLenum unit)
{
    S->client_unit = (int)(unit - GL_TEXTURE0_ARB) & (GLT_UNITS - 1);
    ints("ClientActiveTexture", T_STATE, 1, unit);
}

#ifdef RUST_HOST_GL
#define gl_trace_frame cpp_gl_trace_frame       // the public name is the Rust's, which writes its own line after this one
#endif
extern "C" void gl_trace_frame(void)
{
    if (gls_active < 0)
        gls_init();
#if defined(RUST_GL_TRACE) && !defined(RUST_HOST_GL)
    if (glt_rs)
        rs_gl_trace_frame();
#endif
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

// Before the call: what it contributes; in a replay the call is not made. Under RUST_GL_TRACE the Rust writer's export
// for the same call follows the C++ record.
#ifdef RUST_GL_TRACE
#define GLT_RS(rs) if (glt_rs && gls_m != 2) rs;
#else
#define GLT_RS(rs)
#endif
#define GLT_BODY(record, rs, ret) \
    if (gls_active) { \
        if (gls_active < 0) \
            gls_init(); \
        if (gls_active > 0) { \
            gls_enter(); \
            record; \
            GLT_RS(rs) \
            if (gls_m == 2) \
                return ret; \
        } \
    }
#define GLT(record, rs) GLT_BODY(record, rs, )
#else   // not FIXED_BUILD: the shims only pass the calls on
#define GLT_BODY(record, rs, ret)
#define GLT(record, rs)
extern "C" {
#ifdef RUST_HOST_GL
void cpp_gl_trace_frame(void) {}
#else
void gl_trace_frame(void) {}
#endif
int gl_shim_mode(void) { return 0; }
void gl_shim_track(void) {}
void gl_shim_rec_begin(void) {}
void gl_shim_rec_end(void) {}
void gl_shim_replay_begin(void) {}
int gl_shim_replay_end(char *why, int cap) { if (why && cap > 0) why[0] = 0; return 0; }
void gl_shim_rec_abandon(void) {}
int gl_shim_rec_count(void) { return 0; }
void gl_shim_suspend(void) {}
void gl_shim_resume(void) {}
}
#endif

// ---- the shims ----------------------------------------------------------------------------------------------------------
// Round 14 stage 2 (gl2, 2026-12-22; src/rust/notes/gl_host.md): under RUST_HOST_GL the public names gl_shim_* are the Rust's
// (src/rust/pathfinding/src/host_gl.rs), which picks [Debug] RustHost: 0 calls the C++ shims below, renamed cpp_gl_shim_*;
// 1 calls gl_shim_pre_<name> (the record of the trace writers and the recorder, exactly the C++ shim's part before the call;
// 0 back: a replay, the call is not made), then makes the call itself and gives the answers to the gl_shim_post_* hooks.
// Under RUST_HOST_GL_RETIRED (the rehearsal) the cpp_* forwarding is compiled out; the hooks stay.
#ifdef RUST_HOST_GL
#define GL_SHIM_PUBLIC(name) cpp_gl_shim_##name
#else
#define GL_SHIM_PUBLIC(name) gl_shim_##name
#endif
// How often the game has cleared: a frame without a clear shows what the window's buffer held before (modern/pix_trace.cpp).
// The Rust shim counts it too.
extern "C" unsigned gl_shim_clears;
unsigned gl_shim_clears;
#ifdef RUST_HOST_GL
#define GL_SHIM_PRE(name, params, args) \
    extern "C" int gl_shim_pre_##name params \
    { \
        GLT_BODY(glt_##name args, (void)0, 0) \
        return 1; \
    }
GL_SHIM_VOID_ENTRIES(GL_SHIM_PRE)
#undef GL_SHIM_PRE
// The answers the recorder notes after the real call (as call_glReadPixels / call_glGetIntegerv below).
extern "C" void gl_shim_post_glReadPixels(GLsizei w, GLsizei h, GLenum format, GLenum type, GLvoid *pixels)
{
#ifdef FIXED_BUILD
    if (gls_active > 0)
        gls_note(pixels, image_size(w, h, format, type));
#endif
}
extern "C" void gl_shim_post_glGetIntegerv(GLenum pname, GLint *params)
{
#ifdef FIXED_BUILD
    if (gls_active > 0)
        gls_note(params, query_size(pname));
#endif
}
// gl_shim_glGetString's part before the call: 0 a replay (*answer set from the record), 1 make the call and pass the answer
// to gl_shim_post_glGetString.
extern "C" int gl_shim_pre_glGetString(GLenum name, const GLubyte **answer)
{
#ifdef FIXED_BUILD
    if (gls_active < 0)
        gls_init();
    if (gls_active > 0) {
        gls_enter();
        ints("GetString", T_QUERY, 1, name);
        if (gls_m == 2) {
            const GLubyte *s = NULL;
            gls_answer(&s, sizeof s);
            *answer = s;
            return 0;
        }
    }
#endif
    (void)name;
    (void)answer;
    return 1;
}
extern "C" void gl_shim_post_glGetString(const GLubyte *s)
{
#ifdef FIXED_BUILD
    if (gls_active > 0)
        gls_note(&s, sizeof s);
#endif
    (void)s;
}
// [Debug] RustGlFault=1..3 (test only; the Rust host's forwarding only; gl_host.md): read once by the Rust.
extern "C" int gl_shim_rs_fault(void) { return modern_host() ? modern_ini_int("Debug", "RustGlFault", 0) : 0; }
#endif // RUST_HOST_GL

#ifndef RUST_HOST_GL_RETIRED
// The game's viewport and read-back go through the host's scaling (modern/display.cpp). An answer is noted for the replay.
static inline void call_glViewport(GLint x, GLint y, GLsizei w, GLsizei h) { modern_gl_viewport(x, y, w, h); }
static inline void call_glReadPixels(GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type, GLvoid *pixels)
{
    modern_gl_read_pixels(x, y, w, h, format, type, pixels);
#ifdef FIXED_BUILD
    if (gls_active > 0)
        gls_note(pixels, image_size(w, h, format, type));
#endif
}
static inline void call_glGetIntegerv(GLenum pname, GLint *params)
{
    glGetIntegerv(pname, params);
#ifdef FIXED_BUILD
    if (gls_active > 0)
        gls_note(params, query_size(pname));
#endif
}
static inline void call_glClear(GLbitfield mask) { gl_shim_clears++; glClear(mask); }
#define glClear call_glClear
#define glViewport call_glViewport
#define glReadPixels call_glReadPixels
#define glGetIntegerv call_glGetIntegerv
// (the name pasted in the macro itself, never passed on: glClear and its like are macros by now)
#ifdef RUST_HOST_GL
#define GL_SHIM_DEFINE(name, params, args) \
    extern "C" void cpp_gl_shim_##name params \
    { \
        GLT(glt_##name args, rs_gl_trace_##name args) \
        name args; \
    }
#else
#define GL_SHIM_DEFINE(name, params, args) \
    extern "C" void gl_shim_##name params \
    { \
        GLT(glt_##name args, rs_gl_trace_##name args) \
        name args; \
    }
#endif
GL_SHIM_VOID_ENTRIES(GL_SHIM_DEFINE)

extern "C" const GLubyte *GL_SHIM_PUBLIC(glGetString)(GLenum name)
{
#ifdef FIXED_BUILD
    if (gls_active < 0)
        gls_init();
    if (gls_active > 0) {
        gls_enter();
        ints("GetString", T_QUERY, 1, name);
#ifdef RUST_GL_TRACE
        GLT_RS(rs_gl_trace_glGetString(name))
#endif
        const GLubyte *s = NULL;
        if (gls_m == 2) {
            gls_answer(&s, sizeof s);
            return s;
        }
        s = glGetString(name);
        gls_note(&s, sizeof s);
        return s;
    }
#endif
    return glGetString(name);
}
#endif // RUST_HOST_GL_RETIRED

#endif // GL_SHIMS, not RUST_GL_TRACE_RETIRED
