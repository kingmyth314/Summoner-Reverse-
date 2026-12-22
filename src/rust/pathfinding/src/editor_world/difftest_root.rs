//! The crate root of tools/rust-editor_world-difftest.mjs (2026-12-21, round 13): the module editor_world alone, with
//! the shared helpers and the lanes' declarations (rustc, no cargo), so the test links none of the other modules' C++
//! names. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../editor_shared.rs"]
pub mod editor_shared;

#[path = "../editor_world.rs"]
pub mod editor_world;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
