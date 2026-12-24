//! Written by tools/retired-tables.mjs from the objects of a --rust build; do not edit (--check compares). The tables the C++ glue of
//! this module fills with the compiler's offsetof, sizeof and addresses, for the --retire build, which has no glue.
#![allow(non_upper_case_globals, dead_code)]

/// Words of 8 bytes: an address, a string or a number.
#[repr(C, align(16))]
pub struct Table<const N: usize>([*const u8; N]);
unsafe impl<const N: usize> Sync for Table<N> {}
const fn n(v: usize) -> *const u8 {
    core::ptr::without_provenance(v)
}
const fn s(v: &'static core::ffi::CStr) -> *const u8 {
    v.as_ptr().cast()
}
const fn a(v: *const u8, off: isize) -> *const u8 {
    v.wrapping_offset(off)
}

extern "C" {
    #[link_name = "timer_qpc_last"] static d0: u8;
    #[link_name = "timer_tsc_ticks"] static d1: u8;
    #[link_name = "timer_qpc_base"] static d2: u8;
    #[link_name = "timer_initialized"] static d3: u8;
    #[link_name = "timer_qpc_freq_low32"] static d4: u8;
    #[link_name = "vsdk_timer$_ZL15timer_qpc_shift"] static d5: u8;
    #[link_name = "timer_lock"] static d6: u8;
    #[link_name = "Timestamp_ticker"] static d7: u8;
    #[link_name = "Timestamp_realtime_ticker"] static d8: u8;
    #[link_name = "vsdk_timestamp$_ZL16Timestamp_paused"] static d9: u8;
    #[link_name = "actual_frametime"] static d10: u8;
    #[link_name = "reported_frametime"] static d11: u8;
    #[link_name = "fps"] static d12: u8;
    #[link_name = "frametime_divisor"] static d13: u8;
    #[link_name = "min_reported_frametime"] static d14: u8;
    #[link_name = "max_reported_frametime"] static d15: u8;
    #[link_name = "vsdk_frametime$_ZL23frametime_history_index"] static d16: u8;
    #[link_name = "vsdk_frametime$_ZL17frametime_history"] static d17: u8;
    #[link_name = "vsdk_frametime$_ZL19frametime_saved_min"] static d18: u8;
    #[link_name = "vsdk_frametime$_ZL19frametime_saved_max"] static d19: u8;
    #[link_name = "vsdk_frametime$_ZL15frames_rendered"] static d20: u8;
    #[link_name = "milliseconds_unpaused"] static d21: u8;
    #[link_name = "vsdk_frametime$_ZL18previous_done_time"] static d22: u8;
    #[link_name = "vsdk_frametime$_ZL23total_history_frametime"] static d23: u8;
    #[link_name = "vsdk_frametime$_ZL21Frametime_initialized"] static d24: u8;
    #[link_name = "vsdk_frametime$_ZL16Frametime_paused"] static d25: u8;
    #[link_name = "vsdk_frametime$_ZL22Animation_timer_paused"] static d26: u8;
    #[link_name = "vsdk_frametime$_ZL18frametime_ms_carry"] static d27: u8;
    #[link_name = "exp_repro_virtual"] static d28: u8;
    #[link_name = "exp_repro_dt"] static d29: u8;
    #[link_name = "exp_display_exact_ms"] static d30: u8;
}

/// vsdk/timer.cpp's `mem_time_timer_d`: the addresses of the timer's variables (vsdk_timer.obj).
#[no_mangle]
pub static mem_time_timer_d: Table<7> = Table([
    a(&raw const d0, 0),
    a(&raw const d1, 0),
    a(&raw const d2, 0),
    a(&raw const d3, 0),
    a(&raw const d4, 0),
    a(&raw const d5, 0),
    a(&raw const d6, 0),
]);

/// vsdk/timestamp.cpp's `mem_time_ts_d`: the tickers (vsdk_timestamp.obj).
#[no_mangle]
pub static mem_time_ts_d: Table<3> = Table([
    a(&raw const d7, 0),
    a(&raw const d8, 0),
    a(&raw const d9, 0),
]);

/// vsdk/frametime.cpp's `mem_time_ft_d`: the frame time's variables (vsdk_frametime.obj).
#[no_mangle]
pub static mem_time_ft_d: Table<21> = Table([
    a(&raw const d10, 0),
    a(&raw const d11, 0),
    a(&raw const d12, 0),
    a(&raw const d13, 0),
    a(&raw const d14, 0),
    a(&raw const d15, 0),
    a(&raw const d16, 0),
    a(&raw const d17, 0),
    a(&raw const d18, 0),
    a(&raw const d19, 0),
    a(&raw const d20, 0),
    a(&raw const d21, 0),
    a(&raw const d22, 0),
    a(&raw const d23, 0),
    a(&raw const d24, 0),
    a(&raw const d25, 0),
    a(&raw const d26, 0),
    a(&raw const d27, 0),
    a(&raw const d28, 0),
    a(&raw const d29, 0),
    a(&raw const d30, 0),
]);
