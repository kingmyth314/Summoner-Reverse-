// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module parse_strings (vsdk/parse.cpp,
// vsdk/unnamed_string_0x5566e0.cpp and vsdk/plainstring.cpp) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_PARSE_STRINGS. Not original code. Notes: src/rust/notes/parse_strings.md.
//
// With RUST_PARSE_STRINGS the units' 103 ported functions keep their C++ bodies as the reference (members cpp_<name> of
// TextFile_ps_cpp, String_ps_cpp and TextBuffer_ps_cpp; String's operator= / operator[] keep their names there; the
// comparisons in namespace ps_cpp; free functions cpp_<name>: engine/rust/parse_strings_rust.h). This file defines the
// public names.
//
// --rust: each public name forwards to the Rust export rs_parse_strings_<name> (src/rust/pathfinding/src/parse_strings.rs).
//
// --rust-check: an outermost call runs the Rust first on copies of what the call writes, then the C++ on the real
// objects (the game goes on with the C++'s state and result), and compares the two:
// - a TextFile member: the Rust gets a copy of the 0x58-byte TextFile (the text it points into is only read), so no
//   state has to be written back; cursor (as an offset), line, buffer, size and filename are compared;
// - a String it writes (this, or an out-parameter): the Rust gets a deep copy (its own buffer, the same bytes up to
//   max(strlen, max_len)); max_len, NULL-ness and the bytes are compared, then the copy is freed. Allocating through the
//   copy is only safe on the heap, so while a mempool is current (get_current_mempool(), the game's operator new then
//   allocates from it and delete would free() a pool address) these calls run the C++ alone (counted, "pool-skipped");
// - a C string it writes: the Rust writes a scratch buffer (prefilled with the destination's bytes where the function
//   can leave some unwritten or reads them back), aliasing (dest == src, in place) mirrored onto the scratch;
// - lists: scratch arrays prefilled from the real ones; ParseIntList with a lookup callback runs the C++ alone;
// - results: by value, floats by bits; pointers by what they point to (an offset into the same object, or the spare char
//   of operator[], or c_str's "").
// A call made while a comparison runs goes to the C++ body (the depth guard). Trace-only (the C++ alone): TextFile::Close
// (frees the common block), TextFile::Error (never returns), file_write_text_block (writes a file) and
// file_blast_into_buffer (reads the packfile). No ported function draws random numbers.
#if defined(RUST_PARSE_STRINGS) && !defined(RUST_PARSE_STRINGS_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/parse_strings.rs has the callbacks

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <stddef.h>
#include "vsdk/parse/parse.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "engine/rust/parse_strings_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifdef _WIN64
static_assert(sizeof(String) == 16 && offsetof(String, buf) == 8, "String layout (parse_strings.rs PsString)");
static_assert(sizeof(TextFile) == 0x58 && offsetof(TextFile, cursor) == 8 && offsetof(TextFile, filename) == 0x10 &&
                  offsetof(TextFile, line) == 0x50 && offsetof(TextFile, size) == 0x54,
              "TextFile layout (parse_strings.rs TextFile)");
static_assert(sizeof(TextFilePosition) == 16 && offsetof(TextFilePosition, cursor) == 8, "TextFilePosition layout");
static_assert(sizeof(TextBuffer) == 0x20 && offsetof(TextBuffer, external) == 8 && offsetof(TextBuffer, size) == 0xc &&
                  offsetof(TextBuffer, num_lines) == 0x18,
              "TextBuffer layout (parse_strings.rs TextBuffer)");
#endif
static_assert(sizeof(vector3) == 12 && sizeof(matrix) == 36, "vector3 / matrix layout (parse_strings.rs)");

// ---- The shims: the Rust's way to the C++ outside the ported functions --------------------------------------------------

extern "C" {
void *parse_strings_new_chars(int n) { return new char[n]; }
void parse_strings_delete(void *p) { delete (char *)p; }
#ifndef RUST_PARSE_STRINGS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void parse_strings_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
void parse_strings_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { gr_get_string_size(w, h, s, len, font); }
void parse_strings_file_write_line(File *f, const char *text, int len) { f->write_line(text, len); }
int parse_strings_packfile_read_whole_file(char *buf, int size, const char *name) { return packfile_read_whole_file(buf, size, name); }
void parse_strings_deallocate_from_commonblock(void *p) { deallocate_from_commonblock(p); }
#endif
}

// ---- The module ---------------------------------------------------------------------------------------------------------

static const char *const fn_names[PS_COUNT] = {
    "is_blank", "trim_leading_whitespace", "trim_trailing_whitespace", "trim_whitespace", "int_to_string_with_commas",
    "gr_string_truncate_ellipsis", "strcat_char", "stristr", "strlwr", "strupr", "int_to_string", "int_to_hex_string",
    "float_to_string", "byte_count_to_string", "vector3_to_string_buf", "ptr_to_hex_string", "string_to_wide_charmap",
    "wide_charmap_to_string",
    "String_assign_n", "String_assign_char", "String_alloc", "String_free", "String_c_str", "String_size", "String_empty",
    "String_is_blank", "String_to_lower", "String_to_upper", "String_find_nocase", "String_trim_left", "String_trim_right",
    "String_to_float", "String_trim", "String_clear_thunk", "String_assign_String", "String_assign_cstr",
    "String_assign_char_op", "String_index",
    "String_eq", "cstr_eq_String", "String_eq_cstr", "String_ne", "cstr_ne_String", "String_ne_cstr", "String_lt",
    "cstr_lt_String", "String_lt_cstr", "String_gt", "cstr_gt_String", "String_gt_cstr", "String_le", "cstr_le_String",
    "String_le_cstr", "String_ge", "cstr_ge_String", "String_ge_cstr",
    "TextBuffer_clear", "TextBuffer_get_text", "TextBuffer_get_length", "TextBuffer_append",
    "SkipBlockComment", "SkipSpaces", "SkipWhitespace", "SkipToNextLine", "SkipToWrap", "SkipTo", "SkipPastWrap",
    "SkipPast", "CopyUntil", "GetPosition", "SetPosition", "Close", "Rewind", "Error", "SkipLine", "ReadLine",
    "SkipWhitespaceAndLine", "ReadNextLine", "Peek", "Accept", "AcceptQuoted", "Expect", "ParseBool", "ParseInt",
    "ParseUInt", "ParseFloat", "ParseVector", "ParseMatrix", "ParseDelimitedString", "ParseString", "ParseMultiline",
    "ParseMultilineJoined", "ParseStringList", "ParseIntList", "ParseFloatList", "ParseFlags", "ParseTypeString",
    "bool_to_cstr", "vector3_to_cstr", "matrix3_to_cstr", "file_write_text_block", "AtEnd", "file_blast_into_buffer",
};
static unsigned char fn_checked[PS_COUNT];
RG_COUNTERS(PS_COUNT);
RG_MODULE(M, "parse_strings", PS_COUNT, fn_names, rs_parse_strings_counters, fn_checked);
static unsigned long long pool_skipped;   // compared functions run C++-only while a mempool was current

// For the difftest (src/rust/pathfinding/src/parse_strings/difftest.cpp): the counters by function.
extern "C" const char *rust_parse_strings_function_name(int f) { return f >= 0 && f < PS_COUNT ? fn_names[f] : "?"; }
extern "C" void rust_parse_strings_function_counts(int f, unsigned long long *checks, unsigned long long *diffs,
                                                   unsigned long long *cpp, unsigned long long *rs)
{
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
    *cpp = cpp_calls[f];
    *rs = rs_parse_strings_counters[f];
}
extern "C" int rust_parse_strings_function_checked(int f) { return fn_checked[f]; }

static void init_checked()
{
    for (int f = 0; f < PS_COUNT; f++)
        fn_checked[f] = 1;
    fn_checked[PS_Close] = fn_checked[PS_Error] = fn_checked[PS_file_write_text_block] =
        fn_checked[PS_file_blast_into_buffer] = 0;
}

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_PARSE_STRINGS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report(const char *when)
{
    const unsigned long long *e = rs_parse_strings_counters;
    char extra[480];
    snprintf(extra, sizeof extra,
             "; events: error past end %llu, hex NUL %llu, multiline before start %llu, list over max %llu, stristr long %llu,"
             " wide unwritten %llu, empty NULL buf %llu, text buffer drop past end %llu; pool-skipped %llu",
             e[PS_EV_ERROR_PAST_END], e[PS_EV_HEX_NUL], e[PS_EV_MULTILINE_BEFORE], e[PS_EV_LIST_OVER_MAX],
             e[PS_EV_STRISTR_LONG], e[PS_EV_WIDE_UNWRITTEN], e[PS_EV_EMPTY_NULL], e[PS_EV_TB_DROP_PAST], pool_skipped);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_parse_strings_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust parse_strings: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_parse_strings_level_loaded() {}
#endif

static struct ps_init {
    ps_init() { init_checked(); }
} ps_init_once;

#define TFC(p) RG_CPP_REF(TextFile_ps_cpp, p)
#define STC(p) RG_CPP_REF(String_ps_cpp, p)
#define STK(p) RG_CPP_REF(const String_ps_cpp, p)
#define TBC(p) RG_CPP_REF(TextBuffer_ps_cpp, p)

#ifndef RUST_PARSE_STRINGS_CHECK

// ==== --rust: the public names forward to the Rust ==========================================================================

bool is_blank(const char *s) { return rs_parse_strings_is_blank(s); }
void trim_leading_whitespace(char *d, const char *s) { rs_parse_strings_trim_leading_whitespace(d, s); }
void trim_trailing_whitespace(char *d, const char *s) { rs_parse_strings_trim_trailing_whitespace(d, s); }
void trim_whitespace(char *d, const char *s, int m) { rs_parse_strings_trim_whitespace(d, s, m); }
char *int_to_string_with_commas(char *d, int size, int v) { return rs_parse_strings_int_to_string_with_commas(d, size, v); }
char *gr_string_truncate_ellipsis(char *d, const char *s, int w, int font) { return rs_parse_strings_gr_string_truncate_ellipsis(d, s, w, font); }
char *strcat_char(char *s, char c) { return rs_parse_strings_strcat_char(s, c); }
char *stristr(const char *s, const char *t) { return rs_parse_strings_stristr(s, t); }
char *strlwr(char *s) { return rs_parse_strings_strlwr(s); }
char *strupr(char *s) { return rs_parse_strings_strupr(s); }
char *int_to_string(char *d, int size, int v) { return rs_parse_strings_int_to_string(d, size, v); }
char *int_to_hex_string(char *d, int size, int v) { return rs_parse_strings_int_to_hex_string(d, size, v); }
char *float_to_string(char *d, int size, float v, int p) { return rs_parse_strings_float_to_string(d, size, v, p); }
char *byte_count_to_string(char *d, int size, int b) { return rs_parse_strings_byte_count_to_string(d, size, b); }
char *vector3_to_string_buf(char *d, int size, const vector3 *v, int p) { return rs_parse_strings_vector3_to_string_buf(d, size, v, p); }
char *ptr_to_hex_string(char *d, int size, const void *v) { return rs_parse_strings_ptr_to_hex_string(d, size, v); }
void string_to_wide_charmap(ushort *d, const char *s) { rs_parse_strings_string_to_wide_charmap(d, s); }
void wide_charmap_to_string(char *d, const ushort *s) { rs_parse_strings_wide_charmap_to_string(d, s); }

void String::assign_n(const char *s, int n) { rs_parse_strings_String_assign_n(this, s, n); }
void String::assign_char(char c) { rs_parse_strings_String_assign_char(this, c); }
void String::alloc(int len) { rs_parse_strings_String_alloc(this, len); }
void String::free() { rs_parse_strings_String_free(this); }
const char *String::c_str() const { return rs_parse_strings_String_c_str(this); }
int String::size() const { return rs_parse_strings_String_size(this); }
bool String::empty() const { return rs_parse_strings_String_empty(this); }
bool String::is_blank() const { return rs_parse_strings_String_is_blank(this); }
void String::to_lower() { rs_parse_strings_String_to_lower(this); }
void String::to_upper() { rs_parse_strings_String_to_upper(this); }
int String::find_nocase(const char *s, bool from_end) const { return rs_parse_strings_String_find_nocase(this, s, from_end); }
void String::trim_left() { rs_parse_strings_String_trim_left(this); }
void String::trim_right() { rs_parse_strings_String_trim_right(this); }
float String::to_float() const { return rs_parse_strings_String_to_float(this); }
void String::trim() { rs_parse_strings_String_trim(this); }
bool String::clear_thunk() const { return rs_parse_strings_String_clear_thunk(this); }
String &String::operator=(const String &o) { return *rs_parse_strings_String_assign_String(this, &o); }
String &String::operator=(const char *s) { return *rs_parse_strings_String_assign_cstr(this, s); }
String &String::operator=(char c) { return *rs_parse_strings_String_assign_char_op(this, c); }
char &String::operator[](int n) { return *rs_parse_strings_String_index(this, n); }
bool operator==(const String &a, const String &b) { return rs_parse_strings_String_eq(&a, &b); }
bool operator==(const char *s, const String &b) { return rs_parse_strings_cstr_eq_String(s, &b); }
bool operator==(const String &a, const char *s) { return rs_parse_strings_String_eq_cstr(&a, s); }
bool operator!=(const String &a, const String &b) { return rs_parse_strings_String_ne(&a, &b); }
bool operator!=(const char *s, const String &b) { return rs_parse_strings_cstr_ne_String(s, &b); }
bool operator!=(const String &a, const char *s) { return rs_parse_strings_String_ne_cstr(&a, s); }
bool operator<(const String &a, const String &b) { return rs_parse_strings_String_lt(&a, &b); }
bool operator<(const char *s, const String &b) { return rs_parse_strings_cstr_lt_String(s, &b); }
bool operator<(const String &a, const char *s) { return rs_parse_strings_String_lt_cstr(&a, s); }
bool operator>(const String &a, const String &b) { return rs_parse_strings_String_gt(&a, &b); }
bool operator>(const char *s, const String &b) { return rs_parse_strings_cstr_gt_String(s, &b); }
bool operator>(const String &a, const char *s) { return rs_parse_strings_String_gt_cstr(&a, s); }
bool operator<=(const String &a, const String &b) { return rs_parse_strings_String_le(&a, &b); }
bool operator<=(const char *s, const String &b) { return rs_parse_strings_cstr_le_String(s, &b); }
bool operator<=(const String &a, const char *s) { return rs_parse_strings_String_le_cstr(&a, s); }
bool operator>=(const String &a, const String &b) { return rs_parse_strings_String_ge(&a, &b); }
bool operator>=(const char *s, const String &b) { return rs_parse_strings_cstr_ge_String(s, &b); }
bool operator>=(const String &a, const char *s) { return rs_parse_strings_String_ge_cstr(&a, s); }
void TextBuffer::clear() { rs_parse_strings_TextBuffer_clear(this); }
char *TextBuffer::get_text() { return rs_parse_strings_TextBuffer_get_text(this); }
int TextBuffer::get_length() { return rs_parse_strings_TextBuffer_get_length(this); }
void TextBuffer::append(const char *s) { rs_parse_strings_TextBuffer_append(this, s); }

void TextFile::SkipBlockComment() { rs_parse_strings_SkipBlockComment(this); }
void TextFile::SkipSpaces() { rs_parse_strings_SkipSpaces(this); }
void TextFile::SkipWhitespace() { rs_parse_strings_SkipWhitespace(this); }
void TextFile::SkipToNextLine() { rs_parse_strings_SkipToNextLine(this); }
bool TextFile::SkipToWrap(const char *s) { return rs_parse_strings_SkipToWrap(this, s); }
bool TextFile::SkipTo(const char *s, const char *stop) { return rs_parse_strings_SkipTo(this, s, stop); }
bool TextFile::SkipPastWrap(const char *s) { return rs_parse_strings_SkipPastWrap(this, s); }
bool TextFile::SkipPast(const char *s, const char *stop) { return rs_parse_strings_SkipPast(this, s, stop); }
int TextFile::CopyUntil(char *d, int size, const char *s, const char *stop) { return rs_parse_strings_CopyUntil(this, d, size, s, stop); }
void TextFile::GetPosition(TextFilePosition *p) { rs_parse_strings_GetPosition(this, p); }
void TextFile::SetPosition(TextFilePosition *p) { rs_parse_strings_SetPosition(this, p); }
void TextFile::Close() { rs_parse_strings_Close(this); }
void TextFile::Rewind() { rs_parse_strings_Rewind(this); }
void TextFile::Error(const char *e) { rs_parse_strings_Error(this, e); }
bool TextFile::SkipLine(String *o) { return rs_parse_strings_SkipLine(this, o); }
bool TextFile::ReadLine(char *d, int n) { return rs_parse_strings_ReadLine(this, d, n); }
bool TextFile::SkipWhitespaceAndLine(String *o) { return rs_parse_strings_SkipWhitespaceAndLine(this, o); }
bool TextFile::ReadNextLine(char *d, int n) { return rs_parse_strings_ReadNextLine(this, d, n); }
bool TextFile::Peek(const char *s) { return rs_parse_strings_Peek(this, s); }
bool TextFile::Accept(const char *s) { return rs_parse_strings_Accept(this, s); }
bool TextFile::AcceptQuoted(const char *s) { return rs_parse_strings_AcceptQuoted(this, s); }
void TextFile::Expect(const char *s) { rs_parse_strings_Expect(this, s); }
bool TextFile::ParseBool() { return rs_parse_strings_ParseBool(this); }
int TextFile::ParseInt() { return rs_parse_strings_ParseInt(this); }
unsigned int TextFile::ParseUInt() { return rs_parse_strings_ParseUInt(this); }
float TextFile::ParseFloat() { return rs_parse_strings_ParseFloat(this); }
void TextFile::ParseVector(vector3 *v) { rs_parse_strings_ParseVector(this, v); }
void TextFile::ParseMatrix(matrix *m) { rs_parse_strings_ParseMatrix(this, m); }
int TextFile::ParseDelimitedString(String *o, char a, char b) { return rs_parse_strings_ParseDelimitedString(this, o, a, b); }
int TextFile::ParseString(char *d, int size, char a, char b) { return rs_parse_strings_ParseString(this, d, size, a, b); }
void TextFile::ParseMultiline(String *o, const char *t) { rs_parse_strings_ParseMultiline(this, o, t); }
void TextFile::ParseMultilineJoined(String *o, const char *t) { rs_parse_strings_ParseMultilineJoined(this, o, t); }
int TextFile::ParseStringList(String *l, int n) { return rs_parse_strings_ParseStringList(this, l, n); }
int TextFile::ParseIntList(int *l, int n, TextFileIntLookup f) { return rs_parse_strings_ParseIntList(this, l, n, f); }
int TextFile::ParseFloatList(float *l, int n) { return rs_parse_strings_ParseFloatList(this, l, n); }
int TextFile::ParseFlags(const char **names, int n) { return rs_parse_strings_ParseFlags(this, names, n); }
int TextFile::ParseTypeString(const char **types, int n) { return rs_parse_strings_ParseTypeString(this, types, n); }
void bool_to_cstr(char *d, int size, bool b) { rs_parse_strings_bool_to_cstr(d, size, b); }
void vector3_to_cstr(char *d, int size, const vector3 *v, int p) { rs_parse_strings_vector3_to_cstr(d, size, v, p); }
void matrix3_to_cstr(char *d, int size, const matrix *m, int p) { rs_parse_strings_matrix3_to_cstr(d, size, m, p); }
void file_write_text_block(const char *t, File *f) { rs_parse_strings_file_write_text_block(t, f); }
int TextFile::AtEnd() { return rs_parse_strings_AtEnd(this); }
void file_blast_into_buffer(char *b, int size, const char *n) { rs_parse_strings_file_blast_into_buffer(b, size, n); }

#else // RUST_PARSE_STRINGS_CHECK

// ==== --rust-check: the comparisons =========================================================================================

// One comparison's frame: the depth guard (nested calls run the C++ body `cppexpr`), then the check record c_.
#define CK_BEGIN(F, cppexpr)                                                                                                 \
    RG_NESTED(&M, F, cppexpr);                                                                                               \
    rg_check c_;                                                                                                             \
    rg_begin(&c_, &M, F)
#define CK_CPP(F) M.cpp[F]++
#define CK_END()                                                                                                             \
    do {                                                                                                                     \
        if (rg_end(&c_))                                                                                                     \
            rg_log_diff(&c_, "compared calls):%s", c_.why);                                                                  \
    } while (0)
// The C++ alone (a trace-only function, or a compared one whose copies could not be made safely now).
#define CK_SKIP_POOL(F, cppexpr)                                                                                             \
    do {                                                                                                                     \
        if (get_current_mempool() != NULL) {                                                                                 \
            pool_skipped++;                                                                                                  \
            RG_TRACE_ONLY(&M, F, cppexpr);                                                                                   \
        }                                                                                                                    \
    } while (0)

// ---- TextFile copies ----
struct tf_copy {
    alignas(8) unsigned char b[sizeof(TextFile)];
    TextFile *p() { return (TextFile *)b; }
};
static TextFile *tf_dup(tf_copy *c, const TextFile *t)
{
    memcpy(c->b, t, sizeof(TextFile));
    return c->p();
}
static void tf_cmp(rg_check *c, const TextFile *r, const TextFile *k)
{
    if (r->cursor != k->cursor)
        rg_note(c, " cursor rs +%lld cpp +%lld;", (long long)(r->cursor - k->buffer), (long long)(k->cursor - k->buffer));
    rg_ck_i(c, "line", r->line, k->line);
    rg_ck_p(c, "buffer", r->buffer, k->buffer);
    rg_ck_i(c, "size", r->size, k->size);
    if (memcmp(r->filename, k->filename, sizeof r->filename))
        rg_note(c, " filename;");
}

// ---- String copies (heap only: see CK_SKIP_POOL) ----
static size_t str_cap(const String *s)
{
    size_t n = strlen(s->buf);
    return (s->max_len > 0 && (size_t)s->max_len > n ? (size_t)s->max_len : n) + 1;
}
static void str_dup(String *d, const String *s)
{
    d->max_len = s->max_len;
    d->buf = NULL;
    if (s->buf != NULL) {
        size_t cap = str_cap(s);
        d->buf = new char[cap];
        memcpy(d->buf, s->buf, cap);
    }
}
static void str_drop(String *d)
{
    if (d->buf != NULL)
        delete d->buf;
    d->buf = NULL;
}
static void str_cmp(rg_check *c, const char *what, const String *r, const String *k)
{
    if (r->max_len != k->max_len)
        rg_note(c, " %s.max_len rs %d cpp %d;", what, r->max_len, k->max_len);
    if ((r->buf == NULL) != (k->buf == NULL)) {
        rg_note(c, " %s.buf rs %s cpp %s;", what, r->buf ? "set" : "NULL", k->buf ? "set" : "NULL");
        return;
    }
    if (r->buf == NULL)
        return;
    // The text and its terminator: past it the bytes may be uninitialised (alloc), and differ between the two buffers.
    size_t cr = strlen(r->buf) + 1, ck = strlen(k->buf) + 1;
    if (cr != ck || memcmp(r->buf, k->buf, cr))
        rg_note(c, " %s rs \"%.40s\" cpp \"%.40s\";", what, r->buf, k->buf);
}

// ---- C string scratch buffers ----
enum { SCRATCH = 1 << 16 };
static char scratch[SCRATCH + 64];
static int scratch_users;   // the depth guard makes this one at most; checked anyway
// The Rust's destination: prefilled with n bytes of dest (n <= SCRATCH; 0 = none).
static char *scr_dest(const char *dest, long long n)
{
    scratch_users++;
    if (n > 0 && dest != NULL)
        memcpy(scratch, dest, (size_t)(n < SCRATCH ? n : SCRATCH));
    else
        scratch[0] = 0;
    return scratch;
}
static void scr_done() { scratch_users--; }
// For the difftest only: after its DebugError stand-in jumped out of a comparison (an Error in the Rust side), the
// depth guard and the scratch are reset. The game never returns from DebugError.
extern "C" void rust_parse_strings_test_depth(int d) { M.depth = d; }
extern "C" void rust_parse_strings_test_reset()
{
    M.depth = 0;
    scratch_users = 0;
}
static void cstr_cmp(rg_check *c, const char *what, const char *r, const char *k)
{
    size_t nr = strlen(r), nk = strlen(k);
    if (nr != nk || memcmp(r, k, nr))
        rg_note(c, " %s rs \"%.60s\" cpp \"%.60s\";", what, r, k);
}
// A returned pointer that is dest (or NULL) on both sides.
static void ret_cmp(rg_check *c, const char *rret, const char *rdest, const char *kret, const char *kdest)
{
    int rc = rret == NULL ? 0 : rret == rdest ? 1 : 2, kc = kret == NULL ? 0 : kret == kdest ? 1 : 2;
    if (rc != kc)
        rg_note(c, " returned rs %d cpp %d (0 NULL, 1 dest, 2 other);", rc, kc);
}

// ---- plainstring.cpp ----

bool is_blank(const char *s)
{
    CK_BEGIN(PS_is_blank, cpp_is_blank(s));
    bool r = rs_parse_strings_is_blank(s);
    CK_CPP(PS_is_blank);
    bool k = cpp_is_blank(s);
    rg_ck_i(&c_, "result", r, k);
    CK_END();
    return k;
}

// A (dest, src) writer: the Rust writes the scratch (from a copy of src when they are the same buffer).
#define DEST_SRC(F, call_rs, call_cpp)                                                                                       \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    char *rd = scr_dest(dest == src ? src : NULL, dest == src ? (long long)strlen(src) + 1 : 0);                             \
    const char *rs_src = dest == src ? rd : src;                                                                             \
    call_rs;                                                                                                                 \
    CK_CPP(F);                                                                                                               \
    call_cpp;                                                                                                                \
    cstr_cmp(&c_, "dest", rd, dest);                                                                                         \
    scr_done();                                                                                                              \
    CK_END()

void trim_leading_whitespace(char *dest, const char *src)
{
    DEST_SRC(PS_trim_leading_whitespace, rs_parse_strings_trim_leading_whitespace(rd, rs_src),
             cpp_trim_leading_whitespace(dest, src));
}
void trim_trailing_whitespace(char *dest, const char *src)
{
    DEST_SRC(PS_trim_trailing_whitespace, rs_parse_strings_trim_trailing_whitespace(rd, rs_src),
             cpp_trim_trailing_whitespace(dest, src));
}
void trim_whitespace(char *dest, const char *src, int m)
{
    DEST_SRC(PS_trim_whitespace, rs_parse_strings_trim_whitespace(rd, rs_src, m), cpp_trim_whitespace(dest, src, m));
}

// A writer into dest that returns dest (or NULL): the Rust writes the scratch.
#define DEST_RET(F, call_rs, call_cpp)                                                                                       \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    char *rd = scr_dest(NULL, 0);                                                                                            \
    char *r = call_rs;                                                                                                       \
    CK_CPP(F);                                                                                                               \
    char *k = call_cpp;                                                                                                      \
    ret_cmp(&c_, r, rd, k, dest);                                                                                            \
    if (r && k)                                                                                                              \
        cstr_cmp(&c_, "dest", rd, dest);                                                                                     \
    scr_done();                                                                                                              \
    CK_END();                                                                                                                \
    return k

char *int_to_string_with_commas(char *dest, int size, int v)
{
    DEST_RET(PS_int_to_string_with_commas, rs_parse_strings_int_to_string_with_commas(rd, size, v),
             cpp_int_to_string_with_commas(dest, size, v));
}
char *gr_string_truncate_ellipsis(char *dest, const char *s, int w, int font)
{
    DEST_RET(PS_gr_string_truncate_ellipsis, rs_parse_strings_gr_string_truncate_ellipsis(rd, s, w, font),
             cpp_gr_string_truncate_ellipsis(dest, s, w, font));
}
char *int_to_string(char *dest, int size, int v)
{
    DEST_RET(PS_int_to_string, rs_parse_strings_int_to_string(rd, size, v), cpp_int_to_string(dest, size, v));
}
char *int_to_hex_string(char *dest, int size, int v)
{
    DEST_RET(PS_int_to_hex_string, rs_parse_strings_int_to_hex_string(rd, size, v), cpp_int_to_hex_string(dest, size, v));
}
char *float_to_string(char *dest, int size, float v, int p)
{
    DEST_RET(PS_float_to_string, rs_parse_strings_float_to_string(rd, size, v, p), cpp_float_to_string(dest, size, v, p));
}
char *byte_count_to_string(char *dest, int size, int b)
{
    DEST_RET(PS_byte_count_to_string, rs_parse_strings_byte_count_to_string(rd, size, b),
             cpp_byte_count_to_string(dest, size, b));
}
char *vector3_to_string_buf(char *dest, int size, const vector3 *v, int p)
{
    DEST_RET(PS_vector3_to_string_buf, rs_parse_strings_vector3_to_string_buf(rd, size, v, p),
             cpp_vector3_to_string_buf(dest, size, v, p));
}
char *ptr_to_hex_string(char *dest, int size, const void *v)
{
    DEST_RET(PS_ptr_to_hex_string, rs_parse_strings_ptr_to_hex_string(rd, size, v), cpp_ptr_to_hex_string(dest, size, v));
}

// In place: the Rust works on a copy of the string.
#define IN_PLACE(F, extra, call_rs, call_cpp)                                                                                \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    char *rd = scr_dest(s, (long long)strlen(s) + 1 + (extra));                                                              \
    char *r = call_rs;                                                                                                       \
    CK_CPP(F);                                                                                                               \
    char *k = call_cpp;                                                                                                      \
    ret_cmp(&c_, r, rd, k, s);                                                                                               \
    cstr_cmp(&c_, "string", rd, s);                                                                                          \
    scr_done();                                                                                                              \
    CK_END();                                                                                                                \
    return k

char *strcat_char(char *s, char ch)
{
    IN_PLACE(PS_strcat_char, 1, rs_parse_strings_strcat_char(rd, ch), cpp_strcat_char(s, ch));
}
char *strlwr(char *s) { IN_PLACE(PS_strlwr, 0, rs_parse_strings_strlwr(rd), cpp_strlwr(s)); }
char *strupr(char *s) { IN_PLACE(PS_strupr, 0, rs_parse_strings_strupr(rd), cpp_strupr(s)); }

char *stristr(const char *s, const char *t)
{
    CK_BEGIN(PS_stristr, cpp_stristr(s, t));
    char *r = rs_parse_strings_stristr(s, t);
    CK_CPP(PS_stristr);
    char *k = cpp_stristr(s, t);
    rg_ck_p(&c_, "result", r, k);
    CK_END();
    return k;
}

void string_to_wide_charmap(ushort *dest, const char *src)
{
    CK_BEGIN(PS_string_to_wide_charmap, cpp_string_to_wide_charmap(dest, src));
    ushort *rd = (ushort *)scr_dest(NULL, 0);
    rs_parse_strings_string_to_wide_charmap(rd, src);
    CK_CPP(PS_string_to_wide_charmap);
    cpp_string_to_wide_charmap(dest, src);
    for (int i = 0;; i++) {
        if (rd[i] != dest[i]) {
            rg_note(&c_, " dest[%d] rs %04x cpp %04x;", i, rd[i], dest[i]);
            break;
        }
        if (dest[i] == 0)
            break;
    }
    scr_done();
    CK_END();
}

void wide_charmap_to_string(char *dest, const ushort *src)
{
    CK_BEGIN(PS_wide_charmap_to_string, cpp_wide_charmap_to_string(dest, src));
    // A wide char outside the table leaves its byte unwritten: the scratch starts as dest.
    int n = 0;
    while (src[n] != 0)
        n++;
    char *rd = scr_dest(dest, n + 1);
    rs_parse_strings_wide_charmap_to_string(rd, src);
    CK_CPP(PS_wide_charmap_to_string);
    cpp_wide_charmap_to_string(dest, src);
    if (memcmp(rd, dest, (size_t)n + 1))
        rg_note(&c_, " dest rs \"%.40s\" cpp \"%.40s\";", rd, dest);
    scr_done();
    CK_END();
}

// ---- String ----

// A member that writes the String: the Rust on a deep copy (heap only).
#define STR_MUT(F, call_rs, call_cpp)                                                                                        \
    CK_SKIP_POOL(F, call_cpp);                                                                                               \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    alignas(String) unsigned char rc_[sizeof(String)];   /* raw: no constructor or destructor runs */                       \
    String *rt = (String *)rc_;                                                                                              \
    str_dup(rt, this);                                                                                                       \
    (void)rt;                                                                                                                \
    call_rs;                                                                                                                 \
    CK_CPP(F);                                                                                                               \
    call_cpp;                                                                                                                \
    str_cmp(&c_, "this", rt, this);                                                                                          \
    str_drop(rt);                                                                                                            \
    CK_END()

// The copy's buf stands in for this->buf where an argument points into it.
#define ALIAS(p) ((const char *)(p) >= (const char *)buf && buf != NULL && (p) != NULL && (const char *)(p) < buf + str_cap(this) \
                      ? rt->buf + ((const char *)(p) - buf) : (p))

void String::assign_n(const char *s, int n)
{
    STR_MUT(PS_String_assign_n, rs_parse_strings_String_assign_n(rt, ALIAS(s), n), STC(this)->cpp_assign_n(s, n));
}
void String::assign_char(char ch)
{
    STR_MUT(PS_String_assign_char, rs_parse_strings_String_assign_char(rt, ch), STC(this)->cpp_assign_char(ch));
}
void String::alloc(int len) { STR_MUT(PS_String_alloc, rs_parse_strings_String_alloc(rt, len), STC(this)->cpp_alloc(len)); }
void String::free() { STR_MUT(PS_String_free, rs_parse_strings_String_free(rt), STC(this)->cpp_free()); }
void String::to_lower() { STR_MUT(PS_String_to_lower, rs_parse_strings_String_to_lower(rt), STC(this)->cpp_to_lower()); }
void String::to_upper() { STR_MUT(PS_String_to_upper, rs_parse_strings_String_to_upper(rt), STC(this)->cpp_to_upper()); }
void String::trim_left() { STR_MUT(PS_String_trim_left, rs_parse_strings_String_trim_left(rt), STC(this)->cpp_trim_left()); }
void String::trim_right() { STR_MUT(PS_String_trim_right, rs_parse_strings_String_trim_right(rt), STC(this)->cpp_trim_right()); }
void String::trim() { STR_MUT(PS_String_trim, rs_parse_strings_String_trim(rt), STC(this)->cpp_trim()); }

String &String::operator=(const String &o)
{
    const String *ro = &o;
    String *rr = NULL;
    STR_MUT(PS_String_assign_String, (rr = rs_parse_strings_String_assign_String(rt, &o == this ? rt : ro)),
            STC(this)->operator=(*STK(&o)));
    (void)rr;
    return *this;
}
String &String::operator=(const char *s)
{
    String *rr = NULL;
    STR_MUT(PS_String_assign_cstr, (rr = rs_parse_strings_String_assign_cstr(rt, ALIAS(s))), STC(this)->operator=(s));
    (void)rr;
    return *this;
}
String &String::operator=(char ch)
{
    STR_MUT(PS_String_assign_char_op, rs_parse_strings_String_assign_char_op(rt, ch), STC(this)->operator=(ch));
    return *this;
}

// A const member: both on the same object.
#define STR_PURE(F, T, call_rs, call_cpp, cmp)                                                                               \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    T r = call_rs;                                                                                                           \
    CK_CPP(F);                                                                                                               \
    T k = call_cpp;                                                                                                          \
    cmp;                                                                                                                     \
    CK_END();                                                                                                                \
    return k

const char *String::c_str() const
{
    STR_PURE(PS_String_c_str, const char *, rs_parse_strings_String_c_str(this), STK(this)->cpp_c_str(),
             if ((r == buf) != (k == buf)) rg_note(&c_, " result rs %s cpp %s;", r == buf ? "buf" : "\"\"", k == buf ? "buf" : "\"\"");
             else cstr_cmp(&c_, "result", r, k));
}
int String::size() const { STR_PURE(PS_String_size, int, rs_parse_strings_String_size(this), STK(this)->cpp_size(), rg_ck_i(&c_, "result", r, k)); }
bool String::empty() const { STR_PURE(PS_String_empty, bool, rs_parse_strings_String_empty(this), STK(this)->cpp_empty(), rg_ck_i(&c_, "result", r, k)); }
bool String::is_blank() const
{
    STR_PURE(PS_String_is_blank, bool, rs_parse_strings_String_is_blank(this), STK(this)->cpp_is_blank(), rg_ck_i(&c_, "result", r, k));
}
int String::find_nocase(const char *s, bool from_end) const
{
    STR_PURE(PS_String_find_nocase, int, rs_parse_strings_String_find_nocase(this, s, from_end),
             STK(this)->cpp_find_nocase(s, from_end), rg_ck_i(&c_, "result", r, k));
}
float String::to_float() const
{
    STR_PURE(PS_String_to_float, float, rs_parse_strings_String_to_float(this), STK(this)->cpp_to_float(), rg_ck_f(&c_, "result", r, k));
}
bool String::clear_thunk() const
{
    STR_PURE(PS_String_clear_thunk, bool, rs_parse_strings_String_clear_thunk(this), STK(this)->cpp_clear_thunk(),
             rg_ck_i(&c_, "result", r, k));
}
char &String::operator[](int n)
{
    CK_BEGIN(PS_String_index, STC(this)->operator[](n));
    char *r = rs_parse_strings_String_index(this, n);
    CK_CPP(PS_String_index);
    char *k = &STC(this)->operator[](n);
    bool rin = buf != NULL && r >= buf && r < buf + max_len, kin = buf != NULL && k >= buf && k < buf + max_len;
    if (rin != kin || (rin && r != k))
        rg_note(&c_, " result rs %s%lld cpp %s%lld;", rin ? "+" : "spare ", rin ? (long long)(r - buf) : 0LL, kin ? "+" : "spare ",
                kin ? (long long)(k - buf) : 0LL);
    else if (!rin && (*r != 0 || *k != 0))
        rg_note(&c_, " spare char rs %d cpp %d;", *r, *k);
    CK_END();
    return *k;
}

#define CMP_OP(F, A, B, rsfn, cppexpr)                                                                                       \
    CK_BEGIN(F, cppexpr);                                                                                                    \
    bool r = rsfn(A, B);                                                                                                     \
    CK_CPP(F);                                                                                                               \
    bool k = cppexpr;                                                                                                        \
    rg_ck_i(&c_, "result", r, k);                                                                                            \
    CK_END();                                                                                                                \
    return k

bool operator==(const String &a, const String &b) { CMP_OP(PS_String_eq, &a, &b, rs_parse_strings_String_eq, ps_cpp::operator==(a, b)); }
bool operator==(const char *s, const String &b) { CMP_OP(PS_cstr_eq_String, s, &b, rs_parse_strings_cstr_eq_String, ps_cpp::operator==(s, b)); }
bool operator==(const String &a, const char *s) { CMP_OP(PS_String_eq_cstr, &a, s, rs_parse_strings_String_eq_cstr, ps_cpp::operator==(a, s)); }
bool operator!=(const String &a, const String &b) { CMP_OP(PS_String_ne, &a, &b, rs_parse_strings_String_ne, ps_cpp::operator!=(a, b)); }
bool operator!=(const char *s, const String &b) { CMP_OP(PS_cstr_ne_String, s, &b, rs_parse_strings_cstr_ne_String, ps_cpp::operator!=(s, b)); }
bool operator!=(const String &a, const char *s) { CMP_OP(PS_String_ne_cstr, &a, s, rs_parse_strings_String_ne_cstr, ps_cpp::operator!=(a, s)); }
bool operator<(const String &a, const String &b) { CMP_OP(PS_String_lt, &a, &b, rs_parse_strings_String_lt, ps_cpp::operator<(a, b)); }
bool operator<(const char *s, const String &b) { CMP_OP(PS_cstr_lt_String, s, &b, rs_parse_strings_cstr_lt_String, ps_cpp::operator<(s, b)); }
bool operator<(const String &a, const char *s) { CMP_OP(PS_String_lt_cstr, &a, s, rs_parse_strings_String_lt_cstr, ps_cpp::operator<(a, s)); }
bool operator>(const String &a, const String &b) { CMP_OP(PS_String_gt, &a, &b, rs_parse_strings_String_gt, ps_cpp::operator>(a, b)); }
bool operator>(const char *s, const String &b) { CMP_OP(PS_cstr_gt_String, s, &b, rs_parse_strings_cstr_gt_String, ps_cpp::operator>(s, b)); }
bool operator>(const String &a, const char *s) { CMP_OP(PS_String_gt_cstr, &a, s, rs_parse_strings_String_gt_cstr, ps_cpp::operator>(a, s)); }
bool operator<=(const String &a, const String &b) { CMP_OP(PS_String_le, &a, &b, rs_parse_strings_String_le, ps_cpp::operator<=(a, b)); }
bool operator<=(const char *s, const String &b) { CMP_OP(PS_cstr_le_String, s, &b, rs_parse_strings_cstr_le_String, ps_cpp::operator<=(s, b)); }
bool operator<=(const String &a, const char *s) { CMP_OP(PS_String_le_cstr, &a, s, rs_parse_strings_String_le_cstr, ps_cpp::operator<=(a, s)); }
bool operator>=(const String &a, const String &b) { CMP_OP(PS_String_ge, &a, &b, rs_parse_strings_String_ge, ps_cpp::operator>=(a, b)); }
bool operator>=(const char *s, const String &b) { CMP_OP(PS_cstr_ge_String, s, &b, rs_parse_strings_cstr_ge_String, ps_cpp::operator>=(s, b)); }
bool operator>=(const String &a, const char *s) { CMP_OP(PS_String_ge_cstr, &a, s, rs_parse_strings_String_ge_cstr, ps_cpp::operator>=(a, s)); }

// ---- TextBuffer: the Rust on a copy with its own buffer (size bytes) ----

struct tb_copy {
    alignas(TextBuffer) unsigned char raw[sizeof(TextBuffer)];   // no constructor or destructor runs
    char *mem;
};
static TextBuffer *tb_dup(tb_copy *c, const TextBuffer *t)
{
    TextBuffer *ct = (TextBuffer *)c->raw;
    memcpy(ct, t, sizeof(TextBuffer));
    size_t n = t->size > 0 ? (size_t)t->size : 1;
    // Twice the size, zeroed past it: an append that drops more lines than the text has (too few newlines) copies from
    // past the terminator and can then write past size (the original's overrun, notes); the copy must not overrun the heap.
    c->mem = (char *)calloc(2 * n + 2, 1);
    memcpy(c->mem, t->buf, n);
    ct->buf = c->mem;
    return ct;
}
static void tb_cmp(rg_check *c, const TextBuffer *r, const TextBuffer *k)
{
    rg_ck_i(c, "length", r->length, k->length);
    rg_ck_i(c, "num_lines", r->num_lines, k->num_lines);
    rg_ck_i(c, "size", r->size, k->size);
    rg_ck_i(c, "max_lines", r->max_lines, k->max_lines);
    rg_ck_i(c, "external", r->external, k->external);
    cstr_cmp(c, "text", r->buf, k->buf);
}
#define TB_MUT(F, call_rs, call_cpp)                                                                                         \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    tb_copy tc_;                                                                                                             \
    TextBuffer *rt = tb_dup(&tc_, this);                                                                                     \
    call_rs;                                                                                                                 \
    CK_CPP(F);                                                                                                               \
    call_cpp;                                                                                                                \
    tb_cmp(&c_, rt, this);                                                                                                   \
    ::free(tc_.mem);                                                                                                         \
    CK_END()

void TextBuffer::clear() { TB_MUT(PS_TextBuffer_clear, rs_parse_strings_TextBuffer_clear(rt), TBC(this)->cpp_clear()); }
void TextBuffer::append(const char *s) { TB_MUT(PS_TextBuffer_append, rs_parse_strings_TextBuffer_append(rt, s), TBC(this)->cpp_append(s)); }
char *TextBuffer::get_text()
{
    CK_BEGIN(PS_TextBuffer_get_text, TBC(this)->cpp_get_text());
    char *r = rs_parse_strings_TextBuffer_get_text(this);
    CK_CPP(PS_TextBuffer_get_text);
    char *k = TBC(this)->cpp_get_text();
    rg_ck_p(&c_, "result", r, k);
    CK_END();
    return k;
}
int TextBuffer::get_length()
{
    CK_BEGIN(PS_TextBuffer_get_length, TBC(this)->cpp_get_length());
    int r = rs_parse_strings_TextBuffer_get_length(this);
    CK_CPP(PS_TextBuffer_get_length);
    int k = TBC(this)->cpp_get_length();
    rg_ck_i(&c_, "result", r, k);
    CK_END();
    return k;
}

// ---- TextFile ----

// A member on a copy of the TextFile for the Rust; `cmp` compares the results after tf_cmp.
#define TF_V(F, call_rs, call_cpp)                                                                                           \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    tf_copy tc_;                                                                                                             \
    TextFile *rt = tf_dup(&tc_, this);                                                                                       \
    call_rs;                                                                                                                 \
    CK_CPP(F);                                                                                                               \
    call_cpp;                                                                                                                \
    tf_cmp(&c_, rt, this);                                                                                                   \
    CK_END()
#define TF_R(F, T, call_rs, call_cpp, cmp)                                                                                   \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    tf_copy tc_;                                                                                                             \
    TextFile *rt = tf_dup(&tc_, this);                                                                                       \
    T r = call_rs;                                                                                                           \
    CK_CPP(F);                                                                                                               \
    T k = call_cpp;                                                                                                          \
    tf_cmp(&c_, rt, this);                                                                                                   \
    cmp;                                                                                                                     \
    CK_END();                                                                                                                \
    return k
#define CMP_I rg_ck_i(&c_, "result", r, k)

void TextFile::SkipBlockComment() { TF_V(PS_SkipBlockComment, rs_parse_strings_SkipBlockComment(rt), TFC(this)->cpp_SkipBlockComment()); }
void TextFile::SkipSpaces() { TF_V(PS_SkipSpaces, rs_parse_strings_SkipSpaces(rt), TFC(this)->cpp_SkipSpaces()); }
void TextFile::SkipWhitespace() { TF_V(PS_SkipWhitespace, rs_parse_strings_SkipWhitespace(rt), TFC(this)->cpp_SkipWhitespace()); }
void TextFile::SkipToNextLine() { TF_V(PS_SkipToNextLine, rs_parse_strings_SkipToNextLine(rt), TFC(this)->cpp_SkipToNextLine()); }
bool TextFile::SkipToWrap(const char *s) { TF_R(PS_SkipToWrap, bool, rs_parse_strings_SkipToWrap(rt, s), TFC(this)->cpp_SkipToWrap(s), CMP_I); }
bool TextFile::SkipTo(const char *s, const char *stop)
{
    TF_R(PS_SkipTo, bool, rs_parse_strings_SkipTo(rt, s, stop), TFC(this)->cpp_SkipTo(s, stop), CMP_I);
}
bool TextFile::SkipPastWrap(const char *s) { TF_R(PS_SkipPastWrap, bool, rs_parse_strings_SkipPastWrap(rt, s), TFC(this)->cpp_SkipPastWrap(s), CMP_I); }
bool TextFile::SkipPast(const char *s, const char *stop)
{
    TF_R(PS_SkipPast, bool, rs_parse_strings_SkipPast(rt, s, stop), TFC(this)->cpp_SkipPast(s, stop), CMP_I);
}
// dest: the Rust writes the scratch, which starts as dest (size bytes: a failed ReadLine leaves it, CopyUntil reads it back).
#define TF_DEST(F, call_rs, call_cpp, nbytes, cmp)                                                                           \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    tf_copy tc_;                                                                                                             \
    TextFile *rt = tf_dup(&tc_, this);                                                                                       \
    char *rd = scr_dest(dest, nbytes);                                                                                       \
    auto r = call_rs;                                                                                                        \
    CK_CPP(F);                                                                                                               \
    auto k = call_cpp;                                                                                                       \
    tf_cmp(&c_, rt, this);                                                                                                   \
    cmp;                                                                                                                     \
    scr_done();                                                                                                              \
    CK_END();                                                                                                                \
    return k
int TextFile::CopyUntil(char *dest, int size, const char *s, const char *stop)
{
    TF_DEST(PS_CopyUntil, rs_parse_strings_CopyUntil(rt, rd, size, s, stop), TFC(this)->cpp_CopyUntil(dest, size, s, stop), size,
            (CMP_I, cstr_cmp(&c_, "dest", rd, dest)));
}
bool TextFile::ReadLine(char *dest, int n)
{
    TF_DEST(PS_ReadLine, rs_parse_strings_ReadLine(rt, rd, n), TFC(this)->cpp_ReadLine(dest, n), n,
            (CMP_I, (r && k) ? cstr_cmp(&c_, "dest", rd, dest) : (void)0));
}
bool TextFile::ReadNextLine(char *dest, int n)
{
    TF_DEST(PS_ReadNextLine, rs_parse_strings_ReadNextLine(rt, rd, n), TFC(this)->cpp_ReadNextLine(dest, n), n,
            (CMP_I, (r && k) ? cstr_cmp(&c_, "dest", rd, dest) : (void)0));
}
int TextFile::ParseString(char *dest, int size, char a, char b)
{
    TF_DEST(PS_ParseString, rs_parse_strings_ParseString(rt, rd, size, a, b), TFC(this)->cpp_ParseString(dest, size, a, b), size,
            (CMP_I, cstr_cmp(&c_, "dest", rd, dest)));
}

void TextFile::GetPosition(TextFilePosition *p)
{
    CK_BEGIN(PS_GetPosition, TFC(this)->cpp_GetPosition(p));
    TextFilePosition rp = *p;
    rs_parse_strings_GetPosition(this, &rp);
    CK_CPP(PS_GetPosition);
    TFC(this)->cpp_GetPosition(p);
    rg_ck_i(&c_, "pos.line", rp.line, p->line);
    rg_ck_p(&c_, "pos.cursor", rp.cursor, p->cursor);
    CK_END();
}
void TextFile::SetPosition(TextFilePosition *p) { TF_V(PS_SetPosition, rs_parse_strings_SetPosition(rt, p), TFC(this)->cpp_SetPosition(p)); }
void TextFile::Close() { RG_TRACE_ONLY(&M, PS_Close, TFC(this)->cpp_Close()); }
void TextFile::Rewind() { TF_V(PS_Rewind, rs_parse_strings_Rewind(rt), TFC(this)->cpp_Rewind()); }
void TextFile::Error(const char *e) { RG_TRACE_ONLY(&M, PS_Error, TFC(this)->cpp_Error(e)); }

// A String out-parameter: the Rust on a deep copy (heap only).
#define TF_STR(F, T, call_rs, call_cpp, cmp)                                                                                 \
    CK_SKIP_POOL(F, call_cpp);                                                                                               \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    tf_copy tc_;                                                                                                             \
    TextFile *rt = tf_dup(&tc_, this);                                                                                       \
    alignas(String) unsigned char rob_[sizeof(String)];                                                                      \
    String &ro_ = *(String *)rob_;                                                                                           \
    str_dup(&ro_, o);                                                                                                        \
    T r = call_rs;                                                                                                           \
    CK_CPP(F);                                                                                                               \
    T k = call_cpp;                                                                                                          \
    tf_cmp(&c_, rt, this);                                                                                                   \
    str_cmp(&c_, "out", &ro_, o);                                                                                            \
    cmp;                                                                                                                     \
    str_drop(&ro_);                                                                                                          \
    CK_END();                                                                                                                \
    return k
bool TextFile::SkipLine(String *o) { TF_STR(PS_SkipLine, bool, rs_parse_strings_SkipLine(rt, &ro_), TFC(this)->cpp_SkipLine(o), CMP_I); }
bool TextFile::SkipWhitespaceAndLine(String *o)
{
    TF_STR(PS_SkipWhitespaceAndLine, bool, rs_parse_strings_SkipWhitespaceAndLine(rt, &ro_), TFC(this)->cpp_SkipWhitespaceAndLine(o),
           CMP_I);
}
int TextFile::ParseDelimitedString(String *o, char a, char b)
{
    TF_STR(PS_ParseDelimitedString, int, rs_parse_strings_ParseDelimitedString(rt, &ro_, a, b),
           TFC(this)->cpp_ParseDelimitedString(o, a, b), CMP_I);
}
void TextFile::ParseMultiline(String *o, const char *t)
{
    CK_SKIP_POOL(PS_ParseMultiline, TFC(this)->cpp_ParseMultiline(o, t));
    CK_BEGIN(PS_ParseMultiline, TFC(this)->cpp_ParseMultiline(o, t));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    alignas(String) unsigned char rob_[sizeof(String)];
    String &ro_ = *(String *)rob_;
    str_dup(&ro_, o);
    rs_parse_strings_ParseMultiline(rt, &ro_, t);
    CK_CPP(PS_ParseMultiline);
    TFC(this)->cpp_ParseMultiline(o, t);
    tf_cmp(&c_, rt, this);
    str_cmp(&c_, "out", &ro_, o);
    str_drop(&ro_);
    CK_END();
}
void TextFile::ParseMultilineJoined(String *o, const char *t)
{
    CK_SKIP_POOL(PS_ParseMultilineJoined, TFC(this)->cpp_ParseMultilineJoined(o, t));
    CK_BEGIN(PS_ParseMultilineJoined, TFC(this)->cpp_ParseMultilineJoined(o, t));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    alignas(String) unsigned char rob_[sizeof(String)];
    String &ro_ = *(String *)rob_;
    str_dup(&ro_, o);
    rs_parse_strings_ParseMultilineJoined(rt, &ro_, t);
    CK_CPP(PS_ParseMultilineJoined);
    TFC(this)->cpp_ParseMultilineJoined(o, t);
    tf_cmp(&c_, rt, this);
    str_cmp(&c_, "out", &ro_, o);
    str_drop(&ro_);
    CK_END();
}

bool TextFile::Peek(const char *s) { TF_R(PS_Peek, bool, rs_parse_strings_Peek(rt, s), TFC(this)->cpp_Peek(s), CMP_I); }
bool TextFile::Accept(const char *s) { TF_R(PS_Accept, bool, rs_parse_strings_Accept(rt, s), TFC(this)->cpp_Accept(s), CMP_I); }
bool TextFile::AcceptQuoted(const char *s) { TF_R(PS_AcceptQuoted, bool, rs_parse_strings_AcceptQuoted(rt, s), TFC(this)->cpp_AcceptQuoted(s), CMP_I); }
void TextFile::Expect(const char *s) { TF_V(PS_Expect, rs_parse_strings_Expect(rt, s), TFC(this)->cpp_Expect(s)); }
bool TextFile::ParseBool() { TF_R(PS_ParseBool, bool, rs_parse_strings_ParseBool(rt), TFC(this)->cpp_ParseBool(), CMP_I); }
int TextFile::ParseInt() { TF_R(PS_ParseInt, int, rs_parse_strings_ParseInt(rt), TFC(this)->cpp_ParseInt(), CMP_I); }
unsigned int TextFile::ParseUInt() { TF_R(PS_ParseUInt, unsigned int, rs_parse_strings_ParseUInt(rt), TFC(this)->cpp_ParseUInt(), CMP_I); }
float TextFile::ParseFloat()
{
    TF_R(PS_ParseFloat, float, rs_parse_strings_ParseFloat(rt), TFC(this)->cpp_ParseFloat(), rg_ck_f(&c_, "result", r, k));
}
void TextFile::ParseVector(vector3 *v)
{
    CK_BEGIN(PS_ParseVector, TFC(this)->cpp_ParseVector(v));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    float rv[3];
    memcpy(rv, v, sizeof rv);
    rs_parse_strings_ParseVector(rt, (vector3 *)rv);
    CK_CPP(PS_ParseVector);
    TFC(this)->cpp_ParseVector(v);
    tf_cmp(&c_, rt, this);
    rg_ck_floats(&c_, "v", rv, (const float *)v, 3);
    CK_END();
}
void TextFile::ParseMatrix(matrix *m)
{
    CK_BEGIN(PS_ParseMatrix, TFC(this)->cpp_ParseMatrix(m));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    float rm[9];
    memcpy(rm, m, sizeof rm);
    rs_parse_strings_ParseMatrix(rt, (matrix *)rm);
    CK_CPP(PS_ParseMatrix);
    TFC(this)->cpp_ParseMatrix(m);
    tf_cmp(&c_, rt, this);
    rg_ck_floats(&c_, "m", rm, (const float *)m, 9);
    CK_END();
}

// The lists: the Rust's elements in a scratch array prefilled from the real one (max_count, plus spare room: the count
// is not checked).
enum { LIST_SPARE = 64 };
int TextFile::ParseStringList(String *list, int max_count)
{
    CK_SKIP_POOL(PS_ParseStringList, TFC(this)->cpp_ParseStringList(list, max_count));
    CK_BEGIN(PS_ParseStringList, TFC(this)->cpp_ParseStringList(list, max_count));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    int nmax = max_count > 0 ? max_count : 0;
    String *rl = (String *)calloc((size_t)nmax + LIST_SPARE, sizeof(String));
    for (int i = 0; i < nmax; i++)
        str_dup(&rl[i], &list[i]);
    int r = rs_parse_strings_ParseStringList(rt, rl, max_count);
    CK_CPP(PS_ParseStringList);
    int k = TFC(this)->cpp_ParseStringList(list, max_count);
    tf_cmp(&c_, rt, this);
    CMP_I;
    for (int i = 0; i < r && i < k && i < nmax + LIST_SPARE; i++) {
        char what[24];
        snprintf(what, sizeof what, "list[%d]", i);
        str_cmp(&c_, what, &rl[i], &list[i]);
    }
    for (int i = 0; i < nmax + LIST_SPARE; i++)
        str_drop(&rl[i]);
    ::free(rl);
    CK_END();
    return k;
}
int TextFile::ParseIntList(int *list, int max_count, TextFileIntLookup lookup)
{
    // A lookup callback could do anything twice: the C++ alone (the callers pass none).
    if (lookup != NULL)
        RG_TRACE_ONLY(&M, PS_ParseIntList, TFC(this)->cpp_ParseIntList(list, max_count, lookup));
    CK_BEGIN(PS_ParseIntList, TFC(this)->cpp_ParseIntList(list, max_count, lookup));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    int nmax = max_count > 0 ? max_count : 0;
    int *rl = (int *)calloc((size_t)nmax + LIST_SPARE, sizeof(int));
    memcpy(rl, list, (size_t)nmax * sizeof(int));
    int r = rs_parse_strings_ParseIntList(rt, rl, max_count, lookup);
    CK_CPP(PS_ParseIntList);
    int k = TFC(this)->cpp_ParseIntList(list, max_count, lookup);
    tf_cmp(&c_, rt, this);
    CMP_I;
    for (int i = 0; i < r && i < k && i < nmax + LIST_SPARE; i++)
        if (rl[i] != list[i]) {
            rg_note(&c_, " list[%d] rs %d cpp %d;", i, rl[i], list[i]);
            break;
        }
    ::free(rl);
    CK_END();
    return k;
}
int TextFile::ParseFloatList(float *list, int max_count)
{
    CK_BEGIN(PS_ParseFloatList, TFC(this)->cpp_ParseFloatList(list, max_count));
    tf_copy tc_;
    TextFile *rt = tf_dup(&tc_, this);
    int nmax = max_count > 0 ? max_count : 0;
    float *rl = (float *)calloc((size_t)nmax + LIST_SPARE, sizeof(float));
    memcpy(rl, list, (size_t)nmax * sizeof(float));
    int r = rs_parse_strings_ParseFloatList(rt, rl, max_count);
    CK_CPP(PS_ParseFloatList);
    int k = TFC(this)->cpp_ParseFloatList(list, max_count);
    tf_cmp(&c_, rt, this);
    CMP_I;
    int n = r < k ? r : k;
    if (n > nmax + LIST_SPARE)
        n = nmax + LIST_SPARE;
    if (n > 0)
        rg_ck_floats(&c_, "list", rl, list, n);
    ::free(rl);
    CK_END();
    return k;
}
int TextFile::ParseFlags(const char **names, int n)
{
    TF_R(PS_ParseFlags, int, rs_parse_strings_ParseFlags(rt, names, n), TFC(this)->cpp_ParseFlags(names, n), CMP_I);
}
int TextFile::ParseTypeString(const char **types, int n)
{
    TF_R(PS_ParseTypeString, int, rs_parse_strings_ParseTypeString(rt, types, n), TFC(this)->cpp_ParseTypeString(types, n), CMP_I);
}
int TextFile::AtEnd() { TF_R(PS_AtEnd, int, rs_parse_strings_AtEnd(rt), TFC(this)->cpp_AtEnd(), CMP_I); }

// The cstr helpers write dest (void).
#define DEST_V(F, call_rs, call_cpp)                                                                                         \
    CK_BEGIN(F, call_cpp);                                                                                                   \
    char *rd = scr_dest(NULL, 0);                                                                                            \
    call_rs;                                                                                                                 \
    CK_CPP(F);                                                                                                               \
    call_cpp;                                                                                                                \
    cstr_cmp(&c_, "dest", rd, dest);                                                                                         \
    scr_done();                                                                                                              \
    CK_END()
void bool_to_cstr(char *dest, int size, bool b) { DEST_V(PS_bool_to_cstr, rs_parse_strings_bool_to_cstr(rd, size, b), cpp_bool_to_cstr(dest, size, b)); }
void vector3_to_cstr(char *dest, int size, const vector3 *v, int p)
{
    DEST_V(PS_vector3_to_cstr, rs_parse_strings_vector3_to_cstr(rd, size, v, p), cpp_vector3_to_cstr(dest, size, v, p));
}
void matrix3_to_cstr(char *dest, int size, const matrix *m, int p)
{
    DEST_V(PS_matrix3_to_cstr, rs_parse_strings_matrix3_to_cstr(rd, size, m, p), cpp_matrix3_to_cstr(dest, size, m, p));
}
void file_write_text_block(const char *t, File *f) { RG_TRACE_ONLY(&M, PS_file_write_text_block, cpp_file_write_text_block(t, f)); }
void file_blast_into_buffer(char *b, int size, const char *n)
{
    RG_TRACE_ONLY(&M, PS_file_blast_into_buffer, cpp_file_blast_into_buffer(b, size, n));
}

#endif // RUST_PARSE_STRINGS_CHECK

#endif // RUST_PARSE_STRINGS
