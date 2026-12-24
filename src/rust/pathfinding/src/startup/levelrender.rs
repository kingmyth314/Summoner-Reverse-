//! game/levelrender.cpp's start-up objects (round 13, data_c): 3 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_time_mult: ConsoleCommand;
    static mut ccmd_space_mult: ConsoleCommand;
    static mut ccmd_small_mesh_threshold: ConsoleCommand;
    #[link_name = "rs_levelrender_cmd_time_mult"]
    fn cmd_time_mult();
    #[link_name = "rs_levelrender_cmd_space_mult"]
    fn cmd_space_mult();
    #[link_name = "rs_levelrender_cmd_small_mesh_threshold"]
    fn cmd_small_mesh_threshold();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_levelrender() {
    console_command(&raw mut ccmd_time_mult, c"time_mult", c"Sets Time_mult", cmd_time_mult);
    console_command(&raw mut ccmd_space_mult, c"space_mult", c"Sets Space_mult", cmd_space_mult);
    console_command(&raw mut ccmd_small_mesh_threshold, c"small_mesh_threshold", c"Sets Small_mesh_threshold", cmd_small_mesh_threshold);
}
