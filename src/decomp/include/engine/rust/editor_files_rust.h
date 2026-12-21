// engine/rust/editor_files_rust.h - the Rust port, round 13, module editor_files (the script editor, part 1: what reads or writes files, the dialogs that change scripts, the message boxes; src/rust/notes/round13-loose.md, 2026-12-21).
// Not original source. Used only with RUST_EDITOR_FILES (tools/link-build.mjs --rust / --rust-check, clang x64).
// The C++ reference bodies: each unit renames only the signature line of a ported function (cpp_<name>; a member moves to the
// class <class>_ef_cpp, derived from the public one with no data of its own; a constructor or destructor body is cpp_ctor /
// cpp_dtor). modern/rust_editor_files.cpp defines the public names again.
#ifndef ENGINE_RUST_EDITOR_FILES_RUST_H
#define ENGINE_RUST_EDITOR_FILES_RUST_H

#include "vsdk/vfile/file.h"
#include "vsdk/ui/window.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/pathfinding.h"
#include "levelscripts/script_internal.h"
#include "summoner/unnamed_script_editor_0x4de0b0.h"
#include "summoner/summoner.h"

#ifdef RUST_EDITOR_FILES

void cpp_editor_dialog_init();
ui_window *cpp_editor_dialog_show(int width, const char *title, const char *text, int buttons, editor_dialog_callback cb0, editor_dialog_callback cb1, editor_dialog_callback cb2, int flags);
bool cpp_editor_dialog_handle_event(int event, int value);
void cpp_editor_dialogs_free_closed();
void cpp_editor_dialog_destroy(editor_dialog *d);
int cpp_qsort_cmp_strptr(const void *a, const void *b);
bool cpp_script_character_uses_navpoint(Character *c, navpoint *np);
void cpp_cmd_remove_nav();
void cpp_script_remove_redundant_npc_navpoints();
void cpp_script_editor_close();
bool cpp_script_editor_save_button_cb(int event, int value);
bool cpp_script_editor_on_load(int event, int value);
bool cpp_script_editor_cutscene_button_cb(int event, int value);
void cpp_script_editor_sync_cutscene_button();
bool cpp_script_editor_add_action_cb(int event, int value);
bool cpp_script_editor_delete_action_cb(int event, int value);
bool cpp_script_editor_action_up_cb(int event, int value);
bool cpp_script_editor_action_down_cb(int event, int value);
bool cpp_script_editor_change_cb(int event, int value);
bool cpp_script_editor_edit_button_cb(int event, int value);
bool cpp_script_editor_new_ok_cb(int event, int value);
bool cpp_script_editor_new_cancel_cb(int event, int value);
bool cpp_script_editor_new_listbox_cb(int event, int value);
bool cpp_script_editor_action_window_cb(int event, int value);
bool cpp_script_editor_save_name_cb(int event, int value);
bool cpp_script_editor_save_kind_radio_cb(int event, int value);
bool cpp_script_editor_save_ok_cb(int event, int value);
bool cpp_script_editor_save_cancel_cb(int event, int value);
bool cpp_script_editor_script_name_cb(int event, int value);
bool cpp_script_editor_load_listbox_cb(int event, int value);
bool cpp_script_editor_load_kind_radio_cb(int event, int value);
bool cpp_script_editor_load_ok_cb(int event, int value);
bool cpp_script_editor_load_cancel_cb(int event, int value);
bool cpp_script_editor_params_window_cb(int event, int value);
bool cpp_script_editor_params_ok_cb(int event, int value);
bool cpp_script_editor_params_cancel_cb(int event, int value);
void cpp_script_editor_store_string(script_action *a, const char *s);
void cpp_script_action_format(char *name, char *args, script_action *a, Character *c);
void cpp_script_editor_show_script_dialog();
void cpp_script_editor_list_scripts();
bool cpp_script_editor_list_scripts_filter_cb(file_find_node *node);
bool cpp_script_editor_action_type_allowed(int type, Character *c);
void cpp_script_editor_delete_selected_action();
void cpp_script_editor_apply_action_params();
void cpp_script_create();
navpoint *cpp_script_editor_default_action_navpoint();
int cpp_script_save_files();
void cpp_script_save(int result);
int cpp_script_write_level_script(const char *filename, bool level);
int cpp_script_write_level_table(const char *table, const char *temp);
int cpp_level_items_write_table(const char *temp);
void cpp_script_write_navpoint(File *f, navpoint *np);
bool cpp_script_write_objects(File *f, Character *c, bool level);
bool cpp_script_editor_load_selected_script();

#endif // RUST_EDITOR_FILES
#endif // ENGINE_RUST_EDITOR_FILES_RUST_H
