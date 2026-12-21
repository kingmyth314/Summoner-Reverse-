// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module editor_windows (the script editor, part 2: script_editor_create_ui, the other windows and their callbacks, the action lists)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_EDITOR_WINDOWS. Not original code.
// Slot: every public name below still forwards to its C++ reference (cpp_<name>), so --rust plays as before. The module's agent
// changes each to the Rust export rs_editor_windows_<name>, or in the check build to both sides (rust_glue.h, src/rust/notes/README.md).
#ifdef RUST_EDITOR_WINDOWS

#include "engine/rust/editor_windows_rust.h"
#include "experimental/experimental.h"

bool script_editor_decimal_filter_cb(const char *text, char c) { return cpp_script_editor_decimal_filter_cb(text, c); }
void script_editor_create_ui() { cpp_script_editor_create_ui(); }
bool script_editor_mode_button_cb(int event, int value) { return cpp_script_editor_mode_button_cb(event, value); }
bool script_editor_ambient_name_cb(int event, int value) { return cpp_script_editor_ambient_name_cb(event, value); }
bool script_editor_ambient_listbox_cb(int event, int value) { return cpp_script_editor_ambient_listbox_cb(event, value); }
bool script_editor_ambient_field_cb(int event, int value) { return cpp_script_editor_ambient_field_cb(event, value); }
bool script_editor_ambient_ok(int event, int value) { return cpp_script_editor_ambient_ok(event, value); }
bool script_editor_ambient_cancel_cb(int event, int value) { return cpp_script_editor_ambient_cancel_cb(event, value); }
bool script_editor_choice_ok_cb(int event, int value) { return cpp_script_editor_choice_ok_cb(event, value); }
bool script_editor_choice_cancel_cb(int event, int value) { return cpp_script_editor_choice_cancel_cb(event, value); }
bool script_editor_choice_listbox_cb(int event, int value) { return cpp_script_editor_choice_listbox_cb(event, value); }
bool script_editor_door_sound_radio_cb(int event, int value) { return cpp_script_editor_door_sound_radio_cb(event, value); }
bool script_editor_door_sound_inputbox_cb(int event, int value) { return cpp_script_editor_door_sound_inputbox_cb(event, value); }
bool script_editor_door_sound_listbox_cb(int event, int value) { return cpp_script_editor_door_sound_listbox_cb(event, value); }
bool script_editor_door_field_cb(int event, int value) { return cpp_script_editor_door_field_cb(event, value); }
bool script_editor_door_locked_cb(int event, int value) { return cpp_script_editor_door_locked_cb(event, value); }
bool script_editor_door_skill_cb(int event, int value) { return cpp_script_editor_door_skill_cb(event, value); }
bool script_editor_door_key_cb(int event, int value) { return cpp_script_editor_door_key_cb(event, value); }
bool script_editor_door_key_listbox_cb(int event, int value) { return cpp_script_editor_door_key_listbox_cb(event, value); }
bool script_editor_door_ok(int event, int value) { return cpp_script_editor_door_ok(event, value); }
bool script_editor_door_cancel_cb(int event, int value) { return cpp_script_editor_door_cancel_cb(event, value); }
bool script_editor_door_item_cb(int event, int value) { return cpp_script_editor_door_item_cb(event, value); }
bool script_editor_door_lock_item_listbox_cb(int event, int value) { return cpp_script_editor_door_lock_item_listbox_cb(event, value); }
bool script_editor_door_lock_give_checkbox_cb(int event, int value) { return cpp_script_editor_door_lock_give_checkbox_cb(event, value); }
bool script_editor_door_lock_value_cb(int event, int value) { return cpp_script_editor_door_lock_value_cb(event, value); }
bool script_editor_door_lock_ok_cb(int event, int value) { return cpp_script_editor_door_lock_ok_cb(event, value); }
bool script_editor_door_lock_remove_cb(int event, int value) { return cpp_script_editor_door_lock_remove_cb(event, value); }
bool script_editor_creature_level_cb(int event, int value) { return cpp_script_editor_creature_level_cb(event, value); }
bool script_editor_creature_ok(int event, int value) { return cpp_script_editor_creature_ok(event, value); }
bool script_editor_creature_cancel_cb(int event, int value) { return cpp_script_editor_creature_cancel_cb(event, value); }
bool script_editor_level_item_cb(int event, int value) { return cpp_script_editor_level_item_cb(event, value); }
bool script_editor_level_item_listbox_cb(int event, int value) { return cpp_script_editor_level_item_listbox_cb(event, value); }
bool script_editor_level_item_count_cb(int event, int value) { return cpp_script_editor_level_item_count_cb(event, value); }
bool script_editor_level_item_ok(int event, int value) { return cpp_script_editor_level_item_ok(event, value); }
bool script_editor_level_item_cancel_cb(int event, int value) { return cpp_script_editor_level_item_cancel_cb(event, value); }
void script_editor_show_creature_info(Character *c) { cpp_script_editor_show_creature_info(c); }
void script_editor_show_level_item(navpoint *np) { cpp_script_editor_show_level_item(np); }
void script_editor_list_ambient_sounds(navpoint *np) { cpp_script_editor_list_ambient_sounds(np); }
void script_editor_list_door_sounds(lobj *l) { cpp_script_editor_list_door_sounds(l); }
void script_editor_show_door_lock(lobj *l) { cpp_script_editor_show_door_lock(l); }
void script_editor_fill_action_list() { cpp_script_editor_fill_action_list(); }
void script_editor_fill_action_lists() { cpp_script_editor_fill_action_lists(); }

void rust_editor_windows_frame() {}
void rust_editor_windows_level_loaded() {}

#endif // RUST_EDITOR_WINDOWS
