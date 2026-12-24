// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module editor_files (the script editor, part 1: what reads or writes files, the dialogs that change scripts, the message boxes)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_EDITOR_FILES. Not original code. Notes: src/rust/notes/editor_files.md.
//
// The public names of the lane's 54 functions (game/unnamed_script_editor_0x4de0b0.cpp, game/unnamed_editor_dialogs_0x430bc0.cpp;
// their C++ bodies are cpp_<name> under RUST_EDITOR_FILES, include/engine/rust/editor_files_rust.h) are defined here.
// --rust: each forwards to the Rust export rs_editor_files_<name> (src/rust/pathfinding/src/editor_files.rs). The Rust calls
// every other function by its public C++ name (also the lane's own: a nested call is this glue's, as the C++'s is), so the only
// shims are the three deletes whose destructors are inline in the dialogs' unit.
//
// Check build (--rust-check), the outermost call only (the depth guard):
// - compared (Rust, then the C++; results compared, and for script_action_format the two output strings, which the Rust writes
//   into buffers of its own): qsort_cmp_strptr, script_character_uses_navpoint, script_action_format,
//   script_editor_default_action_navpoint, and script_editor_action_type_allowed for every type but play .mvf / play effect
//   (those list a folder: file_find_files allocates). They read only the world (and call only pure queries: character_is_serpent_part,
//   charinfo_find_move / _any, ui_button::is_latched);
// - trace-only (the C++ runs; they write files, build or destroy windows and gadgets, change scripts and the action list, or call
//   other modules that do): the other 49. Their Rust is checked by tools/rust-editor_files-difftest.mjs (both sides on recorded and
//   made-up worlds, every call out logged and compared, the written files' lines included) and by the editor scenarios
//   (tools/editor-run.mjs, byte-identical files against the settled build).
// Differences go to experimental.log ("rust editor_files: <name> differs ..."), with counters every 5 s and at exit
// ([Debug] ExperimentalLog=1).
//
// The planted faults (acceptance only): the glue reads [Debug] RustEditorFilesFault at the first frame into the Rust's
// rs_editor_files_fault (1: "+Actionx:" in script_write_objects, 2: no "#Doors" line; 0 or absent in every normal run) and logs
// "PLANTED FAULT". Set it only through a scenario's #ini line. The C++ has no fault.
#ifdef RUST_EDITOR_FILES
#ifndef RUST_EDITOR_FILES_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/editor_files.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stddef.h>
#include <string.h>
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/snd/snd.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "engine/rust/editor_files_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#ifdef __GNUC__
// The deletes below go through the non-virtual destructors, as editor_dialog_destroy's do (that unit's pragma).
#pragma GCC diagnostic ignored "-Wdelete-non-abstract-non-virtual-dtor"
#endif

// ---- The 64-bit layout the Rust reads (editor_files.rs, "The 64-bit layout") -----------------------------------------------
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
#define EF_OFF(t, f, v) static_assert(offsetof(t, f) == (v), "editor_files.rs: " #t "::" #f)
#define EF_SIZE(t, v) static_assert(sizeof(t) == (v), "editor_files.rs: sizeof " #t)
EF_SIZE(script_action, 0x20); EF_OFF(script_action, type, 0x0); EF_OFF(script_action, nav, 0x8); EF_OFF(script_action, text, 0x10);
EF_OFF(script_action, arg0c, 0x14); EF_OFF(script_action, arg10, 0x18); EF_OFF(script_action, flag14, 0x1c);
EF_SIZE(script_object, 0x708); EF_OFF(script_object, end_mode, 0x0); EF_OFF(script_object, actions, 0x8);
EF_OFF(script_object, num_actions, 0x6d4); EF_OFF(script_object, cur_action, 0x6d8); EF_OFF(script_object, handle, 0x6dc);
EF_OFF(script_object, hidden, 0x6e1); EF_OFF(script_object, trigger_level, 0x6e4); EF_OFF(script_object, trigger, 0x6e8);
EF_SIZE(navpoint, 0x30); EF_OFF(navpoint, name, 0x0); EF_OFF(navpoint, heading, 0x10); EF_OFF(navpoint, pos, 0x14);
EF_OFF(navpoint, layer, 0x20); EF_OFF(navpoint, type, 0x28);
EF_OFF(Character, type, 0x18); EF_OFF(Character, start_navpoint, 0x40); EF_OFF(Character, handle, 0x90);
EF_OFF(Character, live_next, 0x330); EF_OFF(Character, flags, 0x340); EF_OFF(Character, loco_anims, 0x610);
EF_OFF(Character, level, 0x664); EF_OFF(Character, cutscene_object, 0x744); EF_OFF(Character, script_object, 0x748);
EF_OFF(Character, info, 0x788);
static_assert(sizeof(((Character *)0)->level) == 2, "editor_files.rs: Character::level is a short");
EF_OFF(char_info, name, 0x0); EF_OFF(char_info, species, 0x20); EF_OFF(char_info, team, 0xe0);
EF_OFF(move_info, anim, 0x10); EF_OFF(move_info, id, 0x1c);
EF_OFF(door_info, state, 0x54); EF_OFF(door_info, lock, 0x58); EF_OFF(door_info, key, 0x5c);
EF_OFF(door_info, open_sound, 0x60); EF_OFF(door_info, close_sound, 0x70);
EF_OFF(sound_ref, name, 0x0); EF_OFF(sound_ref, params, 0xc);
EF_SIZE(lobj, 0x90); EF_OFF(lobj, name, 0x0); EF_OFF(lobj, flags, 0x10);
EF_OFF(s3d_level, num_meshes, 0x38); EF_OFF(s3d_level, meshes, 0x40);
EF_SIZE(lc_entry, 0x110); EF_OFF(lc_entry, object, 0x0); EF_OFF(lc_entry, name, 0x8); EF_OFF(lc_entry, gold, 0x10c);
EF_SIZE(level_ambient, 0x10); EF_OFF(level_ambient, emitter, 0x0); EF_OFF(level_ambient, pos, 0x4);
EF_SIZE(snd_sound, 0x40); EF_OFF(snd_sound, name, 0x0); EF_OFF(snd_sound, volume, 0x28); EF_OFF(snd_sound, min_range, 0x2c);
EF_OFF(snd_sound, rolloff, 0x34);
EF_SIZE(level_item_rec, 0x80); EF_OFF(level_item_rec, name, 0x0); EF_OFF(level_item_rec, script, 0x20);
EF_OFF(level_item_rec, type, 0x40); EF_OFF(level_item_rec, count, 0x48); EF_OFF(level_item_rec, navpoint, 0x50);
EF_OFF(level_item_rec, flag_level, 0x58); EF_OFF(level_item_rec, flag, 0x5c);
EF_SIZE(ItemType, 0x148); EF_OFF(ItemType, name, 0x0);
EF_SIZE(level_script_info, 0x78); EF_OFF(level_script_info, name, 0x0);
EF_OFF(file_find_node, next, 0x0); EF_OFF(file_find_node, prev, 0x8); EF_OFF(file_find_node, name, 0x10);
EF_SIZE(file_find_list, 0x10);
EF_SIZE(editor_dialog, 0x60); EF_OFF(editor_dialog, next, 0x0); EF_OFF(editor_dialog, prev, 0x8); EF_OFF(editor_dialog, closed, 0x10);
EF_OFF(editor_dialog, window, 0x18); EF_OFF(editor_dialog, title, 0x20); EF_OFF(editor_dialog, text, 0x28);
EF_OFF(editor_dialog, buttons, 0x30); EF_OFF(editor_dialog, callbacks, 0x48);
EF_OFF(ui_element, id, 0x124); EF_OFF(ui_element, callback, 0x260);
EF_SIZE(ui_window, 0x568); EF_OFF(ui_window, next, 0x558); EF_OFF(ui_window, prev, 0x560);
EF_SIZE(ui_static, 0x420); EF_OFF(ui_static, font, 0x3c0); EF_OFF(ui_static, colors, 0x3c8);
EF_SIZE(ui_button, 0x498); EF_OFF(ui_button, font, 0x3c8);
EF_SIZE(ui_inputbox, 0x5f8); EF_OFF(ui_inputbox, max_length, 0x5c0);
EF_OFF(ui_listbox, hscroll, 0x304); EF_OFF(ui_listbox, vscroll, 0x308); EF_OFF(ui_listbox, entries, 0x318);
EF_OFF(ui_listbox_entry, next, 0x10); EF_OFF(ui_listbox_entry, prev, 0x18); EF_OFF(ui_listbox_entry, y, 0x20);
EF_OFF(ui_listbox_entry, text, 0x40); EF_OFF(ui_listbox_entry, data, 0x48);
EF_OFF(script_editor_pick, kind, 0x0); EF_OFF(script_editor_pick, object, 0x40);
EF_SIZE(script_action_defaults, 0xc); EF_OFF(script_action_defaults, arg0c, 0x0); EF_OFF(script_action_defaults, arg10, 0x4);
EF_OFF(script_action_defaults, flag14, 0x8); EF_OFF(script_action_defaults, needs_nav, 0x9);
EF_OFF(script_action_defaults, has_params, 0xa);
EF_OFF(cutscene, path_id, 0x8);
EF_OFF(level_info_block, filename, 0x0); EF_OFF(level_info_block, script_name, 0x20);
EF_SIZE(File, 0x118); EF_SIZE(TextFile, 0x58); EF_SIZE(matrix, 0x24); EF_SIZE(Color, 4);
static_assert(sizeof(script_editor_alloc_pool_buffer) == 0x1000, "editor_files.rs: EF_POOL_SIZE");
#pragma clang diagnostic pop

// ---- The shims ----------------------------------------------------------------------------------------------------------------
extern "C" {
void editor_files_cb_delete_window(ui_window *w) { delete w; }
void editor_files_cb_delete_static(ui_static *s) { delete s; }
void editor_files_cb_delete_button(ui_button *b) { delete b; }
}

// ---- The module record --------------------------------------------------------------------------------------------------------
static const char *const fn_names[RS_EF_COUNT] = {
    "editor_dialog_show", "editor_dialog_destroy", "editor_dialog_handle_event", "editor_dialog_init",
    "editor_dialogs_free_closed", "script_write_level_script", "level_items_write_table", "script_write_objects", "script_create",
    "script_write_level_table", "script_editor_edit_button_cb", "script_editor_apply_action_params", "script_save_files",
    "script_editor_action_type_allowed", "script_remove_redundant_npc_navpoints", "script_action_format",
    "script_editor_script_name_cb", "script_editor_delete_selected_action", "script_write_navpoint", "script_editor_params_ok_cb",
    "script_save", "script_editor_add_action_cb", "script_editor_list_scripts_filter_cb", "script_editor_save_name_cb",
    "script_editor_params_window_cb", "script_editor_show_script_dialog", "script_character_uses_navpoint",
    "script_editor_action_down_cb", "script_editor_action_up_cb", "script_editor_list_scripts", "script_editor_save_kind_radio_cb",
    "script_editor_close", "script_editor_store_string", "script_editor_load_selected_script", "script_editor_delete_action_cb",
    "script_editor_action_window_cb", "script_editor_load_listbox_cb", "script_editor_default_action_navpoint",
    "script_editor_cutscene_button_cb", "script_editor_save_ok_cb", "script_editor_save_button_cb", "script_editor_on_load",
    "script_editor_new_listbox_cb", "script_editor_new_ok_cb", "script_editor_load_ok_cb", "script_editor_new_cancel_cb",
    "script_editor_save_cancel_cb", "script_editor_load_cancel_cb", "script_editor_params_cancel_cb", "script_editor_change_cb",
    "script_editor_load_kind_radio_cb", "script_editor_sync_cutscene_button", "qsort_cmp_strptr", "cmd_remove_nav",
};
// 1 = compared (script_editor_action_type_allowed: not for the two types that list a folder).
static const unsigned char fn_checked[RS_EF_COUNT] = {
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
};
RG_COUNTERS(RS_EF_COUNT);
RG_MODULE(M, "editor_files", RS_EF_COUNT, fn_names, rs_editor_files_counters, fn_checked);
#ifdef RUST_EDITOR_FILES_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[256];
    snprintf(extra, sizeof extra, "; events (Rust): dialog with no text line (settled buf) %llu, action type above 0x20 (settled buf) %llu",
             rs_editor_files_counters[RS_EF_EV_DIALOG_EMPTY_TEXT], rs_editor_files_counters[RS_EF_EV_FORMAT_BAD_TYPE]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_editor_files_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_editor_files_fault = exp_ini_int("Debug", "RustEditorFilesFault", 0);
        if (rs_editor_files_fault)
            exp_log("rust editor_files: PLANTED FAULT %d ([Debug] RustEditorFilesFault): a test run, not a game", rs_editor_files_fault);
        exp_log("rust editor_files: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
void rust_editor_files_level_loaded() {}
#else
void rust_editor_files_frame() {}
void rust_editor_files_level_loaded() {}
#endif

// ---- The public names ---------------------------------------------------------------------------------------------------------

#ifndef RUST_EDITOR_FILES_CHECK

#define FWD(id, call) return rs_editor_files_##call
#else
#define FWD(id, call) RG_TRACE_ONLY(&M, id, cpp_##call)
#endif

// The 49 functions that are not compared: the Rust under --rust (FWD), the C++ (counted) under --rust-check.
void editor_dialog_init() { FWD(RS_EF_EDITOR_DIALOG_INIT, editor_dialog_init()); }
void editor_dialogs_free_closed() { FWD(RS_EF_EDITOR_DIALOGS_FREE_CLOSED, editor_dialogs_free_closed()); }
void editor_dialog_destroy(editor_dialog *d) { FWD(RS_EF_EDITOR_DIALOG_DESTROY, editor_dialog_destroy(d)); }
void cmd_remove_nav() { FWD(RS_EF_CMD_REMOVE_NAV, cmd_remove_nav()); }
void script_remove_redundant_npc_navpoints() { FWD(RS_EF_SCRIPT_REMOVE_REDUNDANT_NPC_NAVPOINTS, script_remove_redundant_npc_navpoints()); }
void script_editor_close() { FWD(RS_EF_SCRIPT_EDITOR_CLOSE, script_editor_close()); }
void script_editor_sync_cutscene_button() { FWD(RS_EF_SCRIPT_EDITOR_SYNC_CUTSCENE_BUTTON, script_editor_sync_cutscene_button()); }
void script_editor_store_string(script_action *a, const char *s) { FWD(RS_EF_SCRIPT_EDITOR_STORE_STRING, script_editor_store_string(a, s)); }
void script_editor_show_script_dialog() { FWD(RS_EF_SCRIPT_EDITOR_SHOW_SCRIPT_DIALOG, script_editor_show_script_dialog()); }
void script_editor_list_scripts() { FWD(RS_EF_SCRIPT_EDITOR_LIST_SCRIPTS, script_editor_list_scripts()); }
bool script_editor_list_scripts_filter_cb(file_find_node *node) { FWD(RS_EF_SCRIPT_EDITOR_LIST_SCRIPTS_FILTER_CB, script_editor_list_scripts_filter_cb(node)); }
void script_editor_delete_selected_action() { FWD(RS_EF_SCRIPT_EDITOR_DELETE_SELECTED_ACTION, script_editor_delete_selected_action()); }
void script_editor_apply_action_params() { FWD(RS_EF_SCRIPT_EDITOR_APPLY_ACTION_PARAMS, script_editor_apply_action_params()); }
void script_create() { FWD(RS_EF_SCRIPT_CREATE, script_create()); }
int script_save_files() { FWD(RS_EF_SCRIPT_SAVE_FILES, script_save_files()); }
void script_save(int result) { FWD(RS_EF_SCRIPT_SAVE, script_save(result)); }
int script_write_level_script(const char *filename, bool level) { FWD(RS_EF_SCRIPT_WRITE_LEVEL_SCRIPT, script_write_level_script(filename, level)); }
int script_write_level_table(const char *table, const char *temp) { FWD(RS_EF_SCRIPT_WRITE_LEVEL_TABLE, script_write_level_table(table, temp)); }
int level_items_write_table(const char *temp) { FWD(RS_EF_LEVEL_ITEMS_WRITE_TABLE, level_items_write_table(temp)); }
void script_write_navpoint(File *f, navpoint *np) { FWD(RS_EF_SCRIPT_WRITE_NAVPOINT, script_write_navpoint(f, np)); }
bool script_write_objects(File *f, Character *c, bool level) { FWD(RS_EF_SCRIPT_WRITE_OBJECTS, script_write_objects(f, c, level)); }
bool script_editor_load_selected_script() { FWD(RS_EF_SCRIPT_EDITOR_LOAD_SELECTED_SCRIPT, script_editor_load_selected_script()); }
ui_window *editor_dialog_show(int width, const char *title, const char *text, int buttons, editor_dialog_callback cb0,
                              editor_dialog_callback cb1, editor_dialog_callback cb2, int flags)
{
    FWD(RS_EF_EDITOR_DIALOG_SHOW, editor_dialog_show(width, title, text, buttons, cb0, cb1, cb2, flags));
}
bool editor_dialog_handle_event(int event, int value) { FWD(RS_EF_EDITOR_DIALOG_HANDLE_EVENT, editor_dialog_handle_event(event, value)); }

#define CB(name, ID) bool name(int event, int value) { FWD(ID, name(event, value)); }
CB(script_editor_save_button_cb, RS_EF_SCRIPT_EDITOR_SAVE_BUTTON_CB)
CB(script_editor_on_load, RS_EF_SCRIPT_EDITOR_ON_LOAD)
CB(script_editor_cutscene_button_cb, RS_EF_SCRIPT_EDITOR_CUTSCENE_BUTTON_CB)
CB(script_editor_add_action_cb, RS_EF_SCRIPT_EDITOR_ADD_ACTION_CB)
CB(script_editor_delete_action_cb, RS_EF_SCRIPT_EDITOR_DELETE_ACTION_CB)
CB(script_editor_action_up_cb, RS_EF_SCRIPT_EDITOR_ACTION_UP_CB)
CB(script_editor_action_down_cb, RS_EF_SCRIPT_EDITOR_ACTION_DOWN_CB)
CB(script_editor_change_cb, RS_EF_SCRIPT_EDITOR_CHANGE_CB)
CB(script_editor_edit_button_cb, RS_EF_SCRIPT_EDITOR_EDIT_BUTTON_CB)
CB(script_editor_new_ok_cb, RS_EF_SCRIPT_EDITOR_NEW_OK_CB)
CB(script_editor_new_cancel_cb, RS_EF_SCRIPT_EDITOR_NEW_CANCEL_CB)
CB(script_editor_new_listbox_cb, RS_EF_SCRIPT_EDITOR_NEW_LISTBOX_CB)
CB(script_editor_action_window_cb, RS_EF_SCRIPT_EDITOR_ACTION_WINDOW_CB)
CB(script_editor_save_name_cb, RS_EF_SCRIPT_EDITOR_SAVE_NAME_CB)
CB(script_editor_save_kind_radio_cb, RS_EF_SCRIPT_EDITOR_SAVE_KIND_RADIO_CB)
CB(script_editor_save_ok_cb, RS_EF_SCRIPT_EDITOR_SAVE_OK_CB)
CB(script_editor_save_cancel_cb, RS_EF_SCRIPT_EDITOR_SAVE_CANCEL_CB)
CB(script_editor_script_name_cb, RS_EF_SCRIPT_EDITOR_SCRIPT_NAME_CB)
CB(script_editor_load_listbox_cb, RS_EF_SCRIPT_EDITOR_LOAD_LISTBOX_CB)
CB(script_editor_load_kind_radio_cb, RS_EF_SCRIPT_EDITOR_LOAD_KIND_RADIO_CB)
CB(script_editor_load_ok_cb, RS_EF_SCRIPT_EDITOR_LOAD_OK_CB)
CB(script_editor_load_cancel_cb, RS_EF_SCRIPT_EDITOR_LOAD_CANCEL_CB)
CB(script_editor_params_window_cb, RS_EF_SCRIPT_EDITOR_PARAMS_WINDOW_CB)
CB(script_editor_params_ok_cb, RS_EF_SCRIPT_EDITOR_PARAMS_OK_CB)
CB(script_editor_params_cancel_cb, RS_EF_SCRIPT_EDITOR_PARAMS_CANCEL_CB)

// ---- The five compared functions ------------------------------------------------------------------------------------------------

#ifndef RUST_EDITOR_FILES_CHECK

int qsort_cmp_strptr(const void *a, const void *b) { return rs_editor_files_qsort_cmp_strptr(a, b); }
bool script_character_uses_navpoint(Character *c, navpoint *np) { return rs_editor_files_script_character_uses_navpoint(c, np); }
void script_action_format(char *name, char *args, script_action *a, Character *c) { rs_editor_files_script_action_format(name, args, a, c); }
navpoint *script_editor_default_action_navpoint() { return rs_editor_files_script_editor_default_action_navpoint(); }
bool script_editor_action_type_allowed(int type, Character *c) { return rs_editor_files_script_editor_action_type_allowed(type, c); }

#else

#define COMPARE_RET(T, id, rs_call, cpp_call, fmtck)                                                                            \
    do {                                                                                                                       \
        RG_NESTED(&M, id, cpp_call);                                                                                           \
        rg_check k;                                                                                                            \
        rg_begin(&k, &M, id);                                                                                                  \
        T r = rs_call;                                                                                                         \
        M.cpp[id]++;                                                                                                           \
        T v = cpp_call;                                                                                                        \
        fmtck;                                                                                                                 \
        if (rg_end(&k))                                                                                                        \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                                     \
        return v;                                                                                                              \
    } while (0)

int qsort_cmp_strptr(const void *a, const void *b)
{
    COMPARE_RET(int, RS_EF_QSORT_CMP_STRPTR, rs_editor_files_qsort_cmp_strptr(a, b), cpp_qsort_cmp_strptr(a, b),
                rg_ck_i(&k, "result", r < 0 ? -1 : r > 0, v < 0 ? -1 : v > 0));
}
bool script_character_uses_navpoint(Character *c, navpoint *np)
{
    COMPARE_RET(bool, RS_EF_SCRIPT_CHARACTER_USES_NAVPOINT, rs_editor_files_script_character_uses_navpoint(c, np),
                cpp_script_character_uses_navpoint(c, np), rg_ck_i(&k, "result", r, v));
}
navpoint *script_editor_default_action_navpoint()
{
    COMPARE_RET(navpoint *, RS_EF_SCRIPT_EDITOR_DEFAULT_ACTION_NAVPOINT, rs_editor_files_script_editor_default_action_navpoint(),
                cpp_script_editor_default_action_navpoint(), rg_ck_p(&k, "result", r, v));
}
bool script_editor_action_type_allowed(int type, Character *c)
{
    if (type == SCRIPT_ACTION_PLAY_MVF || type == SCRIPT_ACTION_PLAY_EFFECT)
        RG_TRACE_ONLY(&M, RS_EF_SCRIPT_EDITOR_ACTION_TYPE_ALLOWED, cpp_script_editor_action_type_allowed(type, c));
    COMPARE_RET(bool, RS_EF_SCRIPT_EDITOR_ACTION_TYPE_ALLOWED, rs_editor_files_script_editor_action_type_allowed(type, c),
                cpp_script_editor_action_type_allowed(type, c), rg_ck_i(&k, "result", r, v));
}
void script_action_format(char *name, char *args, script_action *a, Character *c)
{
    RG_NESTED(&M, RS_EF_SCRIPT_ACTION_FORMAT, cpp_script_action_format(name, args, a, c));
    static char rn[0x400], ra[0x400];
    rg_check k;
    rg_begin(&k, &M, RS_EF_SCRIPT_ACTION_FORMAT);
    rs_editor_files_script_action_format(rn, ra, a, c);
    M.cpp[RS_EF_SCRIPT_ACTION_FORMAT]++;
    cpp_script_action_format(name, args, a, c);
    if (strcmp(rn, name) != 0)
        rg_note(&k, " name rs \"%.60s\" cpp \"%.60s\";", rn, name);
    if (strcmp(ra, args) != 0)
        rg_note(&k, " args rs \"%.120s\" cpp \"%.120s\";", ra, args);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s type %d", k.why, a->type);
}

#endif // RUST_EDITOR_FILES_CHECK

#endif // RUST_EDITOR_FILES_RETIRED
#endif // RUST_EDITOR_FILES
