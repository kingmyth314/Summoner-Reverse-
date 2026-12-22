//! game/unnamed_frame_0x4323e0.cpp's start-up objects (round 13, data_c): 5 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_show_framerate: ConsoleCommand;
    static mut ccmd_show_hud_info: ConsoleCommand;
    static mut ccmd_targa: ConsoleCommand;
    static mut ccmd_net_stats: ConsoleCommand;
    static mut ccmd_gr_info: ConsoleCommand;
    #[link_name = "_Z18cmd_show_frameratev"]
    fn cmd_show_framerate();
    #[link_name = "_Z17cmd_show_hud_infov"]
    fn cmd_show_hud_info();
    #[link_name = "_Z9cmd_targav"]
    fn cmd_targa();
    #[link_name = "_Z13cmd_net_statsv"]
    fn cmd_net_stats();
    #[link_name = "_Z11cmd_gr_infov"]
    fn cmd_gr_info();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_frame() {
    console_command(&raw mut ccmd_show_framerate, c"show_framerate", c"Toggles Gamewide_show_framerate", cmd_show_framerate);
    console_command(&raw mut ccmd_show_hud_info, c"show_hud_info", c"Toggles Gamewide_show_hud_info", cmd_show_hud_info);
    console_command(&raw mut ccmd_targa, c"targa", c"Toggles Print_screen_as_targa", cmd_targa);
    console_command(&raw mut ccmd_net_stats, c"net_stats", c"Toggles Gamewide_show_net_stats", cmd_net_stats);
    console_command(&raw mut ccmd_gr_info, c"gr_info", c"Toggles Gamewide_show_gr_info", cmd_gr_info);
}
