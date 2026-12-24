//! vsdk/bmpman.cpp's start-up objects (round 13, data_c): 2 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_load_mipmaps: ConsoleCommand;
    static mut ccmd_change_texture_res: ConsoleCommand;
    #[link_name = "rs_bitmaps_cmd_load_mipmaps"]
    fn cmd_load_mipmaps();
    #[link_name = "rs_bitmaps_cmd_change_texture_res"]
    fn cmd_change_texture_res();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_bmpman() {
    console_command(&raw mut ccmd_load_mipmaps, c"load_mipmaps", c"Toggles Load_mipmaps", cmd_load_mipmaps);
    console_command(&raw mut ccmd_change_texture_res, c"change_texture_res", c"Toggle the texture resolution between high and low resolutions.", cmd_change_texture_res);
}
