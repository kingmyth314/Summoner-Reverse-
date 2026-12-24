//! `--retire gr_stub` (round 15, 2026-12-23): the start-up objects of the Direct3D and Glide units. The three command-line parameters
//! were read only by the Direct3D start; they stay in the list, so it reads as before. The console command whee stored a number for the
//! Glide back end.
use super::*;

// The units' help texts: empty buffers, never written.
#[export_name = "d3d_fb2_help"]
static mut D3D_FB2_HELP: [u8; 4] = [0; 4];
#[export_name = "d3d_vertexfog_help"]
static mut D3D_VERTEXFOG_HELP: [u8; 4] = [0; 4];
#[export_name = "cmdline_param_fb2"]
static mut CMDLINE_PARAM_FB2: CmdLineParam = CmdLineParam([0; 48]);
#[export_name = "cmdline_param_vertexfog"]
static mut CMDLINE_PARAM_VERTEXFOG: CmdLineParam = CmdLineParam([0; 48]);
#[export_name = "cmdline_param_rz"]
static mut CMDLINE_PARAM_RZ: CmdLineParam = CmdLineParam([0; 48]);
#[export_name = "ccmd_whee"]
static mut CCMD_WHEE: ConsoleCommand = ConsoleCommand([0; 24]);

#[no_mangle]
pub unsafe extern "C" fn rs_startup_gr_direct3d() {
    startup_c_cmdline_param(&raw mut CMDLINE_PARAM_FB2 as *mut c_void, c"-fb2".as_ptr(), &raw const D3D_FB2_HELP as *const c_char, false);
    startup_c_cmdline_param(&raw mut CMDLINE_PARAM_VERTEXFOG as *mut c_void, c"-vertexfog".as_ptr(), &raw const D3D_VERTEXFOG_HELP as *const c_char, false);
    startup_c_cmdline_param(&raw mut CMDLINE_PARAM_RZ as *mut c_void, c"-rz".as_ptr(), core::ptr::null(), true);
}
#[no_mangle]
pub unsafe extern "C" fn rs_startup_gr_glide() {
    console_command(&raw mut CCMD_WHEE, c"whee", c"", crate::gr_stub::cmd_whee);
}
