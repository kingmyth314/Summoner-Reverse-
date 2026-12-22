//! vsdk/unnamed_gr_line_0x53e520.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_use_buffered_alpha_polys: ConsoleCommand;
    #[link_name = "_Z28cmd_use_buffered_alpha_polysv"]
    fn cmd_use_buffered_alpha_polys();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_gr_line() {
    console_command(&raw mut ccmd_use_buffered_alpha_polys, c"use_buffered_alpha_polys", c"Toggles Use_buffered_alpha_polys", cmd_use_buffered_alpha_polys);
}
