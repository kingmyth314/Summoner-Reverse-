//! game/unnamed_script_editor_0x4de0b0.cpp's start-up objects (Sum.exe static_initializers entries 374-473): the action defaults
//! table, the status timer, the editor's 125 windows and gadgets, the string allocation pool and two console commands, in the
//! unit's definition order (the order clang's initialiser of the unit runs them, read from its object file on 2026-12-21).
//! Each gadget is built by its own C++ constructor (modern/rust_startup.cpp), so its virtual table stays the C++'s; a radio
//! button's is the implicit one (the check box's, then its own virtual table). The editor's windows are in no list until
//! script_editor_create_ui calls their init. Exit: no destructor is registered (src/rust/notes/startup.md, section 4).
//! Not original code.
use super::*;

/// One action type's defaults (script_action_defaults, 12 bytes).
#[repr(C)]
pub struct ScriptActionDefaults {
    arg0c: i32,
    arg10: i32,
    flag14: bool,
    needs_nav: bool,
    has_params: bool,
    _pad: u8,
}
const _: () = assert!(core::mem::size_of::<ScriptActionDefaults>() == 0xc);

extern "C" {
    static mut script_action_default_table: [ScriptActionDefaults; 33];
    static mut script_editor_status_timer: i32;
    static mut script_editor_window: UiWindow;
    static mut script_editor_pause_button: UiButton;
    static mut script_editor_cutscene_button: UiButton;
    static mut script_editor_prev_button: UiButton;
    static mut script_editor_next_button: UiButton;
    static mut script_editor_pos_button: UiButton;
    static mut script_editor_ori_button: UiButton;
    static mut script_editor_y_button: UiButton;
    static mut script_editor_mode_button: UiButton;
    static mut script_editor_new_button: UiButton;
    static mut script_editor_delete_button: UiButton;
    static mut script_editor_name_inputbox: UiInputbox;
    static mut script_editor_selection_panel: UiContainer;
    static mut script_editor_action_listbox: UiListbox;
    static mut script_editor_append_action_button: UiButton;
    static mut script_editor_insert_action_button: UiButton;
    static mut script_editor_delete_action_button: UiButton;
    static mut script_editor_action_up_button: UiButton;
    static mut script_editor_action_down_button: UiButton;
    static mut script_editor_change_button: UiButton;
    static mut script_editor_edit_button: UiButton;
    static mut script_editor_new_window: UiWindow;
    static mut script_editor_new_listbox: UiListbox;
    static mut script_editor_new_ok_button: UiButton;
    static mut script_editor_new_cancel_button: UiButton;
    static mut script_editor_action_window: UiWindow;
    static mut script_editor_action_type_listbox: UiListbox;
    static mut script_editor_action_ok_button: UiButton;
    static mut script_editor_action_cancel_button: UiButton;
    static mut script_editor_save_button: UiButton;
    static mut script_editor_load_button: UiButton;
    static mut script_editor_time_back_button: UiButton;
    static mut script_editor_save_window: UiWindow;
    static mut script_editor_save_name_label: UiStatic;
    static mut script_editor_save_filename_label: UiStatic;
    static mut script_editor_save_name_inputbox: UiInputbox;
    static mut script_editor_save_filename_inputbox: UiInputbox;
    static mut script_editor_save_kind_container: UiContainer;
    static mut script_editor_save_level_radio: UiCheckbox;
    static mut script_editor_save_cutscene_radio: UiCheckbox;
    static mut script_editor_save_ok_button: UiButton;
    static mut script_editor_save_cancel_button: UiButton;
    static mut script_editor_load_window: UiWindow;
    static mut script_editor_load_name_inputbox: UiInputbox;
    static mut script_editor_load_listbox: UiListbox;
    static mut script_editor_load_kind_container: UiContainer;
    static mut script_editor_load_level_radio: UiCheckbox;
    static mut script_editor_load_cutscene_radio: UiCheckbox;
    static mut script_editor_load_ok_button: UiButton;
    static mut script_editor_load_cancel_button: UiButton;
    static mut script_editor_ambient_window: UiWindow;
    static mut script_editor_ambient_name_inputbox: UiInputbox;
    static mut script_editor_ambient_listbox: UiListbox;
    static mut script_editor_ambient_min_range_label: UiStatic;
    static mut script_editor_ambient_volume_label: UiStatic;
    static mut script_editor_ambient_rolloff_label: UiStatic;
    static mut script_editor_ambient_loop_delay_label: UiStatic;
    static mut script_editor_ambient_min_range_inputbox: UiInputbox;
    static mut script_editor_ambient_volume_inputbox: UiInputbox;
    static mut script_editor_ambient_rolloff_inputbox: UiInputbox;
    static mut script_editor_ambient_loop_delay_inputbox: UiInputbox;
    static mut script_editor_ambient_ok_button: UiButton;
    static mut script_editor_ambient_cancel_button: UiButton;
    static mut script_editor_choice_window: UiWindow;
    static mut script_editor_choice_ok_button: UiButton;
    static mut script_editor_choice_cancel_button: UiButton;
    static mut script_editor_choice_listbox: UiListbox;
    static mut script_editor_door_window: UiWindow;
    static mut script_editor_door_sound_container: UiContainer;
    static mut script_editor_door_opening_radio: UiCheckbox;
    static mut script_editor_door_closing_radio: UiCheckbox;
    static mut script_editor_door_locked_checkbox: UiCheckbox;
    static mut script_editor_door_skill_label: UiStatic;
    static mut script_editor_door_percent_label: UiStatic;
    static mut script_editor_door_min_range_label: UiStatic;
    static mut script_editor_door_volume_label: UiStatic;
    static mut script_editor_door_rolloff_label: UiStatic;
    static mut script_editor_door_sound_inputbox: UiInputbox;
    static mut script_editor_door_skill_inputbox: UiInputbox;
    static mut script_editor_door_key_inputbox: UiInputbox;
    static mut script_editor_door_open_min_range_inputbox: UiInputbox;
    static mut script_editor_door_open_volume_inputbox: UiInputbox;
    static mut script_editor_door_open_rolloff_inputbox: UiInputbox;
    static mut script_editor_door_close_min_range_inputbox: UiInputbox;
    static mut script_editor_door_close_volume_inputbox: UiInputbox;
    static mut script_editor_door_close_rolloff_inputbox: UiInputbox;
    static mut script_editor_door_open_sound_listbox: UiListbox;
    static mut script_editor_door_close_sound_listbox: UiListbox;
    static mut script_editor_door_key_listbox: UiListbox;
    static mut script_editor_door_ok_button: UiButton;
    static mut script_editor_door_cancel_button: UiButton;
    static mut script_editor_door_lock_window: UiWindow;
    static mut script_editor_door_lock_name_inputbox: UiInputbox;
    static mut script_editor_door_lock_item_inputbox: UiInputbox;
    static mut script_editor_door_lock_give_checkbox: UiCheckbox;
    static mut script_editor_door_lock_ok_button: UiButton;
    static mut script_editor_door_lock_remove_button: UiButton;
    static mut script_editor_door_lock_unused_button: UiButton;
    static mut script_editor_door_lock_item_listbox: UiListbox;
    static mut script_editor_door_lock_value_inputbox: UiInputbox;
    static mut script_editor_creature_window: UiWindow;
    static mut script_editor_creature_team_label: UiStatic;
    static mut script_editor_creature_level_label: UiStatic;
    static mut script_editor_creature_info_label: UiStatic;
    static mut script_editor_creature_team_container: UiContainer;
    static mut script_editor_creature_friendly_radio: UiCheckbox;
    static mut script_editor_creature_neutral_radio: UiCheckbox;
    static mut script_editor_creature_hostile_radio: UiCheckbox;
    static mut script_editor_creature_evil_radio: UiCheckbox;
    static mut script_editor_creature_level_inputbox: UiInputbox;
    static mut script_editor_creature_ok_button: UiButton;
    static mut script_editor_creature_cancel_button: UiButton;
    static mut script_editor_level_item_window: UiWindow;
    static mut script_editor_level_item_name_inputbox: UiInputbox;
    static mut script_editor_level_item_count_inputbox: UiInputbox;
    static mut script_editor_level_item_listbox: UiListbox;
    static mut script_editor_level_item_count_label: UiStatic;
    static mut script_editor_level_item_ok_button: UiButton;
    static mut script_editor_level_item_cancel_button: UiButton;
    static mut script_editor_params_window: UiWindow;
    static mut script_editor_params_title: UiStatic;
    static mut script_editor_param_labels: [UiStatic; 5];
    static mut script_editor_param_inputboxes: [UiInputbox; 5];
    static mut script_editor_params_ok_button: UiButton;
    static mut script_editor_params_cancel_button: UiButton;
    static mut script_editor_alloc_pool: NoRlsAllocPool;
    static mut ccmd_remove_nav: ConsoleCommand;
    static mut ccmd_render_s3d_navpoints: ConsoleCommand;
    #[link_name = "_Z14cmd_remove_navv"]
    fn cmd_remove_nav();
    #[link_name = "_Z24cmd_render_s3d_navpointsv"]
    fn cmd_render_s3d_navpoints();
}

/// script_action_defaults(arg0c, arg10, flag14, needs_nav, has_params) of the 33 action types (script_action_names order).
#[rustfmt::skip]
const DEFAULTS: [(i32, i32, bool, bool, bool); 33] = [
    (0, 0, false, true, false), // walk to
    (0, 0, false, true, false), // run to
    (0, 0, false, true, false), // move through
    (0, 0, false, true, false), // wait at
    (50, 0, true, true, false), // wander
    (50, 10, true, true, false), // wander for
    (0, 0, false, false, false), // do state
    (0, 0, false, false, true), // play action
    (-1, 0, false, false, false), // play .mvf
    (0, 0, false, false, true), // play effect
    (1, 0, false, false, false), // turn hostile
    (0, 0, false, false, false), // wait for go
    (5, 0, false, false, true), // say
    (0, 0, false, false, true), // die
    (1, 0, false, false, false), // label
    (1, 0, false, false, false), // goto
    (1, 0, false, false, false), // no block
    (5, 0, false, false, false), // trigger
    (1, 0, false, true, false), // trigger nav
    (0, 0, false, false, false), // trigger visit
    (0, 0, false, true, false), // teleport to
    (0, 0, false, false, true), // pass go
    (0, 0, false, false, false), // show/hide
    (1, 0, false, false, false), // synch
    (0, 0, false, true, false), // synch teleport
    (-1, 0, false, false, true), // follow
    (1, 0, false, false, false), // combat mode
    (0, 0, false, false, false), // mount anim
    (0, 0, false, false, false), // dismount anim
    (-1, 0, false, false, true), // replace weapon
    (0, 0, false, false, false), // guard spline
    (-1, 0, false, false, false), // replace armor
    (1, 0, false, false, false), // one hand
];

#[no_mangle]
pub unsafe extern "C" fn rs_startup_script_editor() {
    // The two constant start values: stored here only while the C++ holds the bytes (RUST_INIT_SCRIPT_EDITOR alone). With the group's
    // HAND on they are the Rust statics' start values (data/editor/hand_game_unnamed_script_editor_0x4de0b0.rs), so a wrong one shows.
    if !cfg!(feature = "data_editor_hand") {
        let t = &raw mut script_action_default_table as *mut ScriptActionDefaults;
        for (i, d) in DEFAULTS.iter().enumerate() {
            let e = t.add(i);
            (*e).arg0c = d.0;
            (*e).arg10 = d.1;
            (*e).flag14 = d.2;
            (*e).needs_nav = d.3;
            (*e).has_params = d.4;
        }
        script_editor_status_timer = -1; // RealtimeTimer::RealtimeTimer
    }
    ui_window(&raw mut script_editor_window as *mut c_void);
    ui_button(&raw mut script_editor_pause_button as *mut c_void);
    ui_button(&raw mut script_editor_cutscene_button as *mut c_void);
    ui_button(&raw mut script_editor_prev_button as *mut c_void);
    ui_button(&raw mut script_editor_next_button as *mut c_void);
    ui_button(&raw mut script_editor_pos_button as *mut c_void);
    ui_button(&raw mut script_editor_ori_button as *mut c_void);
    ui_button(&raw mut script_editor_y_button as *mut c_void);
    ui_button(&raw mut script_editor_mode_button as *mut c_void);
    ui_button(&raw mut script_editor_new_button as *mut c_void);
    ui_button(&raw mut script_editor_delete_button as *mut c_void);
    ui_inputbox(&raw mut script_editor_name_inputbox as *mut c_void);
    ui_container(&raw mut script_editor_selection_panel as *mut c_void);
    ui_listbox(&raw mut script_editor_action_listbox as *mut c_void);
    ui_button(&raw mut script_editor_append_action_button as *mut c_void);
    ui_button(&raw mut script_editor_insert_action_button as *mut c_void);
    ui_button(&raw mut script_editor_delete_action_button as *mut c_void);
    ui_button(&raw mut script_editor_action_up_button as *mut c_void);
    ui_button(&raw mut script_editor_action_down_button as *mut c_void);
    ui_button(&raw mut script_editor_change_button as *mut c_void);
    ui_button(&raw mut script_editor_edit_button as *mut c_void);
    ui_window(&raw mut script_editor_new_window as *mut c_void);
    ui_listbox(&raw mut script_editor_new_listbox as *mut c_void);
    ui_button(&raw mut script_editor_new_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_new_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_action_window as *mut c_void);
    ui_listbox(&raw mut script_editor_action_type_listbox as *mut c_void);
    ui_button(&raw mut script_editor_action_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_action_cancel_button as *mut c_void);
    ui_button(&raw mut script_editor_save_button as *mut c_void);
    ui_button(&raw mut script_editor_load_button as *mut c_void);
    ui_button(&raw mut script_editor_time_back_button as *mut c_void);
    ui_window(&raw mut script_editor_save_window as *mut c_void);
    ui_static(&raw mut script_editor_save_name_label as *mut c_void);
    ui_static(&raw mut script_editor_save_filename_label as *mut c_void);
    ui_inputbox(&raw mut script_editor_save_name_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_save_filename_inputbox as *mut c_void);
    ui_container(&raw mut script_editor_save_kind_container as *mut c_void);
    ui_radio_button(&raw mut script_editor_save_level_radio as *mut c_void);
    ui_radio_button(&raw mut script_editor_save_cutscene_radio as *mut c_void);
    ui_button(&raw mut script_editor_save_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_save_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_load_window as *mut c_void);
    ui_inputbox(&raw mut script_editor_load_name_inputbox as *mut c_void);
    ui_listbox(&raw mut script_editor_load_listbox as *mut c_void);
    ui_container(&raw mut script_editor_load_kind_container as *mut c_void);
    ui_radio_button(&raw mut script_editor_load_level_radio as *mut c_void);
    ui_radio_button(&raw mut script_editor_load_cutscene_radio as *mut c_void);
    ui_button(&raw mut script_editor_load_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_load_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_ambient_window as *mut c_void);
    ui_inputbox(&raw mut script_editor_ambient_name_inputbox as *mut c_void);
    ui_listbox(&raw mut script_editor_ambient_listbox as *mut c_void);
    ui_static(&raw mut script_editor_ambient_min_range_label as *mut c_void);
    ui_static(&raw mut script_editor_ambient_volume_label as *mut c_void);
    ui_static(&raw mut script_editor_ambient_rolloff_label as *mut c_void);
    ui_static(&raw mut script_editor_ambient_loop_delay_label as *mut c_void);
    ui_inputbox(&raw mut script_editor_ambient_min_range_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_ambient_volume_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_ambient_rolloff_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_ambient_loop_delay_inputbox as *mut c_void);
    ui_button(&raw mut script_editor_ambient_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_ambient_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_choice_window as *mut c_void);
    ui_button(&raw mut script_editor_choice_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_choice_cancel_button as *mut c_void);
    ui_listbox(&raw mut script_editor_choice_listbox as *mut c_void);
    ui_window(&raw mut script_editor_door_window as *mut c_void);
    ui_container(&raw mut script_editor_door_sound_container as *mut c_void);
    ui_radio_button(&raw mut script_editor_door_opening_radio as *mut c_void);
    ui_radio_button(&raw mut script_editor_door_closing_radio as *mut c_void);
    ui_checkbox(&raw mut script_editor_door_locked_checkbox as *mut c_void);
    ui_static(&raw mut script_editor_door_skill_label as *mut c_void);
    ui_static(&raw mut script_editor_door_percent_label as *mut c_void);
    ui_static(&raw mut script_editor_door_min_range_label as *mut c_void);
    ui_static(&raw mut script_editor_door_volume_label as *mut c_void);
    ui_static(&raw mut script_editor_door_rolloff_label as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_sound_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_skill_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_key_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_open_min_range_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_open_volume_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_open_rolloff_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_close_min_range_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_close_volume_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_close_rolloff_inputbox as *mut c_void);
    ui_listbox(&raw mut script_editor_door_open_sound_listbox as *mut c_void);
    ui_listbox(&raw mut script_editor_door_close_sound_listbox as *mut c_void);
    ui_listbox(&raw mut script_editor_door_key_listbox as *mut c_void);
    ui_button(&raw mut script_editor_door_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_door_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_door_lock_window as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_lock_name_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_lock_item_inputbox as *mut c_void);
    ui_checkbox(&raw mut script_editor_door_lock_give_checkbox as *mut c_void);
    ui_button(&raw mut script_editor_door_lock_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_door_lock_remove_button as *mut c_void);
    ui_button(&raw mut script_editor_door_lock_unused_button as *mut c_void);
    ui_listbox(&raw mut script_editor_door_lock_item_listbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_door_lock_value_inputbox as *mut c_void);
    ui_window(&raw mut script_editor_creature_window as *mut c_void);
    ui_static(&raw mut script_editor_creature_team_label as *mut c_void);
    ui_static(&raw mut script_editor_creature_level_label as *mut c_void);
    ui_static(&raw mut script_editor_creature_info_label as *mut c_void);
    ui_container(&raw mut script_editor_creature_team_container as *mut c_void);
    ui_radio_button(&raw mut script_editor_creature_friendly_radio as *mut c_void);
    ui_radio_button(&raw mut script_editor_creature_neutral_radio as *mut c_void);
    ui_radio_button(&raw mut script_editor_creature_hostile_radio as *mut c_void);
    ui_radio_button(&raw mut script_editor_creature_evil_radio as *mut c_void);
    ui_inputbox(&raw mut script_editor_creature_level_inputbox as *mut c_void);
    ui_button(&raw mut script_editor_creature_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_creature_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_level_item_window as *mut c_void);
    ui_inputbox(&raw mut script_editor_level_item_name_inputbox as *mut c_void);
    ui_inputbox(&raw mut script_editor_level_item_count_inputbox as *mut c_void);
    ui_listbox(&raw mut script_editor_level_item_listbox as *mut c_void);
    ui_static(&raw mut script_editor_level_item_count_label as *mut c_void);
    ui_button(&raw mut script_editor_level_item_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_level_item_cancel_button as *mut c_void);
    ui_window(&raw mut script_editor_params_window as *mut c_void);
    ui_static(&raw mut script_editor_params_title as *mut c_void);
    for i in 0..5 {
        ui_static((&raw mut script_editor_param_labels as *mut UiStatic).add(i) as *mut c_void);
    }
    for i in 0..5 {
        ui_inputbox((&raw mut script_editor_param_inputboxes as *mut UiInputbox).add(i) as *mut c_void);
    }
    ui_button(&raw mut script_editor_params_ok_button as *mut c_void);
    ui_button(&raw mut script_editor_params_cancel_button as *mut c_void);
    norlsallocpool(&raw mut script_editor_alloc_pool as *mut c_void);
    console_command(&raw mut ccmd_remove_nav, c"remove_nav", c"Remove redundant $npc navpoints", cmd_remove_nav);
    console_command(&raw mut ccmd_render_s3d_navpoints, c"render_s3d_navpoints", c"Toggles Render_s3d_navpoints", cmd_render_s3d_navpoints);
}
