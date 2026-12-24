//! game/unnamed_interface_0x411270.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): one console command (the colours, timers and the zeroed model copy are constant start values), in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut ccmd_show_ui: ConsoleCommand;
    #[link_name = "rs_ui_core_cmd_show_ui"]
    fn cmd_show_ui();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_interface() {
    console_command(&raw mut ccmd_show_ui, c"show_ui", c"Toggles the visibility state of the HUD", cmd_show_ui);
}
