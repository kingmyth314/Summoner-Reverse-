//! The crate root of tools/rust-jpeg-difftest.mjs (round 14 stage 2, 2026-12-22): the module host_jpeg alone (rustc, no cargo),
//! with the shared helpers. Not part of the game's library. Without the feature `search`, glue::rust_host() is the test
//! stand-in, set by rs_jpeg_set_test_rust_host.
#![no_std]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../host_jpeg.rs"]
pub mod host_jpeg;

/// [Debug] RustHost for the test: 0 the public names forward to the C library (cpp_*), 1 the Rust.
#[no_mangle]
pub extern "C" fn rs_jpeg_set_test_rust_host(host: i32) {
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
