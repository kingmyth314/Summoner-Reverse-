//! game/unnamed_titus_0x4c20e0.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 2 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_titus_stage: ConsoleCommand;
    static mut ccmd_titus_combat: ConsoleCommand;
    #[link_name = "rs_late_bosses_cmd_titus_stage"]
    fn cmd_titus_stage();
    #[link_name = "rs_late_bosses_cmd_titus_combat"]
    fn cmd_titus_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_titus() {
    console_command(&raw mut ccmd_titus_stage, c"titus_stage", c"Set Titus's current combat stage", cmd_titus_stage);
    console_command(&raw mut ccmd_titus_combat, c"titus_combat", c"Sets titus in combat state", cmd_titus_combat);
}
