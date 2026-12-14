//! The crate root of tools/rust-boss_ai-difftest.mjs (2026-12-14): the module boss_ai alone (rustc, no cargo), so
//! the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro, cvtt), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../boss_ai.rs"]
pub mod boss_ai;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
