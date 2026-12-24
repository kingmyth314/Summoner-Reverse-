//! The crate root of tools/rust-harness_r15-difftest.mjs (round 15, harness): the modules it tests alone (rustc, no cargo; cfg
//! features search, repro_host, and for the second exe the retired_* ones). Not part of the game's library.
#![no_std]
#![allow(clippy::missing_safety_doc)]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;
#[path = "../host_api.rs"]
pub mod host_api;
#[path = "../ds_trace.rs"]
pub mod ds_trace;
#[path = "../host_ds.rs"]
pub mod host_ds;
#[path = "../repro_host.rs"]
pub mod repro_host;
/// traces_b.rs without its other writers (they need the game).
pub mod traces_b {
    #[path = "../../traces_b/fmt.rs"]
    pub mod fmt;
    #[path = "../../traces_b/layout.rs"]
    pub mod layout;
    #[path = "../../traces_b/layout_values.rs"]
    pub mod layout_values;
    #[macro_use]
    #[path = "../../traces_b/sys.rs"]
    pub mod sys;
    #[path = "../../traces_b/hooks.rs"]
    pub mod hooks;
    #[path = "../../traces_b/imp.rs"]
    mod imp;
    #[path = "../../traces_b/sound.rs"]
    pub mod sound;
    pub use imp::*;
}

/// The Rust's rand log: entry `i` into `out`; returns the count. `start` starts it for the calling thread.
#[no_mangle]
pub unsafe extern "C" fn rs_test_rand_log(start: i32, i: i32, out: *mut u32) -> i32 {
    if start != 0 {
        repro_host::rand::log_start();
        return 0;
    }
    let e = repro_host::rand::log_entry(i as usize);
    core::ptr::copy_nonoverlapping(e.as_ptr(), out, 3);
    repro_host::rand::log_count()
}
/// The constant rows of the layout table (traces_b/layout_values.rs) for the driver's tb_layout.
#[no_mangle]
pub unsafe extern "C" fn rs_test_layout(i: i32, out: *mut i64) -> i32 {
    match traces_b::layout_values::VALUES.get(i as usize) {
        Some(Some(v)) => {
            *out = *v;
            1
        }
        Some(None) => 0,
        None => -1,
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
