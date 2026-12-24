//! Round 5 of the parallel Rust port (2026-12-15): game/unnamed_fx_0x489c40.cpp (Sum.exe 0x489c40-0x48d7bf): the
//! game's effect objects (the pool of 48, the active list, the 20 character links, the per-frame update fx_frame and
//! every fx_* creator) and the blob shadow bitmaps. src/rust/notes/fx.md has the pre-port check, the ledger and the
//! traps.
//!
//! Each `rs_fx_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), as read in the clang x64 assembly of the unit
//! (2026-12-15), with the round's 64-bit fixes D27220-D27227 (the unit's pre-port check) and round 4's D27205:
//! - a float expression of more than one operation is evaluated in double and rounded at the store, the argument,
//!   the cast or the return; a single float operation is written in f32; `(int)` of a double is cvttsd2si (`cvtt`);
//! - the vector3 operators round each component; `cross` computes each component in double (so a component that is
//!   `a*0 - b*0` keeps the sign of zero clang gives it);
//! - float constants are f32 values widened to f64 (D27225 / D27226: the 1/4800 and 1/15 of the binary).
//! Left in C++: the effect_object constructor, destructor and virtual deinit (called through a shim), the static
//! initialisers of fx_active_list and fx_pool, and the two empty hooks fx_link_hook / fx_summon_hook (folded into the
//! shared empty function in the binary; called through shims).
//!
//! All data stays C++'s (fx_pool, fx_active_list, the link records and heads, fx_sky_list, the blob bitmaps), reached
//! by their plain names. effect_object, fx_char_link, Character, char_info, ItemType, vfx_instance, vfx_base and the
//! other records are read through byte offsets (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/fx_rust.h). vfx records keep the 32-bit layout (`PTR32` fields: 4 bytes,
//! zero-extended). `effect_object::target` is an int holding an ItemType pointer: written truncated, read
//! sign-extended (clang's `movsxd`). Every call out of the unit goes through the `extern "C"` shims `rs_fx_cb_*` of
//! src/decomp/modern/rust_fx.cpp, except the C runtime's `strcmp`, `_stricmp` and `printf`. Calls between the unit's
//! ported functions are plain Rust calls, counted.
//!
//! `cargo test` builds only the arithmetic below (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The arithmetic of the unit that is worth a host test (no C++ data).
pub mod maths {
    use crate::glue::{cvtt, sqrt_f64};

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }

    /// shadow_create_blob_bitmap's pixel of ramp i at (dx, y) (D27220: scale, root and v in double).
    pub fn blob_pixel(i: u32, dx: i32, y: i32) -> u8 {
        let scale = 32.0 / ((32u32.wrapping_sub(i)) as f64);
        let mut v = 32.0 - sqrt_f64((dx.wrapping_mul(dx).wrapping_add(y.wrapping_mul(y))) as f64);
        if 0.0 > v {
            v = 0.0;
        }
        v *= scale;
        if 32.0 < v {
            v = 32.0;
        }
        v *= 255.0;
        cvtt(v * w(0.03125)) as u8
    }

    /// fx_frame kind 5 / 6: the character's alpha byte from the progress: `(ubyte)(int)(255 - p * 235)` in double.
    pub fn fade_alpha(progress: f32) -> u8 {
        cvtt(255.0 - w(progress) * 235.0) as u8
    }

    /// fx_is_finished's progress `1 - left / (frames * (1/15 as a float))` (D27226), rounded at the store.
    pub fn progress(left: f32, frames: i16) -> f32 {
        let k: f32 = 1.0f32 / 15.0f32;
        (1.0 - w(left) / (frames as f64 * w(k))) as f32
    }

    /// fx_frame kind 11: the radius step; returns (stored radius, done) (D27224: the compare on the double).
    pub fn area_radius(radius: f32, frametime: f32) -> (f32, bool) {
        let r = w(radius) + w(frametime) * w(4.72f32);
        (r as f32, r >= w(5.003f32))
    }

    /// fx_frame kind 16: an emitter's run time in ms (D27225: unrounded, the float constant 1/4800).
    pub fn emitter_ms(rate: f32, frames: i32) -> i32 {
        let k: f32 = 1.0f32 / 4800.0f32;
        cvtt((w(rate) + 1.0) * frames as f64 * w(k) * 1000.0)
    }

    /// fx_frame kind 16: a particle descriptor's run time in ms: `(int)((time_b + time_a) * 1000)` in double.
    pub fn desc_ms(time_a: f32, time_b: f32) -> i32 {
        cvtt((w(time_b) + w(time_a)) * 1000.0)
    }

    /// fx_missile_hit's trail timeout: `(int)(((distance * 0.75f) * 1000.0f) * 0.05f)` in double.
    pub fn trail_timeout_ms(dist: f32) -> i32 {
        cvtt(((w(dist) * w(0.75)) * 1000.0) * w(0.05f32))
    }

    /// A component times the unrounded frametime * k, rounded once (D27221 / D27222).
    pub fn scale_step(c: f32, frametime: f32, k: f32) -> f32 {
        (w(c) * (w(frametime) * w(k))) as f32
    }

    /// vector3::len_sq as the binary leaves it, unrounded (D27227): x*x + y*y + z*z in that order.
    pub fn len_sq_unrounded(x: f32, y: f32, z: f32) -> f64 {
        w(x) * w(x) + w(y) * w(y) + w(z) * w(z)
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn blob_centre_and_edge() {
        assert_eq!(blob_pixel(0, 0, 0), 255);
        assert_eq!(blob_pixel(0, 32, 32), 0);
        // ramp 15 is steeper: 32 / 17; at radius 10 it is clamped to 32, at radius 16 it is 240
        assert_eq!(blob_pixel(15, 10, 0), 255);
        assert_eq!(blob_pixel(15, 16, 0), 240);
    }

    #[test]
    fn float_constants_are_floats() {
        // D27226: 1/15 as a float, not as a double
        let k = 1.0f32 / 15.0f32;
        assert_eq!(k.to_bits(), 0x3d88_8889);
        assert_eq!(progress(0.0, 30), 1.0);
        // D27225: 1/4800 as a float (0x395a740e, the binary's 0x581ab4)
        assert_eq!((1.0f32 / 4800.0f32).to_bits(), 0x395a_740e);
        assert_eq!(emitter_ms(0.0, 4800), 1000);
    }

    #[test]
    fn area_done_on_unrounded_sum() {
        let (r, done) = area_radius(0.0, 0.0);
        assert_eq!((r, done), (0.0, false));
        let (_, done) = area_radius(5.003, 0.0);
        assert!(done);
    }

    #[test]
    fn fade() {
        assert_eq!(fade_alpha(0.0), 255);
        assert_eq!(fade_alpha(1.0), 20);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::{self, w};
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of_mut, null, null_mut};

    // ---- The counters (address order; the glue's fn_names follow it) -------------------------------------------
    pub const C_FX_ALLOC: usize = 0;
    pub const C_OBJ_FROM_HANDLE_B: usize = 1;
    pub const C_SHADOW_CREATE_BLOB_BITMAP: usize = 2;
    pub const C_SHADOWS_INIT: usize = 3;
    pub const C_FX_LISTS_INIT: usize = 4;
    pub const C_FX_SHUTDOWN: usize = 5;
    pub const C_FX_DESTROY_ALL: usize = 6;
    pub const C_FX_LEVEL_ENTER: usize = 7;
    pub const C_FX_SKY_LIST_CLEAR: usize = 8;
    pub const C_FX_LEVEL_LEAVE: usize = 9;
    pub const C_FX_SKY_LIST_CLEAR_THUNK: usize = 10;
    pub const C_FX_LEVEL_RESTART: usize = 11;
    pub const C_FX_FRAME: usize = 12;
    pub const C_FX_BIND_CHARACTER_TAGS: usize = 13;
    pub const C_FX_UPDATE_INSTANCE: usize = 14;
    pub const C_FX_UPDATE_MISSILE: usize = 15;
    pub const C_FX_MISSILE_HIT: usize = 16;
    pub const C_FX_COUNT_SPELLS: usize = 17;
    pub const C_FX_ADD_EFFECT: usize = 18;
    pub const C_FX_CREATE_INSTANCE: usize = 19;
    pub const C_FX_ATTACH_TO_CHARACTER: usize = 20;
    pub const C_FX_CREATE_AT_CAMERA: usize = 21;
    pub const C_FX_CREATE_MISSILE: usize = 22;
    pub const C_FX_NEW: usize = 23;
    pub const C_STATUS_EFFECT_UPDATE_FX: usize = 24;
    pub const C_FX_CREATE_GROUND_EFFECT: usize = 25;
    pub const C_FX_CREATE_STATUS_EFFECT: usize = 26;
    pub const C_FX_CREATE_SPELL_AREA: usize = 27;
    pub const C_FX_CREATE_SPELL_EFFECT_NEAR: usize = 28;
    pub const C_FX_CREATE_SPELL_EFFECT_FACING: usize = 29;
    pub const C_TITUS_ROCK_ERUPT_FX: usize = 30;
    pub const C_CHARACTER_EQUIP_ITEM_FX: usize = 31;
    pub const C_FX_CREATE_SPELL_EFFECT_AT: usize = 32;
    pub const C_SUMMON_SPAWN_EFFECT: usize = 33;
    pub const C_FX_GET_STATUS_HOLDER: usize = 34;
    pub const C_STATUS_STONE_FX: usize = 35;
    pub const C_FX_STOP_STATUS_EFFECTS: usize = 36;
    pub const C_FX_STOP_STATUS_AURA: usize = 37;
    pub const C_FX_CREATE_WORLD: usize = 38;
    pub const C_FX_SET_TARGET: usize = 39;
    pub const C_FX_STOP: usize = 40;
    pub const C_FX_DESTROY: usize = 41;
    pub const C_FX_IS_FINISHED: usize = 42;
    pub const C_FX_REMOVE_MISSILES_FROM: usize = 43;
    pub const C_FX_END_OWNED: usize = 44;
    pub const C_LEVEL_LIGHT_GET: usize = 45;
    pub const C_FX_SUMMON_HOOK_STUB: usize = 46;
    pub const C_FX_LINK_CHARACTER_OBJ: usize = 47;
    pub const C_FX_LINK_CHARACTER: usize = 48;
    pub const C_FX_FIND_SPAWN_POINT: usize = 49;
    pub const C_FX_DISABLE_BY_EFFECT_NAME: usize = 50;
    pub const C_FX_PAUSE_FOR_CUTSCENE: usize = 51;
    pub const C_FX_DESTROY_SPELL_EFFECTS: usize = 52;
    pub const C_FX_RESUME_AFTER_CUTSCENE: usize = 53;
    /// The functions; the slots after them count events.
    pub const C_FUNCS: usize = 54;
    /// fx_frame collected an 11th or later fire / blizzard / dark wall area: the C++ writes past its `areas[10]` on
    /// the stack (undefined behaviour); the Rust keeps up to 48 (the pool size) and counts each extra one.
    pub const C_EV_AREAS_OVER_10: usize = 54;
    /// fx_create_world stored a sky effect at fx_sky_list[5] or later (no bound check in the original; the Rust
    /// writes there as the C++ does, through a raw pointer, and counts it).
    pub const C_EV_SKY_OVER_5: usize = 55;
    pub const C_COUNT: usize = 56;
    rs_counters!(rs_fx_counters, FxCounters, C_COUNT);

    // ---- Records -----------------------------------------------------------------------------------------------
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct M3 {
        pub r: V3,
        pub u: V3,
        pub f: V3,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct V2 {
        pub x: f32,
        pub y: f32,
    }
    /// avoid_area_desc (0x30).
    #[repr(C)]
    pub struct AvoidDesc {
        pub unk00: i32,
        pub shape: i32,
        pub cx: f32,
        pub cz: f32,
        pub ax: f32,
        pub az: f32,
        pub bx: f32,
        pub bz: f32,
        pub extent_a: f32,
        pub extent_b: f32,
        pub unk28: f32,
        pub owner: i32,
    }
    const _: () = assert!(core::mem::size_of::<AvoidDesc>() == 0x30);
    /// spell_hit (0x60): spell +0, source +4, pos +8, orient +0x10, source_type +0x18, pad +0x1c, item +0x20,
    /// power +0x28, the spell effect record's copy +0x2c (D27205).
    #[repr(C, align(8))]
    pub struct Hit(pub [u8; 0x60]);

    pub type Ch = *mut u8; // Character *
    pub type Fx = *mut u8; // effect_object *
    pub type Vi = *mut u8; // vfx_instance *
    pub type Base = *mut u8; // vfx_base *

    // effect_object (0x130 in the 64-bit build)
    const FX_SIZE: usize = 0x130;
    const O_TYPE: usize = 0x18;
    const O_POS: usize = 0x1c;
    const O_CENTRE: usize = 0x34;
    const O_ORIENT: usize = 0x48;
    const O_HANDLE: usize = 0x90;
    const O_FLAGS: usize = 0x94;
    const FX_NEXT: usize = 0xa8;
    const FX_PREV: usize = 0xb0;
    const FX_INSTANCE: usize = 0xb8;
    const FX_KIND: usize = 0xc0;
    const FX_SPELL: usize = 0xc4;
    const FX_SOURCE: usize = 0xc8;
    const FX_CASTER: usize = 0xcc;
    const FX_OWNER: usize = 0xd0;
    const FX_TRAIL_BITMAP: usize = 0xd4;
    const FX_BITS: usize = 0xd8;
    const FX_TARGET: usize = 0xdc;
    const FX_HIT_HANDLES: usize = 0xe0;
    const FX_TIMER: usize = 0xf8;
    const FX_SOUND: usize = 0xfc;
    const FX_RADIUS: usize = 0x100;
    const FX_START: usize = 0x104;
    const FX_AIM: usize = 0x110;
    const FX_AVOID_AREA: usize = 0x11c;
    const FX_SPELL_EFFECT: usize = 0x128;
    // fx_char_link (0x28)
    const L_NEXT: usize = 0x0;
    const L_PREV: usize = 0x8;
    const L_FX: usize = 0x10;
    const L_UNK0C: usize = 0x18;
    const L_CHARACTER: usize = 0x20;
    const L_SIZE: usize = 0x28;
    const NUM_LINKS: usize = 20;
    // Character
    const CH_TYPE: usize = 0x18;
    const CH_POS: usize = 0x1c;
    const CH_CENTRE: usize = 0x34;
    const CH_ORIENT: usize = 0x48;
    const CH_INSTANCE: usize = 0x328;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_LEVEL: usize = 0x664;
    const CH_LAYER: usize = 0x6f0;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_EQUIPMENT: usize = 0x7c8;
    const CF_DEAD: u32 = 0x80;
    // char_info
    const CI_SIZE_FIELD: usize = 0xe4;
    const CI_PROP_TAG_BONES: usize = 0x200;
    // ItemType, item_info, item_charge_effect
    const IT_KIND: usize = 0x8;
    const IT_ANIMATION: usize = 0x20;
    const IT_SLOT: usize = 0x2c;
    const IT_CHARGE_EFFECT: usize = 0x90;
    const CE_UNK0C: usize = 0xc;
    const II_TYPE: usize = 0x8;
    // character_instance
    const CIN_UNKB4: usize = 0xcc;
    const CIN_CHARACTER: usize = 0x40;
    // vfx_instance (32-bit layout)
    const VI_ID_BITS: usize = 0x0;
    const VI_CATEGORY: usize = 0x8;
    const VI_TIME: usize = 0x10;
    const VI_LENGTH: usize = 0x14;
    const VI_NODES: usize = 0x18;
    const VI_EMITTERS: usize = 0x20;
    const N98_GLOW: usize = 0x8c;
    const N98_NEXT: usize = 0x90;
    const NB0_NUM_LIVE: usize = 0x96;
    const NB0_NEXT: usize = 0xa8;
    // vfx_base and its records (32-bit layout)
    const VB_NAME: usize = 0x0;
    const VB_NUM_EMITTERS: usize = 0x8;
    const VB_NUM_FRAMES: usize = 0x12;
    const VB_NUM_DESC21C: usize = 0x16;
    const VB_FLAGS: usize = 0x18;
    const VB_NODE_DESCS: usize = 0x20;
    const VB_EMITTERS: usize = 0x28;
    const VB_DESCS21C: usize = 0x2c;
    const VB_UNK40: usize = 0x40;
    const ND_SIZE: u32 = 0xa8;
    const ND_FLAGS: usize = 0x18;
    const ND_GLOW_RADIUS: usize = 0x28;
    const EM_SIZE: usize = 0xe8;
    const EM_FRAMES: usize = 0x20;
    const EM_RATE: usize = 0x24;
    const D21C_SIZE: usize = 0x21c;
    const D21C_TIME_A: usize = 0x4c;
    const D21C_TIME_B: usize = 0x50;
    // spell_info (0xa8), spell_effect, spell_cast_params
    const SP_SIZE: isize = 0xa8;
    const SP_HIT_EFFECT: usize = 0x28;
    const SP_MISC_EFFECT: usize = 0x48;
    const SP_DURATION: usize = 0x8c;
    const SE_DATA: usize = 0x4;
    const SE_SIZE: usize = 0x34;
    const PR_TARGET: usize = 0x4;
    // attached_light (0x98), pf_grid_cell, seg2d
    const AL_SIZE: isize = 0x98;
    const GC_NUM_WALLS: usize = 0x4;
    const GC_WALLS: usize = 0x8;
    const SEG_A: usize = 0x0;
    const SEG_B: usize = 0x8;

    const STATUS_LIGHT: c_int = 7;
    const STATUS_INVISIBLE: c_int = 8;
    const STATUS_PARALYZE: c_int = 10;
    const STATUS_FIREWALL: c_int = 14;
    const STATUS_BLIZZARD: c_int = 15;
    const STATUS_ICE_COFFIN: c_int = 16;
    const STATUS_DARK_WALL: c_int = 17;
    const SPELL_GENERIC_ARROW: i32 = 0x37;

    extern "C" {
        // The unit's data (C++ globals; plain names).
        static mut fx_pool: u8; // effect_object[48], stride 0x130
        static mut fx_active_list: u8; // effect_object sentinel
        static mut fx_char_link_nodes: u8; // fx_char_link[20]
        static mut fx_char_link_free: u8;
        static mut fx_char_link_used: u8;
        static mut fx_sky_list: [Fx; 5];
        static mut fx_num_sky: c_int;
        static mut fx_count: c_int;
        static mut shadow_bm: c_int;
        static mut shadow_blob_bms: [c_int; 16];
        static mut shadow_blob_palette: [u8; 768];
        static mut shadow_blob_pixels: [u8; 16 * 4096];
        // The game's data the unit reads or writes.
        static mut game_flags: c_int;
        static mut living_list: u8; // Character sentinel
        static mut spells: u8; // spell_info[], stride 0xa8
        static mut vfx_last_mesh_instance: *mut u8;
        static mut vfx_active_instance: *mut u8;
        static mut vector3_zero: V3;
        static mut identity_matrix: M3;
        static mut attached_light_slots: u8; // attached_light[], stride 0x98
        static mut pf_grid_cell_results: [*mut u8; 100];

        fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;

        // The shims (modern/rust_fx.cpp).
        // camera_view_pos / camera_view_orient are macros for game_camera.view_pos / view_orient (D2205).
        fn rs_fx_cb_camera_view_pos() -> *mut V3;
        fn rs_fx_cb_camera_view_orient() -> *mut M3;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_obj_from_handle")] fn rs_fx_cb_obj_from_handle(h: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_living_from_handle")] fn rs_fx_cb_living_from_handle(h: c_int) -> Ch;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_obj_link_new")] fn rs_fx_cb_link_new(o: *mut u8, ty: c_int);
        fn rs_fx_cb_deinit(o: *mut u8);
        fn rs_fx_cb_link_hook(fx: Fx, c: Ch);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_object_life_fx_summon_hook")] fn rs_fx_cb_summon_hook(fx: Fx, arg: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_effect_mem_vfx_load")] fn rs_fx_cb_vfx_load(name: *const c_char, a: c_int) -> Vi;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_effect_mem_vfx_instance_free")] fn rs_fx_cb_vfx_instance_free(vi: Vi);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_process")] fn rs_fx_cb_vfx_process(vi: Vi, frametime: f32, pos: *const V3, orient: *const M3) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_get_time_left")] fn rs_fx_cb_vfx_time_left(vi: Vi) -> f32;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_stop")] fn rs_fx_cb_vfx_stop(vi: Vi);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_is_stopped")] fn rs_fx_cb_vfx_is_stopped(vi: Vi) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_reset_flags")] fn rs_fx_cb_vfx_reset_flags(vi: Vi, a: bool, b: bool);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_get_node_name")] fn rs_fx_cb_vfx_node_name(vi: Vi, node: c_int) -> *const c_char;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_node_can_bind")] fn rs_fx_cb_vfx_node_can_bind(vi: Vi, node: c_int) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_bind_node")] fn rs_fx_cb_vfx_bind_node(vi: Vi, node: c_int, ci: *mut u8, tag: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_effect_mem_effect_get_base")] fn rs_fx_cb_effect_get_base(id: c_int) -> Base;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vfx_get_num_tags")] fn rs_fx_cb_base_num_tags(b: Base) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_effect_mem_effect_is_cutscene_base")] fn rs_fx_cb_effect_is_cutscene_base(id: c_int) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_skeleton_find_mesh_tag")] fn rs_fx_cb_find_mesh_tag(character: *mut u8, name: *const c_char) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_scene_effects_lamp_glow_add")] fn rs_fx_cb_lamp_glow_add(pos: *const V3, radius: f32) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_scene_effects_lamp_glow_load")] fn rs_fx_cb_lamp_glow_load();
        #[cfg_attr(feature = "retired_fx", link_name = "rs_scene_effects_lamp_glow_forget")] fn rs_fx_cb_lamp_glow_forget();
        #[cfg_attr(feature = "retired_fx", link_name = "rs_lights_init_slots")] fn rs_fx_cb_attached_lights_init_slots();
        #[cfg_attr(feature = "retired_fx", link_name = "rs_lights_clear_slots")] fn rs_fx_cb_attached_lights_clear_slots();
        #[cfg_attr(feature = "retired_fx", link_name = "rs_effect_mem_effects_release_level_memory")] fn rs_fx_cb_effects_release_level_memory();
        #[cfg_attr(feature = "retired_fx", link_name = "rs_bitmaps_create")] fn rs_fx_cb_bm_create(format: c_int, w: c_int, h: c_int, data: *mut u8, palette: *mut u8, a6: c_int) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_bitmaps_load")] fn rs_fx_cb_bm_load(name: *const c_char, a: c_int, b: c_int) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "_Z29sound_emitter_update_positioniPK7vector3S1_f")] fn rs_fx_cb_sound_update_position(e: c_int, pos: *const V3, vel: *const V3, f: f32);
        fn rs_fx_cb_sound_delete(e: c_int, ms: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "_Z20sound_create_emitteriii")] fn rs_fx_cb_sound_create_emitter(sound: c_int, update_ms: c_int, delay_ms: c_int) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_harm_has_status")] fn rs_fx_cb_has_status(c: Ch, status: c_int) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_harm_status_set_8")] fn rs_fx_cb_status_set_8(c: Ch, status: c_int, fx: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_harm_spell_apply_hit_effects")] fn rs_fx_cb_apply_hit_effects(c: Ch, h: *mut Hit);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_harm_get_hit_by_spell")] fn rs_fx_cb_get_hit_by_spell(c: Ch, spell: c_int, source: c_int, pos: *mut V3, orient: *mut M3,
                                     source_type: c_int, item: *mut u8, power: f32, preloaded: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_harm_status_effect_add")] fn rs_fx_cb_status_effect_add(c: Ch, status: c_int, ms: c_int, spell: c_int, value: f32, source: c_int,
                                      permanent: bool);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_harm_status_effect_cure")] fn rs_fx_cb_status_effect_cure(c: Ch, status: c_int, force: bool, restore_fx: bool);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_char_records_is_enemy")] fn rs_fx_cb_is_enemy(c: Ch, other: Ch) -> bool;
        fn rs_fx_cb_begin_emerge(c: Ch);
        fn rs_fx_cb_resolve_hit(c: Ch);
        fn rs_fx_cb_root_bone_transform(c: Ch, pos: *mut V3, orient: *mut M3);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_fx_cb_timer_elapsed_ms(t: *mut u8) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_mem_time_gt_elapsed")] fn rs_fx_cb_timer_elapsed(t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_mem_time_gt_valid")] fn rs_fx_cb_timer_valid(t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_mem_time_gt_invalidate")] fn rs_fx_cb_timer_invalidate(t: *mut u8);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_fx_cb_timer_set(t: *mut u8, ms: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_character_find_equipped_type")] fn rs_fx_cb_find_equipped_type(c: Ch, ty: *mut u8) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_late_bosses_titus_rock_erupt_damage")] fn rs_fx_cb_titus_rock_erupt_damage(pos: *const V3, source: c_int);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_scene_effects_snow_update")] fn rs_fx_cb_snow_update(frametime: f32);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_avoidance_avoid_area_contains_point")] fn rs_fx_cb_avoid_area_contains_point(pos: *const V3, layer: c_int, size: c_int, area: c_int) -> bool;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_avoidance_avoid_area_add")] fn rs_fx_cb_avoid_area_add(d: *mut AvoidDesc) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_spells_status_effect_modifier")] fn rs_fx_cb_status_effect_modifier(status: c_int, level: c_int) -> f32;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_spells_spell_missile_remove")] fn rs_fx_cb_spell_missile_remove(h: c_int) -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vq_distance")] fn rs_fx_cb_distance(a: *const V3, b: *const V3) -> f32;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vq_v3_normalize")] fn rs_fx_cb_normalize(v: *mut V3);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_vq_v3_normalize_safe")] fn rs_fx_cb_normalize_safe(v: *mut V3);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_matrix_set_from_forward")] fn rs_fx_cb_set_from_forward(m: *mut M3, f: *const V3);
        fn rs_fx_cb_matrix_angles(m: *mut M3, p: f32, b: f32, h: f32);
        fn rs_fx_cb_matrix_multiply(out: *mut M3, a: *const M3, b: *const M3);
        #[cfg_attr(feature = "retired_fx", link_name = "rs_engine_misc_frand")] fn rs_fx_cb_frand() -> f32;
        #[cfg_attr(feature = "retired_fx", link_name = "rand")] fn rs_fx_cb_rand() -> c_int;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_parse_strings_stristr")] fn rs_fx_cb_stristr(s: *const c_char, sub: *const c_char) -> *const c_char;
        #[cfg_attr(feature = "retired_fx", link_name = "rs_pf_cells_along_segment")] fn rs_fx_cb_pf_cells_along_segment(layer: c_int, size: c_int, a: *const V2, b: *const V2) -> c_int;
        fn rs_fx_cb_seg2d_intersect(a: *const V2, b: *const V2, c: *const V2, d: *const V2) -> bool;
    }
    use crate::glue::cfmt::printf;

    // ---- Small readers --------------------------------------------------------------------------------------------
    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.add(off) as *mut T).write_unaligned(v)
    }
    /// A `PTR32` field: 4 bytes, zero-extended.
    #[inline(always)]
    unsafe fn p32(p: *const u8, off: usize) -> *mut u8 {
        rd::<u32>(p, off) as usize as *mut u8
    }
    #[inline(always)]
    unsafe fn head() -> Fx {
        addr_of_mut!(fx_active_list)
    }
    #[inline(always)]
    unsafe fn pool(i: usize) -> Fx {
        (addr_of_mut!(fx_pool)).add(i * FX_SIZE)
    }
    #[inline(always)]
    unsafe fn link_free() -> *mut u8 {
        addr_of_mut!(fx_char_link_free)
    }
    #[inline(always)]
    unsafe fn link_used() -> *mut u8 {
        addr_of_mut!(fx_char_link_used)
    }
    #[inline(always)]
    unsafe fn living_head() -> Ch {
        addr_of_mut!(living_list)
    }
    #[inline(always)]
    unsafe fn sp(i: i32) -> *mut u8 {
        (addr_of_mut!(spells)).offset(i as isize * SP_SIZE)
    }
    #[inline(always)]
    unsafe fn sp_hit_effect(i: i32) -> *const c_char {
        rd(sp(i), SP_HIT_EFFECT)
    }
    #[inline(always)]
    unsafe fn sp_misc_effect(i: i32) -> *const c_char {
        rd(sp(i), SP_MISC_EFFECT)
    }
    #[inline(always)]
    unsafe fn next(fx: Fx) -> Fx {
        rd(fx, FX_NEXT)
    }
    #[inline(always)]
    unsafe fn handle(o: *const u8) -> i32 {
        rd(o, O_HANDLE)
    }
    #[inline(always)]
    unsafe fn kind(fx: Fx) -> i32 {
        rd(fx, FX_KIND)
    }
    #[inline(always)]
    unsafe fn spell(fx: Fx) -> i32 {
        rd(fx, FX_SPELL)
    }
    #[inline(always)]
    unsafe fn owner(fx: Fx) -> i32 {
        rd(fx, FX_OWNER)
    }
    #[inline(always)]
    unsafe fn caster(fx: Fx) -> i32 {
        rd(fx, FX_CASTER)
    }
    #[inline(always)]
    unsafe fn instance(fx: Fx) -> Vi {
        rd(fx, FX_INSTANCE)
    }
    #[inline(always)]
    unsafe fn bits(fx: Fx) -> u32 {
        rd(fx, FX_BITS)
    }
    #[inline(always)]
    unsafe fn set_bits(fx: Fx, v: u32) {
        wr(fx, FX_BITS, v)
    }
    /// `fx_flags |= m` (m within bits 0-16).
    #[inline(always)]
    unsafe fn flags_or(fx: Fx, m: u32) {
        set_bits(fx, bits(fx) | m)
    }
    /// `fx_flags = v` (bits 0-16).
    #[inline(always)]
    unsafe fn flags_set(fx: Fx, v: u32) {
        set_bits(fx, (bits(fx) & !0x1ffff) | (v & 0x1ffff))
    }
    /// `_bits20 = 0; _bits24 = -1`.
    #[inline(always)]
    unsafe fn bits_20_24(fx: Fx) {
        set_bits(fx, (bits(fx) & 0x000f_ffff) | 0xff00_0000)
    }
    #[inline(always)]
    unsafe fn hit_count(fx: Fx) -> u32 {
        (bits(fx) >> 17) & 7
    }
    #[inline(always)]
    unsafe fn set_hit_count(fx: Fx, n: u32) {
        set_bits(fx, (bits(fx) & !(7 << 17)) | ((n & 7) << 17))
    }
    /// `(ItemType *)fx->target`: the int sign-extended.
    #[inline(always)]
    unsafe fn target_ptr(fx: Fx) -> *mut u8 {
        rd::<i32>(fx, FX_TARGET) as isize as *mut u8
    }
    #[inline(always)]
    unsafe fn source_type(fx: Fx) -> c_int {
        if rd::<i32>(fx, FX_TARGET) != 0 {
            5
        } else {
            0
        }
    }
    #[inline(always)]
    unsafe fn timer(fx: Fx) -> *mut u8 {
        fx.add(FX_TIMER)
    }
    #[inline(always)]
    unsafe fn v3(p: *const u8, off: usize) -> V3 {
        rd(p, off)
    }
    #[inline(always)]
    unsafe fn pv3(p: *mut u8, off: usize) -> *mut V3 {
        p.add(off) as *mut V3
    }
    #[inline(always)]
    unsafe fn pm3(p: *mut u8, off: usize) -> *mut M3 {
        p.add(off) as *mut M3
    }
    #[inline(always)]
    unsafe fn live_next(c: Ch) -> Ch {
        rd(c, CH_LIVE_NEXT)
    }
    #[inline(always)]
    unsafe fn base_of(vi: Vi) -> Base {
        rs_fx_cb_effect_get_base((rd::<u32>(vi, VI_ID_BITS) >> 9) as c_int)
    }
    #[inline(always)]
    fn add(a: V3, b: V3) -> V3 {
        V3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    fn sub(a: V3, b: V3) -> V3 {
        V3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    #[inline(always)]
    fn neg(a: V3) -> V3 {
        V3 { x: -a.x, y: -a.y, z: -a.z }
    }
    /// vector3::cross: each component in double, rounded at the constructor.
    #[inline(always)]
    fn cross(a: V3, v: V3) -> V3 {
        V3 {
            x: (w(a.y) * w(v.z) - w(a.z) * w(v.y)) as f32,
            y: (w(a.z) * w(v.x) - w(a.x) * w(v.z)) as f32,
            z: (w(a.x) * w(v.y) - w(a.y) * w(v.x)) as f32,
        }
    }
    const IDENTITY: M3 = M3 {
        r: V3 { x: 1.0, y: 0.0, z: 0.0 },
        u: V3 { x: 0.0, y: 1.0, z: 0.0 },
        f: V3 { x: 0.0, y: 0.0, z: 1.0 },
    };

    /// fx_list_append(&fx_active_list, fx).
    unsafe fn fx_list_append(fx: Fx) {
        let h = head();
        let hp: Fx = rd(h, FX_PREV);
        wr(fx, FX_PREV, hp);
        wr(fx, FX_NEXT, h);
        wr(hp, FX_NEXT, fx);
        wr(h, FX_PREV, fx);
    }
    unsafe fn list_init(h: *mut u8) {
        wr(h, L_NEXT, h);
        wr(h, L_PREV, h);
    }
    unsafe fn list_append(h: *mut u8, e: *mut u8) {
        let hp: *mut u8 = rd(h, L_PREV);
        wr(e, L_PREV, hp);
        wr(e, L_NEXT, h);
        wr(hp, L_NEXT, e);
        wr(h, L_PREV, e);
    }
    unsafe fn list_remove(e: *mut u8) {
        let n: *mut u8 = rd(e, L_NEXT);
        let p: *mut u8 = rd(e, L_PREV);
        wr(p, L_NEXT, n);
        wr(n, L_PREV, p);
        wr(e, L_NEXT, null_mut::<u8>());
        wr(e, L_PREV, null_mut::<u8>());
    }

    /// FX_FILL_HIT(hit, fx, p, o) after `spell_hit hit;` (D27205: the record copy at +0x2c).
    unsafe fn fill_hit(h: &mut Hit, fx: Fx, p: *mut V3, o: *mut M3) {
        let b = h.0.as_mut_ptr();
        // the constructor's values (the copy below overwrites the rest)
        wr(b, 0x00, spell(fx));
        wr(b, 0x04, caster(fx));
        wr(b, 0x08, p);
        wr(b, 0x10, o);
        wr(b, 0x18, source_type(fx));
        wr(b, 0x20, target_ptr(fx));
        wr(b, 0x28, 0.0f32);
        core::ptr::copy_nonoverlapping(rd::<*const u8>(fx, FX_SPELL_EFFECT), b.add(0x2c), SE_SIZE);
    }
    #[inline(always)]
    fn hit_new() -> Hit {
        let mut h = Hit([0; 0x60]);
        unsafe {
            let b = h.0.as_mut_ptr();
            wr(b, 0x00, -1i32);
            wr(b, 0x04, -1i32);
        }
        h
    }
    unsafe fn get_hit(c: Ch, fx: Fx, pos: *mut V3, orient: *mut M3) {
        rs_fx_cb_get_hit_by_spell(c, spell(fx), caster(fx), pos, orient, source_type(fx), target_ptr(fx), 0.0, 1);
    }

    // ---- The functions, in address order -------------------------------------------------------------------------

    /// 0x489ce0 fx_alloc.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_alloc() -> Fx {
        count(C_FX_ALLOC);
        let mut i = 0;
        while i < 48 {
            if rd::<i32>(pool(i), O_TYPE) == 0 {
                break;
            }
            i += 1;
        }
        if i == 48 {
            return null_mut();
        }
        fx_count += 1;
        rs_fx_cb_link_new(pool(i), 2);
        pool(i)
    }

    /// 0x489f00 obj_from_handle_b.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_obj_from_handle_b(h: c_int) -> *mut u8 {
        count(C_OBJ_FROM_HANDLE_B);
        rs_fx_cb_obj_from_handle(h)
    }

    /// 0x489f10 shadow_create_blob_bitmap (D27220).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_shadow_create_blob_bitmap() -> c_int {
        count(C_SHADOW_CREATE_BLOB_BITMAP);
        let pal = addr_of_mut!(shadow_blob_palette) as *mut u8;
        for i in 0..256usize {
            *pal.add(i * 3) = i as u8;
            *pal.add(i * 3 + 1) = i as u8;
            *pal.add(i * 3 + 2) = i as u8;
        }
        let px = addr_of_mut!(shadow_blob_pixels) as *mut u8;
        for i in 0..16u32 {
            let mut y: i32 = 32;
            for row in 0..64usize {
                for x in 0..64u32 {
                    let dx = 32i32.wrapping_sub(x as i32);
                    *px.add(i as usize * 4096 + row * 64 + x as usize) = maths::blob_pixel(i, dx, y);
                }
                y -= 1;
            }
        }
        let bms = addr_of_mut!(shadow_blob_bms) as *mut c_int;
        for i in 0..16usize {
            *bms.add(i) = rs_fx_cb_bm_create(1, 64, 64, px.add(i * 4096), pal, -1);
        }
        0
    }

    /// 0x48a060 shadows_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_shadows_init() {
        count(C_SHADOWS_INIT);
        rs_fx_cb_lamp_glow_load();
        rs_fx_cb_attached_lights_init_slots();
        rs_fx_fx_lists_init();
        rs_fx_shadow_create_blob_bitmap();
        shadow_bm = rs_fx_cb_bm_load(c"Shadow01.tga".as_ptr(), -1, -1);
    }

    /// 0x48a090 fx_lists_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_lists_init() {
        count(C_FX_LISTS_INIT);
        list_init(link_free());
        wr(head(), FX_NEXT, head());
        wr(head(), FX_PREV, head());
        list_init(link_used());
        let nodes = addr_of_mut!(fx_char_link_nodes) as *mut u8;
        for i in 0..NUM_LINKS {
            list_append(link_free(), nodes.add(i * L_SIZE));
        }
    }

    /// 0x48a0e0 fx_shutdown.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_shutdown() {
        count(C_FX_SHUTDOWN);
        rs_fx_cb_lamp_glow_forget();
        rs_fx_cb_attached_lights_clear_slots();
        rs_fx_fx_destroy_all();
    }

    /// 0x48a0f0 fx_destroy_all.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_destroy_all() {
        count(C_FX_DESTROY_ALL);
        let h = head();
        let mut fx = next(h);
        let mut nx = next(fx);
        while fx != h {
            rs_fx_fx_destroy(handle(fx));
            fx = nx;
            nx = next(nx);
        }
        let used = link_used();
        let mut l: *mut u8 = rd(used, L_NEXT);
        let mut ln: *mut u8 = rd(l, L_NEXT);
        while l != used {
            list_remove(l);
            list_append(link_free(), l);
            l = ln;
            ln = rd(ln, L_NEXT);
        }
        vfx_active_instance = null_mut();
    }

    /// 0x48a190 fx_level_enter.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_level_enter() {
        count(C_FX_LEVEL_ENTER);
        rs_fx_cb_lamp_glow_load();
        rs_fx_fx_sky_list_clear();
    }

    /// 0x48a1a0 fx_sky_list_clear.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_sky_list_clear() {
        count(C_FX_SKY_LIST_CLEAR);
        let s = addr_of_mut!(fx_sky_list) as *mut Fx;
        for i in 0..5 {
            *s.add(i) = null_mut();
        }
        fx_num_sky = 0;
    }

    /// 0x48a1d0 fx_level_leave.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_level_leave() {
        count(C_FX_LEVEL_LEAVE);
        rs_fx_cb_lamp_glow_forget();
        rs_fx_fx_destroy_all();
        rs_fx_cb_attached_lights_clear_slots();
        rs_fx_fx_sky_list_clear_thunk();
        rs_fx_cb_effects_release_level_memory();
    }

    /// 0x48a1f0 fx_sky_list_clear_thunk.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_sky_list_clear_thunk() {
        count(C_FX_SKY_LIST_CLEAR_THUNK);
        rs_fx_fx_sky_list_clear();
    }

    /// 0x48a200 fx_level_restart.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_level_restart() {
        count(C_FX_LEVEL_RESTART);
        rs_fx_fx_destroy_all();
        rs_fx_cb_attached_lights_clear_slots();
        rs_fx_fx_sky_list_clear_thunk();
        rs_fx_cb_effects_release_level_memory();
        rs_fx_cb_attached_lights_init_slots();
        rs_fx_fx_lists_init();
        rs_fx_fx_sky_list_clear();
    }

    /// The `if (done == true) { fx_stop(fx->handle); continue; }` of fx_frame's cases: true = continue.
    #[inline(always)]
    unsafe fn stop_if(fx: Fx, done: bool) -> bool {
        if done {
            rs_fx_fx_stop(handle(fx));
        }
        done
    }

    /// The kinds 1 / 2 / 10 of fx_frame (on a character or object); true = `continue`.
    unsafe fn frame_follow(fx: Fx, frametime: f32) -> bool {
        let k = kind(fx);
        let o = rs_fx_cb_obj_from_handle(owner(fx));
        if !o.is_null() {
            if k == 2 {
                wr(fx, O_POS, add(v3(o, O_POS), v3(o, O_CENTRE)));
            } else {
                wr(fx, O_POS, v3(o, O_POS));
            }
            if base_of(instance(fx)).is_null() {
                rs_fx_fx_stop(handle(fx));
                return true;
            }
            if rd::<i16>(base_of(instance(fx)), VB_FLAGS) & 1 == 0 {
                wr(fx, O_ORIENT, rd::<M3>(o, O_ORIENT));
            }
        }
        let done = rs_fx_fx_update_instance(fx, frametime);
        if k == 10 {
            if !o.is_null() && !rs_fx_cb_has_status(o, STATUS_PARALYZE) {
                rs_fx_fx_attach_to_character(c"stone-fade.vfx".as_ptr(), owner(fx), -1, -1, false, false);
                rs_fx_fx_stop(handle(fx));
                return true;
            }
            return false;
        }
        if spell(fx) == 0xe {
            if !o.is_null() && !rs_fx_cb_has_status(o, STATUS_LIGHT) {
                rs_fx_fx_attach_to_character(sp_hit_effect(spell(fx)), owner(fx), -1, -1, false, false);
                rs_fx_fx_stop(handle(fx));
                return true;
            }
        } else if spell(fx) == 0x24 && bits(fx) & 0x100 == 0 && done && !o.is_null() {
            let h = rs_fx_fx_attach_to_character(sp_misc_effect(0x24), owner(fx), -1, -1, true, true);
            rs_fx_cb_status_set_8(o, STATUS_ICE_COFFIN, h);
        }
        stop_if(fx, done)
    }

    /// fx_frame kind 11 (a spell area); true = `continue`.
    unsafe fn frame_area(fx: Fx, frametime: f32) -> bool {
        let (r, done) = maths::area_radius(rd(fx, FX_RADIUS), frametime);
        wr(fx, FX_RADIUS, r);
        if game_flags & 2 != 0 {
            let se: *mut u8 = rd(fx, FX_SPELL_EFFECT);
            if se.is_null() {
                return stop_if(fx, done);
            }
            for i in 0..6usize {
                if spell(fx) == 0x17 || spell(fx) == 0x1e {
                    let se: *mut u8 = rd(fx, FX_SPELL_EFFECT);
                    let t = rs_fx_cb_living_from_handle(rd(se, SE_DATA + 4 * i));
                    if !t.is_null() {
                        let d = rs_fx_cb_distance(pv3(t, CH_POS), pv3(fx, O_POS));
                        if done || d <= rd::<f32>(fx, FX_RADIUS) {
                            let mut hit = hit_new();
                            fill_hit(&mut hit, fx, null_mut(), null_mut());
                            rs_fx_cb_apply_hit_effects(t, &mut hit);
                            if spell(fx) == 0x17 || spell(fx) == 0x1e {
                                let se: *mut u8 = rd(fx, FX_SPELL_EFFECT);
                                wr(se, SE_DATA + 4 * i, -1i32);
                            }
                        }
                    }
                }
            }
        } else {
            let mut i = 0u32;
            while i < hit_count(fx) {
                let hh = fx.add(FX_HIT_HANDLES + 4 * i as usize);
                if rd::<i32>(hh, 0) != -1 {
                    let t = rs_fx_cb_living_from_handle(rd(hh, 0));
                    if !t.is_null() {
                        if rs_fx_cb_distance(pv3(t, CH_POS), pv3(fx, O_POS)) > rd::<f32>(fx, FX_RADIUS) {
                            i += 1;
                            continue;
                        }
                        rs_fx_fx_create_spell_effect_facing(spell(fx), caster(fx), handle(t));
                        get_hit(t, fx, null_mut(), null_mut());
                    }
                    wr(hh, 0, -1i32);
                }
                i += 1;
            }
        }
        stop_if(fx, done)
    }

    /// fx_frame kind 14 (the hit when the timer runs out); true = `continue`.
    unsafe fn frame_at(fx: Fx, frametime: f32) -> bool {
        if rs_fx_cb_timer_elapsed(timer(fx)) && bits(fx) & 0x10 == 0 {
            if spell(fx) == 0x66 {
                let c = rs_fx_cb_living_from_handle(caster(fx));
                if !c.is_null() {
                    if game_flags & 2 != 0 {
                        let mut hit = hit_new();
                        for i in 0..6usize {
                            let se: *mut u8 = rd(fx, FX_SPELL_EFFECT);
                            let t = rs_fx_cb_living_from_handle(rd(se, SE_DATA + 4 * i));
                            if !t.is_null() {
                                fill_hit(&mut hit, fx, null_mut(), null_mut());
                                rs_fx_cb_apply_hit_effects(t, &mut hit);
                                let se: *mut u8 = rd(fx, FX_SPELL_EFFECT);
                                wr(se, SE_DATA + 4 * i, -1i32);
                            }
                        }
                    } else {
                        let lh = living_head();
                        let mut t = live_next(lh);
                        while t != lh {
                            if t != c {
                                get_hit(t, fx, null_mut(), null_mut());
                            }
                            t = live_next(t);
                        }
                    }
                }
            } else {
                let c = rs_fx_cb_living_from_handle(owner(fx));
                if !c.is_null() {
                    if game_flags & 2 != 0 {
                        let mut hit = hit_new();
                        fill_hit(&mut hit, fx, pv3(fx, FX_AIM), pm3(fx, O_ORIENT));
                        rs_fx_cb_apply_hit_effects(c, &mut hit);
                    } else {
                        get_hit(c, fx, null_mut(), null_mut());
                    }
                }
            }
            flags_or(fx, 0x10);
        }
        let done = rs_fx_fx_update_instance(fx, frametime);
        stop_if(fx, done)
    }

    /// fx_frame kind 16 (an equipped item's effect); true = `continue`.
    unsafe fn frame_item(fx: Fx, frametime: f32) -> bool {
        let mut keep = true;
        let c = rs_fx_cb_obj_from_handle(owner(fx));
        if c.is_null() {
            rs_fx_fx_stop(handle(fx));
            return true;
        }
        let slot = rs_fx_cb_find_equipped_type(c, target_ptr(fx));
        if slot < 0 {
            keep = false;
        } else {
            let item: *mut u8 = rd(c, CH_EQUIPMENT + 8 * slot as usize);
            if !item.is_null() {
                let ty: *mut u8 = rd(item, II_TYPE);
                let info: *mut u8 = rd(c, CH_INFO);
                let mut follow_only = false;
                if rd::<i32>(ty, IT_KIND) == 0 {
                    if rd::<i32>(c, CH_PROP_TAG) == 0 && instance(fx).is_null() {
                        let vi = rs_fx_cb_vfx_load(rd(ty, IT_ANIMATION), 0);
                        wr(fx, FX_INSTANCE, vi);
                        if !instance(fx).is_null() {
                            rs_fx_fx_bind_character_tags(instance(fx), rd(c, CH_INSTANCE),
                                                         rd::<i16>(info, CI_PROP_TAG_BONES) as c_int);
                            rs_fx_cb_vfx_reset_flags(instance(fx), true, false);
                            set_bits(fx, bits(fx) & !1);
                        }
                    } else if rd::<i32>(c, CH_PROP_TAG) != 0 {
                        if instance(fx).is_null() {
                            follow_only = true;
                        } else if !rs_fx_cb_timer_valid(timer(fx)) {
                            let base = base_of(instance(fx));
                            if base.is_null() {
                                // `break` out of the switch: no follow, no dead test
                                return false;
                            }
                            let mut longest: i32 = -1;
                            let ne = rd::<i16>(base, VB_NUM_EMITTERS) as i32;
                            let em = p32(base, VB_EMITTERS);
                            for i in 0..ne.max(0) as usize {
                                let e = em.add(i * EM_SIZE);
                                let ms = maths::emitter_ms(rd(e, EM_RATE), rd(e, EM_FRAMES));
                                if longest <= ms {
                                    longest = ms;
                                }
                            }
                            let nd = rd::<i16>(base, VB_NUM_DESC21C) as i32;
                            let ds = p32(base, VB_DESCS21C);
                            for i in 0..nd.max(0) as usize {
                                let d = ds.add(i * D21C_SIZE);
                                let ms = maths::desc_ms(rd(d, D21C_TIME_A), rd(d, D21C_TIME_B));
                                if longest <= ms {
                                    longest = ms;
                                }
                            }
                            if longest <= 0 {
                                rs_fx_cb_vfx_instance_free(instance(fx));
                                wr(fx, FX_INSTANCE, null_mut::<u8>());
                                flags_or(fx, 1);
                            } else {
                                let vi = instance(fx);
                                wr(vi, VI_ID_BITS, rd::<u32>(vi, VI_ID_BITS) & !2);
                                rs_fx_cb_vfx_stop(vi);
                                rs_fx_cb_timer_set(timer(fx), longest);
                            }
                        }
                    }
                } else if instance(fx).is_null() {
                    let vi = rs_fx_cb_vfx_load(rd(ty, IT_ANIMATION), 0);
                    wr(fx, FX_INSTANCE, vi);
                    if !instance(fx).is_null() {
                        let mut tag = rd::<i16>(info, CI_PROP_TAG_BONES + 2 * 15) as c_int;
                        if tag < 0 {
                            tag = rd::<i16>(info, CI_PROP_TAG_BONES + 2) as c_int;
                        }
                        rs_fx_fx_bind_character_tags(instance(fx), rd(c, CH_INSTANCE), tag);
                        rs_fx_cb_vfx_reset_flags(instance(fx), true, false);
                        set_bits(fx, bits(fx) & !1);
                    }
                }
                if !follow_only && !instance(fx).is_null() && rs_fx_cb_timer_elapsed(timer(fx)) {
                    rs_fx_cb_vfx_instance_free(instance(fx));
                    wr(fx, FX_INSTANCE, null_mut::<u8>());
                    flags_or(fx, 1);
                    rs_fx_cb_timer_invalidate(timer(fx));
                }
                // follow:
                wr(fx, O_POS, v3(c, CH_POS));
                wr(fx, O_ORIENT, rd::<M3>(c, CH_ORIENT));
                rs_fx_fx_update_instance(fx, frametime);
            }
        }
        if rd::<u32>(c, CH_FLAGS) & CF_DEAD != 0 || !keep {
            rs_fx_fx_stop(handle(fx));
            return true;
        }
        false
    }

    /// 0x48a230 fx_frame.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_frame(frametime: f32, paused: bool) {
        count(C_FX_FRAME);
        let mut areas: [Fx; 48] = [null_mut(); 48];
        let mut num_areas: usize = 0;
        vfx_last_mesh_instance = null_mut();
        if paused {
            return;
        }
        let h = head();
        let mut fx = next(h);
        while fx != h {
            let cont = 'kind: {
                if rd::<i32>(fx, FX_SOUND) != -1 {
                    rs_fx_cb_sound_update_position(rd(fx, FX_SOUND), pv3(fx, O_POS), null(), 1.75);
                }
                if rd::<u32>(fx, O_FLAGS) & 0x44 != 0 {
                    break 'kind true;
                }
                match kind(fx) {
                    0 => {
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        stop_if(fx, done)
                    }
                    1 | 2 | 10 => frame_follow(fx, frametime),
                    3 => {
                        wr(fx, O_POS, *rs_fx_cb_camera_view_pos());
                        wr(fx, O_ORIENT, *rs_fx_cb_camera_view_orient());
                        let o = pm3(fx, O_ORIENT);
                        let u = (*o).u;
                        let f = (*o).f;
                        (*o).r = neg((*o).r);
                        (*o).u = neg(f);
                        (*o).f = neg(u);
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        stop_if(fx, done)
                    }
                    4 => {
                        let done = rs_fx_fx_update_missile(fx, frametime);
                        stop_if(fx, done)
                    }
                    5 | 6 => {
                        let mut progress: f32 = 0.0;
                        rs_fx_fx_is_finished(handle(fx), &mut progress);
                        if kind(fx) == 6 {
                            progress = 1.0 - progress;
                        }
                        let c = rs_fx_cb_living_from_handle(owner(fx));
                        if c.is_null() {
                            rs_fx_fx_stop(handle(fx));
                            break 'kind true;
                        }
                        wr(fx, O_POS, v3(c, CH_POS));
                        if base_of(instance(fx)).is_null() {
                            rs_fx_fx_stop(handle(fx));
                            break 'kind true;
                        }
                        if rd::<i16>(base_of(instance(fx)), VB_FLAGS) & 1 == 0 {
                            wr(fx, O_ORIENT, rd::<M3>(c, CH_ORIENT));
                        }
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        let ci: *mut u8 = rd(c, CH_INSTANCE);
                        wr(ci, CIN_UNKB4, maths::fade_alpha(progress));
                        stop_if(fx, done)
                    }
                    7 => {
                        let ms = rs_fx_cb_timer_elapsed_ms(timer(fx));
                        if rd::<i32>(fx, FX_SOUND) != -1 && ms > 20000 {
                            rs_fx_cb_sound_delete(rd(fx, FX_SOUND), 200);
                            wr(fx, FX_SOUND, -1i32);
                        }
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        stop_if(fx, done)
                    }
                    8 => {
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        if rs_fx_cb_timer_elapsed(timer(fx)) {
                            rs_fx_cb_timer_invalidate(timer(fx));
                            let c = rs_fx_cb_living_from_handle(owner(fx));
                            if !c.is_null() {
                                rs_fx_cb_begin_emerge(c);
                            }
                        }
                        stop_if(fx, done)
                    }
                    9 => {
                        if rs_fx_cb_timer_elapsed(timer(fx)) {
                            let hh = rs_fx_fx_attach_to_character(c"spell-status.vfx".as_ptr(), owner(fx), -1, -1,
                                                                  false, false);
                            if hh != -1 {
                                flags_or(rs_fx_cb_obj_from_handle(hh), 0x200);
                                rs_fx_fx_link_character(hh, rs_fx_cb_obj_from_handle(owner(fx)), false);
                                rs_fx_cb_timer_set(timer(fx), 10000);
                            }
                        }
                        false
                    }
                    11 => frame_area(fx, frametime),
                    12 => {
                        if !rs_fx_cb_timer_elapsed(timer(fx)) {
                            break 'kind false;
                        }
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        if rd::<f32>(instance(fx), VI_TIME) >= 14.0 && bits(fx) & 0x10 == 0 {
                            flags_or(fx, 0x10);
                            let c = rs_fx_cb_living_from_handle(owner(fx));
                            if !c.is_null() {
                                if game_flags & 2 != 0 {
                                    let mut hit = hit_new();
                                    fill_hit(&mut hit, fx, null_mut(), null_mut());
                                    rs_fx_cb_apply_hit_effects(c, &mut hit);
                                } else {
                                    get_hit(c, fx, null_mut(), null_mut());
                                }
                            }
                        }
                        stop_if(fx, done)
                    }
                    13 => {
                        let cs = rs_fx_cb_living_from_handle(caster(fx));
                        let t = rs_fx_cb_living_from_handle(owner(fx));
                        if cs.is_null() || t.is_null() {
                            rs_fx_fx_update_instance(fx, frametime);
                            rs_fx_fx_stop(handle(fx));
                            break 'kind true;
                        }
                        let cp = v3(cs, CH_POS);
                        let tp = v3(t, CH_POS);
                        let mut dir = V3 { x: cp.x - tp.x, y: 0.0, z: cp.z - tp.z };
                        rs_fx_cb_normalize_safe(&mut dir);
                        let up = V3 { x: 0.0, y: 1.0, z: 0.0 };
                        let right = cross(dir, up);
                        let m = M3 { r: right, u: up, f: dir };
                        wr(fx, O_POS, add(v3(t, CH_POS), v3(t, CH_CENTRE)));
                        wr(fx, O_ORIENT, m);
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        stop_if(fx, done)
                    }
                    14 => frame_at(fx, frametime),
                    15 => {
                        let done = rs_fx_fx_update_instance(fx, frametime);
                        if rd::<f32>(instance(fx), VI_TIME) >= 55.25 && bits(fx) & 0x10 == 0 {
                            rs_fx_cb_titus_rock_erupt_damage(pv3(fx, O_POS), owner(fx));
                            flags_or(fx, 0x10);
                        }
                        stop_if(fx, done)
                    }
                    16 => frame_item(fx, frametime),
                    _ => false,
                }
            };
            if !cont {
                match spell(fx) {
                    0x1a | 0x1d | 0x1f | 0x23 | 0x4e => {
                        if rd::<i32>(fx, FX_AVOID_AREA) != -1 {
                            if num_areas >= 10 {
                                count(C_EV_AREAS_OVER_10);
                            }
                            if num_areas < 48 {
                                areas[num_areas] = fx;
                            }
                            num_areas += 1;
                        }
                    }
                    _ => {}
                }
            }
            fx = next(fx);
        }

        rs_fx_cb_snow_update(frametime);
        let num_areas = num_areas.min(48);
        let lh = living_head();
        let mut c = live_next(lh);
        while c != lh {
            if rd::<i32>(c, CH_TYPE) == 4 {
                c = live_next(c);
                continue;
            }
            let mut in_fire = false;
            let mut in_dark = false;
            let mut in_blizzard = false;
            for &a in areas.iter().take(num_areas) {
                let cs = rs_fx_cb_living_from_handle(caster(a));
                // FIXED_BUILD: G270 AreaCasterGone (the 64-bit build has FIXED_BUILD)
                if cs.is_null() {
                    continue;
                }
                let ms = rs_fx_cb_timer_elapsed_ms(timer(a));
                let mut duration: i32 = 0;
                if spell(a) == 0x23 && ms < 3000 {
                    continue;
                }
                let info: *mut u8 = rd(c, CH_INFO);
                if !rs_fx_cb_avoid_area_contains_point(pv3(c, CH_POS), rd(c, CH_LAYER), rd(info, CI_SIZE_FIELD),
                                                       rd(a, FX_AVOID_AREA)) {
                    continue;
                }
                let mut status: c_int = -1;
                let s = spell(a);
                if s == 0x1d {
                    duration = 20000;
                    status = STATUS_FIREWALL;
                    in_fire = true;
                } else if s == 0x1f {
                    duration = 20000;
                    status = STATUS_DARK_WALL;
                    in_dark = true;
                } else if s == 0x1a || s == 0x4e {
                    duration = 11000;
                    status = STATUS_FIREWALL;
                    in_fire = true;
                } else if s == 0x23 {
                    duration = 20000;
                    status = STATUS_BLIZZARD;
                    in_blizzard = true;
                }
                if (duration as f64) < w(frametime) {
                    break;
                }
                let it = target_ptr(a);
                let value: f32;
                let lvl = rd::<i16>(cs, CH_LEVEL) as i32;
                if s == 0x1a || s == 0x4e {
                    if !it.is_null() && rd::<i32>(rd::<*mut u8>(it, IT_CHARGE_EFFECT), CE_UNK0C) > 0 {
                        value = (rd::<i32>(rd::<*mut u8>(it, IT_CHARGE_EFFECT), CE_UNK0C).wrapping_neg()) as f32;
                    } else {
                        value = lvl.wrapping_neg() as f32;
                    }
                } else if !it.is_null() && rd::<i32>(rd::<*mut u8>(it, IT_CHARGE_EFFECT), CE_UNK0C) > 0 {
                    value = rs_fx_cb_status_effect_modifier(status, rd(rd::<*mut u8>(it, IT_CHARGE_EFFECT), CE_UNK0C));
                } else {
                    value = rs_fx_cb_status_effect_modifier(status, lvl);
                }
                rs_fx_cb_status_effect_add(c, status, 100000, s, value, handle(cs), false);
            }
            if !in_fire {
                rs_fx_cb_status_effect_cure(c, STATUS_FIREWALL, true, false);
            }
            if !in_blizzard {
                rs_fx_cb_status_effect_cure(c, STATUS_BLIZZARD, true, false);
            }
            if !in_dark {
                rs_fx_cb_status_effect_cure(c, STATUS_DARK_WALL, true, false);
            }
            c = live_next(c);
        }
    }

    /// 0x48b690 fx_bind_character_tags.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_bind_character_tags(vi: Vi, ci: *mut u8, tag: c_int) {
        count(C_FX_BIND_CHARACTER_TAGS);
        if base_of(vi).is_null() {
            return;
        }
        let n = rs_fx_cb_base_num_tags(base_of(vi));
        for i in 0..n.max(0) {
            let mut t = tag;
            if t == -1 {
                if strcmp(rs_fx_cb_vfx_node_name(vi, i), c"Scene Root".as_ptr()) == 0 {
                    continue;
                }
                if !rs_fx_cb_vfx_node_can_bind(vi, i) {
                    continue;
                }
                t = rs_fx_cb_find_mesh_tag(rd(ci, CIN_CHARACTER), rs_fx_cb_vfx_node_name(vi, i));
                if t < 0 {
                    continue;
                }
            }
            rs_fx_cb_vfx_bind_node(vi, i, ci, t);
        }
    }

    /// 0x48b750 fx_update_instance.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_update_instance(fx: Fx, frametime: f32) -> bool {
        count(C_FX_UPDATE_INSTANCE);
        let vi = instance(fx);
        if !vi.is_null() {
            rs_fx_cb_vfx_process(vi, frametime, pv3(fx, O_POS), pm3(fx, O_ORIENT));
            if rs_fx_cb_vfx_time_left(instance(fx)) != 0.0 {
                return false;
            }
        }
        true
    }

    /// 0x48b7a0 fx_update_missile (D27221, D27227).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_update_missile(fx: Fx, frametime: f32) -> bool {
        count(C_FX_UPDATE_MISSILE);
        let t = rs_fx_cb_living_from_handle(owner(fx));
        if t.is_null() {
            return true;
        }
        if bits(fx) & 0x80 == 0 {
            let mut aim = add(v3(t, CH_POS), v3(t, CH_CENTRE));
            let mut bone_pos = V3 { x: 0.0, y: 0.0, z: 0.0 };
            let mut bone_orient = IDENTITY;
            rs_fx_cb_root_bone_transform(t, &mut bone_pos, &mut bone_orient);
            aim.y += bone_pos.y;
            let pos = v3(fx, O_POS);
            let mut step = V3 { x: aim.x - pos.x, y: aim.y - pos.y, z: aim.z - pos.z };
            rs_fx_cb_normalize(&mut step);
            let k: f32 = if bits(fx) & 8 != 0 { 20.0 } else { 12.0 };
            step.x = maths::scale_step(step.x, frametime, k);
            step.y = maths::scale_step(step.y, frametime, k);
            step.z = maths::scale_step(step.z, frametime, k);
            let f = rd::<M3>(fx, O_ORIENT).f;
            let n = f;
            let d = ((w(aim.z) * w(f.z) + w(aim.y) * w(f.y) + w(aim.x) * w(f.x)) * -1.0) as f32;
            let pos = v3(fx, O_POS);
            let side = w(n.z) * (w(pos.z) + w(step.z)) + w(n.y) * (w(pos.y) + w(step.y))
                + w(n.x) * (w(pos.x) + w(step.x)) + w(d);
            if side >= 0.0 {
                let mut a = v3(t, CH_POS);
                a.y = rd::<f32>(fx, O_POS + 4);
                wr(fx, FX_AIM, a);
                flags_or(fx, 0x80);
            } else {
                let mut m = IDENTITY;
                rs_fx_cb_set_from_forward(&mut m, &step);
                let o = rd::<M3>(fx, O_ORIENT).f;
                let dot = w(m.f.y) * w(o.y) + w(m.f.z) * w(o.z) + w(m.f.x) * w(o.x);
                if dot < w(-0.8f32) {
                    let mut a = v3(t, CH_POS);
                    a.y = rd::<f32>(fx, O_POS + 4);
                    wr(fx, FX_AIM, a);
                    flags_or(fx, 0x80);
                } else {
                    let p = add(v3(fx, O_POS), step);
                    wr(fx, O_POS, p);
                    if bits(fx) & 8 == 0 {
                        rs_fx_cb_vfx_process(instance(fx), frametime, pv3(fx, O_POS), pm3(fx, O_ORIENT));
                    } else {
                        let dd = sub(v3(fx, O_POS), v3(fx, FX_START));
                        if maths::len_sq_unrounded(dd.x, dd.y, dd.z) >= 9.0 {
                            wr(fx, FX_START, add(v3(fx, FX_START), step));
                        }
                    }
                    wr(fx, O_ORIENT, m);
                }
            }
        }
        if bits(fx) & 0x80 != 0 {
            return rs_fx_fx_missile_hit(fx, frametime);
        }
        false
    }

    /// 0x48bac0 fx_missile_hit (with the inline spell part; D27222).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_missile_hit(fx: Fx, frametime: f32) -> bool {
        count(C_FX_MISSILE_HIT);
        let mut done = true;
        if bits(fx) & 8 == 0 {
            let vi = instance(fx);
            if !rs_fx_cb_vfx_is_stopped(vi) {
                let c = rs_fx_cb_living_from_handle(owner(fx));
                rs_fx_cb_vfx_stop(vi);
                if spell(fx) == 0x1a || spell(fx) == 0x4e {
                    let y: f32 = rd(fx, FX_AIM + 4);
                    wr(fx, FX_AIM + 4, y + 0.6f32);
                }
                if game_flags & 2 != 0 {
                    if !rd::<*mut u8>(fx, FX_SPELL_EFFECT).is_null() {
                        let mut hit = hit_new();
                        fill_hit(&mut hit, fx, pv3(fx, FX_AIM), pm3(fx, O_ORIENT));
                        rs_fx_cb_apply_hit_effects(c, &mut hit);
                    }
                } else {
                    get_hit(c, fx, pv3(fx, FX_AIM), pm3(fx, O_ORIENT));
                }
            }
            rs_fx_cb_vfx_process(vi, frametime, null(), null());
            let first = p32(vi, VI_EMITTERS);
            let mut n = first;
            while !n.is_null() {
                if rd::<u16>(n, NB0_NUM_LIVE) > 0 {
                    return false;
                }
                n = p32(n, NB0_NEXT);
                if n == p32(vi, VI_EMITTERS) {
                    break;
                }
            }
            return true;
        }
        if bits(fx) & 0x10 == 0 {
            let c = rs_fx_cb_living_from_handle(caster(fx));
            if !c.is_null() {
                rs_fx_cb_resolve_hit(c);
            }
            flags_or(fx, 0x10);
            let d = rs_fx_cb_distance(pv3(fx, FX_AIM), pv3(fx, FX_START));
            rs_fx_cb_timer_set(timer(fx), maths::trail_timeout_ms(d));
        }
        if !rs_fx_cb_timer_elapsed(timer(fx)) {
            let mut d = sub(v3(fx, FX_AIM), v3(fx, FX_START));
            rs_fx_cb_normalize(&mut d);
            let k = w(frametime) * 20.0;
            d.x = (w(d.x) * k) as f32;
            d.y = (w(d.y) * k) as f32;
            let mut s = v3(fx, FX_START);
            s.x += d.x;
            s.y += d.y;
            s.z = (w(d.z) * k + w(s.z)) as f32;
            wr(fx, FX_START, s);
            done = false;
        }
        done
    }

    /// 0x48bd40 fx_count_spells_1a_1d_4e.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_count_spells_1a_1d_4e() -> c_int {
        count(C_FX_COUNT_SPELLS);
        let h = head();
        let mut n = 0;
        let mut fx = next(h);
        while fx != h {
            let s = spell(fx);
            if s == 0x1a || s == 0x4e || s == 0x1d {
                n += 1;
            }
            fx = next(fx);
        }
        n
    }

    /// 0x48bd80 fx_add_effect.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_add_effect(effect: *const c_char, pos: *const V3, orient: *const M3,
                                                 flag: bool) -> c_int {
        count(C_FX_ADD_EFFECT);
        let fx = rs_fx_fx_create_instance(effect, 0, pos, orient, flag);
        if fx.is_null() {
            printf!(c"FAILED TO CREATE EFFECT IN FX_ADD_EFFECT()\n".as_ptr());
            return -1;
        }
        handle(fx)
    }

    /// 0x48bdc0 fx_create_instance.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_instance(effect: *const c_char, k: c_int, pos: *const V3,
                                                      orient: *const M3, flag: bool) -> Fx {
        count(C_FX_CREATE_INSTANCE);
        let fx = rs_fx_fx_alloc();
        if fx.is_null() {
            return null_mut();
        }
        wr(fx, O_FLAGS, rd::<u32>(fx, O_FLAGS) | 1);
        bits_20_24(fx);
        wr(fx, FX_TARGET, 0i32);
        fx_list_append(fx);
        wr(fx, FX_INSTANCE, rs_fx_cb_vfx_load(effect, 0));
        if instance(fx).is_null() {
            printf!(c"FAILED EFFECT CREATION!\n".as_ptr());
            wr(fx, FX_AVOID_AREA, -1i32);
            rs_fx_cb_deinit(fx);
            return null_mut();
        }
        let base = base_of(instance(fx));
        if base.is_null() {
            rs_fx_cb_deinit(fx);
            return null_mut();
        }
        let mut n = p32(instance(fx), VI_NODES);
        if !n.is_null() {
            let mut i: u32 = 0;
            loop {
                // desc = &base->node_descs[i]: 32-bit pointer arithmetic, NULL tested on the 32-bit value
                let d32 = rd::<u32>(base, VB_NODE_DESCS).wrapping_add(i.wrapping_mul(ND_SIZE));
                if d32 != 0 {
                    let desc = d32 as usize as *mut u8;
                    if rd::<i32>(desc, ND_FLAGS) & 0x40 != 0 {
                        wr(n, N98_GLOW, rs_fx_cb_lamp_glow_add(n as *const V3, rd(desc, ND_GLOW_RADIUS)));
                    }
                }
                n = p32(n, N98_NEXT);
                i = i.wrapping_add(1);
                if n.is_null() || n == p32(instance(fx), VI_NODES) {
                    break;
                }
            }
        }
        wr(fx, FX_KIND, k);
        let zero = V3 { x: 0.0, y: 0.0, z: 0.0 };
        let p = if pos.is_null() { zero } else { *pos };
        wr(fx, O_POS, p);
        wr(fx, O_ORIENT, if orient.is_null() { IDENTITY } else { *orient });
        if rd::<i16>(base, VB_FLAGS) & 1 != 0 {
            let a = (w(rs_fx_cb_frand()) * w(6.2831855f32)) as f32;
            let mut rot = IDENTITY;
            rs_fx_cb_matrix_angles(&mut rot, 0.0, 0.0, a);
            let cur = rd::<M3>(fx, O_ORIENT);
            let mut out = IDENTITY;
            rs_fx_cb_matrix_multiply(&mut out, &rot, &cur);
            wr(fx, O_ORIENT, out);
        }
        wr(fx, FX_SPELL, -1i32);
        wr(fx, FX_OWNER, -1i32);
        wr(fx, FX_AVOID_AREA, -1i32);
        wr(fx, FX_SOUND, -1i32);
        flags_set(fx, 0);
        if flag {
            rs_fx_cb_vfx_reset_flags(instance(fx), false, false);
        } else {
            rs_fx_cb_vfx_reset_flags(instance(fx), true, false);
        }
        wr(fx, FX_SPELL_EFFECT, null_mut::<u8>());
        fx
    }

    /// 0x48c080 fx_attach_to_character.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_attach_to_character(effect: *const c_char, h: c_int, tag: c_int, source: c_int,
                                                          a: bool, b: bool) -> c_int {
        count(C_FX_ATTACH_TO_CHARACTER);
        let c = rs_fx_cb_living_from_handle(h);
        if !c.is_null() {
            let fx = rs_fx_fx_create_instance(effect, if b { 2 } else { 1 }, pv3(c, CH_POS), pm3(c, CH_ORIENT), !a);
            if !fx.is_null() {
                rs_fx_fx_bind_character_tags(instance(fx), rd(c, CH_INSTANCE), tag);
                wr(fx, FX_OWNER, h);
                wr(fx, FX_SOURCE, source);
                rs_fx_cb_vfx_process(instance(fx), 0.001, pv3(fx, O_POS), pm3(fx, O_ORIENT));
                rs_fx_fx_link_character(handle(fx), c, false);
                return handle(fx);
            }
        }
        -1
    }

    /// 0x48c140 fx_create_at_camera (the turned copy of the camera orientation is never used: not computed).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_at_camera(effect: *const c_char, flag: bool) -> c_int {
        count(C_FX_CREATE_AT_CAMERA);
        let fx = rs_fx_fx_create_instance(effect, 3, rs_fx_cb_camera_view_pos(), rs_fx_cb_camera_view_orient(), flag);
        if fx.is_null() {
            return -1;
        }
        handle(fx)
    }

    /// 0x48c220 fx_create_missile.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_missile(sp_: c_int, start: *const V3, _orient: *const M3, cst: c_int,
                                                     target: c_int) -> c_int {
        count(C_FX_CREATE_MISSILE);
        let t = rs_fx_cb_living_from_handle(target);
        if t.is_null() {
            return -1;
        }
        let c = rs_fx_cb_living_from_handle(cst);
        if c.is_null() {
            return -1;
        }
        let mut dir = sub(v3(t, CH_POS), v3(c, CH_POS));
        rs_fx_cb_normalize(&mut dir);
        let mut m = IDENTITY;
        rs_fx_cb_set_from_forward(&mut m, &dir);
        let fx;
        if sp_ == SPELL_GENERIC_ARROW {
            fx = rs_fx_fx_new(4);
            if fx.is_null() {
                return -1;
            }
            wr(fx, FX_INSTANCE, null_mut::<u8>());
            flags_or(fx, 8);
            wr(fx, O_POS, *start);
            wr(fx, FX_START, *start);
            wr(fx, O_ORIENT, m);
            wr(fx, FX_RADIUS, 0.1f32);
            wr(fx, FX_TRAIL_BITMAP, rs_fx_cb_bm_load(sp_misc_effect(SPELL_GENERIC_ARROW), -1, -1));
        } else {
            fx = rs_fx_fx_create_instance(sp_misc_effect(sp_), 4, start, &m, false);
            if fx.is_null() {
                return -1;
            }
        }
        wr(fx, FX_SPELL, sp_);
        wr(fx, FX_CASTER, cst);
        wr(fx, FX_OWNER, target);
        handle(fx)
    }

    /// 0x48c3e0 fx_new (FIXED_BUILD G271: the spell starts at -1).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_new(k: c_int) -> Fx {
        count(C_FX_NEW);
        let fx = rs_fx_fx_alloc();
        if fx.is_null() {
            return null_mut();
        }
        fx_list_append(fx);
        wr(fx, FX_INSTANCE, null_mut::<u8>());
        wr(fx, FX_TARGET, 0i32);
        wr(fx, O_FLAGS, rd::<u32>(fx, O_FLAGS) | 1);
        wr(fx, FX_KIND, k);
        flags_set(fx, 1);
        bits_20_24(fx);
        wr(fx, FX_SOUND, -1i32);
        wr(fx, FX_AVOID_AREA, -1i32);
        wr(fx, FX_SPELL_EFFECT, null_mut::<u8>());
        wr(fx, FX_SPELL, -1i32);
        fx
    }

    /// 0x48c470 status_effect_update_fx.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_status_effect_update_fx(h: c_int, status: c_int) -> c_int {
        count(C_STATUS_EFFECT_UPDATE_FX);
        if rs_fx_cb_living_from_handle(h).is_null() {
            return -1;
        }
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            if kind(fx) == 10 && owner(fx) == h {
                return -1;
            }
            fx = next(fx);
        }
        let mut fx = next(hd);
        while fx != hd {
            if kind(fx) == 9 && owner(fx) == h {
                rs_fx_fx_stop(handle(fx));
            }
            fx = next(fx);
        }
        let e = rs_fx_fx_attach_to_character(sp_hit_effect(11), h, -1, -1, false, false);
        if e == -1 {
            return -1;
        }
        let o = rs_fx_obj_from_handle_b(e);
        if o.is_null() {
            return -1;
        }
        wr(o, FX_KIND, status);
        e
    }

    /// 0x48c540 fx_create_ground_effect.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_ground_effect(sp_: c_int, cst: c_int, pos: *const V3,
                                                           orient: *const M3) -> c_int {
        count(C_FX_CREATE_GROUND_EFFECT);
        let fx = rs_fx_fx_create_instance(sp_hit_effect(sp_), 0, pos, orient, true);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_KIND, 7i32);
        wr(fx, FX_SOUND, rs_fx_cb_sound_create_emitter(11, 100, 0));
        rs_fx_cb_timer_set(timer(fx), 0);
        wr(fx, FX_SPELL, sp_);
        wr(fx, FX_CASTER, cst);
        handle(fx)
    }

    /// 0x48c5c0 fx_create_status_effect.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_status_effect(h: c_int) -> c_int {
        count(C_FX_CREATE_STATUS_EFFECT);
        let e = rs_fx_fx_attach_to_character(sp_misc_effect(14), h, -1, -1, true, true);
        if e == -1 {
            return -1;
        }
        let fx = rs_fx_obj_from_handle_b(e);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_SPELL, 0xei32);
        rs_fx_cb_timer_set(timer(fx), (rd::<i16>(sp(14), SP_DURATION) as i32).wrapping_mul(1000));
        handle(fx)
    }

    /// 0x48c630 fx_create_spell_area.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_spell_area(sp_: c_int, cst: c_int, pos: *const V3, params: *mut u8)
                                                        -> c_int {
        count(C_FX_CREATE_SPELL_AREA);
        let fx = rs_fx_fx_new(11);
        if fx.is_null() {
            return -1;
        }
        rs_fx_cb_timer_set(timer(fx), 1060);
        wr(fx, O_POS, *pos);
        wr(fx, FX_RADIUS, 0.0f32);
        set_hit_count(fx, 0);
        wr(fx, FX_CASTER, cst);
        wr(fx, FX_SPELL, sp_);
        let c = rs_fx_cb_living_from_handle(cst);
        if game_flags & 2 != 0 && !params.is_null() {
            // the two branches (spell 0x17 or not) are the same loop
            for i in 0..6usize {
                let t: i32 = rd(params, PR_TARGET + 4 * i);
                if t != -1 {
                    let n = hit_count(fx);
                    wr(fx, FX_HIT_HANDLES + 4 * n as usize, t);
                    set_hit_count(fx, n + 1);
                }
            }
        } else {
            let lh = living_head();
            let mut t = live_next(lh);
            while t != lh {
                if rs_fx_cb_is_enemy(c, t) && rs_fx_cb_distance(pos, pv3(t, CH_POS)) < 10.0 {
                    let n = hit_count(fx);
                    wr(fx, FX_HIT_HANDLES + 4 * n as usize, handle(t));
                    set_hit_count(fx, n + 1);
                    if hit_count(fx) == 6 {
                        break;
                    }
                }
                t = live_next(t);
            }
        }
        handle(fx)
    }

    /// 0x48c800 fx_create_spell_effect_near.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_spell_effect_near(sp_: c_int, cst: c_int, own: c_int, ms: c_int)
                                                               -> c_int {
        count(C_FX_CREATE_SPELL_EFFECT_NEAR);
        let c = rs_fx_cb_living_from_handle(own);
        if c.is_null() {
            return -1;
        }
        let mut m = IDENTITY;
        rs_fx_fx_find_spawn_point(&mut m, c, 4.24);
        let fx = rs_fx_fx_create_instance(sp_hit_effect(sp_), 12, pv3(c, CH_POS), &m, true);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_CASTER, cst);
        wr(fx, FX_OWNER, own);
        wr(fx, FX_SPELL, sp_);
        rs_fx_cb_timer_set(timer(fx), ms);
        handle(fx)
    }

    /// 0x48c8a0 fx_create_spell_effect_facing.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_spell_effect_facing(sp_: c_int, cst: c_int, target: c_int) -> c_int {
        count(C_FX_CREATE_SPELL_EFFECT_FACING);
        let c = rs_fx_cb_living_from_handle(cst);
        let t = rs_fx_cb_living_from_handle(target);
        if c.is_null() || t.is_null() {
            return -1;
        }
        let cp = v3(c, CH_POS);
        let tp = v3(t, CH_POS);
        let mut dir = V3 { x: cp.x - tp.x, y: 0.0, z: cp.z - tp.z };
        rs_fx_cb_normalize_safe(&mut dir);
        let up = V3 { x: 0.0, y: 1.0, z: 0.0 };
        let right = cross(dir, up);
        let m = M3 { r: right, u: up, f: dir };
        let fx = rs_fx_fx_create_instance(sp_hit_effect(sp_), 13, pv3(t, CH_POS), &m, true);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_SPELL, sp_);
        wr(fx, FX_OWNER, target);
        wr(fx, FX_CASTER, cst);
        handle(fx)
    }

    /// 0x48c9a0 titus_rock_erupt_fx.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_titus_rock_erupt_fx(h: c_int) -> c_int {
        count(C_TITUS_ROCK_ERUPT_FX);
        let c = rs_fx_cb_living_from_handle(h);
        if c.is_null() {
            return -1;
        }
        let fx = rs_fx_fx_create_instance(c"Titus-RockErrupt.VFX".as_ptr(), 15, pv3(c, CH_POS), pm3(c, CH_ORIENT),
                                          true);
        if fx.is_null() {
            return -1;
        }
        rs_fx_fx_bind_character_tags(instance(fx), rd(c, CH_INSTANCE), -1);
        wr(fx, FX_OWNER, h);
        wr(fx, FX_SOURCE, -1i32);
        rs_fx_cb_vfx_process(instance(fx), 0.001, pv3(fx, O_POS), pm3(fx, O_ORIENT));
        rs_fx_fx_link_character(handle(fx), c, false);
        handle(fx)
    }

    /// 0x48ca40 character_equip_item_fx.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_character_equip_item_fx(h: c_int, ty: *mut u8) -> c_int {
        count(C_CHARACTER_EQUIP_ITEM_FX);
        if ty.is_null() || rd::<*const u8>(ty, IT_ANIMATION).is_null() || rs_fx_cb_living_from_handle(h).is_null() {
            return -1;
        }
        match rd::<i32>(ty, IT_KIND) {
            0 => {}
            1 if rd::<i32>(ty, IT_SLOT) == 5 => {}
            _ => return -1,
        }
        let fx = rs_fx_fx_new(16);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_OWNER, h);
        wr(fx, FX_TARGET, ty as usize as u32 as i32);
        rs_fx_cb_timer_invalidate(timer(fx));
        handle(fx)
    }

    /// 0x48cab0 fx_create_spell_effect_at.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_spell_effect_at(sp_: c_int, cst: c_int, own: c_int, ms: c_int,
                                                             pos: *const V3, orient: *const M3) -> c_int {
        count(C_FX_CREATE_SPELL_EFFECT_AT);
        let c = rs_fx_cb_living_from_handle(own);
        if c.is_null() {
            return -1;
        }
        let o = if orient.is_null() { pm3(c, CH_ORIENT) as *const M3 } else { orient };
        let p = if pos.is_null() { pv3(c, CH_POS) as *const V3 } else { pos };
        let fx = rs_fx_fx_create_instance(sp_hit_effect(sp_), 14, p, o, true);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_CASTER, cst);
        wr(fx, FX_OWNER, own);
        wr(fx, FX_SPELL, sp_);
        rs_fx_cb_timer_set(timer(fx), ms);
        handle(fx)
    }

    /// 0x48cb40 summon_spawn_effect.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_summon_spawn_effect(effect: *const c_char, pos: *const V3, orient: *const M3,
                                                       c: Ch, ms: c_int, radius: f32, layer: c_int) -> c_int {
        count(C_SUMMON_SPAWN_EFFECT);
        let h = rs_fx_fx_add_effect(effect, pos, orient, true);
        if h == -1 {
            return -1;
        }
        rs_fx_fx_link_character(h, c, false);
        let fx = rs_fx_obj_from_handle_b(h);
        if fx.is_null() {
            return -1;
        }
        rs_fx_fx_bind_character_tags(instance(fx), rd(c, CH_INSTANCE), -1);
        wr(fx, FX_KIND, 8i32);
        wr(fx, FX_OWNER, handle(c));
        if radius != 0.0 {
            let mut d = AvoidDesc {
                unk00: 1,
                shape: 1,
                cx: (*pos).x,
                cz: (*pos).z,
                ax: (*orient).r.x,
                az: (*orient).r.z,
                bx: (*orient).f.x,
                bz: (*orient).f.z,
                extent_a: radius,
                extent_b: radius,
                unk28: 0.5,
                owner: layer,
            };
            wr(fx, FX_AVOID_AREA, rs_fx_cb_avoid_area_add(&mut d));
        }
        rs_fx_cb_timer_set(timer(fx), ms);
        h
    }

    /// 0x48cc60 fx_get_status_holder.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_get_status_holder(h: c_int) -> c_int {
        count(C_FX_GET_STATUS_HOLDER);
        let c = rs_fx_cb_living_from_handle(h);
        if c.is_null() {
            return -1;
        }
        if rs_fx_cb_has_status(c, STATUS_INVISIBLE) {
            return -1;
        }
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            if kind(fx) == 10 && owner(fx) == handle(c) {
                return -1;
            }
            if kind(fx) == 9 && owner(fx) == handle(c) {
                return handle(fx);
            }
            fx = next(fx);
        }
        let fx = rs_fx_fx_new(9);
        if fx.is_null() {
            return -1;
        }
        wr(fx, FX_OWNER, h);
        rs_fx_cb_timer_set(timer(fx), 0);
        handle(fx)
    }

    /// 0x48cd20 status_stone_fx.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_status_stone_fx(h: c_int) -> c_int {
        count(C_STATUS_STONE_FX);
        if rs_fx_cb_living_from_handle(h).is_null() {
            return -1;
        }
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            if kind(fx) == 10 && owner(fx) == h {
                return handle(fx);
            }
            fx = next(fx);
        }
        let mut fx = next(hd);
        while fx != hd {
            if kind(fx) == 9 && owner(fx) == h {
                rs_fx_fx_stop(handle(fx));
            }
            fx = next(fx);
        }
        let e = rs_fx_fx_attach_to_character(c"stone-loop.vfx".as_ptr(), h, -1, -1, true, false);
        if e != -1 {
            let o = rs_fx_obj_from_handle_b(e);
            if o.is_null() {
                return -1;
            }
            wr(o, FX_KIND, 10i32);
        }
        e
    }

    /// 0x48cdf0 fx_stop_status_effects.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_stop_status_effects(h: c_int) {
        count(C_FX_STOP_STATUS_EFFECTS);
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            if owner(fx) == h && (kind(fx) == 9 || (kind(fx) == 1 && bits(fx) & 0x200 != 0)) {
                rs_fx_fx_stop(handle(fx));
            }
            fx = next(fx);
        }
    }

    /// 0x48ce50 fx_stop_status_aura.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_stop_status_aura(h: c_int) {
        count(C_FX_STOP_STATUS_AURA);
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            if kind(fx) == 10 && owner(fx) == h {
                rs_fx_fx_stop(handle(fx));
            }
            fx = next(fx);
        }
    }

    /// 0x48cea0 fx_create_world.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_create_world(effect: *const c_char, flag: bool) -> c_int {
        count(C_FX_CREATE_WORLD);
        let fx = rs_fx_fx_create_instance(effect, 0, addr_of_mut!(vector3_zero), addr_of_mut!(identity_matrix), flag);
        if fx.is_null() {
            return -1;
        }
        flags_or(fx, 2);
        if !rs_fx_cb_stristr(effect, c"sky".as_ptr()).is_null() {
            if fx_num_sky >= 5 || fx_num_sky < 0 {
                count(C_EV_SKY_OVER_5);
            }
            // no bound check (the original's): a raw write as the C++ does
            let s = addr_of_mut!(fx_sky_list) as *mut Fx;
            *s.offset(fx_num_sky as isize) = fx;
            flags_or(fx, 4);
            fx_num_sky += 1;
        }
        handle(fx)
    }

    /// 0x48cf50 fx_set_target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_set_target(h: c_int, target: c_int) {
        count(C_FX_SET_TARGET);
        let o = rs_fx_cb_obj_from_handle(h);
        if !o.is_null() && rd::<i32>(o, O_TYPE) == 2 && rd::<i32>(o, FX_TARGET) == 0 {
            wr(o, FX_TARGET, target);
        }
    }

    /// 0x48cf80 fx_stop.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_stop(h: c_int) {
        count(C_FX_STOP);
        let o = rs_fx_obj_from_handle_b(h);
        if !o.is_null() {
            if rd::<i32>(o, FX_SOUND) != -1 {
                rs_fx_cb_sound_delete(rd(o, FX_SOUND), 200);
            }
            wr(o, O_FLAGS, rd::<u32>(o, O_FLAGS) | 4);
        }
    }

    /// 0x48cfc0 fx_destroy.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_destroy(h: c_int) {
        count(C_FX_DESTROY);
        let o = rs_fx_obj_from_handle_b(h);
        if !o.is_null() {
            if rd::<i32>(o, FX_SOUND) != -1 {
                rs_fx_cb_sound_delete(rd(o, FX_SOUND), 200);
            }
            rs_fx_cb_deinit(o);
        }
    }

    /// 0x48d000 fx_is_finished (D27226).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_is_finished(h: c_int, progress: *mut f32) -> bool {
        count(C_FX_IS_FINISHED);
        let o = rs_fx_obj_from_handle_b(h);
        if o.is_null() {
            if !progress.is_null() {
                *progress = 1.0;
            }
            return true;
        }
        let vi = instance(o);
        let mut left = rs_fx_cb_vfx_time_left(vi) - rd::<f32>(vi, VI_LENGTH);
        if 0.0 > left {
            left = 0.0;
        }
        if !progress.is_null() {
            *progress = maths::progress(left, rd(base_of(vi), VB_NUM_FRAMES));
        }
        left <= 0.0
    }

    /// 0x48d0a0 fx_remove_missiles_from.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_remove_missiles_from(h: c_int) -> bool {
        count(C_FX_REMOVE_MISSILES_FROM);
        let mut found = false;
        if h < 0 {
            return found;
        }
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            if rd::<i32>(fx, FX_SOURCE) == h {
                rs_fx_cb_spell_missile_remove(handle(fx));
                if !instance(fx).is_null() {
                    rs_fx_cb_vfx_stop(instance(fx));
                }
                found = true;
            }
            fx = next(fx);
        }
        found
    }

    /// 0x48d100 fx_end_owned.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_end_owned(h: c_int, destroy: c_int) {
        count(C_FX_END_OWNED);
        let hd = head();
        let mut fx = next(hd);
        let mut nx = next(fx);
        while fx != hd {
            if owner(fx) == h {
                if bits(fx) & 8 == 0 {
                    if !instance(fx).is_null() {
                        if destroy == 0 {
                            rs_fx_cb_vfx_stop(instance(fx));
                        } else {
                            rs_fx_fx_destroy(handle(fx));
                        }
                    }
                } else {
                    rs_fx_fx_stop(handle(fx));
                }
            }
            fx = nx;
            nx = next(nx);
        }
    }

    /// 0x48d180 level_light_get.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_level_light_get(i: c_int) -> *mut u8 {
        count(C_LEVEL_LIGHT_GET);
        let s = (addr_of_mut!(attached_light_slots)).offset(i as isize * AL_SIZE);
        if rd::<i8>(s, 0) != -1 {
            s
        } else {
            null_mut()
        }
    }

    /// 0x48d1b0 fx_summon_hook_stub.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_summon_hook_stub(h: c_int, arg: c_int) {
        count(C_FX_SUMMON_HOOK_STUB);
        let o = rs_fx_obj_from_handle_b(h);
        if !o.is_null() {
            rs_fx_cb_summon_hook(o, arg);
        }
    }

    /// 0x48d1d0 fx_link_character_obj.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_link_character_obj(fx: Fx, c: Ch, hook: bool) {
        count(C_FX_LINK_CHARACTER_OBJ);
        if instance(fx).is_null() {
            return;
        }
        let base = base_of(instance(fx));
        if base.is_null() || rd::<u32>(base, VB_UNK40) == 0 {
            return;
        }
        let l: *mut u8 = rd(link_free(), L_NEXT);
        if l == link_free() {
            return;
        }
        wr(l, L_UNK0C, 0i32);
        wr(l, L_CHARACTER, c);
        wr(l, L_FX, fx);
        wr(c, CH_FLAGS, rd::<u32>(c, CH_FLAGS) | 0x20_0000);
        list_remove(l);
        list_append(link_used(), l);
        if hook {
            rs_fx_cb_link_hook(fx, c);
        }
    }

    /// 0x48d280 fx_link_character.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_link_character(h: c_int, c: Ch, hook: bool) {
        count(C_FX_LINK_CHARACTER);
        let o = rs_fx_cb_obj_from_handle(h);
        if !o.is_null() {
            rs_fx_fx_link_character_obj(o, c, hook);
        }
    }

    /// 0x48d2b0 fx_find_spawn_point (D27223: the forward offset in double).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_find_spawn_point(out: *mut M3, c: Ch, distance: f32) {
        count(C_FX_FIND_SPAWN_POINT);
        let o = rd::<M3>(c, CH_ORIENT);
        let p = v3(c, CH_POS);
        let fx_ = w(distance) * w(o.f.x);
        let fz = distance * o.f.z;
        let rx = distance * o.r.x;
        let rz = distance * o.r.z;
        let ends = [
            V2 { x: (fx_ + w(p.x)) as f32, y: fz + p.z },
            V2 { x: rx + p.x, y: rz + p.z },
            V2 { x: (w(p.x) - fx_) as f32, y: p.z - fz },
            V2 { x: p.x - rx, y: p.z - rz },
        ];
        let start = V2 { x: p.x, y: p.z };
        let mut free_sides: u32 = 0xf;
        let mut num_free: i32 = 4;
        for side in 0..4usize {
            let n = rs_fx_cb_pf_cells_along_segment(rd(c, CH_LAYER), 1, &start, &ends[side]);
            let mut j = 0;
            while j < n {
                // no bound check (the C++ reads past the 100 entries as the original would)
                let cell = *(addr_of_mut!(pf_grid_cell_results) as *mut *mut u8).offset(j as isize);
                let nw = rd::<u16>(cell, GC_NUM_WALLS) as usize;
                let walls: *mut *mut u8 = rd(cell, GC_WALLS);
                for k in 0..nw {
                    let wall = *walls.add(k);
                    if rs_fx_cb_seg2d_intersect(&start, &ends[side], rd(wall, SEG_A), rd(wall, SEG_B)) {
                        free_sides &= !(1 << side);
                        num_free -= 1;
                        break;
                    }
                }
                if free_sides & (1 << side) == 0 {
                    break;
                }
                j += 1;
            }
        }
        let side: i32;
        if num_free == 0 {
            side = rs_fx_cb_rand() % 4;
        } else {
            let mut r = rs_fx_cb_rand() % num_free;
            let mut s = 0;
            while s < 4 {
                if free_sides & (1 << s) != 0 {
                    r -= 1;
                    if r < 0 {
                        break;
                    }
                }
                s += 1;
            }
            side = s;
        }
        let mut m = M3 { r: o.r, u: o.u, f: o.f };
        match side {
            1 => {
                let tmp = neg(m.f);
                m.f = o.r;
                m.r = tmp;
            }
            2 => {
                m.f = neg(m.f);
                m.r = neg(m.r);
            }
            3 => {
                let tmp = m.f;
                m.f = V3 { x: -m.r.x, y: -m.r.y, z: -m.r.z };
                m.r = tmp;
            }
            _ => {}
        }
        *out = m;
    }

    /// 0x48d660 fx_disable_by_effect_name (FIXED_BUILD C272 EffectSearchGuard).
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_disable_by_effect_name(name: *const c_char) {
        count(C_FX_DISABLE_BY_EFFECT_NAME);
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            let vi = instance(fx);
            if !vi.is_null() && rd::<i32>(vi, VI_CATEGORY) == 0 {
                let base = base_of(vi);
                if !base.is_null() && _stricmp(p32(base, VB_NAME) as *const c_char, name) == 0 {
                    wr(fx, O_FLAGS, rd::<u32>(fx, O_FLAGS) & !1);
                }
            }
            fx = next(fx);
        }
    }

    /// 0x48d6d0 fx_pause_for_cutscene.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_pause_for_cutscene() {
        count(C_FX_PAUSE_FOR_CUTSCENE);
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            let vi = instance(fx);
            if !vi.is_null() && !rs_fx_cb_effect_is_cutscene_base((rd::<u32>(vi, VI_ID_BITS) >> 9) as c_int) {
                wr(fx, O_FLAGS, (rd::<u32>(fx, O_FLAGS) & !1) | 0x40);
            }
            fx = next(fx);
        }
    }

    /// 0x48d720 fx_destroy_spell_effects.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_destroy_spell_effects() {
        count(C_FX_DESTROY_SPELL_EFFECTS);
        let hd = head();
        let mut fx = next(hd);
        let mut nx = next(fx);
        while fx != hd {
            let vi = instance(fx);
            if spell(fx) != -1 || (!vi.is_null() && rd::<i32>(vi, VI_CATEGORY) == 2) {
                rs_fx_fx_destroy(handle(fx));
            }
            fx = nx;
            nx = next(nx);
        }
    }

    /// 0x48d770 fx_resume_after_cutscene.
    #[no_mangle]
    pub unsafe extern "C" fn rs_fx_fx_resume_after_cutscene() {
        count(C_FX_RESUME_AFTER_CUTSCENE);
        let hd = head();
        let mut fx = next(hd);
        while fx != hd {
            let vi = instance(fx);
            if !vi.is_null() && !rs_fx_cb_effect_is_cutscene_base((rd::<u32>(vi, VI_ID_BITS) >> 9) as c_int) {
                wr(fx, O_FLAGS, (rd::<u32>(fx, O_FLAGS) & !0x40) | 1);
            }
            fx = next(fx);
        }
    }

}
