//! The crate root of tools/rust-editor_files-difftest.mjs (2026-12-21, round 13): the module editor_files alone (rustc, no
//! cargo), with editor_shared (the lanes' public C++ names) and the shared helpers, so the test links none of the other
//! modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../editor_shared.rs"]
pub mod editor_shared;

#[path = "../editor_files.rs"]
pub mod editor_files;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
