//! The callbacks of modern/rust_mem_time.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_mem_time`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int mem_time_w_read_int(File *f) { MT_SHIM_BEGIN(K_READ_INT, (long long)(size_t)f, 0); int r = real_ ? f->read_int(0, 0) : rp_ ? (int)rp_->res : 0; if (re_) re_->res = r; return r; }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}

// ---- Round 15 stage 2 (s2_system, 2026-12-23), written by hand: the rest of the file. Its shims record and replay in check mode
// (MT_SHIM_BEGIN); outside it real_ is true and re_ is null, which is what stands here.
use core::ffi::{c_char, c_int};
#[path = "tables_mem_time.rs"]
mod tables; // mem_time_timer_d, mem_time_ts_d, mem_time_ft_d

extern "C" {
    static mut timer_lock: u8; // vsdk/timer.cpp: CRITICAL_SECTION timer_lock, mem_time_timer_d.lock
    fn QueryPerformanceCounter(v: *mut i64) -> i32;
    fn QueryPerformanceFrequency(v: *mut i64) -> i32;
    fn EnterCriticalSection(c: *mut u8);
    fn LeaveCriticalSection(c: *mut u8);
    fn InitializeCriticalSection(c: *mut u8);
    fn DeleteCriticalSection(c: *mut u8);
    fn MessageBoxA(w: *mut u8, text: *const c_char, title: *const c_char, kind: u32) -> i32;
    fn atexit(f: unsafe extern "C" fn()) -> c_int;
    fn rs_mem_time_timer_close();
    fn rs_tb_rp_clock_on(drive: c_int, cpp: c_int) -> c_int;
    fn rs_tb_rp_timer_get(drive: c_int, scale: c_int, cpp: c_int) -> c_int;
    fn rs_tb_rp_frame_done(drive: c_int, reported: f32, ms: *mut c_int, cpp: c_int) -> c_int;
}
/// `int r = real_ || CLOCK_MISS ? exp_repro_clock_on() : ..;`, `int exp_repro_clock_on() { return rs_tb_rp_clock_on(1, 0); }`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_clock_on() -> c_int {
    rs_tb_rp_clock_on(1, 0)
}
/// `exp_repro_timer_get(scale)`, `int exp_repro_timer_get(int scale) { return rs_tb_rp_timer_get(1, scale, 0); }`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_repro_timer_get(scale: c_int) -> c_int {
    rs_tb_rp_timer_get(1, scale, 0)
}
/// `r = exp_repro_frame_done(reported, ms);`, `return rs_tb_rp_frame_done(1, reported, ms, 0) != 0;`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_frame_done(reported: f32, ms: *mut c_int) -> bool {
    rs_tb_rp_frame_done(1, reported, ms, 0) != 0
}
/// `x.QuadPart = 0; if (real_ || CLOCK_MISS) QueryPerformanceCounter(&x); .. return x.QuadPart;`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_qpc() -> i64 {
    let mut x = 0;
    QueryPerformanceCounter(&mut x);
    x
}
/// `x.QuadPart = 0; if (real_) QueryPerformanceFrequency(&x); .. return x.QuadPart;`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_qpf() -> i64 {
    let mut x = 0;
    QueryPerformanceFrequency(&mut x);
    x
}
/// `if (real_) EnterCriticalSection(mem_time_timer_d.lock);`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_enter() {
    EnterCriticalSection(&raw mut timer_lock)
}
/// `if (real_) LeaveCriticalSection(mem_time_timer_d.lock);`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_leave() {
    LeaveCriticalSection(&raw mut timer_lock)
}
/// `if (real_) InitializeCriticalSection(mem_time_timer_d.lock);`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_init_cs() {
    InitializeCriticalSection(&raw mut timer_lock)
}
/// `if (real_) DeleteCriticalSection(mem_time_timer_d.lock);`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_delete_cs() {
    DeleteCriticalSection(&raw mut timer_lock)
}
/// `if (real_) atexit(timer_close);`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_atexit_timer_close() {
    atexit(rs_mem_time_timer_close);
}
/// `int r = real_ || CLOCK_MISS ? (int)(unsigned int)__builtin_ia32_rdtsc() : ..;`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_rdtsc() -> c_int {
    core::arch::x86_64::_rdtsc() as u32 as c_int
}
/// `if (real_) MessageBoxA(NULL, text, "Error!", MB_TASKMODAL | MB_SETFOREGROUND);`
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_messagebox(text: *const c_char) {
    MessageBoxA(core::ptr::null_mut(), text, c"Error!".as_ptr(), 0x2000 | 0x10000);
}
