// The differential test of round 14's features lane (2026-12-22; src/rust/notes/features_host.md): the Rust features' pure part
// (src/rust/pathfinding/src/features/pure.rs) against the C++'s formulas, copied below from src/decomp/experimental/*.cpp with
// the game's globals made test state (each block names its file), compiled with the 64-bit game build's flags
// (-ffp-eval-method=double). Driven by tools/rust-features-difftest.mjs; prints "features difftest: N differences".
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <stdint.h>

extern "C" {
void rs_dt_ws(int shift, int shift_y, int center_menus, int no_shift, int clip_shifted, int in_game, int screen, int w, int h, int *out);
void rs_dt_ws_shifts(int w, int h, int on, int *out);
float rs_dt_ws_add_f(float x, int d);
int rs_dt_cheat_clamp(int v, int lo, int hi);
float rs_dt_cheat_xp_mult(double a);
int rs_dt_cheat_scale_xp(int xp, float mult);
int rs_dt_gameopts(float v, float *out_sq);
int rs_dt_autosave_minutes(int m, float *out_interval);
int rs_dt_autosave_slots(int s);
float rs_dt_add_f(float a, float b);
int rs_dt_autosave_name_slot(const char *name, int slots);
void rs_dt_autosave_pick(const int *found, const long long *times, int slots, int *out);
int rs_dt_autosave_hour(int h, int *pm);
unsigned rs_dt_reverb_flags(unsigned f);
int rs_dt_reverb_parse(const char *text, unsigned *v);
int rs_dt_display_cap(int cap, float *dt);
float rs_dt_display_fov_clamp(float f);
float rs_dt_display_fov(float game, float fov);
int rs_dt_hires_header(int kind, const unsigned char *hdr, int *out);
int rs_dt_hires_upscale(int nw, int nh, int w, int h);
int rs_dt_hires_font_ok(int w, int h, int bw, int bh);
int rs_dt_hires_scale(int v, int real, int nominal);
}

static uint64_t rng = 1;
static uint32_t rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (uint32_t)(rng >> 16);
}
static float rndf()   // a mix: small values, boundaries, random bit patterns
{
    uint32_t k = rnd() % 8;
    if (k == 0) {
        uint32_t b = rnd() ^ (rnd() << 16);
        float f;
        memcpy(&f, &b, 4);
        return f;
    }
    if (k == 1)
        return (float)(int)(rnd() % 400) - 50.0f;
    if (k == 2) {
        static const float edge[] = { 0.0f, -0.0f, 0.1f, 0.3f, 0.30000001f, 1.0f, 40.0f, 39.999f, 110.0f, 110.001f, 100.0f, 100.0001f,
                                      0.09999999f, 73.74f, 2.0f, 1.5f, 0.5f, 2.5f, -2.5f };
        return edge[rnd() % (sizeof edge / sizeof edge[0])];
    }
    return ((float)(rnd() % 2000000) - 1000000.0f) / (float)(1 + rnd() % 1000);
}

static long long diffs;
static void diff(const char *what, long long a, long long b, const char *detail)
{
    if (a == b)
        return;
    if (diffs < 20)
        printf("DIFF %s: C++ %lld, Rust %lld (%s)\n", what, a, b, detail);
    diffs++;
}
static uint32_t bits(float f)
{
    uint32_t u;
    memcpy(&u, &f, 4);
    return u;
}

// ---- widescreen.cpp (ws_any .. ui_gr_screen_height; ws_get_shift as it is once the size is known) ----
#define WS_LAYOUT_WIDTH 1024
#define WS_LAYOUT_HEIGHT 768
static int ws_shift, ws_shift_y, ws_center_menus, ws_no_shift, exp_ws_clip_shifted, t_state, interface_cur_screen;
static int ws_get_shift() { return ws_shift < 0 ? 0 : ws_shift; }
static int gameseq_get_state() { return t_state; }
static bool ws_any() { return ws_get_shift() > 0 || ws_shift_y > 0; }
static bool ws_in_game() { return gameseq_get_state() == 4; }
static bool ws_call_shift_screen(int s) { return s == 0 || s == 4 || s == 9 || s == 13 || s == 20; }
static bool ws_side_panel(int s) { return s == 3 || s == 5 || s == 6 || s == 19; }
static bool ws_full_panel()
{
    if (!ws_any() || !ws_in_game())
        return false;
    int s = interface_cur_screen;
    return !ws_call_shift_screen(s) && !ws_side_panel(s);
}
static bool ws_placed() { return ws_any() && ws_in_game() && !ws_full_panel(); }
static int ws_dx() { return (ws_placed() && !ws_no_shift) ? ws_shift : 0; }
static int ws_dy() { return ws_placed() ? ws_shift_y : 0; }
static bool ws_active() { return ws_placed() && !ws_no_shift && ws_shift > 0; }
static int ws_draw_dx() { return exp_ws_clip_shifted ? 0 : ws_dx(); }
static int ws_draw_dy() { return exp_ws_clip_shifted ? 0 : ws_dy(); }
static int ui_gr_screen_width(int w) { return ws_active() ? WS_LAYOUT_WIDTH : w; }
static int ui_gr_screen_height(int h)
{
    if (h <= WS_LAYOUT_HEIGHT)
        return h;
    ws_get_shift();
    if (ws_shift_y > 0 && ws_placed())
        return WS_LAYOUT_HEIGHT;
    if (ws_center_menus && (!ws_in_game() || ws_full_panel()))
        return WS_LAYOUT_HEIGHT;
    return h;
}
static void ws_shifts_cpp(int w, int h, bool on, int *x, int *y)   // ws_get_shift's two lines
{
    *x = (on && w > WS_LAYOUT_WIDTH) ? (w - WS_LAYOUT_WIDTH) / 2 : 0;
    *y = (on && h > WS_LAYOUT_HEIGHT) ? h - WS_LAYOUT_HEIGHT : 0;
}
static float ws_add_f_cpp(float x, int d) { return x + (float)d; }   // ui_gr_bitmap_float's / ui_gr_line's argument

// ---- cheats.cpp ----
static int cheat_clamp(int v, int lo, int hi) { return v < lo ? lo : v > hi ? hi : v; }
static float cheat_xp_mult_cpp(double a)
{
    float m = (float)a;
    if (m < 0.1f || m > 100.0f)
        m = 1.0f;
    return m;
}
static float cheat_xp_mult;
static int exp_cheat_scale_xp(int xp)
{
    if (cheat_xp_mult == 1.0f)
        return xp;
    float v = (float)xp * cheat_xp_mult;
    return (int)(v >= 0.0f ? v + 0.5f : v - 0.5f);
}

// ---- gameopts.cpp ----
static int gameopts_cpp(float v, float *sq)
{
    *sq = v * v;
    return v > 0.3f;
}

// ---- autosave.cpp ----
static int autosave_minutes_cpp(int minutes, float *interval)
{
    if (minutes < 0)
        minutes = 0;
    if (minutes > 600)
        minutes = 600;
    *interval = minutes * 60.0f;
    return minutes;
}
static int autosave_slots_cpp(int s)
{
    if (s < 1)
        s = 1;
    if (s > 10)
        s = 10;
    return s;
}
static float add_f_cpp(float a, float b)
{
    a += b;
    return a;
}
static int autosave_name_cpp(const char *name, int autosave_slots)
{
    int n = 0;
    char tail[8];
    if (_strnicmp(name, "autosave", 8) == 0 && sscanf(name + 8, "%d%7s", &n, tail) == 2 && _stricmp(tail, ".sav") == 0 && n >= 1
        && n <= autosave_slots)
        return n;
    return 0;
}
static int autosave_pick_cpp(const bool *found, const long long *times, int autosave_slots, bool *exists)
{
    int i, slot;
    for (i = 1; i <= autosave_slots; i++) {
        if (!found[i]) {
            *exists = false;
            return i;
        }
    }
    slot = 1;
    for (i = 2; i <= autosave_slots; i++)
        if (times[i] < times[slot])
            slot = i;
    *exists = true;
    return slot;
}
static int autosave_hour_cpp(int tm_hour, int *pm)
{
    int hour = tm_hour % 12;
    if (hour == 0)
        hour = 12;
    *pm = tm_hour < 12 ? 0 : 1;
    return hour;
}

// ---- levelreverb.cpp ----
struct EAXLISTENERPROPERTIES {
    int lRoom, lRoomHF;
    float flRoomRolloffFactor, flDecayTime, flDecayHFRatio;
    int lReflections;
    float flReflectionsDelay;
    int lReverb;
    float flReverbDelay;
    unsigned int dwEnvironment;
    float flEnvironmentSize, flEnvironmentDiffusion, flAirAbsorptionHF;
    unsigned int dwFlags;
};
static unsigned reverb_flags_cpp(unsigned file_flags) { return (file_flags & ~0x3f) ? 0x3f : file_flags; }
static int reverb_parse_cpp(const char *text, EAXLISTENERPROPERTIES *pp)
{
    EAXLISTENERPROPERTIES &p = *pp;
    return sscanf(text, "%d %d %f %f %f %d %f %d %f %d %f %f %f %d", &p.lRoom, &p.lRoomHF, &p.flRoomRolloffFactor, &p.flDecayTime,
                  &p.flDecayHFRatio, &p.lReflections, &p.flReflectionsDelay, &p.lReverb, &p.flReverbDelay, (int *)&p.dwEnvironment,
                  &p.flEnvironmentSize, &p.flEnvironmentDiffusion, &p.flAirAbsorptionHF, (int *)&p.dwFlags);
}

// ---- display.cpp ----
static int display_cap_cpp(int cap, float *dt)
{
    if (cap < 30)
        cap = 30;
    else if (cap > 240)
        cap = 240;
    *dt = 1.0f / (float)cap;
    return cap;
}
static float display_fov_clamp_cpp(float fov)
{
    if (fov < 40.0f || fov > 110.0f)
        fov = fov < 40.0f ? 40.0f : 110.0f;
    return fov;
}
static float display_fov_cpp(float game, float fov)
{
    const double rad = 3.14159265358979 / 180.0;
    return (float)(2.0 * atan(tan(game * rad / 2) * tan(fov * rad / 2) / tan(73.74f * rad / 2)) / rad);
}

// ---- hires.cpp ----
static int hires_header_cpp(int kind, const unsigned char *hdr, int *w, int *h)
{
    if (kind == 1) {
        *w = hdr[12] | (hdr[13] << 8);
        *h = hdr[14] | (hdr[15] << 8);
        return 1;
    }
    if (kind == 2) {
        *w = hdr[8] | (hdr[9] << 8) | (hdr[10] << 16) | (hdr[11] << 24);
        *h = hdr[12] | (hdr[13] << 8) | (hdr[14] << 16) | (hdr[15] << 24);
        return 1;
    }
    return 0;
}
static int hires_upscale_cpp(int nw, int nh, int w, int h)
{
    if (nw <= 0 || nh <= 0 || w <= nw || h <= nh || w * nh != h * nw)
        return 0;
    return 1;
}
static int hires_font_ok_cpp(int w, int h, int bw, int bh)
{
    return (w == bw * 2 && h == bh * 2) || (w == bw * 4 && h == bh * 4);
}
static int hires_scale_cpp(int v, int real, int nominal) { return v * real / nominal; }

static const char *NAMES[] = { "autosave1.sav", "AUTOSAVE2.SAV", "autosave10.sav", "autosave3.savx", "autosave3", "autosave 3.sav",
    "autosave-1.sav", "autosave0.sav", "autosave03.sav", "autosave11.sav", "autosave3.sav ", "autosave3 .sav", "autosaveX.sav",
    "AutoSave7.Sav", "autosav3.sav", "autosave+4.sav", "autosave4.sa", "autosave4.sav.sav", "summoner1.sav", "quicksave.sav",
    "autosave2147483648.sav", "autosave5.SAV", "autosave9.sav", "autosave6.sav\t", "autosave\t6.sav" };

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 1000000;
    rng = argc > 2 ? (uint64_t)atoll(argv[2]) * 2654435761u + 1 : 1;
    long long counts[16] = { 0 };

    // widescreen: every state over a grid, then random sizes
    {
        const int shifts[] = { -1, 0, 1, 128, 448 }, ys[] = { 0, 1, 312, 672 };
        char d[96];
        for (int si = 0; si < 5; si++)
            for (int yi = 0; yi < 4; yi++)
                for (int cm = 0; cm < 2; cm++)
                    for (int ns = 0; ns < 3; ns++)
                        for (int cs = 0; cs < 2; cs++)
                            for (int st = 0; st < 3; st++)
                                for (int sc = -1; sc <= 21; sc++)
                                    for (int hh = 0; hh < 4; hh++) {
                                        ws_shift = shifts[si];
                                        ws_shift_y = ys[yi];
                                        if (ws_shift < 0 && ws_shift_y)
                                            continue;   // not a reachable state (both are set together)
                                        ws_center_menus = cm;
                                        ws_no_shift = ns;
                                        exp_ws_clip_shifted = cs;
                                        t_state = st == 0 ? 4 : st == 1 ? 3 : 5;
                                        interface_cur_screen = sc;
                                        int w = 1024 + 2 * ws_shift, h = hh == 0 ? 600 : hh == 1 ? 768 : hh == 2 ? 769 : 1440;
                                        int r[10];
                                        rs_dt_ws(ws_shift, ws_shift_y, cm, ns, cs, t_state == 4, sc, w, h, r);
                                        int c[10] = { ws_any(), ws_full_panel(), ws_placed(), ws_dx(), ws_dy(), ws_active(), ws_draw_dx(),
                                                      ws_draw_dy(), ui_gr_screen_width(w), ui_gr_screen_height(h) };
                                        snprintf(d, sizeof d, "shift %d,%d menus %d noshift %d clip %d state %d screen %d h %d",
                                                 ws_shift, ws_shift_y, cm, ns, cs, t_state, sc, h);
                                        for (int i = 0; i < 10; i++)
                                            diff("ws", c[i], r[i], d);
                                        counts[0]++;
                                    }
        for (long long n = 0; n < cases / 10; n++) {
            int w = (int)(rnd() % 8000) - 100, h = (int)(rnd() % 5000) - 100, on = rnd() & 1, cx, cy, r[2];
            ws_shifts_cpp(w, h, on, &cx, &cy);
            rs_dt_ws_shifts(w, h, on, r);
            snprintf(d, sizeof d, "%dx%d on %d", w, h, on);
            diff("ws_shifts x", cx, r[0], d);
            diff("ws_shifts y", cy, r[1], d);
            float x = rndf();
            int dd = (int)(rnd() % 4000) - 2000;
            snprintf(d, sizeof d, "%.9g + %d", (double)x, dd);
            diff("ws_add_f", bits(ws_add_f_cpp(x, dd)), bits(rs_dt_ws_add_f(x, dd)), d);
            counts[1]++;
        }
    }
    // cheats
    for (long long n = 0; n < cases; n++) {
        char d[96];
        int v = (int)(rnd() ^ (rnd() << 16)), lo = (int)(rnd() % 100) - 10, hi = lo + (int)(rnd() % 2000000);
        snprintf(d, sizeof d, "%d in %d..%d", v, lo, hi);
        diff("cheat_clamp", cheat_clamp(v, lo, hi), rs_dt_cheat_clamp(v, lo, hi), d);
        double a = (double)rndf();
        if (rnd() % 4 == 0)
            a = (double)(rnd() % 100001) / 1000.0;
        snprintf(d, sizeof d, "atof %.17g", a);
        diff("cheat_xp_mult", bits(cheat_xp_mult_cpp(a)), bits(rs_dt_cheat_xp_mult(a)), d);
        cheat_xp_mult = cheat_xp_mult_cpp(a);
        int xp = (int)(rnd() % 200000) - 1000;
        if (rnd() % 3 == 0)
            xp = (int)(rnd() % 300);
        snprintf(d, sizeof d, "xp %d x %.9g", xp, (double)cheat_xp_mult);
        diff("cheat_scale_xp", exp_cheat_scale_xp(xp), rs_dt_cheat_scale_xp(xp, cheat_xp_mult), d);
        counts[2]++;
    }
    // gameopts, autosave's numbers, display's numbers
    for (long long n = 0; n < cases; n++) {
        char d[96];
        float v = rndf(), sc, sr;
        int zc = gameopts_cpp(v, &sc), zr = rs_dt_gameopts(v, &sr);
        snprintf(d, sizeof d, "%.9g", (double)v);
        diff("gameopts zoom", zc, zr, d);
        diff("gameopts range_sq", bits(sc), bits(sr), d);
        int m = (int)(rnd() % 1400) - 200;
        float ic, ir;
        snprintf(d, sizeof d, "%d", m);
        diff("autosave_minutes", autosave_minutes_cpp(m, &ic), rs_dt_autosave_minutes(m, &ir), d);
        diff("autosave_interval", bits(ic), bits(ir), d);
        diff("autosave_slots", autosave_slots_cpp(m / 50), rs_dt_autosave_slots(m / 50), d);
        float a = rndf(), b = (float)(rnd() % 300) / 1000.0f;
        if (rnd() & 1)
            b = rndf();
        snprintf(d, sizeof d, "%.9g + %.9g", (double)a, (double)b);
        diff("add_f", bits(add_f_cpp(a, b)), bits(rs_dt_add_f(a, b)), d);
        int cap = (int)(rnd() % 400) - 50;
        float dc, dr;
        snprintf(d, sizeof d, "cap %d", cap);
        if (cap > 0) {
            diff("display_cap", display_cap_cpp(cap, &dc), rs_dt_display_cap(cap, &dr), d);
            diff("display_cap dt", bits(dc), bits(dr), d);
        }
        float fov = rndf(), game = 40.0f + (float)(rnd() % 600000) / 10000.0f;
        if (rnd() % 3 == 0)
            fov = 20.0f + (float)(rnd() % 1200000) / 10000.0f;
        snprintf(d, sizeof d, "fov %.9g game %.9g", (double)fov, (double)game);
        if (fov > 0.0f) {
            diff("display_fov_clamp", bits(display_fov_clamp_cpp(fov)), bits(rs_dt_display_fov_clamp(fov)), d);
            float f2 = display_fov_clamp_cpp(fov);
            diff("display_fov", bits(display_fov_cpp(game, f2)), bits(rs_dt_display_fov(game, f2)), d);
        }
        counts[3]++;
    }
    // autosave names and slots
    for (long long n = 0; n < cases / 4; n++) {
        char name[64], d[96];
        int k = rnd() % 3;
        if (k == 0)
            snprintf(name, sizeof name, "%s", NAMES[rnd() % (sizeof NAMES / sizeof NAMES[0])]);
        else if (k == 1)
            snprintf(name, sizeof name, "%s%d%s", (rnd() & 1) ? "autosave" : "AutoSave", (int)(rnd() % 30) - 5,
                     (rnd() & 3) ? ".sav" : ".SAV");
        else {
            int len = 8 + rnd() % 10;
            memcpy(name, "autosave", 8);
            for (int i = 8; i < len; i++)
                name[i] = "0123456789.savSAV -+x\t"[rnd() % 22];
            name[len] = 0;
        }
        int slots = 1 + rnd() % 10;
        snprintf(d, sizeof d, "\"%s\" slots %d", name, slots);
        diff("autosave_name", autosave_name_cpp(name, slots), rs_dt_autosave_name_slot(name, slots), d);
        bool found[11];
        int fi[11];
        long long times[11];
        for (int i = 0; i <= 10; i++) {
            found[i] = (rnd() % 4) != 0;
            fi[i] = found[i];
            times[i] = (long long)(rnd() % 6) * 1000000000ll + (rnd() % 3);
        }
        bool ex;
        int r[2];
        int sc = autosave_pick_cpp(found, times, slots, &ex);
        rs_dt_autosave_pick(fi, times, slots, r);
        diff("autosave_pick slot", sc, r[0], d);
        diff("autosave_pick exists", ex, r[1], d);
        int hour = (int)(rnd() % 24), pc, pr;
        snprintf(d, sizeof d, "tm_hour %d", hour);
        diff("autosave_hour", autosave_hour_cpp(hour, &pc), rs_dt_autosave_hour(hour, &pr), d);
        diff("autosave_hour pm", pc, pr, d);
        counts[4]++;
    }
    // levelreverb: the flags and the parse of a <level>.eax text
    for (long long n = 0; n < cases / 8; n++) {
        char text[512], d[600];
        unsigned f = rnd() ^ (rnd() << 16);
        if (rnd() & 1)
            f &= 0x7f;
        snprintf(d, sizeof d, "flags 0x%x", f);
        diff("reverb_flags", reverb_flags_cpp(f), rs_dt_reverb_flags(f), d);
        int len = 0, items = 1 + rnd() % 15;
        for (int i = 0; i < items && len < 400; i++) {
            if (rnd() % 3 == 0)
                len += snprintf(text + len, sizeof text - len, "%d\n", (int)(rnd() % 20001) - 10000);
            else
                len += snprintf(text + len, sizeof text - len, "%.*f\r\n", (int)(rnd() % 5), (double)rndf());
            if (rnd() % 40 == 0)
                len += snprintf(text + len, sizeof text - len, "x");
        }
        EAXLISTENERPROPERTIES pc;
        unsigned pr[14];
        memset(&pc, 0x5a, sizeof pc);
        memset(pr, 0x5a, sizeof pr);
        int gc = reverb_parse_cpp(text, &pc), gr = rs_dt_reverb_parse(text, pr);
        snprintf(d, sizeof d, "text \"%.80s\"", text);
        diff("reverb_parse count", gc, gr, d);
        diff("reverb_parse values", memcmp(&pc, pr, sizeof pr) != 0, 0, d);
        counts[5]++;
    }
    // hires
    for (long long n = 0; n < cases / 2; n++) {
        char d[96];
        unsigned char hdr[20];
        for (int i = 0; i < 20; i++)
            hdr[i] = (unsigned char)rnd();
        int kind = rnd() % 3, cw = 0, ch = 0, r[2] = { 0, 0 };
        int okc = hires_header_cpp(kind, hdr, &cw, &ch), okr = rs_dt_hires_header(kind, hdr, r);
        snprintf(d, sizeof d, "kind %d", kind);
        diff("hires_header ok", okc, okr, d);
        if (okc) {
            diff("hires_header w", cw, r[0], d);
            diff("hires_header h", ch, r[1], d);
        }
        int nw = (int)(rnd() % 600) - 20, nh = (int)(rnd() % 600) - 20, f = 1 + rnd() % 4;
        int w = (rnd() & 1) ? nw * f : (int)(rnd() % 3000), h = (rnd() & 1) ? nh * f : (int)(rnd() % 3000);
        if (rnd() % 8 == 0)
            h = nh * f + 1;
        snprintf(d, sizeof d, "%dx%d of %dx%d", w, h, nw, nh);
        diff("hires_upscale", hires_upscale_cpp(nw, nh, w, h), rs_dt_hires_upscale(nw, nh, w, h), d);
        diff("hires_font_ok", hires_font_ok_cpp(w, h, nw, nh), rs_dt_hires_font_ok(w, h, nw, nh), d);
        int v = (int)(rnd() % 4096) - 100, real = 1 + rnd() % 4096, nom = 1 + rnd() % 1024;
        snprintf(d, sizeof d, "%d * %d / %d", v, real, nom);
        diff("hires_scale", hires_scale_cpp(v, real, nom), rs_dt_hires_scale(v, real, nom), d);
        counts[6]++;
    }
    printf("cases: widescreen states %lld, sizes %lld, cheats %lld, numbers %lld, autosave %lld, reverb %lld, hires %lld\n", counts[0],
           counts[1], counts[2], counts[3], counts[4], counts[5], counts[6]);
    printf("features difftest: %lld differences\n", diffs);
    return diffs ? 1 : 0;
}
