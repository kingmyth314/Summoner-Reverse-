//! The crate root of tools/rust-host_keys-difftest.mjs: the module host_keys alone (rustc --cfg host_keys_difftest, no
//! cargo, no dependency), so the test links none of the other modules' C++. Not part of the game's library.
#![no_std]
#![allow(dead_code)]

// The shared helpers (cfmt, the formatter), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;
#[path = "../host_keys.rs"]
pub mod host_keys;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
