//! game/unnamed_tiger_0x499e50.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 4 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_tiger_stage: ConsoleCommand;
    static mut ccmd_tiger_unlink: ConsoleCommand;
    static mut ccmd_tiger_combat: ConsoleCommand;
    static mut ccmd_tiger_solo: ConsoleCommand;
    #[link_name = "_Z15cmd_tiger_stagev"]
    fn cmd_tiger_stage();
    #[link_name = "_Z16cmd_tiger_unlinkv"]
    fn cmd_tiger_unlink();
    #[link_name = "_Z16cmd_tiger_combatv"]
    fn cmd_tiger_combat();
    #[link_name = "_Z14cmd_tiger_solov"]
    fn cmd_tiger_solo();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_tiger() {
    console_command(&raw mut ccmd_tiger_stage, c"tiger_stage", c"Set Tiger rider's current combat stage", cmd_tiger_stage);
    console_command(&raw mut ccmd_tiger_unlink, c"tiger_unlink", c"Unlinks tiger to mount", cmd_tiger_unlink);
    console_command(&raw mut ccmd_tiger_combat, c"tiger_combat", c"Sets tiger in combat state", cmd_tiger_combat);
    console_command(&raw mut ccmd_tiger_solo, c"tiger_solo", c"Set tiger without horse\n", cmd_tiger_solo);
}
