//! game/unnamed_worldmap_automap_0x42f1e0.cpp's start-up objects (group levels, RUST_DATA_LEVELS_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/levels/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_save_map_labels: ConsoleCommand;
    #[link_name = "rs_automap_cmd_save_map_labels"]
    fn cmd_save_map_labels();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_worldmap_automap() {
    console_command(&raw mut ccmd_save_map_labels, c"save_map_labels", c"Save automap labels for this level/script", cmd_save_map_labels);
}
