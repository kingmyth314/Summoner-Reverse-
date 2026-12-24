//! game/unnamed_machival_0x4c0c40.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_machival_combat: ConsoleCommand;
    #[link_name = "rs_pyrul_machival_cmd_machival_combat"]
    fn cmd_machival_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_machival() {
    console_command(&raw mut ccmd_machival_combat, c"machival_combat", c"Sets machival in combat state", cmd_machival_combat);
}
