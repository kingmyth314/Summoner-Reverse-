//! The crate root of tools/rust-ds_layer-difftest.mjs: the module ds_layer alone (rustc, no cargo, no dependency), so
//! the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro, cvtt), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../ds_layer.rs"]
pub mod ds_layer;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
