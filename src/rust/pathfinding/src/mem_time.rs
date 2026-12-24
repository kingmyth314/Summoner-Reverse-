//! Round 7 of the parallel Rust port (2026-12-16): the module mem_time, five units of the engine's OS layer as the
//! 64-bit experimental build compiles them (FIXED_BUILD and EXPERIMENTAL_BUILD branches included):
//! - vsdk/timer.cpp: the QueryPerformanceCounter clock (`timer_get`), its start-up (`timer_init`, the FIXED_BUILD G2
//!   shift of a counter above 4 GHz) and the TSC read;
//! - vsdk/timestamp.cpp: the game and real-time tickers and the `GameTimer` / `RealtimeTimer` methods (the
//!   constructors stay C++);
//! - vsdk/frametime.cpp: `FrameDone` (the measured frame with the FIXED_BUILD G1 limiter and the FrameRateCap carry,
//!   and the repeatable mode's virtual clock), the limits and the animation pause;
//! - vsdk/debug.cpp: `DebugError`'s message box and exit;
//! - vsdk/unnamed_debug_stubs_0x531c10.cpp: three empty hooks with callers.
//!
//! The data stays the C++'s (the units' tables `mem_time_*_d` of pointers); every call into the world (the clock, the
//! waits, the critical section, the repeatable mode, the error box, a file's int) goes through the glue's shims
//! `mem_time_w_*` (src/decomp/modern/rust_mem_time.cpp), which record or replay them in check mode. Integer
//! arithmetic wraps as the C++'s compiled code does (read in its x64 disassembly); floats follow
//! `-ffp-eval-method=double`: products and sums in f64, rounded to f32 at stores. Notes: src/rust/notes/mem_time.md.
#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]

use crate::glue::cvtt;
use core::ffi::{c_char, c_int};

// ---- Counters (the glue's report) ------------------------------------------------------------------------------------
pub const F_TIMER_CLOSE: usize = 0;
pub const F_TIMER_INIT: usize = 1;
pub const F_TIMER_GET: usize = 2;
pub const F_READ_TSC: usize = 3;
pub const F_UPDATE_TICKER: usize = 4;
pub const F_INC_PAUSE: usize = 5;
pub const F_DEC_PAUSE: usize = 6;
pub const F_GT_RESET: usize = 7;
pub const F_GT_SET_TIMEOUT: usize = 8;
pub const F_GT_SET_RANDOM: usize = 9;
pub const F_GT_INVALIDATE: usize = 10;
pub const F_GT_ELAPSED: usize = 11;
pub const F_GT_REMAINING: usize = 12;
pub const F_GT_ELAPSED_TIME: usize = 13;
pub const F_GT_VALID: usize = 14;
pub const F_GT_READ: usize = 15;
pub const F_GT_WRITE: usize = 16;
pub const F_RT_RESET: usize = 17;
pub const F_RT_SET_TIMEOUT: usize = 18;
pub const F_RT_SET_RANDOM: usize = 19;
pub const F_RT_INVALIDATE: usize = 20;
pub const F_RT_ELAPSED: usize = 21;
pub const F_RT_REMAINING: usize = 22;
pub const F_RT_ELAPSED_TIME: usize = 23;
pub const F_RT_VALID: usize = 24;
pub const F_FT_INITIALIZE: usize = 25;
pub const F_FRAME_DONE: usize = 26;
pub const F_FT_SET_LIMITS: usize = 27;
pub const F_FT_RESTORE_LIMITS: usize = 28;
pub const F_INC_ANIM_PAUSE: usize = 29;
pub const F_DEC_ANIM_PAUSE: usize = 30;
pub const F_DEBUG_DEACTIVATE_GR: usize = 31;
pub const F_DEBUG_ERROR: usize = 32;
pub const F_NOOP_FRAME_END: usize = 33;
pub const F_NOOP_CLEANUP: usize = 34;
pub const F_NOOP_DISP_RATE: usize = 35;
pub const F_COUNT: usize = 36;
/// Event: DebugError's text did not fit the C++'s 0x418-byte buffer (the C++ overruns its stack; the Rust cuts it).
pub const C_TEXT_OVERFLOW: usize = F_COUNT;
pub const C_COUNT: usize = F_COUNT + 1;
rs_counters!(rs_mem_time_counters, MemTimeCounters, C_COUNT);

// ---- The C++ data (the units' tables; layouts asserted in engine/rust/mem_time_rust.h) ---------------------------------
#[repr(C)]
pub struct TimerData {
    pub qpc_last: *mut i64,
    pub tsc_ticks: *mut i32,
    pub qpc_base: *mut i64,
    pub initialized: *mut bool,
    pub freq_low32: *mut u32,
    pub qpc_shift: *mut i32,
    pub lock: *mut u8,
}
#[repr(C)]
pub struct TsData {
    pub ticker: *mut i32,
    pub realtime: *mut i32,
    pub paused: *mut i32,
}
#[repr(C)]
pub struct FtData {
    pub actual: *mut f32,
    pub reported: *mut f32,
    pub fps: *mut f32,
    pub divisor: *mut f32,
    pub min: *mut f32,
    pub max: *mut f32,
    pub history_index: *mut i32,
    pub history: *mut f32,
    pub saved_min: *mut f32,
    pub saved_max: *mut f32,
    pub frames_rendered: *mut i32,
    pub ms_unpaused: *mut i32,
    pub previous_done_time: *mut i32,
    pub total_history: *mut f32,
    pub initialized: *mut bool,
    pub paused: *mut i32,
    pub anim_paused: *mut i32,
    pub ms_carry: *mut f32,
    pub repro_virtual: *mut i32,
    pub repro_dt: *mut f32,
    pub display_exact_ms: *mut i32,
}
const _: () = assert!(
    core::mem::size_of::<TimerData>() == 7 * 8 && core::mem::size_of::<TsData>() == 3 * 8 && core::mem::size_of::<FtData>() == 21 * 8
);

pub enum File {}

#[cfg(not(test))]
extern "C" {
    static mem_time_timer_d: TimerData;
    static mem_time_ts_d: TsData;
    static mem_time_ft_d: FtData;
    fn mem_time_w_clock_on() -> c_int;
    fn mem_time_w_repro_timer_get(scale: c_int) -> c_int;
    fn mem_time_w_qpc() -> i64;
    fn mem_time_w_qpf() -> i64;
    fn mem_time_w_enter();
    fn mem_time_w_leave();
    fn mem_time_w_init_cs();
    fn mem_time_w_delete_cs();
    #[cfg_attr(feature = "retired_mem_time", link_name = "Sleep")] fn mem_time_w_sleep(ms: c_int);
    fn mem_time_w_atexit_timer_close();
    fn mem_time_w_rdtsc() -> c_int;
    fn mem_time_w_frame_done(reported: f32, ms: *mut c_int) -> bool;
    #[cfg_attr(feature = "retired_mem_time", link_name = "rs_input_os_timer_wait")] fn mem_time_w_timer_wait(ms: c_int);
    #[cfg_attr(feature = "retired_mem_time", link_name = "rs_main_loop_mem_time_frametime_wait_us")] fn mem_time_w_wait_us(us: c_int);
    #[cfg_attr(feature = "retired_mem_time", link_name = "rs_gr2d_deactivate")] fn mem_time_w_gr_deactivate();
    fn mem_time_w_messagebox(text: *const c_char);
    #[cfg_attr(feature = "retired_mem_time", link_name = "exit")] fn mem_time_w_exit(code: c_int);
    fn mem_time_w_read_int(f: *mut File) -> c_int;
    #[cfg_attr(feature = "retired_mem_time", link_name = "rs_vfile_File_write_int")] fn mem_time_w_write_int(f: *mut File, v: c_int);
    #[cfg_attr(feature = "retired_mem_time", link_name = "rand")] fn mem_time_w_rand() -> c_int;
}
#[cfg(test)]
use test_env::*;

// timestamp.h
const MAX_TIME: i32 = 0x3ff1a100;
const HALF_MAX_TIME: i32 = MAX_TIME / 2;

// ---- timer.cpp ---------------------------------------------------------------------------------------------------------

/// 0x532820 timer_close: the atexit handler of timer_init.
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_timer_close() {
    count(F_TIMER_CLOSE);
    let d = &mem_time_timer_d;
    if *d.initialized {
        *d.initialized = false;
        mem_time_w_delete_cs();
    }
}

/// 0x532840 timer_init (FIXED_BUILD G2: the counter and the frequency scaled down until the frequency fits 32 bits).
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_timer_init() {
    count(F_TIMER_INIT);
    let d = &mem_time_timer_d;
    if *d.initialized {
        return;
    }
    let freq = mem_time_w_qpf();
    let mut shift: i32 = 0;
    while (freq >> shift) > 0xffff_ffff_i64 {
        shift += 1;
    }
    *d.qpc_shift = shift;
    *d.freq_low32 = (freq >> shift) as u32;
    *d.qpc_base = mem_time_w_qpc();
    *d.qpc_base >>= shift;
    *d.qpc_last = mem_time_w_qpc();
    *d.qpc_last >>= shift;
    mem_time_w_init_cs();
    let tsc = read_tsc();
    mem_time_w_sleep(250);
    read_tsc();
    mem_time_w_sleep(250);
    *d.tsc_ticks = read_tsc().wrapping_sub(tsc) / 2;
    *d.initialized = true;
    mem_time_w_atexit_timer_close();
}

/// 0x5328d0 timer_get: elapsed counter ticks * scale / frequency, the low 32 bits of the quotient. A counter that went
/// backwards becomes the new base. [Debug] FixedFrameTime: the virtual clock. A frequency of 0 divides by zero (the
/// C++ raises the CPU's divide fault; the Rust panics, which aborts).
unsafe fn timer_get(scale: i32) -> i32 {
    count(F_TIMER_GET);
    let d = &mem_time_timer_d;
    if !*d.initialized {
        return 0;
    }
    if mem_time_w_clock_on() != 0 {
        return mem_time_w_repro_timer_get(scale);
    }
    mem_time_w_enter();
    let reading = mem_time_w_qpc() >> *d.qpc_shift;
    if reading < *d.qpc_last {
        *d.qpc_base = reading;
    }
    let elapsed = reading.wrapping_sub(*d.qpc_base);
    *d.qpc_last = reading;
    mem_time_w_leave();
    let ticks = elapsed.wrapping_mul(scale as i64);
    ((ticks as u64) / (*d.freq_low32 as u64)) as u32 as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_timer_get(scale: c_int) -> c_int {
    timer_get(scale)
}

/// 0x5329b1 read_tsc: the low dword of the time stamp counter.
unsafe fn read_tsc() -> i32 {
    count(F_READ_TSC);
    mem_time_w_rdtsc()
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_read_tsc() -> c_int {
    read_tsc()
}

// ---- timestamp.cpp -----------------------------------------------------------------------------------------------------

/// The ticker add of UpdateTicker and SetTimeout (ms >= 0): past MAX_TIME the value wraps to the rest.
#[inline(always)]
fn tick_add(t: i32, ms: i32) -> i32 {
    let room = MAX_TIME.wrapping_sub(t);
    if ms > room {
        ms.wrapping_sub(room)
    } else {
        t.wrapping_add(ms)
    }
}

/// 0x5017f0 UpdateTicker: once per frame with the frame's milliseconds; the game ticker stands while paused.
unsafe fn update_ticker(ms: i32) {
    count(F_UPDATE_TICKER);
    let d = &mem_time_ts_d;
    if *d.paused == 0 {
        *d.ticker = tick_add(*d.ticker, ms);
    }
    *d.realtime = tick_add(*d.realtime, ms);
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_UpdateTicker(ms: c_int) {
    update_ticker(ms)
}
/// 0x501840
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_IncrementPauseCounter() {
    count(F_INC_PAUSE);
    *mem_time_ts_d.paused = (*mem_time_ts_d.paused).wrapping_add(1);
}
/// 0x501850
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_DecrementPauseCounter() {
    count(F_DEC_PAUSE);
    *mem_time_ts_d.paused = (*mem_time_ts_d.paused).wrapping_sub(1);
}

/// SetTimeout over a ticker: a negative timeout wraps below 0 to the top of the range.
#[inline(always)]
fn set_timeout(ticker: i32, ms: i32) -> i32 {
    if ms >= 0 {
        tick_add(ticker, ms)
    } else {
        let v = ticker.wrapping_add(ms);
        if v < 0 {
            v.wrapping_add(MAX_TIME)
        } else {
            v
        }
    }
}
/// elapsed over a ticker: invalid timers never elapse; half the wrap range decides the side.
#[inline(always)]
fn elapsed(v: i32, ticker: i32) -> bool {
    if v < 0 {
        return false;
    }
    if v > ticker {
        return v.wrapping_sub(ticker) > HALF_MAX_TIME;
    }
    ticker.wrapping_sub(v) <= HALF_MAX_TIME
}
#[inline(always)]
fn remaining(v: i32, ticker: i32) -> i32 {
    if v < 0 {
        return MAX_TIME;
    }
    if v > ticker {
        let d = v.wrapping_sub(ticker);
        if d > HALF_MAX_TIME {
            return d.wrapping_sub(MAX_TIME);
        }
        return d;
    }
    let d = ticker.wrapping_sub(v);
    if d > HALF_MAX_TIME {
        return v.wrapping_sub(ticker).wrapping_add(MAX_TIME);
    }
    d.wrapping_neg()
}
/// rand() % (max - min + 1) + min (rand drawn first). A range of 0 divides by zero (the C++ faults, the Rust aborts).
#[inline(always)]
unsafe fn random_timeout(min_ms: i32, max_ms: i32) -> i32 {
    let r = mem_time_w_rand();
    (r % max_ms.wrapping_sub(min_ms).wrapping_add(1)).wrapping_add(min_ms)
}

// GameTimer (Timestamp_ticker): 0x501870-0x5019c0. `t` is the timer's one int (value).
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_reset(t: *mut i32) {
    count(F_GT_RESET);
    *t = -1;
}
unsafe fn gt_set_timeout(t: *mut i32, ms: i32) {
    count(F_GT_SET_TIMEOUT);
    *t = set_timeout(*mem_time_ts_d.ticker, ms);
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_SetTimeout(t: *mut i32, ms: c_int) {
    gt_set_timeout(t, ms)
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_SetRandomTimeout(t: *mut i32, min_ms: c_int, max_ms: c_int) {
    count(F_GT_SET_RANDOM);
    gt_set_timeout(t, random_timeout(min_ms, max_ms));
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_invalidate(t: *mut i32) {
    count(F_GT_INVALIDATE);
    *t = -1;
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_elapsed(t: *const i32) -> bool {
    count(F_GT_ELAPSED);
    elapsed(*t, *mem_time_ts_d.ticker)
}
unsafe fn gt_remaining(t: *const i32) -> i32 {
    count(F_GT_REMAINING);
    remaining(*t, *mem_time_ts_d.ticker)
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_GetRemainingTime(t: *const i32) -> c_int {
    gt_remaining(t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_GetElapsedTime(t: *const i32) -> c_int {
    count(F_GT_ELAPSED_TIME);
    gt_remaining(t).wrapping_neg()
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_valid(t: *const i32) -> bool {
    count(F_GT_VALID);
    *t >= 0
}
/// 0x5019a0 GameTimer::read: a saved game's remaining time becomes a new timeout.
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_read(t: *mut i32, f: *mut File) {
    count(F_GT_READ);
    gt_set_timeout(t, mem_time_w_read_int(f));
}
/// 0x5019c0 GameTimer::write: the remaining time (taken before the file is touched).
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_gt_write(t: *const i32, f: *mut File) {
    count(F_GT_WRITE);
    let v = gt_remaining(t);
    mem_time_w_write_int(f, v);
}

// RealtimeTimer (Timestamp_realtime_ticker): 0x5019f0-0x501b10.
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_reset(t: *mut i32) {
    count(F_RT_RESET);
    *t = -1;
}
unsafe fn rt_set_timeout(t: *mut i32, ms: i32) {
    count(F_RT_SET_TIMEOUT);
    *t = set_timeout(*mem_time_ts_d.realtime, ms);
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_SetTimeout(t: *mut i32, ms: c_int) {
    rt_set_timeout(t, ms)
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_SetRandomTimeout(t: *mut i32, min_ms: c_int, max_ms: c_int) {
    count(F_RT_SET_RANDOM);
    rt_set_timeout(t, random_timeout(min_ms, max_ms));
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_invalidate(t: *mut i32) {
    count(F_RT_INVALIDATE);
    *t = -1;
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_elapsed(t: *const i32) -> bool {
    count(F_RT_ELAPSED);
    elapsed(*t, *mem_time_ts_d.realtime)
}
unsafe fn rt_remaining(t: *const i32) -> i32 {
    count(F_RT_REMAINING);
    remaining(*t, *mem_time_ts_d.realtime)
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_GetRemainingTime(t: *const i32) -> c_int {
    rt_remaining(t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_GetElapsedTime(t: *const i32) -> c_int {
    count(F_RT_ELAPSED_TIME);
    rt_remaining(t).wrapping_neg()
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_rt_valid(t: *const i32) -> bool {
    count(F_RT_VALID);
    *t >= 0
}

// ---- frametime.cpp -----------------------------------------------------------------------------------------------------

const F_1_30: u32 = 0x3d088889; // 1.0f / 30.0f
const F_1_120: u32 = 0x3c088889; // 1.0f / 120.0f

/// 0x5014b0 frametime_initialize.
unsafe fn frametime_initialize() {
    count(F_FT_INITIALIZE);
    let d = &mem_time_ft_d;
    *d.actual = f32::from_bits(F_1_30);
    *d.reported = f32::from_bits(F_1_30);
    *d.fps = 30.0;
    *d.frames_rendered = 0;
    *d.ms_unpaused = 0;
    *d.divisor = 1.0;
    *d.min = f32::from_bits(F_1_120);
    *d.max = 0.25;
    *d.previous_done_time = 0;
    *d.history_index = -1;
    *d.total_history = 0.0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_frametime_initialize() {
    frametime_initialize()
}

/// 0x501510 FrameDone, as the 64-bit experimental build compiles it: [Debug] FixedFrameTime's virtual frame, or the
/// measured frame with the FIXED_BUILD G1 limiter (wait until one minimum frame after the frame's start), the clamps,
/// the 16-frame history and fps, the divisor, and the milliseconds for the tickers (with [Experimental]
/// FrameRateCap's carried fraction). The float forms are the x64 code's (read in its disassembly, 2026-12-16):
/// `delta * 0.000001f` is an f64 product with the float constant widened; the history sum is three terms in f64
/// rounded once; `frames / total` in f64; the carry's `exact * 1000 + carry` in f64 rounded to f32, truncated as f32.
unsafe fn frame_done() {
    count(F_FRAME_DONE);
    let d = &mem_time_ft_d;
    if !*d.initialized {
        frametime_initialize();
        *d.initialized = true;
    }

    // [Debug] FixedFrameTime (experimental/repro.cpp): every game frame takes exactly exp_repro_dt.
    if *d.repro_virtual != 0 {
        let mut ms: c_int = 0;
        if *d.paused == 0 && mem_time_w_frame_done(*d.repro_dt, &mut ms) {
            let dt = *d.repro_dt; // read again after the call, as the C++ does
            *d.actual = dt;
            *d.reported = dt;
            *d.fps = (1.0f64 / dt as f64) as f32;
            *d.frames_rendered = (*d.frames_rendered).wrapping_add(1);
            update_ticker(ms);
            if *d.anim_paused == 0 {
                *d.ms_unpaused = (*d.ms_unpaused).wrapping_add(ms);
            }
        }
        return;
    }
    if *d.paused != 0 {
        return;
    }
    let now = timer_get(1000000);
    let delta = if now < *d.previous_done_time {
        if now < 0 {
            cvtt(*d.reported as f64 * 1000000.0)
        } else {
            now
        }
    } else {
        now.wrapping_sub(*d.previous_done_time)
    };
    *d.previous_done_time = now;

    *d.actual = (delta as f64 * (0.000001f32 as f64)) as f32;
    *d.reported = *d.actual;

    if *d.actual < *d.min {
        // FIXED_BUILD G1 FrameLimiter: wait until the frame's end, start the next frame there.
        let min_us = cvtt(*d.min as f64 * 1000000.0);
        let target = now.wrapping_add(min_us).wrapping_sub(delta);
        // The wrapped difference decides (2026-12-17): until then the C++ compiled `remain <= 0` as the signed
        // compare target <= t, which skipped the wait for a few frames when target wrapped past INT_MAX and the
        // clock had not (35.8 minutes after start); the C++ now subtracts in unsigned arithmetic, as here.
        // `remain > 1500` stays an unsigned compare of the wrapped difference, as compiled.
        loop {
            let t = timer_get(1000000);
            let remain = target.wrapping_sub(t);
            // Never more than one minimum frame (as the C++): only an impossible previous_done_time asks for more.
            if remain <= 0 || remain > min_us {
                break;
            }
            if remain as u32 > 1500 {
                mem_time_w_wait_us(remain.wrapping_sub(1000));
            } else {
                mem_time_w_timer_wait(0);
            }
        }
        *d.previous_done_time = target;
        *d.reported = *d.min;
    } else if *d.actual > *d.max {
        *d.reported = *d.max;
    }

    if *d.history_index == -1 {
        for k in 0..16 {
            *d.history.add(k) = 0.0;
        }
        *d.history_index = 0;
        *d.total_history = 0.0;
    }
    // (the index is used as the C++ uses it: no range check)
    let slot = d.history.offset(*d.history_index as isize);
    *d.total_history = ((*d.total_history as f64 - *slot as f64) + *d.reported as f64) as f32;
    *slot = *d.reported;
    *d.history_index = (*d.history_index).wrapping_add(1).wrapping_rem(16);

    let total = *d.total_history;
    if total != 0.0 {
        if *d.frames_rendered >= 16 {
            *d.fps = (16.0f64 / total as f64) as f32;
        } else {
            *d.fps = (*d.frames_rendered as f64 / total as f64) as f32;
        }
    } else {
        *d.fps = 0.0;
    }

    *d.reported = (*d.reported as f64 / *d.divisor as f64) as f32;
    *d.frames_rendered = (*d.frames_rendered).wrapping_add(1);

    // Experimental FrameRateCap (experimental/display.cpp): the millisecond fraction is carried to the next frame.
    let ms;
    if *d.display_exact_ms != 0 {
        let exact = (*d.reported as f64 * 1000.0 + *d.ms_carry as f64) as f32;
        ms = cvtt(exact as f64);
        *d.ms_carry = (exact as f64 - ms as f32 as f64) as f32;
    } else {
        ms = cvtt(*d.reported as f64 * 1000.0);
    }
    update_ticker(ms);
    if *d.anim_paused == 0 {
        *d.ms_unpaused = (*d.ms_unpaused).wrapping_add(ms);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_FrameDone() {
    frame_done()
}

/// 0x5016f0 frametime_set_limits: the smaller value becomes the minimum (bits copied as they are).
unsafe fn set_limits(a: f32, b: f32) {
    count(F_FT_SET_LIMITS);
    let d = &mem_time_ft_d;
    if a < b {
        *d.min = a;
        *(d.max as *mut u32) = b.to_bits();
    } else {
        *d.max = a;
        *(d.min as *mut u32) = b.to_bits();
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_frametime_set_limits(a: f32, b: f32) {
    set_limits(a, b)
}
/// 0x501780 frametime_restore_limits (after a cutscene).
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_frametime_restore_limits() {
    count(F_FT_RESTORE_LIMITS);
    let d = &mem_time_ft_d;
    set_limits(*d.saved_min, *d.saved_max);
}
/// 0x5017d0
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_increase_animation_pause_counter() {
    count(F_INC_ANIM_PAUSE);
    *mem_time_ft_d.anim_paused = (*mem_time_ft_d.anim_paused).wrapping_add(1);
}
/// 0x5017e0
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_decrease_animation_pause_counter() {
    count(F_DEC_ANIM_PAUSE);
    *mem_time_ft_d.anim_paused = (*mem_time_ft_d.anim_paused).wrapping_sub(1);
}

// ---- debug.cpp ---------------------------------------------------------------------------------------------------------

/// 0x531ca0 debug_error_deactivate_gr.
unsafe fn deactivate_gr() {
    count(F_DEBUG_DEACTIVATE_GR);
    mem_time_w_gr_deactivate();
}
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_debug_error_deactivate_gr() {
    deactivate_gr()
}

/// A text buffer of the C++'s size (char text[0x418]); what does not fit is cut (counted), where the C++'s
/// sprintf / strcat would overrun the stack.
const TEXT_CAP: usize = 0x418;
struct Text {
    b: [u8; TEXT_CAP],
    n: usize,
    cut: bool,
}
impl Text {
    fn put(&mut self, s: &[u8]) {
        for &c in s {
            if self.n + 1 < TEXT_CAP {
                self.b[self.n] = c;
                self.n += 1;
            } else {
                self.cut = true;
            }
        }
    }
    unsafe fn put_c(&mut self, s: *const c_char) {
        if s.is_null() {
            self.put(b"(null)"); // the UCRT's %s of NULL
            return;
        }
        let mut p = s as *const u8;
        while *p != 0 {
            self.put(core::slice::from_ref(&*p));
            p = p.add(1);
        }
    }
    fn put_int(&mut self, v: i32) {
        let mut digits = [0u8; 11];
        let mut k = 0;
        let mut u = (v as i64).unsigned_abs();
        loop {
            digits[k] = b'0' + (u % 10) as u8;
            k += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        if v < 0 {
            self.put(b"-");
        }
        while k > 0 {
            k -= 1;
            self.put(&digits[k..k + 1]);
        }
    }
}

/// 0x531cb0 DebugError: "Error: <msg> / File: <file> - Line: <line>" and the fixed advice in a task-modal box, then
/// exit(1). (In check mode the shims only record; the function then returns to the glue.)
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_DebugError(file: *const c_char, line: c_int, msg: *const c_char) {
    count(F_DEBUG_ERROR);
    let mut t = Text { b: [0; TEXT_CAP], n: 0, cut: false };
    t.put(b"Error: ");
    t.put_c(msg);
    t.put(b"\nFile: ");
    t.put_c(file);
    t.put(b" - Line: ");
    t.put_int(line);
    t.put(b"\n\n");
    t.put(b"A critical error has occurred and the program cannot continue.\nPress OK to exit the program\n");
    if t.cut {
        count(C_TEXT_OVERFLOW);
    }
    t.b[t.n] = 0;
    deactivate_gr();
    mem_time_w_messagebox(t.b.as_ptr() as *const c_char);
    mem_time_w_exit(1);
}

// ---- unnamed_debug_stubs_0x531c10.cpp: compiled-out hooks ----------------------------------------------------------------
/// 0x531c70 (FrameEnd, multiplayer with the debug flag)
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_debug_noop_frame_end(_a: c_int, _b: c_int, _c: c_int) {
    count(F_NOOP_FRAME_END);
}
/// 0x531c80 (game_cleanup)
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_debug_noop_cleanup() {
    count(F_NOOP_CLEANUP);
}
/// 0x531c90 (cmd_disp_rate)
#[no_mangle]
pub unsafe extern "C" fn rs_mem_time_debug_noop_disp_rate(_a: c_int, _name: *const c_char, _display: u8) {
    count(F_NOOP_DISP_RATE);
}

// ---- cargo test: stand-ins for the C++ data and the glue's shims (the game's build links the real ones) ---------------

#[cfg(test)]
#[allow(static_mut_refs, non_upper_case_globals)]
mod test_env {
    use super::{File, FtData, TimerData, TsData};
    use core::ffi::{c_char, c_int};
    pub static mut QPC_LAST: i64 = 0;
    pub static mut TSC_TICKS: i32 = 0;
    pub static mut QPC_BASE: i64 = 0;
    pub static mut TIMER_INIT: bool = false;
    pub static mut FREQ: u32 = 0;
    pub static mut SHIFT: i32 = 0;
    pub static mut LOCK: [u8; 40] = [0; 40];
    pub static mut TICKER: i32 = 1;
    pub static mut REALTIME: i32 = 1;
    pub static mut PAUSED: i32 = 0;
    pub static mut FT: [f32; 6] = [0.0; 6];
    pub static mut HIST: [f32; 16] = [0.0; 16];
    pub static mut FT_I: [i32; 8] = [0; 8];
    pub static mut FT_F: [f32; 4] = [0.0; 4];
    pub static mut FT_B: bool = false;
    pub static mut REPRO_DT: f32 = 0.0;
    pub struct Sync<T>(pub T);
    unsafe impl<T> core::marker::Sync for Sync<T> {}
    impl<T> core::ops::Deref for Sync<T> {
        type Target = T;
        fn deref(&self) -> &T {
            &self.0
        }
    }
    pub static mem_time_timer_d: Sync<TimerData> = unsafe {
        Sync(TimerData {
            qpc_last: &raw mut QPC_LAST,
            tsc_ticks: &raw mut TSC_TICKS,
            qpc_base: &raw mut QPC_BASE,
            initialized: &raw mut TIMER_INIT,
            freq_low32: &raw mut FREQ,
            qpc_shift: &raw mut SHIFT,
            lock: &raw mut LOCK as *mut u8,
        })
    };
    pub static mem_time_ts_d: Sync<TsData> = Sync(TsData { ticker: &raw mut TICKER, realtime: &raw mut REALTIME, paused: &raw mut PAUSED });
    pub static mem_time_ft_d: Sync<FtData> = unsafe {
        let f = &raw mut FT as *mut f32;
        let i = &raw mut FT_I as *mut i32;
        let g = &raw mut FT_F as *mut f32;
        Sync(FtData {
            actual: f,
            reported: f.add(1),
            fps: f.add(2),
            divisor: f.add(3),
            min: f.add(4),
            max: f.add(5),
            history_index: i,
            history: &raw mut HIST as *mut f32,
            saved_min: g,
            saved_max: g.add(1),
            frames_rendered: i.add(1),
            ms_unpaused: i.add(2),
            previous_done_time: i.add(3),
            total_history: g.add(2),
            initialized: &raw mut FT_B,
            paused: i.add(4),
            anim_paused: i.add(5),
            ms_carry: g.add(3),
            repro_virtual: i.add(6),
            repro_dt: &raw mut REPRO_DT,
            display_exact_ms: i.add(7),
        })
    };
    // A scripted clock: each QPC read returns the next value; waits are logged.
    pub static mut CLOCK: [i64; 64] = [0; 64];
    pub static mut CLOCK_N: usize = 0;
    pub static mut WAITS: [i32; 64] = [0; 64];
    pub static mut WAITS_N: usize = 0;
    pub static mut RAND_NEXT: c_int = 0;
    pub unsafe fn mem_time_w_clock_on() -> c_int {
        0
    }
    pub unsafe fn mem_time_w_repro_timer_get(_s: c_int) -> c_int {
        0
    }
    pub unsafe fn mem_time_w_qpc() -> i64 {
        let v = CLOCK[CLOCK_N.min(63)];
        CLOCK_N += 1;
        v
    }
    pub unsafe fn mem_time_w_qpf() -> i64 {
        10_000_000
    }
    pub unsafe fn mem_time_w_enter() {}
    pub unsafe fn mem_time_w_leave() {}
    pub unsafe fn mem_time_w_init_cs() {}
    pub unsafe fn mem_time_w_delete_cs() {}
    pub unsafe fn mem_time_w_sleep(_ms: c_int) {}
    pub unsafe fn mem_time_w_atexit_timer_close() {}
    pub unsafe fn mem_time_w_rdtsc() -> c_int {
        0
    }
    pub unsafe fn mem_time_w_frame_done(_r: f32, ms: *mut c_int) -> bool {
        *ms = 16;
        true
    }
    pub unsafe fn mem_time_w_timer_wait(ms: c_int) {
        WAITS[WAITS_N.min(63)] = -ms - 1;
        WAITS_N += 1;
    }
    pub unsafe fn mem_time_w_wait_us(us: c_int) {
        WAITS[WAITS_N.min(63)] = us;
        WAITS_N += 1;
    }
    pub unsafe fn mem_time_w_gr_deactivate() {}
    pub unsafe fn mem_time_w_messagebox(_t: *const c_char) {}
    pub unsafe fn mem_time_w_exit(_c: c_int) {}
    pub unsafe fn mem_time_w_read_int(_f: *mut File) -> c_int {
        0
    }
    pub unsafe fn mem_time_w_write_int(_f: *mut File, _v: c_int) {}
    pub unsafe fn mem_time_w_rand() -> c_int {
        RAND_NEXT
    }
}

#[cfg(test)]
#[allow(static_mut_refs)]
mod tests {
    use super::test_env::*;
    use super::*;

    #[test]
    fn timers_wrap() {
        // SetTimeout past MAX_TIME wraps to the rest; negative timeouts wrap below 0 to the top.
        assert_eq!(set_timeout(MAX_TIME - 10, 25), 15);
        assert_eq!(set_timeout(5, -10), MAX_TIME - 5);
        assert!(!elapsed(-1, 100));
        assert!(elapsed(100, 100));
        assert!(!elapsed(101, 100));
        // a value far ahead counts as long past (half the range decides)
        assert!(elapsed(HALF_MAX_TIME + 200, 100));
        assert_eq!(remaining(-1, 0), MAX_TIME);
        assert_eq!(remaining(150, 100), 50);
        assert_eq!(remaining(100, 150), -50);
        assert_eq!(remaining(HALF_MAX_TIME + 200, 100), HALF_MAX_TIME + 100 - MAX_TIME);
        assert_eq!(remaining(10, MAX_TIME - 10), 20 - MAX_TIME + MAX_TIME);
    }

    #[test]
    fn debug_error_text_cut() {
        // A text past the C++'s 0x418 bytes (where its sprintf overruns the stack) is cut and counted, never overrun.
        unsafe {
            let long = [b'x'; 1200];
            let mut msg = [0u8; 1201];
            msg[..1200].copy_from_slice(&long);
            let before = rs_mem_time_counters.0[C_TEXT_OVERFLOW];
            rs_mem_time_DebugError(b"f.cpp\0".as_ptr() as *const c_char, -12, msg.as_ptr() as *const c_char);
            assert_eq!(rs_mem_time_counters.0[C_TEXT_OVERFLOW], before + 1);
            let mut t = Text { b: [0; TEXT_CAP], n: 0, cut: false };
            t.put_int(i32::MIN);
            t.put(b" ");
            t.put_c(core::ptr::null());
            assert_eq!(&t.b[..t.n], b"-2147483648 (null)");
        }
    }

    #[test]
    fn frame_done_scripted_clock() {
        unsafe {
            // timer: 1 MHz counter, base 0
            TIMER_INIT = true;
            FREQ = 1_000_000;
            SHIFT = 0;
            QPC_BASE = 0;
            QPC_LAST = 0;
            FT_B = false;
            // frame 1: now = 20000 us (a 20 ms frame: no limiter, no clamp)
            CLOCK = [0; 64];
            CLOCK[0] = 20_000;
            CLOCK_N = 0;
            frame_done();
            assert_eq!(*mem_time_ft_d.previous_done_time, 20_000);
            assert_eq!((*mem_time_ft_d.actual).to_bits(), ((20_000f64 * (0.000001f32 as f64)) as f32).to_bits());
            assert_eq!(*mem_time_ft_d.frames_rendered, 1);
            assert_eq!(TICKER, 1 + 19); // 0.02f * 1000 is 19.99999955: the tickers get 19 ms
            // frame 2: now = 22000 (2 ms: under 1/120 s), the limiter reads 22500 (wait_us), 27000 (yield), 29000 (done)
            CLOCK_N = 0;
            CLOCK[0] = 22_000;
            CLOCK[1] = 22_500;
            CLOCK[2] = 27_000;
            CLOCK[3] = 29_000;
            WAITS_N = 0;
            frame_done();
            let min_us = cvtt(f32::from_bits(F_1_120) as f64 * 1000000.0);
            assert_eq!(*mem_time_ft_d.previous_done_time, 20_000 + min_us);
            assert_eq!(WAITS[0], 20_000 + min_us - 22_500 - 1000);
            assert_eq!(WAITS[1], -1); // timer_wait(0)
            assert_eq!(*mem_time_ft_d.reported, f32::from_bits(F_1_120));
        }
    }
}
