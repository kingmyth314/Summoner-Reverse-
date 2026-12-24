//! What is left of modern/rust_ds_layer.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_ds_layer`). The comment above each body is the C++ line.
use core::ffi::{c_char, c_void};
extern "C" {
    static mut snd_stream_lock: u8; // vsdk/unnamed_sndstream_0x566560.cpp: CRITICAL_SECTION
    fn EnterCriticalSection(c: *mut u8);
    fn LeaveCriticalSection(c: *mut u8);
    fn LoadLibraryA(name: *const c_char) -> *mut c_void;
}
/// `if (wmode != W_REPLAY) EnterCriticalSection(&snd_stream_lock);`
#[no_mangle]
pub unsafe extern "C" fn ds_layer_lock() {
    EnterCriticalSection(&raw mut snd_stream_lock)
}
/// `if (wmode != W_REPLAY) LeaveCriticalSection(&snd_stream_lock);`
#[no_mangle]
pub unsafe extern "C" fn ds_layer_unlock() {
    LeaveCriticalSection(&raw mut snd_stream_lock)
}
/// `LIVE((void *)LoadLibraryA("dsound.dll"));`
#[no_mangle]
pub unsafe extern "C" fn ds_layer_w_load_dsound() -> *mut c_void {
    LoadLibraryA(c"dsound.dll".as_ptr())
}
