// The driver of tools/rust-harness_r15-difftest.mjs (round 15, harness, 2026-12-23; src/rust/notes/harness_r15.md): rand / srand and
// their accessor, the save screen's clock, the alloc note, HostTrace, the DirectSound shims' handle table and the 51 sound hooks,
// the same random calls through the public names under every side. The real modern/repro.cpp (REPRO_HOST_ONLY), host_trace.cpp,
// ds_shims.cpp and sound_trace.cpp are the reference; the exe of --retired links none of them. The settings come from
// summonerfix.ini beside the exe (the alloc note reads it there by itself). Not original code.
//
//   difftest SEED COUNT      writes out\*.txt and agent\*.txt in the exe's folder
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "modern/modern.h"
#include "modern/repro_rand.h"
#include "modern/repro_time.h"
#include "modern/repro_alloc.h"
#include "modern/ds_shims.h"
#include "vsdk/os/memory.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"

// ---- the host and the repeatable runs' clock, stood in ----
int exp_repro_frame, exp_repro_epochs, exp_repro_virtual;
void (*exp_repro_tick_hook)(int);
static int g_clock_on, g_seconds;
int exp_repro_clock_on() { return g_clock_on; }
int exp_repro_timer_get(int scale) { return g_seconds * scale; }
static char g_dir[MAX_PATH], g_ini[MAX_PATH];
static FILE *g_log;
bool modern_host() { return true; }
int modern_ini_int(const char *s, const char *k, int d) { return (int)GetPrivateProfileIntA(s, k, d, g_ini); }
void modern_ini_str(const char *s, const char *k, const char *d, char *o, int n) { GetPrivateProfileStringA(s, k, d, o, n, g_ini); }
const char *modern_dir() { return g_dir; }
void modern_log(const char *fmt, ...)
{
    char l[1024];
    va_list a;
    va_start(a, fmt);
    vsnprintf(l, sizeof l, fmt, a);
    va_end(a);
    if (!strstr(l, "trace"))        // the writers' own start lines name their side
        fprintf(g_log, "%s\n", l);
}
extern "C" int modern_rust_traces() { return modern_ini_int("Debug", "RustTraces", 0); }
extern "C" int modern_rust_host() { return 1; }
extern "C" int tb_rust_traces()
{
#ifdef RUST_TRACES_B_RETIRED
    return 1;
#else
    return modern_rust_traces();
#endif
}

// ---- traces_b's glue, as far as sound.rs needs it ----
snd_sound sounds[SND_MAX_SOUNDS];
int ds_get_channel(int sig) { return sig * 7 % 32; }
extern "C" {
int tb_host() { return 1; }
int tb_ini_int(const char *s, const char *k, int d) { return modern_ini_int(s, k, d); }
void tb_ini_str(const char *s, const char *k, const char *d, char *o, int n) { modern_ini_str(s, k, d, o, n); }
const char *tb_dir() { return g_dir; }
void tb_log(const char *) {}
int tb_ds_get_channel(int sig) { return ds_get_channel(sig); }
long long tb_layout[256];
int tb_layout_count;
int rs_test_layout(int i, long long *out);
int rs_test_rand_log(int start, int i, unsigned *out);
void rs_tb_snd_frame();
// the rest of traces_b (its other writers), never called here
#define STUB(n) void n() { abort(); }
STUB(tb_exp_log) STUB(tb_exp_ini_int) STUB(tb_exp_ini_string) STUB(tb_os_seed_random) STUB(tb_key_flush)
STUB(tb_call_tick_hook) STUB(tb_call_epoch_hook)
float exp_repro_dt;
int exp_repro_ticker_base, exp_repro_realtime_base, exp_repro_unpaused_base;
#ifndef RUST_HARNESS_RETIRED
void rs_repro_host_side(int side);
int rs_repro_host_report(char *line, int cap);
extern unsigned (*const harness_rand_log)[3];
extern int *const harness_rand_log_n;
extern volatile DWORD *const harness_rand_log_tid;
#endif
void ds_host_handle_add(char kind, const void *h);
void ds_host_handle_remove(char kind, const void *h);
int ds_host_handle_id(char kind, const void *h);
int ds_host_line_begin(char *pre, int cap, int *npre, char *rpre, int rcap, int *nrpre);
}
#ifndef RUST_TRACES_B_RETIRED
void cpp_modern_sound_trace_frame();
#endif

// ---- random ----
static unsigned long long g_rng;
static unsigned rnd()
{
    g_rng ^= g_rng << 13;
    g_rng ^= g_rng >> 7;
    g_rng ^= g_rng << 17;
    return (unsigned)(g_rng >> 16);
}
static int ri(int n) { return (int)(rnd() % (unsigned)n); }
static float rf()
{
    switch (ri(6)) {
    case 0: return 0.0f;
    case 1: return (float)ri(1000) / 1000.0f;
    case 2: return -(float)ri(100000) / 7.0f;
    case 3: { unsigned v = rnd() * 65537u; float f; memcpy(&f, &v, 4); return f == f ? f : 1.5f; }
    default: return (float)ri(20000) / 3.0f;
    }
}
static FILE *out_file(const char *name)
{
    char p[MAX_PATH];
    snprintf(p, sizeof p, "%s\\out\\%s", g_dir, name);
    FILE *f = fopen(p, "w");
    if (!f)
        abort();
    return f;
}
static void on_thread(LPTHREAD_START_ROUTINE f, void *p)
{
    HANDLE h = CreateThread(NULL, 0, f, p, 0, NULL);
    WaitForSingleObject(h, INFINITE);
    CloseHandle(h);
}

// ---- rand ----
static int g_side;
struct rand_job { FILE *f; int n; unsigned long long rng; HANDLE go, ready; };
static void rand_calls(FILE *f, int n, unsigned long long &rng)
{
    for (int k = 0; k < n; k++) {
        rng = rng * 6364136223846793005ull + 1442695040888963407ull;
        unsigned op = (unsigned)(rng >> 40) % 40;
        SetLastError(4711 + k);
        if (op == 0) {
            srand((unsigned)(rng >> 20));
        } else if (op < 3) {
            repro_rand_state s;
            repro_rand_get(&s);
            int a = rand(), b = rand();
            repro_rand_set(&s);
            int c = rand();
            fprintf(f, "g %u %u %d %d %d\n", s.holdrand, s.calls, a, b, c);
            continue;
        } else {
            int v = rand();
            fprintf(f, "%d%s\n", v, GetLastError() == (DWORD)(4711 + k) ? "" : " LASTERROR");
        }
    }
}
static DWORD WINAPI rand_thread(void *p)
{
    rand_job *j = (rand_job *)p;
    rand_calls(j->f, j->n, j->rng);         // before the side is known
    SetEvent(j->ready);
    WaitForSingleObject(j->go, INFINITE);
    rand_calls(j->f, j->n, j->rng);         // and after
    return 0;
}
static __declspec(noinline) int rand_from(int k) { int v = rand(); return v + k; }
static void test_rand(unsigned seed, int count)
{
    FILE *f = out_file("rand.txt");
    enum { T = 4 };
    rand_job j[T];
    HANDLE h[T], go = CreateEventA(NULL, TRUE, FALSE, NULL);
    for (int k = 0; k < T; k++) {
        char n[32];
        snprintf(n, sizeof n, "rand-t%d.txt", k);
        j[k].f = out_file(n);
        j[k].n = count;
        j[k].rng = seed * 1000003ull + k;
        j[k].go = go;
        j[k].ready = CreateEventA(NULL, TRUE, FALSE, NULL);
        h[k] = CreateThread(NULL, 0, rand_thread, &j[k], 0, NULL);
    }
    for (int k = 0; k < T; k++)
        WaitForSingleObject(j[k].ready, INFINITE);
    unsigned long long rng = seed + 99;
    rand_calls(f, count, rng);
#ifndef RUST_HARNESS_RETIRED
    rs_repro_host_side(g_side);
#endif
    SetEvent(go);
    srand(seed);
    rand_calls(f, count, rng);
    for (int k = 0; k < T; k++) {
        WaitForSingleObject(h[k], INFINITE);
        fclose(j[k].f);
    }
    // the log of callers: under side 2 the two logs of the same calls (image offsets)
#ifndef RUST_HARNESS_RETIRED
    *harness_rand_log_tid = GetCurrentThreadId();
    rs_test_rand_log(1, 0, NULL);
    int s = 0;
    for (int k = 0; k < 300; k++)
        s += k & 1 ? rand_from(k) : rand();
    unsigned e[3];
    int n = rs_test_rand_log(0, 0, e), bad = 0, zero = 0;
    if (g_side == 2) {
        for (int k = 0; k < 256; k++) {
            rs_test_rand_log(0, k, e);
            bad += memcmp(e, harness_rand_log[k], sizeof e) != 0;
            zero += e[0] == 0;
        }
        rs_test_rand_log(0, 0, e);
        unsigned a = e[0];
        rs_test_rand_log(0, 1, e);
        printf("rand log: C++ %d calls, Rust %d, %d of 256 entries differ, %d empty, callers %s\n", *harness_rand_log_n, n, bad, zero,
               a != e[0] ? "told apart" : "ALIKE");
    }
    *harness_rand_log_tid = 0;
    (void)s;
#endif
    fclose(f);
}

// ---- the clock ----
static void test_clock(int count)
{
    FILE *f = out_file("clock.txt");
    for (int k = 0; k < count; k++) {
        g_clock_on = 1;
        g_seconds = ri(4) ? ri(100000) : -ri(1000);
        time_t t = 1, r = modern_repro_time(ri(2) ? &t : NULL);
        fprintf(f, "%lld %lld\n", (long long)r, (long long)t);
    }
    char p[MAX_PATH];
    snprintf(p, sizeof p, "%s\\out\\stamped.bin", g_dir);
    FILE *s = fopen(p, "wb");
    fputs("a line still in the buffer", s);
    g_seconds = 777;
    modern_repro_stamp(s);
    fclose(s);
    modern_repro_stamp(NULL);
    WIN32_FILE_ATTRIBUTE_DATA d;
    GetFileAttributesExA(p, GetFileExInfoStandard, &d);
    fprintf(f, "stamp %08lx%08lx size %lu\n", d.ftLastWriteTime.dwHighDateTime, d.ftLastWriteTime.dwLowDateTime, d.nFileSizeLow);
    g_clock_on = 0;
    FILE *keep = g_log;
    g_log = fopen("NUL", "w");              // the real clock's lines differ between runs
    long long a = (long long)time(NULL), b = (long long)modern_repro_time(NULL), c = (long long)time(NULL);
    fclose(g_log);
    g_log = keep;
    fprintf(f, "real clock %s\n", a <= b && b <= c ? "in order" : "WRONG");
    fclose(f);
}

// ---- the alloc note ----
static unsigned char g_block[4096];
static DWORD WINAPI alloc_other(void *) { MODERN_ALLOC_NOTE(0, 16, NULL, 0, g_block); return 0; }
static void test_alloc(int count)
{
    FILE *f = out_file("alloc.txt");
    Mempool pool;
    memset(&pool, 0, sizeof pool);
    static const char *const names[] = { "level pool", "", "sixteen chars ab", "x", "two  spaces" };
    exp_repro_epochs = 0;
    for (int k = 0; k < count; k++) {
        unsigned n = ri(3000) + 1;
        memset(g_block, 1, sizeof g_block);
        if (ri(50) == 0)
            exp_repro_epochs++;
        if (ri(40) == 0)
            on_thread(alloc_other, NULL);
        if (ri(2)) {
            memcpy(((char *)&pool) + 0x10, "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0", 16);
            const char *nm = names[ri(5)];
            memcpy(((char *)&pool) + 0x10, nm, strlen(nm));
            MODERN_ALLOC_NOTE(1, n, &pool, rnd(), g_block);
        } else {
            MODERN_ALLOC_NOTE(0, n, NULL, 0, ri(30) ? g_block : NULL);
        }
        unsigned h = 0;
        for (unsigned i = 0; i < sizeof g_block; i++)
            h = h * 31 + g_block[i];
        fprintf(f, "%u %08x\n", n, h);
    }
    fprintf(f, "hooks %d\n", modern_alloc_hooks);
    fclose(f);
}

// ---- HostTrace ----
static DWORD WINAPI trace_other(void *p) { modern_host_trace("from another thread %d", *(int *)p); return 0; }
static void test_host_trace(int count)
{
    modern_host_trace_init();
    FILE *f = out_file("host.txt");
    fprintf(f, "on %d hash %016llx\n", modern_host_trace_on(), modern_host_trace_hash("gamma ramp", 10));
    exp_repro_epochs = exp_repro_frame = 0;
    for (int k = 0; k < count; k++) {
        exp_repro_frame++;
        if (ri(30) == 0) {
            exp_repro_epochs++;
            exp_repro_frame = 0;
        }
        if (ri(5) == 0)
            on_thread(trace_other, &k);
        else
            modern_host_trace("SetWindowPos game %d %s -> %#x %.4f", k, "HWND_TOP", rnd(), (double)(ri(1000) / 7.0f));
    }
    fclose(f);
}

// ---- the handle table ----
static void test_handles(int count)
{
    FILE *f = out_file("handles.txt");
    static const char kinds[] = "mariT";
    int most = 0, in = 0;
    char a[24], b[24];
    int na, nb;
    ds_host_line_begin(a, 24, &na, b, 24, &nb);         // as every shim, before any handle: the settings are read here
    for (int k = 0; k < count; k++) {
        // phases: a few live handles, then more than the table's 512
        int range = (k / 2000) & 1 ? 900 : 60;
        const void *h = (const void *)(size_t)(0x1000 + 8 * ri(range));
        char kind = kinds[ri(5)];
        int id = ds_host_handle_id(kind, h);
        switch (ri((k / 2000) & 1 ? 5 : 3)) {
        case 0:
            ds_host_handle_remove(kind, h);
            in -= id != 0;
            break;
        default:
            ds_host_handle_add(kind, ri(100) ? h : NULL);
        }
        int now = ds_host_handle_id(kind, h);
        in += !id && now;
        most = in > most ? in : most;
        fprintf(f, "%c %p %d %d\n", kind, h, id, now);
    }
    printf("handles: at most %d in the table\n", most);
    fclose(f);
}

// ---- the sound hooks: each body writes what it got and answers from it ----
static FILE *g_body;
static unsigned g_bh;
static void bw(const char *name, const char *fmt, ...)
{
    char l[600];
    va_list a;
    va_start(a, fmt);
    vsnprintf(l, sizeof l, fmt, a);
    va_end(a);
    fprintf(g_body, "%s %s\n", name, l);
    g_bh = 17;
    for (const char *c = l; *c; c++)
        g_bh = g_bh * 31 + (unsigned char)*c;
}
static int bi() { return (int)(g_bh % 41) - 5; }
static float bf() { return (float)(int)g_bh / 777.0f; }
static bool bb() { return g_bh & 1; }
static const char *vs(const vector3 *v)
{
    static char b[4][80];
    static int k;
    char *p = b[k++ & 3];
    if (v) snprintf(p, 80, "%.9g,%.9g,%.9g", (double)v->x, (double)v->y, (double)v->z); else strcpy(p, "null");
    return p;
}
int cpp_snd_init(HWND w, int r, int b, int c, bool d, bool e, bool n, bool i) { bw("init", "%p %d %d %d %d %d %d %d", (void *)w, r, b, c, d, e, n, i); return bi(); }
int cpp_snd_get_handle(const char *n, float a, float b, float c, int g, bool s) { bw("get_handle", "%s %.9g %.9g %.9g %d %d", n ? n : "null", a, b, c, g, s); return bi(); }
int cpp_snd_load(int h, bool s) { bw("load", "%d %d", h, s); return bi(); }
void cpp_snd_unload(int h) { bw("unload", "%d", h); }
void cpp_snd_free(int h) { bw("free", "%d", h); }
void cpp_snd_level_page_in() { bw("page_in", ""); snd_load(3, true); snd_load(4, false); }
void cpp_snd_level_release() { bw("release", ""); snd_free(3); }
int cpp_snd_play(int h, float v, float p, int a, int u) { bw("play", "%d %.9g %.9g %d %d", h, v, p, a, u); return bi(); }
int cpp_snd_play_looping(int h, float v, float p, int a, int u) { bw("play_looping", "%d %.9g %.9g %d %d", h, v, p, a, u); return bi(); }
int cpp_snd_play_streamed(int h, float v, float p) { bw("play_streamed", "%d %.9g %.9g", h, v, p); return bi(); }
int cpp_snd_play_streamed_looping(int h, float v, float p) { bw("play_streamed_looping", "%d %.9g %.9g", h, v, p); return bi(); }
int cpp_snd_play_3d(int h, const vector3 *p, bool l, int a, int u) { bw("play_3d", "%d %s %d %d %d", h, vs(p), l, a, u); return bi(); }
void cpp_snd_stop(int s) { bw("stop", "%d", s); }
void cpp_snd_stop_all() { bw("stop_all", ""); }
void cpp_snd_stop_fade(int s, int m) { bw("stop_fade", "%d %d", s, m); }
bool cpp_snd_is_playing(int s) { bw("is_playing", "%d", s); return bb(); }
void cpp_snd_set_volume(int s, float v) { bw("set_volume", "%d %.9g", s, v); }
void cpp_snd_set_volume_in_group(int h, int s, float v) { bw("set_volume_in_group", "%d %d %.9g", h, s, v); }
void cpp_snd_set_pan(int s, float v) { bw("set_pan", "%d %.9g", s, v); }
void cpp_snd_set_frequency(int s, int f) { bw("set_frequency", "%d %d", s, f); }
int cpp_snd_get_frequency(int s, unsigned *f) { bw("get_frequency", "%d %d", s, f != NULL); int r = bb() ? 0 : -1; if (f && r == 0) *f = g_bh; return r; }
void cpp_snd_set_group(int h, int g) { bw("set_group", "%d %d", h, g); }
void cpp_snd_set_group_volume(int g, float v) { bw("set_group_volume", "%d %.9g", g, v); }
int cpp_snd_get_num_playing_channels() { bw("num_playing", ""); return bi(); }
void cpp_snd_change_listener(vector3 *p, vector3 *v, matrix *o) { bw("change_listener", "%s %s %s", vs(p), vs(v), o ? vs(&o->fvec) : "null"); }
void cpp_snd_do_frame() { bw("do_frame", ""); }
void cpp_snd_pause_all(int a, int b) { bw("pause_all", "%d %d", a, b); }
void cpp_snd_unpause_all() { bw("unpause_all", ""); }
float cpp_snd_calc_volume_3d(int h, const vector3 *p, float s) { bw("calc_volume_3d", "%d %s %.9g", h, vs(p), s); return bf(); }
float cpp_sound_emitter_calc_volume(int h, const vector3 *a, const vector3 *b, float s) { bw("em_calc_volume", "%d %s %s %.9g", h, vs(a), vs(b), s); return bf(); }
float cpp_snd_calc_pan(const vector3 *p) { bw("calc_pan", "%s", vs(p)); return bf(); }
float cpp_sound_emitter_calc_pan(const vector3 *a, const vector3 *b) { bw("em_calc_pan", "%s %s", vs(a), vs(b)); return bf(); }
int cpp_sound_emitter_calc_doppler(int f, const vector3 *p, const vector3 *v) { bw("doppler", "%d %s %s", f, vs(p), vs(v)); return bi(); }
int cpp_sound_emitter_calc_doppler_segment(int f, const vector3 *a, const vector3 *b, const vector3 *v) { bw("doppler_segment", "%d %s %s %s", f, vs(a), vs(b), vs(v)); return bi(); }
bool cpp_snd_is_eax_enabled() { bw("is_eax", "%d", ++g_seconds); return bb(); }
void cpp_snd_restore_reverb() { bw("restore_reverb", ""); eax_restore_reverb(); }
void cpp_snd_mute_reverb() { bw("mute_reverb", ""); eax_mute_reverb(); }
void cpp_snd_set_eax_environment(const char *n) { bw("set_eax_environment", "%s", n ? n : "null"); }
int cpp_sound_create_emitter(int s, int u, int d) { bw("create_emitter", "%d %d %d", s, u, d); return bi(); }
int cpp_sound_emitter_create_segment(int s, const vector3 *a, const vector3 *b, int u, int d) { bw("create_segment", "%d %s %s %d %d", s, vs(a), vs(b), u, d); return bi(); }
int cpp_sound_emitter_delete(int e, int f) { bw("em_delete", "%d %d", e, f); return bi(); }
void cpp_sound_emitter_update_position(int e, const vector3 *p, const vector3 *v, float s)
{
    bw("em_update", "%d %s %s %.9g", e, vs(p), vs(v), s);
    int sig = bi();
    if (!snd_is_playing(sig))                                   // two levels deep, as the unit's
        snd_play_3d(e, p, true, 1, 2);
    snd_set_volume(sig, snd_calc_volume_3d(e, p, s));
}
void cpp_sound_emitter_set_pos_vel(int e, const vector3 *a, const vector3 *b, const vector3 *v, float s) { bw("em_set_pos_vel", "%d %s %s %s %.9g", e, vs(a), vs(b), vs(v), s); sound_emitter_update_position(e, a, v, s); }
void cpp_sound_emitter_pause(int e) { bw("em_pause", "%d", e); }
void cpp_sound_emitter_unpause(int e) { bw("em_unpause", "%d", e); }
void cpp_sound_emitter_set_frequency(int e, int f) { bw("em_set_frequency", "%d %d", e, f); }
void cpp_eax_mute_reverb() { bw("eax_mute", ""); }
void cpp_eax_restore_reverb() { bw("eax_restore", ""); }
int cpp_eax_save_props(const char *f) { bw("eax_save", "%s", f ? f : "null"); return bi(); }
int cpp_eax_load_props(const char *f) { bw("eax_load", "%s", f ? f : "null"); return bi(); }
void cpp_eax_set_listener_props(EAXLISTENERPROPERTIES *p) { bw("eax_props", "%d", p ? p->lRoom : -1); }
int sound_emitter_create_segment(int, const vector3 *, const vector3 *, int, int);
void sound_emitter_set_pos_vel(int, const vector3 *, const vector3 *, const vector3 *, float);
void sound_emitter_set_frequency(int, int);

static const vector3 *rv(vector3 *v) { if (ri(12) == 0) return NULL; v->x = rf(); v->y = rf(); v->z = rf(); return v; }
static const char *rs(const char *null_ok = NULL)
{
    static const char *const t[] = { "Cavern", "two words", "C:\\game\\data\\reverb file.eax", "", "tab\tchar", "back\\", "\xe9t\xe9" };
    int k = ri(8);
    return k == 7 ? null_ok : t[k];
}
static void one_call(FILE *f, int which)
{
    vector3 a, b, c;
    matrix m;
    unsigned fr = 0;
    int h = ri(6) ? ri(20) : ri(2) ? -1 : SND_MAX_SOUNDS + ri(3), s = ri(50) - 5, i = (int)rnd() - ri(100000), j = ri(2000);
    float x = rf(), y = rf(), z = rf();
    bool p = ri(2), q = ri(2);
    const vector3 *va = rv(&a), *vb = rv(&b), *vc = rv(&c);
    m.rvec = a; m.uvec = b; m.fvec = c;
    if (!va || !vb || !vc) memset(&m, 0, sizeof m);
    EAXLISTENERPROPERTIES e;
    for (unsigned k = 0; k < sizeof e; k++) ((unsigned char *)&e)[k] = (unsigned char)rnd();
    double r = 0;
#ifdef RUST_TRACES_B_RETIRED
#define GONE(x)                 // the eight hooks without a caller leave with their modules; the reference run with TestNoGone=1 skips them too
#else
    static int no_gone = -1;
    if (no_gone < 0) no_gone = modern_ini_int("Debug", "TestNoGone", 0);
#define GONE(x) if (!no_gone) { x; }
#endif
    switch (which) {
    case 0: r = snd_init((HWND)(size_t)0x1234, i, j, s, p, q, !p, !q); break;
    case 1: r = snd_get_handle(rs(""), x, y, z, i, p); break;
    case 2: r = snd_load(h, p); break;
    case 3: snd_unload(h); break;
    case 4: snd_free(h); break;
    case 5: snd_level_page_in(); break;
    case 6: snd_level_release(); break;
    case 7: r = snd_play(h, x, y, i, j); break;
    case 8: r = snd_play_looping(h, x, y, i, j); break;
    case 9: r = snd_play_streamed(h, x, y); break;
    case 10: r = snd_play_streamed_looping(h, x, y); break;
    case 11: r = snd_play_3d(h, va, p, i, j); break;
    case 12: snd_stop(s); break;
    case 13: snd_stop_all(); break;
    case 14: snd_stop_fade(s, j); break;
    case 15: r = snd_is_playing(s); break;
    case 16: snd_set_volume(s, x); break;
    case 17: GONE(snd_set_volume_in_group(h, s, x)) break;
    case 18: snd_set_pan(s, x); break;
    case 19: snd_set_frequency(s, i); break;
    case 20: r = snd_get_frequency(s, ri(5) ? &fr : NULL); r += fr; break;
    case 21: GONE(snd_set_group(h, j)) break;
    case 22: snd_set_group_volume(j, x); break;
    case 23: GONE(r = snd_get_num_playing_channels()) break;
    case 24: snd_change_listener((vector3 *)va, (vector3 *)vb, ri(6) ? &m : NULL); break;
    case 25: snd_do_frame(); break;
    case 26: snd_pause_all(i, j); break;
    case 27: snd_unpause_all(); break;
    case 28: r = snd_calc_volume_3d(h, va, x); break;
    case 29: r = sound_emitter_calc_volume(h, va, vb, x); break;
    case 30: r = snd_calc_pan(va); break;
    case 31: r = sound_emitter_calc_pan(va, vb); break;
    case 32: r = sound_emitter_calc_doppler(i, va, vb); break;
    case 33: r = sound_emitter_calc_doppler_segment(i, va, vb, vc); break;
    case 34: r = snd_is_eax_enabled(); break;
    case 35: GONE(snd_restore_reverb()) break;
    case 36: GONE(snd_mute_reverb()) break;
    case 37: snd_set_eax_environment(rs()); break;
    case 38: r = sound_create_emitter(h, i, j); break;
    case 39: GONE(r = sound_emitter_create_segment(h, va, vb, i, j)) break;
    case 40: r = sound_emitter_delete(s, j); break;
    case 41: sound_emitter_update_position(s, va, vb, x); break;
    case 42: GONE(sound_emitter_set_pos_vel(s, va, vb, vc, x)) break;
    case 43: sound_emitter_pause(s); break;
    case 44: sound_emitter_unpause(s); break;
    case 45: GONE(sound_emitter_set_frequency(s, i)) break;
    case 46: eax_mute_reverb(); break;
    case 47: eax_restore_reverb(); break;
    case 48: r = eax_save_props(rs()); break;
    case 49: r = eax_load_props(rs()); break;
    case 50: eax_set_listener_props(ri(8) ? &e : NULL); break;
    }
    fprintf(f, "%d %.9g\n", which, r);
}
static FILE *g_calls;
static DWORD WINAPI hook_other(void *) { one_call(g_calls, ri(51)); return 0; }
static void sound_frame()
{
#ifdef RUST_TRACES_B_RETIRED
    rs_tb_snd_frame();
#else
    cpp_modern_sound_trace_frame();     // as rust_traces_b.cpp's modern_sound_trace_frame
    if (tb_rust_traces())
        rs_tb_snd_frame();
#endif
}
static void test_hooks(int count)
{
    FILE *f = g_calls = out_file("hooks.txt");
    g_body = out_file("bodies.txt");
    for (int k = 0; k < SND_MAX_SOUNDS; k++)
        if (k % 5)
            snprintf(sounds[k].name, sizeof sounds[k].name, "Sound %d.wav", k);
    exp_repro_epochs = exp_repro_frame = 0;
    for (int k = 0; k < count; k++) {
        if (k % 20 == 0) {
            sound_frame();
            exp_repro_frame++;
        }
        if (k % 700 == 60) {
            exp_repro_epochs++;
            exp_repro_frame = 0;
        }
        if (ri(60) == 0)
            on_thread(hook_other, NULL);
        else
            one_call(f, k < 51 * 40 ? k % 51 : ri(51));
    }
    sound_frame();
    fclose(f);
    fclose(g_body);
}

int main(int argc, char **argv)
{
    unsigned seed = argc > 1 ? atoi(argv[1]) : 1;
    int count = argc > 2 ? atoi(argv[2]) : 4000;
    GetModuleFileNameA(NULL, g_dir, MAX_PATH);
    *strrchr(g_dir, '\\') = 0;
    snprintf(g_ini, sizeof g_ini, "%s\\summonerfix.ini", g_dir);
    char p[MAX_PATH];
    snprintf(p, sizeof p, "%s\\out", g_dir);
    CreateDirectoryA(p, NULL);
    snprintf(p, sizeof p, "%s\\agent", g_dir);
    CreateDirectoryA(p, NULL);
    g_log = out_file("log.txt");
    g_side = modern_ini_int("Debug", "RustHarness", 1);
    // the layout table: the constants of layout_values.rs, and the one address sound.rs reads
    for (int k = 0; k < 256; k++) {
        int r = rs_test_layout(k, &tb_layout[k]);
        if (r < 0) {
            tb_layout_count = k;
            break;
        }
    }
    tb_layout[0] = (long long)(size_t)sounds;
    if (tb_layout[1] != SND_MAX_SOUNDS || tb_layout[2] != (long long)sizeof(snd_sound) || tb_layout_count == 0) {
        printf("the layout constants do not match\n");
        return 2;
    }
    g_rng = 0x9e3779b97f4a7c15ull ^ (seed * 7919ull);
    test_rand(seed, count);
    test_clock(200);
    test_alloc(count);
    test_host_trace(count / 4);
    test_handles(count * 3);
    test_hooks(count * 3);
#ifndef RUST_HARNESS_RETIRED
    char line[256];
    if (rs_repro_host_report(line, sizeof line))
        printf("%s\n", line);
#endif
    fclose(g_log);
    fflush(NULL);
    return 0;
}
