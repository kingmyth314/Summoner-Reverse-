//! game/ai.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): seven console commands, in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_ai_frame_update_rate: ConsoleCommand;
    static mut ccmd_slowdown_scaler: ConsoleCommand;
    static mut ccmd_attack_point: ConsoleCommand;
    static mut ccmd_offense_point: ConsoleCommand;
    static mut ccmd_ai_state: ConsoleCommand;
    static mut ccmd_pause_ai: ConsoleCommand;
    static mut ccmd_ai_wander: ConsoleCommand;
    #[link_name = "_Z24cmd_ai_frame_update_ratev"]
    fn cmd_ai_frame_update_rate();
    #[link_name = "_Z19cmd_slowdown_scalerv"]
    fn cmd_slowdown_scaler();
    #[link_name = "_Z16cmd_attack_pointv"]
    fn cmd_attack_point();
    #[link_name = "_Z17cmd_offense_pointv"]
    fn cmd_offense_point();
    #[link_name = "_Z12cmd_ai_statev"]
    fn cmd_ai_state();
    #[link_name = "_Z12cmd_pause_aiv"]
    fn cmd_pause_ai();
    #[link_name = "_Z13cmd_ai_wanderv"]
    fn cmd_ai_wander();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_ai() {
    console_command(&raw mut ccmd_ai_frame_update_rate, c"ai_frame_update_rate", c"Set the rate at which AI is updated in frames for offscreen creatures", cmd_ai_frame_update_rate);
    console_command(&raw mut ccmd_slowdown_scaler, c"slowdown_scaler", c"Set the slowdown scaler", cmd_slowdown_scaler);
    console_command(&raw mut ccmd_attack_point, c"attack_point", c"attack point", cmd_attack_point);
    console_command(&raw mut ccmd_offense_point, c"offense_point", c"offense point", cmd_offense_point);
    console_command(&raw mut ccmd_ai_state, c"ai_state", c"Change the AI state of the study object", cmd_ai_state);
    console_command(&raw mut ccmd_pause_ai, c"pause_ai", c"Toggles Ai_paused", cmd_pause_ai);
    console_command(&raw mut ccmd_ai_wander, c"ai_wander", c"Toggles Ai_path_wandering_enabled", cmd_ai_wander);
}
