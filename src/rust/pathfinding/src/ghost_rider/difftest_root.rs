//! The crate root of tools/rust-ghost_rider-difftest.mjs (2026-12-13): the module ghost_rider alone (rustc, no cargo),
//! so the test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

#[path = "../ghost_rider.rs"]
pub mod ghost_rider;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
