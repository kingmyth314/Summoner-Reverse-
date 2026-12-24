//! What is left of modern/rust_sndstream.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_sndstream`): the two callbacks the Rust hands to Windows, and the sound buffer's calls (IDirectSoundBuffer, 8-byte table
//! entries). The comment above each body is the C++ line.
use core::ffi::c_void;
type TimerProc = unsafe extern "C" fn(u32, u32, usize, usize, usize);
type EnumProc = unsafe extern "C" fn(*mut c_void, usize, u32) -> i32;
extern "C" {
    fn rs_sndstream_snd_timer_proc(id: u32, msg: u32, user: usize, dw1: usize, dw2: usize);
    fn rs_sndstream_acm_driver_enum_callback(id: *mut c_void, instance: usize, support: u32) -> i32;
}
/// `extern "C" LPTIMECALLBACK const sndstream_cb_timer_proc = snd_timer_proc;`
#[no_mangle]
pub static sndstream_cb_timer_proc: TimerProc = rs_sndstream_snd_timer_proc;
/// `extern "C" ACMDRIVERENUMCB const sndstream_cb_enum = acm_driver_enum_callback;`
#[no_mangle]
pub static sndstream_cb_enum: EnumProc = rs_sndstream_acm_driver_enum_callback;

unsafe fn slot(o: *mut c_void, byte: usize) -> *const c_void {
    *(*(o as *const *const u8)).add(byte).cast::<*const c_void>()
}
/// `b->GetCurrentPosition(play, write)`
#[no_mangle]
pub unsafe extern "C" fn sndstream_w_dsb_get_current_position(b: *mut c_void, play: *mut u32, write: *mut u32) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, *mut u32, *mut u32) -> i32;
    core::mem::transmute::<_, F>(slot(b, 0x20))(b, play, write)
}
/// `b->Lock(off, bytes, p1, n1, p2, n2, flags)`
#[no_mangle]
pub unsafe extern "C" fn sndstream_w_dsb_lock(b: *mut c_void, off: u32, bytes: u32, p1: *mut *mut u8, n1: *mut u32, p2: *mut *mut u8,
                                              n2: *mut u32, flags: u32) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, u32, u32, *mut *mut u8, *mut u32, *mut *mut u8, *mut u32, u32) -> i32;
    core::mem::transmute::<_, F>(slot(b, 0x58))(b, off, bytes, p1, n1, p2, n2, flags)
}
/// `b->Stop()`
#[no_mangle]
pub unsafe extern "C" fn sndstream_w_dsb_stop(b: *mut c_void) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void) -> i32;
    core::mem::transmute::<_, F>(slot(b, 0x90))(b)
}
/// `b->Unlock(p1, n1, p2, n2)`
#[no_mangle]
pub unsafe extern "C" fn sndstream_w_dsb_unlock(b: *mut c_void, p1: *mut u8, n1: u32, p2: *mut u8, n2: u32) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, *mut u8, u32, *mut u8, u32) -> i32;
    core::mem::transmute::<_, F>(slot(b, 0x98))(b, p1, n1, p2, n2)
}
