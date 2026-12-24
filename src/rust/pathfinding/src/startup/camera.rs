//! game/unnamed_camera_0x4778b0.cpp's start-up objects (round 13, data_c): 3 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_zoom_limit: ConsoleCommand;
    static mut ccmd_geom_avoid: ConsoleCommand;
    static mut ccmd_mlook_sensitivity: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_zoom_limit"]
    fn cmd_zoom_limit();
    #[link_name = "rs_console_saves_cmd_geom_avoid"]
    fn cmd_geom_avoid();
    #[link_name = "rs_console_saves_cmd_mlook_sensitivity"]
    fn cmd_mlook_sensitivity();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_camera() {
    console_command(&raw mut ccmd_zoom_limit, c"zoom_limit", c"Toggle camera zoom limiting.", cmd_zoom_limit);
    console_command(&raw mut ccmd_geom_avoid, c"geom_avoid", c"Toggles Camera_geometry_avoidance", cmd_geom_avoid);
    console_command(&raw mut ccmd_mlook_sensitivity, c"mlook_sensitivity", c"Sets the sensitivity value for mouse look.", cmd_mlook_sensitivity);
}
