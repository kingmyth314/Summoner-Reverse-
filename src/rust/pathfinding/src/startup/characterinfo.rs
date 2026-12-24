//! game/characterinfo.cpp's start-up objects (round 13, data_c): 4 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_All_summons: ConsoleCommand;
    static mut ccmd_Quick_combo: ConsoleCommand;
    static mut ccmd_charinfo: ConsoleCommand;
    static mut ccmd_levelchars: ConsoleCommand;
    #[link_name = "rs_characterinfo_cmd_All_summons"]
    fn cmd_All_summons();
    #[link_name = "rs_characterinfo_cmd_Quick_combo"]
    fn cmd_Quick_combo();
    #[link_name = "rs_object_life_empty_function"]
    fn empty_function();
    #[link_name = "rs_console_saves_cmd_levelchars"]
    fn cmd_levelchars();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_characterinfo() {
    console_command(&raw mut ccmd_All_summons, c"All_summons", c"Toggles All_summons", cmd_All_summons);
    console_command(&raw mut ccmd_Quick_combo, c"Quick_combo", c"Toggles Quick_combo", cmd_Quick_combo);
    console_command(&raw mut ccmd_charinfo, c"charinfo", c"dump info on all characters in the game", empty_function);
    console_command(&raw mut ccmd_levelchars, c"levelchars", c"dump info on all characters in the level", cmd_levelchars);
}
