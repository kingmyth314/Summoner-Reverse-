//! game/unnamed_states_0x431870.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): the load screen's window and gadgets and one console command, in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut loadgame_window: UiWindow;
    static mut loadgame_window_unused: UiWindow;
    static mut loadgame_level_listbox: UiListbox;
    static mut loadgame_save_listbox: UiListbox;
    static mut loadgame_title_static: UiStatic;
    static mut loadgame_load_button: UiButton;
    static mut loadgame_cancel_button: UiButton;
    static mut ccmd_us_open_demo: ConsoleCommand;
    #[link_name = "rs_visibility_states_cmd_us_open_demo"]
    fn cmd_us_open_demo();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_loadgame_states() {
    startup_c_ui_window(&raw mut loadgame_window as *mut c_void);
    startup_c_ui_window(&raw mut loadgame_window_unused as *mut c_void);
    startup_c_ui_listbox(&raw mut loadgame_level_listbox as *mut c_void);
    startup_c_ui_listbox(&raw mut loadgame_save_listbox as *mut c_void);
    startup_c_ui_static(&raw mut loadgame_title_static as *mut c_void);
    startup_c_ui_button(&raw mut loadgame_load_button as *mut c_void);
    startup_c_ui_button(&raw mut loadgame_cancel_button as *mut c_void);
    console_command(&raw mut ccmd_us_open_demo, c"us_open_demo", c"Toggles US_open_demo", cmd_us_open_demo);
}
