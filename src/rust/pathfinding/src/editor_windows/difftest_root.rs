//! The crate root of tools/rust-editor_windows-difftest.mjs (2026-12-21, round 13): the module editor_windows alone
//! (rustc, no cargo), with the shared declarations of the editor's lanes. Not part of the game's library (lib.rs does
//! not name it).
#![no_std]

// The shared helpers (the counters macro, cvtt), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../editor_shared.rs"]
pub mod editor_shared;

#[path = "../editor_windows.rs"]
pub mod editor_windows;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
