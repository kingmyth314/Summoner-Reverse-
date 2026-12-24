//! game/unnamed_evil_urath_0x4c4170.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_urath_combat: ConsoleCommand;
    #[link_name = "rs_late_bosses_cmd_urath_combat"]
    fn cmd_urath_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_evil_urath() {
    console_command(&raw mut ccmd_urath_combat, c"urath_combat", c"Sets urath in combat state", cmd_urath_combat);
}
