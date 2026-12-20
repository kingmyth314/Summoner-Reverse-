//! The crate root of tools/rust-console_saves-difftest.mjs (2026-12-20, round 12): the module console_saves alone
//! (rustc, no cargo), so the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs
//! does not name it).
#![no_std]

// The shared helpers (the counters macro), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../console_saves.rs"]
pub mod console_saves;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
