// The Rust port, round 13 (docs/future/rust-port.md, 2026-12-21): the glue of the module editor_files (the script editor, part 1: what reads or writes files, the dialogs that change scripts, the message boxes)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_EDITOR_FILES. Not original code.
// Slot: every public name below still forwards to its C++ reference (cpp_<name>), so --rust plays as before. The module's agent
// changes each to the Rust export rs_editor_files_<name>, or in the check build to both sides (rust_glue.h, src/rust/notes/README.md).
#ifdef RUST_EDITOR_FILES

#include "engine/rust/editor_files_rust.h"
#include "experimental/experimental.h"

void editor_dialog_init() { cpp_editor_dialog_init(); }
ui_window *editor_dialog_show(int width, const char *title, const char *text, int buttons, editor_dialog_callback cb0, editor_dialog_callback cb1, editor_dialog_callback cb2, int flags) { return cpp_editor_dialog_show(width, title, text, buttons, cb0, cb1, cb2, flags); }
bool editor_dialog_handle_event(int event, int value) { return cpp_editor_dialog_handle_event(event, value); }
void editor_dialogs_free_closed() { cpp_editor_dialogs_free_closed(); }
void editor_dialog_destroy(editor_dialog *d) { cpp_editor_dialog_destroy(d); }
int qsort_cmp_strptr(const void *a, const void *b) { return cpp_qsort_cmp_strptr(a, b); }
bool script_character_uses_navpoint(Character *c, navpoint *np) { return cpp_script_character_uses_navpoint(c, np); }
void cmd_remove_nav() { cpp_cmd_remove_nav(); }
void script_remove_redundant_npc_navpoints() { cpp_script_remove_redundant_npc_navpoints(); }
void script_editor_close() { cpp_script_editor_close(); }
bool script_editor_save_button_cb(int event, int value) { return cpp_script_editor_save_button_cb(event, value); }
bool script_editor_on_load(int event, int value) { return cpp_script_editor_on_load(event, value); }
bool script_editor_cutscene_button_cb(int event, int value) { return cpp_script_editor_cutscene_button_cb(event, value); }
void script_editor_sync_cutscene_button() { cpp_script_editor_sync_cutscene_button(); }
bool script_editor_add_action_cb(int event, int value) { return cpp_script_editor_add_action_cb(event, value); }
bool script_editor_delete_action_cb(int event, int value) { return cpp_script_editor_delete_action_cb(event, value); }
bool script_editor_action_up_cb(int event, int value) { return cpp_script_editor_action_up_cb(event, value); }
bool script_editor_action_down_cb(int event, int value) { return cpp_script_editor_action_down_cb(event, value); }
bool script_editor_change_cb(int event, int value) { return cpp_script_editor_change_cb(event, value); }
bool script_editor_edit_button_cb(int event, int value) { return cpp_script_editor_edit_button_cb(event, value); }
bool script_editor_new_ok_cb(int event, int value) { return cpp_script_editor_new_ok_cb(event, value); }
bool script_editor_new_cancel_cb(int event, int value) { return cpp_script_editor_new_cancel_cb(event, value); }
bool script_editor_new_listbox_cb(int event, int value) { return cpp_script_editor_new_listbox_cb(event, value); }
bool script_editor_action_window_cb(int event, int value) { return cpp_script_editor_action_window_cb(event, value); }
bool script_editor_save_name_cb(int event, int value) { return cpp_script_editor_save_name_cb(event, value); }
bool script_editor_save_kind_radio_cb(int event, int value) { return cpp_script_editor_save_kind_radio_cb(event, value); }
bool script_editor_save_ok_cb(int event, int value) { return cpp_script_editor_save_ok_cb(event, value); }
bool script_editor_save_cancel_cb(int event, int value) { return cpp_script_editor_save_cancel_cb(event, value); }
bool script_editor_script_name_cb(int event, int value) { return cpp_script_editor_script_name_cb(event, value); }
bool script_editor_load_listbox_cb(int event, int value) { return cpp_script_editor_load_listbox_cb(event, value); }
bool script_editor_load_kind_radio_cb(int event, int value) { return cpp_script_editor_load_kind_radio_cb(event, value); }
bool script_editor_load_ok_cb(int event, int value) { return cpp_script_editor_load_ok_cb(event, value); }
bool script_editor_load_cancel_cb(int event, int value) { return cpp_script_editor_load_cancel_cb(event, value); }
bool script_editor_params_window_cb(int event, int value) { return cpp_script_editor_params_window_cb(event, value); }
bool script_editor_params_ok_cb(int event, int value) { return cpp_script_editor_params_ok_cb(event, value); }
bool script_editor_params_cancel_cb(int event, int value) { return cpp_script_editor_params_cancel_cb(event, value); }
void script_editor_store_string(script_action *a, const char *s) { cpp_script_editor_store_string(a, s); }
void script_action_format(char *name, char *args, script_action *a, Character *c) { cpp_script_action_format(name, args, a, c); }
void script_editor_show_script_dialog() { cpp_script_editor_show_script_dialog(); }
void script_editor_list_scripts() { cpp_script_editor_list_scripts(); }
bool script_editor_list_scripts_filter_cb(file_find_node *node) { return cpp_script_editor_list_scripts_filter_cb(node); }
bool script_editor_action_type_allowed(int type, Character *c) { return cpp_script_editor_action_type_allowed(type, c); }
void script_editor_delete_selected_action() { cpp_script_editor_delete_selected_action(); }
void script_editor_apply_action_params() { cpp_script_editor_apply_action_params(); }
void script_create() { cpp_script_create(); }
navpoint *script_editor_default_action_navpoint() { return cpp_script_editor_default_action_navpoint(); }
int script_save_files() { return cpp_script_save_files(); }
void script_save(int result) { cpp_script_save(result); }
int script_write_level_script(const char *filename, bool level) { return cpp_script_write_level_script(filename, level); }
int script_write_level_table(const char *table, const char *temp) { return cpp_script_write_level_table(table, temp); }
int level_items_write_table(const char *temp) { return cpp_level_items_write_table(temp); }
void script_write_navpoint(File *f, navpoint *np) { cpp_script_write_navpoint(f, np); }
bool script_write_objects(File *f, Character *c, bool level) { return cpp_script_write_objects(f, c, level); }
bool script_editor_load_selected_script() { return cpp_script_editor_load_selected_script(); }

void rust_editor_files_frame() {}
void rust_editor_files_level_loaded() {}

#endif // RUST_EDITOR_FILES
