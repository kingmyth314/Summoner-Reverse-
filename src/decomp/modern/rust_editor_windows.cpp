// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module editor_windows (the script editor, part 2: script_editor_create_ui, the other windows and their callbacks, the action lists)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_EDITOR_WINDOWS. Not original code. Notes: src/rust/notes/editor_windows.md.
//
// The public names of the lane's 42 functions are defined here (the unit's bodies are cpp_<name> under RUST_EDITOR_WINDOWS,
// include/engine/rust/editor_windows_rust.h). --rust: each forwards to the Rust export rs_editor_windows_<name>
// (src/rust/pathfinding/src/editor_windows.rs). Check build (--rust-check):
// - compared: script_editor_decimal_filter_cb (it only reads its arguments), the Rust and the C++ on the same input;
// - trace-only (the other 41): the C++ alone, counted. Each builds windows, changes gadgets, the level's tables or a
//   character, or calls other C++ that does (ui_window::init links the window into the window list; a second run would
//   link it twice), so neither side can run twice on one state. They are checked by the difftest
//   (tools/rust-editor_windows-difftest.mjs: every call and every byte of the world, C++ against Rust) and by the editor
//   scenarios on the --rust build (the files the editor writes, the screen trace, GlTrace).
// The Rust stores in the C++ objects at the 64-bit offsets asserted below.
//
// The planted faults (acceptance only): the glue reads [Debug] RustEditorWindowsFault at the first frame into the
// Rust's rs_editor_windows_fault (editor_windows.rs; 0 or absent in every normal run) and logs "PLANTED FAULT".
#ifdef RUST_EDITOR_WINDOWS
#ifndef RUST_EDITOR_WINDOWS_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/editor_windows.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <stddef.h>
#include "engine/rust/editor_windows_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "vsdk/snd/snd.h"
#include "vsdk/vfile/file.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"

// ---- The layout the Rust uses (editor_windows.rs, "The 64-bit layout") ---------------------------------------------

#define EW_OFF(T, f, n) static_assert(__builtin_offsetof(T, f) == (n), "rust_editor_windows: " #T "::" #f " moved")
#define EW_SIZE(T, n) static_assert(sizeof(T) == (n), "rust_editor_windows: sizeof " #T " changed")
#ifdef _WIN64
EW_OFF(ui_element, id, 292); EW_OFF(ui_element, callback, 608);
EW_OFF(ui_button, font, 968); EW_OFF(ui_static, font, 960); EW_OFF(ui_static, h_justify, 1040);
EW_OFF(ui_inputbox, font, 1460); EW_OFF(ui_inputbox, max_length, 1472); EW_OFF(ui_inputbox, char_filter, 1520);
EW_SIZE(ui_static, 1056); EW_SIZE(ui_inputbox, 1528);
EW_OFF(ui_listbox, entry_spacing, 780); EW_OFF(ui_listbox, entries, 792);
EW_OFF(ui_listbox_entry, next, 16); EW_OFF(ui_listbox_entry, y, 32); EW_OFF(ui_listbox_entry, text, 64);
EW_OFF(ui_listbox_entry, data, 72); EW_OFF(ui_listbox_entry, colors, 80); EW_SIZE(Color, 4);
EW_OFF(script_action, type, 0); EW_OFF(script_action, arg0c, 20); EW_SIZE(script_action, 32);
EW_OFF(script_object, actions, 8); EW_OFF(script_object, num_actions, 1748); EW_OFF(script_object, handle, 1756);
EW_SIZE(script_object, 1800);
EW_OFF(navpoint, name, 0); EW_OFF(navpoint, pos, 20); EW_OFF(navpoint, level_item, 44);
EW_OFF(level_item_rec, name, 0); EW_OFF(level_item_rec, script, 32); EW_OFF(level_item_rec, type, 64);
EW_OFF(level_item_rec, count, 72); EW_OFF(level_item_rec, navpoint, 80); EW_OFF(level_item_rec, flag_level, 88);
EW_OFF(level_item_rec, flag, 92); EW_SIZE(level_item_rec, 128);
EW_OFF(lc_entry, object, 0); EW_OFF(lc_entry, name, 8); EW_OFF(lc_entry, gold, 268); EW_SIZE(lc_entry, 272);
EW_OFF(level_ambient, emitter, 0); EW_SIZE(level_ambient, 16);
EW_OFF(snd_sound, name, 0); EW_OFF(snd_sound, volume, 40); EW_OFF(snd_sound, min_range, 44);
EW_OFF(snd_sound, rolloff, 52); EW_SIZE(snd_sound, 64);
EW_OFF(file_find_node, next, 0); EW_OFF(file_find_node, name, 16); EW_SIZE(file_find_list, 16);
EW_OFF(door_info, state, 84); EW_OFF(door_info, lock, 88); EW_OFF(door_info, key, 92);
EW_OFF(door_info, open_sound, 96); EW_OFF(door_info, close_sound, 112); static_assert(sizeof(((door_info *)0)->key) == 4, "key is PTR32");
EW_OFF(sound_ref, name, 0); EW_OFF(sound_ref, handle, 8); EW_OFF(sound_ref, params, 12);
EW_OFF(ItemType, name, 0); EW_OFF(ItemType, kind, 8); EW_OFF(ItemType, slot, 44); EW_SIZE(ItemType, 328);
EW_OFF(char_info, name, 0); EW_OFF(char_info, max_hp, 52); EW_OFF(char_info, max_ap, 56); EW_OFF(char_info, level, 64);
EW_OFF(char_info, skill, 232); EW_SIZE(char_info, 1160);
EW_OFF(move_info, anim_file, 8); EW_OFF(level_script_info, name, 0); EW_SIZE(level_script_info, 120);
EW_OFF(Character, type, 24); EW_OFF(Character, handle, 144); EW_OFF(Character, flags, 832);
EW_OFF(Character, loco_anims, 1552); EW_OFF(Character, base_max_hp, 1624); EW_OFF(Character, hp, 1628);
EW_OFF(Character, base_max_ap, 1632); EW_OFF(Character, ap, 1634); EW_OFF(Character, level, 1636);
EW_OFF(Character, xp, 1640); EW_OFF(Character, skill, 1656); EW_OFF(Character, info, 1928);
EW_OFF(lobj, name, 0); EW_OFF(obj, next, 8); EW_OFF(obj, type, 24); EW_OFF(item_obj, level_item, 180);
EW_OFF(cutscene, path_id, 8); EW_OFF(level_info_block, script_name, 32); EW_OFF(script_editor_pick, object, 64);
EW_SIZE(vector3, 12); EW_SIZE(matrix, 36);
#endif

// ---- The module ----------------------------------------------------------------------------------------------------

extern "C" {
bool rs_editor_windows_decimal_filter_cb(const char *text, char c);
void rs_editor_windows_create_ui();
#define EW_CB(n) bool rs_editor_windows_##n(int event, int value);
EW_CB(mode_button_cb) EW_CB(ambient_name_cb) EW_CB(ambient_listbox_cb) EW_CB(ambient_field_cb) EW_CB(ambient_ok)
EW_CB(ambient_cancel_cb) EW_CB(choice_ok_cb) EW_CB(choice_cancel_cb) EW_CB(choice_listbox_cb) EW_CB(door_sound_radio_cb)
EW_CB(door_sound_inputbox_cb) EW_CB(door_sound_listbox_cb) EW_CB(door_field_cb) EW_CB(door_locked_cb) EW_CB(door_skill_cb)
EW_CB(door_key_cb) EW_CB(door_key_listbox_cb) EW_CB(door_ok) EW_CB(door_cancel_cb) EW_CB(door_item_cb)
EW_CB(door_lock_item_listbox_cb) EW_CB(door_lock_give_checkbox_cb) EW_CB(door_lock_value_cb) EW_CB(door_lock_ok_cb)
EW_CB(door_lock_remove_cb) EW_CB(creature_level_cb) EW_CB(creature_ok) EW_CB(creature_cancel_cb) EW_CB(level_item_cb)
EW_CB(level_item_listbox_cb) EW_CB(level_item_count_cb) EW_CB(level_item_ok) EW_CB(level_item_cancel_cb)
#undef EW_CB
void rs_editor_windows_show_creature_info(Character *c);
void rs_editor_windows_show_level_item(navpoint *np);
void rs_editor_windows_list_ambient_sounds(navpoint *np);
void rs_editor_windows_list_door_sounds(lobj *l);
void rs_editor_windows_show_door_lock(lobj *l);
void rs_editor_windows_fill_action_list();
void rs_editor_windows_fill_action_lists();
extern unsigned long long rs_editor_windows_counters[42];
extern int rs_editor_windows_fault;
}

// The order of editor_windows.rs's F_* constants.
enum {
    EW_DECIMAL_FILTER_CB, EW_CREATE_UI, EW_MODE_BUTTON_CB, EW_AMBIENT_NAME_CB, EW_AMBIENT_LISTBOX_CB, EW_AMBIENT_FIELD_CB,
    EW_AMBIENT_OK, EW_AMBIENT_CANCEL_CB, EW_CHOICE_OK_CB, EW_CHOICE_CANCEL_CB, EW_CHOICE_LISTBOX_CB, EW_DOOR_SOUND_RADIO_CB,
    EW_DOOR_SOUND_INPUTBOX_CB, EW_DOOR_SOUND_LISTBOX_CB, EW_DOOR_FIELD_CB, EW_DOOR_LOCKED_CB, EW_DOOR_SKILL_CB,
    EW_DOOR_KEY_CB, EW_DOOR_KEY_LISTBOX_CB, EW_DOOR_OK, EW_DOOR_CANCEL_CB, EW_DOOR_ITEM_CB, EW_DOOR_LOCK_ITEM_LISTBOX_CB,
    EW_DOOR_LOCK_GIVE_CHECKBOX_CB, EW_DOOR_LOCK_VALUE_CB, EW_DOOR_LOCK_OK_CB, EW_DOOR_LOCK_REMOVE_CB, EW_CREATURE_LEVEL_CB,
    EW_CREATURE_OK, EW_CREATURE_CANCEL_CB, EW_LEVEL_ITEM_CB, EW_LEVEL_ITEM_LISTBOX_CB, EW_LEVEL_ITEM_COUNT_CB,
    EW_LEVEL_ITEM_OK, EW_LEVEL_ITEM_CANCEL_CB, EW_SHOW_CREATURE_INFO, EW_SHOW_LEVEL_ITEM, EW_LIST_AMBIENT_SOUNDS,
    EW_LIST_DOOR_SOUNDS, EW_SHOW_DOOR_LOCK, EW_FILL_ACTION_LIST, EW_FILL_ACTION_LISTS, EW_COUNT
};
static_assert(EW_COUNT == 42, "rust_editor_windows: 42 functions");
static const char *const fn_names[EW_COUNT] = {
    "script_editor_decimal_filter_cb", "script_editor_create_ui", "script_editor_mode_button_cb",
    "script_editor_ambient_name_cb", "script_editor_ambient_listbox_cb", "script_editor_ambient_field_cb",
    "script_editor_ambient_ok", "script_editor_ambient_cancel_cb", "script_editor_choice_ok_cb",
    "script_editor_choice_cancel_cb", "script_editor_choice_listbox_cb", "script_editor_door_sound_radio_cb",
    "script_editor_door_sound_inputbox_cb", "script_editor_door_sound_listbox_cb", "script_editor_door_field_cb",
    "script_editor_door_locked_cb", "script_editor_door_skill_cb", "script_editor_door_key_cb",
    "script_editor_door_key_listbox_cb", "script_editor_door_ok", "script_editor_door_cancel_cb",
    "script_editor_door_item_cb", "script_editor_door_lock_item_listbox_cb", "script_editor_door_lock_give_checkbox_cb",
    "script_editor_door_lock_value_cb", "script_editor_door_lock_ok_cb", "script_editor_door_lock_remove_cb",
    "script_editor_creature_level_cb", "script_editor_creature_ok", "script_editor_creature_cancel_cb",
    "script_editor_level_item_cb", "script_editor_level_item_listbox_cb", "script_editor_level_item_count_cb",
    "script_editor_level_item_ok", "script_editor_level_item_cancel_cb", "script_editor_show_creature_info",
    "script_editor_show_level_item", "script_editor_list_ambient_sounds", "script_editor_list_door_sounds",
    "script_editor_show_door_lock", "script_editor_fill_action_list", "script_editor_fill_action_lists",
};
// 1 = compared, 0 = trace-only.
static const unsigned char fn_checked[EW_COUNT] = { 1 };
RG_COUNTERS(EW_COUNT);
RG_MODULE(M, "editor_windows", EW_COUNT, fn_names, rs_editor_windows_counters, fn_checked);
#ifdef RUST_EDITOR_WINDOWS_CHECK
static const bool check = true;
// The C++ alone, counted.
#define EW_RUN(id, rs_call, cpp_call) RG_TRACE_ONLY(&M, id, cpp_call)
#else
static const bool check = false;
#define EW_RUN(id, rs_call, cpp_call) return rs_call
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when) { rg_report(&M, &fmt, check, when, NULL); }
static void report_at_exit() { report("at exit"); }

void rust_editor_windows_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        rs_editor_windows_fault = exp_ini_int("Debug", "RustEditorWindowsFault", 0);
        if (rs_editor_windows_fault)
            exp_log("rust editor_windows: PLANTED FAULT %d ([Debug] RustEditorWindowsFault): a test run, not a game",
                    rs_editor_windows_fault);
        exp_log("rust editor_windows: %s", check ? "check mode (--rust-check)" : "--rust");
    }
    if (r == 2)
        report("5 s");
}
#else
void rust_editor_windows_frame() {}
#endif
void rust_editor_windows_level_loaded() {}

// ---- The public names ----------------------------------------------------------------------------------------------

bool script_editor_decimal_filter_cb(const char *text, char c)
{
#ifdef RUST_EDITOR_WINDOWS_CHECK
    RG_NESTED(&M, EW_DECIMAL_FILTER_CB, cpp_script_editor_decimal_filter_cb(text, c));
    rg_check k;
    rg_begin(&k, &M, EW_DECIMAL_FILTER_CB);
    bool r = rs_editor_windows_decimal_filter_cb(text, c);
    bool v = cpp_script_editor_decimal_filter_cb(text, c);
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k)) {
#ifdef FIXED_BUILD
        rg_log_diff(&k, "compared calls):%s inputs \"%.40s\" '%c'", k.why, text ? text : "(null)", c);
#endif
    }
    return v;
#else
    return rs_editor_windows_decimal_filter_cb(text, c);
#endif
}

void script_editor_create_ui() { EW_RUN(EW_CREATE_UI, rs_editor_windows_create_ui(), cpp_script_editor_create_ui()); }

#define EW_PUBLIC(n, ID) \
    bool script_editor_##n(int event, int value) { EW_RUN(ID, rs_editor_windows_##n(event, value), cpp_script_editor_##n(event, value)); }
EW_PUBLIC(mode_button_cb, EW_MODE_BUTTON_CB)
EW_PUBLIC(ambient_name_cb, EW_AMBIENT_NAME_CB)
EW_PUBLIC(ambient_listbox_cb, EW_AMBIENT_LISTBOX_CB)
EW_PUBLIC(ambient_field_cb, EW_AMBIENT_FIELD_CB)
EW_PUBLIC(ambient_ok, EW_AMBIENT_OK)
EW_PUBLIC(ambient_cancel_cb, EW_AMBIENT_CANCEL_CB)
EW_PUBLIC(choice_ok_cb, EW_CHOICE_OK_CB)
EW_PUBLIC(choice_cancel_cb, EW_CHOICE_CANCEL_CB)
EW_PUBLIC(choice_listbox_cb, EW_CHOICE_LISTBOX_CB)
EW_PUBLIC(door_sound_radio_cb, EW_DOOR_SOUND_RADIO_CB)
EW_PUBLIC(door_sound_inputbox_cb, EW_DOOR_SOUND_INPUTBOX_CB)
EW_PUBLIC(door_sound_listbox_cb, EW_DOOR_SOUND_LISTBOX_CB)
EW_PUBLIC(door_field_cb, EW_DOOR_FIELD_CB)
EW_PUBLIC(door_locked_cb, EW_DOOR_LOCKED_CB)
EW_PUBLIC(door_skill_cb, EW_DOOR_SKILL_CB)
EW_PUBLIC(door_key_cb, EW_DOOR_KEY_CB)
EW_PUBLIC(door_key_listbox_cb, EW_DOOR_KEY_LISTBOX_CB)
EW_PUBLIC(door_ok, EW_DOOR_OK)
EW_PUBLIC(door_cancel_cb, EW_DOOR_CANCEL_CB)
EW_PUBLIC(door_item_cb, EW_DOOR_ITEM_CB)
EW_PUBLIC(door_lock_item_listbox_cb, EW_DOOR_LOCK_ITEM_LISTBOX_CB)
EW_PUBLIC(door_lock_give_checkbox_cb, EW_DOOR_LOCK_GIVE_CHECKBOX_CB)
EW_PUBLIC(door_lock_value_cb, EW_DOOR_LOCK_VALUE_CB)
EW_PUBLIC(door_lock_ok_cb, EW_DOOR_LOCK_OK_CB)
EW_PUBLIC(door_lock_remove_cb, EW_DOOR_LOCK_REMOVE_CB)
EW_PUBLIC(creature_level_cb, EW_CREATURE_LEVEL_CB)
EW_PUBLIC(creature_ok, EW_CREATURE_OK)
EW_PUBLIC(creature_cancel_cb, EW_CREATURE_CANCEL_CB)
EW_PUBLIC(level_item_cb, EW_LEVEL_ITEM_CB)
EW_PUBLIC(level_item_listbox_cb, EW_LEVEL_ITEM_LISTBOX_CB)
EW_PUBLIC(level_item_count_cb, EW_LEVEL_ITEM_COUNT_CB)
EW_PUBLIC(level_item_ok, EW_LEVEL_ITEM_OK)
EW_PUBLIC(level_item_cancel_cb, EW_LEVEL_ITEM_CANCEL_CB)
#undef EW_PUBLIC

void script_editor_show_creature_info(Character *c)
{
    EW_RUN(EW_SHOW_CREATURE_INFO, rs_editor_windows_show_creature_info(c), cpp_script_editor_show_creature_info(c));
}
void script_editor_show_level_item(navpoint *np)
{
    EW_RUN(EW_SHOW_LEVEL_ITEM, rs_editor_windows_show_level_item(np), cpp_script_editor_show_level_item(np));
}
void script_editor_list_ambient_sounds(navpoint *np)
{
    EW_RUN(EW_LIST_AMBIENT_SOUNDS, rs_editor_windows_list_ambient_sounds(np), cpp_script_editor_list_ambient_sounds(np));
}
void script_editor_list_door_sounds(lobj *l)
{
    EW_RUN(EW_LIST_DOOR_SOUNDS, rs_editor_windows_list_door_sounds(l), cpp_script_editor_list_door_sounds(l));
}
void script_editor_show_door_lock(lobj *l)
{
    EW_RUN(EW_SHOW_DOOR_LOCK, rs_editor_windows_show_door_lock(l), cpp_script_editor_show_door_lock(l));
}
void script_editor_fill_action_list()
{
    EW_RUN(EW_FILL_ACTION_LIST, rs_editor_windows_fill_action_list(), cpp_script_editor_fill_action_list());
}
void script_editor_fill_action_lists()
{
    EW_RUN(EW_FILL_ACTION_LISTS, rs_editor_windows_fill_action_lists(), cpp_script_editor_fill_action_lists());
}

#endif // RUST_EDITOR_WINDOWS_RETIRED
#endif // RUST_EDITOR_WINDOWS
