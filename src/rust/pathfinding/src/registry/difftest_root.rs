//! The crate root of tools/rust-registry-difftest.mjs: the module registry alone (rustc, no cargo; the test passes
//! `--extern windows_sys=...` from the cargo build of the crate), so the test links none of the other modules' C++
//! globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../registry.rs"]
pub mod registry;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
