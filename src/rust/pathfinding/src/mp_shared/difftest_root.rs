//! The crate root of tools/rust-mp_shared-difftest.mjs (2026-12-23, round 15): the module mp_shared alone (rustc, no cargo), so the
//! test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../mp_shared.rs"]
pub mod mp_shared;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
