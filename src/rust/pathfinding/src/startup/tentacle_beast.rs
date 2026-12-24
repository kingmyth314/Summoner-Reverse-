//! game/unnamed_tentacle_beast_0x4c6480.cpp's start-up objects (group bosses, RUST_DATA_BOSSES_HAND; data_b, round 13, 2026-12-21): 2 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/bosses/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_tentacles: ConsoleCommand;
    static mut ccmd_tentacle_test: ConsoleCommand;
    #[link_name = "rs_tentacle_cmd_tentacles"]
    fn cmd_tentacles();
    #[link_name = "rs_tentacle_cmd_tentacle_test"]
    fn cmd_tentacle_test();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_tentacle_beast() {
    console_command(&raw mut ccmd_tentacles, c"tentacles", c"Start battle with tentacle beasts", cmd_tentacles);
    console_command(&raw mut ccmd_tentacle_test, c"tentacle_test", c"Makes tentacles go in and out of water quickly -- no attacks", cmd_tentacle_test);
}
