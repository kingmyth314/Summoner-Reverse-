//! vsdk/effect_mem.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_show_effect_mem: ConsoleCommand;
    #[link_name = "rs_effect_mem_cmd_show_effect_mem"]
    fn cmd_show_effect_mem();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_effect_mem() {
    console_command(&raw mut ccmd_show_effect_mem, c"show_effect_mem", c"Shows how much memory the effects system is using.", cmd_show_effect_mem);
}
