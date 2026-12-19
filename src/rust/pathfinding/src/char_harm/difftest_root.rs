//! The crate root of tools/rust-char_harm-difftest.mjs (2026-12-19, round 11): the module char_harm alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library.
#![no_std]

// The shared helpers (the counters macro), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../char_harm.rs"]
pub mod char_harm;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
