//! The crate root of tools/rust-gametarget-difftest.mjs (2026-12-13, round 2): the module gametarget alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not
//! name it).
#![no_std]

// The shared helpers (the counters macro, sqrt_f64, fabsf), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../gametarget.rs"]
pub mod gametarget;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
