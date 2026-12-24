//! game/level_scripts.cpp's start-up objects (group levels, RUST_DATA_LEVELS_HAND; data_b, round 13, 2026-12-21): 7 console commands, in the unit's
//! definition order. Its GameTimers and other objects with a constant start value have it as their Rust start value (data/levels/hand_*.rs).
use super::*;

extern "C" {
    static mut ccmd_Preparse_scripts: ConsoleCommand;
    static mut ccmd_gamestage: ConsoleCommand;
    static mut ccmd_savegame: ConsoleCommand;
    static mut ccmd_loadgame: ConsoleCommand;
    static mut ccmd_door_open: ConsoleCommand;
    static mut ccmd_door_close: ConsoleCommand;
    static mut ccmd_door_toggle: ConsoleCommand;
    #[link_name = "rs_ls_core_cmd_preparse_scripts"]
    fn cmd_Preparse_scripts();
    #[link_name = "rs_ls_core_cmd_gamestage"]
    fn cmd_gamestage();
    #[link_name = "rs_ls_core_cmd_savegame"]
    fn cmd_savegame();
    #[link_name = "rs_ls_core_cmd_loadgame"]
    fn cmd_loadgame();
    #[link_name = "rs_ls_core_cmd_door_open"]
    fn cmd_door_open();
    #[link_name = "rs_ls_core_cmd_door_close"]
    fn cmd_door_close();
    #[link_name = "rs_ls_core_cmd_door_toggle"]
    fn cmd_door_toggle();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_level_scripts() {
    console_command(&raw mut ccmd_Preparse_scripts, c"Preparse_scripts", c"Toggles Preparse_scripts", cmd_Preparse_scripts);
    console_command(&raw mut ccmd_gamestage, c"gamestage", c"Set the important event flags to different stages of the game.", cmd_gamestage);
    console_command(&raw mut ccmd_savegame, c"savegame", c"Save the game to a file", cmd_savegame);
    console_command(&raw mut ccmd_loadgame, c"loadgame", c"Load a previously saved game", cmd_loadgame);
    console_command(&raw mut ccmd_door_open, c"door_open", c"open a specified door in the level.", cmd_door_open);
    console_command(&raw mut ccmd_door_close, c"door_close", c"closes a specified door in the level.", cmd_door_close);
    console_command(&raw mut ccmd_door_toggle, c"door_toggle", c"opens or closes a specified door in the level.", cmd_door_toggle);
}
