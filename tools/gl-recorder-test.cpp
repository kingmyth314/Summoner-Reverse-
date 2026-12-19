// The recorder of modern/gl_shims.cpp out of the game (round 11, 2026-12-19): tools/gl-recorder-test.mjs builds and runs it. Exit
// code 0 when every case gives the differences it should and nothing is made in a replay.
#include <stdio.h>
#include <math.h>
#include <string.h>
#include <windows.h>
#include "modern/gl_shims.h"
static int calls;
gl_active_texture_proc gl_active_texture_arb = [](GLenum) { calls++; }, gl_client_active_texture_arb = [](GLenum) { calls++; };
int exp_repro_frame, exp_repro_epochs;
bool modern_host() { return false; }
int modern_ini_int(const char *, const char *, int d) { return d; }
void modern_ini_str(const char *, const char *, const char *d, char *o, int) { strcpy(o, d); }
const char *modern_dir() { return "."; }
void modern_log(const char *, ...) {}
void modern_gl_viewport(int, int, int, int) { calls++; }
void modern_gl_read_pixels(int, int, int w, int h, unsigned, unsigned, void *p) { calls++; for (int i = 0; i < w * h * 4; i++) ((unsigned char *)p)[i] = (unsigned char)(i * 7 + 1); }
static int fails;
template <class A, class B> static void check(const char *what, int want, A cpp, B rs)
{
    char why[300]; int c0 = calls;
    gl_shim_rec_begin(); cpp(); gl_shim_rec_end();
    int made = calls - c0, n = gl_shim_rec_count(); c0 = calls;
    gl_shim_replay_begin(); rs(); int d = gl_shim_replay_end(why, sizeof why);
    bool ok = (want < 0 ? d > 0 : d == want) && calls == c0;
    if (!ok) fails++;
    printf("%s %s: %d calls (%d recorded), %d differences, %d made in the replay. %s\n", ok ? "ok  " : "FAIL", what, made, n, d, calls - c0, why);
}
int main()
{
    gl_shim_track();
    static float outer[8] = { 1, 2, 3, 4, 5, 6, 7, 8 };
    float a[6] = { 1, 2, 3, 4, 5, 6 }, b[6] = { 1, 2, 3, 4, 5, 6 }, c[6] = { 1, 2, 3, 4, 5, 7 };
    unsigned short ia[2] = { 0, 1 }, ib[2] = { 0, 1 };
    auto draw = [](const float *p, const unsigned short *ix) { gl_shim_glEnableClientState(GL_VERTEX_ARRAY); gl_shim_glVertexPointer(3, GL_FLOAT, 0, p); gl_shim_glDrawElements(GL_TRIANGLES, 2, GL_UNSIGNED_SHORT, ix); };
    check("same data at other addresses", 0, [&] { draw(a, ia); }, [&] { draw(b, ib); });
    check("one vertex value", 1, [&] { draw(a, ia); }, [&] { draw(c, ib); });
    a[5] = -NAN; b[5] = NAN; check("NaN against -NaN", 0, [&] { draw(a, ia); }, [&] { draw(b, ib); });
    gl_shim_glVertexPointer(3, GL_FLOAT, 0, outer);
    auto d1 = [] { gl_shim_glDrawArrays(GL_TRIANGLES, 0, 2); };
    check("arrays set before the comparison, changed by the C++ after its draw", 0, [&] { d1(); gl_shim_glVertexPointer(3, GL_FLOAT, 0, c); }, [&] { d1(); gl_shim_glVertexPointer(3, GL_FLOAT, 0, b); });
    check("after it the state is the C++'s", 0, d1, [&] { d1(); });
    check("left out", 1, [] { gl_shim_glEnable(1); gl_shim_glBlendFunc(1, 2); gl_shim_glEnd(); }, [] { gl_shim_glEnable(1); gl_shim_glEnd(); });
    check("left out at the end", 1, [] { gl_shim_glEnable(1); gl_shim_glEnd(); }, [] { gl_shim_glEnable(1); });
    check("extra", 1, [] { gl_shim_glEnable(1); gl_shim_glEnd(); }, [] { gl_shim_glEnable(1); gl_shim_glBlendFunc(1, 2); gl_shim_glEnd(); });
    check("another order", -1, [] { gl_shim_glEnable(1); gl_shim_glEnd(); }, [] { gl_shim_glEnd(); gl_shim_glEnable(1); });
    check("an argument", 1, [] { gl_shim_glDepthRange(0, 1); }, [] { gl_shim_glDepthRange(0, 0.5); });
    unsigned char px[2 * 4 * 2] = { 1, 2, 3 }, py[2 * 4 * 2] = { 1, 2, 3 }, pz[2 * 4 * 2] = { 1, 2, 4 };
    auto up = [](const void *p) { gl_shim_glTexImage2D(GL_TEXTURE_2D, 0, 4, 2, 2, 0, GL_RGBA, GL_UNSIGNED_BYTE, p); };
    check("upload, same pixels", 0, [&] { up(px); }, [&] { up(py); });
    check("upload, one byte", 1, [&] { up(px); }, [&] { up(pz); });
    unsigned char r1[16], r2[16]; memset(r2, 9, sizeof r2);
    check("read back", 0, [&] { gl_shim_glReadPixels(0, 0, 2, 2, GL_RGBA, GL_UNSIGNED_BYTE, r1); }, [&] { gl_shim_glReadPixels(0, 0, 2, 2, GL_RGBA, GL_UNSIGNED_BYTE, r2); });
    if (memcmp(r1, r2, 16)) { fails++; puts("FAIL the bytes read back"); }
    // untextured unit: coordinates not compared; textured: compared
    auto tc = [](const float *t, bool on) { if (on) gl_shim_glEnable(GL_TEXTURE_2D); else gl_shim_glDisable(GL_TEXTURE_2D); gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY); gl_shim_glTexCoordPointer(2, GL_FLOAT, 0, t); gl_shim_glDrawArrays(GL_TRIANGLES, 0, 2); };
    float t1[4] = { 1, 2, 3, 4 }, t2[4] = { 1, 2, 3, 5 };
    check("coordinates, unit off", 0, [&] { tc(t1, false); }, [&] { tc(t2, false); });
    check("coordinates, unit on", 1, [&] { tc(t1, true); }, [&] { tc(t2, true); });
    check("another texture bound", -1, [] { gl_shim_glBindTexture(GL_TEXTURE_2D, 5); }, [] { gl_shim_glBindTexture(GL_TEXTURE_2D, 6); });
    // suspend: the callee's calls are real, unrecorded, and its arrays are known to the replay; a comparison inside it
    check("suspended callee sets the arrays", 0, [&] { gl_shim_glEnable(1); gl_shim_suspend(); if (gl_shim_mode()) fails++;
            check("  inside", 1, [] { gl_shim_glEnable(7); }, [] { gl_shim_glEnable(8); });
            gl_shim_glVertexPointer(3, GL_FLOAT, 0, c); gl_shim_resume(); if (gl_shim_mode() != 1) fails++; d1(); }, [&] { gl_shim_glEnable(1); d1(); });
    check("nested begin only counts", 0, [] { gl_shim_glEnable(1); gl_shim_rec_begin(); gl_shim_glEnable(2); gl_shim_rec_end(); gl_shim_glEnable(3); },
          [] { gl_shim_glEnable(1); gl_shim_replay_begin(); gl_shim_glEnable(2); if (gl_shim_replay_end(NULL, 0)) fails++; gl_shim_glEnable(3); });
    GLuint del[2] = { 3, 4 }, del2[2] = { 3, 5 };
    check("textures deleted", 1, [&] { gl_shim_glDeleteTextures(2, del); }, [&] { gl_shim_glDeleteTextures(2, del2); });
    check("70,000 calls", 0, [] { for (int i = 0; i < 70000; i++) gl_shim_glEnable(i & 7); }, [] { for (int i = 0; i < 70000; i++) gl_shim_glEnable(i & 7); });
    gl_shim_rec_begin(); gl_shim_glEnable(1); gl_shim_rec_abandon(); if (gl_shim_mode() || gl_shim_rec_count()) { fails++; puts("FAIL abandon"); }
    printf("%d failed\n", fails);
    return fails != 0;
}
