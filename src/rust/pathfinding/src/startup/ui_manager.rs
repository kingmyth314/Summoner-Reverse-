//! vsdk/unnamed_ui_manager_0x52f570.cpp's start-up objects: the tooltip timer (0x52f580) and the head of the window list
//! (0x52f5a0). The colour sets have constructors that store nothing, so clang makes no initialiser for them.
use super::*;

extern "C" {
    static mut ui_tooltip_timer: i32;
    static mut ui_window_sentinel: [u64; 0x568 / 8];
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_ui_manager() {
    ui_tooltip_timer = -1; // RealtimeTimer::RealtimeTimer
    ui_window(&raw mut ui_window_sentinel as *mut c_void);
}
