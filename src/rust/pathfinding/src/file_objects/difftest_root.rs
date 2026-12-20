//! The crate root of tools/rust-file_objects-difftest.mjs: the modules file_objects and allocators alone (rustc, no
//! cargo), and the test pieces of devices 2 and 3 (a Rust constructor of a class with a vtable, a Rust variadic that
//! passes its arguments to wvsprintfA). Not part of the game's library (lib.rs does not name it).
#![no_std]

#[macro_use]
#[path = "../glue.rs"]
pub mod glue;

#[path = "../file_objects.rs"]
pub mod file_objects;

#[path = "../allocators.rs"]
pub mod allocators;

use core::ffi::{c_char, c_int, c_void, VaList};

// Device 2: a class with a vtable (VtProbe in difftest.cpp: vptr, then int value), built by Rust: the table pointer
// from the C++ accessor, never a copy.
extern "C" {
    fn fo_test_vt_VtProbe() -> *const c_void;
}
#[repr(C)]
pub struct VtProbe {
    vptr: *const c_void,
    value: c_int,
}
#[no_mangle]
pub unsafe extern "C" fn rs_fo_test_VtProbe_ctor(p: *mut VtProbe, value: c_int) {
    (*p).vptr = fo_test_vt_VtProbe();
    (*p).value = value;
}

// Device 3, hprintf's form: wvsprintfA (user32) takes the VaList as its va_list.
extern "system" {
    fn wvsprintfA(buf: *mut c_char, fmt: *const c_char, args: VaList<'_>) -> c_int;
}
#[no_mangle]
pub unsafe extern "C" fn rs_fo_test_wvsprintf(buf: *mut c_char, fmt: *const c_char, args: ...) -> c_int {
    wvsprintfA(buf, fmt, args)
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
