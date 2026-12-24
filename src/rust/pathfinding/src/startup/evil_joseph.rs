//! game/unnamed_evil_joseph_0x4c3470.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): one console command, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_darkjo_combat: ConsoleCommand;
    #[link_name = "rs_evil_joseph_cmd_darkjo_combat"]
    fn cmd_darkjo_combat();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_evil_joseph() {
    console_command(&raw mut ccmd_darkjo_combat, c"darkjo_combat", c"Sets dark josesph in combat state", cmd_darkjo_combat);
}
