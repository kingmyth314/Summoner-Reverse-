//! The crate root of tools/rust-level_load-difftest.mjs (round 10, 2026-12-18): the module level_load alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library.
#![no_std]

// The shared helpers (the counters macro), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../level_load.rs"]
pub mod level_load;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
