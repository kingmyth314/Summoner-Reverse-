//! game/unnamed_ai_move_0x4b1410.cpp's start-up objects (group ai, RUST_DATA_AI_HAND; data_b, round 13, 2026-12-21): 2 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/ai/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_Turn_anims: ConsoleCommand;
    static mut ccmd_turn_scaler: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_Turn_anims"]
    fn cmd_Turn_anims();
    #[link_name = "rs_console_saves_cmd_turn_scaler"]
    fn cmd_turn_scaler();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_ai_move() {
    console_command(&raw mut ccmd_Turn_anims, c"Turn_anims", c"Toggles Use_turn_anims", cmd_Turn_anims);
    console_command(&raw mut ccmd_turn_scaler, c"turn_scaler", c"Set the turn scaler", cmd_turn_scaler);
}
