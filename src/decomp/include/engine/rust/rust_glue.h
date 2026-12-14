// engine/rust/rust_glue.h - the shared helpers of the Rust port's glue files (modern/rust_<module>.cpp), 2026-12-13.
// Not original source. Used only by the glue of the 64-bit build made with tools/link-build.mjs --rust / --rust-check
// (docs/future/rust-port.md); the brief for a porting agent is src/rust/notes/README.md, "Shared helpers".
//
// Header-only, every function static or inline, all state in the including file: the out-of-game tests
// (tools/rust-*-difftest.mjs) link one glue file with its unit and their stand-ins, never a shared .cpp.
//
// What it gives (each piece can be used alone):
//   1. rg_module: a module's name, function names and counters (the Rust's invocations, C++ calls, compared calls,
//      differences, which functions are compared), and the depth guard of the check mode;
//   2. rg_report / rg_tick: the counters' report to experimental.log (a total line, the per-function lines, the NOT
//      CALLED lines), every 5 s and at exit. The line formats are the round-1 modules', chosen per module by an
//      rg_report_fmt, so no parser had to change;
//   3. rg_check: one comparison's difference text (rg_ck_i / rg_ck_f / rg_ck_p / rg_ck_floats / rg_note), the
//      throttle (the first 10 differences per function, then every 1000th) and the "differs" log line;
//   4. rg_snapshot: the state a call can write, as a list of named byte ranges, saved before the first side, written
//      back before the second, compared after it (first differing 32-bit word per range); optionally with the rand
//      state (64-bit build: modern/repro_rand.h), so functions that draw random numbers can be compared;
//   5. RG_CPP_REF: the cast to a C++ reference body of a member function (the window device, see the README).
// The Rust side's counterpart is src/rust/pathfinding/src/glue.rs (the 16-byte aligned counters, the rounding helpers).
#ifndef ENGINE_RUST_RUST_GLUE_H
#define ENGINE_RUST_RUST_GLUE_H

#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdlib.h>
#include <stddef.h>
#ifdef FIXED_BUILD
#include <windows.h>
#include "experimental/experimental.h"
#endif
#ifdef _WIN64
#include "modern/repro_rand.h"
#endif

// ---- Small things ---------------------------------------------------------------------------------------------------

// Appends to a fixed buffer; never writes past it (a full buffer drops the rest).
static inline void rg_append(char *buf, size_t cap, int *n, const char *fmt, ...)
{
    if (*n < 0 || (size_t)*n >= cap - 1)
        return;
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(buf + *n, cap - (size_t)*n, fmt, ap);
    va_end(ap);
    if (k > 0)
        *n = (size_t)(*n + k) < cap - 1 ? *n + k : (int)(cap - 1);
}

static inline unsigned rg_fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
// Floats compare by bits, except that two NaNs count as equal (the NaN payload depends on an SSE operation's operand
// order, which neither compiler promises).
static inline bool rg_feq(float a, float b) { return rg_fbits(a) == rg_fbits(b) || (a != a && b != b); }
static inline bool rg_is_nan_bits(unsigned w) { return (w & 0x7f800000u) == 0x7f800000u && (w & 0x007fffffu) != 0; }

// The cast from a public object to the C++ reference class of the window device (README, "Shared helpers"): a class
// derived from the public one with no data of its own, whose members are the unit's C++ bodies.
#define RG_CPP_REF(Ref, p) static_cast<Ref *>(p)

// ---- The module ----------------------------------------------------------------------------------------------------

struct rg_module {
    const char *name;                 // the log prefix: "rust <name>: "
    int count;                        // functions
    const char *const *fn_names;
    const unsigned long long *rs;     // the Rust's counters (rs_<module>_counters), one per function first
    unsigned long long *cpp;          // C++ calls (outermost entries of the public names, and nested calls)
    unsigned long long *checks;       // compared calls
    unsigned long long *diffs;        // compared calls that differed
    const unsigned char *checked;     // NULL: every function compared; else 1 = compared, 0 = trace-only
    int depth;                        // > 0 while an outermost comparison runs
};
// The counter arrays of a module with N functions, as file statics of the including glue file.
#define RG_COUNTERS(N) static unsigned long long cpp_calls[N], fn_checks[N], fn_diffs[N]
// The module record over them: RG_MODULE(M, "matrix", F_COUNT, fn_names, rs_matrix_counters, NULL).
#define RG_MODULE(var, name, N, names, rs_counters, checked)                                                         \
    static rg_module var = { name, N, names, rs_counters, cpp_calls, fn_checks, fn_diffs, checked, 0 }

static inline unsigned long long rg_total_diffs(const rg_module *m)
{
    unsigned long long d = 0;
    for (int f = 0; f < m->count; f++)
        d += m->diffs[f];
    return d;
}

// The depth guard: true (and the call counted as a C++ call) when a comparison of this module is running, so the
// caller runs the C++ body alone.
static inline bool rg_nested(rg_module *m, int f)
{
    if (m->depth) {
        m->cpp[f]++;
        return true;
    }
    return false;
}
// A trace-only function in the check build: the C++ alone, counted.
#define RG_TRACE_ONLY(m, f, expr) do { (m)->cpp[f]++; return expr; } while (0)
// The depth guard as a statement: runs `expr` (the C++ body) and returns when nested.
#define RG_NESTED(m, f, expr) do { if (rg_nested(m, f)) return expr; } while (0)

// ---- The report -------------------------------------------------------------------------------------------------------

#ifdef FIXED_BUILD
enum { RG_NC_PER_SIDE, RG_NC_BOTH };
// The report's layout. Zero / NULL fields take the common form.
struct rg_report_fmt {
    int per_line;                   // functions per "per function" line (default 6)
    bool col_compared;              // check columns "Rust calls/C++ calls/compared/differences" (else without compared)
    bool tag_checked;               // "name(c)" / "name(t)" in the check build's per-function lines
    const char *columns;            // the check build's column header (default by col_compared)
    const char *compared_note;      // after "compared calls" in the total line
    const char *rust_note;          // after "Rust calls" in the total line (both builds)
    const char *cpp_word;           // default "C++ calls"
    int not_called;                 // RG_NC_PER_SIDE (a line per side) or RG_NC_BOTH (one line: no call on either)
    bool nc_skip_trace;             // the check build's Rust-side NOT CALLED line leaves out the trace-only functions
    const char *nc_rust_note;       // after "Rust side" in the check build
    const char *nc_both_note;       // RG_NC_BOTH, check build: after the count
    bool nc_cap;                    // stop listing 64 bytes before the end of a 1000-byte line (the matrix module's)
};

// The counters since the start. `check`: the --rust-check build. `extra`: appended to the total line (may be NULL).
static void rg_report(const rg_module *m, const rg_report_fmt *fmt, bool check, const char *when, const char *extra)
{
    const int per = fmt->per_line ? fmt->per_line : 6;
    const char *cpp_word = fmt->cpp_word ? fmt->cpp_word : "C++ calls";
    const char *rust_note = fmt->rust_note ? fmt->rust_note : "";
    if (!extra)
        extra = "";
    unsigned long long checks = 0, diffs = 0, rs = 0, cpp = 0;
    for (int f = 0; f < m->count; f++) {
        checks += m->checks[f];
        diffs += m->diffs[f];
        rs += m->rs[f];
        cpp += m->cpp[f];
    }
    if (check)
        exp_log("rust %s: %s: %llu differences in %llu compared calls%s; %llu Rust calls%s, %llu %s%s", m->name, when, diffs,
                checks, fmt->compared_note ? fmt->compared_note : "", rs, rust_note, cpp, cpp_word, extra);
    else
        exp_log("rust %s: %s: %llu Rust calls%s%s", m->name, when, rs, rust_note, extra);
    const char *columns = !check ? "Rust calls"
                          : fmt->columns ? fmt->columns
                          : fmt->col_compared ? "Rust calls/C++ calls/compared/differences"
                                              : "Rust calls/C++ calls/differences";
    for (int f0 = 0; f0 < m->count; f0 += per) {
        char line[1024];
        int n = 0;
        line[0] = 0;
        for (int f = f0; f < m->count && f < f0 + per; f++) {
            if (!check)
                rg_append(line, sizeof line, &n, " %s %llu", m->fn_names[f], m->rs[f]);
            else if (fmt->col_compared)
                rg_append(line, sizeof line, &n, " %s %llu/%llu/%llu/%llu", m->fn_names[f], m->rs[f], m->cpp[f], m->checks[f],
                          m->diffs[f]);
            else if (fmt->tag_checked)
                rg_append(line, sizeof line, &n, " %s(%c) %llu/%llu/%llu", m->fn_names[f],
                          m->checked && !m->checked[f] ? 't' : 'c', m->rs[f], m->cpp[f], m->diffs[f]);
            else
                rg_append(line, sizeof line, &n, " %s %llu/%llu/%llu", m->fn_names[f], m->rs[f], m->cpp[f], m->diffs[f]);
        }
        exp_log("rust %s: %s: per function (%s):%s", m->name, when, columns, line);
    }
    // The functions nobody called, so they stand out.
    const size_t cap = fmt->nc_cap ? 1000 - 64 : 2048;
    if (fmt->not_called == RG_NC_BOTH) {
        char line[2048];
        int n = 0, k = 0;
        line[0] = 0;
        for (int f = 0; f < m->count; f++)
            if (m->rs[f] == 0 && m->cpp[f] == 0 && (size_t)n < cap) {
                rg_append(line, sizeof line, &n, "%s%s", k ? ", " : " ", m->fn_names[f]);
                k++;
            }
        if (k)
            exp_log("rust %s: %s: NOT CALLED (%d functions%s):%s", m->name, when, k,
                    check && fmt->nc_both_note ? fmt->nc_both_note : "", line);
        return;
    }
    for (int side = 0; side < (check ? 2 : 1); side++) {
        char line[2048];
        int n = 0, k = 0;
        line[0] = 0;
        for (int f = 0; f < m->count; f++) {
            if (check && side == 0 && fmt->nc_skip_trace && m->checked && !m->checked[f])
                continue;   // a trace-only function runs no Rust in the check build
            if ((side ? m->cpp[f] : m->rs[f]) == 0 && (size_t)n < cap) {
                rg_append(line, sizeof line, &n, "%s%s", k ? ", " : " ", m->fn_names[f]);
                k++;
            }
        }
        if (k)
            exp_log("rust %s: %s: NOT CALLED (%s side%s, %d functions):%s", m->name, when, side ? "C++" : "Rust",
                    check && !side && fmt->nc_rust_note ? fmt->nc_rust_note : "", k, line);
    }
}

// The frame hook's clock: returns 1 at the first call (atexit(at_exit) is registered; the caller logs its banner),
// 2 every 5 s after (the caller reports), else 0.
struct rg_ticker {
    DWORD last;
    bool started;
};
static inline int rg_tick(rg_ticker *t, void (*at_exit)())
{
    DWORD now = GetTickCount();
    if (!t->started) {
        t->started = true;
        t->last = now;
        atexit(at_exit);
        return 1;
    }
    if (now - t->last >= 5000) {
        t->last = now;
        return 2;
    }
    return 0;
}
#endif // FIXED_BUILD

// ---- One comparison ---------------------------------------------------------------------------------------------------

struct rg_check {
    rg_module *m;
    int f;
    int n;
    char why[512];
};
static inline void rg_note(rg_check *c, const char *fmt, ...)
{
    if (c->n >= (int)sizeof c->why - 1)
        return;
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(c->why + c->n, sizeof c->why - c->n, fmt, ap);
    va_end(ap);
    if (k > 0)
        c->n += k;
    if (c->n > (int)sizeof c->why - 1)
        c->n = (int)sizeof c->why - 1;
}
static inline void rg_ck_i(rg_check *c, const char *what, long long r, long long k)
{
    if (r != k)
        rg_note(c, " %s rs %lld cpp %lld;", what, r, k);
}
static inline void rg_ck_p(rg_check *c, const char *what, const void *r, const void *k)
{
    if (r != k)
        rg_note(c, " %s rs %p cpp %p;", what, r, k);
}
// The first differing float of two arrays (NaN-equal).
static inline void rg_ck_floats(rg_check *c, const char *what, const float *r, const float *k, int count)
{
    for (int i = 0; i < count; i++)
        if (!rg_feq(r[i], k[i])) {
            rg_note(c, " %s[%d] rs %08x cpp %08x;", what, i, rg_fbits(r[i]), rg_fbits(k[i]));
            return;
        }
}
static inline void rg_ck_f(rg_check *c, const char *what, float r, float k)
{
    if (!rg_feq(r, k))
        rg_note(c, " %s rs %08x cpp %08x;", what, rg_fbits(r), rg_fbits(k));
}

// Starts an outermost comparison: depth up, the call counted as compared.
static inline void rg_begin(rg_check *c, rg_module *m, int f)
{
    c->m = m;
    c->f = f;
    c->n = 0;
    c->why[0] = 0;
    m->depth++;
    m->checks[f]++;
}
// Ends it: depth down; when the sides differed the difference is counted, and true is returned when it is to be
// logged (the first 10 per function, then every 1000th).
static inline bool rg_end(rg_check *c)
{
    c->m->depth--;
    if (!c->n)
        return false;
    unsigned long long d = ++c->m->diffs[c->f];
    return d <= 10 || d % 1000 == 0;
}
#ifdef FIXED_BUILD
// "rust <module>: <function> differs (#<d> of <checks> " followed by the caller's text (its wording, e.g.
// "compared calls):%s inputs %s", is the module's own).
static void rg_log_diff(const rg_check *c, const char *fmt, ...)
{
    char tail[900];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(tail, sizeof tail, fmt, ap);
    va_end(ap);
    exp_log("rust %s: %s differs (#%llu of %llu %s", c->m->name, c->m->fn_names[c->f], c->m->diffs[c->f],
            c->m->checks[c->f], tail);
}
#endif

// ---- The rand state (64-bit build) --------------------------------------------------------------------------------------

#ifdef _WIN64
// A function that draws random numbers, run twice: rg_rand_save before the first side, rg_rand_mid after it (its end
// state kept, the saved one written back), rg_rand_compare after the second side (the draws and end states of both
// must be equal). The state, the call count and the trace's rand log length move together (modern/repro_rand.h), so
// after the call the trace reads as if only the second side had run. Nests: an inner comparison restores what it
// changed before the outer one reads the state.
struct rg_rand {
    repro_rand_state s0, first;
};
static inline void rg_rand_save(rg_rand *r) { repro_rand_get(&r->s0); }
static inline void rg_rand_mid(rg_rand *r)
{
    repro_rand_get(&r->first);
    repro_rand_set(&r->s0);
}
static inline void rg_rand_compare(const rg_rand *r, rg_check *c, bool rust_first)
{
    repro_rand_state now;
    repro_rand_get(&now);
    if (now.holdrand != r->first.holdrand || now.calls != r->first.calls) {
        const repro_rand_state &rs = rust_first ? r->first : now, &cp = rust_first ? now : r->first;
        rg_note(c, " rand rs %08x (%u draws) cpp %08x (%u draws);", rs.holdrand, rs.calls - r->s0.calls, cp.holdrand,
                cp.calls - r->s0.calls);
    }
}
#endif

// ---- The snapshot -----------------------------------------------------------------------------------------------------

#ifndef RG_SNAP_RANGES
#define RG_SNAP_RANGES 64
#endif
#ifndef RG_SNAP_BYTES
#define RG_SNAP_BYTES 32768
#endif

// The state one call can write, as named byte ranges. The order of a comparison (Rust first; the C++-first order is
// the same with the roles swapped):
//   rg_snap_clear(s); rg_snap_add(...) for every range (and rg_snap_rand(s) for the rand state); rg_snap_save(s);
//   <first side>; rg_snap_mid(s);   // the first side's state kept, the saved state written back
//   <second side>;                  // its state stays: the game goes on with it
//   rg_snap_compare(s, &c, true);   // notes " name +0xOFF rs X cpp Y;" per differing range, and the rand state
struct rg_snapshot {
    struct range {
        const char *name;
        void *p;
        size_t n, off;
    } r[RG_SNAP_RANGES];
    int nr;
    size_t total;
    unsigned long long overflow;     // ranges that did not fit (not saved, not compared): a difference is reported
    unsigned long long overflow0;    // overflow at rg_snap_clear
    unsigned char s0[RG_SNAP_BYTES], first[RG_SNAP_BYTES];
    bool with_rand;
#ifdef _WIN64
    rg_rand rnd;
#endif
};
static inline void rg_snap_clear(rg_snapshot *s)
{
    s->nr = 0;
    s->total = 0;
    s->with_rand = false;
    s->overflow0 = s->overflow;
}
// A range; one already in the list (same start and size) is not added twice.
static inline void rg_snap_add(rg_snapshot *s, const char *name, void *p, size_t n)
{
    if (!p || !n)
        return;
    for (int i = 0; i < s->nr; i++)
        if (s->r[i].p == p && s->r[i].n == n)
            return;
    if (s->nr >= RG_SNAP_RANGES || s->total + n > RG_SNAP_BYTES) {
        s->overflow++;
        return;
    }
    s->r[s->nr].name = name;
    s->r[s->nr].p = p;
    s->r[s->nr].n = n;
    s->r[s->nr].off = s->total;
    s->total += n;
    s->nr++;
}
#define RG_SNAP_VAR(s, v) rg_snap_add(s, #v, (void *)&(v), sizeof(v))
// The rand state too (64-bit build; nothing elsewhere: the CRT's state cannot be read).
static inline void rg_snap_rand(rg_snapshot *s)
{
#ifdef _WIN64
    s->with_rand = true;
#else
    (void)s;
#endif
}
static inline void rg_snap_copy_out(const rg_snapshot *s, unsigned char *buf)
{
    for (int i = 0; i < s->nr; i++)
        memcpy(buf + s->r[i].off, s->r[i].p, s->r[i].n);
}
static inline void rg_snap_copy_in(const rg_snapshot *s, const unsigned char *buf)
{
    for (int i = 0; i < s->nr; i++)
        memcpy(s->r[i].p, buf + s->r[i].off, s->r[i].n);
}
static inline void rg_snap_save(rg_snapshot *s)
{
    rg_snap_copy_out(s, s->s0);
#ifdef _WIN64
    if (s->with_rand)
        rg_rand_save(&s->rnd);
#endif
}
static inline void rg_snap_mid(rg_snapshot *s)
{
    rg_snap_copy_out(s, s->first);
    rg_snap_copy_in(s, s->s0);
#ifdef _WIN64
    if (s->with_rand)
        rg_rand_mid(&s->rnd);
#endif
}
// After the second side: the first side's state against the live one, byte by byte (the first differing 32-bit word
// of each range is noted). rust_first: the first side was the Rust (names the values "rs" / "cpp" accordingly).
static inline void rg_snap_compare(const rg_snapshot *s, rg_check *c, bool rust_first)
{
    // A range that did not fit was not written back after the first side: the check is not sound for this call.
    if (s->overflow != s->overflow0)
        rg_note(c, " snapshot full (%llu ranges not saved: raise RG_SNAP_RANGES / RG_SNAP_BYTES);", s->overflow - s->overflow0);
    for (int i = 0; i < s->nr; i++) {
        const rg_snapshot::range &g = s->r[i];
        const unsigned char *a = s->first + g.off, *b = (const unsigned char *)g.p;
        if (!memcmp(a, b, g.n))
            continue;
        size_t o = 0;
        while (o < g.n && a[o] == b[o])
            o++;
        o &= ~(size_t)3;
        unsigned x = 0, y = 0;
        memcpy(&x, a + o, g.n - o >= 4 ? 4 : g.n - o);
        memcpy(&y, b + o, g.n - o >= 4 ? 4 : g.n - o);
        rg_note(c, " %s +0x%x rs %08x cpp %08x;", g.name, (unsigned)o, rust_first ? x : y, rust_first ? y : x);
    }
#ifdef _WIN64
    if (s->with_rand)
        rg_rand_compare(&s->rnd, c, rust_first);
#endif
}

#endif // ENGINE_RUST_RUST_GLUE_H
