//! Round 9 of the parallel Rust port (2026-12-17): the module game_sound, two units as the 64-bit experimental build
//! compiles them:
//! - game/gamesound.cpp: the game's one-shots (`game_play_sound`, `sound_play_2d`, `sound_play_3d_at`), the surface
//!   sounds (`surface_play_sound`, `lobj_face_get_surface`, `surface_sound_table_reset`), a table sound's load
//!   (`sound_ref_load`), the music (`music_*`) and the party's voice feedback (`feedback_play`). The two table parsers
//!   (`surfaces_parse_table`, `music_feedback_parse_tables`) stay C++: File / TextFile locals with destructors.
//! - vsdk/unnamed_sound_emitter_0x546150.cpp: the sound emitters (128 records on a list, the position update, voice
//!   stealing above 16, the repeat delay). Eight functions without a game caller are not ported (notes).
//!
//! The data stays the C++'s (the globals by name, gamesound.cpp's file statics through `game_sound_gs_d`). Every call
//! into the sound library goes through the glue's out-calls `game_sound_w_*` (src/decomp/modern/rust_game_sound.cpp),
//! which the check mode records on the C++ side and replays to the Rust, so a sound plays once. Indexes are not
//! checked where the C++ does not check them: raw pointer arithmetic reads and writes what the C++'s would (notes,
//! "Out of range"). Floats follow `-ffp-eval-method=double`. Notes: src/rust/notes/game_sound.md.
#![allow(non_upper_case_globals)]
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_char;

// ---- Counters (the glue's report; the order of the header's GS_F_*) --------------------------------------------------
pub const F_SOUND_REF_LOAD: usize = 0;
pub const F_GAME_PLAY_SOUND: usize = 1;
pub const F_SOUND_PLAY_2D: usize = 2;
pub const F_SOUND_PLAY_3D_AT: usize = 3;
pub const F_SURFACE_PLAY_SOUND: usize = 4;
pub const F_LOBJ_FACE_GET_SURFACE: usize = 5;
pub const F_MUSIC_PLAY: usize = 6;
pub const F_MUSIC_IS_PLAYING: usize = 7;
pub const F_MUSIC_GET_CURRENT: usize = 8;
pub const F_MUSIC_STOP: usize = 9;
pub const F_MUSIC_SET_VOLUME: usize = 10;
pub const F_SURFACE_SOUND_TABLE_RESET: usize = 11;
pub const F_MUSIC_FIND_BY_NAME: usize = 12;
pub const F_FEEDBACK_PLAY: usize = 13;
pub const F_EM_RESET: usize = 14;
pub const F_EM_FIND_FREE: usize = 15;
pub const F_EM_FIND_QUIETEST: usize = 16;
pub const F_EM_STOP: usize = 17;
pub const F_EM_PLAY: usize = 18;
pub const F_EM_STUB_FALSE: usize = 19;
pub const F_EM_UPDATE_VOLUME: usize = 20;
pub const F_EM_UPDATE_PAN: usize = 21;
pub const F_EM_UPDATE_FREQUENCY: usize = 22;
pub const F_EMITTERS_INIT: usize = 23;
pub const F_CREATE_EMITTER: usize = 24;
pub const F_EM_DELETE: usize = 25;
pub const F_EM_UPDATE_POSITION: usize = 26;
pub const F_EM_PAUSE: usize = 27;
pub const F_EM_UNPAUSE: usize = 28;
pub const F_COUNT: usize = 29;
pub const C_COUNT: usize = F_COUNT;

// ---- The C++ records (x64 layouts; asserted here and in engine/rust/game_sound_rust.h) ------------------------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
pub struct SoundEmitter {
    pub next: *mut SoundEmitter,
    pub prev: *mut SoundEmitter,
    pub sound: i32,
    pub sig: i32,
    pub volume: f32,
    pub pan: f32,
    pub volume_scale: f32,
    pub frequency_set: i32,
    pub frequency: i32,
    pub pos: Vec3,
    pub last_pos: Vec3,
    pub vel: Vec3,
    pub update_ms: i32,
    pub update_timer: i32, // RealtimeTimer (one int)
    pub flags: i32,
    pub repeat_delay: i32,
    pub repeat_timer: i32, // GameTimer (one int)
    pub seg_a: Vec3,
    pub seg_b: Vec3,
}

/// snd_sound (0x40 bytes): the Rust reads the name, the volume and the two ranges.
#[repr(C)]
pub struct SndSound {
    pub name: [u8; 0x28],
    pub volume: f32,
    pub min_range: f32,
    pub max_range: f32,
    pub rolloff: f32,
    pub handle: i32,
    pub bits: u32,
}

#[repr(C)]
pub struct SoundRef {
    pub name: *const c_char,
    pub handle: i32,
    pub params: [u8; 3],
    pub pad: u8,
}

#[repr(C)]
pub struct MusicTrack {
    pub name: *const c_char,
    pub filename: *const c_char,
}

#[repr(C)]
pub struct SurfaceType {
    pub bitmap: i32,
    pub surface: i32,
}

/// lobj_face (8 bytes): the texture index is the first ushort.
#[repr(C)]
pub struct LobjFace {
    pub texture: u16,
    pub pad: u16,
    pub lightmap: i32,
}

#[repr(C)]
pub struct GsData {
    pub surface_default: *mut i32,
    pub surface_types: *mut SurfaceType,
    pub num_surface_types: *mut i32,
    pub feedback_sounds: *mut i32,
    pub feedback_first_sound: *mut u8,
    pub feedback_sound_count: *mut u8,
    pub feedback_chance: *mut u8,
}

const _: () = {
    assert!(core::mem::size_of::<Vec3>() == 12);
    assert!(core::mem::size_of::<SoundEmitter>() == 0x80);
    assert!(core::mem::offset_of!(SoundEmitter, sound) == 0x10);
    assert!(core::mem::offset_of!(SoundEmitter, sig) == 0x14);
    assert!(core::mem::offset_of!(SoundEmitter, volume) == 0x18);
    assert!(core::mem::offset_of!(SoundEmitter, frequency) == 0x28);
    assert!(core::mem::offset_of!(SoundEmitter, pos) == 0x2c);
    assert!(core::mem::offset_of!(SoundEmitter, last_pos) == 0x38);
    assert!(core::mem::offset_of!(SoundEmitter, vel) == 0x44);
    assert!(core::mem::offset_of!(SoundEmitter, update_ms) == 0x50);
    assert!(core::mem::offset_of!(SoundEmitter, update_timer) == 0x54);
    assert!(core::mem::offset_of!(SoundEmitter, flags) == 0x58);
    assert!(core::mem::offset_of!(SoundEmitter, repeat_delay) == 0x5c);
    assert!(core::mem::offset_of!(SoundEmitter, repeat_timer) == 0x60);
    assert!(core::mem::offset_of!(SoundEmitter, seg_a) == 0x64);
    assert!(core::mem::offset_of!(SoundEmitter, seg_b) == 0x70);
    assert!(core::mem::size_of::<SndSound>() == 0x40);
    assert!(core::mem::offset_of!(SndSound, volume) == 0x28);
    assert!(core::mem::offset_of!(SndSound, min_range) == 0x2c);
    assert!(core::mem::offset_of!(SndSound, max_range) == 0x30);
    assert!(core::mem::size_of::<SoundRef>() == 0x10);
    assert!(core::mem::offset_of!(SoundRef, handle) == 0x08);
    assert!(core::mem::offset_of!(SoundRef, params) == 0x0c);
    assert!(core::mem::size_of::<MusicTrack>() == 0x10);
    assert!(core::mem::size_of::<LobjFace>() == 8);
    assert!(core::mem::size_of::<GsData>() == 7 * 8);
};

pub const SOUND_MAX_EMITTERS: i32 = 0x80;
pub const SOUND_MAX_PLAYING: i32 = 16;
pub const EM_USED: i32 = 0x01;
pub const EM_PAUSED: i32 = 0x02;
pub const EM_SEGMENT: i32 = 0x04;
pub const EM_FLAG8: i32 = 0x08;
const MAX_SURFACES: isize = 17;
const MAX_FEEDBACK_EVENTS: isize = 16;

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

#[cfg(not(test))]
pub use imp::*;

#[cfg(not(test))]
mod imp {
    use super::*;
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    rs_counters!(rs_game_sound_counters, GameSoundCounters, C_COUNT);

    // --retire game_sound (round 15, src/rust/notes/retire.md): gamesound.cpp's pointer table, here, where the data is.
    #[cfg(all(feature = "retired_game_sound", feature = "data_first_auto"))]
    extern "C" {
        static mut surface_default: i32;
        #[link_name = "game_gamesound$_ZL13surface_types"]
        static mut gs_surface_types: u8;
        #[link_name = "game_gamesound$_ZL17num_surface_types"]
        static mut gs_num_surface_types: i32;
        #[link_name = "game_gamesound$_ZL15feedback_sounds"]
        static mut gs_feedback_sounds: i32;
        #[link_name = "game_gamesound$_ZL20feedback_first_sound"]
        static mut gs_feedback_first_sound: u8;
        #[link_name = "game_gamesound$_ZL20feedback_sound_count"]
        static mut gs_feedback_sound_count: u8;
        #[link_name = "game_gamesound$_ZL15feedback_chance"]
        static mut gs_feedback_chance: u8;
    }
    #[cfg(all(feature = "retired_game_sound", feature = "data_first_auto"))]
    unsafe impl Sync for GsData {}
    #[cfg(all(feature = "retired_game_sound", feature = "data_first_auto"))]
    static game_sound_gs_d: GsData = unsafe {
        GsData {
            surface_default: addr_of_mut!(surface_default),
            surface_types: addr_of_mut!(gs_surface_types).cast(),
            num_surface_types: addr_of_mut!(gs_num_surface_types),
            feedback_sounds: addr_of_mut!(gs_feedback_sounds),
            feedback_first_sound: addr_of_mut!(gs_feedback_first_sound),
            feedback_sound_count: addr_of_mut!(gs_feedback_sound_count),
            feedback_chance: addr_of_mut!(gs_feedback_chance),
        }
    };

    /// The planted fault of the acceptance run (the glue sets it under --define GS_PLANT_FAULT; notes).
    #[no_mangle]
    pub static mut rs_game_sound_fault: i32 = 0;

    extern "C" {
        // The C++'s data (game/gamesound.cpp, vsdk/unnamed_sound_emitter_0x546150.cpp).
        static mut sound_emitters: [SoundEmitter; 128];
        static mut sound_emitter_list_head: SoundEmitter;
        static mut sound_emitters_num_playing: i32;
        static mut sound_emitters_enabled: u8;
        static mut music_play_signature: i32;
        static mut music_sound_handle: i32;
        static mut music_index: i32;
        static mut music_looping: u8;
        static mut surface_sound_table: [[i32; 17]; 17];
        static mut music_tracks: [MusicTrack; 64];
        static mut num_music_tracks: i32;
        #[cfg(not(all(feature = "retired_game_sound", feature = "data_first_auto")))]
        static game_sound_gs_d: GsData;

        // The out-calls (recorded / replayed in check mode).
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z14snd_get_handlePKcfffib")] fn game_sound_w_snd_get_handle(name: *const c_char, min_range: f32, volume: f32, rolloff: f32, group: i32, from_start: bool) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z8snd_loadib")] fn game_sound_w_snd_load(handle: i32, streamed: bool) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z8snd_playiffii")] fn game_sound_w_snd_play(handle: i32, volume: f32, pan: f32, a: i32, unused: i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z16snd_play_loopingiffii")] fn game_sound_w_snd_play_looping(handle: i32, volume: f32, pan: f32, a: i32, unused: i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z17snd_play_streamediff")] fn game_sound_w_snd_play_streamed(handle: i32, volume: f32, pan: f32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z25snd_play_streamed_loopingiff")] fn game_sound_w_snd_play_streamed_looping(handle: i32, volume: f32, pan: f32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z11snd_play_3diPK7vector3bii")] fn game_sound_w_snd_play_3d(handle: i32, pos: *const Vec3, looping: bool, a: i32, unused: i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z8snd_stopi")] fn game_sound_w_snd_stop(sig: i32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z13snd_stop_fadeii")] fn game_sound_w_snd_stop_fade(sig: i32, ms: i32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z14snd_is_playingi")] fn game_sound_w_snd_is_playing(sig: i32) -> bool;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z14snd_set_volumeif")] fn game_sound_w_snd_set_volume(sig: i32, volume: f32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z20snd_set_group_volumeif")] fn game_sound_w_snd_set_group_volume(group: i32, volume: f32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z11snd_set_panif")] fn game_sound_w_snd_set_pan(sig: i32, pan: f32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z17snd_set_frequencyii")] fn game_sound_w_snd_set_frequency(sig: i32, freq: i32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_sound_lib_snd_get_sound_info")] fn game_sound_w_snd_get_sound_info(handle: i32, out: *mut SndSound) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_sound_lib_snd_get_sound")] fn game_sound_w_snd_get_sound(handle: i32) -> *mut SndSound;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_object_life_snd_file_exists")] fn game_sound_w_snd_file_exists(name: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_sound_lib_snd_get_format")] fn game_sound_w_snd_get_format(handle: i32, a: *mut i32, b: *mut i32, c: *mut i32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z18snd_calc_volume_3diPK7vector3f")] fn game_sound_w_snd_calc_volume_3d(handle: i32, pos: *const Vec3, scale: f32) -> f32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z25sound_emitter_calc_volumeiPK7vector3S1_f")] fn game_sound_w_sound_emitter_calc_volume(handle: i32, a: *const Vec3, b: *const Vec3, scale: f32) -> f32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z12snd_calc_panPK7vector3")] fn game_sound_w_snd_calc_pan(pos: *const Vec3) -> f32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z22sound_emitter_calc_panPK7vector3S1_")] fn game_sound_w_sound_emitter_calc_pan(a: *const Vec3, b: *const Vec3) -> f32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z26sound_emitter_calc_doppleriPK7vector3S1_")] fn game_sound_w_sound_emitter_calc_doppler(freq: i32, pos: *const Vec3, vel: *const Vec3) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_Z34sound_emitter_calc_doppler_segmentiPK7vector3S1_S1_")] fn game_sound_w_sound_emitter_calc_doppler_segment(freq: i32, a: *const Vec3, b: *const Vec3, vel: *const Vec3) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_ds_layer_ds_get_channel")] fn game_sound_w_ds_get_channel(sig: i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_ds_layer_ds3d_update_buffer")] fn game_sound_w_ds3d_update_buffer(channel: i32, min_range: f32, max_range: f32, pos: *const Vec3, vel: *const Vec3) -> i32;

        // The plain helpers (called for real on both sides of a check).
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_mem_time_rt_SetTimeout")] fn game_sound_c_rt_set_timeout(timer: *mut i32, ms: i32);
        fn game_sound_c_rt_elapsed(timer: *mut i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_mem_time_gt_SetTimeout")] fn game_sound_c_gt_set_timeout(timer: *mut i32, ms: i32);
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_mem_time_gt_invalidate")] fn game_sound_c_gt_invalidate(timer: *mut i32);
        fn game_sound_c_gt_valid(timer: *mut i32) -> i32;
        fn game_sound_c_gt_elapsed(timer: *mut i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_characterinfo_species_is_hero")] fn game_sound_c_species_is_hero(species: i32) -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rs_engine_misc_frand")] fn game_sound_c_frand() -> f32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "rand")] fn game_sound_c_rand() -> i32;
        #[cfg_attr(feature = "retired_game_sound", link_name = "_stricmp")] fn game_sound_c_stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn game_sound_c_text_no_buffer(name: *const c_char);
        fn game_sound_c_text_no_emitter_file(name: *const c_char);
        fn game_sound_c_lobj_faces(lobj_index: i32) -> *const LobjFace;
        fn game_sound_c_texture_bms() -> *const i32;
        fn game_sound_c_game_flags() -> i32;
    }

    #[inline(always)]
    unsafe fn em(i: i32) -> *mut SoundEmitter {
        // No range check, as the C++'s &sound_emitters[emitter].
        (addr_of_mut!(sound_emitters) as *mut SoundEmitter).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn head() -> *mut SoundEmitter {
        addr_of_mut!(sound_emitter_list_head)
    }
    #[inline(always)]
    unsafe fn index_of(e: *mut SoundEmitter) -> i32 {
        // e - sound_emitters (an exact division of the byte distance by 0x80)
        (((e as isize).wrapping_sub(addr_of!(sound_emitters) as isize)) / 0x80) as i32
    }
    #[inline(always)]
    unsafe fn zero(v: *mut Vec3) {
        (*v).x = 0.0;
        (*v).y = 0.0;
        (*v).z = 0.0;
    }
    #[inline(always)]
    fn is_zero(v: &Vec3) -> bool {
        v.x == 0.0 && v.y == 0.0 && v.z == 0.0
    }
    #[inline(always)]
    fn ne(a: &Vec3, b: &Vec3) -> bool {
        a.x != b.x || a.y != b.y || a.z != b.z
    }

    // ============================================== gamesound.cpp ==============================================

    /// 0x468cd0 sound_ref_load
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_sound_ref_load(r: *mut SoundRef, load: bool) {
        count(F_SOUND_REF_LOAD);
        if !(*r).name.is_null() && (*r).handle < 0 {
            // params[0] * (1.0f / 255.0f): under -ffp-eval-method=double clang folds the constant in double too
            // (0x3f70101010101010, not the float 0x3b808081 of the VC6 binary): the product in double, rounded at the
            // float local (Observed in the x64 object, 2026-12-17; the trap in the notes).
            let volume = (w((*r).params[0] as f32) * (1.0f64 / 255.0f64)) as f32;
            let p1 = (*r).params[1] as f32;
            let p2 = (*r).params[2] as f32;
            let handle = game_sound_w_snd_get_handle((*r).name, p1, volume, p2, 0, false);
            if handle == -1 {
                game_sound_c_text_no_buffer((*r).name);
                return;
            }
            (*r).handle = handle;
            if load && game_sound_w_snd_load(handle, false) == -1 {
                (*r).handle = -1;
            }
        }
    }

    /// 0x468d90 game_play_sound: always 1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32 {
        count(F_GAME_PLAY_SOUND);
        if handle > 0 {
            game_sound_w_snd_play(handle, volume, pan, unused, group);
        }
        1
    }

    /// 0x468dc0 sound_play_2d
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_sound_play_2d(sound: i32, volume: f32) -> i32 {
        count(F_SOUND_PLAY_2D);
        game_sound_w_snd_play(sound, volume, 0.0, 0, 1)
    }

    /// 0x468de0 sound_play_3d_at
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_sound_play_3d_at(sound: i32, pos: *const Vec3) -> i32 {
        count(F_SOUND_PLAY_3D_AT);
        let mut rval = -1;
        if sound > 0 {
            rval = game_sound_w_snd_play_3d(sound, pos, false, 0, 0);
        }
        rval
    }

    /// 0x468e00 surface_play_sound: surface_sound_table[surface][kind], unchecked.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_surface_play_sound(surface: i32, kind: i32, pos: *const Vec3) -> i32 {
        count(F_SURFACE_PLAY_SOUND);
        let t = addr_of!(surface_sound_table) as *const i32;
        let sound = *t.wrapping_offset((surface as isize).wrapping_mul(MAX_SURFACES).wrapping_add(kind as isize));
        if sound != -1 {
            return rs_game_sound_sound_play_3d_at(sound, pos);
        }
        -1
    }

    /// 0x469010 lobj_face_get_surface: the face's texture is 1-based (level_texture_bms[texture - 1], unchecked).
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_lobj_face_get_surface(lobj_index: i32, face: i32) -> i32 {
        count(F_LOBJ_FACE_GET_SURFACE);
        let d = &game_sound_gs_d;
        if lobj_index >= 0 && face >= 0 {
            let faces = game_sound_c_lobj_faces(lobj_index);
            let tex = (*faces.wrapping_offset(face as isize)).texture as i32;
            let bm = *game_sound_c_texture_bms().wrapping_offset((tex - 1) as isize);
            let mut i = 0;
            while i < *d.num_surface_types {
                let st = d.surface_types.wrapping_offset(i as isize);
                if bm == (*st).bitmap {
                    return (*st).surface;
                }
                i += 1;
            }
        }
        *d.surface_default
    }

    /// 0x469080 music_play: a 200 ms fade from the track playing.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_music_play(index: i32, loop_: bool) {
        count(F_MUSIC_PLAY);
        if index < 0 {
            return;
        }
        if rs_game_sound_music_is_playing() {
            if index == music_index {
                return;
            }
            rs_game_sound_music_stop(200);
        } else if music_play_signature >= 0 {
            game_sound_w_snd_stop(music_play_signature);
            music_play_signature = -1;
        }
        music_index = index;
        music_looping = loop_ as u8;
        let t = (addr_of!(music_tracks) as *const MusicTrack).wrapping_offset(index as isize);
        music_sound_handle = game_sound_w_snd_get_handle((*t).filename, 1.0, 1.0, 1.0, 1, true);
        if music_sound_handle == -1 {
            return;
        }
        music_play_signature = if loop_ {
            game_sound_w_snd_play_streamed_looping(music_sound_handle, 1.0, 0.0)
        } else {
            game_sound_w_snd_play_streamed(music_sound_handle, 1.0, 0.0)
        };
    }

    /// 0x469140 music_is_playing
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_music_is_playing() -> bool {
        count(F_MUSIC_IS_PLAYING);
        if music_play_signature == -1 {
            return false;
        }
        game_sound_w_snd_is_playing(music_play_signature)
    }

    /// 0x469160 music_get_current
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_music_get_current() -> i32 {
        count(F_MUSIC_GET_CURRENT);
        if rs_game_sound_music_is_playing() {
            return music_index;
        }
        -1
    }

    /// 0x469180 music_stop
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_music_stop(fade_ms: i32) {
        count(F_MUSIC_STOP);
        if rs_game_sound_music_is_playing() {
            game_sound_w_snd_stop_fade(music_play_signature, fade_ms);
            music_play_signature = -1;
            music_index = -1;
        }
    }

    /// 0x4691b0 music_set_volume: group 1 is the music.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_music_set_volume(volume: f32) {
        count(F_MUSIC_SET_VOLUME);
        game_sound_w_snd_set_group_volume(1, volume);
        if music_play_signature >= 0 {
            game_sound_w_snd_set_volume(music_play_signature, volume);
        }
    }

    /// 0x469580 surface_sound_table_reset: all -1, then the fixed symmetric table.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_surface_sound_table_reset() {
        count(F_SURFACE_SOUND_TABLE_RESET);
        let t = addr_of_mut!(surface_sound_table) as *mut i32;
        for i in 0..(17 * 17) {
            *t.add(i) = -1;
        }
        let set = |a: usize, b: usize, s: i32| {
            *t.add(a * 17 + b) = s;
            *t.add(b * 17 + a) = s;
        };
        set(1, 1, 0x22);
        set(2, 1, 0x20);
        set(2, 2, 0x21);
        set(3, 1, 0x1d);
        set(3, 2, 0x1e);
        set(3, 3, 0x1f);
        set(4, 1, 0x19);
        set(4, 2, 0x1a);
        set(4, 3, 0x1b);
        set(4, 4, 0x1c);
        set(5, 1, 0x14);
        set(5, 2, 0x16);
        set(5, 3, 0x17);
        set(5, 4, 0x18);
        set(5, 5, 0x15);
        for i in 10..=16 {
            set(i, 1, 0x0e);
            set(i, 5, 0x0f);
            set(i, 2, 0x10);
            set(i, 3, 0x11);
            set(i, 4, 0x12);
            *t.add(i * 17 + i) = 0x13;
        }
    }

    /// 0x4696d0 music_find_by_name (the bound re-read every pass).
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_music_find_by_name(name: *const c_char) -> i32 {
        count(F_MUSIC_FIND_BY_NAME);
        let tracks = addr_of!(music_tracks) as *const MusicTrack;
        let mut i = 0;
        while i < num_music_tracks {
            if game_sound_c_stricmp(name, (*tracks.wrapping_offset(i as isize)).name) == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// 0x469720 feedback_play: events 1 (Attack) and 4 (Injured) positional, the rest 2D.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_feedback_play(species: i32, event: i32, pos: *const Vec3) {
        count(F_FEEDBACK_PLAY);
        if game_sound_c_species_is_hero(species) == 0 {
            return;
        }
        let flags = game_sound_c_game_flags();
        if flags & 0x200 == 0 || flags & 0x20 != 0 {
            return;
        }
        let d = &game_sound_gs_d;
        let k = (species as isize).wrapping_mul(MAX_FEEDBACK_EVENTS).wrapping_add(event as isize);
        let first = *d.feedback_first_sound.wrapping_offset(k) as i32;
        let cnt = *d.feedback_sound_count.wrapping_offset(k) as u32;
        if cnt == 0 {
            return;
        }
        // (ubyte)(int)(frand() * 100.0f): the product in double, truncated, its low byte.
        let roll = crate::glue::cvtt(w(game_sound_c_frand()) * 100.0) as u8;
        if roll > *d.feedback_chance.wrapping_offset(k) {
            return;
        }
        let index = (first as u32).wrapping_add((game_sound_c_rand() as u32) % cnt) as i32;
        let sound = *d.feedback_sounds.wrapping_offset(index as isize);
        match event {
            1 | 4 => {
                rs_game_sound_sound_play_3d_at(sound, pos);
            }
            _ => {
                rs_game_sound_game_play_sound(sound, 1.0, 0.0, 0, 0);
            }
        }
    }

    // ================================================ the emitters ================================================

    /// 0x5461f0 sound_emitter_reset
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_reset(emitter: i32) {
        count(F_EM_RESET);
        let e = em(emitter);
        (*e).flags = 0;
        (*e).sound = -1;
        (*e).sig = -1;
        zero(addr_of_mut!((*e).vel));
        zero(addr_of_mut!((*e).pos));
    }

    /// 0x546230 sound_emitter_find_free
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_find_free() -> i32 {
        count(F_EM_FIND_FREE);
        let mut i = 0;
        while i < SOUND_MAX_EMITTERS {
            if (*em(i)).flags & EM_USED == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// 0x546250 sound_emitter_find_quietest: the playing emitter with the lowest volume (below 1000).
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_find_quietest() -> i32 {
        count(F_EM_FIND_QUIETEST);
        let mut min_volume = 1000.0f32;
        let mut best = -1;
        let h = head();
        let mut e = (*h).next;
        while e != h {
            if (*e).sig >= 0 && (*e).volume < min_volume {
                min_volume = (*e).volume;
                best = index_of(e);
            }
            e = (*e).next;
        }
        best
    }

    /// 0x5462b0 sound_emitter_stop
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_stop(emitter: i32, fade_ms: i32) {
        count(F_EM_STOP);
        let e = em(emitter);
        (*e).flags &= !EM_FLAG8;
        if (*e).sig >= 0 {
            if fade_ms > 0 {
                game_sound_w_snd_stop_fade((*e).sig, fade_ms);
            } else {
                game_sound_w_snd_stop((*e).sig);
            }
            (*e).sig = -1;
            sound_emitters_num_playing = sound_emitters_num_playing.wrapping_sub(1);
        }
    }

    /// 0x546320 sound_emitter_play: steals the quietest voice when 16 play and it is not louder than this one.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_play(emitter: i32) {
        count(F_EM_PLAY);
        let e = em(emitter);
        // Settled (round 9): info is zeros when snd_get_sound_info leaves it unwritten (the C++ under the define too).
        let mut info: SndSound = core::mem::zeroed();
        if sound_emitters_num_playing >= SOUND_MAX_PLAYING {
            let quietest = rs_game_sound_emitter_find_quietest();
            if (*em(quietest)).volume > (*e).volume {
                return;
            }
            rs_game_sound_emitter_stop(quietest, 0);
        }
        game_sound_w_snd_get_sound_info((*e).sound, &mut info);
        if (*e).repeat_delay > 0 {
            if rs_game_sound_emitter_stub_false() {
                (*e).sig = game_sound_w_snd_play_3d((*e).sound, addr_of!((*e).pos), false, 0, 0);
            } else {
                let vol = (w((*e).volume) / w(info.volume)) as f32;
                (*e).sig = game_sound_w_snd_play((*e).sound, vol, 0.0, 0, 0);
            }
        } else if rs_game_sound_emitter_stub_false() {
            (*e).sig = game_sound_w_snd_play_3d((*e).sound, addr_of!((*e).pos), true, 0, 0);
        } else {
            let vol = (w((*e).volume) / w(info.volume)) as f32;
            (*e).sig = game_sound_w_snd_play_looping((*e).sound, vol, 0.0, 0, 0);
        }
        if (*e).sig >= 0 {
            (*e).flags &= !EM_FLAG8;
            sound_emitters_num_playing = sound_emitters_num_playing.wrapping_add(1);
        }
    }

    /// 0x546430 sound_emitter_stub_false: the (disabled) DirectSound3D path test.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_stub_false() -> bool {
        count(F_EM_STUB_FALSE);
        // The difftest's --force-3d pass (rustc --cfg gs_force_3d, never the game's build) runs the dead DirectSound3D
        // branches on both sides.
        cfg!(gs_force_3d)
    }

    /// 0x546440 sound_emitter_update_volume
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_update_volume(emitter: i32, scale: f32) {
        count(F_EM_UPDATE_VOLUME);
        let e = em(emitter);
        let volume = if (*e).flags & EM_SEGMENT != 0 {
            game_sound_w_sound_emitter_calc_volume((*e).sound, addr_of!((*e).seg_a), addr_of!((*e).seg_b), scale)
        } else {
            game_sound_w_snd_calc_volume_3d((*e).sound, addr_of!((*e).pos), scale)
        };
        if volume <= 0.1f32 {
            rs_game_sound_emitter_stop(emitter, 0);
            return;
        }
        if (*e).sig >= 0 && game_sound_w_snd_is_playing((*e).sig) {
            if rs_game_sound_fault != 0 {
                game_sound_w_snd_set_volume((*e).sig, (w(volume) * (255.0 / 256.0)) as f32);
            } else {
                game_sound_w_snd_set_volume((*e).sig, volume);
            }
            (*e).volume = volume;
            return;
        }
        (*e).volume = volume;
        if (*e).flags & EM_FLAG8 == 0 {
            rs_game_sound_emitter_play(emitter);
        }
    }

    /// 0x546500 sound_emitter_update_pan: (float)fabs(e->pan - pan) > 0.1f, the difference in double.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_update_pan(emitter: i32) {
        count(F_EM_UPDATE_PAN);
        let e = em(emitter);
        let pan = if (*e).flags & EM_SEGMENT != 0 {
            game_sound_w_sound_emitter_calc_pan(addr_of!((*e).seg_a), addr_of!((*e).seg_b))
        } else {
            game_sound_w_snd_calc_pan(addr_of!((*e).pos))
        };
        if ((w((*e).pan) - w(pan)).abs() as f32) > 0.1f32 {
            game_sound_w_snd_set_pan((*e).sig, pan);
            (*e).pan = pan;
        }
    }

    /// 0x546580 sound_emitter_update_frequency
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_update_frequency(emitter: i32) {
        count(F_EM_UPDATE_FREQUENCY);
        let e = em(emitter);
        let freq = if (*e).flags & EM_SEGMENT != 0 {
            game_sound_w_sound_emitter_calc_doppler_segment((*e).frequency, addr_of!((*e).seg_a), addr_of!((*e).seg_b), addr_of!((*e).vel))
        } else {
            game_sound_w_sound_emitter_calc_doppler((*e).frequency, addr_of!((*e).pos), addr_of!((*e).vel))
        };
        if freq.wrapping_sub((*e).frequency_set).wrapping_abs() > 100 {
            (*e).frequency_set = freq;
            game_sound_w_snd_set_frequency((*e).sig, freq);
        }
    }

    /// 0x546600 sound_emitters_init
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitters_init() -> i32 {
        count(F_EMITTERS_INIT);
        if sound_emitters_enabled == 1 {
            return 0;
        }
        let h = head();
        (*h).next = h;
        (*h).prev = h;
        let mut i = 0;
        while i < SOUND_MAX_EMITTERS {
            rs_game_sound_emitter_reset(i);
            i += 1;
        }
        sound_emitters_num_playing = 0;
        sound_emitters_enabled = 1;
        0
    }

    /// 0x5466f0 sound_create_emitter: the new emitter goes to the end of the list.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_create_emitter(sound: i32, update_ms: i32, delay_ms: i32) -> i32 {
        count(F_CREATE_EMITTER);
        if sound_emitters_enabled == 0 {
            return -1;
        }
        let emitter = rs_game_sound_emitter_find_free();
        if emitter == -1 {
            return -1;
        }
        let s = game_sound_w_snd_get_sound(sound);
        // s->name (a NULL record gives the address 0, as the C++'s).
        let name = s as *const c_char;
        if !game_sound_w_snd_file_exists(name) {
            game_sound_c_text_no_emitter_file(name);
            return -1;
        }
        rs_game_sound_emitter_reset(emitter);
        let e = em(emitter);
        (*e).flags |= EM_USED;
        (*e).sound = sound;
        (*e).update_ms = update_ms;
        game_sound_c_rt_set_timeout(addr_of_mut!((*e).update_timer), 0);
        (*e).repeat_delay = delay_ms;
        game_sound_c_gt_invalidate(addr_of_mut!((*e).repeat_timer));
        game_sound_w_snd_get_format(sound, addr_of_mut!((*e).frequency), null_mut(), null_mut());
        let h = head();
        let prev = (*h).prev;
        (*e).prev = prev;
        (*e).next = h;
        (*prev).next = e;
        (*h).prev = e;
        emitter
    }

    /// 0x5467c0 sound_emitter_delete: no range check of the index.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_delete(emitter: i32, fade: i32) -> i32 {
        count(F_EM_DELETE);
        if sound_emitters_enabled == 0 {
            return -1;
        }
        let e = em(emitter);
        if (*e).flags & EM_USED != 0 {
            rs_game_sound_emitter_stop(emitter, fade);
            (*(*e).prev).next = (*e).next;
            (*(*e).next).prev = (*e).prev;
            (*e).next = null_mut();
            (*e).prev = null_mut();
            (*e).flags &= !EM_FLAG8;
            rs_game_sound_emitter_reset(emitter);
            return 0;
        }
        0
    }

    /// 0x5468c0 sound_emitter_update_position: once per update interval; the DirectSound3D branch is dead
    /// (sound_emitter_stub_false), ported as written.
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_update_position(emitter: i32, pos: *const Vec3, vel: *const Vec3, scale: f32) {
        count(F_EM_UPDATE_POSITION);
        if sound_emitters_enabled == 0 || emitter < 0 || emitter >= SOUND_MAX_EMITTERS {
            return;
        }
        let e = em(emitter);
        if game_sound_c_rt_elapsed(addr_of_mut!((*e).update_timer)) == 0 {
            return;
        }
        game_sound_c_rt_set_timeout(addr_of_mut!((*e).update_timer), (*e).update_ms);
        (*e).pos = *pos;
        if !vel.is_null() {
            (*e).vel = *vel;
        } else {
            zero(addr_of_mut!((*e).vel));
        }
        if (*e).flags & EM_PAUSED != 0 {
            return;
        }
        let rt = addr_of_mut!((*e).repeat_timer);
        if (*e).sig >= 0
            && (*e).repeat_delay != 0
            && !game_sound_w_snd_is_playing((*e).sig)
            && !(game_sound_c_gt_valid(rt) != 0 && game_sound_c_gt_elapsed(rt) != 0)
        {
            if game_sound_c_gt_valid(rt) == 0 {
                game_sound_c_gt_set_timeout(rt, (*e).repeat_delay);
            }
        } else {
            game_sound_c_gt_invalidate(rt);
            if rs_game_sound_emitter_stub_false() {
                let volume = if (*e).flags & EM_SEGMENT != 0 {
                    game_sound_w_sound_emitter_calc_volume((*e).sound, addr_of!((*e).seg_a), addr_of!((*e).seg_b), scale)
                } else {
                    game_sound_w_snd_calc_volume_3d((*e).sound, addr_of!((*e).pos), scale)
                };
                (*e).volume = volume;
                if volume <= 0.1f32 {
                    rs_game_sound_emitter_stop(emitter, 0);
                } else {
                    if game_sound_w_ds_get_channel((*e).sig) < 0 {
                        if (*e).flags & EM_FLAG8 == 0 {
                            rs_game_sound_emitter_play(emitter);
                        }
                        (*e).volume_scale = -1.0;
                    }
                    let channel = game_sound_w_ds_get_channel((*e).sig);
                    let mut info: SndSound = core::mem::zeroed();
                    if channel >= 0 && game_sound_w_snd_get_sound_info((*e).sound, &mut info) == 0 {
                        if (*e).volume_scale != scale {
                            game_sound_w_snd_set_volume((*e).sig, (w(info.volume) * w(volume)) as f32);
                            (*e).volume_scale = scale;
                        }
                        if ne(&(*e).pos, &(*e).last_pos) {
                            game_sound_w_ds3d_update_buffer(channel, info.min_range, info.max_range, addr_of!((*e).pos), addr_of!((*e).vel));
                        }
                    }
                }
            } else {
                rs_game_sound_emitter_update_volume(emitter, scale);
                if (*e).sig < 0 {
                    return;
                }
                rs_game_sound_emitter_update_pan(emitter);
                if !vel.is_null() && !is_zero(&*vel) {
                    rs_game_sound_emitter_update_frequency(emitter);
                }
            }
        }
        (*e).last_pos = (*e).pos;
    }

    /// 0x546b20 sound_emitter_pause
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_pause(emitter: i32) {
        count(F_EM_PAUSE);
        if sound_emitters_enabled == 0 || emitter < 0 || emitter >= SOUND_MAX_EMITTERS {
            return;
        }
        let e = em(emitter);
        if (*e).flags & EM_USED != 0 {
            (*e).flags |= EM_PAUSED;
            (*e).volume = 0.0;
            rs_game_sound_emitter_stop(emitter, 0);
        }
    }

    /// 0x546b80 sound_emitter_unpause
    #[no_mangle]
    pub unsafe extern "C" fn rs_game_sound_emitter_unpause(emitter: i32) {
        count(F_EM_UNPAUSE);
        if sound_emitters_enabled == 0 || emitter < 0 || emitter >= SOUND_MAX_EMITTERS {
            return;
        }
        let e = em(emitter);
        if (*e).flags & EM_USED != 0 {
            (*e).flags &= !EM_PAUSED;
        }
    }
}
