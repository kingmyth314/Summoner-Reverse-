//! The crate root of tools/rust-ai_think-difftest.mjs (2026-12-13): the module ai_think alone (rustc, no cargo), so
//! the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro and the rounding helpers), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../ai_think.rs"]
pub mod ai_think;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
