// The driver of tools/rust-gl_trace-difftest.mjs (round 14 stage 1, 2026-12-22; src/rust/notes/gl_trace.md): the real C++
// shims and GlTrace writer (modern/gl_shims.cpp, built with RUST_GL_TRACE) and the Rust writer (gl_trace.rs) on random calls,
// with stand-ins for the host. Each writer writes its own file; the tool compares them byte for byte. Not original code.
//
//   difftest fmt N SEED                          the Rust %g / %.9g against the C runtime's _snprintf on N doubles
//   difftest trace SEED FRAMES RUSTTRACES FAULT LAST DUMPFROM DUMPTO FILE
//       the calls of FRAMES frames; [Debug] keys from the arguments (FILE: GlTraceFile, relative to the exe's folder or
//       absolute). OpenGL itself is opengl32.dll with no context: every call is a no-op.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <math.h>
#include "modern/gl_shims.h"
#include "modern/modern.h"

// ---- the stand-ins ------------------------------------------------------------------------------------------------------
static int k_rust_traces, k_fault, k_last, k_from, k_to;
static char k_file[MAX_PATH], k_dir[MAX_PATH];

int exp_repro_frame, exp_repro_epochs;
bool modern_host() { return true; }
int modern_ini_int(const char *section, const char *key, int def)
{
    if (strcmp(section, "Debug"))
        return def;
    if (!strcmp(key, "GlTrace"))
        return 1;
    if (!strcmp(key, "GlTraceLast"))
        return k_last;
    if (!strcmp(key, "GlTraceDumpFrom"))
        return k_from;
    if (!strcmp(key, "GlTraceDumpTo"))
        return k_to;
    if (!strcmp(key, "RustGlTraceFault"))
        return k_fault;
    if (!strcmp(key, "RustTraces"))
        return k_rust_traces;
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
extern "C" int modern_rust_traces() { return k_rust_traces; }
void modern_gl_viewport(int, int, int, int) {}
void modern_gl_read_pixels(int, int, int w, int h, unsigned, unsigned, void *data)
{
    if (data && w > 0 && h > 0)
        memset(data, 0x5a, (size_t)w * h);      // a stand-in answer (only the recorder notes it)
}
static void APIENTRY no_unit(GLenum) {}
gl_active_texture_proc gl_active_texture_arb = no_unit, gl_client_active_texture_arb = no_unit;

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
static float rf()
{
    switch (rn(8)) {
    case 0: { unsigned b = rnd() ^ (rnd() << 16); float f; memcpy(&f, &b, 4); return f; }    // any bits: NaN, inf, denormals
    case 1: return (float)rn(2000) - 1000;
    case 2: return (float)rn(64) / 8.0f;
    default: return ((float)rnd() / 65536.0f - 32768.0f) / (float)(1 + rn(1000));
    }
}
static double rd()
{
    switch (rn(6)) {
    case 0: { unsigned long long b = ((unsigned long long)rnd() << 48) ^ ((unsigned long long)rnd() << 24) ^ rnd(); double d;
              memcpy(&d, &b, 8); return d; }
    case 1: return (double)rn(4096) / 16.0;
    default: return (double)rf();
    }
}

// ---- the formatter test -------------------------------------------------------------------------------------------------
extern "C" int rs_gl_trace_test_g(double v, int prec, char *out, int cap);
static int test_fmt(int n, unsigned seed)
{
    rs = 0x9e3779b97f4a7c15ull ^ seed;
    int bad = 0;
    static const double fixed[] = { 0.0, -0.0, 1.0, 0.5, 0.125, 2.5, 1e-5, 1e-4, 9.99999999e-5, 0.000123456789, 123456789.0,
        1234567890.0, 999999999.5, 9999999995.0, 12345678.25, 1e100, 1e-300, 4.9e-324, 1.7976931348623157e308, 100000.0,
        999999.5, 1000000.0, 0.1, 0.2, 0.3, 3.0e38, 1.17549435e-38, -1234.5, 65535.0 };
    unsigned long long nans[] = { 0x7ff8000000000000ull, 0xfff8000000000000ull, 0x7ff0000000000001ull, 0xfff0000000000001ull,
        0x7ff8000000000001ull, 0xfff8000000000001ull, 0x7ff0000000000000ull, 0xfff0000000000000ull, 0x7ff4000000000000ull };
    int total = 0;
    for (int i = 0; i < n + 40; i++) {
        double v;
        if (i < (int)(sizeof fixed / sizeof *fixed))
            v = fixed[i];
        else if (i < (int)(sizeof fixed / sizeof *fixed) + 9)
            memcpy(&v, &nans[i - sizeof fixed / sizeof *fixed], 8);
        else if (i % 4 == 0) {
            int k = rn(40) - 20;                 // ties and edges: m * 2^k and decimal neighbours
            v = ldexp((double)(rn(1 << 20)), k);
        } else
            v = rd();
        for (int p = 0; p < 2; p++) {
            int prec = p ? 9 : 6;
            char a[400], b[400];
            int na = _snprintf(a, sizeof a, prec == 9 ? "%.9g" : "%g", v);
            a[sizeof a - 1] = 0;
            int nb = rs_gl_trace_test_g(v, prec, b, sizeof b);
            total++;
            if (na != nb || strcmp(a, b)) {
                if (bad++ < 20) {
                    unsigned long long bits;
                    memcpy(&bits, &v, 8);
                    printf("fmt differs: %016llx prec %d: C \"%s\", Rust \"%s\"\n", bits, prec, a, b);
                }
            }
        }
    }
    printf("fmt: %d differences in %d numbers\n", bad, total);
    return bad ? 1 : 0;
}

// ---- the trace test -----------------------------------------------------------------------------------------------------
static unsigned char pixels[1 << 20];
static unsigned char arrays[4][8192];
static GLuint some_names[64];

static unsigned pick(const unsigned *v, int n) { return v[rn(n)]; }
static GLuint tex_name()
{
    if (one_in(30))
        return (GLuint)rn(6000);                // growth of the table
    return some_names[rn(64)];
}

static void one_call()
{
    static const unsigned prims[] = { 4, 5, 6, 7, 1 }, caps[] = { 0x0DE1, 0x0DE1, 0x0B60, 0x0BE2, 0x0B71, 0x0BC0, 0x0B44 },
        arrays_e[] = { 0x8074, 0x8076, 0x8078, 0x8078, 0x8075 }, types[] = { 0x1406, 0x1406, 0x1401, 0x1402, 0x1403 },
        fmts[] = { 0x1907, 0x1908, 0x1908, 0x1906, 0x80E1 }, ptypes[] = { 0x1401, 0x1401, 0x8033, 0x8034, 0x8363 },
        units[] = { 0x84C0, 0x84C1, 0x84C0, 0x84C2 }, fogp[] = { 0x0B66, 0x0B66, 0x0B62, 0x0B63, 0x0B64, 0x0B65 };
    switch (rn(48)) {
    case 0: gl_shim_glAlphaFunc(0x0204 + rn(8), rf()); break;
    case 1: gl_shim_glArrayElement(rn(60)); break;
    case 2: gl_shim_glBegin(pick(prims, 5)); break;
    case 3: case 40: case 41: gl_shim_glBindTexture(0x0DE1, tex_name()); break;
    case 4: gl_shim_glBlendFunc(rn(0x308), rn(0x308)); break;
    case 5: gl_shim_glClear(rnd()); break;
    case 6: gl_shim_glClearDepth(rd()); break;
    case 7: gl_shim_glColor4ub(rnd(), rnd(), rnd(), rnd()); break;
    case 8: { GLubyte c[4] = { (GLubyte)rnd(), (GLubyte)rnd(), (GLubyte)rnd(), (GLubyte)rnd() }; gl_shim_glColor4ubv(c); break; }
    case 9: case 10: case 11: case 42: {
        int which = rn(3), size = 2 + rn(3);
        unsigned type = pick(types, 5);
        int el = size * (type == 0x1406 ? 4 : type == 0x1401 ? 1 : 2);
        int stride = one_in(2) ? 0 : el + rn(13);
        const void *p = one_in(20) ? NULL : arrays[which + (which == 2 ? rn(2) : 0)] + rn(16);
        if (which == 0) gl_shim_glVertexPointer(size, type, stride, p);
        else if (which == 1) gl_shim_glColorPointer(size, type, stride, p);
        else gl_shim_glTexCoordPointer(size, type, stride, p);
        break;
    }
    case 12: gl_shim_glCullFace(0x0404 + rn(3)); break;
    case 13: { GLuint d[4]; int n = 1 + rn(4); for (int k = 0; k < n; k++) d[k] = tex_name(); gl_shim_glDeleteTextures(n, d); break; }
    case 14: gl_shim_glDepthFunc(0x0200 + rn(8)); break;
    case 15: gl_shim_glDepthMask((GLboolean)rn(2)); break;
    case 16: gl_shim_glDepthRange(rd(), rd()); break;
    case 17: case 43: gl_shim_glDisable(pick(caps, 7)); break;
    case 18: case 44: gl_shim_glEnable(pick(caps, 7)); break;
    case 19: gl_shim_glDisableClientState(pick(arrays_e, 5)); break;
    case 20: case 45: gl_shim_glEnableClientState(pick(arrays_e, 5)); break;
    case 21: case 46: gl_shim_glDrawArrays(pick(prims, 5), rn(20), rn(40)); break;
    case 22: case 47: {
        unsigned short idx[64];
        int n = rn(64);
        for (int k = 0; k < n; k++) idx[k] = (unsigned short)rn(64);
        unsigned type = one_in(8) ? 0x1401 : 0x1403;
        gl_shim_glDrawElements(pick(prims, 5), n, type, one_in(20) ? NULL : idx);
        break;
    }
    case 23: gl_shim_glEnd(); break;
    case 24: gl_shim_glFinish(); break;
    case 25: gl_shim_glFogf(pick(fogp, 6), rf()); break;
    case 26: { GLfloat f[4] = { rf(), rf(), rf(), rf() }; gl_shim_glFogfv(pick(fogp, 6), f); break; }
    case 27: gl_shim_glFogi(pick(fogp, 6), rn(0x2602)); break;
    case 28: { GLint v[4] = { 0, 0, 0, 0 }; gl_shim_glGetIntegerv(one_in(2) ? 0x0BA2 : 0x0D33, v); break; }
    case 29: gl_shim_glHint(0x0C50 + rn(4), 0x1100 + rn(3)); break;
    case 30: if (one_in(2)) gl_shim_glLoadIdentity(); else gl_shim_glMatrixMode(0x1700 + rn(3)); break;
    case 31: gl_shim_glOrtho(rd(), rd(), rd(), rd(), rd(), rd()); break;
    case 32: gl_shim_glPixelStorei(one_in(4) ? 0x0D05 : 0x0CF5, rn(10) - 1); break;
    case 33: if (one_in(2)) gl_shim_glPushMatrix(); else gl_shim_glReadBuffer(0x0404 + rn(3)); break;
    case 34: { static unsigned char out[64 * 64 * 4 + 64]; gl_shim_glReadPixels(rn(100), rn(100), rn(64), rn(64), 0x1908, 0x1401, out); break; }
    case 35: gl_shim_glRecti(rn(800) - 100, rn(600), rn(800), rn(600)); break;
    case 36: if (one_in(2)) gl_shim_glTexEnvi(0x2300, 0x2200, 0x2100 + rn(8)); else gl_shim_glTexParameteri(0x0DE1, 0x2800 + rn(4), 0x2600 + rn(4)); break;
    case 37: case 38: {
        int w = rn(41), h = rn(41) - 1, level = one_in(2) ? 0 : rn(4), x = one_in(2) ? 0 : rn(32), y = one_in(2) ? 0 : rn(32);
        const void *p = one_in(15) ? NULL : pixels + rn(4096);
        if (rn(2)) gl_shim_glTexImage2D(0x0DE1, level, pick(fmts, 5), w, h, 0, pick(fmts, 5), pick(ptypes, 5), p);
        else gl_shim_glTexSubImage2D(0x0DE1, level, x, y, w, h, pick(fmts, 5), pick(ptypes, 5), p);
        break;
    }
    case 39:
        switch (rn(5)) {
        case 0: gl_shim_glVertex2i(rn(1000), rn(1000)); break;
        case 1: gl_shim_glVertex3f(rf(), rf(), rf()); break;
        case 2: gl_shim_glViewport(rn(100), rn(100), rn(1000), rn(1000)); break;
        case 3: gl_shim_gl_active_texture_arb(pick(units, 4)); break;
        default: gl_shim_gl_client_active_texture_arb(pick(units, 4)); break;
        }
        break;
    }
    if (one_in(200))
        gl_shim_glGetString(0x1F00 + rn(4));
}

static int test_trace(unsigned seed, int frames)
{
    rs = 0x2545f4914f6cdd1dull ^ ((unsigned long long)seed << 20) ^ seed;
    for (size_t k = 0; k < sizeof pixels; k++)
        pixels[k] = (unsigned char)rnd();
    for (int a = 0; a < 4; a++)
        for (size_t k = 0; k < sizeof arrays[a]; k += 4) {
            float f = rf();
            memcpy(arrays[a] + k, &f, 4);
        }
    for (int k = 0; k < 64; k++)
        some_names[k] = 1 + rn(k < 48 ? 300 : 2000);
    int compared = 0;
    for (int f = 0; f < frames; f++) {
        if (exp_repro_epochs == 0 ? f == 20 : one_in(700)) {        // a save load: a new epoch
            exp_repro_epochs++;
            exp_repro_frame = 0;
        }
        int n = rn(80);
        for (int c = 0; c < n; c++) {
            if (one_in(150)) {                  // a check-mode comparison: the C++ side recorded, the Rust side replayed
                unsigned long long keep = rs;
                int k = 1 + rn(30);
                gl_shim_rec_begin();
                for (int i = 0; i < k; i++)
                    one_call();
                gl_shim_rec_end();
                rs = keep;
                gl_shim_replay_begin();
                bool susp = one_in(3);
                for (int i = 0; i < k; i++) {
                    if (susp && i == k / 2)
                        gl_shim_suspend();      // made, not compared
                    one_call();
                }
                if (susp)
                    gl_shim_resume();
                char why[200];
                gl_shim_replay_end(why, sizeof why);
                compared++;
            } else
                one_call();
        }
        gl_trace_frame();
        exp_repro_frame++;
    }
    printf("trace: %d frames, %d comparisons, epochs %d\n", frames, compared, exp_repro_epochs);
    return 0;
}

int main(int argc, char **argv)
{
    if (argc >= 4 && !strcmp(argv[1], "fmt"))
        return test_fmt(atoi(argv[2]), (unsigned)atoi(argv[3]));
    if (argc >= 10 && !strcmp(argv[1], "trace")) {
        k_rust_traces = atoi(argv[4]);
        k_fault = atoi(argv[5]);
        k_last = atoi(argv[6]);
        k_from = atoi(argv[7]);
        k_to = atoi(argv[8]);
        _snprintf(k_file, sizeof k_file, "%s", argv[9]);
        GetModuleFileNameA(NULL, k_dir, sizeof k_dir);
        char *s = strrchr(k_dir, '\\');
        if (s)
            *s = 0;
        return test_trace((unsigned)atoi(argv[2]), atoi(argv[3]));
    }
    fprintf(stderr, "usage: difftest fmt N SEED | trace SEED FRAMES RUSTTRACES FAULT LAST DUMPFROM DUMPTO FILE\n");
    return 2;
}
