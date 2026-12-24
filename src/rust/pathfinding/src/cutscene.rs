//! Round 4 of the parallel Rust port (2026-12-15): the cutscene player of Sum.exe (game/unnamed_cutscene_0x434900.cpp,
//! 0x434900-0x437659): binding the actors and effects of a cutscene.tbl entry, its sounds, the data path, the fog and
//! $VisSet keys, the $VisSet parser, cutscene_play and cutscene_cleanup (the world saved and restored around a
//! cutscene), the two special cases, the shot clock (cutscene_sequence_update), the per-frame events (shot effects,
//! minitracks, fades, fog, visibility), the escape cutscenes after a level load, the level change for
//! play_and_load_cutscene and the stop_cutscene console command. src/rust/notes/cutscene.md has the ledger.
//!
//! Each `rs_cutscene_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), as read in the clang x64 assembly of the unit
//! (2026-12-15):
//! - The shot clock (FIXED_BUILD G3 CutsceneTimer): `(float)(unsigned)(time - start) / 1000.0f` is cvtsi2ss of the
//!   zero-extended difference, then divss (a float division: the same as the double one rounded, as the eval method
//!   asks). `cutscene_frametime = t - cutscene_last_time` is a float subtraction (same argument).
//!   `rem = end - time_offset - t` is two subsd in double, and `rem <= 0.0f` compares the double against 7.006e-46,
//!   i.e. the double rounded to float compared with 0: the Rust rounds the double to f32 and compares.
//! - The fade test `time_offset + now - start >= fade->time` is in double (addsd, subsd, ucomisd) with no rounding to
//!   float; `(int)(fade->length * 1000.0f)` is mulsd then cvttsd2si (`cvtt`).
//! - get_fog_distances reads `fogs[i - 1]` with i = 0 when no key is reached: the 8 bytes before fogs[] (num_fogs and
//!   the padding after it), used as a pointer and dereferenced, as the C++ does (a crash for an entry without $Fog,
//!   NOTES.md B5). The Rust does the same read and counts the event (C_EV_FOG_NO_KEY). It re-reads `data` after the
//!   near store, as clang does.
//! - Indexes the original does not bound (cutscene_saved_actors in cutscene_play, the shot-effect handles and the
//!   minitrack sounds of the cutscene object) use the same address arithmetic (wrapping pointer adds), so no index
//!   check stops where the C++ would go on; the out-of-range cases are counted (C_EV_*).
//! - set_data_path's sprintf("data\\cutscenes\\%s") into char[256]: the Rust formats into 512 bytes, enough for any
//!   name the parser can store (ParseString caps it at 255 characters), so a long name reaches file_add_path whole
//!   where the C++ would overrun its stack buffer (counted: C_EV_PATH_LONG; no retail name is near that).
//! - The bit fields of cutscene_saved_actor are read-modify-writes of the word at +4 (the other bits kept).
//!
//! All data stays C++'s: the_cutscene, cutscene_entries, the saved actors and the unit's other globals, game_flags,
//! living_list, fx_active_list, cur_summon, cur_character, the frame-time globals, the boss records' stage fields,
//! level_info. They are reached by their plain names (Itanium does not mangle globals). The records are `#[repr(C)]`
//! mirrors with size and offset asserts (the same numbers are static_asserts in engine/rust/cutscene_rust.h);
//! Character, char_info and effect_object are read through byte offsets. Every call out of the unit goes through an
//! `extern "C"` shim `rs_cutscene_cb_*` (modern/rust_cutscene.cpp), except _stricmp, _strnicmp and strcmp, called in
//! the C runtime directly. Calls between the unit's own ported functions are plain Rust calls (each counted); the C++
//! members that stay C++ (cutscene::load_files) are called through shims. Every external call is made in the C++'s
//! order.
//!
//! `cargo test` builds only the arithmetic below (`maths`) and its tests: the game part refers to C++ globals and
//! shims that a host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The float arithmetic of the unit, as the 64-bit build evaluates it.
pub mod maths {
    /// The shot clock in seconds (FIXED_BUILD G3): the unsigned millisecond difference as a float, / 1000.
    #[inline(always)]
    pub fn shot_seconds(now_ms: u32, start_ms: u32) -> f32 {
        let d = now_ms.wrapping_sub(start_ms);
        ((d as f32) as f64 / 1000.0) as f32
    }
    /// The time left in the shot: `end - time_offset - t` in double, rounded to the float `rem`.
    #[inline(always)]
    pub fn shot_remaining(end: f32, offset: f32, t: f32) -> f32 {
        ((end as f64 - offset as f64) - t as f64) as f32
    }
    /// The frame time: `t - last` (float).
    #[inline(always)]
    pub fn frame_time(t: f32, last: f32) -> f32 {
        (t as f64 - last as f64) as f32
    }
    /// The fade test: `time_offset + now - start >= fade_time`, all in double.
    #[inline(always)]
    pub fn fade_due(offset: f32, now: f32, start: f32, fade_time: f32) -> bool {
        (offset as f64 + now as f64) - start as f64 >= fade_time as f64
    }
    /// `(int)(length * 1000.0f)`: mulsd, cvttsd2si.
    #[inline(always)]
    pub fn fade_ms(length: f32) -> i32 {
        crate::glue::cvtt(length as f64 * 1000.0)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn clock_wraps_unsigned() {
            assert_eq!(shot_seconds(5, 0xffff_fffb), 0.01);
            assert_eq!(shot_seconds(1500, 0), 1.5);
            assert_eq!(shot_seconds(0x8000_0000, 0), 2147483.648);
        }
        #[test]
        fn remaining_is_double_then_float() {
            // 1e-30 - 0 - 0 rounds to a float above 0; a tiny double below the smallest denormal's half rounds to 0.
            assert!(shot_remaining(1e-30, 0.0, 0.0) > 0.0);
            assert_eq!(shot_remaining(16777216.0, 1.0, 16777215.0), 0.0);
            // in float, 16777217 - 1 would already differ: double keeps the exact difference
            assert_eq!(shot_remaining(3.0, 1.0, 2.0), 0.0);
        }
        #[test]
        fn fade() {
            assert!(fade_due(0.0, 1.0, 0.5, 0.5));
            assert!(!fade_due(0.0, 1.0, 0.5, 0.5000001));
            assert_eq!(fade_ms(1.5), 1500);
            assert_eq!(fade_ms(f32::NAN), i32::MIN);
            assert_eq!(fade_ms(0.0009), 0);
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's fn_names follow it), then the events ----
    pub const C_BIND_ACTORS: usize = 0;
    pub const C_LOAD_SOUNDS: usize = 1;
    pub const C_UNLOAD: usize = 2;
    pub const C_SET_DATA_PATH: usize = 3;
    pub const C_CLEAR_DATA_PATH: usize = 4;
    pub const C_LOAD_DATA: usize = 5;
    pub const C_GET_FOG_DISTANCES: usize = 6;
    pub const C_APPLY_VIS_OVERRIDES: usize = 7;
    pub const C_PARSE_VISSET: usize = 8;
    pub const C_PLAY: usize = 9;
    pub const C_START_SPECIAL_CASES: usize = 10;
    pub const C_CLEANUP: usize = 11;
    pub const C_END_SPECIAL_CASES: usize = 12;
    pub const C_SEQUENCE_UPDATE: usize = 13;
    pub const C_EVENTS_FRAME: usize = 14;
    pub const C_SHUTDOWN_STUB: usize = 15;
    pub const C_PLAY_ESCAPE: usize = 16;
    pub const C_CHANGE_LEVEL_FOR: usize = 17;
    pub const C_CMD_STOP_CUTSCENE: usize = 18;
    pub const C_FN_COUNT: usize = 19;
    /// get_fog_distances with no key reached: fogs[-1] read (the C++'s B5).
    pub const C_EV_FOG_NO_KEY: usize = 19;
    /// cutscene_play stored a saved actor at index 175 or more (no bound in the original).
    pub const C_EV_SAVED_ACTORS_OVER: usize = 20;
    /// set_data_path with a path of 256 bytes or more (the C++'s sprintf would overrun).
    pub const C_EV_PATH_LONG: usize = 21;
    /// A shot-effect handle index of 10 or more, or a minitrack sound index of 4 or more (outside the object's arrays).
    pub const C_EV_HANDLE_INDEX_OVER: usize = 22;
    pub const C_COUNT: usize = 23;
    rs_counters!(rs_cutscene_counters, CutsceneCounters, C_COUNT);

    // ---- The records (64-bit layouts; engine/rust/cutscene_rust.h asserts the same numbers) ----
    pub const MAX_CUTSCENE_EFFECTS: usize = 2;
    pub const MAX_CUTSCENE_SHOT_EFFECTS: usize = 10;
    pub const MAX_CUTSCENE_MINITRACKS: usize = 4;
    pub const MAX_CUTSCENE_VISSETS: i32 = 16;
    pub const MAX_CUTSCENE_SEQUENCES: usize = 50;
    pub const MAX_CUTSCENE_SAVED_ACTORS: i32 = 175;

    #[repr(C)]
    pub struct Effect {
        pub name: *mut c_char,
        pub character: *mut c_char,
    }
    #[repr(C)]
    pub struct ShotEffect {
        pub name: *mut c_char,
        pub shot: i16,
        pub character: *mut c_char,
        pub length: i16,
    }
    #[repr(C)]
    pub struct Minitrack {
        pub name: *mut c_char,
        pub shot: i16,
    }
    #[repr(C)]
    pub struct Fog {
        pub near_dist: f32,
        pub far_dist: f32,
        pub shot: i16,
    }
    #[repr(C)]
    pub struct Visset {
        pub shot: u16,
        pub count: u16,
        pub names: [*mut c_char; 16],
    }
    #[repr(C)]
    pub struct Fade {
        pub fade_out: i32,
        pub time: f32,
        pub length: f32,
        pub shot: i16,
    }
    /// summoner/unnamed_cutscene_0x434900.h `cutscene_entry` (64-bit: 0x280 bytes).
    #[repr(C)]
    pub struct Entry {
        pub name: *mut c_char,
        pub flags: u16,
        pub level: *mut c_char,
        pub script: *mut c_char,
        pub num_cameras: i16,
        pub cameras: [*mut c_char; 4],
        pub num_effects: i16,
        pub effects: [*mut Effect; MAX_CUTSCENE_EFFECTS],
        pub num_shot_effects: i16,
        pub shot_effects: [*mut ShotEffect; MAX_CUTSCENE_SHOT_EFFECTS],
        pub soundtrack: *mut c_char,
        pub num_minitracks: i16,
        pub minitracks: [*mut Minitrack; MAX_CUTSCENE_MINITRACKS],
        pub num_fogs: i16,
        pub fogs: [*mut Fog; 16],
        pub num_vissets: i16,
        pub vissets: [*mut Visset; 16],
        pub num_fades: i16,
        pub fades: [*mut Fade; 16],
    }
    /// One cutscene camera shot (cutscene_camera_sequence, 64-bit 0x78 bytes: vptr, state, fov, start, end, ...).
    #[repr(C, align(8))]
    pub struct CamSeq {
        pub _head: [u8; 0x10],
        pub start: f32,
        pub end: f32,
        pub _rest: [u8; 0x60],
    }
    /// The cutscene object (`cutscene`, 64-bit 0x17e0 bytes).
    #[repr(C)]
    pub struct Cutscene {
        pub data: *mut Entry,
        pub path_id: i32,
        pub time_offset: f32,
        pub end_time: f32,
        pub start_time: u32,
        pub num_sequences: i16,
        pub sequences: [CamSeq; MAX_CUTSCENE_SEQUENCES],
        pub cur_sequence: i16,
        pub cur_fade_event: i16,
        pub sequence_started: bool,
        pub effect_handles: [i32; MAX_CUTSCENE_EFFECTS],
        pub fx_handles: [i32; MAX_CUTSCENE_SHOT_EFFECTS],
        pub soundtrack_sound: i32,
        pub minitrack_sounds: [i32; MAX_CUTSCENE_MINITRACKS],
        pub vis_index: i32,
    }
    #[repr(C)]
    pub struct SavedActor {
        pub name_hash: i32,
        pub bits: u32, // bit 0 summonlike, 1 flag_20, 2 alt_texture, 3 active
    }

    use core::mem::{offset_of, size_of};
    const _: () = assert!(size_of::<Effect>() == 0x10 && offset_of!(Effect, character) == 8);
    const _: () = assert!(size_of::<ShotEffect>() == 0x20 && offset_of!(ShotEffect, shot) == 8);
    const _: () = assert!(offset_of!(ShotEffect, character) == 0x10 && offset_of!(ShotEffect, length) == 0x18);
    const _: () = assert!(size_of::<Minitrack>() == 0x10 && offset_of!(Minitrack, shot) == 8);
    const _: () = assert!(size_of::<Fog>() == 0xc && offset_of!(Fog, far_dist) == 4 && offset_of!(Fog, shot) == 8);
    const _: () = assert!(size_of::<Visset>() == 0x88 && offset_of!(Visset, count) == 2 && offset_of!(Visset, names) == 8);
    const _: () = assert!(size_of::<Fade>() == 0x10 && offset_of!(Fade, time) == 4 && offset_of!(Fade, length) == 8);
    const _: () = assert!(offset_of!(Fade, shot) == 0xc);
    const _: () = assert!(size_of::<Entry>() == 0x280 && offset_of!(Entry, flags) == 8 && offset_of!(Entry, level) == 0x10);
    const _: () = assert!(offset_of!(Entry, script) == 0x18 && offset_of!(Entry, num_cameras) == 0x20);
    const _: () = assert!(offset_of!(Entry, num_effects) == 0x48 && offset_of!(Entry, effects) == 0x50);
    const _: () = assert!(offset_of!(Entry, num_shot_effects) == 0x60 && offset_of!(Entry, shot_effects) == 0x68);
    const _: () = assert!(offset_of!(Entry, soundtrack) == 0xb8 && offset_of!(Entry, num_minitracks) == 0xc0);
    const _: () = assert!(offset_of!(Entry, minitracks) == 0xc8 && offset_of!(Entry, num_fogs) == 0xe8);
    const _: () = assert!(offset_of!(Entry, fogs) == 0xf0 && offset_of!(Entry, num_vissets) == 0x170);
    const _: () = assert!(offset_of!(Entry, vissets) == 0x178 && offset_of!(Entry, num_fades) == 0x1f8);
    const _: () = assert!(offset_of!(Entry, fades) == 0x200);
    const _: () = assert!(size_of::<CamSeq>() == 0x78 && offset_of!(CamSeq, start) == 0x10 && offset_of!(CamSeq, end) == 0x14);
    const _: () = assert!(size_of::<Cutscene>() == 0x17e0 && offset_of!(Cutscene, path_id) == 8);
    const _: () = assert!(offset_of!(Cutscene, time_offset) == 0xc && offset_of!(Cutscene, end_time) == 0x10);
    const _: () = assert!(offset_of!(Cutscene, start_time) == 0x14 && offset_of!(Cutscene, num_sequences) == 0x18);
    const _: () = assert!(offset_of!(Cutscene, sequences) == 0x20 && offset_of!(Cutscene, cur_sequence) == 0x1790);
    const _: () = assert!(offset_of!(Cutscene, cur_fade_event) == 0x1792 && offset_of!(Cutscene, sequence_started) == 0x1794);
    const _: () = assert!(offset_of!(Cutscene, effect_handles) == 0x1798 && offset_of!(Cutscene, fx_handles) == 0x17a0);
    const _: () = assert!(offset_of!(Cutscene, soundtrack_sound) == 0x17c8 && offset_of!(Cutscene, minitrack_sounds) == 0x17cc);
    const _: () = assert!(offset_of!(Cutscene, vis_index) == 0x17dc);
    const _: () = assert!(size_of::<SavedActor>() == 8);

    // Character, char_info, effect_object (64-bit offsets; cutscene_rust.h asserts them)
    const CH_TYPE: usize = 0x18;
    const CH_HANDLE: usize = 0x90;
    const CH_OBJ_FLAGS: usize = 0x94;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    #[allow(dead_code)]
    const CH_AI: usize = 0x348; // the AI record (ai.target below is inside it)
    const CH_AI_TARGET: usize = 0x3b0;
    const CH_ANIM_STAND: usize = 0x610;
    const CH_ANIM_READY: usize = 0x61c;
    const CH_RUN_SPEED: usize = 0x718;
    const CH_CUTSCENE_OBJECT: usize = 0x744;
    const CH_MOUNT_LINK: usize = 0x74c;
    const CH_MOUNT_FLAGS: usize = 0x750;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_DEFAULT_PROP_TAG: usize = 0x794;
    const CI_SPECIES: usize = 0x20;
    const FX_HANDLE: usize = 0x90;
    const FX_NEXT: usize = 0xa8;
    const FX_OWNER: usize = 0xd0;
    const OBJ_FLAGS: usize = 0x94;
    // the boss records' fields (tiger_boss, serpent_boss, phoenix_boss)
    const BOSS_TARGET_STAGE: usize = 0x4;
    const SERPENT_HANDLES: usize = 0x514;

    const GF_ESCAPE_CUTSCENE: i32 = 0x10;
    const GF_CUTSCENE: i32 = 0x20;
    const CF_COMBAT_READY: u32 = 0x1;
    const CF_SUMMONLIKE: u32 = 0x2;
    const SPECIES_TIGER_RIDER: i32 = 0x57;
    const SPECIES_PHOENIX_RIDER: i32 = 0x58;

    extern "C" {
        // the unit's data (C++)
        static mut the_cutscene: Cutscene;
        static mut cutscene_entries: [Entry; 0];
        static mut cutscene_saved_actors: [SavedActor; 0];
        static mut cutscene_num_saved_actors: i32;
        static mut cutscene_saved_fog_multiplier: f32;
        static mut cutscene_saved_fog_near: f32;
        static mut cutscene_saved_fog_far: f32;
        static mut cutscene_last_time: f32;
        static mut cutscene_num_entries: i32;
        static mut cutscene_playing: bool;
        static mut cutscene_pending_name: *mut c_char;
        static mut cutscene_saved_music: i32;
        static mut cutscene_stream_sound: i32;
        // the game's data
        static mut game_flags: i32;
        static mut living_list: [u8; 0];
        static mut fx_active_list: [u8; 0];
        static mut cur_summon: *mut u8;
        static mut cur_character: *mut u8;
        static mut cutscene_active_count: i32;
        static mut cutscene_frametime: f32;
        static mut level_info: [c_char; 0];
        static mut frame_show_loading_icon: bool;
        static mut Gr_level_fog_multiplier: f32;
        static mut Snow_enabled: bool;
        static mut tiger: [u8; 0];
        static mut serpent: [u8; 0];
        static mut phoenix: [u8; 0];

        // the C runtime
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
        fn strcmp(a: *const c_char, b: *const c_char) -> c_int;

        // the shims (modern/rust_cutscene.cpp)
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_records_get_name")] fn rs_cutscene_cb_get_name(c: *mut u8) -> *mut c_char;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_attach_to_character")] fn rs_cutscene_cb_fx_attach_to_character(name: *const c_char, handle: i32, tag: i32, source: i32, a: bool, b: bool) -> i32;
        fn rs_cutscene_cb_fx_add_effect_zero(name: *const c_char) -> i32;
        fn rs_cutscene_cb_vfx_preload(name: *const c_char);
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z17snd_level_page_inv")] fn rs_cutscene_cb_snd_level_page_in();
        fn rs_cutscene_cb_snd_get_handle(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_destroy")] fn rs_cutscene_cb_fx_destroy(h: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z8snd_stopi")] fn rs_cutscene_cb_snd_stop(s: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z8snd_freei")] fn rs_cutscene_cb_snd_free(s: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_vfile_file_add_path")] fn rs_cutscene_cb_file_add_path(dir: *const c_char, exts: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_vfile_file_remove_path")] fn rs_cutscene_cb_file_remove_path(id: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ui_core_cutscene_draw_loading")] fn rs_cutscene_cb_draw_loading();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_path_assets_cutscene_load_files")] fn rs_cutscene_cb_load_files(cs: *mut Cutscene, e: *mut Entry) -> bool;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ui_core_cutscene_loading_finish")] fn rs_cutscene_cb_loading_finish();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_level_vis_force_reset")] fn rs_cutscene_cb_level_vis_force_reset();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_level_vis_force_add")] fn rs_cutscene_cb_level_vis_force_add(name: *const c_char);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_parse_strings_Accept")] fn rs_cutscene_cb_tf_accept(tf: *mut u8, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_parse_strings_ParseInt")] fn rs_cutscene_cb_tf_parse_int(tf: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_parse_strings_Peek")] fn rs_cutscene_cb_tf_peek(tf: *mut u8, s: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_parse_strings_ParseString")] fn rs_cutscene_cb_tf_parse_string(tf: *mut u8, dest: *mut c_char, size: i32, open: c_char, close: c_char) -> i32;
        fn rs_cutscene_cb_pool_alloc(size: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ui_core_cutscene_begin_loading")] fn rs_cutscene_cb_begin_loading(total: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_object_life_summon_stash_for_cutscene")] fn rs_cutscene_cb_summon_stash();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_destroy_spell_effects")] fn rs_cutscene_cb_fx_destroy_spell_effects();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_pause_for_cutscene")] fn rs_cutscene_cb_fx_pause();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ui_core_ui_input_lock")] fn rs_cutscene_cb_ui_input_lock();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_fog_get_far_current")] fn rs_cutscene_cb_fog_get_far_current() -> f32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_fog_get_near_current")] fn rs_cutscene_cb_fog_get_near_current() -> f32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ls_core_level_ambient_pause_all")] fn rs_cutscene_cb_level_ambient_pause_all();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_game_sound_music_get_current")] fn rs_cutscene_cb_music_get_current() -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_game_sound_music_stop")] fn rs_cutscene_cb_music_stop(ms: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z12snd_stop_allv")] fn rs_cutscene_cb_snd_stop_all();
        fn rs_cutscene_cb_camera_clear_transform();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_level_vis_force_begin")] fn rs_cutscene_cb_level_vis_force_begin();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_path_assets_cutscene_script_load")] fn rs_cutscene_cb_script_load(name: *const c_char) -> bool;
        fn rs_cutscene_cb_goals_mark_keep(c: *mut u8);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_harm_clear_all_effects")] fn rs_cutscene_cb_clear_all_effects(c: *mut u8);
        fn rs_cutscene_cb_ai_is_mode(c: *mut u8, mode: i32, sub: i32) -> bool;
        fn rs_cutscene_cb_ai_go_idle(c: *mut u8);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ls_core_name_hash_nocase")] fn rs_cutscene_cb_name_hash_nocase(s: *const c_char) -> i32;
        fn rs_cutscene_cb_hover_tints_clear();
        fn rs_cutscene_cb_gr_set_vsync(on: bool);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_serpent_set_cutscene_walk_anim")] fn rs_cutscene_cb_serpent_walk_anim();
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z17snd_level_releasev")] fn rs_cutscene_cb_snd_level_release();
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z13snd_stop_fadeii")] fn rs_cutscene_cb_snd_stop_fade(s: i32, ms: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_game_sound_music_play")] fn rs_cutscene_cb_music_play(m: i32, lp: bool);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_game_misc_cutscene_script_unload")] fn rs_cutscene_cb_script_unload();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_motion_set_speed_scale")] fn rs_cutscene_cb_set_speed_scale(c: *mut u8, speed: f32, now: bool);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_motion_set_ai_active")] fn rs_cutscene_cb_set_ai_active(c: *mut u8, on: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_records_set_alt_texture")] fn rs_cutscene_cb_set_armour_alt_texture(c: *mut u8, on: bool, force: bool);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_harm_refresh_item_status_effects")] fn rs_cutscene_cb_refresh_item_status_effects(c: *mut u8);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ls_core_level_ambient_unpause_all")] fn rs_cutscene_cb_level_ambient_unpause_all();
        fn rs_cutscene_cb_camera_end_sequence(restore: bool);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_fog_set_distances")] fn rs_cutscene_cb_fog_set_distances(near: f32, far: f32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_level_vis_force_end")] fn rs_cutscene_cb_level_vis_force_end();
        fn rs_cutscene_cb_printf_int(fmt: *const c_char, v: i32);
        fn rs_cutscene_cb_printf(fmt: *const c_char);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_effect_mem_effects_release_cutscene_memory")] fn rs_cutscene_cb_effects_release_cutscene_memory();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_mem_time_frametime_restore_limits")] fn rs_cutscene_cb_frametime_restore_limits();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_ui_core_ui_input_unlock")] fn rs_cutscene_cb_ui_input_unlock();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_resume_after_cutscene")] fn rs_cutscene_cb_fx_resume();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_object_life_summon_restore_after_cutscene")] fn rs_cutscene_cb_summon_restore();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_gr2d_fade_in")] fn rs_cutscene_cb_gr_fade_in(ms: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_gr2d_fade_out")] fn rs_cutscene_cb_gr_fade_out(ms: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_render_scene_levelrender_fade_reset")] fn rs_cutscene_cb_levelrender_fade_reset();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_gameplay_combat_mode_set")] fn rs_cutscene_cb_combat_mode_set(on: bool);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_level_load_game_is_paused")] fn rs_cutscene_cb_game_is_paused() -> bool;
        fn rs_cutscene_cb_time_ms() -> u32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_game_misc_gameseq_set_state")] fn rs_cutscene_cb_gameseq_set_state(s: i32);
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z17snd_play_streamediff")] fn rs_cutscene_cb_snd_play_streamed(h: i32, volume: f32, pan: f32) -> i32;
        fn rs_cutscene_cb_camera_start_sequence(seq: *mut CamSeq);
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_create_world")] fn rs_cutscene_cb_fx_create_world(name: *const c_char, flag: bool) -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_parse_strings_stristr")] fn rs_cutscene_cb_stristr(s: *const c_char, sub: *const c_char) -> *mut c_char;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_fx_create_at_camera")] fn rs_cutscene_cb_fx_create_at_camera(name: *const c_char, flag: bool) -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_fx_obj_from_handle_b")] fn rs_cutscene_cb_obj_from_handle_b(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_cutscene", link_name = "_Z8snd_playiffii")] fn rs_cutscene_cb_snd_play(h: i32, volume: f32, pan: f32, a: i32, unused: i32) -> i32;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_game_misc_cutscene_script_entries_frame")] fn rs_cutscene_cb_script_entries_frame();
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_char_motion_get_mount")] fn rs_cutscene_cb_get_mount(c: *mut u8) -> *mut u8;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_living_from_handle")] fn rs_cutscene_cb_living_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_cutscene", link_name = "rs_visibility_states_game_change_level")] fn rs_cutscene_cb_game_change_level(level: *const c_char, script: *mut c_char);
    }

    // ---- Small helpers ----
    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *mut u8, off: usize) -> T {
        (p.wrapping_add(off) as *mut T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.wrapping_add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    fn cs(s: &[u8]) -> *const c_char {
        s.as_ptr() as *const c_char
    }
    #[inline(always)]
    unsafe fn cut() -> *mut Cutscene {
        addr_of_mut!(the_cutscene)
    }
    #[inline(always)]
    unsafe fn living_head() -> *mut u8 {
        addr_of_mut!(living_list) as *mut u8
    }
    #[inline(always)]
    unsafe fn live_next(c: *mut u8) -> *mut u8 {
        rd::<*mut u8>(c, CH_LIVE_NEXT)
    }
    #[inline(always)]
    unsafe fn ch_flags(c: *mut u8) -> u32 {
        rd::<u32>(c, CH_FLAGS)
    }
    #[inline(always)]
    unsafe fn set_ch_flags(c: *mut u8, v: u32) {
        wr::<u32>(c, CH_FLAGS, v)
    }
    #[inline(always)]
    unsafe fn species(c: *mut u8) -> i32 {
        rd::<i32>(rd::<*mut u8>(c, CH_INFO), CI_SPECIES)
    }
    /// The first living character named `name` (strcmp), or the sentinel.
    unsafe fn find_actor(name: *const c_char) -> *mut u8 {
        let head = living_head();
        let mut a = live_next(head);
        while a != head {
            if strcmp(rs_cutscene_cb_get_name(a), name) == 0 {
                break;
            }
            a = live_next(a);
        }
        a
    }
    /// The handle slot `i` of the object's fx_handles[] (wrapping: no bound, as the C++).
    #[inline(always)]
    unsafe fn fx_handle_slot(i: i32) -> *mut i32 {
        if i as u32 >= MAX_CUTSCENE_SHOT_EFFECTS as u32 {
            count(C_EV_HANDLE_INDEX_OVER);
        }
        (addr_of_mut!((*cut()).fx_handles) as *mut i32).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn effect_handle_slot(cs_: *mut Cutscene, i: i32) -> *mut i32 {
        if i as u32 >= MAX_CUTSCENE_EFFECTS as u32 {
            count(C_EV_HANDLE_INDEX_OVER);
        }
        (addr_of_mut!((*cs_).effect_handles) as *mut i32).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn minitrack_sound_slot(cs_: *mut Cutscene, i: i32) -> *mut i32 {
        if i as u32 >= MAX_CUTSCENE_MINITRACKS as u32 {
            count(C_EV_HANDLE_INDEX_OVER);
        }
        (addr_of_mut!((*cs_).minitrack_sounds) as *mut i32).wrapping_offset(i as isize)
    }
    // the entry's pointer arrays, indexed without a bound (as the C++)
    #[inline(always)]
    unsafe fn ent_effect(e: *mut Entry, i: i32) -> *mut Effect {
        *(addr_of_mut!((*e).effects) as *mut *mut Effect).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn ent_shot_effect(e: *mut Entry, i: i32) -> *mut ShotEffect {
        *(addr_of_mut!((*e).shot_effects) as *mut *mut ShotEffect).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn ent_minitrack(e: *mut Entry, i: i32) -> *mut Minitrack {
        *(addr_of_mut!((*e).minitracks) as *mut *mut Minitrack).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn ent_fog(e: *mut Entry, i: i32) -> *mut Fog {
        *(addr_of_mut!((*e).fogs) as *mut *mut Fog).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn ent_visset_slot(e: *mut Entry, i: i32) -> *mut *mut Visset {
        (addr_of_mut!((*e).vissets) as *mut *mut Visset).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn ent_fade(e: *mut Entry, i: i32) -> *mut Fade {
        *(addr_of_mut!((*e).fades) as *mut *mut Fade).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn seq(i: i32) -> *mut CamSeq {
        (addr_of_mut!((*cut()).sequences) as *mut CamSeq).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn entry(i: i32) -> *mut Entry {
        (addr_of_mut!(cutscene_entries) as *mut Entry).wrapping_offset(i as isize)
    }
    /// cutscene_saved_actors[i] (no bound, as the C++).
    #[inline(always)]
    unsafe fn saved_actor(i: i32) -> *mut SavedActor {
        (addr_of_mut!(cutscene_saved_actors) as *mut SavedActor).wrapping_offset(i as isize)
    }
    /// One bit field of the current saved actor: a read-modify-write of its word at +4.
    #[inline(always)]
    unsafe fn saved_bit(bit: u32, on: bool) {
        let r = saved_actor(cutscene_num_saved_actors);
        (*r).bits = ((*r).bits & !bit) | if on { bit } else { 0 };
    }
    unsafe fn c_strlen(s: *const c_char) -> usize {
        let mut n = 0;
        while *s.add(n) != 0 {
            n += 1;
        }
        n
    }

    // ---- 0x434e20 cutscene::bind_actors ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_bind_actors(this: *mut Cutscene, e: *mut Entry) -> bool {
        count(C_BIND_ACTORS);
        let mut ok = true;
        if (*this).path_id < 0 {
            return false;
        }
        let mut i: i32 = 0;
        while i < (*e).num_effects as i32 {
            let eff = ent_effect(e, i);
            let h;
            if !(*eff).character.is_null() {
                let actor = find_actor((*eff).character);
                if actor != living_head() {
                    h = rs_cutscene_cb_fx_attach_to_character((*ent_effect(e, i)).name, rd::<i32>(actor, CH_HANDLE), -1, -1, true, false);
                } else {
                    h = rs_cutscene_cb_fx_add_effect_zero((*ent_effect(e, i)).name);
                }
            } else {
                h = rs_cutscene_cb_fx_add_effect_zero((*eff).name);
            }
            *effect_handle_slot(this, i) = h;
            if *effect_handle_slot(this, i) == -1 {
                ok = false;
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < (*e).num_shot_effects as i32 {
            rs_cutscene_cb_vfx_preload((*ent_shot_effect(e, i)).name);
            i += 1;
        }
        ok
    }

    // ---- 0x435000 cutscene::load_sounds ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_load_sounds(this: *mut Cutscene, e: *mut Entry) -> bool {
        count(C_LOAD_SOUNDS);
        cutscene_active_count = cutscene_active_count.wrapping_add(1);
        rs_cutscene_cb_snd_level_page_in();
        if (*this).path_id < 0 {
            return false;
        }
        if !(*e).soundtrack.is_null() {
            (*this).soundtrack_sound = rs_cutscene_cb_snd_get_handle((*e).soundtrack);
            if (*this).soundtrack_sound < 0 {
                return false;
            }
        }
        let mut i: i32 = 0;
        while i < (*e).num_minitracks as i32 {
            *minitrack_sound_slot(this, i) = -1;
            i += 1;
        }
        true
    }

    // ---- 0x4351e0 cutscene::unload ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_unload(this: *mut Cutscene) {
        count(C_UNLOAD);
        (*this).vis_index = -1;
        (*this).data = null_mut();
        (*this).num_sequences = -1;
        (*this).cur_sequence = -1;
        (*this).sequence_started = false;
        for i in 0..MAX_CUTSCENE_EFFECTS {
            if (*this).effect_handles[i] == -1 {
                continue;
            }
            rs_cutscene_cb_fx_destroy((*this).effect_handles[i]);
            (*this).effect_handles[i] = -1;
        }
        for i in 0..MAX_CUTSCENE_SHOT_EFFECTS {
            if (*this).fx_handles[i] == -1 {
                continue;
            }
            rs_cutscene_cb_fx_destroy((*this).fx_handles[i]);
            (*this).fx_handles[i] = -1;
        }
        if (*this).soundtrack_sound >= 0 {
            rs_cutscene_cb_snd_stop((*this).soundtrack_sound);
            rs_cutscene_cb_snd_free((*this).soundtrack_sound);
        }
        (*this).time_offset = -1.0;
        (*this).end_time = -1.0;
        rs_cutscene_clear_data_path(this);
    }

    // ---- 0x435320 cutscene::set_data_path ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_set_data_path(this: *mut Cutscene, name: *const c_char) -> i32 {
        count(C_SET_DATA_PATH);
        if name.is_null() {
            return -1;
        }
        rs_cutscene_clear_data_path(cut());
        // sprintf(path, "data\\cutscenes\\%s", name)
        let mut path = [0u8; 512];
        let prefix = b"data\\cutscenes\\";
        path[..prefix.len()].copy_from_slice(prefix);
        let n = c_strlen(name);
        let mut len = prefix.len();
        let mut k = 0;
        while k < n && len < path.len() - 1 {
            path[len] = *name.add(k) as u8;
            len += 1;
            k += 1;
        }
        path[len] = 0;
        if len >= 256 {
            count(C_EV_PATH_LONG);
        }
        // p = strstr(path, "_cscript.tbl"); if (p) *p = 0;
        let pat = b"_cscript.tbl";
        let mut at = 0;
        while at + pat.len() <= len {
            if &path[at..at + pat.len()] == pat {
                path[at] = 0;
                break;
            }
            at += 1;
        }
        (*this).path_id = rs_cutscene_cb_file_add_path(path.as_ptr() as *const c_char, cs(b".csc .mvf .vfx\0"));
        (*this).path_id
    }

    // ---- 0x4353b0 cutscene::clear_data_path ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_clear_data_path(this: *mut Cutscene) {
        count(C_CLEAR_DATA_PATH);
        if (*this).path_id >= 0 {
            rs_cutscene_cb_file_remove_path((*this).path_id);
            (*this).path_id = -1;
        }
    }

    // ---- 0x4353e0 cutscene::load_data ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_load_data(this: *mut Cutscene, e: *mut Entry) -> bool {
        count(C_LOAD_DATA);
        let mut ok = true;
        if e.is_null() {
            ok = false;
        } else {
            rs_cutscene_cb_draw_loading();
            if rs_cutscene_set_data_path(this, (*e).name) < 0 {
                ok = false;
            } else {
                rs_cutscene_cb_draw_loading();
                if !rs_cutscene_cb_load_files(this, e) {
                    ok = false;
                } else {
                    rs_cutscene_cb_draw_loading();
                    rs_cutscene_bind_actors(this, e);
                    rs_cutscene_cb_draw_loading();
                    rs_cutscene_load_sounds(this, e);
                    rs_cutscene_cb_draw_loading();
                }
            }
        }
        if !ok {
            rs_cutscene_unload(cut());
        } else {
            (*this).data = e;
        }
        rs_cutscene_cb_loading_finish();
        ok
    }

    // ---- 0x4354a0 cutscene::get_fog_distances ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_get_fog_distances(this: *mut Cutscene, near_out: *mut f32, far_out: *mut f32) {
        count(C_GET_FOG_DISTANCES);
        let d = (*this).data;
        let mut i: i32 = 0;
        while i < (*d).num_fogs as i32 {
            if ((*this).cur_sequence as i32) < (*ent_fog(d, i)).shot as i32 {
                break;
            }
            i += 1;
        }
        if i == 0 {
            count(C_EV_FOG_NO_KEY); // fogs[-1]: the num_fogs word and its padding, read as a pointer
        }
        // Through plain addresses, so the fogs[-1] case is the same load as the C++'s (no place projection of a
        // pointer that may be invalid): near at +0, far at +4.
        let f = ent_fog((*this).data, i - 1) as *const u8;
        *near_out = core::ptr::read_volatile(f as *const f32);
        let f = ent_fog((*this).data, i - 1) as *const u8;
        *far_out = core::ptr::read_volatile(f.wrapping_add(4) as *const f32);
    }

    // ---- 0x435520 cutscene::apply_vis_overrides ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_apply_vis_overrides(this: *mut Cutscene) {
        count(C_APPLY_VIS_OVERRIDES);
        if (*(*this).data).num_vissets == 0 {
            return;
        }
        let nexti = (*this).vis_index.wrapping_add(1);
        if nexti >= (*(*this).data).num_vissets as i32 {
            return;
        }
        if (*this).cur_sequence as i32 == (**ent_visset_slot((*this).data, nexti)).shot as i32 {
            rs_cutscene_cb_level_vis_force_reset();
            let vs = *ent_visset_slot((*this).data, nexti);
            let mut j: u32 = 0;
            while j < (*vs).count as u32 {
                rs_cutscene_cb_level_vis_force_add(*(addr_of!((*vs).names) as *const *mut c_char).wrapping_add(j as usize));
                j += 1;
            }
            (*this).vis_index = nexti;
        }
    }

    // ---- 0x435ff0 cutscene_parse_visset ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_parse_visset(e: *mut Entry, tf: *mut u8) -> i32 {
        count(C_PARSE_VISSET);
        let idx = (*e).num_vissets as i32;
        if idx >= MAX_CUTSCENE_VISSETS {
            return -1;
        }
        if !rs_cutscene_cb_tf_accept(tf, cs(b"$VisSet:\0")) {
            return -1;
        }
        let vs = rs_cutscene_cb_pool_alloc(size_of::<Visset>() as i32) as *mut Visset;
        for ix in 0..16 {
            (*vs).names[ix] = null_mut();
        }
        *ent_visset_slot(e, idx) = vs;
        (*vs).shot = rs_cutscene_cb_tf_parse_int(tf) as u16;
        if idx > 0 && (**ent_visset_slot(e, idx - 1)).shot as i32 >= (*vs).shot as i32 {
            return -1;
        }
        (*vs).count = 0;
        while rs_cutscene_cb_tf_peek(tf, cs(b"\"\0")) {
            if (*vs).count as i32 >= 16 {
                return -1;
            }
            let mut buf = [0 as c_char; 0x100];
            rs_cutscene_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100, b'"' as c_char, b'"' as c_char);
            if _strnicmp(buf.as_ptr(), cs(b"$vis\0"), 4) != 0 {
                return -1;
            }
            let n = c_strlen(buf.as_ptr());
            let s = rs_cutscene_cb_pool_alloc((n + 1) as i32) as *mut c_char;
            if s.is_null() {
                return -1;
            }
            core::ptr::copy_nonoverlapping(buf.as_ptr(), s, n + 1);
            (*vs).names[(*vs).count as usize] = s;
            (*vs).count = (*vs).count.wrapping_add(1);
        }
        (*e).num_vissets = (*e).num_vissets.wrapping_add(1);
        0
    }

    // ---- 0x4361d0 cutscene_play ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_play(name: *const c_char) {
        count(C_PLAY);
        let level_filename = addr_of!(level_info) as *const c_char;
        let mut i: i32 = 0;
        while i < cutscene_num_entries {
            let en = entry(i);
            if (_stricmp((*en).name, name) == 0 && _stricmp((*en).level, level_filename) == 0)
                || (_stricmp((*en).name, name) == 0 && _stricmp((*en).level, cs(b"any\0")) == 0)
                || _stricmp((*en).level, cs(b"Placeholder\0")) == 0
            {
                if game_flags & GF_CUTSCENE != 0 {
                    rs_cutscene_cleanup();
                } else {
                    rs_cutscene_cb_begin_loading(6);
                }
                rs_cutscene_cb_summon_stash();
                rs_cutscene_cb_fx_destroy_spell_effects();
                rs_cutscene_cb_fx_pause();
                rs_cutscene_start_special_cases(name);
                rs_cutscene_cb_ui_input_lock();
                cutscene_saved_fog_far = rs_cutscene_cb_fog_get_far_current(); // the names are swapped (D3204)
                cutscene_saved_fog_near = rs_cutscene_cb_fog_get_near_current();
                cutscene_saved_fog_multiplier = Gr_level_fog_multiplier;
                Gr_level_fog_multiplier = 1.0;
                rs_cutscene_cb_level_ambient_pause_all();
                cutscene_saved_music = rs_cutscene_cb_music_get_current();
                rs_cutscene_cb_music_stop(200);
                rs_cutscene_cb_snd_stop_all();
                if !rs_cutscene_load_data(cut(), entry(i)) {
                    return;
                }
                rs_cutscene_cb_camera_clear_transform();
                if (*(*cut()).data).num_vissets != 0 {
                    rs_cutscene_cb_level_vis_force_begin();
                }
                rs_cutscene_cb_script_load(name);
                cutscene_num_saved_actors = 0;
                let head = living_head();
                let mut ch = live_next(head);
                while ch != head {
                    rs_cutscene_cb_goals_mark_keep(ch);
                    rs_cutscene_cb_clear_all_effects(ch);
                    if rd::<i32>(ch, CH_CUTSCENE_OBJECT) >= 0 {
                        wr::<i32>(ch, CH_PROP_TAG, rd::<i32>(ch, CH_DEFAULT_PROP_TAG));
                        if rd::<i32>(ch, CH_ANIM_STAND) != rd::<i32>(ch, CH_ANIM_READY) {
                            set_ch_flags(ch, ch_flags(ch) & !CF_COMBAT_READY);
                        }
                    }
                    if ch_flags(ch) & 0x400 != 0 || rs_cutscene_cb_ai_is_mode(ch, 9, -1) {
                        rs_cutscene_cb_ai_go_idle(ch);
                    }
                    set_ch_flags(ch, ch_flags(ch) & !0x400);
                    if cutscene_num_saved_actors >= MAX_CUTSCENE_SAVED_ACTORS {
                        count(C_EV_SAVED_ACTORS_OVER);
                    }
                    let h = rs_cutscene_cb_name_hash_nocase(rs_cutscene_cb_get_name(ch));
                    (*saved_actor(cutscene_num_saved_actors)).name_hash = h;
                    saved_bit(1, ch_flags(ch) & CF_SUMMONLIKE != 0);
                    saved_bit(2, ch_flags(ch) & 0x20 != 0);
                    saved_bit(4, ch_flags(ch) & 0x2000000 != 0);
                    saved_bit(8, rd::<u32>(ch, CH_OBJ_FLAGS) & 1 != 0);
                    cutscene_num_saved_actors = cutscene_num_saved_actors.wrapping_add(1);
                    ch = live_next(ch);
                }
                rs_cutscene_cb_hover_tints_clear();
                rs_cutscene_cb_gr_set_vsync(true);
                frame_show_loading_icon = true;
                game_flags |= GF_CUTSCENE;
                game_flags |= 0x8000;
                if _stricmp((*(*cut()).data).name, cs(b"Placeholder\0")) == 0 {
                    cutscene_playing = true;
                }
                return;
            }
            i += 1;
        }
    }

    // ---- 0x4365e0 cutscene_start_special_cases ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_start_special_cases(name: *const c_char) {
        count(C_START_SPECIAL_CASES);
        if _stricmp(name, cs(b"serpent-dismount\0")) == 0 {
            rs_cutscene_cb_serpent_walk_anim();
        } else if _stricmp(name, cs(b"Nar-LeneleAct4\0")) == 0 {
            Snow_enabled = false;
        }
    }

    // ---- 0x436620 cutscene_cleanup ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_cleanup() {
        count(C_CLEANUP);
        if game_flags & GF_CUTSCENE == 0 || (*cut()).data.is_null() {
            return;
        }
        frame_show_loading_icon = false;
        cutscene_active_count = cutscene_active_count.wrapping_sub(1);
        cutscene_frametime = 0.0;
        rs_cutscene_cb_snd_level_release();
        if cutscene_stream_sound >= 0 {
            rs_cutscene_cb_snd_stop_fade(cutscene_stream_sound, 200);
            cutscene_stream_sound = -1;
        }
        game_flags &= !GF_CUTSCENE;
        if cutscene_saved_music >= 0 {
            rs_cutscene_cb_music_play(cutscene_saved_music, true);
            cutscene_saved_music = -1;
        }
        game_flags |= 0x8000;
        cutscene_playing = false;
        rs_cutscene_cb_gr_set_vsync(false);
        rs_cutscene_end_special_cases((*(*cut()).data).name);
        rs_cutscene_cb_script_unload();
        let head = living_head();
        let mut ch = live_next(head);
        while ch != head {
            let hash = rs_cutscene_cb_name_hash_nocase(rs_cutscene_cb_get_name(ch));
            rs_cutscene_cb_goals_mark_keep(ch);
            rs_cutscene_cb_set_speed_scale(ch, rd::<f32>(ch, CH_RUN_SPEED), false);
            if ch_flags(ch) & 0x10 != 0 {
                rs_cutscene_cb_set_ai_active(ch, 1);
                set_ch_flags(ch, ch_flags(ch) & !0x10);
            }
            let mut i: i32 = 0;
            while i < cutscene_num_saved_actors {
                let r = (addr_of_mut!(cutscene_saved_actors) as *mut SavedActor).wrapping_offset(i as isize);
                if (*r).name_hash == hash {
                    if rd::<i32>(ch, CH_TYPE) != 7 && (*r).bits & 1 != 0 {
                        set_ch_flags(ch, ch_flags(ch) | CF_SUMMONLIKE);
                    } else {
                        set_ch_flags(ch, ch_flags(ch) & !CF_SUMMONLIKE);
                    }
                    if (*r).bits & 2 != 0 {
                        set_ch_flags(ch, ch_flags(ch) | 0x20);
                    } else {
                        set_ch_flags(ch, ch_flags(ch) & !0x20);
                    }
                    if species(ch) == 0 {
                        if (*r).bits & 4 != 0 {
                            rs_cutscene_cb_set_armour_alt_texture(ch, true, false);
                        } else {
                            rs_cutscene_cb_set_armour_alt_texture(ch, false, false);
                        }
                    }
                    if (*r).bits & 8 != 0 {
                        wr::<u32>(ch, CH_OBJ_FLAGS, rd::<u32>(ch, CH_OBJ_FLAGS) | 1);
                    } else {
                        wr::<u32>(ch, CH_OBJ_FLAGS, rd::<u32>(ch, CH_OBJ_FLAGS) & !1);
                    }
                    break;
                }
                i += 1;
            }
            rs_cutscene_cb_refresh_item_status_effects(ch);
            ch = live_next(ch);
        }
        rs_cutscene_cb_level_ambient_unpause_all();
        rs_cutscene_cb_camera_end_sequence(true);
        rs_cutscene_cb_fog_set_distances(cutscene_saved_fog_near, cutscene_saved_fog_far); // (near, far): D3204
        Gr_level_fog_multiplier = cutscene_saved_fog_multiplier;
        if (*(*cut()).data).num_vissets != 0 {
            rs_cutscene_cb_level_vis_force_end();
        }
        if !cur_summon.is_null() && ch_flags(cur_summon) & 0x800 != 0 {
            let fx_head = addr_of_mut!(fx_active_list) as *mut u8;
            let mut c = rd::<*mut u8>(fx_head, FX_NEXT);
            loop {
                let next = rd::<*mut u8>(c, FX_NEXT);
                if c == fx_head {
                    break;
                }
                if rd::<i32>(c, FX_OWNER) == rd::<i32>(cur_summon, CH_HANDLE) {
                    rs_cutscene_cb_fx_destroy(rd::<i32>(c, FX_HANDLE));
                }
                c = next;
            }
        }
        rs_cutscene_cb_printf_int(cs(b"killing off %d effects\n\0"), (*(*cut()).data).num_shot_effects as i32);
        let mut i: i32 = 0;
        while i < (*(*cut()).data).num_shot_effects as i32 {
            if *fx_handle_slot(i) != -1 {
                rs_cutscene_cb_printf_int(cs(b"killing effect %d\n\0"), i);
                rs_cutscene_cb_fx_destroy(*fx_handle_slot(i));
                *fx_handle_slot(i) = -1;
            }
            i += 1;
        }
        rs_cutscene_unload(cut());
        rs_cutscene_cb_effects_release_cutscene_memory();
        rs_cutscene_cb_frametime_restore_limits();
        if game_flags & 8 == 0 {
            rs_cutscene_cb_ui_input_unlock();
        }
        rs_cutscene_cb_fx_resume();
        rs_cutscene_cb_summon_restore();
        rs_cutscene_cb_gr_fade_in(0);
        rs_cutscene_cb_levelrender_fade_reset();
        if ch_flags(cur_character) & CF_COMBAT_READY != 0 {
            rs_cutscene_cb_combat_mode_set(true);
        } else {
            rs_cutscene_cb_combat_mode_set(false);
        }
    }

    // ---- 0x436a60 cutscene_end_special_cases ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_end_special_cases(name: *const c_char) {
        count(C_END_SPECIAL_CASES);
        if _stricmp(name, cs(b"Nar-LeneleAct4\0")) == 0 {
            Snow_enabled = true;
        }
    }

    // ---- 0x436a90 cutscene_sequence_update ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_sequence_update() {
        count(C_SEQUENCE_UPDATE);
        let c = cut();
        if game_flags & GF_CUTSCENE == 0 || (*c).data.is_null() || rs_cutscene_cb_game_is_paused() {
            return;
        }
        (*c).sequence_started = false;
        let rem: f32;
        if ((*c).cur_sequence as i32) < 0 {
            rem = 0.0;
        } else {
            // FIXED_BUILD: G3 CutsceneTimer (the unsigned difference, then converted)
            let t = maths::shot_seconds(rs_cutscene_cb_time_ms(), (*c).start_time);
            cutscene_frametime = maths::frame_time(t, cutscene_last_time);
            cutscene_last_time = t;
            rem = maths::shot_remaining((*seq((*c).cur_sequence as i32)).end, (*c).time_offset, t);
        }
        if rem <= 0.0 {
            (*c).cur_sequence = (*c).cur_sequence.wrapping_add(1);
            if (*c).cur_sequence >= (*c).num_sequences {
                rs_cutscene_cleanup();
                if game_flags & 8 != 0 {
                    rs_cutscene_cb_gameseq_set_state(1);
                }
            } else {
                if (*c).cur_sequence == 0 {
                    (*c).start_time = rs_cutscene_cb_time_ms();
                    cutscene_stream_sound = rs_cutscene_cb_snd_play_streamed((*c).soundtrack_sound, 1.0, 0.0);
                    cutscene_last_time = 0.0;
                }
                (*c).sequence_started = true;
                rs_cutscene_cb_camera_start_sequence(seq((*c).cur_sequence as i32));
            }
        }
    }

    // ---- 0x436c00 cutscene_events_frame ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_events_frame() {
        count(C_EVENTS_FRAME);
        let c = cut();
        if game_flags & GF_CUTSCENE == 0 || (*c).data.is_null() || rs_cutscene_cb_game_is_paused() {
            return;
        }
        if ((*c).cur_sequence as i32) < 0 || (*c).cur_sequence >= (*c).num_sequences {
            return;
        }
        frame_show_loading_icon = false;
        if (*c).sequence_started {
            if (*c).cur_sequence == 0 {
                let d = (*c).data;
                if (*d).num_fades as i32 > 0 && (*ent_fade(d, 0)).fade_out == 0 {
                    rs_cutscene_cb_gr_fade_out(0);
                } else {
                    rs_cutscene_cb_gr_fade_in(0);
                }
            }
            let mut ix: i32 = 0;
            while ix < (*(*c).data).num_shot_effects as i32 {
                let se = ent_shot_effect((*c).data, ix);
                if (*se).shot as i32 == (*c).cur_sequence as i32 {
                    if !(*se).character.is_null() {
                        let a = find_actor((*ent_shot_effect((*c).data, ix)).character);
                        let h = if a != living_head() {
                            rs_cutscene_cb_fx_attach_to_character(
                                (*ent_shot_effect((*c).data, ix)).name,
                                rd::<i32>(a, CH_HANDLE),
                                -1,
                                -1,
                                false,
                                false,
                            )
                        } else {
                            rs_cutscene_cb_fx_create_world((*ent_shot_effect((*c).data, ix)).name, true)
                        };
                        *fx_handle_slot(ix) = h;
                    } else if !rs_cutscene_cb_stristr((*se).name, cs(b"camera\0")).is_null() {
                        let h = rs_cutscene_cb_fx_create_at_camera((*ent_shot_effect((*c).data, ix)).name, true);
                        *fx_handle_slot(ix) = h;
                    } else {
                        let h = rs_cutscene_cb_fx_create_world((*ent_shot_effect((*c).data, ix)).name, true);
                        *fx_handle_slot(ix) = h;
                    }
                } else if (*se).shot as i32 > (*c).cur_sequence as i32 {
                    break;
                }
                ix += 1;
            }
            let mut ix: i32 = 0;
            while ix < (*(*c).data).num_shot_effects as i32 {
                if *fx_handle_slot(ix) != -1 {
                    let eff = ent_shot_effect((*c).data, ix);
                    if (*eff).length as i32 > 0 && (*c).cur_sequence as i32 >= (*eff).shot as i32 + (*eff).length as i32 {
                        let po = rs_cutscene_cb_obj_from_handle_b(*fx_handle_slot(ix));
                        if !po.is_null() {
                            rs_cutscene_cb_printf(cs(b"Stopping render of effect\n\0"));
                            wr::<u32>(po, OBJ_FLAGS, rd::<u32>(po, OBJ_FLAGS) & !1);
                        }
                    }
                }
                ix += 1;
            }
            let mut ix: i32 = 0;
            while ix < (*(*c).data).num_minitracks as i32 {
                let mt = ent_minitrack((*c).data, ix);
                if (*mt).shot as i32 == (*c).cur_sequence as i32 {
                    rs_cutscene_cb_snd_play(*minitrack_sound_slot(c, ix), 1.0, 0.0, 0, 0);
                } else if (*mt).shot as i32 > (*c).cur_sequence as i32 {
                    break;
                }
                ix += 1;
            }
        }
        if ((*c).cur_fade_event as i32) < (*(*c).data).num_fades as i32 {
            let fade = ent_fade((*c).data, (*c).cur_fade_event as i32);
            if (*c).cur_sequence as i32 >= (*fade).shot as i32 {
                let sq = seq((*c).cur_sequence as i32);
                // part of FIXED_BUILD G3
                let now = maths::shot_seconds(rs_cutscene_cb_time_ms(), (*c).start_time);
                if maths::fade_due((*c).time_offset, now, (*sq).start, (*fade).time) {
                    match (*fade).fade_out {
                        1 => rs_cutscene_cb_gr_fade_out(maths::fade_ms((*fade).length)),
                        0 => rs_cutscene_cb_gr_fade_in(maths::fade_ms((*fade).length)),
                        _ => {}
                    }
                    (*c).cur_fade_event = (*c).cur_fade_event.wrapping_add(1);
                }
            }
        }
        let mut fog_near: f32 = 0.0;
        let mut fog_far: f32 = 0.0;
        rs_cutscene_get_fog_distances(c, &mut fog_near, &mut fog_far);
        rs_cutscene_cb_fog_set_distances(fog_near, fog_far);
        rs_cutscene_apply_vis_overrides(c);
        rs_cutscene_cb_script_entries_frame();
    }

    // ---- 0x437120 cutscene_shutdown_stub ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_shutdown_stub() {
        count(C_SHUTDOWN_STUB);
    }

    /// The rider off its mount (the three escape branches of cutscene_play_escape).
    unsafe fn dismount(rider: *mut u8) {
        if rider.is_null() {
            return;
        }
        let mount = rs_cutscene_cb_get_mount(rider);
        if !mount.is_null() {
            wr::<u32>(mount, CH_MOUNT_FLAGS, 0);
            wr::<i32>(mount, CH_MOUNT_LINK, -1);
            wr::<i32>(mount, CH_AI_TARGET, -1);
            set_ch_flags(mount, ch_flags(mount) & !0x20);
            wr::<u32>(rider, CH_MOUNT_FLAGS, 0);
            wr::<i32>(rider, CH_MOUNT_LINK, -1);
            set_ch_flags(rider, ch_flags(rider) | CF_COMBAT_READY);
        }
    }

    // ---- 0x437130 cutscene_play_escape ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_play_escape() {
        count(C_PLAY_ESCAPE);
        game_flags &= !GF_ESCAPE_CUTSCENE;
        if cutscene_pending_name.is_null() {
            return;
        }
        rs_cutscene_cb_ui_input_lock();
        let head = living_head();
        if _stricmp(cutscene_pending_name, cs(b"Tiger-Escape\0")) == 0 {
            wr::<i32>(addr_of_mut!(tiger) as *mut u8, BOSS_TARGET_STAGE, 3);
            let mut rider: *mut u8 = null_mut();
            let mut ch = live_next(head);
            while ch != head {
                if species(ch) == SPECIES_TIGER_RIDER {
                    rider = ch;
                }
                ch = live_next(ch);
            }
            dismount(rider);
        } else if _stricmp(cutscene_pending_name, cs(b"Serpent-Escape\0")) == 0 {
            wr::<i32>(addr_of_mut!(serpent) as *mut u8, BOSS_TARGET_STAGE, 3);
            let rider = rs_cutscene_cb_living_from_handle(rd::<i32>(addr_of_mut!(serpent) as *mut u8, SERPENT_HANDLES));
            dismount(rider);
        } else if _stricmp(cutscene_pending_name, cs(b"PHNX-Escape\0")) == 0 {
            wr::<i32>(addr_of_mut!(phoenix) as *mut u8, BOSS_TARGET_STAGE, 3);
            let mut rider: *mut u8 = null_mut();
            let mut ch = live_next(head);
            while ch != head {
                if species(ch) == SPECIES_PHOENIX_RIDER {
                    rider = ch;
                    break;
                }
                ch = live_next(ch);
            }
            dismount(rider);
        }
        rs_cutscene_play(cutscene_pending_name);
        cutscene_pending_name = null_mut();
    }

    // ---- 0x437400 cutscene_change_level_for ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_change_level_for(name: *const c_char) {
        count(C_CHANGE_LEVEL_FOR);
        let mut i: i32 = 0;
        while i < cutscene_num_entries {
            if _stricmp(name, (*entry(i)).name) == 0 {
                rs_cutscene_cb_game_change_level((*entry(i)).level, (*entry(i)).script);
                game_flags |= GF_ESCAPE_CUTSCENE | 8;
                cutscene_pending_name = (*entry(i)).name;
                return;
            }
            i += 1;
        }
    }

    // ---- 0x437650 cmd_stop_cutscene ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_cutscene_cmd_stop_cutscene() {
        count(C_CMD_STOP_CUTSCENE);
        rs_cutscene_cleanup();
    }
}
