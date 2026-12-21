// engine/rust/editor_windows_rust.h - the Rust port, round 13, module editor_windows (the script editor, part 2: script_editor_create_ui, the other windows and their callbacks, the action lists; src/rust/notes/round13-loose.md, 2026-12-21).
// Not original source. Used only with RUST_EDITOR_WINDOWS (tools/link-build.mjs --rust / --rust-check, clang x64).
// The C++ reference bodies: each unit renames only the signature line of a ported function (cpp_<name>; a member moves to the
// class <class>_ew_cpp, derived from the public one with no data of its own; a constructor or destructor body is cpp_ctor /
// cpp_dtor). modern/rust_editor_windows.cpp defines the public names again.
#ifndef ENGINE_RUST_EDITOR_WINDOWS_RUST_H
#define ENGINE_RUST_EDITOR_WINDOWS_RUST_H

#include "engine/objects/living_entity.h"
#include "engine/ai/pathfinding.h"
#include "summoner/unnamed_script_editor_0x4de0b0.h"
#include "summoner/summoner.h"

#ifdef RUST_EDITOR_WINDOWS

bool cpp_script_editor_decimal_filter_cb(const char *text, char c);
void cpp_script_editor_create_ui();
bool cpp_script_editor_mode_button_cb(int event, int value);
bool cpp_script_editor_ambient_name_cb(int event, int value);
bool cpp_script_editor_ambient_listbox_cb(int event, int value);
bool cpp_script_editor_ambient_field_cb(int event, int value);
bool cpp_script_editor_ambient_ok(int event, int value);
bool cpp_script_editor_ambient_cancel_cb(int event, int value);
bool cpp_script_editor_choice_ok_cb(int event, int value);
bool cpp_script_editor_choice_cancel_cb(int event, int value);
bool cpp_script_editor_choice_listbox_cb(int event, int value);
bool cpp_script_editor_door_sound_radio_cb(int event, int value);
bool cpp_script_editor_door_sound_inputbox_cb(int event, int value);
bool cpp_script_editor_door_sound_listbox_cb(int event, int value);
bool cpp_script_editor_door_field_cb(int event, int value);
bool cpp_script_editor_door_locked_cb(int event, int value);
bool cpp_script_editor_door_skill_cb(int event, int value);
bool cpp_script_editor_door_key_cb(int event, int value);
bool cpp_script_editor_door_key_listbox_cb(int event, int value);
bool cpp_script_editor_door_ok(int event, int value);
bool cpp_script_editor_door_cancel_cb(int event, int value);
bool cpp_script_editor_door_item_cb(int event, int value);
bool cpp_script_editor_door_lock_item_listbox_cb(int event, int value);
bool cpp_script_editor_door_lock_give_checkbox_cb(int event, int value);
bool cpp_script_editor_door_lock_value_cb(int event, int value);
bool cpp_script_editor_door_lock_ok_cb(int event, int value);
bool cpp_script_editor_door_lock_remove_cb(int event, int value);
bool cpp_script_editor_creature_level_cb(int event, int value);
bool cpp_script_editor_creature_ok(int event, int value);
bool cpp_script_editor_creature_cancel_cb(int event, int value);
bool cpp_script_editor_level_item_cb(int event, int value);
bool cpp_script_editor_level_item_listbox_cb(int event, int value);
bool cpp_script_editor_level_item_count_cb(int event, int value);
bool cpp_script_editor_level_item_ok(int event, int value);
bool cpp_script_editor_level_item_cancel_cb(int event, int value);
void cpp_script_editor_show_creature_info(Character *c);
void cpp_script_editor_show_level_item(navpoint *np);
void cpp_script_editor_list_ambient_sounds(navpoint *np);
void cpp_script_editor_list_door_sounds(lobj *l);
void cpp_script_editor_show_door_lock(lobj *l);
void cpp_script_editor_fill_action_list();
void cpp_script_editor_fill_action_lists();

#endif // RUST_EDITOR_WINDOWS
#endif // ENGINE_RUST_EDITOR_WINDOWS_RUST_H
