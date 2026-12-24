//! game/unnamed_input_0x4343a0.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): one console command, in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_slew: ConsoleCommand;
    #[link_name = "rs_input_os_cmd_slew"]
    fn cmd_slew();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_game_input() {
    console_command(&raw mut ccmd_slew, c"slew", c"Toggles Slew Mode", cmd_slew);
}
