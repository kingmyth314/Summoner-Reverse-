//! The crate root of tools/rust-movies-difftest.mjs (round 14 stage 2, notes/movies_host.md): the movie host's Bink half
//! (bink.rs with host_ffi/ffmpeg.rs and sys.rs, built by rustc alone) with C exports the C++ driver (difftest.cpp) calls
//! beside modern/bink.cpp's cpp_Bink*. Not part of the game's library (lib.rs does not name it).
#![no_std]
#![allow(clippy::missing_safety_doc)]

// The shared helpers (cfmt, the formatter), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;
#[path = "../host_ffi/ffmpeg.rs"]
mod ffmpeg;
#[macro_use]
#[path = "sys.rs"]
mod sys;
#[path = "bink.rs"]
mod bink;
#[path = "bink_audio.rs"]
mod bink_audio;
#[path = "bink_dec.rs"]
mod bink_dec;
#[path = "bink_rgb.rs"]
mod bink_rgb;
#[path = "bink_rgb_tables.rs"]
mod bink_rgb_tables;
#[path = "bink_tables.rs"]
mod bink_tables;

use core::ffi::{c_char, c_int, c_void};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

#[no_mangle]
pub unsafe extern "system" fn dt_open(name: *const c_char, flags: u32) -> *mut c_void {
    bink::rs_bink_open(name, flags)
}
#[no_mangle]
pub unsafe extern "system" fn dt_close(b: *mut c_void) {
    bink::rs_bink_close(b)
}
#[no_mangle]
pub unsafe extern "system" fn dt_copy(b: *mut c_void, dest: *mut c_void, pitch: c_int, height: u32, x: u32, y: u32, flags: u32) -> c_int {
    bink::rs_bink_copy_to_buffer(b, dest, pitch, height, x, y, flags)
}
#[no_mangle]
pub unsafe extern "system" fn dt_next(b: *mut c_void) {
    bink::rs_bink_next_frame(b)
}
#[no_mangle]
pub unsafe extern "system" fn dt_wait(b: *mut c_void) -> c_int {
    bink::rs_bink_wait(b)
}
#[no_mangle]
pub unsafe extern "system" fn dt_do_frame(b: *mut c_void) -> c_int {
    bink::rs_bink_do_frame(b)
}
#[no_mangle]
pub unsafe extern "system" fn dt_open_ds(p: u32) -> *mut c_void {
    bink::rs_bink_open_direct_sound(p)
}
#[no_mangle]
pub unsafe extern "system" fn dt_set_sound(open: *mut c_void, p: u32) -> c_int {
    bink::rs_bink_set_sound_system(open, p)
}
