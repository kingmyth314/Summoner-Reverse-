//! The crate root of tools/rust-ls_common-difftest.mjs (2026-12-16, round 6): the module ls_common alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not
//! name it).
#![no_std]

// The shared helpers (the counters macro, the rounding helpers), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../ls_common.rs"]
pub mod ls_common;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
