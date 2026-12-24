//! The crate root of tools/rust-host_gl-difftest.mjs (2026-12-22, round 14 stage 2, gl2): the module host_gl alone (rustc, no
//! cargo; windows-sys from the cargo build's own folder), with one test export for `[Debug] RustHost`. Not part of the game's
//! library (lib.rs does not name this file).
#![no_std]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../host_api.rs"]
pub mod host_api;
#[path = "../gl_trace.rs"]
pub mod gl_trace;
#[path = "../host_gl.rs"]
pub mod host_gl;

/// The stand-in's `[Debug] RustHost` (glue.rs without the feature `search`); before the first OpenGL call.
#[no_mangle]
pub extern "C" fn rs_host_gl_test_set_host(host: i32) {
    glue::set_test_rust_host(host);
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
