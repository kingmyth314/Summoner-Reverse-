//! What is left of modern/rust_file_objects.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_file_objects`): the two statics of vsdk/unnamed_string_0x5566e0.cpp the TextBuffer constructor asks for. The public
//! constructors and destructors are aliases (tools/retire-aliases-system.mjs): device 1's FO_REF_SKIP is false without a reference.
use core::ffi::{c_char, c_int};
extern "C" {
    #[link_name = "vsdk_unnamed_string_0x5566e0$_ZL19textbuffer_min_size"]
    static mut textbuffer_min_size: c_int;
}
/// `int *file_objects_textbuffer_min_size_ptr() { return file_objects_textbuffer_min_size(); }`, `{ return &textbuffer_min_size; }`
#[no_mangle]
pub unsafe extern "C" fn file_objects_textbuffer_min_size_ptr() -> *mut c_int {
    &raw mut textbuffer_min_size
}
/// `return file_objects_textbuffer_overrun_text();`, `static const char *textbuffer_overrun_text = "Buffer overrun!";   // 0x5adb94`
#[no_mangle]
pub unsafe extern "C" fn file_objects_textbuffer_overrun_text_ptr() -> *const c_char {
    c"Buffer overrun!".as_ptr()
}
