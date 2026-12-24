//! vsdk/unnamed_os_0x530b90.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_sysinfo: ConsoleCommand;
    #[link_name = "rs_console_saves_cmd_sysinfo"]
    fn cmd_sysinfo();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_os() {
    console_command(&raw mut ccmd_sysinfo, c"sysinfo", c"Shows system info", cmd_sysinfo);
}
