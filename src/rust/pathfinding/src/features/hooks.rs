//! experimental/exp_hooks.cpp: the game's calls into the features. Each feature starts at the first frame. The calls into the
//! other Rust modules' glue and the instruments are the C++ lists of experimental/exp_module_hooks.h (through the glue's
//! ft_module_frames ...), so both hosts make the same calls in the same order.
use super::sys::*;
use super::{autosave, cheats, display, host_cpp};

static mut STARTED: bool = false;

unsafe fn start() {
    STARTED = true;
    if ft_experimental() != 0 {
        exp_log!(cs!("experimental build: started"));
    } else {
        exp_log!(cs!("fixed build: started"));
    }
    exp_controller_init();
    cheats::init();
    if ft_experimental() != 0 {
        autosave::init();
    }
    display::init();
}

/// GameTick, after mouse_get_pos and before the state's frame handler.
#[export_name = "_Z15exp_frame_beginv"]
pub unsafe extern "C" fn exp_frame_begin() {
    if host_cpp() {
        return (ft_cpp.exp_frame_begin.unwrap())();
    }
    if !STARTED {
        start();
    }
    exp_controller_frame();
}

/// GameTick, just before FrameEnd.
#[export_name = "_Z13exp_frame_endv"]
pub unsafe extern "C" fn exp_frame_end() {
    if host_cpp() {
        return (ft_cpp.exp_frame_end.unwrap())();
    }
    display::frame();
    ft_module_frames();
    if ft_experimental() != 0 {
        autosave::frame();
    }
    ft_instrument_frames();
}

/// level_load, after level_load_files; ok is its result.
#[export_name = "_Z16exp_level_loadedb"]
pub unsafe extern "C" fn exp_level_loaded(ok: bool) {
    if host_cpp() {
        return (ft_cpp.exp_level_loaded.unwrap())(ok);
    }
    exp_log!(cs!("level loaded: %d"), ok as core::ffi::c_int);
    ft_module_level_loaded(ok as core::ffi::c_int);
    if ft_experimental() != 0 {
        autosave::level_loaded(ok);
    }
    ft_instrument_level_loaded(ok as core::ffi::c_int);
}
