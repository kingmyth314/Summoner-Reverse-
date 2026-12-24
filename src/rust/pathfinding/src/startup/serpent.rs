//! game/unnamed_serpent_0x495290.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 4 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_serpent_stage: ConsoleCommand;
    static mut ccmd_serpent_unlink: ConsoleCommand;
    static mut ccmd_serpent_solo: ConsoleCommand;
    static mut ccmd_serpent_combat: ConsoleCommand;
    #[link_name = "rs_cmd_serpent_stage"]
    fn cmd_serpent_stage();
    #[link_name = "rs_cmd_serpent_unlink"]
    fn cmd_serpent_unlink();
    #[link_name = "rs_cmd_serpent_solo"]
    fn cmd_serpent_solo();
    #[link_name = "rs_cmd_serpent_combat"]
    fn cmd_serpent_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_serpent() {
    console_command(&raw mut ccmd_serpent_stage, c"serpent_stage", c"Set Serpent rider's current combat stage", cmd_serpent_stage);
    console_command(&raw mut ccmd_serpent_unlink, c"serpent_unlink", c"Unlinks serpent to mount", cmd_serpent_unlink);
    console_command(&raw mut ccmd_serpent_solo, c"serpent_solo", c"Set serpent without horse\n", cmd_serpent_solo);
    console_command(&raw mut ccmd_serpent_combat, c"serpent_combat", c"Sets serpent rider in combat state", cmd_serpent_combat);
}
