//! The crate root of tools/rust-effect_mem-difftest.mjs (2026-12-15, round 5): the module effect_mem alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not
//! name it).
#![no_std]

// The shared helpers (the counters macro), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../effect_mem.rs"]
pub mod effect_mem;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
