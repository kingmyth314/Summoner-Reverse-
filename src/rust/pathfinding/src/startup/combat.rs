//! game/combat.cpp's start-up objects: three console commands (Sum.exe 0x463370, 0x463460 and Super_power's).
use super::*;

extern "C" {
    static mut ccmd_bloodspots: ConsoleCommand;
    static mut ccmd_death: ConsoleCommand;
    static mut ccmd_Super_power: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_bloodspots"]
    fn cmd_bloodspots();
    #[link_name = "rs_console_saves_cmd_death"]
    fn cmd_death();
    #[link_name = "rs_console_saves_cmd_Super_power"]
    fn cmd_Super_power();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_combat() {
    console_command(&raw mut ccmd_bloodspots, c"bloodspots", c"Toggles Bloodspots", cmd_bloodspots);
    console_command(&raw mut ccmd_death, c"death", c"Toggles Debug_death", cmd_death);
    console_command(&raw mut ccmd_Super_power, c"Super_power", c"Toggles Super_power", cmd_Super_power);
}
