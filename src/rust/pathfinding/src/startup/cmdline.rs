//! vsdk/cmdline.cpp's start-up object (round 13, data_c): cmdline_params, the list head, built by CmdLineParam(NULL, NULL, true)
//! (it sets the head's links if no parameter of another unit has yet, and links nothing itself).
use super::*;
use core::ffi::{c_char, c_void};

extern "C" {
    #[link_name = "vsdk_cmdline$_ZL14cmdline_params"]
    static mut cmdline_params: CmdLineParam;
    #[cfg_attr(feature = "retired_startup", link_name = "rs_console_saves_cmdlineparam_ctor")] fn startup_c_cmdline_param(p: *mut c_void, name: *const c_char, help: *const c_char, has_argument: bool);
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_cmdline() {
    startup_c_cmdline_param((&raw mut cmdline_params) as *mut c_void, core::ptr::null(), core::ptr::null(), true);
}
