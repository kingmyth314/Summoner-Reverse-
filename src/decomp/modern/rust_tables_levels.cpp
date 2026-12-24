// The Rust port, round 12 (docs/future/rust-port.md, src/rust/notes/tables_levels.md, 2026-12-20): the glue of the module
// tables_levels (the table parsers of the levels: levels, level scripts, level items, events, cutscenes, script files,
// automaps, town characters) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_TABLES_LEVELS. Not
// original code.
//
// --rust (RUST_TABLES_LEVELS): each of the nine public names forwards to the Rust export rs_tables_levels_<name>
// (src/rust/pathfinding/src/tables_levels.rs); the C++ bodies, renamed cpp_<name> in the units
// (engine/rust/tables_levels_rust.h), are linked but not called (compiled out with --retire tables_levels).
//
// --rust-check (RUST_TABLES_LEVELS_CHECK as well): all nine are trace-only (the C++ alone). A parser cannot run twice:
// each reads a file and fills tables and string pools that other code then holds pointers into, allocates from the
// cutscene pool or a level pool, loads bitmaps and sounds, spawns level items and sets the fog. Their checks are helper_b's
// table image ([Debug] TableImage, settled against --rust after GameInit and each level load), FileTrace, and the
// module's difftest (tools/rust-tables_levels-difftest.mjs: both sides on every table of the game and on broken ones,
// with an ordered log of every call into other code).
//
// The Rust's calls out of the module go through the extern "C" shims tables_levels_cb_* below; the frame objects
// (TextFile, File) through helper_a's device 1 (file_objects_*); the cutscene pool through NoRlsAllocPool's members.
#if defined(RUST_TABLES_LEVELS) && !defined(RUST_TABLES_LEVELS_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/tables_levels.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include "vsdk/os/debug.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/localize/localize.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/snd/snd.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/script_internal.h"
#include "summoner/summoner.h"
#include "summoner/automap.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "engine/rust/tables_levels_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_AUTOMAP_LABELS_PARSE_TABLE, F_CUTSCENE_PARSE_TABLE, F_LEVEL_SCRIPT_READ_TOWN_CHARACTERS, F_LEVEL_ITEMS_PARSE_TABLE,
    F_LEVEL_PARSE_TABLE, F_LEVEL_SCRIPT_PARSE_TABLE, F_EVENTS_PARSE_TABLE, F_LEVEL_PARSE_AUTOMAP_TABLE,
    F_SCRIPT_FILENAMES_PARSE_TABLE, F_COUNT
};
static_assert(F_COUNT == RS_TABLES_LEVELS_FN_COUNT, "tables_levels: the function list");
static const char *const fn_names[F_COUNT] = {
    "automap_labels_parse_table", "cutscene_parse_table", "level_script_read_town_characters", "level_items_parse_table",
    "level_parse_table", "level_script_parse_table", "events_parse_table", "level_parse_automap_table",
    "script_filenames_parse_table",
};
static const unsigned char fn_checked[F_COUNT] = { 0, 0, 0, 0, 0, 0, 0, 0, 0 };

// ---- The shims the Rust calls ---------------------------------------------------------------------------------------
extern "C" {
// TextFile's parse members (parse_strings' C++), File::find (vfile's)
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool tables_levels_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
bool tables_levels_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
void tables_levels_cb_tf_expect(TextFile *tf, const char *s) { tf->Expect(s); }
int tables_levels_cb_tf_parse_string(TextFile *tf, char *dest, int size, char open, char close)
{
    return tf->ParseString(dest, size, open, close);
}
int tables_levels_cb_tf_parse_int(TextFile *tf) { return tf->ParseInt(); }
float tables_levels_cb_tf_parse_float(TextFile *tf) { return tf->ParseFloat(); }
int tables_levels_cb_tf_parse_type_string(TextFile *tf, const char **types, int count) { return tf->ParseTypeString(types, count); }
bool tables_levels_cb_tf_skip_to(TextFile *tf, const char *s, const char *stop) { return tf->SkipTo(s, stop); }
bool tables_levels_cb_tf_skip_past(TextFile *tf, const char *s, const char *stop) { return tf->SkipPast(s, stop); }
void tables_levels_cb_tf_rewind(TextFile *tf) { tf->Rewind(); }
void tables_levels_cb_tf_close(TextFile *tf) { tf->Close(); }
void tables_levels_cb_tf_get_position(TextFile *tf, TextFilePosition *pos) { tf->GetPosition(pos); }
void tables_levels_cb_tf_set_position(TextFile *tf, TextFilePosition *pos) { tf->SetPosition(pos); }
bool tables_levels_cb_tf_read_line(TextFile *tf, char *dest, int size) { return tf->ReadLine(dest, size); }
bool tables_levels_cb_file_find(File *f, const char *name, int path_id) { return f->find(name, path_id); }
#endif
// the cutscene pool (NoRlsAllocPool's members: module allocators in the Rust build)
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void tables_levels_cb_pool_init(NoRlsAllocPool *p, void *buf, int size) { p->Init(buf, size); }
void *tables_levels_cb_pool_alloc(NoRlsAllocPool *p, int size) { return p->Alloc(size); }
#endif

// the rest of the game
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void tables_levels_cb_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
#endif
bool tables_levels_cb_fixed_build()
{
#ifdef FIXED_BUILD
    return true;
#else
    return false;
#endif
}
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int tables_levels_cb_charinfo_find_by_name(const char *name) { return charinfo_find_by_name(name); }
const char *tables_levels_cb_localize_get_language_name() { return localize_get_language_name(); }
#endif
void tables_levels_cb_localize_remap_charset(char *text, int to_font) { localize_remap_charset(text, to_font); }
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int tables_levels_cb_level_script_find(const char *name) { return level_script_find(name); }
int tables_levels_cb_name_hash_nocase(const char *name) { return name_hash_nocase(name); }
int tables_levels_cb_flag_hash_known(unsigned int hash) { return level_script_flag_hash_known(hash); }
int tables_levels_cb_int_hash_known(unsigned int hash) { return level_script_int_hash_known(hash); }
void tables_levels_cb_stringpool_reset(StringPool *pool) { pool->Reset(); }
const char *tables_levels_cb_stringpool_add_unique(StringPool *pool, const char *s) { return pool->AddUnique(s); }
int tables_levels_cb_stringpool_get_length(StringPool *pool) { return pool->GetLength(); }
int tables_levels_cb_item_type_find(const char *name) { return item_type_find(name); }
navpoint *tables_levels_cb_navpoint_find(const char *name) { return navpoint_find(name); }
bool tables_levels_cb_navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    return navpoint_get_position(name, pos, orient);
}
int tables_levels_cb_sg_level_item_has(const char *name) { return savegame_state.level_item_has(name); }
int tables_levels_cb_sg_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
int tables_levels_cb_sg_level_item_add(const char *name) { return savegame_state.level_item_add(name); }
void tables_levels_cb_sg_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
item_info *tables_levels_cb_item_create_by_name(const char *name) { return item_create_by_name(name); }
container *tables_levels_cb_level_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int index,
                                             int layer)
{
    return level_item_spawn(item, pos, orient, count, index, layer);
}
void tables_levels_cb_level_parse_ambient(TextFile *tf) { level_parse_ambient(tf); }
void tables_levels_cb_level_parse_trigger(TextFile *tf) { level_parse_trigger(tf); }
void tables_levels_cb_level_parse_shopkeeper(TextFile *tf) { level_parse_shopkeeper(tf); }
int tables_levels_cb_bm_load(const char *name, int a, int b) { return bm_load(name, a, b); }
void tables_levels_cb_fog_set_color(int r, int g, int b) { fog_set_color(r, g, b); }
void tables_levels_cb_fog_set_layer(int layer, float a, float b, int r, int g, int bl) { fog_set_layer(layer, a, b, r, g, bl); }
void tables_levels_cb_fog_layer_set_snow(int layer, bool snow) { fog_layer_set_snow(layer, snow); }
void tables_levels_cb_fog_set_level_default(float a, float b) { fog_set_level_default(a, b); }
void tables_levels_cb_fog_restore_level_default() { fog_restore_level_default(); }
void tables_levels_cb_char_fog_set(float near_dist, float far_dist) { char_fog_set(near_dist, far_dist); }
void tables_levels_cb_char_fog_disable() { char_fog_disable(); }
void tables_levels_cb_snd_set_eax_environment(const char *name) { snd_set_eax_environment(name); }
#endif
void tables_levels_cb_file_make_path(int path_id, const char *name, char *out) { file_make_path(path_id, name, out); }
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int tables_levels_cb_eax_load_props(const char *path) { return eax_load_props(path); }
void tables_levels_cb_exp_level_reverb(const char *name)
{
#ifdef FIXED_BUILD
    exp_level_reverb(name);
#else
    (void)name;
#endif
}
void tables_levels_cb_level_create_world_effects() { level_create_world_effects(); }
void tables_levels_cb_script_parse_navpoints(TextFile *tf) { script_parse_navpoints(tf); }
void tables_levels_cb_script_parse_objects(TextFile *tf, bool level) { script_parse_objects(tf, level); }
void tables_levels_cb_str_copy_append_32(char *out, const char *base, const char *suffix) { str_copy_append_32(out, base, suffix); }
#endif
int tables_levels_cb_num_lobjs() { return num_lobjs; }
lobj *tables_levels_cb_lobjs() { return lobjs; }
int tables_levels_cb_num_doors() { return num_doors; }
door_info *tables_levels_cb_doors() { return doors; }
#ifndef RUST_TABLES_LEVELS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
door_info *tables_levels_cb_door_from_lobj(lobj *l) { return door_from_lobj(l); }
void tables_levels_cb_quat_to_matrix_b(const quaternion *q, matrix *out) { q->to_matrix_b(out); }
int tables_levels_cb_lobj_find_by_name(const char *name) { return lobj_find_by_name(name); }
lobj *tables_levels_cb_lobj_from_index(int index) { return lobj_from_index(index); }
void tables_levels_cb_sound_ref_load(sound_ref *r, bool load) { sound_ref_load(r, load); }
void tables_levels_cb_automap_labels_clear() { automap_labels_clear(); }
int tables_levels_cb_automap_label_alloc() { return automap_label_alloc(); }
int tables_levels_cb_cutscene_parse_visset(cutscene_entry *e, TextFile *tf) { return cutscene_parse_visset(e, tf); }
#endif
}

// ---- The module, the report -------------------------------------------------------------------------------------------
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "tables_levels", F_COUNT, fn_names, rs_tables_levels_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_TABLES_LEVELS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report(const char *when)
{
    char extra[320];
    snprintf(extra, sizeof extra, "; events: table overrun %llu, quest table full %llu, quest steps past 12 %llu, unknown item %llu, "
                                  "door without lobj %llu, cutscene ReadLine failed %llu",
             rs_tables_levels_counters[9], rs_tables_levels_counters[10], rs_tables_levels_counters[11],
             rs_tables_levels_counters[12], rs_tables_levels_counters[13], rs_tables_levels_counters[14]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_tables_levels_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust tables_levels: %s", check ? "check mode (--rust-check): 0 compared, 9 trace-only" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_tables_levels_level_loaded() {}

#ifndef RUST_TABLES_LEVELS_CHECK
// ---- --rust: the public names forward to the Rust ----------------------------------------------------------------------
void level_script_read_town_characters(const char *script_name, bool *is_town, int *num_characters, int *num_models)
{
    rs_tables_levels_level_script_read_town_characters(script_name, is_town, num_characters, num_models);
}
void events_parse_table() { rs_tables_levels_events_parse_table(); }
void level_parse_automap_table() { rs_tables_levels_level_parse_automap_table(); }
void script_filenames_parse_table() { rs_tables_levels_script_filenames_parse_table(); }
void level_items_parse_table() { rs_tables_levels_level_items_parse_table(); }
void level_parse_table() { rs_tables_levels_level_parse_table(); }
int level_script_parse_table() { return rs_tables_levels_level_script_parse_table(); }
void cutscene_parse_table() { rs_tables_levels_cutscene_parse_table(); }
void automap_labels_parse_table() { rs_tables_levels_automap_labels_parse_table(); }
#else
// ---- --rust-check: the C++ alone (a parser cannot run twice) ----------------------------------------------------------
void level_script_read_town_characters(const char *script_name, bool *is_town, int *num_characters, int *num_models)
{
    RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_READ_TOWN_CHARACTERS,
                  cpp_level_script_read_town_characters(script_name, is_town, num_characters, num_models));
}
void events_parse_table() { RG_TRACE_ONLY(&M, F_EVENTS_PARSE_TABLE, cpp_events_parse_table()); }
void level_parse_automap_table() { RG_TRACE_ONLY(&M, F_LEVEL_PARSE_AUTOMAP_TABLE, cpp_level_parse_automap_table()); }
void script_filenames_parse_table() { RG_TRACE_ONLY(&M, F_SCRIPT_FILENAMES_PARSE_TABLE, cpp_script_filenames_parse_table()); }
void level_items_parse_table() { RG_TRACE_ONLY(&M, F_LEVEL_ITEMS_PARSE_TABLE, cpp_level_items_parse_table()); }
void level_parse_table() { RG_TRACE_ONLY(&M, F_LEVEL_PARSE_TABLE, cpp_level_parse_table()); }
int level_script_parse_table() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_PARSE_TABLE, cpp_level_script_parse_table()); }
void cutscene_parse_table() { RG_TRACE_ONLY(&M, F_CUTSCENE_PARSE_TABLE, cpp_cutscene_parse_table()); }
void automap_labels_parse_table() { RG_TRACE_ONLY(&M, F_AUTOMAP_LABELS_PARSE_TABLE, cpp_automap_labels_parse_table()); }
#endif

#endif // RUST_TABLES_LEVELS
