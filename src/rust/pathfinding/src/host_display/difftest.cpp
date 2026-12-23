// The C++ side of tools/rust-host_display-difftest.mjs (round 14 stage 2, 2026-12-22; src/rust/notes/display_host.md): the
// arithmetic of modern/display.cpp, gamma.cpp and host.cpp (extracted.h, which the tool writes from their source, so a change
// there is tested without a copy to update), the glue's message formatting (modern/rust_host_display.cpp's modern_log) and the C
// runtime's printf and fscanf, against host_display's pure part in Rust (pure.rs, cfmt.rs; difftest_root.rs) on random inputs.
//   difftest.exe CASES SEED TMPFILE
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "extracted.h"

extern "C" {
int dd_map(int cw, int ch, int max_w, int max_h, int state, int panel, int center, int *out, double *scale, int *panel_asked);
void dd_window_rect(int w, int h, int l, int t, int r, int b, int *out);
void dd_map_rect(int off_x, int off_y, double scale, int x, int y, int w, int h, int *out);
void dd_box(const unsigned char *src, int fw, int fh, unsigned char *dst, int w, int h);
void dd_down_bgr(const unsigned char *full, int stride, int h, int s, int ow, int oh, int ostride, unsigned char *out);
void dd_down_bgra(const unsigned char *bgra, int w, int h, int s, int ow, int oh, int ostride, unsigned char *out);
void dd_bmp_header(int ow, int oh, int ostride, unsigned char *out);
int dd_scan(const char *text, size_t len, addr_row *rows, int max);
size_t dd_sum_va(const addr_row *rows, int n, long long slide, unsigned a);
size_t dd_log_line(unsigned short h, unsigned short m, unsigned short s, unsigned short ms, const char *msg, size_t len, char *out);
size_t dd_fmt(int kind, unsigned long long bits, char *out);
unsigned long long dd_ramp(const int *table, unsigned short *out);
unsigned long long dd_fnv(const unsigned char *p, size_t n);
}

static uint64_t rs = 1;
static uint64_t rnd()
{
    rs ^= rs << 13;
    rs ^= rs >> 7;
    rs ^= rs << 17;
    return rs;
}
static int ri(int lo, int hi) { return lo + (int)(rnd() % (uint64_t)(hi - lo + 1)); }

struct row { const char *name; long cases, diffs; };
static row rows[] = { { "map" }, { "window_rect" }, { "viewport" }, { "box" }, { "capture" }, { "bmp" }, { "scan" }, { "sum_va" },
                      { "log" }, { "fmt" }, { "ramp" }, { "fnv" } };
enum { R_MAP, R_WIN, R_VP, R_BOX, R_CAP, R_BMP, R_SCAN, R_SUMVA, R_LOG, R_FMT, R_RAMP, R_FNV };
static void count(int r, bool diff, const char *what)
{
    rows[r].cases++;
    if (diff) {
        if (rows[r].diffs < 5)
            printf("DIFF %s: %s\n", rows[r].name, what);
        rows[r].diffs++;
    }
}

static const int game_w[] = { 640, 800, 1024, 1280, 1366, 1600, 1920, 2560, 3840 };
static const int game_h[] = { 480, 600, 768, 960, 1024, 1080, 1200, 1440, 2160 };

static void t_map()
{
    int cw = ri(0, 9) == 0 ? ri(-5, 0) : ri(1, 4000), ch = ri(0, 9) == 0 ? ri(-5, 0) : ri(1, 3000);
    int mw = ri(0, 3) ? game_w[ri(0, 8)] : ri(1, 4000), mh = ri(0, 3) ? game_h[ri(0, 8)] : ri(1, 3000);
    int state = ri(0, 2) ? 4 : ri(0, 7), panel = ri(0, 1), center = ri(0, 3) ? 1 : ri(0, 2);
    gr_screen.max_w = mw;
    gr_screen.max_h = mh;
    gameseq_state_cur = state;
    dt_panel = panel;
    dt_panel_calls = 0;
    dt_center = center;
    display_center_menus = -1;
    RECT rc = { 0, 0, cw, ch };
    display_map m;
    memset(&m, 0, sizeof m);
    bool ok = cpp_map(rc, &m);
    int o[6] = { 0 }, asked = 0;
    double sc = 0;
    int rok = dd_map(cw, ch, mw, mh, state, panel, center, o, &sc, &asked);
    bool diff = (ok ? 1 : 0) != rok || (ok && cw > 0 && ch > 0 && dt_panel_calls != asked);
    if (ok && rok)
        diff = diff || o[0] != m.cw || o[1] != m.ch || o[2] != m.off_x || o[3] != m.off_y || o[4] != m.off_y_top ||
               o[5] != (m.menu_shift ? 1 : 0) || memcmp(&sc, &m.scale, 8) != 0;
    char w[256];
    snprintf(w, sizeof w, "cw %d ch %d game %dx%d state %d panel %d center %d: C++ %d %d %d %d %d, Rust %d %d %d %d %d", cw, ch, mw, mh, state,
             panel, center, ok, m.off_x, m.off_y, m.off_y_top, m.menu_shift, rok, o[2], o[3], o[4], o[5]);
    count(R_MAP, diff, w);
}

static void t_window_rect()
{
    display_borderless = false;
    display_window_w = ri(0, 4) ? ri(320, 4000) : ri(-10, 100);
    display_window_h = ri(0, 4) ? ri(240, 3000) : ri(-10, 100);
    dt_wa.left = ri(0, 3) ? 0 : ri(-2000, 400);
    dt_wa.top = ri(0, 3) ? 0 : ri(-200, 400);
    dt_wa.right = dt_wa.left + ri(640, 4000);
    dt_wa.bottom = dt_wa.top + ri(400, 2200);
    RECT r;
    window_rect(NULL, &r);
    int o[4];
    dd_window_rect(display_window_w, display_window_h, dt_wa.left, dt_wa.top, dt_wa.right, dt_wa.bottom, o);
    char w[200];
    snprintf(w, sizeof w, "%dx%d in %ld %ld %ld %ld: C++ %ld %ld %ld %ld, Rust %d %d %d %d", display_window_w, display_window_h, dt_wa.left,
             dt_wa.top, dt_wa.right, dt_wa.bottom, r.left, r.top, r.right, r.bottom, o[0], o[1], o[2], o[3]);
    count(R_WIN, o[0] != r.left || o[1] != r.top || o[2] != r.right || o[3] != r.bottom, w);
}

static void t_viewport()
{
    display_map m;
    memset(&m, 0, sizeof m);
    m.off_x = ri(-600, 600);
    m.off_y = ri(-600, 600);
    m.scale = ri(0, 2) ? (double)ri(1, 4000) / ri(1, 2000) : (double)(rnd() % 100000) / 25000.0;
    int x = ri(-300, 3000), y = ri(-300, 3000), w = ri(-20, 3000), h = ri(-20, 3000);
    int c[4], o[4];
    cpp_viewport(m, x, y, w, h, c);
    dd_map_rect(m.off_x, m.off_y, m.scale, x, y, w, h, o);
    char t[160];
    snprintf(t, sizeof t, "%d %d %d %d scale %.17g: C++ %d %d %d %d Rust %d %d %d %d", x, y, w, h, m.scale, c[0], c[1], c[2], c[3], o[0], o[1], o[2], o[3]);
    count(R_VP, memcmp(c, o, sizeof c) != 0, t);
}

static void t_box()
{
    int fw = ri(1, 70), fh = ri(1, 70), w = ri(1, 40), h = ri(1, 40);
    unsigned char *src = (unsigned char *)malloc((size_t)fw * fh * 4), *a = (unsigned char *)malloc((size_t)w * h * 4),
                  *b = (unsigned char *)malloc((size_t)w * h * 4);
    for (int i = 0; i < fw * fh * 4; i++)
        src[i] = (unsigned char)rnd();
    memset(a, 0xcd, (size_t)w * h * 4);
    memset(b, 0xcd, (size_t)w * h * 4);
    cpp_box(src, fw, fh, a, w, h);
    dd_box(src, fw, fh, b, w, h);
    char t[80];
    snprintf(t, sizeof t, "%dx%d -> %dx%d", fw, fh, w, h);
    count(R_BOX, memcmp(a, b, (size_t)w * h * 4) != 0, t);
    free(src);
    free(a);
    free(b);
}

static void t_capture()
{
    int w = ri(1, 90), h = ri(1, 90), s = ri(1, 2);
    int ow = w / s, oh = h / s, ostride = (ow * 3 + 3) & ~3, stride = (w * 3 + 3) & ~3;
    if (ow <= 0 || oh <= 0)
        return;
    unsigned char *full = (unsigned char *)malloc((size_t)stride * h), *bgra = (unsigned char *)malloc((size_t)w * h * 4);
    unsigned char *a = (unsigned char *)calloc((size_t)ostride * oh, 1), *b = (unsigned char *)calloc((size_t)ostride * oh, 1);
    for (int i = 0; i < stride * h; i++)
        full[i] = (unsigned char)rnd();
    for (int i = 0; i < w * h * 4; i++)
        bgra[i] = (unsigned char)rnd();
    cpp_down_bgr(full, stride, s, ow, oh, ostride, a);
    dd_down_bgr(full, stride, h, s, ow, oh, ostride, b);
    char t[80];
    snprintf(t, sizeof t, "bgr %dx%d step %d", w, h, s);
    count(R_CAP, memcmp(a, b, (size_t)ostride * oh) != 0, t);
    memset(a, 0, (size_t)ostride * oh);
    memset(b, 0, (size_t)ostride * oh);
    cpp_down_bgra(bgra, w, h, s, ow, oh, ostride, a);
    dd_down_bgra(bgra, w, h, s, ow, oh, ostride, b);
    snprintf(t, sizeof t, "bgra %dx%d step %d", w, h, s);
    count(R_CAP, memcmp(a, b, (size_t)ostride * oh) != 0, t);
    unsigned char ha[54], hb[54];
    cpp_bmp(ow, oh, ostride, ha);
    dd_bmp_header(ow, oh, ostride, hb);
    snprintf(t, sizeof t, "header %dx%d", ow, oh);
    count(R_BMP, memcmp(ha, hb, 54) != 0, t);
    free(full);
    free(bgra);
    free(a);
    free(b);
}

static const char *tmp_path;
static void hex_token(char *&p, unsigned long long v, int digits)
{
    static const char *lo = "0123456789abcdef", *up = "0123456789ABCDEF";
    const char *d = ri(0, 4) ? lo : up;
    if (ri(0, 9) == 0)
        *p++ = ri(0, 1) ? '+' : '-';
    if (ri(0, 7) == 0) {
        *p++ = '0';
        *p++ = ri(0, 1) ? 'x' : 'X';
    }
    char buf[32];
    int n = 0;
    do {
        buf[n++] = d[v & 15];
        v >>= 4;
    } while (v && n < digits);
    while (n)
        *p++ = buf[--n];
}
static void white(char *&p, bool line)
{
    static const char *ws[] = { " ", "  ", "\t", " \t ", "\r\n", "\n", "\n\n" };
    const char *w = line ? ws[ri(4, 6)] : ws[ri(0, 3)];
    while (*w)
        *p++ = *w++;
}

static void t_scan()
{
    int n = ri(0, 60);
    static char text[65536];
    char *p = text;
    // unique, shuffled origins (qsort and Rust's sort agree only on distinct keys; the .addr files have none twice)
    unsigned origs[64];
    unsigned next = 0x401000;
    for (int i = 0; i < n; i++)
        origs[i] = next += (unsigned)ri(1, 0x400);
    for (int i = n - 1; i > 0; i--) {
        int j = ri(0, i);
        unsigned t = origs[i];
        origs[i] = origs[j];
        origs[j] = t;
    }
    int bad = ri(0, 3) == 0 ? ri(0, n) : -1;
    for (int i = 0; i < n; i++) {
        if (i == bad) {
            int k = ri(0, 3);
            if (k == 0)
                *p++ = 'z';
            else if (k == 1) {
                hex_token(p, origs[i], 8);
                white(p, false);
                *p++ = 'q';
            } else if (k == 2) {
                hex_token(p, origs[i], 8);
            } else {
                hex_token(p, origs[i], 8);
                white(p, false);
                hex_token(p, 0x10, 8);
                white(p, false);
                *p++ = 'g';
            }
            white(p, true);
            continue;
        }
        if (ri(0, 5) == 0)
            white(p, ri(0, 1));
        hex_token(p, origs[i], 8);
        white(p, ri(0, 20) == 0);
        hex_token(p, (unsigned)ri(0, 0x3000), 8);
        white(p, ri(0, 20) == 0);
        hex_token(p, 0x140000000ull + (rnd() & 0xffffffffull), 16);
        white(p, true);
    }
    size_t len = (size_t)(p - text);
    FILE *f = fopen(tmp_path, "wb");
    fwrite(text, 1, len, f);
    fclose(f);
    f = fopen(tmp_path, "r");
    cpp_load(f);
    addr_row got[64];
    int m = dd_scan(text, len, got, 64);
    bool diff = m != host_num_rows || (m && memcmp(got, host_rows, (size_t)m * sizeof(addr_row)) != 0);
    char t[400];
    int k = 0;
    while (k < m && k < host_num_rows && !memcmp(&got[k], &host_rows[k], sizeof(addr_row)))
        k++;
    char ctx[80] = "";
    const char *at = text;
    for (int line = 0; line < k && at; line++) { at = strchr(at, 10); if (at) at++; }
    if (at) { strncpy(ctx, at, 60); ctx[60] = 0; for (char *c = ctx; *c; c++) if (*c < 32) *c = 124; }
    snprintf(t, sizeof t, "%d rows written, C++ read %d, Rust %d (bad row %d); row %d: C++ %x %x %llx Rust %x %x %llx near \"%s\"", n, host_num_rows, m, bad, k,
             k < host_num_rows ? host_rows[k].orig : 0, k < host_num_rows ? host_rows[k].size : 0, k < host_num_rows ? host_rows[k].va : 0ull,
             k < m ? got[k].orig : 0, k < m ? got[k].size : 0, k < m ? got[k].va : 0ull, ctx);
    count(R_SCAN, diff, t);
    for (int q = 0; q < 8 && m == host_num_rows; q++) {
        host_slide = ri(0, 1) ? 0 : (long long)(rnd() & 0xfffffff) - 0x8000000;
        // near a row, at its end (size, size - 1: the edge of the size check), or anywhere
        int k = m ? ri(0, m - 1) : 0, how = ri(0, 4);
        unsigned a = !m || how == 0 ? (unsigned)rnd() : how == 1 ? got[k].orig + (unsigned)ri(-4, 0x40)
                   : got[k].orig + got[k].size - (unsigned)ri(0, 1);
        size_t c = (size_t)cpp_sum_va(a), r = dd_sum_va(got, m, host_slide, a);
        snprintf(t, sizeof t, "%#x slide %lld: C++ %#llx Rust %#llx", a, host_slide, (unsigned long long)c, (unsigned long long)r);
        count(R_SUMVA, c != r, t);
    }
}

static void t_log()
{
    SYSTEMTIME st;
    memset(&st, 0, sizeof st);
    st.wHour = (WORD)ri(0, 23);
    st.wMinute = (WORD)ri(0, 59);
    st.wSecond = (WORD)ri(0, 59);
    st.wMilliseconds = (WORD)ri(0, 999);
    int len = ri(0, 3) ? ri(0, 1100) : ri(1000, 2200);
    static char s[4096];
    for (int i = 0; i < len; i++)
        s[i] = (char)ri(32, 126);
    s[len] = 0;
    char a[1100], b[1100];
    int na = cpp_log_line(a, st, "%s", s);
    // the glue's modern_log: formatted once, then the Rust stamps it
    size_t gl = glue_format(s);
    size_t nb = dd_log_line(st.wHour, st.wMinute, st.wSecond, st.wMilliseconds, glue_msg, gl, b);
    char t[80];
    snprintf(t, sizeof t, "message of %d bytes: C++ %d bytes, Rust %d", len, na, (int)nb);
    count(R_LOG, (size_t)na != nb || memcmp(a, b, (size_t)na) != 0, t);
}

static double rnd_double()
{
    switch (ri(0, 7)) {
    case 0: return (double)ri(-1000, 1000);
    case 1: return (double)ri(-100000, 100000) / 16.0;
    case 2: return (double)(float)((double)ri(0, 4000) / 1000.0);   // a float, as gr_gamma and the speed factor are
    case 3: return (double)ri(1, 99) * pow(10.0, ri(-8, 8));
    case 4: return 0.7 + 0.15 * ri(0, 20);
    case 5: return (double)(float)(0.7f + 0.15f * (float)ri(0, 20));
    case 6: { double v; uint64_t u = (rnd() & 0x800fffffffffffffull) | ((uint64_t)ri(1023 - 40, 1023 + 40) << 52); memcpy(&v, &u, 8); return v; }
    default: return (double)ri(1, 999999) / (double)ri(1, 999);
    }
}

static void t_fmt()
{
    char a[160], b[160], t[400];
    int kind = ri(0, 7);
    unsigned long long bits;
    double v = rnd_double();
    if (kind == 0) {
        snprintf(a, sizeof a, "%g", v);
        memcpy(&bits, &v, 8);
    } else if (kind == 1) {
        snprintf(a, sizeof a, "%.4f", v);
        memcpy(&bits, &v, 8);
    } else if (kind == 2) {
        snprintf(a, sizeof a, "%.2f", v);
        memcpy(&bits, &v, 8);
    } else if (kind >= 3 && kind <= 6) {
        unsigned u = ri(0, 3) == 0 ? (unsigned)ri(0, 2) : (unsigned)rnd();
        bits = u;
        if (kind == 3) snprintf(a, sizeof a, "%#lx", (unsigned long)u);
        if (kind == 4) snprintf(a, sizeof a, "%08x", u);
        if (kind == 5) snprintf(a, sizeof a, "%ld", (long)(int)u);
        if (kind == 6) snprintf(a, sizeof a, "%lu", (unsigned long)u);
    } else {
        float f = (float)v;
        char text[32];
        _snprintf(text, sizeof text, "FAST x%g", (double)f);   // gamma.cpp's badge
        text[sizeof text - 1] = 0;
        strcpy(a, text);
        unsigned fb;
        memcpy(&fb, &f, 4);
        bits = fb;
    }
    dd_fmt(kind, bits, b);
    snprintf(t, sizeof t, "kind %d %.17g: C \"%s\" Rust \"%s\"", kind, v, a, b);
    count(R_FMT, strcmp(a, b) != 0, t);
}

static void t_ramp()
{
    for (int i = 0; i < 256; i++)
        gr_gamma_ramp[i] = ri(0, 3) ? ri(0, 255) : ri(-400, 700);
    unsigned short a[3][256], b[3][256];
    cpp_ramp(&a[0][0]);
    unsigned long long hb = dd_ramp(gr_gamma_ramp, &b[0][0]);
    unsigned long long ha = modern_host_trace_hash(a, sizeof a);
    count(R_RAMP, memcmp(a, b, sizeof a) != 0 || ha != hb, "ramp");
}

static void t_fnv()
{
    static unsigned char buf[4096];
    int n = ri(0, 4096);
    for (int i = 0; i < n; i++)
        buf[i] = (unsigned char)rnd();
    count(R_FNV, modern_host_trace_hash(buf, (size_t)n) != dd_fnv(buf, (size_t)n), "fnv");
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rs = argc > 2 ? strtoull(argv[2], NULL, 10) * 0x9E3779B97F4A7C15ull + 1 : 1;
    tmp_path = argc > 3 ? argv[3] : "host_display-difftest.tmp";
    for (long i = 0; i < cases; i++) {
        t_map();
        t_viewport();
        t_fmt();
        t_fmt();
        if (i % 4 == 0) {
            t_window_rect();
            t_log();
        }
        if (i % 16 == 0) {
            t_box();
            t_capture();
            t_ramp();
            t_fnv();
        }
        if (i % 64 == 0)
            t_scan();
    }
    long total = 0;
    printf("host_display difftest:\n");
    for (auto &r : rows) {
        printf("  %-12s %ld cases %ld differences\n", r.name, r.cases, r.diffs);
        total += r.diffs;
    }
    remove(tmp_path);
    return total ? 1 : 0;
}
