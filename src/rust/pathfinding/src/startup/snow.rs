//! game/unnamed_snow_0x4946a0.cpp's start-up objects (round 13, data_c): 2 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_snow: ConsoleCommand;
    static mut ccmd_snow_render: ConsoleCommand;
    #[link_name = "rs_scene_effects_cmd_snow"]
    fn cmd_snow();
    #[link_name = "rs_scene_effects_cmd_snow_render"]
    fn cmd_snow_render();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_snow() {
    console_command(&raw mut ccmd_snow, c"snow", c"Toggles Snow_enabled", cmd_snow);
    console_command(&raw mut ccmd_snow_render, c"snow_render", c"Toggles Snow_render", cmd_snow_render);
}
