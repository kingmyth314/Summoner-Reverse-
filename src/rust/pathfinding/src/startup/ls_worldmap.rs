//! game/level_script_worldmap.cpp's start-up objects (group levels, RUST_DATA_LEVELS_HAND; data_b, round 13, 2026-12-21): 2 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/levels/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_iw: ConsoleCommand;
    static mut ccmd_random_encounters: ConsoleCommand;
    #[link_name = "rs_ls_world_cmd_iw"]
    fn cmd_iw();
    #[link_name = "rs_ls_world_cmd_random_encounters"]
    fn cmd_random_encounters();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_ls_worldmap() {
    console_command(&raw mut ccmd_iw, c"iw", c"reinits worldmap", cmd_iw);
    console_command(&raw mut ccmd_random_encounters, c"random_encounters", c"Toggles Random_encounters_enabled", cmd_random_encounters);
}
