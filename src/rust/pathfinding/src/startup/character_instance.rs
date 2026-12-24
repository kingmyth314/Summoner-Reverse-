//! vsdk/character_instance.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_high_lod: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_high_lod"]
    fn cmd_high_lod();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_character_instance() {
    console_command(&raw mut ccmd_high_lod, c"high_lod", c"Toggles High_lod", cmd_high_lod);
}
