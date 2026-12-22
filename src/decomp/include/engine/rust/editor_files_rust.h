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

// The Rust exports (src/rust/pathfinding/src/editor_files.rs) and their counters, in the order of its F_* indexes.
enum {
    RS_EF_EDITOR_DIALOG_SHOW = 0,
    RS_EF_EDITOR_DIALOG_DESTROY,
    RS_EF_EDITOR_DIALOG_HANDLE_EVENT,
    RS_EF_EDITOR_DIALOG_INIT,
    RS_EF_EDITOR_DIALOGS_FREE_CLOSED,
    RS_EF_SCRIPT_WRITE_LEVEL_SCRIPT,
    RS_EF_LEVEL_ITEMS_WRITE_TABLE,
    RS_EF_SCRIPT_WRITE_OBJECTS,
    RS_EF_SCRIPT_CREATE,
    RS_EF_SCRIPT_WRITE_LEVEL_TABLE,
    RS_EF_SCRIPT_EDITOR_EDIT_BUTTON_CB,
    RS_EF_SCRIPT_EDITOR_APPLY_ACTION_PARAMS,
    RS_EF_SCRIPT_SAVE_FILES,
    RS_EF_SCRIPT_EDITOR_ACTION_TYPE_ALLOWED,
    RS_EF_SCRIPT_REMOVE_REDUNDANT_NPC_NAVPOINTS,
    RS_EF_SCRIPT_ACTION_FORMAT,
    RS_EF_SCRIPT_EDITOR_SCRIPT_NAME_CB,
    RS_EF_SCRIPT_EDITOR_DELETE_SELECTED_ACTION,
    RS_EF_SCRIPT_WRITE_NAVPOINT,
    RS_EF_SCRIPT_EDITOR_PARAMS_OK_CB,
    RS_EF_SCRIPT_SAVE,
    RS_EF_SCRIPT_EDITOR_ADD_ACTION_CB,
    RS_EF_SCRIPT_EDITOR_LIST_SCRIPTS_FILTER_CB,
    RS_EF_SCRIPT_EDITOR_SAVE_NAME_CB,
    RS_EF_SCRIPT_EDITOR_PARAMS_WINDOW_CB,
    RS_EF_SCRIPT_EDITOR_SHOW_SCRIPT_DIALOG,
    RS_EF_SCRIPT_CHARACTER_USES_NAVPOINT,
    RS_EF_SCRIPT_EDITOR_ACTION_DOWN_CB,
    RS_EF_SCRIPT_EDITOR_ACTION_UP_CB,
    RS_EF_SCRIPT_EDITOR_LIST_SCRIPTS,
    RS_EF_SCRIPT_EDITOR_SAVE_KIND_RADIO_CB,
    RS_EF_SCRIPT_EDITOR_CLOSE,
    RS_EF_SCRIPT_EDITOR_STORE_STRING,
    RS_EF_SCRIPT_EDITOR_LOAD_SELECTED_SCRIPT,
    RS_EF_SCRIPT_EDITOR_DELETE_ACTION_CB,
    RS_EF_SCRIPT_EDITOR_ACTION_WINDOW_CB,
    RS_EF_SCRIPT_EDITOR_LOAD_LISTBOX_CB,
    RS_EF_SCRIPT_EDITOR_DEFAULT_ACTION_NAVPOINT,
    RS_EF_SCRIPT_EDITOR_CUTSCENE_BUTTON_CB,
    RS_EF_SCRIPT_EDITOR_SAVE_OK_CB,
    RS_EF_SCRIPT_EDITOR_SAVE_BUTTON_CB,
    RS_EF_SCRIPT_EDITOR_ON_LOAD,
    RS_EF_SCRIPT_EDITOR_NEW_LISTBOX_CB,
    RS_EF_SCRIPT_EDITOR_NEW_OK_CB,
    RS_EF_SCRIPT_EDITOR_LOAD_OK_CB,
    RS_EF_SCRIPT_EDITOR_NEW_CANCEL_CB,
    RS_EF_SCRIPT_EDITOR_SAVE_CANCEL_CB,
    RS_EF_SCRIPT_EDITOR_LOAD_CANCEL_CB,
    RS_EF_SCRIPT_EDITOR_PARAMS_CANCEL_CB,
    RS_EF_SCRIPT_EDITOR_CHANGE_CB,
    RS_EF_SCRIPT_EDITOR_LOAD_KIND_RADIO_CB,
    RS_EF_SCRIPT_EDITOR_SYNC_CUTSCENE_BUTTON,
    RS_EF_QSORT_CMP_STRPTR,
    RS_EF_CMD_REMOVE_NAV,
    RS_EF_COUNT,
    RS_EF_EV_DIALOG_EMPTY_TEXT = RS_EF_COUNT,   // editor_dialog_show with zero lines (the C++'s buf unwritten; settled)
    RS_EF_EV_FORMAT_BAD_TYPE,                   // script_action_format with a type above 0x20 (its buf unwritten; settled)
    RS_EF_EV_COUNT,
};
extern "C" {
extern unsigned long long rs_editor_files_counters[RS_EF_EV_COUNT];
extern int rs_editor_files_fault;
ui_window *rs_editor_files_editor_dialog_show(int width, const char *title, const char *text, int buttons, editor_dialog_callback cb0, editor_dialog_callback cb1, editor_dialog_callback cb2, int flags);
void rs_editor_files_editor_dialog_destroy(editor_dialog *d);
bool rs_editor_files_editor_dialog_handle_event(int event, int value);
void rs_editor_files_editor_dialog_init();
void rs_editor_files_editor_dialogs_free_closed();
int rs_editor_files_script_write_level_script(const char *filename, bool level);
int rs_editor_files_level_items_write_table(const char *temp);
bool rs_editor_files_script_write_objects(File *f, Character *c, bool level);
void rs_editor_files_script_create();
int rs_editor_files_script_write_level_table(const char *table, const char *temp);
bool rs_editor_files_script_editor_edit_button_cb(int event, int value);
void rs_editor_files_script_editor_apply_action_params();
int rs_editor_files_script_save_files();
bool rs_editor_files_script_editor_action_type_allowed(int type, Character *c);
void rs_editor_files_script_remove_redundant_npc_navpoints();
void rs_editor_files_script_action_format(char *name, char *args, script_action *a, Character *c);
bool rs_editor_files_script_editor_script_name_cb(int event, int value);
void rs_editor_files_script_editor_delete_selected_action();
void rs_editor_files_script_write_navpoint(File *f, navpoint *np);
bool rs_editor_files_script_editor_params_ok_cb(int event, int value);
void rs_editor_files_script_save(int result);
bool rs_editor_files_script_editor_add_action_cb(int event, int value);
bool rs_editor_files_script_editor_list_scripts_filter_cb(file_find_node *node);
bool rs_editor_files_script_editor_save_name_cb(int event, int value);
bool rs_editor_files_script_editor_params_window_cb(int event, int value);
void rs_editor_files_script_editor_show_script_dialog();
bool rs_editor_files_script_character_uses_navpoint(Character *c, navpoint *np);
bool rs_editor_files_script_editor_action_down_cb(int event, int value);
bool rs_editor_files_script_editor_action_up_cb(int event, int value);
void rs_editor_files_script_editor_list_scripts();
bool rs_editor_files_script_editor_save_kind_radio_cb(int event, int value);
void rs_editor_files_script_editor_close();
void rs_editor_files_script_editor_store_string(script_action *a, const char *s);
bool rs_editor_files_script_editor_load_selected_script();
bool rs_editor_files_script_editor_delete_action_cb(int event, int value);
bool rs_editor_files_script_editor_action_window_cb(int event, int value);
bool rs_editor_files_script_editor_load_listbox_cb(int event, int value);
navpoint *rs_editor_files_script_editor_default_action_navpoint();
bool rs_editor_files_script_editor_cutscene_button_cb(int event, int value);
bool rs_editor_files_script_editor_save_ok_cb(int event, int value);
bool rs_editor_files_script_editor_save_button_cb(int event, int value);
bool rs_editor_files_script_editor_on_load(int event, int value);
bool rs_editor_files_script_editor_new_listbox_cb(int event, int value);
bool rs_editor_files_script_editor_new_ok_cb(int event, int value);
bool rs_editor_files_script_editor_load_ok_cb(int event, int value);
bool rs_editor_files_script_editor_new_cancel_cb(int event, int value);
bool rs_editor_files_script_editor_save_cancel_cb(int event, int value);
bool rs_editor_files_script_editor_load_cancel_cb(int event, int value);
bool rs_editor_files_script_editor_params_cancel_cb(int event, int value);
bool rs_editor_files_script_editor_change_cb(int event, int value);
bool rs_editor_files_script_editor_load_kind_radio_cb(int event, int value);
void rs_editor_files_script_editor_sync_cutscene_button();
int rs_editor_files_qsort_cmp_strptr(const void *a, const void *b);
void rs_editor_files_cmd_remove_nav();
// The shims the Rust calls (modern/rust_editor_files.cpp).
void editor_files_cb_delete_window(ui_window *w);
void editor_files_cb_delete_static(ui_static *s);
void editor_files_cb_delete_button(ui_button *b);
}

#endif // RUST_EDITOR_FILES
#endif // ENGINE_RUST_EDITOR_FILES_RUST_H
