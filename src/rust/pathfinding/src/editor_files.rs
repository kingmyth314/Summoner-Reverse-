//! Round 13 of the parallel Rust port (2026-12-21): the script editor, part 1 (module editor_files): what reads or
//! writes files (the level script, the level table, level_items.tbl; Save and Load and their windows), `remove_nav`, the
//! dialogs that change scripts (new action, the action window, the parameter window, `script_create`, up / down /
//! delete, the cutscene script button, `script_action_format`, `script_editor_store_string`) and the message boxes of
//! `game/unnamed_editor_dialogs_0x430bc0.cpp`. Notes: src/rust/notes/editor_files.md.
//!
//! Every function is the C++ of `game/unnamed_script_editor_0x4de0b0.cpp` / `unnamed_editor_dialogs_0x430bc0.cpp`
//! (their `cpp_<name>` bodies under RUST_EDITOR_FILES) statement for statement, with the calls the clang compile of
//! that C++ makes, in its order (checked against `llvm-objdump -r` of the unit's object, 2026-12-21):
//! - calls out of the unit, and calls of the unit's other functions (this lane's too), go to the public C++ names
//!   (mangled `link_name`s; `crate::editor_shared` for the lanes' functions): so a nested call is the glue's, as the
//!   C++'s is, and a stored callback is the same address;
//! - the C runtime (sprintf, strcpy, _stricmp, qsort ...) is called directly, as the C++ does, so every formatted
//!   number is the same text;
//! - the editor's and the game's data are the C++ objects, reached by their plain names; field offsets are the 64-bit
//!   layout, asserted in `include/engine/rust/editor_files_rust.h` (`EF_OFF_*`).
//! Frame objects (`File`, `TextFile`, a `file_find_list`) are constructed and destroyed through their public
//! constructors and destructors (devices.md, device 1), in the C++'s order on every path. `new` / `delete` of the
//! dialogs' window and gadgets: `operator new` and the public constructors directly; the deletes of a window, a static
//! and a button (their destructors are inline in the C++ unit) through the glue's shims `editor_files_cb_delete_*`.
//!
//! Round 17 (2026-12-25): the editor's save bugs are fixed here (`EDITOR_FIX: <id>`; notes/r17-edbug1.md), so the bodies marked so are no
//! longer the C++'s; the two shared tables are rewritten by `editor_tables.rs`.
//!
//! Never-written reads of the original (settled here and, under `RUST_EDITOR_FILES || SETTLE_UNINIT`, in the C++):
//! editor_dialog_show's `buf` with an empty text (zero lines); script_action_format's `buf` for a type above 0x20.
#![cfg(not(test))] // it calls C names (cargo test links no C++: src/rust/notes/devices.md)
#![allow(non_upper_case_globals, non_snake_case, static_mut_refs, clippy::missing_safety_doc, dead_code)]

use core::ffi::{c_char, c_int, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};

use crate::editor_keep::keep;
use alloc::{ffi::CString, vec, vec::Vec};
use crate::editor_backup::game as backup;
use crate::editor_shared as sh;
use crate::editor_tables as tables;

// ---- Counters -------------------------------------------------------------------------------------------------------

pub const F_EDITOR_DIALOG_SHOW: usize = 0;
pub const F_EDITOR_DIALOG_DESTROY: usize = 1;
pub const F_EDITOR_DIALOG_HANDLE_EVENT: usize = 2;
pub const F_EDITOR_DIALOG_INIT: usize = 3;
pub const F_EDITOR_DIALOGS_FREE_CLOSED: usize = 4;
pub const F_SCRIPT_WRITE_LEVEL_SCRIPT: usize = 5;
pub const F_LEVEL_ITEMS_WRITE_TABLE: usize = 6;
pub const F_SCRIPT_WRITE_OBJECTS: usize = 7;
pub const F_SCRIPT_CREATE: usize = 8;
pub const F_SCRIPT_WRITE_LEVEL_TABLE: usize = 9;
pub const F_EDIT_BUTTON_CB: usize = 10;
pub const F_APPLY_ACTION_PARAMS: usize = 11;
pub const F_SCRIPT_SAVE_FILES: usize = 12;
pub const F_ACTION_TYPE_ALLOWED: usize = 13;
pub const F_REMOVE_REDUNDANT_NPC_NAVPOINTS: usize = 14;
pub const F_SCRIPT_ACTION_FORMAT: usize = 15;
pub const F_SCRIPT_NAME_CB: usize = 16;
pub const F_DELETE_SELECTED_ACTION: usize = 17;
pub const F_SCRIPT_WRITE_NAVPOINT: usize = 18;
pub const F_PARAMS_OK_CB: usize = 19;
pub const F_SCRIPT_SAVE: usize = 20;
pub const F_ADD_ACTION_CB: usize = 21;
pub const F_LIST_SCRIPTS_FILTER_CB: usize = 22;
pub const F_SAVE_NAME_CB: usize = 23;
pub const F_PARAMS_WINDOW_CB: usize = 24;
pub const F_SHOW_SCRIPT_DIALOG: usize = 25;
pub const F_CHARACTER_USES_NAVPOINT: usize = 26;
pub const F_ACTION_DOWN_CB: usize = 27;
pub const F_ACTION_UP_CB: usize = 28;
pub const F_LIST_SCRIPTS: usize = 29;
pub const F_SAVE_KIND_RADIO_CB: usize = 30;
pub const F_CLOSE: usize = 31;
pub const F_STORE_STRING: usize = 32;
pub const F_LOAD_SELECTED_SCRIPT: usize = 33;
pub const F_DELETE_ACTION_CB: usize = 34;
pub const F_ACTION_WINDOW_CB: usize = 35;
pub const F_LOAD_LISTBOX_CB: usize = 36;
pub const F_DEFAULT_ACTION_NAVPOINT: usize = 37;
pub const F_CUTSCENE_BUTTON_CB: usize = 38;
pub const F_SAVE_OK_CB: usize = 39;
pub const F_SAVE_BUTTON_CB: usize = 40;
pub const F_ON_LOAD: usize = 41;
pub const F_NEW_LISTBOX_CB: usize = 42;
pub const F_NEW_OK_CB: usize = 43;
pub const F_LOAD_OK_CB: usize = 44;
pub const F_NEW_CANCEL_CB: usize = 45;
pub const F_SAVE_CANCEL_CB: usize = 46;
pub const F_LOAD_CANCEL_CB: usize = 47;
pub const F_PARAMS_CANCEL_CB: usize = 48;
pub const F_CHANGE_CB: usize = 49;
pub const F_LOAD_KIND_RADIO_CB: usize = 50;
pub const F_SYNC_CUTSCENE_BUTTON: usize = 51;
pub const F_QSORT_CMP_STRPTR: usize = 52;
pub const F_CMD_REMOVE_NAV: usize = 53;
pub const F_COUNT: usize = 54;
/// Events after the functions: the never-written reads met (settled), counted.
pub const EV_DIALOG_EMPTY_TEXT: usize = 54;
pub const EV_FORMAT_BAD_TYPE: usize = 55;
pub const EV_COUNT: usize = 56;

rs_counters!(rs_editor_files_counters, EditorFilesCounters, EV_COUNT);


// ---- The 64-bit layout (asserted by the glue header: EF_OFF_*) ---------------------------------------------------------

// script_action (0x20)
const SA_SIZE: usize = 0x20;
const SA_TYPE: usize = 0x0;
const SA_NAV: usize = 0x8;
const SA_TEXT: usize = 0x10; // a 32-bit pointer (PTR32)
const SA_ARG0C: usize = 0x14;
const SA_ARG10: usize = 0x18;
const SA_FLAG14: usize = 0x1c;
// script_object (0x708)
const SO_SIZE: usize = 0x708;
const SO_END_MODE: usize = 0x0;
const SO_ACTIONS: usize = 0x8;
const SO_NUM_ACTIONS: usize = 0x6d4;
const SO_CUR_ACTION: usize = 0x6d8;
const SO_HANDLE: usize = 0x6dc;
const SO_HIDDEN: usize = 0x6e1;
const SO_TRIGGER_LEVEL: usize = 0x6e4;
const SO_TRIGGER: usize = 0x6e8;
// navpoint (0x30)
const NP_SIZE: usize = 0x30;
const NP_NAME: usize = 0x0;
const NP_HEADING: usize = 0x10;
const NP_POS: usize = 0x14;
const NP_LAYER: usize = 0x20;
const NP_TYPE: usize = 0x28;
// Character
const CH_TYPE: usize = 0x18;
const CH_START_NAVPOINT: usize = 0x40;
const CH_HANDLE: usize = 0x90;
const CH_LIVE_NEXT: usize = 0x330;
const CH_FLAGS: usize = 0x340;
const CH_LOCO_ANIMS: usize = 0x610;
const CH_LEVEL: usize = 0x664; // short
const CH_CUTSCENE_OBJECT: usize = 0x744;
const CH_SCRIPT_OBJECT: usize = 0x748;
const CH_INFO: usize = 0x788;
// char_info
const CI_NAME: usize = 0x0;
const CI_SPECIES: usize = 0x20;
const CI_TEAM: usize = 0xe0;
// move_info
const MI_ANIM: usize = 0x10;
const MI_ID: usize = 0x1c;
// door_info / sound_ref
const DI_STATE: usize = 0x54;
const DI_LOCK: usize = 0x58;
const DI_KEY: usize = 0x5c; // a 32-bit pointer (PTR32)
const DI_OPEN_SOUND: usize = 0x60;
const DI_CLOSE_SOUND: usize = 0x70;
const SR_NAME: usize = 0x0;
const SR_PARAMS: usize = 0xc;
// lobj (0x90), s3d_level
const LOBJ_SIZE: usize = 0x90;
const LOBJ_NAME: usize = 0x0;
const LOBJ_FLAGS: usize = 0x10;
const S3D_NUM_MESHES: usize = 0x38;
const S3D_MESHES: usize = 0x40;
// lc_entry (0x110)
const LC_SIZE: usize = 0x110;
const LC_OBJECT: usize = 0x0;
const LC_NAME: usize = 0x8;
const LC_GOLD: usize = 0x10c;
// level_ambient (0x10), snd_sound (0x40)
const LA_SIZE: usize = 0x10;
const LA_EMITTER: usize = 0x0;
const LA_POS: usize = 0x4;
const SND_SIZE: usize = 0x40;
const SND_NAME: usize = 0x0;
const SND_VOLUME: usize = 0x28;
const SND_MIN_RANGE: usize = 0x2c;
const SND_ROLLOFF: usize = 0x34;
// level_item_rec (0x80), ItemType (0x148), level_script_info (0x78)
const LI_SIZE: usize = 0x80;
const LI_NAME: usize = 0x0;
const LI_SCRIPT: usize = 0x20;
const LI_TYPE: usize = 0x40;
const LI_COUNT: usize = 0x48;
const LI_NAVPOINT: usize = 0x50;
const LI_FLAG_LEVEL: usize = 0x58;
const LI_FLAG: usize = 0x5c;
const IT_SIZE: usize = 0x148;
const IT_NAME: usize = 0x0;
const LSI_SIZE: usize = 0x78;
const LSI_NAME: usize = 0x0;
// file_find_node, editor_dialog (0x60)
const FF_NEXT: usize = 0x0;
const FF_PREV: usize = 0x8;
const FF_NAME: usize = 0x10;
const ED_SIZE: usize = 0x60;
const ED_NEXT: usize = 0x0;
const ED_PREV: usize = 0x8;
const ED_CLOSED: usize = 0x10;
const ED_WINDOW: usize = 0x18;
const ED_TITLE: usize = 0x20;
const ED_TEXT: usize = 0x28;
const ED_BUTTONS: usize = 0x30;
const ED_CALLBACKS: usize = 0x48;
// the gadgets
const UI_ID: usize = 0x124;
const UI_CALLBACK: usize = 0x260;
const UIW_SIZE: usize = 0x568;
const UIW_NEXT: usize = 0x558;
const UIW_PREV: usize = 0x560;
const UIS_SIZE: usize = 0x420;
const UIS_FONT: usize = 0x3c0;
const UIS_COLORS: usize = 0x3c8;
const UIB_SIZE: usize = 0x498;
const UIB_FONT: usize = 0x3c8;
const UII_SIZE: usize = 0x5f8;
const UII_MAX_LENGTH: usize = 0x5c0;
const LB_HSCROLL: usize = 0x304;
const LB_VSCROLL: usize = 0x308;
const LB_ENTRIES: usize = 0x318;
const LE_NEXT: usize = 0x10;
const LE_PREV: usize = 0x18;
const LE_Y: usize = 0x20;
const LE_TEXT: usize = 0x40;
const LE_DATA: usize = 0x48;
// script_editor_pick, script_action_defaults (0xc), cutscene, level_info
const PK_KIND: usize = 0x0;
const PK_OBJECT: usize = 0x40;
const AD_SIZE: usize = 0xc;
const AD_ARG0C: usize = 0x0;
const AD_ARG10: usize = 0x4;
const AD_FLAG14: usize = 0x8;
const AD_NEEDS_NAV: usize = 0x9;
const AD_HAS_PARAMS: usize = 0xa;
const CS_PATH_ID: usize = 0x8;
const LV_FILENAME: usize = 0x0;
pub(crate) const LV_SCRIPT_NAME: usize = 0x20;
// frame objects
const FILE_SIZE: usize = 0x118;
const TEXTFILE_SIZE: usize = 0x58;

// Constants of the C++.
const UI_EVENT_PRESSED: c_int = 0x0c;
const UI_EVENT_LIST_SELECT: c_int = 0x18;
const UI_EVENT_LIST_DBLCLICK: c_int = 0x19;
const UI_NO_ID: c_int = -99998;
const UI_WINDOW_MODAL: c_int = 0x20;
const PATH_ANY: c_int = 9999999;
const KEY_ESC: c_int = 0x01;
const KEY_TAB: c_int = 0x0f;
const KEY_ENTER: c_int = 0x1c;
const SE_PICK_NONE: c_int = 0;
const SE_PICK_CHARACTER: c_int = 1;
const SE_PICK_NAVPOINT: c_int = 2;
const NAVPOINT_TYPE_LEVEL: c_int = 0;
const NAVPOINT_TYPE_CUTSCENE: c_int = 1;
const NAVPOINT_TYPE_AMBIENT: c_int = 3;
const NUM_SCRIPT_ACTIONS: c_int = 33;
const NUM_LOCO_ANIMS: usize = 18;
const MAX_SCRIPT_OBJECTS: c_int = 200;
const MAX_CUTSCENE_SCRIPT_OBJECTS: c_int = 32;
const EDITOR_DIALOG_OK: c_int = 0;
const EDITOR_DIALOG_OK_CANCEL: c_int = 1;
const EDITOR_DIALOG_RETRY_CANCEL: c_int = 2;
const EDITOR_DIALOG_YES_NO: c_int = 3;
const EDITOR_DIALOG_YES_NO_CANCEL: c_int = 4;
const EDITOR_DIALOG_MAX_LINES: c_int = 10;

// Action types (script_internal.h).
const A_WALK_TO: c_int = 0x00;
const A_RUN_TO: c_int = 0x01;
const A_MOVE_THROUGH: c_int = 0x02;
const A_WAIT_AT: c_int = 0x03;
const A_WANDER: c_int = 0x04;
const A_WANDER_FOR: c_int = 0x05;
const A_DO_STATE: c_int = 0x06;
const A_PLAY_ACTION: c_int = 0x07;
const A_PLAY_MVF: c_int = 0x08;
const A_PLAY_EFFECT: c_int = 0x09;
const A_TURN_HOSTILE: c_int = 0x0a;
const A_WAIT_GO: c_int = 0x0b;
const A_SAY: c_int = 0x0c;
const A_DIE: c_int = 0x0d;
const A_LABEL: c_int = 0x0e;
const A_GOTO: c_int = 0x0f;
const A_NO_BLOCK: c_int = 0x10;
const A_TRIGGER: c_int = 0x11;
const A_TRIGGER_NAV: c_int = 0x12;
const A_TRIGGER_VISIT: c_int = 0x13;
const A_TELEPORT_TO: c_int = 0x14;
const A_PASS_GO: c_int = 0x15;
const A_SHOW_HIDE: c_int = 0x16;
const A_SYNCH: c_int = 0x17;
const A_SYNCH_TELEPORT: c_int = 0x18;
const A_FOLLOW: c_int = 0x19;
const A_COMBAT_MODE: c_int = 0x1a;
const A_MOUNT_ANIM: c_int = 0x1b;
const A_DISMOUNT_ANIM: c_int = 0x1c;
const A_REPLACE_WEAPON: c_int = 0x1d;
const A_GUARD_SPLINE: c_int = 0x1e;
const A_REPLACE_ARMOR: c_int = 0x1f;
const A_ONE_HAND: c_int = 0x20;

// ---- The C++ the module calls ------------------------------------------------------------------------------------------

type Cb = Option<unsafe extern "C" fn(c_int, c_int) -> bool>;

extern "C" {
    // The editor's data (game/unnamed_script_editor_0x4de0b0.cpp), by plain names. Objects whose type the module does
    // not need are declared as a byte and used by address.
    static mut script_editor_cutscene_button: u8;
    static mut script_editor_window: u8;
    static mut script_editor_action_window: u8;
    static mut script_editor_save_window: u8;
    static mut script_editor_load_window: u8;
    static mut script_editor_ambient_window: u8;
    static mut script_editor_params_window: u8;
    static mut script_editor_new_window: u8;
    static mut script_editor_choice_window: u8;
    static mut script_editor_door_window: u8;
    static mut script_editor_creature_window: u8;
    static mut script_editor_level_item_window: u8;
    static mut script_editor_door_lock_window: u8;
    static mut script_editor_save_button: u8;
    static mut script_editor_load_button: u8;
    static mut script_editor_new_button: u8;
    static mut script_editor_append_action_button: u8;
    static mut script_editor_insert_action_button: u8;
    static mut script_editor_delete_action_button: u8;
    static mut script_editor_action_up_button: u8;
    static mut script_editor_action_down_button: u8;
    static mut script_editor_change_button: u8;
    static mut script_editor_action_ok_button: u8;
    static mut script_editor_action_cancel_button: u8;
    static mut script_editor_params_ok_button: u8;
    static mut script_editor_params_cancel_button: u8;
    static mut script_editor_save_ok_button: u8;
    static mut script_editor_save_cancel_button: u8;
    static mut script_editor_load_ok_button: u8;
    static mut script_editor_load_cancel_button: u8;
    static mut script_editor_action_listbox: u8;
    static mut script_editor_action_type_listbox: u8;
    static mut script_editor_new_listbox: u8;
    static mut script_editor_load_listbox: u8;
    static mut script_editor_save_level_radio: u8;
    static mut script_editor_save_cutscene_radio: u8;
    static mut script_editor_load_level_radio: u8;
    static mut script_editor_save_name_inputbox: u8;
    static mut script_editor_save_filename_inputbox: u8;
    static mut script_editor_load_name_inputbox: u8;
    static mut script_editor_param_labels: u8;
    static mut script_editor_param_inputboxes: u8;
    static mut script_editor_sel: u8;
    static mut script_editor_hover: u8;
    static mut script_editor_cur_script: *mut c_void;
    static mut script_editor_cur_action: *mut c_void;
    static mut script_editor_sel_action_index: c_int;
    static mut script_editor_action_list_kind: c_int;
    static mut script_editor_param_field_count: c_int;
    static mut script_editor_new_selection: c_int;
    static mut script_editor_insert_action: bool;
    static mut script_editor_lists_dirty: bool;
    static mut script_editor_ui_created: bool;
    static mut script_ambients_dirty: bool;
    static mut script_level_items_dirty: bool;
    static mut script_editor_alloc_pool: u8;
    static mut script_editor_alloc_pool_buffer: u8;
    static mut script_action_default_table: u8;
    // game/unnamed_editor_dialogs_0x430bc0.cpp
    static mut editor_dialog_colors: u8;
    static mut editor_dialog_count: c_int;
    static mut editor_dialog_list: u8;

    // The game's data.
    static mut script_objects: u8;
    static mut script_object_count: c_int;
    static mut cutscene_script_objects: u8;
    static mut cutscene_script_object_count: c_int;
    static mut navpoints: u8;
    static mut navpoint_count: c_int;
    static mut cutscene_navpoints: u8;
    static mut cutscene_navpoint_count: c_int;
    static mut living_list: u8;
    static mut living_list_inactive: u8;
    static script_action_names: [*const c_char; 33];
    static locomotion_anim_names: [*const c_char; 18];
    static script_navpoint_type_names: [*const c_char; 4];
    static team_names: [*const c_char; 4];
    static mut item_types: u8;
    static mut level_script_table: u8;
    static mut cur_level_index: c_int;
    static mut level_info: u8;
    static mut level_is_town: bool;
    static mut level_s3d: u8;
    static mut lc_entries: u8;
    static mut lc_entry_count: c_int;
    static mut level_ambients: u8;
    static mut level_ambient_count: c_int;
    static mut sounds: u8;
    static mut level_items: u8;
    static mut level_item_count: c_int;
    static mut string_buffer: [c_char; 1];
    static mut cutscene_script_stringpool: u8;
    static mut level_script_stringpool: u8;
    static mut font_small: c_int;
    static mut path_scripts: c_int;
    static mut path_tables: c_int;
    static mut path_tables_levels: c_int;
    static mut the_cutscene: u8;
    static mut game_camera: u8;
    static mut cur_character: *mut c_void;
    static mut ui_key: c_int;
    static mut ui_current_gadget: *mut c_void;

    // The C runtime.
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strstr(s: *const c_char, t: *const c_char) -> *mut c_char;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int);

    // The glue's shims (modern/rust_editor_files.cpp): the deletes whose destructors are inline in the C++ unit.
    fn editor_files_cb_delete_window(w: *mut c_void);
    fn editor_files_cb_delete_static(s: *mut c_void);
    fn editor_files_cb_delete_button(b: *mut c_void);
}
use crate::glue::cfmt::{atoi, sprintf};

// The public C++ names (mangled).
extern "C" {
    #[link_name = "rs_allocators_delete"] fn op_delete(p: *mut c_void);
    #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut c_int, h: *mut c_int, s: *const c_char, len: c_int, font: c_int);
    #[link_name = "rs_gr2d_split_str"] fn gr_split_str(lens: *mut c_int, offs: *mut c_int, s: *const c_char, max_w: c_int, max_lines: c_int, ignore: c_char, font: c_int) -> c_int;
    #[link_name = "rs_gr2d_screen_width"] fn gr_screen_width() -> c_int;
    #[link_name = "rs_gr2d_screen_height"] fn gr_screen_height() -> c_int;
    #[link_name = "rs_ctor_ui_window"] fn ui_window_ctor(w: *mut c_void);
    #[link_name = "rs_ui_window_init"] fn ui_window_init(w: *mut c_void, x: c_int, y: c_int, wd: c_int, h: c_int, id: c_int, flags: c_int);
    #[link_name = "rs_ctor_ui_static"] fn ui_static_ctor(s: *mut c_void);
    #[link_name = "rs_ui_gadget_static_create"] fn ui_static_create(s: *mut c_void, parent: *mut c_void, x: c_int, y: c_int, w: c_int, h: c_int, id: c_int, owned: bool);
    #[link_name = "rs_ui_gadget_static_set_text"] fn ui_static_set_text(s: *mut c_void, t: *const c_char);
    #[link_name = "rs_ctor_ui_button"] fn ui_button_ctor(b: *mut c_void);
    #[link_name = "rs_ui_gadget_button_create"] fn ui_button_create(b: *mut c_void, parent: *mut c_void, x: c_int, y: c_int, w: c_int, h: c_int, id: c_int, flags: c_int, owned: bool);
    #[link_name = "rs_ui_gadget_button_set_text"] fn ui_button_set_text(b: *mut c_void, t: *const c_char);
    #[link_name = "rs_ui_gadget_button_press"] fn ui_button_press(b: *mut c_void);
    #[link_name = "rs_ui_widgets_el_set_hidden"] fn ui_element_set_hidden(e: *mut c_void, h: bool);
    #[link_name = "rs_ui_widgets_el_set_visible"] fn ui_element_set_visible(e: *mut c_void, v: bool);
    #[link_name = "rs_ui_widgets_el_set_enabled"] fn ui_element_set_enabled(e: *mut c_void, v: bool);
    #[link_name = "rs_ui_widgets_el_set_disabled"] fn ui_element_set_disabled(e: *mut c_void, v: bool);
    #[link_name = "rs_ui_gadget_is_shown"] fn ui_gadget_is_shown(g: *mut c_void) -> bool;
    #[link_name = "rs_ui_widgets_cb_is_checked"] fn ui_checkbox_is_checked(c: *mut c_void) -> bool;
    #[link_name = "rs_ui_widgets_cb_set_checked"] fn ui_checkbox_set_checked(c: *mut c_void, v: bool);
    #[link_name = "rs_game_misc_cutscene_script_is_active"] fn cutscene_script_is_active() -> bool;
    #[link_name = "rs_game_misc_cutscene_script_unload"] fn cutscene_script_unload();
    #[link_name = "rs_path_assets_cutscene_script_load"] fn cutscene_script_load(name: *const c_char) -> bool;
    #[link_name = "rs_cutscene_unload"] fn cutscene_unload(c: *mut c_void);
    #[link_name = "rs_cutscene_set_data_path"] fn cutscene_set_data_path(c: *mut c_void, name: *const c_char) -> c_int;
    #[link_name = "rs_ls_common_level_script_reload"] fn level_script_reload();
    #[link_name = "rs_ui_widgets_pop_group"] fn ui_pop_group();
    #[link_name = "rs_level_load_game_pause"] fn game_pause(a: c_int, b: c_int);
    #[link_name = "rs_item_type_find"] fn item_type_find(name: *const c_char) -> c_int;
    #[link_name = "rs_path_assets_charinfo_load_script_anim"] fn charinfo_load_script_anim(info: *mut c_void, name: *const c_char, path_id: c_int) -> c_int;
    #[link_name = "rs_parse_strings_int_to_string"] fn int_to_string(buf: *mut c_char, size: c_int, v: c_int) -> *mut c_char;
    #[link_name = "rs_ls_common_str_copy_append_32"] fn str_copy_append_32(out: *mut c_char, base: *const c_char, suffix: *const c_char);
    #[link_name = "rs_ls_common_filename_has_cscript_suffix"] fn filename_has_cscript_suffix(name: *const c_char) -> bool;
    #[link_name = "rs_parse_strings_vector3_to_cstr"] fn vector3_to_cstr(buf: *mut c_char, n: c_int, v: *const c_void, prec: c_int);
    #[link_name = "rs_parse_strings_matrix3_to_cstr"] fn matrix3_to_cstr(buf: *mut c_char, n: c_int, m: *const c_void, prec: c_int);
    // File, TextFile (device 1's public constructors and destructors)
    #[link_name = "rs_vfile_File_get_attributes"] fn File_get_attributes(f: *mut c_void, name: *const c_char, path_id: c_int) -> c_int;
}
#[inline(always)]
unsafe fn op_new(n: usize) -> *mut c_void { crate::allocators::rs_allocators_new(n as _) }
#[inline(always)]
unsafe fn Color_set(c: *mut c_void, r: c_int, g: c_int, b: c_int, a: c_int) { crate::gr2d::rs_gr2d_color_set(c.cast(), r, g, b, a) }
#[inline(always)]
unsafe fn ui_window_dtor(w: *mut c_void) { crate::ui_window::rs_ui_window_dtor(w.cast()) }
#[inline(always)]
unsafe fn ui_window_is_disabled(w: *mut c_void) -> bool { crate::ui_window::rs_ui_window_is_disabled(w.cast()) }
#[inline(always)]
unsafe fn ui_gadget_set_focus(g: *mut c_void) { crate::ui_gadget::rs_ui_gadget_set_focus(g.cast()) }
#[inline(always)]
unsafe fn ui_inputbox_get_text(i: *mut c_void) -> *mut c_char { crate::ui_widgets::rs_ui_widgets_ib_get_text(i).cast() }
#[inline(always)]
unsafe fn ui_inputbox_set_text(i: *mut c_void, t: *const c_char) -> c_int { crate::ui_widgets::rs_ui_widgets_ib_set_text(i, t.cast()) }
#[inline(always)]
unsafe fn cutscene_script_table() -> *mut c_char { crate::game_misc::cutscene::rs_game_misc_cutscene_script_table().cast() }
#[inline(always)]
unsafe fn camera_set_target(cam: *mut c_void, c: *mut c_void) { crate::camera::rs_camera_set_target(cam.cast(), c) }
#[inline(always)]
unsafe fn character_is_serpent_part(c: *mut c_void) -> bool { crate::boss_ai::rs_character_is_serpent_part(c.cast()) }
#[inline(always)]
unsafe fn Character_get_name(c: *mut c_void) -> *mut c_char { crate::char_records::game::rs_char_records_get_name(c.cast()) }
#[inline(always)]
unsafe fn Character_get_team(c: *mut c_void) -> c_int { crate::char_records::game::rs_char_records_get_team(c.cast()) }
#[inline(always)]
unsafe fn StringPool_Add(p: *mut c_void, s: *const c_char) -> *mut c_char { crate::files::rs_files_sp_add(p.cast(), s.cast()).cast() }
#[inline(always)]
unsafe fn charinfo_find_move_any(info: *mut c_void, anim: c_int, loaded: bool) -> *mut c_void { crate::characterinfo::rs_characterinfo_charinfo_find_move_any(info.cast(), anim, loaded).cast() }
#[inline(always)]
unsafe fn charinfo_find_move(info: *mut c_void, cat: c_int, id: c_int, loaded: bool) -> *mut c_void { crate::characterinfo::rs_characterinfo_charinfo_find_move(info.cast(), cat, id, loaded).cast() }
#[inline(always)]
unsafe fn file_find_files(list: *mut c_void, path_id: c_int, pattern: *const c_char, flags: c_int, cb: *const c_void) { crate::vfile::rs_vfile_file_find_files(list.cast(), path_id, pattern.cast(), flags, core::mem::transmute(cb)) }
#[inline(always)]
unsafe fn item_create_weapon(t: c_int) -> *mut c_void { crate::items::rs_item_create_weapon(t).cast() }
#[inline(always)]
unsafe fn character_equip_item(o1: *mut *mut c_void, o2: *mut *mut c_void, c: *mut c_void, slot: c_int, item: *mut c_void) { crate::party_inventory::rs_character_equip_item(o1.cast(), o2.cast(), c.cast(), slot, item.cast()) }
#[inline(always)]
unsafe fn item_free(i: *mut c_void) { crate::items::rs_item_free(i.cast()) }
#[inline(always)]
unsafe fn door_from_lobj(l: *mut c_void) -> *mut c_void { crate::goals_doors::rs_goals_doors_door_from_lobj(l.cast()).cast() }
#[inline(always)]
unsafe fn NoRlsAllocPool_Alloc(p: *mut c_void, n: c_int) -> *mut c_void { crate::allocators::rs_allocators_NoRlsAllocPool_Alloc(p.cast(), n) }
#[inline(always)]
unsafe fn NoRlsAllocPool_Init(p: *mut c_void, buf: *mut c_void, n: c_int) { crate::allocators::rs_allocators_NoRlsAllocPool_Init(p.cast(), buf, n) }
#[inline(always)]
unsafe fn matrix_set_from_angles(m: *mut c_void, p: f32, b: f32, h: f32) { crate::matrix::rs_matrix_set_from_angles(m.cast(), p, b, h) }
#[inline(always)]
unsafe fn File_ctor(f: *mut c_void) { crate::file_objects::rs_file_objects_File_ctor(f.cast()) }
#[inline(always)]
unsafe fn File_dtor(f: *mut c_void) { crate::file_objects::rs_file_objects_File_dtor(f.cast()) }
#[inline(always)]
unsafe fn File_find(f: *mut c_void, name: *const c_char, path_id: c_int) -> bool { crate::vfile::rs_vfile_File_find(f.cast(), name.cast(), path_id) }
#[inline(always)]
unsafe fn File_open(f: *mut c_void, name: *const c_char, mode: c_int, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_open(f.cast(), name.cast(), mode, path_id) }
#[inline(always)]
unsafe fn File_close(f: *mut c_void) -> c_int { crate::vfile::rs_vfile_File_close(f.cast()) }
#[inline(always)]
unsafe fn File_write_line(f: *mut c_void, text: *const c_char, len: c_int) { crate::vfile::rs_vfile_File_write_line(f.cast(), text.cast(), len) }
#[inline(always)]
unsafe fn File_Delete(f: *mut c_void, name: *const c_char, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_Delete(f.cast(), name.cast(), path_id) }
#[inline(always)]
unsafe fn File_make_backup(f: *mut c_void, new_name: *const c_char, name: *const c_char, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_make_backup(f.cast(), new_name.cast(), name.cast(), path_id) }
#[inline(always)]
unsafe fn TextFile_ctor(t: *mut c_void) { crate::file_objects::rs_file_objects_TextFile_ctor(t.cast()) }
#[inline(always)]
unsafe fn TextFile_dtor(t: *mut c_void) { crate::file_objects::rs_file_objects_TextFile_dtor(t.cast()) }
#[inline(always)]
unsafe fn TextFile_Open(t: *mut c_void, name: *const c_char, path_id: c_int) -> c_int { crate::file_objects::rs_file_objects_TextFile_Open(t.cast(), name, path_id) }
#[inline(always)]
unsafe fn TextFile_Close(t: *mut c_void) { crate::parse_strings::rs_parse_strings_Close(t.cast()) }
#[inline(always)]
unsafe fn TextFile_ReadLine(t: *mut c_void, dest: *mut c_char, n: c_int) -> bool { crate::parse_strings::rs_parse_strings_ReadLine(t.cast(), dest, n) }
#[inline(always)]
unsafe fn TextFile_SkipTo(t: *mut c_void, s: *const c_char, stop: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_SkipTo(t.cast(), s, stop) }
#[inline(always)]
unsafe fn TextFile_Accept(t: *mut c_void, s: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_Accept(t.cast(), s) }
#[inline(always)]
unsafe fn TextFile_Expect(t: *mut c_void, s: *const c_char) { crate::parse_strings::rs_parse_strings_Expect(t.cast(), s) }
#[inline(always)]
unsafe fn TextFile_Peek(t: *mut c_void, s: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_Peek(t.cast(), s) }
#[inline(always)]
unsafe fn TextFile_ParseInt(t: *mut c_void) -> c_int { crate::parse_strings::rs_parse_strings_ParseInt(t.cast()) }
#[inline(always)]
unsafe fn TextFile_ParseString(t: *mut c_void, dest: *mut c_char, n: c_int, open: c_char, close: c_char) -> c_int { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest, n, open, close) }

// ---- Small helpers ------------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn at<T>(p: *mut c_void, off: usize) -> *mut T {
    (p as *mut u8).add(off) as *mut T
}
#[inline(always)]
unsafe fn rd<T: Copy>(p: *mut c_void, off: usize) -> T {
    core::ptr::read_unaligned(at::<T>(p, off))
}
#[inline(always)]
unsafe fn wr<T>(p: *mut c_void, off: usize, v: T) {
    core::ptr::write_unaligned(at::<T>(p, off), v)
}
macro_rules! g {
    ($name:ident) => {
        addr_of_mut!($name) as *mut c_void
    };
}
#[inline(always)]
fn cs(s: &core::ffi::CStr) -> *const c_char {
    s.as_ptr()
}
#[inline(always)]
unsafe fn sb() -> *mut c_char {
    addr_of_mut!(string_buffer) as *mut c_char
}
/// A gadget's id (ui_element::id).
#[inline(always)]
unsafe fn id_of(p: *mut c_void) -> c_int {
    rd::<c_int>(p, UI_ID)
}
/// A script_action's text (a 32-bit pointer).
#[inline(always)]
unsafe fn a_text(a: *mut c_void) -> *mut c_char {
    rd::<u32>(a, SA_TEXT) as usize as *mut c_char
}
#[inline(always)]
unsafe fn set_a_text(a: *mut c_void, s: *mut c_char) {
    wr::<u32>(a, SA_TEXT, s as usize as u32)
}
#[inline(always)]
unsafe fn a_nav(a: *mut c_void) -> *mut c_void {
    rd::<*mut c_void>(a, SA_NAV)
}
#[inline(always)]
unsafe fn action(so: *mut c_void, i: c_int) -> *mut c_void {
    at::<u8>(so, SO_ACTIONS + SA_SIZE * i as isize as usize) as *mut c_void
}
#[inline(always)]
unsafe fn navpoint_at(i: c_int) -> *mut c_void {
    (g!(navpoints) as *mut u8).offset(NP_SIZE as isize * i as isize) as *mut c_void
}
#[inline(always)]
unsafe fn cutscene_navpoint_at(i: c_int) -> *mut c_void {
    (g!(cutscene_navpoints) as *mut u8).offset(NP_SIZE as isize * i as isize) as *mut c_void
}
#[inline(always)]
unsafe fn script_object_at(i: c_int) -> *mut c_void {
    (g!(script_objects) as *mut u8).offset(SO_SIZE as isize * i as isize) as *mut c_void
}
#[inline(always)]
unsafe fn cutscene_script_object_at(i: c_int) -> *mut c_void {
    (g!(cutscene_script_objects) as *mut u8).offset(SO_SIZE as isize * i as isize) as *mut c_void
}
#[inline(always)]
unsafe fn live_next(c: *mut c_void) -> *mut c_void {
    rd::<*mut c_void>(c, CH_LIVE_NEXT)
}
#[inline(always)]
unsafe fn ch_info(c: *mut c_void) -> *mut c_void {
    rd::<*mut c_void>(c, CH_INFO)
}
#[inline(always)]
unsafe fn sel_kind() -> c_int {
    rd::<c_int>(g!(script_editor_sel), PK_KIND)
}
#[inline(always)]
unsafe fn sel_object() -> *mut c_void {
    rd::<*mut c_void>(g!(script_editor_sel), PK_OBJECT)
}
#[inline(always)]
unsafe fn le_data(e: *mut c_void) -> c_int {
    rd::<c_int>(e, LE_DATA)
}
#[inline(always)]
unsafe fn le_text(e: *mut c_void) -> *mut c_char {
    rd::<*mut c_char>(e, LE_TEXT)
}
/// ui_listbox_entry::set_text, virtual (slot 0), as the C++'s call through a ui_listbox_entry pointer.
#[inline(always)]
unsafe fn le_set_text_virtual(e: *mut c_void, s: *const c_char) {
    let vt = *(e as *const *const unsafe extern "C" fn(*mut c_void, *const c_char));
    (*vt)(e, s)
}
#[inline(always)]
unsafe fn param_label(i: c_int) -> *mut c_void {
    (g!(script_editor_param_labels) as *mut u8).add(UIS_SIZE * i as usize) as *mut c_void
}
#[inline(always)]
unsafe fn param_inputbox(i: c_int) -> *mut c_void {
    (g!(script_editor_param_inputboxes) as *mut u8).add(UII_SIZE * i as usize) as *mut c_void
}
#[inline(always)]
unsafe fn level_script_name_p() -> *mut c_char {
    at::<c_char>(g!(level_info), LV_SCRIPT_NAME)
}
#[inline(always)]
unsafe fn level_filename_p() -> *mut c_char {
    at::<c_char>(g!(level_info), LV_FILENAME)
}
#[inline(always)]
unsafe fn cutscene_path_id() -> c_int {
    rd::<c_int>(g!(the_cutscene), CS_PATH_ID)
}
#[inline(always)]
unsafe fn level_script_table_name(i: c_int) -> *mut c_char {
    rd::<*mut c_char>((g!(level_script_table) as *mut u8).offset(LSI_SIZE as isize * i as isize) as *mut c_void, LSI_NAME)
}
/// The C++'s SE_FREE_FILE_LIST over a frame list head (two pointers).
unsafe fn free_file_list(list: *mut c_void) {
    while rd::<*mut c_void>(list, FF_NEXT) != list {
        let next = rd::<*mut c_void>(list, FF_NEXT);
        wr::<*mut c_void>(list, FF_PREV, next);
        wr::<*mut c_void>(list, FF_NEXT, rd::<*mut c_void>(next, FF_NEXT));
        op_delete(rd::<*mut c_void>(list, FF_PREV));
    }
}

#[repr(C, align(8))]
struct FileStore([u8; FILE_SIZE]);
#[repr(C, align(8))]
struct TextFileStore([u8; TEXTFILE_SIZE]);
#[repr(C, align(8))]
struct ListHead([*mut c_void; 2]);

// ---- game/unnamed_editor_dialogs_0x430bc0.cpp -------------------------------------------------------------------------

/// 0x430be0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_editor_dialog_init() {
    count(F_EDITOR_DIALOG_INIT);
    let head = g!(editor_dialog_list);
    wr::<*mut c_void>(head, ED_NEXT, head);
    wr::<*mut c_void>(head, ED_PREV, head);
    editor_dialog_count = 0;
    let c = g!(editor_dialog_colors) as *mut u8;
    Color_set(c.add(0) as *mut c_void, 0, 0, 0, 0);
    Color_set(c.add(4) as *mut c_void, 0x90, 0x90, 0x90, 0xff);
    Color_set(c.add(8) as *mut c_void, 0, 0, 0, 0xff);
    Color_set(c.add(12) as *mut c_void, 0, 0, 0, 0);
    Color_set(c.add(16) as *mut c_void, 0x30, 0x30, 0x30, 0xff);
    Color_set(c.add(20) as *mut c_void, 0x70, 0x70, 0x70, 0xff);
}

/// One 50 x 25 button with the next id (the C++'s EDITOR_DIALOG_BUTTON).
unsafe fn dialog_button(window: *mut c_void, x: c_int, y: c_int, label: *const c_char) -> *mut c_void {
    let b = op_new(UIB_SIZE);
    ui_button_ctor(b);
    let id = editor_dialog_count;
    editor_dialog_count += 1;
    ui_button_create(b, window, x, y, 50, 25, id, 0, false);
    ui_button_set_text(b, label);
    wr::<c_int>(b, UIB_FONT, -1);
    wr::<*const c_void>(b, UI_CALLBACK, sh::editor_dialog_handle_event as *const c_void);
    b
}

/// 0x430c80
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_editor_dialog_show(width: c_int, title: *const c_char, text: *const c_char, buttons: c_int,
                                                            cb0: Cb, cb1: Cb, cb2: Cb, flags: c_int) -> *mut c_void {
    count(F_EDITOR_DIALOG_SHOW);
    let mut title_h: c_int = 0;
    let mut text_h: c_int = 0;
    let mut title_w: c_int = 0;
    let mut text_w: c_int = 0;
    let mut line_len = [0 as c_int; EDITOR_DIALOG_MAX_LINES as usize];
    let mut line_off = [0 as c_int; EDITOR_DIALOG_MAX_LINES as usize];
    let mut line = [0 as c_char; 256];
    // Settled: with zero lines the C++ measures and shows its uninitialised buf (settled to "" there too).
    let mut buf = [0 as c_char; 1024];
    let d = op_new(ED_SIZE);

    wr::<bool>(d, ED_CLOSED, false);
    wr::<Cb>(d, ED_CALLBACKS, cb0);
    wr::<Cb>(d, ED_CALLBACKS + 8, cb1);
    wr::<Cb>(d, ED_CALLBACKS + 16, cb2);
    if !title.is_null() {
        gr_get_string_size(&mut title_w, &mut title_h, title, -1, -1);
    } else {
        title_w = 0;
        title_h = 0;
    }

    let num_lines = gr_split_str(line_len.as_mut_ptr(), line_off.as_mut_ptr(), text, width - 10, EDITOR_DIALOG_MAX_LINES, 0, -1);
    if num_lines <= 0 {
        count(EV_DIALOG_EMPTY_TEXT);
    }
    let mut i = 0;
    while i < num_lines {
        strncpy(line.as_mut_ptr(), text.offset(line_off[i as usize] as isize), line_len[i as usize] as usize);
        line[line_len[i as usize] as usize] = 0;
        if i == 0 {
            strcpy(buf.as_mut_ptr(), line.as_ptr());
        } else {
            strcat(buf.as_mut_ptr(), cs(c"\n"));
            strcat(buf.as_mut_ptr(), line.as_ptr());
        }
        i += 1;
    }
    gr_get_string_size(&mut text_w, &mut text_h, buf.as_ptr(), -1, -1);

    let h = if !title.is_null() { title_h + text_h + 65 } else { text_h + 55 };
    let half_w = width / 2;
    // Every window of the editor is moved by the widescreen layout; the original's middle of the whole screen would be moved twice (round 20).
    let (sw, sh) = if crate::editor_undo::on() {
        (crate::features::widescreen::ui_gr_screen_width(), crate::features::widescreen::ui_gr_screen_height())
    } else {
        (gr_screen_width(), gr_screen_height())
    };
    let x = sw / 2 - half_w;
    let y = sh / 2 - h / 2;

    let window = op_new(UIW_SIZE);
    ui_window_ctor(window);
    ui_window_init(window, x, y, width, h, UI_NO_ID, flags | UI_WINDOW_MODAL);
    wr::<*mut c_void>(d, ED_WINDOW, window);

    let mut s: *mut c_void = null_mut();
    let mut bx: c_int;
    if !title.is_null() {
        bx = half_w - title_w / 2;
        s = op_new(UIS_SIZE);
        ui_static_ctor(s);
        ui_static_create(s, window, bx, 5, title_w, title_h, -1, false);
        ui_static_set_text(s, title);
        wr::<c_int>(s, UIS_FONT, -1);
        wr::<*mut c_void>(s, UIS_COLORS, g!(editor_dialog_colors));
    }
    wr::<*mut c_void>(d, ED_TITLE, s);

    bx = if num_lines == 1 { half_w - text_w / 2 } else { 5 };
    let mut by = if !title.is_null() { title_h + 15 } else { 5 };
    s = op_new(UIS_SIZE);
    ui_static_ctor(s);
    ui_static_create(s, window, bx, by, text_w, text_h, -1, false);
    ui_static_set_text(s, buf.as_ptr());
    wr::<c_int>(s, UIS_FONT, -1);
    wr::<*mut c_void>(s, UIS_COLORS, g!(editor_dialog_colors));
    wr::<*mut c_void>(d, ED_TEXT, s);

    let set_buttons = |b0: *mut c_void, b1: *mut c_void, b2: *mut c_void| {
        wr::<*mut c_void>(d, ED_BUTTONS, b0);
        wr::<*mut c_void>(d, ED_BUTTONS + 8, b1);
        wr::<*mut c_void>(d, ED_BUTTONS + 16, b2);
    };
    match buttons {
        EDITOR_DIALOG_OK => {
            bx = half_w - 25;
            by = h - 30;
            let b = dialog_button(window, bx, by, cs(c"OK"));
            set_buttons(b, null_mut(), null_mut());
        }
        EDITOR_DIALOG_OK_CANCEL | EDITOR_DIALOG_RETRY_CANCEL | EDITOR_DIALOG_YES_NO => {
            let (l0, l1) = match buttons {
                EDITOR_DIALOG_OK_CANCEL => (cs(c"OK"), cs(c"Cancel")),
                EDITOR_DIALOG_RETRY_CANCEL => (cs(c"Retry"), cs(c"Cancel")),
                _ => (cs(c"Yes"), cs(c"No")),
            };
            bx = half_w - 60;
            by = h - 30;
            let b0 = dialog_button(window, bx, by, l0);
            bx += 70;
            wr::<*mut c_void>(d, ED_BUTTONS, b0);
            let b1 = dialog_button(window, bx, by, l1);
            wr::<*mut c_void>(d, ED_BUTTONS + 8, b1);
            wr::<*mut c_void>(d, ED_BUTTONS + 16, null_mut());
        }
        EDITOR_DIALOG_YES_NO_CANCEL => {
            bx = half_w - 95;
            by = h - 30;
            let b0 = dialog_button(window, bx, by, cs(c"Yes"));
            bx += 70;
            wr::<*mut c_void>(d, ED_BUTTONS, b0);
            let b1 = dialog_button(window, bx, by, cs(c"No"));
            bx += 70;
            wr::<*mut c_void>(d, ED_BUTTONS + 8, b1);
            let b2 = dialog_button(window, bx, by, cs(c"Cancel"));
            wr::<*mut c_void>(d, ED_BUTTONS + 16, b2);
        }
        _ => {}
    }
    let _ = by;

    wr::<*mut c_void>(d, ED_WINDOW, window);
    // list_append(&editor_dialog_list, d)
    let head = g!(editor_dialog_list);
    wr::<*mut c_void>(d, ED_PREV, rd::<*mut c_void>(head, ED_PREV));
    wr::<*mut c_void>(d, ED_NEXT, head);
    wr::<*mut c_void>(rd::<*mut c_void>(head, ED_PREV), ED_NEXT, d);
    wr::<*mut c_void>(head, ED_PREV, d);
    window
}

/// 0x4315c0. The third button tests callbacks[2] and calls callbacks[1] (the original's bug, kept).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_editor_dialog_handle_event(event: c_int, value: c_int) -> bool {
    count(F_EDITOR_DIALOG_HANDLE_EVENT);
    let mut result = false;
    let head = g!(editor_dialog_list);
    let mut d = rd::<*mut c_void>(head, ED_NEXT);
    while d != head {
        let g = sh::ui_window_find_gadget_by_id(rd::<*mut c_void>(d, ED_WINDOW), value);
        if g.is_null() {
            d = rd::<*mut c_void>(d, ED_NEXT);
            continue;
        }
        for k in 0..3usize {
            if g == rd::<*mut c_void>(d, ED_BUTTONS + 8 * k) {
                let test: Cb = rd::<Cb>(d, ED_CALLBACKS + 8 * k);
                let call: Cb = rd::<Cb>(d, ED_CALLBACKS + 8 * if k == 2 { 1 } else { k });
                if test.is_some() {
                    result = (call.unwrap_unchecked())(event, value);
                }
                if event == UI_EVENT_PRESSED {
                    wr::<bool>(d, ED_CLOSED, true);
                    return true;
                }
                break;
            }
        }
        break;
    }
    result
}

/// 0x431640
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_editor_dialogs_free_closed() {
    count(F_EDITOR_DIALOGS_FREE_CLOSED);
    let head = g!(editor_dialog_list);
    let mut d = rd::<*mut c_void>(head, ED_NEXT);
    while d != head {
        let cur = d;
        d = rd::<*mut c_void>(d, ED_NEXT);
        if rd::<bool>(cur, ED_CLOSED) {
            sh::editor_dialog_destroy(cur);
            // list_remove(cur)
            wr::<*mut c_void>(rd::<*mut c_void>(cur, ED_PREV), ED_NEXT, rd::<*mut c_void>(cur, ED_NEXT));
            wr::<*mut c_void>(rd::<*mut c_void>(cur, ED_NEXT), ED_PREV, rd::<*mut c_void>(cur, ED_PREV));
            wr::<*mut c_void>(cur, ED_NEXT, null_mut());
            wr::<*mut c_void>(cur, ED_PREV, null_mut());
            op_delete(cur);
        }
    }
}

/// 0x4316a0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_editor_dialog_destroy(d: *mut c_void) {
    count(F_EDITOR_DIALOG_DESTROY);
    let w = rd::<*mut c_void>(d, ED_WINDOW);
    // list_remove(d->window)
    wr::<*mut c_void>(rd::<*mut c_void>(w, UIW_PREV), UIW_NEXT, rd::<*mut c_void>(w, UIW_NEXT));
    wr::<*mut c_void>(rd::<*mut c_void>(w, UIW_NEXT), UIW_PREV, rd::<*mut c_void>(w, UIW_PREV));
    wr::<*mut c_void>(w, UIW_NEXT, null_mut());
    wr::<*mut c_void>(w, UIW_PREV, null_mut());
    ui_window_dtor(rd::<*mut c_void>(d, ED_WINDOW));
    editor_files_cb_delete_window(rd::<*mut c_void>(d, ED_WINDOW));
    editor_files_cb_delete_static(rd::<*mut c_void>(d, ED_TITLE));
    editor_files_cb_delete_static(rd::<*mut c_void>(d, ED_TEXT));
    editor_files_cb_delete_button(rd::<*mut c_void>(d, ED_BUTTONS));
    editor_files_cb_delete_button(rd::<*mut c_void>(d, ED_BUTTONS + 8));
    editor_files_cb_delete_button(rd::<*mut c_void>(d, ED_BUTTONS + 16));
}

// ---- remove_nav ---------------------------------------------------------------------------------------------------------

/// 0x4dff50
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_qsort_cmp_strptr(a: *const c_void, b: *const c_void) -> c_int {
    count(F_QSORT_CMP_STRPTR);
    strcmp(*(a as *const *const c_char), *(b as *const *const c_char))
}

/// 0x4dff90
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_character_uses_navpoint(c: *mut c_void, np: *mut c_void) -> bool {
    count(F_CHARACTER_USES_NAVPOINT);
    let mut so: *mut c_void = null_mut();
    if rd::<u32>(c, CH_FLAGS) & 0x100 != 0 {
        return false;
    }
    if rd::<c_int>(c, CH_TYPE) == 7 {
        return false;
    }
    if rd::<c_int>(ch_info(c), CI_SPECIES) == 0x59 && character_is_serpent_part(c) {
        return false;
    }
    let mut i = 0;
    while i < script_object_count {
        if rd::<c_int>(script_object_at(i), SO_HANDLE) == rd::<c_int>(c, CH_HANDLE) {
            so = script_object_at(i);
            break;
        }
        i += 1;
    }
    let start = rd::<*mut c_void>(c, CH_START_NAVPOINT);
    if start.is_null() {
        return false;
    }
    if start == np {
        return true;
    }
    if so.is_null() {
        return false;
    }
    i = 0;
    while i < rd::<c_int>(so, SO_NUM_ACTIONS) {
        if a_nav(action(so, i)) == np {
            return true;
        }
        i += 1;
    }
    false
}

/// 0x4e0070
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_cmd_remove_nav() {
    count(F_CMD_REMOVE_NAV);
    crate::editor_undo::on_command(|| sh::script_remove_redundant_npc_navpoints());
}

/// 0x4e0080
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_remove_redundant_npc_navpoints() {
    count(F_REMOVE_REDUNDANT_NPC_NAVPOINTS);
    let mut i = 0;
    while i < navpoint_count {
        let np = navpoint_at(i);
        let mut used = false;
        if _strnicmp(at::<c_char>(np, NP_NAME), cs(c"$npc"), 4) != 0 {
            i += 1;
            continue;
        }
        let head = g!(living_list);
        let mut c = live_next(head);
        while c != head {
            if sh::script_character_uses_navpoint(c, np) {
                used = true;
                break;
            }
            c = live_next(c);
        }
        let head = g!(living_list_inactive);
        c = live_next(head);
        while c != head {
            if sh::script_character_uses_navpoint(c, np) {
                used = true;
                break;
            }
            c = live_next(c);
        }
        if !used {
            strcpy(at::<c_char>(np, NP_NAME), cs(c""));
        }
        i += 1;
    }
}

// ---- the main bar's buttons -------------------------------------------------------------------------------------------

/// 0x4e28f0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_sync_cutscene_button() {
    count(F_SYNC_CUTSCENE_BUTTON);
    if cutscene_script_is_active() {
        ui_element_set_visible(g!(script_editor_cutscene_button), true);
    } else {
        // EDITOR_FIX: C220 the hidden button comes up (hidden it does not count as pressed, but the next cutscene script found it so)
        sh::ui_button_set_latched(g!(script_editor_cutscene_button), false);
        ui_element_set_hidden(g!(script_editor_cutscene_button), true);
    }
}

/// 0x4e2ad0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_close() {
    count(F_CLOSE);
    if !script_editor_ui_created {
        return;
    }
    ui_window_dtor(g!(script_editor_window));
    ui_window_dtor(g!(script_editor_action_window));
    ui_window_dtor(g!(script_editor_save_window));
    ui_window_dtor(g!(script_editor_load_window));
    ui_window_dtor(g!(script_editor_ambient_window));
    ui_window_dtor(g!(script_editor_params_window));
    ui_window_dtor(g!(script_editor_new_window));
    ui_window_dtor(g!(script_editor_choice_window));
    ui_window_dtor(g!(script_editor_door_window));
    ui_window_dtor(g!(script_editor_creature_window));
    ui_window_dtor(g!(script_editor_level_item_window));
    ui_window_dtor(g!(script_editor_door_lock_window));
    crate::editor_undo::close_ui();
    ui_pop_group();
    script_editor_ui_created = false;
    wr::<c_int>(g!(script_editor_sel), PK_KIND, SE_PICK_NONE);
    wr::<c_int>(g!(script_editor_hover), PK_KIND, SE_PICK_NONE);
    script_editor_cur_script = null_mut();
    camera_set_target(g!(game_camera), cur_character);
    cutscene_script_unload();
    if strlen(cutscene_script_table()) != 0 {
        cutscene_unload(g!(the_cutscene));
    }
}

/// 0x4e4890
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_store_string(a: *mut c_void, s: *const c_char) {
    count(F_STORE_STRING);
    let t = a_text(a);
    if !t.is_null() && strlen(s) <= strlen(t) {
        strcpy(t, s);
        return;
    }
    if sh::ui_button_is_latched(g!(script_editor_cutscene_button)) {
        set_a_text(a, StringPool_Add(g!(cutscene_script_stringpool), s));
    } else {
        set_a_text(a, StringPool_Add(g!(level_script_stringpool), s));
    }
}

/// 0x4e4910. A type above 0x20 leaves the C++'s buf unwritten (settled to "" in both).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_action_format(name: *mut c_char, args: *mut c_char, a: *mut c_void, c: *mut c_void) {
    count(F_SCRIPT_ACTION_FORMAT);
    let mut buf = [0 as c_char; 0x400];
    let b = buf.as_mut_ptr();
    let ty = rd::<c_int>(a, SA_TYPE);
    strcpy(name, *script_action_names.as_ptr().offset(ty as isize));
    let arg0c = rd::<c_int>(a, SA_ARG0C);
    let nav_name = || at::<c_char>(a_nav(a), NP_NAME);
    match ty {
        A_WALK_TO | A_RUN_TO | A_MOVE_THROUGH | A_TELEPORT_TO => {
            sprintf!(b, cs(c"\"%s\""), nav_name());
        }
        A_WAIT_AT | A_TRIGGER_NAV => {
            sprintf!(b, cs(c"\"%s\" %d"), nav_name(), arg0c);
        }
        A_DO_STATE => {
            sprintf!(b, cs(c"\"%s\""), *locomotion_anim_names.as_ptr().offset(arg0c as isize));
        }
        A_PLAY_ACTION | A_DIE => {
            let m = charinfo_find_move_any(ch_info(c), arg0c, true);
            if !m.is_null() {
                sprintf!(b, cs(c"%d"), rd::<c_int>(m, MI_ID));
            } else {
                strcpy(b, cs(c"-1"));
            }
        }
        A_PLAY_MVF | A_PLAY_EFFECT => {
            sprintf!(b, cs(c"\"%s\""), a_text(a));
        }
        A_SAY => {
            sprintf!(b, cs(c"\"%s\" %d"), a_text(a), arg0c);
        }
        A_TURN_HOSTILE | A_LABEL | A_GOTO | A_NO_BLOCK | A_TRIGGER | A_TRIGGER_VISIT | A_SHOW_HIDE | A_SYNCH | A_COMBAT_MODE
        | A_GUARD_SPLINE | A_ONE_HAND => {
            sprintf!(b, cs(c"%d"), arg0c);
        }
        A_SYNCH_TELEPORT => {
            sprintf!(b, cs(c"%d \"%s\""), arg0c, nav_name());
        }
        A_WANDER => {
            sprintf!(b, cs(c"\"%s\" %d"), nav_name(), arg0c);
            if rd::<u8>(a, SA_FLAG14) == 0 {
                strcat(b, cs(c" run"));
            }
        }
        A_WANDER_FOR => {
            sprintf!(b, cs(c"\"%s\" %d %d"), nav_name(), arg0c, rd::<c_int>(a, SA_ARG10));
            if rd::<u8>(a, SA_FLAG14) == 0 {
                strcat(b, cs(c" run"));
            }
        }
        A_WAIT_GO | A_MOUNT_ANIM | A_DISMOUNT_ANIM => {
            buf[0] = 0;
        }
        A_PASS_GO => {
            sprintf!(b, cs(c"\"%s\""), a_text(a));
        }
        A_FOLLOW => {
            sprintf!(b, cs(c"\"%s\" %d"), a_text(a), arg0c);
        }
        A_REPLACE_WEAPON | A_REPLACE_ARMOR => {
            if arg0c < 0 {
                sprintf!(b, cs(c"\"(none)\""));
            } else {
                let it = (g!(item_types) as *mut u8).offset(IT_SIZE as isize * arg0c as isize) as *mut c_void;
                sprintf!(b, cs(c"\"%s\""), rd::<*mut c_char>(it, IT_NAME));
            }
        }
        _ => {
            count(EV_FORMAT_BAD_TYPE);
        }
    }
    strcpy(args, b);
}

/// 0x4e6fa0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_save_button_cb(event: c_int, value: c_int) -> bool {
    count(F_SAVE_BUTTON_CB);
    if value == id_of(g!(script_editor_save_button)) && event == UI_EVENT_PRESSED {
        game_pause(0, 0);
        sh::script_editor_show_script_dialog();
        ui_element_set_enabled(g!(script_editor_save_window), true);
        return true;
    }
    false
}

/// 0x4e6fe0. A cutscene script table name without "_cscript.tbl" makes strstr return NULL, which the C++ writes to (C220, fixed here).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_show_script_dialog() {
    count(F_SHOW_SCRIPT_DIALOG);
    let mut name = [0 as c_char; 0x24];
    // EDITOR_FIX: C220 no NULL write without a cutscene script (not reachable by the player: a hidden button does not count as pressed)
    if sh::ui_button_is_latched(g!(script_editor_cutscene_button)) && *cutscene_script_table() != 0 {
        strcpy(name.as_mut_ptr(), cutscene_script_table());
        let suffix = strstr(name.as_ptr(), cs(c"_cscript.tbl"));
        if !suffix.is_null() {
            *suffix = 0;
        }
        ui_checkbox_set_checked(g!(script_editor_save_level_radio), false);
        ui_checkbox_set_checked(g!(script_editor_save_cutscene_radio), true);
        ui_inputbox_set_text(g!(script_editor_save_name_inputbox), name.as_ptr());
        ui_inputbox_set_text(g!(script_editor_save_filename_inputbox), cutscene_script_table());
    } else {
        // level_script_name is an array: `level_script_name ? level_script_name : level_filename` is always the first.
        str_copy_append_32(name.as_mut_ptr(), level_script_name_p(), cs(c"_script.tbl"));
        ui_checkbox_set_checked(g!(script_editor_save_level_radio), true);
        ui_checkbox_set_checked(g!(script_editor_save_cutscene_radio), false);
        ui_inputbox_set_text(g!(script_editor_save_name_inputbox), level_script_name_p());
        ui_inputbox_set_text(g!(script_editor_save_filename_inputbox), name.as_ptr());
    }
    ui_element_set_visible(g!(script_editor_save_ok_button), true);
    ui_gadget_set_focus(g!(script_editor_save_ok_button));
    crate::editor_place::window_opens();
}

/// 0x4e70e0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_on_load(event: c_int, value: c_int) -> bool {
    count(F_ON_LOAD);
    if value == id_of(g!(script_editor_load_button)) && event == UI_EVENT_PRESSED {
        game_pause(0, 0);
        sh::script_editor_list_scripts();
        ui_element_set_enabled(g!(script_editor_load_window), true);
        return true;
    }
    false
}

/// 0x4e7120
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_list_scripts() {
    count(F_LIST_SCRIPTS);
    let mut list = MaybeUninit::<ListHead>::uninit();
    let l = list.as_mut_ptr() as *mut c_void;
    ui_inputbox_set_text(g!(script_editor_load_name_inputbox), cs(c""));
    file_find_files(l, path_scripts, cs(c"*.*"), 5, sh::script_editor_list_scripts_filter_cb as *const c_void);
    sh::ui_listbox_clear(g!(script_editor_load_listbox));
    let mut node = rd::<*mut c_void>(l, FF_NEXT);
    while node != l {
        let e = sh::ui_listbox_add_entry(g!(script_editor_load_listbox), at::<c_char>(node, FF_NAME), -1, 0, 0, 0);
        sh::ui_listbox_entry_set_font(e, font_small);
        node = rd::<*mut c_void>(node, FF_NEXT);
    }
    // Round 17: the scripts that are still in a .vpp too, after the loose ones (which hide a packed one of the same name). The
    // original lists loose files only, so a clean game folder had nothing to load.
    backup::packed_scripts(|name| {
        let mut entry = [0u64; 0x48 / 8];
        let n = entry.as_mut_ptr() as *mut c_void;
        if strlen(name) >= 0x28 {
            return;
        }
        strcpy(at::<c_char>(n, FF_NAME), name);
        let mut node = rd::<*mut c_void>(l, FF_NEXT);
        while node != l {
            if _stricmp(at::<c_char>(node, FF_NAME), name) == 0 {
                return;
            }
            node = rd::<*mut c_void>(node, FF_NEXT);
        }
        if sh::script_editor_list_scripts_filter_cb(n) {
            let e = sh::ui_listbox_add_entry(g!(script_editor_load_listbox), name, -1, 0, 0, 0);
            sh::ui_listbox_entry_set_font(e, font_small);
        }
    });
    ui_element_set_hidden(g!(script_editor_load_ok_button), true);
    free_file_list(l);
}

/// 0x4e71e0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_list_scripts_filter_cb(node: *mut c_void) -> bool {
    count(F_LIST_SCRIPTS_FILTER_CB);
    let mut name = [0 as c_char; 0x24];
    let mut level = [0 as c_char; 0x40];
    if ui_checkbox_is_checked(g!(script_editor_load_level_radio)) {
        str_copy_append_32(name.as_mut_ptr(), level_script_name_p(), cs(c"_script.tbl"));
        return _stricmp(at::<c_char>(node, FF_NAME), name.as_ptr()) == 0;
    }
    if filename_has_cscript_suffix(at::<c_char>(node, FF_NAME)) {
        let mut store = MaybeUninit::<TextFileStore>::uninit();
        let tf = store.as_mut_ptr() as *mut c_void;
        TextFile_ctor(tf);
        if TextFile_Open(tf, at::<c_char>(node, FF_NAME), path_scripts) == 0 && TextFile_Accept(tf, cs(c"$Level:")) {
            TextFile_ParseString(tf, level.as_mut_ptr(), 0x40, b'"' as c_char, b'"' as c_char);
            let r = _stricmp(level.as_ptr(), level_filename_p()) == 0;
            TextFile_dtor(tf);
            return r;
        }
        TextFile_dtor(tf);
    }
    false
}

/// 0x4e7920
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_cutscene_button_cb(event: c_int, _value: c_int) -> bool {
    count(F_CUTSCENE_BUTTON_CB);
    match event {
        UI_EVENT_PRESSED => {
            sh::ui_button_toggle_latched(g!(script_editor_cutscene_button));
            if sel_kind() == SE_PICK_CHARACTER {
                sh::script_editor_fill_action_list();
            }
            sh::script_editor_show_selection_panel();
            true
        }
        0xf if crate::editor_undo::holds_cutscene_unload() => true,
        0xf => {
            cutscene_script_unload();
            sh::script_editor_sync_cutscene_button();
            sh::script_editor_fill_action_list();
            sh::script_editor_show_selection_panel();
            true
        }
        _ => false,
    }
}

/// 0x4e7970
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_add_action_cb(event: c_int, value: c_int) -> bool {
    count(F_ADD_ACTION_CB);
    if (value == id_of(g!(script_editor_append_action_button)) || value == id_of(g!(script_editor_insert_action_button)))
        && event == UI_EVENT_PRESSED
    {
        script_editor_insert_action = value == id_of(g!(script_editor_insert_action_button));
        script_editor_action_list_kind = 1;
        ui_element_set_enabled(g!(script_editor_action_window), true);
        let lb = g!(script_editor_action_type_listbox);
        sh::ui_listbox_clear(lb);
        let mut i = 0;
        while i < NUM_SCRIPT_ACTIONS {
            if sh::script_editor_action_type_allowed(i, sel_object()) {
                let e = sh::ui_listbox_add_entry(lb, *script_action_names.as_ptr().offset(i as isize) as *mut c_char, -1, 0, 0, 0);
                wr::<c_int>(e, LE_DATA, i);
                sh::ui_listbox_entry_set_font(e, font_small);
            }
            i += 1;
        }
        sh::ui_listbox_select_entry(lb, rd::<*mut c_void>(lb, LB_ENTRIES + LE_NEXT), true);
        ui_gadget_set_focus(lb);
        return true;
    }
    false
}

/// 0x4e7a40
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_action_type_allowed(ty: c_int, c: *mut c_void) -> bool {
    count(F_ACTION_TYPE_ALLOWED);
    let latched = || sh::ui_button_is_latched(g!(script_editor_cutscene_button));
    match ty {
        A_DO_STATE => {
            for i in 0..NUM_LOCO_ANIMS {
                if rd::<c_int>(c, CH_LOCO_ANIMS + 4 * i) >= 0 {
                    return true;
                }
            }
        }
        A_PLAY_ACTION => {
            for i in 1..=30 {
                if !charinfo_find_move(ch_info(c), 8, i, true).is_null() {
                    return true;
                }
            }
            return false;
        }
        A_PLAY_MVF | A_PLAY_EFFECT => {
            if latched() {
                let mut list = MaybeUninit::<ListHead>::uninit();
                let l = list.as_mut_ptr() as *mut c_void;
                file_find_files(l, cutscene_path_id(), if ty == A_PLAY_MVF { cs(c"*.mvf") } else { cs(c"*.vfx") }, 5, core::ptr::null());
                let found = rd::<*mut c_void>(l, FF_NEXT) != l;
                free_file_list(l);
                return found;
            }
        }
        A_SYNCH | A_SYNCH_TELEPORT | A_REPLACE_WEAPON | A_REPLACE_ARMOR => {
            return latched();
        }
        A_MOUNT_ANIM | A_DISMOUNT_ANIM => {
            if latched() {
                let sp = rd::<c_int>(ch_info(c), CI_SPECIES);
                return (0x57..=0x5a).contains(&sp);
            }
        }
        A_GUARD_SPLINE => {
            return !latched();
        }
        A_ONE_HAND => {
            return latched() && rd::<c_int>(ch_info(c), CI_SPECIES) == 0;
        }
        _ => return true,
    }
    false
}

/// 0x4e7c70
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_delete_action_cb(event: c_int, value: c_int) -> bool {
    count(F_DELETE_ACTION_CB);
    if value != id_of(g!(script_editor_delete_action_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let lb = g!(script_editor_action_listbox);
    let hscroll = rd::<c_int>(lb, LB_HSCROLL);
    let vscroll = rd::<c_int>(lb, LB_VSCROLL);
    sh::script_editor_delete_selected_action();
    script_editor_sel_action_index = 0;
    sh::script_editor_fill_action_list();
    sh::ui_listbox_set_hscroll(lb, hscroll);
    sh::ui_listbox_set_vscroll(lb, vscroll, false);
    true
}

/// 0x4e7cd0. An emptied script leaves its table.
/// EDITOR_FIX: G224 a cutscene script leaves the cutscene table (the original dropped the last script of the level table instead), and the
/// characters' record numbers follow the records that move down.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_delete_selected_action() {
    count(F_DELETE_SELECTED_ACTION);
    let lb = g!(script_editor_action_listbox);
    if script_editor_cur_action == sh::ui_listbox_get_selected(lb) {
        script_editor_cur_action = null_mut();
    }
    let so = script_editor_cur_script;
    let mut i = le_data(sh::ui_listbox_get_selected(lb)) + 1;
    while i < rd::<c_int>(so, SO_NUM_ACTIONS) {
        core::ptr::copy(action(so, i) as *const u8, action(so, i - 1) as *mut u8, SA_SIZE);
        i += 1;
    }
    wr::<c_int>(so, SO_NUM_ACTIONS, rd::<c_int>(so, SO_NUM_ACTIONS) - 1);
    if rd::<c_int>(so, SO_NUM_ACTIONS) == 0 {
        let cutscene = so as usize >= g!(cutscene_script_objects) as usize
            && (so as usize) < cutscene_script_object_at(MAX_CUTSCENE_SCRIPT_OBJECTS) as usize;
        let (base, count, field) = if cutscene {
            (g!(cutscene_script_objects), addr_of_mut!(cutscene_script_object_count), CH_CUTSCENE_OBJECT)
        } else {
            (g!(script_objects), addr_of_mut!(script_object_count), CH_SCRIPT_OBJECT)
        };
        let index = ((so as usize - base as usize) / SO_SIZE) as c_int;
        if index + 1 < *count {
            core::ptr::copy(at::<u8>(so, SO_SIZE), so as *mut u8, SO_SIZE * (*count - index - 1) as usize);
        }
        *count -= 1;
        for head in [g!(living_list), g!(living_list_inactive)] {
            let mut c = live_next(head);
            while c != head {
                wr::<c_int>(c, field, crate::editor_logic::index_after_removal(rd::<c_int>(c, field), index));
                c = live_next(c);
            }
        }
        script_editor_cur_script = null_mut();
    }
}

/// 0x4e7dc0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_action_up_cb(event: c_int, value: c_int) -> bool {
    count(F_ACTION_UP_CB);
    if value != id_of(g!(script_editor_action_up_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let cur = script_editor_cur_action;
    let index = le_data(cur);
    if index > 0 {
        let so = script_editor_cur_script;
        let mut tmp = [0u8; SA_SIZE];
        core::ptr::copy_nonoverlapping(action(so, index) as *const u8, tmp.as_mut_ptr(), SA_SIZE);
        core::ptr::copy_nonoverlapping(action(so, index - 1) as *const u8, action(so, index) as *mut u8, SA_SIZE);
        core::ptr::copy_nonoverlapping(tmp.as_ptr(), action(so, index - 1) as *mut u8, SA_SIZE);
        let prev = rd::<*mut c_void>(cur, LE_PREV);
        // list_remove(cur)
        wr::<*mut c_void>(rd::<*mut c_void>(cur, LE_PREV), LE_NEXT, rd::<*mut c_void>(cur, LE_NEXT));
        wr::<*mut c_void>(rd::<*mut c_void>(cur, LE_NEXT), LE_PREV, rd::<*mut c_void>(cur, LE_PREV));
        wr::<*mut c_void>(cur, LE_NEXT, null_mut());
        wr::<*mut c_void>(cur, LE_PREV, null_mut());
        wr::<*mut c_void>(rd::<*mut c_void>(prev, LE_PREV), LE_NEXT, cur);
        wr::<*mut c_void>(cur, LE_PREV, rd::<*mut c_void>(prev, LE_PREV));
        wr::<*mut c_void>(prev, LE_PREV, cur);
        wr::<*mut c_void>(cur, LE_NEXT, prev);
        wr::<c_int>(cur, LE_DATA, le_data(cur) - 1);
        wr::<c_int>(prev, LE_DATA, le_data(prev) + 1);
        sh::ui_listbox_recalc_content_size(g!(script_editor_action_listbox));
        sh::ui_listbox_select_entry(g!(script_editor_action_listbox), script_editor_cur_action, true);
    }
    true
}

/// 0x4e7ee0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_action_down_cb(event: c_int, value: c_int) -> bool {
    count(F_ACTION_DOWN_CB);
    if value != id_of(g!(script_editor_action_down_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let cur = script_editor_cur_action;
    let index = le_data(cur);
    let so = script_editor_cur_script;
    if index < rd::<c_int>(so, SO_NUM_ACTIONS) - 1 {
        let mut tmp = [0u8; SA_SIZE];
        core::ptr::copy_nonoverlapping(action(so, index) as *const u8, tmp.as_mut_ptr(), SA_SIZE);
        core::ptr::copy_nonoverlapping(action(so, index + 1) as *const u8, action(so, index) as *mut u8, SA_SIZE);
        core::ptr::copy_nonoverlapping(tmp.as_ptr(), action(so, index + 1) as *mut u8, SA_SIZE);
        let next = rd::<*mut c_void>(cur, LE_NEXT);
        wr::<*mut c_void>(rd::<*mut c_void>(cur, LE_PREV), LE_NEXT, rd::<*mut c_void>(cur, LE_NEXT));
        wr::<*mut c_void>(rd::<*mut c_void>(cur, LE_NEXT), LE_PREV, rd::<*mut c_void>(cur, LE_PREV));
        wr::<*mut c_void>(cur, LE_NEXT, null_mut());
        wr::<*mut c_void>(cur, LE_PREV, null_mut());
        wr::<*mut c_void>(rd::<*mut c_void>(next, LE_NEXT), LE_PREV, cur);
        wr::<*mut c_void>(cur, LE_NEXT, rd::<*mut c_void>(next, LE_NEXT));
        wr::<*mut c_void>(cur, LE_PREV, next);
        wr::<*mut c_void>(next, LE_NEXT, cur);
        wr::<c_int>(cur, LE_DATA, le_data(cur) + 1);
        wr::<c_int>(next, LE_DATA, le_data(next) - 1);
        sh::ui_listbox_recalc_content_size(g!(script_editor_action_listbox));
        sh::ui_listbox_select_entry(g!(script_editor_action_listbox), script_editor_cur_action, true);
    }
    true
}

/// 0x4e8000
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_change_cb(event: c_int, value: c_int) -> bool {
    count(F_CHANGE_CB);
    if value == id_of(g!(script_editor_change_button)) && event == UI_EVENT_PRESSED {
        sh::script_editor_fill_action_lists();
        return true;
    }
    false
}

/// One label / input box pair of the parameter window, the box holding an int (SE_PARAM_INT).
unsafe fn param_int(i: c_int, label: *const c_char, value: c_int, buf: *mut c_char) {
    ui_static_set_text(param_label(i), label);
    ui_inputbox_set_text(param_inputbox(i), int_to_string(buf, 0x20, value));
}

/// 0x4e8020
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_edit_button_cb(event: c_int, _value: c_int) -> bool {
    count(F_EDIT_BUTTON_CB);
    let mut buf = [0 as c_char; 0x20];
    let b = buf.as_mut_ptr();
    if event != UI_EVENT_PRESSED || !ui_window_is_disabled(g!(script_editor_params_window)) {
        return false;
    }
    for i in 0..5 {
        ui_static_set_text(param_label(i), cs(c""));
        ui_inputbox_set_text(param_inputbox(i), cs(c""));
    }
    if script_editor_cur_script.is_null() || script_editor_cur_action.is_null() {
        return true;
    }
    let a = action(script_editor_cur_script, le_data(script_editor_cur_action));
    let arg0c = rd::<c_int>(a, SA_ARG0C);
    let n: c_int;
    match rd::<c_int>(a, SA_TYPE) {
        A_WAIT_AT => {
            param_int(0, cs(c"Time:"), arg0c, b);
            n = 1;
        }
        A_WANDER | A_WANDER_FOR => {
            param_int(0, cs(c"dist from nav:"), arg0c, b);
            let mut k = 1;
            if rd::<c_int>(a, SA_TYPE) == A_WANDER_FOR {
                param_int(1, cs(c"time:"), rd::<c_int>(a, SA_ARG10), b);
                k = 2;
            }
            param_int(k, cs(c"Walk?"), rd::<u8>(a, SA_FLAG14) as c_int, b);
            n = k + 1;
        }
        A_TURN_HOSTILE => {
            param_int(0, cs(c"npx(0), monster(1)"), arg0c, b);
            n = 1;
        }
        A_SAY => {
            param_int(0, cs(c"display time"), arg0c, b);
            n = 1;
        }
        A_LABEL => {
            param_int(0, cs(c"Label id"), arg0c, b);
            n = 1;
        }
        A_GOTO => {
            param_int(0, cs(c"Goto id"), arg0c, b);
            n = 1;
        }
        A_NO_BLOCK => {
            param_int(0, cs(c"block(1), noblock(0)"), arg0c, b);
            n = 1;
        }
        A_TRIGGER | A_TRIGGER_NAV => {
            param_int(0, cs(c"dist"), arg0c, b);
            n = 1;
        }
        A_TRIGGER_VISIT => {
            param_int(0, cs(c"visits"), arg0c, b);
            n = 1;
        }
        A_PASS_GO => {
            ui_static_set_text(param_label(0), cs(c"NPC to go"));
            ui_inputbox_set_text(param_inputbox(0), a_text(a));
            n = 1;
        }
        A_FOLLOW => {
            ui_static_set_text(param_label(0), cs(c"NPC to follow"));
            ui_inputbox_set_text(param_inputbox(0), a_text(a));
            param_int(1, cs(c"time (-1=inf)"), arg0c, b);
            n = 2;
        }
        A_SHOW_HIDE => {
            param_int(0, cs(c"show(1) hide(0)"), arg0c, b);
            n = 1;
        }
        A_SYNCH | A_SYNCH_TELEPORT => {
            param_int(0, cs(c"synch_point"), arg0c, b);
            n = 1;
        }
        A_COMBAT_MODE => {
            param_int(0, cs(c"norm(0), com(1)"), arg0c, b);
            n = 1;
        }
        A_GUARD_SPLINE | A_ONE_HAND => {
            param_int(0, cs(c"off(0), on(1)"), arg0c, b);
            n = 1;
        }
        _ => return true,
    }
    if n > 0 {
        let mut i = n;
        while i < 5 {
            ui_element_set_hidden(param_inputbox(i), true);
            i += 1;
        }
        i = 0;
        while i < n {
            ui_element_set_visible(param_inputbox(i), true);
            i += 1;
        }
        script_editor_param_field_count = n;
        ui_element_set_enabled(g!(script_editor_params_window), true);
        ui_gadget_set_focus(param_inputbox(0));
    }
    true
}

/// 0x4e83a0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_new_ok_cb(event: c_int, _value: c_int) -> bool {
    count(F_NEW_OK_CB);
    if event == UI_EVENT_PRESSED {
        script_editor_new_selection = le_data(sh::ui_listbox_get_selected(g!(script_editor_new_listbox)));
        ui_element_set_disabled(g!(script_editor_new_window), true);
        return true;
    }
    false
}

/// 0x4e83d0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_new_cancel_cb(event: c_int, _value: c_int) -> bool {
    count(F_NEW_CANCEL_CB);
    if event == UI_EVENT_PRESSED {
        sh::ui_button_set_latched(g!(script_editor_new_button), false);
        ui_element_set_disabled(g!(script_editor_new_window), true);
        return true;
    }
    false
}

/// 0x4e8400
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_new_listbox_cb(event: c_int, value: c_int) -> bool {
    count(F_NEW_LISTBOX_CB);
    if id_of(g!(script_editor_new_listbox)) == value && event == UI_EVENT_LIST_DBLCLICK {
        script_editor_new_selection = le_data(sh::ui_listbox_get_selected(g!(script_editor_new_listbox)));
        ui_element_set_disabled(g!(script_editor_new_window), true);
        return true;
    }
    false
}

/// 0x4e8440
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_action_window_cb(event: c_int, value: c_int) -> bool {
    count(F_ACTION_WINDOW_CB);
    if id_of(g!(script_editor_action_type_listbox)) == value {
        if event == UI_EVENT_LIST_DBLCLICK {
            sh::script_editor_apply_action_params();
            return true;
        }
        if event == 0xa {
            ui_gadget_set_focus(g!(script_editor_action_type_listbox));
            return true;
        }
        return false;
    }
    if id_of(g!(script_editor_action_ok_button)) == value && event == UI_EVENT_PRESSED {
        sh::script_editor_apply_action_params();
        return true;
    }
    if id_of(g!(script_editor_action_cancel_button)) == value && event == UI_EVENT_PRESSED {
        ui_element_set_disabled(g!(script_editor_action_window), true);
        return true;
    }
    false
}

/// The selected action's list line, formatted again (SE_UPDATE_ACTION_LINE).
unsafe fn update_action_line(a: *mut c_void, name: *mut c_char, args: *mut c_char) {
    sh::script_action_format(name, args, a, sel_object());
    sprintf!(sb(), cs(c"%s %s"), name, args);
    le_set_text_virtual(script_editor_cur_action, sb());
}

/// 0x4e84b0. Kind 9 takes the char_info's move 6 / 0x22, or the chosen one when the list showed category 8 moves (C220).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_apply_action_params() {
    count(F_APPLY_ACTION_PARAMS);
    let mut args = [0 as c_char; 0x104];
    let mut name = [0 as c_char; 0x104];
    let (n, ar) = (name.as_mut_ptr(), args.as_mut_ptr());
    let lb = g!(script_editor_action_listbox);
    let tl = g!(script_editor_action_type_listbox);
    ui_element_set_disabled(g!(script_editor_action_window), true);
    sh::ui_listbox_set_sorted(tl, false);
    // EDITOR_FIX: C220 an empty list changes nothing (a rat has neither a death move nor moves to play; the window hides Ok then)
    if script_editor_action_list_kind != 1 && sh::ui_listbox_get_selected(tl).is_null() {
        return;
    }
    match script_editor_action_list_kind {
        1 => {
            sh::script_create();
        }
        2 => {
            let index = le_data(sh::ui_listbox_get_selected(lb));
            let d = le_data(sh::ui_listbox_get_selected(tl));
            wr::<c_int>(action(script_editor_cur_script, index), SA_ARG0C, d);
            update_action_line(action(script_editor_cur_script, index), n, ar);
        }
        3 => {
            let index = le_data(sh::ui_listbox_get_selected(lb));
            let d = le_data(sh::ui_listbox_get_selected(tl));
            let m = charinfo_find_move(ch_info(sel_object()), 8, d, true);
            wr::<c_int>(action(script_editor_cur_script, index), SA_ARG0C, rd::<c_int>(m, MI_ANIM));
            update_action_line(action(script_editor_cur_script, index), n, ar);
        }
        4 => {
            let index = le_data(sh::ui_listbox_get_selected(lb));
            let a = action(script_editor_cur_script, index);
            let t = le_text(sh::ui_listbox_get_selected(tl));
            sh::script_editor_store_string(a, t);
            wr::<c_int>(a, SA_ARG0C, charinfo_load_script_anim(ch_info(sel_object()), a_text(a), cutscene_path_id()));
            update_action_line(action(script_editor_cur_script, index), n, ar);
        }
        5 => {
            let index = le_data(sh::ui_listbox_get_selected(lb));
            let t = le_text(sh::ui_listbox_get_selected(tl));
            sh::script_editor_store_string(action(script_editor_cur_script, index), t);
            update_action_line(action(script_editor_cur_script, index), n, ar);
        }
        6 => {
            sh::ui_listbox_get_selected(tl);
            let o = le_data(sh::ui_listbox_get_selected(tl)) as isize as *mut c_void;
            wr::<*mut c_void>(g!(script_editor_sel), PK_OBJECT, o);
            wr::<c_int>(g!(script_editor_sel), PK_KIND, SE_PICK_CHARACTER);
            sh::script_editor_focus_selection();
        }
        7 => {
            sh::ui_listbox_get_selected(tl);
            let np = navpoint_at(le_data(sh::ui_listbox_get_selected(tl)));
            sh::navpoint_set_name();
            wr::<*mut c_void>(g!(script_editor_sel), PK_OBJECT, np);
            wr::<c_int>(g!(script_editor_sel), PK_KIND, SE_PICK_NAVPOINT);
            sh::script_editor_focus_selection();
            sh::script_editor_show_selection_panel();
        }
        8 => {
            let d = le_data(sh::ui_listbox_get_selected(tl));
            let mut old1: *mut c_void = null_mut();
            let mut old2: *mut c_void = null_mut();
            let item = item_create_weapon(d);
            character_equip_item(&mut old1, &mut old2, sel_object(), 5, item);
            if !old1.is_null() {
                item_free(old1);
            }
            if !old2.is_null() {
                item_free(old2);
            }
        }
        9 => {
            let index = le_data(sh::ui_listbox_get_selected(lb));
            let mut m = charinfo_find_move(ch_info(sel_object()), 6, 0x22, true);
            // EDITOR_FIX: C220 no death move: the move chosen in the list
            if m.is_null() {
                m = charinfo_find_move(ch_info(sel_object()), 8, le_data(sh::ui_listbox_get_selected(tl)), true);
                if m.is_null() {
                    return;
                }
            }
            wr::<c_int>(action(script_editor_cur_script, index), SA_ARG0C, rd::<c_int>(m, MI_ANIM));
            update_action_line(action(script_editor_cur_script, index), n, ar);
        }
        10 => {
            let a = action(script_editor_cur_script, le_data(sh::ui_listbox_get_selected(lb)));
            wr::<c_int>(a, SA_ARG0C, le_data(sh::ui_listbox_get_selected(tl)));
            update_action_line(a, n, ar);
        }
        _ => {}
    }
}

/// 0x4e88a0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_create() {
    count(F_SCRIPT_CREATE);
    let cutscene = sh::ui_button_is_latched(g!(script_editor_cutscene_button));
    let ty = le_data(sh::ui_listbox_get_selected(g!(script_editor_action_type_listbox)));
    let def = (g!(script_action_default_table) as *mut u8).offset(AD_SIZE as isize * ty as isize) as *mut c_void;
    // EDITOR_FIX: C220 an action that needs a navpoint is refused when there is none, before anything is added
    if rd::<u8>(def, AD_NEEDS_NAV) != 0 && default_action_navpoint(cutscene).is_null() {
        sh::script_editor_set_status(cs(c"Unable to add script entry -- there is no navpoint it could use.") as *mut c_char);
        return;
    }
    if script_editor_cur_script.is_null() {
        if cutscene {
            if cutscene_script_object_count == MAX_CUTSCENE_SCRIPT_OBJECTS {
                sh::script_editor_set_status(cs(c"Unable to create cutscene script -- maximum cutscene scripts reached.") as *mut c_char);
                return;
            }
            let i = cutscene_script_object_count;
            cutscene_script_object_count += 1;
            script_editor_cur_script = cutscene_script_object_at(i);
            wr::<c_int>(sel_object(), CH_CUTSCENE_OBJECT, i);
        } else {
            if script_object_count == MAX_SCRIPT_OBJECTS {
                sh::script_editor_set_status(cs(c"Unable to create level script -- maximum level scripts reached.") as *mut c_char);
                return;
            }
            let i = script_object_count;
            script_object_count += 1;
            script_editor_cur_script = script_object_at(i);
            wr::<c_int>(sel_object(), CH_SCRIPT_OBJECT, i);
        }
        let so = script_editor_cur_script;
        wr::<c_int>(so, SO_CUR_ACTION, -1);
        wr::<c_int>(so, SO_NUM_ACTIONS, 0);
        wr::<c_int>(so, SO_TRIGGER_LEVEL, -1);
        wr::<c_int>(so, SO_HANDLE, rd::<c_int>(sel_object(), CH_HANDLE));
        wr::<c_int>(so, SO_END_MODE, if cutscene { 2 } else { 0 });
        // EDITOR_FIX: G220 the slot keeps the last user's "hidden", which Save would write as this character's "+Hidden"
        wr::<u8>(so, SO_HIDDEN, 0);
    }
    let n = rd::<c_int>(script_editor_cur_script, SO_NUM_ACTIONS);
    if n == 54 {
        sh::script_editor_set_status(cs(c"Unable to add script entry -- maximum script entries reached for this script.") as *mut c_char);
        return;
    }
    wr::<c_int>(script_editor_cur_script, SO_NUM_ACTIONS, n + 1);
    wr::<c_int>(action(script_editor_cur_script, n), SA_TYPE, ty);
    wr::<c_int>(action(script_editor_cur_script, n), SA_ARG0C, rd::<c_int>(def, AD_ARG0C));
    wr::<c_int>(action(script_editor_cur_script, n), SA_ARG10, rd::<c_int>(def, AD_ARG10));
    wr::<u8>(action(script_editor_cur_script, n), SA_FLAG14, rd::<u8>(def, AD_FLAG14));
    if rd::<u8>(def, AD_NEEDS_NAV) != 0 {
        let np = sh::script_editor_default_action_navpoint();
        wr::<*mut c_void>(action(script_editor_cur_script, n), SA_NAV, np);
        script_editor_lists_dirty = true;
    } else {
        wr::<*mut c_void>(action(script_editor_cur_script, n), SA_NAV, null_mut());
    }
    set_a_text(action(script_editor_cur_script, n), null_mut());
    if rd::<u8>(def, AD_HAS_PARAMS) != 0 {
        match ty {
            A_DIE => {
                let mut m = charinfo_find_move(ch_info(sel_object()), 6, 0x22, true);
                let mut none = false;
                if m.is_null() {
                    for i in 1..=30 {
                        m = charinfo_find_move(ch_info(sel_object()), 8, i, true);
                        if !m.is_null() {
                            break;
                        }
                    }
                    if m.is_null() {
                        wr::<c_int>(action(script_editor_cur_script, n), SA_ARG0C, -1);
                        script_editor_lists_dirty = true;
                        none = true;
                    }
                }
                if !none {
                    wr::<c_int>(action(script_editor_cur_script, n), SA_ARG0C, rd::<c_int>(m, MI_ANIM));
                    script_editor_lists_dirty = true;
                }
            }
            A_PLAY_ACTION => {
                let mut m: *mut c_void = null_mut();
                for i in 1..=30 {
                    m = charinfo_find_move(ch_info(sel_object()), 8, i, true);
                    if !m.is_null() {
                        break;
                    }
                }
                if !m.is_null() {
                    wr::<c_int>(action(script_editor_cur_script, n), SA_ARG0C, rd::<c_int>(m, MI_ANIM));
                } else {
                    wr::<c_int>(action(script_editor_cur_script, n), SA_ARG0C, -1);
                }
                script_editor_lists_dirty = true;
            }
            A_PLAY_MVF | A_REPLACE_WEAPON | A_REPLACE_ARMOR => {
                script_editor_lists_dirty = true;
            }
            A_PLAY_EFFECT => {
                let mut list = MaybeUninit::<ListHead>::uninit();
                let l = list.as_mut_ptr() as *mut c_void;
                file_find_files(l, cutscene_path_id(), cs(c"*.vfx"), 5, core::ptr::null());
                sh::script_editor_store_string(action(script_editor_cur_script, n), at::<c_char>(rd::<*mut c_void>(l, FF_NEXT), FF_NAME));
                free_file_list(l);
            }
            A_SAY => {
                sh::script_editor_store_string(action(script_editor_cur_script, n), cs(c"New Dialogue Text") as *mut c_char);
            }
            A_PASS_GO | A_FOLLOW => {
                let nm = Character_get_name(sel_object());
                sh::script_editor_store_string(action(script_editor_cur_script, n), nm);
            }
            _ => {}
        }
    }
    if script_editor_insert_action && !script_editor_cur_action.is_null() && le_data(script_editor_cur_action) >= 0 {
        let mut i = n;
        while i > le_data(script_editor_cur_action) {
            let so = script_editor_cur_script;
            let mut tmp = [0u8; SA_SIZE];
            core::ptr::copy_nonoverlapping(action(so, i) as *const u8, tmp.as_mut_ptr(), SA_SIZE);
            core::ptr::copy_nonoverlapping(action(so, i - 1) as *const u8, action(so, i) as *mut u8, SA_SIZE);
            core::ptr::copy_nonoverlapping(tmp.as_ptr(), action(so, i - 1) as *mut u8, SA_SIZE);
            i -= 1;
        }
        script_editor_sel_action_index = i;
        sh::script_editor_fill_action_list();
        return;
    }
    script_editor_sel_action_index = rd::<c_int>(script_editor_cur_script, SO_NUM_ACTIONS) - 1;
    sh::script_editor_fill_action_list();
}

/// The navpoint a new action starts with: the last one of the script being edited; for a cutscene script without navpoints the last
/// level navpoint. NULL when there is none.
unsafe fn default_action_navpoint(cutscene: bool) -> *mut c_void {
    if !cutscene {
        return if navpoint_count > 0 { navpoint_at(navpoint_count - 1) } else { null_mut() };
    }
    if cutscene_navpoint_count > 0 {
        return cutscene_navpoint_at(cutscene_navpoint_count - 1);
    }
    (0..navpoint_count).rev().map(|i| navpoint_at(i)).find(|&np| rd::<c_int>(np, NP_TYPE) == NAVPOINT_TYPE_LEVEL).unwrap_or(null_mut())
}

/// 0x4e8cf0. Without cutscene navpoints the original tests the type through a NULL pointer (C220, fixed here: EDITOR_FIX).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_default_action_navpoint() -> *mut c_void {
    count(F_DEFAULT_ACTION_NAVPOINT);
    default_action_navpoint(sh::ui_button_is_latched(g!(script_editor_cutscene_button)))
}

/// 0x4e8d60
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_save_name_cb(event: c_int, _value: c_int) -> bool {
    count(F_SAVE_NAME_CB);
    let mut name = [0 as c_char; 0x24];
    let mut filename = [0 as c_char; 0x24];
    strcpy(name.as_mut_ptr(), ui_inputbox_get_text(g!(script_editor_save_name_inputbox)));
    match event {
        0x14 => {
            if ui_key == KEY_ENTER && strlen(name.as_ptr()) != 0 {
                save_pressed();
            }
            true
        }
        0x15 => {
            if strlen(name.as_ptr()) != 0 {
                if ui_checkbox_is_checked(g!(script_editor_save_level_radio)) {
                    str_copy_append_32(filename.as_mut_ptr(), name.as_ptr(), cs(c"_script.tbl"));
                } else {
                    str_copy_append_32(filename.as_mut_ptr(), name.as_ptr(), cs(c"_cscript.tbl"));
                }
                ui_inputbox_set_text(g!(script_editor_save_filename_inputbox), filename.as_ptr());
                ui_element_set_visible(g!(script_editor_save_ok_button), true);
                return true;
            }
            ui_inputbox_set_text(g!(script_editor_save_filename_inputbox), cs(c"*** INVALID FILENAME ***"));
            ui_element_set_hidden(g!(script_editor_save_ok_button), true);
            true
        }
        _ => false,
    }
}

/// 0x4e8e80. Three File objects at the entry, destroyed in reverse order on every return.
/// Round 17 (2026-12-25): the original refuses a file that is still in a .vpp, keeps no copy of the two tables and writes over the old
/// files. Here every file is copied first, written whole aside and exchanged at the end (editor_backup.rs); a write-protected loose file is
/// still refused (1 to 3). The results lie where the original's do.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_save_files() -> c_int {
    count(F_SCRIPT_SAVE_FILES);
    let mut s1 = MaybeUninit::<FileStore>::uninit();
    let mut s2 = MaybeUninit::<FileStore>::uninit();
    let mut s3 = MaybeUninit::<FileStore>::uninit();
    let (script_file, table_file, items_file) =
        (s1.as_mut_ptr() as *mut c_void, s2.as_mut_ptr() as *mut c_void, s3.as_mut_ptr() as *mut c_void);
    let mut table_name = [0 as c_char; 0x40];
    let mut filename = [0 as c_char; 0x40];
    let mut temp_name = [0 as c_char; 0x40];
    File_ctor(script_file);
    File_ctor(table_file);
    File_ctor(items_file);
    let done = |r: c_int| -> c_int {
        File_dtor(items_file);
        File_dtor(table_file);
        File_dtor(script_file);
        r
    };

    let level = ui_checkbox_is_checked(g!(script_editor_save_level_radio));
    strcpy(filename.as_mut_ptr(), ui_inputbox_get_text(g!(script_editor_save_filename_inputbox)));
    if level {
        sprintf!(table_name.as_mut_ptr(), cs(c"%s.tbl"), level_filename_p());
    }
    // File::get_attributes: 3 in a .vpp, else 2 write-protected | 4 archive.
    let find = |f: *mut c_void, name: *const c_char, path_id: c_int| -> (bool, bool) {
        let found = File_find(f, name, path_id);
        let a = if found { File_get_attributes(f, core::ptr::null(), PATH_ANY) } else { 0 };
        (found, a != 3 && a & 2 != 0)
    };
    // Round 20: into the game's folder or into a mod (editor_place.rs)
    let place = crate::editor_place::place();
    let (ambients, items) = (level && (script_ambients_dirty || crate::editor_place::takes_table(false)),
                             level && (script_level_items_dirty || crate::editor_place::takes_table(true)));
    // With mods running, or in a mod, the file that would be replaced is not always the one the game finds.
    let elsewhere = crate::mods::game::on() || place != crate::editor_backup::Place::Game;
    let is_protected = |found: bool, dir: &[u8], name: *const c_char| if elsewhere {
        crate::editor_backup::write_protected(&backup::game_root(), &place, dir, core::ffi::CStr::from_ptr(name).to_bytes())
    } else {
        found
    };
    let (script_found, read_only) = find(script_file, filename.as_ptr(), path_scripts);
    if is_protected(read_only, b"data\\scripts", filename.as_ptr()) {
        return done(1);
    }
    let table_found = if ambients {
        let (found, read_only) = find(table_file, table_name.as_ptr(), path_tables_levels);
        if is_protected(read_only, b"data\\tables\\levels", table_name.as_ptr()) {
            return done(2);
        }
        found
    } else {
        false
    };
    let items_found = if items {
        let (found, read_only) = find(items_file, cs(c"level_items.tbl"), path_tables);
        if is_protected(read_only, b"data\\tables", cs(c"level_items.tbl")) {
            return done(3);
        }
        found
    } else {
        false
    };

    let mut save = match backup::begin(level_filename_p(), place.clone()) {
        Ok(s) => s,
        Err(f) => return done(backup::failed(None, f)),
    };
    let bytes = |s: *const c_char| core::ffi::CStr::from_ptr(s);
    let mut added = save.add(bytes(filename.as_ptr()).to_bytes(), b"data\\scripts", false, backup::found(script_file, script_found, bytes(filename.as_ptr()), &place));
    if added.is_ok() && ambients {
        added = save.add(bytes(table_name.as_ptr()).to_bytes(), b"data\\tables\\levels", true, backup::found(table_file, table_found, bytes(table_name.as_ptr()), &place));
    }
    if added.is_ok() && items {
        added = save.add(b"level_items.tbl", b"data\\tables", true, backup::found(items_file, items_found, c"level_items.tbl", &place));
    }
    if let Err(f) = added {
        return done(backup::failed(Some(save), f));
    }

    // The script, under a name no file has: File::open puts a new file in the game folder.
    let mut i = 0;
    loop {
        sprintf!(temp_name.as_mut_ptr(), cs(c"%d.int"), i);
        i += 1;
        if !File_find(script_file, temp_name.as_ptr(), path_scripts) {
            break;
        }
    }
    if sh::script_write_level_script(temp_name.as_mut_ptr(), level) != 0 {
        backup::delete_in_root(bytes(temp_name.as_ptr()));
        save.abort();
        return done(4);
    }
    if let Err(f) = save.take_script(bytes(temp_name.as_ptr()).to_bytes()) {
        return done(backup::failed(Some(save), f));
    }
    // The tables, read and written in the working folder.
    if ambients {
        let r = match backup::Redirect::new() {
            Some(_paths) => sh::script_write_level_table(table_name.as_mut_ptr(), backup::TEMP_NAME.as_ptr() as *mut c_char),
            None => 1,
        };
        if r != 0 {
            save.abort();
            return done(5);
        }
    }
    if items {
        let r = match backup::Redirect::new() {
            Some(_paths) if save.new_temp() => sh::level_items_write_table(backup::TEMP_NAME.as_ptr() as *mut c_char),
            _ => 1,
        };
        if r != 0 {
            save.abort();
            return done(6);
        }
    }
    if let Err(f) = save.commit() {
        return done(backup::failed(Some(save), f));
    }
    crate::editor_place::saved(save.place(), level, [ambients, items]);
    // what stands in the table now: the game's own reader does not see it in a mod that does not run, or below one that does
    if ambients && crate::editor_undo::on() {
        crate::editor_undo::table_saved(false, if elsewhere { save.written(bytes(table_name.as_ptr()).to_bytes()) } else { read_table(table_name.as_ptr(), path_tables_levels) });
    }
    if items && crate::editor_undo::on() {
        crate::editor_undo::table_saved(true, if elsewhere { save.written(b"level_items.tbl") } else { read_table(cs(c"level_items.tbl"), path_tables) });
    }
    if level {
        script_ambients_dirty = false;
        script_level_items_dirty = false;
    }
    crate::editor_undo::saved(level);
    done(0)
}

/// The creature names' test of script_write_level_script (start at a level navpoint, no summon, no party member).
unsafe fn starts_at_level_navpoint(c: *mut c_void) -> bool {
    let np = rd::<*mut c_void>(c, CH_START_NAVPOINT);
    !np.is_null() && rd::<u32>(c, CH_FLAGS) & 0x100 == 0 && rd::<c_int>(c, CH_TYPE) != 7 && rd::<c_int>(np, NP_TYPE) == NAVPOINT_TYPE_LEVEL
}
unsafe fn is_serpent_part(c: *mut c_void) -> bool {
    rd::<c_int>(ch_info(c), CI_SPECIES) == 0x59 && character_is_serpent_part(c)
}

/// One door sound line ("+Open sound:" / "+Close sound:"): the parameters as the C++ passes them (the volume byte
/// times the float constant 1/255, in double: -ffp-eval-method=double).
unsafe fn door_sound_line(buf: *mut c_char, fmt: *const c_char, sr: *mut c_void) {
    let p = at::<u8>(sr, SR_PARAMS);
    sprintf!(buf, fmt, rd::<*mut c_char>(sr, SR_NAME), *p.add(1) as f32 as f64,
            (*p.add(0) as c_int as f64) * ((1.0f32 / 255.0f32) as f64), *p.add(2) as f32 as f64);
}

/// The kept record that the new cutscene actions of `c` belong to. Not for an actor whom the cutscene script itself places: that is somebody
/// else of the same name.
unsafe fn record_to_join(c: *mut c_void, level: bool) -> Option<&'static Vec<u8>> {
    let np = rd::<*mut c_void>(c, CH_START_NAVPOINT) as usize;
    let first = g!(cutscene_navpoints) as usize;
    if level || rd::<c_int>(c, CH_CUTSCENE_OBJECT) < 0 || (first..first + NP_SIZE * cutscene_navpoint_count.max(0) as usize).contains(&np) {
        return None;
    }
    keep().skipped_record(&c_bytes(Character_get_name(c)))
}
/// A record as the file had it.
unsafe fn write_record(f: *mut c_void, r: &[u8]) {
    for l in r.split(|&c| c == b'\n') {
        let l = l.strip_suffix(b"\r").unwrap_or(l);
        File_write_line(f, l.as_ptr() as *const c_char, l.len() as c_int);
    }
}

/// 0x4e9310. The inactive characters are counted without the serpent-part test of the second pass (the original's
/// bug, kept: the last name slot then holds what the pool held, in both builds the same bytes).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_write_level_script(filename: *const c_char, level: bool) -> c_int {
    count(F_SCRIPT_WRITE_LEVEL_SCRIPT);
    if level {
        rename_borrowed_ambients();
    }
    let mut st = MaybeUninit::<FileStore>::uninit();
    let f = st.as_mut_ptr() as *mut c_void;
    let mut buf = [0 as c_char; 0x100];
    let b = buf.as_mut_ptr();
    File_ctor(f);

    if File_find(f, filename, path_scripts) {
        strcpy(b, filename);
        strcat(b, cs(c".bak"));
        let mut bst = MaybeUninit::<FileStore>::uninit();
        let bak = bst.as_mut_ptr() as *mut c_void;
        File_ctor(bak);
        if File_find(bak, b, path_scripts) {
            File_Delete(bak, core::ptr::null(), PATH_ANY);
        }
        File_make_backup(f, b, core::ptr::null(), PATH_ANY);
        File_dtor(bak);
    }
    let err = File_open(f, filename, 0x80000002u32 as c_int, path_scripts);
    if err != 0 {
        File_dtor(f);
        return err;
    }
    if !level {
        sprintf!(b, cs(c"$Level: \"%s\""), level_filename_p());
        File_write_line(f, b, -1);
        File_write_line(f, core::ptr::null(), -1);
    } else if level_is_town {
        File_write_line(f, cs(c"#Town"), -1);
    }
    File_write_line(f, cs(c"#Navpoints"), -1);
    if level {
        let mut i = 0;
        while i < navpoint_count {
            File_write_line(f, core::ptr::null(), -1);
            sh::script_write_navpoint(f, navpoint_at(i));
            i += 1;
        }
    } else {
        let mut i = 0;
        while i < cutscene_navpoint_count {
            File_write_line(f, core::ptr::null(), -1);
            sh::script_write_navpoint(f, cutscene_navpoint_at(i));
            i += 1;
        }
    }
    File_write_line(f, core::ptr::null(), -1);
    File_write_line(f, cs(c"#Objects"), -1);
    File_write_line(f, core::ptr::null(), -1);
    let mut merged: Vec<&Vec<u8>> = Vec::new();
    for head in [g!(living_list), g!(living_list_inactive)] {
        let mut c = live_next(head);
        while c != head {
            // EDITOR_FIX: G314 the type and the level the script file gave the character, while its lines are written (editor_values.rs)
            let live = (rd::<c_int>(c, CH_TYPE), rd::<i16>(c, CH_LEVEL));
            let said = crate::editor_values::values().for_writing(rd::<c_int>(c, CH_HANDLE), live);
            *at::<c_int>(c, CH_TYPE) = said.0;
            *at::<i16>(c, CH_LEVEL) = said.1;
            let wrote = sh::script_write_objects(f, c, level);
            *at::<c_int>(c, CH_TYPE) = live.0;
            *at::<i16>(c, CH_LEVEL) = live.1;
            if wrote {
                File_write_line(f, core::ptr::null(), -1);
                merged.extend(record_to_join(c, level));
            }
            c = live_next(c);
        }
    }
    // EDITOR_FIX: G220 the records of characters who were not there when the cutscene script was loaded
    if !level && *cutscene_script_table() != 0 {
        for r in keep().skipped_records().iter().filter(|r| !merged.iter().any(|m| core::ptr::eq(*m, *r))) {
            write_record(f, r);
            File_write_line(f, core::ptr::null(), -1);
        }
    }
    if level {
        File_write_line(f, cs(c"#Doors"), -1);
        File_write_line(f, core::ptr::null(), -1);
        let s3d = g!(level_s3d);
        let mut i = 0;
        while i < rd::<c_int>(s3d, S3D_NUM_MESHES) {
            let l = (rd::<*mut u8>(s3d, S3D_MESHES)).offset(LOBJ_SIZE as isize * i as isize) as *mut c_void;
            if rd::<u32>(l, LOBJ_FLAGS) & 0x100 == 0 {
                i += 1;
                continue;
            }
            let d = door_from_lobj(l);
            sprintf!(b, cs(c"$Door: \"%s\""), rd::<*mut c_char>(l, LOBJ_NAME));
            File_write_line(f, b, -1);
            if !rd::<*mut c_char>(d, DI_OPEN_SOUND + SR_NAME).is_null() {
                door_sound_line(b, cs(c"+Open sound: \"%s\" %.1f %.1f %.1f"), at::<u8>(d, DI_OPEN_SOUND) as *mut c_void);
                File_write_line(f, b, -1);
            }
            if !rd::<*mut c_char>(d, DI_CLOSE_SOUND + SR_NAME).is_null() {
                door_sound_line(b, cs(c"+Close sound: \"%s\" %.1f %.1f %.1f"), at::<u8>(d, DI_CLOSE_SOUND) as *mut c_void);
                File_write_line(f, b, -1);
            }
            if rd::<u32>(d, DI_STATE) & 8 != 0 {
                sprintf!(b, cs(c"+Locked: %.2f"), rd::<f32>(d, DI_LOCK) as f64);
                File_write_line(f, b, -1);
                let key = rd::<u32>(d, DI_KEY) as usize as *mut c_void;
                if !key.is_null() {
                    sprintf!(b, cs(c"+Key: \"%s\""), rd::<*mut c_char>(key, IT_NAME));
                    File_write_line(f, b, -1);
                }
            }
            File_write_line(f, core::ptr::null(), -1);
            i += 1;
        }
        File_write_line(f, cs(c"#Clicks"), -1);
        let mut i = 0;
        while i < lc_entry_count {
            let e = (g!(lc_entries) as *mut u8).offset(LC_SIZE as isize * i as isize) as *mut c_void;
            let o = rd::<*mut c_void>(e, LC_OBJECT);
            if o.is_null() {
                i += 1;
                continue;
            }
            sprintf!(b, cs(c"$Name: \"%s\""), rd::<*mut c_char>(o, LOBJ_NAME));
            File_write_line(f, b, -1);
            if rd::<c_int>(e, LC_GOLD) > 0 {
                sprintf!(b, cs(c"+Give: %d"), rd::<c_int>(e, LC_GOLD));
                File_write_line(f, b, -1);
            }
            if strlen(at::<c_char>(e, LC_NAME)) != 0 {
                sprintf!(b, cs(c"+Messagebox: \"%s\""), at::<c_char>(e, LC_NAME));
                File_write_line(f, b, -1);
            }
            File_write_line(f, core::ptr::null(), -1);
            i += 1;
        }

        let mut cnt: c_int = 0;
        let head = g!(living_list);
        let mut c = live_next(head);
        while c != head {
            if !is_serpent_part(c) && starts_at_level_navpoint(c) {
                cnt += 1;
            }
            c = live_next(c);
        }
        let head = g!(living_list_inactive);
        c = live_next(head);
        while c != head {
            if starts_at_level_navpoint(c) {
                cnt += 1;
            }
            c = live_next(c);
        }
        let names = NoRlsAllocPool_Alloc(g!(script_editor_alloc_pool), cnt * 8) as *mut *mut c_char;
        if !names.is_null() {
            let mut dups = 0;
            let mut n = 0usize;
            for head in [g!(living_list), g!(living_list_inactive)] {
                let mut c = live_next(head);
                while c != head {
                    if !is_serpent_part(c) && starts_at_level_navpoint(c) {
                        *names.add(n) = Character_get_name(c);
                        n += 1;
                    }
                    c = live_next(c);
                }
            }
            qsort(names as *mut c_void, cnt as usize, 8, core::mem::transmute::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32, unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>(sh::qsort_cmp_strptr));
            File_write_line(f, cs(c"/* Level script creatures:"), -1);
            let mut i = 0;
            while i < cnt {
                if i > 0 && strcmp(*names.add(i as usize), *names.add(i as usize - 1)) == 0 {
                    dups += 1;
                    sprintf!(sb(), cs(c"%s\t*** DUPLICATE NAME ***"), *names.add(i as usize));
                    File_write_line(f, sb(), -1);
                } else {
                    File_write_line(f, *names.add(i as usize), -1);
                }
                i += 1;
            }
            File_write_line(f, core::ptr::null(), -1);
            sprintf!(sb(), cs(c"Total duplicate names found: %d"), dups);
            File_write_line(f, sb(), -1);
            File_write_line(f, cs(c"*/"), -1);
            File_write_line(f, core::ptr::null(), -1);
        }
        // POOL64(0x800): 0x1000 in the 64-bit build (vsdk.h).
        NoRlsAllocPool_Init(g!(script_editor_alloc_pool), g!(script_editor_alloc_pool_buffer), EF_POOL_SIZE);
    }
    File_write_line(f, cs(c"#End"), -1);
    let r = File_close(f);
    File_dtor(f);
    r
}

/// POOL64(0x800) of the 64-bit build; the glue header asserts it (EF_POOL_SIZE).
const EF_POOL_SIZE: c_int = 0x1000;

/// 0x4e9ba0. The position and the nine orientation values get + 0.0f before they are formatted (the C++'s
/// MODERN_BUILD fix of round 12: the UCRT prints a negative zero as "-0.000000", VC6's CRT without the sign).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_write_navpoint(f: *mut c_void, np: *mut c_void) {
    count(F_SCRIPT_WRITE_NAVPOINT);
    let mut buf = [0 as c_char; 0x100];
    let mut orient = [0f32; 9];
    if strlen(at::<c_char>(np, NP_NAME)) == 0 {
        return;
    }
    sprintf!(sb(), cs(c"$Name:\t\"%s\""), at::<c_char>(np, NP_NAME));
    File_write_line(f, sb(), -1);
    sprintf!(sb(), cs(c"$Type:\t\"%s\""), *script_navpoint_type_names.as_ptr().offset(rd::<c_int>(np, NP_TYPE) as isize));
    File_write_line(f, sb(), -1);
    if rd::<c_int>(np, NP_LAYER) >= 0 {
        sprintf!(sb(), cs(c"+Plane:\t%d"), rd::<c_int>(np, NP_LAYER));
        File_write_line(f, sb(), -1);
    }
    let pos = [rd::<f32>(np, NP_POS) + 0.0f32, rd::<f32>(np, NP_POS + 4) + 0.0f32, rd::<f32>(np, NP_POS + 8) + 0.0f32];
    vector3_to_cstr(buf.as_mut_ptr(), 0x100, pos.as_ptr() as *const c_void, 2);
    sprintf!(sb(), cs(c"$Position:\t%s"), buf.as_ptr());
    File_write_line(f, sb(), -1);
    matrix_set_from_angles(orient.as_mut_ptr() as *mut c_void, 0.0, 0.0, rd::<f32>(np, NP_HEADING));
    for v in orient.iter_mut() {
        *v += 0.0f32;
    }
    matrix3_to_cstr(buf.as_mut_ptr(), 0x100, orient.as_ptr() as *const c_void, 6);
    sprintf!(sb(), cs(c"$Orientation:\t%s"), buf.as_ptr());
    File_write_line(f, sb(), -1);
}

/// The header line of one text (a name of the game or of the side table).
unsafe fn header_line(f: *mut c_void, fmt: *const c_char, s: *const c_char) {
    sprintf!(sb(), fmt, s);
    File_write_line(f, sb(), -1);
}
fn c_text(s: &[u8]) -> CString {
    CString::new(s).unwrap_or_default()
}

/// 0x4e9ce0. "+Trigger:" ends with its own "\n" (kept). In the original a character whose start navpoint is of another type gets its
/// "+Action:" lines with no header, and they join the character before (G220, fixed here).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_write_objects(f: *mut c_void, c: *mut c_void, level: bool) -> bool {
    count(F_SCRIPT_WRITE_OBJECTS);
    let mut args = [0 as c_char; 0x104];
    let mut msg = [0 as c_char; 0x100];
    let mut name = [0 as c_char; 0x104];
    let mut so: *mut c_void = null_mut();

    if rd::<u32>(c, CH_FLAGS) & 0x100 != 0 {
        return false;
    }
    if level && rd::<c_int>(c, CH_TYPE) == 7 {
        return false;
    }
    if is_serpent_part(c) {
        return false;
    }
    if level {
        let mut i = 0;
        while i < script_object_count {
            if rd::<c_int>(script_object_at(i), SO_HANDLE) == rd::<c_int>(c, CH_HANDLE) {
                so = script_object_at(i);
                break;
            }
            i += 1;
        }
    } else {
        let mut i = 0;
        while i < cutscene_script_object_count {
            if rd::<c_int>(cutscene_script_object_at(i), SO_HANDLE) == rd::<c_int>(c, CH_HANDLE) {
                so = cutscene_script_object_at(i);
                break;
            }
            i += 1;
        }
    }
    let np = rd::<*mut c_void>(c, CH_START_NAVPOINT);
    let kept = keep().find(rd::<c_int>(c, CH_HANDLE), level);
    // EDITOR_FIX: G220 whose record it is depends on the table the start navpoint stands in, not on its type
    let first = g!(cutscene_navpoints) as usize;
    let of_cutscene = (np as usize) >= first && (np as usize) < first + NP_SIZE * cutscene_navpoint_count.max(0) as usize;
    // EDITOR_FIX: G220 a character who came back after the cutscene script was loaded without them: their record from the file, then the
    // new actions, in one record (of two, the next Load kept one: the old actions were lost)
    if let Some(r) = record_to_join(c, level) {
        write_record(f, r);
    } else if np.is_null() {
        // The leader and the party have no start navpoint after a saved game is loaded; a cutscene script's record of them needs one only
        // as a text (the parser does not look it up).
        if level || so.is_null() || rd::<c_int>(so, SO_NUM_ACTIONS) == 0 {
            return false;
        }
        header_line(f, cs(c"$Name:\t\t\t\t\"%s\""), Character_get_name(c));
        File_write_line(f, cs(c"+No create"), -1);
        let start = if kept.start.is_empty() { c_text(b"$player1-01") } else { c_text(&kept.start) };
        header_line(f, cs(c"$Start position:\t\"%s\""), start.as_ptr());
    } else if level && of_cutscene {
        // An actor of the cutscene script. The level script cannot name its navpoint, so it can hold neither the actor nor its actions.
        if !so.is_null() && rd::<c_int>(so, SO_NUM_ACTIONS) > 0 {
            sprintf!(msg.as_mut_ptr(), cs(c"The level actions of %s are not saved: it starts at a navpoint of the cutscene script."), Character_get_name(c));
            sh::editor_dialog_show(400, cs(c"Warning!") as *mut c_char, msg.as_mut_ptr(), EDITOR_DIALOG_OK, core::ptr::null(),
                                   core::ptr::null(), core::ptr::null(), 0xb);
        }
        return false;
    } else if level != of_cutscene {
        sprintf!(sb(), cs(c"$Name:\t\t\t\t\"%s\""), Character_get_name(c));
        File_write_line(f, sb(), -1);
        sprintf!(sb(), cs(c"$Character:\t\t\t\"%s\""), rd::<*mut c_char>(ch_info(c), CI_NAME));
        File_write_line(f, sb(), -1);
        match rd::<c_int>(c, CH_TYPE) {
            5 | 6 => File_write_line(f, cs(c"+Monster"), -1),
            9 | 10 => File_write_line(f, cs(c"+Boss"), -1),
            _ => {}
        }
        if rd::<u32>(c, CH_FLAGS) & 0x40 != 0 {
            File_write_line(f, cs(c"+Miniboss"), -1);
        }
        if kept.hidden || (!so.is_null() && rd::<u8>(so, SO_HIDDEN) != 0) {
            sprintf!(sb(), cs(c"+Hidden"));
            File_write_line(f, sb(), -1);
        }
        if !so.is_null() && rd::<c_int>(so, SO_TRIGGER_LEVEL) != -1 {
            sprintf!(sb(), cs(c"+Trigger: \"%s\" \"%s\"\n"), level_script_table_name(rd::<c_int>(so, SO_TRIGGER_LEVEL)),
                    at::<c_char>(so, SO_TRIGGER));
            File_write_line(f, sb(), -1);
        } else if let Some((lv, flag)) = &kept.trigger {
            let (lv, flag) = (c_text(lv), c_text(flag));
            sprintf!(sb(), cs(c"+Trigger: \"%s\" \"%s\"\n"), lv.as_ptr(), flag.as_ptr());
            File_write_line(f, sb(), -1);
        }
        if Character_get_team(c) != rd::<c_int>(ch_info(c), CI_TEAM) {
            sprintf!(sb(), cs(c"+Team:\t\"%s\""), *team_names.as_ptr().offset(Character_get_team(c) as isize));
            File_write_line(f, sb(), -1);
        }
        if rd::<c_int>(c, CH_TYPE) != 7 && rd::<u32>(c, CH_FLAGS) & 0x400000 != 0 {
            sprintf!(sb(), cs(c"+Level:\t%d"), rd::<i16>(c, CH_LEVEL) as c_int);
            File_write_line(f, sb(), -1);
        }
        // EDITOR_FIX: G227 the item the script puts into the character's hand
        if let Some(p) = &kept.prop {
            header_line(f, cs(c"+Prop:\t\t\t\t\"%s\""), c_text(p).as_ptr());
        }
        sprintf!(sb(), cs(c"$Start position:\t\"%s\""), at::<c_char>(rd::<*mut c_void>(c, CH_START_NAVPOINT), NP_NAME));
        File_write_line(f, sb(), -1);
    } else {
        if so.is_null() {
            return false;
        }
        sprintf!(sb(), cs(c"$Name:\t\t\t\t\"%s\""), Character_get_name(c));
        File_write_line(f, sb(), -1);
        File_write_line(f, cs(c"+No create"), -1);
        sprintf!(sb(), cs(c"$Start position:\t\"%s\""), at::<c_char>(rd::<*mut c_void>(c, CH_START_NAVPOINT), NP_NAME));
        File_write_line(f, sb(), -1);
    }
    if so.is_null() {
        return true;
    }
    let mut pending = false;
    let mut i = 0;
    while i < rd::<c_int>(so, SO_NUM_ACTIONS) {
        let ty = rd::<c_int>(action(so, i), SA_TYPE);
        if ty == A_MOVE_THROUGH {
            pending = true;
        } else if ty == A_WALK_TO || ty == A_RUN_TO {
            if pending {
                pending = false;
            }
        } else if pending {
            sprintf!(msg.as_mut_ptr(),
                    cs(c"Script for %s contains walk/run through commands that don't terminate with a walk/run to command."),
                    Character_get_name(c));
            sh::editor_dialog_show(400, cs(c"Warning!") as *mut c_char, msg.as_mut_ptr(), EDITOR_DIALOG_OK, core::ptr::null(),
                                   core::ptr::null(), core::ptr::null(), 0xb);
            break;
        }
        i += 1;
    }
    let fmt = cs(c"+Action:\t\t\t\"%s\"");
    i = 0;
    while i < rd::<c_int>(so, SO_NUM_ACTIONS) {
        sh::script_action_format(name.as_mut_ptr(), args.as_mut_ptr(), action(so, i), c);
        sprintf!(sb(), fmt, name.as_ptr());
        if strlen(args.as_ptr()) != 0 {
            strcat(sb(), cs(c"\t"));
            strcat(sb(), args.as_ptr());
        }
        File_write_line(f, sb(), -1);
        i += 1;
    }
    true
}

/// The whole of a table, as TextFile reads it; None when it cannot be opened.
pub(crate) unsafe fn read_table(name: *const c_char, path_id: c_int) -> Option<Vec<u8>> {
    if let Some(t) = backup::working_text(core::ffi::CStr::from_ptr(name), path_id) {
        return t;
    }
    let mut store = MaybeUninit::<TextFileStore>::uninit();
    let tf = store.as_mut_ptr() as *mut c_void;
    TextFile_ctor(tf);
    let text = if TextFile_Open(tf, name, path_id) == 0 {
        let v = core::slice::from_raw_parts(rd::<*const u8>(tf, TF_BUFFER), rd::<c_int>(tf, TF_SIZE).max(0) as usize).to_vec();
        TextFile_Close(tf);
        Some(v)
    } else {
        None
    };
    TextFile_dtor(tf);
    text
}
const TF_BUFFER: usize = 0x0;
const TF_SIZE: usize = 0x54;

/// The new text into `temp`, then in place of the table. The old file goes only once the new one is written and closed without an error;
/// the original deleted it first.
unsafe fn replace_table(name: *const c_char, temp: *const c_char, path_id: c_int, lines: &[Vec<u8>]) -> c_int {
    let mut os = MaybeUninit::<FileStore>::uninit();
    let mut us = MaybeUninit::<FileStore>::uninit();
    let (old, out) = (os.as_mut_ptr() as *mut c_void, us.as_mut_ptr() as *mut c_void);
    File_ctor(old);
    File_ctor(out);
    let mut err = File_open(out, temp, 0x80000002u32 as c_int, path_id);
    if err == 0 {
        for l in lines {
            File_write_line(out, l.as_ptr() as *const c_char, l.len() as c_int);
        }
        err = File_close(out);
        if err == 0 {
            err = File_Delete(old, name, path_id);
        }
        if err == 0 {
            err = File_make_backup(out, name, temp, path_id);
        } else {
            File_Delete(out, temp, path_id);
        }
    }
    File_dtor(out);
    File_dtor(old);
    err
}
/// Loose or packed.
pub(crate) unsafe fn file_exists(name: *const c_char, path_id: c_int) -> bool {
    let mut s = MaybeUninit::<FileStore>::uninit();
    let f = s.as_mut_ptr() as *mut c_void;
    File_ctor(f);
    let found = File_find(f, name, path_id);
    File_dtor(f);
    found
}
/// A whole text for replace_table.
fn whole_lines(t: &[u8]) -> Vec<Vec<u8>> {
    t.strip_suffix(b"\n").unwrap_or(t).split(|&c| c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l).to_vec()).collect()
}
/// The result of a table that Save cannot use (any value but 0: script_save shows "Error occurred while writing").
const TABLE_UNUSABLE: c_int = -1;

unsafe fn c_bytes(s: *const c_char) -> Vec<u8> {
    core::ffi::CStr::from_ptr(s).to_bytes().to_vec()
}
unsafe fn ambient_navpoints() -> impl Iterator<Item = *mut c_void> {
    (0..navpoint_count).map(|i| navpoint_at(i)).filter(|&np| rd::<c_int>(np, NP_TYPE) == NAVPOINT_TYPE_AMBIENT)
}
unsafe fn ambient_at(i: c_int) -> *mut c_void {
    (g!(level_ambients) as *mut u8).add(LA_SIZE * i as usize) as *mut c_void
}
/// The texts of the level's other scripts (<level>_*script.tbl, loose or packed), without the file that this Save writes.
unsafe fn other_scripts() -> Vec<Vec<u8>> {
    unsafe extern "C" fn of_level(node: *mut c_void) -> bool {
        let n = c_bytes(at::<c_char>(node, FF_NAME)).to_ascii_lowercase();
        let level = [&c_bytes(level_filename_p()).to_ascii_lowercase()[..], b"_"].concat(); // not sewerboss for sewer
        n.starts_with(&level) && n.ends_with(b"script.tbl") && !n.ends_with(b"cscript.tbl")
    }
    let mut names: Vec<Vec<u8>> = Vec::new();
    let mut list = MaybeUninit::<ListHead>::uninit();
    let l = list.as_mut_ptr() as *mut c_void;
    file_find_files(l, path_scripts, cs(c"*.*"), 5, of_level as *const c_void);
    let mut node = rd::<*mut c_void>(l, FF_NEXT);
    while node != l {
        names.push(c_bytes(at::<c_char>(node, FF_NAME)));
        node = rd::<*mut c_void>(node, FF_NEXT);
    }
    free_file_list(l);
    backup::packed_scripts(|name| {
        let mut entry = [0u64; 0x48 / 8];
        let n = entry.as_mut_ptr() as *mut c_void;
        if strlen(name) < 0x28 {
            strcpy(at::<c_char>(n, FF_NAME), name);
            if of_level(n) && !names.iter().any(|m| m.eq_ignore_ascii_case(&c_bytes(name))) {
                names.push(c_bytes(name));
            }
        }
    });
    let own = c_bytes(ui_inputbox_get_text(g!(script_editor_save_filename_inputbox)));
    names.iter().filter(|n| !n.eq_ignore_ascii_case(&own)).filter_map(|n| read_table(c_text(n).as_ptr(), path_scripts)).collect()
}
unsafe fn has_ambient(np: *mut c_void) -> bool {
    let pos = rd::<[f32; 3]>(np, NP_POS);
    (0..level_ambient_count).any(|i| rd::<c_int>(ambient_at(i), LA_EMITTER) >= 0 && rd::<[f32; 3]>(ambient_at(i), LA_POS) == pos)
}

/// EDITOR_FIX: G221 a new ambient navpoint gets the first name free in the open script, which can be the name of another script's line in
/// the level table they share ("$ambient001" in masad_v2). It gets a name that no line has: with a sound of its own that would overwrite the
/// other script's line, and without one it would play the other script's sound at the next load.
unsafe fn rename_borrowed_ambients() {
    for np in ambient_navpoints() {
        let name = c_bytes(at::<c_char>(np, NP_NAME));
        if !keep().is_foreign(&name) {
            continue;
        }
        let taken = |n: &[u8]| (0..navpoint_count).any(|i| c_bytes(at::<c_char>(navpoint_at(i), NP_NAME)).eq_ignore_ascii_case(n))
            || (0..cutscene_navpoint_count).any(|i| c_bytes(at::<c_char>(cutscene_navpoint_at(i), NP_NAME)).eq_ignore_ascii_case(n));
        let new = keep().free_ambient_name(&taken);
        if new.len() < 0x10 {
            strcpy(at::<c_char>(np, NP_NAME), c_text(&new).as_ptr());
        }
    }
}

/// 0x4ea1e0. The original copies the old table until a line equals "#Ambient Sounds", for ever without one (C221), and writes back only
/// the lines whose navpoints the open script has (G221).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_write_level_table(table: *const c_char, temp: *const c_char) -> c_int {
    count(F_SCRIPT_WRITE_LEVEL_TABLE);
    // EDITOR_FIX: C221 a table without the section is left alone
    let Some(old) = read_table(table, path_tables_levels) else { return TABLE_UNUSABLE };
    let (old, as_loaded) = crate::editor_undo::table_text(false, old);
    if as_loaded {
        return replace_table(table, temp, path_tables_levels, &whole_lines(&old));
    }
    let mut sounds_now = Vec::new();
    for i in 0..level_ambient_count {
        let la = ambient_at(i);
        let e = rd::<c_int>(la, LA_EMITTER);
        if e < 0 {
            continue;
        }
        let s = (g!(sounds) as *mut u8).offset(SND_SIZE as isize * sh::sound_emitter_get_sound(e) as isize) as *mut c_void;
        let (min_range, volume, rolloff) = (rd::<f32>(s, SND_MIN_RANGE), rd::<f32>(s, SND_VOLUME), rd::<f32>(s, SND_ROLLOFF));
        let delay_ms = sh::sound_emitter_get_repeat_delay(e);
        let sound = c_bytes(at::<c_char>(s, SND_NAME));
        // EDITOR_FIX: (K220's neighbour) the numbers as typed, not cut to one decimal
        let text = tables::ambient_text(&sound, min_range, volume, rolloff, delay_ms);
        sounds_now.push(tables::Ambient { pos: rd::<[f32; 3]>(la, LA_POS), sound, min_range, volume, rolloff, delay_ms, text });
    }
    // EDITOR_FIX: G221 every line the open script does not define stays, byte for byte
    let navs: Vec<tables::AmbientNav> = ambient_navpoints().map(|np| {
        let name = c_bytes(at::<c_char>(np, NP_NAME));
        if has_ambient(np) {
            keep().sounds_now(&name);
        }
        tables::AmbientNav { pos: rd::<[f32; 3]>(np, NP_POS), keep_line: keep().is_foreign(&name) || keep().is_silent(&name), name }
    }).collect();
    // EDITOR_FIX: G221 the line of a deleted or renamed navpoint goes, unless another script of the level has the name too (nearly all have)
    let mut navs = navs;
    let gone: Vec<Vec<u8>> = keep().gone_ambients().iter().filter(|g| !navs.iter().any(|n| n.name.eq_ignore_ascii_case(g))).cloned().collect();
    if !gone.is_empty() {
        let others = other_scripts();
        navs.extend(gone.into_iter().filter(|g| !others.iter().any(|t| tables::defines_navpoint(t, g)))
            .map(|name| tables::AmbientNav { name, pos: [f32::NAN; 3], keep_line: false }));
    }
    match tables::rewrite_level_table(&old, &navs, &sounds_now) {
        Some(lines) => replace_table(table, temp, path_tables_levels, &lines),
        None => TABLE_UNUSABLE,
    }
}

/// 0x4ea500. The original's "#Level:" search never ends at the end of a file without "#End" (C221), and it writes every item in memory
/// that has a navpoint pointer: an item of another script keeps the pointer its slot held in an earlier level (level_items_parse_table
/// sets it for the open script's items only), so it came out twice (G222).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_level_items_write_table(temp: *const c_char) -> c_int {
    count(F_LEVEL_ITEMS_WRITE_TABLE);
    let table = cs(c"level_items.tbl");
    // EDITOR_FIX: C221 a table without the section and without its end is left alone
    let Some(old) = read_table(table, path_tables) else { return TABLE_UNUSABLE };
    let (old, as_loaded) = crate::editor_undo::table_text(true, old);
    if as_loaded {
        return replace_table(table, temp, path_tables, &whole_lines(&old));
    }
    let script = c_bytes(level_script_name_p());
    // EDITOR_FIX: G222 only the items of the open script come from memory
    let mine: Vec<*mut c_void> = (0..level_item_count).map(|i| (g!(level_items) as *mut u8).add(LI_SIZE * i as usize) as *mut c_void)
        .filter(|&li| c_bytes(at::<c_char>(li, LI_SCRIPT)).eq_ignore_ascii_case(&script)).collect();
    let used = core::cell::RefCell::new(vec![false; mine.len()]);
    let text = |li: *mut c_void, event: Option<(&[u8], &[u8])>| {
        let mut v = Vec::new();
        let mut line = [0 as c_char; 0x200];
        let l = line.as_mut_ptr();
        sprintf!(l, cs(c"$Name: \"%s\""), at::<c_char>(li, LI_NAME));
        v.push(c_bytes(l));
        sprintf!(l, cs(c"$Script: \"%s\""), at::<c_char>(li, LI_SCRIPT));
        v.push(c_bytes(l));
        sprintf!(l, cs(c"$Item: \"%s\""), rd::<*mut c_char>(rd::<*mut c_void>(li, LI_TYPE), IT_NAME));
        v.push(c_bytes(l));
        sprintf!(l, cs(c"$Navpoint: \"%s\""), at::<c_char>(rd::<*mut c_void>(li, LI_NAVPOINT), NP_NAME));
        v.push(c_bytes(l));
        if rd::<c_int>(li, LI_COUNT) > 1 {
            sprintf!(l, cs(c"+Count: %d"), rd::<c_int>(li, LI_COUNT));
            v.push(c_bytes(l));
        }
        if rd::<c_int>(li, LI_FLAG_LEVEL) != -1 {
            sprintf!(l, cs(c"+Event: \"%s\" \"%s\""), level_script_table_name(rd::<c_int>(li, LI_FLAG_LEVEL)), at::<c_char>(li, LI_FLAG));
            v.push(c_bytes(l));
        } else if let Some((lv, flag)) = event {
            v.push([b"+Event: \"", lv, b"\" \"", flag, b"\""].concat()); // a level the game does not know
        }
        v
    };
    let mut own = |r: &tables::ItemRecord| {
        let Some(k) = (0..mine.len()).find(|&k| !used.borrow()[k] && c_bytes(at::<c_char>(mine[k], LI_NAME)).eq_ignore_ascii_case(r.name)) else {
            return tables::Own::Drop;
        };
        used.borrow_mut()[k] = true;
        // An item or a navpoint the game did not find is not in memory: the file's text is all there is.
        if rd::<*mut c_void>(mine[k], LI_NAVPOINT).is_null() || item_type_find(c_text(r.item).as_ptr()) < 0 {
            return tables::Own::Keep;
        }
        tables::Own::Write(text(mine[k], r.event))
    };
    let mut new = || (0..mine.len()).filter(|&k| !used.borrow()[k] && !rd::<*mut c_void>(mine[k], LI_NAVPOINT).is_null()).map(|k| text(mine[k], None)).collect();
    match tables::rewrite_level_items(&old, &c_bytes(level_script_table_name(cur_level_index)), &script, &mut own, &mut new) {
        Some(lines) => replace_table(table, temp, path_tables, &lines),
        None => TABLE_UNUSABLE,
    }
}

/// The save error box (SE_SAVE_ERROR).
unsafe fn save_error(msg: *mut c_char, fmt: *const c_char, arg: *const c_char) {
    sprintf!(msg, fmt, arg);
    sh::editor_dialog_show(400, cs(c"Error!") as *mut c_char, msg, EDITOR_DIALOG_OK, core::ptr::null(), core::ptr::null(),
                           core::ptr::null(), 0xb);
}

/// 0x4eac70
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_save(result: c_int) {
    count(F_SCRIPT_SAVE);
    let mut filename = [0 as c_char; 0x24];
    let mut msg = [0 as c_char; 0x100];
    let mut table_name = [0 as c_char; 0x100];
    let m = msg.as_mut_ptr();
    strcpy(filename.as_mut_ptr(), ui_inputbox_get_text(g!(script_editor_save_filename_inputbox)));
    sprintf!(table_name.as_mut_ptr(), cs(c"%s.tbl"), level_filename_p());
    let ro = cs(c"Unable to save because the script file \"%s\" is read-only. Make sure you have the file checked out.");
    let ro_t = cs(c"Unable to save because the table file \"%s\" is read-only. Make sure you have the file checked out.");
    let werr = cs(c"Error occurred while writing \"%s\". The old files are unchanged.");
    match result {
        backup::RESULT_BACKUP => {
            let mut text = backup::last_message();
            sh::editor_dialog_show(if text.len() > 166 { 560 } else { 400 }, cs(c"Error!") as *mut c_char, text.as_mut_ptr() as *mut c_char, EDITOR_DIALOG_OK, core::ptr::null(),
                                   core::ptr::null(), core::ptr::null(), 0xb);
            return;
        }
        0 => {
            sprintf!(m, cs(c"Script \"%s\" saved."), filename.as_ptr());
            sh::script_editor_set_status(m);
            ui_element_set_disabled(g!(script_editor_save_window), true);
            return;
        }
        1 => return save_error(m, ro, filename.as_ptr()),
        2 => return save_error(m, ro_t, table_name.as_ptr()),
        3 => return save_error(m, ro_t, cs(c"level_items.tbl")),
        4 => return save_error(m, werr, filename.as_ptr()),
        5 => return save_error(m, werr, table_name.as_ptr()),
        6 => return save_error(m, werr, cs(c"level_items.tbl")),
        _ => {}
    }
    sprintf!(m, cs(c"Unknown error occurred... Don't panic -- get Niq!"));
    sh::editor_dialog_show(400, cs(c"Error!") as *mut c_char, m, EDITOR_DIALOG_OK, core::ptr::null(), core::ptr::null(),
                           core::ptr::null(), 0xb);
}

/// 0x4eae10
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_save_kind_radio_cb(event: c_int, _value: c_int) -> bool {
    count(F_SAVE_KIND_RADIO_CB);
    let mut filename = [0 as c_char; 0x24];
    if event == 0x13 {
        let nb = g!(script_editor_save_name_inputbox);
        if ui_checkbox_is_checked(g!(script_editor_save_level_radio)) {
            ui_inputbox_set_text(nb, level_script_name_p());
            ui_element_set_hidden(nb, true);
            wr::<c_int>(nb, UII_MAX_LENGTH, (0x20 - b"_script.tbl".len()) as c_int);
            str_copy_append_32(filename.as_mut_ptr(), level_script_name_p(), cs(c"_script.tbl"));
        } else {
            ui_element_set_visible(nb, true);
            ui_gadget_set_focus(nb);
            wr::<c_int>(nb, UII_MAX_LENGTH, (0x20 - b"_cscript.tbl".len()) as c_int);
            str_copy_append_32(filename.as_mut_ptr(), ui_inputbox_get_text(nb), cs(c"_cscript.tbl"));
        }
        ui_inputbox_set_text(g!(script_editor_save_filename_inputbox), filename.as_ptr());
        return true;
    }
    false
}

/// 0x4eaf00
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_save_ok_cb(event: c_int, value: c_int) -> bool {
    count(F_SAVE_OK_CB);
    if value == id_of(g!(script_editor_save_ok_button)) && event == UI_EVENT_PRESSED {
        save_pressed();
        return true;
    }
    false
}
/// Round 20: the three calls that the original has in both of the Save window's callbacks, with the question before a strange script is replaced.
pub(crate) unsafe fn save_pressed() {
    if crate::editor_place::holds_save() {
        return;
    }
    let result = sh::script_save_files();
    sh::script_save(result);
    if result == 0 {
        ui_element_set_disabled(g!(script_editor_save_window), true);
        crate::editor_place::tell_last();
    }
}

/// 0x4eaf40
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_save_cancel_cb(event: c_int, value: c_int) -> bool {
    count(F_SAVE_CANCEL_CB);
    if value == id_of(g!(script_editor_save_cancel_button)) && event == UI_EVENT_PRESSED {
        ui_element_set_disabled(g!(script_editor_save_window), true);
        return true;
    }
    false
}

/// 0x4eaf70 (the type-ahead of the load window's name box, SE_COMPLETE).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_script_name_cb(event: c_int, _value: c_int) -> bool {
    count(F_SCRIPT_NAME_CB);
    let mut first: *mut c_void = null_mut();
    match event {
        0x14 => {
            if ui_key == KEY_ENTER && ui_gadget_is_shown(g!(script_editor_load_ok_button)) && sh::script_editor_load_selected_script() {
                ui_element_set_disabled(g!(script_editor_load_window), true);
            }
            true
        }
        0x15 => {
            let lb = g!(script_editor_load_listbox);
            let text = ui_inputbox_get_text(g!(script_editor_load_name_inputbox));
            let len = strlen(text) as c_int;
            if len > 0 {
                let head = at::<u8>(lb, LB_ENTRIES) as *mut c_void;
                let mut e = rd::<*mut c_void>(head, LE_NEXT);
                while e != head {
                    if _strnicmp(text, le_text(e), len as usize) == 0 {
                        if first.is_null() {
                            first = e;
                        }
                        if _stricmp(text, le_text(e)) == 0 {
                            break;
                        }
                    }
                    e = rd::<*mut c_void>(e, LE_NEXT);
                }
                if !first.is_null() {
                    sh::ui_listbox_set_vscroll(lb, rd::<c_int>(first, LE_Y), false);
                }
                if e != head {
                    sh::ui_listbox_select_entry(lb, e, true);
                    ui_element_set_visible(g!(script_editor_load_ok_button), true);
                    return true;
                }
            }
            sh::ui_listbox_clear_selection(lb);
            ui_element_set_hidden(g!(script_editor_load_ok_button), true);
            true
        }
        _ => false,
    }
}

/// 0x4eb080
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_load_selected_script() -> bool {
    count(F_LOAD_SELECTED_SCRIPT);
    if crate::editor_undo::holds_load(ui_checkbox_is_checked(g!(script_editor_load_level_radio))) {
        return false;
    }
    if ui_checkbox_is_checked(g!(script_editor_load_level_radio)) {
        let ambients = crate::editor_undo::ambients_unsaved();
        level_script_reload();
        script_ambients_dirty |= ambients;
        wr::<c_int>(g!(script_editor_hover), PK_KIND, SE_PICK_NONE);
        wr::<c_int>(g!(script_editor_sel), PK_KIND, SE_PICK_NONE);
        sh::script_editor_sync_cutscene_button();
        return true;
    }
    if cutscene_set_data_path(g!(the_cutscene), ui_inputbox_get_text(g!(script_editor_load_name_inputbox))) < 0 {
        return false;
    }
    cutscene_script_load(ui_inputbox_get_text(g!(script_editor_load_name_inputbox)));
    wr::<c_int>(g!(script_editor_hover), PK_KIND, SE_PICK_NONE);
    wr::<c_int>(g!(script_editor_sel), PK_KIND, SE_PICK_NONE);
    sh::script_editor_sync_cutscene_button();
    true
}

/// 0x4eb0f0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_load_listbox_cb(event: c_int, _value: c_int) -> bool {
    count(F_LOAD_LISTBOX_CB);
    match event {
        UI_EVENT_LIST_SELECT => {
            ui_inputbox_set_text(g!(script_editor_load_name_inputbox), le_text(sh::ui_listbox_get_selected(g!(script_editor_load_listbox))));
            ui_element_set_visible(g!(script_editor_load_ok_button), true);
            true
        }
        UI_EVENT_LIST_DBLCLICK => {
            if sh::script_editor_load_selected_script() {
                ui_element_set_disabled(g!(script_editor_load_window), true);
            }
            true
        }
        _ => false,
    }
}

/// 0x4eb140
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_load_kind_radio_cb(event: c_int, _value: c_int) -> bool {
    count(F_LOAD_KIND_RADIO_CB);
    if event == 0x13 {
        sh::script_editor_list_scripts();
        return true;
    }
    false
}

/// 0x4eb160
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_load_ok_cb(event: c_int, value: c_int) -> bool {
    count(F_LOAD_OK_CB);
    if value == id_of(g!(script_editor_load_ok_button)) && event == UI_EVENT_PRESSED {
        if sh::script_editor_load_selected_script() {
            ui_element_set_disabled(g!(script_editor_load_window), true);
        }
        return true;
    }
    false
}

/// 0x4eb190
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_load_cancel_cb(event: c_int, value: c_int) -> bool {
    count(F_LOAD_CANCEL_CB);
    if value == id_of(g!(script_editor_load_cancel_button)) && event == UI_EVENT_PRESSED {
        ui_element_set_disabled(g!(script_editor_load_window), true);
        return true;
    }
    false
}

/// 0x4eb530
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_params_window_cb(event: c_int, _value: c_int) -> bool {
    count(F_PARAMS_WINDOW_CB);
    if event != 0x14 {
        return false;
    }
    if ui_key == KEY_ENTER {
        ui_button_press(g!(script_editor_params_ok_button));
        return true;
    }
    if ui_key == KEY_ESC {
        ui_button_press(g!(script_editor_params_cancel_button));
        return true;
    }
    if ui_key == KEY_TAB {
        let mut i = 0;
        while i < 5 && param_inputbox(i) != ui_current_gadget {
            i += 1;
        }
        if i < 5 {
            ui_gadget_set_focus(param_inputbox((i + 1) % script_editor_param_field_count));
        }
        return true;
    }
    false
}

/// 0x4eb5c0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_params_ok_cb(event: c_int, _value: c_int) -> bool {
    count(F_PARAMS_OK_CB);
    let mut args = [0 as c_char; 0x104];
    let mut name = [0 as c_char; 0x104];
    if event == UI_EVENT_PRESSED {
        let a = action(script_editor_cur_script, le_data(script_editor_cur_action));
        match rd::<c_int>(a, SA_TYPE) {
            A_WAIT_AT | A_TURN_HOSTILE | A_SAY | A_LABEL | A_GOTO | A_NO_BLOCK | A_TRIGGER | A_TRIGGER_NAV | A_TRIGGER_VISIT
            | A_SHOW_HIDE | A_SYNCH | A_SYNCH_TELEPORT | A_COMBAT_MODE | A_GUARD_SPLINE | A_ONE_HAND => {
                wr::<c_int>(a, SA_ARG0C, atoi(ui_inputbox_get_text(param_inputbox(0))));
            }
            A_WANDER | A_WANDER_FOR => {
                let mut n = 1;
                wr::<c_int>(a, SA_ARG0C, atoi(ui_inputbox_get_text(param_inputbox(0))));
                if rd::<c_int>(a, SA_TYPE) == A_WANDER_FOR {
                    n = 2;
                    wr::<c_int>(a, SA_ARG10, atoi(ui_inputbox_get_text(param_inputbox(1))));
                }
                if atoi(ui_inputbox_get_text(param_inputbox(n))) == 0 {
                    wr::<u8>(a, SA_FLAG14, 0);
                } else {
                    wr::<u8>(a, SA_FLAG14, 1);
                }
            }
            A_PASS_GO => {
                sh::script_editor_store_string(a, ui_inputbox_get_text(param_inputbox(0)));
            }
            A_FOLLOW => {
                sh::script_editor_store_string(a, ui_inputbox_get_text(param_inputbox(0)));
                wr::<c_int>(a, SA_ARG0C, atoi(ui_inputbox_get_text(param_inputbox(1))));
            }
            _ => {}
        }
        update_action_line(a, name.as_mut_ptr(), args.as_mut_ptr());
        ui_element_set_disabled(g!(script_editor_params_window), true);
        return true;
    }
    false
}

/// 0x4eb760
#[no_mangle]
pub unsafe extern "C" fn rs_editor_files_script_editor_params_cancel_cb(event: c_int, _value: c_int) -> bool {
    count(F_PARAMS_CANCEL_CB);
    if event == UI_EVENT_PRESSED {
        ui_element_set_disabled(g!(script_editor_params_window), true);
        return true;
    }
    false
}
