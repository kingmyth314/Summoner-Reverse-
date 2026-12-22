//! game/unnamed_ai_groups_0x492b00.cpp's start-up objects (group ai, RUST_DATA_AI_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/ai/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_party_controller_check: ConsoleCommand;
    #[link_name = "_Z26cmd_party_controller_checkv"]
    fn cmd_party_controller_check();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_ai_groups() {
    console_command(&raw mut ccmd_party_controller_check, c"party_controller_check", c"Toggles Party_controller_check", cmd_party_controller_check);
}
