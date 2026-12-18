//! The crate root of tools/rust-vfx_lines-difftest.mjs (2026-12-18): the module vfx_lines alone (rustc, no cargo), so the
//! test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro, cvtt, floor / ceil), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../vfx_lines.rs"]
pub mod vfx_lines;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
