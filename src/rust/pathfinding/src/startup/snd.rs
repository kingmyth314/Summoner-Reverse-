//! vsdk/unnamed_snd_0x5204c0.cpp's start-up object (round 13, data_c): the -nosound parameter (its help text is the unit's empty
//! 4-byte static, not a literal).
use super::*;
use core::ffi::{c_char, c_void};

extern "C" {
    static mut cmdline_param_nosound: CmdLineParam;
    #[link_name = "vsdk_unnamed_snd_0x5204c0$_ZL16snd_nosound_help"]
    static mut snd_nosound_help: [c_char; 4];
    #[cfg_attr(feature = "retired_startup", link_name = "rs_console_saves_cmdlineparam_ctor")] fn startup_c_cmdline_param(p: *mut c_void, name: *const c_char, help: *const c_char, has_argument: bool);
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_snd() {
    startup_c_cmdline_param((&raw mut cmdline_param_nosound) as *mut c_void, c"-nosound".as_ptr(), (&raw const snd_nosound_help) as *const c_char, false);
}
