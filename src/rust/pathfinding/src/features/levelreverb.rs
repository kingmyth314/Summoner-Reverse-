//! experimental/levelreverb.cpp: [Experimental] LevelReverb, each level's <level>.eax read through the game's File class (disk,
//! then packfiles) when level_parse_table found no loose file (game-bugs K261).
use super::config::ini_int;
use super::pure;
use super::sys::*;
use super::host_cpp;
use core::ffi::{c_char, c_int, c_void};

static mut ENABLED: c_int = -1;

#[export_name = "_Z16exp_level_reverbPKc"]
pub unsafe extern "C" fn exp_level_reverb(name: *const c_char) {
    if host_cpp() {
        return (ft_cpp.exp_level_reverb.unwrap())(name);
    }
    if ENABLED < 0 {
        ENABLED = ini_int(cs!("Experimental"), cs!("LevelReverb"), 0);
    }
    if ENABLED == 0 {
        return;
    }
    let mut text = [0 as c_char; 512];
    let mut n: c_int = 0;
    if ft_reverb_read(name, text.as_mut_ptr(), 512 - 1, &mut n) == 0 {
        exp_log!(cs!("LevelReverb: %s not found"), name);
        return;
    }
    text[if n > 0 { n as usize } else { 0 }] = 0;

    let mut v = [0u32; 14];
    let got = pure::reverb_parse(text.as_ptr(), &mut v);
    if got != 14 {
        exp_log!(cs!("LevelReverb: %s: %d of 14 values"), name, got);
        return;
    }
    let mut p: EaxListenerProps = core::mem::transmute(v);
    let file_flags = p.dw_flags;
    p.dw_flags = pure::reverb_flags(file_flags);
    let on = ft_snd_is_eax_enabled() != 0;
    exp_log!(cs!("LevelReverb: %s: room %d, decay %.2f s, environment %u, size %.1f, flags 0x%x (file 0x%x)%s"), name, p.l_room,
            p.fl_decay_time as f64, p.dw_environment, p.fl_environment_size as f64, p.dw_flags, file_flags,
            if on { cs!(", set") } else { cs!(", EAX off: not set") });
    if on {
        ft_eax_set_listener_props(&mut p as *mut EaxListenerProps as *mut c_void);
    }
}
