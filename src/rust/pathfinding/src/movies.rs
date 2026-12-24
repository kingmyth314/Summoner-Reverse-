//! Round 14 of the Rust port, stage 2 (2026-12-22): the movie host in Rust, RUST_HOST_MOVIES (cargo feature
//! `host_movies`). Notes: src/rust/notes/movies_host.md.
//!
//! Host code (no Sum.exe original for the Bink half): the reference is the C++, which stays compiled whole as `cpp_*`
//! (modern/bink.cpp's eight Bink calls, vsdk/unnamed_movie_0x5172f0.cpp's movie_play / movie_blit_frame).
//! - `bink`: the eight Bink calls through FFmpeg (loaded at run time, host_ffi/ffmpeg.rs's structures);
//! - `play`: movie_play and movie_blit_frame;
//! - `sys`: the calls out (C runtime, kernel32, winmm, the glue's settings and log).
//!
//! The public Bink names are defined here (host-cnames.md rule 1): each picks the side by `[Debug] RustHost`
//! (0: the C++'s `cpp_Bink*`, 1: the Rust), except under `retired_host_movies` (link-build --retire movies), where only the
//! Rust is left. movie_play / movie_blit_frame keep their C++ names in the glue, which picks the side the same way.
//! RustHost is read once at start-up, so a handle is always opened and closed by the same side.
#![allow(clippy::missing_safety_doc, non_snake_case)]

use crate::host_ffi::ffmpeg;
#[macro_use]
pub mod sys;
pub mod bink;
pub mod bink_audio;
pub mod bink_dec;
pub mod bink_rgb;
mod bink_rgb_tables;
mod bink_tables;
pub mod play;

use core::ffi::{c_char, c_int, c_void};

#[cfg(not(feature = "retired_host_movies"))]
extern "system" {
    fn cpp_BinkOpen(name: *const c_char, flags: u32) -> *mut c_void;
    fn cpp_BinkClose(bink: *mut c_void);
    fn cpp_BinkCopyToBuffer(bink: *mut c_void, dest: *mut c_void, destpitch: c_int, destheight: u32, destx: u32, desty: u32, flags: u32) -> c_int;
    fn cpp_BinkNextFrame(bink: *mut c_void);
    fn cpp_BinkWait(bink: *mut c_void) -> c_int;
    fn cpp_BinkDoFrame(bink: *mut c_void) -> c_int;
    fn cpp_BinkOpenDirectSound(param: u32) -> *mut c_void;
    fn cpp_BinkSetSoundSystem(open: *mut c_void, param: u32) -> c_int;
}

/// RustHost=0: the C++ host (never under retired_host_movies).
#[inline(always)]
fn cpp_side() -> bool {
    #[cfg(not(feature = "retired_host_movies"))]
    {
        crate::glue::rust_host() == 0
    }
    #[cfg(feature = "retired_host_movies")]
    {
        false
    }
}

macro_rules! side {
    ($cpp:ident ( $($a:expr),* ), $rs:expr) => {{
        #[cfg(not(feature = "retired_host_movies"))]
        if cpp_side() {
            return $cpp($($a),*);
        }
        $rs
    }};
}

#[no_mangle]
pub unsafe extern "system" fn BinkOpen(name: *const c_char, flags: u32) -> *mut c_void {
    side!(cpp_BinkOpen(name, flags), bink::rs_bink_open(name, flags))
}
#[no_mangle]
pub unsafe extern "system" fn BinkClose(b: *mut c_void) {
    side!(cpp_BinkClose(b), bink::rs_bink_close(b))
}
#[no_mangle]
pub unsafe extern "system" fn BinkCopyToBuffer(b: *mut c_void, dest: *mut c_void, destpitch: c_int, destheight: u32, destx: u32,
    desty: u32, flags: u32) -> c_int {
    side!(cpp_BinkCopyToBuffer(b, dest, destpitch, destheight, destx, desty, flags),
        bink::rs_bink_copy_to_buffer(b, dest, destpitch, destheight, destx, desty, flags))
}
#[no_mangle]
pub unsafe extern "system" fn BinkNextFrame(b: *mut c_void) {
    side!(cpp_BinkNextFrame(b), bink::rs_bink_next_frame(b))
}
#[no_mangle]
pub unsafe extern "system" fn BinkWait(b: *mut c_void) -> c_int {
    side!(cpp_BinkWait(b), bink::rs_bink_wait(b))
}
#[no_mangle]
pub unsafe extern "system" fn BinkDoFrame(b: *mut c_void) -> c_int {
    side!(cpp_BinkDoFrame(b), bink::rs_bink_do_frame(b))
}
#[no_mangle]
pub unsafe extern "system" fn BinkOpenDirectSound(param: u32) -> *mut c_void {
    side!(cpp_BinkOpenDirectSound(param), bink::rs_bink_open_direct_sound(param))
}
#[no_mangle]
pub unsafe extern "system" fn BinkSetSoundSystem(open: *mut c_void, param: u32) -> c_int {
    side!(cpp_BinkSetSoundSystem(open, param), bink::rs_bink_set_sound_system(open, param))
}
