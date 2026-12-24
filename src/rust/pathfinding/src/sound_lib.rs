//! Round 9 of the parallel Rust port, module sound_lib (2026-12-17; src/rust/notes/sound_lib.md): the sound library's
//! snd_* layer (vsdk/unnamed_snd_0x5204c0.cpp, 43 of its 58 functions) and EAX (vsdk/unnamed_eax_0x521e40.cpp, 11 of
//! 14). Not original code. Exports: rs_sound_lib_<name>; the glue (modern/rust_sound_lib.cpp) defines the public names.
//!
//! The data stays C++'s: sounds[], the listener, the group volumes, the flags and EAX's globals are read and written
//! here by their plain names (#[repr(C)] mirrors with size asserts; bools as bytes, written 0 or 1). Every call out of
//! the library into the sound device or the OS goes through the glue's recorder `sound_lib_w_*` (in a check it
//! replays the C++'s calls: nothing plays twice); the other calls (the two functions left in C++, the vector maths,
//! the parser, EAX's property set, the CRT's file calls) through plain shims `sound_lib_*`. Calls between the module's
//! own functions stay in Rust, so SoundTrace sees the same calls as with the C++ (a call inside the library is not
//! logged).
//!
//! Float semantics (-ffp-eval-method=double, checked in the clang object 2026-12-17): every product, sum and quotient
//! in f64, rounded to f32 at each store to a float variable, argument, cast and return. dot() rounds at its return
//! (the inline method's); len_sq() > 0.25f is the rounded sum compared (LLVM folds the rounding into the constant,
//! ls_wolong.md's trap); the Doppler's `* freq` converts the int to double directly (cvtsi2sd), then truncates
//! (cvttsd2si). The clamps are written as the C++'s compares, so NaN passes them unchanged.
//!
//! Index notes: the C++'s unchecked indexes are kept as raw pointer arithmetic (no checked index, no panic):
//! snd_unload (any handle but -1), snd_get_volume, snd_calc_volume_3d, sound_emitter_calc_volume and snd_play_3d (the
//! handle), the group index into snd_group_volumes (the record's 27-bit field, and snd_set_group_volume's argument),
//! sounds_parse_entry's index. snd_get_handle's strcpy into its 0x100-byte buffer is the CRT's, unbounded as in C++.
#![allow(clippy::missing_safety_doc)]
#![cfg_attr(test, allow(unused_imports, dead_code))]

// ---- Counters (the header's SOUND_LIB_FUNCTIONS order) -------------------------------------------------------------------
pub const C_SND_PARAMS_EQUAL: usize = 0;
pub const C_SND_INIT: usize = 1;
pub const C_SND_INIT_SOUNDS: usize = 2;
pub const C_SND_INIT_GROUP_VOLUMES: usize = 3;
pub const C_SND_CLOSE: usize = 4;
pub const C_SND_CHANGE_LISTENER: usize = 5;
pub const C_SND_DO_FRAME: usize = 6;
pub const C_SND_PAUSE_ALL: usize = 7;
pub const C_SND_UNPAUSE_ALL: usize = 8;
pub const C_SND_GET_HANDLE: usize = 9;
pub const C_SND_UNLOAD: usize = 10;
pub const C_SND_FREE: usize = 11;
pub const C_SND_LEVEL_PAGE_IN: usize = 12;
pub const C_SND_LEVEL_RELEASE: usize = 13;
pub const C_SND_PLAY: usize = 14;
pub const C_SND_GET_VOLUME: usize = 15;
pub const C_SND_PLAY_LOOPING: usize = 16;
pub const C_SND_PLAY_STREAMED: usize = 17;
pub const C_SND_PLAY_STREAMED_LOOPING: usize = 18;
pub const C_SND_CALC_VOLUME_3D: usize = 19;
pub const C_SOUND_EMITTER_CALC_VOLUME: usize = 20;
pub const C_SND_CALC_PAN: usize = 21;
pub const C_SOUND_EMITTER_CALC_PAN: usize = 22;
pub const C_SOUND_EMITTER_CALC_DOPPLER: usize = 23;
pub const C_SOUND_EMITTER_CALC_DOPPLER_SEGMENT: usize = 24;
pub const C_SND_PLAY_3D: usize = 25;
pub const C_SND_STOP: usize = 26;
pub const C_SND_STOP_ALL: usize = 27;
pub const C_SND_STOP_FADE: usize = 28;
pub const C_SND_IS_PLAYING: usize = 29;
pub const C_SND_SET_VOLUME: usize = 30;
pub const C_SND_SET_PAN: usize = 31;
pub const C_SND_SET_FREQUENCY: usize = 32;
pub const C_SND_GET_FREQUENCY: usize = 33;
pub const C_SND_GET_FORMAT: usize = 34;
pub const C_SND_SET_GROUP_VOLUME: usize = 35;
pub const C_SND_GET_SOUND: usize = 36;
pub const C_SND_GET_SOUND_INFO: usize = 37;
pub const C_SOUNDS_PARSE_ENTRY: usize = 38;
pub const C_SND_IS_DS3D_ENABLED: usize = 39;
pub const C_SND_IS_EAX_ENABLED: usize = 40;
pub const C_SND_CALC_ROLLOFF: usize = 41;
pub const C_SND_SET_EAX_ENVIRONMENT: usize = 42;
pub const C_EAX_SET_ENVIRONMENT: usize = 43;
pub const C_EAX_SET_ENVIRONMENT_BY_NAME: usize = 44;
pub const C_EAX_CLOSE: usize = 45;
pub const C_EAX_INIT: usize = 46;
pub const C_EAX_BUFFER_INIT: usize = 47;
pub const C_EAX_MUTE_REVERB: usize = 48;
pub const C_EAX_RESTORE_REVERB: usize = 49;
pub const C_EAX_SAVE_PROPS: usize = 50;
pub const C_EAX_GET_LISTENER_PROPS: usize = 51;
pub const C_EAX_LOAD_PROPS: usize = 52;
pub const C_EAX_SET_LISTENER_PROPS: usize = 53;
pub const C_COUNT: usize = 54;
/// Event slots after the functions (written by the glue): off-thread, nested, EAX device (C++ alone), record full.
pub const C_SLOTS: usize = C_COUNT + 4;

rs_counters!(rs_sound_lib_counters, SoundLibCounters, C_SLOTS);

// ---- The pure arithmetic (unit-tested; the game side calls it) ---------------------------------------------------------
pub mod maths {
    /// The 64-bit build's widening (all float arithmetic is evaluated in double).
    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default, Debug, PartialEq)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    const _: () = assert!(core::mem::size_of::<V3>() == 12);

    /// vector3::operator== (exact float compares: NaN is never equal, -0 equals +0).
    #[inline(always)]
    pub fn v3_eq(a: &V3, b: &V3) -> bool {
        a.x == b.x && a.y == b.y && a.z == b.z
    }
    /// vector3::operator- (each component rounded to float by the constructor).
    #[inline(always)]
    pub fn v3_sub(a: &V3, b: &V3) -> V3 {
        V3 { x: (w(a.x) - w(b.x)) as f32, y: (w(a.y) - w(b.y)) as f32, z: (w(a.z) - w(b.z)) as f32 }
    }
    /// vector3::dot: (x * v.x + y * v.y) + z * v.z in double, rounded at the return.
    #[inline(always)]
    pub fn dot(a: &V3, b: &V3) -> f32 {
        (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
    }
    /// vector3::len_sq, rounded at its return.
    #[inline(always)]
    pub fn len_sq(a: &V3) -> f32 {
        (w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
    }
    /// vector3::len: the double sqrt of the double sum, rounded to float (D12900's device gives the same value).
    #[inline(always)]
    pub fn len(a: &V3) -> f32 {
        crate::glue::sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
    }

    /// snd_get_volume's product: group volume * volume * scale.
    #[inline(always)]
    pub fn volume3(gv: f32, vol: f32, scale: f32) -> f32 {
        (w(gv) * w(vol) * w(scale)) as f32
    }
    /// snd_calc_rolloff: min * volume / (rolloff * 0.1f) + (1 - 1 / rolloff) * min (the 0.1f widened).
    #[inline(always)]
    pub fn calc_rolloff(min_range: f32, rolloff: f32, volume: f32) -> f32 {
        (w(min_range) * w(volume) / (w(rolloff) * w(0.1f32)) + (1.0 - 1.0 / w(rolloff)) * w(min_range)) as f32
    }
    /// The fall-off of snd_calc_volume_3d / sound_emitter_calc_volume after the scale: 0 beyond max_range, divided
    /// by (d / min - 1) * rolloff + 1 beyond min_range (0 when that is 0), times the group volume, at most 1.
    #[inline(always)]
    pub fn falloff(mut v: f32, dist: f32, min_range: f32, max_range: f32, rolloff: f32, gv: f32) -> f32 {
        if dist > max_range {
            return 0.0;
        }
        if dist > min_range {
            let d = ((w(dist) / w(min_range) - 1.0) * w(rolloff) + 1.0) as f32;
            if d != 0.0 {
                v = (w(v) / w(d)) as f32;
            } else {
                v = 0.0;
            }
        }
        v = (w(v) * w(gv)) as f32;
        if v >= 1.0 {
            v = 1.0;
        }
        v
    }
    /// The Doppler sum: (d_src + 600) / (600 - d_lis) * freq, truncated.
    #[inline(always)]
    pub fn doppler(d_src: f32, d_lis: f32, freq: i32) -> i32 {
        crate::glue::cvtt((w(d_src) + 600.0) / (600.0 - w(d_lis)) * freq as f64)
    }
    /// The clamp of snd_set_volume / snd_set_group_volume (D18400's form): <= 0 -> 0, else >= 1 -> 1.
    #[inline(always)]
    pub fn clamp01(v: f32) -> f32 {
        if v <= 0.0 {
            0.0
        } else if v >= 1.0 {
            1.0
        } else {
            v
        }
    }
    /// snd_set_pan's clamp to -1..1.
    #[inline(always)]
    pub fn clamp_pan(v: f32) -> f32 {
        if v <= -1.0 {
            -1.0
        } else if v >= 1.0 {
            1.0
        } else {
            v
        }
    }
    /// clamp_uint(freq, 100, 100000) on the int's bits (a negative frequency is a large unsigned one).
    #[inline(always)]
    pub fn clamp_freq(freq: i32) -> u32 {
        let u = freq as u32;
        if u < 100 {
            100
        } else if u > 100000 {
            100000
        } else {
            u
        }
    }

    // The record's bit field at +0x3c: group (27 bits, signed), loaded (1), level_refs (3, signed), load_failed (1).
    #[inline(always)]
    pub fn bf_group(b: u32) -> i32 {
        ((b << 5) as i32) >> 5
    }
    #[inline(always)]
    pub fn bf_loaded(b: u32) -> bool {
        (b >> 27) & 1 != 0
    }
    #[inline(always)]
    pub fn bf_level_refs(b: u32) -> i32 {
        (((b >> 28) << 29) as i32) >> 29
    }
    #[inline(always)]
    pub fn bf_load_failed(b: u32) -> bool {
        b >> 31 != 0
    }
    #[inline(always)]
    pub fn bf_set_group(b: u32, g: i32) -> u32 {
        (b & !0x07ff_ffff) | (g as u32 & 0x07ff_ffff)
    }
    #[inline(always)]
    pub fn bf_set_loaded(b: u32, v: bool) -> u32 {
        (b & !(1 << 27)) | ((v as u32) << 27)
    }
    #[inline(always)]
    pub fn bf_set_level_refs(b: u32, v: i32) -> u32 {
        (b & !(7 << 28)) | (((v as u32) & 7) << 28)
    }
    #[inline(always)]
    pub fn bf_set_load_failed(b: u32, v: bool) -> u32 {
        (b & !(1 << 31)) | ((v as u32) << 31)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn bitfields() {
            let b = bf_set_group(0, -1);
            assert_eq!(bf_group(b), -1);
            assert_eq!(b, 0x07ff_ffff);
            let b = bf_set_level_refs(b, 3);
            assert_eq!(bf_level_refs(b), 3);
            let b = bf_set_level_refs(b, bf_level_refs(b) + 1);
            assert_eq!(bf_level_refs(b), -4);
            assert_eq!(bf_group(b), -1);
            let b = bf_set_level_refs(b, bf_level_refs(b) - 1);
            assert_eq!(bf_level_refs(b), 3);
            let b = bf_set_loaded(bf_set_load_failed(0, true), true);
            assert_eq!(b, 0x8800_0000);
            assert!(bf_loaded(b) && bf_load_failed(b));
            assert_eq!(b & 0x07ff_ffff, 0);
        }
        #[test]
        fn sums() {
            assert_eq!(clamp_freq(-5), 100000);
            assert_eq!(clamp_freq(50), 100);
            assert_eq!(clamp_freq(22050), 22050);
            assert!(clamp01(f32::NAN).is_nan());
            assert_eq!(clamp01(-0.5), 0.0);
            assert_eq!(clamp_pan(-3.0), -1.0);
            // min 1, rolloff 1, volume 1: 1 / 0.1f (widened) + 0
            assert_eq!(calc_rolloff(1.0, 1.0, 1.0), (1.0f64 / (0.1f32 as f64)) as f32);
            assert_eq!(doppler(0.0, 0.0, 22050), 22050);
            assert_eq!(doppler(0.0, 600.0, 22050), i32::MIN);
            assert_eq!(falloff(0.5, 20.0, 1.0, 10.0, 1.0, 1.0), 0.0);
            assert_eq!(falloff(0.5, 0.5, 1.0, 10.0, 1.0, 4.0), 1.0);
            // (2 / 1 - 1) * -1 + 1 = 0: the volume becomes 0
            assert_eq!(falloff(0.5, 2.0, 1.0, 10.0, -1.0, 1.0), 0.0);
            assert_eq!(len_sq(&V3 { x: 0.3, y: 0.4, z: 0.0 }), (0.3f32 as f64 * 0.3f32 as f64 + 0.4f32 as f64 * 0.4f32 as f64) as f32);
        }
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
    use super::maths::*;
    use super::*;
    use core::ffi::{c_char, c_int, c_long, c_ulong, c_void};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    pub const SND_MAX_SOUNDS: i32 = 0x280;
    const EAX_NUM_ENVIRONMENTS: usize = 26;
    const EAX_ROOM_MIN: c_long = -10000;
    const EAX_ENVIRONMENT_CAVE: c_int = 8;
    const DSPROPERTY_EAXLISTENER_ALLPARAMETERS: c_ulong = 1;
    const DSPROPERTY_EAXLISTENER_ROOM: c_ulong = 2;
    const DSPROPERTY_EAXLISTENER_ENVIRONMENT: c_ulong = 11;
    const DSPROPERTY_EAXBUFFER_ROOM: c_ulong = 4;
    const SET_LISTENER: c_int = 0;
    const SET_BUFFER: c_int = 1;
    const VER_PLATFORM_WIN32_NT: u32 = 2;

    /// snd_sound (0x40 bytes).
    #[repr(C)]
    pub struct SndSound {
        pub name: [c_char; 0x28],
        pub volume: f32,
        pub min_range: f32,
        pub max_range: f32,
        pub rolloff: f32,
        pub handle: i32,
        pub bits: u32,
    }
    const _: () = assert!(core::mem::size_of::<SndSound>() == 0x40);
    const _: () = assert!(core::mem::offset_of!(SndSound, volume) == 0x28);
    const _: () = assert!(core::mem::offset_of!(SndSound, handle) == 0x38);
    const _: () = assert!(core::mem::offset_of!(SndSound, bits) == 0x3c);

    /// matrix: rvec, uvec, fvec.
    #[repr(C)]
    pub struct Mat {
        pub rvec: V3,
        pub uvec: V3,
        pub fvec: V3,
    }
    const _: () = assert!(core::mem::size_of::<Mat>() == 36);

    /// EAXLISTENERPROPERTIES (0x38 bytes).
    #[repr(C)]
    #[derive(Default)]
    pub struct EaxProps {
        pub l_room: i32,
        pub l_room_hf: i32,
        pub fl_room_rolloff_factor: f32,
        pub fl_decay_time: f32,
        pub fl_decay_hf_ratio: f32,
        pub l_reflections: i32,
        pub fl_reflections_delay: f32,
        pub l_reverb: i32,
        pub fl_reverb_delay: f32,
        pub dw_environment: u32,
        pub fl_environment_size: f32,
        pub fl_environment_diffusion: f32,
        pub fl_air_absorption_hf: f32,
        pub dw_flags: u32,
    }
    const _: () = assert!(core::mem::size_of::<EaxProps>() == 0x38);

    extern "C" {
        // The units' data (C++'s).
        static mut sounds: [SndSound; 0x280];
        static mut snd_listener_pos: V3;
        static mut snd_listener_vel: V3;
        static mut snd_listener_orient: Mat;
        static mut snd_group_volumes: [f32; 4];
        static mut snd_backend: i32;
        static mut snd_disabled: u8;
        static mut snd_sounds_initialized: u8;
        static mut eax_reverb_muted: c_int;
        static mut eax_saved_reverb: c_long;
        static mut eax_property_set: *mut c_void;
        static mut eax_enabled: u8;
        static eax_environment_names: [*const c_char; EAX_NUM_ENVIRONMENTS];
        // The glue's flags.
        static sound_lib_plant_fault: c_int;
        static sound_lib_fixed_build: c_int;

        // The C runtime.
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strlen(s: *const c_char) -> usize;

        // The recorder (world calls).
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_init")] fn sound_lib_w_ds_init(hwnd: *mut c_void, rate: c_int, bits: c_int, channels: c_int, use_ds3d: bool, use_eax: bool, dsinit: bool) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_close")] fn sound_lib_w_ds_close();
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds3d_update_listener")] fn sound_lib_w_ds3d_update_listener(pos: *const V3, vel: *const V3, orient: *const Mat) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_do_frame")] fn sound_lib_w_ds_do_frame();
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_pause_all")] fn sound_lib_w_ds_pause_all(all: c_int);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_unpause_all")] fn sound_lib_w_ds_unpause_all();
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_unload_buffer")] fn sound_lib_w_ds_unload_buffer(buffer: c_int);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_play")] fn sound_lib_w_ds_play(buffer: c_int, volume: f32, pan: f32, looping: c_int, a: c_int) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_play_streamed")] fn sound_lib_w_ds_play_streamed(buffer: c_int, volume: f32, pan: f32, looping: bool, priority: f32) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_play_3d")] fn sound_lib_w_ds_play_3d(buffer: c_int, pos: *const V3, vel: *const V3, min_range: f32, max_range: f32, volume: f32, looping: bool, a: c_int) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_stop")] fn sound_lib_w_ds_stop(sig: c_int);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_stop_all")] fn sound_lib_w_ds_stop_all();
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_stop_fade")] fn sound_lib_w_ds_stop_fade(sig: c_int, ms: c_int);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_is_playing")] fn sound_lib_w_ds_is_playing(sig: c_int) -> bool;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_set_volume")] fn sound_lib_w_ds_set_volume(sig: c_int, volume: f32);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_set_pan")] fn sound_lib_w_ds_set_pan(sig: c_int, pan: f32);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_set_frequency")] fn sound_lib_w_ds_set_frequency(sig: c_int, freq: u32);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_get_frequency")] fn sound_lib_w_ds_get_frequency(sig: c_int, freq: *mut u32) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_get_format")] fn sound_lib_w_ds_get_format(buffer: c_int, rate: *mut c_int, bits: *mut c_int, channels: *mut c_int);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_set_group_volume")] fn sound_lib_w_ds_set_group_volume(group: c_int, volume: f32);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_is_ds3d_enabled")] fn sound_lib_w_ds_is_ds3d_enabled() -> bool;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_is_eax_enabled")] fn sound_lib_w_ds_is_eax_enabled() -> bool;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_set_eax_environment")] fn sound_lib_w_ds_set_eax_environment(name: *const c_char);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_get_eax_property_set")] fn sound_lib_w_ds_get_eax_property_set() -> *mut c_void;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_disable_eax")] fn sound_lib_w_ds_disable_eax();
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_game_sound_emitters_init")] fn sound_lib_w_sound_emitters_init() -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "GetVersionExA")] fn sound_lib_w_GetVersionEx(vi: *mut u8) -> c_int;
        fn sound_lib_w_atexit(f: *const c_void) -> c_int;

        // The other shims.
        fn sound_lib_nosound_found() -> bool;
        #[cfg(not(feature = "retired_sound_lib"))]
        fn sound_lib_snd_load(handle: c_int, streamed: bool) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_object_life_snd_file_exists")] fn sound_lib_snd_file_exists(name: *const c_char) -> bool;
        fn sound_lib_name_too_long(name: *const c_char);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_vq_normalized_dir")] fn sound_lib_v3_normalized_dir(out: *mut V3, a: *const V3, b: *const V3) -> f32;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_vq_v3_normalize")] fn sound_lib_v3_normalize(v: *mut V3);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_engine_misc_ix_point_linesegment")] fn sound_lib_ix_point_linesegment(p: *const V3, a: *const V3, b: *const V3, closest: *mut V3) -> f32;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_parse_strings_ParseString")] fn sound_lib_tf_parse_string(tf: *mut c_void, dest: *mut c_char, size: c_int, open: c_char, close: c_char) -> c_int;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_parse_strings_ParseFloat")] fn sound_lib_tf_parse_float(tf: *mut c_void) -> f32;
        fn sound_lib_ks_set(ps: *mut c_void, set: c_int, id: c_ulong, data: *mut c_void, len: c_ulong) -> c_long;
        fn sound_lib_ks_get(ps: *mut c_void, set: c_int, id: c_ulong, data: *mut c_void, len: c_ulong, returned: *mut c_ulong) -> c_long;
        fn sound_lib_ks_query_support(ps: *mut c_void, set: c_int, id: c_ulong, support: *mut c_ulong) -> c_long;
        fn sound_lib_ks_release(ps: *mut c_void) -> c_ulong;
        fn sound_lib_unknown_query_ks(obj: *mut c_void, out: *mut *mut c_void) -> c_long;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "fopen")] fn sound_lib_fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
        #[cfg_attr(feature = "retired_sound_lib", link_name = "fclose")] fn sound_lib_fclose(f: *mut c_void) -> c_int;
        fn sound_lib_fprintf_d(f: *mut c_void, v: c_int);
        fn sound_lib_fprintf_f(f: *mut c_void, v: f32);
        fn sound_lib_fscanf_d(f: *mut c_void, v: *mut c_int);
        fn sound_lib_fscanf_f(f: *mut c_void, v: *mut f32);
    }

    // ---- Small accessors -------------------------------------------------------------------------------------------
    #[inline(always)]
    unsafe fn rec(h: i32) -> *mut SndSound {
        (addr_of_mut!(sounds) as *mut SndSound).offset(h as isize)
    }
    #[inline(always)]
    unsafe fn disabled() -> bool {
        snd_disabled != 0
    }
    #[inline(always)]
    unsafe fn is_used(s: *const SndSound) -> bool {
        (*s).name[0] != 0
    }
    /// snd_group_volumes[group] with the C++'s unchecked index.
    #[inline(always)]
    unsafe fn group_volume(g: i32) -> f32 {
        *(addr_of!(snd_group_volumes) as *const f32).offset(g as isize)
    }
    #[inline(always)]
    unsafe fn group_of(s: *const SndSound) -> i32 {
        bf_group((*s).bits)
    }
    #[inline(always)]
    unsafe fn listener() -> *const V3 {
        addr_of!(snd_listener_pos)
    }
    #[inline(always)]
    fn failed(hr: c_long) -> bool {
        hr < 0
    }
    #[inline(always)]
    unsafe fn eax_on() -> bool {
        eax_enabled != 0
    }

    // ---- The snd unit ----------------------------------------------------------------------------------------------

    /// 0x520570 snd_params_equal: exact compares of the stored parameters (volume, min range, rolloff).
    unsafe fn snd_params_equal(s: *const SndSound, volume: f32, rolloff: f32, min_range: f32) -> bool {
        count(C_SND_PARAMS_EQUAL);
        if (*s).volume != volume {
            return false;
        }
        if (*s).min_range != min_range {
            return false;
        }
        if (*s).rolloff != rolloff {
            return false;
        }
        true
    }

    /// 0x5205b0 snd_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_init(hwnd: *mut c_void, rate: c_int, bits: c_int, channels: c_int, use_ds3d: bool,
                                                   use_eax: bool, no_sound: bool, dsinit: bool) -> c_int {
        count(C_SND_INIT);
        if !sound_lib_nosound_found() && !no_sound {
            // OSVERSIONINFOA: size, major (+4), minor, build, platform (+16), szCSDVersion[128]: 148 bytes.
            let mut vi = [0u8; 148];
            vi[0..4].copy_from_slice(&148u32.to_le_bytes());
            sound_lib_w_GetVersionEx(vi.as_mut_ptr());
            let major = u32::from_le_bytes([vi[4], vi[5], vi[6], vi[7]]);
            let platform = u32::from_le_bytes([vi[16], vi[17], vi[18], vi[19]]);
            if platform != VER_PLATFORM_WIN32_NT || major >= 5 {
                snd_backend = 1;
                if sound_lib_w_ds_init(hwnd, rate, bits, channels, use_ds3d, use_eax, dsinit) != 0 {
                    return -1;
                }
                rs_sound_lib_snd_init_group_volumes();
                sound_lib_w_sound_emitters_init();
                rs_sound_lib_snd_init_sounds();
                sound_lib_w_atexit(core::ptr::null());
                return 0;
            }
        }
        snd_disabled = 1;
        -1
    }

    /// 0x520680 snd_init_sounds: every record empty, once.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_init_sounds() {
        count(C_SND_INIT_SOUNDS);
        if snd_sounds_initialized == 1 {
            return;
        }
        for i in 0..SND_MAX_SOUNDS {
            let s = rec(i);
            (*s).handle = -1;
            (*s).name[0] = 0;
            (*s).bits &= 0x07ff_ffff; // loaded, level_refs, load_failed: one AND
        }
        snd_sounds_initialized = 1;
    }

    /// 0x5206c0 snd_init_group_volumes.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_init_group_volumes() {
        count(C_SND_INIT_GROUP_VOLUMES);
        for i in 0..4 {
            (*addr_of_mut!(snd_group_volumes))[i] = 1.0;
        }
    }

    /// 0x5206e0 snd_close.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_close() {
        count(C_SND_CLOSE);
        if disabled() {
            return;
        }
        if snd_backend == 1 {
            sound_lib_w_ds_close();
        }
        for i in 0..SND_MAX_SOUNDS {
            (*rec(i)).name[0] = 0;
        }
    }

    /// 0x520710 snd_change_listener: the copies, then the 3D listener with the caller's pointers.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_change_listener(pos: *mut V3, vel: *mut V3, orient: *mut Mat) {
        count(C_SND_CHANGE_LISTENER);
        if disabled() {
            return;
        }
        snd_listener_pos = *pos;
        snd_listener_vel = *vel;
        core::ptr::copy_nonoverlapping(orient as *const Mat, addr_of_mut!(snd_listener_orient), 1);
        if snd_backend == 1 {
            sound_lib_w_ds3d_update_listener(pos, vel, orient);
        }
    }

    /// 0x520770 snd_do_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_do_frame() {
        count(C_SND_DO_FRAME);
        if !disabled() && snd_backend == 1 {
            sound_lib_w_ds_do_frame();
        }
    }

    /// 0x520790 snd_pause_all: only the second argument is passed on.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_pause_all(_a: c_int, b: c_int) {
        count(C_SND_PAUSE_ALL);
        if !disabled() && snd_backend == 1 {
            sound_lib_w_ds_pause_all(b);
        }
    }

    /// 0x5207b0 snd_unpause_all.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_unpause_all() {
        count(C_SND_UNPAUSE_ALL);
        if !disabled() && snd_backend == 1 {
            sound_lib_w_ds_unpause_all();
        }
    }

    /// 0x5207d0 snd_get_handle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_get_handle(name: *const c_char, mut min_range: f32, volume: f32, rolloff: f32,
                                                         group: c_int, from_start: bool) -> c_int {
        count(C_SND_GET_HANDLE);
        let mut buf = [0 as c_char; 0x100];
        strcpy(buf.as_mut_ptr(), name);
        let mut free_slot: i32 = -1;
        let mut i: i32 = if from_start { 0 } else { 8 };
        while i < SND_MAX_SOUNDS {
            let s = rec(i);
            if is_used(s) {
                if _stricmp((*s).name.as_ptr(), buf.as_ptr()) == 0 && snd_params_equal(s, volume, rolloff, min_range) {
                    return i;
                }
            } else if free_slot < 0 {
                free_slot = i;
            }
            i += 1;
        }
        if free_slot == -1 {
            return -1;
        }
        if !sound_lib_snd_file_exists(buf.as_ptr()) {
            return -1;
        }
        let s = rec(free_slot);
        (*s).bits = bf_set_level_refs((*s).bits, 0);
        if strlen(buf.as_ptr()) >= 0x28 {
            sound_lib_name_too_long(buf.as_ptr());
            return -1;
        }
        strcpy((*s).name.as_mut_ptr(), buf.as_ptr());
        (*s).volume = volume;
        (*s).bits = bf_set_group((*s).bits, group);
        if min_range <= 0.0 {
            min_range = 1.0;
        }
        (*s).min_range = min_range;
        (*s).rolloff = rolloff;
        (*s).max_range = rs_sound_lib_snd_calc_rolloff(min_range, rolloff, volume);
        free_slot
    }

    /// snd_load's body, not the public (logged) name: the C++ (a File local) while it is linked, else the Rust below.
    #[inline(always)]
    unsafe fn snd_load(h: i32, streamed: bool) -> i32 {
        #[cfg(not(feature = "retired_sound_lib"))]
        return sound_lib_snd_load(h, streamed);
        #[cfg(feature = "retired_sound_lib")]
        return rs_sound_lib_snd_load(h, streamed);
    }

    // The File object of snd_load (0x118 bytes, vfile.rs's File), through the Rust that File's members forward to.
    #[cfg(feature = "retired_sound_lib")]
    extern "C" {
        fn strrchr(s: *const c_char, c: c_int) -> *const c_char;
        fn rs_file_objects_File_ctor(f: *mut c_void);
        fn rs_file_objects_File_dtor(f: *mut c_void);
        #[cfg_attr(feature = "retired_sound_lib", link_name = "rs_ds_layer_ds_load_buffer")] fn sound_lib_w_ds_load_buffer(name: *const c_char, path: *const c_char, offset: c_int, group: c_int, streamed: bool) -> c_int;
        fn rs_vfile_File_find(f: *mut c_void, name: *const c_char, path_id: c_int) -> bool;
        fn rs_vfile_File_get_full_path(f: *mut c_void) -> *mut c_char;
        fn rs_vfile_File_get_packfile_path(f: *mut c_void, out: *mut c_char, offset: *mut c_int, max: c_int) -> bool;
    }

    /// 0x5209c0 snd_load (round 15, 2026-12-23): only with --retire sound_lib, where its C++ is not compiled
    /// (src/rust/notes/retire.md). modern/rust_sound_lib.cpp's cpp_snd_load forwards here for the sound trace's wrapper.
    #[cfg(feature = "retired_sound_lib")]
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_load(handle: c_int, streamed: bool) -> c_int {
        if disabled() || handle < 0 || handle >= SND_MAX_SOUNDS {
            return -1;
        }
        let s = rec(handle);
        if !is_used(s) || bf_load_failed((*s).bits) {
            return -1;
        }
        if (*s).handle < 0 {
            #[repr(C, align(8))]
            struct FileStore([u8; 0x118]);
            let mut fs = core::mem::MaybeUninit::<FileStore>::uninit();
            let f = fs.as_mut_ptr() as *mut c_void;
            let mut filename = [0 as c_char; 0x100];
            let mut path = [0 as c_char; 0x200];
            let mut offset: c_int = 0;

            rs_file_objects_File_ctor(f);
            let name = (*s).name.as_ptr();
            let p = strrchr(name, b'\\' as c_int);
            strcpy(filename.as_mut_ptr(), if p.is_null() { name } else { p.add(1) });
            if !rs_vfile_File_find(f, filename.as_ptr(), 9999999) {
                rs_file_objects_File_dtor(f);
                return -1;
            }
            strcpy(path.as_mut_ptr(), rs_vfile_File_get_full_path(f));
            rs_vfile_File_get_packfile_path(f, path.as_mut_ptr(), &mut offset, 0x80);
            if snd_backend == 1 {
                (*s).handle = sound_lib_w_ds_load_buffer(name, path.as_ptr(), offset, group_of(s), streamed);
            }
            rs_file_objects_File_dtor(f);
        }
        if (*s).handle < 0 {
            (*s).bits = bf_set_load_failed((*s).bits, true);
        }
        (*s).bits = bf_set_loaded((*s).bits, true);
        (*s).handle
    }

    /// 0x520bc0 snd_unload.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_unload(handle: c_int) {
        count(C_SND_UNLOAD);
        if disabled() || handle == -1 {
            return;
        }
        let s = rec(handle);
        if (*s).handle >= 0 {
            if snd_backend == 1 {
                sound_lib_w_ds_unload_buffer((*s).handle);
            }
            (*s).handle = -1;
            (*s).bits = bf_set_loaded((*s).bits, false);
        }
    }

    /// 0x520c10 snd_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_free(handle: c_int) {
        count(C_SND_FREE);
        if handle < 0 || handle >= SND_MAX_SOUNDS {
            return;
        }
        rs_sound_lib_snd_unload(handle);
        let s = rec(handle);
        (*s).name[0] = 0;
        (*s).bits &= 0x0fff_ffff; // level_refs, load_failed: one AND
    }

    /// 0x520c70 snd_level_page_in.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_level_page_in() {
        count(C_SND_LEVEL_PAGE_IN);
        for i in 0..SND_MAX_SOUNDS {
            let s = rec(i);
            if is_used(s) {
                if !bf_loaded((*s).bits) {
                    snd_load(i, false);
                }
                (*s).bits = bf_set_level_refs((*s).bits, bf_level_refs((*s).bits) + 1);
            } else {
                (*s).bits = bf_set_level_refs((*s).bits, 0);
            }
        }
    }

    /// 0x520ce0 snd_level_release.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_level_release() {
        count(C_SND_LEVEL_RELEASE);
        for i in 0..SND_MAX_SOUNDS {
            let s = rec(i);
            if bf_level_refs((*s).bits) == 0 {
                (*s).name[0] = 0;
                (*s).bits = bf_set_load_failed(bf_set_loaded((*s).bits, false), false);
                if (*s).handle != -1 {
                    rs_sound_lib_snd_free(i);
                }
                (*s).handle = -1;
            } else {
                (*s).bits = bf_set_level_refs((*s).bits, bf_level_refs((*s).bits) - 1);
            }
        }
    }

    /// 0x520d50 snd_play.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_play(handle: c_int, volume: f32, pan: f32, a: c_int, _unused: c_int) -> c_int {
        count(C_SND_PLAY);
        if disabled() || handle == -1 || handle < 0 || handle >= SND_MAX_SOUNDS {
            return -1;
        }
        if snd_load(handle, false) == -1 {
            return -1;
        }
        let mut v = rs_sound_lib_snd_get_volume(handle, volume);
        if v < 0.0 {
            return -1;
        }
        if sound_lib_plant_fault != 0 {
            v *= 0.5; // the planted fault (SOUND_LIB_PLANT_FAULT): the device gets half the volume
        }
        let mut rval = -1;
        if snd_backend == 1 {
            rval = sound_lib_w_ds_play((*rec(handle)).handle, v, pan, 0, a);
        }
        rval
    }

    /// 0x520de0 snd_get_volume.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_get_volume(handle: c_int, scale: f32) -> f32 {
        count(C_SND_GET_VOLUME);
        let s = rec(handle);
        volume3(group_volume(group_of(s)), (*s).volume, scale)
    }

    /// 0x520e10 snd_play_looping.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_play_looping(handle: c_int, volume: f32, pan: f32, a: c_int, _unused: c_int) -> c_int {
        count(C_SND_PLAY_LOOPING);
        if disabled() || handle == -1 || handle < 0 || handle >= SND_MAX_SOUNDS {
            return -1;
        }
        if snd_load(handle, false) == -1 {
            return -1;
        }
        let v = rs_sound_lib_snd_get_volume(handle, volume);
        if v < 0.0 {
            return -1;
        }
        let mut rval = -1;
        if snd_backend == 1 {
            rval = sound_lib_w_ds_play((*rec(handle)).handle, v, pan, 1, a);
        }
        rval
    }

    /// 0x520ea0 snd_play_streamed (the range is tested before snd_disabled).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_play_streamed(handle: c_int, volume: f32, pan: f32) -> c_int {
        count(C_SND_PLAY_STREAMED);
        play_streamed(handle, volume, pan, false)
    }

    /// 0x520f20 snd_play_streamed_looping.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_play_streamed_looping(handle: c_int, volume: f32, pan: f32) -> c_int {
        count(C_SND_PLAY_STREAMED_LOOPING);
        play_streamed(handle, volume, pan, true)
    }

    unsafe fn play_streamed(handle: i32, volume: f32, pan: f32, looping: bool) -> i32 {
        if handle < 0 || handle >= SND_MAX_SOUNDS || disabled() {
            return -1;
        }
        if snd_load(handle, true) == -1 {
            return -1;
        }
        let v = rs_sound_lib_snd_get_volume(handle, volume);
        if v < 0.0 {
            return -1;
        }
        let mut rval = -1;
        if snd_backend == 1 {
            rval = sound_lib_w_ds_play_streamed((*rec(handle)).handle, v, pan, looping, 1.0);
        }
        rval
    }

    /// 0x520fa0 snd_calc_volume_3d.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_calc_volume_3d(handle: c_int, pos: *const V3, scale: f32) -> f32 {
        count(C_SND_CALC_VOLUME_3D);
        let s = rec(handle);
        if v3_eq(&*pos, &*listener()) {
            return volume3(group_volume(group_of(s)), (*s).volume, scale);
        }
        let mut dir = V3::default();
        let dist = sound_lib_v3_normalized_dir(&mut dir, pos, listener());
        let mut v = (*s).volume;
        if scale < 1.0 {
            v = (w(v) * w(scale)) as f32;
        }
        falloff(v, dist, (*s).min_range, (*s).max_range, (*s).rolloff, group_volume(group_of(s)))
    }

    /// 0x5210b0 sound_emitter_calc_volume: the same for the segment's point nearest to the listener; the scale always
    /// applies. The C++'s dir.normalize() (its local, unused after) is made too, through the shim.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_sound_emitter_calc_volume(handle: c_int, a: *const V3, b: *const V3, scale: f32) -> f32 {
        count(C_SOUND_EMITTER_CALC_VOLUME);
        let s = rec(handle);
        let mut p = V3::default();
        sound_lib_ix_point_linesegment(listener(), a, b, &mut p);
        if v3_eq(&p, &*listener()) {
            return volume3(group_volume(group_of(s)), (*s).volume, scale);
        }
        let mut dir = v3_sub(&p, &*listener());
        let dist = len(&dir);
        sound_lib_v3_normalize(&mut dir);
        let v = (w((*s).volume) * w(scale)) as f32;
        falloff(v, dist, (*s).min_range, (*s).max_range, (*s).rolloff, group_volume(group_of(s)))
    }

    /// 0x5211f0 snd_calc_pan: the listener's right vector against the direction, 0 within 0.5 units.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_calc_pan(pos: *const V3) -> f32 {
        count(C_SND_CALC_PAN);
        if v3_eq(&*pos, &*listener()) {
            return 0.0;
        }
        let mut dir = V3::default();
        let mut pan = 0.0f32;
        if sound_lib_v3_normalized_dir(&mut dir, pos, listener()) > 0.5 {
            pan = dot(&(*addr_of!(snd_listener_orient)).rvec, &dir);
        }
        pan
    }

    /// 0x521270 sound_emitter_calc_pan: the direction is not normalised.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_sound_emitter_calc_pan(a: *const V3, b: *const V3) -> f32 {
        count(C_SOUND_EMITTER_CALC_PAN);
        let mut p = V3::default();
        sound_lib_ix_point_linesegment(listener(), a, b, &mut p);
        if v3_eq(&p, &*listener()) {
            return 0.0;
        }
        let d = v3_sub(&p, &*listener());
        let mut pan = 0.0f32;
        if len_sq(&d) > 0.25 {
            pan = dot(&(*addr_of!(snd_listener_orient)).rvec, &d);
        }
        pan
    }

    /// 0x521310 sound_emitter_calc_doppler.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_sound_emitter_calc_doppler(freq: c_int, pos: *const V3, vel: *const V3) -> c_int {
        count(C_SOUND_EMITTER_CALC_DOPPLER);
        if v3_eq(&*pos, &*listener()) {
            return freq;
        }
        doppler_at(freq, pos, vel)
    }

    unsafe fn doppler_at(freq: i32, p: *const V3, vel: *const V3) -> i32 {
        let mut to_source = V3::default();
        let mut to_listener = V3::default();
        sound_lib_v3_normalized_dir(&mut to_source, p, listener());
        sound_lib_v3_normalized_dir(&mut to_listener, listener(), p);
        doppler(dot(&to_source, &*addr_of!(snd_listener_vel)), dot(&to_listener, &*vel), freq)
    }

    /// 0x5213b0 sound_emitter_calc_doppler_segment.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_sound_emitter_calc_doppler_segment(freq: c_int, a: *const V3, b: *const V3, vel: *const V3) -> c_int {
        count(C_SOUND_EMITTER_CALC_DOPPLER_SEGMENT);
        let mut p = V3::default();
        sound_lib_ix_point_linesegment(listener(), a, b, &mut p);
        if v3_eq(&p, &*listener()) {
            return freq;
        }
        doppler_at(freq, &p, vel)
    }

    /// 0x521480 snd_play_3d.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_play_3d(handle: c_int, pos: *const V3, looping: bool, a: c_int, _unused: c_int) -> c_int {
        count(C_SND_PLAY_3D);
        if disabled() || handle == -1 {
            return -1;
        }
        let s = rec(handle);
        if snd_load(handle, false) == -1 {
            return -1;
        }
        let mut v = rs_sound_lib_snd_calc_volume_3d(handle, pos, 1.75);
        if v < 0.0 {
            return -1;
        }
        let mut rval = -1;
        if snd_backend == 1 {
            if rs_sound_lib_snd_is_ds3d_enabled() {
                let vel = V3 { x: 0.0, y: 0.0, z: 0.0 };
                rval = sound_lib_w_ds_play_3d((*s).handle, pos, &vel, (*s).min_range, (*s).max_range,
                                              (w(group_volume(group_of(s))) * w((*s).volume)) as f32, looping, a);
            } else {
                let pan = rs_sound_lib_snd_calc_pan(pos);
                if sound_lib_fixed_build != 0 {
                    // FIXED_BUILD: K260 WorldSoundVolume: the group volume and the sound's volume divided out.
                    if (*s).volume != 0.0 {
                        let d = (w((*s).volume) * w(group_volume(group_of(s)))) as f32;
                        v = if d != 0.0 { (w(v) / w(d)) as f32 } else { 0.0 };
                    }
                } else if (*s).volume != 0.0 {
                    v = (w(v) / w((*s).volume)) as f32;
                }
                if looping {
                    rval = rs_sound_lib_snd_play_looping(handle, v, pan, 0, 0);
                } else {
                    rval = rs_sound_lib_snd_play(handle, v, pan, a, 0);
                }
            }
        }
        rval
    }

    /// 0x5215d0 snd_stop.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_stop(sig: c_int) {
        count(C_SND_STOP);
        if !disabled() && sig != -1 && snd_backend == 1 {
            sound_lib_w_ds_stop(sig);
        }
    }

    /// 0x521600 snd_stop_all.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_stop_all() {
        count(C_SND_STOP_ALL);
        if !disabled() && snd_backend == 1 {
            sound_lib_w_ds_stop_all();
        }
    }

    /// 0x521620 snd_stop_fade.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_stop_fade(sig: c_int, ms: c_int) {
        count(C_SND_STOP_FADE);
        if !disabled() && sig != -1 && snd_backend == 1 {
            sound_lib_w_ds_stop_fade(sig, ms);
        }
    }

    /// 0x521650 snd_is_playing.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_is_playing(sig: c_int) -> bool {
        count(C_SND_IS_PLAYING);
        if disabled() {
            return false;
        }
        let mut rval = false;
        if snd_backend == 1 {
            rval = sound_lib_w_ds_is_playing(sig);
        }
        rval
    }

    /// 0x521680 snd_set_volume (the clamp writes the argument).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_set_volume(sig: c_int, volume: f32) {
        count(C_SND_SET_VOLUME);
        if disabled() {
            return;
        }
        let v = clamp01(volume);
        if snd_backend == 1 {
            sound_lib_w_ds_set_volume(sig, v);
        }
    }

    /// 0x521760 snd_set_pan.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_set_pan(sig: c_int, pan: f32) {
        count(C_SND_SET_PAN);
        if disabled() {
            return;
        }
        let p = clamp_pan(pan);
        if snd_backend == 1 {
            sound_lib_w_ds_set_pan(sig, p);
        }
    }

    /// 0x5217c0 snd_set_frequency (clamp_uint to 100..100000).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_set_frequency(sig: c_int, freq: c_int) {
        count(C_SND_SET_FREQUENCY);
        if disabled() {
            return;
        }
        let f = clamp_freq(freq);
        if snd_backend == 1 {
            sound_lib_w_ds_set_frequency(sig, f);
        }
    }

    /// 0x521800 snd_get_frequency.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_get_frequency(sig: c_int, freq: *mut u32) -> c_int {
        count(C_SND_GET_FREQUENCY);
        if disabled() {
            return -1;
        }
        if snd_backend == 1 {
            return sound_lib_w_ds_get_frequency(sig, freq);
        }
        -1
    }

    /// 0x521830 snd_get_format.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_get_format(handle: c_int, a: *mut c_int, b: *mut c_int, c: *mut c_int) {
        count(C_SND_GET_FORMAT);
        if disabled() || handle < 0 || handle >= SND_MAX_SOUNDS {
            return;
        }
        if (*rec(handle)).handle < 0 && snd_load(handle, false) == -1 {
            return;
        }
        if snd_backend == 1 {
            sound_lib_w_ds_get_format((*rec(handle)).handle, a, b, c);
        }
    }

    /// 0x5218e0 snd_set_group_volume: the table is written also while sound is disabled.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_set_group_volume(group: c_int, volume: f32) {
        count(C_SND_SET_GROUP_VOLUME);
        let v = clamp01(volume);
        *(addr_of_mut!(snd_group_volumes) as *mut f32).offset(group as isize) = v;
        if !disabled() && snd_backend == 1 {
            sound_lib_w_ds_set_group_volume(group, v);
        }
    }

    /// 0x521980 snd_get_sound.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_get_sound(handle: c_int) -> *mut SndSound {
        count(C_SND_GET_SOUND);
        if handle >= 0 && handle < SND_MAX_SOUNDS {
            return rec(handle);
        }
        null_mut()
    }

    /// 0x521a30 snd_get_sound_info.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_get_sound_info(handle: c_int, out: *mut SndSound) -> c_int {
        count(C_SND_GET_SOUND_INFO);
        if handle < 0 || handle >= SND_MAX_SOUNDS {
            return -1;
        }
        core::ptr::copy_nonoverlapping(rec(handle) as *const SndSound, out, 1);
        0
    }

    /// 0x521b10 sounds_parse_entry: "name" min_range volume rolloff.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_sounds_parse_entry(tf: *mut c_void, index: c_int) {
        count(C_SOUNDS_PARSE_ENTRY);
        let s = rec(index);
        sound_lib_tf_parse_string(tf, (*s).name.as_mut_ptr(), 0x28, b'"' as c_char, b'"' as c_char);
        (*s).min_range = sound_lib_tf_parse_float(tf);
        (*s).volume = sound_lib_tf_parse_float(tf);
        let rolloff = sound_lib_tf_parse_float(tf);
        (*s).rolloff = rolloff;
        (*s).max_range = rs_sound_lib_snd_calc_rolloff((*s).min_range, rolloff, (*s).volume);
    }

    /// 0x521b90 snd_is_ds3d_enabled.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_is_ds3d_enabled() -> bool {
        count(C_SND_IS_DS3D_ENABLED);
        sound_lib_w_ds_is_ds3d_enabled()
    }

    /// 0x521ba0 snd_is_eax_enabled.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_is_eax_enabled() -> bool {
        count(C_SND_IS_EAX_ENABLED);
        sound_lib_w_ds_is_eax_enabled()
    }

    /// 0x521dd0 snd_calc_rolloff.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_calc_rolloff(min_range: f32, rolloff: f32, volume: f32) -> f32 {
        count(C_SND_CALC_ROLLOFF);
        calc_rolloff(min_range, rolloff, volume)
    }

    /// 0x521e00 snd_set_eax_environment.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_snd_set_eax_environment(name: *const c_char) {
        count(C_SND_SET_EAX_ENVIRONMENT);
        sound_lib_w_ds_set_eax_environment(name);
    }

    // ---- The EAX unit ----------------------------------------------------------------------------------------------

    /// 0x521e90 eax_set_environment.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_set_environment(env: c_int) -> c_int {
        count(C_EAX_SET_ENVIRONMENT);
        if !eax_on() {
            return -1;
        }
        let mut e = env;
        if failed(sound_lib_ks_set(eax_property_set, SET_LISTENER, DSPROPERTY_EAXLISTENER_ENVIRONMENT,
                                   &mut e as *mut c_int as *mut c_void, 4)) {
            return -1;
        }
        0
    }

    /// 0x521ed0 eax_set_environment_by_name.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_set_environment_by_name(name: *const c_char) -> c_int {
        count(C_EAX_SET_ENVIRONMENT_BY_NAME);
        for i in 0..EAX_NUM_ENVIRONMENTS {
            if _stricmp(eax_environment_names[i], name) == 0 {
                return rs_sound_lib_eax_set_environment(i as c_int);
            }
        }
        -1
    }

    /// 0x521f20 eax_close: nothing is released.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_close() {
        count(C_EAX_CLOSE);
        if eax_on() {
            eax_enabled = 0;
        }
    }

    /// 0x521f40 eax_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_init() -> c_int {
        count(C_EAX_INIT);
        let mut support: c_ulong = 0;
        if eax_enabled != 1 {
            eax_property_set = sound_lib_w_ds_get_eax_property_set();
            if eax_property_set.is_null() {
                return -1;
            }
            let ok = !failed(sound_lib_ks_query_support(eax_property_set, SET_LISTENER, DSPROPERTY_EAXLISTENER_ALLPARAMETERS,
                                                        &mut support))
                && (support & 3) == 3;
            if !ok {
                if !eax_property_set.is_null() {
                    sound_lib_ks_release(eax_property_set);
                    eax_property_set = null_mut();
                }
                sound_lib_w_ds_disable_eax();
                eax_enabled = 0;
                return -1;
            }
            eax_enabled = 1;
            rs_sound_lib_eax_set_environment(EAX_ENVIRONMENT_CAVE);
            eax_reverb_muted = 0;
        }
        0
    }

    /// 0x521fd0 eax_buffer_init: the buffer's room to the minimum (the QueryInterface result is not checked, the
    /// property set never released: the original's leak).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_buffer_init(buffer: *mut c_void) {
        count(C_EAX_BUFFER_INIT);
        if eax_on() {
            let mut room: c_long = EAX_ROOM_MIN;
            let mut ps: *mut c_void = null_mut();
            sound_lib_unknown_query_ks(buffer, &mut ps);
            sound_lib_ks_set(ps, SET_BUFFER, DSPROPERTY_EAXBUFFER_ROOM, &mut room as *mut c_long as *mut c_void, 4);
        }
    }

    /// 0x522020 eax_mute_reverb (muted even when the read fails).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_mute_reverb() {
        count(C_EAX_MUTE_REVERB);
        if eax_on() && eax_reverb_muted == 0 {
            let mut returned: c_ulong = 0;
            if !failed(sound_lib_ks_get(eax_property_set, SET_LISTENER, DSPROPERTY_EAXLISTENER_ROOM,
                                        addr_of_mut!(eax_saved_reverb) as *mut c_void, 4, &mut returned)) {
                let mut room: c_long = EAX_ROOM_MIN;
                sound_lib_ks_set(eax_property_set, SET_LISTENER, DSPROPERTY_EAXLISTENER_ROOM,
                                 &mut room as *mut c_long as *mut c_void, 4);
            }
            eax_reverb_muted = 1;
        }
    }

    /// 0x522090 eax_restore_reverb.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_restore_reverb() {
        count(C_EAX_RESTORE_REVERB);
        if eax_on() && eax_reverb_muted != 0 {
            sound_lib_ks_set(eax_property_set, SET_LISTENER, DSPROPERTY_EAXLISTENER_ROOM,
                             addr_of_mut!(eax_saved_reverb) as *mut c_void, 4);
            eax_reverb_muted = 0;
        }
    }

    /// 0x5220e0 eax_save_props: one value per line (the fields zeroed first: the settle site of the notes).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_save_props(filename: *const c_char) -> c_int {
        count(C_EAX_SAVE_PROPS);
        let f = sound_lib_fopen(filename, b"wt\0".as_ptr() as *const c_char);
        if f.is_null() {
            return 0;
        }
        let mut p = EaxProps::default();
        rs_sound_lib_eax_get_listener_props(&mut p);
        sound_lib_fprintf_d(f, p.l_room);
        sound_lib_fprintf_d(f, p.l_room_hf);
        sound_lib_fprintf_f(f, p.fl_room_rolloff_factor);
        sound_lib_fprintf_f(f, p.fl_decay_time);
        sound_lib_fprintf_f(f, p.fl_decay_hf_ratio);
        sound_lib_fprintf_d(f, p.l_reflections);
        sound_lib_fprintf_f(f, p.fl_reflections_delay);
        sound_lib_fprintf_d(f, p.l_reverb);
        sound_lib_fprintf_f(f, p.fl_reverb_delay);
        sound_lib_fprintf_d(f, p.dw_environment as c_int);
        sound_lib_fprintf_f(f, p.fl_environment_size);
        sound_lib_fprintf_f(f, p.fl_environment_diffusion);
        sound_lib_fprintf_f(f, p.fl_air_absorption_hf);
        sound_lib_fprintf_d(f, p.dw_flags as c_int);
        sound_lib_fclose(f);
        1
    }

    /// 0x522240 eax_get_listener_props: one Get per property; the last asks for AIRABSORPTIONHF (14) again instead of
    /// FLAGS (the original's bug). Nothing is checked.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_get_listener_props(props: *mut EaxProps) {
        count(C_EAX_GET_LISTENER_PROPS);
        let mut returned: c_ulong = 0;
        let fields: [(c_ulong, *mut c_void); 14] = [
            (2, addr_of_mut!((*props).l_room) as *mut c_void),
            (3, addr_of_mut!((*props).l_room_hf) as *mut c_void),
            (4, addr_of_mut!((*props).fl_room_rolloff_factor) as *mut c_void),
            (5, addr_of_mut!((*props).fl_decay_time) as *mut c_void),
            (6, addr_of_mut!((*props).fl_decay_hf_ratio) as *mut c_void),
            (7, addr_of_mut!((*props).l_reflections) as *mut c_void),
            (8, addr_of_mut!((*props).fl_reflections_delay) as *mut c_void),
            (9, addr_of_mut!((*props).l_reverb) as *mut c_void),
            (10, addr_of_mut!((*props).fl_reverb_delay) as *mut c_void),
            (11, addr_of_mut!((*props).dw_environment) as *mut c_void),
            (12, addr_of_mut!((*props).fl_environment_size) as *mut c_void),
            (13, addr_of_mut!((*props).fl_environment_diffusion) as *mut c_void),
            (14, addr_of_mut!((*props).fl_air_absorption_hf) as *mut c_void),
            (14, addr_of_mut!((*props).dw_flags) as *mut c_void),
        ];
        for (id, data) in fields {
            sound_lib_ks_get(eax_property_set, SET_LISTENER, id, data, 4, &mut returned);
        }
    }

    /// 0x522420 eax_load_props: 0 when EAX is off or the file does not open, else 1 (the fields zeroed first: the
    /// settle site of the notes).
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_load_props(filename: *const c_char) -> c_int {
        count(C_EAX_LOAD_PROPS);
        if !eax_on() {
            return 0;
        }
        let f = sound_lib_fopen(filename, b"rt\0".as_ptr() as *const c_char);
        if f.is_null() {
            return 0;
        }
        let mut p = EaxProps::default();
        sound_lib_fscanf_d(f, &mut p.l_room);
        sound_lib_fscanf_d(f, &mut p.l_room_hf);
        sound_lib_fscanf_f(f, &mut p.fl_room_rolloff_factor);
        sound_lib_fscanf_f(f, &mut p.fl_decay_time);
        sound_lib_fscanf_f(f, &mut p.fl_decay_hf_ratio);
        sound_lib_fscanf_d(f, &mut p.l_reflections);
        sound_lib_fscanf_f(f, &mut p.fl_reflections_delay);
        sound_lib_fscanf_d(f, &mut p.l_reverb);
        sound_lib_fscanf_f(f, &mut p.fl_reverb_delay);
        sound_lib_fscanf_d(f, addr_of_mut!(p.dw_environment) as *mut c_int);
        sound_lib_fscanf_f(f, &mut p.fl_environment_size);
        sound_lib_fscanf_f(f, &mut p.fl_environment_diffusion);
        sound_lib_fscanf_f(f, &mut p.fl_air_absorption_hf);
        sound_lib_fscanf_d(f, addr_of_mut!(p.dw_flags) as *mut c_int);
        rs_sound_lib_eax_set_listener_props(&mut p);
        sound_lib_fclose(f);
        1
    }

    /// 0x522580 eax_set_listener_props.
    #[no_mangle]
    pub unsafe extern "C" fn rs_sound_lib_eax_set_listener_props(props: *mut EaxProps) {
        count(C_EAX_SET_LISTENER_PROPS);
        if !eax_property_set.is_null() {
            sound_lib_ks_set(eax_property_set, SET_LISTENER, DSPROPERTY_EAXLISTENER_ALLPARAMETERS, props as *mut c_void,
                             core::mem::size_of::<EaxProps>() as c_ulong);
        }
    }
}
