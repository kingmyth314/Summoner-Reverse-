//! game/unnamed_luminar_0x4c8d10.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_stage: ConsoleCommand;
    #[link_name = "rs_late_bosses_cmd_stage"]
    fn cmd_stage();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_luminar() {
    console_command(&raw mut ccmd_stage, c"stage", c"Set Luminar's current combat stage", cmd_stage);
}
