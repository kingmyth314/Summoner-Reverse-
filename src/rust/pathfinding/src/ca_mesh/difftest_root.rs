//! The crate root of tools/rust-ca_mesh-difftest.mjs (2026-12-15): the module ca_mesh alone (rustc, no cargo), so the
//! test links none of the other modules' C++ globals. Not part of the game's library (lib.rs does not name it).
#![no_std]

// The shared helpers (the counters macro, cvtt, fabsf), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../ca_mesh.rs"]
pub mod ca_mesh;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
