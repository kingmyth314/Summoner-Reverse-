//! Round 10 of the parallel Rust port (2026-12-18), module render_scene: the scene
//! (game/unnamed_render_scene_0x481680.cpp, Sum.exe 0x481680-0x48743f). Not original code. The level frame: fog, the
//! layer visibility sets, building, sorting and drawing the three draw lists, the level-object fades, the lamp-glow
//! visibility, the overhead texts, detail_levels.tbl, the .vis file and the unit's eight console commands.
//! src/rust/notes/render_scene.md has the pre-port check, the ledger and the traps.
//!
//! Each export `rs_render_scene_<name>` behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD): a float expression of more than one operation
//! is evaluated in f64 and rounded at the store, the argument, the cast or the return; `(int)` is cvttsd2si (`cvtt`).
//! `vector3`'s operators round each component; `len_sq()` and `dot()` round their result.
//!
//! All data stays C++'s and is reached by its plain name. The records of other units are read through byte offsets (the
//! same numbers are static_asserts in src/decomp/include/engine/rust/render_scene_rust.h). The vfx records keep the
//! 32-bit layout: their pointer fields are 4 bytes, zero-extended. Every call out of the unit goes through the
//! extern "C" shims `render_scene_cb_*` of src/decomp/modern/rust_render_scene.cpp, except the C runtime's. Calls between
//! the unit's own functions are plain Rust calls, counted.
//!
//! Indexes are raw pointer arithmetic, as unbounded as the C++'s (no checked index, no panic): the per-layer tables
//! with level_current_layer -1 (the word before the table, the same one in every build: the data is the C++'s), the
//! draw lists past their caps, lobjs[c->ground_lobj].
//!
//! Settled (RUST_RENDER_SCENE or SETTLE_UNINIT in the C++): the screen position of a point behind the viewer, which
//! gr_project_vertex leaves unwritten on the stack, is 0, 0 here.

#![allow(non_upper_case_globals, non_snake_case, clippy::missing_safety_doc, clippy::too_many_arguments)]

/// The arithmetic worth a host test (no C++ data).
pub mod maths {
    use crate::glue::{cvtt, sqrt_f64};

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    /// vector3::len_sq: the sum in double, rounded at the return.
    #[inline(always)]
    pub fn len_sq(d: [f32; 3]) -> f32 {
        (w(d[0]) * w(d[0]) + w(d[1]) * w(d[1]) + w(d[2]) * w(d[2])) as f32
    }
    /// vector3::len.
    #[inline(always)]
    pub fn len(d: [f32; 3]) -> f32 {
        sqrt_f64(w(d[0]) * w(d[0]) + w(d[1]) * w(d[1]) + w(d[2]) * w(d[2])) as f32
    }
    /// vector3::dot.
    #[inline(always)]
    pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        (w(a[0]) * w(b[0]) + w(a[1]) * w(b[1]) + w(a[2]) * w(b[2])) as f32
    }
    #[inline(always)]
    pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    #[inline(always)]
    pub fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }
    /// vector3::rotate: the dot with each row (m: right, up, forward).
    #[inline(always)]
    pub fn rotate(v: [f32; 3], m: &[f32; 9]) -> [f32; 3] {
        [dot(v, [m[0], m[1], m[2]]), dot(v, [m[3], m[4], m[5]]), dot(v, [m[6], m[7], m[8]])]
    }
    /// vector3::unrotate / unrotated: the dot with each column.
    #[inline(always)]
    pub fn unrotate(v: [f32; 3], m: &[f32; 9]) -> [f32; 3] {
        [dot(v, [m[0], m[3], m[6]]), dot(v, [m[1], m[4], m[7]]), dot(v, [m[2], m[5], m[8]])]
    }
    /// The y*y + z*z pair first (levelrender_add_items, _add_containers, _add_lobj), unrounded.
    #[inline(always)]
    pub fn dist_sq_yz_x(d: [f32; 3]) -> f64 {
        w(d[0]) * w(d[0]) + (w(d[1]) * w(d[1]) + w(d[2]) * w(d[2]))
    }
    /// levelrender_fade_occluders: the alpha of a fade out (270 ms, 0xff to 0x80) and of a fade in.
    #[inline(always)]
    pub fn fade_out_alpha(t: i32) -> u8 {
        0xffi32.wrapping_sub(t.wrapping_mul(127) / 270) as u8
    }
    #[inline(always)]
    pub fn fade_in_alpha(t: i32) -> u8 {
        (t.wrapping_mul(127) / 270).wrapping_add(0x80) as u8
    }
    /// detail_apply_level_settings at fog quality 1: half the multiplier's distance from 1.
    #[inline(always)]
    pub fn half_multiplier(m: f32) -> f32 {
        ((w(m) - 1.0) * 0.5 + 1.0) as f32
    }
    /// levelrender_draw_float_text: the text's left edge, `sx - ((float)w * 0.5f + 4.0f) - clip_x`.
    #[inline(always)]
    pub fn text_left(sx: f32, text_w: i32, clip_x: i32) -> f32 {
        (w(sx) - (text_w as f32 as f64 * 0.5 + 4.0) - clip_x as f64) as f32
    }
    /// `(int)(t * 127.0f)`.
    #[inline(always)]
    pub fn text_alpha(t: f32) -> i32 {
        cvtt(w(t) * 127.0)
    }
    /// The character fog's alpha between the near and far distances (squared).
    #[inline(always)]
    pub fn char_fog_alpha(dist_sq: f32, near_sq: f32, far_sq: f32) -> i32 {
        cvtt((w(far_sq) - w(dist_sq)) / (w(far_sq) - w(near_sq)) * 255.0)
    }
    /// overhead_label_place: the slot (side, row) of a label at (x, y) and where it moves when that one is used.
    pub fn label_place(screen_w: i32, screen_h_full: i32, x: i32, y: i32, h: i32, used: impl Fn(i32, i32) -> bool) -> (i32, i32) {
        let screen_h = screen_h_full.wrapping_sub(120);
        let half = screen_w.wrapping_sub(20) / 2;
        let (s, dx) = if x < half { (0, half.wrapping_sub(x)) } else { (1, x.wrapping_sub(half)) };
        let third = screen_h / 3;
        let two = screen_h.wrapping_mul(2) / 3;
        let (r, dy) = if y < third {
            (if y > h { 0 } else { 1 }, third.wrapping_sub(y))
        } else if y < two {
            let d1 = y.wrapping_sub(third);
            (if d1 > h { 1 } else { 0 }, two.wrapping_sub(y).min(d1))
        } else {
            let dy = y.wrapping_sub(two);
            (if dy > h { 2 } else { 1 }, dy)
        };
        if !used(s, r) {
            return (s, r);
        }
        let up = (r - 1).max(0);
        let down = (r + 1).min(2);
        let other = (s - 1).abs();
        if dx < dy {
            if !used(other, r) {
                return (other, r);
            }
            if !used(s, up) {
                return (s, up);
            }
            if !used(s, down) {
                return (s, down);
            }
        } else {
            if !used(s, up) {
                return (s, up);
            }
            if !used(s, down) {
                return (s, down);
            }
            if !used(other, r) {
                return (other, r);
            }
        }
        if !used(other, up) {
            return (other, up);
        }
        if !used(other, down) {
            return (other, down);
        }
        ((other - 1).abs(), r)
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn len_sq_rounds_the_sum() {
        // the sum just below 900 rounds to 900: a strict compare with 900.0f must fail
        let d = [30.0f32, 0.0, 0.0];
        assert_eq!(len_sq(d), 900.0);
        assert_eq!(len([3.0, 4.0, 0.0]), 5.0);
    }
    #[test]
    fn rotations_are_transposes() {
        let m = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let v = [1.0, 2.0, 3.0];
        assert_eq!(unrotate(rotate(v, &m), &m), v);
        assert_eq!(rotate(v, &m), [2.0, -1.0, 3.0]);
    }
    #[test]
    fn fades() {
        assert_eq!(fade_out_alpha(0), 0xff);
        assert_eq!(fade_out_alpha(269), 0xff - 126);
        assert_eq!(fade_in_alpha(0), 0x80);
        assert_eq!(fade_in_alpha(269), 0x80 + 126);
    }
    #[test]
    fn fog_and_text() {
        assert_eq!(half_multiplier(2.0), 1.5);
        assert_eq!(char_fog_alpha(100.0, 100.0, 400.0), 255);
        assert_eq!(char_fog_alpha(400.0, 100.0, 400.0), 0);
        assert_eq!(char_fog_alpha(1.0, 4.0, 4.0), i32::MIN); // 3 / 0
        assert_eq!(text_alpha(2.0), 254);
        assert_eq!(text_left(100.0, 11, 10), 80.5);
    }
    #[test]
    fn labels() {
        // 640 x 480: half 310, thirds at 120 and 240
        assert_eq!(label_place(640, 480, 100, 130, 30, |_, _| false), (0, 0));
        assert_eq!(label_place(640, 480, 400, 170, 30, |_, _| false), (1, 1));
        assert_eq!(label_place(640, 480, 100, 100, 30, |s, r| (s, r) == (0, 0)), (0, 1));
        assert_eq!(label_place(640, 480, 309, 60, 30, |s, r| (s, r) == (0, 0)), (1, 0));
        assert_eq!(label_place(640, 480, 309, 60, 30, |_, _| true), (0, 0));
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::{self, w};
    use crate::glue::{cvtt, fabsf};
    use alloc::vec::Vec;
    use core::ffi::{c_char, c_int};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's fn_names follow it) ---------------------------------------------
    pub const C_CMD_LOD_DIST: usize = 0;
    pub const C_CMD_MAIN_LOD_DIST: usize = 1;
    pub const C_CMD_RENDER_LEVEL: usize = 2;
    pub const C_CMD_RENDER_CHARACTERS: usize = 3;
    pub const C_CMD_RENDER_EFFECTS: usize = 4;
    pub const C_CMD_SET_FOG: usize = 5;
    pub const C_CHARACTER_DRAW_OVERHEAD_BITMAP: usize = 6;
    pub const C_CHAR_FOG_SET: usize = 7;
    pub const C_CHAR_FOG_DISABLE: usize = 8;
    pub const C_CHAR_FOG_GET_FAR: usize = 9;
    pub const C_CMD_CULL_GROUND: usize = 10;
    pub const C_CMD_CULL_GROUND_TOO: usize = 11;
    pub const C_LEVELRENDER_FADE_OUT_START: usize = 12;
    pub const C_LEVELRENDER_FADE_RESET: usize = 13;
    pub const C_HOVER_TINT_ACTIVE: usize = 14;
    pub const C_HOVER_TINT_SET_OBJECT: usize = 15;
    pub const C_HOVER_TINT_SET_CHARACTER: usize = 16;
    pub const C_LEVEL_SET_CURRENT_LAYER: usize = 17;
    pub const C_LEVELRENDER_RENDER_SCENE: usize = 18;
    pub const C_LEVELRENDER_FOG_ENABLE: usize = 19;
    pub const C_LEVELRENDER_FADE_OCCLUDERS: usize = 20;
    pub const C_LEVELRENDER_FOG_DISABLE: usize = 21;
    pub const C_LEVELRENDER_SETUP_LEVEL_LIGHTS: usize = 22;
    pub const C_LEVELRENDER_BUILD_DRAW_LISTS: usize = 23;
    pub const C_LEVELRENDER_ADD_CHARACTER: usize = 24;
    pub const C_LEVELRENDER_ADD_BONE_ATTACHMENT: usize = 25;
    pub const C_LEVELRENDER_PUSH_ATTACHMENT: usize = 26;
    pub const C_LEVELRENDER_ADD_ITEMS: usize = 27;
    pub const C_LEVELRENDER_ADD_CONTAINERS: usize = 28;
    pub const C_LEVELRENDER_ADD_LOBJS: usize = 29;
    pub const C_LEVELRENDER_ADD_LOBJ: usize = 30;
    pub const C_LEVELRENDER_ADD_EFFECTS: usize = 31;
    pub const C_LEVELRENDER_EFFECT_APPLY_VIS: usize = 32;
    pub const C_LEVELRENDER_ADD_EFFECT_ENTRY: usize = 33;
    pub const C_LAMP_GLOWS_DRAW: usize = 34;
    pub const C_LAMP_GLOW_UPDATE_LOBJS: usize = 35;
    pub const C_LAMP_GLOW_UPDATE_EFFECTS: usize = 36;
    pub const C_LEVELRENDER_SORT_BACK_TO_FRONT: usize = 37;
    pub const C_LEVELRENDER_DRAW_HEALTH_BARS: usize = 38;
    pub const C_OVERHEAD_LABEL_SLOTS_EXPIRE: usize = 39;
    pub const C_LEVELRENDER_DRAW_SPEECH_TEXT: usize = 40;
    pub const C_OVERHEAD_LABEL_PLACE: usize = 41;
    pub const C_LEVELRENDER_DRAW_NAME_LABELS: usize = 42;
    pub const C_LEVELRENDER_DRAW_FLOAT_TEXT: usize = 43;
    pub const C_LEVELRENDER_DRAW_SPEAKER_ICONS: usize = 44;
    pub const C_LEVELRENDER_DRAW_LIST: usize = 45;
    pub const C_LEVELRENDER_RANK_LIGHT: usize = 46;
    pub const C_LEVELRENDER_LOBJ_COLLECT_PROJECTIONS: usize = 47;
    pub const C_LEVELRENDER_LEVEL_LOAD: usize = 48;
    pub const C_DETAIL_LEVELS_PARSE_TABLE: usize = 49;
    pub const C_LEVELRENDER_APPLY_LOBJ_DETAIL_FLAG: usize = 50;
    pub const C_LEVELRENDER_LEVEL_UNLOAD: usize = 51;
    pub const C_LEVELRENDER_CLEAR_DRAW_LISTS: usize = 52;
    pub const C_FOG_SET_DISTANCES: usize = 53;
    pub const C_FOG_SET_LEVEL_DEFAULT: usize = 54;
    pub const C_FOG_RESTORE_LEVEL_DEFAULT: usize = 55;
    pub const C_LEVELRENDER_GET_FLAG_22FB6F7: usize = 56;
    pub const C_FOG_GET_NEAR_CURRENT: usize = 57;
    pub const C_FOG_GET_FAR_CURRENT: usize = 58;
    pub const C_LEVEL_VIS_LOAD: usize = 59;
    pub const C_LEVEL_VIS_PARSE: usize = 60;
    pub const C_LEVEL_VIS_RESET: usize = 61;
    pub const C_FOG_SET_HIGH_CAMERA_DEFAULT: usize = 62;
    pub const C_FOG_SET_LOW_CAMERA_DEFAULT: usize = 63;
    pub const C_FOG_SET_COLOR: usize = 64;
    pub const C_FOG_SET_LAYER: usize = 65;
    pub const C_LEVEL_VIS_FORCE_BEGIN: usize = 66;
    pub const C_LEVEL_VIS_INVALIDATE: usize = 67;
    pub const C_LEVEL_VIS_FORCE_RESET: usize = 68;
    pub const C_LEVEL_VIS_FORCE_ADD: usize = 69;
    pub const C_LEVEL_VIS_FORCE_END: usize = 70;
    pub const C_FOG_LAYER_SET_SNOW: usize = 71;
    pub const C_FOG_LAYER_SNOW_ALLOWED: usize = 72;
    pub const C_FX_DRAW_FLAGGED_PARTICLES: usize = 73;
    pub const C_OVERHEAD_LABEL_SLOTS_CLEAR: usize = 74;
    pub const C_OPTIONS_APPLY_DETAIL: usize = 75;
    pub const C_DETAIL_APPLY_LEVEL_SETTINGS: usize = 76;
    pub const C_COUNT: usize = 77;
    rs_counters!(rs_render_scene_counters, RenderSceneCounters, C_COUNT);

    type P = *mut u8;
    type V3 = [f32; 3];
    type M3 = [f32; 9];

    macro_rules! fld {
        ($p:expr, $o:expr, $t:ty) => {
            *(($p as *mut u8).offset($o as isize) as *mut $t)
        };
    }
    macro_rules! cs {
        ($s:expr) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }
    /// A 4-byte pointer field (PTR32), zero-extended.
    #[inline(always)]
    unsafe fn p32(p: P, o: usize) -> P {
        fld!(p, o, u32) as usize as P
    }

    // ---- The records' offsets (64-bit; asserted in render_scene_rust.h) ----------------------------------------
    const OB_NEXT: usize = 0x8;
    const OB_TYPE: usize = 0x18;
    const OB_POS: usize = 0x1c;
    const OB_ORIENT: usize = 0x48;
    const OB_HANDLE: usize = 0x90;
    const OB_FLAGS: usize = 0x94;
    const OB_BOUND_RADIUS: usize = 0x98;
    const CH_NAME: usize = 0x308;
    const CH_INSTANCE: usize = 0x328;
    const CH_LIVE_NEXT: usize = 0x330;
    const CH_FLAGS: usize = 0x340;
    const CH_AI_FLAGS: usize = 0x348 + 0x58;
    const CH_HP: usize = 0x65c;
    const CH_GROUND_LOBJ: usize = 0x6ec;
    const CH_GROUND_FACE: usize = 0x6ee;
    const CH_CUTSCENE_OBJECT: usize = 0x744;
    const CH_HP_OVERFLOW: usize = 0x754;
    const CH_POS_MOD_TEXT: usize = 0x758;
    const CH_HP_TEXT_TIMER: usize = 0x75c;
    const CH_POS_MOD_TEXT_TIMER: usize = 0x760;
    const CH_FLOAT_TEXT: usize = 0x764;
    const CH_FLOAT_TEXT_RGB: usize = 0x775;
    const CH_FLOAT_TEXT_SCALE: usize = 0x778;
    const CH_INFO: usize = 0x788;
    const CH_PROP_TAG: usize = 0x790;
    const CH_NUM_ATTACHMENTS: usize = 0x798;
    const CH_ATTACHMENTS: usize = 0x79c; // { int slot, int item_type }
    const CH_EQUIPMENT: usize = 0x7c8;
    const CH_LIGHT_LEVEL: usize = 0x81c;
    const CF_DEAD: u32 = 0x80;
    const CF_SUMMON: u32 = 0x100;
    const IO_ITEM: usize = 0xa8;
    const IO_IN_CONTAINER: usize = 0xb8;
    const IO_GROUND_FACE: usize = 0xc0;
    const CT_ITEMS: usize = 0xa8;
    const CT_NUM_ITEMS: usize = 0x128;
    const CT_MESH_ITEM_TYPE: usize = 0x130;
    const II_TYPE: usize = 0x8;
    const IT_NAME: usize = 0x0;
    const IT_MESH: usize = 0x18;
    const IT_SIZE: usize = 0x148;
    const CI_VFX: usize = 0x18;
    const CI_SPECIES: usize = 0x20;
    const CI_PROP_TAG_BONES: usize = 0x200;
    const CI_FLAGS: usize = 0x300;
    const CI_ICON_HEIGHT: usize = 0x30c;
    const CI_ALT_TEXTURES: usize = 0x310;
    const CI_ALT_PARENT: usize = 0x320;
    const CIF_EDGED: u32 = 0x2;
    const CIF_NO_DRAW: u32 = 0x8000;
    const CIF_MULTI_SLOT: u32 = 0x10000;
    const CIN_UNKB4: usize = 0xcc;
    const VIM_CENTER: usize = 0x50;
    const VIM_RADIUS: usize = 0x5c;
    const L_SIZE: isize = 0x90;
    const L_MESH: usize = 0x8;
    const L_FLAGS: usize = 0x10;
    const L_POS: usize = 0x28;
    const L_ORIENT: usize = 0x34;
    const L_CENTRE: usize = 0x58;
    const L_BBOX_MIN: usize = 0x64;
    const L_BBOX_MAX: usize = 0x70;
    const G_VERTICES: usize = 0x10;
    const G_UNK30: usize = 0x4c;
    const LS_SIZE: isize = 0xc;
    const LS_SEETHRU: usize = 0x0;
    const LS_FLAGS: usize = 0x4;
    const LS_TIMER: usize = 0x8;
    const LRS_FADE_HIDDEN: u32 = 0x1;
    const LRS_FADE_MOVING: u32 = 0x2;
    const LRS_OCCLUDING: u32 = 0x4;
    const LRS_WAS_OCCLUDING: u32 = 0x8;
    const LRS_ALPHA_SHIFT: u32 = 4;
    const LRS_ALPHA_MASK: u32 = 0xff0;
    const LG_SIZE: isize = 4;
    const LG_GLOW: usize = 0x0;
    const LG_OCCLUDER: usize = 0x2;
    const E_SIZE: usize = 0x18;
    const E_TYPE: usize = 0x0;
    const E_LOBJ: usize = 0x2;
    const E_DEPTH: usize = 0x4;
    const E_DIST: usize = 0x8;
    const E_OBJECT: usize = 0x10;
    const EA_SIZE: usize = 0x60;
    const EA_CHARACTER: usize = 0x18;
    const EA_ITEM: usize = 0x20;
    const EA_LIGHT: usize = 0x28;
    const EA_POS: usize = 0x2c;
    const EA_ORIENT: usize = 0x38;
    const EF_SIZE: usize = 0x28;
    const EF_FX: usize = 0x18;
    const EF_REF: usize = 0x20;
    const LRE_CHARACTER: u8 = 0;
    const LRE_LOBJ: u8 = 1;
    const LRE_ATTACHMENT: u8 = 2;
    const LRE_EFFECT: u8 = 3;
    const LRE_ITEM: u8 = 4;
    const LRE_CONTAINER: u8 = 5;
    const D_CLOSED_POS: usize = 0xc;
    const D_OPEN_POS: usize = 0x28;
    const D_STATE: usize = 0x54;
    const FX_NEXT: usize = 0xa8;
    const FX_INSTANCE: usize = 0xb8;
    const FX_KIND: usize = 0xc0;
    const FX_OWNER: usize = 0xd0;
    const FX_TRAIL_BITMAP: usize = 0xd4;
    const FX_BITS: usize = 0xd8;
    const FX_TIMER: usize = 0xf8;
    const FX_RADIUS: usize = 0x100;
    const FX_START: usize = 0x104;
    const VI_ID_BITS: usize = 0x0;
    const VI_RENDER_ALPHA: usize = 0x4;
    const VI_UNK0C: usize = 0xc;
    const VI_NODES: usize = 0x18;
    const VI_EMITTERS: usize = 0x20;
    const VI_INSTS21C: usize = 0x24;
    const VI_POS: usize = 0x30;
    const VI_UNK3C: usize = 0x3c;
    const VB_NAME: usize = 0x0;
    const VB_NUM_NODES: usize = 0x4;
    const VB_NUM_EMITTERS: usize = 0x8;
    const VB_NUM_TAGS: usize = 0x10;
    const VB_NUM_DESC21C: usize = 0x16;
    const VB_NODE_DESCS: usize = 0x20;
    const VB_EMITTERS: usize = 0x28;
    const VB_DESCS21C: usize = 0x2c;
    const VB_TAGS: usize = 0x3c;
    const VB_POS: usize = 0x48;
    const VN_SIZE: usize = 0xa8;
    const VN_FLAGS: usize = 0x18; // the union's word; its low 16 bits are vis_flags
    const VN_POS: usize = 0x1c;
    const VN_GLOW_RADIUS: usize = 0x28;
    const VN_CULL_RADIUS: usize = 0x2c;
    const VD_SIZE: usize = 0x21c;
    const VD_VIS_FLAGS: usize = 0x6a;
    const VE_SIZE: usize = 0xe8;
    const VE_VIS_FLAGS: usize = 0x28;
    const VE_CENTRE: usize = 0x3c;
    const VE_RADIUS: usize = 0x48;
    const N98_GLOW: usize = 0x8c;
    const N98_NEXT: usize = 0x90;
    const N21_FLAGS: usize = 0x68;
    const N21_NEXT: usize = 0xe0;
    const NB0_NEXT: usize = 0xa8;
    const TG_SIZE: usize = 0x14;
    const TG_NAME: usize = 0x0;
    const TG_COUNT: usize = 0xc;
    const TG_REFS: usize = 0x10; // { int kind, PTR32 rec }
    const VS_SIZE: usize = 0x18;
    const VS_NAME: usize = 0x0;
    const VS_COUNT: usize = 0x8;
    const VS_INDICES: usize = 0x10;
    const PL_UNK18: usize = 0x28;
    const PL_UNK1C: usize = 0x2c;
    const LK_NEXT: usize = 0x0;
    const LK_FX: usize = 0x10;
    const LK_CHARACTER: usize = 0x20;
    const SP_SIZE: usize = 0x108;
    const SP_TEXT: usize = 0x0;
    const SP_SPEAKER: usize = 0x100;
    const MAX_CHARACTER_SPEECH: usize = 16;
    const AL_SIZE: usize = 0x98;
    const AL_TYPE: usize = 0x0;
    const AL_POS: usize = 0x14;
    const AL_WORLD_POS: usize = 0x20;
    const AL_R: usize = 0x2c;
    const AL_G: usize = 0x30;
    const AL_B: usize = 0x34;
    const AL_INTENSITY: usize = 0x38;
    const AL_HAS_RANGE: usize = 0x48;
    const AL_RANGE_NEAR: usize = 0x4c;
    const AL_RANGE_FAR: usize = 0x50;
    const AL_UNK55: usize = 0x55;
    const CAM_HIGH_SUPPRESSED: usize = 0x8;
    const CAM_HIGH_REQUESTED: usize = 0x9;
    const CAM_FLAGS: usize = 0xc;
    const CAM_VIEW_POS: usize = 0x288;
    const CAM_ELEVATION: usize = 0x198;
    const CS_FLAGS: usize = 0x8;
    const CFLAG_IMPORTANT: u16 = 0x8;
    const MP_OFFSET: usize = 0xc;
    const DL_SIZE: isize = 0x28;
    const DL_FOG_MULTIPLIER: usize = 0x20;
    const DL_UNLOCK_MEDIUM: usize = 0x24;
    const DL_UNLOCK_HIGH: usize = 0x25;
    const DL_SMALL_MESH_CULLING: usize = 0x26;
    const S3_FILENAME: usize = 0x20;
    const S3_NUM_LOBJS: usize = 0x38;
    const S3_LOBJS: usize = 0x40;
    const S3_NUM_VIS: usize = 0x88;
    const S3_VIS: usize = 0x90;
    const OPT_DETAIL_14: usize = 0x14;
    const OPT_DETAIL_18: usize = 0x18;
    const OPT_TEXTURE_QUALITY: usize = 0x1c;
    const OPT_LIGHTMAPS_OFF: usize = 0x20;
    const OPT_CFG_21: usize = 0x21;
    const OPT_DETAIL_24: usize = 0x24;
    const OPT_FOG_QUALITY: usize = 0x28;
    const OPT_ANTIALIAS: usize = 0x2c;
    const OPT_GAMMA: usize = 0x30;
    const OPT_CFG_34: usize = 0x34;
    const GRS_MAX_W: usize = 0x4;
    const GRS_MAX_H: usize = 0x8;
    const GRS_MODE: usize = 0xc;
    const GRS_OFFSET_Y: usize = 0x30;
    const GRS_CLIP_HEIGHT: usize = 0x38;
    const GRS_FOG_FAR: usize = 0x6c;
    const GRS_FOG_ALPHA_INV_RANGE: usize = 0x84;
    const GRS_FOG_VERTEX_NEAR: usize = 0x88;
    const GRS_FOG_VERTEX_FAR: usize = 0x8c;
    const GRS_TINT_ENABLED: usize = 0x90;
    const GRS_VSYNC: usize = 0xa0;

    const LEVEL_NUM_LAYERS: usize = 20;
    const LEVEL_MAX_VIS_SETS: u32 = 0x200;
    const LEVEL_MAX_FORCED_VIS: u32 = 16;
    const LEVELRENDER_POOL_SIZE: isize = 2 * 0xc800; // POOL64 (D27750)
    const MAX_FLOAT_TEXTS: i32 = 16;
    const MAX_LEVEL_LIGHTS: i32 = 24;
    const MAX_DETAIL_LEVELS: i32 = 41;
    const PATH_ANY: c_int = 9999999;
    const ARG_NONE: c_int = 0x01;
    const ARG_FLOAT: c_int = 0x10;
    const ARG_TRUE: c_int = 0x40;
    const ARG_FALSE: c_int = 0x80;
    const GF_CUTSCENE: u32 = 0x20;
    /// The flags that keep Gr_3d_zmult and the character LOD out of render_scene / draw_list (0x100 and cutscenes).
    const GF_120: u32 = 0x120;

    /// level_layer_vis_rec (0x18).
    #[repr(C)]
    pub struct LayerVis {
        count: i32,
        sets: *mut P,
        sets_high: *mut P,
    }
    const _: () = assert!(core::mem::size_of::<LayerVis>() == 0x18);
    /// gr_vertex (0x30): the fields the unit reads. The screen position starts at 0, 0 (the settle site).
    #[repr(C)]
    pub struct Vertex {
        pos: V3,
        sx: f32,
        sy: f32,
        rest: [u32; 7],
    }
    const _: () = assert!(core::mem::size_of::<Vertex>() == 0x30);
    impl Vertex {
        #[inline(always)]
        fn new() -> Vertex {
            Vertex { pos: [0.0; 3], sx: 0.0, sy: 0.0, rest: [0; 7] }
        }
    }
    /// gr_light_desc (0x28).
    #[repr(C)]
    pub struct LightDesc {
        unk00: i32,
        unk04: i32,
        unk08: i32,
        unk0c: f32,
        appearance: P,
        f14: f32,
        tint: [u8; 4],
        model_prefix: *const c_char,
    }
    const _: () = assert!(core::mem::size_of::<LightDesc>() == 0x28);
    impl LightDesc {
        /// The constructor (it only calls gr_light_desc::reset; the shim).
        #[inline(always)]
        unsafe fn new() -> LightDesc {
            let mut l = LightDesc {
                unk00: 0,
                unk04: 0,
                unk08: 0,
                unk0c: 0.0,
                appearance: null_mut(),
                f14: 0.0,
                tint: [0; 4],
                model_prefix: core::ptr::null(),
            };
            render_scene_cb_light_desc_reset(&mut l);
            l
        }
    }
    /// lobj_ray (0x4c).
    #[repr(C)]
    pub struct Ray {
        start: V3,
        dir: V3,
        unk18: f32,
        flags: i32,
        require_flags: u32,
        exclude_flags: u32,
        unk28: [i32; 2],
        min_radius: f32,
        local: [f32; 6],
    }
    const _: () = assert!(core::mem::size_of::<Ray>() == 0x4c);
    /// lobj_hit (0x2c).
    #[repr(C)]
    pub struct Hit {
        num_hits: i32,
        rest: [u32; 10],
    }
    const _: () = assert!(core::mem::size_of::<Hit>() == 0x2c);
    /// vfx_node_ref (8).
    #[repr(C)]
    pub struct NodeRef {
        index: i16,
        kind: u8,
        pad3: u8,
        inst: u32,
    }
    const _: () = assert!(core::mem::size_of::<NodeRef>() == 8);
    /// A TextFile local (0x58).
    #[repr(C, align(8))]
    pub struct TextFileBuf([u8; 0x58]);

    extern "C" {

        static render_scene_plant: i32;
        // The unit's data.
        static mut detail_level_entry_index: i32;
        static mut path_internal: i32;
        static mut levelrender_show_float_text: u8;
        static mut Render_level: u8;
        static mut Render_characters: u8;
        static mut Render_effects: u8;
        static mut fog_far_distance: f32;
        static mut fog_near_distance: f32;
        static mut fog_level_far_distance: f32;
        static mut fog_level_near_distance: f32;
        static mut level_current_layer: i32;
        static mut level_rendered_layer: i32;
        static mut levelrender_mark_far_living: u8;
        static mut Main_character_lod_dist: f32;
        static mut Character_lod_dist: f32;
        static mut levelrender_fade_alpha: i32;
        static mut Cull_ground_too: u8;
        static mut overhead_label_positions: [[V3; 3]; 2];
        static mut levelrender_eye_pos: V3;
        static mut levelrender_eye_orient: M3;
        static mut levelrender_22ea498: i32;
        static mut hover_tint_obj_r: f32;
        static mut hover_tint_obj_g: f32;
        static mut hover_tint_obj_b: f32;
        static mut hover_tint_obj: P;
        static mut hover_tint_char: P;
        static mut hover_tint_char_r: f32;
        static mut hover_tint_char_g: f32;
        static mut hover_tint_char_b: f32;
        static mut levelrender_fx_char: P;
        static mut levelrender_fx_char_tint_r: f32;
        static mut levelrender_fx_char_tint_g: f32;
        static mut levelrender_fx_char_tint_b: f32;
        static mut level_layer_vis_flags: [i32; LEVEL_NUM_LAYERS];
        static mut level_layer_fog_far: [f32; LEVEL_NUM_LAYERS];
        static mut level_layer_fog_near: [f32; LEVEL_NUM_LAYERS];
        static mut level_layer_fog_r: [u8; LEVEL_NUM_LAYERS];
        static mut level_layer_fog_g: [u8; LEVEL_NUM_LAYERS];
        static mut level_layer_fog_b: [u8; LEVEL_NUM_LAYERS];
        static mut level_layer_snow: [u8; LEVEL_NUM_LAYERS];
        static mut level_layer_vis: [LayerVis; LEVEL_NUM_LAYERS];
        static mut level_vis_force_list: [P; 16];
        static mut level_vis_force_count: i32;
        static mut level_vis_forced: u8;
        static mut level_vis_set_lists: [P; 0x200];
        static mut level_vis_set_records: [P; 0x200];
        static mut level_num_vis_sets: i32;
        static mut level_vis_dirty: u8;
        static mut level_vis_cache_key: [i32; 2];
        static mut levelrender_attach_list: [P; 1];
        static mut levelrender_sort_list: [P; 1];
        static mut levelrender_opaque_list: [P; 1];
        static mut levelrender_attach_count: i32;
        static mut levelrender_sort_count: i32;
        static mut levelrender_opaque_count: i32;
        static mut levelrender_entry_pool: [u8; LEVELRENDER_POOL_SIZE as usize];
        static mut levelrender_entry_pool_cursor: P;
        static mut levelrender_num_float_texts: i32;
        static mut levelrender_float_texts: [P; 16];
        static mut levelrender_hover_target: P;
        static mut levelrender_level_lights: [P; 24];
        static mut levelrender_level_light_handles: [i32; 24];
        static mut levelrender_num_level_lights: i32;
        static mut overhead_label_slot_used: [[u8; 3]; 2];
        static mut overhead_label_slot_owner: [[P; 3]; 2];
        static mut lamp_glows_pending: u8;
        static mut levelrender_lobj_states: P;
        static mut levelrender_lobj_glow_map: P;
        static mut levelrender_lobj_state_bytes: i32;
        static mut detail_levels: [[u8; 0x28]; 41];
        static mut num_detail_levels: i32;
        static mut levelrender_draw_chain_marker: u8;
        static mut fog_color_r: i32;
        static mut fog_color_g: i32;
        static mut fog_color_b: i32;
        static mut char_fog_near: f32;
        static mut char_fog_far: f32;
        static mut char_fog_near_sq: f32;
        static mut char_fog_far_sq: f32;
        static mut char_fog_enabled: u8;
        static mut fog_level_default_set: u8;
        static mut levelrender_22fb6f6: u8;
        static mut levelrender_flag_22fb6f7: u8;
        static mut fog_fading: u8;
        static mut fog_fade_amount: f32;
        static mut levelrender_no_lighting: u8;
        static mut Cull_ground: u8;
        static mut levelrender_fade_in: u8;
        static mut levelrender_layer_fog_applied: u8;

        // Other units' data.
        static mut game_flags: u32;
        static mut cur_character: P;
        static mut cur_level_index: i32;
        static mut reported_frametime: f32;
        static mut fps: f32;
        static mut Gr_3d_zmult: f32;
        static mut Gr_level_fog_multiplier: f32;
        static mut Small_mesh_threshold: f32;
        static mut Summoner_options: [u8; 1];
        static mut gr_screen: [u8; 1];
        static mut game_camera: [u8; 1];
        static mut level_s3d: [u8; 1];
        static mut level_vis_base: [u8; 1];
        static mut level_mempool: [u8; 1];
        static mut obj_active_list: [u8; 1];
        static mut living_list: [u8; 1];
        static mut fx_active_list: [u8; 1];
        static mut fx_char_link_used: [u8; 1];
        static mut fx_sky_list: [P; 1];
        static mut fx_num_sky: i32;
        static mut item_types: [u8; 1];
        static mut character_speech: [u8; 1];
        static mut world_hover_object: P;
        static mut camera_num_occluders: i32;
        static mut camera_occluders: [i32; 1];
        static mut cursoricon_chain_bm: i32;
        static mut cursoricon_incidental_bm: i32;
        static mut cursoricon_quest_bm: i32;
        static mut d3d_s3_depth: u8;
        static mut gr_byte_25d921d: u8;
        static mut levelrender_lights_dirty: u8;
        static mut levelrender_lights_initialized: u8;
        static mut levelrender_lights: [u8; 1];
        static mut levelrender_wave_vertices: [u8; 1];
        static mut calling_a_command_function: c_int;
        static mut doing_help_for_comand: c_int;
        static mut checking_status_for_command: c_int;
        static mut command_argument_float: f32;
        static mut arg_type: u32;
        static mut string_buffer: [c_char; 1];

        // The C runtime.
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
        fn strlen(s: *const c_char) -> usize;
        fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
        fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
        fn strncat(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;

        // The shims (modern/rust_render_scene.cpp).
        #[link_name = "rs_console_saves_process_command"] fn render_scene_cb_process_command(types: c_int);
        fn render_scene_cb_print(s: *const c_char);
        fn render_scene_cb_mp_state() -> c_int;
        fn render_scene_cb_cutscene_flags() -> u32;
        fn render_scene_cb_level_filename() -> *const c_char;
        #[link_name = "rs_level_load_game_is_paused"] fn render_scene_cb_game_is_paused() -> bool;
        fn render_scene_cb_conversation_idle() -> bool;
        fn render_scene_cb_has_speaker(name: *const c_char) -> bool;
        fn render_scene_cb_find_speaker(name: *const c_char) -> P;
        fn render_scene_cb_camera_set_mode(mode: c_int);
        #[link_name = "rs_living_from_handle"] fn render_scene_cb_living_from_handle(h: c_int) -> P;
        #[link_name = "rs_obj_is_dead_type"] fn render_scene_cb_char_dead_type(c: P) -> bool;
        #[link_name = "rs_char_motion_get_move_fade_alpha"] fn render_scene_cb_char_fade_alpha(c: P) -> u8;
        #[link_name = "rs_char_motion_shown_height"] fn render_scene_cb_char_shown_height(c: P) -> f32;
        fn render_scene_cb_char_model_prefix(c: P) -> *const c_char;
        #[link_name = "rs_character_wearing_servant_disguise"] fn render_scene_cb_char_servant_disguise(c: P) -> bool;
        #[link_name = "rs_item_obj_is_in_view"] fn render_scene_cb_item_in_view(o: P) -> bool;
        #[link_name = "rs_container_is_in_view"] fn render_scene_cb_container_in_view(o: P) -> bool;
        fn render_scene_cb_inst_mesh_tag(inst: P, name: *const c_char) -> c_int;
        #[link_name = "rs_characterinfo_charinfo_get_multi_appearance"] fn render_scene_cb_multi_appearance(info: P) -> P;
        #[link_name = "rs_mem_time_gt_SetTimeout"] fn render_scene_cb_timer_set(t: *mut i32, ms: c_int);
        #[link_name = "rs_effect_mem_effect_get_base"] fn render_scene_cb_effect_base(id: c_int) -> P;
        #[link_name = "rs_vfx_setup_render_state"] fn render_scene_cb_vfx_setup_state(alpha: *mut u8, vi: P);
        #[link_name = "rs_vfx_render_state_reset"] fn render_scene_cb_vfx_reset_state();
        #[link_name = "rs_vfx_render_node"] fn render_scene_cb_vfx_render_node(vi: P, r: *mut NodeRef, pos: *const V3, orient: *const M3);
        #[link_name = "rs_engine_misc_vif_record_get_bounds"] fn render_scene_cb_vif_bounds(rec: P, centre: *mut V3, radius: *mut f32);
        fn render_scene_cb_vif_update(em: P, rec: P, pos: *const V3, orient: *const M3, unk0c: c_int);
        #[link_name = "rs_engine_misc_vif_draw_particles"] fn render_scene_cb_vif_draw(em: P, rec: P);
        #[link_name = "rs_goals_doors_door_from_lobj"] fn render_scene_cb_door_from_lobj(l: P) -> P;
        fn render_scene_cb_raycast(lobj: c_int, ray: *mut Ray, hit: *mut Hit);
        #[link_name = "rs_goals_doors_level_vis_record_find"] fn render_scene_cb_vis_record_find(name: *const c_char) -> P;
        #[link_name = "rs_scene_effects_lamp_glow_set"] fn render_scene_cb_glow_set(g: c_int, pos: *const V3, radius: f32);
        #[link_name = "rs_scene_effects_lamp_glow_draw"] fn render_scene_cb_glow_draw(g: c_int);
        #[link_name = "rs_scene_effects_lamp_glow_fade_out"] fn render_scene_cb_glow_fade_out(g: c_int, t: f32);
        #[link_name = "rs_scene_effects_lamp_glow_fade_in"] fn render_scene_cb_glow_fade_in(g: c_int, t: f32);
        #[link_name = "rs_scene_effects_lamp_glow_forget"] fn render_scene_cb_glow_forget();
        #[link_name = "rs_fx_level_light_get"] fn render_scene_cb_level_light_get(i: c_int) -> P;
        fn render_scene_cb_light_create_point(pos: *const V3, near: f32, far: f32, intensity: f32, r: f32, g: f32, b: f32) -> c_int;
        #[link_name = "rs_lights_delete"] fn render_scene_cb_light_delete(h: c_int);
        #[link_name = "rs_levelrender_level_lights_setup"] fn render_scene_cb_level_lights_setup();
        #[link_name = "rs_lights_set_detail_flag"] fn render_scene_cb_lights_detail(on: bool);
        #[link_name = "rs_lights_set_dynamic_enabled"] fn render_scene_cb_lights_dynamic(on: bool);
        #[link_name = "rs_lights_set_max_per_object"] fn render_scene_cb_lights_max(n: c_int);
        fn render_scene_cb_shadows_draw_characters(count: c_int, list: *mut P);
        #[link_name = "rs_scene_effects_shadows_render"] fn render_scene_cb_shadows_render();
        fn render_scene_cb_shadow_collect(l: P, recs: *mut P, count: *mut c_int);
        #[link_name = "rs_scene_effects_decals_collect_for_lobj"] fn render_scene_cb_decals_collect(l: P, recs: *mut P, count: *mut c_int) -> c_int;
        #[link_name = "rs_scene_effects_lobj_project_records"] fn render_scene_cb_project_records(lobj: c_int, recs: *mut P, count: c_int);
        #[link_name = "rs_scene_effects_decals_draw_for_lobj"] fn render_scene_cb_decals_draw(lobj: c_int, verts: P);
        #[link_name = "rs_scene_effects_decals_recycle_unused"] fn render_scene_cb_decals_recycle();
        #[link_name = "rs_scene_effects_decals_reset"] fn render_scene_cb_decals_reset();
        #[link_name = "rs_scene_effects_lobj_face_marks_init"] fn render_scene_cb_face_marks_init();
        #[link_name = "rs_scene_effects_lobj_face_marks_clear"] fn render_scene_cb_face_marks_clear();
        #[link_name = "rs_scene_effects_snow_render"] fn render_scene_cb_snow_render();
        fn render_scene_cb_draw_lobj(mode: c_int, l: P, alpha: c_int, n: u32, lights: *mut P);
        #[link_name = "rs_levelrender_create_vertex_buffer"] fn render_scene_cb_create_vertex_buffer();
        #[link_name = "rs_levelrender_free_d3d_vertex_buffer"] fn render_scene_cb_free_vertex_buffer();
        fn render_scene_cb_mempool_level(on: bool);
        fn render_scene_cb_new_lobj_states(n: c_int) -> P;
        fn render_scene_cb_new_lobj_glows(n: c_int) -> P;
        fn render_scene_cb_tf_ctor(tf: *mut TextFileBuf);
        fn render_scene_cb_tf_dtor(tf: *mut TextFileBuf);
        fn render_scene_cb_tf_string(tf: P, out: *mut c_char, size: c_int);
        #[link_name = "rs_bitmaps_get_dimensions"] fn render_scene_cb_bm_dimensions(bm: c_int, w: *mut c_int, h: *mut c_int);
        #[link_name = "rs_bitmaps_set_reduce_textures"] fn render_scene_cb_bm_reduce(on: bool);
        fn render_scene_cb_gr_rotate_vertex(v: *mut Vertex, p: *const V3);
        fn render_scene_cb_gr_project_vertex(v: *mut Vertex);
        #[link_name = "rs_gr3d_get_view_fov"] fn render_scene_cb_gr_get_view_fov(h: *mut f32, v: *mut f32);
        #[link_name = "rs_gr2d_get_clip"] fn render_scene_cb_gr_get_clip(x: *mut c_int, y: *mut c_int, w: *mut c_int, h: *mut c_int);
        #[link_name = "rs_gr2d_reset_clip"] fn render_scene_cb_gr_reset_clip();
        #[link_name = "rs_gr2d_screen_width"] fn render_scene_cb_gr_screen_width() -> c_int;
        #[link_name = "rs_gr2d_screen_height"] fn render_scene_cb_gr_screen_height() -> c_int;
        #[link_name = "rs_gr2d_set_color"] fn render_scene_cb_gr_set_color(r: c_int, g: c_int, b: c_int, a: c_int);
        fn render_scene_cb_gr_set_tint(on: bool, r: f32, g: f32, b: f32);
        fn render_scene_cb_gr_set_fog(on: bool, r: c_int, g: c_int, b: c_int, near: f32, far: f32);
        #[link_name = "rs_gr3d_set_far_clip"] fn render_scene_cb_gr_set_far_clip(d: f32);
        #[link_name = "rs_gr3d_scale_by_far_clip"] fn render_scene_cb_gr_scale_by_far_clip(d: f32) -> f32;
        fn render_scene_cb_gr_bitmap(bm: c_int, x: c_int, y: c_int);
        fn render_scene_cb_gr_rect(x: c_int, y: c_int, w: c_int, h: c_int);
        fn render_scene_cb_gr_string(x: c_int, y: c_int, s: *const c_char);
        fn render_scene_cb_gr_string_size(w: *mut c_int, h: *mut c_int, s: *const c_char);
        fn render_scene_cb_gr_set_texture(bm: c_int);
        fn render_scene_cb_gr_line_quad_3d(a: *const V3, b: *const V3, width: f32);
        #[link_name = "rs_gr3d_stop_instance"] fn render_scene_cb_gr_stop_instance();
        fn render_scene_cb_gr_zbuffer_clear();
        #[link_name = "rs_gr3d_buf_flush"] fn render_scene_cb_gr_poly_flush();
        fn render_scene_cb_gr_set_antialias(on: bool);
        #[link_name = "rs_gr2d_set_gamma"] fn render_scene_cb_gr_set_gamma(g: f32);
    }
    #[inline(always)]
    unsafe fn render_scene_cb_cutscene_script_table() -> *const c_char { crate::game_misc::cutscene::rs_game_misc_cutscene_script_table().cast_const().cast() }
    #[inline(always)]
    unsafe fn render_scene_cb_player_from_handle(h: c_int) -> P { crate::player::rs_player_from_handle(h).cast() }
    #[inline(always)]
    unsafe fn render_scene_cb_char_in_view(c: P, scale: f32) -> bool { crate::char_motion::rs_char_motion_is_in_view(c.cast(), scale) }
    #[inline(always)]
    unsafe fn render_scene_cb_char_team(c: P) -> c_int { crate::char_records::game::rs_char_records_get_team(c.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_char_max_stat(c: P, stat: c_int) -> c_int { crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), stat) }
    #[inline(always)]
    unsafe fn render_scene_cb_char_display_name(c: P, out: *mut c_char) { crate::char_records::game::rs_char_records_display_name(c.cast(), out) }
    #[inline(always)]
    unsafe fn render_scene_cb_inst_bounding_sphere(inst: P, centre: *mut V3, radius: *mut f32) { crate::character_instance::rs_ci_get_bounding_sphere(inst.cast(), centre.cast(), radius) }
    #[inline(always)]
    unsafe fn render_scene_cb_inst_bone_world(inst: P, bone: c_int, o: *mut M3, p: *mut V3, out_o: *mut M3, out_p: *mut V3) { crate::character_instance::rs_ci_get_bone_world_transform(inst.cast(), bone, o.cast(), p.cast(), out_o.cast(), out_p.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_inst_bone(inst: P, pos: *mut V3, orient: *mut M3, bone: c_int) { crate::character_instance::rs_ci_get_bone_transform(inst.cast(), pos.cast(), orient.cast(), bone) }
    #[inline(always)]
    unsafe fn render_scene_cb_inst_render(inst: P, pos: *mut V3, orient: *mut M3, light: *mut LightDesc) { crate::lights::rs_lights_ci_render(inst, pos.cast(), orient.cast(), light.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_light_desc_reset(l: *mut LightDesc) { crate::gr3d::rs_gr3d_light_desc_reset(l.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_ca_set_mesh(mesh: P) { crate::ca_mesh::rs_ca_mesh_set_mesh(mesh.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_ca_render_mesh(pos: *mut V3, orient: *mut M3, light: *mut LightDesc) { crate::ca_mesh::rs_ca_mesh_render_mesh(pos.cast(), orient.cast(), light.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_timer_elapsed_ms(t: *mut i32) -> c_int { crate::mem_time::rs_mem_time_gt_GetElapsedTime(t.cast_const()) }
    #[inline(always)]
    unsafe fn render_scene_cb_timer_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const()) }
    #[inline(always)]
    unsafe fn render_scene_cb_glow_add(pos: *const V3, radius: f32) -> c_int { crate::scene_effects::snow::rs_scene_effects_lamp_glow_add(pos.cast(), radius) }
    #[inline(always)]
    unsafe fn render_scene_cb_strip_ext(out: *mut c_char, name: *const c_char) { crate::vfile::rs_vfile_file_strip_ext(out.cast(), name.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_tf_open(tf: *mut TextFileBuf, name: *const c_char, path: c_int) -> c_int { crate::file_objects::rs_file_objects_TextFile_Open(tf.cast(), name, path) }
    #[inline(always)]
    unsafe fn render_scene_cb_tf_close(tf: *mut TextFileBuf) { crate::parse_strings::rs_parse_strings_Close(tf.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_tf_accept(tf: P, s: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_Accept(tf.cast(), s) }
    #[inline(always)]
    unsafe fn render_scene_cb_tf_peek(tf: P, s: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_Peek(tf.cast(), s) }
    #[inline(always)]
    unsafe fn render_scene_cb_tf_expect(tf: P, s: *const c_char) { crate::parse_strings::rs_parse_strings_Expect(tf.cast(), s) }
    #[inline(always)]
    unsafe fn render_scene_cb_tf_float(tf: P) -> f32 { crate::parse_strings::rs_parse_strings_ParseFloat(tf.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_gr_cull_sphere(p: *const V3, r: f32, ignore_far: bool) -> bool { crate::gr3d::rs_gr3d_cull_sphere(p.cast(), r, ignore_far) }
    #[inline(always)]
    unsafe fn render_scene_cb_gr_cull_box(a: *mut V3, b: *mut V3) -> bool { crate::gr3d::rs_gr3d_cull_bounding_box(a.cast_const().cast(), b.cast_const().cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_gr_get_eye(p: *mut V3, o: *mut M3) { crate::gr3d::rs_gr3d_get_eye(p.cast(), o.cast()) }
    #[inline(always)]
    unsafe fn render_scene_cb_gr_start_instance(p: *const V3, o: *const M3, lighting: c_int) { crate::gr3d::rs_gr3d_start_instance(p.cast(), o.cast(), lighting) }
    use crate::glue::cfmt::{atoi, sprintf};

    // ---- Small accessors -----------------------------------------------------------------------------------------
    #[inline(always)]
    unsafe fn opt_i(o: usize) -> i32 {
        fld!(addr_of_mut!(Summoner_options), o, i32)
    }
    #[inline(always)]
    unsafe fn opt_b(o: usize) -> bool {
        fld!(addr_of_mut!(Summoner_options), o, u8) != 0
    }
    #[inline(always)]
    unsafe fn grs_i(o: usize) -> i32 {
        fld!(addr_of_mut!(gr_screen), o, i32)
    }
    #[inline(always)]
    unsafe fn num_lobjs() -> i32 {
        fld!(addr_of_mut!(level_s3d), S3_NUM_LOBJS, i32)
    }
    #[inline(always)]
    unsafe fn lobjs() -> P {
        fld!(addr_of_mut!(level_s3d), S3_LOBJS, P)
    }
    #[inline(always)]
    unsafe fn lobj_at(i: i32) -> P {
        lobjs().wrapping_offset(i as isize * L_SIZE)
    }
    #[inline(always)]
    unsafe fn lobj_state(i: i32) -> P {
        levelrender_lobj_states.wrapping_offset(i as isize * LS_SIZE)
    }
    #[inline(always)]
    unsafe fn glow_ref(i: i32) -> P {
        levelrender_lobj_glow_map.wrapping_offset(i as isize * LG_SIZE)
    }
    /// Element i of a C array, with no bound, as the C++.
    macro_rules! elem {
        ($a:ident, $i:expr, $t:ty) => {
            *(addr_of_mut!($a) as *mut $t).wrapping_offset($i as isize)
        };
    }
    #[inline(always)]
    unsafe fn slot_used(side: i32, row: i32) -> *mut u8 {
        (addr_of_mut!(overhead_label_slot_used) as *mut u8).wrapping_offset(side as isize * 3 + row as isize)
    }
    #[inline(always)]
    unsafe fn slot_owner(side: i32, row: i32) -> *mut P {
        (addr_of_mut!(overhead_label_slot_owner) as *mut P).wrapping_offset(side as isize * 3 + row as isize)
    }
    #[inline(always)]
    unsafe fn slot_position(side: i32, row: i32) -> *mut V3 {
        (addr_of_mut!(overhead_label_positions) as *mut V3).wrapping_offset(side as isize * 3 + row as isize)
    }
    #[inline(always)]
    unsafe fn eye_delta(p: V3) -> V3 {
        maths::sub(p, levelrender_eye_pos)
    }
    #[inline(always)]
    unsafe fn eye_fvec() -> V3 {
        let m = addr_of!(levelrender_eye_orient) as *const f32;
        [*m.add(6), *m.add(7), *m.add(8)]
    }
    /// (c->pos - cur_character->pos).len_sq()
    #[inline(always)]
    unsafe fn char_dist_sq(c: P) -> f32 {
        maths::len_sq(maths::sub(fld!(c, OB_POS, V3), fld!(cur_character, OB_POS, V3)))
    }
    /// distance_squared(&cur_character->pos, &c->pos)
    #[inline(always)]
    unsafe fn cur_dist_sq(c: P) -> f32 {
        maths::len_sq(maths::sub(fld!(cur_character, OB_POS, V3), fld!(c, OB_POS, V3)))
    }
    /// fabsf(cur_character->pos.y - c->pos.y)
    #[inline(always)]
    unsafe fn cur_height(c: P) -> f32 {
        fabsf(fld!(cur_character, OB_POS + 4, f32) - fld!(c, OB_POS + 4, f32))
    }
    /// LEVELRENDER_ALLOC: the cursor moves on even when the pool is full.
    #[inline(always)]
    unsafe fn alloc(size: usize) -> Option<P> {
        let e = levelrender_entry_pool_cursor;
        levelrender_entry_pool_cursor = e.wrapping_add(size);
        let used = levelrender_entry_pool_cursor as isize - addr_of!(levelrender_entry_pool) as isize;
        if used <= LEVELRENDER_POOL_SIZE {
            Some(e)
        } else {
            None
        }
    }
    #[inline(always)]
    unsafe fn push_attach(e: P) {
        elem!(levelrender_attach_list, levelrender_attach_count, P) = e;
        levelrender_attach_count += 1;
    }
    #[inline(always)]
    unsafe fn push_sort(e: P) {
        elem!(levelrender_sort_list, levelrender_sort_count, P) = e;
        levelrender_sort_count += 1;
    }
    #[inline(always)]
    unsafe fn push_opaque(e: P) {
        elem!(levelrender_opaque_list, levelrender_opaque_count, P) = e;
        levelrender_opaque_count += 1;
    }
    #[inline(always)]
    unsafe fn set_white() {
        render_scene_cb_gr_set_color(0xff, 0xff, 0xff, 0xff);
    }
    #[inline(always)]
    unsafe fn tint_off() {
        render_scene_cb_gr_set_tint(false, 0.0, 0.0, 0.0);
    }
    /// gr_rotate_vertex, then gr_project_vertex.
    #[inline(always)]
    unsafe fn project(v: &mut Vertex, p: &V3) {
        render_scene_cb_gr_rotate_vertex(v, p);
        render_scene_cb_gr_project_vertex(v);
    }
    /// gr_get_clip's x (the only value the unit uses).
    #[inline(always)]
    unsafe fn clip_x() -> i32 {
        let (mut x, mut y, mut cw, mut ch) = (0, 0, 0, 0);
        render_scene_cb_gr_get_clip(&mut x, &mut y, &mut cw, &mut ch);
        x
    }

    // ---- The console commands ------------------------------------------------------------------------------------
    unsafe fn print_buffer() {
        render_scene_cb_print(addr_of!(string_buffer) as *const c_char);
    }
    unsafe fn float_command(var: *mut f32, name: *const c_char, label: *const c_char) {
        let buf = addr_of_mut!(string_buffer) as *mut c_char;
        if calling_a_command_function != 0 {
            render_scene_cb_process_command(ARG_FLOAT); console_stop!();
            *var = command_argument_float;
        }
        if doing_help_for_comand != 0 {
            sprintf!(buf, cs!("Usage: %s [float]\nSets %s to the specified value.\n"), name, label);
            print_buffer();
        }
        if checking_status_for_command != 0 {
            sprintf!(buf, cs!("%s is %f\n"), name, *var as f64);
            print_buffer();
        }
    }
    unsafe fn bool_command(var: *mut u8, name: *const c_char, label: *const c_char) {
        let buf = addr_of_mut!(string_buffer) as *mut c_char;
        if calling_a_command_function != 0 {
            render_scene_cb_process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); console_stop!();
            if arg_type & ARG_TRUE as u32 != 0 {
                *var = 1;
            } else if arg_type & ARG_FALSE as u32 != 0 {
                *var = 0;
            } else if arg_type & ARG_NONE as u32 != 0 {
                *var ^= 1;
            }
        }
        if doing_help_for_comand != 0 {
            sprintf!(buf, cs!("Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n"), name, label);
            print_buffer();
        }
        if checking_status_for_command != 0 {
            sprintf!(buf, cs!("%s is %s\n"), name, if *var != 0 { cs!("TRUE") } else { cs!("FALSE") });
            print_buffer();
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_lod_dist() {
        count(C_CMD_LOD_DIST);
        float_command(addr_of_mut!(Character_lod_dist), cs!("lod_dist"), cs!("Character_lod_dist"));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_main_lod_dist() {
        count(C_CMD_MAIN_LOD_DIST);
        float_command(addr_of_mut!(Main_character_lod_dist), cs!("main_lod_dist"), cs!("Main_character_lod_dist"));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_render_level() {
        count(C_CMD_RENDER_LEVEL);
        bool_command(addr_of_mut!(Render_level), cs!("render_level"), cs!("Render_level"));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_render_characters() {
        count(C_CMD_RENDER_CHARACTERS);
        bool_command(addr_of_mut!(Render_characters), cs!("render_characters"), cs!("Render_characters"));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_render_effects() {
        count(C_CMD_RENDER_EFFECTS);
        bool_command(addr_of_mut!(Render_effects), cs!("render_effects"), cs!("Render_effects"));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_set_fog() {
        count(C_CMD_SET_FOG);
        if calling_a_command_function != 0 {
            render_scene_cb_process_command(ARG_FLOAT); console_stop!();
            let far = command_argument_float;
            render_scene_cb_process_command(ARG_FLOAT | ARG_NONE); console_stop!();
            let near = if arg_type & ARG_FLOAT as u32 != 0 {
                command_argument_float
            } else if 1.0 > w(far) - 10.0 {
                1.0
            } else {
                far - 10.0
            };
            rs_render_scene_fog_set_distances(near, far);
        }
        if checking_status_for_command != 0 {
            sprintf!(
                addr_of_mut!(string_buffer) as *mut c_char,
                cs!("Fog is currently at far: %.3f meters and near: %.3f meters.\n"),
                fog_far_distance as f64,
                fog_near_distance as f64,
            );
            print_buffer();
        }
        if doing_help_for_comand != 0 {
            render_scene_cb_print(cs!("Usage: set_fog <far distance> <near distance>-- where distance is in meters.  <0.0f = no fog.\nnear distance is optional."));
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_Cull_ground() {
        count(C_CMD_CULL_GROUND);
        bool_command(addr_of_mut!(Cull_ground), cs!("Cull_ground"), cs!("Cull_ground"));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_cmd_Cull_ground_too() {
        count(C_CMD_CULL_GROUND_TOO);
        bool_command(addr_of_mut!(Cull_ground_too), cs!("Cull_ground_too"), cs!("Cull_ground_too"));
    }

    // ---- The overhead bitmap, the character fog, the fade, the hover tints -----------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_character_draw_overhead_bitmap(c: P, bm: c_int) {
        count(C_CHARACTER_DRAW_OVERHEAD_BITMAP);
        if fld!(c, OB_TYPE, i32) == 7
            || _stricmp(c.add(CH_NAME) as *const c_char, cs!("Ulsadana")) == 0
            || (cur_height(c) <= 4.0 && cur_dist_sq(c) <= 2500.0 && fld!(c, OB_FLAGS, u32) & 2 != 0)
        {
            let mut tag = render_scene_cb_inst_mesh_tag(fld!(c, CH_INSTANCE, P), cs!("BDBN-Head"));
            if tag < 0 {
                tag = render_scene_cb_inst_mesh_tag(fld!(c, CH_INSTANCE, P), cs!("Head"));
            }
            let mut pos: V3 = [0.0; 3];
            if tag >= 0 {
                let mut orient: M3 = [0.0; 9];
                render_scene_cb_inst_bone(fld!(c, CH_INSTANCE, P), &mut pos, &mut orient, tag);
                pos = maths::rotate(pos, &fld!(c, OB_ORIENT, M3));
                pos = maths::add(pos, fld!(c, OB_POS, V3));
                pos[1] = (w(pos[1]) + w(0.1f32)) as f32;
            } else {
                pos = fld!(c, OB_POS, V3);
                pos[1] += fld!(fld!(c, CH_INFO, P), CI_ICON_HEIGHT, f32);
            }
            let mut v = Vertex::new();
            project(&mut v, &pos);
            let cx = clip_x();
            v.sx = (w(v.sx) - cx as f64) as f32;
            let (mut bw, mut bh) = (0, 0);
            render_scene_cb_bm_dimensions(bm, &mut bw, &mut bh);
            render_scene_cb_gr_bitmap(
                bm,
                cvtt(w(v.sx)).wrapping_sub(bw / 2),
                cvtt(w(v.sy)).wrapping_sub(bh / 2).wrapping_sub(25),
            );
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_char_fog_set(near: f32, far: f32) {
        count(C_CHAR_FOG_SET);
        char_fog_enabled = 1;
        char_fog_near = near;
        char_fog_far = far;
        char_fog_near_sq = near * near;
        char_fog_far_sq = far * far;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_char_fog_disable() {
        count(C_CHAR_FOG_DISABLE);
        char_fog_enabled = 0;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_char_fog_get_far() -> f32 {
        count(C_CHAR_FOG_GET_FAR);
        if char_fog_enabled != 0 {
            char_fog_far
        } else {
            0.0
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_fade_out_start() {
        count(C_LEVELRENDER_FADE_OUT_START);
        if levelrender_fade_alpha >= 0xfe {
            levelrender_fade_alpha = 0xfe;
        }
        levelrender_fade_in = 0;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_fade_reset() {
        count(C_LEVELRENDER_FADE_RESET);
        levelrender_fade_alpha = 0xff;
        levelrender_fade_in = 1;
        Cull_ground = 0;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_hover_tint_active() -> bool {
        count(C_HOVER_TINT_ACTIVE);
        !hover_tint_obj.is_null() || !hover_tint_char.is_null()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_hover_tint_set_object(o: P, r: f32, g: f32, b: f32) {
        count(C_HOVER_TINT_SET_OBJECT);
        hover_tint_obj = o;
        hover_tint_obj_r = r;
        hover_tint_obj_g = g;
        hover_tint_obj_b = b;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_hover_tint_set_character(l: P, r: f32, g: f32, b: f32) {
        count(C_HOVER_TINT_SET_CHARACTER);
        hover_tint_char = l;
        hover_tint_char_r = r;
        hover_tint_char_g = g;
        hover_tint_char_b = b;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_set_current_layer(layer: c_int) {
        count(C_LEVEL_SET_CURRENT_LAYER);
        level_current_layer = layer;
        if layer != level_rendered_layer {
            levelrender_layer_fog_applied = 0;
        } else if levelrender_layer_fog_applied != 0 {
            return;
        }
        let f = fld!(addr_of_mut!(game_camera), CAM_FLAGS, u32);
        if f & 1 == 0 || (f >> 3) & 1 != 0 {
            return;
        }
        match elem!(level_layer_vis_flags, layer, i32) {
            0 => render_scene_cb_camera_set_mode(4),
            1 => render_scene_cb_camera_set_mode(3),
            _ => {}
        }
        if elem!(level_layer_fog_near, layer, f32) > 0.0 {
            fog_near_distance = elem!(level_layer_fog_near, layer, f32);
            fog_far_distance = elem!(level_layer_fog_far, layer, f32);
            rs_render_scene_fog_set_color(
                elem!(level_layer_fog_r, layer, u8) as i32,
                elem!(level_layer_fog_g, layer, u8) as i32,
                elem!(level_layer_fog_b, layer, u8) as i32,
            );
        } else if fld!(addr_of_mut!(game_camera), CAM_ELEVATION, f32) < 4.0 {
            rs_render_scene_fog_set_low_camera_default();
        } else {
            rs_render_scene_fog_set_high_camera_default();
        }
        levelrender_layer_fog_applied = 1;
    }

    // ---- The frame -----------------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_render_scene() {
        count(C_LEVELRENDER_RENDER_SCENE);
        lamp_glows_pending = 0;
        if game_flags & GF_120 == 0 {
            Gr_3d_zmult = 1.0;
        }
        let sets: *mut P;
        let mut n_sets: i32;
        if level_vis_forced != 0 {
            n_sets = level_vis_force_count;
            sets = addr_of_mut!(level_vis_force_list) as *mut P;
        } else if level_current_layer >= 0 && level_current_layer < LEVEL_NUM_LAYERS as i32 {
            let r = (addr_of_mut!(level_layer_vis) as *mut LayerVis).offset(level_current_layer as isize);
            sets = if opt_i(OPT_FOG_QUALITY) == 0 { (*r).sets } else { (*r).sets_high };
            n_sets = (*r).count;
            if sets.is_null() {
                n_sets = 0;
            }
        } else {
            sets = null_mut();
            n_sets = 0;
        }

        levelrender_attach_count = 0;
        levelrender_sort_count = 0;
        levelrender_opaque_count = 0;
        levelrender_entry_pool_cursor = addr_of_mut!(levelrender_entry_pool) as P;
        levelrender_22ea498 = 0;
        if levelrender_fade_alpha < 0xff && levelrender_fade_alpha > 0 {
            if levelrender_fade_in == 1 {
                levelrender_fade_alpha = levelrender_fade_alpha.wrapping_add(cvtt(w(reported_frametime) * 256.0));
                if levelrender_fade_alpha > 0xff {
                    levelrender_fade_alpha = 0xff;
                }
            } else {
                levelrender_fade_alpha = levelrender_fade_alpha.wrapping_add(cvtt(w(reported_frametime) * -256.0));
                if levelrender_fade_alpha < 0 {
                    levelrender_fade_alpha = 0;
                }
            }
        }
        Cull_ground = (levelrender_fade_alpha == 0) as u8;

        levelrender_num_float_texts = 0;
        levelrender_hover_target = null_mut();
        render_scene_cb_gr_get_eye(addr_of_mut!(levelrender_eye_pos), addr_of_mut!(levelrender_eye_orient));
        let (mut h_fov, mut v_fov) = (0.0f32, 0.0f32);
        render_scene_cb_gr_get_view_fov(&mut h_fov, &mut v_fov);
        if levelrender_lights_dirty != 0 {
            render_scene_cb_level_lights_setup();
            levelrender_num_level_lights = 0;
            levelrender_lights_dirty = 0;
        }
        rs_render_scene_levelrender_setup_level_lights();
        render_scene_cb_face_marks_clear();
        levelrender_flag_22fb6f7 = 0;
        rs_render_scene_levelrender_fog_enable();
        rs_render_scene_levelrender_fade_occluders(sets, n_sets);
        rs_render_scene_levelrender_add_lobjs(sets, n_sets);
        if game_flags & 1 != 0 || render_scene_cb_mp_state() >= 5 {
            rs_render_scene_levelrender_build_draw_lists();
        }
        rs_render_scene_levelrender_add_effects(sets, n_sets);
        let attach = addr_of_mut!(levelrender_attach_list) as *mut P;
        let opaque = addr_of_mut!(levelrender_opaque_list) as *mut P;
        let sorted = addr_of_mut!(levelrender_sort_list) as *mut P;
        rs_render_scene_levelrender_sort_back_to_front(levelrender_sort_count, sorted);
        render_scene_cb_shadows_draw_characters(levelrender_opaque_count, opaque);
        render_scene_cb_shadows_draw_characters(levelrender_sort_count, sorted);

        rs_render_scene_levelrender_fog_disable();
        let mut i = 0;
        while i < fx_num_sky {
            let slot = (addr_of_mut!(fx_sky_list) as *mut P).offset(i as isize);
            i += 1;
            if (*slot).is_null() || Cull_ground != 0 || levelrender_fade_alpha < 0xff {
                continue;
            }
            let vi = fld!(*slot, FX_INSTANCE, P);
            if vi.is_null() {
                continue;
            }
            let base = render_scene_cb_effect_base((fld!(vi, VI_ID_BITS, u32) >> 9) as i32);
            let mut n = p32(vi, VI_NODES);
            let mut k = 0i32;
            while !n.is_null() {
                let desc = p32(base, VB_NODE_DESCS).add(k as usize * VN_SIZE);
                if fld!(desc, VN_FLAGS, u16) & 0x600 != 0 {
                    let fx = *slot;
                    let pos = maths::add(levelrender_eye_pos, fld!(fx, OB_POS, V3));
                    let mut r = NodeRef { index: k as i16, kind: 0, pad3: 0, inst: n as usize as u32 };
                    fld!(vi, VI_RENDER_ALPHA, u8) = 0xff;
                    render_scene_cb_vfx_render_node(vi, &mut r, &pos, fx.add(OB_ORIENT) as *const M3);
                }
                n = p32(n, N98_NEXT);
                k += 1;
                if n == p32(vi, VI_NODES) {
                    break;
                }
            }
        }
        render_scene_cb_gr_zbuffer_clear();
        render_scene_cb_gr_poly_flush();
        crate::glow::begin(); // [Display] Glow (round 22); nothing without it
        rs_render_scene_levelrender_fog_enable();

        if crate::ambient_shade::shades() {
            // [Display] AmbientShade (round 21): its pass comes after the opaque things. What shines by itself (round 22: plants, lamps, crystals,
            // the water: the level objects the game draws without light) is drawn after it, so it does not get darker.
            let mut own_light = Vec::new();
            for (n, list) in [(levelrender_attach_count, attach), (levelrender_opaque_count, opaque)] {
                let (own, lit): (Vec<P>, Vec<P>) = core::slice::from_raw_parts(list, n.max(0) as usize).iter().partition(|&&e| shines(e));
                rs_render_scene_levelrender_draw_list(lit.len() as i32, lit.as_ptr() as *mut P, false);
                own_light.extend(own);
            }
            crate::ambient_shade::render();
            rs_render_scene_levelrender_draw_list(own_light.len() as i32, own_light.as_mut_ptr(), false);
        } else {
            rs_render_scene_levelrender_draw_list(levelrender_attach_count, attach, false);
            rs_render_scene_levelrender_draw_list(levelrender_opaque_count, opaque, false);
        }
        render_scene_cb_shadows_render();
        rs_render_scene_levelrender_draw_list(levelrender_sort_count, sorted, true);
        tint_off();
        render_scene_cb_gr_poly_flush();
        rs_render_scene_fx_draw_flagged_particles();
        if crate::glow::taking() {
            render_scene_cb_gr_poly_flush(); // the last effects may still wait
            crate::glow::render();
        }
        if level_current_layer >= 0 && rs_render_scene_fog_layer_snow_allowed(level_current_layer) {
            render_scene_cb_snow_render();
        }
        set_white();
        rs_render_scene_overhead_label_slots_expire();
        if !crate::photo::is_on() {
            rs_render_scene_levelrender_draw_speaker_icons();
        }
        if game_flags & 0x20000 == 0 {
            for i in 0..MAX_CHARACTER_SPEECH {
                rs_render_scene_levelrender_draw_speech_text((addr_of_mut!(character_speech) as P).add(i * SP_SIZE));
            }
            rs_render_scene_levelrender_draw_name_labels();
            if !levelrender_hover_target.is_null() && !crate::fight_info::replaces(fld!(levelrender_hover_target, E_OBJECT, P).cast()) {
                rs_render_scene_levelrender_draw_health_bars(levelrender_hover_target);
            }
            crate::fight_info::draw_bars(); // round 22: [Game] HealthBars, nothing with Original
            if levelrender_draw_chain_marker != 0 {
                render_scene_cb_gr_set_color(200, 200, 200, 0xff);
                rs_render_scene_character_draw_overhead_bitmap(cur_character, cursoricon_chain_bm);
                levelrender_draw_chain_marker = 0;
            }
            let mut i = 0;
            while i < levelrender_num_float_texts {
                rs_render_scene_levelrender_draw_float_text(elem!(levelrender_float_texts, i, P));
                i += 1;
            }
        }
        if lamp_glows_pending != 0 {
            rs_render_scene_lamp_glows_draw();
        }

        level_vis_cache_key = [sets as usize as i32, n_sets];
        for i in 0..n_sets {
            let set = *sets.offset(i as isize);
            let base = lobjs();
            let ix = fld!(set, VS_INDICES, *const i32);
            for j in 0..fld!(set, VS_COUNT, u16) as usize {
                let o = base.wrapping_offset(*ix.add(j) as isize * L_SIZE);
                fld!(o, L_FLAGS, u32) &= !0x6000;
            }
        }
        render_scene_cb_decals_recycle();
        level_rendered_layer = level_current_layer;
        render_scene_cb_gr_poly_flush();
        rs_render_scene_levelrender_fog_disable();
        if gr_byte_25d921d != 0 && game_flags & GF_CUTSCENE != 0 {
            let top = grs_i(GRS_OFFSET_Y);
            let bottom = grs_i(GRS_CLIP_HEIGHT).wrapping_add(top);
            let rest = grs_i(GRS_MAX_H).wrapping_sub(grs_i(GRS_CLIP_HEIGHT)).wrapping_sub(top);
            render_scene_cb_gr_set_color(0, 0, 0, 0xff);
            render_scene_cb_gr_reset_clip();
            render_scene_cb_gr_rect(0, 0, grs_i(GRS_MAX_W), top);
            render_scene_cb_gr_rect(0, bottom, grs_i(GRS_MAX_W), rest);
        }
        if d3d_s3_depth != 0 {
            render_scene_cb_gr_reset_clip();
            render_scene_cb_gr_set_color(0, 0, 0, 0xff);
            render_scene_cb_gr_rect(0, 0, grs_i(GRS_MAX_W), 3);
        }
        if game_flags & GF_120 == 0 {
            Gr_3d_zmult = 0.2;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_fog_enable() {
        count(C_LEVELRENDER_FOG_ENABLE);
        if fog_near_distance <= 0.0 && fog_far_distance <= 0.0 {
            render_scene_cb_gr_set_fog(false, 0, 0, 0, -1.0, -1.0);
            return;
        }
        if fog_fading != 0 {
            let f = fps;
            if f < 15.0 {
                fog_fade_amount = (w(fog_fade_amount) + w(0.02f32)) as f32;
            }
            if f > 24.0 {
                fog_fade_amount = (w(fog_fade_amount) - w(0.02f32)) as f32;
            }
            if 0.8f32 < fog_fade_amount {
                fog_fade_amount = 0.8;
            } else if 0.0 > fog_fade_amount {
                fog_fade_amount = 0.0;
            }
            let scale = 1.0 - fog_fade_amount;
            let near = fog_near_distance * scale;
            let mut far = fog_far_distance * scale;
            if 15.0 > far {
                far = 15.0;
            }
            render_scene_cb_gr_set_far_clip(far);
            render_scene_cb_gr_set_fog(true, fog_color_r, fog_color_g, fog_color_b, near, far);
            return;
        }
        render_scene_cb_gr_set_far_clip(fog_far_distance);
        render_scene_cb_gr_set_fog(true, fog_color_r, fog_color_g, fog_color_b, fog_near_distance, fog_far_distance);
    }
    /// `t - 270 < 0 ? 0 : t - 270`, the elapsed time read twice, as the C++.
    #[inline(always)]
    unsafe fn rewind_timer(t: *mut i32) {
        let ms = if render_scene_cb_timer_elapsed_ms(t).wrapping_sub(270) < 0 {
            0
        } else {
            render_scene_cb_timer_elapsed_ms(t).wrapping_sub(270)
        };
        render_scene_cb_timer_set(t, ms);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_fade_occluders(sets: *mut P, n_sets: c_int) {
        count(C_LEVELRENDER_FADE_OCCLUDERS);
        for i in 0..n_sets {
            let set = *sets.offset(i as isize);
            let ix = fld!(set, VS_INDICES, *const i32);
            for j in 0..fld!(set, VS_COUNT, u16) as usize {
                let index = *ix.add(j);
                let l = lobj_at(index);
                if fld!(l, L_FLAGS, u32) & 0x4000 == 0 {
                    fld!(l, L_FLAGS, u32) |= 0x4000;
                    let st = lobj_state(index);
                    let f = fld!(st, LS_FLAGS, u32) | LRS_ALPHA_MASK;
                    fld!(st, LS_FLAGS, u32) = ((f & 4) << 1) | (f & !(LRS_OCCLUDING | LRS_WAS_OCCLUDING));
                }
            }
        }
        if game_flags & GF_CUTSCENE != 0 {
            return;
        }
        for k in 0..camera_num_occluders {
            let oc = elem!(camera_occluders, k, i32);
            fld!(lobj_state(oc), LS_FLAGS, u32) |= LRS_OCCLUDING;
            let see = p32(lobj_state(oc), LS_SEETHRU);
            if !see.is_null() {
                let ix = fld!(see, VS_INDICES, *const i32);
                for j in 0..fld!(see, VS_COUNT, u16) as usize {
                    fld!(lobj_state(*ix.add(j)), LS_FLAGS, u32) |= LRS_OCCLUDING;
                }
            }
        }
        for i in 0..n_sets {
            let set = *sets.offset(i as isize);
            let ix = fld!(set, VS_INDICES, *const i32);
            for j in 0..fld!(set, VS_COUNT, u16) as usize {
                let index = *ix.add(j);
                let st = lobj_state(index);
                let flags = st.add(LS_FLAGS) as *mut u32;
                if *flags & 0xf == 0 {
                    continue;
                }
                let l = lobj_at(index);
                if fld!(l, L_FLAGS, u32) & 0x4000 == 0 {
                    continue;
                }
                fld!(l, L_FLAGS, u32) &= !0x4000;
                let t = st.add(LS_TIMER) as *mut i32;
                if *flags & LRS_OCCLUDING != 0 {
                    if *flags & 3 == 0 {
                        render_scene_cb_timer_set(t, 0);
                        *flags |= 3;
                    } else if *flags & 3 == 2 {
                        rewind_timer(t);
                        *flags |= 3;
                    }
                } else if *flags & 3 == 1 {
                    if render_scene_cb_timer_elapsed_ms(t) > 1000 {
                        render_scene_cb_timer_set(t, 0);
                        *flags = (*flags & !1) | 2;
                    }
                } else if *flags & 3 == 3 && render_scene_cb_timer_elapsed_ms(t) > 1000 {
                    rewind_timer(t);
                    *flags = (*flags & !1) | 2;
                }
                let alpha: u8 = match *flags & 3 {
                    3 => {
                        let ms = render_scene_cb_timer_elapsed_ms(t);
                        if ms < 270 {
                            maths::fade_out_alpha(ms)
                        } else {
                            *flags = (*flags & !2) | 1;
                            0x80
                        }
                    }
                    1 => 0x80,
                    2 => {
                        let ms = render_scene_cb_timer_elapsed_ms(t);
                        if ms < 270 {
                            maths::fade_in_alpha(ms)
                        } else {
                            *flags &= !3;
                            0xff
                        }
                    }
                    _ => 0xff,
                };
                *flags = (*flags & !LRS_ALPHA_MASK) | ((alpha as u32) << LRS_ALPHA_SHIFT);
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_fog_disable() {
        count(C_LEVELRENDER_FOG_DISABLE);
        render_scene_cb_gr_set_fog(false, 0, 0, 0, -1.0, -1.0);
        render_scene_cb_gr_set_far_clip(0.0);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_setup_level_lights() {
        count(C_LEVELRENDER_SETUP_LEVEL_LIGHTS);
        let mut i = levelrender_num_level_lights;
        while i != 0 {
            i -= 1;
            render_scene_cb_light_delete(elem!(levelrender_level_light_handles, i, i32));
        }
        if levelrender_no_lighting != 0 {
            levelrender_num_level_lights = 0;
            return;
        }
        let mut n = 0;
        for i in 0..MAX_LEVEL_LIGHTS {
            let a = render_scene_cb_level_light_get(i);
            if !a.is_null() && fld!(a, AL_HAS_RANGE, u8) != 0 && fld!(a, AL_TYPE, i8) == 0 {
                let handle = render_scene_cb_light_create_point(
                    a.add(AL_POS) as *const V3,
                    fld!(a, AL_RANGE_NEAR, f32),
                    fld!(a, AL_RANGE_FAR, f32),
                    fld!(a, AL_INTENSITY, f32),
                    fld!(a, AL_R, f32),
                    fld!(a, AL_G, f32),
                    fld!(a, AL_B, f32),
                );
                if handle != -1 {
                    elem!(levelrender_level_light_handles, n, i32) = handle;
                    elem!(levelrender_level_lights, n, P) = a;
                    n += 1;
                }
            }
        }
        levelrender_num_level_lights = n;
    }

    // ---- Building the lists ----------------------------------------------------------------------------------------
    /// The living entities' case of levelrender_build_draw_lists.
    unsafe fn add_living(c: P) {
        let mut f = fld!(c, OB_FLAGS, u32);
        if f & 4 != 0 && fld!(c, CH_FLAGS, u32) & 0x8000 != 0 {
            return;
        }
        if f & 2 != 0 {
            f |= 8;
        } else {
            f &= !8;
        }
        f &= !0x22;
        fld!(c, OB_FLAGS, u32) = f;
        if f & 1 == 0 {
            return;
        }
        let ty = fld!(c, OB_TYPE, i32);
        if (game_flags & GF_CUTSCENE == 0 || fld!(c, CH_CUTSCENE_OBJECT, i32) < 0) && render_scene_cb_char_in_view(c, 1.0) {
            let ty = fld!(c, OB_TYPE, i32);
            if (ty == 5 || ty == 4) && !(char_dist_sq(c) <= 1200.0) {
                fld!(c, CH_AI_FLAGS, u32) |= 0x40;
            }
            if ty != 7 && fld!(c, CH_FLAGS, u32) & CF_DEAD != 0 && !(char_dist_sq(c) <= 400.0) {
                fld!(c, OB_FLAGS, u32) &= !1;
            }
            return;
        }
        if game_flags & GF_CUTSCENE != 0 && render_scene_cb_cutscene_flags() & 2 != 0 && fld!(c, CH_CUTSCENE_OBJECT, i32) < 0 {
            return;
        }
        if game_flags & GF_CUTSCENE == 0 && c != cur_character {
            let gl = fld!(c, CH_GROUND_LOBJ, i16) as i32;
            if gl >= num_lobjs() {
                return;
            }
            if fld!(c, CH_GROUND_FACE, i16) >= 0 && fld!(lobj_at(gl), L_FLAGS, u32) & 0x2080 == 0 {
                return;
            }
        }
        let d = eye_delta(fld!(c, OB_POS, V3));
        let dist_sq = (w(d[2]) * w(d[2]) + w(d[1]) * w(d[1]) + w(d[0]) * w(d[0])) as f32;
        if game_flags & GF_CUTSCENE == 0 {
            if !(w(fog_far_distance) * w(fog_far_distance) > w(dist_sq)) {
                return;
            }
            let mut centre: V3 = [0.0; 3];
            let mut radius = 0.0f32;
            render_scene_cb_inst_bounding_sphere(fld!(c, CH_INSTANCE, P), &mut centre, &mut radius);
            if radius < 2.0 && !(dist_sq < 5625.0) {
                return;
            }
            let mut limit = 1600.0f32;
            if ty == 9 || fld!(fld!(c, CH_INFO, P), CI_SPECIES, i32) == 0x55 {
                limit = fog_far_distance * fog_far_distance;
            }
            if levelrender_mark_far_living != 0 && dist_sq > limit && fld!(c, CH_HP, f32) > 0.0 {
                fld!(c, OB_FLAGS, u32) |= 0x20;
            }
        } else if !(dist_sq < 50625.0) {
            return;
        }
        let Some(e) = alloc(E_SIZE) else { return };
        if fld!(fld!(c, CH_INSTANCE, P), CIN_UNKB4, u8) != 0xff {
            push_sort(e);
        } else {
            push_opaque(e);
        }
        fld!(e, E_TYPE, u8) = LRE_CHARACTER;
        fld!(e, E_OBJECT, P) = c;
        let fv = eye_fvec();
        let dep = (w(fv[2]) * w(d[2]) + w(fv[1]) * w(d[1])) as f32;
        let depth = (w(dep) + w(d[0]) * w(fv[0])) as f32;
        fld!(e, E_DEPTH, f32) = depth;
        fld!(e, E_DIST, f32) = depth - fld!(c, OB_BOUND_RADIUS, f32);
        if ty != 1
            && ty != 3
            && ((game_flags & 8 != 0 && dist_sq < 2500.0)
                || (render_scene_cb_char_dead_type(c) && dist_sq < 400.0)
                || dist_sq < 900.0)
        {
            rs_render_scene_levelrender_add_character(c);
        }
        fld!(c, OB_FLAGS, u32) |= 2;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_build_draw_lists() {
        count(C_LEVELRENDER_BUILD_DRAW_LISTS);
        let head = addr_of_mut!(obj_active_list) as P;
        let mut o = fld!(head, OB_NEXT, P);
        while o != head {
            match fld!(o, OB_TYPE, i32) {
                4..=10 => add_living(o),
                3 => rs_render_scene_levelrender_add_items(o),
                11 => rs_render_scene_levelrender_add_containers(o),
                _ => {}
            }
            o = fld!(o, OB_NEXT, P);
        }
    }
    #[inline(always)]
    unsafe fn equipment(c: P, slot: usize) -> P {
        fld!(c, CH_EQUIPMENT + 8 * slot, P)
    }
    #[inline(always)]
    unsafe fn tag_bone(c: P, tag: c_int) -> i16 {
        fld!(fld!(c, CH_INFO, P).wrapping_offset(tag as isize * 2), CI_PROP_TAG_BONES, i16)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_character(c: P) {
        count(C_LEVELRENDER_ADD_CHARACTER);
        if cur_level_index == 0x18 && render_scene_cb_char_servant_disguise(c) {
            return;
        }
        let ty = fld!(c, OB_TYPE, i32);
        if ty == 7 || ty == 5 || ty == 4 || render_scene_cb_char_dead_type(c) {
            let item = equipment(c, 5);
            if !item.is_null() && fld!(c, CH_PROP_TAG, i32) != 0x11 {
                rs_render_scene_levelrender_add_bone_attachment(c, fld!(item, II_TYPE, P), fld!(c, CH_PROP_TAG, i32));
            }
            let item = equipment(c, 9);
            if !item.is_null() {
                rs_render_scene_levelrender_add_bone_attachment(c, fld!(item, II_TYPE, P), 1);
            }
            if game_flags & GF_CUTSCENE == 0 || fld!(c, OB_TYPE, i32) != 7 {
                let item = equipment(c, 6);
                if !item.is_null() {
                    if tag_bone(c, 15) >= 0 {
                        rs_render_scene_levelrender_add_bone_attachment(c, fld!(item, II_TYPE, P), 15);
                    } else if tag_bone(c, 1) >= 0 {
                        rs_render_scene_levelrender_add_bone_attachment(c, fld!(item, II_TYPE, P), 1);
                    }
                }
            }
        }
        if fld!(fld!(c, CH_INFO, P), CI_SPECIES, i32) == 0x5a
            && game_flags & GF_CUTSCENE != 0
            && _stricmp(render_scene_cb_cutscene_script_table(), cs!("Ghost-Escape_cscript.tbl")) == 0
            && _stricmp(render_scene_cb_cutscene_script_table(), cs!("Ghost-Dismount_cscript.tbl")) == 0
        {
            return;
        }
        for i in 0..fld!(c, CH_NUM_ATTACHMENTS, i32) {
            let a = c.offset(CH_ATTACHMENTS as isize + i as isize * 8);
            if fld!(a, 0, i32) != 0x11 {
                let item = (addr_of_mut!(item_types) as P).wrapping_offset(fld!(a, 4, i32) as isize * IT_SIZE as isize);
                rs_render_scene_levelrender_add_bone_attachment(c, item, fld!(a, 0, i32));
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_bone_attachment(c: P, item: P, tag: c_int) {
        count(C_LEVELRENDER_ADD_BONE_ATTACHMENT);
        let bone = tag_bone(c, tag) as i32;
        if bone == -1 {
            return;
        }
        let mut pos: V3 = [0.0; 3];
        let mut orient: M3 = [0.0; 9];
        render_scene_cb_inst_bone_world(
            fld!(c, CH_INSTANCE, P),
            bone,
            c.add(OB_ORIENT) as *mut M3,
            c.add(OB_POS) as *mut V3,
            &mut orient,
            &mut pos,
        );
        let alpha = render_scene_cb_char_fade_alpha(c);
        rs_render_scene_levelrender_push_attachment(item, c, &pos, &orient, alpha, fld!(c, CH_LIGHT_LEVEL, f32));
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_push_attachment(
        item: P,
        c: P,
        pos: *const V3,
        orient: *const M3,
        _alpha: u8,
        light: f32,
    ) {
        count(C_LEVELRENDER_PUSH_ATTACHMENT);
        if item.is_null() || c.is_null() || fld!(item, IT_MESH, P).is_null() {
            return;
        }
        let Some(e) = alloc(EA_SIZE) else { return };
        push_attach(e);
        fld!(e, EA_LIGHT, f32) = light;
        fld!(e, E_TYPE, u8) = LRE_ATTACHMENT;
        fld!(e, EA_ITEM, P) = item;
        fld!(e, EA_CHARACTER, P) = c;
        fld!(e, EA_POS, V3) = *pos;
        fld!(e, EA_ORIENT, M3) = *orient;
        let mesh = fld!(item, IT_MESH, P);
        let depth = maths::dot(eye_delta(fld!(mesh, VIM_CENTER, V3)), eye_fvec());
        fld!(e, E_DEPTH, f32) = depth;
        fld!(e, E_DIST, f32) = depth - fld!(mesh, VIM_RADIUS, f32);
    }
    /// The shared end of levelrender_add_items and _add_containers: the visibility bits and the entry.
    #[inline(always)]
    unsafe fn push_object(o: P, d: V3, ty: u8) {
        if fld!(o, OB_FLAGS, u32) & 2 != 0 {
            fld!(o, OB_FLAGS, u32) |= 8;
        } else {
            fld!(o, OB_FLAGS, u32) &= !8;
        }
        let Some(e) = alloc(E_SIZE) else { return };
        push_attach(e);
        fld!(e, E_TYPE, u8) = ty;
        fld!(e, E_OBJECT, P) = o;
        let fv = eye_fvec();
        let depth = (w(fv[1]) * w(d[1]) + (w(fv[0]) * w(d[0]) + w(fv[2]) * w(d[2]))) as f32;
        fld!(e, E_DEPTH, f32) = depth;
        fld!(e, E_DIST, f32) = depth - fld!(o, OB_BOUND_RADIUS, f32);
        fld!(o, OB_FLAGS, u32) |= 2;
    }
    /// Outside a cutscene an object lying on a level object (face >= 0) shows only when that one is drawn.
    #[inline(always)]
    unsafe fn floor_hidden(face: i32) -> bool {
        game_flags & GF_CUTSCENE == 0
            && face >= 0
            && (face >= num_lobjs() || fld!(lobj_at(face), L_FLAGS, u32) & 0x2080 == 0)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_items(it: P) {
        count(C_LEVELRENDER_ADD_ITEMS);
        let d = eye_delta(fld!(it, OB_POS, V3));
        if !fld!(it, IO_IN_CONTAINER, P).is_null() || fld!(it, OB_FLAGS, u32) & 1 == 0 {
            return;
        }
        let ty = fld!(fld!(it, IO_ITEM, P), II_TYPE, P);
        if _stricmp(fld!(ty, IT_NAME, *const c_char), cs!("Gold")) != 0 {
            return;
        }
        if maths::dist_sq_yz_x(d) > 400.0 {
            return;
        }
        if render_scene_cb_item_in_view(it) {
            return;
        }
        if floor_hidden(fld!(it, IO_GROUND_FACE, i32)) {
            return;
        }
        push_object(it, d, LRE_ITEM);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_containers(ct: P) {
        count(C_LEVELRENDER_ADD_CONTAINERS);
        if fld!(ct, OB_FLAGS, u32) & 1 == 0 {
            return;
        }
        let d = eye_delta(fld!(ct, OB_POS, V3));
        if maths::dist_sq_yz_x(d) > 400.0 {
            return;
        }
        if render_scene_cb_container_in_view(ct) {
            return;
        }
        let face = if fld!(ct, CT_NUM_ITEMS, i32) > 0 {
            fld!(fld!(ct, CT_ITEMS, P), IO_GROUND_FACE, i32)
        } else {
            -1
        };
        if floor_hidden(face) {
            return;
        }
        push_object(ct, d, LRE_CONTAINER);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_lobjs(sets: *mut P, n_sets: c_int) {
        count(C_LEVELRENDER_ADD_LOBJS);
        for i in 0..n_sets {
            let set = *sets.offset(i as isize);
            let base = lobjs();
            let ix = fld!(set, VS_INDICES, *const i32);
            for j in 0..fld!(set, VS_COUNT, u16) as usize {
                let index = *ix.add(j);
                let l = base.wrapping_offset(index as isize * L_SIZE);
                if fld!(l, L_FLAGS, u32) & 0x2000 == 0 {
                    fld!(l, L_FLAGS, u32) |= 0x2000;
                    rs_render_scene_levelrender_add_lobj(l, index);
                }
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_lobj(l: P, index: c_int) {
        count(C_LEVELRENDER_ADD_LOBJ);
        if fld!(lobj_state(index), LS_FLAGS, u32) & LRS_ALPHA_MASK == 0 {
            return;
        }
        let c = l.add(L_CENTRE) as *const V3;
        let mut radius = fld!(fld!(l, L_MESH, P), G_UNK30, f32);
        if fld!(l, L_FLAGS, u32) & 0x100 != 0 {
            let door = render_scene_cb_door_from_lobj(l);
            if fld!(door, D_STATE, u32) & 1 != 0 {
                radius += maths::len(maths::sub(fld!(door, D_CLOSED_POS, V3), fld!(door, D_OPEN_POS, V3)));
            }
            if render_scene_cb_gr_cull_sphere(c, radius, fld!(fld!(l, L_MESH, P), G_UNK30, f32) > Small_mesh_threshold) {
                return;
            }
        } else {
            if render_scene_cb_gr_cull_sphere(c, radius, radius > Small_mesh_threshold) {
                return;
            }
            if render_scene_cb_gr_cull_box(l.add(L_BBOX_MIN) as *mut V3, l.add(L_BBOX_MAX) as *mut V3) {
                return;
            }
        }
        let d = eye_delta(*c);
        if levelrender_no_lighting != 0 {
            let dist_sq = ((w(d[1]) * w(d[1]) + w(d[2]) * w(d[2])) + w(d[0]) * w(d[0]) - w(radius) * w(radius)) as f32;
            if !(w(dist_sq) < w(fog_far_distance) * w(fog_far_distance)) {
                return;
            }
            if radius < 3.0 {
                if !(dist_sq < 400.0) {
                    return;
                }
            } else if radius < 8.0 && !(dist_sq < 900.0) {
                return;
            }
        }
        let Some(e) = alloc(E_SIZE) else { return };
        if fld!(lobj_state(index), LS_FLAGS, u32) & LRS_ALPHA_MASK != LRS_ALPHA_MASK {
            push_sort(e);
        } else if fld!(l, L_FLAGS, u32) & 0x10 != 0 {
            push_opaque(e);
        } else {
            push_attach(e);
        }
        fld!(e, E_TYPE, u8) = LRE_LOBJ;
        fld!(e, E_LOBJ, i16) = index as i16;
        let fv = eye_fvec();
        let depth = (w(d[2]) * w(fv[2]) + w(fv[1]) * w(d[1]) + w(fv[0]) * w(d[0])) as f32;
        fld!(e, E_DEPTH, f32) = depth;
        fld!(e, E_DIST, f32) = if render_scene_plant == 2 { depth + radius } else { depth - radius };
        if fld!(l, L_FLAGS, u32) & 8 != 0 {
            render_scene_cb_glow_fade_out(fld!(glow_ref(index), LG_GLOW, i16) as i32, reported_frametime);
            lamp_glows_pending = 1;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_effects(sets: *mut P, n_sets: c_int) {
        count(C_LEVELRENDER_ADD_EFFECTS);
        let head = addr_of_mut!(fx_active_list) as P;
        let mut fx = fld!(head, FX_NEXT, P);
        while fx != head {
            add_effect(fx, sets, n_sets);
            fx = fld!(fx, FX_NEXT, P);
        }
        level_vis_dirty = 0;
    }
    /// One effect of levelrender_add_effects.
    unsafe fn add_effect(fx: P, sets: *mut P, n_sets: c_int) {
        if fld!(fx, OB_FLAGS, u32) & 1 == 0 {
            return;
        }
        if fld!(fx, FX_BITS, u32) & 1 != 0 {
            if fld!(fx, FX_BITS, u32) & 8 != 0 {
                add_entry(fld!(fx, OB_POS, V3), 6.0, 6.0, fx, 6, 0, null_mut(), 1);
            }
            return;
        }
        if level_vis_dirty != 0 || level_vis_cache_key[0] != sets as usize as i32 || level_vis_cache_key[1] != n_sets {
            rs_render_scene_levelrender_effect_apply_vis(fx, sets, n_sets);
        }
        if fld!(fx, FX_BITS, u32) & 4 != 0 {
            return;
        }
        let base = render_scene_cb_effect_base((fld!(fld!(fx, FX_INSTANCE, P), VI_ID_BITS, u32) >> 9) as i32);
        if base.is_null() {
            return;
        }
        let kind = fld!(fx, FX_KIND, i32);
        if kind == 1 || kind == 2 {
            let owner = render_scene_cb_living_from_handle(fld!(fx, FX_OWNER, i32));
            if !owner.is_null() && fld!(owner, OB_FLAGS, u32) & 1 == 0 {
                let own = fld!(fld!(owner, CH_INFO, P), CI_VFX, *const c_char);
                if !own.is_null() && _stricmp(p32(base, VB_NAME) as *const c_char, own) == 0 {
                    return;
                }
            }
        }
        let vi = fld!(fx, FX_INSTANCE, P);
        let orient = fx.add(OB_ORIENT) as *const M3;
        if fld!(fx, FX_BITS, u32) & 2 != 0 {
            let c = maths::add(maths::unrotate(fld!(vi, VI_POS, V3), &*orient), fld!(fx, OB_POS, V3));
            if render_scene_cb_gr_cull_sphere(&c, fld!(vi, VI_UNK3C, f32), false) {
                return;
            }
        }
        let mut index = 0i32;
        let mut n = p32(vi, VI_NODES);
        while !n.is_null() {
            let rec = p32(base, VB_NODE_DESCS).add(index as usize * VN_SIZE);
            if fld!(rec, VN_FLAGS, u16) & 0x600 != 0
                && add_entry(
                    fld!(rec, VN_POS, V3),
                    fld!(rec, VN_CULL_RADIUS, f32),
                    fld!(rec, VN_GLOW_RADIUS, f32),
                    fx,
                    0,
                    index,
                    n,
                    (fld!(fld!(fx, FX_INSTANCE, P), VI_ID_BITS, u32) & 0x80 == 0) as c_int,
                )
                && fld!(rec, VN_FLAGS, u32) & 0x40 != 0
            {
                render_scene_cb_glow_fade_out(fld!(n, N98_GLOW, i32), reported_frametime);
                render_scene_cb_glow_set(fld!(n, N98_GLOW, i32), rec.add(VN_POS) as *const V3, fld!(rec, VN_GLOW_RADIUS, f32));
            }
            index += 1;
            n = p32(n, N98_NEXT);
            if n == p32(vi, VI_NODES) {
                break;
            }
        }
        let mut em = p32(vi, VI_INSTS21C);
        let mut k = 0usize;
        while !em.is_null() {
            let rec = p32(base, VB_DESCS21C).add(k * VD_SIZE);
            if fld!(rec, VD_VIS_FLAGS, u16) & 0x180 != 0 {
                let mut centre: V3 = [0.0; 3];
                let mut radius = 0.0f32;
                render_scene_cb_vif_bounds(rec, &mut centre, &mut radius);
                let mut culled = false;
                if fld!(em, N21_FLAGS, u16) & 0x10 == 0 && fld!(fld!(fx, FX_INSTANCE, P), VI_ID_BITS, u32) & 0x80 == 0 {
                    let c = maths::add(maths::unrotate(centre, &*orient), fld!(fx, OB_POS, V3));
                    culled = render_scene_cb_gr_cull_sphere(&c, radius, false);
                }
                if !culled {
                    if !render_scene_cb_game_is_paused() {
                        let rec = p32(base, VB_DESCS21C).add(k * VD_SIZE);
                        render_scene_cb_vif_update(em, rec, fx.add(OB_POS) as *const V3, orient, fld!(vi, VI_UNK0C, i32));
                    }
                    fld!(em, N21_FLAGS, u16) |= 0x10;
                }
            }
            em = p32(em, N21_NEXT);
            k += 1;
            if em == p32(vi, VI_INSTS21C) {
                break;
            }
        }
        let mut m = p32(vi, VI_EMITTERS);
        let mut k = 0i32;
        while !m.is_null() {
            let rec = p32(base, VB_EMITTERS).add(k as usize * VE_SIZE);
            let radius = fld!(rec, VE_RADIUS, f32);
            add_entry(fld!(rec, VE_CENTRE, V3), radius, radius, fx, 4, k, m, 0);
            m = p32(m, NB0_NEXT);
            k += 1;
            if m == p32(vi, VI_EMITTERS) {
                break;
            }
        }
    }
    /// `*p = a & b`'s loops of levelrender_effect_apply_vis: the records not always shown are hidden.
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_effect_apply_vis(fx: P, sets: *mut P, n_sets: c_int) {
        count(C_LEVELRENDER_EFFECT_APPLY_VIS);
        let base = render_scene_cb_effect_base((fld!(fld!(fx, FX_INSTANCE, P), VI_ID_BITS, u32) >> 9) as i32);
        for i in 0..fld!(base, VB_NUM_EMITTERS, i16) as i32 {
            let f = p32(base, VB_EMITTERS).add(i as usize * VE_SIZE + VE_VIS_FLAGS) as *mut u32;
            if *f & 0x800000 == 0 {
                *f &= !0x400000;
            }
        }
        for i in 0..fld!(base, VB_NUM_NODES, i16) as i32 {
            let f = p32(base, VB_NODE_DESCS).add(i as usize * VN_SIZE + VN_FLAGS) as *mut u16;
            if *f & 0x400 == 0 {
                *f &= !0x200;
            }
        }
        for i in 0..fld!(base, VB_NUM_DESC21C, i16) as i32 {
            let f = p32(base, VB_DESCS21C).add(i as usize * VD_SIZE + VD_VIS_FLAGS) as *mut u16;
            if *f & 0x80 == 0 {
                *f &= !0x100;
            }
        }
        for i in 0..fld!(base, VB_NUM_TAGS, i16) as i32 {
            let tag = p32(base, VB_TAGS).add(i as usize * TG_SIZE);
            let tag_name = p32(tag, TG_NAME) as *const c_char;
            if _strnicmp(tag_name, cs!("$vis"), 4) != 0 || n_sets <= 0 {
                continue;
            }
            for j in 0..n_sets {
                let set_name = fld!(*sets.offset(j as isize), VS_NAME, *const c_char);
                let mut name = [0 as c_char; 0x40];
                if _strnicmp(set_name.add(4), cs!("high"), 4) == 0 {
                    strcpy(name.as_mut_ptr(), cs!("$vis"));
                    strcat(name.as_mut_ptr(), set_name.add(8));
                } else {
                    strcpy(name.as_mut_ptr(), set_name);
                }
                if _stricmp(tag_name, set_name) != 0 && _stricmp(tag_name, name.as_ptr()) != 0 {
                    continue;
                }
                for k in 0..fld!(tag, TG_COUNT, i32) {
                    let r = p32(tag, TG_REFS).add(k as usize * 8);
                    let rec = p32(r, 4);
                    match fld!(r, 0, i32) {
                        0 => fld!(rec, VN_FLAGS, u16) |= 0x200,
                        1 => fld!(rec, VE_VIS_FLAGS, u32) |= 0x400000,
                        2 => fld!(rec, VD_VIS_FLAGS, u16) |= 0x100,
                        _ => {}
                    }
                }
            }
        }
    }
    /// levelrender_add_effect_entry (the C++'s vector3 by value arrives as a pointer to a copy in the Win64 ABI).
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_add_effect_entry(
        pos: *const V3,
        cull_radius: f32,
        sort_radius: f32,
        fx: P,
        kind: c_int,
        index: c_int,
        inst: P,
        cull: c_int,
    ) -> bool {
        add_entry(*pos, cull_radius, sort_radius, fx, kind, index, inst, cull)
    }
    unsafe fn add_entry(p: V3, cull_radius: f32, sort_radius: f32, fx: P, kind: c_int, index: c_int, inst: P, cull: c_int) -> bool {
        count(C_LEVELRENDER_ADD_EFFECT_ENTRY);
        let pos = maths::add(maths::unrotate(p, &fld!(fx, OB_ORIENT, M3)), fld!(fx, OB_POS, V3));
        if levelrender_no_lighting != 0 {
            return false;
        }
        if cull != 0 && fld!(fx, FX_BITS, u32) & 8 == 0 && fld!(fx, FX_KIND, i32) != 4 {
            let mut by_owner = false;
            if fld!(fx, FX_OWNER, i32) > 0 {
                let owner = render_scene_cb_living_from_handle(fld!(fx, FX_OWNER, i32));
                if !owner.is_null()
                    && (fld!(owner, CH_FLAGS, u32) & CF_SUMMON == 0
                        || render_scene_cb_timer_elapsed(fx.add(FX_TIMER) as *mut i32))
                {
                    by_owner = true;
                    if fld!(owner, OB_FLAGS, u32) & 2 == 0 {
                        return false;
                    }
                }
            }
            if !by_owner && render_scene_cb_gr_cull_sphere(&pos, cull_radius, false) {
                return false;
            }
        }
        let Some(e) = alloc(EF_SIZE) else { return false };
        if fld!(fx, FX_BITS, u32) & 2 != 0 && kind as u8 == 0 {
            push_opaque(e);
        } else {
            push_sort(e);
        }
        fld!(e, E_TYPE, u8) = LRE_EFFECT;
        fld!(e, EF_FX, P) = fx;
        let depth = maths::dot(eye_fvec(), eye_delta(pos));
        fld!(e, E_DEPTH, f32) = depth;
        fld!(e, E_DIST, f32) = depth - sort_radius;
        let r = e.add(EF_REF) as *mut NodeRef;
        (*r).kind = kind as u8;
        (*r).index = index as i16;
        (*r).inst = inst as usize as u32;
        true
    }

    // ---- The lamp glows --------------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_lamp_glows_draw() {
        count(C_LAMP_GLOWS_DRAW);
        if levelrender_no_lighting != 0 {
            return;
        }
        set_white();
        rs_render_scene_lamp_glow_update_lobjs();
        rs_render_scene_lamp_glow_update_effects();
    }
    /// The ray from a glow to the eye; None beyond 40 m.
    #[inline(always)]
    unsafe fn glow_ray(from: V3) -> Option<(Ray, Hit)> {
        let dir = maths::sub(levelrender_eye_pos, from);
        if maths::len_sq(dir) > 1600.0 {
            return None;
        }
        let ray = Ray {
            start: from,
            dir,
            unk18: 0.0,
            flags: 1,
            require_flags: 0,
            exclude_flags: 0,
            unk28: [0; 2],
            min_radius: 0.0,
            local: [0.0; 6],
        };
        Some((ray, Hit { num_hits: 0, rest: [0; 10] }))
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_lamp_glow_update_lobjs() {
        count(C_LAMP_GLOW_UPDATE_LOBJS);
        let mut i = 0;
        while i < levelrender_attach_count {
            let at = i;
            i += 1;
            let e = elem!(levelrender_attach_list, at, P);
            if fld!(e, E_TYPE, u8) != LRE_LOBJ {
                continue;
            }
            let index = fld!(e, E_LOBJ, i16) as i32;
            let l = lobj_at(index);
            if fld!(l, L_FLAGS, u32) & 8 == 0 {
                continue;
            }
            let occluder = fld!(glow_ref(index), LG_OCCLUDER, i16) as i32;
            let Some((mut ray, mut hit)) = glow_ray(fld!(l, L_CENTRE, V3)) else { continue };
            if occluder != -1 {
                render_scene_cb_raycast(occluder, &mut ray, &mut hit);
            }
            if occluder == -1 || hit.num_hits == 0 {
                let mut j = levelrender_attach_count - 1;
                while j >= 0 {
                    let o = elem!(levelrender_attach_list, j, P);
                    let skip = j == at || fld!(o, E_TYPE, u8) != LRE_LOBJ;
                    j -= 1;
                    if skip {
                        continue;
                    }
                    let other = fld!(o, E_LOBJ, i16);
                    if other as i32 >= num_lobjs() {
                        break;
                    }
                    if other as i32 == occluder {
                        continue;
                    }
                    render_scene_cb_raycast(other as i32, &mut ray, &mut hit);
                    if hit.num_hits != 0 {
                        fld!(glow_ref(index), LG_OCCLUDER, i16) = other;
                        break;
                    }
                }
            }
            let r = glow_ref(index);
            let glow = fld!(r, LG_GLOW, i16) as i32;
            if hit.num_hits == 0 {
                fld!(r, LG_OCCLUDER, i16) = -1;
                render_scene_cb_glow_fade_in(glow, reported_frametime);
            }
            render_scene_cb_glow_draw(glow);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_lamp_glow_update_effects() {
        count(C_LAMP_GLOW_UPDATE_EFFECTS);
        let mut i = 0;
        while i < levelrender_sort_count {
            let e = elem!(levelrender_sort_list, i, P);
            i += 1;
            if fld!(e, E_TYPE, u8) != LRE_EFFECT {
                continue;
            }
            let fx = fld!(e, EF_FX, P);
            let r = e.add(EF_REF) as *const NodeRef;
            if fld!(fx, FX_BITS, u32) & 8 != 0 || (*r).kind != 0 {
                continue;
            }
            let base = render_scene_cb_effect_base((fld!(fld!(fx, FX_INSTANCE, P), VI_ID_BITS, u32) >> 9) as i32);
            let desc = p32(base, VB_NODE_DESCS).add((*r).index as u16 as usize * VN_SIZE);
            if fld!(desc, VN_FLAGS, u32) & 0x40 == 0 {
                continue;
            }
            let p = maths::add(maths::unrotate(fld!(base, VB_POS, V3), &fld!(fx, OB_ORIENT, M3)), fld!(fx, OB_POS, V3));
            let Some((mut ray, mut hit)) = glow_ray(p) else { continue };
            let mut j = levelrender_attach_count - 1;
            while j >= 0 {
                let o = elem!(levelrender_attach_list, j, P);
                j -= 1;
                // RUST_FIX: K271 (2026-12-25): every level object is tested. The original also skips the entry whose number here is
                // the glow's number in the sorted list, another list, so the glow shone through that object.
                if fld!(o, E_TYPE, u8) != LRE_LOBJ {
                    continue;
                }
                let other = fld!(o, E_LOBJ, i16) as i32;
                if other >= num_lobjs() {
                    break;
                }
                render_scene_cb_raycast(other, &mut ray, &mut hit);
                if hit.num_hits != 0 {
                    break;
                }
            }
            let glow = fld!((*r).inst as usize as P, N98_GLOW, i32);
            if hit.num_hits == 0 {
                render_scene_cb_glow_fade_in(glow, reported_frametime);
            }
            render_scene_cb_glow_draw(glow);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_sort_back_to_front(n: c_int, list: *mut P) {
        count(C_LEVELRENDER_SORT_BACK_TO_FRONT);
        if n <= 1 {
            return;
        }
        let mut gap = n / 2;
        while gap > 0 {
            for i in gap..n {
                let mut j = i - gap;
                while j >= 0 {
                    let pa = list.offset(j as isize);
                    let pb = list.offset((j + gap) as isize);
                    let (a, b) = (*pa, *pb);
                    if !(fld!(a, E_DIST, f32) < fld!(b, E_DIST, f32)) {
                        break;
                    }
                    *pa = b;
                    *pb = a;
                    j -= gap;
                }
            }
            gap /= 2;
        }
    }

    // ---- The overhead texts -----------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_draw_health_bars(e: P) {
        count(C_LEVELRENDER_DRAW_HEALTH_BARS);
        let c = fld!(e, E_OBJECT, P);
        let ty = fld!(c, OB_TYPE, i32);
        if ty != 5 && ty != 7 && ty != 9 {
            return;
        }
        if game_flags & GF_CUTSCENE != 0 {
            return;
        }
        if ty == 5 && render_scene_cb_char_team(c) == 0 {
            return;
        }
        if fld!(c, OB_FLAGS, u32) & 2 == 0 {
            return;
        }
        if cur_height(c) > 4.0 || cur_dist_sq(c) > 2500.0 {
            return;
        }
        let mut p = fld!(c, OB_POS, V3);
        p[1] += render_scene_cb_char_shown_height(c);
        if ty != 9 {
            p[1] += 0.75;
        }
        let mut v = Vertex::new();
        project(&mut v, &p);
        v.sx -= 16.0;
        v.sx = (w(v.sx) - clip_x() as f64) as f32;
        render_scene_cb_gr_set_color(0x40, 0, 0, 0xff);
        render_scene_cb_gr_rect(cvtt(w(v.sx)), cvtt(w(v.sy)), 32, 5);
        if fld!(c, CH_HP, f32) > 0.0 {
            let max_hp = render_scene_cb_char_max_stat(c, 0);
            let width = (w(fld!(c, CH_HP, f32)) / w(max_hp as f32) * 32.0) as f32;
            render_scene_cb_gr_set_color(0xff, 0, 0, 0xff);
            render_scene_cb_gr_rect(cvtt(w(v.sx)), cvtt(w(v.sy)), cvtt(w(width)), 5);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_overhead_label_slots_expire() {
        count(C_OVERHEAD_LABEL_SLOTS_EXPIRE);
        for side in 0..2 {
            for row in 0..3 {
                if *slot_used(side, row) == 0 {
                    *slot_owner(side, row) = null_mut();
                }
                *slot_used(side, row) = 0;
            }
        }
    }
    /// The speaker's name with a colon and its drawn size (0, 0 without a name); true with a name.
    unsafe fn name_label(c: P, name: &mut [c_char; 0x100], size: &mut (c_int, c_int)) -> bool {
        render_scene_cb_char_display_name(c, name.as_mut_ptr());
        *size = (0, 0);
        if strlen(name.as_ptr()) == 0 {
            return false;
        }
        strcat(name.as_mut_ptr(), cs!(":"));
        render_scene_cb_gr_string_size(&mut size.0, &mut size.1, name.as_ptr());
        true
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_draw_speech_text(s: P) {
        count(C_LEVELRENDER_DRAW_SPEECH_TEXT);
        let _size = crate::text_size::Scope::at(crate::text_size::speech_of(s.add(SP_TEXT) as *const c_char));
        if game_flags & GF_CUTSCENE != 0 {
            return;
        }
        let c = render_scene_cb_living_from_handle(fld!(s, SP_SPEAKER, i32));
        if c.is_null() {
            return;
        }
        if !render_scene_cb_conversation_idle() {
            return;
        }
        if fld!(c, OB_TYPE, i32) != 7 && _stricmp(c.add(CH_NAME) as *const c_char, cs!("Ulsadana")) != 0 {
            if cur_height(c) > 4.0 || cur_dist_sq(c) > 2500.0 || fld!(c, OB_FLAGS, u32) & 2 == 0 {
                return;
            }
        } else if fld!(c, OB_TYPE, i32) == 7 && fld!(c, CH_FLAGS, u32) & CF_DEAD != 0 {
            return;
        }
        let mut v = Vertex::new();
        project(&mut v, &text_point(c));
        v.sx = (w(v.sx) - clip_x() as f64) as f32;
        for side in 0..2 {
            for row in 0..3 {
                if *slot_owner(side, row) == s {
                    *slot_used(side, row) = 1;
                    return;
                }
            }
        }
        let (mut tw, mut th) = (0, 0);
        render_scene_cb_gr_string_size(&mut tw, &mut th, s.add(SP_TEXT) as *const c_char);
        let mut name = [0 as c_char; 0x100];
        let mut ns = (0, 0);
        name_label(c, &mut name, &mut ns);
        let total_h = ns.1.wrapping_add(th);
        let max_w = tw.max(ns.0);
        let (mut side, mut row) = (0, 0);
        rs_render_scene_overhead_label_place(cvtt(w(v.sx)), cvtt(w(v.sy)), total_h, &mut side, &mut row);
        *slot_owner(side, row) = s;
        *slot_used(side, row) = 1;
        let mut x = cvtt(w(v.sx)).wrapping_sub(max_w / 2);
        let mut y = cvtt(w(v.sy)).wrapping_sub(total_h);
        let screen_h = render_scene_cb_gr_screen_height().wrapping_sub(120);
        let screen_w = render_scene_cb_gr_screen_width();
        let third = screen_h / 3;
        let y_min = third.wrapping_mul(row).wrapping_add(10);
        let y_max = (row + 1).wrapping_mul(third).wrapping_sub(total_h).wrapping_sub(10);
        let half = screen_w / 2;
        let x_min = half.wrapping_mul(side).wrapping_add(10);
        let x_max = (side + 1).wrapping_mul(half).wrapping_sub(max_w).wrapping_sub(10);
        if x_min > x {
            x = x_min;
        }
        if x_max < x {
            x = x_max;
        }
        if y_min > y {
            y = y_min;
        }
        if y_max < y {
            y = y_max;
        }
        (*slot_position(side, row))[0] = x as f32;
        (*slot_position(side, row))[1] = y as f32;
    }
    /// The point 0.3 above the character's shown height.
    #[inline(always)]
    unsafe fn text_point(c: P) -> V3 {
        let mut p = fld!(c, OB_POS, V3);
        p[1] = (w(render_scene_cb_char_shown_height(c)) + w(p[1]) + w(0.3f32)) as f32;
        p
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_overhead_label_place(x: c_int, y: c_int, h: c_int, side: *mut c_int, row: *mut c_int) {
        count(C_OVERHEAD_LABEL_PLACE);
        let sh = render_scene_cb_gr_screen_height();
        let sw = render_scene_cb_gr_screen_width();
        let (s, r) = maths::label_place(sw, sh, x, y, h, |s, r| unsafe { *slot_used(s, r) != 0 });
        *side = s;
        *row = r;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_draw_name_labels() {
        count(C_LEVELRENDER_DRAW_NAME_LABELS);
        set_white();
        for side in 0..2 {
            for row in 0..3 {
                if *slot_used(side, row) == 0 {
                    continue;
                }
                let s = *slot_owner(side, row);
                let _size = crate::text_size::Scope::at(crate::text_size::speech_of(s.add(SP_TEXT) as *const c_char));
                let c = render_scene_cb_living_from_handle(fld!(s, SP_SPEAKER, i32));
                if fld!(c, OB_FLAGS, u32) & 2 != 0 {
                    rs_render_scene_character_draw_overhead_bitmap(c, cursoricon_incidental_bm);
                }
                let text = s.add(SP_TEXT) as *const c_char;
                let (mut tw, mut th) = (0, 0);
                render_scene_cb_gr_string_size(&mut tw, &mut th, text);
                let mut name = [0 as c_char; 0x100];
                let mut ns = (0, 0);
                let has_name = name_label(c, &mut name, &mut ns);
                let max_w = tw.max(ns.0);
                let pos = *slot_position(side, row);
                let (x, y) = (cvtt(w(pos[0])), cvtt(w(pos[1])));
                render_scene_cb_gr_set_color(0, 0, 0, 190);
                if has_name {
                    let name_h = ns.1;
                    render_scene_cb_gr_rect(x, y, max_w.wrapping_add(8), name_h.wrapping_add(3));
                    render_scene_cb_gr_rect(x, y.wrapping_add(name_h).wrapping_add(3), max_w.wrapping_add(8), th.wrapping_add(6));
                    render_scene_cb_gr_set_color(200, 100, 100, 0xff);
                    render_scene_cb_gr_string(x.wrapping_add(4), y.wrapping_add(3), name.as_ptr());
                    render_scene_cb_gr_set_color(200, 200, 200, 0xff);
                    render_scene_cb_gr_string(x.wrapping_add(4), y.wrapping_add(name_h).wrapping_add(6), text);
                } else {
                    render_scene_cb_gr_rect(x, y, tw.wrapping_add(8), th.wrapping_add(6));
                    render_scene_cb_gr_set_color(200, 200, 200, 0xff);
                    render_scene_cb_gr_string(x.wrapping_add(4), y.wrapping_add(3), text);
                }
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_draw_float_text(e: P) {
        count(C_LEVELRENDER_DRAW_FLOAT_TEXT);
        let _size = crate::text_size::Scope::enter();
        if levelrender_show_float_text == 0 {
            return;
        }
        let c = fld!(e, E_OBJECT, P);
        if !(4..=10).contains(&fld!(c, OB_TYPE, i32)) {
            return;
        }
        if cur_height(c) > 4.0 || cur_dist_sq(c) > 2500.0 {
            return;
        }
        let mut drew_hp = false;
        let cx = clip_x();
        let mut v = Vertex::new();
        // The C++'s buffer has 8 bytes; a longer number would overrun it there.
        let mut buf = [0 as c_char; 16];
        let hp_timer = fld!(c, CH_HP_TEXT_TIMER, f32);
        if hp_timer != 0.0 {
            let (mut tw, mut th) = (0, 0);
            let hp = fld!(c, CH_HP_OVERFLOW, f32);
            sprintf!(buf.as_mut_ptr(), cs!("%d"), cvtt(w(fabsf(hp))));
            project(&mut v, &text_point(c));
            render_scene_cb_gr_string_size(&mut tw, &mut th, buf.as_ptr());
            v.sy = (w(v.sy) - w(th.wrapping_add(6) as f32)) as f32;
            v.sx = maths::text_left(v.sx, tw, cx);
            let x = cvtt(w(v.sx)).wrapping_add(4);
            let y = cvtt(w(v.sy)).wrapping_add(3);
            let a = maths::text_alpha(hp_timer);
            if hp > 0.0 {
                render_scene_cb_gr_set_color(0, 0xff, 0, a);
            } else if fld!(c, OB_TYPE, i32) == 7 {
                render_scene_cb_gr_set_color(0xff, 0xff, 0, a);
            } else if _stricmp(render_scene_cb_level_filename(), cs!("ionaext02")) == 0 {
                render_scene_cb_gr_set_color(200, 0, 0, a);
            } else {
                render_scene_cb_gr_set_color(0xff, 0xff, 0xff, a);
            }
            render_scene_cb_gr_string(x, y, buf.as_ptr());
            drew_hp = true;
        }
        let pos_timer = fld!(c, CH_POS_MOD_TEXT_TIMER, f32);
        if pos_timer != 0.0 {
            let (mut tw, mut th) = (0, 0);
            sprintf!(buf.as_mut_ptr(), cs!("%d%%"), cvtt(w(fld!(c, CH_POS_MOD_TEXT, f32)) * 100.0));
            project(&mut v, &text_point(c));
            render_scene_cb_gr_string_size(&mut tw, &mut th, buf.as_ptr());
            let fh = th.wrapping_add(6) as f32;
            v.sy -= fh;
            if drew_hp {
                v.sy -= fh;
            }
            v.sx = maths::text_left(v.sx, tw, cx);
            render_scene_cb_gr_set_color(99, 139, 242, maths::text_alpha(pos_timer));
            render_scene_cb_gr_string(cvtt(w(v.sx)).wrapping_add(4), cvtt(w(v.sy)), buf.as_ptr());
        }
        let text = c.add(CH_FLOAT_TEXT) as *const c_char;
        if strlen(text) != 0 {
            let (mut tw, mut th) = (0, 0);
            project(&mut v, &text_point(c));
            render_scene_cb_gr_string_size(&mut tw, &mut th, text);
            v.sy += 6.0;
            v.sx = maths::text_left(v.sx, tw, cx);
            render_scene_cb_gr_set_color(
                fld!(c, CH_FLOAT_TEXT_RGB, u8) as i32,
                fld!(c, CH_FLOAT_TEXT_RGB + 1, u8) as i32,
                fld!(c, CH_FLOAT_TEXT_RGB + 2, u8) as i32,
                maths::text_alpha(fld!(c, CH_FLOAT_TEXT_SCALE, f32)),
            );
            render_scene_cb_gr_string(cvtt(w(v.sx)).wrapping_add(4), cvtt(w(v.sy)).wrapping_add(3), text);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_draw_speaker_icons() {
        count(C_LEVELRENDER_DRAW_SPEAKER_ICONS);
        if game_flags & GF_120 != 0 {
            return;
        }
        let head = addr_of_mut!(living_list) as P;
        let mut c = fld!(head, CH_LIVE_NEXT, P);
        while c != head {
            let ty = fld!(c, OB_TYPE, i32);
            let name = c.add(CH_NAME) as *const c_char;
            if fld!(c, CH_FLAGS, u32) & CF_DEAD == 0
                && ty != 5
                && ty != 9
                && fld!(c, OB_FLAGS, u32) & 2 != 0
                && render_scene_cb_has_speaker(name)
                && fld!(render_scene_cb_find_speaker(name), CS_FLAGS, u16) & CFLAG_IMPORTANT != 0
                && char_dist_sq(c) < 100.0
            {
                rs_render_scene_character_draw_overhead_bitmap(c, cursoricon_quest_bm);
            }
            c = fld!(c, CH_LIVE_NEXT, P);
        }
    }

    // ---- Drawing a list --------------------------------------------------------------------------------------------
    /// The fog values levelrender_draw_list keeps across its entries (an object with flag 0x1000000 saves and
    /// restores the vertex fog around its drawing).
    struct SavedFog {
        near: f32,
        far: f32,
        limit: f32,
    }
    #[inline(always)]
    unsafe fn tint_hovered(o: P) {
        if o == hover_tint_obj {
            render_scene_cb_gr_set_tint(true, hover_tint_obj_r, hover_tint_obj_g, hover_tint_obj_b);
        }
    }
    /// A level object with flag 1: its colours are full everywhere and no light is added (draw_lobj), it shines by itself.
    unsafe fn shines(e: P) -> bool {
        fld!(e, E_TYPE, u8) == LRE_LOBJ && fld!(lobj_at(fld!(e, E_LOBJ, i16) as i32), L_FLAGS, u32) & 1 != 0
    }
    unsafe fn draw_lobj(e: P, fog: &mut SavedFog) {
        let index = fld!(e, E_LOBJ, i16) as i32;
        let l = lobj_at(index);
        let flags = l.add(L_FLAGS) as *const u32;
        if *flags & 0x80 != 0 {
            return;
        }
        let mut alpha = ((fld!(lobj_state(index), LS_FLAGS, u32) >> LRS_ALPHA_SHIFT) & 0xff) as i32;
        if Cull_ground != 0 {
            if Cull_ground_too != 0 || *flags & 0x40 == 0 {
                return;
            }
        } else if levelrender_fade_alpha < 0xff && (Cull_ground_too != 0 || *flags & 0x40 == 0) {
            alpha = levelrender_fade_alpha;
        }
        if render_scene_plant == 1 {
            alpha -= 1;
        }
        set_white();
        let grs = addr_of_mut!(gr_screen) as P;
        let vertex_far = grs.add(GRS_FOG_VERTEX_FAR) as *mut f32;
        let vertex_near = grs.add(GRS_FOG_VERTEX_NEAR) as *mut f32;
        if *flags & 0x1000000 != 0 {
            fog.limit = if game_flags & GF_CUTSCENE == 0 { 80.0 } else { 160.0 };
            if fld!(grs, GRS_FOG_FAR, f32) > fog.limit {
                fog.far = *vertex_far;
                fog.near = *vertex_near;
                *vertex_far = render_scene_cb_gr_scale_by_far_clip(fog.limit);
                *vertex_near = (w(*vertex_far) - 1.0 / w(fld!(grs, GRS_FOG_ALPHA_INV_RANGE, f32))) as f32;
            }
        }
        let project = *flags & 0x100040 != 0 && fld!(e, E_DIST, f32) < 20.0;
        render_scene_cb_gr_start_instance(l.add(L_POS) as *const V3, l.add(L_ORIENT) as *const M3, project as c_int);
        let mut n: u32 = 0;
        let mut lights: [P; 16] = [null_mut(); 16];
        let mut weights = [0.0f32; 16];
        if fld!(grs, GRS_TINT_ENABLED, u8) == 0 && opt_b(OPT_CFG_21) && *flags & 0x20001 == 0 {
            for k in 0..levelrender_num_level_lights {
                let a = elem!(levelrender_level_lights, k, P);
                if !a.is_null() {
                    rs_render_scene_levelrender_rank_light(l, a, &mut n, weights.as_mut_ptr(), lights.as_mut_ptr());
                }
            }
        }
        for k in 0..n as usize {
            let a = *lights.as_ptr().add(k);
            let rel = maths::sub(fld!(a, AL_POS, V3), fld!(l, L_POS, V3));
            fld!(a, AL_WORLD_POS, V3) = maths::rotate(rel, &fld!(l, L_ORIENT, M3));
        }
        if l == hover_tint_char {
            render_scene_cb_gr_set_tint(true, hover_tint_char_r, hover_tint_char_g, hover_tint_char_b);
        }
        render_scene_cb_draw_lobj(grs_i(GRS_MODE), l, alpha, n, lights.as_mut_ptr());
        if project && rs_render_scene_levelrender_lobj_collect_projections(index) > 0 {
            let verts = if *flags & 0x20 != 0 {
                addr_of_mut!(levelrender_wave_vertices) as P
            } else {
                fld!(fld!(l, L_MESH, P), G_VERTICES, P)
            };
            render_scene_cb_decals_draw(index, verts);
        }
        render_scene_cb_gr_stop_instance();
        tint_off();
        if *flags & 0x1000000 != 0 && fld!(grs, GRS_FOG_FAR, f32) > fog.limit {
            *vertex_far = fog.far;
            *vertex_near = fog.near;
        }
    }
    unsafe fn draw_attachment(e: P, light: &mut LightDesc) {
        set_white();
        render_scene_cb_light_desc_reset(light);
        let c = fld!(e, EA_CHARACTER, P);
        let alpha = if c.is_null() { 0xff } else { render_scene_cb_char_fade_alpha(c) };
        render_scene_cb_light_desc_reset(light);
        light.f14 = fld!(e, EA_LIGHT, f32);
        light.unk08 = alpha as i32;
        render_scene_cb_ca_set_mesh(fld!(fld!(e, EA_ITEM, P), IT_MESH, P));
        crate::real_shadows::drawing(c); // [Display] Shadows=Real: whose shadow the mesh belongs to
        render_scene_cb_ca_render_mesh(e.add(EA_POS) as *mut V3, e.add(EA_ORIENT) as *mut M3, light);
        crate::real_shadows::drawing(null_mut());
        render_scene_cb_ca_set_mesh(null_mut());
    }
    /// The model LOD of a character (0 the full mesh, 2 the shadow mesh when there is one).
    unsafe fn character_lod(ty: i32, depth: f32) -> i32 {
        let hero = ty == 7;
        let detail = if hero { opt_i(OPT_DETAIL_14) } else { opt_i(OPT_DETAIL_18) };
        if detail == 1 {
            return 0;
        }
        let mut limit = if hero { Main_character_lod_dist } else { Character_lod_dist };
        if detail == 0 {
            limit *= if hero { 0.8f32 } else { 0.7f32 };
        }
        if limit > depth {
            0
        } else {
            2
        }
    }
    unsafe fn draw_character(e: P, light: &mut LightDesc) {
        let c = fld!(e, E_OBJECT, P);
        let info = fld!(c, CH_INFO, P);
        if !info.is_null() && fld!(info, CI_FLAGS, u32) & CIF_NO_DRAW != 0 {
            return;
        }
        set_white();
        render_scene_cb_light_desc_reset(light);
        if !c.is_null() && c == world_hover_object {
            levelrender_hover_target = e;
        }
        let ty = fld!(c, OB_TYPE, i32);
        if ty == 7 && fld!(c, CH_FLAGS, u32) & CF_SUMMON == 0 {
            let pl = render_scene_cb_player_from_handle(fld!(c, OB_HANDLE, i32));
            let mut v = Vertex::new();
            project(&mut v, &fld!(c, OB_POS, V3));
            fld!(pl, PL_UNK18, i32) = cvtt(w(v.sx));
            fld!(pl, PL_UNK1C, i32) = cvtt(w(v.sy));
        }
        if c == levelrender_fx_char {
            render_scene_cb_gr_set_tint(true, levelrender_fx_char_tint_r, levelrender_fx_char_tint_g, levelrender_fx_char_tint_b);
        }
        tint_hovered(c);
        let info = fld!(c, CH_INFO, P);
        if fld!(info, CI_FLAGS, u32) & CIF_EDGED != 0 {
            light.unk00 |= 4;
        }
        light.f14 = fld!(c, CH_LIGHT_LEVEL, f32);
        let mut vi: P = null_mut();
        let mut has_fx = false;
        let cf = fld!(c, CH_FLAGS, u32);
        if (game_flags & GF_CUTSCENE == 0 || cf & 0x800 != 0) && cf & 0x200000 != 0 {
            let head = addr_of_mut!(fx_char_link_used) as P;
            let mut link = fld!(head, LK_NEXT, P);
            while link != head {
                if fld!(link, LK_CHARACTER, P) == c {
                    has_fx = true;
                    vi = fld!(fld!(link, LK_FX, P), FX_INSTANCE, P);
                    break;
                }
                link = fld!(link, LK_NEXT, P);
            }
        }
        let mut fade = 0xffu8;
        if has_fx {
            render_scene_cb_vfx_setup_state(&mut fade, vi);
        }
        if !info.is_null() && !fld!(info, CI_ALT_PARENT, P).is_null() {
            light.appearance = fld!(info, CI_ALT_TEXTURES, P).wrapping_add(0x2c);
        }
        if fld!(info, CI_FLAGS, u32) & CIF_MULTI_SLOT != 0 {
            light.appearance = render_scene_cb_multi_appearance(info);
        }
        light.unk04 = if game_flags & GF_120 == 0 { character_lod(ty, fld!(e, E_DEPTH, f32)) } else { 0 };
        if levelrender_no_lighting != 0 {
            light.unk04 = 2;
        }
        let inst = fld!(c, CH_INSTANCE, P);
        let inst_alpha = fld!(inst, CIN_UNKB4, u8);
        if inst_alpha != 0xff {
            light.unk08 = fade as i32 * inst_alpha as i32 / 255;
        } else if char_fog_enabled == 0 {
            light.unk08 = fade as i32;
        } else {
            let view = addr_of_mut!(game_camera) as P;
            let d = maths::sub(fld!(view, CAM_VIEW_POS, V3), fld!(c, OB_POS, V3));
            let dist_sq = maths::len_sq(d);
            if dist_sq > char_fog_near_sq {
                if dist_sq > char_fog_far_sq {
                    fld!(c, OB_FLAGS, u32) &= !2;
                    return;
                }
                light.unk08 = maths::char_fog_alpha(dist_sq, char_fog_near_sq, char_fog_far_sq);
            }
        }
        light.model_prefix = render_scene_cb_char_model_prefix(c);
        crate::real_shadows::drawing(c);
        render_scene_cb_inst_render(inst, c.add(OB_POS) as *mut V3, c.add(OB_ORIENT) as *mut M3, light);
        crate::real_shadows::drawing(null_mut());
        if has_fx {
            render_scene_cb_vfx_reset_state();
        }
        levelrender_fx_char = null_mut();
        tint_off();
        let visible = game_flags & GF_CUTSCENE == 0 && fld!(c, OB_FLAGS, u32) & 2 != 0;
        if visible
            && fld!(fld!(c, CH_INSTANCE, P), CIN_UNKB4, u8) > 0
            && levelrender_num_float_texts < MAX_FLOAT_TEXTS
            && (fld!(c, CH_HP_TEXT_TIMER, f32) > 0.0
                || fld!(c, CH_POS_MOD_TEXT_TIMER, f32) > 0.0
                || fld!(c, CH_FLOAT_TEXT_SCALE, f32) > 0.0)
        {
            elem!(levelrender_float_texts, levelrender_num_float_texts, P) = e;
            levelrender_num_float_texts += 1;
        }
    }
    /// The effect's instance has bit 0x100: drawn without fog.
    #[inline(always)]
    unsafe fn effect_without_fog(fx: P) -> bool {
        let vi = fld!(fx, FX_INSTANCE, P);
        !vi.is_null() && fld!(vi, VI_ID_BITS, u32) & 0x100 != 0
    }
    unsafe fn draw_effect(e: P) {
        let fx = fld!(e, EF_FX, P);
        set_white();
        if fld!(fx, FX_BITS, u32) & 2 != 0 && Cull_ground != 0 {
            return;
        }
        if effect_without_fog(fx) {
            rs_render_scene_levelrender_fog_disable();
        }
        let pos = fx.add(OB_POS) as *const V3;
        if fld!(fx, FX_BITS, u32) & 8 != 0 {
            render_scene_cb_gr_set_texture(fld!(fx, FX_TRAIL_BITMAP, i32));
            render_scene_cb_gr_line_quad_3d(fx.add(FX_START) as *const V3, pos, fld!(fx, FX_RADIUS, f32));
        } else {
            let vi = fld!(fx, FX_INSTANCE, P);
            fld!(vi, VI_RENDER_ALPHA, u8) = (fld!(fx, FX_BITS, u32) >> 24) as u8;
            render_scene_cb_vfx_render_node(vi, e.add(EF_REF) as *mut NodeRef, pos, fx.add(OB_ORIENT) as *const M3);
        }
        if effect_without_fog(fx) {
            rs_render_scene_levelrender_fog_enable();
        }
    }
    /// An item object or a container: its mesh at its place, tinted under the cursor.
    unsafe fn draw_object(o: P, mesh: impl FnOnce() -> P) {
        set_white();
        let mut light = LightDesc::new();
        render_scene_cb_light_desc_reset(&mut light);
        tint_hovered(o);
        render_scene_cb_ca_set_mesh(mesh());
        render_scene_cb_ca_render_mesh(o.add(OB_POS) as *mut V3, o.add(OB_ORIENT) as *mut M3, &mut light);
        render_scene_cb_ca_set_mesh(null_mut());
        tint_off();
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_draw_list(n: c_int, list: *mut P, _sorted: bool) {
        count(C_LEVELRENDER_DRAW_LIST);
        let mut light = LightDesc::new();
        let mut fog = SavedFog { near: 0.0, far: 0.0, limit: 0.0 };
        for i in 0..n {
            let e = *list.offset(i as isize);
            match fld!(e, E_TYPE, u8) {
                LRE_LOBJ => draw_lobj(e, &mut fog),
                LRE_ATTACHMENT => draw_attachment(e, &mut light),
                LRE_CHARACTER => draw_character(e, &mut light),
                LRE_EFFECT => draw_effect(e),
                LRE_ITEM => {
                    let o = fld!(e, E_OBJECT, P);
                    draw_object(o, || unsafe { fld!(fld!(fld!(o, IO_ITEM, P), II_TYPE, P), IT_MESH, P) });
                }
                LRE_CONTAINER => {
                    let o = fld!(e, E_OBJECT, P);
                    draw_object(o, || unsafe {
                        let t = fld!(o, CT_MESH_ITEM_TYPE, i32) as isize * IT_SIZE as isize;
                        fld!((addr_of_mut!(item_types) as P).wrapping_offset(t), IT_MESH, P)
                    });
                }
                _ => {}
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_rank_light(l: P, a: P, n: *mut u32, weights: *mut f32, lights: *mut P) {
        count(C_LEVELRENDER_RANK_LIGHT);
        let radius = fld!(fld!(l, L_MESH, P), G_UNK30, f32);
        let len = fabsf(maths::len(maths::sub(fld!(l, L_CENTRE, V3), fld!(a, AL_POS, V3))));
        let dist = if w(len) - w(radius) < 0.0 { 0.0 } else { len - radius };
        let ranged = fld!(a, AL_HAS_RANGE, u8) != 0;
        let (near, far) = (fld!(a, AL_RANGE_NEAR, f32), fld!(a, AL_RANGE_FAR, f32));
        if ranged && dist > far {
            return;
        }
        let mut weight = ((w(fld!(a, AL_B, f32)) + w(fld!(a, AL_G, f32)) + w(fld!(a, AL_R, f32))) * w(fld!(a, AL_INTENSITY, f32))) as f32;
        if ranged && dist > near {
            weight = (w(weight) * ((w(far) - w(dist)) / (w(far) - w(near)))) as f32;
        }
        let mut i = 0u32;
        while i < *n {
            if weight > *weights.add(i as usize) {
                if *n < 16 {
                    *n += 1;
                }
                let mut j = 15usize;
                while j > i as usize {
                    *weights.add(j) = *weights.add(j - 1);
                    *lights.add(j) = *lights.add(j - 1);
                    j -= 1;
                }
                *weights.add(i as usize) = weight;
                *lights.add(i as usize) = a;
                return;
            }
            i += 1;
        }
        if *n < 16 {
            *weights.add(*n as usize) = weight;
            *lights.add(*n as usize) = a;
            *n += 1;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_lobj_collect_projections(index: c_int) -> u32 {
        count(C_LEVELRENDER_LOBJ_COLLECT_PROJECTIONS);
        let mut recs: [P; 0x40] = [null_mut(); 0x40];
        let mut n = 0;
        let l = lobj_at(index);
        if fld!(l, L_FLAGS, u32) & 0x400 == 0 {
            render_scene_cb_shadow_collect(l, recs.as_mut_ptr(), &mut n);
        }
        let r = render_scene_cb_decals_collect(l, recs.as_mut_ptr(), &mut n);
        render_scene_cb_project_records(index, recs.as_mut_ptr(), n);
        r as u32
    }

    // ---- The level's load and unload -------------------------------------------------------------------------------
    #[inline(always)]
    unsafe fn mempool_offset() -> u32 {
        fld!(addr_of_mut!(level_mempool), MP_OFFSET, u32)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_level_load() -> c_int {
        count(C_LEVELRENDER_LEVEL_LOAD);
        if num_detail_levels == 0 {
            rs_render_scene_detail_levels_parse_table();
        }
        let mut name = [0 as c_char; 0x28];
        render_scene_cb_strip_ext(name.as_mut_ptr(), fld!(addr_of_mut!(level_s3d), S3_FILENAME, *const c_char));
        detail_level_entry_index = -1;
        for i in 0..num_detail_levels {
            if _stricmp(name.as_ptr(), detail_level_at(i) as *const c_char) == 0 {
                detail_level_entry_index = i;
                rs_render_scene_options_apply_detail();
                break;
            }
        }
        render_scene_cb_decals_reset();
        render_scene_cb_face_marks_init();
        rs_render_scene_fog_set_low_camera_default();
        level_layer_snow = [1; LEVEL_NUM_LAYERS];
        levelrender_22fb6f6 = 0;
        fog_color_r = 0;
        fog_color_g = 0;
        level_layer_fog_far = [0.0; LEVEL_NUM_LAYERS];
        level_layer_fog_near = [0.0; LEVEL_NUM_LAYERS];
        fog_color_b = 0;
        render_scene_cb_create_vertex_buffer();
        rs_render_scene_levelrender_apply_lobj_detail_flag();
        if levelrender_lights_initialized == 0 {
            levelrender_lights_initialized = 1;
            for i in 0..16 {
                fld!(addr_of_mut!(levelrender_lights), i * AL_SIZE + AL_UNK55, u8) = 0;
            }
        }
        rs_render_scene_levelrender_clear_draw_lists();
        levelrender_num_level_lights = 0;
        levelrender_lobj_state_bytes = 0;
        render_scene_cb_mempool_level(true);
        let before = mempool_offset();
        levelrender_lobj_states = render_scene_cb_new_lobj_states(num_lobjs());
        render_scene_cb_mempool_level(false);
        levelrender_lobj_state_bytes = levelrender_lobj_state_bytes.wrapping_add(mempool_offset().wrapping_sub(before) as i32);
        for i in 0..num_lobjs() {
            let st = lobj_state(i);
            let f = fld!(st, LS_FLAGS, u32) & !(LRS_FADE_HIDDEN | LRS_FADE_MOVING | LRS_OCCLUDING | LRS_WAS_OCCLUDING);
            fld!(st, LS_FLAGS, u32) = f | LRS_ALPHA_MASK;
            fld!(st, LS_SEETHRU, u32) = 0;
            render_scene_cb_timer_set(st.add(LS_TIMER) as *mut i32, 0);
        }
        let s3d = addr_of_mut!(level_s3d) as P;
        for i in 0..fld!(s3d, S3_NUM_VIS, i32) {
            let set = fld!(s3d, S3_VIS, P).add(i as usize * VS_SIZE);
            if _strnicmp(cs!("$seethru"), fld!(set, VS_NAME, *const c_char), 8) != 0 {
                continue;
            }
            for j in 0..fld!(set, VS_COUNT, u16) as usize {
                fld!(lobj_state(*fld!(set, VS_INDICES, *const i32).add(j)), LS_SEETHRU, u32) = set as usize as u32;
            }
        }
        render_scene_cb_level_lights_setup();
        render_scene_cb_mempool_level(true);
        let before = mempool_offset();
        levelrender_lobj_glow_map = render_scene_cb_new_lobj_glows(num_lobjs());
        levelrender_lobj_state_bytes = levelrender_lobj_state_bytes.wrapping_add(mempool_offset().wrapping_sub(before) as i32);
        render_scene_cb_mempool_level(false);
        for i in 0..num_lobjs() {
            let l = lobj_at(i);
            let r = glow_ref(i);
            fld!(r, LG_OCCLUDER, i16) = -1;
            if fld!(l, L_FLAGS, u32) & 8 != 0 {
                let g = render_scene_cb_glow_add(l.add(L_CENTRE) as *const V3, fld!(fld!(l, L_MESH, P), G_UNK30, f32));
                fld!(r, LG_GLOW, i16) = g as i16;
            }
        }
        0
    }
    #[inline(always)]
    unsafe fn detail_level_at(i: i32) -> P {
        (addr_of_mut!(detail_levels) as P).wrapping_offset(i as isize * DL_SIZE)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_detail_levels_parse_table() {
        count(C_DETAIL_LEVELS_PARSE_TABLE);
        num_detail_levels = 0;
        let mut file = TextFileBuf([0; 0x58]);
        render_scene_cb_tf_ctor(&mut file);
        if render_scene_cb_tf_open(&mut file, cs!("detail_levels.tbl"), PATH_ANY) == 0 {
            let tf = addr_of_mut!(file) as P;
            while num_detail_levels < MAX_DETAIL_LEVELS && render_scene_cb_tf_peek(tf, cs!("\"")) {
                let d = detail_level_at(num_detail_levels);
                render_scene_cb_tf_string(tf, d as *mut c_char, 0x1e);
                fld!(d, DL_FOG_MULTIPLIER, f32) = render_scene_cb_tf_float(tf);
                let (medium, high) = if render_scene_cb_tf_accept(tf, cs!("+UnlockMedium")) {
                    (1, 1)
                } else if render_scene_cb_tf_accept(tf, cs!("+UnlockHigh")) {
                    (0, 1)
                } else {
                    (0, 0)
                };
                fld!(d, DL_UNLOCK_MEDIUM, u8) = medium;
                fld!(d, DL_UNLOCK_HIGH, u8) = high;
                fld!(d, DL_SMALL_MESH_CULLING, u8) = !render_scene_cb_tf_accept(tf, cs!("+NoSmallMeshCulling")) as u8;
                num_detail_levels += 1;
            }
        }
        render_scene_cb_tf_dtor(&mut file);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_apply_lobj_detail_flag() {
        count(C_LEVELRENDER_APPLY_LOBJ_DETAIL_FLAG);
        let off = opt_b(OPT_LIGHTMAPS_OFF);
        for i in 0..num_lobjs() {
            let f = lobj_at(i).add(L_FLAGS) as *mut u32;
            *f = if off { *f | 0x80000 } else { *f & !0x80000 };
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_level_unload() {
        count(C_LEVELRENDER_LEVEL_UNLOAD);
        fog_level_near_distance = 35.0;
        fog_level_far_distance = 50.0;
        fog_level_default_set = 0;
        levelrender_attach_count = 0;
        levelrender_sort_count = 0;
        render_scene_cb_glow_forget();
        levelrender_lobj_states = null_mut();
        render_scene_cb_free_vertex_buffer();
        fld!(addr_of_mut!(game_camera), CAM_HIGH_SUPPRESSED, u8) = 0;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_clear_draw_lists() {
        count(C_LEVELRENDER_CLEAR_DRAW_LISTS);
        levelrender_attach_count = 0;
        levelrender_sort_count = 0;
    }

    // ---- The fog -----------------------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_set_distances(near: f32, far: f32) {
        count(C_FOG_SET_DISTANCES);
        fog_far_distance = if far > 0.0 { far } else { fog_level_far_distance };
        fog_near_distance = if near > 0.0 { near } else { fog_level_near_distance };
        if !(w(fog_far_distance) > w(fog_near_distance) + 10.0) {
            fog_far_distance = fog_near_distance + 10.0;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_set_level_default(a: f32, b: f32) {
        count(C_FOG_SET_LEVEL_DEFAULT);
        if fog_level_default_set == 0 {
            fog_level_near_distance = a;
            fog_level_far_distance = b;
            fog_level_default_set = 1;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_restore_level_default() {
        count(C_FOG_RESTORE_LEVEL_DEFAULT);
        fog_near_distance = fog_level_near_distance;
        fog_far_distance = fog_level_far_distance;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_levelrender_get_flag_22fb6f7() -> bool {
        count(C_LEVELRENDER_GET_FLAG_22FB6F7);
        levelrender_flag_22fb6f7 != 0
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_get_near_current() -> f32 {
        count(C_FOG_GET_NEAR_CURRENT);
        if fog_fading != 0 {
            return ((1.0 - w(fog_fade_amount)) * w(fog_near_distance)) as f32;
        }
        fog_near_distance
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_get_far_current() -> f32 {
        count(C_FOG_GET_FAR_CURRENT);
        if fog_fading != 0 {
            let far = ((1.0 - w(fog_fade_amount)) * w(fog_far_distance)) as f32;
            return if 15.0 > far { 15.0 } else { far };
        }
        fog_far_distance
    }

    // ---- The .vis file -----------------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_load(level_name: *const c_char) -> c_int {
        count(C_LEVEL_VIS_LOAD);
        level_vis_cache_key = [0, 0];
        level_rendered_layer = -1;
        let mut name = [0 as c_char; 0x101];
        strncpy(name.as_mut_ptr(), level_name, 0x100);
        strncat(name.as_mut_ptr(), cs!(".vis"), 0x100);
        name[0x100] = 0;
        let mut file = TextFileBuf([0; 0x58]);
        render_scene_cb_tf_ctor(&mut file);
        if render_scene_cb_tf_open(&mut file, name.as_ptr(), path_internal) != 0 {
            rs_render_scene_level_vis_reset();
        } else {
            rs_render_scene_level_vis_parse(addr_of_mut!(file) as P);
            render_scene_cb_tf_close(&mut file);
        }
        render_scene_cb_tf_dtor(&mut file);
        0
    }
    #[inline(always)]
    unsafe fn layer_vis(i: i32) -> *mut LayerVis {
        (addr_of_mut!(level_layer_vis) as *mut LayerVis).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn vis_lists() -> *mut P {
        addr_of_mut!(level_vis_set_lists) as *mut P
    }
    #[inline(always)]
    unsafe fn vis_records() -> *mut P {
        addr_of_mut!(level_vis_set_records) as *mut P
    }
    #[inline(always)]
    unsafe fn vis_base() -> P {
        addr_of_mut!(level_vis_base) as P
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_parse(tf: P) {
        count(C_LEVEL_VIS_PARSE);
        for i in 0..LEVEL_NUM_LAYERS as i32 {
            *layer_vis(i) = LayerVis { count: 0, sets: vis_lists(), sets_high: vis_records() };
        }
        level_num_vis_sets = 0;
        let mut set_name = [0 as c_char; 0x44];
        let mut layer_name = [0 as c_char; 0x44];
        while render_scene_cb_tf_accept(tf, cs!("$vis_set")) {
            render_scene_cb_tf_string(tf, layer_name.as_mut_ptr(), 0x40);
            if _strnicmp(layer_name.as_ptr(), cs!("$layer"), 6) != 0 {
                return;
            }
            let number = atoi(layer_name.as_ptr().add(6));
            if number == 0 || number as u32 > LEVEL_NUM_LAYERS as u32 {
                return;
            }
            if level_num_vis_sets as u32 >= LEVEL_MAX_VIS_SETS {
                return;
            }
            let layer = number - 1;
            if render_scene_cb_tf_accept(tf, cs!("$high_camera")) {
                elem!(level_layer_vis_flags, layer, i32) = 1;
            } else {
                render_scene_cb_tf_accept(tf, cs!("$low_camera"));
                elem!(level_layer_vis_flags, layer, i32) = 0;
            }
            let r = layer_vis(layer);
            let n = level_num_vis_sets as usize;
            (*r).count = 1;
            (*r).sets = vis_lists().add(n);
            *vis_lists().add(n) = vis_base();
            (*r).sets_high = vis_records().add(n);
            *vis_records().add(n) = vis_base();
            level_num_vis_sets += 1;
            while render_scene_cb_tf_peek(tf, cs!("\"")) {
                render_scene_cb_tf_string(tf, set_name.as_mut_ptr(), 0x40);
                // (the C++ tests the layer's name again here: it cannot fail)
                let set = render_scene_cb_vis_record_find(set_name.as_ptr());
                if set.is_null() {
                    let mut line = [0 as c_char; 0x100];
                    sprintf!(line.as_mut_ptr(), cs!("could not find visibility selset %s, ignoring!\n"), set_name.as_ptr());
                    render_scene_cb_print(line.as_ptr());
                    continue;
                }
                let mut high_name = [0 as c_char; 0x4c];
                strncpy(high_name.as_mut_ptr(), set_name.as_ptr(), 4);
                strcpy(high_name.as_mut_ptr().add(4), cs!("HIGH"));
                strcat(high_name.as_mut_ptr(), set_name.as_ptr().add(4));
                let mut high = render_scene_cb_vis_record_find(high_name.as_ptr());
                if high.is_null() {
                    high = set;
                }
                if level_num_vis_sets as u32 >= LEVEL_MAX_VIS_SETS {
                    return;
                }
                *vis_records().add(level_num_vis_sets as usize) = high;
                *vis_lists().add(level_num_vis_sets as usize) = set;
                level_num_vis_sets += 1;
                (*r).count += 1;
            }
        }
        render_scene_cb_tf_expect(tf, cs!("$end"));
        if level_num_vis_sets == 0 {
            level_num_vis_sets = 1;
            *vis_lists() = vis_base();
            *vis_records() = vis_base();
        }
        for i in 0..LEVEL_NUM_LAYERS as i32 {
            if (*layer_vis(i)).count == 0 {
                *layer_vis(i) = LayerVis { count: 1, sets: vis_lists(), sets_high: vis_records() };
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_reset() {
        count(C_LEVEL_VIS_RESET);
        level_layer_vis_flags = [0; LEVEL_NUM_LAYERS];
        level_num_vis_sets = 1;
        *vis_lists() = vis_base();
        for i in 0..LEVEL_NUM_LAYERS as i32 {
            *layer_vis(i) = LayerVis { count: 1, sets: vis_lists(), sets_high: vis_lists() };
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_set_high_camera_default() {
        count(C_FOG_SET_HIGH_CAMERA_DEFAULT);
        if !(elem!(level_layer_fog_near, level_current_layer, f32) > 0.0) {
            fog_near_distance = 35.0;
            fog_far_distance = 50.0;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_set_low_camera_default() {
        count(C_FOG_SET_LOW_CAMERA_DEFAULT);
        if !(elem!(level_layer_fog_near, level_current_layer, f32) > 0.0) {
            fog_near_distance = 20.0;
            fog_far_distance = 30.0;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_set_color(r: c_int, g: c_int, b: c_int) {
        count(C_FOG_SET_COLOR);
        fog_color_r = r;
        fog_color_g = g;
        fog_color_b = b;
    }
    #[inline(always)]
    fn is_layer(layer: c_int) -> bool {
        layer >= 0 && layer < LEVEL_NUM_LAYERS as i32
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_set_layer(layer: c_int, a: f32, b: f32, r: c_int, g: c_int, bl: c_int) {
        count(C_FOG_SET_LAYER);
        if is_layer(layer) {
            elem!(level_layer_fog_near, layer, f32) = a;
            elem!(level_layer_fog_r, layer, u8) = r as u8;
            elem!(level_layer_fog_far, layer, f32) = b;
            elem!(level_layer_fog_g, layer, u8) = g as u8;
            elem!(level_layer_fog_b, layer, u8) = bl as u8;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_force_begin() {
        count(C_LEVEL_VIS_FORCE_BEGIN);
        elem!(level_vis_force_list, 0, P) = vis_base();
        level_vis_forced = 1;
        level_vis_force_count = 1;
        rs_render_scene_level_vis_invalidate();
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_invalidate() {
        count(C_LEVEL_VIS_INVALIDATE);
        level_rendered_layer = -1;
        level_vis_cache_key = [0, 0];
        level_vis_dirty = 1;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_force_reset() {
        count(C_LEVEL_VIS_FORCE_RESET);
        level_vis_force_count = 1;
        elem!(level_vis_force_list, 0, P) = vis_base();
        rs_render_scene_level_vis_invalidate();
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_force_add(name: *const c_char) {
        count(C_LEVEL_VIS_FORCE_ADD);
        if (level_vis_force_count as u32) < LEVEL_MAX_FORCED_VIS {
            let set = render_scene_cb_vis_record_find(name);
            if !set.is_null() {
                elem!(level_vis_force_list, level_vis_force_count, P) = set;
                level_vis_force_count += 1;
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_level_vis_force_end() {
        count(C_LEVEL_VIS_FORCE_END);
        level_vis_forced = 0;
        rs_render_scene_level_vis_invalidate();
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_layer_set_snow(layer: c_int, snow: bool) {
        count(C_FOG_LAYER_SET_SNOW);
        if is_layer(layer) {
            elem!(level_layer_snow, layer, u8) = snow as u8;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fog_layer_snow_allowed(layer: c_int) -> bool {
        count(C_FOG_LAYER_SNOW_ALLOWED);
        is_layer(layer) && elem!(level_layer_snow, layer, u8) != 0
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_fx_draw_flagged_particles() {
        count(C_FX_DRAW_FLAGGED_PARTICLES);
        let head = addr_of_mut!(fx_active_list) as P;
        let mut fx = fld!(head, FX_NEXT, P);
        while fx != head {
            let vi = fld!(fx, FX_INSTANCE, P);
            if !vi.is_null() {
                let mut em = p32(vi, VI_INSTS21C);
                let mut k = 0usize;
                while !em.is_null() {
                    if fld!(em, N21_FLAGS, u16) & 0x10 != 0 {
                        let base = render_scene_cb_effect_base((fld!(vi, VI_ID_BITS, u32) >> 9) as i32);
                        render_scene_cb_vif_draw(em, p32(base, VB_DESCS21C).add(k * VD_SIZE));
                        fld!(em, N21_FLAGS, u16) &= !0x10;
                    }
                    em = p32(em, N21_NEXT);
                    k += 1;
                    if em == p32(vi, VI_INSTS21C) {
                        break;
                    }
                }
            }
            fx = fld!(fx, FX_NEXT, P);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_overhead_label_slots_clear() {
        count(C_OVERHEAD_LABEL_SLOTS_CLEAR);
        overhead_label_slot_owner = [[null_mut(); 3]; 2];
    }

    // ---- The detail options ------------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_options_apply_detail() {
        count(C_OPTIONS_APPLY_DETAIL);
        render_scene_cb_bm_reduce(opt_i(OPT_TEXTURE_QUALITY) == 0);
        render_scene_cb_lights_detail(opt_i(OPT_DETAIL_24) == 2);
        render_scene_cb_lights_dynamic(opt_b(OPT_CFG_21));
        render_scene_cb_lights_max(match opt_i(OPT_DETAIL_24) {
            2 => 6,
            1 => 4,
            _ => 2,
        });
        rs_render_scene_levelrender_apply_lobj_detail_flag();
        rs_render_scene_detail_apply_level_settings();
        render_scene_cb_gr_set_antialias(opt_b(OPT_ANTIALIAS));
        render_scene_cb_gr_set_gamma(fld!(addr_of_mut!(Summoner_options), OPT_GAMMA, f32));
        fld!(addr_of_mut!(gr_screen), GRS_VSYNC, u8) = opt_b(OPT_CFG_34) as u8;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_render_scene_detail_apply_level_settings() {
        count(C_DETAIL_APPLY_LEVEL_SETTINGS);
        let d = detail_level_at(detail_level_entry_index);
        let quality = opt_i(OPT_FOG_QUALITY);
        let suppressed;
        if detail_level_entry_index >= 0 && quality != 0 {
            if quality == 1 {
                Gr_level_fog_multiplier = maths::half_multiplier(fld!(d, DL_FOG_MULTIPLIER, f32));
                suppressed = fld!(d, DL_UNLOCK_MEDIUM, u8) != 0;
            } else {
                Gr_level_fog_multiplier = fld!(d, DL_FOG_MULTIPLIER, f32);
                suppressed = fld!(d, DL_UNLOCK_HIGH, u8) != 0;
            }
        } else {
            Gr_level_fog_multiplier = 1.0;
            Small_mesh_threshold = 3.0;
            suppressed = false;
        }
        let cam = addr_of_mut!(game_camera) as P;
        fld!(cam, CAM_HIGH_SUPPRESSED, u8) = suppressed as u8;
        if detail_level_entry_index >= 0 {
            Small_mesh_threshold = if fld!(d, DL_SMALL_MESH_CULLING, u8) != 0 { 3.0 } else { 0.0 };
        }
        if !suppressed && fld!(cam, CAM_HIGH_REQUESTED, u8) != 0 {
            render_scene_cb_camera_set_mode(3);
        }
        if d3d_s3_depth != 0 {
            Gr_level_fog_multiplier = 1.0;
        }
    }
}
