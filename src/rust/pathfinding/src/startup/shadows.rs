//! game/unnamed_shadows_0x4a37d0.cpp's start-up objects (round 13, data_c), in the unit's definition order: the two floats computed
//! from shadow_float_59cd98 (not read by the game), then one console command. blob_shadows has a constant start value.
use super::*;

extern "C" {
    static mut shadow_float_59cd98: f32;
    static mut shadow_exp_245cdc8: f32;
    static mut shadow_exp_245cdcc: f32;
    fn exp(x: f64) -> f64;
    static mut ccmd_obstacle_height_offset: ConsoleCommand;
    #[link_name = "rs_scene_effects_cmd_obstacle_height_offset"]
    fn cmd_obstacle_height_offset();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_shadows() {
    // float shadow_exp_245cdc8 = (float)exp(shadow_float_59cd98); float shadow_exp_245cdcc = shadow_exp_245cdc8;
    shadow_exp_245cdc8 = exp(shadow_float_59cd98 as f64) as f32;
    shadow_exp_245cdcc = shadow_exp_245cdc8;
    console_command(&raw mut ccmd_obstacle_height_offset, c"obstacle_height_offset", c"Set the height level to draw obstacles relative to main player pos", cmd_obstacle_height_offset);
}
