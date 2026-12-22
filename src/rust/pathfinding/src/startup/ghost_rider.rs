//! game/unnamed_ghost_rider_0x4b9e70.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 4 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_ghost_stage: ConsoleCommand;
    static mut ccmd_ghost_unlink: ConsoleCommand;
    static mut ccmd_ghost_combat: ConsoleCommand;
    static mut ccmd_ghost_solo: ConsoleCommand;
    #[link_name = "_Z15cmd_ghost_stagev"]
    fn cmd_ghost_stage();
    #[link_name = "_Z16cmd_ghost_unlinkv"]
    fn cmd_ghost_unlink();
    #[link_name = "_Z16cmd_ghost_combatv"]
    fn cmd_ghost_combat();
    #[link_name = "_Z14cmd_ghost_solov"]
    fn cmd_ghost_solo();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_ghost_rider() {
    console_command(&raw mut ccmd_ghost_stage, c"ghost_stage", c"Set Ghost rider's current combat stage", cmd_ghost_stage);
    console_command(&raw mut ccmd_ghost_unlink, c"ghost_unlink", c"Unlinks ghost from mount", cmd_ghost_unlink);
    console_command(&raw mut ccmd_ghost_combat, c"ghost_combat", c"Puts ghost rider in combat state", cmd_ghost_combat);
    console_command(&raw mut ccmd_ghost_solo, c"ghost_solo", c"Set ghost without horse\n", cmd_ghost_solo);
}
