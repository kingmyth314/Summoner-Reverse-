//! game/unnamed_phoenix_0x497ac0.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 4 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_phoenix_stage: ConsoleCommand;
    static mut ccmd_phoenix_unlink: ConsoleCommand;
    static mut ccmd_phoenix_solo: ConsoleCommand;
    static mut ccmd_phoenix_combat: ConsoleCommand;
    #[link_name = "_Z17cmd_phoenix_stagev"]
    fn cmd_phoenix_stage();
    #[link_name = "_Z18cmd_phoenix_unlinkv"]
    fn cmd_phoenix_unlink();
    #[link_name = "_Z16cmd_phoenix_solov"]
    fn cmd_phoenix_solo();
    #[link_name = "_Z18cmd_phoenix_combatv"]
    fn cmd_phoenix_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_phoenix() {
    console_command(&raw mut ccmd_phoenix_stage, c"phoenix_stage", c"Set phoenix rider's current combat stage", cmd_phoenix_stage);
    console_command(&raw mut ccmd_phoenix_unlink, c"phoenix_unlink", c"Unlinks phoenix to mount", cmd_phoenix_unlink);
    console_command(&raw mut ccmd_phoenix_solo, c"phoenix_solo", c"Set phoenix without horse\n", cmd_phoenix_solo);
    console_command(&raw mut ccmd_phoenix_combat, c"phoenix_combat", c"Sets phoenix rider in combat state", cmd_phoenix_combat);
}
