//! vsdk/unnamed_gr_3d_0x50d9b0.cpp's start-up objects (round 13, data_c): 4 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_far_min: ConsoleCommand;
    static mut ccmd_far_max: ConsoleCommand;
    static mut ccmd_zmult: ConsoleCommand;
    static mut ccmd_zmax: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_far_min"]
    fn cmd_far_min();
    #[link_name = "rs_console_saves_cmd_far_max"]
    fn cmd_far_max();
    #[link_name = "rs_console_saves_cmd_zmult"]
    fn cmd_zmult();
    #[link_name = "rs_console_saves_cmd_zmax"]
    fn cmd_zmax();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_gr_3d() {
    console_command(&raw mut ccmd_far_min, c"far_min", c"Sets Gr_far_min", cmd_far_min);
    console_command(&raw mut ccmd_far_max, c"far_max", c"Sets Gr_far_max", cmd_far_max);
    console_command(&raw mut ccmd_zmult, c"zmult", c"Sets Gr_3d_zmult", cmd_zmult);
    console_command(&raw mut ccmd_zmax, c"zmax", c"Sets Gr_3d_zmax", cmd_zmax);
}
