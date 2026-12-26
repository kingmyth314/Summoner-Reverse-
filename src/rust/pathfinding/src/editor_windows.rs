//! Round 13 of the parallel Rust port (2026-12-21): the script editor, part 2 (lane editor_windows):
//! `script_editor_create_ui`, the windows no other lane owns (ambient sound, door, door lock / click object, creature,
//! level item, the mode list), their callbacks, the `show_*` / `list_*` functions that fill them and the two action
//! lists. The C++ reference: game/unnamed_script_editor_0x4de0b0.cpp (the bodies are `cpp_<name>` under
//! RUST_EDITOR_WINDOWS). Notes: src/rust/notes/editor_windows.md.
//!
//! Data stays C++'s: every gadget, window and table is the C++ global, reached by its plain name (no `static` in the
//! unit) and read or written at the 64-bit offsets below (asserted in modern/rust_editor_windows.cpp). Every call out
//! of the module is a direct call of the C++ name (a member function by its mangled name, the other lanes' functions
//! through editor_shared.rs, the C runtime by its C name), so a callback `create_ui` stores is the same address the
//! C++ stores. A virtual call the C++ makes on a static object of a known class is the direct call clang makes there
//! (the targets were read in the compiled unit, 2026-12-21); the one true virtual call (`obj::deinit`, slot 0) goes
//! through the vtable as in the C++.
//!
//! The floating point follows the 64-bit build's `-ffp-eval-method=double`: float expressions evaluated in double and
//! rounded where the C++ stores a float.
#![cfg(not(test))] // it calls C names (cargo test links no C++: src/rust/notes/devices.md)
#![allow(non_upper_case_globals, non_snake_case, static_mut_refs, clippy::missing_safety_doc, dead_code)]

use crate::editor_shared as sh;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of_mut, null_mut};

type P = *mut c_void;

// ---- The functions (the counters' order; engine/rust/editor_windows_rust.h EW_*) ------------------------------------

pub const F_DECIMAL_FILTER_CB: usize = 0;
pub const F_CREATE_UI: usize = 1;
pub const F_MODE_BUTTON_CB: usize = 2;
pub const F_AMBIENT_NAME_CB: usize = 3;
pub const F_AMBIENT_LISTBOX_CB: usize = 4;
pub const F_AMBIENT_FIELD_CB: usize = 5;
pub const F_AMBIENT_OK: usize = 6;
pub const F_AMBIENT_CANCEL_CB: usize = 7;
pub const F_CHOICE_OK_CB: usize = 8;
pub const F_CHOICE_CANCEL_CB: usize = 9;
pub const F_CHOICE_LISTBOX_CB: usize = 10;
pub const F_DOOR_SOUND_RADIO_CB: usize = 11;
pub const F_DOOR_SOUND_INPUTBOX_CB: usize = 12;
pub const F_DOOR_SOUND_LISTBOX_CB: usize = 13;
pub const F_DOOR_FIELD_CB: usize = 14;
pub const F_DOOR_LOCKED_CB: usize = 15;
pub const F_DOOR_SKILL_CB: usize = 16;
pub const F_DOOR_KEY_CB: usize = 17;
pub const F_DOOR_KEY_LISTBOX_CB: usize = 18;
pub const F_DOOR_OK: usize = 19;
pub const F_DOOR_CANCEL_CB: usize = 20;
pub const F_DOOR_ITEM_CB: usize = 21;
pub const F_DOOR_LOCK_ITEM_LISTBOX_CB: usize = 22;
pub const F_DOOR_LOCK_GIVE_CHECKBOX_CB: usize = 23;
pub const F_DOOR_LOCK_VALUE_CB: usize = 24;
pub const F_DOOR_LOCK_OK_CB: usize = 25;
pub const F_DOOR_LOCK_REMOVE_CB: usize = 26;
pub const F_CREATURE_LEVEL_CB: usize = 27;
pub const F_CREATURE_OK: usize = 28;
pub const F_CREATURE_CANCEL_CB: usize = 29;
pub const F_LEVEL_ITEM_CB: usize = 30;
pub const F_LEVEL_ITEM_LISTBOX_CB: usize = 31;
pub const F_LEVEL_ITEM_COUNT_CB: usize = 32;
pub const F_LEVEL_ITEM_OK: usize = 33;
pub const F_LEVEL_ITEM_CANCEL_CB: usize = 34;
pub const F_SHOW_CREATURE_INFO: usize = 35;
pub const F_SHOW_LEVEL_ITEM: usize = 36;
pub const F_LIST_AMBIENT_SOUNDS: usize = 37;
pub const F_LIST_DOOR_SOUNDS: usize = 38;
pub const F_SHOW_DOOR_LOCK: usize = 39;
pub const F_FILL_ACTION_LIST: usize = 40;
pub const F_FILL_ACTION_LISTS: usize = 41;
pub const F_COUNT: usize = 42;

rs_counters!(rs_editor_windows_counters, EditorWindowsCounters, F_COUNT);


// ---- The 64-bit layout (asserted in modern/rust_editor_windows.cpp) ------------------------------------------------

// ui_element / ui_gadget
const EL_ID: usize = 292;
const EL_CALLBACK: usize = 608;
// ui_button, ui_static, ui_inputbox
const BTN_FONT: usize = 968;
const ST_FONT: usize = 960;
const ST_HJUSTIFY: usize = 1040;
const IB_FONT: usize = 1460;
const IB_MAXLEN: usize = 1472;
const IB_FILTER: usize = 1520;
// ui_listbox, ui_listbox_entry
const LB_SPACING: usize = 780;
const LB_ENTRIES: usize = 792;
const LE_NEXT: usize = 16;
const LE_Y: usize = 32;
const LE_TEXT: usize = 64;
const LE_DATA: usize = 72;
const LE_COLORS: usize = 80;
// script_action, script_object
const SA_TYPE: usize = 0;
const SA_ARG0C: usize = 20;
const SA_SIZE: usize = 32;
const SO_ACTIONS: usize = 8;
const SO_NUM_ACTIONS: usize = 1748;
const SO_HANDLE: usize = 1756;
const SO_SIZE: usize = 1800;
// navpoint, level_item_rec
const NP_NAME: usize = 0;
const NP_POS: usize = 20;
const NP_LEVEL_ITEM: usize = 44;
const NP_SIZE: usize = 48;
const LI_NAME: usize = 0;
const LI_SCRIPT: usize = 32;
const LI_TYPE: usize = 64;
const LI_COUNT: usize = 72;
const LI_NAVPOINT: usize = 80;
const LI_FLAG_LEVEL: usize = 88;
const LI_FLAG: usize = 92;
const LI_SIZE: usize = 128;
// lc_entry, level_ambient, snd_sound
const LC_OBJECT: usize = 0;
const LC_NAME: usize = 8;
const LC_GOLD: usize = 268;
const LC_SIZE: usize = 272;
const AMB_EMITTER: usize = 0;
const AMB_SIZE: usize = 16;
const SND_NAME: usize = 0;
const SND_VOLUME: usize = 40;
const SND_MIN_RANGE: usize = 44;
const SND_ROLLOFF: usize = 52;
const SND_SIZE: usize = 64;
// file_find_node
const FF_NEXT: usize = 0;
const FF_NAME: usize = 16;
// door_info, sound_ref
const DI_STATE: usize = 84;
const DI_LOCK: usize = 88;
const DI_KEY: usize = 92; // ItemType *PTR32 (__ptr32 __uptr: a 32-bit field, zero-extended)
const DI_OPEN_SOUND: usize = 96;
const DI_CLOSE_SOUND: usize = 112;
const SR_NAME: usize = 0;
const SR_HANDLE: usize = 8;
const SR_PARAMS: usize = 12;
// ItemType, char_info, move_info, level_script_info
const IT_NAME: usize = 0;
const IT_KIND: usize = 8;
const IT_SLOT: usize = 44;
const IT_SIZE: usize = 328;
const CI_NAME: usize = 0;
const CI_MAX_HP: usize = 52;
const CI_MAX_AP: usize = 56;
const CI_LEVEL: usize = 64;
const CI_SKILL: usize = 232;
const CI_SIZE: usize = 1160;
const MI_ANIM_FILE: usize = 8;
const LS_NAME: usize = 0;
const LS_SIZE: usize = 120;
// Character
const CH_TYPE: usize = 24;
const CH_HANDLE: usize = 144;
const CH_FLAGS: usize = 832;
const CH_LOCO_ANIMS: usize = 1552;
const CH_BASE_MAX_HP: usize = 1624;
const CH_HP: usize = 1628;
const CH_BASE_MAX_AP: usize = 1632;
const CH_AP: usize = 1634;
const CH_LEVEL: usize = 1636;
const CH_XP: usize = 1640;
const CH_SKILL: usize = 1656;
const CH_INFO: usize = 1928;
// lobj, obj, item_obj, cutscene, level_info_block, script_editor_pick
const LOBJ_NAME: usize = 0;
const OBJ_NEXT: usize = 8;
const OBJ_TYPE: usize = 24;
const IO_LEVEL_ITEM: usize = 180;
const CS_PATH_ID: usize = 8;
const LV_SCRIPT_NAME: usize = 32;
const PICK_OBJECT: usize = 64; // script_editor_pick::object

// ---- Constants of the C++ ------------------------------------------------------------------------------------------

const UI_NO_ID: i32 = -99998;
const UI_EVENT_PRESSED: i32 = 0x0c;
const UI_EVENT_LIST_SELECT: i32 = 0x18;
const UI_EVENT_LIST_DBLCLICK: i32 = 0x19;
const KEY_ESC: i32 = 0x01;
const KEY_TAB: i32 = 0x0f;
const KEY_ENTER: i32 = 0x1c;
const KEY_SHIFTED: i32 = 0x1000;
const KEY_CTRLED: i32 = 0x4000;
const SE_MODE_CREATURE: i32 = 0;
const SE_MODE_DOOR: i32 = 4;
const SE_MODE_CLICK_OBJECT: i32 = 5;
const SE_NUM_MODES: i32 = 6;
const MAX_SCRIPT_OBJECTS: i32 = 200;
const MAX_LEVEL_ITEMS: i32 = 32;
const NUM_LOCO_ANIMS: i32 = 18;
const CH_TYPE_PARTY: i32 = 7;
const OBJ_TYPE_ITEM: i32 = 3;

// ---- The C++ data ------------------------------------------------------------------------------------------------

/// Declares C++ globals by their plain names (their type does not matter here: only their address is taken).
macro_rules! cpp_objects {
    ($($n:ident),* $(,)?) => { extern "C" { $(static mut $n: u8;)* } };
}
cpp_objects!(
    // the unit's .bss / .data
    script_editor_alloc_pool, script_editor_alloc_pool_buffer, script_editor_mode, script_editor_pick_filter,
    script_editor_char_sizes, script_editor_char_size_radii, script_editor_status_timer,
    script_editor_level_entry_colors, script_editor_cutscene_entry_colors, script_editor_mode_names,
    script_editor_ui_created, script_editor_sel, script_editor_cur_script, script_editor_cur_action,
    script_editor_sel_action_index, script_editor_action_list_kind,
    // the gadgets
    script_editor_window, script_editor_mode_button, script_editor_pos_button, script_editor_ori_button,
    script_editor_y_button, script_editor_new_button, script_editor_delete_button, script_editor_save_button,
    script_editor_load_button, script_editor_pause_button, script_editor_time_back_button, script_editor_name_inputbox,
    script_editor_prev_button, script_editor_next_button, script_editor_cutscene_button, script_editor_selection_panel,
    script_editor_action_listbox, script_editor_append_action_button, script_editor_insert_action_button,
    script_editor_delete_action_button, script_editor_action_up_button, script_editor_action_down_button,
    script_editor_change_button, script_editor_edit_button, script_editor_new_window, script_editor_new_ok_button,
    script_editor_new_cancel_button, script_editor_new_listbox, script_editor_action_window,
    script_editor_action_ok_button, script_editor_action_cancel_button, script_editor_action_type_listbox,
    script_editor_save_window, script_editor_save_name_label, script_editor_save_filename_label,
    script_editor_save_name_inputbox, script_editor_save_filename_inputbox, script_editor_save_kind_container,
    script_editor_save_level_radio, script_editor_save_cutscene_radio, script_editor_save_ok_button,
    script_editor_save_cancel_button, script_editor_load_window, script_editor_load_name_inputbox,
    script_editor_load_listbox, script_editor_load_kind_container, script_editor_load_level_radio,
    script_editor_load_cutscene_radio, script_editor_load_ok_button, script_editor_load_cancel_button,
    script_editor_ambient_window, script_editor_ambient_name_inputbox, script_editor_ambient_listbox,
    script_editor_ambient_min_range_label, script_editor_ambient_volume_label, script_editor_ambient_rolloff_label,
    script_editor_ambient_loop_delay_label, script_editor_ambient_min_range_inputbox,
    script_editor_ambient_volume_inputbox, script_editor_ambient_rolloff_inputbox,
    script_editor_ambient_loop_delay_inputbox, script_editor_ambient_ok_button, script_editor_ambient_cancel_button,
    script_editor_choice_window, script_editor_choice_ok_button, script_editor_choice_cancel_button,
    script_editor_choice_listbox, script_editor_door_window, script_editor_door_sound_container,
    script_editor_door_opening_radio, script_editor_door_closing_radio, script_editor_door_locked_checkbox,
    script_editor_door_skill_label, script_editor_door_percent_label, script_editor_door_min_range_label,
    script_editor_door_volume_label, script_editor_door_rolloff_label, script_editor_door_sound_inputbox,
    script_editor_door_skill_inputbox, script_editor_door_key_inputbox, script_editor_door_open_min_range_inputbox,
    script_editor_door_open_volume_inputbox, script_editor_door_open_rolloff_inputbox,
    script_editor_door_close_min_range_inputbox, script_editor_door_close_volume_inputbox,
    script_editor_door_close_rolloff_inputbox, script_editor_door_open_sound_listbox,
    script_editor_door_close_sound_listbox, script_editor_door_key_listbox, script_editor_door_ok_button,
    script_editor_door_cancel_button, script_editor_door_lock_window, script_editor_door_lock_name_inputbox,
    script_editor_door_lock_item_inputbox, script_editor_door_lock_give_checkbox, script_editor_door_lock_ok_button,
    script_editor_door_lock_remove_button, script_editor_door_lock_item_listbox, script_editor_door_lock_value_inputbox,
    script_editor_creature_window, script_editor_creature_team_label, script_editor_creature_level_label,
    script_editor_creature_info_label, script_editor_creature_team_container, script_editor_creature_friendly_radio,
    script_editor_creature_neutral_radio, script_editor_creature_hostile_radio, script_editor_creature_evil_radio,
    script_editor_creature_level_inputbox, script_editor_creature_ok_button, script_editor_creature_cancel_button,
    script_editor_level_item_window, script_editor_level_item_name_inputbox, script_editor_level_item_count_inputbox,
    script_editor_level_item_listbox, script_editor_level_item_count_label, script_editor_level_item_ok_button,
    script_editor_level_item_cancel_button, script_editor_params_window, script_editor_params_title,
    script_editor_param_labels, script_editor_param_inputboxes, script_editor_params_ok_button,
    script_editor_params_cancel_button,
    // the other units' data
    character_size_radii, character_size_heights, font_small, num_char_infos, char_infos, num_item_types, item_types,
    level_info, cutscene_script_object_count, cutscene_script_objects, script_object_count, script_objects,
    string_buffer, level_items, level_item_count, sounds, level_ambients, lc_entries, lc_entry_count, ui_key,
    cur_character, savegame_state, level_script_stringpool, cur_level_index, level_script_table, obj_active_list,
    script_level_items_dirty, script_ambients_dirty, locomotion_anim_names, the_cutscene, navpoints, navpoint_count,
);

/// The address of a C++ global.
macro_rules! g {
    ($n:ident) => {
        addr_of_mut!($n) as P
    };
}

#[inline(always)]
unsafe fn rd<T: Copy>(p: *const c_void, off: usize) -> T {
    (p as *const u8).add(off).cast::<T>().read_unaligned()
}
#[inline(always)]
unsafe fn wr<T>(p: P, off: usize, v: T) {
    (p as *mut u8).add(off).cast::<T>().write_unaligned(v)
}
#[inline(always)]
unsafe fn at(p: P, off: usize) -> P {
    (p as *mut u8).add(off) as P
}
/// An int global.
#[inline(always)]
unsafe fn gi(p: P) -> i32 {
    rd::<i32>(p, 0)
}
/// The selection's object (script_editor_sel.object).
#[inline(always)]
unsafe fn sel_object() -> P {
    rd::<P>(g!(script_editor_sel), PICK_OBJECT)
}

// ---- The C++ functions -------------------------------------------------------------------------------------------

type Cb = unsafe extern "C" fn(i32, i32) -> bool;

extern "C" {
    // ui_element / ui_gadget / ui_window
    #[link_name = "rs_ui_window_init"] fn ui_window_init(this: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32);
    #[link_name = "rs_ui_widgets_el_set_disabled"] fn ui_element_set_disabled(this: P, disabled: bool);
    #[link_name = "rs_ui_widgets_el_set_enabled"] fn ui_element_set_enabled(this: P, enabled: bool);
    #[link_name = "rs_ui_widgets_el_set_hidden"] fn ui_element_set_hidden(this: P, hide: bool);
    #[link_name = "rs_ui_gadget_set_parent"] fn ui_gadget_set_parent(this: P, parent: P);
    #[link_name = "rs_ui_gadget_set_hotkey"] fn ui_gadget_set_hotkey(this: P, key: i32, slot: i32);
    #[link_name = "rs_ui_gadget_is_shown"] fn ui_gadget_is_shown(this: P) -> bool;
    // the gadgets
    #[link_name = "rs_ui_gadget_button_create"] fn ui_button_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool);
    #[link_name = "rs_ui_gadget_button_set_text"] fn ui_button_set_text(this: P, text: *const c_char);
    #[link_name = "rs_ui_gadget_static_create"] fn ui_static_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool);
    #[link_name = "rs_ui_gadget_static_set_text"] fn ui_static_set_text(this: P, text: *const c_char);
    #[link_name = "rs_ui_widgets_ib_create"] fn ui_inputbox_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool);
    #[link_name = "rs_ui_widgets_ib_set_valid_chars"] fn ui_inputbox_set_valid_chars(this: P, chars: *const c_char) -> c_int;
    #[link_name = "rs_ui_widgets_ct_create"] fn ui_container_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool);
    #[link_name = "rs_ui_widgets_rb_create"] fn ui_radio_button_create(this: P, parent: P, x: i32, y: i32, box_w: i32, box_h: i32, label: *const c_char,
                              label_x: i32, label_y: i32, font: i32, id: i32, owned: bool);
    #[link_name = "rs_ui_widgets_cb_create"] fn ui_checkbox_create(this: P, window: P, x: i32, y: i32, box_w: i32, box_h: i32, label: *const c_char,
                          label_x: i32, label_y: i32, font: i32, checked: bool, id: i32, owned: bool);
    #[link_name = "rs_ui_widgets_cb_set_checked"] fn ui_checkbox_set_checked(this: P, checked: bool);
    // the others
    #[link_name = "rs_ui_widgets_push_group"] fn ui_push_group();
    #[link_name = "rs_gameplay_xp_for_level"] fn xp_for_level(level: i32) -> i32;
    #[link_name = "rs_ls_core_level_script_find_index"] fn level_script_find_index(level: i32, name: *const c_char) -> i32;
    #[link_name = "rs_character_species_can_use_type"] fn character_species_can_use_type(c: P, t: P) -> bool;
    #[link_name = "rs_vfile_file_add_path"] fn file_add_path(path: *const c_char, ext: *const c_char) -> i32;
    #[link_name = "rs_vfile_file_remove_path"] fn file_remove_path(path_id: i32);
    #[link_name = "rs_allocators_delete"] fn operator_delete(p: P);
    #[link_name = "rs_ls_common_level_ambient_remove"] fn level_ambient_remove(index: i32);
    #[link_name = "rs_ls_common_level_ambient_add"] fn level_ambient_add(snd: i32, pos: P, delay: i32);
    #[link_name = "_Z14snd_get_handlePKcfffib"]
    fn snd_get_handle(name: *const c_char, min_range: f32, volume: f32, rolloff: f32, group: i32, from_start: bool) -> i32;
    #[link_name = "rs_ls_core_two_stage_get"] fn savegame_two_stage_get(this: P, open: *mut bool, locked: *mut bool, obj: P);
    #[link_name = "rs_ls_core_two_stage_set"] fn savegame_two_stage_set(this: P, open: bool, locked: bool, obj: P);
    #[link_name = "rs_ls_core_level_item_remove"] fn savegame_level_item_remove(this: P, name: *const c_char) -> c_int;
    #[link_name = "rs_item_type_find"] fn item_type_find(name: *const c_char) -> i32;
    #[link_name = "rs_ls_common_lc_entry_clear"] fn lc_entry_clear(l: P);

    // the C runtime
    fn strlen(s: *const c_char) -> usize;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn memmove(d: P, s: *const c_void, n: usize) -> P;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
}
#[inline(always)]
unsafe fn ui_gadget_set_disabled(this: P, disabled: bool) { crate::ui_gadget::rs_ui_gadget_set_disabled(this.cast(), disabled) }
#[inline(always)]
unsafe fn ui_gadget_set_enabled(this: P, enabled: bool) { crate::ui_gadget::rs_ui_gadget_set_enabled(this.cast(), enabled) }
#[inline(always)]
unsafe fn ui_gadget_set_focus(this: P) { crate::ui_gadget::rs_ui_gadget_set_focus(this.cast()) }
#[inline(always)]
unsafe fn ui_gadget_clear_focus(this: P) { crate::ui_gadget::rs_ui_gadget_clear_focus(this.cast()) }
#[inline(always)]
unsafe fn ui_inputbox_set_text(this: P, text: *const c_char) -> c_int { crate::ui_widgets::rs_ui_widgets_ib_set_text(this, text.cast()) }
#[inline(always)]
unsafe fn ui_inputbox_get_text(this: P) -> *mut c_char { crate::ui_widgets::rs_ui_widgets_ib_get_text(this).cast() }
#[inline(always)]
unsafe fn ui_checkbox_is_checked_raw(this: P) -> u8 { crate::ui_widgets::rs_ui_widgets_cb_is_checked(this) as _ }
#[inline(always)]
unsafe fn ui_element_set_visible_raw(this: P, show: u8) { crate::ui_widgets::rs_ui_widgets_el_set_visible(this, show != 0) }
#[inline(always)]
unsafe fn norls_alloc_pool_init(this: P, buffer: P, size: i32) { crate::allocators::rs_allocators_NoRlsAllocPool_Init(this.cast(), buffer, size) }
#[inline(always)]
unsafe fn realtime_timer_set_timeout(this: P, ms: i32) { crate::mem_time::rs_mem_time_rt_SetTimeout(this.cast(), ms) }
#[inline(always)]
unsafe fn color_set(this: P, r: i32, g: i32, b: i32, a: i32) { crate::gr2d::rs_gr2d_color_set(this.cast(), r, g, b, a) }
#[inline(always)]
unsafe fn character_get_team(this: P) -> i32 { crate::char_records::game::rs_char_records_get_team(this.cast()) }
#[inline(always)]
unsafe fn character_set_team(this: P, team: i32) { crate::char_records::game::rs_char_records_set_team(this.cast(), team) }
#[inline(always)]
unsafe fn character_scale_stats_to_level(this: P) { crate::char_records::game::rs_char_records_scale_stats(this.cast()) }
#[inline(always)]
unsafe fn charinfo_find_move(info: P, kind: i32, id: i32, loaded_only: bool) -> P { crate::characterinfo::rs_characterinfo_charinfo_find_move(info.cast(), kind, id, loaded_only).cast() }
#[inline(always)]
unsafe fn file_find_files(list: P, path_id: i32, pattern: *const c_char, flags: i32, filter: P) { crate::vfile::rs_vfile_file_find_files(list.cast(), path_id, pattern.cast(), flags, core::mem::transmute(filter)) }
#[inline(always)]
unsafe fn file_get_filename(out: *mut c_char, path: *const c_char) { crate::vfile::rs_vfile_file_get_filename(out.cast(), path.cast()) }
#[inline(always)]
unsafe fn level_ambient_find_at(pos: P) -> i32 { crate::ls_common::common::rs_ls_common_level_ambient_find_at(pos.cast_const().cast()) }
#[inline(always)]
unsafe fn door_from_lobj(l: P) -> P { crate::goals_doors::rs_goals_doors_door_from_lobj(l.cast()).cast() }
#[inline(always)]
unsafe fn string_pool_add_unique(this: P, s: *const c_char) -> *const c_char { crate::files::rs_files_sp_add_unique(this.cast(), s.cast()).cast() }
#[inline(always)]
unsafe fn sound_ref_load(r: P, flag: bool) { crate::game_sound::rs_game_sound_sound_ref_load(r.cast(), flag) }
#[inline(always)]
unsafe fn savegame_level_item_add(this: P, name: *const c_char) -> c_int { crate::ls_core::rs_ls_core_level_item_add(this.cast(), name.cast()) }
#[inline(always)]
unsafe fn navpoint_get_position(name: *const c_char, pos: P, orient: P) { crate::ls_common::internal::rs_ls_common_navpoint_get_position(name, pos.cast(), orient.cast()); }
#[inline(always)]
unsafe fn item_create_by_name(name: *const c_char) -> P { crate::items::rs_item_create_by_name(name).cast() }
#[inline(always)]
unsafe fn level_item_spawn(item: P, pos: P, orient: P, count: i32, index: i32, unk: i32) { crate::objects::rs_level_item_spawn(item.cast(), pos.cast_const().cast(), orient.cast_const().cast(), count, index, unk); }
use crate::glue::cfmt::{atof, atoi, sprintf};

#[inline(always)]
unsafe fn ui_element_set_visible(this: P, show: bool) {
    ui_element_set_visible_raw(this, show as u8);
}

/// ui_checkbox::is_checked returns the byte as it is (D6601); a test of it tests the byte.
#[inline(always)]
unsafe fn ui_checkbox_is_checked(this: P) -> bool {
    ui_checkbox_is_checked_raw(this) != 0
}

/// The address of a callback as the C++ stores it (the public name).
#[inline(always)]
fn cb(f: Cb) -> usize {
    f as usize
}
#[inline(always)]
unsafe fn set_cb(g: P, f: Cb) {
    wr::<usize>(g, EL_CALLBACK, cb(f));
}
#[inline(always)]
unsafe fn id_of(g: P) -> i32 {
    rd::<i32>(g, EL_ID)
}
#[inline(always)]
unsafe fn font_small_v() -> i32 {
    gi(g!(font_small))
}
#[inline(always)]
unsafe fn ui_key_v() -> i32 {
    gi(g!(ui_key))
}
/// The selected entry's text (`list.get_selected()->text`).
#[inline(always)]
unsafe fn selected_text(list: P) -> *const c_char {
    rd::<*const c_char>(sh::ui_listbox_get_selected(list), LE_TEXT)
}
/// A listbox entry's text.
#[inline(always)]
unsafe fn entry_text(e: P) -> *const c_char {
    rd::<*const c_char>(e, LE_TEXT)
}
/// `list.add_entry(text, -1, 0, 0, 0)`.
#[inline(always)]
unsafe fn add_entry(list: P, text: *const c_char) -> P {
    sh::ui_listbox_add_entry(list, text as *mut c_char, -1, 0, 0, 0)
}

// ---- 0x4e0160 script_editor_decimal_filter_cb ----------------------------------------------------------------------

/// The character filter of the decimal input boxes: one decimal point, one digit after it.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_decimal_filter_cb(text: *const c_char, c: c_char) -> bool {
    count(F_DECIMAL_FILTER_CB);
    let dot = strchr(text, b'.' as c_int);
    if !dot.is_null() {
        if c == b'.' as c_char {
            return false;
        }
        if strlen(dot) > 1 {
            return false;
        }
    }
    true
}

// ---- 0x4e0690 script_editor_create_ui ------------------------------------------------------------------------------

// The gadget makers, in the C++'s call order.
unsafe fn button(b: P, win: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32) {
    ui_button_create(b, win, x, y, w, h, id, flags, false);
}
unsafe fn button_font(b: P) {
    wr::<i32>(b, BTN_FONT, font_small_v());
}
unsafe fn label(s: P, win: P, x: i32, y: i32, w: i32, h: i32, id: i32) {
    ui_static_create(s, win, x, y, w, h, id, false);
}
unsafe fn label_font(s: P) {
    wr::<i32>(s, ST_FONT, font_small_v());
}
unsafe fn label_right(s: P) {
    wr::<i32>(s, ST_HJUSTIFY, 2);
}
unsafe fn inputbox(i: P, win: P, x: i32, y: i32, w: i32, h: i32, id: i32) {
    ui_inputbox_create(i, win, x, y, w, h, id, 0, false);
}
unsafe fn inputbox_font(i: P) {
    wr::<i32>(i, IB_FONT, font_small_v());
}
unsafe fn decimal_filter(i: P) {
    wr::<usize>(i, IB_FILTER, sh::script_editor_decimal_filter_cb as unsafe extern "C" fn(*mut c_char, c_char) -> bool as usize);
}
unsafe fn listbox(l: P, win: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32) {
    sh::ui_listbox_create(l, win, x, y, w, h, 0, 0, id, flags, false);
}
unsafe fn radio(r: P, parent: P, x: i32, label: *const c_char, id: i32) {
    ui_radio_button_create(r, parent, x, 0, 10, 10, label, 3, 0, font_small_v(), id, false);
}
const DIGITS_DOT: *const c_char = c"01234567890.".as_ptr();
const DIGITS: *const c_char = c"0123456789".as_ptr();

/// Builds every window and gadget once (script_editor_frame, the first editor frame). The odd details of the binary
/// are kept: the ambient name box's font set twice, the door lock window's first two input boxes both id 3.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_create_ui() {
    count(F_CREATE_UI);
    norls_alloc_pool_init(g!(script_editor_alloc_pool), g!(script_editor_alloc_pool_buffer), 0x1000);
    wr::<i32>(g!(script_editor_mode), 0, SE_MODE_CREATURE);
    wr::<i32>(g!(script_editor_pick_filter), 0, 1);
    // Only size classes 0-2 ([3], huge, stays zero).
    let sizes = g!(script_editor_char_sizes) as *mut f32;
    let radii_out = g!(script_editor_char_size_radii) as *mut f32;
    let radii = g!(character_size_radii) as *const f32;
    let heights = g!(character_size_heights) as *const f32;
    for i in 0..3usize {
        let d = ((*radii.add(i)) as f64 * 2.0) as f32;
        *sizes.add(i * 3 + 2) = d;
        *sizes.add(i * 3) = d;
        *sizes.add(i * 3 + 1) = *heights.add(i);
        // vector3::len: (double)(float)sqrt(x * x + y * y + z * z), evaluated in double.
        let (x, y, z) = (*sizes.add(i * 3) as f64, *sizes.add(i * 3 + 1) as f64, *sizes.add(i * 3 + 2) as f64);
        *radii_out.add(i) = crate::glue::sqrt_f64(x * x + y * y + z * z) as f32;
    }
    realtime_timer_set_timeout(g!(script_editor_status_timer), 0);
    ui_push_group();

    let lc = g!(script_editor_level_entry_colors);
    let cc = g!(script_editor_cutscene_entry_colors);
    for (c, rgb) in [(lc, (0, 0xa0, 0xa0)), (cc, (0x28, 0xa0, 0x28))] {
        color_set(c, rgb.0, rgb.1, rgb.2, 0xff);
        color_set(at(c, 4), 0, 0, 0, 0xff);
        color_set(at(c, 8), 0xaa, 0xaa, 0, 0xff);
        color_set(at(c, 12), 0, 0, 0, 0xff);
        color_set(at(c, 16), 0x8c, 0x8c, 0, 0xff);
        color_set(at(c, 20), 0, 0, 0, 0xff);
    }

    // The main bar (640 x 60 at y 420).
    let w = g!(script_editor_window);
    ui_window_init(w, 0, 0x1a4, 0x280, 0x3c, UI_NO_ID, 1);
    let b = g!(script_editor_mode_button);
    button(b, w, 0x1f4, 3, 0x87, 0x10, 0, 0);
    let names = g!(script_editor_mode_names) as *const *const c_char;
    ui_button_set_text(b, *names.add(gi(g!(script_editor_mode)) as usize));
    set_cb(b, sh::script_editor_mode_button_cb);
    button_font(b);

    // The buttons of the bar with a text, hot keys and a callback, in the C++'s order (text, hot keys, callback, font).
    let bar: [(P, i32, i32, i32, &core::ffi::CStr, &[(i32, i32)], Cb); 11] = [
        (g!(script_editor_pos_button), 0x1f4, 0x16, 0x2a, c"Pos", &[(0x10, 0)], sh::script_editor_on_pos_ori),
        (g!(script_editor_ori_button), 0x223, 0x16, 0x2a, c"Ori", &[(0x11, 0)], sh::script_editor_on_pos_ori),
        (g!(script_editor_y_button), 0x251, 0x16, 0x2a, c"Y", &[(0x12, 0)], sh::script_editor_on_pos_ori),
        (g!(script_editor_new_button), 0x1f4, 0x29, 0x41, c"New", &[(0xd2, 0), (0x2e, 1)], sh::script_editor_on_new),
        (g!(script_editor_delete_button), 0x23a, 0x29, 0x41, c"Del", &[(0xd3, 0), (0x20, 1)], sh::script_editor_on_delete),
        (g!(script_editor_save_button), 3, 0x16, 0x32, c"Save", &[(KEY_CTRLED | 0x1f, 0)], sh::script_editor_save_button_cb),
        (g!(script_editor_load_button), 0x38, 0x16, 0x32, c"Load", &[(KEY_CTRLED | 0x26, 0)], sh::script_editor_on_load),
        (g!(script_editor_pause_button), 3, 0x29, 0x32, c"Pause", &[(0x39, 0)], sh::script_editor_on_pause),
        (g!(script_editor_time_back_button), 0x38, 0x29, 0x32, c"< Time", &[(0x0e, 0)], sh::script_editor_on_time_back),
        (g!(script_editor_prev_button), 0x177, 0x16, 0x37, c"< Prev", &[(0x33, 0)], sh::script_editor_on_prev_next),
        (g!(script_editor_next_button), 0x1b3, 0x16, 0x37, c"Next >", &[(0x34, 0)], sh::script_editor_on_prev_next),
    ];
    for (k, (b, x, y, bw, text, keys, f)) in bar.iter().enumerate() {
        if k == 9 {
            // The name box comes between Back and Prev (id 0xa).
            let n = g!(script_editor_name_inputbox);
            ui_inputbox_create(n, w, 3, 3, 0x67, 0x10, 0xa, 2, false); // flags 2: the only box with flags
            set_cb(n, sh::script_editor_name_inputbox_cb);
            inputbox_font(n);
        }
        // ids: Pos 1 .. Back 9, Prev 0xb, Next 0xc.
        let id = if k < 9 { k as i32 + 1 } else { k as i32 + 2 };
        button(*b, w, *x, *y, *bw, 0x10, id, 0);
        ui_button_set_text(*b, text.as_ptr());
        for (key, slot) in keys.iter() {
            ui_gadget_set_hotkey(*b, *key, *slot);
        }
        set_cb(*b, *f);
        button_font(*b);
    }
    let b = g!(script_editor_cutscene_button);
    button(b, w, 0x177, 0x29, 0x73, 0x10, 0xd, 0x400);
    ui_button_set_text(b, c"Cutscene Script".as_ptr());
    set_cb(b, sh::script_editor_cutscene_button_cb);
    button_font(b);
    sh::script_editor_sync_cutscene_button();

    // The selection panel: the action list and its buttons, shown for a selected character.
    let panel = g!(script_editor_selection_panel);
    ui_container_create(panel, w, 0, 0, 0x280, 0x1a4, 0xe, 0, false);
    let l = g!(script_editor_action_listbox);
    sh::ui_listbox_create(l, w, 0x6f, 3, 0xc8, 0x37, 0, 0, 0xf, 2, false);
    ui_gadget_set_parent(l, panel);
    wr::<i32>(l, LB_SPACING, 1);

    let b = g!(script_editor_append_action_button);
    button(b, w, 0x14a, 3, 0x11, 0x10, 0x10, 0);
    ui_gadget_set_parent(b, panel);
    ui_button_set_text(b, c"A".as_ptr());
    ui_gadget_set_hotkey(b, KEY_CTRLED | 0x1e, 0);
    set_cb(b, sh::script_editor_add_action_cb);
    button_font(b);

    let b = g!(script_editor_insert_action_button);
    button(b, w, 0x15e, 3, 0x11, 0x10, 0x11, 0);
    ui_gadget_set_parent(b, panel);
    ui_button_set_text(b, c"I".as_ptr());
    set_cb(b, sh::script_editor_add_action_cb);
    button_font(b);

    let b = g!(script_editor_delete_action_button);
    button(b, w, 0x14a, 0x16, 0x25, 0x10, 0x12, 0);
    ui_gadget_set_parent(b, panel);
    ui_button_set_text(b, c"Del".as_ptr());
    set_cb(b, sh::script_editor_delete_action_cb);
    button_font(b);

    let b = g!(script_editor_action_up_button);
    button(b, w, 0x14a, 0x29, 0x11, 0x10, 0x13, 0x40);
    ui_gadget_set_parent(b, panel);
    set_cb(b, sh::script_editor_action_up_cb);
    ui_gadget_set_hotkey(b, KEY_SHIFTED | 0xc8, 0);
    button_font(b);

    let b = g!(script_editor_action_down_button);
    button(b, w, 0x15e, 0x29, 0x11, 0x10, 0x14, 0x80);
    ui_gadget_set_parent(b, panel);
    set_cb(b, sh::script_editor_action_down_cb);
    ui_gadget_set_hotkey(b, KEY_SHIFTED | 0xd0, 0);
    button_font(b);

    let b = g!(script_editor_change_button);
    button(b, w, 0x177, 3, 0x37, 0x10, 0x15, 0);
    ui_gadget_set_parent(b, panel);
    ui_button_set_text(b, c"Change".as_ptr());
    set_cb(b, sh::script_editor_change_cb);
    button_font(b);

    let b = g!(script_editor_edit_button);
    button(b, w, 0x1b3, 3, 0x37, 0x10, 0x16, 2);
    ui_gadget_set_parent(b, panel);
    ui_button_set_text(b, c"Edit".as_ptr());
    ui_gadget_set_hotkey(b, KEY_CTRLED | 0x12, 0);
    button_font(b);
    set_cb(b, sh::script_editor_edit_button_cb);

    // New: the character list.
    let w = g!(script_editor_new_window);
    ui_window_init(w, 0x1ae, 3, 0xc8, 0x1a0, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    ok_cancel(w, g!(script_editor_new_ok_button), (7, 0x189, 0x2f, 0x10, 0), c"Ok", KEY_ENTER, Some(sh::script_editor_new_ok_cb), true);
    ok_cancel(w, g!(script_editor_new_cancel_button), (0x3b, 0x189, 0x86, 0x10, 1), c"Cancel", KEY_ESC, Some(sh::script_editor_new_cancel_cb), true);
    let l = g!(script_editor_new_listbox);
    sh::ui_listbox_create(l, w, 7, 7, 0xae, 0x17e, 0, 0, 2, 0x42, false);
    set_cb(l, sh::script_editor_new_listbox_cb);
    let n = gi(g!(num_char_infos));
    for i in 0..n.max(0) {
        let info = at(g!(char_infos), i as usize * CI_SIZE);
        let e = add_entry(l, rd::<*const c_char>(info, CI_NAME));
        wr::<i32>(e, LE_DATA, i);
        sh::ui_listbox_entry_set_font(e, font_small_v());
    }

    // The action type list (filled by script_editor_fill_action_lists).
    let w = g!(script_editor_action_window);
    ui_window_init(w, 0x14a, 3, 0x89, 0x1a0, UI_NO_ID, 0x22);
    set_cb(w, sh::script_editor_action_window_cb);
    ui_element_set_disabled(w, true);
    ok_cancel(w, g!(script_editor_action_ok_button), (7, 0x189, 0x2f, 0x10, 0), c"Ok", KEY_ENTER, None, true);
    ok_cancel(w, g!(script_editor_action_cancel_button), (0x3b, 0x189, 0x47, 0x10, 1), c"Cancel", KEY_ESC, None, true);
    let l = g!(script_editor_action_type_listbox);
    sh::ui_listbox_create(l, w, 7, 7, 0x6f, 0x17e, 0, 0, 2, 0x12, false);
    wr::<i32>(l, LB_SPACING, 1);

    // Save.
    let w = g!(script_editor_save_window);
    ui_window_init(w, 0x82, 0x96, 0x17c, 0x64, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let s = g!(script_editor_save_name_label);
    label(s, w, 0xa, 5, 0x5a, 0x10, 0);
    ui_static_set_text(s, c"Script name:".as_ptr());
    label_font(s);
    let i = g!(script_editor_save_name_inputbox);
    inputbox(i, w, 0x5f, 5, 0x113, 0x10, 1);
    wr::<i32>(i, IB_MAXLEN, 0x20 - 11); // 0x20 - strlen("_script.tbl")
    // level_script_name ? level_script_name : level_filename: an array, so always the script name.
    ui_inputbox_set_text(i, at(g!(level_info), LV_SCRIPT_NAME) as *const c_char);
    ui_inputbox_set_valid_chars(i, c"A-Za-z0-9$_-".as_ptr());
    set_cb(i, sh::script_editor_save_name_cb);
    ui_element_set_hidden(i, true);
    inputbox_font(i);
    let s = g!(script_editor_save_filename_label);
    label(s, w, 0xa, 0x19, 0x4b, 0x10, 2);
    ui_static_set_text(s, c"Filename:".as_ptr());
    label_font(s);
    let i = g!(script_editor_save_filename_inputbox);
    inputbox(i, w, 0x5f, 0x19, 0x113, 0x10, 3);
    ui_element_set_hidden(i, true);
    inputbox_font(i);
    let k = g!(script_editor_save_kind_container);
    ui_container_create(k, w, 0x5f, 0x2f, 0x113, 0x17, 4, 0, false);
    let r = g!(script_editor_save_level_radio);
    radio(r, k, 0, c"Level script".as_ptr(), 5);
    set_cb(r, sh::script_editor_save_kind_radio_cb);
    let r = g!(script_editor_save_cutscene_radio);
    radio(r, k, 0x8c, c"Cutscene script".as_ptr(), 6);
    set_cb(r, sh::script_editor_save_kind_radio_cb);
    let b = g!(script_editor_save_ok_button);
    button(b, w, 0xff, 0x4b, 0x37, 0x10, 7, 0);
    ui_button_set_text(b, c"Save".as_ptr());
    ui_gadget_set_hotkey(b, KEY_ENTER, 0);
    button_font(b);
    set_cb(b, sh::script_editor_save_ok_cb);
    ok_cancel(w, g!(script_editor_save_cancel_button), (0x13b, 0x4b, 0x37, 0x10, 8), c"Cancel", KEY_ESC, Some(sh::script_editor_save_cancel_cb), true);

    // Load.
    let w = g!(script_editor_load_window);
    ui_window_init(w, 0x82, 0x7d, 0x17c, 0x96, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let i = g!(script_editor_load_name_inputbox);
    inputbox(i, w, 0xa, 5, 0x168, 0x10, 0);
    set_cb(i, sh::script_editor_script_name_cb);
    inputbox_font(i);
    let l = g!(script_editor_load_listbox);
    sh::ui_listbox_create(l, w, 0xa, 0x19, 0x15c, 0x45, 0, 0, 1, 0x42, false);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_load_listbox_cb);
    let k = g!(script_editor_load_kind_container);
    ui_container_create(k, w, 0xa, 0x61, 0x168, 0x17, 2, 0, false);
    let r = g!(script_editor_load_level_radio);
    radio(r, k, 0, c"Level scripts".as_ptr(), 3);
    set_cb(r, sh::script_editor_load_kind_radio_cb);
    let r = g!(script_editor_load_cutscene_radio);
    radio(r, k, 0xb4, c"Cutscene scripts".as_ptr(), 4);
    set_cb(r, sh::script_editor_load_kind_radio_cb);
    let b = g!(script_editor_load_ok_button);
    button(b, w, 0xff, 0x7d, 0x37, 0x10, 5, 0);
    ui_button_set_text(b, c"Load".as_ptr());
    set_cb(b, sh::script_editor_load_ok_cb);
    button_font(b);
    let b = g!(script_editor_load_cancel_button);
    button(b, w, 0x13b, 0x7d, 0x37, 0x10, 6, 0);
    ui_button_set_text(b, c"Cancel".as_ptr());
    button_font(b);
    set_cb(b, sh::script_editor_load_cancel_cb);

    // Ambient sound.
    let w = g!(script_editor_ambient_window);
    ui_window_init(w, 0x82, 0x7d, 0x17c, 0x96, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let name = g!(script_editor_ambient_name_inputbox);
    inputbox(name, w, 0xa, 5, 0x168, 0x10, 0);
    set_cb(name, sh::script_editor_ambient_name_cb);
    inputbox_font(name);
    let l = g!(script_editor_ambient_listbox);
    sh::ui_listbox_create(l, w, 0xa, 0x19, 0x15c, 0x45, 0, 0, 1, 0x42, false);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_ambient_listbox_cb);
    inputbox_font(name); // the second store of the binary (meant for the list box, probably)
    // Min range: label font, then right; Volume and Roll-off: right, then font; Loop Delay: font, then right.
    let s = g!(script_editor_ambient_min_range_label);
    label(s, w, 0xa, 0x61, 0x46, 0x10, 2);
    ui_static_set_text(s, c"Min range:".as_ptr());
    label_font(s);
    label_right(s);
    let i = g!(script_editor_ambient_min_range_inputbox);
    inputbox(i, w, 0x55, 0x61, 0x32, 0x10, 3);
    ui_inputbox_set_valid_chars(i, DIGITS_DOT);
    set_cb(i, sh::script_editor_ambient_field_cb);
    decimal_filter(i);
    inputbox_font(i);
    let s = g!(script_editor_ambient_volume_label);
    label(s, w, 0x76, 0x61, 0x46, 0x10, 4);
    ui_static_set_text(s, c"Volume:".as_ptr());
    label_right(s);
    label_font(s);
    let i = g!(script_editor_ambient_volume_inputbox);
    inputbox(i, w, 0xc1, 0x61, 0x32, 0x10, 5);
    ui_inputbox_set_valid_chars(i, DIGITS_DOT);
    inputbox_font(i);
    set_cb(i, sh::script_editor_ambient_field_cb);
    decimal_filter(i);
    let s = g!(script_editor_ambient_rolloff_label);
    label(s, w, 0xf5, 0x61, 0x46, 0x10, 6);
    ui_static_set_text(s, c"Roll-off:".as_ptr());
    label_right(s);
    label_font(s);
    let i = g!(script_editor_ambient_rolloff_inputbox);
    inputbox(i, w, 0x140, 0x61, 0x32, 0x10, 7);
    ui_inputbox_set_valid_chars(i, DIGITS_DOT);
    set_cb(i, sh::script_editor_ambient_field_cb);
    decimal_filter(i);
    inputbox_font(i);
    let s = g!(script_editor_ambient_loop_delay_label);
    label(s, w, 0xa, 0x7d, 0x46, 0x10, 8);
    ui_static_set_text(s, c"Loop Delay:".as_ptr());
    label_font(s);
    label_right(s);
    let i = g!(script_editor_ambient_loop_delay_inputbox);
    inputbox(i, w, 0x55, 0x7d, 0x32, 0x10, 9);
    ui_inputbox_set_valid_chars(i, DIGITS_DOT);
    set_cb(i, sh::script_editor_ambient_field_cb);
    decimal_filter(i);
    inputbox_font(i);
    let ok_text = c"OK";
    ok_cancel(w, g!(script_editor_ambient_ok_button), (0xff, 0x7d, 0x37, 0x10, 0xa), ok_text, KEY_ENTER, Some(sh::script_editor_ambient_ok), true);
    ok_cancel(w, g!(script_editor_ambient_cancel_button), (0x13b, 0x7d, 0x37, 0x10, 0xb), c"Cancel", KEY_ESC, Some(sh::script_editor_ambient_cancel_cb), false);

    // Action parameters: five label / input box pairs, ids 3 / 4 .. 11 / 12.
    let w = g!(script_editor_params_window);
    ui_window_init(w, 0xf5, 0xd2, 0xc8, 0x7d, UI_NO_ID, 0x22);
    set_cb(w, sh::script_editor_params_window_cb);
    ui_element_set_disabled(w, true);
    let s = g!(script_editor_params_title);
    label(s, w, 5, 5, 0x8c, 0xa, 0);
    ui_static_set_text(s, c"Edit Script Parameters".as_ptr());
    label_font(s);
    let b = g!(script_editor_params_ok_button);
    button(b, w, 5, 0x69, 0x1e, 0xf, 1, 0);
    ui_button_set_text(b, c"Ok".as_ptr());
    set_cb(b, sh::script_editor_params_ok_cb);
    button_font(b);
    let b = g!(script_editor_params_cancel_button);
    button(b, w, 0x32, 0x69, 0x32, 0xf, 2, 0);
    ui_button_set_text(b, c"Cancel".as_ptr());
    set_cb(b, sh::script_editor_params_cancel_cb);
    button_font(b);
    for i in 0..5i32 {
        let s = at(g!(script_editor_param_labels), i as usize * PARAM_LABEL_SIZE);
        label(s, w, 5, 0x14 + i * 0xf, 0x6e, 0xf, i * 2 + 4 - 1);
        label_font(s);
        let ib = at(g!(script_editor_param_inputboxes), i as usize * PARAM_INPUTBOX_SIZE);
        inputbox(ib, w, 0x6e, 0x14 + i * 0xf, 0x55, 0xf, i * 2 + 4);
        inputbox_font(ib);
    }

    // The mode list.
    let w = g!(script_editor_choice_window);
    ui_window_init(w, 0x1f4, 0x13b, 0x87, 0x73, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let b = g!(script_editor_choice_ok_button);
    button(b, w, 5, 0x5f, 0x3c, 0xf, 0, 0);
    ui_button_set_text(b, c"Ok".as_ptr());
    set_cb(b, sh::script_editor_choice_ok_cb);
    button_font(b);
    let b = g!(script_editor_choice_cancel_button);
    button(b, w, 0x46, 0x5f, 0x3c, 0xf, 1, 0);
    ui_button_set_text(b, c"Cancel".as_ptr());
    set_cb(b, sh::script_editor_choice_cancel_cb);
    button_font(b);
    let l = g!(script_editor_choice_listbox);
    sh::ui_listbox_create(l, w, 5, 5, 0x71, 0x55, 0, 0, 2, 2, false);
    set_cb(l, sh::script_editor_choice_listbox_cb);
    for i in 0..SE_NUM_MODES {
        let e = add_entry(l, *names.add(i as usize));
        wr::<i32>(e, LE_DATA, i);
        sh::ui_listbox_entry_set_font(e, font_small_v());
    }
    sh::ui_listbox_select_by_data(l, gi(g!(script_editor_mode)), true);

    // Door: two sets of sound fields at the same place, one per radio button.
    let w = g!(script_editor_door_window);
    ui_window_init(w, 0x82, 0x3c, 0x17c, 0x11d, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let k = g!(script_editor_door_sound_container);
    ui_container_create(k, w, 0xa, 0xa, 0x168, 0xa, 0, 0, false);
    let r = g!(script_editor_door_opening_radio);
    radio(r, k, 0, c"Opening sound".as_ptr(), 1);
    set_cb(r, sh::script_editor_door_sound_radio_cb);
    let r = g!(script_editor_door_closing_radio);
    radio(r, k, 0xb4, c"Closing sound".as_ptr(), 2);
    set_cb(r, sh::script_editor_door_sound_radio_cb);
    let i = g!(script_editor_door_sound_inputbox);
    inputbox(i, w, 0xa, 0x19, 0x168, 0x10, 3);
    set_cb(i, sh::script_editor_door_sound_inputbox_cb);
    inputbox_font(i);
    let l = g!(script_editor_door_open_sound_listbox);
    listbox(l, w, 0xa, 0x2d, 0x15c, 0x45, 4, 0x42);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_door_sound_listbox_cb);
    let l = g!(script_editor_door_close_sound_listbox);
    listbox(l, w, 0xa, 0x2d, 0x15c, 0x45, 5, 0x42);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_door_sound_listbox_cb);
    let s = g!(script_editor_door_min_range_label);
    label(s, w, 0, 0x75, 0x46, 0x10, 6);
    ui_static_set_text(s, c"Min range:".as_ptr());
    label_right(s);
    label_font(s);
    // The six number boxes; order of the stores per box: 'c' callback, 'f' font, 'x' filter.
    let fields: [(P, i32, i32, &[u8; 3]); 6] = [
        (g!(script_editor_door_open_min_range_inputbox), 0x4b, 7, b"cfx"),
        (g!(script_editor_door_close_min_range_inputbox), 0x4b, 8, b"cxf"),
        (g!(script_editor_door_open_volume_inputbox), 0xc1, 0xa, b"fcx"),
        (g!(script_editor_door_close_volume_inputbox), 0xc1, 0xb, b"cxf"),
        (g!(script_editor_door_open_rolloff_inputbox), 0x140, 0xd, b"fcx"),
        (g!(script_editor_door_close_rolloff_inputbox), 0x140, 0xe, b"cxf"),
    ];
    for (k, (i, x, id, order)) in fields.iter().enumerate() {
        if k == 2 {
            let s = g!(script_editor_door_volume_label);
            label(s, w, 0x76, 0x75, 0x46, 0x10, 9);
            ui_static_set_text(s, c"Volume:".as_ptr());
            label_right(s);
            label_font(s);
        } else if k == 4 {
            let s = g!(script_editor_door_rolloff_label);
            label(s, w, 0xf5, 0x75, 0x46, 0x10, 0xc);
            ui_static_set_text(s, c"Roll-off:".as_ptr());
            label_right(s);
            label_font(s);
        }
        inputbox(*i, w, *x, 0x75, 0x32, 0x10, *id);
        ui_inputbox_set_valid_chars(*i, DIGITS_DOT);
        for o in order.iter() {
            match o {
                b'c' => set_cb(*i, sh::script_editor_door_field_cb),
                b'f' => inputbox_font(*i),
                _ => decimal_filter(*i),
            }
        }
    }
    let c = g!(script_editor_door_locked_checkbox);
    ui_checkbox_create(c, w, 0xa, 0x96, 10, 10, c"Originally locked".as_ptr(), 3, 0, font_small_v(), false, 0xf, false);
    set_cb(c, sh::script_editor_door_locked_cb);
    let s = g!(script_editor_door_skill_label);
    label(s, w, 0xbe, 0x96, 0x78, 0xa, 0x10);
    ui_static_set_text(s, c"Pick skill modifier:".as_ptr());
    label_font(s);
    let i = g!(script_editor_door_skill_inputbox);
    inputbox(i, w, 0x136, 0x93, 0x2d, 0x10, 0x11);
    ui_inputbox_set_valid_chars(i, DIGITS);
    wr::<i32>(i, IB_MAXLEN, 4);
    set_cb(i, sh::script_editor_door_skill_cb);
    inputbox_font(i);
    let s = g!(script_editor_door_percent_label);
    label(s, w, 0x165, 0x96, 0xf, 0xa, 0x12);
    ui_static_set_text(s, c"%".as_ptr());
    label_font(s);
    let i = g!(script_editor_door_key_inputbox);
    inputbox(i, w, 0xa, 0xa5, 0x168, 0x10, 0x13);
    set_cb(i, sh::script_editor_door_key_cb);
    inputbox_font(i);
    let l = g!(script_editor_door_key_listbox);
    listbox(l, w, 0xa, 0xb9, 0x15c, 0x45, 0x14, 0x442);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_door_key_listbox_cb);
    let n = gi(g!(num_item_types));
    for i in 0..n.max(0) {
        let t = at(g!(item_types), i as usize * IT_SIZE);
        if rd::<i32>(t, IT_KIND) == 2 && _stricmp(rd::<*const c_char>(t, IT_NAME), c"gold".as_ptr()) != 0 {
            let e = add_entry(l, rd::<*const c_char>(t, IT_NAME));
            sh::ui_listbox_entry_set_font(e, font_small_v());
        }
    }
    ok_cancel(w, g!(script_editor_door_ok_button), (0xff, 0x104, 0x37, 0x10, 0x15), c"OK", KEY_ENTER, Some(sh::script_editor_door_ok), true);
    ok_cancel(w, g!(script_editor_door_cancel_button), (0x13b, 0x104, 0x37, 0x10, 0x16), c"Cancel", KEY_ESC, Some(sh::script_editor_door_cancel_cb), false);

    // Door lock / clickable object: an item to give, gold.
    let w = g!(script_editor_door_lock_window);
    ui_window_init(w, 0x82, 0x3c, 0x17c, 0x11d, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    inputbox(g!(script_editor_door_lock_name_inputbox), w, 0xa, 0x19, 0x168, 0x10, 3);
    let i = g!(script_editor_door_lock_item_inputbox);
    inputbox(i, w, 0xa, 0x32, 0x168, 0x10, 3);
    set_cb(i, sh::script_editor_door_item_cb);
    inputbox_font(i);
    let l = g!(script_editor_door_lock_item_listbox);
    listbox(l, w, 0xa, 0x46, 0x168, 0x45, 0x14, 0x442);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_door_lock_item_listbox_cb);
    for i in 0..n.max(0) {
        let t = at(g!(item_types), i as usize * IT_SIZE);
        if rd::<i32>(t, IT_KIND) == 2 {
            let e = add_entry(l, rd::<*const c_char>(t, IT_NAME));
            sh::ui_listbox_entry_set_font(e, font_small_v());
        }
    }
    let c = g!(script_editor_door_lock_give_checkbox);
    ui_checkbox_create(c, w, 0xa, 0x96, 10, 10, c"Give item".as_ptr(), 3, 0, font_small_v(), false, 0xf, false);
    set_cb(c, sh::script_editor_door_lock_give_checkbox_cb);
    let i = g!(script_editor_door_lock_value_inputbox);
    inputbox(i, w, 0x136, 0x93, 0x2d, 0x10, 0x11);
    ui_inputbox_set_valid_chars(i, DIGITS);
    wr::<i32>(i, IB_MAXLEN, 4);
    set_cb(i, sh::script_editor_door_lock_value_cb);
    inputbox_font(i);
    ok_cancel(w, g!(script_editor_door_lock_ok_button), (0xff, 0x104, 0x37, 0x10, 0x15), c"OK", KEY_ENTER, Some(sh::script_editor_door_lock_ok_cb), false);
    ok_cancel(w, g!(script_editor_door_lock_remove_button), (0x13b, 0x104, 0x37, 0x10, 0x16), c"Remove", KEY_ESC, Some(sh::script_editor_door_lock_remove_cb), true);

    // Creature: team and level.
    let w = g!(script_editor_creature_window);
    ui_window_init(w, 0x82, 0x7d, 0x17c, 0x96, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let s = g!(script_editor_creature_team_label);
    label(s, w, 0xa, 7, 0x32, 0x10, 0);
    ui_static_set_text(s, c"Team:".as_ptr());
    label_font(s);
    let k = g!(script_editor_creature_team_container);
    ui_container_create(k, w, 0xa, 0x1a, 0x168, 0xa, 1, 0, false);
    radio(g!(script_editor_creature_friendly_radio), k, 0, c"Friendly".as_ptr(), 2);
    radio(g!(script_editor_creature_neutral_radio), k, 0x5a, c"Neutral".as_ptr(), 3);
    radio(g!(script_editor_creature_hostile_radio), k, 0xb4, c"Hostile".as_ptr(), 4);
    radio(g!(script_editor_creature_evil_radio), k, 0x10e, c"Evil".as_ptr(), 5);
    let s = g!(script_editor_creature_level_label);
    label(s, w, 0xa, 0x32, 0x28, 0x10, 6);
    ui_static_set_text(s, c"Level:".as_ptr());
    label_font(s);
    let i = g!(script_editor_creature_level_inputbox);
    inputbox(i, w, 0x37, 0x32, 0x19, 0x10, 7);
    ui_inputbox_set_valid_chars(i, DIGITS);
    wr::<i32>(i, IB_MAXLEN, 2);
    set_cb(i, sh::script_editor_creature_level_cb);
    inputbox_font(i);
    let s = g!(script_editor_creature_info_label);
    label(s, w, 0x55, 0x32, 0x96, 0x10, 8);
    label_font(s);
    ok_cancel(w, g!(script_editor_creature_ok_button), (0xff, 0x7d, 0x37, 0x10, 9), c"OK", KEY_ENTER, Some(sh::script_editor_creature_ok), true);
    ok_cancel(w, g!(script_editor_creature_cancel_button), (0x13b, 0x7d, 0x37, 0x10, 0xa), c"Cancel", KEY_ESC, Some(sh::script_editor_creature_cancel_cb), true);

    // Level item: an item placed at a navpoint.
    let w = g!(script_editor_level_item_window);
    ui_window_init(w, 0x82, 0x7d, 0x17c, 0x96, UI_NO_ID, 0x22);
    ui_element_set_disabled(w, true);
    let i = g!(script_editor_level_item_name_inputbox);
    inputbox(i, w, 0xa, 5, 0x168, 0x10, 0);
    inputbox_font(i);
    set_cb(i, sh::script_editor_level_item_cb);
    let l = g!(script_editor_level_item_listbox);
    sh::ui_listbox_create(l, w, 0xa, 0x19, 0x15c, 0x45, 0, 0, 1, 0x42, false);
    wr::<i32>(l, LB_SPACING, 1);
    set_cb(l, sh::script_editor_level_item_listbox_cb);
    for i in 0..n.max(0) {
        let t = at(g!(item_types), i as usize * IT_SIZE);
        let e = add_entry(l, rd::<*const c_char>(t, IT_NAME));
        wr::<i32>(e, LE_DATA, i);
        sh::ui_listbox_entry_set_font(e, font_small_v());
    }
    let s = g!(script_editor_level_item_count_label);
    label(s, w, 0xa, 0x61, 0x28, 0x10, 2);
    ui_static_set_text(s, c"Count:".as_ptr());
    label_font(s);
    let i = g!(script_editor_level_item_count_inputbox);
    inputbox(i, w, 0x37, 0x61, 0x19, 0x10, 3);
    ui_inputbox_set_valid_chars(i, DIGITS);
    wr::<i32>(i, IB_MAXLEN, 2);
    set_cb(i, sh::script_editor_level_item_count_cb);
    inputbox_font(i);
    ok_cancel(w, g!(script_editor_level_item_ok_button), (0xff, 0x7d, 0x37, 0x10, 4), c"OK", KEY_ENTER, Some(sh::script_editor_level_item_ok), false);
    ok_cancel(w, g!(script_editor_level_item_cancel_button), (0x13b, 0x7d, 0x37, 0x10, 5), c"Cancel", KEY_ESC, Some(sh::script_editor_level_item_cancel_cb), true);

    crate::editor_undo::create_ui();
    wr::<u8>(g!(script_editor_ui_created), 0, 1);
    sh::script_editor_clear_selection();
}

/// A button with a text and one hot key: create, set_text, set_hotkey, then the callback and the font in the order
/// `cb_first` says (true: callback, font; false: font, callback). `cb` None: no callback (the action window's buttons).
unsafe fn ok_cancel(w: P, b: P, (x, y, bw, h, id): (i32, i32, i32, i32, i32), text: &core::ffi::CStr, key: i32,
                    f: Option<Cb>, cb_first: bool) {
    button(b, w, x, y, bw, h, id, 0);
    ui_button_set_text(b, text.as_ptr());
    ui_gadget_set_hotkey(b, key, 0);
    match f {
        Some(f) if cb_first => {
            set_cb(b, f);
            button_font(b);
        }
        Some(f) => {
            button_font(b);
            set_cb(b, f);
        }
        None => button_font(b),
    }
}

// ui_static and ui_inputbox sizes (the parameter rows are arrays).
const PARAM_LABEL_SIZE: usize = 1056;
const PARAM_INPUTBOX_SIZE: usize = 1528;

// ---- The type-ahead of the name boxes (SE_COMPLETE) -----------------------------------------------------------------

/// The event 0x15 case of the name boxes: the first entry that starts with the typed text scrolled to, the entry equal
/// to it (case ignored) selected, else no selection. Always true.
unsafe fn complete(box_: P, list: P) -> bool {
    let text = ui_inputbox_get_text(box_);
    let len = strlen(text) as i32;
    let head = at(list, LB_ENTRIES);
    if len > 0 {
        let mut first: P = null_mut();
        let mut e = rd::<P>(head, LE_NEXT);
        while e != head {
            if _strnicmp(text, entry_text(e), len as usize) == 0 {
                if first.is_null() {
                    first = e;
                }
                if _stricmp(text, entry_text(e)) == 0 {
                    break;
                }
            }
            e = rd::<P>(e, LE_NEXT);
        }
        if !first.is_null() {
            sh::ui_listbox_set_vscroll(list, rd::<i32>(first, LE_Y), false);
        }
        if e != head {
            sh::ui_listbox_select_entry(list, e, true);
            return true;
        }
    }
    sh::ui_listbox_clear_selection(list);
    true
}

/// The number boxes: event 4 (focus lost) rewrites the text with one decimal (`clamp`: the roll-off boxes keep at
/// least 0.1), event 0x14 (a key) moves on with Tab and leaves the box with Enter.
unsafe fn number_box_event(g: P, next: P, event: i32, clamp: bool, min: f32) -> bool {
    match event {
        4 => {
            let mut v = atof(ui_inputbox_get_text(g)) as f32;
            if clamp && v < min {
                v = min;
            }
            let mut buf = [0 as c_char; 0x20];
            sprintf!(buf.as_mut_ptr(), c"%.1f".as_ptr(), v as f64);
            ui_inputbox_set_text(g, buf.as_ptr());
            true
        }
        0x14 => {
            if ui_key_v() == KEY_TAB {
                ui_gadget_set_focus(next);
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(g);
            }
            true
        }
        _ => false,
    }
}

// ---- The mode list -----------------------------------------------------------------------------------------------

/// 0x4e68e0 The mode button opens the mode list on the current mode.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_mode_button_cb(event: i32, value: i32) -> bool {
    count(F_MODE_BUTTON_CB);
    if value == id_of(g!(script_editor_mode_button)) && event == UI_EVENT_PRESSED {
        ui_element_set_enabled(g!(script_editor_choice_window), true);
        let l = g!(script_editor_choice_listbox);
        ui_gadget_set_focus(l);
        sh::ui_listbox_select_by_data(l, gi(g!(script_editor_mode)), true);
        return true;
    }
    false
}

/// SE_SET_MODE: the chosen mode, its name on the button, and the drag / New / Del / Prev / Next buttons hidden in
/// door and click-object modes.
unsafe fn set_mode() {
    let mode = rd::<i32>(sh::ui_listbox_get_selected(g!(script_editor_choice_listbox)), LE_DATA);
    wr::<i32>(g!(script_editor_mode), 0, mode);
    ui_element_set_disabled(g!(script_editor_choice_window), true);
    let names = g!(script_editor_mode_names) as *const *const c_char;
    let mode = gi(g!(script_editor_mode));
    ui_button_set_text(g!(script_editor_mode_button), *names.offset(mode as isize));
    let buttons = [
        g!(script_editor_pos_button), g!(script_editor_ori_button), g!(script_editor_y_button),
        g!(script_editor_new_button), g!(script_editor_delete_button), g!(script_editor_prev_button),
        g!(script_editor_next_button),
    ];
    let hide = gi(g!(script_editor_mode)) == SE_MODE_DOOR || gi(g!(script_editor_mode)) == SE_MODE_CLICK_OBJECT;
    for b in buttons {
        if hide {
            ui_element_set_hidden(b, true);
        } else {
            ui_element_set_visible(b, true);
        }
    }
}

/// 0x4eb780
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_choice_ok_cb(event: i32, value: i32) -> bool {
    count(F_CHOICE_OK_CB);
    if value == id_of(g!(script_editor_choice_ok_button)) && event == UI_EVENT_PRESSED {
        set_mode();
        return true;
    }
    false
}

/// 0x4eb8a0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_choice_cancel_cb(event: i32, value: i32) -> bool {
    count(F_CHOICE_CANCEL_CB);
    cancel(event, value, g!(script_editor_choice_cancel_button), g!(script_editor_choice_window))
}

/// 0x4eb8d0 A double click picks the mode.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_choice_listbox_cb(event: i32, value: i32) -> bool {
    count(F_CHOICE_LISTBOX_CB);
    if value != id_of(g!(script_editor_choice_listbox)) {
        return false;
    }
    if event != UI_EVENT_LIST_DBLCLICK {
        return false;
    }
    set_mode();
    true
}

/// The Cancel buttons: the window disabled.
unsafe fn cancel(event: i32, value: i32, button: P, window: P) -> bool {
    if value == id_of(button) && event == UI_EVENT_PRESSED {
        ui_element_set_disabled(window, true);
        return true;
    }
    false
}

// ---- The ambient sound window ------------------------------------------------------------------------------------

/// 0x4eb1c0 The name box: Tab goes on to Min range, Enter leaves the box; event 0x15 the type-ahead.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_ambient_name_cb(event: i32, _value: i32) -> bool {
    count(F_AMBIENT_NAME_CB);
    match event {
        0x14 => {
            if ui_key_v() == KEY_TAB {
                ui_gadget_set_focus(g!(script_editor_ambient_min_range_inputbox));
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(g!(script_editor_ambient_name_inputbox));
            }
            true
        }
        0x15 => complete(g!(script_editor_ambient_name_inputbox), g!(script_editor_ambient_listbox)),
        _ => false,
    }
}

/// 0x4eb2b0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_ambient_listbox_cb(event: i32, _value: i32) -> bool {
    count(F_AMBIENT_LISTBOX_CB);
    if event == UI_EVENT_LIST_SELECT {
        ui_inputbox_set_text(g!(script_editor_ambient_name_inputbox), selected_text(g!(script_editor_ambient_listbox)));
        return true;
    }
    false
}

/// 0x4eb2e0 The four number boxes of the ambient window.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_ambient_field_cb(event: i32, value: i32) -> bool {
    count(F_AMBIENT_FIELD_CB);
    let g = sh::ui_window_find_gadget_by_id(g!(script_editor_ambient_window), value);
    let next = if g == g!(script_editor_ambient_min_range_inputbox) {
        g!(script_editor_ambient_volume_inputbox)
    } else if g == g!(script_editor_ambient_volume_inputbox) {
        g!(script_editor_ambient_rolloff_inputbox)
    } else if g == g!(script_editor_ambient_rolloff_inputbox) {
        g!(script_editor_ambient_loop_delay_inputbox)
    } else if g == g!(script_editor_ambient_loop_delay_inputbox) {
        g!(script_editor_ambient_name_inputbox)
    } else {
        return false;
    };
    number_box_event(g, next, event, g == g!(script_editor_ambient_rolloff_inputbox), 0.1)
}

/// 0x4eb3d0 OK of the ambient window: the ambient at the selected navpoint replaced by one with the chosen sound
/// ("ambient\<name>") and parameters; the level table marked for saving. Game bug kept: the replaced sound's handle is
/// not released.
/// EDITOR_FIX: K220 the same in this window: a number keeps its exact value while its box shows it (0.75 shows as 0.8), the sound its own path
/// while the name is the same, and OK without a change neither replaces the sound nor marks the table.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_ambient_ok(event: i32, value: i32) -> bool {
    count(F_AMBIENT_OK);
    if value != id_of(g!(script_editor_ambient_ok_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let index = level_ambient_find_at(at(sel_object(), NP_POS));
    let old = AmbientSound::at(index);
    let text = ui_inputbox_get_text(g!(script_editor_ambient_name_inputbox));
    let mut file = [0 as c_char; 0x100];
    file_get_filename(file.as_mut_ptr(), old.path.as_ptr());
    let mut changed = _stricmp(text, file.as_ptr()) != 0;
    let mut name = old.path;
    if changed {
        sprintf!(name.as_mut_ptr(), c"ambient\\%s".as_ptr(), text);
    }
    let mut n = old.numbers;
    for (b, v) in ambient_boxes().into_iter().zip(n.iter_mut()) {
        let mut shown = [0 as c_char; 0x20];
        sprintf!(shown.as_mut_ptr(), c"%.1f".as_ptr(), *v as f64);
        if strcmp(ui_inputbox_get_text(b), shown.as_ptr()) != 0 {
            *v = atof(ui_inputbox_get_text(b)) as f32;
            changed = true;
        }
    }
    ui_element_set_disabled(g!(script_editor_ambient_window), true);
    if !changed {
        return true;
    }
    let delay = if n[3] == old.numbers[3] { old.delay_ms } else { crate::glue::cvtt(atof(ui_inputbox_get_text(ambient_boxes()[3])) * 1000.0) };
    if index >= 0 {
        level_ambient_remove(index);
    }
    let snd = snd_get_handle(name.as_ptr(), n[0], n[1], n[2], 0, false);
    if snd >= 0 {
        level_ambient_add(snd, at(sel_object(), NP_POS), delay);
    }
    wr::<u8>(g!(script_ambients_dirty), 0, 1);
    true
}

/// What the ambient window shows of level_ambients[index]: the sound's path, min range, volume, roll-off and repeat delay in seconds; for no
/// ambient the window's defaults.
struct AmbientSound {
    path: [c_char; 0x100],
    numbers: [f32; 4],
    delay_ms: i32,
}
impl AmbientSound {
    unsafe fn at(index: i32) -> AmbientSound {
        let mut a = AmbientSound { path: [0; 0x100], numbers: [1.0, 1.0, 1.0, 0.0], delay_ms: 0 };
        if index >= 0 {
            let amb = at(g!(level_ambients), index as usize * AMB_SIZE);
            let s = at(g!(sounds), (sh::sound_emitter_get_sound(rd::<i32>(amb, AMB_EMITTER)) as isize as usize).wrapping_mul(SND_SIZE));
            strcpy(a.path.as_mut_ptr(), at(s, SND_NAME) as *const c_char);
            a.delay_ms = sh::sound_emitter_get_repeat_delay(rd::<i32>(amb, AMB_EMITTER));
            a.numbers = [rd::<f32>(s, SND_MIN_RANGE), rd::<f32>(s, SND_VOLUME), rd::<f32>(s, SND_ROLLOFF), (a.delay_ms as f64 * 0.001f32 as f64) as f32];
        }
        a
    }
}
/// The number boxes in the order of AmbientSound::numbers.
unsafe fn ambient_boxes() -> [P; 4] {
    [
        g!(script_editor_ambient_min_range_inputbox), g!(script_editor_ambient_volume_inputbox),
        g!(script_editor_ambient_rolloff_inputbox), g!(script_editor_ambient_loop_delay_inputbox),
    ]
}

/// 0x4eb500
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_ambient_cancel_cb(event: i32, value: i32) -> bool {
    count(F_AMBIENT_CANCEL_CB);
    cancel(event, value, g!(script_editor_ambient_cancel_button), g!(script_editor_ambient_window))
}

// ---- The door window ---------------------------------------------------------------------------------------------

/// The opening set of fields enabled and the closing set disabled (`open`), or the other way round.
unsafe fn door_sound_set(open: bool) {
    let open_set = [
        g!(script_editor_door_open_sound_listbox), g!(script_editor_door_open_min_range_inputbox),
        g!(script_editor_door_open_volume_inputbox), g!(script_editor_door_open_rolloff_inputbox),
    ];
    let close_set = [
        g!(script_editor_door_close_sound_listbox), g!(script_editor_door_close_min_range_inputbox),
        g!(script_editor_door_close_volume_inputbox), g!(script_editor_door_close_rolloff_inputbox),
    ];
    if open {
        for g in open_set {
            ui_gadget_set_enabled(g, true);
        }
        for g in close_set {
            ui_gadget_set_disabled(g, true);
        }
    } else {
        for g in open_set {
            ui_gadget_set_disabled(g, true);
        }
        for g in close_set {
            ui_gadget_set_enabled(g, true);
        }
    }
}

/// 0x4eb9e0 The Opening / Closing radios switch which set of sound fields is active and show that set's sound.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_sound_radio_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_SOUND_RADIO_CB);
    if event != 0x13 {
        return false;
    }
    let list = if value == id_of(g!(script_editor_door_opening_radio)) {
        door_sound_set(true);
        g!(script_editor_door_open_sound_listbox)
    } else if value == id_of(g!(script_editor_door_closing_radio)) {
        door_sound_set(false);
        g!(script_editor_door_close_sound_listbox)
    } else {
        return false;
    };
    let e = sh::ui_listbox_get_selected(list);
    if !e.is_null() {
        ui_inputbox_set_text(g!(script_editor_door_sound_inputbox), entry_text(e));
        return true;
    }
    ui_inputbox_set_text(g!(script_editor_door_sound_inputbox), c"".as_ptr());
    true
}

/// 0x4ebb20 The sound name box: type-ahead in the active sound list; Tab goes to the active Min range box, Enter leaves the box.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_sound_inputbox_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_SOUND_INPUTBOX_CB);
    if value != id_of(g!(script_editor_door_sound_inputbox)) {
        return false;
    }
    match event {
        0x14 => {
            if ui_key_v() == KEY_TAB {
                if ui_checkbox_is_checked(g!(script_editor_door_opening_radio)) {
                    ui_gadget_set_focus(g!(script_editor_door_open_min_range_inputbox));
                    return true;
                }
                ui_gadget_set_focus(g!(script_editor_door_close_min_range_inputbox));
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                // EDITOR_FIX: K222 this box (the original cleared the focus of the key item box)
                ui_gadget_clear_focus(g!(script_editor_door_sound_inputbox));
            }
            true
        }
        0x15 => {
            let list = if ui_checkbox_is_checked(g!(script_editor_door_opening_radio)) {
                g!(script_editor_door_open_sound_listbox)
            } else if ui_checkbox_is_checked(g!(script_editor_door_closing_radio)) {
                g!(script_editor_door_close_sound_listbox)
            } else {
                return false;
            };
            complete(g!(script_editor_door_sound_inputbox), list)
        }
        _ => false,
    }
}

/// 0x4ebc80
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_sound_listbox_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_SOUND_LISTBOX_CB);
    let open = g!(script_editor_door_open_sound_listbox);
    let close = g!(script_editor_door_close_sound_listbox);
    if (value == id_of(open) || value == id_of(close)) && event == UI_EVENT_LIST_SELECT {
        if value == id_of(open) {
            ui_inputbox_set_text(g!(script_editor_door_sound_inputbox), selected_text(open));
            return true;
        }
        if value == id_of(close) {
            ui_inputbox_set_text(g!(script_editor_door_sound_inputbox), selected_text(close));
            return true;
        }
    }
    false
}

/// 0x4ebcf0 The six sound number boxes of the door window; Tab after a roll-off goes to the pick skill box when it is
/// shown, else to the sound name.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_field_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_FIELD_CB);
    let g = sh::ui_window_find_gadget_by_id(g!(script_editor_door_window), value);
    let open_roll = g!(script_editor_door_open_rolloff_inputbox);
    let close_roll = g!(script_editor_door_close_rolloff_inputbox);
    let next = if g == g!(script_editor_door_open_min_range_inputbox) {
        g!(script_editor_door_open_volume_inputbox)
    } else if g == g!(script_editor_door_close_min_range_inputbox) {
        g!(script_editor_door_close_volume_inputbox)
    } else if g == g!(script_editor_door_open_volume_inputbox) {
        open_roll
    } else if g == g!(script_editor_door_close_volume_inputbox) {
        close_roll
    } else if g == open_roll || g == close_roll {
        if ui_gadget_is_shown(g!(script_editor_door_skill_inputbox)) {
            g!(script_editor_door_skill_inputbox)
        } else {
            g!(script_editor_door_sound_inputbox)
        }
    } else {
        return false;
    };
    let min = 0.1;
    number_box_event(g, next, event, g == open_roll || g == close_roll, min)
}

/// 0x4ebe10 The gold box of the door lock window, rewritten as an integer.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_lock_value_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_LOCK_VALUE_CB);
    let g = sh::ui_window_find_gadget_by_id(g!(script_editor_door_lock_window), value);
    match event {
        4 => {
            let mut buf = [0 as c_char; 0x20];
            sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), atoi(ui_inputbox_get_text(g)));
            ui_inputbox_set_text(g, buf.as_ptr());
            true
        }
        0x14 => {
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(g);
            }
            true
        }
        _ => false,
    }
}

/// 0x4ebe90 "Originally locked" shows the pick skill and key fields.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_locked_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_LOCKED_CB);
    let c = g!(script_editor_door_locked_checkbox);
    if value == id_of(c) && event == 0x13 {
        // The byte is passed on as it is (the C++'s bool local).
        let locked = ui_checkbox_is_checked_raw(c);
        ui_element_set_visible_raw(g!(script_editor_door_skill_inputbox), locked);
        ui_element_set_visible_raw(g!(script_editor_door_key_inputbox), locked);
        ui_element_set_visible_raw(g!(script_editor_door_key_listbox), locked);
        return true;
    }
    false
}

/// 0x4ebee0 "Give item" shows the gold box (1 when ticked, else 0) and the item list.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_lock_give_checkbox_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_LOCK_GIVE_CHECKBOX_CB);
    let c = g!(script_editor_door_lock_give_checkbox);
    if value == id_of(c) && event == 0x13 {
        let give = ui_checkbox_is_checked_raw(c);
        ui_element_set_visible_raw(g!(script_editor_door_lock_value_inputbox), give);
        ui_element_set_visible_raw(g!(script_editor_door_lock_item_listbox), give);
        let text = if give != 0 { c"1" } else { c"0" };
        ui_inputbox_set_text(g!(script_editor_door_lock_value_inputbox), text.as_ptr());
        return true;
    }
    false
}

/// 0x4ebf50 The pick skill box, at most 1000 (percent).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_skill_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_SKILL_CB);
    let b = g!(script_editor_door_skill_inputbox);
    if value != id_of(b) {
        return false;
    }
    match event {
        4 => {
            let mut n = atoi(ui_inputbox_get_text(b));
            if n > 1000 {
                n = 1000;
            }
            let mut buf = [0 as c_char; 0x20];
            sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), n);
            ui_inputbox_set_text(b, buf.as_ptr());
            true
        }
        0x14 => {
            if ui_key_v() == KEY_TAB {
                ui_gadget_set_focus(g!(script_editor_door_key_inputbox));
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(b);
            }
            true
        }
        _ => false,
    }
}

/// 0x4ec000 The key item box of the door window.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_key_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_KEY_CB);
    let b = g!(script_editor_door_key_inputbox);
    if value != id_of(b) {
        return false;
    }
    match event {
        0x14 => {
            if ui_key_v() == KEY_TAB {
                ui_gadget_set_focus(g!(script_editor_door_sound_inputbox));
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(b);
            }
            true
        }
        0x15 => complete(b, g!(script_editor_door_key_listbox)),
        _ => false,
    }
}

/// 0x4ec100 The text box of the door lock / clickable object window.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_item_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_ITEM_CB);
    let b = g!(script_editor_door_lock_item_inputbox);
    if value != id_of(b) {
        return false;
    }
    match event {
        0x14 => {
            if ui_key_v() != KEY_TAB && ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(b);
            }
            true
        }
        0x15 => complete(b, g!(script_editor_door_lock_item_listbox)),
        _ => false,
    }
}

/// 0x4ec1f0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_key_listbox_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_KEY_LISTBOX_CB);
    let l = g!(script_editor_door_key_listbox);
    if value == id_of(l) && event == UI_EVENT_LIST_SELECT {
        ui_inputbox_set_text(g!(script_editor_door_key_inputbox), selected_text(l));
        return true;
    }
    false
}

/// 0x4ec230
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_lock_item_listbox_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_LOCK_ITEM_LISTBOX_CB);
    let l = g!(script_editor_door_lock_item_listbox);
    if value == id_of(l) && event == UI_EVENT_LIST_SELECT {
        ui_inputbox_set_text(g!(script_editor_door_lock_item_inputbox), selected_text(l));
        return true;
    }
    false
}

/// A door sound's parameter bytes in the order of the boxes (min range, volume, roll-off): the byte's place in SR_PARAMS and what 1.0 in
/// the box stands for.
const DOOR_PARAMS: [(usize, f64); 3] = [(1, 1.0), (0, 255.0), (2, 1.0)];

/// A door sound's file name: what follows the folder ("Doors\").
unsafe fn door_sound_file(name: *const c_char) -> *const c_char {
    let slash = strchr(name, b'\\' as c_int);
    if slash.is_null() {
        name
    } else {
        slash.add(1)
    }
}

/// A parameter byte as its box shows it.
unsafe fn door_param_text(buf: &mut [c_char; 0x20], r: P, (k, scale): (usize, f64)) {
    sprintf!(buf.as_mut_ptr(), c"%.1f".as_ptr(), rd::<u8>(r, SR_PARAMS + k) as f64 / scale);
}

/// The door's own sound chosen in its list, added at the end when the folder has no such file (the sounds in the game's packs).
unsafe fn select_door_sound(list: P, file: *const c_char) {
    if !sh::ui_listbox_select_by_text(list, file as *mut c_char, true) {
        let e = add_entry(list, file);
        sh::ui_listbox_entry_set_font(e, font_small_v());
        sh::ui_listbox_select_entry(list, e, true);
    }
}

/// SE_DOOR_SOUND: one door sound from the window ("Doors\<file>" in the level script string pool, the three parameter
/// bytes, the sound loaded); none clears the reference.
/// EDITOR_FIX: K220 what the player did not change stays as it was: the name when the same file is chosen, each byte while its box shows it.
unsafe fn door_sound(r: P, list: P, boxes: [P; 3]) {
    let e = sh::ui_listbox_get_selected(list);
    if !e.is_null() {
        let old = rd::<*const c_char>(r, SR_NAME);
        let mut changed = false;
        if old.is_null() || _stricmp(door_sound_file(old), entry_text(e)) != 0 {
            let mut name = [0 as c_char; 0x100];
            strcpy(name.as_mut_ptr(), c"Doors\\".as_ptr());
            strcat(name.as_mut_ptr(), entry_text(e));
            wr::<*const c_char>(r, SR_NAME, string_pool_add_unique(g!(level_script_stringpool), name.as_ptr()));
            changed = true;
        }
        for (b, param) in boxes.into_iter().zip(DOOR_PARAMS) {
            let text = ui_inputbox_get_text(b);
            let mut shown = [0 as c_char; 0x20];
            door_param_text(&mut shown, r, param);
            let current = rd::<u8>(r, SR_PARAMS + param.0);
            // (a door without a sound has no bytes to keep: its boxes show the window's defaults)
            let same = !old.is_null() && strcmp(text, shown.as_ptr()) == 0;
            let new = crate::editor_logic::sound_byte(current, same, atof(text), param.1);
            wr::<u8>(r, SR_PARAMS + param.0, new);
            changed |= new != current;
        }
        if changed {
            // Loaded anew: the old handle has the old file and numbers.
            wr::<i32>(r, SR_HANDLE, -1);
            sound_ref_load(r, false);
        }
    } else {
        wr::<*const c_char>(r, SR_NAME, core::ptr::null());
        wr::<i32>(r, SR_HANDLE, -1);
    }
}

/// 0x4ec270 OK of the door window: both sounds, the lock (pick skill percent / 100, key item), and the saved open /
/// locked state of the door.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_ok(event: i32, value: i32) -> bool {
    count(F_DOOR_OK);
    if value != id_of(g!(script_editor_door_ok_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let d = door_from_lobj(sel_object());
    door_sound(at(d, DI_OPEN_SOUND), g!(script_editor_door_open_sound_listbox),
               [g!(script_editor_door_open_min_range_inputbox), g!(script_editor_door_open_volume_inputbox),
                g!(script_editor_door_open_rolloff_inputbox)]);
    door_sound(at(d, DI_CLOSE_SOUND), g!(script_editor_door_close_sound_listbox),
               [g!(script_editor_door_close_min_range_inputbox), g!(script_editor_door_close_volume_inputbox),
                g!(script_editor_door_close_rolloff_inputbox)]);
    let mut open = false;
    let mut locked = false;
    savegame_two_stage_get(g!(savegame_state), &mut open, &mut locked, sel_object());
    if ui_checkbox_is_checked(g!(script_editor_door_locked_checkbox)) {
        let was_locked = rd::<u32>(d, DI_STATE) & 8 != 0;
        wr::<u32>(d, DI_STATE, rd::<u32>(d, DI_STATE) | 8);
        savegame_two_stage_set(g!(savegame_state), open, true, sel_object());
        let skill = atoi(ui_inputbox_get_text(g!(script_editor_door_skill_inputbox)));
        // EDITOR_FIX: K220 the pick skill stays while its box shows it (0.29 shows as 28: whole percent, cut off)
        if !was_locked || skill != lock_percent(d) {
            wr::<f32>(d, DI_LOCK, (skill as f64 * 0.01f32 as f64) as f32);
        }
        let e = sh::ui_listbox_get_selected(g!(script_editor_door_key_listbox));
        if !e.is_null() {
            let t = at(g!(item_types), (item_type_find(entry_text(e)) as isize as usize).wrapping_mul(IT_SIZE));
            wr::<u32>(d, DI_KEY, t as usize as u32);
        } else {
            wr::<u32>(d, DI_KEY, 0);
        }
    } else {
        wr::<u32>(d, DI_STATE, rd::<u32>(d, DI_STATE) & !8);
        savegame_two_stage_set(g!(savegame_state), open, false, sel_object());
        wr::<f32>(d, DI_LOCK, 0.0);
        wr::<u32>(d, DI_KEY, 0);
    }
    ui_element_set_disabled(g!(script_editor_door_window), true);
    true
}

/// The door's pick skill as its box shows it.
unsafe fn lock_percent(d: P) -> i32 {
    crate::glue::cvtt(rd::<f32>(d, DI_LOCK) as f64 * 100.0f32 as f64)
}

/// The lc_entries record of an object (the last one, as the C++'s loop), or null.
unsafe fn lc_record_of(l: P) -> P {
    let mut rec: P = null_mut();
    let n = gi(g!(lc_entry_count));
    for i in 0..n.max(0) {
        let r = at(g!(lc_entries), i as usize * LC_SIZE);
        if rd::<P>(r, LC_OBJECT) == l {
            rec = r;
        }
    }
    rec
}

/// 0x4ec570 OK of the door lock / clickable object window: the text and the gold.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_lock_ok_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_LOCK_OK_CB);
    if value != id_of(g!(script_editor_door_lock_ok_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let rec = lc_record_of(sel_object());
    strcpy(at(rec, LC_NAME) as *mut c_char, ui_inputbox_get_text(g!(script_editor_door_lock_item_inputbox)));
    if ui_checkbox_is_checked(g!(script_editor_door_lock_give_checkbox)) {
        wr::<i32>(rec, LC_GOLD, atoi(ui_inputbox_get_text(g!(script_editor_door_lock_value_inputbox))));
    } else {
        wr::<i32>(rec, LC_GOLD, 0);
    }
    ui_element_set_disabled(g!(script_editor_door_lock_window), true);
    true
}

/// 0x4ec630 Remove: the object stops being clickable.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_lock_remove_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_LOCK_REMOVE_CB);
    if value == id_of(g!(script_editor_door_lock_remove_button)) && event == UI_EVENT_PRESSED {
        lc_entry_clear(sel_object());
        ui_element_set_disabled(g!(script_editor_door_lock_window), true);
        return true;
    }
    false
}

/// 0x4ec670
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_door_cancel_cb(event: i32, value: i32) -> bool {
    count(F_DOOR_CANCEL_CB);
    cancel(event, value, g!(script_editor_door_cancel_button), g!(script_editor_door_window))
}

// ---- The creature window -----------------------------------------------------------------------------------------

/// 0x4ec6a0 The creature level box, never negative.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_creature_level_cb(event: i32, value: i32) -> bool {
    count(F_CREATURE_LEVEL_CB);
    let b = g!(script_editor_creature_level_inputbox);
    if value != id_of(b) {
        return false;
    }
    match event {
        4 => {
            let mut level = atoi(ui_inputbox_get_text(b));
            if level < 0 {
                level = 0;
            }
            let mut buf = [0 as c_char; 0x20];
            sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), level);
            ui_inputbox_set_text(b, buf.as_ptr());
            true
        }
        0x14 => {
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(b);
            }
            true
        }
        _ => false,
    }
}

/// 0x4ec730 OK of the creature window: team and object type, the level (0 = the party leader's) with its XP, and the
/// stats scaled to it.
/// EDITOR_FIX: G226 the stats are the loader's own (Character::scale_stats_to_level on the level the creature now has: the original scaled by
/// the box's 0 to no health at all and made every skill but one 100); a team that was not changed leaves the type alone (OK made a
/// monster of a boss and of a hostile villager); a party member keeps its type, experience and stats.
/// EDITOR_FIX: G314 the box has the script's level (script_level): left as it is, the living creature keeps its own; any other number is
/// the script's from now on, also the one the living creature happens to have.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_creature_ok(event: i32, value: i32) -> bool {
    count(F_CREATURE_OK);
    if value != id_of(g!(script_editor_creature_ok_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let team = if ui_checkbox_is_checked(g!(script_editor_creature_friendly_radio)) {
        0
    } else if ui_checkbox_is_checked(g!(script_editor_creature_neutral_radio)) {
        1
    } else if ui_checkbox_is_checked(g!(script_editor_creature_hostile_radio)) {
        2
    } else if ui_checkbox_is_checked(g!(script_editor_creature_evil_radio)) {
        3
    } else {
        return false;
    };
    let shown = script_level(sel_object());
    let before = (rd::<i32>(sel_object(), CH_TYPE), shown);
    if team != character_get_team(sel_object()) {
        character_set_team(sel_object(), team);
        let ty = crate::editor_logic::type_for_team(rd::<i32>(sel_object(), CH_TYPE), team);
        wr::<i32>(sel_object(), CH_TYPE, ty);
    }

    if rd::<i32>(sel_object(), CH_TYPE) == CH_TYPE_PARTY {
        ui_element_set_disabled(g!(script_editor_creature_window), true);
        return true;
    }
    let level = atoi(ui_inputbox_get_text(g!(script_editor_creature_level_inputbox))).clamp(0, i16::MAX as i32);
    let now = (rd::<i32>(sel_object(), CH_TYPE), level as i16);
    if level > 0 && now.1 == shown {
        // the level was not changed
    } else if level > 0 {
        wr::<i16>(sel_object(), CH_LEVEL, level as i16);
        wr::<i32>(sel_object(), CH_XP, xp_for_level(level));
        wr::<u32>(sel_object(), CH_FLAGS, rd::<u32>(sel_object(), CH_FLAGS) | 0x400000);
    } else {
        // The leader's, at most the level script's cap, as level_script_init gives it (there times 0.8 to 1.2 at random).
        let leader = rd::<i16>(rd::<P>(g!(cur_character), 0), CH_LEVEL) as i32;
        let slot = level_script_find_index(gi(g!(cur_level_index)), at(g!(level_info), LV_SCRIPT_NAME) as *const c_char);
        let level = leader.min(level_cap(gi(g!(cur_level_index)), slot)).max(1);
        wr::<i16>(sel_object(), CH_LEVEL, level as i16);
        wr::<i32>(sel_object(), CH_XP, xp_for_level(level));
        wr::<u32>(sel_object(), CH_FLAGS, rd::<u32>(sel_object(), CH_FLAGS) & !0x400000);
    }
    character_scale_stats_to_level(sel_object());
    // EDITOR_FIX: G314 Save writes the script file's type and level for a character unless they were changed here (editor_values.rs)
    crate::editor_values::values().edited(rd::<i32>(sel_object(), CH_HANDLE), before, now);
    ui_element_set_disabled(g!(script_editor_creature_window), true);
    true
}

/// The level Save writes for a character: the script file's, for one without a value from the file the living level; 0 when it has no
/// "+Level:" (flag 0x400000).
unsafe fn script_level(c: P) -> i16 {
    if rd::<u32>(c, CH_FLAGS) & 0x400000 == 0 {
        return 0;
    }
    crate::editor_values::values().for_writing(rd::<i32>(c, CH_HANDLE), (rd::<i32>(c, CH_TYPE), rd::<i16>(c, CH_LEVEL))).1
}

/// The "+Levelcap" of a level's script (levels.tbl; 100 without one).
unsafe fn level_cap(level: i32, slot: i32) -> i32 {
    if level < 0 || slot < 0 {
        return 100;
    }
    rd::<i32>(crate::ls_common::defs::conv_save_info(level, slot) as P, crate::ls_common::defs::CSI_LEVEL_CAP)
}

/// 0x4ec9d0
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_creature_cancel_cb(event: i32, value: i32) -> bool {
    count(F_CREATURE_CANCEL_CB);
    cancel(event, value, g!(script_editor_creature_cancel_button), g!(script_editor_creature_window))
}

// ---- The level item window ---------------------------------------------------------------------------------------

/// 0x4eca00 The item name box of the level item window.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_level_item_cb(event: i32, value: i32) -> bool {
    count(F_LEVEL_ITEM_CB);
    let b = g!(script_editor_level_item_name_inputbox);
    if value != id_of(b) {
        return false;
    }
    match event {
        0x14 => {
            if ui_key_v() == KEY_TAB {
                ui_gadget_set_focus(g!(script_editor_level_item_count_inputbox));
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(b);
            }
            true
        }
        0x15 => complete(b, g!(script_editor_level_item_listbox)),
        _ => false,
    }
}

/// 0x4ecb00
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_level_item_listbox_cb(event: i32, value: i32) -> bool {
    count(F_LEVEL_ITEM_LISTBOX_CB);
    let l = g!(script_editor_level_item_listbox);
    if value == id_of(l) && event == UI_EVENT_LIST_SELECT {
        ui_inputbox_set_text(g!(script_editor_level_item_name_inputbox), selected_text(l));
        return true;
    }
    false
}

/// 0x4ecb40 The count box, rewritten as an integer; Tab goes to OK.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_level_item_count_cb(event: i32, value: i32) -> bool {
    count(F_LEVEL_ITEM_COUNT_CB);
    let b = g!(script_editor_level_item_count_inputbox);
    if value != id_of(b) {
        return false;
    }
    match event {
        4 => {
            let mut buf = [0 as c_char; 0x20];
            sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), atoi(ui_inputbox_get_text(b)));
            ui_inputbox_set_text(b, buf.as_ptr());
            true
        }
        0x14 => {
            if ui_key_v() == KEY_TAB {
                ui_gadget_set_focus(g!(script_editor_level_item_ok_button));
                return true;
            }
            if ui_key_v() == KEY_ENTER {
                ui_gadget_clear_focus(b);
            }
            true
        }
        _ => false,
    }
}

/// SE_DELETE_LEVEL_ITEM_OBJECT: the first item object with that level_items index, deinit (vtable slot 0).
pub(crate) unsafe fn delete_level_item_object(index: i32) {
    let head = g!(obj_active_list);
    let mut o = rd::<P>(head, OBJ_NEXT);
    while o != head {
        if rd::<i32>(o, OBJ_TYPE) == OBJ_TYPE_ITEM && rd::<i32>(o, IO_LEVEL_ITEM) == index {
            let vt = rd::<*const unsafe extern "C" fn(P)>(o, 0);
            (*vt)(o);
            break;
        }
        o = rd::<P>(o, OBJ_NEXT);
    }
}

/// The item spawned at the record's navpoint.
pub(crate) unsafe fn spawn_level_item(li: P, index: i32) {
    let mut pos = [0f32; 3];
    let mut orient = [0f32; 9];
    navpoint_get_position(at(rd::<P>(li, LI_NAVPOINT), NP_NAME) as *const c_char, pos.as_mut_ptr() as P,
                          orient.as_mut_ptr() as P);
    let item = item_create_by_name(rd::<*const c_char>(rd::<P>(li, LI_TYPE), IT_NAME));
    level_item_spawn(item, pos.as_mut_ptr() as P, orient.as_mut_ptr() as P, rd::<i32>(li, LI_COUNT), index, -1);
}

/// The record numbers of the navpoints and of the item objects after level_items lost record `index`.
pub(crate) unsafe fn level_item_removed(index: i32) {
    use crate::editor_logic::index_after_removal;
    for i in 0..gi(g!(navpoint_count)) {
        let np = at(g!(navpoints), i as usize * NP_SIZE);
        wr::<i32>(np, NP_LEVEL_ITEM, index_after_removal(rd::<i32>(np, NP_LEVEL_ITEM), index));
    }
    let head = g!(obj_active_list);
    let mut o = rd::<P>(head, OBJ_NEXT);
    while o != head {
        if rd::<i32>(o, OBJ_TYPE) == OBJ_TYPE_ITEM {
            wr::<i32>(o, IO_LEVEL_ITEM, index_after_removal(rd::<i32>(o, IO_LEVEL_ITEM), index));
        }
        o = rd::<P>(o, OBJ_NEXT);
    }
}

/// 0x4ecbe0 OK of the level item window for a level navpoint: an item and count change the navpoint's level item (its
/// object respawned), a new one is added ("<level>-000", bumped past the index of a clash until free; 32 at most), an
/// empty choice or count 0 removes it.
/// EDITOR_FIX: G225 the navpoints and the item objects that name a later record follow it down.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_level_item_ok(event: i32, value: i32) -> bool {
    count(F_LEVEL_ITEM_OK);
    let mut changed = false;
    if value != id_of(g!(script_editor_level_item_ok_button)) || event != UI_EVENT_PRESSED {
        return false;
    }
    let np = sel_object();
    let index = rd::<i32>(np, NP_LEVEL_ITEM);
    let items = g!(level_items);
    let mut li: P = if index >= 0 { at(items, index as usize * LI_SIZE) } else { null_mut() };
    let e = sh::ui_listbox_get_selected(g!(script_editor_level_item_listbox));
    let count_ = atoi(ui_inputbox_get_text(g!(script_editor_level_item_count_inputbox)));
    let item_type = |e: P| at(g!(item_types), (rd::<i32>(e, LE_DATA) as isize as usize).wrapping_mul(IT_SIZE));
    'done: {
        if !e.is_null() && count_ > 0 {
            if !li.is_null() {
                if rd::<P>(li, LI_TYPE) != item_type(e) {
                    wr::<P>(li, LI_TYPE, item_type(e));
                    changed = true;
                }
                if rd::<i32>(li, LI_COUNT) != count_ {
                    wr::<i32>(li, LI_COUNT, count_);
                    changed = true;
                } else if !changed {
                    break 'done;
                }
                delete_level_item_object(index);
                spawn_level_item(li, index);
            } else if gi(g!(level_item_count)) < MAX_LEVEL_ITEMS {
                let n = gi(g!(level_item_count));
                li = at(items, n as usize * LI_SIZE);
                let level = at(g!(level_script_table), (gi(g!(cur_level_index)) as isize as usize).wrapping_mul(LS_SIZE));
                let level_name = rd::<*const c_char>(level, LS_NAME);
                let name = at(li, LI_NAME) as *mut c_char;
                sprintf!(name, c"%s-000".as_ptr(), level_name);
                loop {
                    let mut found = false;
                    for i in 0..gi(g!(level_item_count)) {
                        if strcmp(name, at(items, i as usize * LI_SIZE) as *const c_char) == 0 {
                            sprintf!(name, c"%s-%.3d".as_ptr(), level_name, i + 1);
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        break;
                    }
                }
                strcpy(at(li, LI_SCRIPT) as *mut c_char, at(g!(level_info), LV_SCRIPT_NAME) as *const c_char);
                wr::<P>(li, LI_TYPE, item_type(e));
                wr::<i32>(li, LI_COUNT, count_);
                wr::<P>(li, LI_NAVPOINT, sel_object());
                wr::<i32>(li, LI_FLAG_LEVEL, -1);
                wr::<u8>(li, LI_FLAG, 0);
                wr::<i32>(sel_object(), NP_LEVEL_ITEM, gi(g!(level_item_count)));
                spawn_level_item(li, gi(g!(level_item_count)));
                wr::<i32>(g!(level_item_count), 0, gi(g!(level_item_count)) + 1);
                savegame_level_item_add(g!(savegame_state), name);
                changed = true;
            }
        } else if !li.is_null() {
            savegame_level_item_remove(g!(savegame_state), at(li, LI_NAME) as *const c_char);
            delete_level_item_object(index);
            let i = gi(g!(level_item_count)) - index - 1;
            if i > 0 {
                memmove(li, at(li, LI_SIZE), i as usize * LI_SIZE);
            }
            wr::<i32>(g!(level_item_count), 0, gi(g!(level_item_count)) - 1);
            level_item_removed(index);
            changed = true;
        }
    }
    let dirty = g!(script_level_items_dirty);
    wr::<u8>(dirty, 0, (rd::<u8>(dirty, 0) != 0 || changed) as u8);
    ui_element_set_disabled(g!(script_editor_level_item_window), true);
    true
}

/// 0x4ecf30
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_level_item_cancel_cb(event: i32, value: i32) -> bool {
    count(F_LEVEL_ITEM_CANCEL_CB);
    cancel(event, value, g!(script_editor_level_item_cancel_button), g!(script_editor_level_item_window))
}

// ---- The show / list functions (called by script_editor_handle_input) ----------------------------------------------

/// 0x4e4f10 The creature window: team radios, level (the override when the character has flag 0x400000, else "0") and
/// the char_info's default level. A team above 3 leaves the window unfilled.
/// EDITOR_FIX: G314 the level is the one Save writes (the original showed the living one, which the level load scales to the party).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_show_creature_info(c: P) {
    count(F_SHOW_CREATURE_INFO);
    let team = character_get_team(c);
    if !(0..=3).contains(&team) {
        return;
    }
    let radios = [
        g!(script_editor_creature_friendly_radio), g!(script_editor_creature_neutral_radio),
        g!(script_editor_creature_hostile_radio), g!(script_editor_creature_evil_radio),
    ];
    for (k, r) in radios.iter().enumerate() {
        ui_checkbox_set_checked(*r, k as i32 == team);
    }
    let mut buf = [0 as c_char; 64];
    sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), script_level(sel_object()) as c_int);
    ui_inputbox_set_text(g!(script_editor_creature_level_inputbox), buf.as_ptr());
    sprintf!(buf.as_mut_ptr(), c"(default level = %d)".as_ptr(), rd::<i32>(rd::<P>(sel_object(), CH_INFO), CI_LEVEL));
    ui_static_set_text(g!(script_editor_creature_info_label), buf.as_ptr());
}

/// 0x4e5050 The level item window for a level navpoint: its item and count, or an empty name and a count of 1.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_show_level_item(np: P) {
    count(F_SHOW_LEVEL_ITEM);
    let index = rd::<i32>(np, NP_LEVEL_ITEM);
    if index >= 0 {
        let li = at(g!(level_items), index as usize * LI_SIZE);
        let t = rd::<P>(li, LI_TYPE);
        ui_inputbox_set_text(g!(script_editor_level_item_name_inputbox), rd::<*const c_char>(t, IT_NAME));
        sh::ui_listbox_select_by_text(g!(script_editor_level_item_listbox),
                                      rd::<*const c_char>(rd::<P>(li, LI_TYPE), IT_NAME) as *mut c_char, true);
        // The C++'s buffer is 8 bytes (a count of 8 digits or more writes past it); this one has room.
        let mut buf = [0 as c_char; 16];
        sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), rd::<i32>(li, LI_COUNT));
        ui_inputbox_set_text(g!(script_editor_level_item_count_inputbox), buf.as_ptr());
    } else {
        ui_inputbox_set_text(g!(script_editor_level_item_name_inputbox), c"".as_ptr());
        sh::ui_listbox_clear_selection(g!(script_editor_level_item_listbox));
        ui_inputbox_set_text(g!(script_editor_level_item_count_inputbox), c"1".as_ptr());
    }
}

/// The head of a file_find_files list (file_find_list: next, prev).
#[repr(C)]
struct FileList {
    next: P,
    prev: P,
}

/// The nodes freed (`delete`) and the head made empty again.
unsafe fn free_file_list(list: &mut FileList) {
    let head = list as *mut FileList as P;
    while list.next != head {
        list.prev = list.next;
        list.next = rd::<P>(list.next, FF_NEXT);
        operator_delete(list.prev);
    }
    list.next = head;
    list.prev = head;
}

/// 0x4e50f0 The ambient window for an ambient navpoint: the emitter's sound and parameters (repeat delay in seconds),
/// the .wav files of data\sounds\ambient, the current one selected; focus on the name box.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_list_ambient_sounds(np: P) {
    count(F_LIST_AMBIENT_SOUNDS);
    let mut name = [0 as c_char; 0x100];
    let mut buf = [0 as c_char; 0x20];
    let sound = AmbientSound::at(level_ambient_find_at(at(np, NP_POS)));
    file_get_filename(name.as_mut_ptr(), sound.path.as_ptr());
    ui_inputbox_set_text(g!(script_editor_ambient_name_inputbox), name.as_ptr());
    for (b, v) in ambient_boxes().into_iter().zip(sound.numbers) {
        sprintf!(buf.as_mut_ptr(), c"%.1f".as_ptr(), v as f64);
        ui_inputbox_set_text(b, buf.as_ptr());
    }

    let path_id = file_add_path(c"data\\sounds\\ambient".as_ptr(), c".wav".as_ptr());
    let mut list = FileList { next: null_mut(), prev: null_mut() };
    let head = &mut list as *mut FileList as P;
    file_find_files(head, path_id, c"*.wav".as_ptr(), 5, null_mut());
    let l = g!(script_editor_ambient_listbox);
    sh::ui_listbox_clear(l);
    let mut node = list.next;
    while node != head {
        let e = add_entry(l, at(node, FF_NAME) as *const c_char);
        sh::ui_listbox_entry_set_font(e, font_small_v());
        node = rd::<P>(node, FF_NEXT);
    }
    let lhead = at(l, LB_ENTRIES);
    let mut e = rd::<P>(lhead, LE_NEXT);
    while e != lhead {
        if _stricmp(entry_text(e), name.as_ptr()) == 0 {
            sh::ui_listbox_select_entry(l, e, true);
            break;
        }
        e = rd::<P>(e, LE_NEXT);
    }
    file_remove_path(path_id);
    free_file_list(&mut list);
    ui_gadget_set_focus(g!(script_editor_ambient_name_inputbox));
}

/// 0x4e53a0 The door window: the .wav files of data\sounds\Doors in both sound lists (the opening set active), the
/// door's two sounds, the lock, its pick skill (percent) and key.
/// EDITOR_FIX: K220 the three sound parameters are shown as the script has them, the volume as 0.0 to 1.0 (the original printed the bytes as
/// doubles: "0.0"), and the door's own sound is in the list also when it is in the game's packs (the list has loose files only, and OK
/// without a choice removes the sound).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_list_door_sounds(l: P) {
    count(F_LIST_DOOR_SOUNDS);
    let d = door_from_lobj(l);
    let path_id = file_add_path(c"data\\sounds\\Doors".as_ptr(), c".wav".as_ptr());
    let mut list = FileList { next: null_mut(), prev: null_mut() };
    let head = &mut list as *mut FileList as P;
    file_find_files(head, path_id, c"*.wav".as_ptr(), 5, null_mut());
    let open_l = g!(script_editor_door_open_sound_listbox);
    let close_l = g!(script_editor_door_close_sound_listbox);
    sh::ui_listbox_clear(open_l);
    sh::ui_listbox_clear(close_l);
    let mut node = list.next;
    while node != head {
        let e = add_entry(open_l, at(node, FF_NAME) as *const c_char);
        sh::ui_listbox_entry_set_font(e, font_small_v());
        let e = add_entry(close_l, at(node, FF_NAME) as *const c_char);
        sh::ui_listbox_entry_set_font(e, font_small_v());
        node = rd::<P>(node, FF_NEXT);
    }
    file_remove_path(path_id);
    free_file_list(&mut list);

    ui_checkbox_set_checked(g!(script_editor_door_opening_radio), true);
    ui_gadget_set_enabled(open_l, true);
    ui_gadget_set_enabled(g!(script_editor_door_open_min_range_inputbox), true);
    ui_gadget_set_enabled(g!(script_editor_door_open_volume_inputbox), true);
    ui_gadget_set_enabled(g!(script_editor_door_open_rolloff_inputbox), true);
    ui_checkbox_set_checked(g!(script_editor_door_closing_radio), false);
    ui_gadget_set_disabled(close_l, true);
    ui_gadget_set_disabled(g!(script_editor_door_close_min_range_inputbox), true);
    ui_gadget_set_disabled(g!(script_editor_door_close_volume_inputbox), true);
    ui_gadget_set_disabled(g!(script_editor_door_close_rolloff_inputbox), true);

    // One sound's fields: the file selected, the three numbers.
    let sound_fields = |r: P, list: P, boxes: [P; 3], name_box: bool| {
        let file = door_sound_file(rd::<*const c_char>(r, SR_NAME));
        select_door_sound(list, file);
        if name_box {
            // The file, as the list has it and the radios write it (with the folder the type-ahead found nothing).
            ui_inputbox_set_text(g!(script_editor_door_sound_inputbox), file);
        }
        let mut buf = [0 as c_char; 0x20];
        for (b, param) in boxes.into_iter().zip(DOOR_PARAMS) {
            door_param_text(&mut buf, r, param);
            ui_inputbox_set_text(b, buf.as_ptr());
        }
    };
    let open_boxes = [
        g!(script_editor_door_open_min_range_inputbox), g!(script_editor_door_open_volume_inputbox),
        g!(script_editor_door_open_rolloff_inputbox),
    ];
    let close_boxes = [
        g!(script_editor_door_close_min_range_inputbox), g!(script_editor_door_close_volume_inputbox),
        g!(script_editor_door_close_rolloff_inputbox),
    ];
    if !rd::<*const c_char>(at(d, DI_OPEN_SOUND), SR_NAME).is_null() {
        sound_fields(at(d, DI_OPEN_SOUND), open_l, open_boxes, true);
    } else {
        ui_inputbox_set_text(g!(script_editor_door_sound_inputbox), c"".as_ptr());
        ui_inputbox_set_text(open_boxes[0], c"0.0".as_ptr());
        ui_inputbox_set_text(open_boxes[1], c"0.0".as_ptr());
        ui_inputbox_set_text(open_boxes[2], c"1.0".as_ptr());
    }
    if !rd::<*const c_char>(at(d, DI_CLOSE_SOUND), SR_NAME).is_null() {
        sound_fields(at(d, DI_CLOSE_SOUND), close_l, close_boxes, false);
    } else {
        ui_inputbox_set_text(close_boxes[0], c"0.0".as_ptr());
        ui_inputbox_set_text(close_boxes[1], c"0.0".as_ptr());
        ui_inputbox_set_text(close_boxes[2], c"0.1".as_ptr());
    }

    let skill = g!(script_editor_door_skill_inputbox);
    let key_box = g!(script_editor_door_key_inputbox);
    let key_list = g!(script_editor_door_key_listbox);
    if rd::<u32>(d, DI_STATE) & 8 != 0 {
        let mut num = [0 as c_char; 16];
        ui_checkbox_set_checked(g!(script_editor_door_locked_checkbox), true);
        sprintf!(num.as_mut_ptr(), c"%d".as_ptr(), lock_percent(d));
        ui_inputbox_set_text(skill, num.as_ptr());
        ui_element_set_visible(skill, true);
        ui_element_set_visible(key_box, true);
        ui_element_set_visible(key_list, true);
        let key = rd::<u32>(d, DI_KEY) as usize as P;
        if !key.is_null() {
            ui_inputbox_set_text(key_box, rd::<*const c_char>(key, IT_NAME));
            let key = rd::<u32>(d, DI_KEY) as usize as P;
            sh::ui_listbox_select_by_text(key_list, rd::<*const c_char>(key, IT_NAME) as *mut c_char, true);
            return;
        }
    } else {
        ui_checkbox_set_checked(g!(script_editor_door_locked_checkbox), false);
        ui_inputbox_set_text(skill, c"100".as_ptr());
        ui_element_set_hidden(skill, true);
        ui_element_set_hidden(key_box, true);
        ui_element_set_hidden(key_list, true);
    }
    ui_inputbox_set_text(key_box, c"".as_ptr());
    sh::ui_listbox_clear_selection(key_list);
}

/// 0x4e57a0 The door lock / clickable object window: the object's name (set twice, the box stays hidden), the
/// lc_entries record's text and its gold. Game bug kept: an object without a record reads the record at NULL.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_show_door_lock(l: P) {
    count(F_SHOW_DOOR_LOCK);
    let name_box = g!(script_editor_door_lock_name_inputbox);
    ui_inputbox_set_text(name_box, rd::<*const c_char>(l, LOBJ_NAME));
    ui_element_set_hidden(name_box, true);
    let rec = lc_record_of(l);
    ui_inputbox_set_text(name_box, rd::<*const c_char>(l, LOBJ_NAME));
    ui_element_set_hidden(name_box, true);
    let item_box = g!(script_editor_door_lock_item_inputbox);
    ui_inputbox_set_text(item_box, at(rec, LC_NAME) as *const c_char);
    ui_element_set_visible(item_box, true);
    let value = g!(script_editor_door_lock_value_inputbox);
    let list = g!(script_editor_door_lock_item_listbox);
    if rd::<i32>(rec, LC_GOLD) != 0 {
        ui_checkbox_set_checked(g!(script_editor_door_lock_give_checkbox), true);
        ui_element_set_visible(list, true);
        ui_element_set_visible(value, true);
        let mut buf = [0 as c_char; 16];
        sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), rd::<i32>(rec, LC_GOLD));
        ui_inputbox_set_text(value, buf.as_ptr());
    } else {
        ui_checkbox_set_checked(g!(script_editor_door_lock_give_checkbox), false);
        ui_element_set_hidden(list, true);
        ui_element_set_hidden(value, true);
    }
}

// ---- The action lists --------------------------------------------------------------------------------------------

/// 0x4e4cf0 The selected character's script (cutscene or level, by the Cutscene Script button) into the action list;
/// append / insert are offered while there is room (200 scripts, 54 actions).
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_fill_action_list() {
    count(F_FILL_ACTION_LIST);
    let mut args = [0 as c_char; 0x104];
    let mut name = [0 as c_char; 0x104];
    let mut so: P = null_mut();
    wr::<P>(g!(script_editor_cur_action), 0, null_mut());
    let list = g!(script_editor_action_listbox);
    sh::ui_listbox_clear(list);
    if sel_object().is_null() {
        return;
    }
    let (objs, n) = if sh::ui_button_is_latched(g!(script_editor_cutscene_button)) {
        (g!(cutscene_script_objects), gi(g!(cutscene_script_object_count)))
    } else {
        (g!(script_objects), gi(g!(script_object_count)))
    };
    for i in 0..n.max(0) {
        let o = at(objs, i as usize * SO_SIZE);
        if rd::<i32>(o, SO_HANDLE) == rd::<i32>(sel_object(), CH_HANDLE) {
            so = o;
            break;
        }
    }
    wr::<P>(g!(script_editor_cur_script), 0, so);
    ui_element_set_hidden(g!(script_editor_delete_action_button), true);
    let append = g!(script_editor_append_action_button);
    let insert = g!(script_editor_insert_action_button);
    let room = if so.is_null() {
        gi(g!(script_object_count)) < MAX_SCRIPT_OBJECTS
    } else {
        rd::<i32>(so, SO_NUM_ACTIONS) < 54
    };
    if room {
        ui_element_set_visible(append, true);
        ui_element_set_visible(insert, true);
    } else {
        ui_element_set_hidden(append, true);
        ui_element_set_hidden(insert, true);
    }
    if so.is_null() {
        return;
    }
    let sb = g!(string_buffer) as *mut c_char;
    for i in 0..rd::<i32>(so, SO_NUM_ACTIONS) {
        sh::script_action_format(name.as_mut_ptr(), args.as_mut_ptr(), at(so, SO_ACTIONS + i as usize * SA_SIZE),
                                 sel_object());
        sprintf!(sb, c"%s %s".as_ptr(), name.as_ptr(), args.as_ptr());
        let e = add_entry(list, sb);
        wr::<i32>(e, LE_DATA, i);
        sh::ui_listbox_entry_set_font(e, font_small_v());
        let colors = if sh::ui_button_is_latched(g!(script_editor_cutscene_button)) {
            g!(script_editor_cutscene_entry_colors)
        } else {
            g!(script_editor_level_entry_colors)
        };
        wr::<P>(e, LE_COLORS, colors);
    }
    if gi(g!(script_editor_sel_action_index)) < rd::<i32>(so, SO_NUM_ACTIONS) {
        sh::ui_listbox_select_by_data(list, gi(g!(script_editor_sel_action_index)), true);
    }
}

/// One file list of the cutscene's folder into the action type list (data = its index).
unsafe fn list_cutscene_files(list: P, pattern: *const c_char) {
    let mut files = FileList { next: null_mut(), prev: null_mut() };
    let head = &mut files as *mut FileList as P;
    file_find_files(head, rd::<i32>(g!(the_cutscene), CS_PATH_ID), pattern, 5, null_mut());
    let mut i = 0;
    let mut node = files.next;
    while node != head {
        let e = add_entry(list, at(node, FF_NAME) as *const c_char);
        wr::<i32>(e, LE_DATA, i);
        i += 1;
        sh::ui_listbox_entry_set_font(e, font_small_v());
        node = rd::<P>(node, FF_NEXT);
    }
    free_file_list(&mut files);
}

/// The category 8 moves 1..30 of the selected character's char_info (data = the move id).
unsafe fn list_moves(list: P) {
    for i in 1..=30 {
        let m = charinfo_find_move(rd::<P>(sel_object(), CH_INFO), 8, i, true);
        if !m.is_null() {
            let e = add_entry(list, rd::<*const c_char>(m, MI_ANIM_FILE));
            wr::<i32>(e, LE_DATA, i);
            sh::ui_listbox_entry_set_font(e, font_small_v());
        }
    }
}

/// 0x4e62e0 Change for the selected action (a second press unlatches): navpoint and character arguments are picked in
/// the world (Change stays latched, the pick filter set), the rest from a list in the action window.
#[no_mangle]
pub unsafe extern "C" fn rs_editor_windows_fill_action_lists() {
    count(F_FILL_ACTION_LISTS);
    let change = g!(script_editor_change_button);
    if sh::ui_button_is_latched(change) {
        sh::ui_button_set_latched(change, false);
        return;
    }
    let script = rd::<P>(g!(script_editor_cur_script), 0);
    let cur = rd::<P>(g!(script_editor_cur_action), 0);
    let a = at(script, SO_ACTIONS + (rd::<i32>(cur, LE_DATA) as isize as usize).wrapping_mul(SA_SIZE));
    let list = g!(script_editor_action_type_listbox);
    let window = g!(script_editor_action_window);
    let ty = rd::<i32>(a, SA_TYPE);
    let start = |kind: i32| {
        wr::<i32>(g!(script_editor_action_list_kind), 0, kind);
        ui_element_set_enabled(window, true);
        sh::ui_listbox_clear(list);
    };
    match ty {
        // walk to, run to, move through, wait at, wander, wander for, trigger nav, teleport to, synch teleport
        0x00 | 0x01 | 0x02 | 0x03 | 0x04 | 0x05 | 0x12 | 0x14 | 0x18 => {
            sh::ui_button_set_latched(change, true);
            wr::<i32>(g!(script_editor_pick_filter), 0, 2);
            ui_gadget_set_focus(list);
            return;
        }
        // pass go, follow
        0x15 | 0x19 => {
            sh::ui_button_set_latched(change, true);
            wr::<i32>(g!(script_editor_pick_filter), 0, 1);
            ui_gadget_set_focus(list);
            return;
        }
        // do state: the locomotion anims the character has
        0x06 => {
            start(2);
            let names = g!(locomotion_anim_names) as *const *const c_char;
            for i in 0..NUM_LOCO_ANIMS {
                if rd::<i32>(sel_object(), CH_LOCO_ANIMS + i as usize * 4) >= 0 {
                    let e = add_entry(list, *names.add(i as usize));
                    wr::<i32>(e, LE_DATA, i);
                    sh::ui_listbox_entry_set_font(e, font_small_v());
                    if i == 0 {
                        sh::ui_listbox_select_entry(list, e, true);
                    }
                }
            }
            ui_gadget_set_focus(list);
            return;
        }
        // die: the 6 / 0x22 death move when there is one, else the category 8 moves
        0x0d => {
            start(9);
            let m = charinfo_find_move(rd::<P>(sel_object(), CH_INFO), 6, 0x22, true);
            if !m.is_null() {
                let e = add_entry(list, rd::<*const c_char>(m, MI_ANIM_FILE));
                wr::<i32>(e, LE_DATA, 0);
                sh::ui_listbox_entry_set_font(e, font_small_v());
                sh::ui_listbox_select_entry(list, e, true);
                ui_gadget_set_focus(list);
                return;
            }
            list_moves(list);
            ui_gadget_set_focus(list);
            return;
        }
        // play action
        0x07 => {
            start(3);
            list_moves(list);
            ui_gadget_set_focus(list);
            return;
        }
        // play .mvf, play effect
        0x08 => {
            start(4);
            list_cutscene_files(list, c"*.mvf".as_ptr());
        }
        0x09 => {
            start(5);
            list_cutscene_files(list, c"*.vfx".as_ptr());
        }
        // replace weapon, replace armour: the item types the character can use, sorted, "(none)" = -1
        0x1d | 0x1f => {
            start(10);
            sh::ui_listbox_set_sorted(list, true);
            let e = add_entry(list, c"(none)".as_ptr());
            wr::<i32>(e, LE_DATA, -1);
            sh::ui_listbox_entry_set_font(e, font_small_v());
            let n = gi(g!(num_item_types));
            let ty = rd::<i32>(a, SA_TYPE);
            if ty == 0x1d || ty == 0x1f {
                for i in 0..n.max(0) {
                    let t = at(g!(item_types), i as usize * IT_SIZE);
                    let ok = if ty == 0x1d {
                        rd::<i32>(t, IT_KIND) == 0 && character_species_can_use_type(sel_object(), t)
                    } else {
                        rd::<i32>(t, IT_KIND) == 1
                            && (rd::<i32>(t, IT_SLOT) == 6 || rd::<i32>(t, IT_SLOT) == 8)
                            && character_species_can_use_type(sel_object(), t)
                    };
                    if ok {
                        let e = add_entry(list, rd::<*const c_char>(t, IT_NAME));
                        wr::<i32>(e, LE_DATA, i);
                        sh::ui_listbox_entry_set_font(e, font_small_v());
                    }
                }
            }
            sh::ui_listbox_set_sorted(list, false);
            sh::ui_listbox_select_by_data(list, rd::<i32>(a, SA_ARG0C), true);
        }
        _ => {}
    }
    ui_gadget_set_focus(list);
}

