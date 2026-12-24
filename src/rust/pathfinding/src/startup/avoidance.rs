//! game/unnamed_avoidance_0x4a6710.cpp's start-up objects (group ai, RUST_DATA_AI_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/ai/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_avoidance: ConsoleCommand;
    #[link_name = "rs_avoidance_cmd_avoidance"]
    fn cmd_avoidance();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_avoidance() {
    console_command(&raw mut ccmd_avoidance, c"avoidance", c"Sets avoidance area parameters", cmd_avoidance);
}
