//! Round 2 of the parallel Rust port (2026-12-13): the world mouse unit of Sum.exe (game/gametarget.cpp,
//! 0x43a330-0x43cd6d): what is under the cursor, the hover tints, the click on characters / items / containers /
//! doors, the click move, the held-click walk and camera turn, the chain attack selection.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD): float expressions of more than one operation
//! are evaluated in f64 and rounded to f32 where the C++ rounds (stores, float parameters, casts, returns, the
//! components of the inline vector operators, the inline `len` / `len_sq` results), as read in the clang x64 object
//! of the unit (2026-12-13). The places where that matters, by function:
//! - world_hover_tint_object / _character: `(p + 1) * c * 0.5` per channel in f64;
//! - character_can_talk_to: `(float)sqrt(dz*dz + dx*dx)`, then `dist - r1 - r2 < 5` in f64;
//! - world_mouse_frame: `len() >= 15` (len rounded to float) and `fabs(a.y - b.y) >= 3` in f64 (the difference
//!   unrounded); the container `len_sq()` rounded to float before `<= range`;
//! - world_pick_under_mouse: the plane offsets, `(float)(int)x / clip_w` (the int clip size widened straight to
//!   double), the speed;
//! - world_pick_ground_point: the decal size (`(float)tan(fov * k) * len * 0.2`), dist_sq, the yaw argument;
//! - pick_test_character: `r * r > d2` in f64, `distance * 0.5 < best_r` in f64.
//!
//! All data stays C++'s (the unit's globals by their plain names), except world_mouse_frame's three function-local
//! statics (no linkage: the Rust keeps its own, see src/rust/notes/gametarget.md). Character, obj, lobj, lc_entry,
//! Player, camera, spell_info and the rest are read through byte offsets (static_asserts in
//! src/decomp/include/engine/rust/gametarget_rust.h hold the same numbers). Every call out of the unit goes through
//! an `extern "C"` shim `rs_cb_gt_*` (src/decomp/modern/rust_gametarget.cpp); calls between the unit's own functions
//! are plain Rust calls (each counted). Localised text (XSTR) and sprintf go through shims too, so this file never
//! reads the localize unit's data.
//!
//! `cargo test` builds only the pure arithmetic (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The unit's arithmetic that is worth a host test.
pub mod maths {
    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    /// world_hover_tint_object's channel: `(p + 1) * c * 0.5`, f64, rounded at the float parameter.
    #[inline]
    pub fn tint(p: f32, c: f32) -> f32 {
        ((w(p) + 1.0) * w(c) * 0.5) as f32
    }
    /// plane::set_normal_point's offset: `(p.y*n.y + p.z*n.z + p.x*n.x) * -1`, f64, rounded at the store.
    #[inline]
    pub fn plane_d(n: [f32; 3], p: [f32; 3]) -> f32 {
        ((w(p[1]) * w(n[1]) + w(p[2]) * w(n[2]) + w(p[0]) * w(n[0])) * -1.0) as f32
    }
    /// vector3::len: `(float)sqrt(x*x + y*y + z*z)` (the sum in f64).
    #[inline]
    pub fn len(v: [f32; 3]) -> f32 {
        crate::glue::sqrt_f64(w(v[0]) * w(v[0]) + w(v[1]) * w(v[1]) + w(v[2]) * w(v[2])) as f32
    }
    /// vector3::len_sq: `x*x + y*y + z*z` (f64), rounded at the return.
    #[inline]
    pub fn len_sq(v: [f32; 3]) -> f32 {
        (w(v[0]) * w(v[0]) + w(v[1]) * w(v[1]) + w(v[2]) * w(v[2])) as f32
    }
    /// world_pick_under_mouse's cursor offset: `((float)(int)i / clip * 2 - 1) * 1.1f` (f64; the int clip size
    /// widened straight to double, the cursor coordinate rounded to float by its cast), rounded at the store.
    #[inline]
    pub fn cursor_offset(i: u32, clip: i32) -> f32 {
        ((w(i as i32 as f32) / clip as f64 * 2.0 - 1.0) * w(1.1f32)) as f32
    }
    /// world_pick_under_mouse's speed: `((float)sqrt(my*my + mx*mx) - -0.05f) * 0.952381f`.
    #[inline]
    pub fn speed(mx: f32, my: f32) -> f32 {
        let s = crate::glue::sqrt_f64(w(my) * w(my) + w(mx) * w(mx)) as f32;
        ((w(s) - w(-0.05f32)) * w(0.952381f32)) as f32
    }
    /// pick_min / pick_max (the unit's by-value inline float min / max).
    #[inline(always)]
    pub fn pick_min(a: f32, b: f32) -> f32 {
        if a < b {
            a
        } else {
            b
        }
    }
    #[inline(always)]
    pub fn pick_max(a: f32, b: f32) -> f32 {
        if a > b {
            a
        } else {
            b
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn tint_is_f64() {
            // A pulse value where the f32 chain ((p + 1) rounded, then * c rounded) differs from one f64 evaluation
            // rounded once, as the C++ computes it: the test would catch an f32 port.
            let mut found = false;
            for k in 0..100000u32 {
                let p = k as f32 / 100000.0;
                let f32way = ((p + 1.0) * 0.98f32) * 0.5f32;
                assert_eq!(tint(p, 0.98).to_bits(), ((((p as f64) + 1.0) * (0.98f32 as f64) * 0.5) as f32).to_bits());
                if f32way.to_bits() != tint(p, 0.98).to_bits() {
                    found = true;
                }
            }
            assert!(found);
            assert_eq!(tint(1.0, 0.5), 0.5);
        }
        #[test]
        fn cursor_offset_widens_clip() {
            assert_eq!(cursor_offset(320, 640), 0.0);
            assert_eq!(cursor_offset(0, 640), -1.1f32);
            // 1/3 * 2 - 1 in f64 then * 1.1f rounded once.
            let v = cursor_offset(1, 3);
            assert_eq!(v, ((1.0f64 / 3.0 * 2.0 - 1.0) * (1.1f32 as f64)) as f32);
        }
        #[test]
        fn len_rounds_at_return() {
            assert_eq!(len([3.0, 4.0, 0.0]), 5.0);
            assert_eq!(len_sq([1.0, 2.0, 2.0]), 9.0);
            assert_eq!(plane_d([0.0, 1.0, 0.0], [5.0, 2.0, 7.0]), -2.0);
        }
        #[test]
        fn min_max_nan() {
            assert!(pick_min(f32::NAN, 1.0) == 1.0);
            assert!(pick_min(1.0, f32::NAN).is_nan());
            assert!(pick_max(f32::NAN, 1.0) == 1.0);
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::{len, len_sq, pick_max, pick_min, plane_d, tint, w};
    use crate::glue::sqrt_f64;
    use core::ffi::c_char;
    use core::mem::size_of;
    use core::ptr::{addr_of, addr_of_mut, null, null_mut};

    // ---- Counters (one slot per function, address order; the debug hook after world_pick_reset) ----------------

    pub const C_WORLD_PICK_SET_SKILL_FILTER: usize = 0;
    pub const C_WORLD_PICK_CLEAR_FILTER: usize = 1;
    pub const C_PARTY_ORDER_ATTACK: usize = 2;
    pub const C_CHARACTER_CAN_TALK_TO: usize = 3;
    pub const C_WORLD_TINT_GOLD_OBJECT: usize = 4;
    pub const C_WORLD_HOVER_TINT_OBJECT: usize = 5;
    pub const C_OBJECT_OPEN_PICKUP: usize = 6;
    pub const C_WORLD_PICK_LOBJ: usize = 7;
    pub const C_WORLD_PICK_RESET: usize = 8;
    pub const C_WORLD_PICK_DEBUG_HOOK: usize = 9;
    pub const C_WORLD_MOUSE_FRAME: usize = 10;
    pub const C_WORLD_HOVER_TINT_CHARACTER: usize = 11;
    pub const C_WORLD_PICK_UNDER_MOUSE: usize = 12;
    pub const C_WORLD_MOUSE_HOVER_TARGET: usize = 13;
    pub const C_WORLD_PICK_GROUND_POINT: usize = 14;
    pub const C_WORLD_CLICK_MOVE: usize = 15;
    pub const C_OBJECT_TRY_UNLOCK_OR_OPEN: usize = 16;
    pub const C_CONTAINER_EXAMINE: usize = 17;
    pub const C_PLAYER_TALK_TO: usize = 18;
    pub const C_PICK_TEST_CHARACTER: usize = 19;
    pub const C_CHAIN_ATTACK_SELECT: usize = 20;
    pub const C_OBJECT_USE_CONTAINER: usize = 21;
    pub const C_HUD_SET_TIMED_HIGHLIGHT: usize = 22;
    pub const C_COUNT: usize = 23;
    rs_counters!(rs_gametarget_counters, GametargetCounters, C_COUNT);

    // ---- Layouts (64-bit; the same numbers are static_asserts in gametarget_rust.h) ----------------------------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    impl vector3 {
        #[inline(always)]
        fn new(x: f32, y: f32, z: f32) -> Self {
            vector3 { x, y, z }
        }
        // The inline operators: one f32 operation per component.
        #[inline(always)]
        fn sub(self, o: vector3) -> vector3 {
            vector3::new(self.x - o.x, self.y - o.y, self.z - o.z)
        }
        #[inline(always)]
        fn add(self, o: vector3) -> vector3 {
            vector3::new(self.x + o.x, self.y + o.y, self.z + o.z)
        }
        #[inline(always)]
        fn scale(self, s: f32) -> vector3 {
            vector3::new(self.x * s, self.y * s, self.z * s)
        }
        #[inline(always)]
        fn neg(self) -> vector3 {
            vector3::new(-self.x, -self.y, -self.z)
        }
        #[inline(always)]
        fn a(self) -> [f32; 3] {
            [self.x, self.y, self.z]
        }
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct matrix {
        pub m: [f32; 9],
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct ix_ray {
        pub origin: vector3,
        pub dir: vector3,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct plane {
        pub normal: vector3,
        pub d: f32,
    }
    impl plane {
        /// plane::set_normal_point (inline, vsdk/math/ix.h).
        #[inline(always)]
        fn set_normal_point(&mut self, n: &vector3, p: &vector3) {
            self.normal = *n;
            self.d = plane_d(n.a(), p.a());
        }
    }
    /// lobj_ray (0x4c bytes).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct lobj_ray {
        pub start: vector3,
        pub dir: vector3,
        pub _unk18: f32,
        pub flags: i32,
        pub require_flags: u32,
        pub exclude_flags: u32,
        pub rest: [u8; 0x24],
    }
    /// lobj_hit (0x2c bytes): num_hits +0, t +4, face +0x24, the face pointer's low 32 bits +0x28.
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct lobj_hit {
        pub num_hits: i32,
        pub t: f32,
        pub mid: [u8; 0x1c],
        pub face: i32,
        pub _unk28: i32,
    }
    /// ai_service_req (0xc bytes).
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct ai_service_req {
        pub type_: i32,
        pub _unk04: i32,
        pub _unk08: i32,
    }
    const _: () = assert!(
        size_of::<lobj_ray>() == 0x4c
            && size_of::<lobj_hit>() == 0x2c
            && size_of::<ix_ray>() == 0x18
            && size_of::<plane>() == 0x10
            && size_of::<matrix>() == 0x24
            && size_of::<ai_service_req>() == 0xc
    );

    /// Opaque game records, read through the offsets below.
    pub type Obj = u8;

    // obj
    const O_NEXT: usize = 0x8;
    const O_TYPE: usize = 0x18;
    const O_POS: usize = 0x1c;
    const O_CENTRE_OFFSET: usize = 0x34;
    const O_HANDLE: usize = 0x90;
    const O_OBJ_FLAGS: usize = 0x94;
    const O_NET_HANDLE: usize = 0x9c;
    // Character
    const CH_NAME: usize = 0x308;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI_FLAGS: usize = 0x348 + 0x58;
    const CH_AI_TARGET: usize = 0x348 + 0x68;
    const CH_CHAIN_COUNT: usize = 0x5a8 + 0x2c;
    const CH_HP: usize = 0x65c;
    const CH_INFO: usize = 0x788;
    // char_info
    const CI_NAME: usize = 0;
    const CI_SPECIES: usize = 0x20;
    const CI_SIZE: usize = 0xe4;
    // item_obj / item_info / ItemType / vim
    const IO_ITEM: usize = 0xa8;
    const IO_COUNT: usize = 0xb0;
    const II_TYPE: usize = 0x8;
    const IT_MESH: usize = 0x18;
    const VIM_CENTER: usize = 0x50;
    const VIM_RADIUS: usize = 0x5c;
    // container
    const CO_USER: usize = 0x12c;
    const CO_LOCK: usize = 0x134;
    // lobj
    const LOBJ_SIZE: usize = 0x90;
    const L_NAME: usize = 0;
    const L_MESH: usize = 0x8;
    const L_FLAGS: usize = 0x10;
    const L_POS: usize = 0x28;
    const GEOM_FACES: usize = 0x38;
    const LRS_SIZE: usize = 0xc;
    const LRS_FLAGS: usize = 0x4;
    // lc_entry
    const LC_SIZE: usize = 0x110;
    const LC_OBJECT: usize = 0;
    const LC_NAME: usize = 0x8;
    const LC_FLAGS: usize = 0x108;
    const LC_GOLD: usize = 0x10c;
    // Player, mp_player
    const P_NEXT: usize = 0;
    const P_HANDLE: usize = 0x14;
    const P_FLAGS: usize = 0x18;
    const P_MP_OWNER: usize = 0x20;
    const P_DEFAULT_CHAIN: usize = 0x19c;
    const MP_ID: usize = 0x24;
    // camera
    const CAM_FLAGS: usize = 0xc;
    const CAM_WANTED_DIR: usize = 0x16c;
    const CAM_ELEVATION: usize = 0x198;
    const CAM_VIEW_POS: usize = 0x288;
    // spell_info, skill_info
    const SPELL_SIZE: usize = 0xa8;
    const SPELL_DISTANCE: usize = 0x98;
    const SPELL_FLAGS: usize = 0x9c;
    const SPELL_DAMAGE_TYPE: usize = 0xa0;
    const SKILL_SIZE: usize = 0x48;
    // door_info
    const DOOR_LOCK: usize = 0x58;
    const DOOR_KEY: usize = 0x5c;

    const INPUT_RCLICK: u32 = 0x1;
    const INPUT_CLICK: u32 = 0x4;
    const INPUT_HELD: u32 = 0x10;
    const INPUT_TELEPORT: u32 = 0x4000_0000;
    const INPUT_DEBUG_PICK: u32 = 0x8000_0000;
    const DIRECT_ORDER: i32 = 999999;
    const SOUND_CLICK_OK: i32 = 0x23;
    const SOUND_CLICK_BAD: i32 = 0x24;
    const CF_SUMMONLIKE: u32 = 0x2;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const GF_SINGLE_PLAYER: i32 = 0x1;
    const GF_MULTIPLAYER: i32 = 0x2;
    const SPELL_OFFENSIVE: u32 = 0x1;
    const SKILL_NONE: i32 = 0x55;
    const SKILL_PICK_LOCK: i32 = 0x15;
    const WORLD_CLICK_NONE: i32 = 0;
    const WORLD_CLICK_SELECT: i32 = 1;
    const WORLD_CLICK_TALK: i32 = 2;
    const WORLD_CLICK_ATTACK: i32 = 3;
    const WORLD_CLICK_AT_POINT: i32 = 4;
    const WORLD_CLICK_AT_TARGET: i32 = 5;
    const WORLD_CLICK_GOLD: i32 = 6;
    const WORLD_CLICK_CONTAINER: i32 = 7;
    const WORLD_CLICK_DOOR: i32 = 8;
    const WORLD_CLICK_EXAMINE: i32 = 9;
    const WORLD_CLICK_PICK_LOCK: i32 = 10;
    const WORLD_CLICK_TRADE: i32 = 11;
    const WORLD_CLICK_SHOP: i32 = 12;
    const KEY_LCONTROL: i32 = 0x1d;
    const KEY_RCONTROL: i32 = 0x9d;
    const KEY_LSHIFT: i32 = 0x2a;
    const KEY_RSHIFT: i32 = 0x36;
    const KEY_LALT: i32 = 0x38;
    const KEY_CAPSLOCK: i32 = 0x3a;
    const KEY_RALT: i32 = 0xb8;

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.add(off) as *mut T).write_unaligned(v)
    }
    #[inline(always)]
    unsafe fn rdp(p: *const u8, off: usize) -> *mut u8 {
        rd::<*mut u8>(p, off)
    }
    #[inline(always)]
    unsafe fn v3(p: *const u8, off: usize) -> vector3 {
        rd::<vector3>(p, off)
    }
    #[inline(always)]
    unsafe fn pos_ptr(p: *mut u8) -> *mut vector3 {
        p.add(O_POS) as *mut vector3
    }

    // ---- C++ data (plain names) --------------------------------------------------------------------------------

    extern "C" {
        static mut cur_character: *mut u8;
        static mut party_list: u8;
        static mut living_list: u8;
        static mut obj_active_list: u8;
        static mut party_leader: *mut u8;
        static mut game_flags: i32;
        static mut cur_level_index: i32;
        static mut hud_target_mode: i32;
        static mut game_camera: u8;
        static mut mp_local_player: *mut u8;
        static mut lc_entries: u8;
        static mut lc_entry_count: i32;
        static mut exp_container_range_sq: f32;
        static mut levelrender_lobj_states: *mut u8;
        static mut spells: u8;
        static mut skill_table: u8;
        static mut ui_using_list_item: u8;
        static mut ui_using_list_item_entry: *mut u8;
        static mut ui_using_equipped_item: u8;
        static mut ui_using_equipped_slot: i32;
        static mut ui_pending_use_skill: i32;
        static mut world_mouse_target_handle: i32;
        static mut world_last_click_pos: vector3;
        static mut cursor_spot_target_bm: i32;
        static mut cursor_spot_invalid_bm: i32;
        static mut levelrender_draw_chain_marker: u8;
        static mut party_gold: i32;
        // The unit's own .data / .bss.
        static world_pick_default_filter: [i8; 8];
        static world_pick_skill26_filter: [i8; 5];
        static mut world_mouse_auto_turn: u8;
        static mut world_tint_enemy: [f32; 3];
        static mut world_tint_party: [f32; 3];
        static mut world_hover_tint: [f32; 3];
        static mut world_tint_gold: [f32; 3];
        static mut chain_attack_timer: i32;
        static mut gold_highlight_timer: i32;
        static mut world_pick_portrait_clicked: u8;
        static mut world_hover_portrait_character: *mut u8;
        static mut world_interact_kind: i32;
        static mut world_hover_object: *mut u8;
        static mut world_interact_object: *mut u8;
        static mut gold_highlight_handle: i32;
        static mut world_click_handled: u8;
        static mut world_pick_filter: *const i8;
        static mut world_pick_lobj_counter: i32;
    }

    // world_mouse_frame's function-local statics (hit_pos 0x60ab78, pick_index 0x60ab64, hit_face 0x60ab98 in
    // Sum.exe). The C++'s have no linkage; these are the Rust's own (only one side's world_mouse_frame runs in a
    // build: in check mode it is trace-only).
    static mut HIT_POS: vector3 = vector3 { x: 0.0, y: 0.0, z: 0.0 };
    static mut PICK_INDEX: i32 = 0;
    static mut HIT_FACE: i32 = 0;

    // ---- Shims (modern/rust_gametarget.cpp) ---------------------------------------------------------------------

    extern "C" {
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_records_is_enemy")] fn rs_cb_gt_is_enemy(c: *mut u8, t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_living_from_handle")] fn rs_cb_gt_living_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_obj_from_handle")] fn rs_cb_gt_obj_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_player_from_handle")] fn rs_cb_gt_player_from_handle(h: i32) -> *mut u8;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_player_is_leader")] fn rs_cb_gt_player_is_leader(p: *mut u8) -> bool;
        fn rs_cb_gt_ai_add_attack(c: *mut u8, t: *mut u8, prio: i32) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gameplay_combat_mode_set")] fn rs_cb_gt_combat_mode_set(on: bool);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_game_sound_game_play_sound")] fn rs_cb_gt_game_play_sound(h: i32, vol: f32, pan: f32, unused: i32, group: i32) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_game_sound_sound_play_2d")] fn rs_cb_gt_sound_play_2d(s: i32, vol: f32) -> i32;
        fn rs_cb_gt_conversation_is_idle() -> bool;
        fn rs_cb_gt_ai_is_mode(c: *mut u8, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_motion_size_radius")] fn rs_cb_gt_size_radius(c: *mut u8) -> f32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_motion_shown_height")] fn rs_cb_gt_shown_height(c: *mut u8) -> f32;
        fn rs_cb_gt_has_speaker(name: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ls_common_level_shopkeeper_find")] fn rs_cb_gt_level_shopkeeper_find(name: *const c_char) -> *mut u8;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_mem_time_gt_valid")] fn rs_cb_gt_timer_valid(t: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_gt_timer_elapsed(t: *mut i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_gt_timer_set_timeout(t: *mut i32, ms: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_ui_apply_pulse_rgb")] fn rs_cb_gt_ui_apply_pulse_rgb(r: *mut f32, g: *mut f32, b: *mut f32, off: f32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_render_scene_hover_tint_set_object")] fn rs_cb_gt_hover_tint_set_object(o: *mut u8, r: f32, g: f32, b: f32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_render_scene_hover_tint_set_character")] fn rs_cb_gt_hover_tint_set_character(l: *mut u8, r: f32, g: f32, b: f32);
        fn rs_cb_gt_mp_is_client() -> bool;
        fn rs_cb_gt_mp_is_host() -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_ai_service_request")] fn rs_cb_gt_ai_service_request(req: *mut ai_service_req);
        fn rs_cb_gt_mp_send_container_open(id: i32, handle: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_interface_set_screen")] fn rs_cb_gt_interface_set_screen(id: i32, arg: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_render_scene_fog_get_far_current")] fn rs_cb_gt_fog_get_far_current() -> f32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_scene_effects_lobj_raycast_draw_lists")] fn rs_cb_gt_lobj_raycast_draw_lists(ray: *mut lobj_ray, hit: *mut lobj_hit, index: *mut i32, blocked: *mut bool,
                                            attach_only: bool) -> i32;
        fn rs_cb_gt_lobjs() -> *mut u8;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_lobj_from_index")] fn rs_cb_gt_lobj_from_index(i: i32) -> *mut u8;
        fn rs_cb_gt_ai_is_traveling_sub1(c: *mut u8) -> bool;
        fn rs_cb_gt_ai_go_idle(c: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gr2d_get_clip")] fn rs_cb_gt_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gr3d_screen_to_world_ray")] fn rs_cb_gt_gr_screen_to_world_ray(out: *mut ix_ray, sx: f32, sy: f32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_interface_mouse_over_panel")] fn rs_cb_gt_interface_mouse_over_panel() -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_obj_is_living")] fn rs_cb_gt_is_living(o: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_obj_is_dead_type")] fn rs_cb_gt_is_dead_type(o: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_motion_is_mount")] fn rs_cb_gt_is_mount(c: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_door_in_use_range")] fn rs_cb_gt_door_in_use_range(c: *mut u8, l: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gameplay_party_teleport_to")] fn rs_cb_gt_party_teleport_to(pos: *mut vector3, layer: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_pick_layer")] fn rs_cb_gt_lobj_pick_layer(l: *mut u8, pos: *const vector3, r: i32) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_ui_input_lock")] fn rs_cb_gt_ui_input_lock();
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_inventory_world_use_item_at_point")] fn rs_cb_gt_world_use_item_at_point(entry: *mut u8, pos: *mut vector3, layer: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_inventory_world_use_item_on_object")] fn rs_cb_gt_world_use_item_on_object(entry: *mut u8, t: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_inventory_world_use_equipped_item_on_object")] fn rs_cb_gt_world_use_equipped_item_on_object(slot: i32, t: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_skill_spell_character_cast_at_point")] fn rs_cb_gt_character_cast_at_point(spell: i32, pos: *mut vector3, layer: i32, prio: i32, c: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_skill_spell_character_use_skill_on")] fn rs_cb_gt_character_use_skill_on(spell: i32, t: *mut u8, prio: i32, user: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_skill_spell_character_use_skill")] fn rs_cb_gt_character_use_skill(skill: i32, t: *mut u8, user: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gameplay_party_select_member")] fn rs_cb_gt_party_select_member(p: *mut u8);
        fn rs_cb_gt_mp_broadcast_container_gold(id: i32, handle: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_hud_show_message")] fn rs_cb_gt_hud_show_message(text: *const c_char);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_hud_show_chain_message")] fn rs_cb_gt_hud_show_chain_message(text: *const c_char);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_item_obj_pickup")] fn rs_cb_gt_item_obj_pickup(it: *mut u8, flag: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_game_sound_feedback_play")] fn rs_cb_gt_feedback_play(species: i32, event: i32, pos: *const vector3);
        fn rs_cb_gt_mp_send_it_rqst(p: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_shops_set_shopkeeper_from_char")] fn rs_cb_gt_shop_set_shopkeeper_from_char(c: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_engine_misc_ix_ray_plane")] fn rs_cb_gt_ix_ray_plane(ray: *mut ix_ray, pl: *mut plane, out: *mut vector3) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_vq_v3_normalize")] fn rs_cb_gt_vector3_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_vq_v3_normalize_safe")] fn rs_cb_gt_vector3_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_input_os_mouse_time_since_press")] fn rs_cb_gt_mouse_time_since_press(button: i32) -> i32;
        fn rs_cb_gt_ai_travel_offset(c: *mut u8, offset: *const vector3);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gr3d_get_eye")] fn rs_cb_gt_gr_get_eye(pos: *mut vector3, orient: *mut matrix);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_gr3d_get_view_fov")] fn rs_cb_gt_gr_get_view_fov(h: *mut f32, v: *mut f32);
        fn rs_cb_gt_tan(x: f64) -> f64;
        fn rs_cb_gt_acosf(x: f32) -> f32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_pf_point_is_navigable")] fn rs_cb_gt_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_cb_gt_pf_find_nearest_navigable_point(pos: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_avoidance_avoid_point_blocked")] fn rs_cb_gt_avoid_point_blocked(pos: *const vector3, layer: i32, size: i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_ui_get_pick_world_override")] fn rs_cb_gt_ui_get_pick_world_override(pos: *mut vector3) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_ui_get_pick_screen_override")] fn rs_cb_gt_ui_get_pick_screen_override(x: *mut f32, y: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_game_sound_lobj_face_get_surface")] fn rs_cb_gt_lobj_face_get_surface(lobj_index: i32, face: i32) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_motion_has_line_of_sight_to_point")] fn rs_cb_gt_has_line_of_sight_to_point(c: *mut u8, p: *mut vector3) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_scene_effects_place_ground_decal")] fn rs_cb_gt_place_ground_decal(bm: i32, pos: *mut vector3, yaw: f32, w: f32, h: f32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_harm_has_status")] fn rs_cb_gt_has_status(c: *mut u8, id: i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_records_get_team")] fn rs_cb_gt_get_team(c: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_records_get_name")] fn rs_cb_gt_get_name(c: *mut u8) -> *mut c_char;
        fn rs_cb_gt_ai_can_backstab_target(c: *mut u8, t: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_vq_distance")] fn rs_cb_gt_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_motion_find_overlap")] fn rs_cb_gt_find_overlap(c: *mut u8, mv: *mut vector3, unused: i32, relative: bool) -> bool;
        fn rs_cb_gt_ai_is_combat_e_or_sneak_attack(c: *mut u8) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_char_motion_ai_add_goal9")] fn rs_cb_gt_ai_add_goal9(c: *mut u8, pos: *mut vector3, layer: i32, prio: i32, a: bool);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_lobj_is_door")] fn rs_cb_gt_lobj_is_door(l: *mut u8) -> bool;
        fn rs_cb_gt_two_stage_get(open: *mut bool, locked: *mut bool, l: *mut u8);
        fn rs_cb_gt_two_stage_set(open: bool, locked: bool, l: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_door_from_lobj")] fn rs_cb_gt_door_from_lobj(l: *mut u8) -> *mut u8;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_party_inventory_find_type")] fn rs_cb_gt_party_inventory_find_type(t: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_character_find_equipped_type")] fn rs_cb_gt_character_find_equipped_type(c: *mut u8, t: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_door_toggle_state")] fn rs_cb_gt_door_toggle_state(l: *mut u8, force: bool) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_goals_doors_lobj_door_is_open")] fn rs_cb_gt_lobj_door_is_open(l: *mut u8, fraction: f32) -> bool;
        fn rs_cb_gt_door_find_by_mesh(id: i32, lobj_index: i32, open: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ls_common_lc_find_by_name")] fn rs_cb_gt_lc_find_by_name(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ls_core_level_script_use")] fn rs_cb_gt_level_script_use(name: *const c_char) -> c_char;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ls_common_lc_entry_mark_used")] fn rs_cb_gt_lc_entry_mark_used(i: i32);
        fn rs_cb_gt_stricmp(a: *const c_char, b: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_party_inventory_add_by_name")] fn rs_cb_gt_party_inventory_add_by_name(name: *const c_char, count: i32, charges: i32, sort: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_localize_item_name")] fn rs_cb_gt_localize_item_name(name: *const c_char) -> *mut c_char;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_localize_string_or_invalid")] fn rs_cb_gt_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_ui_core_ui_message_box_show")] fn rs_cb_gt_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, n: i32,
                                        buttons: *mut *mut c_char, cb: *const u8, flags: i32);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_level_load_game_is_paused")] fn rs_cb_gt_game_is_paused() -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_conversation_begin")] fn rs_cb_gt_conversation_begin(name: *const c_char, c: *mut u8) -> i32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_input_os_key_is_down")] fn rs_cb_gt_key_is_down(key: i32) -> bool;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_characterinfo_character_get_chain_skill")] fn rs_cb_gt_character_get_chain_skill(p: *mut u8, slot: i32) -> i32;
        fn rs_cb_gt_chain_check_window(c: *mut u8, skill: i32) -> f32;
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_characterinfo_character_cycle_default_chain")] fn rs_cb_gt_character_cycle_default_chain(p: *mut u8);
        #[cfg_attr(feature = "retired_gametarget", link_name = "rs_engine_misc_ix_point_linesegment")] fn rs_cb_gt_ix_point_linesegment(p: *const vector3, a: *const vector3, b: *const vector3, closest: *mut vector3)
                                         -> f32;
        fn rs_cb_gt_click_radius_fix() -> i32;
        fn rs_cb_gt_xstr(id: i32) -> *mut c_char;
        fn rs_cb_gt_sprintf_d(buf: *mut c_char, fmt: *const c_char, a: i32) -> i32;
        fn rs_cb_gt_sprintf_s(buf: *mut c_char, fmt: *const c_char, s: *const c_char) -> i32;
        fn rs_cb_gt_sprintf_ds(buf: *mut c_char, fmt: *const c_char, a: i32, s: *const c_char) -> i32;
    }

    // ---- Small helpers --------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn cur() -> *mut u8 {
        cur_character
    }
    #[inline(always)]
    unsafe fn mp_is_client() -> bool {
        rs_cb_gt_mp_is_client()
    }
    #[inline(always)]
    unsafe fn mp_is_host() -> bool {
        rs_cb_gt_mp_is_host()
    }
    #[inline(always)]
    unsafe fn mp_local_id() -> i32 {
        rd::<i32>(mp_local_player, MP_ID)
    }
    #[inline(always)]
    unsafe fn bad_sound() {
        rs_cb_gt_game_play_sound(SOUND_CLICK_BAD, 1.0, 0.0, 0, 0);
    }
    /// `l - lobjs` (lobj index of a level object pointer).
    #[inline(always)]
    unsafe fn lobj_index(l: *mut u8) -> i32 {
        ((l as isize - rs_cb_gt_lobjs() as isize) / LOBJ_SIZE as isize) as i32
    }
    /// The info name fallback: `name && *name ? name : info->name`.
    #[inline(always)]
    unsafe fn name_or_info(c: *mut u8, name: *mut c_char) -> *mut c_char {
        if name.is_null() || *name == 0 {
            rdp(rdp(c, CH_INFO), CI_NAME) as *mut c_char
        } else {
            name
        }
    }
    unsafe fn c_strcpy(d: *mut c_char, s: *const c_char) {
        let mut i = 0;
        loop {
            let c = *s.add(i);
            *d.add(i) = c;
            if c == 0 {
                break;
            }
            i += 1;
        }
    }
    unsafe fn c_strlen(s: *const c_char) -> usize {
        let mut n = 0;
        while *s.add(n) != 0 {
            n += 1;
        }
        n
    }
    unsafe fn c_strcat(d: *mut c_char, s: *const c_char) {
        c_strcpy(d.add(c_strlen(d)), s);
    }
    /// hover_tint_obj style tint of one object (world_hover_tint_object's body).
    #[inline(always)]
    unsafe fn pulsed(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        let mut pr = 1.0f32;
        let mut pg = 1.0f32;
        let mut pb = 1.0f32;
        rs_cb_gt_ui_apply_pulse_rgb(&mut pr, &mut pg, &mut pb, 0.0);
        (tint(pr, r), tint(pg, g), tint(pb, b))
    }

    // ---- The unit -------------------------------------------------------------------------------------------------

    /// 0x43a370
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_set_skill_filter(skill: i32) {
        count(C_WORLD_PICK_SET_SKILL_FILTER);
        world_pick_filter = world_pick_default_filter.as_ptr();
        if skill == 0x26 {
            world_pick_filter = world_pick_skill26_filter.as_ptr();
        }
    }

    /// 0x43a390
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_clear_filter() {
        count(C_WORLD_PICK_CLEAR_FILTER);
        world_pick_filter = null();
    }

    /// 0x43a3a0: the party attacks the target (the leader, or members not on hold and without a target).
    #[no_mangle]
    pub unsafe extern "C" fn rs_party_order_attack(target: *mut u8) {
        count(C_PARTY_ORDER_ATTACK);
        if rs_cb_gt_is_enemy(cur(), target) {
            let head = addr_of_mut!(party_list);
            let mut p = rdp(head, P_NEXT);
            while p != head {
                let c = rs_cb_gt_living_from_handle(rd::<i32>(p, P_HANDLE));
                if !c.is_null() && !((game_flags & GF_MULTIPLAYER) != 0 && c != cur())
                    && (rs_cb_gt_player_is_leader(p)
                        || ((rd::<u32>(p, P_FLAGS) & 0x4) == 0 && rd::<i32>(c, CH_AI_TARGET) == -1))
                {
                    rs_cb_gt_ai_add_attack(c, target, DIRECT_ORDER);
                }
                p = rdp(p, P_NEXT);
            }
            rs_cb_gt_combat_mode_set(true);
            rs_cb_gt_game_play_sound(SOUND_CLICK_OK, 1.0, 0.0, 0, 0);
            return;
        }
        bad_sound();
    }

    /// 0x43a460: 1 when the NPC can be talked to (within 5 m between the body edges, 0.5 m of height).
    #[no_mangle]
    pub unsafe extern "C" fn rs_character_can_talk_to(npc: *mut u8) -> i32 {
        count(C_CHARACTER_CAN_TALK_TO);
        if !rs_cb_gt_conversation_is_idle() {
            return 0;
        }
        if rd::<u32>(npc, CH_FLAGS) & CF_DEAD != 0 {
            return 0;
        }
        if cur_level_index == 0x1d {
            let head = addr_of_mut!(living_list);
            let mut c = rdp(head, CH_LIVE_NEXT);
            while c != head {
                let t = rd::<i32>(c, O_TYPE);
                if (t == 5 || t == 9) && rs_cb_gt_ai_is_mode(c, 3, -1) {
                    let ph = addr_of_mut!(party_list);
                    let mut p = rdp(ph, P_NEXT);
                    while p != ph {
                        if rd::<i32>(p, P_HANDLE) == rd::<i32>(c, CH_AI_TARGET) {
                            return 0;
                        }
                        p = rdp(p, P_NEXT);
                    }
                }
                c = rdp(c, CH_LIVE_NEXT);
            }
        }
        let cc = cur();
        let a = v3(cc, O_POS).add(v3(cc, O_CENTRE_OFFSET));
        let b = v3(npc, O_POS).add(v3(npc, O_CENTRE_OFFSET));
        let d = b.sub(a);
        if crate::glue::fabsf(d.y) <= 0.5 {
            let dx = w(d.x);
            let dz = w(d.z);
            let dist = sqrt_f64(dz * dz + dx * dx) as f32;
            let e = w(dist) - w(rs_cb_gt_size_radius(npc)) - w(rs_cb_gt_size_radius(cur()));
            if !(e < 5.0) {
                return 0;
            }
            let name = name_or_info(npc, npc.add(CH_NAME) as *mut c_char);
            if game_flags & GF_SINGLE_PLAYER != 0 {
                if rs_cb_gt_has_speaker(name) {
                    return 1;
                }
            } else if !rs_cb_gt_level_shopkeeper_find(npc.add(CH_NAME) as *const c_char).is_null() {
                return 1;
            }
        }
        0
    }

    /// 0x43a600: the dropped object pulses gold while the 5 s timer runs (FIXED_BUILD K61: the blue is index 2).
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_tint_gold_object() {
        count(C_WORLD_TINT_GOLD_OBJECT);
        let t = addr_of_mut!(gold_highlight_timer);
        if rs_cb_gt_timer_valid(t) && !rs_cb_gt_timer_elapsed(t) {
            let o = rs_cb_gt_obj_from_handle(gold_highlight_handle);
            if !o.is_null() {
                rs_world_hover_tint_object(o, world_tint_gold[0], world_tint_gold[1], world_tint_gold[2]);
            }
        }
    }

    /// 0x43a650: the colour pulses between 0.5 and 1.0 times the tint.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_hover_tint_object(o: *mut u8, r: f32, g: f32, b: f32) {
        count(C_WORLD_HOVER_TINT_OBJECT);
        let (r, g, b) = pulsed(r, g, b);
        rs_cb_gt_hover_tint_set_object(o, r, g, b);
    }

    /// 0x43a6e0: the pickup screen on a container (a client asks the host first).
    #[no_mangle]
    pub unsafe extern "C" fn rs_object_open_pickup(o: *mut u8) {
        count(C_OBJECT_OPEN_PICKUP);
        if mp_is_client() {
            // The C++'s third field stays uninitialised stack; here 0 (src/rust/notes/gametarget.md).
            let mut req = ai_service_req { type_: 3, _unk04: rd::<i32>(o, O_NET_HANDLE), _unk08: 0 };
            rs_cb_gt_ai_service_request(&mut req);
            return;
        }
        if mp_is_host() {
            rs_cb_gt_mp_send_container_open(mp_local_id(), rd::<i32>(o, O_HANDLE));
        }
        let mut open = o;
        rs_cb_gt_interface_set_screen(4, addr_of_mut!(open) as *mut u8);
    }

    /// 0x43a770: the drawn opaque level object the ray hits first; *face the face index, *hit the point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_lobj(origin: *mut vector3, dir: *mut vector3, hit: *mut vector3,
                                                face: *mut i32) -> i32 {
        count(C_WORLD_PICK_LOBJ);
        let mut ray: lobj_ray = core::mem::zeroed();
        let mut h: lobj_hit = core::mem::zeroed();
        let mut iter: i32 = 0;
        let mut index: i32 = -1;
        let mut flag: bool = false;
        let mut best: f32 = 10000.0;
        loop {
            ray.start = *origin;
            ray.dir = (*dir).scale(rs_cb_gt_fog_get_far_current());
            ray._unk18 = 0.0;
            ray.flags = 0;
            ray.require_flags = 0;
            ray.exclude_flags = 0;
            rs_cb_gt_lobj_raycast_draw_lists(&mut ray, &mut h, &mut iter, &mut flag, false);
            if h.num_hits != 0
                && best > h.t
                && rd::<u32>(rs_cb_gt_lobjs().offset(h.face as isize * LOBJ_SIZE as isize), L_FLAGS) & 0x400 == 0
                && rd::<u32>(levelrender_lobj_states.offset(h.face as isize * LRS_SIZE as isize), LRS_FLAGS) & 0xff0 == 0xff0
            {
                best = h.t;
                index = h.face;
                // (s3d_face *)h._unk28 - faces: the 32-bit field sign-extended, the byte difference shifted and
                // multiplied by the inverse of 5, as clang's exact division by 0x14.
                let p = h._unk28 as i64 as u64;
                let faces = rdp(rdp(rs_cb_gt_lobj_from_index(h.face), L_MESH), GEOM_FACES) as u64;
                *face = ((p.wrapping_sub(faces) >> 2) as u32).wrapping_mul(0xcccc_cccd) as i32;
                *hit = ray.dir.scale(h.t).add(*origin);
            }
            if h.num_hits == 0 {
                break;
            }
        }
        index
    }

    /// 0x43a940 (level_load)
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_reset() {
        count(C_WORLD_PICK_RESET);
        world_pick_lobj_counter = 3;
        world_interact_kind = 0;
        world_hover_portrait_character = null_mut();
        world_pick_portrait_clicked = 0;
    }

    /// The empty debug hook world_mouse_frame calls (folded into 0x40acc0).
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_debug_hook(_l: *mut u8, _face: i32) {
        count(C_WORLD_PICK_DEBUG_HOOK);
    }

    /// 0x43a960: every frame of state_game_frame: the pick, the hover, the click.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_mouse_frame(input: *mut u32, eye: *mut vector3) {
        count(C_WORLD_MOUSE_FRAME);
        let hit_pos = addr_of_mut!(HIT_POS);
        if rs_cb_gt_ai_is_traveling_sub1(cur()) && *input & INPUT_HELD == 0 {
            rs_cb_gt_ai_go_idle(cur());
        }
        if rd::<u32>(cur(), CH_FLAGS) & (CF_SUMMONLIKE | CF_HIDDEN) != 0 {
            return;
        }
        if world_interact_kind != 0 {
            rs_object_use_container();
            return;
        }

        world_hover_object = null_mut();
        world_interact_object = null_mut();
        rs_world_tint_gold_object();
        rs_chain_attack_select(input);
        let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
        rs_cb_gt_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
        let mut ray = ix_ray::default();
        rs_cb_gt_gr_screen_to_world_ray(&mut ray, (*input.add(1)).wrapping_sub(cx as u32) as i32 as f32,
                                        (*input.add(2)).wrapping_sub(cy as u32) as i32 as f32);
        let mut dir = ray.dir;

        if *input & INPUT_HELD != 0 && world_click_handled != 0 && rd::<u32>(cur(), CH_AI_FLAGS) & 2 == 0 {
            rs_world_pick_under_mouse(eye, &mut dir, hit_pos, input);
            return;
        }
        if world_hover_portrait_character.is_null() && rs_cb_gt_interface_mouse_over_panel() {
            return;
        }
        if *input & INPUT_RCLICK != 0 {
            if hud_target_mode != -1 {
                hud_target_mode = -1;
                return;
            }
            if !rs_cb_gt_ai_is_mode(cur(), 3, -1) {
                rs_cb_gt_sound_play_2d(SOUND_CLICK_BAD, 1.0);
            }
            return;
        }

        world_pick_lobj_counter += 1;
        if world_pick_lobj_counter >= 3 {
            world_pick_lobj_counter = 0;
            PICK_INDEX = rs_world_pick_lobj(eye, &mut dir, hit_pos, addr_of_mut!(HIT_FACE));
        }
        if PICK_INDEX == -1 {
            world_click_handled = 1;
            return;
        }

        let l = rs_cb_gt_lobj_from_index(PICK_INDEX);
        let mut picked = world_hover_portrait_character;
        let mut target: *mut u8 = null_mut();
        let mut door: *mut u8 = null_mut();
        let mut player: *mut u8 = null_mut();
        if picked.is_null() {
            picked = rs_pick_test_character(hit_pos);
        }
        if !picked.is_null() {
            if rs_cb_gt_is_living(picked) || rs_cb_gt_is_dead_type(picked) {
                target = picked;
                if rd::<i32>(picked, O_TYPE) == 7 && rd::<f32>(target, CH_HP) > 0.0 {
                    player = rs_cb_gt_player_from_handle(rd::<i32>(picked, O_HANDLE));
                } else if rs_cb_gt_ai_is_mode(target, 6, -1) && rd::<u32>(target, CH_FLAGS) & CF_SUMMONLIKE != 0 {
                    picked = null_mut();
                    target = null_mut();
                } else if rs_cb_gt_is_mount(target) {
                    picked = null_mut();
                    target = null_mut();
                } else if rd::<u32>(addr_of!(game_camera), CAM_FLAGS) & 1 != 0 {
                    let cp = v3(cur(), O_POS);
                    let tp = v3(target, O_POS);
                    if w(len(cp.sub(tp).a())) >= 15.0 || (w(cp.y) - w(tp.y)).abs() >= 3.0 {
                        picked = null_mut();
                        target = null_mut();
                    }
                }
            }
        } else if !l.is_null() && game_flags & GF_SINGLE_PLAYER != 0 {
            if rd::<u32>(l, L_FLAGS) & 0x100 != 0 {
                if rs_cb_gt_door_in_use_range(cur(), l) {
                    door = l;
                    rs_world_hover_tint_character(l, world_hover_tint[0], world_hover_tint[1], world_hover_tint[2]);
                }
            } else {
                let base = addr_of_mut!(lc_entries);
                let mut i = 0;
                while i < lc_entry_count {
                    let e = base.add(i as usize * LC_SIZE);
                    let o = rdp(e, LC_OBJECT);
                    i += 1;
                    if rd::<u32>(o, L_FLAGS) & 0x80 != 0 {
                        continue;
                    }
                    if rd::<u8>(e, LC_FLAGS) & 1 != 0 && rd::<i32>(e, LC_GOLD) < 1 {
                        continue;
                    }
                    let d = v3(o, L_POS).sub(v3(cur(), O_POS));
                    if len_sq(d.a()) <= exp_container_range_sq && o == l {
                        door = l;
                        rs_world_hover_tint_character(l, world_hover_tint[0], world_hover_tint[1],
                                                      world_hover_tint[2]);
                        break;
                    }
                }
            }
        }
        rs_world_pick_debug_hook(l, HIT_FACE);

        if cur_level_index != 4 {
            if *input == 0 && picked.is_null() && hud_target_mode == -1 {
                return;
            }
            if *input & INPUT_TELEPORT != 0 {
                if rd::<u32>(l, L_FLAGS) & 0x40 != 0 {
                    let layer = rs_cb_gt_lobj_pick_layer(l, hit_pos, 1);
                    rs_cb_gt_party_teleport_to(hit_pos, layer);
                }
                return;
            }
            if *input & INPUT_DEBUG_PICK != 0 {
                if !target.is_null() && rd::<f32>(target, CH_HP) > 0.0 {
                    world_mouse_target_handle = rd::<i32>(target, O_HANDLE);
                    rs_cb_gt_ui_input_lock();
                }
                return;
            }

            let mut valid = false;
            let kind = rs_world_mouse_hover_target(input, l, door, HIT_FACE, hit_pos, picked, target, &mut valid);
            if kind == WORLD_CLICK_AT_TARGET || kind == WORLD_CLICK_AT_POINT {
                if (!world_hover_portrait_character.is_null() && world_pick_portrait_clicked != 0)
                    || *input & INPUT_CLICK != 0
                {
                    if valid {
                        match kind {
                            WORLD_CLICK_AT_POINT => {
                                if ui_using_list_item != 0 {
                                    let entry = ui_using_list_item_entry;
                                    let layer = rs_cb_gt_lobj_pick_layer(l, hit_pos, 1);
                                    rs_cb_gt_world_use_item_at_point(entry, hit_pos, layer);
                                } else if ui_using_equipped_item == 0 {
                                    let skill = ui_pending_use_skill;
                                    let layer = rs_cb_gt_lobj_pick_layer(l, hit_pos, 1);
                                    rs_cb_gt_character_cast_at_point(skill, hit_pos, layer, DIRECT_ORDER, null_mut());
                                }
                            }
                            _ => {
                                if ui_using_list_item != 0 {
                                    rs_cb_gt_world_use_item_on_object(ui_using_list_item_entry, target);
                                } else if ui_using_equipped_item != 0 {
                                    rs_cb_gt_world_use_equipped_item_on_object(ui_using_equipped_slot, target);
                                } else {
                                    rs_cb_gt_character_use_skill_on(ui_pending_use_skill, target, DIRECT_ORDER,
                                                                    null_mut());
                                }
                            }
                        }
                    } else {
                        bad_sound();
                    }
                }
            }

            if *input & INPUT_CLICK != 0 {
                world_click_handled = 0;
                *input &= !INPUT_CLICK;
                match kind {
                    WORLD_CLICK_NONE => *input |= INPUT_CLICK,
                    WORLD_CLICK_SELECT => rs_cb_gt_party_select_member(player),
                    WORLD_CLICK_TALK => rs_player_talk_to(target),
                    WORLD_CLICK_ATTACK => rs_party_order_attack(target),
                    WORLD_CLICK_GOLD => {
                        if mp_is_client() {
                            let mut req = ai_service_req { type_: 2, _unk04: rd::<i32>(picked, O_NET_HANDLE), _unk08: 0 };
                            rs_cb_gt_ai_service_request(&mut req);
                        } else {
                            if mp_is_host() {
                                rs_cb_gt_mp_broadcast_container_gold(mp_local_id(), rd::<i32>(picked, O_HANDLE));
                            }
                            let mut msg = [0 as c_char; 128];
                            rs_cb_gt_sprintf_d(msg.as_mut_ptr(), rs_cb_gt_xstr(223), rd::<i32>(picked, IO_COUNT));
                            rs_cb_gt_hud_show_message(msg.as_ptr());
                            rs_cb_gt_item_obj_pickup(picked, 1);
                        }
                    }
                    WORLD_CLICK_CONTAINER => container_click(picked),
                    WORLD_CLICK_DOOR => rs_object_try_unlock_or_open(l),
                    WORLD_CLICK_EXAMINE => rs_container_examine(l),
                    WORLD_CLICK_PICK_LOCK => {
                        rs_cb_gt_character_use_skill(SKILL_PICK_LOCK, null_mut(), null_mut());
                    }
                    WORLD_CLICK_TRADE => {
                        rs_cb_gt_interface_set_screen(0, null_mut());
                        rs_cb_gt_mp_send_it_rqst(player);
                    }
                    WORLD_CLICK_SHOP => {
                        rs_cb_gt_shop_set_shopkeeper_from_char(target);
                        rs_cb_gt_interface_set_screen(7, null_mut());
                    }
                    _ => {}
                }
            }
        }
        rs_world_click_move(input, hit_pos, l);
    }

    /// The container object case of world_mouse_frame's click and of object_use_container (the same code twice in
    /// the C++).
    #[inline(always)]
    unsafe fn container_click(o: *mut u8) {
        if rd::<u32>(o, O_OBJ_FLAGS) & 4 != 0 {
            return;
        }
        if game_flags & GF_MULTIPLAYER != 0 && rd::<i32>(o, CO_USER) != -1 {
            rs_cb_gt_hud_show_message(rs_cb_gt_xstr(638));
            return;
        }
        if rd::<f32>(o, CO_LOCK) > 0.0 {
            rs_cb_gt_hud_show_message(rs_cb_gt_xstr(626));
            let c = cur();
            rs_cb_gt_feedback_play(rd::<i32>(rdp(c, CH_INFO), CI_SPECIES), 3, pos_ptr(c));
            rs_cb_gt_sound_play_2d(5, 1.0);
            return;
        }
        rs_object_open_pickup(o);
    }

    /// 0x43b1d0: world_hover_tint_object for a level object.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_hover_tint_character(l: *mut u8, r: f32, g: f32, b: f32) {
        count(C_WORLD_HOVER_TINT_CHARACTER);
        let (r, g, b) = pulsed(r, g, b);
        rs_cb_gt_hover_tint_set_character(l, r, g, b);
    }

    /// 0x43b260: the left button held: walk towards the mouse point, faster further from the centre; with
    /// world_mouse_auto_turn a press held over 4 ms turns the camera that way.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_under_mouse(eye: *mut vector3, dir: *mut vector3, out: *mut vector3,
                                                       input: *mut u32) {
        count(C_WORLD_PICK_UNDER_MOUSE);
        let mut dist: f32 = 0.0;
        let mut speed: f32;
        let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
        let up = vector3::new(0.0, 1.0, 0.0);
        let mut ground = plane::default();
        ground.set_normal_point(&up, &v3(cur(), O_POS));
        let mut ray = ix_ray { origin: *eye, dir: *dir };
        rs_cb_gt_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
        if !rs_cb_gt_ix_ray_plane(&mut ray, &mut ground, out) {
            let ahead = (*dir).scale(10.0);
            let p = ahead.add(v3(cur(), O_POS));
            let n = (*dir).neg();
            let mut facing = plane::default();
            facing.set_normal_point(&n, &p);
            ground = facing;
            if !rs_cb_gt_ix_ray_plane(&mut ray, &mut ground, out) {
                return;
            }
        }

        *out = (*out).sub(v3(cur(), O_POS));
        let cam = addr_of!(game_camera);
        if rd::<f32>(cam, CAM_ELEVATION) < 4.0 {
            dist = len((*out).a());
        }
        rs_cb_gt_vector3_normalize(out);

        let mx = super::maths::cursor_offset(*input.add(1), cw);
        let my = super::maths::cursor_offset(*input.add(2), ch);
        speed = super::maths::speed(mx, my);
        if rd::<f32>(cam, CAM_ELEVATION) < 4.0 {
            speed = dist * 0.25;
            if speed >= 1.0 {
                speed = 1.0;
            }
        }

        let held = rs_cb_gt_mouse_time_since_press(0) as f32;
        let off = (*out).scale(speed);
        rs_cb_gt_ai_travel_offset(cur(), &off);
        if world_mouse_auto_turn != 0 && held > 4.0 {
            wr::<vector3>(addr_of_mut!(game_camera), CAM_WANTED_DIR, *out);
        }
    }

    /// 0x43b5e0: tints what is under the mouse and says what a click does (WORLD_CLICK_*); for a targeted skill or
    /// item it also places the target decal and sets *valid.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_mouse_hover_target(_input: *mut u32, l: *mut u8, door: *mut u8, face: i32,
                                                         hit: *mut vector3, picked: *mut u8, target: *mut u8,
                                                         valid: *mut bool) -> i32 {
        count(C_WORLD_MOUSE_HOVER_TARGET);
        if game_flags & 0x100 != 0 {
            hud_target_mode = -1;
            return WORLD_CLICK_NONE;
        }

        match hud_target_mode {
            -1 => {
                if !picked.is_null() {
                    world_hover_object = picked;
                    match rd::<i32>(picked, O_TYPE) {
                        7 => {
                            if target.is_null()
                                || target == cur()
                                || rd::<u32>(target, CH_FLAGS) & (CF_SUMMONLIKE | CF_HIDDEN | CF_DEAD) != 0
                            {
                                return WORLD_CLICK_NONE;
                            }
                            let mut sel = true;
                            if game_flags & GF_MULTIPLAYER != 0 {
                                let p = rs_cb_gt_player_from_handle(rd::<i32>(target, O_HANDLE));
                                if p.is_null() || rdp(p, P_MP_OWNER) != mp_local_player {
                                    sel = false;
                                }
                            }
                            if sel {
                                rs_world_hover_tint_object(picked, world_tint_party[0], world_tint_party[1],
                                                           world_tint_party[2]);
                                return WORLD_CLICK_SELECT;
                            }
                            let d = v3(cur(), O_POS).sub(v3(target, O_POS));
                            if rd::<u32>(target, CH_FLAGS) & 0x100 == 0 {
                                if !(len_sq(d.a()) <= 25.0) {
                                    return WORLD_CLICK_NONE;
                                }
                                rs_world_hover_tint_object(picked, world_tint_party[0], world_tint_party[1],
                                                           world_tint_party[2]);
                                return WORLD_CLICK_TRADE;
                            }
                            return WORLD_CLICK_NONE;
                        }
                        4 => {
                            rs_cb_gt_get_name(target);
                            if rs_character_can_talk_to(target) == 0 {
                                return WORLD_CLICK_NONE;
                            }
                            rs_world_hover_tint_object(picked, world_hover_tint[0], world_hover_tint[1],
                                                       world_hover_tint[2]);
                            return if game_flags & GF_SINGLE_PLAYER != 0 { WORLD_CLICK_TALK } else { WORLD_CLICK_SHOP };
                        }
                        5 | 9 => {
                            let team = rs_cb_gt_get_team(target);
                            if team != 2 && team != 3 {
                                return WORLD_CLICK_NONE;
                            }
                            rs_world_hover_tint_object(picked, world_tint_enemy[0], world_tint_enemy[1],
                                                       world_tint_enemy[2]);
                            return WORLD_CLICK_ATTACK;
                        }
                        3 | 11 => {
                            let d = v3(cur(), O_POS).sub(v3(picked, O_POS));
                            if len_sq(d.a()) <= 9.0 {
                                rs_world_hover_tint_object(picked, world_hover_tint[0], world_hover_tint[1],
                                                           world_hover_tint[2]);
                                return WORLD_CLICK_GOLD + (rd::<i32>(picked, O_TYPE) != 3) as i32;
                            }
                            rs_world_hover_tint_object(picked, world_tint_enemy[0], world_tint_enemy[1],
                                                       world_tint_enemy[2]);
                            return WORLD_CLICK_NONE;
                        }
                        _ => {}
                    }
                } else if !door.is_null() {
                    rs_world_hover_tint_object(null_mut(), world_hover_tint[0], world_hover_tint[1],
                                               world_hover_tint[2]);
                    return (((!rd::<u32>(door, L_FLAGS) & 0x100) | ((WORLD_CLICK_DOOR as u32) << 8)) >> 8) as i32;
                }
            }
            0 => {
                if target.is_null() {
                    return WORLD_CLICK_NONE;
                }
                world_hover_object = target;
                let skill = ui_pending_use_skill;
                // spells[skill] unbounded, as the C++ (skill -1 reads before the table; notes).
                let sp = addr_of!(spells).offset(skill as isize * SPELL_SIZE as isize);
                let mut ok: bool;
                if rs_cb_gt_has_status(target, 0x10) {
                    ok = rd::<i32>(sp, SPELL_DAMAGE_TYPE) != -1;
                } else if rd::<u32>(sp, SPELL_FLAGS) & SPELL_OFFENSIVE != 0 {
                    ok = rs_cb_gt_is_enemy(cur(), target);
                } else {
                    ok = rd::<i32>(picked, O_TYPE) == 7;
                }
                if rd::<f32>(target, CH_HP) > 0.0 {
                    if ui_pending_use_skill == 5 || ui_pending_use_skill == 3 {
                        ok = false;
                    }
                } else if ui_pending_use_skill != 5 && ui_pending_use_skill != 3 {
                    ok = false;
                }
                if ui_pending_use_skill == 0xb && rs_cb_gt_has_status(target, 8) {
                    ok = false;
                }
                if ui_pending_use_skill == 0x45 && !rs_cb_gt_ai_can_backstab_target(cur(), target) {
                    ok = false;
                }
                let s = ui_pending_use_skill;
                if (s == -1
                    || rs_cb_gt_distance(pos_ptr(target), pos_ptr(cur()))
                        <= rd::<f32>(addr_of!(spells).offset(s as isize * SPELL_SIZE as isize), SPELL_DISTANCE))
                    && ok
                {
                    rs_world_hover_tint_object(picked, world_hover_tint[0], world_hover_tint[1], world_hover_tint[2]);
                    *valid = rs_world_pick_ground_point(cursor_spot_target_bm, cursor_spot_invalid_bm, l, face,
                                                        pos_ptr(picked), false);
                } else {
                    rs_world_hover_tint_object(picked, world_tint_enemy[0], world_tint_enemy[1], world_tint_enemy[2]);
                    *valid = false;
                    rs_world_pick_ground_point(cursor_spot_invalid_bm, cursor_spot_invalid_bm, l, face, pos_ptr(picked),
                                               false);
                }
                return WORLD_CLICK_AT_TARGET;
            }
            1 => {
                if rs_cb_gt_interface_mouse_over_panel() {
                    return WORLD_CLICK_NONE;
                }
                *valid = rs_world_pick_ground_point(cursor_spot_target_bm, cursor_spot_invalid_bm, l, face, hit, true);
                return WORLD_CLICK_AT_POINT;
            }
            2 => {
                if !l.is_null() && rs_cb_gt_lobj_is_door(l) {
                    if rs_cb_gt_door_in_use_range(cur(), l) {
                        rs_world_hover_tint_character(l, world_hover_tint[0], world_hover_tint[1], world_hover_tint[2]);
                        world_interact_object = l;
                        return WORLD_CLICK_PICK_LOCK;
                    }
                    rs_world_hover_tint_character(l, world_tint_enemy[0], world_tint_enemy[1], world_tint_enemy[2]);
                    return WORLD_CLICK_NONE;
                }
                if picked.is_null() || rd::<i32>(picked, O_TYPE) != 11 {
                    return WORLD_CLICK_NONE;
                }
                let d = v3(cur(), O_POS).sub(v3(picked, O_POS));
                if len_sq(d.a()) <= 9.0 {
                    rs_world_hover_tint_object(picked, world_hover_tint[0], world_hover_tint[1], world_hover_tint[2]);
                    world_hover_object = picked;
                    return WORLD_CLICK_PICK_LOCK;
                }
                rs_world_hover_tint_object(picked, world_tint_enemy[0], world_tint_enemy[1], world_tint_enemy[2]);
            }
            _ => {}
        }
        WORLD_CLICK_NONE
    }

    /// 0x43bba0: places the target decal at pos and, with check, says whether the point is a valid target.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_pick_ground_point(ok_cursor: i32, bad_cursor: i32, l: *mut u8, face: i32,
                                                        pos: *mut vector3, check: bool) -> bool {
        count(C_WORLD_PICK_GROUND_POINT);
        let mut sy: f32 = 0.0;
        let mut sx: f32 = 0.0;
        let mut h_fov: f32 = 0.0;
        let mut v_fov: f32 = 0.0;
        let mut toward = vector3::default();
        let mut eye_pos = vector3::default();
        let mut eye_orient = matrix::default();
        let angle: f32;
        let mut valid: bool;

        if world_pick_filter.is_null() {
            world_pick_filter = world_pick_default_filter.as_ptr();
        }
        rs_cb_gt_gr_get_eye(&mut eye_pos, &mut eye_orient);
        rs_cb_gt_gr_get_view_fov(&mut h_fov, &mut v_fov);
        let fov = pick_min(h_fov, v_fov);
        let t = rs_cb_gt_tan(w(fov) * w(0.017453292f32)) as f32;
        let size = (w(t) * w(len(eye_pos.sub(*pos).a())) * w(0.2f32)) as f32;

        if check {
            let c = cur();
            let dx = (*pos).x - rd::<f32>(c, O_POS);
            let dz = (*pos).z - rd::<f32>(c, O_POS + 8);
            let dist_sq = (w(dz) * w(dz) + w(dx) * w(dx)) as f32;
            valid = !(rd::<u32>(l, L_FLAGS) & 0x40 == 0
                || !rs_cb_gt_pf_point_is_navigable(pos, 2, rs_cb_gt_lobj_pick_layer(l, pos, 2))
                || !(crate::glue::fabsf(rd::<f32>(cur(), O_POS + 4) - (*pos).y) < 5.0)
                || !(dist_sq < 169.0)
                || dist_sq < 9.0);
        } else {
            valid = true;
        }

        if rs_cb_gt_ui_get_pick_world_override(&mut toward) {
            toward = vector3::new((*pos).x - toward.x, 0.0, (*pos).z - toward.z);
            rs_cb_gt_vector3_normalize_safe(&mut toward);
            let mut a = rs_cb_gt_acosf(toward.x); // clang shrinks (float)acos((double)f) to acosf
            if toward.z < 0.0 {
                a = 6.2831855f32 - a;
            }
            angle = a;
        } else {
            angle = 0.0;
        }

        if check && valid {
            let index = lobj_index(l);
            let surface = rs_cb_gt_lobj_face_get_surface(index, face);
            if *world_pick_filter.offset(surface as isize) == 0 || !rs_cb_gt_has_line_of_sight_to_point(cur(), pos) {
                valid = false;
            }
        }

        if !rs_cb_gt_ui_get_pick_screen_override(&mut sx, &mut sy) {
            sy = 1.0;
            sx = 1.0;
        }
        let mut scale = pick_min(size / sx, size / sy);
        scale = pick_min(pick_max(scale, 0.05), 1.0);
        rs_cb_gt_place_ground_decal(if valid { ok_cursor } else { bad_cursor }, pos, (w(angle) * w(57.295776f32)) as f32,
                                    scale * sx, scale * sy);
        valid
    }

    /// 0x43be80: a click on the ground moves the party there (or nearby), unless refused.
    #[no_mangle]
    pub unsafe extern "C" fn rs_world_click_move(input: *mut u32, pos: *mut vector3, l: *mut u8) {
        count(C_WORLD_CLICK_MOVE);
        if *input & INPUT_CLICK == 0 || game_flags & 0x100 != 0 {
            return;
        }
        if rd::<u32>(cur(), CH_AI_FLAGS) & 2 != 0 && !rs_cb_gt_ai_is_combat_e_or_sneak_attack(cur()) {
            bad_sound();
            return;
        }

        let layer = rs_cb_gt_lobj_pick_layer(l, pos, 1);
        let mut ok = true;
        if rs_cb_gt_find_overlap(cur(), pos, 0, false) {
            ok = false;
        }
        if !rs_cb_gt_pf_point_is_navigable(pos, rd::<i32>(rdp(cur(), CH_INFO), CI_SIZE), layer) {
            rs_cb_gt_pf_find_nearest_navigable_point(pos, rd::<i32>(rdp(cur(), CH_INFO), CI_SIZE), layer);
            let mut back = v3(cur(), O_POS).sub(*pos);
            rs_cb_gt_vector3_normalize(&mut back);
            *pos = (*pos).add(back.scale(1.5));
            if !rs_cb_gt_pf_point_is_navigable(pos, rd::<i32>(rdp(cur(), CH_INFO), CI_SIZE), layer) {
                ok = false;
            }
        }
        if rs_cb_gt_avoid_point_blocked(pos, layer, rd::<i32>(rdp(cur(), CH_INFO), CI_SIZE)) {
            bad_sound();
            return;
        }
        if !ok {
            return;
        }

        world_click_handled = 1;
        if game_flags & 0x100 == 0 {
            rs_cb_gt_ai_add_goal9(cur(), pos, layer, DIRECT_ORDER, (*input >> 3) & 1 != 0);
            rs_cb_gt_game_play_sound(SOUND_CLICK_OK, 1.0, 0.0, 0, 0);
        }
        world_last_click_pos = *pos;
    }

    /// The door / container failure messages of object_try_unlock_or_open (two copies in the C++: the client's,
    /// without the open / closed distinction, and the others').
    #[inline(always)]
    unsafe fn door_refused(l: *mut u8, d: *mut u8, is_door: bool, client: bool) {
        if is_door {
            let c = cur();
            if rd::<f32>(d, DOOR_LOCK) == 0.0 {
                if rd::<u32>(d, DOOR_KEY) != 0 {
                    rs_cb_gt_hud_show_message(rs_cb_gt_xstr(624));
                    rs_cb_gt_feedback_play(rd::<i32>(rdp(c, CH_INFO), CI_SPECIES), 3, pos_ptr(c));
                } else if client {
                    rs_cb_gt_hud_show_message(rs_cb_gt_xstr(625));
                } else if rs_cb_gt_lobj_door_is_open(l, 1.0) {
                    rs_cb_gt_hud_show_message(rs_cb_gt_xstr(629));
                } else {
                    rs_cb_gt_hud_show_message(rs_cb_gt_xstr(630));
                }
            } else {
                rs_cb_gt_feedback_play(rd::<i32>(rdp(c, CH_INFO), CI_SPECIES), 3, pos_ptr(c));
                rs_cb_gt_hud_show_message(rs_cb_gt_xstr(626));
            }
            rs_cb_gt_sound_play_2d(5, 1.0);
            return;
        }
        if rd::<u32>(d, DOOR_KEY) != 0 {
            rs_cb_gt_hud_show_message(rs_cb_gt_xstr(627));
            rs_cb_gt_sound_play_2d(5, 1.0);
            return;
        }
        rs_cb_gt_hud_show_message(rs_cb_gt_xstr(628));
        rs_cb_gt_sound_play_2d(SOUND_CLICK_BAD, 1.0);
    }

    /// 0x43c060: a key unlocks a locked door for good; then the door is toggled (a client asks the host).
    #[no_mangle]
    pub unsafe extern "C" fn rs_object_try_unlock_or_open(l: *mut u8) {
        count(C_OBJECT_TRY_UNLOCK_OR_OPEN);
        let is_door = rs_cb_gt_lobj_is_door(l);
        let mut open = false;
        let mut locked = false;
        rs_cb_gt_two_stage_get(&mut open, &mut locked, l);
        let d = rs_cb_gt_door_from_lobj(l);
        // door_info::key is a 32-bit pointer field (PTR32 __uptr): zero-extended.
        if locked && rd::<u32>(d, DOOR_KEY) != 0 {
            let key = rd::<u32>(d, DOOR_KEY) as usize as *mut u8;
            let mut has_key = false;
            if rs_cb_gt_party_inventory_find_type(key) >= 0 {
                has_key = true;
            } else {
                let head = addr_of_mut!(party_list);
                let mut p = rdp(head, P_NEXT);
                while p != head {
                    let c = rs_cb_gt_living_from_handle(rd::<i32>(p, P_HANDLE));
                    if rs_cb_gt_character_find_equipped_type(c, rd::<u32>(d, DOOR_KEY) as usize as *mut u8) >= 0 {
                        has_key = true;
                        break;
                    }
                    p = rdp(p, P_NEXT);
                }
            }
            if has_key && locked {
                rs_cb_gt_two_stage_set(open, false, l);
                rs_cb_gt_hud_show_message(rs_cb_gt_xstr(623));
                rs_cb_gt_sound_play_2d(6, 1.0);
                locked = false;
            }
        }

        if mp_is_client() {
            if !locked {
                // The C++'s second field stays uninitialised stack; here 0 (notes).
                let mut req = ai_service_req { type_: 4 + open as i32, _unk04: 0, _unk08: lobj_index(l) };
                rs_cb_gt_ai_service_request(&mut req);
                return;
            }
            door_refused(l, d, is_door, true);
            return;
        }

        if !rs_cb_gt_door_toggle_state(l, false) {
            door_refused(l, d, is_door, false);
            return;
        }
        if mp_is_host() {
            rs_cb_gt_door_find_by_mesh(mp_local_id(), lobj_index(l), !open as i32);
        }
    }

    /// 0x43c420: a level container gives its item or gold once ("Nothing!" after), or shows its name text.
    #[no_mangle]
    pub unsafe extern "C" fn rs_container_examine(l: *mut u8) {
        count(C_CONTAINER_EXAMINE);
        let mut buttons: [*mut c_char; 1] = [rs_cb_gt_xstr(213)];
        let mut text = [0 as c_char; 252];
        let name = rdp(l, L_NAME) as *const c_char;
        let i = rs_cb_gt_lc_find_by_name(name);
        rs_cb_gt_level_script_use(rdp(l, L_NAME) as *const c_char);
        // lc_entries[i] unbounded, as the C++ (i is -1 for an unknown name; notes).
        let e = addr_of_mut!(lc_entries).offset(i as isize * LC_SIZE as isize);
        let ename = e.add(LC_NAME) as *mut c_char;
        if rd::<i32>(e, LC_GOLD) > 0 {
            if rd::<u8>(e, LC_FLAGS) & 1 != 0 {
                rs_cb_gt_ui_message_box_show(rs_cb_gt_xstr(631), rs_cb_gt_xstr(632), -1, -1, 1, buttons.as_mut_ptr(),
                                             null(), 1);
                return;
            }
            rs_cb_gt_lc_entry_mark_used(i);
            if rs_cb_gt_stricmp(ename, b"gold\0".as_ptr() as *const c_char) != 0 {
                rs_cb_gt_party_inventory_add_by_name(ename, rd::<i32>(e, LC_GOLD), -1, 1);
            } else {
                party_gold += rd::<i32>(e, LC_GOLD);
            }
            if rd::<i32>(e, LC_GOLD) > 1 {
                let fmt = rs_cb_gt_xstr(633);
                let gold = rd::<i32>(e, LC_GOLD);
                let item = rs_cb_gt_localize_item_name(ename);
                rs_cb_gt_sprintf_ds(text.as_mut_ptr(), fmt, gold, item);
            } else {
                let fmt = rs_cb_gt_xstr(634);
                let item = rs_cb_gt_localize_item_name(ename);
                rs_cb_gt_sprintf_s(text.as_mut_ptr(), fmt, item);
            }
            rs_cb_gt_ui_message_box_show(rs_cb_gt_xstr(631), text.as_ptr(), -1, -1, 1, buttons.as_mut_ptr(), null(), 1);
            return;
        }
        if c_strlen(ename) != 0 {
            rs_cb_gt_ui_message_box_show(rs_cb_gt_xstr(631), ename, -1, -1, 1, buttons.as_mut_ptr(), null(), 1);
        }
    }

    /// 0x43c5a0: starts the NPC's conversation (game flag 0x100 for its duration).
    #[no_mangle]
    pub unsafe extern "C" fn rs_player_talk_to(npc: *mut u8) {
        count(C_PLAYER_TALK_TO);
        if !rs_cb_gt_game_is_paused() {
            let name = name_or_info(npc, rs_cb_gt_get_name(npc));
            if rs_cb_gt_has_speaker(name) {
                rs_cb_gt_game_play_sound(SOUND_CLICK_OK, 1.0, 0.0, 0, 0);
                game_flags |= 0x100;
                rs_cb_gt_conversation_begin(name, npc);
                return;
            }
        }
        bad_sound();
    }

    /// 0x43c620: the active, visible living entity, item or container nearest to the segment from the camera to
    /// the picked point (FIXED_BUILD: the centre at half the shown height; [Fixes] ClickRadius).
    #[no_mangle]
    pub unsafe extern "C" fn rs_pick_test_character(hit: *mut vector3) -> *mut u8 {
        count(C_PICK_TEST_CHARACTER);
        let mut best: *mut u8 = null_mut();
        let mut best_d: f32 = 10000000.0;
        let mut best_r: f32 = 0.0;
        let mut closest = vector3::default();
        let view_pos = addr_of!(game_camera).add(CAM_VIEW_POS) as *const vector3;
        let head = addr_of_mut!(obj_active_list);
        let mut o = rdp(head, O_NEXT);
        while o != head {

            let ty = rd::<i32>(o, O_TYPE);
            let flags = rd::<u32>(o, O_OBJ_FLAGS);
            if (rs_cb_gt_is_living(o) || ty == 3 || ty == 11) && flags & 1 != 0 && flags & 2 != 0 {
                let mut off: vector3;
                let mut r: f32;
                if ty == 3 {
                    let mesh = rdp(rdp(rdp(o, IO_ITEM), II_TYPE), IT_MESH);
                    off = v3(mesh, VIM_CENTER);
                    r = rd::<f32>(mesh, VIM_RADIUS);
                } else if ty == 11 {
                    r = 2.0;
                    off = vector3::new(0.0, 0.0, 0.0);
                } else {
                    r = rs_cb_gt_size_radius(o) * 2.0;
                    let height = rs_cb_gt_shown_height(o) * 0.5;
                    off = vector3::new(0.0, height, 0.0);
                }
                off = off.add(v3(o, O_POS));

                rs_cb_gt_ix_point_linesegment(&off, view_pos, hit, &mut closest);
                let d = off.sub(closest);
                let dz2 = d.z * d.z;
                let dx2 = d.x * d.x;
                let mut d2 = (w(d.y) * w(d.y) + w(dz2)) as f32;
                d2 += dx2;
                if w(r) * w(r) > w(d2) {
                    r *= 0.5;
                    let mut h2 = dz2;
                    h2 += dx2;
                    if rs_cb_gt_click_radius_fix() != 0 {
                        h2 = sqrt_f64(w(h2)) as f32;
                    }
                    if h2 < r
                        && d2 < best_d
                        && (best.is_null() || !(w(rs_cb_gt_distance(pos_ptr(o), pos_ptr(best))) * 0.5 < w(best_r)))
                    {
                        best_d = d2;
                        best = o;
                        best_r = r;
                    }
                }
            }

            o = rdp(o, O_NEXT);
        }
        best
    }

    /// 0x43c830: a right click picks a chain attack (the slot from the held key) and reports the timing.
    #[no_mangle]
    pub unsafe extern "C" fn rs_chain_attack_select(input: *mut u32) {
        count(C_CHAIN_ATTACK_SELECT);
        let mut text = [0 as c_char; 0x50];
        let t = addr_of_mut!(chain_attack_timer);
        if *input & INPUT_RCLICK != 0 && (rs_cb_gt_timer_elapsed(t) || !rs_cb_gt_timer_valid(t)) {
            let mut is_default = false;
            let slot: i32;
            if rs_cb_gt_key_is_down(KEY_LSHIFT) || rs_cb_gt_key_is_down(KEY_RSHIFT) {
                slot = 1;
            } else if rs_cb_gt_key_is_down(KEY_LCONTROL) || rs_cb_gt_key_is_down(KEY_RCONTROL) {
                slot = 2;
            } else if rs_cb_gt_key_is_down(KEY_LALT) || rs_cb_gt_key_is_down(KEY_RALT) {
                slot = 3;
            } else if rs_cb_gt_key_is_down(KEY_CAPSLOCK) {
                slot = 0;
            } else {
                is_default = true;
                slot = rd::<i32>(party_leader, P_DEFAULT_CHAIN);
            }

            if rs_cb_gt_character_get_chain_skill(party_leader, slot) != SKILL_NONE {
                rs_cb_gt_timer_set_timeout(t, 1000);
                let w_ = rs_cb_gt_chain_check_window(cur(), rs_cb_gt_character_get_chain_skill(party_leader, slot));
                if w_ == 0.0 {
                    c_strcpy(text.as_mut_ptr(), rs_cb_gt_xstr(215));
                    let skill = rs_cb_gt_character_get_chain_skill(party_leader, slot);
                    let slotp = addr_of_mut!(skill_table).offset(skill as isize * SKILL_SIZE as isize) as *mut *mut *mut c_char;
                    c_strcat(text.as_mut_ptr(), rs_cb_gt_localize_string_or_invalid(*slotp));
                    c_strcat(text.as_mut_ptr(), b"!\0".as_ptr() as *const c_char);
                    rs_cb_gt_hud_show_message(text.as_ptr());
                    rs_cb_gt_sprintf_d(text.as_mut_ptr(), rs_cb_gt_xstr(635), rd::<i32>(cur(), CH_CHAIN_COUNT));
                    rs_cb_gt_hud_show_chain_message(text.as_ptr());
                    rs_cb_gt_sound_play_2d(3, 1.0);
                } else if w_ < 0.0 && w_ != -100.0 {
                    rs_cb_gt_hud_show_chain_message(rs_cb_gt_xstr(636));
                    rs_cb_gt_sound_play_2d(4, 1.0);
                } else if w_ > 0.0 {
                    rs_cb_gt_hud_show_chain_message(rs_cb_gt_xstr(637));
                    rs_cb_gt_sound_play_2d(4, 1.0);
                }
                if (w_ == 0.0 || (w_ < 0.0 && w_ != -100.0) || (w_ > 0.0 && w_ != 100.0)) && is_default {
                    rs_cb_gt_character_cycle_default_chain(party_leader);
                }
                if w_ != 0.0 && w_ != -100.0 && w_ != 100.0 {
                    return;
                }
            }
        }
        if rs_cb_gt_chain_check_window(cur(), SKILL_NONE) == 0.0 {
            levelrender_draw_chain_marker = 1;
        }
    }

    /// 0x43cb60: the interact key's action (1 gold pile, 2 container object, 3 door, 4 level container).
    #[no_mangle]
    pub unsafe extern "C" fn rs_object_use_container() {
        count(C_OBJECT_USE_CONTAINER);
        match world_interact_kind {
            1 => {
                if mp_is_client() {
                    let mut req = ai_service_req { type_: 2, _unk04: rd::<i32>(world_hover_object, O_NET_HANDLE), _unk08: 0 };
                    rs_cb_gt_ai_service_request(&mut req);
                } else {
                    if mp_is_host() {
                        rs_cb_gt_mp_broadcast_container_gold(mp_local_id(), rd::<i32>(world_hover_object, O_HANDLE));
                    }
                    let o = world_hover_object;
                    let mut text = [0 as c_char; 128];
                    rs_cb_gt_sprintf_d(text.as_mut_ptr(), rs_cb_gt_xstr(223), rd::<i32>(o, IO_COUNT));
                    rs_cb_gt_hud_show_message(text.as_ptr());
                    rs_cb_gt_item_obj_pickup(o, 1);
                }
            }
            2 => container_click(world_hover_object),
            3 => rs_object_try_unlock_or_open(world_interact_object),
            4 => rs_container_examine(world_interact_object),
            _ => {}
        }
        world_interact_kind = 0;
    }

    /// 0x43cd50: monster_drop_loot's dropped item is tinted gold for 5 s.
    #[no_mangle]
    pub unsafe extern "C" fn rs_hud_set_timed_highlight(handle: i32) {
        count(C_HUD_SET_TIMED_HIGHLIGHT);
        if handle != -1 {
            gold_highlight_handle = handle;
            rs_cb_gt_timer_set_timeout(addr_of_mut!(gold_highlight_timer), 5000);
        }
    }
}
