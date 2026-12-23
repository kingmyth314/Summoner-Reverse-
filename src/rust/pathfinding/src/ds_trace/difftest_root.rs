//! The crate root of tools/rust-ds_trace-difftest.mjs: the module ds_trace alone (rustc, no cargo, no dependency), so the
//! test links none of the other modules' C++. Not part of the game's library (lib.rs does not name it).
#![no_std]

#[path = "../host_api.rs"]
pub mod host_api;
#[path = "../ds_trace.rs"]
pub mod ds_trace;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
