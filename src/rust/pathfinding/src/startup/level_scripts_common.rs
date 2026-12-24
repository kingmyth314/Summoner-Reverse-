//! game/level_scripts_common.cpp's start-up objects (group levels, RUST_DATA_LEVELS_HAND; data_b, round 13, 2026-12-21): 4 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/levels/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_dont_load_fx: ConsoleCommand;
    static mut ccmd_do_frame_callback: ConsoleCommand;
    static mut ccmd_eax_save_props: ConsoleCommand;
    static mut ccmd_No_cutscenes: ConsoleCommand;
    #[link_name = "rs_ls_common_cmd_dont_load_fx"]
    fn cmd_dont_load_fx();
    #[link_name = "rs_ls_common_cmd_do_frame_callback"]
    fn cmd_do_frame_callback();
    #[link_name = "rs_ls_common_cmd_eax_save_props"]
    fn cmd_eax_save_props();
    #[link_name = "rs_ls_common_cmd_No_cutscenes"]
    fn cmd_No_cutscenes();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_level_scripts_common() {
    console_command(&raw mut ccmd_dont_load_fx, c"dont_load_fx", c"Toggles Dont_load_fx", cmd_dont_load_fx);
    console_command(&raw mut ccmd_do_frame_callback, c"do_frame_callback", c"Toggles Do_frame_callback", cmd_do_frame_callback);
    console_command(&raw mut ccmd_eax_save_props, c"eax_save_props", c"Saves the EAX properties to disk", cmd_eax_save_props);
    console_command(&raw mut ccmd_No_cutscenes, c"No_cutscenes", c"Toggles No_cutscenes", cmd_No_cutscenes);
}
