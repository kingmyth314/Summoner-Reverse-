//! The crate root of tools/rust-path_assets-difftest.mjs (round 12, 2026-12-20): the module path_assets alone (rustc, no
//! cargo), so the test links none of the other modules' C++ globals. Not part of the game's library.
#![no_std]

// The shared helpers (the counters macro, cvtt), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../path_assets.rs"]
pub mod path_assets;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
