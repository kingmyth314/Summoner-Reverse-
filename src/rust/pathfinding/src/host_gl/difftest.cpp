// The driver of tools/rust-host_gl-difftest.mjs (round 14 stage 2, gl2, 2026-12-22; src/rust/notes/gl_host.md): the real C++
// shims (modern/gl_shims.cpp with RUST_HOST_GL: cpp_gl_shim_* and the pre/post hooks, the C++ GlTrace writer and the recorder)
// and the Rust shims (host_gl.rs, the public gl_shim_* and gr_opengl_set_pixel_format), drawing into a real OpenGL context
// of a hidden window. Each run picks [Debug] RustHost once; the tool compares the runs. Not original code.
//
//   difftest SEED FRAMES HOST FAULT OUT TRACE
//       FRAMES frames of random drawing (every entry point; every 7th frame also a check-mode record and replay), each
//       read back through gl_shim_glReadPixels and hashed; one line per frame into OUT (the pixels' hash, the queries'
//       answers, the replay's result). TRACE: GlTraceFile of the C++ writer. FAULT: [Debug] RustGlFault.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "modern/gl_shims.h"
#include "modern/modern.h"
// not in gl_min.h (OpenGL 1.1 values)
#define GL_FASTEST 0x1101
#define GL_LESS 0x0201
#define GL_TRIANGLE_STRIP 0x0005
#define GL_VENDOR 0x1F00
#define GL_VIEWPORT 0x0BA2
#define GL_COLOR_BUFFER_BIT 0x00004000
#define GL_REPLACE 0x1E01
#define GL_NEAREST 0x2600
#define GL_CULL_FACE 0x0B44

// ---- the stand-ins ------------------------------------------------------------------------------------------------------
static int k_fault;
static char k_file[MAX_PATH], k_dir[MAX_PATH];

int exp_repro_frame, exp_repro_epochs;
int gl_pixel_format;
gl_active_texture_proc gl_active_texture_arb, gl_client_active_texture_arb;
bool modern_host() { return true; }
int modern_ini_int(const char *section, const char *key, int def)
{
    if (strcmp(section, "Debug"))
        return def;
    if (!strcmp(key, "GlTrace"))
        return 1;
    if (!strcmp(key, "RustGlFault"))
        return k_fault;
    return def;
}
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    const char *v = !strcmp(section, "Debug") && !strcmp(key, "GlTraceFile") ? k_file : def;
    _snprintf(out, size, "%s", v);
    out[size - 1] = 0;
}
const char *modern_dir() { return k_dir; }
void modern_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    vfprintf(stderr, fmt, ap);
    va_end(ap);
    fputc('\n', stderr);
}
// Round 15 (harness_r15.md): the Rust GlTrace writer too, by HOST_GL_TRACES (0, 1, 2 as [Debug] RustTraces).
extern "C" int modern_rust_traces() { const char *e = getenv("HOST_GL_TRACES"); return e ? atoi(e) : 0; }
// display.cpp's three, as they are without a scaled window: the call itself
void modern_gl_viewport(int x, int y, int w, int h) { glViewport(x, y, w, h); }
void modern_gl_read_pixels(int x, int y, int w, int h, unsigned format, unsigned type, void *data) { glReadPixels(x, y, w, h, format, type, data); }
int WINAPI modern_choose_pixel_format(HDC dc, const PIXELFORMATDESCRIPTOR *pfd) { return ChoosePixelFormat(dc, pfd); }
int gr_opengl_set_pixel_format(HDC hdc);      // the Rust's (host_gl.rs), RustHost=0: cpp_gr_opengl_set_pixel_format below
int cpp_gr_opengl_set_pixel_format(HDC hdc)   // vsdk/gr_opengl.cpp's body, copied (that unit is not linked here)
{
    PIXELFORMATDESCRIPTOR pfd;
    memset(&pfd, 0, sizeof(pfd));
    pfd.nSize = sizeof(pfd);
    pfd.nVersion = 1;
    pfd.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
    pfd.iPixelType = PFD_TYPE_RGBA;
    pfd.cColorBits = 16;
    pfd.cDepthBits = 16;
    gl_pixel_format = modern_choose_pixel_format(hdc, &pfd);
    if (!gl_pixel_format)
        return 0;
    return SetPixelFormat(hdc, gl_pixel_format, &pfd) != FALSE;
}
extern "C" void rs_host_gl_test_set_host(int host);
extern "C" unsigned gl_shim_clears;      // modern/gl_shims.cpp (counted by the shim of either host)

// ---- random -------------------------------------------------------------------------------------------------------------
static unsigned long long rs = 1;
static unsigned rnd()
{
    rs ^= rs << 13;
    rs ^= rs >> 7;
    rs ^= rs << 17;
    return (unsigned)(rs >> 16);
}
static int rn(int n) { return n > 0 ? (int)(rnd() % (unsigned)n) : 0; }
static bool one_in(int n) { return rn(n) == 0; }
static float r01() { return (float)rn(1001) / 1000.0f; }

static unsigned long long fnv(unsigned long long h, const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 1099511628211ull;
    return h;
}

// ---- the drawing --------------------------------------------------------------------------------------------------------
#define W 128
#define H 96
#define NV 64
static float vtx[NV][3], tc[NV][2];
static unsigned char col[NV][4], tex[64 * 64 * 4];
static unsigned long long answers;      // what the queries gave back this frame
static int pushes;

static void fill_arrays()
{
    for (int i = 0; i < NV; i++) {
        vtx[i][0] = (float)rn(W + 20) - 10;
        vtx[i][1] = (float)rn(H + 20) - 10;
        vtx[i][2] = r01() * 1.8f - 0.9f;
        tc[i][0] = r01() * 2;
        tc[i][1] = r01() * 2;
        for (int k = 0; k < 4; k++)
            col[i][k] = (unsigned char)rnd();
    }
}

static void upload(bool sub)
{
    int s = one_in(2) ? 16 : 8, align = one_in(3) ? 1 : 4;
    for (int i = 0; i < s * s * 4 + 8; i++)
        tex[i] = (unsigned char)rnd();
    gl_shim_glPixelStorei(GL_UNPACK_ALIGNMENT, align);
    if (sub)
        gl_shim_glTexSubImage2D(GL_TEXTURE_2D, 0, rn(8), rn(8), s / 2, s / 2, one_in(3) ? GL_RGB : GL_RGBA, GL_UNSIGNED_BYTE, tex);
    else
        gl_shim_glTexImage2D(GL_TEXTURE_2D, 0, one_in(3) ? GL_RGB : GL_RGBA, s, s, 0, one_in(3) ? GL_RGB : GL_RGBA, GL_UNSIGNED_BYTE, tex);
    gl_shim_glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
}

static void arrays_on(bool texcoords)
{
    gl_shim_glVertexPointer(3, GL_FLOAT, 0, vtx);
    gl_shim_glColorPointer(4, GL_UNSIGNED_BYTE, 0, col);
    gl_shim_glTexCoordPointer(2, GL_FLOAT, 0, tc);
    gl_shim_glEnableClientState(GL_VERTEX_ARRAY);
    gl_shim_glEnableClientState(GL_COLOR_ARRAY);
    if (texcoords)
        gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY);
    else
        gl_shim_glDisableClientState(GL_TEXTURE_COORD_ARRAY);
}

static void one_op()
{
    static const GLenum caps[] = { GL_BLEND, GL_TEXTURE_2D, GL_DEPTH_TEST, GL_ALPHA_TEST, GL_FOG, GL_CULL_FACE, GL_TEXTURE_2D, GL_BLEND };
    static const GLenum blends[][2] = { { GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA }, { GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA },
        { GL_ONE, GL_ONE }, { GL_DST_COLOR, GL_ZERO }, { GL_ONE, GL_ONE_MINUS_SRC_ALPHA }, { GL_SRC_ALPHA, GL_ONE } };
    static const GLint envs[] = { GL_MODULATE, GL_MODULATE, GL_REPLACE, GL_DECAL };
    switch (rn(24)) {
    case 0: case 1: gl_shim_glEnable(caps[rn(8)]); break;
    case 2: gl_shim_glDisable(caps[rn(8)]); break;
    case 3: { int b = rn(6); gl_shim_glBlendFunc(blends[b][0], blends[b][1]); break; }
    case 4: gl_shim_glDepthFunc(one_in(2) ? GL_LEQUAL : GL_LESS); gl_shim_glDepthMask((GLboolean)rn(2)); break;
    case 5: gl_shim_glAlphaFunc(GL_GREATER, r01()); gl_shim_glCullFace(one_in(2) ? GL_BACK : GL_FRONT); break;
    case 6: {
        GLfloat c[4] = { r01(), r01(), r01(), r01() };
        gl_shim_glFogi(GL_FOG_MODE, GL_LINEAR);
        gl_shim_glFogf(GL_FOG_START, r01() * 0.5f);
        gl_shim_glFogf(GL_FOG_END, 0.5f + r01());
        gl_shim_glFogfv(GL_FOG_COLOR, c);
        gl_shim_glHint(GL_FOG_HINT, one_in(2) ? GL_NICEST : GL_FASTEST);
        break;
    }
    case 7: case 8:
        gl_shim_glBindTexture(GL_TEXTURE_2D, 1 + rn(6));
        if (one_in(2)) {
            gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, one_in(2) ? GL_LINEAR : GL_NEAREST);
            gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, one_in(3) ? GL_NEAREST : GL_LINEAR);
            gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, one_in(2) ? GL_REPEAT : GL_CLAMP);
        }
        if (one_in(2))
            upload(one_in(3));
        break;
    case 9: gl_shim_glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, envs[rn(4)]); break;
    case 10: if (one_in(4)) { GLuint d[2] = { (GLuint)(1 + rn(6)), (GLuint)(1 + rn(6)) }; gl_shim_glDeleteTextures(2, d); } break;
    case 11: case 12: case 13: {                // arrays
        arrays_on(!one_in(4));
        int first = rn(NV - 3), n = 3 * (1 + rn((NV - first) / 3));
        gl_shim_glDrawArrays(one_in(4) ? GL_TRIANGLE_STRIP : GL_TRIANGLES, first, n);
        break;
    }
    case 14: case 15: {
        unsigned short idx[48];
        int n = 3 * (1 + rn(16));
        for (int k = 0; k < n; k++)
            idx[k] = (unsigned short)rn(NV);
        arrays_on(!one_in(4));
        gl_shim_glDrawElements(GL_TRIANGLES, n, GL_UNSIGNED_SHORT, idx);
        break;
    }
    case 16: {                                  // the array elements one by one
        arrays_on(true);
        gl_shim_glBegin(GL_TRIANGLES);
        for (int k = 0; k < 6; k++)
            gl_shim_glArrayElement(rn(NV));
        gl_shim_glEnd();
        break;
    }
    case 17: {                                  // immediate mode, as the game's lines
        gl_shim_glBegin(one_in(2) ? GL_LINE_STRIP : GL_TRIANGLES);
        for (int k = 0; k < 6; k++) {
            if (one_in(2))
                gl_shim_glColor4ub((GLubyte)rnd(), (GLubyte)rnd(), (GLubyte)rnd(), (GLubyte)rnd());
            else
                gl_shim_glColor4ubv(col[rn(NV)]);
            if (one_in(2))
                gl_shim_glVertex2i(rn(W), rn(H));
            else
                gl_shim_glVertex3f((float)rn(W), (float)rn(H), r01() - 0.5f);
        }
        gl_shim_glEnd();
        break;
    }
    case 18: gl_shim_glColor4ub((GLubyte)rnd(), (GLubyte)rnd(), (GLubyte)rnd(), 255); gl_shim_glRecti(rn(W), rn(H), rn(W), rn(H)); break;
    case 19:                                    // the second unit
        if (gl_active_texture_arb && gl_client_active_texture_arb) {
            gl_shim_gl_active_texture_arb(GL_TEXTURE1_ARB);
            gl_shim_gl_client_active_texture_arb(GL_TEXTURE1_ARB);
            if (one_in(2)) {
                gl_shim_glEnable(GL_TEXTURE_2D);
                gl_shim_glBindTexture(GL_TEXTURE_2D, 1 + rn(6));
                gl_shim_glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
                gl_shim_glTexCoordPointer(2, GL_FLOAT, 0, tc);
                gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY);
            } else {
                gl_shim_glDisable(GL_TEXTURE_2D);
                gl_shim_glDisableClientState(GL_TEXTURE_COORD_ARRAY);
            }
            gl_shim_gl_active_texture_arb(GL_TEXTURE0_ARB);
            gl_shim_gl_client_active_texture_arb(GL_TEXTURE0_ARB);
        }
        break;
    case 20: { GLint v[4] = { 0, 0, 0, 0 }; gl_shim_glGetIntegerv(one_in(2) ? GL_VIEWPORT : GL_MAX_TEXTURE_SIZE, v); answers = fnv(answers, v, sizeof v); break; }
    case 21: { const GLubyte *s = gl_shim_glGetString(one_in(2) ? GL_VENDOR : GL_VERSION); answers = fnv(answers, s, s ? strlen((const char *)s) : 0); break; }
    case 22: if (pushes < 20 && one_in(3)) { gl_shim_glPushMatrix(); pushes++; } break;   // no pop shim: the stack only grows
    default: gl_shim_glDepthRange(r01() * 0.2f, 0.8f + r01() * 0.2f); break;
    }
}

static unsigned long long read_back(int *lit)
{
    static unsigned char px[W * H * 4];
    gl_shim_glFinish();
    gl_shim_glReadBuffer(GL_BACK);
    memset(px, 0, sizeof px);
    gl_shim_glReadPixels(0, 0, W, H, GL_RGBA, GL_UNSIGNED_BYTE, px);
    int n = 0;
    for (int i = 0; i < W * H; i++)
        n += (px[i * 4] | px[i * 4 + 1] | px[i * 4 + 2]) != 0;
    *lit = n;
    return fnv(1469598103934665603ull, px, sizeof px);
}

static void frame_start()
{
    gl_shim_glViewport(0, 0, W, H);
    gl_shim_glMatrixMode(GL_PROJECTION);
    gl_shim_glLoadIdentity();
    gl_shim_glOrtho(0, W, 0, H, -1, 1);
    gl_shim_glMatrixMode(GL_MODELVIEW);
    gl_shim_glLoadIdentity();
    gl_shim_glClearDepth(1.0);
    gl_shim_glDepthMask(1);
    gl_shim_glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
}

static LRESULT CALLBACK wndproc(HWND h, UINT m, WPARAM w, LPARAM l) { return DefWindowProcA(h, m, w, l); }

int main(int argc, char **argv)
{
    if (argc < 7) {
        fprintf(stderr, "usage: difftest SEED FRAMES HOST FAULT OUT TRACE\n");
        return 2;
    }
    unsigned seed = (unsigned)atoi(argv[1]);
    int frames = atoi(argv[2]), host = atoi(argv[3]);
    k_fault = atoi(argv[4]);
    _snprintf(k_file, sizeof k_file, "%s", argv[6]);
    GetCurrentDirectoryA(sizeof k_dir, k_dir);
    rs_host_gl_test_set_host(host);

    WNDCLASSA wc = {};
    wc.style = CS_OWNDC;
    wc.lpfnWndProc = wndproc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "host_gl_difftest";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "host_gl difftest", WS_POPUP, 0, 0, W, H, NULL, NULL, wc.hInstance, NULL);
    HDC dc = hwnd ? GetDC(hwnd) : NULL;
    if (!dc || !gr_opengl_set_pixel_format(dc)) {
        fprintf(stderr, "no pixel format\n");
        return 3;
    }
    HGLRC rc = wglCreateContext(dc);
    if (!rc || !wglMakeCurrent(dc, rc)) {
        fprintf(stderr, "no OpenGL context\n");
        return 3;
    }
    gl_active_texture_arb = (gl_active_texture_proc)wglGetProcAddress("glActiveTextureARB");
    gl_client_active_texture_arb = (gl_active_texture_proc)wglGetProcAddress("glClientActiveTextureARB");
    FILE *out = fopen(argv[5], "w");
    if (!out)
        return 4;
    fprintf(out, "pixel format %d, multitexture %d\n", gl_pixel_format, gl_active_texture_arb != NULL);

    rs = 0x2545f4914f6cdd1dull ^ ((unsigned long long)seed << 20) ^ seed;
    exp_repro_epochs = 1;
    int replays = 0, replay_bad = 0;
    for (int f = 1; f <= frames; f++) {
        exp_repro_frame = f;
        answers = 1469598103934665603ull;
        if (one_in(5))
            fill_arrays();
        frame_start();
        int ops = 20 + rn(60);
        for (int k = 0; k < ops; k++)
            one_op();
        if (f % 7 == 0) {
            // check mode: the block once recorded (made), then replayed (not made: the pixels must not change), as a drawing
            // module's comparison does; the replay's differences must be 0
            unsigned long long keep = rs;
            int keep_pushes = pushes;
#ifdef RUST_GL_TRACE_RETIRED         // no recorder: the block made once, nothing replayed
#define gl_shim_rec_begin() ((void)0)
#define gl_shim_rec_end() ((void)0)
#define gl_shim_replay_begin() ((void)0)
#define gl_shim_replay_end(why, cap) (0)
#define REPLAY_OPS 0
#else
#define REPLAY_OPS 12
#endif
            gl_shim_rec_begin();
            for (int k = 0; k < 12; k++)
                one_op();
            gl_shim_rec_end();
            int lit0, lit1;
            unsigned long long before = read_back(&lit0);
            unsigned long long after_rs = rs;
            rs = keep;
            int after_pushes = pushes;
            pushes = keep_pushes;
            gl_shim_replay_begin();
            for (int k = 0; k < REPLAY_OPS; k++)
                one_op();
            char why[400];
            int d = gl_shim_replay_end(why, sizeof why);
            rs = after_rs;
            pushes = after_pushes;
            unsigned long long after = read_back(&lit1);
            replays++;
            if (d || before != after)
                replay_bad++;
            fprintf(out, "R %d diffs %d %s %s\n", f, d, before == after ? "unchanged" : "CHANGED", d ? why : "");
        }
        int lit;
        unsigned long long h = read_back(&lit);
        fprintf(out, "F %d pix %016llx lit %d answers %016llx clears %u\n", f, h, lit, answers, gl_shim_clears);
        gl_trace_frame();
    }
    fclose(out);
    printf("%d frames, %d replays, %d replays wrong\n", frames, replays, replay_bad);
    wglMakeCurrent(NULL, NULL);
    wglDeleteContext(rc);
    ReleaseDC(hwnd, dc);
    DestroyWindow(hwnd);
    return replay_bad ? 1 : 0;
}
