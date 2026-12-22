//! game/s3d.cpp's start-up objects (round 13, data_c): 5 console commands, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_test_meshes_on_load: ConsoleCommand;
    static mut ccmd_load_lightmaps: ConsoleCommand;
    static mut ccmd_p3d_files: ConsoleCommand;
    static mut ccmd_lmap_reset: ConsoleCommand;
    static mut ccmd_lmap_off: ConsoleCommand;
    #[link_name = "_Z23cmd_test_meshes_on_loadv"]
    fn cmd_test_meshes_on_load();
    #[link_name = "_Z18cmd_load_lightmapsv"]
    fn cmd_load_lightmaps();
    #[link_name = "_Z13cmd_p3d_filesv"]
    fn cmd_p3d_files();
    #[link_name = "_Z23ccmd_lmap_reset_handlerv"]
    fn ccmd_lmap_reset_handler();
    #[link_name = "_Z21ccmd_lmap_off_handlerv"]
    fn ccmd_lmap_off_handler();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_s3d() {
    console_command(&raw mut ccmd_test_meshes_on_load, c"test_meshes_on_load", c"Toggles Test_meshes_on_load", cmd_test_meshes_on_load);
    console_command(&raw mut ccmd_load_lightmaps, c"load_lightmaps", c"Toggles S3d_load_lightmaps", cmd_load_lightmaps);
    console_command(&raw mut ccmd_p3d_files, c"p3d_files", c"Toggles P3D_files", cmd_p3d_files);
    console_command(&raw mut ccmd_lmap_reset, c"lmap_reset", c"", ccmd_lmap_reset_handler);
    console_command(&raw mut ccmd_lmap_off, c"lmap_off", c"", ccmd_lmap_off_handler);
}
