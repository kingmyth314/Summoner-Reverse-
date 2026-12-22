//! game/unnamed_party_inventory_0x46b460.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_add_gold: ConsoleCommand;
    #[link_name = "_Z12cmd_add_goldv"]
    fn cmd_add_gold();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_party_inventory() {
    console_command(&raw mut ccmd_add_gold, c"add_gold", c"Adds gold to party inventory", cmd_add_gold);
}
