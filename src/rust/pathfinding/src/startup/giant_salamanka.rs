//! game/unnamed_giant_salamanka_0x4c8030.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 2 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_gs_stage: ConsoleCommand;
    static mut ccmd_gsal_combat: ConsoleCommand;
    #[link_name = "_Z12cmd_gs_stagev"]
    fn cmd_gs_stage();
    #[link_name = "_Z15cmd_gsal_combatv"]
    fn cmd_gsal_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_giant_salamanka() {
    console_command(&raw mut ccmd_gs_stage, c"gs_stage", c"Set Giant salamanka's current combat stage", cmd_gs_stage);
    console_command(&raw mut ccmd_gsal_combat, c"gsal_combat", c"Sets gsal in combat state", cmd_gsal_combat);
}
