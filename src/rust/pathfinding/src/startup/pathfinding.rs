//! game/pathfinding.cpp's start-up objects (group ai, RUST_DATA_AI_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/ai/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_precalc_vis_method: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_precalc_vis_method"]
    fn cmd_precalc_vis_method();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_pathfinding() {
    console_command(&raw mut ccmd_precalc_vis_method, c"precalc_vis_method", c"Toggles Precalc_vis_method", cmd_precalc_vis_method);
}
