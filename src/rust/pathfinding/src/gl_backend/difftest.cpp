// The differential test of the Rust port's gl_backend module (2026-12-19, round 11; src/rust/notes/gl_backend.md): the 44
// ported functions of vsdk/gr_opengl.cpp on random states, the C++ reference body (cpp_<name>, the unit compiled with
// RUST_GL_BACKEND) against the Rust export (rs_gl_backend_<name>), with stand-ins for everything the unit and the glue's
// shims call: the OpenGL shims, the bitmaps, the pools, new and delete, the window and context calls. Each stand-in logs its
// call with its arguments; an upload also the pixels as OpenGL reads them, a draw the vertices of the enabled arrays. After
// each side the log, the result and the world (the unit's variables, the texture cache, the conversion buffer, the
// out-parameters) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-gl_backend-difftest.mjs. Not original code; no game files.
//
//   gl_backend-difftest.exe CASES SEED            one line per function and a total; exit code 1 if a case differed
//   gl_backend-difftest-check.exe CASES SEED F    GLB_TEST_CHECK: the same random calls through the public names of the
//                                                 check build's glue (--rust-check) and the real recorder
//                                                 (modern/gl_shims.cpp), with planted fault F (0 none)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stdint.h>
#include <process.h>
#include <windows.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gl_min.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/registry.h"
#include "modern/modern.h"
#include "modern/gl_shims.h"
#include "engine/rust/gl_backend_rust.h"
#include "experimental/experimental.h"

// The entry points' names in the 64-bit build (as modern/vk_dispatch.cpp declares them).
#define DECLARE_GL(ret, name, params, args) ret name##_gl params;
GL_REDIRECT_ENTRIES(DECLARE_GL)
void gr_opengl_init_context_gl(HWND hwnd);
void gr_opengl_init_gl(HWND hwnd);

// ---- Other units' data ------------------------------------------------------------------------------------------------

gr__Screen gr_screen;
int gr_gamma_ramp[256];
float gr_color_gamma_lut[256];
float gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax;
char string_buffer[0x800];

enum { NB = MAX_BITMAPS, SRC = 1 << 16, BUF = 160 * 160 * 4, MAX_NV = 30 };
static gl_tcache_entry table[NB];
static ubyte convert[BUF], pixels[SRC + 64], back[4096];
static gr_vertex vtx[MAX_NV];
static gr_vertex *vtx_list[MAX_NV];
static float out_u, out_v;
static ubyte out_b[4];
static Mempool *pool;

// ---- The call log ------------------------------------------------------------------------------------------------------

static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
#define LOG_MAX 8192
struct log_t { int n; uint64_t h, v[LOG_MAX]; };
static log_t log_c, log_r, *cur_log = &log_c;
static uint64_t case_seed;
static void lg(uint64_t x)
{
    cur_log->h = mix(cur_log->h ^ (x + 0x1234567ull * (uint64_t)(cur_log->n + 1)));
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n] = x;
    cur_log->n++;
}
static uint64_t hb(const void *p, size_t n)
{
    uint64_t h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
static uint64_t sh(const char *s) { return s ? hb(s, strlen(s)) : 0x5a5a; }
// A value's bits; every NaN the same.
static uint64_t lv(float f) { uint32_t u; memcpy(&u, &f, 4); return f != f ? 0x7fc00000u : u; }
static uint64_t lv(double f) { uint64_t u; memcpy(&u, &f, 8); return f != f ? 0x7ff8ull << 48 : u; }
static uint64_t lv(int v) { return (uint32_t)v; }
static uint64_t lv(unsigned v) { return v; }
static uint64_t lv(unsigned char v) { return v; }
static void lg_all() {}
template <class T, class... R> static void lg_all(T a, R... r) { lg(lv(a)); lg_all(r...); }
static uint64_t ans(uint64_t k) { return mix(case_seed * 0x9e3779b97f4a7c15ull + k * 1000003u); }
static void call(const char *name) { lg(sh(name)); }

// ---- OpenGL's answers ---------------------------------------------------------------------------------------------------

static int gl_integer(GLenum name)
{
    if (name == GL_MAX_TEXTURE_SIZE)
        return ans(1) % 3 ? 64 : 4096;
    return ans(2) % 12 ? 4 : 1;
}
static const char *gl_text(GLenum name)
{
    static const char *const version[3] = { "4.6.0 NVIDIA", "1.2.1", "3.1" };
    static const char *const ext[4] = { "GL_ARB_multitexture GL_EXT_abgr", "GL_ARB_multitexture GL_APPLE_packed_pixels",
                                        "GL_EXT_abgr", "GL_EXT_abgr GL_ARB_multitexture" };
    return name == GL_VERSION ? version[ans(3) % 3] : ext[ans(4) % 4];
}
static void gl_pixels(int w, int h, void *p)
{
    for (int i = 0; i < w * h * 4; i++)
        ((ubyte *)p)[i] = (ubyte)ans(100 + i);
}

#ifndef GLB_TEST_CHECK
// ---- The stand-ins: the OpenGL shims ------------------------------------------------------------------------------------

struct arr_t { bool on; int size, elem, stride; const unsigned char *p; };
static arr_t a_v, a_c, a_t[2];
static int client_unit, unpack = 4;
static int esize(GLenum t) { return t == GL_FLOAT ? 4 : t == GL_UNSIGNED_BYTE ? 1 : 2; }
static void arr_log(const arr_t &a, int first, int n)
{
    if (!a.on || !a.p) { lg(0xa0); return; }
    int el = a.size * a.elem, st = a.stride ? a.stride : el;
    for (int i = first; i < first + n; i++)
        if (a.elem == 4)
            for (int k = 0; k < a.size; k++) { float f; memcpy(&f, a.p + i * st + k * 4, 4); lg(lv(f)); }
        else
            lg(hb(a.p + i * st, el));
}
static void upload(GLsizei w, GLsizei h, GLenum format, GLenum type, const GLvoid *p)
{
    int px = type == GL_UNSIGNED_BYTE ? (format == GL_RGB ? 3 : 4) : 2;
    size_t row = (size_t)w * px, st = (row + unpack - 1) / unpack * unpack;
    for (int y = 0; y < h; y++)
        lg(hb((const unsigned char *)p + y * st, row));
}
#define S(name, params, args) extern "C" void gl_shim_##name params { call(#name); lg_all args; }
S(glAlphaFunc, (GLenum a, GLclampf b), (a, b))
S(glArrayElement, (GLint a), (a))
S(glBegin, (GLenum a), (a))
S(glBindTexture, (GLenum a, GLuint b), (a, b))
S(glBlendFunc, (GLenum a, GLenum b), (a, b))
S(glClear, (GLbitfield a), (a))
S(glClearDepth, (GLclampd a), (a))
S(glColor4ub, (GLubyte r, GLubyte g, GLubyte b, GLubyte a), (r, g, b, a))
S(glColor4ubv, (const GLubyte *v), (v[0], v[1], v[2], v[3]))
S(glCullFace, (GLenum a), (a))
S(glDeleteTextures, (GLsizei n, const GLuint *t), (n, t[0]))
S(glDepthFunc, (GLenum a), (a))
S(glDepthMask, (GLboolean a), (a))
S(glDepthRange, (GLclampd a, GLclampd b), (a, b))
S(glDisable, (GLenum a), (a))
S(glEnable, (GLenum a), (a))
S(glEnd, (void), ())
S(glFinish, (void), ())
S(glFogf, (GLenum a, GLfloat b), (a, b))
S(glFogfv, (GLenum a, const GLfloat *v), (a, v[0], v[1], v[2], v[3]))
S(glFogi, (GLenum a, GLint b), (a, b))
S(glHint, (GLenum a, GLenum b), (a, b))
S(glLoadIdentity, (void), ())
S(glMatrixMode, (GLenum a), (a))
S(glOrtho, (GLdouble a, GLdouble b, GLdouble c, GLdouble d, GLdouble e, GLdouble f), (a, b, c, d, e, f))
S(glPushMatrix, (void), ())
S(glReadBuffer, (GLenum a), (a))
S(glRecti, (GLint a, GLint b, GLint c, GLint d), (a, b, c, d))
S(glTexEnvi, (GLenum a, GLenum b, GLint c), (a, b, c))
S(glTexParameteri, (GLenum a, GLenum b, GLint c), (a, b, c))
S(glVertex2i, (GLint a, GLint b), (a, b))
S(glVertex3f, (GLfloat a, GLfloat b, GLfloat c), (a, b, c))
S(glViewport, (GLint a, GLint b, GLsizei c, GLsizei d), (a, b, c, d))
S(gl_active_texture_arb, (GLenum a), (a))
static void client(GLenum a, bool on)
{
    lg(a);
    (a == GL_VERTEX_ARRAY ? a_v : a == GL_COLOR_ARRAY ? a_c : a_t[client_unit]).on = on;
}
static void ptr(arr_t &a, GLint n, GLenum t, GLsizei st, const GLvoid *p)
{
    lg(n); lg(t); lg(st);
    a.size = n; a.elem = esize(t); a.stride = st; a.p = (const unsigned char *)p;
}
extern "C" {
void gl_shim_gl_client_active_texture_arb(GLenum a) { call("client_active"); lg(a); client_unit = (a - GL_TEXTURE0_ARB) & 1; }
void gl_shim_glEnableClientState(GLenum a) { call("EnableClientState"); client(a, true); }
void gl_shim_glDisableClientState(GLenum a) { call("DisableClientState"); client(a, false); }
void gl_shim_glVertexPointer(GLint n, GLenum t, GLsizei st, const GLvoid *p) { call("VertexPointer"); ptr(a_v, n, t, st, p); }
void gl_shim_glColorPointer(GLint n, GLenum t, GLsizei st, const GLvoid *p) { call("ColorPointer"); ptr(a_c, n, t, st, p); }
void gl_shim_glTexCoordPointer(GLint n, GLenum t, GLsizei st, const GLvoid *p)
{
    call("TexCoordPointer");
    ptr(a_t[client_unit], n, t, st, p);
}
void gl_shim_glDrawArrays(GLenum m, GLint first, GLsizei n)
{
    call("DrawArrays"); lg(m); lg(first); lg(n);
    arr_log(a_v, first, n); arr_log(a_c, first, n); arr_log(a_t[0], first, n);
}
void gl_shim_glDrawElements(GLenum, GLsizei, GLenum, const GLvoid *) { call("DrawElements"); }
void gl_shim_glPixelStorei(GLenum a, GLint b) { call("PixelStorei"); lg(a); lg(b); if (a == GL_UNPACK_ALIGNMENT) unpack = b; }
void gl_shim_glGetIntegerv(GLenum a, GLint *v) { call("GetIntegerv"); lg(a); *v = gl_integer(a); }
const GLubyte *gl_shim_glGetString(GLenum a) { call("GetString"); lg(a); return (const GLubyte *)gl_text(a); }
void gl_shim_glReadPixels(GLint x, GLint y, GLsizei w, GLsizei h, GLenum f, GLenum t, GLvoid *p)
{
    call("ReadPixels"); lg_all(x, y, w, h, f, t);
    gl_pixels(w, h, p);
}
void gl_shim_glTexImage2D(GLenum a, GLint l, GLint in, GLsizei w, GLsizei h, GLint b, GLenum f, GLenum t, const GLvoid *p)
{
    call("TexImage2D"); lg_all(a, l, in, w, h, b, f, t);
    upload(w, h, f, t, p);
}
void gl_shim_glTexSubImage2D(GLenum a, GLint l, GLint x, GLint y, GLsizei w, GLsizei h, GLenum f, GLenum t, const GLvoid *p)
{
    call("TexSubImage2D"); lg_all(a, l, x, y, w, h, f, t);
    upload(w, h, f, t, p);
}
}
#else
// ---- The stand-ins: OpenGL itself, below the real shims and their recorder ----------------------------------------------

#define E(name, params) void APIENTRY name params {}
extern "C" {
E(glAlphaFunc, (GLenum, GLclampf))
E(glArrayElement, (GLint))
E(glBegin, (GLenum))
E(glBindTexture, (GLenum, GLuint))
E(glBlendFunc, (GLenum, GLenum))
E(glClear, (GLbitfield))
E(glClearDepth, (GLclampd))
E(glColor4ub, (GLubyte, GLubyte, GLubyte, GLubyte))
E(glColor4ubv, (const GLubyte *))
E(glColorPointer, (GLint, GLenum, GLsizei, const GLvoid *))
E(glCullFace, (GLenum))
E(glDeleteTextures, (GLsizei, const GLuint *))
E(glDepthFunc, (GLenum))
E(glDepthMask, (GLboolean))
E(glDepthRange, (GLclampd, GLclampd))
E(glDisable, (GLenum))
E(glDisableClientState, (GLenum))
E(glDrawArrays, (GLenum, GLint, GLsizei))
E(glDrawElements, (GLenum, GLsizei, GLenum, const GLvoid *))
E(glEnable, (GLenum))
E(glEnableClientState, (GLenum))
E(glEnd, ())
E(glFinish, ())
E(glFogf, (GLenum, GLfloat))
E(glFogfv, (GLenum, const GLfloat *))
E(glFogi, (GLenum, GLint))
E(glHint, (GLenum, GLenum))
E(glLoadIdentity, ())
E(glMatrixMode, (GLenum))
E(glOrtho, (GLdouble, GLdouble, GLdouble, GLdouble, GLdouble, GLdouble))
E(glPixelStorei, (GLenum, GLint))
E(glPushMatrix, ())
E(glReadBuffer, (GLenum))
E(glRecti, (GLint, GLint, GLint, GLint))
E(glTexCoordPointer, (GLint, GLenum, GLsizei, const GLvoid *))
E(glTexEnvi, (GLenum, GLenum, GLint))
E(glTexImage2D, (GLenum, GLint, GLint, GLsizei, GLsizei, GLint, GLenum, GLenum, const GLvoid *))
E(glTexParameteri, (GLenum, GLenum, GLint))
E(glTexSubImage2D, (GLenum, GLint, GLint, GLint, GLsizei, GLsizei, GLenum, GLenum, const GLvoid *))
E(glVertex2i, (GLint, GLint))
E(glVertex3f, (GLfloat, GLfloat, GLfloat))
E(glVertexPointer, (GLint, GLenum, GLsizei, const GLvoid *))
void APIENTRY glGetIntegerv(GLenum a, GLint *v) { *v = gl_integer(a); }
const GLubyte *APIENTRY glGetString(GLenum a) { return (const GLubyte *)gl_text(a); }
}
static void APIENTRY no_unit(GLenum) {}
void modern_gl_viewport(int, int, int, int) {}
void modern_gl_read_pixels(int, int, int w, int h, unsigned, unsigned, void *p) { gl_pixels(w, h, p); }
int exp_repro_frame, exp_repro_epochs;
int modern_ini_int(const char *, const char *, int d) { return d; }
void modern_ini_str(const char *, const char *, const char *d, char *out, int n) { _snprintf(out, n, "%s", d); }
const char *modern_dir() { return "."; }
void modern_log(const char *, ...) {}
bool modern_host() { return false; }
#endif

// ---- The stand-ins: other C++ ------------------------------------------------------------------------------------------

int bm_bytes_per_pixel(int format)
{
    static const int n[9] = { 1, 1, 1, 2, 2, 2, 3, 4, 2 };
    return format >= 0 && format < 9 ? n[format] : 1;
}
int bm_get_current_frame(int bm) { return bm >= 0 && bm % 5 == 0 && bm + 3 < NB ? bm + (int)(ans(10) % 3) : bm; }
void bm_get_dimensions(int bm, int *w, int *h)
{
    *w = ans(bm * 4 + 1000) % 20 ? (int)(ans(bm * 4 + 1001) % 300) : 0;
    *h = (int)(ans(bm * 4 + 1002) % 300);
}
static int side(uint64_t a) { return a % 40 == 0 ? 0 : a % 3 ? 1 << (a / 40 % 7) : 1 + (int)(a / 40 % 64); }
void bm_get_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *levels)
{
    *w = side(ans(bm * 8 + 20000));
    *h = side(ans(bm * 8 + 20001));
    *num_pixels = *w * *h;
    int l = (int)(ans(bm * 8 + 20002) % 20);
    *levels = l < 8 ? 1 : l < 19 ? 2 + l % 5 : 0;
}
int bm_lock(int bm, ubyte **data, ubyte **palette)
{
    call("bm_lock"); lg(bm); lg((uint64_t)pool);
    int f = (int)(ans(bm * 8 + 20003) % 30);
    *data = pixels;
    *palette = NULL;
    return f < 28 ? 2 + f % 6 : f == 28 ? 0 : ans(5) & 1 ? BM_FORMAT_8_PALETTED : BM_FORMAT_88;
}
void bm_unlock(int bm) { call("bm_unlock"); lg(bm); lg((uint64_t)pool); }
Mempool *get_current_mempool() { return pool; }
void set_current_mempool(Mempool *p) { call("set_pool"); lg((uint64_t)p); pool = p; }
int os_registry_read_dword(const char *sub, const char *name, DWORD *out, DWORD d)
{
    call("registry"); lg(sh(sub)); lg(sh(name)); lg(d);
    *out = ans(6) & 1;
    return 0;
}
float gr_scale_by_far_clip(float f) { return f * 0.0123f + (float)(ans(7) % 3) * 0.25f; }
BOOL modern_swap_buffers(HDC dc) { call("swap"); lg((uint64_t)dc); return TRUE; }

static bool side_on;                // inside a compared call
void *operator new(size_t n)
{
    if (!side_on)
        return malloc(n ? n : 1);
    call("new"); lg(n); lg((uint64_t)pool);
    if (n != sizeof table)
        return convert;
    return ans(8) % 30 ? table : NULL;
}
void *operator new[](size_t n) { return operator new(n); }
void operator delete(void *p) noexcept
{
    if (!side_on) {
        free(p);
        return;
    }
    call("delete"); lg(p == table ? 1 : p == convert ? 2 : 3);
}
void operator delete[](void *p) noexcept { operator delete(p); }

// The fatal error and exit: logged, then out of the call.
static void *error_jump[5];
void DebugError(const char *file, int line, const char *msg)
{
    call("error"); lg(sh(file)); lg(line); lg(sh(msg));
    __builtin_longjmp(error_jump, 1);
}

// The window, context and process calls (renamed by the tool's -D flags: t_<name>).
extern "C" {
#undef exit
void __cdecl t_exit(int code) { call("exit"); lg(code); __builtin_longjmp(error_jump, 1); }
HDC WINAPI GetDC(HWND w) { call("GetDC"); lg((uint64_t)w); return (HDC)(ans(9) | 1); }
int WINAPI ReleaseDC(HWND w, HDC d) { call("ReleaseDC"); lg((uint64_t)w); lg((uint64_t)d); return 1; }
BOOL WINAPI GetClientRect(HWND w, RECT *r) { call("GetClientRect"); lg((uint64_t)w); memset(r, 0, sizeof *r); return TRUE; }
BOOL WINAPI ClientToScreen(HWND w, POINT *) { call("ClientToScreen"); lg((uint64_t)w); return TRUE; }
BOOL WINAPI SetPixelFormat(HDC d, int f, const PIXELFORMATDESCRIPTOR *p)
{
    call("SetPixelFormat"); lg((uint64_t)d); lg(f); lg(hb(p, sizeof *p));
    return ans(11) % 30 != 0;
}
int WINAPI DescribePixelFormat(HDC d, int f, UINT n, PIXELFORMATDESCRIPTOR *)
{
    call("DescribePixelFormat"); lg((uint64_t)d); lg(f); lg(n);
    return 1;
}
int WINAPI MessageBoxA(HWND w, LPCSTR a, LPCSTR b, UINT t) { call("MessageBox"); lg((uint64_t)w); lg(sh(a)); lg(sh(b)); lg(t); return 1; }
HGLRC WINAPI wglCreateContext(HDC d) { call("wglCreateContext"); lg((uint64_t)d); return (HGLRC)(ans(12) | 1); }
BOOL WINAPI wglDeleteContext(HGLRC c) { call("wglDeleteContext"); lg((uint64_t)c); return TRUE; }
BOOL WINAPI wglMakeCurrent(HDC d, HGLRC c) { call("wglMakeCurrent"); lg((uint64_t)d); lg((uint64_t)c); return TRUE; }
PROC WINAPI wglGetProcAddress(LPCSTR n)
{
    call("wglGetProcAddress"); lg(sh(n));
#ifdef GLB_TEST_CHECK
    return (PROC)no_unit;
#else
    return (PROC)(ans(13) | 1);
#endif
}
}
int WINAPI modern_choose_pixel_format(HDC d, const PIXELFORMATDESCRIPTOR *p)
{
    call("ChoosePixelFormat"); lg((uint64_t)d); lg(hb(p, sizeof *p));
    return (int)(ans(14) % 30);
}

// ---- The world -----------------------------------------------------------------------------------------------------------

static struct range { void *p; size_t n; const char *name; bool big; } ranges[] = {
#define R(v) { (void *)&(v), sizeof(v), #v, false }
#define RB(v) { (void *)&(v), sizeof(v), #v, true }
    R(gr_screen), R(gr_opengl_bound_texture), R(gr_opengl_packed_pixels), R(gr_opengl_next_texture_id), R(gl_tcache_entries),
    R(gl_frame_count), R(gl_texture_mem_used), R(gl_texture_mem_frame), R(gl_convert_buffer), R(gl_context_initialized),
    R(gl_hglrc), R(gl_active_texture_arb), R(gl_client_active_texture_arb), R(gl_hwnd), R(gl_hdc), R(gl_pixel_format),
    R(gl_packed_pixels_supported), R(gr_opengl_current_mode), R(gr_opengl_vertex_color), R(gr_opengl_vertex_alpha),
    R(gr_opengl_texture_u_scale), R(gr_opengl_texture_v_scale), R(string_buffer), R(out_u), R(out_v), R(out_b), R(vtx), R(back),
    R(pool),
#ifndef GLB_TEST_CHECK
    R(a_v), R(a_c), R(a_t), R(client_unit), R(unpack),
#endif
    RB(table), RB(convert),
#undef R
#undef RB
};
static bool with_big;
static size_t world_size()
{
    size_t n = 0;
    for (auto &r : ranges) n += r.n;
    return n;
}
static void world_get(unsigned char *b) { for (auto &r : ranges) if (with_big || !r.big) { memcpy(b, r.p, r.n); b += r.n; } }
static void world_set(const unsigned char *b) { for (auto &r : ranges) if (with_big || !r.big) { memcpy(r.p, b, r.n); b += r.n; } }

// ---- Random states -------------------------------------------------------------------------------------------------------

static uint64_t rng;
static uint64_t rnd() { rng = rng * 6364136223846793005ull + 1442695040888963407ull; return mix(rng); }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static int rndr(int lo, int hi) { return lo + rndi(hi - lo + 1); }
static float rndf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 1000000) / 1000000.0f; }
static void rnd_bytes(void *p, size_t n) { for (size_t i = 0; i < n; i++) ((unsigned char *)p)[i] = (unsigned char)rnd(); }
static gr::Mode mode_of(unsigned bits) { gr::Mode m; memcpy((void *)&m, &bits, 4); return m; }
static unsigned rnd_mode()
{
    if (rndi(12) == 0)
        return (unsigned)rnd() & 0x3fffffff;
    unsigned m = 0;
    static const int lim[6] = { 5, 3, 4, 6, 5, 4 };
    for (int k = 5; k >= 0; k--)
        m = m << 5 | rndi(lim[k] + (rndi(10) == 0));
    return m;
}

static const char *const fn_names[GB_COUNT] = {
    "gl_convert_a8_to_rgba8888", "gl_convert_565_to_rgb888", "gl_convert_888_to_rgb888", "gl_convert_4444_to_rgba8888",
    "gl_convert_1555_to_rgba8888", "gl_convert_8888_to_rgba8888", "gl_convert_4444_to_rgba4444",
    "gl_convert_1555_to_rgba5551", "gl_convert_888_to_rgba5551", "gl_convert_8888_to_rgba4444", "gl_build_mipmaps",
    "gr_opengl_tcache_close", "gr_opengl_texture_init", "gr_opengl_delete_texture", "gr_opengl_tcache_flush",
    "gr_opengl_tcache_frame", "gr_opengl_create_texture", "gr_opengl_tcache_set", "gr_opengl_mark_texture_dirty",
    "gr_opengl_tcache_free", "gr_opengl_get_current_mode", "gr_opengl_set_mode", "gr_opengl_page_in", "gr_opengl_set_bitmap",
    "gl_init_multitexture", "gl_extension_supported", "gr_opengl_init_context", "gr_opengl_init", "gr_opengl_close",
    "gr_opengl_flip", "gr_opengl_clear", "gr_opengl_zbuffer_clear", "gr_opengl_set_viewport", "gr_opengl_apply_tint",
    "gr_opengl_bitmap", "gr_opengl_set_color", "gr_opengl_line", "gr_opengl_line_3d", "gl_setup_multitexture_state",
    "gr_opengl_tmapper", "gr_opengl_read_backbuffer", "gr_opengl_set_fog", "gr_opengl_set_antialias", "clamp_ubyte",
};

struct args_t { int i[9]; float f[4]; unsigned mode; bool b; const char *s; ubyte *src; };

static void rnd_world(int f, args_t &a)
{
    rnd_bytes(&gr_screen, sizeof gr_screen);
    static const int wm[8] = { 200, 200, 200, 200, 200, 201, 202, 7 };
    gr_screen.max_w = 1024; gr_screen.max_h = rndi(2) ? 768 : 600;
    gr_screen.window_mode = wm[rndi(8)];
    gr_screen.offset_x = rndr(-100, 700); gr_screen.offset_y = rndr(-100, 700);
    gr_screen.clip_left = rndi(200); gr_screen.clip_top = rndi(200);
    gr_screen.clip_right = rndi(1024); gr_screen.clip_bottom = rndi(768);
    gr_screen.clip_width = rndi(1024); gr_screen.clip_height = rndi(768);
    gr_screen.max_bitmap_w = rndi(6) ? 64 : 16; gr_screen.max_bitmap_h = rndi(6) ? 64 : 16;
    gr_screen.fog_enabled = rndi(4) != 0; gr_screen.tint_enabled = rndi(3) == 0;
    gr_screen.dual_monitors = false; gr_screen.vsync = false;
    gr_screen.fog_near = rndf(0.5f, 100.0f); gr_screen.fog_far = rndf(50.0f, 900.0f);
    gr_screen.tint_r = rndf(0.0f, 1.5f); gr_screen.tint_g = rndf(0.0f, 1.5f); gr_screen.tint_b = rndf(-0.5f, 1.5f);
    for (int i = 0; i < 256; i++) { gr_gamma_ramp[i] = rndi(256); gr_color_gamma_lut[i] = rndf(0.0f, 255.0f); }
    gr_depth_scale = rndf(0.0001f, 0.01f); Gr_3d_zmult = rndf(0.5f, 1.0f); Gr_3d_zmax = rndf(0.3f, 0.999f);

    gl_tcache_entries = table; gl_convert_buffer = convert;
    int bm = rndi(12) == 0 ? -1 : rndi(NB - 8), stage = rndi(3) == 0;
    with_big = f <= GB_SET_BITMAP || f == GB_INIT_CONTEXT || f == GB_INIT || f == GB_CLOSE || f == GB_FLIP || f == GB_BITMAP
               || f == GB_TMAPPER;
    if (with_big) {
        for (int i = 0; i < NB; i++) {
            gl_tcache_entry *e = &table[i];
            uint64_t r = rnd();
            e->gl_id = r % 4 ? (int)(r / 4 % 3000) : -1;
            e->u_scale = rndf(0.1f, 1.0f); e->v_scale = 1.0f - e->u_scale * 0.5f;
            e->bitmap = (r >> 16) % 3 ? -1 : (r >> 20) & 1 ? i : (int)((r >> 24) % NB);
            e->size = (int)((r >> 36) % 100000); e->used = (r >> 53) % 3 ? 0 : (int)((r >> 56) % 5);
            e->dirty = (r >> 60) % 3 == 0;
            memset(e->_pad19, 0x5a, sizeof e->_pad19);
        }
        for (size_t k = 0; k + 8 <= sizeof convert; k += 8) { uint64_t v = rnd(); memcpy(convert + k, &v, 8); }
    }
    gr_opengl_bound_texture[0] = rndi(3) ? -1 : bm; gr_opengl_bound_texture[1] = rndi(3) ? -1 : bm;
    if (bm >= 0 && rndi(3) == 0) {                      // the early return, or nearly
        gr_opengl_bound_texture[stage] = bm;
        if (rndi(5)) table[bm_get_current_frame(bm)].bitmap = bm;
    }
    gr_opengl_packed_pixels = rndi(2); gl_packed_pixels_supported = rndi(2);
    gr_opengl_next_texture_id = rndi(5000); gl_frame_count = rndi(100000);
    gl_texture_mem_used = rndi(5) ? rndi(10000000) : 0; gl_texture_mem_frame = rndi(1000000);
    gl_min_texture_w = rndi(8) ? 1 : 8; gl_min_texture_h = rndi(8) ? 1 : 8;
    gl_square_textures = rndi(8) == 0;
    gl_blend_add_one_one = rndi(4) != 0;
    gl_context_initialized = rndi(2);
    gl_hdc = rndi(3) ? (HDC)0x1230 : NULL; gl_hglrc = rndi(2) ? (HGLRC)0x4560 : NULL; gl_hwnd = (HWND)0x7890;
    gl_pixel_format = rndi(50);
#ifndef GLB_TEST_CHECK
    gl_active_texture_arb = NULL; gl_client_active_texture_arb = NULL;
    memset(&a_v, 0, sizeof a_v); memset(&a_c, 0, sizeof a_c); memset(a_t, 0, sizeof a_t);
    a_v.on = a_c.on = true; client_unit = 0; unpack = rndi(2) ? 2 : 4;
#else
    gl_active_texture_arb = no_unit; gl_client_active_texture_arb = no_unit;
    // The glue takes the conversion buffer's size from these two, as gr_opengl_texture_init sets them.
    gr_screen.max_bitmap_w = gr_screen.max_bitmap_h = 160;
#endif
    gr_opengl_vertex_color = rndi(2); gr_opengl_vertex_alpha = rndi(2);
    gr_opengl_texture_u_scale = rndf(0.1f, 1.0f); gr_opengl_texture_v_scale = rndf(0.1f, 1.0f);
    memset(string_buffer, 0, sizeof string_buffer);
    rnd_bytes(out_b, sizeof out_b);
    out_u = out_v = -7.0f;
    pool = (Mempool *)(uintptr_t)(rndi(2) ? 0x1000 : 0);
    for (int i = 0; i < MAX_NV; i++) {
        gr_vertex *v = &vtx[i];
        rnd_bytes(v, sizeof *v);
        vtx_list[i] = v;
        v->x = rndf(-90, 90); v->y = rndf(-90, 90); v->z = rndi(30) ? rndf(0.5f, 900.0f) : 0.0f;
        v->sx = rndf(-200, 1200); v->sy = rndf(-200, 900); v->sw = rndf(0.0001f, 2.0f);
        v->u = rndf(-4, 4); v->v = rndf(-4, 4);
    }
    gr_texture = bm;

    unsigned m = rnd_mode();
    gr_opengl_current_mode = mode_of(rndi(4) == 0 ? m : rndi(3) == 0 ? ~0u : rnd_mode());
#ifdef GLB_TEST_CHECK
    // The recorder follows OpenGL's state from call to call, so the mode must be set again after a random world, and one
    // texture only: nothing here sets the second unit's array, which a multitexture draw would read.
    if (f == GB_BITMAP || f == GB_TMAPPER) {
        m &= ~0x1cu;
        gr_opengl_current_mode.invalidate();
    }
#endif
    a.mode = m;
    a.b = rndi(2);
    a.s = gl_text(GL_EXTENSIONS);
    a.src = pixels + rndi(4) * 2;
    for (int k = 0; k < 9; k++) a.i[k] = rndr(-50, 900);
    for (int k = 0; k < 4; k++) a.f[k] = rndi(60) ? rndf(-100.0f, 1100.0f) : rndf(-1.0f, 1.0f) * 4e9f;
    switch (f) {
    case GB_CREATE_TEXTURE: a.i[0] = bm < 0 ? 4 : bm; a.i[1] = rndi(3) == 0; a.i[2] = rndi(2); break;
    case GB_TCACHE_SET: case GB_PAGE_IN: case GB_SET_BITMAP: a.i[0] = bm; a.i[1] = stage; break;
    case GB_MARK_TEXTURE_DIRTY: case GB_TCACHE_FREE: a.i[0] = bm < 0 ? 7 : bm; break;
    case GB_DELETE_TEXTURE:
        a.i[0] = rndi(NB);
        if (rndi(2)) gr_opengl_bound_texture[rndi(2)] = table[a.i[0]].bitmap;
        break;
    case GB_BITMAP: a.i[0] = bm < 0 ? 9 : bm; a.i[3] = rndr(0, 300); a.i[4] = rndr(0, 300); break;
    case GB_TMAPPER: a.i[0] = rndi(MAX_NV + 1); break;
    case GB_READ_BACKBUFFER: a.i[2] = rndi(31); a.i[3] = rndi(31); break;
    case GB_SET_FOG: a.i[0] = rndi(3); break;
    case GB_CLAMP_UBYTE: a.i[0] = rndi(256); a.i[1] = rndi(256); break;
    case GB_BUILD_MIPMAPS:
        a.i[0] = rndi(12) ? (rndi(3) == 0 ? BM_FORMAT_565 : rndi(2) ? BM_FORMAT_888 : BM_FORMAT_8888) : BM_FORMAT_4444;
        a.i[1] = rndr(1, 6); a.i[2] = side(rnd()); a.i[3] = side(rnd());
        break;
    default:
        if (f <= GB_CONVERT_8888_RGBA4444) {
            a.i[2] = rndi(65); a.i[3] = rndi(65);       // the bitmap's height and width
            for (int k = 0; k < 2; k++) {
                int n = a.i[2 + k];
                a.i[k] = rndi(5) ? (n <= 1 ? 1 : n <= 8 ? 8 : n <= 32 ? 32 : 64) : rndi(65);
            }
        }
    }
}

// ---- One call -------------------------------------------------------------------------------------------------------------

#ifdef GLB_TEST_CHECK
#define CALL(cpp, rs, pub) (pub)
#else
#define CALL(cpp, rs, pub) (rust ? (rs) : (cpp))
#endif
#define RV(id, name, r, args) case id: return (long long)CALL(cpp_##name args, rs_gl_backend_##r args, name args);
#define V(id, name, r, args) case id: CALL(cpp_##name args, rs_gl_backend_##r args, name args); return 0;
#define MV(id, name, r, cargs, rargs) case id: CALL(cpp_##name cargs, rs_gl_backend_##r rargs, name cargs); return 0;
#define CV(id, name, r) V(id, name, r, (i[0], i[1], i[2], i[3], a.src, convert))

static long long call_fn(int f, bool rust, const args_t &a)
{
    (void)rust;
    const int *i = a.i;
    const float *x = a.f;
    gr::Mode m = mode_of(a.mode);
    unsigned u = a.mode;
    HWND hwnd = (HWND)0x55550;
    switch (f) {
    CV(GB_CONVERT_A8_RGBA8888, gl_convert_a8_to_rgba8888, a8_to_rgba8888)
    CV(GB_CONVERT_565_RGB888, gl_convert_565_to_rgb888, 565_to_rgb888)
    CV(GB_CONVERT_888_RGB888, gl_convert_888_to_rgb888, 888_to_rgb888)
    CV(GB_CONVERT_4444_RGBA8888, gl_convert_4444_to_rgba8888, 4444_to_rgba8888)
    CV(GB_CONVERT_1555_RGBA8888, gl_convert_1555_to_rgba8888, 1555_to_rgba8888)
    CV(GB_CONVERT_8888_RGBA8888, gl_convert_8888_to_rgba8888, 8888_to_rgba8888)
    CV(GB_CONVERT_4444_RGBA4444, gl_convert_4444_to_rgba4444, 4444_to_rgba4444)
    CV(GB_CONVERT_1555_RGBA5551, gl_convert_1555_to_rgba5551, 1555_to_rgba5551)
    CV(GB_CONVERT_888_RGBA5551, gl_convert_888_to_rgba5551, 888_to_rgba5551)
    CV(GB_CONVERT_8888_RGBA4444, gl_convert_8888_to_rgba4444, 8888_to_rgba4444)
    RV(GB_BUILD_MIPMAPS, gl_build_mipmaps, build_mipmaps, (i[0], i[1], i[2], i[3], a.src, convert))
    V(GB_TCACHE_CLOSE, gr_opengl_tcache_close_gl, tcache_close, ())
    V(GB_TEXTURE_INIT, gr_opengl_texture_init_gl, texture_init, ())
    V(GB_DELETE_TEXTURE, gr_opengl_delete_texture, delete_texture, (&table[i[0]]))
    V(GB_TCACHE_FLUSH, gr_opengl_tcache_flush_gl, tcache_flush, ())
    V(GB_TCACHE_FRAME, gr_opengl_tcache_frame_gl, tcache_frame, ())
    V(GB_CREATE_TEXTURE, gr_opengl_create_texture, create_texture, (i[0], &table[bm_get_current_frame(i[0])], i[1], i[2]))
    RV(GB_TCACHE_SET, gr_opengl_tcache_set_gl, tcache_set, (i[0], i[0] < 0 ? NULL : &out_u, i[0] < 0 ? NULL : &out_v, i[1]))
    V(GB_MARK_TEXTURE_DIRTY, gr_opengl_mark_texture_dirty_gl, mark_texture_dirty, (i[0]))
    V(GB_TCACHE_FREE, gr_opengl_tcache_free_gl, tcache_free, (i[0]))
    RV(GB_GET_CURRENT_MODE, gr_opengl_get_current_mode_gl, get_current_mode, ())
    MV(GB_SET_MODE, gr_opengl_set_mode_gl, set_mode, (m), (u))
    V(GB_PAGE_IN, gr_opengl_page_in_gl, page_in, (i[0], i[1]))
    MV(GB_SET_BITMAP, gr_opengl_set_bitmap_gl, set_bitmap, (m, i[0], i[1]), (u, i[0], i[1]))
    V(GB_INIT_MULTITEXTURE, gl_init_multitexture, init_multitexture, ())
    RV(GB_EXTENSION_SUPPORTED, gl_extension_supported, extension_supported, ("GL_ARB_multitexture", i[0] > 800 ? NULL : a.s))
    V(GB_INIT_CONTEXT, gr_opengl_init_context_gl, init_context, (hwnd))
    V(GB_INIT, gr_opengl_init_gl, init, (hwnd))
    V(GB_CLOSE, gr_opengl_close_gl, close, ())
    V(GB_FLIP, gr_opengl_flip_gl, flip, ())
    V(GB_CLEAR, gr_opengl_clear_gl, clear, ())
    V(GB_ZBUFFER_CLEAR, gr_opengl_zbuffer_clear_gl, zbuffer_clear, ())
    V(GB_SET_VIEWPORT, gr_opengl_set_viewport_gl, set_viewport, ())
    V(GB_APPLY_TINT, gr_opengl_apply_tint_gl, apply_tint, (out_b))
    MV(GB_BITMAP, gr_opengl_bitmap_gl, bitmap, (i[0], i[1], i[2], i[3], i[4], i[5], i[6], i[7], i[8], m),
       (i[0], i[1], i[2], i[3], i[4], i[5], i[6], i[7], i[8], u))
    V(GB_SET_COLOR, gr_opengl_set_color_gl, set_color, ())
    MV(GB_LINE, gr_opengl_line_gl, line, (x[0], x[1], x[2], x[3], m), (x[0], x[1], x[2], x[3], u))
    MV(GB_LINE_3D, gr_opengl_line_3d_gl, line_3d, (&vtx[0], &vtx[1], m), (&vtx[0], &vtx[1], u))
    V(GB_SETUP_MULTITEXTURE_STATE, gl_setup_multitexture_state, setup_multitexture_state, ())
    MV(GB_TMAPPER, gr_opengl_tmapper_gl, tmapper, (i[0], vtx_list, m), (i[0], vtx_list, u))
    RV(GB_READ_BACKBUFFER, gr_opengl_read_backbuffer_gl, read_backbuffer, (i[0], i[1], i[2], i[3], back))
    V(GB_SET_FOG, gr_opengl_set_fog_gl, set_fog, (i[0]))
    V(GB_SET_ANTIALIAS, gr_opengl_set_antialias_gl, set_antialias, (a.b))
    V(GB_CLAMP_UBYTE, clamp_ubyte, clamp_ubyte, (out_b, (ubyte)i[0], (ubyte)i[1]))
    }
    printf("function %d not called\n", f);
    _exit(2);
}

static __attribute__((noinline)) long long run_jump(int f, bool rust, const args_t &a)
{
    side_on = true;
    if (__builtin_setjmp(error_jump)) {
        side_on = false;
        return 0xdead;      // left by the fatal error or exit
    }
    long long v = call_fn(f, rust, a);
    side_on = false;
    return v;
}

// __builtin_longjmp does not bring back the callee-saved xmm6 to xmm15 (Win64; gr2d/difftest.cpp): saved here.
static __attribute__((noinline)) long long run(int f, bool rust, const args_t &a)
{
    alignas(16) unsigned char keep[160];
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    long long v = run_jump(f, rust, a);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
    return v;
}

static void rnd_pixels()
{
    rnd_bytes(pixels, sizeof pixels);
    for (int i = 0; i + 3 < SRC; i += 3 * rndr(1, 12)) {        // pure green here and there
        pixels[i] = 0; pixels[i + 1] = 255; pixels[i + 2] = 0;
    }
}

#ifdef GLB_TEST_CHECK

static int logged;
void exp_log(const char *fmt, ...)
{
    char line[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    if (strstr(line, " differs ") && ++logged > 12)
        return;
    printf("%s\n", line);
}
int exp_ini_int(const char *, const char *, int) { return rs_gl_backend_fault; }

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 88000;
    rng = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    rs_gl_backend_fault = argc > 3 ? atoi(argv[3]) : 0;
    gl_shim_track();
    rnd_pixels();
    long long base = 0;         // what the trace-only calls leave by a fatal error is not under test here
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % GB_COUNT);
        case_seed = rnd();
        args_t a;
        rnd_world(f, a);
        cur_log = &log_c; log_c.n = 0; log_c.h = 0;
        base += run(f, false, a);
    }
    rust_gl_backend_frame();      // its banner; the report follows at exit
    return base == -1;
}

#else

void exp_log(const char *, ...) {}
int exp_ini_int(const char *, const char *, int) { return 0; }

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 440000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    rng = seed;
    rnd_pixels();
    static long calls[GB_COUNT], diffs[GB_COUNT];
    long total = 0;
    size_t all = world_size();
    unsigned char *w0 = (unsigned char *)malloc(all), *wc = (unsigned char *)malloc(all), *wr = (unsigned char *)malloc(all);
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % GB_COUNT);
        case_seed = rnd();
        args_t a;
        rnd_world(f, a);
        for (float x : a.f)
            if (!(x >= -5e9f && x <= 5e9f)) {
                printf("bad random input %g in case %ld: the test is broken\n", x, cs);
                return 2;
            }
        world_get(w0);

        cur_log = &log_c; log_c.n = 0; log_c.h = 0;
        long long vc = run(f, false, a);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; log_r.h = 0;
        long long vr = run(f, true, a);
        world_get(wr);

        calls[f]++;
        bool same_log = log_c.n == log_r.n && log_c.h == log_r.h, same_world = true;
        size_t base = 0, bad = 0;
        const range *where = NULL;
        for (auto &r : ranges) {
            if (r.big && !with_big)
                continue;
            bool arrays = r.p == (void *)&a_v || r.p == (void *)&a_c || r.p == (void *)a_t;
            if (same_world && memcmp(wc + base, wr + base, r.n))
                for (size_t o = 0; o < r.n; o++) {
                    // Where the arrays of the last draw lay on each side's stack does not count, only their layout.
                    if (wc[base + o] == wr[base + o] || (arrays && o % sizeof(arr_t) >= offsetof(arr_t, p)))
                        continue;
                    same_world = false;
                    where = &r;
                    bad = o;
                    break;
                }
            base += r.n;
        }
        if (vc != vr || !same_log || !same_world) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && at < LOG_MAX - 1 && log_c.v[at] == log_r.v[at])
                    at++;
                printf("  differs: %s case %ld: result %llx / %llx, log %d / %d (first at %d: %llx / %llx), world %s +0x%x\n",
                       fn_names[f], cs, vc, vr, log_c.n, log_r.n, at, (unsigned long long)log_c.v[at],
                       (unsigned long long)log_r.v[at], where ? where->name : "same", (unsigned)bad);
            }
            diffs[f]++;
            total++;
        }
    }
    printf("gl_backend difftest: %ld cases, seed %llu\n", cases, seed);
    for (int f = 0; f < GB_COUNT; f++)
        printf("  %-30s %8ld calls %8ld differences  (%llu Rust calls)\n", fn_names[f], calls[f], diffs[f], rs_gl_backend_counters[f]);
    printf("  events: packed levels %llu, levels without a converter %llu\n", rs_gl_backend_counters[GBE_PACKED],
           rs_gl_backend_counters[GBE_NO_CONVERTER]);
    printf("gl_backend difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
#endif
