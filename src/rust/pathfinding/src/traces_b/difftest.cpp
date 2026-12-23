// The C++ side of tools/rust-traces_b-difftest.mjs (round 14, stage 1, 2026-12-22): the C runtime's printf (the
// writers' fprintf, built with the 64-bit game's flags) against traces_b/fmt.rs, on edge values, whole ranges of
// floats and random ones. Not original code.
//   traces_b-difftest.exe <random cases> <seed> <fprintf file C++> <fprintf file Rust>
// The two files: the same values through fprintf (the writers' text-mode FILE path) and through the Rust buffers
// written with fwrite; the tool compares them byte for byte.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>

extern "C" {
size_t tbt_num(int kind, double v, long long i, char *dst);
unsigned long long tbt_fnv(const void *p, size_t n);
size_t tbt_word(int kind, const char *t, size_t cap, size_t max, char *dst);
}

static uint64_t rng = 88172645463325252ull;
static uint64_t next()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return rng;
}

static const char *NAMES[] = { "%.9g", "%d", "%u", "%lld", "%x", "%016llx", "%.6f" };
static long long calls[9], diffs[9];
static int shown;

static void cpp_num(int kind, double v, long long i, char *b)
{
    switch (kind) {
    case 0: snprintf(b, 64, "%.9g", v); break;
    case 1: snprintf(b, 64, "%d", (int)i); break;
    case 2: snprintf(b, 64, "%u", (unsigned)i); break;
    case 3: snprintf(b, 64, "%lld", i); break;
    case 4: snprintf(b, 64, "%x", (unsigned)i); break;
    case 6: snprintf(b, 400, "%.6f", v); break;
    default: snprintf(b, 64, "%016llx", (unsigned long long)i); break;
    }
}

static void check_num(int kind, double v, long long i)
{
    char a[400], r[400];
    cpp_num(kind, v, i, a);
    tbt_num(kind, v, i, r);
    calls[kind]++;
    if (strcmp(a, r)) {
        diffs[kind]++;
        if (shown++ < 20)
            printf("%s differs: %a / %lld: C++ \"%s\" Rust \"%s\"\n", NAMES[kind], v, i, a, r);
    }
}

static void check_float(float f) { check_num(0, (double)f, 0); check_num(6, (double)f, 0); }
static void check_bits(uint32_t u)
{
    float f;
    memcpy(&f, &u, 4);
    check_float(f);
}

// sound_trace.cpp's sl_word and file_trace.cpp's ft_word, into a buffer (the same tests, the same order).
static size_t ref_sl_word(char *o, const char *t, size_t max)
{
    size_t k = 0, n = 0;
    if (t)
        for (; t[k] && k < max; k++) {
            unsigned char c = (unsigned char)t[k];
            o[n++] = (c <= ' ' || c >= 0x7f) ? '_' : (char)c;
        }
    if (k == 0)
        o[n++] = '~';
    o[n] = 0;
    return n;
}
static void ref_ft_word(char *out, size_t cap, const char *t, size_t max)
{
    size_t k = 0;
    if (t)
        for (size_t j = 0; t[j] && j < max && k + 1 < cap; j++) {
            unsigned char c = (unsigned char)t[j];
            out[k++] = (c <= ' ' || c >= 0x7f || c == '%') ? '_' : (char)c;
        }
    if (k == 0 && k + 1 < cap)
        out[k++] = '~';
    out[k] = 0;
}

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 2000000;
    rng ^= (uint64_t)(argc > 2 ? atoll(argv[2]) : 1) * 0x9e3779b97f4a7c15ull;
    // Floats: the edges, every float of three whole ranges (the 9-digit ties of [2^20, 2^24); the %e / %f switches at
    // 1e-4 and 1e9), the denormals' edges, NaN patterns, random bit patterns and random doubles.
    static const uint32_t edge[] = { 0, 0x80000000u, 0x7f800000u, 0xff800000u, 0x7fc00000u, 0xffc00000u, 0x7f800001u, 0xff800001u,
                                     0x7fffffffu, 0xffffffffu, 0x7fc00001u, 0xffc00001u, 1, 0x80000001u, 0x007fffffu, 0x00800000u,
                                     0x7f7fffffu, 0xff7fffffu, 0x3f800000u, 0xbf800000u, 0x3f000000u };
    for (uint32_t e : edge)
        check_bits(e);
    for (uint32_t u = 0x49800000u; u < 0x4b800000u; u++)       // [2^20, 2^24)
        check_bits(u);
    for (float f = 9.0e-5f; f < 1.1e-4f; f = nextafterf(f, 1.0f))
        check_float(f), check_float(-f);
    for (float f = 9.0e8f; f < 1.1e9f; f = nextafterf(f, 2e9f))
        check_float(f);
    for (uint32_t u = 0; u < 0x20000u; u++)
        check_bits(u), check_bits(0x80000000u | (u << 7));
    for (long long n = 0; n < cases; n++) {
        check_bits((uint32_t)next());
        double d;
        uint64_t b = next();
        memcpy(&d, &b, 8);
        check_num(0, d, 0);
        check_num(0, (double)(int)(next() % 2000001 - 1000000) / 64.0, 0);
    }
    // Integers.
    static const long long iedge[] = { 0, 1, -1, 9, 10, 99, 100, 2147483647ll, -2147483647ll - 1, 4294967295ll, 0x7fffffffffffffffll,
                                       (long long)0x8000000000000000ull, 15, 16, 255, 256 };
    for (long long v : iedge)
        for (int k = 1; k < 6; k++)
            check_num(k, 0, v);
    for (long long n = 0; n < cases; n++) {
        long long v = (long long)next();
        int sh = (int)(next() % 64);
        for (int k = 1; k < 6; k++)
            check_num(k, 0, v >> sh);
    }
    // FNV-1a.
    {
        unsigned char buf[300];
        for (long long n = 0; n < cases / 20; n++) {
            size_t len = next() % 300;
            for (size_t j = 0; j < len; j++)
                buf[j] = (unsigned char)next();
            unsigned long long h = 1469598103934665603ull;
            for (size_t j = 0; j < len; j++)
                h = (h ^ buf[j]) * 1099511628211ull;
            calls[7]++;
            if (h != tbt_fnv(buf, len)) {
                diffs[7]++;
                if (shown++ < 20)
                    printf("fnv differs at length %zu\n", len);
            }
        }
    }
    // The words: random bytes (with NUL, space, '%', 0x7f and up), random max and cap.
    {
        char t[1200], a[2100], r[2100];
        for (long long n = 0; n < cases / 10; n++) {
            size_t len = next() % 1100;
            for (size_t j = 0; j < len; j++) {
                unsigned v = (unsigned)(next() % 100);
                t[j] = v < 3 ? 0 : v < 6 ? ' ' : v < 9 ? '%' : v < 12 ? (char)(0x7f + next() % 0x81) : v < 14 ? (char)(1 + next() % 31) : (char)('a' + v % 26);
            }
            t[len] = 0;
            size_t max = next() % 1100, cap = 1 + next() % 1100;
            const char *src = (next() % 50) ? t : NULL;
            ref_sl_word(a, src, max);
            tbt_word(0, src, cap, max, r);
            calls[8]++;
            if (strcmp(a, r)) {
                diffs[8]++;
                if (shown++ < 20)
                    printf("sl_word differs (max %zu)\n", max);
            }
            ref_ft_word(a, cap, src, max);
            tbt_word(1, src, cap, max, r);
            calls[8]++;
            if (strcmp(a, r)) {
                diffs[8]++;
                if (shown++ < 20)
                    printf("ft_word differs (max %zu cap %zu)\n", max, cap);
            }
        }
    }
    // The fprintf path: the same random floats and ints, one per line, to two text-mode files.
    if (argc > 4) {
        FILE *fc = fopen(argv[3], "w"), *fr = fopen(argv[4], "w");
        if (!fc || !fr) {
            printf("cannot write the fprintf files\n");
            return 2;
        }
        uint64_t save = rng;   // both sides draw the same values
        for (int n = 0; n < 300000; n++) {
            uint32_t u = (uint32_t)next();
            float f;
            memcpy(&f, &u, 4);
            fprintf(fc, "%d %.9g %u %016llx\n", (int)u, (double)f, u, (unsigned long long)next());
        }
        fclose(fc);
        rng = save;
        for (int n = 0; n < 300000; n++) {
            uint32_t u = (uint32_t)next();
            float f;
            memcpy(&f, &u, 4);
            char line[200];
            size_t k = 0;
            k += tbt_num(1, 0, (int)u, line + k); line[k++] = ' ';
            k += tbt_num(0, (double)f, 0, line + k); line[k++] = ' ';
            k += tbt_num(2, 0, u, line + k); line[k++] = ' ';
            k += tbt_num(5, 0, (long long)next(), line + k); line[k++] = '\n';
            fwrite(line, 1, k, fr);
        }
        fclose(fr);
    }
    long long total = 0;
    static const char *ROWS[] = { "%.9g", "%d", "%u", "%lld", "%x", "%016llx", "%.6f", "fnv1a", "words" };
    for (int k = 0; k < 9; k++) {
        printf("  %-8s %lld calls %lld differences\n", ROWS[k], calls[k], diffs[k]);
        total += diffs[k];
    }
    printf("traces_b difftest: %lld differences\n", total);
    return total ? 1 : 0;
}
