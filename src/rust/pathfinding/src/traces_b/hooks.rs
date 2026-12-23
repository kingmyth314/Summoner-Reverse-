//! The call hooks around the sound library (round 15 stage 1, harness, 2026-12-23; src/rust/notes/harness_r15.md): the public names
//! of the 51 functions modern/sound_trace.cpp wrapped, each logging its call ([Debug] SoundTrace, `sound.rs`) around the body
//! `cpp_<name>` (the name modern/sound_trace.h gives the body in its unit; the Rust glue or the C++ reference defines it).
//!
//! `[Debug] RustTraces`: 0, the C++ hook alone (`cpp_hook_<name>`, which logs and calls the body); 1, this hook around the body; 2,
//! this hook around the C++ hook, so that each side takes its own arguments, depth and result from the same call and the two
//! files must be equal. Under `retired_traces_b` there is no C++ hook: always this one around the body.
//!
//! Eight have no caller in the game, the C++ or the Rust; their bodies leave with their modules (retire_c), so these hooks do too:
//! the `any(..)` features below.
//!
//! `[Debug] RustHarnessFault=5` (test only): `snd_set_volume`'s volume left out of this side's log.
#![cfg_attr(feature = "retired_traces_b", allow(unused_imports))]
use super::sound::*;
use super::sys::tb_rust_traces;
use core::ffi::{c_char, c_int, c_void};

const NULL: *const c_void = core::ptr::null();

#[inline(always)]
unsafe fn arg_i(k: c_int, v: c_int) {
    rs_tb_snd_arg(k, v as i64, 0.0, NULL, 0)
}
#[inline(always)]
unsafe fn arg_p(k: c_int, p: *const c_void, n: usize) {
    rs_tb_snd_arg(k, 0, 0.0, p, n)
}
/// vsdk/snd/ds.h EAXLISTENERPROPERTIES (its LAYOUT_CHECK and sound_lib_rust.h assert the size).
const EAX_PROPS: usize = 0x38;

// One argument in the log, by its kind (the C++ sl_call's methods).
macro_rules! arg {
    (skip $v:ident) => {
        let _ = $v;
    };
    (i $v:ident) => { arg_i(A_I, $v) };
    (b $v:ident) => { arg_i(A_B, $v as c_int) };
    (f $v:ident) => { rs_tb_snd_arg(A_F, 0, $v, NULL, 0) };
    (sig $v:ident) => { arg_i(A_SIG, $v) };
    (em $v:ident) => { arg_i(A_EM, $v) };
    (h $v:ident) => { arg_i(A_H, $v) };
    (v3 $v:ident) => { arg_p(A_V3, $v as *const c_void, 0) };
    (str $v:ident) => { arg_p(A_STR, $v as *const c_void, 0) };
    (file $v:ident) => { arg_p(A_FILE, $v as *const c_void, 0) };
    (props $v:ident) => { arg_p(A_BYTES, $v as *const c_void, EAX_PROPS) };
    // a matrix: its three vectors, or one null
    (mat $v:ident) => {
        if $v.is_null() {
            arg_p(A_V3, NULL, 0)
        } else {
            for k in 0..3 {
                arg_p(A_V3, ($v as *const f32).add(3 * k) as *const c_void, 0)
            }
        }
    };
    (vol $v:ident) => {
        if !fault_volume() {
            rs_tb_snd_arg(A_F, 0, $v, NULL, 0)
        }
    };
}
macro_rules! result {
    (none $r:ident $($p:ident)*) => {};
    (i $r:ident $($p:ident)*) => { rs_tb_snd_result(R_I, $r as i64, 0.0, NULL) };
    (b $r:ident $($p:ident)*) => { rs_tb_snd_result(R_B, $r as i64, 0.0, NULL) };
    (f $r:ident $($p:ident)*) => { rs_tb_snd_result(R_F, 0, $r, NULL) };
    (sig $r:ident $($p:ident)*) => { rs_tb_snd_result(R_SIG, $r as i64, 0.0, NULL) };
    (em $r:ident $($p:ident)*) => { rs_tb_snd_result(R_EM, $r as i64, 0.0, NULL) };
    (h $r:ident $($p:ident)*) => { rs_tb_snd_result(R_H, $r as i64, 0.0, NULL) };
    // snd_get_frequency: the result, and the frequency only when the call wrote it
    (freq $r:ident $sig:ident $freq:ident) => { rs_tb_snd_result(R_FREQ, $r as i64, 0.0, $freq as *const c_void) };
}

fn fault_volume() -> bool {
    #[cfg(feature = "repro_host")]
    {
        crate::repro_host::fault() == 5
    }
    #[cfg(not(feature = "repro_host"))]
    {
        false
    }
}

// hook!(name, public symbol, body symbol, C++ hook, logged name, (parameters: type = kind) -> type = kind)
macro_rules! hook {
    ($(#[$m:meta])* $name:ident, $public:literal, $body:literal, $hook:literal, $log:literal,
     ($($p:ident : $t:ty = $k:ident),*) -> $r:ty = $rk:ident) => {
        $(#[$m])*
        #[export_name = $public]
        pub unsafe extern "C" fn $name($($p: $t),*) -> $r {
            extern "C" {
                #[link_name = $body]
                fn body($($p: $t),*) -> $r;
            }
            #[cfg(not(feature = "retired_traces_b"))]
            let (mode, body): (c_int, unsafe extern "C" fn($($t),*) -> $r) = {
                extern "C" {
                    #[link_name = $hook]
                    fn cpp_hook($($p: $t),*) -> $r;
                }
                let m = tb_rust_traces();
                if m == 1 { (m, body) } else { (m, cpp_hook) }
            };
            #[cfg(feature = "retired_traces_b")]
            let mode = 1;
            if mode == 0 || rs_tb_snd_begin(concat!($log, "\0").as_ptr() as *const c_char) == 0 {
                return body($($p),*);
            }
            $(arg!($k $p);)*
            let r = body($($p),*);
            result!($rk r $($p)*);
            rs_tb_snd_end();
            r
        }
    };
}

type V = *const c_void;
type M = *mut c_void;
type S = *const c_char;

// ---- the snd_* layer ----
hook!(snd_init, "_Z8snd_initP6HWND__iiibbbb", "_Z12cpp_snd_initP6HWND__iiibbbb", "cpp_hook_snd_init", "snd_init",
    (hwnd: M = skip, rate: c_int = i, bits: c_int = i, channels: c_int = i, use_ds3d: bool = b, use_eax: bool = b, no_sound: bool = b, dsinit: bool = b) -> c_int = i);
hook!(snd_get_handle, "_Z14snd_get_handlePKcfffib", "_Z18cpp_snd_get_handlePKcfffib", "cpp_hook_snd_get_handle", "snd_get_handle",
    (name: S = str, min_range: f32 = f, volume: f32 = f, rolloff: f32 = f, group: c_int = i, from_start: bool = b) -> c_int = h);
hook!(snd_load, "_Z8snd_loadib", "_Z12cpp_snd_loadib", "cpp_hook_snd_load", "snd_load", (handle: c_int = h, streamed: bool = b) -> c_int = i);
hook!(snd_unload, "_Z10snd_unloadi", "_Z14cpp_snd_unloadi", "cpp_hook_snd_unload", "snd_unload", (handle: c_int = h) -> () = none);
hook!(snd_free, "_Z8snd_freei", "_Z12cpp_snd_freei", "cpp_hook_snd_free", "snd_free", (handle: c_int = h) -> () = none);
hook!(snd_level_page_in, "_Z17snd_level_page_inv", "_Z21cpp_snd_level_page_inv", "cpp_hook_snd_level_page_in", "snd_level_page_in", () -> () = none);
hook!(snd_level_release, "_Z17snd_level_releasev", "_Z21cpp_snd_level_releasev", "cpp_hook_snd_level_release", "snd_level_release", () -> () = none);
hook!(snd_play, "_Z8snd_playiffii", "_Z12cpp_snd_playiffii", "cpp_hook_snd_play", "snd_play",
    (handle: c_int = h, volume: f32 = f, pan: f32 = f, a: c_int = i, unused: c_int = i) -> c_int = sig);
hook!(snd_play_looping, "_Z16snd_play_loopingiffii", "_Z20cpp_snd_play_loopingiffii", "cpp_hook_snd_play_looping", "snd_play_looping",
    (handle: c_int = h, volume: f32 = f, pan: f32 = f, a: c_int = i, unused: c_int = i) -> c_int = sig);
hook!(snd_play_streamed, "_Z17snd_play_streamediff", "_Z21cpp_snd_play_streamediff", "cpp_hook_snd_play_streamed", "snd_play_streamed",
    (handle: c_int = h, volume: f32 = f, pan: f32 = f) -> c_int = sig);
hook!(snd_play_streamed_looping, "_Z25snd_play_streamed_loopingiff", "_Z29cpp_snd_play_streamed_loopingiff", "cpp_hook_snd_play_streamed_looping", "snd_play_streamed_looping",
    (handle: c_int = h, volume: f32 = f, pan: f32 = f) -> c_int = sig);
hook!(snd_play_3d, "_Z11snd_play_3diPK7vector3bii", "_Z15cpp_snd_play_3diPK7vector3bii", "cpp_hook_snd_play_3d", "snd_play_3d",
    (handle: c_int = h, pos: V = v3, looping: bool = b, a: c_int = i, unused: c_int = i) -> c_int = sig);
hook!(snd_stop, "_Z8snd_stopi", "_Z12cpp_snd_stopi", "cpp_hook_snd_stop", "snd_stop", (sig: c_int = sig) -> () = none);
hook!(snd_stop_all, "_Z12snd_stop_allv", "_Z16cpp_snd_stop_allv", "cpp_hook_snd_stop_all", "snd_stop_all", () -> () = none);
hook!(snd_stop_fade, "_Z13snd_stop_fadeii", "_Z17cpp_snd_stop_fadeii", "cpp_hook_snd_stop_fade", "snd_stop_fade", (sig: c_int = sig, ms: c_int = i) -> () = none);
hook!(snd_is_playing, "_Z14snd_is_playingi", "_Z18cpp_snd_is_playingi", "cpp_hook_snd_is_playing", "?snd_is_playing", (sig: c_int = sig) -> bool = b);
hook!(snd_set_volume, "_Z14snd_set_volumeif", "_Z18cpp_snd_set_volumeif", "cpp_hook_snd_set_volume", "snd_set_volume", (sig: c_int = sig, volume: f32 = vol) -> () = none);
hook!(#[cfg(not(any(feature = "retired_sound_lib", feature = "retired_traces_b")))]
    snd_set_volume_in_group, "_Z23snd_set_volume_in_groupiif", "_Z27cpp_snd_set_volume_in_groupiif", "cpp_hook_snd_set_volume_in_group", "snd_set_volume_in_group",
    (handle: c_int = h, sig: c_int = sig, volume: f32 = f) -> () = none);
hook!(snd_set_pan, "_Z11snd_set_panif", "_Z15cpp_snd_set_panif", "cpp_hook_snd_set_pan", "snd_set_pan", (sig: c_int = sig, pan: f32 = f) -> () = none);
hook!(snd_set_frequency, "_Z17snd_set_frequencyii", "_Z21cpp_snd_set_frequencyii", "cpp_hook_snd_set_frequency", "snd_set_frequency", (sig: c_int = sig, freq: c_int = i) -> () = none);
hook!(snd_get_frequency, "_Z17snd_get_frequencyiPj", "_Z21cpp_snd_get_frequencyiPj", "cpp_hook_snd_get_frequency", "?snd_get_frequency", (sig: c_int = sig, freq: *mut u32 = skip) -> c_int = freq);
hook!(#[cfg(not(any(feature = "retired_sound_lib", feature = "retired_traces_b")))]
    snd_set_group, "_Z13snd_set_groupii", "_Z17cpp_snd_set_groupii", "cpp_hook_snd_set_group", "snd_set_group", (handle: c_int = h, group: c_int = i) -> () = none);
hook!(snd_set_group_volume, "_Z20snd_set_group_volumeif", "_Z24cpp_snd_set_group_volumeif", "cpp_hook_snd_set_group_volume", "snd_set_group_volume", (group: c_int = i, volume: f32 = f) -> () = none);
hook!(#[cfg(not(any(feature = "retired_sound_lib", feature = "retired_traces_b")))]
    snd_get_num_playing_channels, "_Z28snd_get_num_playing_channelsv", "_Z32cpp_snd_get_num_playing_channelsv", "cpp_hook_snd_get_num_playing_channels", "?snd_get_num_playing_channels", () -> c_int = i);
hook!(snd_change_listener, "_Z19snd_change_listenerP7vector3S0_P6matrix", "_Z23cpp_snd_change_listenerP7vector3S0_P6matrix", "cpp_hook_snd_change_listener", "snd_change_listener",
    (pos: M = v3, vel: M = v3, orient: M = mat) -> () = none);
hook!(snd_do_frame, "_Z12snd_do_framev", "_Z16cpp_snd_do_framev", "cpp_hook_snd_do_frame", "snd_do_frame", () -> () = none);
hook!(snd_pause_all, "_Z13snd_pause_allii", "_Z17cpp_snd_pause_allii", "cpp_hook_snd_pause_all", "snd_pause_all", (a: c_int = i, b: c_int = i) -> () = none);
hook!(snd_unpause_all, "_Z15snd_unpause_allv", "_Z19cpp_snd_unpause_allv", "cpp_hook_snd_unpause_all", "snd_unpause_all", () -> () = none);
hook!(snd_calc_volume_3d, "_Z18snd_calc_volume_3diPK7vector3f", "_Z22cpp_snd_calc_volume_3diPK7vector3f", "cpp_hook_snd_calc_volume_3d", "snd_calc_volume_3d",
    (handle: c_int = h, pos: V = v3, scale: f32 = f) -> f32 = f);
hook!(sound_emitter_calc_volume, "_Z25sound_emitter_calc_volumeiPK7vector3S1_f", "_Z29cpp_sound_emitter_calc_volumeiPK7vector3S1_f", "cpp_hook_sound_emitter_calc_volume", "sound_emitter_calc_volume",
    (handle: c_int = h, a: V = v3, b: V = v3, scale: f32 = f) -> f32 = f);
hook!(snd_calc_pan, "_Z12snd_calc_panPK7vector3", "_Z16cpp_snd_calc_panPK7vector3", "cpp_hook_snd_calc_pan", "snd_calc_pan", (pos: V = v3) -> f32 = f);
hook!(sound_emitter_calc_pan, "_Z22sound_emitter_calc_panPK7vector3S1_", "_Z26cpp_sound_emitter_calc_panPK7vector3S1_", "cpp_hook_sound_emitter_calc_pan", "sound_emitter_calc_pan",
    (a: V = v3, b: V = v3) -> f32 = f);
hook!(sound_emitter_calc_doppler, "_Z26sound_emitter_calc_doppleriPK7vector3S1_", "_Z30cpp_sound_emitter_calc_doppleriPK7vector3S1_", "cpp_hook_sound_emitter_calc_doppler", "sound_emitter_calc_doppler",
    (freq: c_int = i, pos: V = v3, vel: V = v3) -> c_int = i);
hook!(sound_emitter_calc_doppler_segment, "_Z34sound_emitter_calc_doppler_segmentiPK7vector3S1_S1_", "_Z38cpp_sound_emitter_calc_doppler_segmentiPK7vector3S1_S1_", "cpp_hook_sound_emitter_calc_doppler_segment", "sound_emitter_calc_doppler_segment",
    (freq: c_int = i, a: V = v3, b: V = v3, vel: V = v3) -> c_int = i);
hook!(snd_is_eax_enabled, "_Z18snd_is_eax_enabledv", "_Z22cpp_snd_is_eax_enabledv", "cpp_hook_snd_is_eax_enabled", "?snd_is_eax_enabled", () -> bool = b);
hook!(#[cfg(not(any(feature = "retired_sound_lib", feature = "retired_traces_b")))]
    snd_restore_reverb, "_Z18snd_restore_reverbv", "_Z22cpp_snd_restore_reverbv", "cpp_hook_snd_restore_reverb", "snd_restore_reverb", () -> () = none);
hook!(#[cfg(not(any(feature = "retired_sound_lib", feature = "retired_traces_b")))]
    snd_mute_reverb, "_Z15snd_mute_reverbv", "_Z19cpp_snd_mute_reverbv", "cpp_hook_snd_mute_reverb", "snd_mute_reverb", () -> () = none);
hook!(snd_set_eax_environment, "_Z23snd_set_eax_environmentPKc", "_Z27cpp_snd_set_eax_environmentPKc", "cpp_hook_snd_set_eax_environment", "snd_set_eax_environment", (name: S = str) -> () = none);

// ---- the emitters ----
hook!(sound_create_emitter, "_Z20sound_create_emitteriii", "_Z24cpp_sound_create_emitteriii", "cpp_hook_sound_create_emitter", "sound_create_emitter",
    (sound: c_int = h, update_ms: c_int = i, delay_ms: c_int = i) -> c_int = em);
hook!(#[cfg(not(any(feature = "retired_game_sound", feature = "retired_traces_b")))]
    sound_emitter_create_segment, "_Z28sound_emitter_create_segmentiPK7vector3S1_ii", "_Z32cpp_sound_emitter_create_segmentiPK7vector3S1_ii", "cpp_hook_sound_emitter_create_segment", "sound_emitter_create_segment",
    (sound: c_int = h, a: V = v3, b: V = v3, update_ms: c_int = i, delay_ms: c_int = i) -> c_int = em);
hook!(sound_emitter_delete, "_Z20sound_emitter_deleteii", "_Z24cpp_sound_emitter_deleteii", "cpp_hook_sound_emitter_delete", "sound_emitter_delete", (emitter: c_int = em, fade: c_int = i) -> c_int = i);
hook!(sound_emitter_update_position, "_Z29sound_emitter_update_positioniPK7vector3S1_f", "_Z33cpp_sound_emitter_update_positioniPK7vector3S1_f", "cpp_hook_sound_emitter_update_position", "sound_emitter_update_position",
    (emitter: c_int = em, pos: V = v3, vel: V = v3, scale: f32 = f) -> () = none);
hook!(#[cfg(not(any(feature = "retired_game_sound", feature = "retired_traces_b")))]
    sound_emitter_set_pos_vel, "_Z25sound_emitter_set_pos_veliPK7vector3S1_S1_f", "_Z29cpp_sound_emitter_set_pos_veliPK7vector3S1_S1_f", "cpp_hook_sound_emitter_set_pos_vel", "sound_emitter_set_pos_vel",
    (emitter: c_int = em, a: V = v3, b: V = v3, vel: V = v3, scale: f32 = f) -> () = none);
hook!(sound_emitter_pause, "_Z19sound_emitter_pausei", "_Z23cpp_sound_emitter_pausei", "cpp_hook_sound_emitter_pause", "sound_emitter_pause", (emitter: c_int = em) -> () = none);
hook!(sound_emitter_unpause, "_Z21sound_emitter_unpausei", "_Z25cpp_sound_emitter_unpausei", "cpp_hook_sound_emitter_unpause", "sound_emitter_unpause", (emitter: c_int = em) -> () = none);
hook!(#[cfg(not(any(feature = "retired_game_sound", feature = "retired_traces_b")))]
    sound_emitter_set_frequency, "_Z27sound_emitter_set_frequencyii", "_Z31cpp_sound_emitter_set_frequencyii", "cpp_hook_sound_emitter_set_frequency", "sound_emitter_set_frequency", (emitter: c_int = em, freq: c_int = i) -> () = none);

// ---- EAX ----
hook!(eax_mute_reverb, "_Z15eax_mute_reverbv", "_Z19cpp_eax_mute_reverbv", "cpp_hook_eax_mute_reverb", "eax_mute_reverb", () -> () = none);
hook!(eax_restore_reverb, "_Z18eax_restore_reverbv", "_Z22cpp_eax_restore_reverbv", "cpp_hook_eax_restore_reverb", "eax_restore_reverb", () -> () = none);
hook!(eax_save_props, "_Z14eax_save_propsPKc", "_Z18cpp_eax_save_propsPKc", "cpp_hook_eax_save_props", "eax_save_props", (filename: S = file) -> c_int = i);
hook!(eax_load_props, "_Z14eax_load_propsPKc", "_Z18cpp_eax_load_propsPKc", "cpp_hook_eax_load_props", "eax_load_props", (filename: S = file) -> c_int = i);
hook!(eax_set_listener_props, "_Z22eax_set_listener_propsP21EAXLISTENERPROPERTIES", "_Z26cpp_eax_set_listener_propsP21EAXLISTENERPROPERTIES", "cpp_hook_eax_set_listener_props", "eax_set_listener_props", (props: M = props) -> () = none);
