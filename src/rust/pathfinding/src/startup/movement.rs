//! vsdk/unnamed_movement_0x531d20.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_movement_vel_change: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_movement_vel_change"]
    fn cmd_movement_vel_change();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_movement() {
    console_command(&raw mut ccmd_movement_vel_change, c"movement_vel_change", c"Toggles Allow_movement_vel_change", cmd_movement_vel_change);
}
