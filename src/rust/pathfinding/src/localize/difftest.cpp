// The differential test of the Rust port's localize module (2026-12-13, round 2; src/rust/notes/localize.md), built
// and run by tools/rust-localize-difftest.mjs. Not original code. No game files.
//
// Two live instances, as in the check build: the C++ unit compiled with RUST_LOCALIZE_CHECK (its functions and
// statics cpp_*, writing the public localize_strings / localize_french_punct, whose storage is the Rust's), and the
// Rust module in shadow mode. Each case writes synthetic tables (strings.tbl, item_names.tbl, quest_names.tbl,
// topic_names.tbl, script_names.tbl) with random text: escapes (\n \r \" \xHH, other escaped characters, malformed
// \x digits, a trailing backslash), the bytes of the German and French remaps, '#' in topics, ids with and without
// gaps, the font-remap exceptions 935 / 936 / 942 / 944, and sometimes tables large enough to fill the text buffer
// and the non-level node pool. Then both instances run the same calls (init, the language, the non-level load, two
// level changes, the lookups, the pure functions) and every result is compared by content, the whole state after each
// load (the glue's rust_localize_check_state: flags, pool use, the 1000 slots with their text-buffer offsets, the four
// tables bucket by bucket).
//
// The file layer is a stand-in TextFile over the synthetic text (below): both instances read through it (the C++
// directly, the Rust through the glue's shims), so it only has to be deterministic, not the game's parser.
//
// Output (stderr; stdout gets the C++ instance's printf lines and is discarded): one row per tested function,
// "  <name>  <N> calls  <D> differences", then the total line. Exit code 0 only if there was no difference.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/localize/localize.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/stringpool.h"
#include "engine/rust/localize_rust.h"

extern "C" int rust_localize_check_state(char *why, int cap);
extern "C" char *rust_localize_cpp_text_base();

// ---- Stand-ins -----------------------------------------------------------------------------------------------------

// Mempool's two members the unit calls (copies of vsdk/memory.cpp's bodies, 0x512770 and 0x5127c0).
void Mempool::Copy(char *dest, int size, const char *name)
{
    strcpy(this->name, name);
    destination = dest;
    this->size = size;
    offset = 0;
}
void *Mempool::allocate_in_mempool(unsigned int size)
{
    size = (size + 15) & ~15;
    if (offset + size > this->size)
        return NULL;
    unsigned int new_offset = offset + size;
    char *p = destination + offset;
    offset = new_offset;
    return p;
}

// The synthetic files.
#define MAX_FILES 5
static const char *const file_names[MAX_FILES] = { "strings.tbl", "item_names.tbl", "quest_names.tbl", "topic_names.tbl",
                                                   "script_names.tbl" };
static char *file_text[MAX_FILES];
static size_t file_len[MAX_FILES], file_cap[MAX_FILES];
static int expect_errors;

static void f_clear()
{
    for (int i = 0; i < MAX_FILES; i++) {
        if (!file_text[i]) {
            file_cap[i] = 1 << 20;
            file_text[i] = (char *)malloc(file_cap[i]);
        }
        file_len[i] = 0;
        file_text[i][0] = 0;
    }
}
static void f_puts(int f, const char *s)
{
    size_t n = strlen(s);
    if (file_len[f] + n + 1 >= file_cap[f])
        return;
    memcpy(file_text[f] + file_len[f], s, n + 1);
    file_len[f] += n;
}

TextFile::TextFile() { buffer = NULL; cursor = NULL; filename[0] = 0; line = 0; size = 0; }
TextFile::~TextFile() { Close(); }
int TextFile::Open(const char *name, int path_id)
{
    strncpy(filename, name, sizeof filename - 1);
    filename[sizeof filename - 1] = 0;
    buffer = (char *)"";
    for (int i = 0; i < MAX_FILES; i++)
        if (_stricmp(name, file_names[i]) == 0)
            buffer = file_text[i];
    cursor = buffer;
    size = (int)strlen(buffer);
    line = 1;
    return 0;
}
void TextFile::Close() { buffer = NULL; cursor = NULL; }
void TextFile::Rewind() { cursor = buffer; line = 1; }
static void tf_ws(char *&c)
{
    while (*c == ' ' || *c == '\t' || *c == '\r' || *c == '\n')
        c++;
}
bool TextFile::SkipTo(const char *str, const char *stop)
{
    if (!cursor)
        return false;
    char *p = strstr(cursor, str);
    if (!p)
        return false;
    cursor = p;
    return true;
}
void TextFile::SkipToNextLine()
{
    if (!cursor)
        return;
    while (*cursor && *cursor != '\n')
        cursor++;
    if (*cursor)
        cursor++;
}
// At the end of the text every Accept succeeds, so every load loop ends.
bool TextFile::Accept(const char *str)
{
    if (!cursor)
        return true;
    tf_ws(cursor);
    if (!*cursor)
        return true;
    size_t n = strlen(str);
    if (_strnicmp(cursor, str, n) == 0) {   // case-insensitive, as vsdk/parse.cpp
        cursor += n;
        return true;
    }
    return false;
}
void TextFile::Expect(const char *str)
{
    if (!Accept(str))
        expect_errors++;
}
int TextFile::ParseInt()
{
    if (!cursor)
        return 0;
    tf_ws(cursor);
    char *e;
    long v = strtol(cursor, &e, 10);
    if (e == cursor) {
        if (*cursor)
            cursor++;
    } else
        cursor = e;
    return (int)v;
}
int TextFile::ParseString(char *dest, int size, char open_quote, char close_quote)
{
    int n = 0;
    if (cursor) {
        tf_ws(cursor);
        if (*cursor == open_quote)
            cursor++;
        while (*cursor && *cursor != close_quote) {
            if (n < size - 1)
                dest[n++] = *cursor;
            cursor++;
        }
        if (*cursor == close_quote)
            cursor++;
    }
    dest[n] = 0;
    return n;
}

// ---- The random input --------------------------------------------------------------------------------------------

static unsigned long long rng_state;
static unsigned rnd()
{
    rng_state ^= rng_state >> 12;
    rng_state ^= rng_state << 25;
    rng_state ^= rng_state >> 27;
    return (unsigned)((rng_state * 2685821657736338717ull) >> 32);
}
static int rn(int n) { return n > 0 ? (int)(rnd() % (unsigned)n) : 0; }

// The bytes the German and French remaps touch (both directions), and a few neighbours.
static const unsigned char remap_bytes[] = {
    0xe1, 0xe0, 0xe2, 0xe5, 0xc5, 0xeb, 0xea, 0xc9, 0xe9, 0xc8, 0xe8, 0xc4, 0xef, 0xee, 0xf2, 0xf3, 0xf4, 0xfa, 0xf9,
    0xfb, 0xc0, 0xc1, 0xc2, 0xca, 0xce, 0xcf, 0xd9, 0xda, 0xdb, 0xe7, 0xc7, 0xe6, 0xc6, 0x9c, 0x8c, 0x81, 0x84, 0x94,
    0x9a, 0x8e, 0x99, 0xfc, 0xe4, 0xf6, 0xdc, 0xd6, 0xdf, 0xbc, 0x9b, 0x90, 0xff, 0x82, 0x8a,
};
static const char *const escapes[] = { "\\n", "\\r", "\\x41", "\\xe9", "\\x0a", "\\xZZ", "\\x4g", "\\q", "\\\\", "\\x7e", "\\xfC" };

// mode 0: {braces} (no { }), 1: "quotes" (no "), 2: free text for the direct calls. Never a raw CR / LF / NUL; '#'
// only before a space or a digit (so it never looks like a section name), '_' never (so no text contains a section).
static void gen_text(char *out, int max_len, int mode, bool hashes_ok)
{
    int len = rn(max_len + 1), n = 0;
    while (n < len && n < 900) {
        int r = rn(100);
        if (r < 50)
            out[n++] = (char)(rn(2) ? 'a' + rn(26) : 'A' + rn(26));
        else if (r < 60)
            out[n++] = rn(2) ? ' ' : (char)('0' + rn(10));
        else if (r < 68)
            out[n++] = " .,!?:;'-()"[rn(11)];
        else if (r < 82)
            out[n++] = (char)remap_bytes[rn(sizeof remap_bytes)];
        else if (r < 86)
            out[n++] = (char)(0x80 + rn(128));
        else if (r < 93) {
            const char *e = escapes[rn(sizeof escapes / sizeof escapes[0])];
            strcpy(out + n, e);
            n += (int)strlen(e);
        } else if (r < 95 && mode != 1) {
            strcpy(out + n, "\\\"");
            n += 2;
        } else if (r < 97 && hashes_ok) {
            out[n++] = '#';
            out[n++] = rn(2) ? ' ' : (char)('0' + rn(10));
        } else {
            char c = (char)(0x21 + rn(0x5e));
            if (c == '{' || c == '}' || c == '"' || c == '\\' || c == '#' || c == '_')
                c = 'x';
            out[n++] = c;
        }
    }
    if (mode == 2 && rn(20) == 0)
        out[n++] = '\\';       // a trailing backslash: the C++ reads on past the terminator, the visible text agrees
    out[n] = 0;
}

static const char *const lang_sections[3] = { "#english", "#german", "#french" };

#define MAX_NAMES 800
static char names_en[2][MAX_NAMES][128];   // the English item / quest names (lookup keys)
static int names_count[2];
#define LEVELS 3
static char level_names[LEVELS][32];
static char topics_en[LEVELS][64][128], scripts_en[LEVELS][64][128];
static int topics_count[LEVELS], scripts_count[LEVELS];

// The text buffer's use, simulated over the sections in load order (English at init, then the case's language), so
// that no case fills it to its last byte (the original's overflow, which the C++ instance would then act out: see
// cpp_full below). The room test is the unit's: a string of raw length len is taken when len < 0xa001 - used.
static long sim_used;
static void sim_line(int id, const char *raw, bool simulate)
{
    char line[1200];
    long len = (long)strlen(raw);
    if (len > 0x3ff)
        len = 0x3ff;   // the stand-in ParseString keeps 0x3ff characters
    if (simulate && len < 0xa001 - sim_used && sim_used + len + 1 >= 0xa000) {
        // It would fill the buffer: make it a string the room test refuses.
        static char pad[1024];
        memset(pad, 'a', 1023);
        pad[1023] = 0;
        raw = pad;
        len = 1023;
    }
    if (simulate && len < 0xa001 - sim_used)
        sim_used += len + 1;
    snprintf(line, sizeof line, "%d, {%s}\r\n", id, raw);
    f_puts(0, line);
}
static void gen_strings_tbl(bool big, int lang)
{
    char text[1000];
    sim_used = 0;
    // Simulated in load order: English (init), then the case's language (load_non_level), when it is not English.
    static const int order[3][3] = { { 0, 1, 2 }, { 0, 1, 2 }, { 0, 2, 1 } };
    for (int s = 0; s < 3; s++) {
        int l = order[lang][s];
        bool simulate = l == 0 || l == lang;
        f_puts(0, lang_sections[l]);
        f_puts(0, "\r\n");
        int n = big ? 700 + rn(250) : 140 + rn(120);
        for (int id = 0; id < n; id++) {
            bool needed = id >= 114 && id <= 136;   // XSTR ids load_level_table reads: never missing
            if (!needed && rn(12) == 0)
                continue;
            gen_text(text, big ? 120 : 40, 0, true);
            sim_line(id, text, simulate);
        }
        static const int extra[] = { 935, 936, 942, 944, 950 };
        for (int k = 0; k < 5; k++)
            if (rn(2)) {
                gen_text(text, 40, 0, true);
                sim_line(extra[k], text, simulate);
            }
        // "NULL Format String" (18 characters) follows the last id: it must not fill the buffer either; empty lines
        // move the use past the two values where it would.
        for (int e = 0; simulate && (sim_used == 0xa000 - 19 || sim_used == 0xa000 - 18); e++)
            sim_line(960 + e, "", true);
        if (simulate && 18 < 0xa001 - sim_used)
            sim_used += 19;
        f_puts(0, "#end\r\n");
    }
}

static void gen_names(int which, bool big)
{
    char line[400], text[300];
    int f = which == 0 ? 1 : 2;
    int n = big ? 300 + rn(400) : rn(150);
    static int ids[MAX_NAMES];
    names_count[which] = n;
    f_puts(f, "#english\r\n");
    for (int i = 0; i < n; i++) {
        ids[i] = rn(1000);
        gen_text(names_en[which][i], 24, 1, false);
        snprintf(line, sizeof line, "%d, \"%s\"\r\n", ids[i], names_en[which][i]);
        f_puts(f, line);
    }
    f_puts(f, "#End\r\n");
    for (int l = 1; l < 3; l++) {
        f_puts(f, lang_sections[l]);
        f_puts(f, "\r\n");
        int m = n ? rn(n + 5) : 0;
        for (int i = 0; i < m; i++) {
            int id = n && rn(10) ? ids[rn(n)] : rn(1000);
            gen_text(text, 24, 1, false);
            snprintf(line, sizeof line, "%d, \"%s\"\r\n", id, text);
            f_puts(f, line);
        }
        f_puts(f, "#end\r\n");
    }
}

static void gen_level_tables()
{
    char line[400], text[300];
    for (int lv = 0; lv < LEVELS; lv++) {
        int len = 3 + rn(10);
        for (int k = 0; k < len; k++)
            level_names[lv][k] = (char)('a' + rn(26));
        level_names[lv][len] = 0;
        topics_count[lv] = rn(60);
        scripts_count[lv] = rn(60);
    }
    for (int l = 0; l < 3; l++) {
        for (int t = 0; t < 2; t++) {
            int f = t == 0 ? 3 : 4;
            if (l == 0)
                f_puts(f, "#english\r\n");
            else {
                f_puts(f, lang_sections[l]);
                f_puts(f, "\r\n");
            }
            for (int lv = 0; lv < LEVELS; lv++) {
                if (l > 0 && rn(8) == 0)
                    continue;   // a level missing from a translation
                snprintf(line, sizeof line, "%s%s\r\n", level_names[lv], t == 0 ? "_dlg.tbl" : "_script.tbl");
                f_puts(f, line);
                int n = t == 0 ? topics_count[lv] : scripts_count[lv];
                if (l > 0)
                    n = n + rn(7) - 3 > 0 ? n + rn(7) - 3 : 0;   // a translation with fewer or more lines
                for (int i = 0; i < n; i++) {
                    char *en = t == 0 ? topics_en[lv][i % 64] : scripts_en[lv][i % 64];
                    if (l == 0) {
                        // Sometimes one of the keys load_level_table adds when missing (so its found path runs).
                        static const char *const fixed_keys[] = { "Joseph", "Jekhar", "Flece", "Rosalind", "Golem",
                            "Red Minotaur", "Blade of Urath", "Wraith", "Spirit Of Laharah", "Celestial Samurai" };
                        if (rn(6) == 0)
                            strcpy(en, t == 0 ? "\"Farewell.\"" : fixed_keys[rn(10)]);
                        else
                            gen_text(en, 30, t == 0 ? 0 : 1, t == 0);
                        strcpy(text, en);
                    } else
                        gen_text(text, 30, t == 0 ? 0 : 1, t == 0);
                    if (t == 0)
                        snprintf(line, sizeof line, "%d, {%s}\r\n", i, text);
                    else
                        snprintf(line, sizeof line, "%d, \"%s\"\r\n", i, text);
                    f_puts(f, line);
                }
                f_puts(f, "#Stop File\r\n");
            }
        }
    }
}

// ---- The comparisons -----------------------------------------------------------------------------------------------

struct row {
    const char *name;
    unsigned long long calls, diffs;
};
static row rows[] = {
    { "init" }, { "set_language" }, { "load_non_level" }, { "level_init" }, { "topic_name" }, { "item_name" },
    { "quest_name" }, { "script_name" }, { "table_lookup" }, { "hash" }, { "unescape" }, { "remap_charset" },
    { "string_or_invalid" }, { "get_string_ptr" }, { "get_language_name" }, { "get_language_name_buf" },
    { "get_language_code_buf" }, { "stub_ret0" }, { "set_string_raw" }, { "set_string" }, { "clear_level" },
};
enum { R_INIT, R_SET_LANGUAGE, R_LOAD_NON_LEVEL, R_LEVEL_INIT, R_TOPIC, R_ITEM, R_QUEST, R_SCRIPT, R_TABLE_LOOKUP,
       R_HASH, R_UNESCAPE, R_REMAP, R_STRING_OR_INVALID, R_GET_STRING_PTR, R_LANG_NAME, R_LANG_NAME_BUF,
       R_LANG_CODE_BUF, R_STUB, R_SET_STRING_RAW, R_SET_STRING, R_CLEAR_LEVEL, R_COUNT };
static int shown;
static unsigned long long case_no;

static void result(int r, bool differs, const char *fmt = NULL, const char *a = NULL)
{
    rows[r].calls++;
    if (!differs)
        return;
    rows[r].diffs++;
    if (shown++ < 12)
        fprintf(stderr, "differs: %s (case %llu)%s%s%s\n", rows[r].name, case_no, fmt ? ": " : "", fmt ? fmt : "", a ? a : "");
}
static void state(int r)
{
    static char why[600];
    int d = rust_localize_check_state(why, sizeof why);
    result(r, d != 0, why);
}
static bool str_differs(const char *a, const char *b) { return !a != !b || (a && strcmp(a, b) != 0); }
// A slot's text; slots at or past the end of a full text buffer by offset only (the C++ reads the variable after its
// buffer there; see localize.rs, TEXT).
static bool slot_differs(const char *r, const char *k)
{
    const char *rb = rs_localize_text_base(), *kb = rust_localize_cpp_text_base();
    bool rp = r && r >= rb + 0xa000 && r <= rb + 0xa001, kp = k && k >= kb + 0xa000 && k <= kb + 0xa001;
    if (rp || kp)
        return !rp || !kp || r - rb != k - kb;
    return str_differs(r, k);
}
static int cls(const char *res, const char *arg) { return !arg ? 2 : res == arg ? 0 : 1; }

static void lookup(int r, const char *key)
{
    char *a, *b;
    switch (r) {
    case R_TOPIC: a = rs_localize_topic_name(key); b = cpp_localize_topic_name(key); break;
    case R_ITEM: a = rs_localize_item_name(key); b = cpp_localize_item_name(key); break;
    case R_QUEST: a = rs_localize_quest_name(key); b = cpp_localize_quest_name(key); break;
    default: a = rs_localize_script_name(key); b = cpp_localize_script_name(key); break;
    }
    result(r, cls(a, key) != cls(b, key) || str_differs(a, b), "key ", key ? key : "(null)");
}

// The original's overflow (the notes, step 3): once the text buffer is full to its last byte, the C++ writes an
// empty string's terminator into the variable after the buffer (here the non-level pool's destination pointer; in
// Sum.exe localize_item_table[0]) and points later slots past the buffer, where it reads that variable. The Rust stays
// in its own spare bytes. A case is compared up to that point only (counted as "full-buffer cases cut").
static bool cpp_full() { return cpp_localize_pool_used - rust_localize_cpp_text_base() >= 0xa000; }
static unsigned long long big_cases, full_cut;
static char *cpp_nl_dest;   // the C++ non-level pool's buffer, put back after a case that overwrote its low byte

static void reset_both()
{
    if (cpp_nl_dest)
        cpp_localize_pool_non_level.destination = cpp_nl_dest;
    rs_localize_reset_for_test();
    cpp_localize_pool_used = rust_localize_cpp_text_base();
    cpp_localize_pool_non_level.offset = 0;
    cpp_localize_pool_level.offset = 0;
    cpp_localize_string_pool.length = 0;
    cpp_localize_string_pool.count = 0;
    cpp_localize_current_pool = NULL;
    cpp_localize_max_string_id = 0;
    memset(localize_strings, 0, sizeof localize_strings);
}

static void one_case()
{
    bool big = rn(20) == 0;
    big_cases += big;
    f_clear();
    int lang = rn(3);
    reset_both();
    gen_strings_tbl(big, lang);
    gen_names(0, big);
    gen_names(1, big);
    gen_level_tables();

    rs_localize_init();
    cpp_localize_init();
    if (!cpp_nl_dest)
        cpp_nl_dest = cpp_localize_pool_non_level.destination;
#define FULL_CUT do { if (cpp_full()) { full_cut++; return; } } while (0)
    FULL_CUT;
    state(R_INIT);

    rs_localize_set_language(lang);
    cpp_localize_set_language(lang);
    state(R_SET_LANGUAGE);
    if (lang != LANGUAGE_ENGLISH) {   // (English again would load the same section twice: the simulation covers it once)
        rs_localize_load_non_level();
        cpp_localize_load_non_level();
        FULL_CUT;
        state(R_LOAD_NON_LEVEL);
    }

    char text[1200], a[1200], b[1200];
    // set_string_raw with the non-level pool current (the string pool) and, after the level change, with none.
    {
        gen_text(text, 30, 2, true);
        int id = rn(1000);
        rs_localize_set_string_raw(text, id);
        cpp_localize_set_string_raw(text, id);
        result(R_SET_STRING_RAW, slot_differs(rs_localize_strings_table()[id], localize_strings[id]));
        state(R_SET_STRING_RAW);
    }

    for (int k = 0; k < 2; k++) {
        char name[64];
        int lv = rn(LEVELS);
        strcpy(name, level_names[lv]);
        for (char *p = name; *p; p++)
            if (rn(3) == 0)
                *p = (char)(*p - 'a' + 'A');
        if (rn(10) == 0)
            strcpy(name, "nolevel");
        if (rn(20) == 0)
            name[rn((int)strlen(name))] = (char)(0x80 + rn(128));   // the lowering loop's defect
        rs_localize_level_init(name);
        cpp_localize_level_init(name);
        state(R_LEVEL_INIT);
    }
    {
        gen_text(text, 30, 2, true);
        int id = rn(1000);
        rs_localize_set_string_raw(text, id);
        cpp_localize_set_string_raw(text, id);
        result(R_SET_STRING_RAW, slot_differs(rs_localize_strings_table()[id], localize_strings[id]));
    }

    // The lookups: the English keys (raw, as the data has them), other text and NULL.
    for (int i = 0; i < 20; i++) {
        int lv = rn(LEVELS);
        lookup(R_TOPIC, topics_count[lv] && rn(4) ? topics_en[lv][rn(topics_count[lv]) % 64] : rn(10) ? "\"Farewell.\"" : NULL);
        lookup(R_SCRIPT, scripts_count[lv] && rn(4) ? scripts_en[lv][rn(scripts_count[lv]) % 64]
                         : rn(3) ? (rn(2) ? "Joseph" : "Spirit Of Laharah") : NULL);
        lookup(R_ITEM, names_count[0] && rn(4) ? names_en[0][rn(names_count[0])] : rn(10) ? "Golem" : NULL);
        lookup(R_QUEST, names_count[1] && rn(4) ? names_en[1][rn(names_count[1])] : rn(10) ? "quest" : NULL);
        // localize_table_lookup with each table directly.
        int t = rn(4);
        const char *key = t == 2 && names_count[1] ? names_en[1][rn(names_count[1])]
                          : t == 3 && names_count[0] ? names_en[0][rn(names_count[0])] : "Rosalind";
        localize_node **ct[4] = { cpp_localize_topic_table, cpp_localize_script_table, cpp_localize_quest_table,
                                  cpp_localize_item_table };
        char *ra = rs_localize_table_lookup(key, rs_localize_table(t)), *rb = cpp_localize_table_lookup(key, ct[t]);
        result(R_TABLE_LOOKUP, cls(ra, key) != cls(rb, key) || str_differs(ra, rb), "key ", key);
    }

    // The pure functions.
    for (int i = 0; i < 20; i++) {
        gen_text(text, 60, 2, true);
        result(R_HASH, rs_localize_hash(text) != cpp_localize_hash(text), "text ", text);
        strcpy(a, text);
        strcpy(b, text);
        rs_localize_unescape(a);
        cpp_localize_unescape(b);
        result(R_UNESCAPE, strcmp(a, b) != 0, "text ", text);
    }
    result(R_HASH, rs_localize_hash(NULL) != cpp_localize_hash(NULL));

    // set_string directly (copies: it unescapes and remaps in place).
    for (int i = 0; i < 3; i++) {
        static const int ids[] = { 935, 936, 942, 944, 100, 999, -1, 5 };
        int id = ids[rn(8)];
        gen_text(text, 60, 2, true);
        long used = (long)(cpp_localize_pool_used - rust_localize_cpp_text_base()), len = (long)strlen(text);
        if (len < 0xa001 - used && used + len + 1 >= 0xa000) {   // it would fill the buffer: refused instead
            memset(text, 'a', 1100);
            text[1100] = 0;
        }
        strcpy(a, text);
        strcpy(b, text);
        char *ra = rs_localize_set_string(a, id), *rb = cpp_localize_set_string(b, id);
        FULL_CUT;
        result(R_SET_STRING, str_differs(ra, rb) || strcmp(a, b) != 0, "text ", text);
        state(R_SET_STRING);
    }

    // The slots.
    for (int i = 0; i < 10; i++) {
        int id = rn(1000);
        char **ps = rs_localize_get_string_ptr(id), **pc = cpp_localize_get_string_ptr(id);
        result(R_GET_STRING_PTR, ps - rs_localize_strings_table() != pc - localize_strings || slot_differs(*ps, *pc));
        char *ra = rs_localize_string_or_invalid(rs_localize_strings_table() + id);
        char *rb = cpp_localize_string_or_invalid(localize_strings + id);
        result(R_STRING_OR_INVALID, (ra == rs_localize_strings_table()[id]) != (rb == localize_strings[id]) || slot_differs(ra, rb));
    }
    {
        int id = rn(1000);
        char *sa = rs_localize_strings_table()[id], *sb = localize_strings[id];
        rs_localize_strings_table()[id] = NULL;
        localize_strings[id] = NULL;
        result(R_STRING_OR_INVALID, str_differs(rs_localize_string_or_invalid(rs_localize_strings_table() + id),
                                                cpp_localize_string_or_invalid(localize_strings + id)));
        rs_localize_strings_table()[id] = sa;
        localize_strings[id] = sb;
        result(R_STRING_OR_INVALID, str_differs(rs_localize_string_or_invalid(NULL), cpp_localize_string_or_invalid(NULL)));
    }
    result(R_STUB, rs_localize_stub_ret0() != cpp_localize_stub_ret0());
    // clear_level directly (level_init overwrites what it sets), once in a few cases (it empties the level tables).
    if (rn(4) == 0) {
        rs_localize_clear_level();
        cpp_localize_clear_level();
        state(R_CLEAR_LEVEL);
    }

    // The language: every language, its names, and the remap both ways.
    for (int l = 0; l < 3; l++) {
        rs_localize_set_language(l);
        cpp_localize_set_language(l);
        state(R_SET_LANGUAGE);
        result(R_LANG_NAME, str_differs(rs_localize_get_language_name(), cpp_localize_get_language_name()));
        rs_localize_get_language_name_buf(a);
        cpp_localize_get_language_name_buf(b);
        result(R_LANG_NAME_BUF, strcmp(a, b) != 0);
        rs_localize_get_language_code_buf(a);
        cpp_localize_get_language_code_buf(b);
        result(R_LANG_CODE_BUF, strcmp(a, b) != 0);
        for (int i = 0; i < 10; i++) {
            int n = 1 + rn(40);
            for (int k = 0; k < n; k++)
                text[k] = rn(3) ? (char)remap_bytes[rn(sizeof remap_bytes)] : (char)(1 + rn(255));
            text[n] = 0;
            int to_font = rn(2);
            strcpy(a, text);
            strcpy(b, text);
            char *ra = rs_localize_remap_charset(a, to_font), *rb = cpp_localize_remap_charset(b, to_font);
            result(R_REMAP, (ra == a) != (rb == b) || memcmp(a, b, n + 1) != 0);
        }
    }
}

int main(int argc, char **argv)
{
    unsigned long long cases = argc > 1 ? strtoull(argv[1], NULL, 10) : 2000;
    rng_state = (argc > 2 ? strtoull(argv[2], NULL, 10) : 1) * 0x9E3779B97F4A7C15ull + 1;
    freopen("NUL", "w", stdout);   // the C++ instance's "Setting language to ..." lines
    rust_localize_cpp_text_base(); // shadow mode on, the C++ text buffer noted
    for (case_no = 0; case_no < cases; case_no++)
        one_case();
    unsigned long long total = 0, calls = 0;
    for (int r = 0; r < R_COUNT; r++) {
        fprintf(stderr, "  %-22s %llu calls  %llu differences\n", rows[r].name, rows[r].calls, rows[r].diffs);
        total += rows[r].diffs;
        calls += rows[r].calls;
    }
    fprintf(stderr, "localize difftest: %llu cases (%llu with large tables, %llu cut at a full text buffer), %llu compared calls, "
            "%d stand-in Expect misses, %llu differences\n", cases, big_cases, full_cut, calls, expect_errors, total);
    return total ? 1 : 0;
}
