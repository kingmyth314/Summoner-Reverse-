//! vsdk/gr.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): four console commands (the 30 gr::Mode objects are constant start values in data/first/hand_vsdk_gr.rs), in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_level_fog: ConsoleCommand;
    static mut ccmd_alpha_fog: ConsoleCommand;
    static mut ccmd_gr_show_stats: ConsoleCommand;
    static mut ccmd_antialiasing: ConsoleCommand;
    static mut ccmd_antialiasing_help: [c_char; 8];
    #[link_name = "rs_gr2d_cmd_level_fog"]
    fn cmd_level_fog();
    #[link_name = "rs_gr2d_cmd_alpha_fog"]
    fn cmd_alpha_fog();
    #[link_name = "rs_gr2d_cmd_gr_show_stats"]
    fn cmd_gr_show_stats();
    #[link_name = "rs_gr2d_cmd_antialiasing"]
    fn cmd_antialiasing();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_gr() {
    console_command(&raw mut ccmd_level_fog, c"level_fog", c"Sets Gr_level_fog_multiplier", cmd_level_fog);
    console_command(&raw mut ccmd_alpha_fog, c"alpha_fog", c"Sets Gr_alpha_fog_ratio", cmd_alpha_fog);
    console_command(&raw mut ccmd_gr_show_stats, c"gr_show_stats", c"Toggles Gr_show_stats", cmd_gr_show_stats);
    startup_c_console_command(&raw mut ccmd_antialiasing as *mut c_void, c"antialiasing".as_ptr(), &raw const ccmd_antialiasing_help as *const c_char, cmd_antialiasing);
}
