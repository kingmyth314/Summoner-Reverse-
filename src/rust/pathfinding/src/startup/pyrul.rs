//! game/unnamed_pyrul_0x4b87c0.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 2 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_pyrul_stage: ConsoleCommand;
    static mut ccmd_pyrul_combat: ConsoleCommand;
    #[link_name = "rs_pyrul_machival_cmd_pyrul_stage"]
    fn cmd_pyrul_stage();
    #[link_name = "rs_pyrul_machival_cmd_pyrul_combat"]
    fn cmd_pyrul_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_pyrul() {
    console_command(&raw mut ccmd_pyrul_stage, c"pyrul_stage", c"Set Pyrul's current combat stage", cmd_pyrul_stage);
    console_command(&raw mut ccmd_pyrul_combat, c"pyrul_combat", c"Sets pyrul in combat state", cmd_pyrul_combat);
}
