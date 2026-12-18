//! The crate root of tools/rust-scene_effects-difftest.mjs (2026-12-18): the module scene_effects alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library.
#![no_std]

// The shared helpers (the counters macro, cvtt, sqrt), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../scene_effects.rs"]
pub mod scene_effects;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
