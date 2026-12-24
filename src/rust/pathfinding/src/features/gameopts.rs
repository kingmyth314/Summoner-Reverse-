//! experimental/gameopts.cpp: SummonerFix's [Game] settings in the source (CameraZoomMax, SkipIntroMovies, InteractRange,
//! ContainerRange) and Print Screen as a Targa above 1024 lines (game-bugs C290). Read once, from GameInit.
use super::config::{ini_int, ini_string};
use super::pure;
use super::sys::*;
use super::host_cpp;
use core::ffi::c_char;

/// Read by hud_interact_nearest (new_hud.cpp), 5.0. The data of both hosts (the C++ declares it extern under RUST_HOST_FEATURES).
#[no_mangle]
pub static mut exp_interact_range: f32 = 5.0;
/// Read by world_mouse_frame (gametarget.cpp), 25.0 (5.0 squared).
#[no_mangle]
pub static mut exp_container_range_sq: f32 = 25.0;

unsafe fn gameopts_float(key: *const c_char) -> f32 {
    let mut buf = [0 as c_char; 32];
    ini_string(cs!("Game"), key, cs!(""), buf.as_mut_ptr(), 32);
    if buf[0] != 0 { atof(buf.as_ptr()) as f32 } else { 0.0 }
}

#[export_name = "_Z21exp_game_options_initv"]
pub unsafe extern "C" fn exp_game_options_init() {
    if host_cpp() {
        return (ft_cpp.exp_game_options_init.unwrap())();
    }
    let mut v = gameopts_float(cs!("CameraZoomMax"));
    if pure::gameopts_zoom_ok(v) {
        ft_set_camera_zoom_max(v);
        exp_log!(cs!("game options: camera zoom-out limit %.2f"), v as f64);
    }
    if ini_int(cs!("Game"), cs!("SkipIntroMovies"), 0) != 0 {
        ft_skip_intro_movies();
        exp_log!(cs!("game options: opening movies skipped"));
    }
    v = gameopts_float(cs!("InteractRange"));
    if v > 0.0 {
        exp_interact_range = v;
        exp_log!(cs!("game options: interaction range %.2f"), v as f64);
    }
    v = gameopts_float(cs!("ContainerRange"));
    if v > 0.0 {
        exp_container_range_sq = pure::gameopts_range_sq(v);
        exp_log!(cs!("game options: container range %.2f"), v as f64);
    }
    if ft_resolution_height() > 1024 {
        ft_set_print_screen_targa();
        exp_log!(cs!("game options: Print Screen as Targa (height above 1024, C290)"));
    }
}
