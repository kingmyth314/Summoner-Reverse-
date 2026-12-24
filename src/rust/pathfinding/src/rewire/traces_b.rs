//! What is left of modern/rust_traces_b.cpp and experimental/repro.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23;
//! compiled only with `retired_traces_b`): the public hooks of [Debug] FileTrace, SoundTrace, GlobalsImage and the repeatable runs
//! whose bodies are more than one call, and experimental/repro.cpp's variables. The comment above each body is the C++ line.
#![allow(clashing_extern_declarations, non_upper_case_globals)]
use core::ffi::{c_char, c_int, c_void};
#[path = "tables_traces_b.rs"]
mod tables; // tb_layout, tb_layout_count

// ---- experimental/repro.cpp's data ------------------------------------------------------------------------------------------------
/// `int exp_repro_frame;`: frames since the epoch (since the start before the first epoch)
#[no_mangle]
pub static mut exp_repro_frame: c_int = 0;
/// `int exp_repro_epochs;`
#[no_mangle]
pub static mut exp_repro_epochs: c_int = 0;
/// `int exp_repro_virtual;`: nonzero: FixedFrameTime is set (the virtual clock is on)
#[no_mangle]
pub static mut exp_repro_virtual: c_int = 0;
/// `float exp_repro_dt;`: FixedFrameTime in seconds, 0 = off
#[no_mangle]
pub static mut exp_repro_dt: f32 = 0.0;
/// `int exp_repro_ticker_base, exp_repro_realtime_base, exp_repro_unpaused_base;`: the tickers at the epoch
#[no_mangle]
pub static mut exp_repro_ticker_base: c_int = 0;
#[no_mangle]
pub static mut exp_repro_realtime_base: c_int = 0;
#[no_mangle]
pub static mut exp_repro_unpaused_base: c_int = 0;
/// `void (*exp_repro_tick_hook)(int frame);`
#[no_mangle]
pub static mut exp_repro_tick_hook: Option<unsafe extern "C" fn(c_int)> = None;
/// `void (*exp_repro_epoch_hook)();`
#[no_mangle]
pub static mut exp_repro_epoch_hook: Option<unsafe extern "C" fn()> = None;

extern "C" {
    #[link_name = "_Z10modern_logPKcz"]
    fn modern_log(fmt: *const c_char, ...);
    static file_slots: u8; // vsdk/unnamed_vfile_0x5128b0.cpp: file_slot file_slots[FILE_MAX_OPEN]
    fn rs_tb_rp_game_seed(drive: c_int, cpp: c_int) -> c_int;
    fn rs_tb_rp_clock_on(drive: c_int, cpp: c_int) -> c_int;
    fn rs_tb_rp_timer_get(drive: c_int, scale: c_int, cpp: c_int) -> c_int;
    fn rs_tb_rp_time_ms(drive: c_int, cpp: u32) -> u32;
    fn rs_tb_rp_frame_done(drive: c_int, reported: f32, ms: *mut c_int, cpp: c_int) -> c_int;
    fn rs_tb_rp_tick(drive: c_int);
    fn rs_tb_rp_epoch(drive: c_int);
    fn rs_tb_ft_file_close(slot: c_int);
    fn rs_tb_snd_frame();
    fn rs_tb_gi_open() -> c_int;
    fn rs_tb_gi_take_winmain();
    fn rs_tb_gi_frame_mark() -> c_int;
    fn rs_tb_gi_take_init();
    fn rs_tb_gi_close();
    fn rs_tb_gi_log(point: c_int);
    fn ds_trace_frame();
    fn modern_repro_stamp(fp: *mut c_void);
    fn rs_host_display_host() -> c_int;
    #[link_name = "_Z7exp_logPKcz"]
    fn exp_log(fmt: *const c_char, ...);
}

/// `int exp_repro_game_seed() { return rs_tb_rp_game_seed(1, 0); }`
#[export_name = "_Z19exp_repro_game_seedv"]
pub unsafe extern "C" fn exp_repro_game_seed() -> c_int {
    rs_tb_rp_game_seed(1, 0)
}
/// `int exp_repro_clock_on() { return rs_tb_rp_clock_on(1, 0); }`
#[export_name = "_Z18exp_repro_clock_onv"]
pub unsafe extern "C" fn exp_repro_clock_on() -> c_int {
    rs_tb_rp_clock_on(1, 0)
}
/// `int exp_repro_timer_get(int scale) { return rs_tb_rp_timer_get(1, scale, 0); }`
#[export_name = "_Z19exp_repro_timer_geti"]
pub unsafe extern "C" fn exp_repro_timer_get(scale: c_int) -> c_int {
    rs_tb_rp_timer_get(1, scale, 0)
}
/// `unsigned int exp_repro_time_ms() { return rs_tb_rp_time_ms(1, 0); }`
#[export_name = "_Z17exp_repro_time_msv"]
pub unsafe extern "C" fn exp_repro_time_ms() -> u32 {
    rs_tb_rp_time_ms(1, 0)
}
/// `bool exp_repro_frame_done(float reported, int *ms) { return rs_tb_rp_frame_done(1, reported, ms, 0) != 0; }`
#[export_name = "_Z20exp_repro_frame_donefPi"]
pub unsafe extern "C" fn exp_repro_frame_done(reported: f32, ms: *mut c_int) -> bool {
    rs_tb_rp_frame_done(1, reported, ms, 0) != 0
}
/// `void exp_repro_tick() { rs_tb_rp_tick(1); }`
#[export_name = "_Z14exp_repro_tickv"]
pub unsafe extern "C" fn exp_repro_tick() {
    rs_tb_rp_tick(1)
}
/// `void exp_repro_epoch() { rs_tb_rp_epoch(1); }`
#[export_name = "_Z15exp_repro_epochv"]
pub unsafe extern "C" fn exp_repro_epoch() {
    rs_tb_rp_epoch(1)
}

/// `rs_tb_ft_file_close(slot); .. if (slot >= 0 && slot < FILE_MAX_OPEN && (file_slots[slot].mode & FILE_WRITE))
/// modern_repro_stamp(file_slots[slot].fp);` ([Debug] FixedSeed: a written file's date is fixed; FILE_MAX_OPEN is 4)
#[export_name = "_Z20modern_ft_file_closei"]
pub unsafe extern "C" fn modern_ft_file_close(slot: c_int) {
    rs_tb_ft_file_close(slot);
    if (0..4).contains(&slot) {
        let s = (&raw const file_slots).cast::<crate::vfile::FileSlot>().add(slot as usize);
        if (*s).mode & crate::vfile::FILE_WRITE != 0 {
            modern_repro_stamp((*s).fp);
        }
    }
}
/// `ds_trace_frame(); .. if (tb_rust_traces() != 0) rs_tb_snd_frame();`
#[export_name = "_Z24modern_sound_trace_framev"]
pub unsafe extern "C" fn modern_sound_trace_frame() {
    ds_trace_frame();
    rs_tb_snd_frame();
}
/// `if (rs_tb_gi_open()) { rs_tb_gi_take_winmain(); rs_tb_gi_log(0); }`
#[export_name = "_Z28modern_globals_image_winmainv"]
pub unsafe extern "C" fn modern_globals_image_winmain() {
    if rs_tb_gi_open() != 0 {
        rs_tb_gi_take_winmain();
        rs_tb_gi_log(0);
    }
}
/// `if (rs_tb_gi_frame_mark()) { rs_tb_gi_take_init(); rs_tb_gi_close(); rs_tb_gi_log(1); }`
#[export_name = "_Z26modern_globals_image_framev"]
pub unsafe extern "C" fn modern_globals_image_frame() {
    if rs_tb_gi_frame_mark() != 0 {
        rs_tb_gi_take_init();
        rs_tb_gi_close();
        rs_tb_gi_log(1);
    }
}
/// `if (exp_repro_epoch_hook) exp_repro_epoch_hook();`
#[no_mangle]
pub unsafe extern "C" fn tb_call_epoch_hook() {
    if let Some(h) = exp_repro_epoch_hook {
        h()
    }
}
/// `if (exp_repro_tick_hook) exp_repro_tick_hook(frame);`
#[no_mangle]
pub unsafe extern "C" fn tb_call_tick_hook(frame: c_int) {
    if let Some(h) = exp_repro_tick_hook {
        h(frame)
    }
}
/// `exp_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn tb_exp_log(s: *const c_char) {
    exp_log(c"%s".as_ptr(), s)
}
/// `modern_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn tb_log(s: *const c_char) {
    modern_log(c"%s".as_ptr(), s)
}
/// `return modern_host() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn tb_host() -> c_int {
    (rs_host_display_host() != 0) as c_int
}
/// `return 1;` (RUST_TRACES_B_RETIRED: only the Rust writes)
#[no_mangle]
pub unsafe extern "C" fn tb_rust_traces() -> c_int {
    1
}
