// engine/rust/localize_rust.h - the Rust port, round 2 (2026-12-13): the module localize
// (vsdk/unnamed_localize_0x503f60.cpp), for tools/link-build.mjs --rust / --rust-check. Not original source.
// Notes: src/rust/notes/localize.md.
//
// The module where Rust owns the data (src/rust/pathfinding/src/localize.rs):
// - --rust (RUST_LOCALIZE without _CHECK): the unit compiles to nothing; the glue (modern/rust_localize.cpp) defines
//   the public functions, forwarding to the Rust; the data, the public localize_strings and localize_french_punct
//   included, are Rust statics.
// - --rust-check (RUST_LOCALIZE_CHECK): the unit is the C++ instance, with every function and global renamed cpp_*
//   (LOCALIZE_RUST_RENAMES below, defined by the unit only) except localize_strings and localize_french_punct, which
//   it writes in the Rust's storage (it no longer defines them). The Rust instance works on a private shadow of those
//   two. The glue runs both instances on every call and hands callers the C++ instance's result.
#ifndef ENGINE_RUST_LOCALIZE_RUST_H
#define ENGINE_RUST_LOCALIZE_RUST_H

#include "vsdk/localize/localize.h"

class Mempool;
class StringPool;

// The Rust's counters (localize.rs C_*; the unit's address order).
#define RS_LOCALIZE_COUNT 28

// The Rust's scalar state (localize.rs State).
struct rs_localize_state_t {
    int language, is_german, is_english, pools_created, strings_loaded, level_loading, names1_loaded, names2_loaded,
        level_loaded, max_string_id;
    int current_pool;                        // 0 NULL, 1 the non-level pool, 2 the level pool
    unsigned int text_used;                  // localize_pool_used - the text buffer
    int string_pool_length, string_pool_count;
    unsigned int non_level_size, non_level_offset, level_size, level_offset;
};

extern "C" {
extern unsigned long long rs_localize_counters[RS_LOCALIZE_COUNT];

void  rs_localize_unescape(char *text);
char *rs_localize_strdup(const char *text);
void  rs_localize_table_add(const char *text, int english_hash, localize_node **table);
void  rs_localize_set_string_raw(const char *text, int id);
char *rs_localize_table_lookup(const char *english, localize_node **table);
int   rs_localize_hash(const char *text);
void  rs_localize_load_strings();
char *rs_localize_set_string(char *text, int id);
void  rs_localize_parse_string_line(TextFile *tf);
void  rs_localize_load_names(int which);
void  rs_localize_load_non_level();
void  rs_localize_add_if_missing(localize_node **table, int *hashes, const char *english, const char *translation);
void  rs_localize_load_level_table(const char *name, int type);
void  rs_localize_clear_level();
void  rs_localize_level_init(const char *script_name);
void  rs_localize_init();
char *rs_localize_topic_name(const char *name);
char *rs_localize_item_name(const char *name);
int   rs_localize_stub_ret0();
char *rs_localize_quest_name(const char *name);
char *rs_localize_script_name(const char *name);
void  rs_localize_set_language(int language);
void  rs_localize_get_language_name_buf(char *out);
void  rs_localize_get_language_code_buf(char *out);
char *rs_localize_remap_charset(char *text, int to_font);
char **rs_localize_get_string_ptr(int id);
char *rs_localize_string_or_invalid(char **p);
char *rs_localize_get_language_name();

// For the glue's comparisons, the dump and the difftest.
void  rs_localize_set_shadow(int on);
char **rs_localize_strings_table();
int   rs_localize_french_punct_value();
localize_node **rs_localize_table(int t);    // 0 topic, 1 script, 2 quest, 3 item
const rs_localize_state_t *rs_localize_state();
const char *rs_localize_text_base();
void  rs_localize_reset_for_test();
}

#ifdef RUST_LOCALIZE_CHECK
// The C++ instance (the unit under the renames below).
void  cpp_localize_unescape(char *text);
char *cpp_localize_strdup(const char *text);
void  cpp_localize_table_add(const char *text, int english_hash, localize_node **table);
void  cpp_localize_set_string_raw(const char *text, int id);
char *cpp_localize_table_lookup(const char *english, localize_node **table);
int   cpp_localize_hash(const char *text);
void  cpp_localize_load_strings();
char *cpp_localize_set_string(char *text, int id);
void  cpp_localize_parse_string_line(TextFile *tf);
void  cpp_localize_load_names(int which);
void  cpp_localize_load_non_level();
void  cpp_localize_add_if_missing(localize_node **table, int *hashes, const char *english, const char *translation);
void  cpp_localize_load_level_table(const char *name, int type);
void  cpp_localize_clear_level();
void  cpp_localize_level_init(const char *script_name);
void  cpp_localize_init();
char *cpp_localize_topic_name(const char *name);
char *cpp_localize_item_name(const char *name);
int   cpp_localize_stub_ret0();
char *cpp_localize_quest_name(const char *name);
char *cpp_localize_script_name(const char *name);
void  cpp_localize_set_language(int language);
void  cpp_localize_get_language_name_buf(char *out);
void  cpp_localize_get_language_code_buf(char *out);
char *cpp_localize_remap_charset(char *text, int to_font);
char **cpp_localize_get_string_ptr(int id);
char *cpp_localize_string_or_invalid(char **p);
char *cpp_localize_get_language_name();

extern char *cpp_localize_pool_used;
extern localize_language_info cpp_localize_language_names[3];
extern int cpp_localize_is_english;
extern Mempool cpp_localize_pool_non_level;
extern Mempool cpp_localize_pool_level;
extern StringPool cpp_localize_string_pool;
extern localize_node *cpp_localize_topic_table[LOCALIZE_TABLE_SIZE];
extern localize_node *cpp_localize_script_table[LOCALIZE_TABLE_SIZE];
extern localize_node *cpp_localize_quest_table[LOCALIZE_TABLE_SIZE];
extern localize_node *cpp_localize_item_table[LOCALIZE_TABLE_SIZE];
extern int cpp_localize_is_german;
extern int cpp_localize_language;
extern int cpp_localize_strings_loaded;
extern int cpp_localize_level_loading;
extern int cpp_localize_names1_loaded;
extern int cpp_localize_names2_loaded;
extern int cpp_localize_level_loaded;
extern int cpp_localize_max_string_id;
extern Mempool *cpp_localize_current_pool;

#ifdef LOCALIZE_RUST_RENAMES
// The unit's renames (vsdk/unnamed_localize_0x503f60.cpp defines LOCALIZE_RUST_RENAMES before including this).
#define localize_unescape cpp_localize_unescape
#define localize_strdup cpp_localize_strdup
#define localize_table_add cpp_localize_table_add
#define localize_set_string_raw cpp_localize_set_string_raw
#define localize_table_lookup cpp_localize_table_lookup
#define localize_hash cpp_localize_hash
#define localize_load_strings cpp_localize_load_strings
#define localize_set_string cpp_localize_set_string
#define localize_parse_string_line cpp_localize_parse_string_line
#define localize_load_names cpp_localize_load_names
#define localize_load_non_level cpp_localize_load_non_level
#define localize_add_if_missing cpp_localize_add_if_missing
#define localize_load_level_table cpp_localize_load_level_table
#define localize_clear_level cpp_localize_clear_level
#define localize_level_init cpp_localize_level_init
#define localize_init cpp_localize_init
#define localize_topic_name cpp_localize_topic_name
#define localize_item_name cpp_localize_item_name
#define localize_stub_ret0 cpp_localize_stub_ret0
#define localize_quest_name cpp_localize_quest_name
#define localize_script_name cpp_localize_script_name
#define localize_set_language cpp_localize_set_language
#define localize_get_language_name_buf cpp_localize_get_language_name_buf
#define localize_get_language_code_buf cpp_localize_get_language_code_buf
#define localize_remap_charset cpp_localize_remap_charset
#define localize_get_string_ptr cpp_localize_get_string_ptr
#define localize_string_or_invalid cpp_localize_string_or_invalid
#define localize_get_language_name cpp_localize_get_language_name
#define localize_pool_used cpp_localize_pool_used
#define localize_language_names cpp_localize_language_names
#define localize_is_english cpp_localize_is_english
#define localize_pool_non_level cpp_localize_pool_non_level
#define localize_pool_level cpp_localize_pool_level
#define localize_string_pool cpp_localize_string_pool
#define localize_topic_table cpp_localize_topic_table
#define localize_script_table cpp_localize_script_table
#define localize_quest_table cpp_localize_quest_table
#define localize_item_table cpp_localize_item_table
#define localize_is_german cpp_localize_is_german
#define localize_language cpp_localize_language
#define localize_strings_loaded cpp_localize_strings_loaded
#define localize_level_loading cpp_localize_level_loading
#define localize_names1_loaded cpp_localize_names1_loaded
#define localize_names2_loaded cpp_localize_names2_loaded
#define localize_level_loaded cpp_localize_level_loaded
#define localize_max_string_id cpp_localize_max_string_id
#define localize_current_pool cpp_localize_current_pool
#endif // LOCALIZE_RUST_RENAMES
#endif // RUST_LOCALIZE_CHECK

#endif
