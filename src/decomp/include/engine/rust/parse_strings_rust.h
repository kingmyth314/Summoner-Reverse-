// engine/rust/parse_strings_rust.h - the Rust port's module parse_strings (round 5, 2026-12-15; src/rust/notes/parse_strings.md):
// vsdk/parse.cpp (the table parser), vsdk/unnamed_string_0x5566e0.cpp (String, TextBuffer) and vsdk/plainstring.cpp.
// Not original source. Only with RUST_PARSE_STRINGS (tools/link-build.mjs --rust / --rust-check).
//
// The C++ reference bodies (the window device, src/rust/notes/README.md "Shared helpers"):
// - members: the unit's definitions become members of TextFile_ps_cpp / String_ps_cpp / TextBuffer_ps_cpp (derived,
//   no data of their own), named cpp_<name>; String's operator= and operator[] keep their operator names in String_ps_cpp;
// - String's 18 comparison operators: the same definitions inside namespace ps_cpp (a macro cannot rename an operator,
//   and the address comment must stay right above the definition for the sweep);
// - free functions: cpp_<name>.
// The Rust exports are rs_parse_strings_<name> (src/rust/pathfinding/src/parse_strings.rs).
#ifndef ENGINE_RUST_PARSE_STRINGS_RUST_H
#define ENGINE_RUST_PARSE_STRINGS_RUST_H

#include "vsdk/vsdk.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/plainstring.h"

class vector3;
class matrix;
class File;

struct TextFile_ps_cpp : TextFile {
    void cpp_SkipBlockComment();
    void cpp_SkipSpaces();
    void cpp_SkipWhitespace();
    void cpp_SkipToNextLine();
    bool cpp_SkipToWrap(const char *str);
    bool cpp_SkipTo(const char *str, const char *stop);
    bool cpp_SkipPastWrap(const char *str);
    bool cpp_SkipPast(const char *str, const char *stop);
    int cpp_CopyUntil(char *dest, int size, const char *str, const char *stop);
    void cpp_GetPosition(TextFilePosition *pos);
    void cpp_SetPosition(TextFilePosition *pos);
    void cpp_Close();
    void cpp_Rewind();
    void cpp_Error(const char *expected);
    bool cpp_SkipLine(String *out);
    bool cpp_ReadLine(char *dest, int dest_size);
    bool cpp_SkipWhitespaceAndLine(String *out);
    bool cpp_ReadNextLine(char *dest, int dest_size);
    bool cpp_Peek(const char *str);
    bool cpp_Accept(const char *str);
    bool cpp_AcceptQuoted(const char *str);
    void cpp_Expect(const char *str);
    bool cpp_ParseBool();
    int cpp_ParseInt();
    unsigned int cpp_ParseUInt();
    float cpp_ParseFloat();
    void cpp_ParseVector(vector3 *v);
    void cpp_ParseMatrix(matrix *m);
    int cpp_ParseDelimitedString(String *out, char open_quote, char close_quote);
    int cpp_ParseString(char *dest, int size, char open_quote, char close_quote);
    void cpp_ParseMultiline(String *out, const char *terminator);
    void cpp_ParseMultilineJoined(String *out, const char *terminator);
    int cpp_ParseStringList(String *list, int max_count);
    int cpp_ParseIntList(int *list, int max_count, TextFileIntLookup lookup);
    int cpp_ParseFloatList(float *list, int max_count);
    int cpp_ParseFlags(const char **names, int count);
    int cpp_ParseTypeString(const char **types, int count);
    int cpp_AtEnd();
};

struct String_ps_cpp : String {
    void cpp_assign_n(const char *s, int n);
    void cpp_assign_char(char c);
    void cpp_alloc(int len);
    void cpp_free();
    const char *cpp_c_str() const;
    int cpp_size() const;
    bool cpp_empty() const;
    bool cpp_is_blank() const;
    void cpp_to_lower();
    void cpp_to_upper();
    int cpp_find_nocase(const char *s, bool from_end) const;
    void cpp_trim_left();
    void cpp_trim_right();
    float cpp_to_float() const;
    void cpp_trim();
    bool cpp_clear_thunk() const;
    String_ps_cpp &operator=(const String_ps_cpp &other);
    String_ps_cpp &operator=(const char *s);
    String_ps_cpp &operator=(char c);
    char &operator[](int n);
};

struct TextBuffer_ps_cpp : TextBuffer {
    void cpp_clear();
    char *cpp_get_text();
    int cpp_get_length();
    void cpp_append(const char *s);
};

namespace ps_cpp {
bool operator==(const String &a, const String &b);
bool operator==(const char *s, const String &b);
bool operator==(const String &a, const char *s);
bool operator!=(const String &a, const String &b);
bool operator!=(const char *s, const String &b);
bool operator!=(const String &a, const char *s);
bool operator<(const String &a, const String &b);
bool operator<(const char *s, const String &b);
bool operator<(const String &a, const char *s);
bool operator>(const String &a, const String &b);
bool operator>(const char *s, const String &b);
bool operator>(const String &a, const char *s);
bool operator<=(const String &a, const String &b);
bool operator<=(const char *s, const String &b);
bool operator<=(const String &a, const char *s);
bool operator>=(const String &a, const String &b);
bool operator>=(const char *s, const String &b);
bool operator>=(const String &a, const char *s);
}

// plainstring.cpp
bool cpp_is_blank(const char *s);
void cpp_trim_leading_whitespace(char *dest, const char *src);
void cpp_trim_trailing_whitespace(char *dest, const char *src);
void cpp_trim_whitespace(char *dest, const char *src, int max_length);
char *cpp_int_to_string_with_commas(char *dest, int size, int value);
char *cpp_gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font);
char *cpp_strcat_char(char *string, char c);
char *cpp_stristr(const char *str, const char *substr);
char *cpp_strlwr(char *s);
char *cpp_strupr(char *s);
char *cpp_int_to_string(char *dest, int size, int value);
char *cpp_int_to_hex_string(char *dest, int size, int value);
char *cpp_float_to_string(char *dest, int size, float value, int precision);
char *cpp_byte_count_to_string(char *dest, int size, int bytes);
char *cpp_vector3_to_string_buf(char *dest, int size, const vector3 *v, int precision);
char *cpp_ptr_to_hex_string(char *dest, int size, const void *value);
void cpp_string_to_wide_charmap(ushort *dest, const char *src);
void cpp_wide_charmap_to_string(char *dest, const ushort *src);
// parse.cpp
void cpp_bool_to_cstr(char *dest, int size, bool b);
void cpp_vector3_to_cstr(char *dest, int size, const vector3 *v, int precision);
void cpp_matrix3_to_cstr(char *dest, int size, const matrix *m, int precision);
void cpp_file_write_text_block(const char *text, File *f);
void cpp_file_blast_into_buffer(char *buf, int size, const char *name);

// The function table (modern/rust_parse_strings.cpp's names, the Rust's counter slots; the order of the units).
enum {
    PS_is_blank, PS_trim_leading_whitespace, PS_trim_trailing_whitespace, PS_trim_whitespace,
    PS_int_to_string_with_commas, PS_gr_string_truncate_ellipsis, PS_strcat_char, PS_stristr, PS_strlwr, PS_strupr,
    PS_int_to_string, PS_int_to_hex_string, PS_float_to_string, PS_byte_count_to_string, PS_vector3_to_string_buf,
    PS_ptr_to_hex_string, PS_string_to_wide_charmap, PS_wide_charmap_to_string,
    PS_String_assign_n, PS_String_assign_char, PS_String_alloc, PS_String_free, PS_String_c_str, PS_String_size,
    PS_String_empty, PS_String_is_blank, PS_String_to_lower, PS_String_to_upper, PS_String_find_nocase,
    PS_String_trim_left, PS_String_trim_right, PS_String_to_float, PS_String_trim, PS_String_clear_thunk,
    PS_String_assign_String, PS_String_assign_cstr, PS_String_assign_char_op, PS_String_index,
    PS_String_eq, PS_cstr_eq_String, PS_String_eq_cstr, PS_String_ne, PS_cstr_ne_String, PS_String_ne_cstr,
    PS_String_lt, PS_cstr_lt_String, PS_String_lt_cstr, PS_String_gt, PS_cstr_gt_String, PS_String_gt_cstr,
    PS_String_le, PS_cstr_le_String, PS_String_le_cstr, PS_String_ge, PS_cstr_ge_String, PS_String_ge_cstr,
    PS_TextBuffer_clear, PS_TextBuffer_get_text, PS_TextBuffer_get_length, PS_TextBuffer_append,
    PS_SkipBlockComment, PS_SkipSpaces, PS_SkipWhitespace, PS_SkipToNextLine, PS_SkipToWrap, PS_SkipTo,
    PS_SkipPastWrap, PS_SkipPast, PS_CopyUntil, PS_GetPosition, PS_SetPosition, PS_Close, PS_Rewind, PS_Error,
    PS_SkipLine, PS_ReadLine, PS_SkipWhitespaceAndLine, PS_ReadNextLine, PS_Peek, PS_Accept, PS_AcceptQuoted,
    PS_Expect, PS_ParseBool, PS_ParseInt, PS_ParseUInt, PS_ParseFloat, PS_ParseVector, PS_ParseMatrix,
    PS_ParseDelimitedString, PS_ParseString, PS_ParseMultiline, PS_ParseMultilineJoined, PS_ParseStringList,
    PS_ParseIntList, PS_ParseFloatList, PS_ParseFlags, PS_ParseTypeString, PS_bool_to_cstr, PS_vector3_to_cstr,
    PS_matrix3_to_cstr, PS_file_write_text_block, PS_AtEnd, PS_file_blast_into_buffer,
    PS_COUNT
};
// The Rust's event slots after the functions (counted by the Rust only): the original's out-of-range reads and
// unchecked counts, kept as the C++ does them (notes, "Undefined behaviour").
enum {
    PS_EV_ERROR_PAST_END = PS_COUNT,   // Error's "found" copy read past the text's terminator
    PS_EV_HEX_NUL,                     // ParseInt / ParseUInt took the terminator as a hex digit (strchr finds it)
    PS_EV_MULTILINE_BEFORE,            // ParseMultiline's trim walked to or before the start (length <= 0)
    PS_EV_LIST_OVER_MAX,               // a list parse read more elements than max_count
    PS_EV_STRISTR_LONG,                // stristr with a string of 512 chars or more (the copies overflow)
    PS_EV_WIDE_UNWRITTEN,              // wide_charmap_to_string left a byte of dest unwritten
    PS_EV_EMPTY_NULL,                  // String::empty read through a NULL buf (max_len > 0)
    PS_EV_TB_DROP_PAST,                // TextBuffer::append dropped lines from past the terminator (too few newlines)
    PS_SLOTS
};

extern "C" {
extern unsigned long long rs_parse_strings_counters[PS_SLOTS];

bool rs_parse_strings_is_blank(const char *s);
void rs_parse_strings_trim_leading_whitespace(char *dest, const char *src);
void rs_parse_strings_trim_trailing_whitespace(char *dest, const char *src);
void rs_parse_strings_trim_whitespace(char *dest, const char *src, int max_length);
char *rs_parse_strings_int_to_string_with_commas(char *dest, int size, int value);
char *rs_parse_strings_gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font);
char *rs_parse_strings_strcat_char(char *string, char c);
char *rs_parse_strings_stristr(const char *str, const char *substr);
char *rs_parse_strings_strlwr(char *s);
char *rs_parse_strings_strupr(char *s);
char *rs_parse_strings_int_to_string(char *dest, int size, int value);
char *rs_parse_strings_int_to_hex_string(char *dest, int size, int value);
char *rs_parse_strings_float_to_string(char *dest, int size, float value, int precision);
char *rs_parse_strings_byte_count_to_string(char *dest, int size, int bytes);
char *rs_parse_strings_vector3_to_string_buf(char *dest, int size, const vector3 *v, int precision);
char *rs_parse_strings_ptr_to_hex_string(char *dest, int size, const void *value);
void rs_parse_strings_string_to_wide_charmap(ushort *dest, const char *src);
void rs_parse_strings_wide_charmap_to_string(char *dest, const ushort *src);

void rs_parse_strings_String_assign_n(String *t, const char *s, int n);
void rs_parse_strings_String_assign_char(String *t, char c);
void rs_parse_strings_String_alloc(String *t, int len);
void rs_parse_strings_String_free(String *t);
const char *rs_parse_strings_String_c_str(const String *t);
int rs_parse_strings_String_size(const String *t);
bool rs_parse_strings_String_empty(const String *t);
bool rs_parse_strings_String_is_blank(const String *t);
void rs_parse_strings_String_to_lower(String *t);
void rs_parse_strings_String_to_upper(String *t);
int rs_parse_strings_String_find_nocase(const String *t, const char *s, bool from_end);
void rs_parse_strings_String_trim_left(String *t);
void rs_parse_strings_String_trim_right(String *t);
float rs_parse_strings_String_to_float(const String *t);
void rs_parse_strings_String_trim(String *t);
bool rs_parse_strings_String_clear_thunk(const String *t);
String *rs_parse_strings_String_assign_String(String *t, const String *other);
String *rs_parse_strings_String_assign_cstr(String *t, const char *s);
String *rs_parse_strings_String_assign_char_op(String *t, char c);
char *rs_parse_strings_String_index(String *t, int n);
// The comparisons: (a, b), cstr first or second as in the names.
bool rs_parse_strings_String_eq(const String *a, const String *b);
bool rs_parse_strings_cstr_eq_String(const char *s, const String *b);
bool rs_parse_strings_String_eq_cstr(const String *a, const char *s);
bool rs_parse_strings_String_ne(const String *a, const String *b);
bool rs_parse_strings_cstr_ne_String(const char *s, const String *b);
bool rs_parse_strings_String_ne_cstr(const String *a, const char *s);
bool rs_parse_strings_String_lt(const String *a, const String *b);
bool rs_parse_strings_cstr_lt_String(const char *s, const String *b);
bool rs_parse_strings_String_lt_cstr(const String *a, const char *s);
bool rs_parse_strings_String_gt(const String *a, const String *b);
bool rs_parse_strings_cstr_gt_String(const char *s, const String *b);
bool rs_parse_strings_String_gt_cstr(const String *a, const char *s);
bool rs_parse_strings_String_le(const String *a, const String *b);
bool rs_parse_strings_cstr_le_String(const char *s, const String *b);
bool rs_parse_strings_String_le_cstr(const String *a, const char *s);
bool rs_parse_strings_String_ge(const String *a, const String *b);
bool rs_parse_strings_cstr_ge_String(const char *s, const String *b);
bool rs_parse_strings_String_ge_cstr(const String *a, const char *s);

void rs_parse_strings_TextBuffer_clear(TextBuffer *t);
char *rs_parse_strings_TextBuffer_get_text(TextBuffer *t);
int rs_parse_strings_TextBuffer_get_length(TextBuffer *t);
void rs_parse_strings_TextBuffer_append(TextBuffer *t, const char *s);

void rs_parse_strings_SkipBlockComment(TextFile *t);
void rs_parse_strings_SkipSpaces(TextFile *t);
void rs_parse_strings_SkipWhitespace(TextFile *t);
void rs_parse_strings_SkipToNextLine(TextFile *t);
bool rs_parse_strings_SkipToWrap(TextFile *t, const char *str);
bool rs_parse_strings_SkipTo(TextFile *t, const char *str, const char *stop);
bool rs_parse_strings_SkipPastWrap(TextFile *t, const char *str);
bool rs_parse_strings_SkipPast(TextFile *t, const char *str, const char *stop);
int rs_parse_strings_CopyUntil(TextFile *t, char *dest, int size, const char *str, const char *stop);
void rs_parse_strings_GetPosition(TextFile *t, TextFilePosition *pos);
void rs_parse_strings_SetPosition(TextFile *t, TextFilePosition *pos);
void rs_parse_strings_Close(TextFile *t);
void rs_parse_strings_Rewind(TextFile *t);
void rs_parse_strings_Error(TextFile *t, const char *expected);
bool rs_parse_strings_SkipLine(TextFile *t, String *out);
bool rs_parse_strings_ReadLine(TextFile *t, char *dest, int dest_size);
bool rs_parse_strings_SkipWhitespaceAndLine(TextFile *t, String *out);
bool rs_parse_strings_ReadNextLine(TextFile *t, char *dest, int dest_size);
bool rs_parse_strings_Peek(TextFile *t, const char *str);
bool rs_parse_strings_Accept(TextFile *t, const char *str);
bool rs_parse_strings_AcceptQuoted(TextFile *t, const char *str);
void rs_parse_strings_Expect(TextFile *t, const char *str);
bool rs_parse_strings_ParseBool(TextFile *t);
int rs_parse_strings_ParseInt(TextFile *t);
unsigned int rs_parse_strings_ParseUInt(TextFile *t);
float rs_parse_strings_ParseFloat(TextFile *t);
void rs_parse_strings_ParseVector(TextFile *t, vector3 *v);
void rs_parse_strings_ParseMatrix(TextFile *t, matrix *m);
int rs_parse_strings_ParseDelimitedString(TextFile *t, String *out, char open_quote, char close_quote);
int rs_parse_strings_ParseString(TextFile *t, char *dest, int size, char open_quote, char close_quote);
void rs_parse_strings_ParseMultiline(TextFile *t, String *out, const char *terminator);
void rs_parse_strings_ParseMultilineJoined(TextFile *t, String *out, const char *terminator);
int rs_parse_strings_ParseStringList(TextFile *t, String *list, int max_count);
int rs_parse_strings_ParseIntList(TextFile *t, int *list, int max_count, TextFileIntLookup lookup);
int rs_parse_strings_ParseFloatList(TextFile *t, float *list, int max_count);
int rs_parse_strings_ParseFlags(TextFile *t, const char **names, int count);
int rs_parse_strings_ParseTypeString(TextFile *t, const char **types, int count);
void rs_parse_strings_bool_to_cstr(char *dest, int size, bool b);
void rs_parse_strings_vector3_to_cstr(char *dest, int size, const vector3 *v, int precision);
void rs_parse_strings_matrix3_to_cstr(char *dest, int size, const matrix *m, int precision);
void rs_parse_strings_file_write_text_block(const char *text, File *f);
int rs_parse_strings_AtEnd(TextFile *t);
void rs_parse_strings_file_blast_into_buffer(char *buf, int size, const char *name);

// The C++ the Rust calls (modern/rust_parse_strings.cpp; the difftest has its own copies of these).
void *parse_strings_new_chars(int n);                  // new char[n]
void parse_strings_delete(void *p);                    // delete (char *)p
void parse_strings_debug_error(const char *file, int line, const char *msg);   // DebugError
void parse_strings_gr_get_string_size(int *w, int *h, const char *s, int len, int font);
void parse_strings_file_write_line(File *f, const char *text, int len);
int parse_strings_packfile_read_whole_file(char *buf, int size, const char *name);
void parse_strings_deallocate_from_commonblock(void *p);
}

#endif
