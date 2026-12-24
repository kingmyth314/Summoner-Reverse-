// The Rust port, round 2 (docs/future/rust-port.md, 2026-12-13): the glue of the module localize
// (vsdk/unnamed_localize_0x503f60.cpp: strings.tbl, the name tables, the language and the charset remap) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LOCALIZE. Not original code.
// Notes: src/rust/notes/localize.md. The Rust: src/rust/pathfinding/src/localize.rs.
//
// Rust owns this module's data (the round's test of data ownership):
// - --rust: the unit compiles to nothing. The public functions below forward to the Rust; the data (text buffer,
//   string pool, node pools, tables, flags) are Rust statics, and localize_strings / localize_french_punct, which
//   other units read directly, are exported by the Rust under those names. Nothing here defines data of the unit.
// - --rust-check: two live instances. The unit is the C++ instance (cpp_*, its own statics), writing the public
//   localize_strings / localize_french_punct (the Rust's storage), so every caller, XSTR included, reads the C++
//   instance's text. The Rust instance runs on a private shadow table (rs_localize_set_shadow). Every public call
//   runs the Rust instance, then the C++ one, compares the results by content (string bytes; a lookup's result class:
//   the argument itself, a table entry or "INVALID") and returns the C++ result. Loads, the language and the level
//   change also compare the whole state: the flags, the pools' use, all 1000 slots (text and offset in the text
//   buffer) and the four tables (bucket by bucket, chain order, hash and text). In-place arguments (unescape,
//   remap_charset, set_string) are copied for the Rust instance. The pointers handed out stay valid: each instance's
//   live in its own statics (the C++'s also in its string pool's heap block), which never move, and each instance
//   resets its level pool only at a level change, as the original.
//   parse_string_line (a TextFile both instances would read) is trace-only; the Rust instance's own copy runs inside
//   its loads, compared through their state.
// - The dump (both builds): with the environment variable SUMMONER_LOCALIZE_DUMP=<file>, every localize_init and
//   localize_level_init appends the public instance's slots and tables to <file> (the check build also the Rust
//   instance's to <file>.rust), so the lead can compare the builds and the instances byte for byte over the levels.
// Differences go to experimental.log ("rust localize: <name> differs ..."; the first 10 per function, then every
// 1000th), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#if defined(RUST_LOCALIZE) && !defined(RUST_LOCALIZE_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/localize.rs has the callbacks

#include <new>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "vsdk/localize/localize.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/stringpool.h"
#include "engine/rust/localize_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The Rust counters' order (localize.rs C_*, the unit's address order).
static const char *const fn_names[RS_LOCALIZE_COUNT] = {
    "unescape", "strdup", "table_add", "set_string_raw", "table_lookup", "hash", "load_strings", "set_string",
    "parse_string_line", "load_names", "load_non_level", "add_if_missing", "load_level_table", "clear_level",
    "level_init", "init", "topic_name", "item_name", "stub_ret0", "quest_name", "script_name", "set_language",
    "get_language_name_buf", "get_language_code_buf", "remap_charset", "get_string_ptr", "string_or_invalid",
    "get_language_name",
};
enum {
    F_UNESCAPE, F_STRDUP, F_TABLE_ADD, F_SET_STRING_RAW, F_TABLE_LOOKUP, F_HASH, F_LOAD_STRINGS, F_SET_STRING,
    F_PARSE_STRING_LINE, F_LOAD_NAMES, F_LOAD_NON_LEVEL, F_ADD_IF_MISSING, F_LOAD_LEVEL_TABLE, F_CLEAR_LEVEL,
    F_LEVEL_INIT, F_INIT, F_TOPIC_NAME, F_ITEM_NAME, F_STUB_RET0, F_QUEST_NAME, F_SCRIPT_NAME, F_SET_LANGUAGE,
    F_GET_LANGUAGE_NAME_BUF, F_GET_LANGUAGE_CODE_BUF, F_REMAP_CHARSET, F_GET_STRING_PTR, F_STRING_OR_INVALID,
    F_GET_LANGUAGE_NAME,
};
// 1 = compared in the check build; parse_string_line is trace-only.
static const unsigned char fn_checked[RS_LOCALIZE_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
};
RG_COUNTERS(RS_LOCALIZE_COUNT);
RG_MODULE(M, "localize", RS_LOCALIZE_COUNT, fn_names, rs_localize_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_LOCALIZE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

// The Rust's TextFile: constructed and opened, closed and destroyed, as the C++'s stack TextFile. The loads never
// nest, so one slot would do; two, in case.
alignas(TextFile) static unsigned char tf_store[2][sizeof(TextFile)];
static bool tf_used[2];

extern "C" void *rs_cb_localize_tf_open(const char *name)
{
    int k = tf_used[0] ? 1 : 0;
    tf_used[k] = true;
    TextFile *tf = new (tf_store[k]) TextFile;
    tf->Open(name, PATH_ANY);
    return tf;
}
extern "C" void rs_cb_localize_tf_close(void *p)
{
    TextFile *tf = (TextFile *)p;
    tf->Close();
    tf->~TextFile();
    for (int k = 0; k < 2; k++)
        if (p == tf_store[k])
            tf_used[k] = false;
}
#ifndef RUST_LOCALIZE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void rs_cb_localize_tf_rewind(void *tf) { ((TextFile *)tf)->Rewind(); }
#endif
extern "C" int rs_cb_localize_tf_skip_to(void *tf, const char *s) { return ((TextFile *)tf)->SkipTo(s, NULL); }
#ifndef RUST_LOCALIZE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void rs_cb_localize_tf_skip_to_next_line(void *tf) { ((TextFile *)tf)->SkipToNextLine(); }
extern "C" void rs_cb_localize_tf_expect(void *tf, const char *s) { ((TextFile *)tf)->Expect(s); }
#endif
extern "C" int rs_cb_localize_tf_accept(void *tf, const char *s) { return ((TextFile *)tf)->Accept(s); }
#ifndef RUST_LOCALIZE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int rs_cb_localize_tf_parse_int(void *tf) { return ((TextFile *)tf)->ParseInt(); }
#endif
extern "C" int rs_cb_localize_tf_parse_string(void *tf, char *dest, int size, int open, int close)
{
    return ((TextFile *)tf)->ParseString(dest, size, (char)open, (char)close);
}
extern "C" void rs_cb_localize_print_language(const char *name) { printf("Setting language to %s\n", name); }
extern "C" void rs_cb_localize_print_not_found(const char *section, const char *filename)
{
    printf("!!!Not found!!! section: %s in file: %s\n", section, filename);
}
extern "C" void rs_cb_localize_string_pool_full()
{
    VSDK_ERROR("D:\\projects\\Summoner\\pccode\\vsdk\\os\\stringpool.cpp", 233, "Length of string pool exceeded.");
}

// ---- The dump -------------------------------------------------------------------------------------------------------

// A string as text: printable ASCII as is, '\' and everything else as \xHH; at most `max` characters of the string.
static void esc(char *out, size_t cap, const char *s, int max)
{
    size_t n = 0;
    if (!s) {
        snprintf(out, cap, "(null)");
        return;
    }
    for (int i = 0; s[i] && i < max && n + 5 < cap; i++) {
        unsigned char c = (unsigned char)s[i];
        if (c >= 0x20 && c < 0x7f && c != '\\')
            out[n++] = (char)c;
        else
            n += snprintf(out + n, cap - n, "\\x%02x", c);
    }
    out[n] = 0;
}

static const char *const table_names[4] = { "topic", "script", "quest", "item" };

// A slot in the text buffer (offset 0 to 0x9fff), and one at or past its end: a full buffer lets the last empty
// string's terminator land on the byte after it, and then points every later slot one byte further (localize.rs, TEXT).
static bool in_text(const char *p, const char *base) { return p && base && p >= base && p < base + 0xa000; }
static bool past_end(const char *p, const char *base) { return p && base && p >= base + 0xa000 && p <= base + 0xa001; }

// One instance: its slots (text, and the offset in its text buffer when the slot points there) and its tables.
static void dump_instance(FILE *f, const char *when, char **strs, const char *text_base, localize_node **const tabs[4],
                          int language, int french)
{
    static char line[8192];
    fprintf(f, "== localize %s (language %d, french_punct %d)\n", when, language, french);
    for (int i = 0; i < 1000; i++) {
        if (past_end(strs[i], text_base)) {
            // Past the buffer (a full buffer): the C++ reads the variable that follows, the Rust its spare bytes.
            fprintf(f, "s %d @%d (past the end)\n", i, (int)(strs[i] - text_base));
            continue;
        }
        esc(line, sizeof line, strs[i], 4000);
        if (in_text(strs[i], text_base))
            fprintf(f, "s %d @%d %s\n", i, (int)(strs[i] - text_base), line);
        else
            fprintf(f, "s %d %s\n", i, line);
    }
    for (int t = 0; t < 4; t++)
        for (int b = 0; b < LOCALIZE_TABLE_SIZE; b++)
            for (localize_node *n = tabs[t][b]; n; n = n->next) {
                esc(line, sizeof line, n->text, 4000);
                fprintf(f, "t %s %d %08x %s\n", table_names[t], b, (unsigned)n->hash, line);
            }
}

#ifdef RUST_LOCALIZE_CHECK
static char *cpp_text_base;                   // the C++ instance's text buffer (localize_pool_used's start value)
#endif

static void dump(const char *when)
{
    const char *path = getenv("SUMMONER_LOCALIZE_DUMP");
    if (!path || !*path)
        return;
    localize_node **rs_tabs[4] = { rs_localize_table(0), rs_localize_table(1), rs_localize_table(2), rs_localize_table(3) };
    char rpath[600];
#ifdef RUST_LOCALIZE_CHECK
    localize_node **cpp_tabs[4] = { cpp_localize_topic_table, cpp_localize_script_table, cpp_localize_quest_table,
                                    cpp_localize_item_table };
    if (FILE *f = fopen(path, "a")) {
        dump_instance(f, when, localize_strings, cpp_text_base, cpp_tabs, cpp_localize_language, localize_french_punct);
        fclose(f);
    }
    snprintf(rpath, sizeof rpath, "%s.rust", path);
#else
    snprintf(rpath, sizeof rpath, "%s", path);
#endif
    if (FILE *f = fopen(rpath, "a")) {
        dump_instance(f, when, rs_localize_strings_table(), rs_localize_text_base(), rs_tabs, rs_localize_state()->language,
                      rs_localize_french_punct_value());
        fclose(f);
    }
}

// ---- The report -------------------------------------------------------------------------------------------------------

static int levels_compared;
static unsigned long long state_diffs;   // whole-state comparisons that differed (init, level changes, loads)

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_localize_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust localize: %s; Rust owns the data; init %s", check ? "check mode (--rust-check)" : "--rust",
                check ? (M.diffs[F_INIT] ? "DIFFERS (see above)" : "compared, identical") : "in Rust");
    if (r == 2) {
        char extra[96];
        snprintf(extra, sizeof extra, "; whole-state comparisons differing %llu, level changes %d", state_diffs,
                 levels_compared);
        rg_report(&M, &fmt, check, "5 s", check ? extra : NULL);
    }
}
void rust_localize_level_loaded() {}

#ifndef RUST_LOCALIZE_CHECK

// ---- --rust: the public names forward to the Rust ---------------------------------------------------------------------

void localize_unescape(char *text) { rs_localize_unescape(text); }
char *localize_strdup(const char *text) { return rs_localize_strdup(text); }
void localize_table_add(const char *text, int english_hash, localize_node **table) { rs_localize_table_add(text, english_hash, table); }
void localize_set_string_raw(const char *text, int id) { rs_localize_set_string_raw(text, id); }
char *localize_table_lookup(const char *english, localize_node **table) { return rs_localize_table_lookup(english, table); }
int localize_hash(const char *text) { return rs_localize_hash(text); }
void localize_load_strings() { rs_localize_load_strings(); }
char *localize_set_string(char *text, int id) { return rs_localize_set_string(text, id); }
void localize_parse_string_line(TextFile *tf) { rs_localize_parse_string_line(tf); }
void localize_load_names(int which) { rs_localize_load_names(which); }
void localize_load_non_level() { rs_localize_load_non_level(); }
void localize_add_if_missing(localize_node **table, int *hashes, const char *english, const char *translation)
{
    rs_localize_add_if_missing(table, hashes, english, translation);
}
void localize_load_level_table(const char *name, int type) { rs_localize_load_level_table(name, type); }
void localize_clear_level() { rs_localize_clear_level(); }
void localize_level_init(const char *script_name)
{
    rs_localize_level_init(script_name);
    levels_compared++;
    char when[160];
    snprintf(when, sizeof when, "level %.120s", script_name ? script_name : "(null)");
    dump(when);
}
void localize_init()
{
    rs_localize_init();
    dump("init");
}
char *localize_topic_name(const char *name) { return rs_localize_topic_name(name); }
char *localize_item_name(const char *name) { return rs_localize_item_name(name); }
int localize_stub_ret0() { return rs_localize_stub_ret0(); }
char *localize_quest_name(const char *name) { return rs_localize_quest_name(name); }
char *localize_script_name(const char *name) { return rs_localize_script_name(name); }
void localize_set_language(int language) { rs_localize_set_language(language); }
void localize_get_language_name_buf(char *out) { rs_localize_get_language_name_buf(out); }
void localize_get_language_code_buf(char *out) { rs_localize_get_language_code_buf(out); }
char *localize_remap_charset(char *text, int to_font) { return rs_localize_remap_charset(text, to_font); }
char **localize_get_string_ptr(int id) { return rs_localize_get_string_ptr(id); }
char *localize_string_or_invalid(char **p) { return rs_localize_string_or_invalid(p); }
char *localize_get_language_name() { return rs_localize_get_language_name(); }

#else // RUST_LOCALIZE_CHECK

// ---- --rust-check: two instances --------------------------------------------------------------------------------------

static void ensure_shadow()
{
    static bool done;
    if (done)
        return;
    done = true;
    rs_localize_set_shadow(1);
    cpp_text_base = cpp_localize_pool_used;
}

static void ck_str(rg_check *c, const char *what, const char *r, const char *k)
{
    if (!r != !k || (r && strcmp(r, k) != 0)) {
        char a[200], b[200];
        esc(a, sizeof a, r, 48);
        esc(b, sizeof b, k, 48);
        rg_note(c, " %s rs \"%s\" cpp \"%s\";", what, a, b);
    }
}


// The whole state of the two instances; returns the number of differing items (each noted, up to rg_check's room).
static int compare_state(rg_check *c)
{
    int d = 0;
    const rs_localize_state_t *s = rs_localize_state();
    int cpp_pool = cpp_localize_current_pool == NULL ? 0 : cpp_localize_current_pool == &cpp_localize_pool_non_level ? 1 : 2;
#define CK(what, r, k) do { if ((long long)(r) != (long long)(k)) { d++; rg_ck_i(c, what, (long long)(r), (long long)(k)); } } while (0)
    CK("language", s->language, cpp_localize_language);
    CK("is_german", s->is_german, cpp_localize_is_german);
    CK("is_english", s->is_english, cpp_localize_is_english);
    CK("french_punct", rs_localize_french_punct_value(), localize_french_punct);
    CK("strings_loaded", s->strings_loaded, cpp_localize_strings_loaded);
    CK("level_loading", s->level_loading, cpp_localize_level_loading);
    CK("names1_loaded", s->names1_loaded, cpp_localize_names1_loaded);
    CK("names2_loaded", s->names2_loaded, cpp_localize_names2_loaded);
    CK("level_loaded", s->level_loaded, cpp_localize_level_loaded);
    CK("max_string_id", s->max_string_id, cpp_localize_max_string_id);
    CK("current_pool", s->current_pool, cpp_pool);
    CK("text_used", s->text_used, cpp_localize_pool_used - cpp_text_base);
    CK("string_pool_length", s->string_pool_length, cpp_localize_string_pool.length);
    CK("string_pool_count", s->string_pool_count, cpp_localize_string_pool.count);
    CK("non_level_size", s->non_level_size, cpp_localize_pool_non_level.size);
    CK("non_level_offset", s->non_level_offset, cpp_localize_pool_non_level.offset);
    CK("level_size", s->level_size, cpp_localize_pool_level.size);
    CK("level_offset", s->level_offset, cpp_localize_pool_level.offset);
#undef CK
    char **rs_strs = rs_localize_strings_table();
    const char *rs_base = rs_localize_text_base();
    int sd = 0, first = -1;
    for (int i = 0; i < 1000; i++) {
        const char *r = rs_strs[i], *k = localize_strings[i];
        bool same;
        if (!r || !k)
            same = !r && !k;
        else if (past_end(r, rs_base) || past_end(k, cpp_text_base))
            same = r - rs_base == k - cpp_text_base;   // offsets only: the C++ reads the variable after its buffer
        else if (in_text(r, rs_base) && in_text(k, cpp_text_base))
            same = r - rs_base == k - cpp_text_base && strcmp(r, k) == 0;
        else
            same = !in_text(r, rs_base) && !in_text(k, cpp_text_base) && strcmp(r, k) == 0;
        if (!same && sd++ == 0)
            first = i;
    }
    if (sd) {
        d += sd;
        char w[40];
        snprintf(w, sizeof w, "slots differing %d, first %d", sd, first);
        ck_str(c, w, rs_strs[first], localize_strings[first]);
        if (!c->n)
            rg_note(c, " %s (offsets);", w);
    }
    localize_node **const cpp_tabs[4] = { cpp_localize_topic_table, cpp_localize_script_table, cpp_localize_quest_table,
                                          cpp_localize_item_table };
    for (int t = 0; t < 4; t++) {
        localize_node **rt = rs_localize_table(t);
        int td = 0;
        for (int b = 0; b < LOCALIZE_TABLE_SIZE; b++) {
            localize_node *r = rt[b], *k = cpp_tabs[t][b];
            int depth = 0;
            for (; r || k; r = r ? r->next : NULL, k = k ? k->next : NULL, depth++) {
                if (!r || !k || r->hash != k->hash || !r->text != !k->text || (r->text && strcmp(r->text, k->text))) {
                    if (td++ == 0) {
                        rg_note(c, " table %s bucket %d node %d:", table_names[t], b, depth);
                        if (!r || !k)
                            rg_note(c, " rs %s cpp %s;", r ? "node" : "end", k ? "node" : "end");
                        else {
                            rg_ck_i(c, "hash", r->hash, k->hash);
                            ck_str(c, "text", r->text, k->text);
                        }
                    }
                    break;
                }
            }
        }
        d += td;
    }
    return d;
}

// A whole-state comparison after a call (the call's own comparison c is open).
static void state_check(rg_check *c, const char *when)
{
    if (compare_state(c)) {
        state_diffs++;
        rg_note(c, " (%s)", when);
    }
}

// The difftest's entry: the whole state of the two instances (0 = identical); `why` gets the notes.
extern "C" int rust_localize_check_state(char *why, int cap)
{
    rg_check c;
    c.m = &M;
    c.f = 0;
    c.n = 0;
    c.why[0] = 0;
    int d = compare_state(&c);
    if (why && cap > 0)
        snprintf(why, cap, "%s", c.why);
    return d;
}
// The difftest's resets put the C++ instance's text pointer back to its buffer.
extern "C" char *rust_localize_cpp_text_base()
{
    ensure_shadow();
    return cpp_text_base;
}

static void end(rg_check *c, const char *inputs)
{
    if (rg_end(c))
        rg_log_diff(c, "compared calls):%s%s%s", c->why, inputs ? " inputs " : "", inputs ? inputs : "");
}

// A lookup's result class: 2 "INVALID" (NULL argument), 0 the argument itself (not found), 1 a table entry.
static int result_class(const char *res, const char *arg) { return !arg ? 2 : res == arg ? 0 : 1; }

static void ck_lookup(rg_check *c, const char *arg, const char *r, const char *k)
{
    rg_ck_i(c, "class", result_class(r, arg), result_class(k, arg));
    ck_str(c, "result", r, k);
}

static localize_node **rs_table_for(localize_node **t)
{
    if (t == cpp_localize_topic_table) return rs_localize_table(0);
    if (t == cpp_localize_script_table) return rs_localize_table(1);
    if (t == cpp_localize_quest_table) return rs_localize_table(2);
    if (t == cpp_localize_item_table) return rs_localize_table(3);
    return NULL;
}

static char copy_buf[8192];
// The Rust instance's copy of an in-place argument; NULL when it does not fit (the call then runs the C++ alone).
static char *copy_arg(const char *text)
{
    if (!text || strlen(text) >= sizeof copy_buf)
        return NULL;
    strcpy(copy_buf, text);
    return copy_buf;
}

void localize_unescape(char *text)
{
    ensure_shadow();
    char *t = copy_arg(text);
    if (!t)
        RG_TRACE_ONLY(&M, F_UNESCAPE, cpp_localize_unescape(text));
    rg_check c;
    rg_begin(&c, &M, F_UNESCAPE);
    rs_localize_unescape(t);
    M.cpp[F_UNESCAPE]++;
    cpp_localize_unescape(text);
    ck_str(&c, "text", t, text);
    end(&c, NULL);
}

char *localize_strdup(const char *text)
{
    ensure_shadow();
    rg_check c;
    rg_begin(&c, &M, F_STRDUP);
    char *r = rs_localize_strdup(text);
    M.cpp[F_STRDUP]++;
    char *k = cpp_localize_strdup(text);
    ck_str(&c, "result", r, k);
    state_check(&c, "state");
    end(&c, NULL);
    return k;
}

void localize_table_add(const char *text, int english_hash, localize_node **table)
{
    ensure_shadow();
    localize_node **rt = rs_table_for(table);
    if (!rt)
        RG_TRACE_ONLY(&M, F_TABLE_ADD, cpp_localize_table_add(text, english_hash, table));
    rg_check c;
    rg_begin(&c, &M, F_TABLE_ADD);
    rs_localize_table_add(text, english_hash, rt);
    M.cpp[F_TABLE_ADD]++;
    cpp_localize_table_add(text, english_hash, table);
    state_check(&c, "state");
    end(&c, NULL);
}

void localize_set_string_raw(const char *text, int id)
{
    ensure_shadow();
    rg_check c;
    rg_begin(&c, &M, F_SET_STRING_RAW);
    rs_localize_set_string_raw(text, id);
    M.cpp[F_SET_STRING_RAW]++;
    cpp_localize_set_string_raw(text, id);
    state_check(&c, "state");
    end(&c, NULL);
}

char *localize_table_lookup(const char *english, localize_node **table)
{
    ensure_shadow();
    localize_node **rt = rs_table_for(table);
    if (!rt)
        RG_TRACE_ONLY(&M, F_TABLE_LOOKUP, cpp_localize_table_lookup(english, table));
    rg_check c;
    rg_begin(&c, &M, F_TABLE_LOOKUP);
    char *r = rs_localize_table_lookup(english, rt);
    M.cpp[F_TABLE_LOOKUP]++;
    char *k = cpp_localize_table_lookup(english, table);
    ck_lookup(&c, english, r, k);
    end(&c, NULL);
    return k;
}

int localize_hash(const char *text)
{
    ensure_shadow();
    rg_check c;
    rg_begin(&c, &M, F_HASH);
    int r = rs_localize_hash(text);
    M.cpp[F_HASH]++;
    int k = cpp_localize_hash(text);
    rg_ck_i(&c, "result", r, k);
    end(&c, NULL);
    return k;
}

// The loads and the state changes: both instances, then the whole state.
#define BOTH_STATE(F, rs_call, cpp_call, when)                                                                         \
    do {                                                                                                               \
        ensure_shadow();                                                                                               \
        rg_check c;                                                                                                    \
        rg_begin(&c, &M, F);                                                                                           \
        rs_call;                                                                                                       \
        M.cpp[F]++;                                                                                                    \
        cpp_call;                                                                                                      \
        state_check(&c, when);                                                                                         \
        end(&c, NULL);                                                                                                 \
    } while (0)

void localize_load_strings() { BOTH_STATE(F_LOAD_STRINGS, rs_localize_load_strings(), cpp_localize_load_strings(), "state"); }

char *localize_set_string(char *text, int id)
{
    ensure_shadow();
    char *t = copy_arg(text);
    if (!t)
        RG_TRACE_ONLY(&M, F_SET_STRING, cpp_localize_set_string(text, id));
    rg_check c;
    rg_begin(&c, &M, F_SET_STRING);
    char *r = rs_localize_set_string(t, id);
    M.cpp[F_SET_STRING]++;
    char *k = cpp_localize_set_string(text, id);
    ck_str(&c, "result", r, k);
    ck_str(&c, "text", t, text);
    state_check(&c, "state");
    end(&c, NULL);
    return k;
}

void localize_parse_string_line(TextFile *tf) { RG_TRACE_ONLY(&M, F_PARSE_STRING_LINE, cpp_localize_parse_string_line(tf)); }

void localize_load_names(int which)
{
    BOTH_STATE(F_LOAD_NAMES, rs_localize_load_names(which), cpp_localize_load_names(which), "state");
}
void localize_load_non_level() { BOTH_STATE(F_LOAD_NON_LEVEL, rs_localize_load_non_level(), cpp_localize_load_non_level(), "state"); }

void localize_add_if_missing(localize_node **table, int *hashes, const char *english, const char *translation)
{
    ensure_shadow();
    localize_node **rt = rs_table_for(table);
    if (!rt)
        RG_TRACE_ONLY(&M, F_ADD_IF_MISSING, cpp_localize_add_if_missing(table, hashes, english, translation));
    rg_check c;
    rg_begin(&c, &M, F_ADD_IF_MISSING);
    rs_localize_add_if_missing(rt, hashes, english, translation);
    M.cpp[F_ADD_IF_MISSING]++;
    cpp_localize_add_if_missing(table, hashes, english, translation);
    state_check(&c, "state");
    end(&c, NULL);
}

void localize_load_level_table(const char *name, int type)
{
    BOTH_STATE(F_LOAD_LEVEL_TABLE, rs_localize_load_level_table(name, type), cpp_localize_load_level_table(name, type), "state");
}
void localize_clear_level() { BOTH_STATE(F_CLEAR_LEVEL, rs_localize_clear_level(), cpp_localize_clear_level(), "state"); }

void localize_level_init(const char *script_name)
{
    char when[160];
    snprintf(when, sizeof when, "level %.120s", script_name ? script_name : "(null)");
    BOTH_STATE(F_LEVEL_INIT, rs_localize_level_init(script_name), cpp_localize_level_init(script_name), when);
    levels_compared++;
    dump(when);
}

void localize_init()
{
    BOTH_STATE(F_INIT, rs_localize_init(), cpp_localize_init(), "init");
    dump("init");
}

#define LOOKUP(name, F)                                                                                                \
    char *localize_##name(const char *arg)                                                                             \
    {                                                                                                                  \
        ensure_shadow();                                                                                               \
        rg_check c;                                                                                                    \
        rg_begin(&c, &M, F);                                                                                           \
        char *r = rs_localize_##name(arg);                                                                             \
        M.cpp[F]++;                                                                                                    \
        char *k = cpp_localize_##name(arg);                                                                            \
        ck_lookup(&c, arg, r, k);                                                                                      \
        if (rg_end(&c)) {                                                                                              \
            char in[120];                                                                                              \
            esc(in, sizeof in, arg, 60);                                                                               \
            rg_log_diff(&c, "compared calls):%s inputs \"%s\"", c.why, in);                                            \
        }                                                                                                              \
        return k;                                                                                                      \
    }
LOOKUP(topic_name, F_TOPIC_NAME)
LOOKUP(item_name, F_ITEM_NAME)
LOOKUP(quest_name, F_QUEST_NAME)
LOOKUP(script_name, F_SCRIPT_NAME)

int localize_stub_ret0()
{
    ensure_shadow();
    rg_check c;
    rg_begin(&c, &M, F_STUB_RET0);
    int r = rs_localize_stub_ret0();
    M.cpp[F_STUB_RET0]++;
    int k = cpp_localize_stub_ret0();
    rg_ck_i(&c, "result", r, k);
    end(&c, NULL);
    return k;
}

void localize_set_language(int language)
{
    BOTH_STATE(F_SET_LANGUAGE, rs_localize_set_language(language), cpp_localize_set_language(language), "state");
}

static void lang_buf(int F, void (*rs)(char *), void (*cpp)(char *), char *out)
{
    ensure_shadow();
    char tmp[0x40];
    rg_check c;
    rg_begin(&c, &M, F);
    rs(tmp);
    M.cpp[F]++;
    cpp(out);
    ck_str(&c, "out", tmp, out);
    end(&c, NULL);
}
void localize_get_language_name_buf(char *out)
{
    lang_buf(F_GET_LANGUAGE_NAME_BUF, rs_localize_get_language_name_buf, cpp_localize_get_language_name_buf, out);
}
void localize_get_language_code_buf(char *out)
{
    lang_buf(F_GET_LANGUAGE_CODE_BUF, rs_localize_get_language_code_buf, cpp_localize_get_language_code_buf, out);
}

char *localize_remap_charset(char *text, int to_font)
{
    ensure_shadow();
    char *t = copy_arg(text);
    if (!t)
        RG_TRACE_ONLY(&M, F_REMAP_CHARSET, cpp_localize_remap_charset(text, to_font));
    rg_check c;
    rg_begin(&c, &M, F_REMAP_CHARSET);
    char *r = rs_localize_remap_charset(t, to_font);
    M.cpp[F_REMAP_CHARSET]++;
    char *k = cpp_localize_remap_charset(text, to_font);
    rg_ck_i(&c, "returns its argument", r == t, k == text);
    ck_str(&c, "text", t, text);
    end(&c, NULL);
    return k;
}

char **localize_get_string_ptr(int id)
{
    ensure_shadow();
    rg_check c;
    rg_begin(&c, &M, F_GET_STRING_PTR);
    char **r = rs_localize_get_string_ptr(id);
    M.cpp[F_GET_STRING_PTR]++;
    char **k = cpp_localize_get_string_ptr(id);
    rg_ck_i(&c, "slot", r - rs_localize_strings_table(), k - localize_strings);
    if (id >= 0 && id < 1000)
        ck_str(&c, "*slot", *r, *k);
    end(&c, NULL);
    return k;
}

char *localize_string_or_invalid(char **p)
{
    ensure_shadow();
    // A slot of the public table (the C++ instance's) maps to the same slot of the Rust instance's table.
    char **rp = p;
    if (p >= localize_strings && p < localize_strings + 1000)
        rp = rs_localize_strings_table() + (p - localize_strings);
    rg_check c;
    rg_begin(&c, &M, F_STRING_OR_INVALID);
    char *r = rs_localize_string_or_invalid(rp);
    M.cpp[F_STRING_OR_INVALID]++;
    char *k = cpp_localize_string_or_invalid(p);
    rg_ck_i(&c, "class", rp && r == *rp, p && k == *p);
    ck_str(&c, "result", r, k);
    end(&c, NULL);
    return k;
}

char *localize_get_language_name()
{
    ensure_shadow();
    rg_check c;
    rg_begin(&c, &M, F_GET_LANGUAGE_NAME);
    char *r = rs_localize_get_language_name();
    M.cpp[F_GET_LANGUAGE_NAME]++;
    char *k = cpp_localize_get_language_name();
    ck_str(&c, "result", r, k);
    end(&c, NULL);
    return k;
}

#endif // RUST_LOCALIZE_CHECK

#endif // RUST_LOCALIZE
