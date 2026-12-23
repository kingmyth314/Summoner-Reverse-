// difftest.cpp - the differential test of traces_a's pure part (round 14 stage 1, 2026-12-22; tools/rust-traces_a-difftest.mjs).
// Not original code. Built with the 64-bit player build's clang flags, so printf is the C runtime the game's C++ calls.
// extracted.h is written by the tool from the three writers' own source: st_hasher (modern/screen_trace.cpp), grt_hasher
// (modern/gr_trace.cpp) and the picture hash of modern_pix_trace_picture (modern/pix_trace.cpp) as cpp_pix_hash. So the
// C++ side here is the writers' code, not a copy.
//
//   difftest.exe CASES SEED TMPFILE   prints one line per row ("<row> <n> cases <d> differences") and the first differences
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <math.h>
#include "extracted.h"

extern "C" {
size_t ta_dt_fmt_g(unsigned long long bits, int prec, char *buf, size_t cap);
size_t ta_dt_fmt_gf(unsigned fbits, int prec, char *buf, size_t cap);
size_t ta_dt_fmt_ints(unsigned long long v, char *buf, size_t cap);
unsigned long long ta_dt_hash(unsigned long long h, int op, const unsigned char *p, size_t n, unsigned v);
unsigned long long ta_dt_pix(const unsigned char *px, int w, int h, int bottom_up, unsigned long long *cells);
}

static unsigned long long rng_s;
static unsigned long long rnd()
{
    rng_s ^= rng_s << 13;
    rng_s ^= rng_s >> 7;
    rng_s ^= rng_s << 17;
    return rng_s;
}

struct row {
    const char *name;
    long n, d;
};
static row rows[] = { { "g-float", 0, 0 }, { "g9-float", 0, 0 }, { "g-double", 0, 0 }, { "g9-double", 0, 0 },
                      { "fprintf", 0, 0 }, { "ints", 0, 0 }, { "st_hasher", 0, 0 }, { "grt_hasher", 0, 0 },
                      { "pix", 0, 0 } };
static int shown;
static void diff(row &r, const char *what, const char *a, const char *b)
{
    r.d++;
    if (shown++ < 20)
        printf("  %s differs: %s: C \"%s\" Rust \"%s\"\n", r.name, what, a, b);
}

// The C++'s two families: grt_det_add's _vsnprintf, and fprintf's (checked through a file below).
static void ms(char *buf, size_t cap, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(buf, cap - 1, fmt, ap);
    va_end(ap);
    buf[n < 0 ? cap - 1 : n] = 0;
}

// A float from one of the kinds of value the traces print.
static unsigned pick_float_bits()
{
    unsigned k = (unsigned)(rnd() % 8);
    float f;
    unsigned u;
    switch (k) {
    case 0:
        return (unsigned)rnd();
    case 1:   // screen and texture coordinates: an integer and a binary fraction
        f = (float)((long long)(rnd() % 400001) - 200000) / (float)(1u << (rnd() % 16));
        break;
    case 2:   // halves and ties at the sixth and ninth digit
        f = (float)((long long)(rnd() % (1ull << 25))) + 0.5f;
        break;
    case 3: {   // a decimal written with few digits
        static const float sc[] = { 1e-6f, 1e-5f, 1e-4f, 1e-3f, 0.01f, 0.1f, 1, 10, 100, 1000, 1e4f, 1e5f, 1e6f, 1e7f };
        f = (float)((long long)(rnd() % 2000001) - 1000000) * sc[rnd() % 14];
        break;
    }
    case 4: {   // the specials
        static const unsigned sp[] = { 0, 0x80000000u, 0x7f800000u, 0xff800000u, 0x7fc00000u, 0xffc00000u, 0x7fc00001u,
                                       0xffc00001u, 0x7f800001u, 0xff800001u, 0x7fbfffffu, 0x00000001u, 0x80000001u,
                                       0x007fffffu, 0x00800000u, 0x7f7fffffu, 0xff7fffffu, 0x3f800000u, 0x3effffffu,
                                       0x7fffffffu, 0xffffffffu };
        return sp[rnd() % (sizeof sp / sizeof sp[0])];
    }
    case 5:   // near powers of ten
        f = powf(10.0f, (float)((int)(rnd() % 30) - 12));
        memcpy(&u, &f, 4);
        u += (unsigned)(rnd() % 5) - 2;
        return u;
    case 6:   // small integers
        f = (float)((int)(rnd() % 2049) - 1024);
        break;
    default:   // a unit-range value (colours, alphas, phases)
        f = (float)(rnd() % 16777217) / 16777216.0f * ((rnd() & 1) ? 1.0f : 255.0f);
        break;
    }
    memcpy(&u, &f, 4);
    return u;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 200000;
    rng_s = 0x9e3779b97f4a7c15ull ^ (unsigned long long)(argc > 2 ? atol(argv[2]) : 1) * 0x2545f4914f6cdd1dull;
    const char *tmp = argc > 3 ? argv[3] : "traces_a_difftest.tmp";
    char a[256], b[256];

    // ---- the number printing ----
    for (long i = 0; i < cases; i++) {
        unsigned fb = pick_float_bits();
        float f;
        memcpy(&f, &fb, 4);
        ms(a, sizeof a, "%g", f);
        ta_dt_fmt_gf(fb, 6, b, sizeof b);
        rows[0].n++;
        if (strcmp(a, b)) {
            char w[32];
            sprintf(w, "float %08x", fb);
            diff(rows[0], w, a, b);
        }
        ms(a, sizeof a, "%.9g", f);
        ta_dt_fmt_gf(fb, 9, b, sizeof b);
        rows[1].n++;
        if (strcmp(a, b)) {
            char w[32];
            sprintf(w, "float %08x", fb);
            diff(rows[1], w, a, b);
        }
        unsigned long long db = (i & 3) == 0 ? rnd() : ((unsigned long long)rnd() & 0x800fffffffffffffull) | ((unsigned long long)(1023 + (int)(rnd() % 80) - 40) << 52);
        double dv;
        memcpy(&dv, &db, 8);
        ms(a, sizeof a, "%g", dv);
        ta_dt_fmt_g(db, 6, b, sizeof b);
        rows[2].n++;
        if (strcmp(a, b)) {
            char w[40];
            sprintf(w, "double %016llx", db);
            diff(rows[2], w, a, b);
        }
        ms(a, sizeof a, "%.9g", dv);
        ta_dt_fmt_g(db, 9, b, sizeof b);
        rows[3].n++;
        if (strcmp(a, b)) {
            char w[40];
            sprintf(w, "double %016llx", db);
            diff(rows[3], w, a, b);
        }
        unsigned long long iv = rnd();
        switch (i % 6) {
        case 0: iv &= 0xff; break;
        case 1: iv = (unsigned long long)(long long)(int)(unsigned)iv; break;
        case 2: iv = 0x8000000000000000ull >> (rnd() % 64); break;
        case 3: iv = (unsigned long long)-(long long)(iv % 1000); break;
        default: break;
        }
        ms(a, sizeof a, "%d %u %x %08x %016llx %lld", (int)(unsigned)iv, (unsigned)iv, (unsigned)iv, (unsigned)iv, iv,
           (long long)iv);
        ta_dt_fmt_ints(iv, b, sizeof b);
        rows[5].n++;
        if (strcmp(a, b))
            diff(rows[5], "ints", a, b);
    }
    // fprintf (the screen trace's "%.9g", gr_trace's fprintf lines): a file in text mode, read back in binary, against
    // the Rust lines with CR LF.
    {
        const long n = cases / 8 + 1;
        unsigned long long s0 = rng_s;
        FILE *f = fopen(tmp, "w");
        if (!f) {
            printf("cannot write %s\n", tmp);
            return 2;
        }
        for (long i = 0; i < n; i++) {
            unsigned fb = pick_float_bits();
            float v;
            memcpy(&v, &fb, 4);
            fprintf(f, "%g,%.9g %016llx %08x %d\n", v, v, (unsigned long long)fb * 0x9e3779b97f4a7c15ull, fb, (int)fb);
        }
        fclose(f);
        f = fopen(tmp, "rb");
        rng_s = s0;
        static char line[512];
        long i = 0;
        for (; i < n; i++) {
            unsigned fb = pick_float_bits();
            char want[256], g1[64], g9[64], ints[160];
            ta_dt_fmt_gf(fb, 6, g1, sizeof g1);
            ta_dt_fmt_gf(fb, 9, g9, sizeof g9);
            ta_dt_fmt_ints((unsigned long long)fb * 0x9e3779b97f4a7c15ull, ints, sizeof ints);
            // ints: "%d %u %x %08x %016llx %lld": take the 16-digit field, then the float's own %08x / %d
            char *p = ints;
            for (int k = 0; k < 4; k++)
                p = strchr(p, ' ') + 1;
            *strchr(p, ' ') = 0;
            snprintf(want, sizeof want, "%s,%s %s ", g1, g9, p);
            size_t wl = strlen(want);
            ta_dt_fmt_ints(fb, ints, sizeof ints);
            p = ints;
            for (int k = 0; k < 3; k++)
                p = strchr(p, ' ') + 1;
            char *e = strchr(p, ' ');   // %08x
            memcpy(want + wl, p, (size_t)(e - p));
            wl += (size_t)(e - p);
            want[wl++] = ' ';
            e = strchr(ints, ' ');
            memcpy(want + wl, ints, (size_t)(e - ints));   // %d
            wl += (size_t)(e - ints);
            memcpy(want + wl, "\r\n", 3);
            if (!fgets(line, sizeof line, f))
                break;
            rows[4].n++;
            if (strcmp(line, want))
                diff(rows[4], "line", line, want);
        }
        fclose(f);
        remove(tmp);
    }

    // ---- the hashers: random operation sequences on the C++'s own hasher and the Rust one ----
    static unsigned char buf[4096];
    for (long i = 0; i < cases / 4 + 1; i++) {
        st_hasher sx = { 1469598103934665603ull };
        grt_hasher gx;
        gx.reset();
        unsigned long long rs = 1469598103934665603ull, rg = rs;
        int ops = 1 + (int)(rnd() % 12);
        for (int k = 0; k < ops; k++) {
            int op = (int)(rnd() % 7);
            size_t n = (size_t)(rnd() % ((rnd() & 3) ? 40 : 4000));
            for (size_t j = 0; j < n; j++)
                buf[j] = (unsigned char)((rnd() & 7) ? rnd() : 0);
            unsigned v = (unsigned)rnd();
            if (op == 2 && (rnd() & 1))
                v = 0x7f800000u | (v & ((rnd() & 1) ? 0x80000000u : 0x807fffffu));   // infinities and NaNs
            float fv;
            memcpy(&fv, &v, 4);
            switch (op) {
            case 0: sx.bytes(buf, n); gx.bytes(buf, n); break;
            case 1: sx.i((int)v); gx.i((int)v); break;
            case 2: gx.f(fv); break;
            case 3: gx.bulk(buf, n); break;
            case 4: gx.reset(); break;
            case 5: sx.s((const char *)buf, n); break;
            case 6: buf[n] = 0; gx.s((const char *)buf); break;
            }
            if (op <= 1 || op == 5)
                rs = ta_dt_hash(rs, op, buf, n, v);
            if (op != 5)
                rg = ta_dt_hash(rg, op, buf, n, v);
        }
        rows[6].n++;
        if (rs != sx.h) {
            snprintf(a, sizeof a, "%016llx", sx.h);
            snprintf(b, sizeof b, "%016llx", rs);
            diff(rows[6], "state", a, b);
        }
        rows[7].n++;
        if (rg != gx.h) {
            snprintf(a, sizeof a, "%016llx", gx.h);
            snprintf(b, sizeof b, "%016llx", rg);
            diff(rows[7], "state", a, b);
        }
    }

    // ---- the picture hash ----
    {
        long n = cases / 2000 + 4;
        for (long i = 0; i < n; i++) {
            int w, h;
            if (i % 16 == 0) {
                w = 1280;
                h = 720;
            } else {
                w = 1 + (int)(rnd() % 300);
                h = 1 + (int)(rnd() % 200);
            }
            unsigned char *px = (unsigned char *)malloc((size_t)w * h * 4 + 8);
            unsigned long long base = rnd();
            for (size_t j = 0; j < (size_t)w * h * 4; j++)
                px[j] = (rnd() & 1) ? (unsigned char)rnd() : (unsigned char)(base >> (j % 8 * 8));
            bool bu = (rnd() & 1) != 0;
            unsigned long long cc[9][16], all, rc[9 * 16];
            cpp_pix_hash(px, w, h, bu, cc, &all);
            unsigned long long rall = ta_dt_pix(px, w, h, bu ? 1 : 0, rc);
            rows[8].n++;
            bool same = rall == all;
            for (int k = 0; k < 9 * 16; k++)
                same = same && rc[k] == cc[k / 16][k % 16];
            if (!same) {
                snprintf(a, sizeof a, "%dx%d %016llx", w, h, all);
                snprintf(b, sizeof b, "%dx%d %016llx", w, h, rall);
                diff(rows[8], "picture", a, b);
            }
            free(px);
        }
    }

    long total = 0;
    for (row &r : rows) {
        printf("  %-12s %ld cases %ld differences\n", r.name, r.n, r.d);
        total += r.d;
    }
    printf("traces_a difftest: %ld differences\n", total);
    return total ? 1 : 0;
}
