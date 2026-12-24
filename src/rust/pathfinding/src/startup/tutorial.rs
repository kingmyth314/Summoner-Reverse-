//! game/new_tutorial.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): one console command (the page tables and entries are constant start values), in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_Ignore_tutorial: ConsoleCommand;
    #[link_name = "rs_side_screens_cmd_Ignore_tutorial"]
    fn cmd_Ignore_tutorial();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_tutorial() {
    console_command(&raw mut ccmd_Ignore_tutorial, c"Ignore_tutorial", c"Toggles Ignore_tutorial", cmd_Ignore_tutorial);
}
