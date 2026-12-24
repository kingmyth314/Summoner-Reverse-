//! vsdk/unnamed_vfx_mesh_0x562a30.cpp's start-up objects (round 13, data_c): one console command, in the unit's definition order.
use super::*;

extern "C" {
    static mut ccmd_dump_mesh_frames: ConsoleCommand;
    #[link_name = "rs_vfx_cmd_dump_mesh_frames"]
    fn cmd_dump_mesh_frames();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_vfx_mesh() {
    console_command(&raw mut ccmd_dump_mesh_frames, c"dump_mesh_frames", c"Toggles Dump_mesh_frames", cmd_dump_mesh_frames);
}
