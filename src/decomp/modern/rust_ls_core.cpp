// The Rust port, round 6 (docs/future/rust-port.md, src/rust/notes/ls_core.md, 2026-12-16): the glue of the module
// ls_core (game/level_scripts.cpp, the level-script machinery part 1) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_LS_CORE. Not original code.
//
// --rust (RUST_LS_CORE): each of the unit's 113 ported public names (80 savegame members, 33 free functions) forwards
// to the Rust export rs_ls_core_<name> (src/rust/pathfinding/src/ls_core.rs); the C++ bodies, renamed cpp_<name> in
// the unit (the members to savegame_lsc_cpp, engine/rust/ls_core_rust.h), are linked but not called. The Rust's call
// counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1), with three event counters.
//
// --rust-check (RUST_LS_CORE_CHECK as well):
//   - the compared functions run both sides, the Rust first, and compare the result and every byte the function can
//     write: the savegame object and the buffer ranges it touches (a level's block, a level's conversation blocks, a
//     section), the outputs through pointers, this unit's globals. Their callees outside the unit only read (the name
//     CRC, the characters' and objects' getters, the item and label tables). Only the outermost entry compares (the
//     depth guard); the C++ bodies' calls of the public names then run the C++ alone. name_hash_nocase, the hottest,
//     is compared on its first 2,000 calls and then on one call in 64 (the others run the C++ alone).
//   - the trace-only functions run the C++ only: they print (printf to stdout), change the world (characters,
//     objects, containers, doors, the party, the camera, the console, the quest journal message, the level hooks),
//     or read and write the save file through the C++ File code. Their test is the frame-by-frame state trace of the
//     --rust build against plain (docs/future/repeatable-runs.md, [Debug] StateTraceScripts=1), the save-byte pilot
//     of round 6, and tools/rust-ls_core-difftest.mjs.
#if defined(RUST_LS_CORE) && !defined(RUST_LS_CORE_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_core.rs has the callbacks

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <ctype.h>
#include "vsdk/os/console.h"
#include "vsdk/os/crc32.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character_instance.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/automap.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_saveload.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/rust/ls_core_rust.h"
// The compared writers snapshot whole sections (LENT, the thumbnail) and init_buffer / clear_buffer the buffer.
#define RG_SNAP_BYTES (SAVEGAME_BUFFER_SIZE + 0x4000)
// init_conversation_slot adds a range per speaker and per topic of the conversation.
#define RG_SNAP_RANGES 2048
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_PREPARSE_SCRIPTS, F_REPORT_SIZES, F_REPORT_READ_SIZES, F_WRITE_PARTY_STATE, F_READ_PARTY_STATE,
    F_WRITE_CHARACTER, F_READ_CHARACTER, F_WRITE_GROUPS, F_READ_GROUPS, F_INIT_BUFFER, F_DATA_OFFSET,
    F_GET_VISIT_COUNT, F_SET_VISIT_COUNT, F_INC_VISIT_COUNT, F_GET_FLAG, F_SET_FLAG, F_REFRESH_OBJECT_FLAGS,
    F_REFRESH_CHARACTER_FLAGS, F_GET_BIT, F_SET_BIT, F_GET_INT, F_SET_INT, F_GET_FLOAT, F_SET_FLOAT,
    F_FIND_FLAG_LEVEL, F_INIT_CONVERSATION_SLOT, F_HAS_CONVERSATION_DATA, F_GET_SPEAKER_BIT, F_SET_SPEAKER_BIT,
    F_GET_TOPIC_BIT, F_SET_TOPIC_BIT, F_GET_QUEST_BIT, F_SET_QUEST_BIT, F_QUEST_EVALUATE, F_LEVEL_ITEM_ADD,
    F_LEVEL_ITEM_REMOVE, F_LEVEL_ITEM_HAS, F_TWO_STAGE_SET, F_TWO_STAGE_GET, F_AUTOMAP_LABEL_ADD,
    F_AUTOMAP_LABEL_REMOVE, F_AUTOMAP_LABELS_RESET_LEVEL, F_AUTOMAP_LABEL_COUNT, F_HOT_BUTTONS_CLEAR_MEMBER,
    F_HOT_BUTTON_CLEAR, F_HOT_BUTTON_SET, F_HOT_BUTTON_GET, F_CLEAR_BUFFER, F_LAYOUT_HEADER, F_LAYOUT_THUMBNAIL,
    F_LAYOUT_LEVEL_DATA, F_LAYOUT_CONVERSATION, F_LAYOUT_ITEMS, F_LAYOUT_INVENTORY, F_LAYOUT_LIVING, F_LAYOUT_CAMERA,
    F_LAYOUT_ITEM_OBJECTS, F_LAYOUT_QUEST_FLAGS, F_LAYOUT_LEVEL_ITEMS, F_LAYOUT_TWO_STAGE, F_LAYOUT_AUTOMAP_LABELS,
    F_LAYOUT_HOT_BUTTONS, F_WRITE_HEADER, F_WRITE_THUMBNAIL, F_WRITE_ITEMS, F_WRITE_INVENTORY, F_WRITE_LIVING,
    F_WRITE_CAMERA, F_WRITE_ITEM_OBJECTS, F_CHUNK_STUB, F_READ_HEADER, F_READ_ITEMS, F_READ_INVENTORY, F_READ_LIVING,
    F_READ_CAMERA, F_READ_ITEM_OBJECTS, F_READ_LEVEL_ITEMS, F_READ_TWO_STAGE, F_READ_AUTOMAP_LABELS,
    F_SET_PENDING_LOAD, F_PENDING_LOAD_LENGTH, F_LOAD_PENDING, F_EVENT_FLAG_CLEAR, F_GAME_STAGE_SET,
    F_GAME_STAGE_GET, F_LOCATION_ALLOWED, F_CMD_GAMESTAGE, F_CMD_SAVEGAME, F_CMD_LOADGAME, F_LEVEL_SCRIPT_SELECT,
    F_LEVEL_SCRIPT_LOAD_STEPS, F_LEVEL_ADD_NAVPOINT, F_NAVPOINTS_RESET, F_SCRIPT_OBJECT_SUSPEND,
    F_SCRIPT_OBJECT_RESUME_INDEX, F_CONVERSATION_EXECUTE_ACTION, F_LEVEL_SCRIPT_USE, F_CMD_DOOR_OPEN,
    F_FLAG_HASH_KNOWN, F_INT_HASH_KNOWN, F_NAME_HASH_NOCASE, F_QUEST_FIND_BY_NAME, F_QUEST_JOURNAL_SET_ENTRY,
    F_QUEST_GET_CURRENT_STEP, F_LEVEL_SCRIPT_FIND, F_LEVEL_SCRIPT_FIND_INDEX, F_LEVEL_TABLE_FIND_ID,
    F_LEVEL_FORMAT_DISPLAY_NAME, F_LEVEL_TABLE_DISPLAY_NAME, F_AMBIENT_PAUSE_ALL, F_AMBIENT_UNPAUSE_ALL,
    F_CMD_DOOR_CLOSE, F_CMD_DOOR_TOGGLE, F_COUNT
};
static_assert(F_COUNT == RS_LS_CORE_FUNCS, "rust_ls_core: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_Preparse_scripts", "savegame::report_sizes", "savegame::report_read_sizes", "savegame::write_party_state",
    "savegame::read_party_state", "savegame::write_character", "savegame::read_character", "savegame::write_groups",
    "savegame::read_groups", "savegame::init_buffer", "savegame::data_offset", "savegame::get_visit_count",
    "savegame::set_visit_count", "savegame::inc_visit_count", "savegame::get_flag", "savegame::set_flag",
    "savegame_refresh_object_flags", "savegame_refresh_character_flags", "savegame::get_bit", "savegame::set_bit",
    "savegame::get_int", "savegame::set_int", "savegame::get_float", "savegame::set_float",
    "savegame::find_flag_level", "savegame::init_conversation_slot", "savegame::has_conversation_data",
    "savegame::get_speaker_bit", "savegame::set_speaker_bit", "savegame::get_topic_bit", "savegame::set_topic_bit",
    "savegame::get_quest_bit", "savegame::set_quest_bit", "savegame::quest_evaluate", "savegame::level_item_add",
    "savegame::level_item_remove", "savegame::level_item_has", "savegame::two_stage_set", "savegame::two_stage_get",
    "savegame::automap_label_add", "savegame::automap_label_remove", "savegame::automap_labels_reset_level",
    "savegame::automap_label_count", "savegame::hot_buttons_clear_member", "savegame::hot_button_clear",
    "savegame::hot_button_set", "savegame::hot_button_get", "savegame::clear_buffer", "savegame::layout_header",
    "savegame::layout_thumbnail", "savegame::layout_level_data", "savegame::layout_conversation",
    "savegame::layout_items", "savegame::layout_inventory", "savegame::layout_living", "savegame::layout_camera",
    "savegame::layout_item_objects", "savegame::layout_quest_flags", "savegame::layout_level_items",
    "savegame::layout_two_stage", "savegame::layout_automap_labels", "savegame::layout_hot_buttons",
    "savegame::write_header", "savegame::write_thumbnail", "savegame::write_items", "savegame::write_inventory",
    "savegame::write_living", "savegame::write_camera", "savegame::write_item_objects", "savegame::chunk_stub",
    "savegame::read_header", "savegame::read_items", "savegame::read_inventory", "savegame::read_living",
    "savegame::read_camera", "savegame::read_item_objects", "savegame::read_level_items", "savegame::read_two_stage",
    "savegame::read_automap_labels", "savegame::set_pending_load", "savegame::pending_load_length",
    "savegame::load_pending", "level_script_event_flag_clear", "game_stage_set", "game_stage_get",
    "savegame_location_allowed", "cmd_gamestage", "cmd_savegame", "cmd_loadgame", "level_script_select",
    "level_script_load_steps", "level_add_navpoint", "navpoints_reset", "script_object_suspend",
    "script_object_resume_index", "conversation_execute_action", "level_script_use", "cmd_door_open",
    "level_script_flag_hash_known", "level_script_int_hash_known", "name_hash_nocase", "quest_find_by_name",
    "quest_journal_set_entry", "quest_get_current_step", "level_script_find", "level_script_find_index",
    "level_table_find_id", "level_format_display_name", "level_table_display_name", "level_ambient_pause_all",
    "level_ambient_unpause_all", "cmd_door_close", "cmd_door_toggle",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,   //  0-29
    1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1,   // 30-59
    1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 0,   // 60-89
    1, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0,                        // 90-112
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ls_core", F_COUNT, fn_names, rs_ls_core_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_LS_CORE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit()
{
    char extra[160];
    snprintf(extra, sizeof extra, "; events: long names %llu, long two-stage names %llu, unknown doors %llu",
             rs_ls_core_counters[113], rs_ls_core_counters[114], rs_ls_core_counters[115]);
    rg_report(&M, &fmt, check, "at exit", extra);
}
void rust_ls_core_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust ls_core: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2) {
        char extra[160];
        snprintf(extra, sizeof extra, "; events: long names %llu, long two-stage names %llu, unknown doors %llu",
                 rs_ls_core_counters[113], rs_ls_core_counters[114], rs_ls_core_counters[115]);
        rg_report(&M, &fmt, check, "5 s", extra);
    }
}
void rust_ls_core_level_loaded() {}

// ---- The Rust exports ------------------------------------------------------------------------------------------------
typedef savegame SG;
extern "C" {
void rs_ls_core_cmd_preparse_scripts();
void rs_ls_core_report_sizes(SG *s, int *off);
int rs_ls_core_report_read_sizes(SG *s, int *off);
void rs_ls_core_write_party_state(SG *s, int *off);
void rs_ls_core_read_party_state(SG *s, int *off, savegame_party_state *out);
int rs_ls_core_write_character(SG *s, Character *c, int *off);
int rs_ls_core_read_character(SG *s, int *off);
void rs_ls_core_write_groups(SG *s, int *off);
int rs_ls_core_read_groups(SG *s, int *off);
void rs_ls_core_init_buffer(SG *s, ubyte *buf, int size);
int rs_ls_core_data_offset(SG *s, int level, int type, int index);
int rs_ls_core_get_visit_count(SG *s, int level);
void rs_ls_core_set_visit_count(SG *s, int level, int n);
void rs_ls_core_inc_visit_count(SG *s, int level);
int rs_ls_core_get_flag(SG *s, int level, const char *name);
void rs_ls_core_set_flag(SG *s, int level, const char *name, bool value);
void rs_ls_core_refresh_object_flags();
void rs_ls_core_refresh_character_flags();
int rs_ls_core_get_bit(SG *s, int level, int index);
void rs_ls_core_set_bit(SG *s, int level, int index, bool value);
int rs_ls_core_get_int(SG *s, int level, const char *name);
void rs_ls_core_set_int(SG *s, int level, const char *name, int value);
float rs_ls_core_get_float(SG *s, int level, const char *name);
void rs_ls_core_set_float(SG *s, int level, const char *name, float value);
int rs_ls_core_find_flag_level(SG *s, unsigned int hash);
void rs_ls_core_init_conversation_slot(SG *s, int level, int slot, conversation_speaker *sp);
bool rs_ls_core_has_conversation_data(SG *s, int level, int slot);
int rs_ls_core_get_speaker_bit(SG *s, int level, int slot, const char *speaker, int kind);
void rs_ls_core_set_speaker_bit(SG *s, int level, int slot, const char *speaker, int kind, bool v, bool p);
int rs_ls_core_get_topic_bit(SG *s, int level, int slot, const char *speaker, const char *topic, int kind);
void rs_ls_core_set_topic_bit(SG *s, int level, int slot, const char *speaker, const char *topic, int kind, bool v, bool p);
int rs_ls_core_get_quest_bit(SG *s, int q);
void rs_ls_core_set_quest_bit(SG *s, int q, bool v);
void rs_ls_core_quest_evaluate(SG *s, unsigned int h);
int rs_ls_core_level_item_add(SG *s, const char *name);
int rs_ls_core_level_item_remove(SG *s, const char *name);
int rs_ls_core_level_item_has(SG *s, const char *name);
void rs_ls_core_two_stage_set(SG *s, bool open, bool locked, lobj *obj);
void rs_ls_core_two_stage_get(SG *s, bool *open, bool *locked, lobj *obj);
void rs_ls_core_automap_label_add(SG *s, int level, int script, automap_label *l);
void rs_ls_core_automap_label_remove(SG *s, int level, int script, automap_label *l);
void rs_ls_core_automap_labels_reset_level(SG *s, int level, int script);
int rs_ls_core_automap_label_count(SG *s);
void rs_ls_core_hot_buttons_clear_member(SG *s, int member);
void rs_ls_core_hot_button_clear(SG *s, int member, int slot);
void rs_ls_core_hot_button_set(SG *s, int kind, int id, int member, int slot);
bool rs_ls_core_hot_button_get(SG *s, int *kind, int *id, int member, int slot);
void rs_ls_core_clear_buffer(SG *s);
void rs_ls_core_layout_header(SG *s);
void rs_ls_core_layout_thumbnail(SG *s);
void rs_ls_core_layout_level_data(SG *s);
void rs_ls_core_layout_conversation(SG *s);
void rs_ls_core_layout_items(SG *s);
void rs_ls_core_layout_inventory(SG *s);
void rs_ls_core_layout_living(SG *s);
void rs_ls_core_layout_camera(SG *s);
void rs_ls_core_layout_item_objects(SG *s);
void rs_ls_core_layout_quest_flags(SG *s);
void rs_ls_core_layout_level_items(SG *s);
void rs_ls_core_layout_two_stage(SG *s);
void rs_ls_core_layout_automap_labels(SG *s);
void rs_ls_core_layout_hot_buttons(SG *s);
int rs_ls_core_write_header(SG *s, const char *description);
int rs_ls_core_write_thumbnail(SG *s);
int rs_ls_core_write_items(SG *s);
int rs_ls_core_write_inventory(SG *s);
int rs_ls_core_write_living(SG *s);
int rs_ls_core_write_camera(SG *s);
int rs_ls_core_write_item_objects(SG *s);
int rs_ls_core_chunk_stub(SG *s);
int rs_ls_core_read_header(SG *s, char *ln, char *sn, int *unk, float *t, char *desc, int *version);
int rs_ls_core_read_items(SG *s);
int rs_ls_core_read_inventory(SG *s);
int rs_ls_core_read_living(SG *s);
int rs_ls_core_read_camera(SG *s);
int rs_ls_core_read_item_objects(SG *s);
int rs_ls_core_read_level_items(SG *s);
int rs_ls_core_read_two_stage(SG *s);
int rs_ls_core_read_automap_labels(SG *s);
void rs_ls_core_set_pending_load(SG *s, const char *filename, int slot);
int rs_ls_core_pending_load_length(SG *s);
int rs_ls_core_load_pending(SG *s);
void rs_ls_core_level_script_event_flag_clear();
void rs_ls_core_game_stage_set(int stage);
int rs_ls_core_game_stage_get();
int rs_ls_core_savegame_location_allowed();
void rs_ls_core_cmd_gamestage();
void rs_ls_core_cmd_savegame();
void rs_ls_core_cmd_loadgame();
void rs_ls_core_level_script_select();
int rs_ls_core_level_script_load_steps(const char *level_file);
bool rs_ls_core_level_add_navpoint(s3d_navpoint *np);
void rs_ls_core_navpoints_reset();
void rs_ls_core_script_object_suspend(int index);
void rs_ls_core_script_object_resume_index(int index);
void rs_ls_core_conversation_execute_action(dialogue_action *a);
char rs_ls_core_level_script_use(const char *name);
void rs_ls_core_cmd_door_open();
int rs_ls_core_level_script_flag_hash_known(unsigned int hash);
int rs_ls_core_level_script_int_hash_known(unsigned int hash);
int rs_ls_core_name_hash_nocase(const char *name);
int rs_ls_core_quest_find_by_name(const char *name);
void rs_ls_core_quest_journal_set_entry(int quest, int value);
int rs_ls_core_quest_get_current_step(int quest);
int rs_ls_core_level_script_find(const char *level_name);
int rs_ls_core_level_script_find_index(int level, const char *script_name);
int rs_ls_core_level_table_find_id(int level);
void rs_ls_core_level_format_display_name(char *out, int level);
char *rs_ls_core_level_table_display_name(int level);
void rs_ls_core_level_ambient_pause_all();
void rs_ls_core_level_ambient_unpause_all();
void rs_ls_core_cmd_door_close();
void rs_ls_core_cmd_door_toggle();
}

// ---- The shims (the Rust's calls out of the unit) ----------------------------------------------------------------------
extern "C" {
// CRT and output
unsigned rs_ls_core_cb_crc32(const char *buf, int len)
{
    Crc32 crc;
    crc.init();
    return crc.update(buf, len);
}
int rs_ls_core_cb_tolower(int c) { return tolower(c); }
int rs_ls_core_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
void rs_ls_core_cb_printf(const char *f) { printf("%s", f); }
void rs_ls_core_cb_printf_i(const char *f, int v) { printf(f, v); }
void rs_ls_core_cb_printf_u(const char *f, unsigned v) { printf(f, v); }
void rs_ls_core_cb_printf_ii(const char *f, int a, int b) { printf(f, a, b); }
void rs_ls_core_cb_printf_si(const char *f, const char *s, int v) { printf(f, s, v); }
void rs_ls_core_cb_printf_set_bit(int index, int byte, int level, const char *name, int size)
{
    printf("bit_flag = %u, byte_number = %d, data_pointers[%d(%s)].size = %d\n", index, byte, level, name, size);
}
int rs_ls_core_cb_sprintf_s(char *b, const char *f, const char *s) { return sprintf(b, f, s); }
int rs_ls_core_cb_sprintf_i(char *b, const char *f, int v) { return sprintf(b, f, v); }
int rs_ls_core_cb_sprintf_si(char *b, const char *f, const char *s, int v) { return sprintf(b, f, s, v); }
int rs_ls_core_cb_sprintf_ss(char *b, const char *f, const char *x, const char *y) { return sprintf(b, f, x, y); }
int rs_ls_core_cb_sprintf_us(char *b, const char *f, unsigned v, const char *s) { return sprintf(b, f, v, s); }
char *rs_ls_core_cb_string_buffer() { return string_buffer; }
const char *rs_ls_core_cb_xstr(int id)
{
    switch (id) {
    case 352: return XSTR("Unknown", 352);
    case 469: return XSTR("<%s gained %d XP>", 469);
    case 470: return XSTR("<party gained %d XP>", 470);
    case 471: return XSTR("<%s gained %d skill points>", 471);
    case 472: return XSTR("<party received %d gold>", 472);
    case 473: return XSTR("<party paid %d gold>", 473);
    case 474: return XSTR("<gained item: \"%s\">", 474);
    case 475: return XSTR("<lost item: \"%s\">", 475);
    default: return XSTR("Quest Journal Updated", 476);
    }
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *rs_ls_core_cb_localize(char **slot) { return localize_string_or_invalid(slot); }
#endif
// console
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_process_command(int t) { process_command(t); }
void rs_ls_core_cb_print_to_console(const char *s) { print_to_console(s, 0); }
#endif
// level globals
char *rs_ls_core_cb_level_filename() { return level_filename; }
char *rs_ls_core_cb_level_script_name() { return level_script_name; }
// characters
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *rs_ls_core_cb_char_get_name(Character *c) { return c->get_name(); }
#endif
const char *rs_ls_core_cb_char_name_field(Character *c) { return c->name; }
int rs_ls_core_cb_char_type(Character *c) { return c->type; }
unsigned rs_ls_core_cb_char_flags(Character *c) { return c->flags; }
unsigned rs_ls_core_cb_char_obj_flags(Character *c) { return c->obj_flags; }
int rs_ls_core_cb_char_species(Character *c) { return c->info->species; }
int rs_ls_core_cb_char_handle(Character *c) { return c->handle; }
int rs_ls_core_cb_char_level(Character *c) { return c->level; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_char_save_state(Character *c, ubyte *buf) { return c->save_state(buf); }
int rs_ls_core_cb_char_load_state(Character *c, ubyte *buf) { return c->load_state(buf); }
int rs_ls_core_cb_character_save_state_size() { return character_save_state_size(); }
void rs_ls_core_cb_char_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
void rs_ls_core_cb_char_set_name(Character *c, const char *n) { c->set_name(n); }
void rs_ls_core_cb_char_ai_reset(Character *c) { c->ai.reset(); }
bool rs_ls_core_cb_char_ai_is_mode(Character *c, int mode) { return c->ai.is_mode(mode, -1); }
#endif
int rs_ls_core_cb_char_ai_target(Character *c) { return c->ai.target; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_char_add_xp(Character *c, int xp) { c->add_xp(xp, 0, 0); }
void rs_ls_core_cb_char_ai_goals_clear(Character *c) { c->ai.goals_clear(); }
void rs_ls_core_cb_char_ai_go_idle(Character *c) { c->ai.go_idle(); }
void *rs_ls_core_cb_char_get_current_move(Character *c) { return (void *)c->get_current_move(); }
void rs_ls_core_cb_char_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }
#endif
Character *rs_ls_core_cb_living_first(int list) { return list ? living_list_inactive.live_next : living_list.live_next; }
Character *rs_ls_core_cb_living_end(int list) { return list ? &living_list_inactive : &living_list; }
Character *rs_ls_core_cb_char_live_next(Character *c) { return c->live_next; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *rs_ls_core_cb_living_from_handle(int h) { return living_from_handle(h); }
#endif
Character *rs_ls_core_cb_living_create(int kind, int ci, int a8)
{
    return living_entity_create(kind, ci, &vector3_zero, &identity_matrix, 1, 0, 0, a8, 0);
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_charinfo_find_by_species(int s) { return charinfo_find_by_species(s); }
#endif
const char *rs_ls_core_cb_charinfo_name(int ci) { return char_infos[ci].name; }
// players
Player *rs_ls_core_cb_player_first(int list) { return list ? player_list_other.next : party_list.next; }
Player *rs_ls_core_cb_player_end(int list) { return list ? &player_list_other : &party_list; }
Player *rs_ls_core_cb_player_next(Player *p) { return p->next; }
int rs_ls_core_cb_player_handle(Player *p) { return p->handle; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Player *rs_ls_core_cb_player_from_handle(int h) { return player_from_handle(h); }
Player *rs_ls_core_cb_player_alloc_slot() { return player_alloc_slot(); }
void rs_ls_core_cb_player_init_from_character(Player *p, Character *c) { p->init_from_character(c); }
#endif
float rs_ls_core_cb_player_lent_max_hp(Player *p) { return p->lent_max_hp; }
void rs_ls_core_cb_player_set_lent_max_hp(Player *p, float v) { p->lent_max_hp = v; }
int rs_ls_core_cb_player_skill_points(Player *p) { return p->skill_points; }
void rs_ls_core_cb_player_set_skill_points(Player *p, int v) { p->skill_points = v; }
void rs_ls_core_cb_player_set_skill_cap(Player *p, int level) { p->skill_cap = (int)xp_level_skill_cap(level); }
void rs_ls_core_cb_party_remove_member(const char *name) { party_remove_member(name); }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_party_sort_by_species() { party_sort_by_species(); }
void rs_ls_core_cb_party_set_leader(Player *p) { party_set_leader(p); }
#endif
void rs_ls_core_cb_party_toggle_hold() { party_toggle_hold(); }
void rs_ls_core_cb_party_member_join(const char *name) { party_member_join(name, 1, 0, 1, -1); }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_party_set_level(int level) { party_set_level(level); }
void rs_ls_core_cb_party_acquire_item(const char *name) { script_party_acquire_item(name, 1); }
#endif
int rs_ls_core_cb_party_count_item_type(int t) { return party_count_item_by_name(item_types[t].name); }
// AI groups
ai_group *rs_ls_core_cb_group(int k, int *count, int *leader, unsigned *flags)
{
    ai_group *g = &ai_groups[k];
    *count = g->count;
    *leader = g->leader;
    *flags = g->flags;
    return g;
}
int rs_ls_core_cb_group_member(int k, int i) { return ai_groups[k].members[i]; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
ai_group *rs_ls_core_cb_group_create(Character *c) { return ai_group_create(c); }
void rs_ls_core_cb_group_add_member(ai_group *g, Character *c) { ai_group_add_member(g, c); }
#endif
void rs_ls_core_cb_group_set_flags(ai_group *g, unsigned flags)
{
    g->flags = flags;
    g->timer.SetTimeout(0);
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_groups_reset() { ai_groups_reset(); }
#endif
// objects, items, containers
obj *rs_ls_core_cb_obj_first() { return obj_active_list.next; }
obj *rs_ls_core_cb_obj_end() { return &obj_active_list; }
obj *rs_ls_core_cb_obj_next(obj *o) { return o->next; }
int rs_ls_core_cb_obj_type(obj *o) { return o->type; }
int rs_ls_core_cb_item_level_item(item_obj *it) { return it->level_item; }
container *rs_ls_core_cb_item_in_container(item_obj *it) { return it->in_container; }
void rs_ls_core_cb_item_set_active(item_obj *it, bool on)
{
    if (on)
        it->obj_flags |= 1;
    else
        it->obj_flags &= ~1;
}
void rs_ls_core_cb_container_set_active(container *c, bool on)
{
    if (on)
        c->obj_flags |= 1;
    else
        c->obj_flags &= ~1;
}
bool rs_ls_core_cb_item_is_gold(item_obj *it) { return it->is_gold(); }
void rs_ls_core_cb_item_pos(item_obj *it, float *out)
{
    out[0] = it->pos.x;
    out[1] = it->pos.y;
    out[2] = it->pos.z;
}
int rs_ls_core_cb_item_count(item_obj *it) { return it->count; }
int rs_ls_core_cb_item_type_index(item_obj *it) { return (int)(it->item->type - item_types); }
void rs_ls_core_cb_item_deinit(item_obj *it) { it->deinit(); }
const char *rs_ls_core_cb_level_item_flag(int i, int *level)
{
    *level = level_items[i].flag_level;
    return level_items[i].flag;
}
const char *rs_ls_core_cb_level_item_name(int i) { return level_items[i].name; }
container *rs_ls_core_cb_container(int ci) { return &containers[ci]; }
int rs_ls_core_cb_cont_type(container *c) { return c->type; }
int rs_ls_core_cb_cont_num_items(container *c) { return c->num_items; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
item_obj *rs_ls_core_cb_cont_get_item(container *c, int i) { return c->get_item(i); }
void rs_ls_core_cb_cont_remove_item(container *c, item_obj *it) { c->remove_item(it); }
void rs_ls_core_cb_cont_add_item(container *c, item_obj *it) { c->add_item(it); }
#endif
void rs_ls_core_cb_cont_deinit(container *c) { c->deinit(); }
void rs_ls_core_cb_cont_pos(container *c, float *out)
{
    out[0] = c->pos.x;
    out[1] = c->pos.y;
    out[2] = c->pos.z;
}
float rs_ls_core_cb_cont_lock(container *c) { return c->lock; }
void rs_ls_core_cb_cont_set_lock(container *c, float v) { c->lock = v; }
container *rs_ls_core_cb_container_create(const float *p)
{
    vector3 pos;
    pos.x = p[0];
    pos.y = p[1];
    pos.z = p[2];
    return container_obj_create(&pos, 0);
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
item_info *rs_ls_core_cb_item_create(int t) { return item_create(t); }
item_info *rs_ls_core_cb_item_create_by_name(const char *n) { return item_create_by_name(n); }
#endif
item_obj *rs_ls_core_cb_item_obj_spawn(item_info *item, const float *p, int num)
{
    // read_item_objects' orient: the matrix of the three unit axes.
    matrix orient(vector3(1.0f, 0.0f, 0.0f), vector3(0.0f, 1.0f, 0.0f), vector3(0.0f, 0.0f, 1.0f));
    vector3 pos;
    pos.x = p[0];
    pos.y = p[1];
    pos.z = p[2];
    return item_obj_spawn(item, &pos, &orient, num, -1, -1);
}
int rs_ls_core_cb_num_item_types() { return num_item_types; }
const char *rs_ls_core_cb_item_type_name(int i) { return item_types[i].name; }
unsigned rs_ls_core_cb_item_type_flags(int i) { return item_types[i].flags; }
void rs_ls_core_cb_item_type_set_flag0(int i, bool on)
{
    if (on)
        item_types[i].flags |= 1;
    else
        item_types[i].flags &= ~1;
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_item_type_find_by_hash(unsigned h) { return item_type_find_by_hash(h); }
#endif
void rs_ls_core_cb_item_display_name(char *buf, int t) { item_get_display_name(buf, &item_types[t]); }
const char *rs_ls_core_cb_inv_item(int i, int *count, int *charges)
{
    *count = party_inventory[i].count;
    *charges = party_inventory[i].item->charges;
    return party_inventory[i].item->type->name;
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_inv_clear() { party_inventory_clear(); }
void rs_ls_core_cb_inv_add_type(int t, int count, int charges) { party_inventory_add_type(t, count, charges, 1); }
#endif
int rs_ls_core_cb_inv_find_type(int t) { return party_inventory_find_type(&item_types[t]); }
int rs_ls_core_cb_inv_slot_count(int slot) { return party_inventory[slot].count; }
void rs_ls_core_cb_inv_slot_set_count(int slot, int v) { party_inventory[slot].count = v; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_inv_remove(int slot) { party_inventory_remove(slot, 1, 1); }
#endif
// camera
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_cam_get_state(uint *st) { game_camera.get_state(st); }
void rs_ls_core_cb_cam_reset_default() { game_camera.reset_default(); }
#endif
void rs_ls_core_cb_cam_restore(const uint *src, Character *target)
{
    uint state[9];
    memcpy(state, src, sizeof(state));
    game_camera.reset_default();
    game_camera.set_state(state);
    game_camera.set_target(target);
    game_camera.mode = -1;
    game_camera.set_mode(state[7]);
    game_camera.prev_mode = state[8];
    game_camera.snap_to_target(1, 1);
    if ((ubyte)~game_camera.flags & 1) {
        game_camera.set_target(target);
        game_camera.resume_follow();
        game_camera.sync_yaw_to_target();
        game_camera.snap_to_target(1, 1);
    }
}
// script objects, doors, level containers, labels, navpoints
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_script_object_find(const char *name) { return script_object_find(name); }
#endif
const char *rs_ls_core_cb_so_trigger(int so, int *level)
{
    *level = script_objects[so].trigger_level;
    return script_objects[so].trigger;
}
int rs_ls_core_cb_so_handle(int so) { return script_objects[so].handle; }
int rs_ls_core_cb_so_suspended(int so) { return script_objects[so].suspended; }
void rs_ls_core_cb_so_set_suspended(int so) { script_objects[so].suspended = 1; }
void rs_ls_core_cb_so_resume(int so) { script_object_resume(&script_objects[so]); }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_lc_find_by_hash(unsigned h) { return lc_find_by_hash(h); }
#endif
lobj *rs_ls_core_cb_lc_object(int lc) { return lc_entries[lc].object; }
void rs_ls_core_cb_lc_mark_flag(int lc) { lc_entries[lc].flags |= 1; }
const char *rs_ls_core_cb_lobj_name(lobj *o) { return o->name; }
unsigned rs_ls_core_cb_lobj_flags(lobj *o) { return o->flags; }
int rs_ls_core_cb_num_doors() { return num_doors; }
lobj *rs_ls_core_cb_door_lobj(int d) { return &lobjs[doors[d].lobj_index]; }
unsigned rs_ls_core_cb_door_state(int d) { return doors[d].state; }
void rs_ls_core_cb_door_apply_pose(int d, lobj *l, bool open)
{
    door_info *door = &doors[d];
    if (open) {
        l->pos = door->open_pos;
        door->open_orient.to_matrix_b(&l->orient);
    } else {
        l->pos = door->closed_pos;
        door->closed_orient.to_matrix_b(&l->orient);
    }
}
lobj *rs_ls_core_cb_door_find(const char *name)
{
    lobj *l = NULL;
    door_info *d;
    door_find_by_name(name, &l, &d);
    return l;
}
void rs_ls_core_cb_door_command(lobj *l, int which)
{
    if (which == 0)
        door_set_open(l, -1.0f, 1, 1);
    else if (which == 1)
        door_set_closed(l);
    else
        door_toggle_state(l, 1);
}
const char *rs_ls_core_cb_label_get(automap_label *l, float *xz, int *layer)
{
    xz[0] = l->x;
    xz[1] = l->z;
    *layer = l->layer;
    return l->text;
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_label_alloc() { return automap_label_alloc(); }
#endif
void rs_ls_core_cb_label_set(int index, float x, float z, int layer, const char *text)
{
    automap_label *l = &::automap_labels[index];
    l->x = x;
    l->type = AUTOMAP_LABEL_CUSTOM;
    l->z = z;
    l->layer = layer;
    strcpy(l->text, text);
}
navpoint *rs_ls_core_cb_navpoint_rec(int n) { return &navpoints[n]; }
const char *rs_ls_core_cb_s3dnav(s3d_navpoint *src, float *pos, float *heading)
{
    float p, b, h;
    pos[0] = src->pos.x;
    pos[1] = src->pos.y;
    pos[2] = src->pos.z;
    src->orient.extract_angles(&p, &b, &h);
    *heading = h;
    return src->name;
}
int rs_ls_core_cb_raycast(const float *r, const unsigned *flags, float *t, int *face)
{
    lobj_ray ray;
    lobj_hit hit;
    ray.start.x = r[0];
    ray.start.y = r[1];
    ray.start.z = r[2];
    ray.dir = vector3(r[3], r[4], r[5]);
    ray._unk18 = r[6];
    ray.flags = (int)flags[0];
    ray.require_flags = flags[1];
    ray.exclude_flags = flags[2];
    lobj_raycast_all(&ray, &hit);
    if (hit.num_hits != 0) {
        *t = hit.t;
        *face = hit.face;
    }
    return hit.num_hits;
}
int rs_ls_core_cb_face_layer(int face) { return lobj_from_index(face)->get_layer_n(0); }
// the rest
const void *rs_ls_core_cb_thumb_pixels() { return saveload_thumbnail_pixels; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_hud_quest_updated() { hud_show_message(XSTR("Quest Journal Updated", 476)); }
void rs_ls_core_cb_dialogue_show_line(const char *buf) { dialogue_show_line(buf, 1, 0); }
void rs_ls_core_cb_set_topic_available(const char *topic, bool on)
{
    conversation_db.set_topic_available(conversation_db.speaker->name, topic, on);
}
#endif
const char *rs_ls_core_cb_action(dialogue_action *a, int *kind, int *value, int *species, const char **flag)
{
    *kind = a->kind;
    *value = a->value;
    *species = a->species;
    *flag = a->flag;
    return a->name;
}
void rs_ls_core_cb_call_action_hook(void (*f)(dialogue_action *), dialogue_action *a) { f(a); }
char rs_ls_core_cb_call_use_hook(char (*f)(const char *), const char *name) { return f(name); }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_gameseq_state() { return gameseq_get_state(); }
void rs_ls_core_cb_file_change_ext(char *dst, const char *src, const char *ext) { file_change_ext(dst, src, ext); }
void rs_ls_core_cb_file_strip_ext(char *dst, const char *src) { file_strip_ext(dst, src); }
#endif
void rs_ls_core_cb_save_prepare()
{
    saveload_capture_thumbnail();
    conversation_db.save_state();
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_core_cb_savegame_write(const char *filename, const char *desc) { return savegame_state.write(filename, 0, desc); }
int rs_ls_core_cb_savegame_read(const char *filename, int slot) { return savegame_state.read(filename, slot); }
#endif
int rs_ls_core_cb_savegame_read_info(const char *filename, char *ln, char *sn, int *unk, float *t, char *desc)
{
    return savegame_state.read_info(filename, ln, sn, unk, t, desc, NULL);
}
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_game_change_level(const char *level, const char *script) { game_change_level(level, (void *)script); }
#endif
char *rs_ls_core_cb_effect_name_slot() { return level_effects[level_effect_count].name; }
#ifndef RUST_LS_CORE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_core_cb_create_world_effects() { level_create_world_effects(); }
void rs_ls_core_cb_level_script_reparse() { level_script_reparse(); }
#endif
void rs_ls_core_cb_set_level_music(const char *name) { level_music = music_find_by_name(name); }
const char *rs_ls_core_cb_display_name(int i, const char **text)
{
    *text = localize_string_or_invalid(level_display_names[i].text);
    return level_display_names[i].name;
}
int rs_ls_core_cb_ambient_count() { return level_ambient_count; }
void rs_ls_core_cb_ambient_pause(int i, bool pause)
{
    if (pause)
        sound_emitter_pause(level_ambients[i].emitter);
    else
        sound_emitter_unpause(level_ambients[i].emitter);
}
}   // extern "C"

#define CPP RG_CPP_REF(savegame_lsc_cpp, this)

// ---- --rust: the forwarders ------------------------------------------------------------------------------------------
#if defined(RUST_LS_CORE_CPPONLY)
// Only tools/rust-ls_core-difftest.mjs: the public names bound to the C++ bodies (the shims stay), so the C++ side of
// the test is the C++ alone.
#define TRACE(f, rs, cpp) return cpp
#elif !defined(RUST_LS_CORE_CHECK)
#define TRACE(f, rs, cpp) return rs
#define CMP_SG(f, rs, cpp) return rs
#else
// ---- --rust-check -------------------------------------------------------------------------------------------------------
static rg_snapshot snap;
#define TRACE(f, rs, cpp) RG_TRACE_ONLY(&M, f, cpp)
// Adds the ranges a call can write (besides the savegame object, always added).
static void snap_level(const savegame *s, int level)
{
    if (level >= 0 && level < SAVEGAME_NUM_LEVELS && s->levels[level].data)
        rg_snap_add(&snap, "level block", s->levels[level].data, s->levels[level].size);
}
static void snap_conv_level(const savegame *s, int level)
{
    if (level < 0 || level >= SAVEGAME_NUM_LEVELS || !s->conversation_data)
        return;
    ubyte *lo = s->conversations[level][0].data, *hi = lo;
    for (int j = 0; j < SAVEGAME_NUM_SLOTS; j++)
        if (s->conversations[level][j].data + s->conversations[level][j].size > hi)
            hi = s->conversations[level][j].data + s->conversations[level][j].size;
    if (lo && hi > lo)
        rg_snap_add(&snap, "conversation blocks", lo, hi - lo);
}
static void snap_section(const savegame_section &sec, const char *name)
{
    if (sec.data && sec.size > 0)
        rg_snap_add(&snap, name, sec.data, sec.size);
}
// One comparison: snapf adds the ranges, rs / cp run the sides, res compares their results.
template <class R, class SnapF, class RsF, class CpF>
static R cmp_call(int f, SnapF snapf, RsF rs, CpF cp)
{
    if (rg_nested(&M, f))
        return cp();
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, savegame_state);
    snapf();
    rg_snap_save(&snap);
    R r = rs();
    rg_snap_mid(&snap);
    M.cpp[f]++;
    R v = cp();
    if (memcmp(&r, &v, sizeof(R)))
        rg_note(&k, " result differs;");
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
template <class SnapF, class RsF, class CpF>
static void cmp_void(int f, SnapF snapf, RsF rs, CpF cp)
{
    if (rg_nested(&M, f)) {
        cp();
        return;
    }
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, savegame_state);
    snapf();
    rg_snap_save(&snap);
    rs();
    rg_snap_mid(&snap);
    M.cpp[f]++;
    cp();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
#define NOSNAP [&]() {}
#endif

// A compared function with a result (R) or without (V): SNAP is a statement adding the ranges.
#if defined(RUST_LS_CORE_CPPONLY)
#define CMP_R(R, f, SNAP, rs, cpp) return cpp
#define CMP_V(f, SNAP, rs, cpp) cpp
#elif !defined(RUST_LS_CORE_CHECK)
#define CMP_R(R, f, SNAP, rs, cpp) return rs
#define CMP_V(f, SNAP, rs, cpp) rs
#else
#define CMP_R(R, f, SNAP, rs, cpp) return cmp_call<R>(f, [&]() { SNAP; }, [&]() { return rs; }, [&]() { return cpp; })
#define CMP_V(f, SNAP, rs, cpp) cmp_void(f, [&]() { SNAP; }, [&]() { rs; }, [&]() { cpp; })
#endif

// ---- The public names ------------------------------------------------------------------------------------------------
void cmd_Preparse_scripts() { TRACE(F_CMD_PREPARSE_SCRIPTS, rs_ls_core_cmd_preparse_scripts(), cpp_cmd_Preparse_scripts()); }
void savegame::report_sizes(int *off) { TRACE(F_REPORT_SIZES, rs_ls_core_report_sizes(this, off), CPP->cpp_report_sizes(off)); }
int savegame::report_read_sizes(int *off)
{
    TRACE(F_REPORT_READ_SIZES, rs_ls_core_report_read_sizes(this, off), CPP->cpp_report_read_sizes(off));
}
void savegame::write_party_state(int *off)
{
    CMP_V(F_WRITE_PARTY_STATE, snap_section(living, "living"); rg_snap_add(&snap, "off", off, 4),
          rs_ls_core_write_party_state(this, off), CPP->cpp_write_party_state(off));
}
savegame_party_state savegame::read_party_state(int *off)
{
#if defined(RUST_LS_CORE_CPPONLY)
    return CPP->cpp_read_party_state(off);
#elif !defined(RUST_LS_CORE_CHECK)
    savegame_party_state ps;
    rs_ls_core_read_party_state(this, off, &ps);
    return ps;
#else
    if (rg_nested(&M, F_READ_PARTY_STATE))
        return CPP->cpp_read_party_state(off);
    rg_check k;
    rg_begin(&k, &M, F_READ_PARTY_STATE);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "off", off, 4);
    rg_snap_save(&snap);
    savegame_party_state r;
    rs_ls_core_read_party_state(this, off, &r);
    rg_snap_mid(&snap);
    M.cpp[F_READ_PARTY_STATE]++;
    savegame_party_state v = CPP->cpp_read_party_state(off);
    if (memcmp(&r, &v, sizeof r))
        rg_note(&k, " party state differs;");
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
#endif
}
int savegame::write_character(Character *c, int *off)
{
    TRACE(F_WRITE_CHARACTER, rs_ls_core_write_character(this, c, off), CPP->cpp_write_character(c, off));
}
int savegame::read_character(int *off) { TRACE(F_READ_CHARACTER, rs_ls_core_read_character(this, off), CPP->cpp_read_character(off)); }
void savegame::write_groups(int *off)
{
    CMP_V(F_WRITE_GROUPS, snap_section(living, "living"); rg_snap_add(&snap, "off", off, 4),
          rs_ls_core_write_groups(this, off), CPP->cpp_write_groups(off));
}
int savegame::read_groups(int *off) { TRACE(F_READ_GROUPS, rs_ls_core_read_groups(this, off), CPP->cpp_read_groups(off)); }
void savegame::init_buffer(ubyte *buf, int size)
{
    CMP_V(F_INIT_BUFFER, rg_snap_add(&snap, "buffer", buf, size > 0 ? size : 0),
          rs_ls_core_init_buffer(this, buf, size), CPP->cpp_init_buffer(buf, size));
}
int savegame::data_offset(int level, int type, int index)
{
    CMP_R(int, F_DATA_OFFSET, (void)0, rs_ls_core_data_offset(this, level, type, index), CPP->cpp_data_offset(level, type, index));
}
int savegame::get_visit_count(int level)
{
    CMP_R(int, F_GET_VISIT_COUNT, (void)0, rs_ls_core_get_visit_count(this, level), CPP->cpp_get_visit_count(level));
}
#define SNAP_VISITS rg_snap_add(&snap, "visit counts", visit_counts, visit_counts ? SAVEGAME_NUM_LEVELS * 4 : 0)
void savegame::set_visit_count(int level, int n)
{
    CMP_V(F_SET_VISIT_COUNT, SNAP_VISITS, rs_ls_core_set_visit_count(this, level, n), CPP->cpp_set_visit_count(level, n));
}
void savegame::inc_visit_count(int level)
{
    CMP_V(F_INC_VISIT_COUNT, SNAP_VISITS, rs_ls_core_inc_visit_count(this, level), CPP->cpp_inc_visit_count(level));
}
int savegame::get_flag(int level, const char *name)
{
    CMP_R(int, F_GET_FLAG, (void)0, rs_ls_core_get_flag(this, level, name), CPP->cpp_get_flag(level, name));
}
void savegame::set_flag(int level, const char *name, bool value)
{
    TRACE(F_SET_FLAG, rs_ls_core_set_flag(this, level, name, value), CPP->cpp_set_flag(level, name, value));
}
void savegame_refresh_object_flags()
{
    TRACE(F_REFRESH_OBJECT_FLAGS, rs_ls_core_refresh_object_flags(), cpp_savegame_refresh_object_flags());
}
void savegame_refresh_character_flags()
{
    TRACE(F_REFRESH_CHARACTER_FLAGS, rs_ls_core_refresh_character_flags(), cpp_savegame_refresh_character_flags());
}
int savegame::get_bit(int level, int index)
{
    CMP_R(int, F_GET_BIT, (void)0, rs_ls_core_get_bit(this, level, index), CPP->cpp_get_bit(level, index));
}
void savegame::set_bit(int level, int index, bool value)
{
    CMP_V(F_SET_BIT, snap_level(this, level), rs_ls_core_set_bit(this, level, index, value), CPP->cpp_set_bit(level, index, value));
}
int savegame::get_int(int level, const char *name)
{
    CMP_R(int, F_GET_INT, (void)0, rs_ls_core_get_int(this, level, name), CPP->cpp_get_int(level, name));
}
void savegame::set_int(int level, const char *name, int value)
{
    CMP_V(F_SET_INT, snap_level(this, level), rs_ls_core_set_int(this, level, name, value), CPP->cpp_set_int(level, name, value));
}
float savegame::get_float(int level, const char *name)
{
    CMP_R(float, F_GET_FLOAT, (void)0, rs_ls_core_get_float(this, level, name), CPP->cpp_get_float(level, name));
}
void savegame::set_float(int level, const char *name, float value)
{
    CMP_V(F_SET_FLOAT, snap_level(this, level), rs_ls_core_set_float(this, level, name, value), CPP->cpp_set_float(level, name, value));
}
int savegame::find_flag_level(unsigned int hash)
{
    CMP_R(int, F_FIND_FLAG_LEVEL, (void)0, rs_ls_core_find_flag_level(this, hash), CPP->cpp_find_flag_level(hash));
}
#ifdef RUST_LS_CORE_CHECK
// The speakers' and topics' records init_conversation_slot can write (their flags and the greeting).
static void snap_speakers(conversation_speaker *sp)
{
    for (; sp; sp = sp->next) {
        rg_snap_add(&snap, "speaker", sp, sizeof *sp);
        for (conversation_topic *t = sp->topics; t; t = t->next)
            rg_snap_add(&snap, "topic flags", &t->flags, sizeof t->flags);
    }
}
#endif
void savegame::init_conversation_slot(int level, int slot, conversation_speaker *sp)
{
    CMP_V(F_INIT_CONVERSATION_SLOT, snap_conv_level(this, level); snap_speakers(sp),
          rs_ls_core_init_conversation_slot(this, level, slot, sp), CPP->cpp_init_conversation_slot(level, slot, sp));
}
bool savegame::has_conversation_data(int level, int slot)
{
    CMP_R(bool, F_HAS_CONVERSATION_DATA, (void)0, rs_ls_core_has_conversation_data(this, level, slot),
          CPP->cpp_has_conversation_data(level, slot));
}
int savegame::get_speaker_bit(int level, int slot, const char *speaker, int kind)
{
    CMP_R(int, F_GET_SPEAKER_BIT, (void)0, rs_ls_core_get_speaker_bit(this, level, slot, speaker, kind),
          CPP->cpp_get_speaker_bit(level, slot, speaker, kind));
}
void savegame::set_speaker_bit(int level, int slot, const char *speaker, int kind, bool value, bool propagate)
{
    CMP_V(F_SET_SPEAKER_BIT, snap_conv_level(this, level),
          rs_ls_core_set_speaker_bit(this, level, slot, speaker, kind, value, propagate),
          CPP->cpp_set_speaker_bit(level, slot, speaker, kind, value, propagate));
}
int savegame::get_topic_bit(int level, int slot, const char *speaker, const char *topic, int kind)
{
    CMP_R(int, F_GET_TOPIC_BIT, (void)0, rs_ls_core_get_topic_bit(this, level, slot, speaker, topic, kind),
          CPP->cpp_get_topic_bit(level, slot, speaker, topic, kind));
}
void savegame::set_topic_bit(int level, int slot, const char *speaker, const char *topic, int kind, bool value,
                             bool propagate)
{
    CMP_V(F_SET_TOPIC_BIT, snap_conv_level(this, level),
          rs_ls_core_set_topic_bit(this, level, slot, speaker, topic, kind, value, propagate),
          CPP->cpp_set_topic_bit(level, slot, speaker, topic, kind, value, propagate));
}
int savegame::get_quest_bit(int quest)
{
    CMP_R(int, F_GET_QUEST_BIT, (void)0, rs_ls_core_get_quest_bit(this, quest), CPP->cpp_get_quest_bit(quest));
}
void savegame::set_quest_bit(int quest, bool value)
{
    CMP_V(F_SET_QUEST_BIT, snap_section(quest_flags, "quest flags"), rs_ls_core_set_quest_bit(this, quest, value),
          CPP->cpp_set_quest_bit(quest, value));
}
void savegame::quest_evaluate(unsigned int flag_hash)
{
    TRACE(F_QUEST_EVALUATE, rs_ls_core_quest_evaluate(this, flag_hash), CPP->cpp_quest_evaluate(flag_hash));
}
int savegame::level_item_add(const char *name)
{
    CMP_R(int, F_LEVEL_ITEM_ADD, snap_section(level_item_hashes, "level items"), rs_ls_core_level_item_add(this, name),
          CPP->cpp_level_item_add(name));
}
int savegame::level_item_remove(const char *name)
{
    CMP_R(int, F_LEVEL_ITEM_REMOVE, snap_section(level_item_hashes, "level items"), rs_ls_core_level_item_remove(this, name),
          CPP->cpp_level_item_remove(name));
}
int savegame::level_item_has(const char *name)
{
    CMP_R(int, F_LEVEL_ITEM_HAS, (void)0, rs_ls_core_level_item_has(this, name), CPP->cpp_level_item_has(name));
}
void savegame::two_stage_set(bool open, bool locked, lobj *obj)
{
    TRACE(F_TWO_STAGE_SET, rs_ls_core_two_stage_set(this, open, locked, obj), CPP->cpp_two_stage_set(open, locked, obj));
}
void savegame::two_stage_get(bool *open, bool *locked, lobj *obj)
{
    CMP_V(F_TWO_STAGE_GET, rg_snap_add(&snap, "open", open, 1); rg_snap_add(&snap, "locked", locked, 1),
          rs_ls_core_two_stage_get(this, open, locked, obj), CPP->cpp_two_stage_get(open, locked, obj));
}
void savegame::automap_label_add(int level, int script, automap_label *label)
{
    CMP_V(F_AUTOMAP_LABEL_ADD, snap_section(map_labels, "labels"), rs_ls_core_automap_label_add(this, level, script, label),
          CPP->cpp_automap_label_add(level, script, label));
}
void savegame::automap_label_remove(int level, int script, automap_label *label)
{
    CMP_V(F_AUTOMAP_LABEL_REMOVE, snap_section(map_labels, "labels"),
          rs_ls_core_automap_label_remove(this, level, script, label), CPP->cpp_automap_label_remove(level, script, label));
}
void savegame::automap_labels_reset_level(int level, int script)
{
    CMP_V(F_AUTOMAP_LABELS_RESET_LEVEL, snap_section(map_labels, "labels"),
          rs_ls_core_automap_labels_reset_level(this, level, script), CPP->cpp_automap_labels_reset_level(level, script));
}
int savegame::automap_label_count()
{
    CMP_R(int, F_AUTOMAP_LABEL_COUNT, (void)0, rs_ls_core_automap_label_count(this), CPP->cpp_automap_label_count());
}
void savegame::hot_buttons_clear_member(int member)
{
    CMP_V(F_HOT_BUTTONS_CLEAR_MEMBER, snap_section(hot_buttons, "hot buttons"), rs_ls_core_hot_buttons_clear_member(this, member),
          CPP->cpp_hot_buttons_clear_member(member));
}
void savegame::hot_button_clear(int member, int slot)
{
    CMP_V(F_HOT_BUTTON_CLEAR, snap_section(hot_buttons, "hot buttons"), rs_ls_core_hot_button_clear(this, member, slot),
          CPP->cpp_hot_button_clear(member, slot));
}
void savegame::hot_button_set(int kind, int id, int member, int slot)
{
    CMP_V(F_HOT_BUTTON_SET, snap_section(hot_buttons, "hot buttons"), rs_ls_core_hot_button_set(this, kind, id, member, slot),
          CPP->cpp_hot_button_set(kind, id, member, slot));
}
bool savegame::hot_button_get(int *kind, int *id, int member, int slot)
{
    CMP_R(bool, F_HOT_BUTTON_GET, rg_snap_add(&snap, "kind", kind, 4); rg_snap_add(&snap, "id", id, 4),
          rs_ls_core_hot_button_get(this, kind, id, member, slot), CPP->cpp_hot_button_get(kind, id, member, slot));
}
void savegame::clear_buffer()
{
    CMP_V(F_CLEAR_BUFFER, rg_snap_add(&snap, "buffer", buffer, buffer_size > 0 ? buffer_size : 0), rs_ls_core_clear_buffer(this),
          CPP->cpp_clear_buffer());
}
#define LAYOUT(name, F) \
    void savegame::name() { CMP_V(F, (void)0, rs_ls_core_##name(this), CPP->cpp_##name()); }
LAYOUT(layout_header, F_LAYOUT_HEADER)
LAYOUT(layout_thumbnail, F_LAYOUT_THUMBNAIL)
LAYOUT(layout_level_data, F_LAYOUT_LEVEL_DATA)
LAYOUT(layout_conversation, F_LAYOUT_CONVERSATION)
LAYOUT(layout_items, F_LAYOUT_ITEMS)
LAYOUT(layout_inventory, F_LAYOUT_INVENTORY)
LAYOUT(layout_living, F_LAYOUT_LIVING)
LAYOUT(layout_camera, F_LAYOUT_CAMERA)
LAYOUT(layout_item_objects, F_LAYOUT_ITEM_OBJECTS)
void savegame::layout_quest_flags() { TRACE(F_LAYOUT_QUEST_FLAGS, rs_ls_core_layout_quest_flags(this), CPP->cpp_layout_quest_flags()); }
LAYOUT(layout_level_items, F_LAYOUT_LEVEL_ITEMS)
LAYOUT(layout_two_stage, F_LAYOUT_TWO_STAGE)
LAYOUT(layout_automap_labels, F_LAYOUT_AUTOMAP_LABELS)
LAYOUT(layout_hot_buttons, F_LAYOUT_HOT_BUTTONS)
int savegame::write_header(const char *d) { TRACE(F_WRITE_HEADER, rs_ls_core_write_header(this, d), CPP->cpp_write_header(d)); }
int savegame::write_thumbnail()
{
    CMP_R(int, F_WRITE_THUMBNAIL, snap_section(thumbnail, "thumbnail"), rs_ls_core_write_thumbnail(this), CPP->cpp_write_thumbnail());
}
int savegame::write_items()
{
    CMP_R(int, F_WRITE_ITEMS, snap_section(items, "items"), rs_ls_core_write_items(this), CPP->cpp_write_items());
}
int savegame::write_inventory()
{
    CMP_R(int, F_WRITE_INVENTORY, snap_section(inventory, "inventory"), rs_ls_core_write_inventory(this), CPP->cpp_write_inventory());
}
int savegame::write_living() { TRACE(F_WRITE_LIVING, rs_ls_core_write_living(this), CPP->cpp_write_living()); }
int savegame::write_camera()
{
    CMP_R(int, F_WRITE_CAMERA, snap_section(camera, "camera"), rs_ls_core_write_camera(this), CPP->cpp_write_camera());
}
int savegame::write_item_objects()
{
    CMP_R(int, F_WRITE_ITEM_OBJECTS, snap_section(item_objects, "item objects"), rs_ls_core_write_item_objects(this),
          CPP->cpp_write_item_objects());
}
int savegame::chunk_stub() { CMP_R(int, F_CHUNK_STUB, (void)0, rs_ls_core_chunk_stub(this), CPP->cpp_chunk_stub()); }
int savegame::read_header(char *ln, char *sn, int *unk, float *t, char *desc, int *version)
{
    TRACE(F_READ_HEADER, rs_ls_core_read_header(this, ln, sn, unk, t, desc, version), CPP->cpp_read_header(ln, sn, unk, t, desc, version));
}
int savegame::read_items() { TRACE(F_READ_ITEMS, rs_ls_core_read_items(this), CPP->cpp_read_items()); }
int savegame::read_inventory() { TRACE(F_READ_INVENTORY, rs_ls_core_read_inventory(this), CPP->cpp_read_inventory()); }
int savegame::read_living() { TRACE(F_READ_LIVING, rs_ls_core_read_living(this), CPP->cpp_read_living()); }
int savegame::read_camera() { TRACE(F_READ_CAMERA, rs_ls_core_read_camera(this), CPP->cpp_read_camera()); }
int savegame::read_item_objects() { TRACE(F_READ_ITEM_OBJECTS, rs_ls_core_read_item_objects(this), CPP->cpp_read_item_objects()); }
int savegame::read_level_items() { TRACE(F_READ_LEVEL_ITEMS, rs_ls_core_read_level_items(this), CPP->cpp_read_level_items()); }
int savegame::read_two_stage() { TRACE(F_READ_TWO_STAGE, rs_ls_core_read_two_stage(this), CPP->cpp_read_two_stage()); }
int savegame::read_automap_labels()
{
    TRACE(F_READ_AUTOMAP_LABELS, rs_ls_core_read_automap_labels(this), CPP->cpp_read_automap_labels());
}
void savegame::set_pending_load(const char *filename, int slot)
{
    CMP_V(F_SET_PENDING_LOAD, (void)0, rs_ls_core_set_pending_load(this, filename, slot), CPP->cpp_set_pending_load(filename, slot));
}
int savegame::pending_load_length()
{
    CMP_R(int, F_PENDING_LOAD_LENGTH, (void)0, rs_ls_core_pending_load_length(this), CPP->cpp_pending_load_length());
}
int savegame::load_pending() { TRACE(F_LOAD_PENDING, rs_ls_core_load_pending(this), CPP->cpp_load_pending()); }
void level_script_event_flag_clear()
{
    CMP_V(F_EVENT_FLAG_CLEAR, RG_SNAP_VAR(&snap, level_script_event_active), rs_ls_core_level_script_event_flag_clear(),
          cpp_level_script_event_flag_clear());
}
void game_stage_set(int stage) { TRACE(F_GAME_STAGE_SET, rs_ls_core_game_stage_set(stage), cpp_game_stage_set(stage)); }
int game_stage_get() { CMP_R(int, F_GAME_STAGE_GET, (void)0, rs_ls_core_game_stage_get(), cpp_game_stage_get()); }
int savegame_location_allowed()
{
    CMP_R(int, F_LOCATION_ALLOWED, (void)0, rs_ls_core_savegame_location_allowed(), cpp_savegame_location_allowed());
}
void cmd_gamestage() { TRACE(F_CMD_GAMESTAGE, rs_ls_core_cmd_gamestage(), cpp_cmd_gamestage()); }
void cmd_savegame() { TRACE(F_CMD_SAVEGAME, rs_ls_core_cmd_savegame(), cpp_cmd_savegame()); }
void cmd_loadgame() { TRACE(F_CMD_LOADGAME, rs_ls_core_cmd_loadgame(), cpp_cmd_loadgame()); }
void level_script_select() { TRACE(F_LEVEL_SCRIPT_SELECT, rs_ls_core_level_script_select(), cpp_level_script_select()); }
int level_script_load_steps(const char *level_file)
{
    CMP_R(int, F_LEVEL_SCRIPT_LOAD_STEPS, (void)0, rs_ls_core_level_script_load_steps(level_file), cpp_level_script_load_steps(level_file));
}
bool level_add_navpoint(s3d_navpoint *np) { TRACE(F_LEVEL_ADD_NAVPOINT, rs_ls_core_level_add_navpoint(np), cpp_level_add_navpoint(np)); }
void navpoints_reset()
{
    CMP_V(F_NAVPOINTS_RESET, RG_SNAP_VAR(&snap, navpoint_count); RG_SNAP_VAR(&snap, level_item_count),
          rs_ls_core_navpoints_reset(), cpp_navpoints_reset());
}
void script_object_suspend(int index) { TRACE(F_SCRIPT_OBJECT_SUSPEND, rs_ls_core_script_object_suspend(index), cpp_script_object_suspend(index)); }
void script_object_resume_index(int index)
{
    TRACE(F_SCRIPT_OBJECT_RESUME_INDEX, rs_ls_core_script_object_resume_index(index), cpp_script_object_resume_index(index));
}
void conversation_execute_action(dialogue_action *a)
{
    TRACE(F_CONVERSATION_EXECUTE_ACTION, rs_ls_core_conversation_execute_action(a), cpp_conversation_execute_action(a));
}
char level_script_use(const char *name) { TRACE(F_LEVEL_SCRIPT_USE, rs_ls_core_level_script_use(name), cpp_level_script_use(name)); }
void cmd_door_open() { TRACE(F_CMD_DOOR_OPEN, rs_ls_core_cmd_door_open(), cpp_cmd_door_open()); }
int level_script_flag_hash_known(unsigned int hash)
{
    CMP_R(int, F_FLAG_HASH_KNOWN, (void)0, rs_ls_core_level_script_flag_hash_known(hash), cpp_level_script_flag_hash_known(hash));
}
int level_script_int_hash_known(unsigned int hash)
{
    CMP_R(int, F_INT_HASH_KNOWN, (void)0, rs_ls_core_level_script_int_hash_known(hash), cpp_level_script_int_hash_known(hash));
}
int name_hash_nocase(const char *name)
{
#ifdef RUST_LS_CORE_CHECK
    // Sampled: the first 2,000 calls, then one in 64; the rest run the C++ alone.
    static unsigned long long calls;
    if (!M.depth && ++calls > 2000 && calls % 64) {
        M.cpp[F_NAME_HASH_NOCASE]++;
        return cpp_name_hash_nocase(name);
    }
#endif
    CMP_R(int, F_NAME_HASH_NOCASE, (void)0, rs_ls_core_name_hash_nocase(name), cpp_name_hash_nocase(name));
}
int quest_find_by_name(const char *name)
{
    CMP_R(int, F_QUEST_FIND_BY_NAME, (void)0, rs_ls_core_quest_find_by_name(name), cpp_quest_find_by_name(name));
}
void quest_journal_set_entry(int quest, int value)
{
    TRACE(F_QUEST_JOURNAL_SET_ENTRY, rs_ls_core_quest_journal_set_entry(quest, value), cpp_quest_journal_set_entry(quest, value));
}
int quest_get_current_step(int quest)
{
    CMP_R(int, F_QUEST_GET_CURRENT_STEP, (void)0, rs_ls_core_quest_get_current_step(quest), cpp_quest_get_current_step(quest));
}
int level_script_find(const char *level_name)
{
    CMP_R(int, F_LEVEL_SCRIPT_FIND, (void)0, rs_ls_core_level_script_find(level_name), cpp_level_script_find(level_name));
}
int level_script_find_index(int level, const char *script_name)
{
    CMP_R(int, F_LEVEL_SCRIPT_FIND_INDEX, (void)0, rs_ls_core_level_script_find_index(level, script_name),
          cpp_level_script_find_index(level, script_name));
}
int level_table_find_id(int level)
{
    CMP_R(int, F_LEVEL_TABLE_FIND_ID, (void)0, rs_ls_core_level_table_find_id(level), cpp_level_table_find_id(level));
}
void level_format_display_name(char *out, int level)
{
#if defined(RUST_LS_CORE_CPPONLY)
    cpp_level_format_display_name(out, level);
#elif !defined(RUST_LS_CORE_CHECK)
    rs_ls_core_level_format_display_name(out, level);
#else
    // The output's size is the caller's: the Rust writes a scratch copy, the C++ the real one, and the strings compare.
    if (rg_nested(&M, F_LEVEL_FORMAT_DISPLAY_NAME)) {
        cpp_level_format_display_name(out, level);
        return;
    }
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_FORMAT_DISPLAY_NAME);
    char rs[0x400];
    rs_ls_core_level_format_display_name(rs, level);
    M.cpp[F_LEVEL_FORMAT_DISPLAY_NAME]++;
    cpp_level_format_display_name(out, level);
    if (strcmp(rs, out))
        rg_note(&k, " name rs \"%.40s\" cpp \"%.40s\";", rs, out);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
#endif
}
char *level_table_display_name(int level)
{
    CMP_R(char *, F_LEVEL_TABLE_DISPLAY_NAME, (void)0, rs_ls_core_level_table_display_name(level), cpp_level_table_display_name(level));
}
void level_ambient_pause_all() { TRACE(F_AMBIENT_PAUSE_ALL, rs_ls_core_level_ambient_pause_all(), cpp_level_ambient_pause_all()); }
void level_ambient_unpause_all() { TRACE(F_AMBIENT_UNPAUSE_ALL, rs_ls_core_level_ambient_unpause_all(), cpp_level_ambient_unpause_all()); }
void cmd_door_close() { TRACE(F_CMD_DOOR_CLOSE, rs_ls_core_cmd_door_close(), cpp_cmd_door_close()); }
void cmd_door_toggle() { TRACE(F_CMD_DOOR_TOGGLE, rs_ls_core_cmd_door_toggle(), cpp_cmd_door_toggle()); }

#endif // RUST_LS_CORE
