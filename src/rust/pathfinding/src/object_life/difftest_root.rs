// The crate root of tools/rust-object_life-difftest.mjs: src/rust/pathfinding/src/object_life.rs as a crate of its own
// (the shared glue first, for rs_counters! and the rounding helpers). Not original code.
#![no_std]
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;
#[path = "../object_life.rs"]
pub mod object_life;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}
