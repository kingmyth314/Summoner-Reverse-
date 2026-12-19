// The parse_strings module's differential test (Rust port round 5, 2026-12-15; src/rust/notes/parse_strings.md). Built by
// tools/rust-parse_strings-difftest.mjs with the 64-bit build's clang flags: the units vsdk/parse.cpp,
// vsdk/unnamed_string_0x5566e0.cpp and vsdk/plainstring.cpp with RUST_PARSE_STRINGS (their bodies the cpp_* reference
// functions), the glue in check mode (modern/rust_parse_strings.cpp with RUST_PARSE_STRINGS_CHECK), the module's Rust
// alone (difftest_root.rs) and the stand-ins below. No game files are built in; table files can be passed.
//
//   rust-parse_strings-difftest.exe [rounds (200)] [seed (1)] [table files...]
//
// Every function is compared directly: the Rust export and the C++ reference body each run on their own copy of the
// state (the TextFile, the Strings, the buffers), under a DebugError stand-in that records the message and jumps out, so
// the error paths (missing tokens, overlong strings, unterminated quotes, bad flag names) are compared too: message, line
// and the state at the error. Calls that do not end in an error also go through the public name, which is the check-mode
// glue (Rust, then C++, compared there; its differences count in the same row). The texts: synthetic tables built from
// the token kinds the game's tables use (comments, CR LF, numbers of every form, quoted strings, vectors, matrices,
// lists, flags, multiline blocks) with deliberate faults, every table file given on the command line (read as bytes, CR
// kept), and their truncations. Each text sits between guard bytes ('q' before, NUL then 'z' after): the original's
// out-of-range reads (Error's 40-byte copy, a hex number at the very end, the multiline trim) read them the same on both
// sides. One row per function: "<name> <N> cases <D> differences". Exit code 0 only when there is no difference.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "vsdk/parse/parse.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/crc32.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "engine/rust/parse_strings_rust.h"

#define TFC(p) static_cast<TextFile_ps_cpp *>(p)
#define STC(p) static_cast<String_ps_cpp *>(p)
#define TBC(p) static_cast<TextBuffer_ps_cpp *>(p)

extern "C" void rust_parse_strings_test_reset();
extern "C" void rust_parse_strings_test_depth(int d);
extern "C" const char *rust_parse_strings_function_name(int f);
extern "C" void rust_parse_strings_function_counts(int f, unsigned long long *checks, unsigned long long *diffs,
                                                   unsigned long long *cpp, unsigned long long *rs);

// ---- Stand-ins --------------------------------------------------------------------------------------------------------

static void *jb[5];
static bool in_jb;
static char err_text[4096];
static int err_count;
void DebugError(const char *file, int line, const char *msg)
{
    snprintf(err_text, sizeof err_text, "%s|%d|%s", file, line, msg);
    err_count++;
    if (in_jb)
        __builtin_longjmp(jb, 1);
    fprintf(stderr, "DebugError outside a test: %s\n", err_text);
    exit(3);
}
static int exp_log_lines;
void exp_log(const char *fmt, ...)
{
    if (exp_log_lines++ < 40) {
        va_list ap;
        va_start(ap, fmt);
        vfprintf(stderr, fmt, ap);
        va_end(ap);
        fputc('\n', stderr);
    }
}
static Mempool *fake_pool;
Mempool *get_current_mempool() { return fake_pool; }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    if (len < 0)
        len = (int)strlen(s);
    int x = 0;
    for (int i = 0; i < len && s[i]; i++)
        x += 3 + ((unsigned char)s[i] % 5) + (font > 0 ? font : 0);
    *w = x;
    *h = 12;
}
// A log of the File / packfile / common block calls, compared between the sides.
static char call_log[1 << 16];
static size_t call_log_n;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(call_log + call_log_n, sizeof call_log - call_log_n, fmt, ap);
    va_end(ap);
    if (k > 0)
        call_log_n = call_log_n + k < sizeof call_log - 1 ? call_log_n + k : sizeof call_log - 1;
}
File::File() {}
File::~File() {}
int File::open(const char *, int, int) { return -1; }
int File::close() { return 0; }
int File::size(const char *, int) { return 0; }
int File::read(void *, int, int, int) { return 0; }
void File::write_line(const char *text, int len)
{
    if (!text)
        logf("[NULL %d]", len);
    else if (len < 0)
        logf("[%d:%s]", len, text);
    else
        logf("[%d:%.*s]", len, len, text);
}
void Crc32::init() { value = 0; }
unsigned int Crc32::update(const void *, int) { return value; }
// parse.cpp's FileTrace hook (round 6, c54f8593): nothing to trace out of the game (added 2026-12-18; the test had not
// linked since).
void modern_ft_table_open(const char *, const char *, int) {}
void *allocate_in_commonblock(int size) { return malloc((size_t)size + 1); }
void deallocate_from_commonblock(void *p) { logf("[dealloc %p]", p); }
static int packfile_result;
int packfile_read_whole_file(char *buf, int size, const char *name)
{
    logf("[read %p %d %s]", (void *)buf, size, name);
    return packfile_result;
}
int packfile_find_in_packfile(const char *, const char *, int *, int *) { return 0; }

// ---- Random ------------------------------------------------------------------------------------------------------------

static uint64_t rng = 1;
static uint32_t rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (uint32_t)(rng >> 16);
}
static int rn(int n) { return n > 0 ? (int)(rnd() % (uint32_t)n) : 0; }

// ---- Rows --------------------------------------------------------------------------------------------------------------

static unsigned long long d_cases[PS_COUNT], d_diffs[PS_COUNT];
static int shown;
static char case_desc[256];   // the TextFile case's arguments and text, printed with its differences
static void diff(int f, const char *fmt, ...)
{
    d_diffs[f]++;
    if (shown++ < 30) {
        va_list ap;
        va_start(ap, fmt);
        fprintf(stderr, "%s differs: ", rust_parse_strings_function_name(f));
        vfprintf(stderr, fmt, ap);
        va_end(ap);
        fprintf(stderr, "%s\n", case_desc);
    }
}

// ---- Strings (raw: no constructor or destructor of String runs in the test) -------------------------------------------

static String *str_raw(void *mem) { return (String *)mem; }
static size_t str_cap(const String *s)
{
    size_t n = strlen(s->buf);
    return (s->max_len > 0 && (size_t)s->max_len > n ? (size_t)s->max_len : n) + 1;
}
static void str_set(String *d, int max_len, const char *text)
{
    d->max_len = max_len;
    d->buf = NULL;
    if (text) {
        size_t n = strlen(text), cap = (max_len > 0 && (size_t)max_len > n ? (size_t)max_len : n) + 1;
        d->buf = new char[cap];
        memset(d->buf, 'w', cap);
        memcpy(d->buf, text, n + 1);
    }
}
static void str_dup(String *d, const String *s)
{
    d->max_len = s->max_len;
    d->buf = NULL;
    if (s->buf) {
        size_t cap = str_cap(s);
        d->buf = new char[cap];
        memcpy(d->buf, s->buf, cap);
    }
}
static void str_drop(String *d)
{
    if (d->buf)
        delete d->buf;
    d->buf = NULL;
}
static bool cmp_tail = true;   // false after alloc: the bytes past the terminator are uninitialised
static bool str_same(const String *a, const String *b)
{
    if (a->max_len != b->max_len || (a->buf == NULL) != (b->buf == NULL))
        return false;
    if (!a->buf)
        return true;
    size_t ca = cmp_tail ? str_cap(a) : strlen(a->buf) + 1, cb = cmp_tail ? str_cap(b) : strlen(b->buf) + 1;
    return ca == cb && memcmp(a->buf, b->buf, ca) == 0;
}

// ---- The texts ---------------------------------------------------------------------------------------------------------

struct Text {
    char *mem;     // guard, text, NUL, guard
    char *buf;
    int size;
};
enum { GUARD = 256 };
static Text make_text(const char *s, int n)
{
    Text t;
    t.mem = (char *)malloc((size_t)n + 2 * GUARD + 1);
    memset(t.mem, 'q', GUARD);
    t.buf = t.mem + GUARD;
    memcpy(t.buf, s, (size_t)n);
    t.buf[n] = 0;
    memset(t.buf + n + 1, 'z', GUARD);
    t.size = n;
    return t;
}

static const char *const tokens[] = {
    " ", "  ", "\t", "\r\n", "\r\n", "\r", "\n", "\x0b", "\x0c", "// a comment\r\n", "/* block\r\n comment */", "/* open", "/",
    "*", "*/", "123", "-45", "0", "007", "0x1F", "0XfF", "0x", "-0x10", "2147483647", "4294967296", "99999999999", "1.5",
    "-0.25", ".5", "-.75", "3.", "0.1", "12.3456789", "1.0000001", "16777217.5", "--1", "-", "\"name\"", "\"\"",
    "\"a b c\"", "\"alpha\"", "\"Beta\" ", "( \"alpha\" \"gamma\" \"delta\" )", "( \"a\" \"b c\" )", "( 7 0x1f -3 )", "\"unterminated", "\" spaced\"", "\"x\"", "\"" , "< 1, 2, 3 >", "<1 2 3>", "< 1.5,-2.25, .5>", "< 1, 2",
    "[ < 1, 0, 0 >, < 0, 1, 0 >, < 0, 0, 1 > ]", "[ <1 2 3> <4 5 6> ]", "( \"alpha\" \"beta\" )", "( 1 2 0x3 -4 )",
    "( 1.5 2 -3.25 )", "( \"gamma\" )", "( \"bogus\" )", "()", "(", ")", "true", "false", "yes", "no", "TRUE", "No",
    "maybe", "$name:", "$end", "$end text", "#end", "$Flags:", "+", ",", ";", "\xe9t\xe9", "\x85", "\x01", "word", "Word2",
    "_x", "x\r\ny\r\n$end", "text with spaces   \r\n  $end", "   $end", "@", "\x7f", "\xff",
};
static void gen_text(char *out, int *n, int cap)
{
    int k = 0, ntok = 4 + rn(60);
    for (int i = 0; i < ntok; i++) {
        const char *t = tokens[rn(sizeof tokens / sizeof tokens[0])];
        int l = (int)strlen(t);
        if (k + l + 2 >= cap)
            break;
        memcpy(out + k, t, (size_t)l);
        k += l;
        if (rn(3) == 0)
            out[k++] = ' ';
    }
    *n = k;
}

// ---- The TextFile functions, three ways ----------------------------------------------------------------------------------

struct Args {
    const char *str, *stop, *term;
    int dsize, max_count, count;
    char oq, cq;
    TextFilePosition pos;
    TextFileIntLookup lookup;
    int out_max_len;
    const char *out_text;
};
struct Side {
    alignas(8) unsigned char tf[sizeof(TextFile)];
    long long ri;
    float rf;
    char dest[8192];
    alignas(8) unsigned char out[sizeof(String)];
    float v[9];
    int ilist[2048];
    float flist[2048];
    alignas(8) unsigned char slist[96][sizeof(String)];
    TextFilePosition pos;
    bool err;
    char err_text[4096];
    char log[2048];
};
static const char *flag_names[] = { "alpha", "beta", "gamma", "delta", NULL, "epsilon" };
static bool test_lookup(int *d, int i, const char *name)
{
    if (name[0] == 'b')
        return false;
    *d = (int)strlen(name) * 100 + i;
    return true;
}

static bool is_tf_fn(int f) { return f >= PS_SkipBlockComment && f <= PS_ParseTypeString || f == PS_AtEnd; }

// side 0: the Rust export; 1: the C++ reference body; 2: the public name (the check-mode glue).
static void call_tf(int f, int side, TextFile *t, Side *s, const Args &a)
{
    TextFile_ps_cpp *c = TFC(t);
    String *o = str_raw(s->out);
#define PICK(rs, cpp, pub) (side == 0 ? (rs) : side == 1 ? (cpp) : (pub))
#define PICKV(rs, cpp, pub) do { if (side == 0) rs; else if (side == 1) cpp; else pub; } while (0)
    switch (f) {
    case PS_SkipBlockComment: PICKV(rs_parse_strings_SkipBlockComment(t), c->cpp_SkipBlockComment(), t->SkipBlockComment()); break;
    case PS_SkipSpaces: PICKV(rs_parse_strings_SkipSpaces(t), c->cpp_SkipSpaces(), t->SkipSpaces()); break;
    case PS_SkipWhitespace: PICKV(rs_parse_strings_SkipWhitespace(t), c->cpp_SkipWhitespace(), t->SkipWhitespace()); break;
    case PS_SkipToNextLine: PICKV(rs_parse_strings_SkipToNextLine(t), c->cpp_SkipToNextLine(), t->SkipToNextLine()); break;
    case PS_SkipToWrap: s->ri = PICK(rs_parse_strings_SkipToWrap(t, a.str), c->cpp_SkipToWrap(a.str), t->SkipToWrap(a.str)); break;
    case PS_SkipTo: s->ri = PICK(rs_parse_strings_SkipTo(t, a.str, a.stop), c->cpp_SkipTo(a.str, a.stop), t->SkipTo(a.str, a.stop)); break;
    case PS_SkipPastWrap: s->ri = PICK(rs_parse_strings_SkipPastWrap(t, a.str), c->cpp_SkipPastWrap(a.str), t->SkipPastWrap(a.str)); break;
    case PS_SkipPast: s->ri = PICK(rs_parse_strings_SkipPast(t, a.str, a.stop), c->cpp_SkipPast(a.str, a.stop), t->SkipPast(a.str, a.stop)); break;
    case PS_CopyUntil:
        s->ri = PICK(rs_parse_strings_CopyUntil(t, s->dest, a.dsize, a.str, a.stop), c->cpp_CopyUntil(s->dest, a.dsize, a.str, a.stop),
                     t->CopyUntil(s->dest, a.dsize, a.str, a.stop));
        break;
    case PS_GetPosition: PICKV(rs_parse_strings_GetPosition(t, &s->pos), c->cpp_GetPosition(&s->pos), t->GetPosition(&s->pos)); break;
    case PS_SetPosition: {
        TextFilePosition p = a.pos;
        PICKV(rs_parse_strings_SetPosition(t, &p), c->cpp_SetPosition(&p), t->SetPosition(&p));
        break;
    }
    case PS_Close: PICKV(rs_parse_strings_Close(t), c->cpp_Close(), t->Close()); break;
    case PS_Rewind: PICKV(rs_parse_strings_Rewind(t), c->cpp_Rewind(), t->Rewind()); break;
    case PS_Error: PICKV(rs_parse_strings_Error(t, a.str), c->cpp_Error(a.str), t->Error(a.str)); break;
    case PS_SkipLine: s->ri = PICK(rs_parse_strings_SkipLine(t, o), c->cpp_SkipLine(o), t->SkipLine(o)); break;
    case PS_ReadLine: s->ri = PICK(rs_parse_strings_ReadLine(t, s->dest, a.dsize), c->cpp_ReadLine(s->dest, a.dsize), t->ReadLine(s->dest, a.dsize)); break;
    case PS_SkipWhitespaceAndLine:
        s->ri = PICK(rs_parse_strings_SkipWhitespaceAndLine(t, o), c->cpp_SkipWhitespaceAndLine(o), t->SkipWhitespaceAndLine(o));
        break;
    case PS_ReadNextLine:
        s->ri = PICK(rs_parse_strings_ReadNextLine(t, s->dest, a.dsize), c->cpp_ReadNextLine(s->dest, a.dsize), t->ReadNextLine(s->dest, a.dsize));
        break;
    case PS_Peek: s->ri = PICK(rs_parse_strings_Peek(t, a.str), c->cpp_Peek(a.str), t->Peek(a.str)); break;
    case PS_Accept: s->ri = PICK(rs_parse_strings_Accept(t, a.str), c->cpp_Accept(a.str), t->Accept(a.str)); break;
    case PS_AcceptQuoted: s->ri = PICK(rs_parse_strings_AcceptQuoted(t, a.str), c->cpp_AcceptQuoted(a.str), t->AcceptQuoted(a.str)); break;
    case PS_Expect: PICKV(rs_parse_strings_Expect(t, a.str), c->cpp_Expect(a.str), t->Expect(a.str)); break;
    case PS_ParseBool: s->ri = PICK(rs_parse_strings_ParseBool(t), c->cpp_ParseBool(), t->ParseBool()); break;
    case PS_ParseInt: s->ri = PICK(rs_parse_strings_ParseInt(t), c->cpp_ParseInt(), t->ParseInt()); break;
    case PS_ParseUInt: s->ri = PICK(rs_parse_strings_ParseUInt(t), c->cpp_ParseUInt(), t->ParseUInt()); break;
    case PS_ParseFloat: s->rf = PICK(rs_parse_strings_ParseFloat(t), c->cpp_ParseFloat(), t->ParseFloat()); break;
    case PS_ParseVector:
        PICKV(rs_parse_strings_ParseVector(t, (vector3 *)s->v), c->cpp_ParseVector((vector3 *)s->v), t->ParseVector((vector3 *)s->v));
        break;
    case PS_ParseMatrix:
        PICKV(rs_parse_strings_ParseMatrix(t, (matrix *)s->v), c->cpp_ParseMatrix((matrix *)s->v), t->ParseMatrix((matrix *)s->v));
        break;
    case PS_ParseDelimitedString:
        s->ri = PICK(rs_parse_strings_ParseDelimitedString(t, o, a.oq, a.cq), c->cpp_ParseDelimitedString(o, a.oq, a.cq),
                     t->ParseDelimitedString(o, a.oq, a.cq));
        break;
    case PS_ParseString:
        s->ri = PICK(rs_parse_strings_ParseString(t, s->dest, a.dsize, a.oq, a.cq), c->cpp_ParseString(s->dest, a.dsize, a.oq, a.cq),
                     t->ParseString(s->dest, a.dsize, a.oq, a.cq));
        break;
    case PS_ParseMultiline: PICKV(rs_parse_strings_ParseMultiline(t, o, a.term), c->cpp_ParseMultiline(o, a.term), t->ParseMultiline(o, a.term)); break;
    case PS_ParseMultilineJoined:
        PICKV(rs_parse_strings_ParseMultilineJoined(t, o, a.term), c->cpp_ParseMultilineJoined(o, a.term), t->ParseMultilineJoined(o, a.term));
        break;
    case PS_ParseStringList: {
        String *l = (String *)s->slist;
        s->ri = PICK(rs_parse_strings_ParseStringList(t, l, a.max_count), c->cpp_ParseStringList(l, a.max_count),
                     t->ParseStringList(l, a.max_count));
        break;
    }
    case PS_ParseIntList:
        s->ri = PICK(rs_parse_strings_ParseIntList(t, s->ilist, a.max_count, a.lookup), c->cpp_ParseIntList(s->ilist, a.max_count, a.lookup),
                     t->ParseIntList(s->ilist, a.max_count, a.lookup));
        break;
    case PS_ParseFloatList:
        s->ri = PICK(rs_parse_strings_ParseFloatList(t, s->flist, a.max_count), c->cpp_ParseFloatList(s->flist, a.max_count),
                     t->ParseFloatList(s->flist, a.max_count));
        break;
    case PS_ParseFlags:
        s->ri = PICK(rs_parse_strings_ParseFlags(t, flag_names, a.count), c->cpp_ParseFlags(flag_names, a.count), t->ParseFlags(flag_names, a.count));
        break;
    case PS_ParseTypeString:
        s->ri = PICK(rs_parse_strings_ParseTypeString(t, flag_names, a.count), c->cpp_ParseTypeString(flag_names, a.count),
                     t->ParseTypeString(flag_names, a.count));
        break;
    case PS_AtEnd: s->ri = PICK(rs_parse_strings_AtEnd(t), c->cpp_AtEnd(), t->AtEnd()); break;
    }
#undef PICK
#undef PICKV
}

static Side sides[3];
static int fill_seed;
static void side_init(Side *s, const TextFile *base, const Args &a)
{
    memcpy(s->tf, base, sizeof(TextFile));
    s->ri = -7;
    s->rf = -7.0f;
    memset(s->dest, 'd', sizeof s->dest);
    s->dest[sizeof s->dest - 1] = 0;
    s->dest[a.dsize > 0 && a.dsize < 64 ? a.dsize - 1 : 63] = 0;
    str_set(str_raw(s->out), a.out_max_len, a.out_text);
    for (int i = 0; i < 9; i++)
        s->v[i] = -1.0f - i;
    for (int i = 0; i < 2048; i++) {
        s->ilist[i] = -100 - i;
        s->flist[i] = -100.0f - i;
    }
    for (int i = 0; i < 96; i++)
        str_set(str_raw(s->slist[i]), (i + fill_seed) % 3 == 0 ? 2 : 0, (i + fill_seed) % 3 == 0 ? "ab" : NULL);
    s->pos.line = -5;
    s->pos.cursor = NULL;
    s->err = false;
    s->err_text[0] = 0;
    s->log[0] = 0;
}
static void side_free(Side *s)
{
    str_drop(str_raw(s->out));
    for (int i = 0; i < 96; i++)
        str_drop(str_raw(s->slist[i]));
}
// __builtin_longjmp restores only the frame and stack pointers: what the code after the jump reads is in statics.
static Side *volatile run_s;
static __attribute__((noinline)) void run_side_jump(int f, int side, Side *s, const Args &a)
{
    run_s = s;
    call_log_n = 0;
    call_log[0] = 0;
    err_text[0] = 0;
    in_jb = true;
    // The C++ reference alone: its calls of other public names go to their C++ bodies too (the glue's depth guard), so
    // an Error in a nested call leaves the state the C++ leaves (through the glue the Rust would error first, on a copy).
    rust_parse_strings_test_depth(side == 1);
    if (__builtin_setjmp(jb) == 0) {
        call_tf(f, side, (TextFile *)s->tf, s, a);
        rust_parse_strings_test_depth(0);
    } else {
        s = run_s;
        s->err = true;
        rust_parse_strings_test_reset();
    }
    s = run_s;
    in_jb = false;
    strncpy(s->err_text, err_text, sizeof s->err_text - 1);
    strncpy(s->log, call_log, sizeof s->log - 1);
}
// __builtin_longjmp does not bring back the callee-saved xmm6 to xmm15 (Win64), so after a fatal error the caller's float
// constants could be garbage and later cases tested other inputs than meant (found in gr2d's difftest by its mutants,
// 2026-12-18). Saved and restored around every case.
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
static __attribute__((noinline)) void run_side(int f, int side, Side *s, const Args &a)
{
    alignas(16) unsigned char keep[160];
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    run_side_jump(f, side, s, a);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
}
static void compare_sides(int f, const Side *r, const Side *k, const Args &a, const char *which)
{
    const TextFile *tr = (const TextFile *)r->tf, *tk = (const TextFile *)k->tf;
    if (r->err != k->err || strcmp(r->err_text, k->err_text)) {
        diff(f, "%s: error rs %d \"%.120s\" cpp %d \"%.120s\"", which, r->err, r->err_text, k->err, k->err_text);
        return;
    }
    if (memcmp(r->tf, k->tf, sizeof(TextFile)))
        diff(f, "%s: TextFile: cursor rs +%lld cpp +%lld line rs %d cpp %d", which, (long long)(tr->cursor - tk->buffer),
             (long long)(tk->cursor - tk->buffer), tr->line, tk->line);
    if (r->err)
        return;   // the outputs of a call that ended in Error are what it left half done: compared only by the state above
    if (r->ri != k->ri)
        diff(f, "%s: result rs %lld cpp %lld", which, r->ri, k->ri);
    if (memcmp(&r->rf, &k->rf, 4) && !(r->rf != r->rf && k->rf != k->rf))
        diff(f, "%s: float rs %.9g cpp %.9g", which, r->rf, k->rf);
    if (memcmp(r->dest, k->dest, sizeof r->dest))
        diff(f, "%s: dest rs \"%.60s\" cpp \"%.60s\"", which, r->dest, k->dest);
    if (!str_same(str_raw((void *)r->out), str_raw((void *)k->out)))
        diff(f, "%s: out String", which);
    if (memcmp(r->v, k->v, sizeof r->v))
        diff(f, "%s: vector/matrix", which);
    if (memcmp(r->ilist, k->ilist, sizeof r->ilist))
        diff(f, "%s: int list", which);
    if (memcmp(r->flist, k->flist, sizeof r->flist))
        diff(f, "%s: float list", which);
    for (int i = 0; i < 96; i++)
        if (!str_same(str_raw((void *)r->slist[i]), str_raw((void *)k->slist[i]))) {
            diff(f, "%s: string list [%d]", which, i);
            break;
        }
    if (r->pos.line != k->pos.line || r->pos.cursor != k->pos.cursor)
        diff(f, "%s: position", which);
    if (strcmp(r->log, k->log))
        diff(f, "%s: calls rs %.80s cpp %.80s", which, r->log, k->log);
}

static const char *const strs[] = { ",", "$end", "$end text", "\r\n", "x", "true", "\"", "<", ">", "(", ")", "//", "*/",
                                    "name", "$", "#end", "zz_not_there", " ", "a", "" };
static const char *hint_str;    // the walk's choice of str (the quoted name at the cursor)
static int hint_dsize = -1000;  // the walk's choice of dsize (the line's length: ReadLine's limit)
static void test_tf_at(const Text &txt, char *cursor, int f)
{
    TextFile base;   // the C++ constructor (not ported): buffer, cursor NULL, filename ""
    base.buffer = txt.buf;
    base.cursor = cursor;
    strcpy(base.filename, rn(2) ? "tables\\items.tbl" : "x.tbl");
    base.line = 1 + rn(500);
    base.size = txt.size;
    if (rn(50) == 0)
        base.size = rn(txt.size + 1);   // SkipTo's size test

    Args a;
    a.str = strs[rn(sizeof strs / sizeof strs[0])];
    if (rn(4) == 0 && cursor[0]) {
        static char near_[24];
        char *p = cursor + rn(40);
        if (p > txt.buf + txt.size)
            p = txt.buf + txt.size;
        int l = 1 + rn(6);
        strncpy(near_, p, (size_t)l);
        near_[l] = 0;
        a.str = near_[0] ? near_ : "x";
    }
    a.stop = rn(3) == 0 ? NULL : strs[rn(sizeof strs / sizeof strs[0])];
    a.term = rn(2) ? "$end" : strs[rn(sizeof strs / sizeof strs[0])];
    if (!a.term[0])
        a.term = "$end";
    static const int dsizes[] = { 1, 2, 5, 16, 64, 256, 4096, 0, -1 };
    a.dsize = dsizes[rn(sizeof dsizes / sizeof dsizes[0])];
    if (hint_dsize != -1000)
        a.dsize = hint_dsize;
    if (hint_str)
        a.str = hint_str;
    hint_dsize = -1000;
    hint_str = NULL;
    if (f == PS_CopyUntil && a.dsize <= 0)
        a.dsize = 4096;
    a.max_count = rn(4) == 0 ? 0 : 1 + rn(40);
    a.count = 2 + rn(5);
    static const char quotes[] = { '"', '"', '"', '<', '\'', '(' };
    a.oq = quotes[rn(sizeof quotes)];
    a.cq = a.oq == '<' ? '>' : a.oq == '(' ? ')' : a.oq;
    a.pos.line = rn(100);
    a.pos.cursor = txt.buf + rn(txt.size + 1);
    a.lookup = rn(3) == 0 ? test_lookup : NULL;
    a.out_max_len = rn(3) == 0 ? 0 : 3;
    a.out_text = rn(3) == 0 ? NULL : "old";
    fill_seed = rn(3);
    static char flag_name_buf[1];
    (void)flag_name_buf;
    // The real buffer must be big enough for what the functions write without a check.
    if (f == PS_ParseString && a.dsize > 4096)
        a.dsize = 4096;

    // CopyUntil copies up to the match without a size check; the lists have no count check: keep them inside the
    // test's buffers (and the glue's scratch, max_count + 64 elements).
    if (f == PS_CopyUntil) {
        char *p = strstr(cursor, a.str);
        if (p && p - cursor > 4000)
            return;
    }
    if (f == PS_ParseStringList || f == PS_ParseIntList || f == PS_ParseFloatList) {
        int words = 0;
        bool in = false;
        for (char *p = cursor; *p && *p != ')'; p++) {
            bool sp = *p == ' ' || (*p >= '\t' && *p <= '\r');
            if (!sp && !in)
                words++;
            in = !sp;
        }
        if (words > 60)
            return;
    }
    {
        char snip[48];
        int n = 0;
        for (const char *p = cursor; *p && n < 40; p++)
            snip[n++] = *p == '\r' ? '~' : *p == '\n' ? '|' : *p;
        snip[n] = 0;
        snprintf(case_desc, sizeof case_desc, " [str \"%s\" stop \"%s\" term \"%s\" dsize %d; text \"%s\"]",
                 a.str, a.stop ? a.stop : "NULL", a.term, a.dsize, snip);
    }
    for (int s = 0; s < 3; s++)
        side_init(&sides[s], &base, a);
    run_side(f, 0, &sides[0], a);
    run_side(f, 1, &sides[1], a);
    d_cases[f]++;
    compare_sides(f, &sides[0], &sides[1], a, "direct");
    // Through the check-mode glue (its own comparison is counted in its counters), when the call does not end in Error.
    if (!sides[1].err && f != PS_Error) {
        run_side(f, 2, &sides[2], a);
        compare_sides(f, &sides[2], &sides[1], a, "glue vs reference");
    }
    for (int s = 0; s < 3; s++)
        side_free(&sides[s]);
    case_desc[0] = 0;
}

static void test_text(const Text &txt, int positions)
{
    for (int k = 0; k < positions; k++) {
        char *cursor;
        int mode = rn(4);
        if (mode == 0)
            cursor = txt.buf;
        else if (mode == 1)
            cursor = txt.buf + txt.size;   // at the terminator
        else
            cursor = txt.buf + rn(txt.size + 1);
        int f;
        do
            f = rn(PS_COUNT);
        while (!is_tf_fn(f));
        // The quadratic ones (strstr from the cursor) less often on big texts.
        if (txt.size > 20000 && (f == PS_SkipToWrap || f == PS_SkipPastWrap || f == PS_ParseMultiline ||
                                 f == PS_ParseMultilineJoined) && rn(8))
            continue;
        test_tf_at(txt, cursor, f);
    }
}

// A walk as the table readers do it: at each step skip whitespace and parse the token kind that starts there.
static void walk_text(const Text &txt)
{
    char *cursor = txt.buf;
    for (int steps = 0; steps < 20000 && cursor < txt.buf + txt.size; steps++) {
        TextFile t;
        t.buffer = txt.buf;
        t.cursor = cursor;
        strcpy(t.filename, "walk.tbl");
        t.line = 1;
        t.size = txt.size;
        // The line functions at the raw position (before the whitespace), with the line's length as the limit sometimes.
        if (rn(4) == 0) {
            int ln = 0;
            while (cursor[ln] && cursor[ln] != '\r')
                ln++;
            static const int line_fns[] = { PS_SkipWhitespaceAndLine, PS_SkipLine, PS_ReadLine, PS_ReadNextLine, PS_SkipSpaces,
                                            PS_SkipWhitespace, PS_SkipToNextLine };
            int lf = line_fns[rn(sizeof line_fns / sizeof line_fns[0])];
            if ((lf == PS_ReadLine || lf == PS_ReadNextLine) && rn(2))
                hint_dsize = ln + rn(3) - 1;
            test_tf_at(txt, cursor, lf);
        }
        rs_parse_strings_SkipWhitespace(&t);
        char c = *t.cursor;
        int f = PS_SkipToNextLine;
        static char quoted[64];
        if (c == '"') {
            int k = 0;
            while (k < 60 && t.cursor[k + 1] && t.cursor[k + 1] != '"')
                k++;
            memcpy(quoted, t.cursor + 1, (size_t)k);
            quoted[k] = 0;
            int pick = rn(5);
            f = pick == 0 ? PS_ParseString : pick == 1 ? PS_ParseDelimitedString : pick == 2 ? PS_ParseTypeString : PS_AcceptQuoted;
            if (f == PS_AcceptQuoted && quoted[0] && rn(4))
                hint_str = quoted;
            if (f == PS_ParseString && rn(2))
                hint_dsize = 256;
        }
        else if (c == '<')
            f = PS_ParseVector;
        else if (c == '[')
            f = PS_ParseMatrix;
        else if (c == '(')
            f = rn(4) == 0 ? PS_ParseIntList : rn(3) == 0 ? PS_ParseFloatList : rn(2) ? PS_ParseStringList : PS_ParseFlags;
        else if (c == '-' || c == '.' || (c >= '0' && c <= '9'))
            f = rn(3) == 0 ? PS_ParseInt : PS_ParseFloat;
        else if (c == '$')
            f = rn(2) ? PS_SkipLine : PS_ReadNextLine;
        else if (c == 't' || c == 'f' || c == 'y' || c == 'n')
            f = PS_ParseBool;
        test_tf_at(txt, t.cursor, f);
        // Advance past the token: a quoted string to its closing quote, else to the next whitespace (every token is
        // tested, the ones inside lists and vectors too).
        char *p = t.cursor;
        if (*p == '"') {
            p++;
            while (*p && *p != '"' && *p != '\r')
                p++;
            if (*p == '"')
                p++;
        } else {
            while (*p && !(*p == ' ' || (*p >= '\t' && *p <= '\r')))
                p++;
        }
        cursor = p > t.cursor ? p : t.cursor + 1;
    }
}

// ---- plainstring, String, TextBuffer and the cstr helpers --------------------------------------------------------------

static const char *const sample[] = { "", " ", "  \t\n ", "abc", "  abc  ", "\tTabbed\n", "MiXeD CaSe", "x", "a b",
                                      "trailing   ", "   leading", "\xe9\xe8 high", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "0123456789",
                                      "hello world hello", "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~", "line1\nline2\nline3",
                                      "\x01\x02", "a\tb\nc d", "Summoner", "SUMMONER", "summoner", "mon" };
static const char *pick_s() { return sample[rn(sizeof sample / sizeof sample[0])]; }
static char longbuf[1400];
static const char *pick_s_or_long()
{
    if (rn(40) == 0) {
        int n = 100 + rn(1200);
        for (int i = 0; i < n; i++)
            longbuf[i] = (char)('a' + rn(26));
        longbuf[n] = 0;
        return longbuf;
    }
    return pick_s();
}
static int pick_int()
{
    static const int v[] = { 0, 1, -1, 7, 12, 123, 999, 1000, -1000, 12345, -123456, 1234567, 999999, -999999,
                             2147483647, (int)0x80000000, 1023989, 1023990, 1048576, 16777216, 16777217, 1073741824 };
    if (rn(3))
        return v[rn(sizeof v / sizeof v[0])];
    return (int)rnd() >> rn(31);
}
static float pick_float()
{
    if (rn(4) == 0) {
        uint32_t u = rnd() ^ (rnd() << 16);
        float f;
        memcpy(&f, &u, 4);
        return f;
    }
    return (float)((int)rnd() % 200000) / (float)(1 + rn(1000));
}

static char dr[8192], dk[8192];
static void reset_dests()
{
    memset(dr, 'u', sizeof dr);
    memset(dk, 'u', sizeof dk);
    dr[sizeof dr - 1] = dk[sizeof dk - 1] = 0;
}
#define CMP_DEST(F) do { if (memcmp(dr, dk, sizeof dr)) diff(F, "dest rs \"%.60s\" cpp \"%.60s\"", dr, dk); } while (0)
#define CMP_RET(F, r, k) do { if ((r == NULL) != (k == NULL) || (r && (r - dr) != (k - dk))) diff(F, "returned pointer"); } while (0)

static void test_plain()
{
    const char *s = pick_s_or_long();
    // is_blank
    {
        d_cases[PS_is_blank]++;
        if (rs_parse_strings_is_blank(s) != cpp_is_blank(s))
            diff(PS_is_blank, "\"%.40s\"", s);
        if (is_blank(s) != cpp_is_blank(s))
            diff(PS_is_blank, "glue");
    }
    // the trims, also in place
    for (int f = PS_trim_leading_whitespace; f <= PS_trim_whitespace; f++) {
        d_cases[f]++;
        bool inplace = rn(3) == 0;
        reset_dests();
        strcpy(dr, s);
        strcpy(dk, s);
        const char *sr = inplace ? dr : s, *sk = inplace ? dk : s;
        if (f == PS_trim_leading_whitespace) { rs_parse_strings_trim_leading_whitespace(dr, sr); cpp_trim_leading_whitespace(dk, sk); }
        if (f == PS_trim_trailing_whitespace) { rs_parse_strings_trim_trailing_whitespace(dr, sr); cpp_trim_trailing_whitespace(dk, sk); }
        if (f == PS_trim_whitespace) { rs_parse_strings_trim_whitespace(dr, sr, 5); cpp_trim_whitespace(dk, sk, 5); }
        CMP_DEST(f);
        char g[2048];
        strcpy(g, s);
        if (f == PS_trim_leading_whitespace) trim_leading_whitespace(inplace ? g : dr, inplace ? g : s);
        if (f == PS_trim_trailing_whitespace) trim_trailing_whitespace(inplace ? g : dr, inplace ? g : s);
        if (f == PS_trim_whitespace) trim_whitespace(inplace ? g : dr, inplace ? g : s, 5);
    }
    // int_to_string_with_commas
    {
        int v = pick_int(), size = rn(3) ? 32 : rn(14);
        reset_dests();
        d_cases[PS_int_to_string_with_commas]++;
        char *r = rs_parse_strings_int_to_string_with_commas(dr, size, v), *k = cpp_int_to_string_with_commas(dk, size, v);
        CMP_RET(PS_int_to_string_with_commas, r, k);
        CMP_DEST(PS_int_to_string_with_commas);
        int_to_string_with_commas(dr, size, v);
    }
    // gr_string_truncate_ellipsis
    {
        const char *t = pick_s();
        int w = 20 + rn(100), font = rn(3) - 1;   // narrower than "..." writes before the buffer (both sides)
        reset_dests();
        d_cases[PS_gr_string_truncate_ellipsis]++;
        char *r = rs_parse_strings_gr_string_truncate_ellipsis(dr, t, w, font), *k = cpp_gr_string_truncate_ellipsis(dk, t, w, font);
        CMP_RET(PS_gr_string_truncate_ellipsis, r, k);
        CMP_DEST(PS_gr_string_truncate_ellipsis);
        gr_string_truncate_ellipsis(dr, t, w, font);
    }
    // in place: strcat_char, strlwr, strupr
    {
        char ch = (char)(32 + rn(200));
        reset_dests();
        strcpy(dr, s);
        strcpy(dk, s);
        d_cases[PS_strcat_char]++;
        char *r = rs_parse_strings_strcat_char(dr, ch), *k = cpp_strcat_char(dk, ch);
        CMP_RET(PS_strcat_char, r, k);
        CMP_DEST(PS_strcat_char);
        strcat_char(dr, ch);
        for (int f = PS_strlwr; f <= PS_strupr; f++) {
            reset_dests();
            strcpy(dr, s);
            strcpy(dk, s);
            d_cases[f]++;
            r = f == PS_strlwr ? rs_parse_strings_strlwr(dr) : rs_parse_strings_strupr(dr);
            k = f == PS_strlwr ? cpp_strlwr(dk) : cpp_strupr(dk);
            CMP_RET(f, r, k);
            CMP_DEST(f);
            if (f == PS_strlwr) strlwr(dr); else strupr(dr);
        }
    }
    // stristr (strings under 512 chars: the original overflows its copies above)
    {
        const char *a = pick_s(), *b = rn(3) ? pick_s() : a + rn((int)strlen(a) + 1);
        d_cases[PS_stristr]++;
        if (rs_parse_strings_stristr(a, b) != cpp_stristr(a, b))
            diff(PS_stristr, "\"%s\" \"%s\"", a, b);
        stristr(a, b);
    }
    // the number formatters
    {
        int v = pick_int(), p = rn(8);
        float x = pick_float();
        static const int fmts[] = { PS_int_to_string, PS_int_to_hex_string, PS_float_to_string, PS_byte_count_to_string, PS_ptr_to_hex_string };
        for (int f : fmts) {
            reset_dests();
            d_cases[f]++;
            char *r = NULL, *k = NULL;
            const void *ptr = (const void *)(uintptr_t)(((uint64_t)rnd() << 32) | rnd());
            float xs = fabsf(x) > 1e15f ? 1.5f : x;   // "%.*f" of a huge float overflows the 32-byte buffer (both sides)
            switch (f) {
            case PS_int_to_string: r = rs_parse_strings_int_to_string(dr, 0, v); k = cpp_int_to_string(dk, 0, v); int_to_string(dr, 0, v); break;
            case PS_int_to_hex_string: r = rs_parse_strings_int_to_hex_string(dr, 0, v); k = cpp_int_to_hex_string(dk, 0, v); int_to_hex_string(dr, 0, v); break;
            case PS_float_to_string: r = rs_parse_strings_float_to_string(dr, 0, xs, p); k = cpp_float_to_string(dk, 0, xs, p); float_to_string(dr, 0, xs, p); break;
            case PS_byte_count_to_string: r = rs_parse_strings_byte_count_to_string(dr, 0, v); k = cpp_byte_count_to_string(dk, 0, v); byte_count_to_string(dr, 0, v); break;
            case PS_ptr_to_hex_string: r = rs_parse_strings_ptr_to_hex_string(dr, 0, ptr); k = cpp_ptr_to_hex_string(dk, 0, ptr); ptr_to_hex_string(dr, 0, ptr); break;
            }
            CMP_RET(f, r, k);
            if (strcmp(dr, dk))
                diff(f, "\"%s\" \"%s\"", dr, dk);
        }
        // vector3_to_cstr's 64-byte buffer holds three values of up to 1e6 (larger ones overflow it on both sides).
        float vv[3] = { fabsf(x) > 1e6f ? 2.0f : x, (float)(v % 1000000) / 7.0f, fabsf(x) > 1e6f ? -0.5f : -x / 3.0f };
        float mm[9];
        for (int i = 0; i < 9; i++)
            mm[i] = vv[i % 3] * (float)(i + 1) * (rn(2) ? 1.0f : 1e-3f);
        int pp = rn(4);
        reset_dests();
        d_cases[PS_vector3_to_string_buf]++;
        char *r = rs_parse_strings_vector3_to_string_buf(dr, 0, (vector3 *)vv, pp), *k = cpp_vector3_to_string_buf(dk, 0, (vector3 *)vv, pp);
        CMP_RET(PS_vector3_to_string_buf, r, k);
        if (strcmp(dr, dk)) diff(PS_vector3_to_string_buf, "\"%s\" \"%s\"", dr, dk);
        vector3_to_string_buf(dr, 0, (vector3 *)vv, pp);
        reset_dests();
        d_cases[PS_vector3_to_cstr]++;
        rs_parse_strings_vector3_to_cstr(dr, 0, (vector3 *)vv, pp % 3);
        cpp_vector3_to_cstr(dk, 0, (vector3 *)vv, pp % 3);
        if (strcmp(dr, dk)) diff(PS_vector3_to_cstr, "\"%s\" \"%s\"", dr, dk);
        vector3_to_cstr(dr, 0, (vector3 *)vv, pp % 3);
        reset_dests();
        d_cases[PS_matrix3_to_cstr]++;
        rs_parse_strings_matrix3_to_cstr(dr, 0, (matrix *)mm, pp);
        cpp_matrix3_to_cstr(dk, 0, (matrix *)mm, pp);
        if (strcmp(dr, dk)) diff(PS_matrix3_to_cstr, "\"%s\" \"%s\"", dr, dk);
        matrix3_to_cstr(dr, 0, (matrix *)mm, pp);
        reset_dests();
        d_cases[PS_bool_to_cstr]++;
        bool b = rn(2);
        rs_parse_strings_bool_to_cstr(dr, 0, b);
        cpp_bool_to_cstr(dk, 0, b);
        CMP_DEST(PS_bool_to_cstr);
        bool_to_cstr(dr, 0, b);
    }
    // the wide charmap
    {
        char src[64];
        int n = rn(40);
        for (int i = 0; i < n; i++)
            src[i] = rn(8) == 0 ? (char)(rn(256)) : (char)(0x20 + rn(86));
        src[n] = 0;
        ushort wr[80], wk[80];
        memset(wr, 0x55, sizeof wr);
        memset(wk, 0x55, sizeof wk);
        d_cases[PS_string_to_wide_charmap]++;
        rs_parse_strings_string_to_wide_charmap(wr, src);
        cpp_string_to_wide_charmap(wk, src);
        if (memcmp(wr, wk, sizeof wr))
            diff(PS_string_to_wide_charmap, "\"%s\"", src);
        string_to_wide_charmap(wr, src);
        for (int i = 0; i < n && wk[i]; i++)
            if (rn(6) == 0)
                wk[i] = (ushort)(rnd() | 1);   // a wide char outside the table
        memcpy(wr, wk, sizeof wk);
        reset_dests();
        d_cases[PS_wide_charmap_to_string]++;
        rs_parse_strings_wide_charmap_to_string(dr, wr);
        cpp_wide_charmap_to_string(dk, wk);
        CMP_DEST(PS_wide_charmap_to_string);
        wide_charmap_to_string(dr, wr);
    }
}

// A String state: empty (0, NULL), freed-but-sized (n, NULL: what trim_left leaves), or text with max_len = strlen or
// larger (after trim_right).
static void str_random(String *s)
{
    int mode = rn(8);
    const char *t = pick_s();
    if (mode == 0)
        str_set(s, 0, NULL);
    else if (mode == 1)
        str_set(s, 1 + rn(4), NULL);
    else if (mode == 2)
        str_set(s, (int)strlen(t) + rn(5), t);
    else
        str_set(s, (int)strlen(t), t);
}

static void test_string()
{
    alignas(8) unsigned char m0[sizeof(String)], mr[sizeof(String)], mk[sizeof(String)], mo[sizeof(String)], mg[sizeof(String)];
    String *s0 = str_raw(m0), *r = str_raw(mr), *k = str_raw(mk), *o = str_raw(mo), *g = str_raw(mg);
    str_random(s0);
    str_random(o);
    if (rn(3) == 0 && s0->buf && s0->max_len > 0) {
        // the same max_len, other bytes: operator=(const String &)'s in-place copy
        str_drop(o);
        str_dup(o, s0);
        for (int i = 0; o->buf[i]; i++)
            o->buf[i] = (char)('a' + rn(26));
    }
    const char *cs = rn(8) == 0 ? NULL : pick_s();
    int n = rn(10) - 2;
    char ch = (char)(rn(256));
    bool pool = rn(30) == 0;   // the glue runs the C++ alone while a mempool is current
    for (int f = PS_String_assign_n; f <= PS_String_index; f++) {
        // Reads through a NULL buf crash the original: not run.
        bool null_sized = s0->buf == NULL && s0->max_len > 0;
        if (null_sized && (f == PS_String_empty || f == PS_String_is_blank || f == PS_String_clear_thunk || f == PS_String_to_lower ||
                           f == PS_String_to_upper || f == PS_String_find_nocase || f == PS_String_assign_char_op ||
                           f == PS_String_assign_String || f == PS_String_index || f == PS_String_assign_cstr))
            continue;
        if (o->buf == NULL && o->max_len > 0 && f == PS_String_assign_String)
            continue;
        str_dup(r, s0);
        str_dup(k, s0);
        str_dup(g, s0);
        d_cases[f]++;
        long long rr = 0, kk = 0;
        float rf = 0, kf = 0;
        switch (f) {
        case PS_String_assign_n: rs_parse_strings_String_assign_n(r, cs, n); STC(k)->cpp_assign_n(cs, n); g->assign_n(cs, n); break;
        case PS_String_assign_char: rs_parse_strings_String_assign_char(r, ch); STC(k)->cpp_assign_char(ch); g->assign_char(ch); break;
        case PS_String_alloc: rs_parse_strings_String_alloc(r, n < 0 ? 0 : n); STC(k)->cpp_alloc(n < 0 ? 0 : n); g->alloc(n < 0 ? 0 : n); break;
        case PS_String_free: rs_parse_strings_String_free(r); STC(k)->cpp_free(); g->free(); break;
        case PS_String_c_str: {
            const char *a = rs_parse_strings_String_c_str(r), *b = STC(k)->cpp_c_str();
            rr = strcmp(a, b) != 0 || (a == r->buf) != (b == k->buf);
            g->c_str();
            break;
        }
        case PS_String_size: rr = rs_parse_strings_String_size(r); kk = STC(k)->cpp_size(); g->size(); break;
        case PS_String_empty: rr = rs_parse_strings_String_empty(r); kk = STC(k)->cpp_empty(); g->empty(); break;
        case PS_String_is_blank: rr = rs_parse_strings_String_is_blank(r); kk = STC(k)->cpp_is_blank(); g->is_blank(); break;
        case PS_String_to_lower: rs_parse_strings_String_to_lower(r); STC(k)->cpp_to_lower(); g->to_lower(); break;
        case PS_String_to_upper: rs_parse_strings_String_to_upper(r); STC(k)->cpp_to_upper(); g->to_upper(); break;
        case PS_String_find_nocase: {
            bool fe = rn(2);
            rr = rs_parse_strings_String_find_nocase(r, cs, fe);
            kk = STC(k)->cpp_find_nocase(cs, fe);
            g->find_nocase(cs, fe);
            break;
        }
        case PS_String_trim_left: rs_parse_strings_String_trim_left(r); STC(k)->cpp_trim_left(); g->trim_left(); break;
        case PS_String_trim_right: rs_parse_strings_String_trim_right(r); STC(k)->cpp_trim_right(); g->trim_right(); break;
        case PS_String_to_float: rf = rs_parse_strings_String_to_float(r); kf = STC(k)->cpp_to_float(); g->to_float(); break;
        case PS_String_trim: rs_parse_strings_String_trim(r); STC(k)->cpp_trim(); g->trim(); break;
        case PS_String_clear_thunk: rr = rs_parse_strings_String_clear_thunk(r); kk = STC(k)->cpp_clear_thunk(); g->clear_thunk(); break;
        case PS_String_assign_String:
            rr = rs_parse_strings_String_assign_String(r, o) == r;
            kk = &STC(k)->operator=(*static_cast<const String_ps_cpp *>(o)) == k;
            if (pool) fake_pool = (Mempool *)1;
            *g = *o;
            fake_pool = NULL;
            break;
        case PS_String_assign_cstr:
            rr = rs_parse_strings_String_assign_cstr(r, cs) == r;
            kk = &STC(k)->operator=(cs) == k;
            if (pool) fake_pool = (Mempool *)1;
            *g = cs;
            fake_pool = NULL;
            break;
        case PS_String_assign_char_op:
            if (s0->max_len == 1 && s0->buf == NULL) break;
            rr = rs_parse_strings_String_assign_char_op(r, ch) == r;
            kk = &STC(k)->operator=(ch) == k;
            *g = ch;
            break;
        case PS_String_index: {
            char *a = rs_parse_strings_String_index(r, n), *b = &STC(k)->operator[](n);
            bool ain = r->buf && a >= r->buf && a < r->buf + r->max_len, bin = k->buf && b >= k->buf && b < k->buf + k->max_len;
            rr = ain ? (long long)(a - r->buf) : -1;
            kk = bin ? (long long)(b - k->buf) : -1;
            (*g)[n];
            break;
        }
        }
        if (rr != kk)
            diff(f, "result rs %lld cpp %lld (state %d/%s, arg \"%s\" %d)", rr, kk, s0->max_len, s0->buf ? s0->buf : "NULL",
                 cs ? cs : "NULL", n);
        if (memcmp(&rf, &kf, 4) && !(rf != rf && kf != kf))
            diff(f, "float rs %g cpp %g", rf, kf);
        cmp_tail = f != PS_String_alloc;
        if (!str_same(r, k))
            diff(f, "this rs %d/%s cpp %d/%s", r->max_len, r->buf ? r->buf : "NULL", k->max_len, k->buf ? k->buf : "NULL");
        if (!str_same(g, k))
            diff(f, "glue vs reference");
        cmp_tail = true;
        str_drop(r);
        str_drop(k);
        str_drop(g);
    }
    // the comparisons
    {
        alignas(8) unsigned char ma[sizeof(String)], mb[sizeof(String)];
        String *a = str_raw(ma), *b = str_raw(mb);
        str_random(a);
        str_random(b);
        if (rn(3) == 0) {
            str_drop(b);
            str_dup(b, a);
            if (b->buf && rn(2)) b->buf[0] = (char)toupper(b->buf[0]);
        }
        const char *c = rn(6) == 0 ? NULL : rn(3) == 0 && a->buf ? a->buf : pick_s();
        bool an = a->buf == NULL && a->max_len != 0, bn = b->buf == NULL && b->max_len != 0;
        for (int f = PS_String_eq; f <= PS_String_ge_cstr; f++) {
            int shape = (f - PS_String_eq) % 3, op = (f - PS_String_eq) / 3;
            // _stricmp of a NULL buf (max_len set) crashes the original: not run.
            if ((shape == 0 && (an || bn)) || (shape == 1 && bn) || (shape == 2 && an))
                continue;
            d_cases[f]++;
            bool r1 = false, k1 = false, g1 = false;
typedef bool (*fss)(const String *, const String *);
            typedef bool (*fcs)(const char *, const String *);
            typedef bool (*fsc)(const String *, const char *);
            struct trio { fss ss; fcs cs; fsc sc; };
            static const trio fns[6] = {
                { rs_parse_strings_String_eq, rs_parse_strings_cstr_eq_String, rs_parse_strings_String_eq_cstr },
                { rs_parse_strings_String_ne, rs_parse_strings_cstr_ne_String, rs_parse_strings_String_ne_cstr },
                { rs_parse_strings_String_lt, rs_parse_strings_cstr_lt_String, rs_parse_strings_String_lt_cstr },
                { rs_parse_strings_String_gt, rs_parse_strings_cstr_gt_String, rs_parse_strings_String_gt_cstr },
                { rs_parse_strings_String_le, rs_parse_strings_cstr_le_String, rs_parse_strings_String_le_cstr },
                { rs_parse_strings_String_ge, rs_parse_strings_cstr_ge_String, rs_parse_strings_String_ge_cstr },
            };
            const trio &tr = fns[op];
            switch (op * 3 + shape) {
            case 0: r1 = tr.ss(a, b); k1 = ps_cpp::operator==(*a, *b); g1 = (*a == *b); break;
            case 1: r1 = tr.cs(c, b); k1 = ps_cpp::operator==(c, *b); g1 = (c == *b); break;
            case 2: r1 = tr.sc(a, c); k1 = ps_cpp::operator==(*a, c); g1 = (*a == c); break;
            case 3: r1 = tr.ss(a, b); k1 = ps_cpp::operator!=(*a, *b); g1 = (*a != *b); break;
            case 4: r1 = tr.cs(c, b); k1 = ps_cpp::operator!=(c, *b); g1 = (c != *b); break;
            case 5: r1 = tr.sc(a, c); k1 = ps_cpp::operator!=(*a, c); g1 = (*a != c); break;
            case 6: r1 = tr.ss(a, b); k1 = ps_cpp::operator<(*a, *b); g1 = (*a < *b); break;
            case 7: r1 = tr.cs(c, b); k1 = ps_cpp::operator<(c, *b); g1 = (c < *b); break;
            case 8: r1 = tr.sc(a, c); k1 = ps_cpp::operator<(*a, c); g1 = (*a < c); break;
            case 9: r1 = tr.ss(a, b); k1 = ps_cpp::operator>(*a, *b); g1 = (*a > *b); break;
            case 10: r1 = tr.cs(c, b); k1 = ps_cpp::operator>(c, *b); g1 = (c > *b); break;
            case 11: r1 = tr.sc(a, c); k1 = ps_cpp::operator>(*a, c); g1 = (*a > c); break;
            case 12: r1 = tr.ss(a, b); k1 = ps_cpp::operator<=(*a, *b); g1 = (*a <= *b); break;
            case 13: r1 = tr.cs(c, b); k1 = ps_cpp::operator<=(c, *b); g1 = (c <= *b); break;
            case 14: r1 = tr.sc(a, c); k1 = ps_cpp::operator<=(*a, c); g1 = (*a <= c); break;
            case 15: r1 = tr.ss(a, b); k1 = ps_cpp::operator>=(*a, *b); g1 = (*a >= *b); break;
            case 16: r1 = tr.cs(c, b); k1 = ps_cpp::operator>=(c, *b); g1 = (c >= *b); break;
            case 17: r1 = tr.sc(a, c); k1 = ps_cpp::operator>=(*a, c); g1 = (*a >= c); break;
            }
            if (r1 != k1 || g1 != k1)
                diff(f, "rs %d cpp %d glue %d", r1, k1, g1);
        }
        str_drop(a);
        str_drop(b);
    }
    str_drop(s0);
    str_drop(o);
}

static void test_textbuffer()
{
    int size = 17 + rn(110);   // at least the overrun text and its terminator (the constructor's minimum; smaller external buffers overflow on both sides)
    char *b0 = (char *)malloc((size_t)size + 1);
    // The whole buffer defined, a NUL at its end: an append with too few newlines copies from past the text.
    for (int i = 0; i < size; i++)
        b0[i] = (char)('A' + rn(26));
    b0[size] = 0;
    int len = rn(size);
    int lines = 1;
    for (int i = 0; i < len; i++) {
        b0[i] = rn(6) == 0 ? '\n' : (char)('a' + rn(26));
        if (b0[i] == '\n')
            lines++;
    }
    b0[len] = 0;
    alignas(8) unsigned char raw[3][sizeof(TextBuffer)];
    char *bufs[3];
    for (int s = 0; s < 3; s++) {
        TextBuffer *t = (TextBuffer *)raw[s];
        // Twice the size: an append that drops more lines than the text has writes past size (the original's overrun).
        bufs[s] = (char *)calloc(2 * (size_t)size + 2, 1);
        memcpy(bufs[s], b0, (size_t)size + 1);
        t->buf = bufs[s];
        t->external = true;
        t->size = size;
        t->length = len;
        t->max_lines = rn(3) == 0 ? 0 : 1 + rn(6);
        t->num_lines = lines;
    }
    TextBuffer *r = (TextBuffer *)raw[0], *k = (TextBuffer *)raw[1], *g = (TextBuffer *)raw[2];
    k->max_lines = g->max_lines = r->max_lines;
    int f;
    const char *s = rn(3) ? pick_s() : "one\ntwo\n";
    switch (rn(4)) {
    case 0:
        f = PS_TextBuffer_clear;
        rs_parse_strings_TextBuffer_clear(r);
        TBC(k)->cpp_clear();
        g->clear();
        break;
    case 1:
        f = PS_TextBuffer_get_text;
        if ((rs_parse_strings_TextBuffer_get_text(r) - r->buf) != (TBC(k)->cpp_get_text() - k->buf))
            diff(f, "result");
        g->get_text();
        break;
    case 2:
        f = PS_TextBuffer_get_length;
        if (rs_parse_strings_TextBuffer_get_length(r) != TBC(k)->cpp_get_length())
            diff(f, "result");
        g->get_length();
        break;
    default:
        f = PS_TextBuffer_append;
        rs_parse_strings_TextBuffer_append(r, s);
        TBC(k)->cpp_append(s);
        g->append(s);
        break;
    }
    d_cases[f]++;
    TextBuffer *both[2] = { r, g };
    for (TextBuffer *x : both)
        if (x->length != k->length || x->num_lines != k->num_lines || x->size != k->size || x->max_lines != k->max_lines ||
            memcmp(x->buf, k->buf, 2 * (size_t)size + 2))
            diff(f, "%s: length %d/%d lines %d/%d \"%.40s\" \"%.40s\"", x == r ? "direct" : "glue", x->length, k->length,
                 x->num_lines, k->num_lines, x->buf, k->buf);
    for (int i = 0; i < 3; i++)
        free(bufs[i]);
    free(b0);
}

// The trace-only free functions, compared directly (their calls logged).
static void test_trace_only()
{
    // file_write_text_block
    {
        char text[600];
        int n = rn(400);
        for (int i = 0; i < n; i++)
            text[i] = rn(8) == 0 ? ' ' : rn(40) == 0 ? '\r' : (char)('a' + rn(26));
        text[n] = 0;
        File *f = (File *)(uintptr_t)0x1000;   // never dereferenced by the stand-in
        char lr[1 << 16];
        call_log_n = 0;
        call_log[0] = 0;
        rs_parse_strings_file_write_text_block(text, f);
        strcpy(lr, call_log);
        call_log_n = 0;
        call_log[0] = 0;
        cpp_file_write_text_block(text, f);
        d_cases[PS_file_write_text_block]++;
        if (strcmp(lr, call_log))
            diff(PS_file_write_text_block, "lines rs %.80s cpp %.80s", lr, call_log);
        file_write_text_block(text, f);
    }
    // file_blast_into_buffer
    {
        static char blast[64];
        char *buf = rn(3) == 0 ? NULL : blast;
        int size = rn(1000);
        const char *name = rn(2) ? "summoner.vpp" : "tables.vpp";
        int res = rn(2);
        int s0 = file_blast_size;
        char *b0 = file_blast_buffer;
        char n0[0x30];
        memcpy(n0, file_blast_filename, sizeof n0);
        call_log_n = 0;
        call_log[0] = 0;
        packfile_result = res;
        rs_parse_strings_file_blast_into_buffer(buf, size, name);
        int rs_size = file_blast_size;
        char *rs_buf = file_blast_buffer;
        char rs_name[0x30], lr[256];
        memcpy(rs_name, file_blast_filename, sizeof rs_name);
        strcpy(lr, call_log);
        file_blast_size = s0;
        file_blast_buffer = b0;
        memcpy(file_blast_filename, n0, sizeof n0);
        call_log_n = 0;
        call_log[0] = 0;
        cpp_file_blast_into_buffer(buf, size, name);
        d_cases[PS_file_blast_into_buffer]++;
        if (rs_size != file_blast_size || rs_buf != file_blast_buffer || memcmp(rs_name, file_blast_filename, sizeof rs_name) ||
            strcmp(lr, call_log))
            diff(PS_file_blast_into_buffer, "state");
        file_blast_into_buffer(NULL, 0, NULL);   // the glue (trace-only) with the reset form
        file_blast_buffer = NULL;
    }
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 200;
    rng = (argc > 2 ? strtoull(argv[2], NULL, 10) : 1) * 0x9e3779b97f4a7c15ull + 1;
    setvbuf(stdout, NULL, _IONBF, 0);
    // The table files: read as bytes.
    int ntables = 0;
    static Text tables[64];
    for (int i = 3; i < argc && ntables < 64; i++) {
        FILE *fp = fopen(argv[i], "rb");
        if (!fp) {
            fprintf(stderr, "cannot read %s\n", argv[i]);
            return 2;
        }
        fseek(fp, 0, SEEK_END);
        long n = ftell(fp);
        fseek(fp, 0, SEEK_SET);
        char *d = (char *)malloc((size_t)n + 1);
        if (fread(d, 1, (size_t)n, fp) != (size_t)n)
            n = 0;
        fclose(fp);
        tables[ntables++] = make_text(d, (int)n);
        free(d);
    }
    char gen[8192];
    for (int r = 0; r < rounds; r++) {
        int n;
        gen_text(gen, &n, sizeof gen);
        Text t = make_text(gen, n);
        test_text(t, 60);
        walk_text(t);
        free(t.mem);
        for (int k = 0; k < 20; k++) {
            test_plain();
            test_string();
            test_textbuffer();
        }
        test_trace_only();
    }
    for (int i = 0; i < ntables; i++) {
        walk_text(tables[i]);
        test_text(tables[i], 3000 + rounds * 5);
        // truncations: the same table cut at random points (a token cut in half at the end of the text)
        for (int c = 0; c < 6; c++) {
            int cut = rn(tables[i].size + 1);
            Text t = make_text(tables[i].buf, cut);
            test_text(t, 300);
            walk_text(t);
            free(t.mem);
        }
    }
    // Rows: direct cases and differences plus the glue's own comparisons.
    unsigned long long total = 0;
    for (int f = 0; f < PS_COUNT; f++) {
        unsigned long long checks, diffs, cpp, rs;
        rust_parse_strings_function_counts(f, &checks, &diffs, &cpp, &rs);
        unsigned long long n = d_cases[f] + checks, d = d_diffs[f] + diffs;
        total += d;
        fprintf(stderr, "%-28s %llu cases %llu differences (direct %llu, glue compared %llu, Rust calls %llu, C++ calls %llu)\n",
                rust_parse_strings_function_name(f), n, d, d_cases[f], checks, rs, cpp);
    }
    const unsigned long long *e = rs_parse_strings_counters;
    fprintf(stderr, "events: error past end %llu, hex NUL %llu, multiline before start %llu, list over max %llu, stristr long %llu,"
                    " wide unwritten %llu, empty NULL buf %llu, text buffer drop past end %llu\n",
            e[PS_EV_ERROR_PAST_END], e[PS_EV_HEX_NUL], e[PS_EV_MULTILINE_BEFORE], e[PS_EV_LIST_OVER_MAX], e[PS_EV_STRISTR_LONG],
            e[PS_EV_WIDE_UNWRITTEN], e[PS_EV_EMPTY_NULL], e[PS_EV_TB_DROP_PAST]);
    fprintf(stderr, "tables: %d; total differences: %llu\n", ntables, total);
    return total ? 1 : 0;
}
