//! Round 3 of the parallel Rust port (2026-12-14): the animation instances of Sum.exe (vsdk/character_instance.cpp,
//! 0x5194b0-0x51b6a1): the anim times and weights of one animated copy of a ca_character, the blended bone matrices
//! and their per-frame cache, the root motion and turn, the anim triggers, the speed slots. Notes:
//! src/rust/notes/character_instance.md.
//!
//! Each `rs_ci_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the unit (2026-12-14):
//! - an int that meets a float in an expression is converted straight to double (`cvtsi2sd`); an explicit `(float)`
//!   cast goes through float first (`cvtsi2ss`, `cvtss2sd`);
//! - the constants `1.0f / CI_TICKS_PER_FRAME` and `1.0f / CI_FRAMES_PER_SEC` are the binary's float constants
//!   (0x581d64, 0x581d60; D27670), the products in double;
//! - skeleton_get_bone_blend_weight: `(float)time / fade_in * w` in double, rounded once; `f > w` in double;
//! - advance_anim_time: `(int)(dt * scale)` truncates the double product;
//! - increment_tick: `rate += 1.0f / len * weight` and `phase += rate / total * dt` in double, rounded at the store;
//!   `floor((end - start) * phase)` takes the unrounded double product; clang tests `phase >= 1.0f` on the unrounded
//!   sum against 1 - 2^-25, which is the same as testing the stored float;
//! - process: `(int)(frames * 160)` truncates the double product;
//! - build_bone_matrices / get_root_velocity: `(10.0f - w) * 0.1f` in double (0.1f widened), rounded at the store;
//! - get_anim_time_left / get_anim_length / get_anim_elapsed: int times 0.00625 (double), rounded, then times 1/30
//!   (double), rounded;
//! - the vector operators round each component (one f32 operation); matrix43::transform's sums and vector3::len's
//!   sum of squares are in double; len is `(float)sqrt(...)`.
//! Everything else is one f32 operation per stored value.
//!
//! All data stays C++'s: the instance (`character_instance`, 0xe8 bytes in the 64-bit build), its four heap buffers,
//! the ca_character, its skeletons and mesh. The instance, skeleton, anim key track, skin, bone and .vim records are
//! `#[repr(C)]` mirrors with compile-time asserts (the same numbers are static_asserts in
//! src/decomp/include/engine/rust/character_instance_rust.h); ca_character and ca_mesh are read through byte offsets.
//! The `PTR32` fields of the file formats (skeleton, skin, vim) are 32-bit pointers: they are `u32` here, and an index
//! into them is added in 32 bits, as clang does with `__ptr32 __uptr`.
//!
//! Every call out of the unit goes through an `extern "C"` shim `rs_cb_ci_*` (src/decomp/modern/rust_character_instance.cpp):
//! the matrix, quaternion and vector functions of other units are called by their C names, whichever side runs them.
//! Calls between the unit's own functions are plain Rust calls. The two globals `ci_root_to_position` and `High_lod`
//! are read by their plain names.
//!
//! Undefined behaviour of the original, settled for the Rust builds (both sides; the C++ unit has the same change
//! under RUST_CHARACTER_INSTANCE), each counted in an event slot after the functions:
//! - blend_bone_keys with no nonzero weight (count 0) sets the bone from an uninitialised quaternion: identity here;
//! - build_bone_matrices with a zero weight sum writes `blend[action_anim]`, below the array when action_anim is -1:
//!   skipped when the index is outside the array;
//! - an anim index outside 0..num_anims (get_anim_root_speed with anim -1, the ai_think-stealth crash): counted, and
//!   the same out-of-range read is done, so the build crashes where the C++ does.
//!
//! `cargo test` builds only the pure arithmetic (`maths`) and its tests: the rest refers to C++ globals and shims that a
//! host test does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

// ---- The counters ---------------------------------------------------------------------------------------------------

pub const C_FREE_BUFFERS: usize = 0;
pub const C_ALLOC_BUFFERS: usize = 1;
pub const C_RESET_ANIMS: usize = 2;
pub const C_REWIND_ANIM: usize = 3;
pub const C_BLEND_BONE_KEYS: usize = 4;
pub const C_BUILD_BONE_MATRICES: usize = 5;
pub const C_BLEND_WEIGHT: usize = 6;
pub const C_ADVANCE_ANIM_TIME: usize = 7;
pub const C_INCREMENT_TICK: usize = 8;
pub const C_GET_ACTIVE_ANIMS: usize = 9;
pub const C_SETUP_MATRICES: usize = 10;
pub const C_SETUP_MATRICES_B: usize = 11;
pub const C_NOOP_1ARG: usize = 12;
pub const C_NOOP_2ARG: usize = 13;
pub const C_PROCESS: usize = 14;
pub const C_GET_ROOT_VELOCITY: usize = 15;
pub const C_GET_MOTION_DELTA: usize = 16;
pub const C_GET_ROOT_OFFSET: usize = 17;
pub const C_SUM_ROOT_VELOCITY: usize = 18;
pub const C_TAKE_TURN_DELTA: usize = 19;
pub const C_GET_TAG_POS: usize = 20;
pub const C_GET_BOUNDING_SPHERE: usize = 21;
pub const C_GET_BONE_BIND_INVERSE: usize = 22;
pub const C_SYSTEM_INIT_STUB: usize = 23;
pub const C_SYSTEM_CLOSE_STUB: usize = 24;
pub const C_SET_STATE_WEIGHT: usize = 25;
pub const C_START_ANIM: usize = 26;
pub const C_SET_ANIM_SPEED: usize = 27;
pub const C_GET_SET_TIME: usize = 28;
pub const C_GET_ANIM_TIME_LEFT: usize = 29;
pub const C_GET_ANIM_ELAPSED: usize = 30;
pub const C_GET_ANIM_LENGTH: usize = 31;
pub const C_CLEAR_STATE_ANIMS: usize = 32;
pub const C_CLEAR_ACTION_ANIMS: usize = 33;
pub const C_STOP_ANIM: usize = 34;
pub const C_GET_ANIM_ROOT_VELOCITY: usize = 35;
pub const C_GET_ANIM_ROOT_SPEED: usize = 36;
pub const C_ANIM_TRIGGER_HIT: usize = 37;
pub const C_PAGE_IN_TEXTURES: usize = 38;
pub const C_STUB_RET30: usize = 39;
pub const C_SET_POS: usize = 40;
pub const C_COMPUTE_BONE_MATRIX: usize = 41;
pub const C_GET_BONE_WORLD_TRANSFORM: usize = 42;
pub const C_GET_BONE_TRANSFORM: usize = 43;
pub const C_REPORT_MEMORY: usize = 44;
pub const C_SYSTEM_INIT: usize = 45;
pub const C_SYSTEM_CLOSE: usize = 46;
pub const C_SET_TINT: usize = 47;
pub const C_IMAX: usize = 48;
/// The functions (the glue's table has the same order).
pub const C_FN_COUNT: usize = 49;
/// Events: build_bone_matrices skipped `blend[action_anim]` with the index outside the array (the original writes
/// below it).
pub const E_BLEND_INDEX: usize = 49;
/// Events: blend_bone_keys set a bone from the never-written result quaternion (identity in the Rust builds).
pub const E_UNSET_QUAT: usize = 50;
/// Events: an anim index outside 0..num_anims was read (as the C++ reads it).
pub const E_ANIM_RANGE: usize = 51;
pub const C_COUNT: usize = 52;

rs_counters!(rs_character_instance_counters, CharacterInstanceCounters, C_COUNT);

// ---- The arithmetic (host-tested) ------------------------------------------------------------------------------------

/// The pure arithmetic of the unit, in the C++'s evaluation order and rounding.
pub mod maths {
    pub use crate::glue::{cvtt, floor_i32, sqrt_f64};

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }

    /// `1.0f / CI_TICKS_PER_FRAME` and `1.0f / CI_FRAMES_PER_SEC`: the binary's float constants (D27670).
    pub const PER_TICK: f64 = (1.0f64 / 160.0) as f32 as f64;
    pub const PER_FRAME: f64 = (1.0f64 / 30.0) as f32 as f64;

    /// skeleton_get_bone_blend_weight's ramp: `(float)num / den * w`, in double, rounded once.
    #[inline(always)]
    pub fn ramp(num: i32, den: i32, wv: i32) -> f32 {
        (w(num as f32) / den as f64 * wv as f64) as f32
    }

    /// `min(f, w)` as the binary's `f > w` (in double).
    #[inline(always)]
    pub fn cap(f: f32, wv: i32) -> f32 {
        if w(f) > wv as f64 {
            wv as f32
        } else {
            f
        }
    }

    /// advance_anim_time's step: `(int)(dt * scale)`.
    #[inline(always)]
    pub fn scaled_ticks(dt: i32, scale: f32) -> i32 {
        cvtt(dt as f64 * w(scale))
    }

    /// The ticks-to-seconds pair of get_anim_time_left / get_anim_length: `t = n * (1/160); t * (1/30)`.
    #[inline(always)]
    pub fn ticks_to_seconds(n: i32) -> f32 {
        let t = (n as f64 * PER_TICK) as f32;
        (w(t) * PER_FRAME) as f32
    }

    /// `(10.0f - w) * 0.1f`, rounded at the store.
    #[inline(always)]
    pub fn fade(bw: f32) -> f32 {
        ((10.0 - w(bw)) * w(0.1f32)) as f32
    }

    /// `rate += 1.0f / len * weight` (len an int).
    #[inline(always)]
    pub fn rate_step(rate: f32, len: i32, weight: f32) -> f32 {
        (w(rate) + 1.0 / len as f64 * w(weight)) as f32
    }

    /// `phase += rate / total * dt`.
    #[inline(always)]
    pub fn phase_step(phase: f32, rate: f32, total: f32, dt: i32) -> f32 {
        (w(phase) + w(rate) / w(total) * dt as f64) as f32
    }

    /// `(int)floor((end - start) * phase) + start`.
    #[inline(always)]
    pub fn phase_time(start: i32, end: i32, phase: f32) -> i32 {
        floor_i32(end.wrapping_sub(start) as f64 * w(phase)).wrapping_add(start)
    }

    /// process's ticks: `frames = frametime * 30` (stored), `(int)(frames * 160)`.
    #[inline(always)]
    pub fn frame_ticks(frametime: f32) -> i32 {
        let frames = (w(frametime) * 30.0) as f32;
        cvtt(w(frames) * 160.0)
    }

    /// vector3::len: `(float)sqrt(x * x + y * y + z * z)`, the sum in double.
    #[inline(always)]
    pub fn len(x: f32, y: f32, z: f32) -> f32 {
        sqrt_f64(w(x) * w(x) + w(y) * w(y) + w(z) * w(z)) as f32
    }

    /// One row of matrix43::transform: `v.x * m0 + v.y * m1 + v.z * m2 + m3`, in double.
    #[inline(always)]
    pub fn transform_row(vx: f32, vy: f32, vz: f32, m0: f32, m1: f32, m2: f32, m3: f32) -> f32 {
        (w(vx) * w(m0) + w(vy) * w(m1) + w(vz) * w(m2) + w(m3)) as f32
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::*;
    use super::*;
    use core::mem::{offset_of, size_of, MaybeUninit};
    use core::ptr::{addr_of, null_mut};

    // ---- The mirrors (64-bit layouts) -----------------------------------------------------------------------------

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    const Z3: V3 = V3 { x: 0.0, y: 0.0, z: 0.0 };
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Quat {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub w: f32,
    }
    /// matrix43: rotation rows m[0..2], position m[3].
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct M43 {
        pub m: [[f32; 3]; 4],
    }
    /// matrix (rvec, uvec, fvec).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Mat {
        pub v: [V3; 3],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct BoneCache {
        pub m: M43,
        pub frame: i32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Speed {
        pub anim: i32,
        pub scale: f32,
    }
    /// character_instance (64-bit: the five pointers are 8 bytes).
    #[repr(C)]
    pub struct Ci {
        pub speeds: [Speed; 5],
        pub pos: V3,
        pub _unk34: i32,
        pub _unk38: i32,
        pub character: *mut u8,
        pub times: *mut i32,
        pub weights: *mut f32,
        pub bone_cache: *mut BoneCache,
        pub skin_matrices: *mut M43,
        pub frame: i32,
        pub held_anim: i32,
        pub action_anim: i32,
        pub state_anim: i32,
        pub phase: f32,
        pub root_velocity: V3,
        pub motion_valid: u8,
        pub turn_from: f32,
        pub turn_to: f32,
        pub motion_cur: V3,
        pub motion_prev: V3,
        pub root_offset: V3,
        pub turn_start: f32,
        pub turn_end: f32,
        pub trigger_hit: [u8; 5],
        pub trigger_anim: i32,
        pub _unkb4: u8,
        pub lod: i32,
        pub _unkbc: f32,
        pub _unkc0: i32,
        pub _unkc4: f32,
        pub culled: u8,
        pub tint_r: u8,
        pub tint_g: u8,
        pub tint_b: u8,
    }
    const _: () = {
        assert!(size_of::<Ci>() == 232 && size_of::<BoneCache>() == 52 && size_of::<M43>() == 48);
        assert!(size_of::<Mat>() == 36 && size_of::<Quat>() == 16);
        assert!(offset_of!(Ci, pos) == 40 && offset_of!(Ci, character) == 64 && offset_of!(Ci, times) == 72);
        assert!(offset_of!(Ci, weights) == 80 && offset_of!(Ci, bone_cache) == 88 && offset_of!(Ci, skin_matrices) == 96);
        assert!(offset_of!(Ci, frame) == 104 && offset_of!(Ci, held_anim) == 108 && offset_of!(Ci, action_anim) == 112);
        assert!(offset_of!(Ci, state_anim) == 116 && offset_of!(Ci, phase) == 120 && offset_of!(Ci, root_velocity) == 124);
        assert!(offset_of!(Ci, motion_valid) == 136 && offset_of!(Ci, turn_from) == 140 && offset_of!(Ci, turn_to) == 144);
        assert!(offset_of!(Ci, motion_cur) == 148 && offset_of!(Ci, motion_prev) == 160 && offset_of!(Ci, root_offset) == 172);
        assert!(offset_of!(Ci, turn_start) == 184 && offset_of!(Ci, turn_end) == 188 && offset_of!(Ci, trigger_hit) == 192);
        assert!(offset_of!(Ci, trigger_anim) == 200 && offset_of!(Ci, _unkb4) == 204 && offset_of!(Ci, lod) == 208);
        assert!(offset_of!(Ci, _unkbc) == 212 && offset_of!(Ci, _unkc0) == 216 && offset_of!(Ci, _unkc4) == 220);
        assert!(offset_of!(Ci, culled) == 224 && offset_of!(Ci, tint_r) == 225 && offset_of!(Ci, tint_b) == 227);
    };

    #[repr(C)]
    pub struct Trigger {
        pub name: u32,
        pub time: i32,
    }
    /// skeleton (0xd0, a file format: PTR32 pointers).
    #[repr(C)]
    pub struct Skel {
        pub rot_keys: u32,
        pub pos_keys: u32,
        pub filename: [u8; 0x40],
        pub num_rot_keys: i32,
        pub num_pos_keys: i32,
        pub next: u32,
        pub prev: u32,
        pub name: u32,
        pub is_state: u8,
        pub root_rotation: u8,
        pub _pad5e: [u8; 2],
        pub start: i32,
        pub end: i32,
        pub root_disp: V3,
        pub root_rot: Quat,
        pub num_bones: i32,
        pub bone_weights: u32,
        pub tracks: u32,
        pub num_morph_frames: i32,
        pub num_morphs: i32,
        pub morph_ids: u32,
        pub morphs: u32,
        pub fade_in: i32,
        pub fade_out: i32,
        pub triggers: [Trigger; 5],
    }
    const _: () = {
        assert!(size_of::<Skel>() == 0xd0 && offset_of!(Skel, is_state) == 0x5c && offset_of!(Skel, root_rotation) == 0x5d);
        assert!(offset_of!(Skel, start) == 0x60 && offset_of!(Skel, end) == 0x64 && offset_of!(Skel, bone_weights) == 0x88);
        assert!(offset_of!(Skel, tracks) == 0x8c && offset_of!(Skel, fade_in) == 0xa0 && offset_of!(Skel, triggers) == 0xa8);
    };
    /// anim_track's size (the Rust only hands its address to the shims).
    const TRACK_SIZE: u32 = 0x2c;

    /// ca_skin (in the .vim block: PTR32 pointers).
    #[repr(C)]
    pub struct Skin {
        pub num_bones: i32,
        pub bones: u32,
        pub _unk08: i32,
        pub num_ext: i32,
        pub ext: u32,
        pub root_bone: i32,
    }
    #[repr(C)]
    pub struct Bone {
        pub name: [u8; 0x50],
        pub bind: M43,
        pub parent: i32,
        pub tag_offset: V3,
        pub tag_value: i32,
        pub base_pos: V3,
    }
    #[repr(C)]
    pub struct BoneExt {
        pub name: u32,
        pub m: M43,
        pub parent: i32,
    }
    /// vim (0x68, a file format).
    #[repr(C)]
    pub struct Vim {
        pub data_size: i32,
        pub data: u32,
        pub submeshes: u32,
        pub num_submeshes: u16,
        pub _pad0e: u16,
        pub textures: [i32; 6],
        pub num_textures: i32,
        pub flags: i32,
        pub num_vertices: i32,
        pub _unk34: i32,
        pub skin: Skin,
        pub center: V3,
        pub radius: f32,
        pub tags: u32,
        pub num_tags: i32,
    }
    const _: () = {
        assert!(size_of::<Skin>() == 0x18 && size_of::<Bone>() == 0xa0 && size_of::<BoneExt>() == 0x38);
        assert!(offset_of!(Bone, bind) == 0x50 && offset_of!(Bone, parent) == 0x80 && offset_of!(Bone, tag_offset) == 0x84);
        assert!(offset_of!(Bone, tag_value) == 0x90 && offset_of!(Bone, base_pos) == 0x94);
        assert!(offset_of!(BoneExt, m) == 4 && offset_of!(BoneExt, parent) == 0x34);
        assert!(size_of::<Vim>() == 0x68 && offset_of!(Vim, textures) == 0x10 && offset_of!(Vim, num_textures) == 0x28);
        assert!(offset_of!(Vim, skin) == 0x38 && offset_of!(Vim, center) == 0x50 && offset_of!(Vim, radius) == 0x5c);
    };

    // ca_character and ca_mesh (64-bit layouts; character_instance_rust.h asserts the same numbers).
    const CHR_NUM_ANIMS: usize = 72;
    const CHR_SKELETONS: usize = 88;
    const CHR_MESH: usize = 888;
    const MESH_SKIN: usize = 8;
    const MESH_VIM: usize = 48;

    const ANGLE_UNSET: u32 = 0xc479f99a;
    const MAX_BLEND: usize = 256;

    // ---- C++ outside the unit ---------------------------------------------------------------------------------------

    extern "C" {
        static ci_root_to_position: u8;
        static High_lod: u8;
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_vq_q_slerp")] fn rs_cb_ci_slerp(out: *mut Quat, a: *const Quat, b: *const Quat, t: f32);
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_matrix43_set")] fn rs_cb_ci_m43_set(m: *mut M43, q: *const Quat, p: *const V3);
        fn rs_cb_ci_m43_mul(out: *mut M43, a: *const M43, b: *const M43);
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_matrix43_get_rotation")] fn rs_cb_ci_m43_get_rotation(m: *const M43, out: *mut Mat);
        fn rs_cb_ci_m43_inverse(m: *const M43);
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_matrix_extract_angles")] fn rs_cb_ci_mat_extract_angles(m: *const Mat, p: *mut f32, b: *mut f32, h: *mut f32);
        fn rs_cb_ci_mat_mul(out: *mut Mat, a: *const Mat, b: *const Mat);
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_vq_v3_is_valid")] fn rs_cb_ci_v3_is_valid(v: *const V3) -> i32;
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_vq_v3_unrotate")] fn rs_cb_ci_v3_unrotate(v: *mut V3, m: *const Mat);
        fn rs_cb_ci_track_rotation(track: *mut u8, time: i32, out: *mut Quat);
        fn rs_cb_ci_track_position(track: *mut u8, time: i32, out: *mut V3);
        fn rs_cb_ci_skel_root_velocity(s: *mut Skel, out: *mut V3);
        fn rs_cb_ci_print_bad_bone(ch: *const u8);
        fn rs_cb_ci_null_anim(ch: *const u8, i: i32);
        fn rs_cb_ci_page_in(bm: i32);
        fn rs_cb_ci_progress();
        fn rs_cb_ci_mem_indent();
        fn rs_cb_ci_mem_unindent();
        fn rs_cb_ci_mem_is_verbose() -> i32;
        fn rs_cb_ci_mem_line_empty(label: *const u8);
        fn rs_cb_ci_mem_line_int(label: *const u8, value: i32);
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_skeleton_ca_init")] fn rs_cb_ci_ca_init(arg: i32);
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_skeleton_ca_init_globals")] fn rs_cb_ci_ca_init_globals();
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_skeleton_ca_close")] fn rs_cb_ci_ca_close();
        #[cfg_attr(feature = "retired_character_instance", link_name = "rs_skeleton_ca_close_globals")] fn rs_cb_ci_ca_close_globals();
        fn rs_cb_ci_new_bone_cache(n: i32) -> *mut BoneCache;
        fn rs_cb_ci_new_m43(n: i32) -> *mut M43;
        fn rs_cb_ci_new_ints(n: i32) -> *mut i32;
        fn rs_cb_ci_new_floats(n: i32) -> *mut f32;
        fn rs_cb_ci_delete_ints(p: *mut i32);
        fn rs_cb_ci_delete_floats(p: *mut f32);
        fn rs_cb_ci_delete_bone_cache(p: *mut BoneCache);
        fn rs_cb_ci_delete_m43(p: *mut M43);
    }

    // ---- Small helpers ----------------------------------------------------------------------------------------------

    /// A PTR32 pointer plus a byte offset, in 32 bits (clang's `__ptr32 __uptr` arithmetic).
    #[inline(always)]
    fn p32<T>(base: u32, index: i32, size: u32) -> *mut T {
        base.wrapping_add((index as u32).wrapping_mul(size)) as usize as *mut T
    }
    #[inline(always)]
    unsafe fn chr(ci: *const Ci) -> *mut u8 {
        (*ci).character
    }
    #[inline(always)]
    unsafe fn num_anims(ch: *const u8) -> i32 {
        *(ch.add(CHR_NUM_ANIMS) as *const i32)
    }
    /// character->skeletons[i] (a 64-bit pointer array; the index sign-extended).
    #[inline(always)]
    unsafe fn skel(ch: *const u8, i: i32) -> *mut Skel {
        *(ch.add(CHR_SKELETONS) as *const *mut Skel).offset(i as isize)
    }
    #[inline(always)]
    unsafe fn mesh(ch: *const u8) -> *mut u8 {
        *(ch.add(CHR_MESH) as *const *mut u8)
    }
    /// character->mesh->skin
    #[inline(always)]
    unsafe fn skin(ch: *const u8) -> *mut Skin {
        *(mesh(ch).add(MESH_SKIN) as *const *mut Skin)
    }
    #[inline(always)]
    unsafe fn vim(ch: *const u8) -> *mut Vim {
        *(mesh(ch).add(MESH_VIM) as *const *mut Vim)
    }
    #[inline(always)]
    unsafe fn bone(sk: *const Skin, i: i32) -> *mut Bone {
        p32((*sk).bones, i, size_of::<Bone>() as u32)
    }
    #[inline(always)]
    unsafe fn bone_weight(s: *const Skel, b: i32) -> u8 {
        *p32::<u8>((*s).bone_weights, b, 1)
    }
    #[inline(always)]
    unsafe fn track(s: *const Skel, b: i32) -> *mut u8 {
        p32((*s).tracks, b, TRACK_SIZE)
    }
    #[inline(always)]
    unsafe fn time_of(ci: *const Ci, a: i32) -> *mut i32 {
        (*ci).times.offset(a as isize)
    }
    #[inline(always)]
    unsafe fn weight_of(ci: *const Ci, a: i32) -> *mut f32 {
        (*ci).weights.offset(a as isize)
    }
    #[inline(always)]
    unsafe fn cache_of(ci: *const Ci, b: i32) -> *mut BoneCache {
        (*ci).bone_cache.offset(b as isize)
    }
    /// Counts an anim index outside 0..num_anims (the read is done anyway, as in the C++).
    #[inline(always)]
    unsafe fn note_anim(ch: *const u8, a: i32) {
        if a < 0 || a >= num_anims(ch) {
            count(E_ANIM_RANGE);
        }
    }

    #[inline(always)]
    fn vadd(a: V3, b: V3) -> V3 {
        V3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    fn vsub(a: V3, b: V3) -> V3 {
        V3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    #[inline(always)]
    fn vmul(a: V3, s: f32) -> V3 {
        V3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    #[inline(always)]
    fn get_position(m: &M43) -> V3 {
        V3 { x: m.m[3][0], y: m.m[3][1], z: m.m[3][2] }
    }
    #[inline(always)]
    fn set_position(m: &mut M43, v: V3) {
        m.m[3][0] = v.x;
        m.m[3][1] = v.y;
        m.m[3][2] = v.z;
    }
    /// matrix43(vector3(1, 0, 0), vector3(0, 1, 0), vector3(0, 0, 1), vector3(0, 0, 0)).
    const IDENTITY43: M43 = M43 { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]] };

    // ---- The unit -------------------------------------------------------------------------------------------------

    /// 0x519510 free_buffers (the argument is never read).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_free_buffers(ci: *mut Ci, _unused: i32) {
        count(C_FREE_BUFFERS);
        if !(*ci).times.is_null() {
            rs_cb_ci_delete_ints((*ci).times);
            (*ci).times = null_mut();
        }
        if !(*ci).weights.is_null() {
            rs_cb_ci_delete_floats((*ci).weights);
            (*ci).weights = null_mut();
        }
        if !(*ci).bone_cache.is_null() {
            rs_cb_ci_delete_bone_cache((*ci).bone_cache);
            (*ci).bone_cache = null_mut();
        }
        if !(*ci).skin_matrices.is_null() {
            rs_cb_ci_delete_m43((*ci).skin_matrices);
            (*ci).skin_matrices = null_mut();
        }
    }

    /// 0x519570 alloc_buffers.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_alloc_buffers(ci: *mut Ci) {
        alloc_buffers(ci)
    }
    unsafe fn alloc_buffers(ci: *mut Ci) {
        count(C_ALLOC_BUFFERS);
        let nb = (*skin(chr(ci))).num_bones;
        let anims = num_anims(chr(ci));
        if anims != 0 {
            (*ci).bone_cache = rs_cb_ci_new_bone_cache(nb);
            core::ptr::write_bytes((*ci).bone_cache as *mut u8, 0, (nb as isize as usize).wrapping_mul(size_of::<BoneCache>()));
            (*ci).skin_matrices = rs_cb_ci_new_m43(nb);
            core::ptr::write_bytes((*ci).skin_matrices as *mut u8, 0, (nb as isize as usize).wrapping_mul(size_of::<M43>()));
            (*ci).times = rs_cb_ci_new_ints(100);
            (*ci).weights = rs_cb_ci_new_floats(100);
            core::ptr::write_bytes((*ci).weights as *mut u8, 0, 400);
            let ch = chr(ci);
            let n = num_anims(ch);
            for i in 0..n {
                *time_of(ci, i) = (*skel(ch, i)).start;
            }
        }
    }

    /// 0x519850 reset_anims (clears 100 bytes of weights: the first 25).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_reset_anims(ci: *mut Ci, clear_weights: bool) {
        count(C_RESET_ANIMS);
        if (*ci).weights.is_null() {
            alloc_buffers(ci);
        }
        if clear_weights {
            core::ptr::write_bytes((*ci).weights as *mut u8, 0, 100);
            let ch = chr(ci);
            let n = num_anims(ch);
            if n > 0 {
                let t = (*ci).times;
                for i in 0..n {
                    *t.offset(i as isize) = (*skel(ch, i)).start;
                }
            }
        }
    }

    /// 0x5198a0 rewind_anim.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_rewind_anim(ci: *mut Ci, anim: i32) {
        count(C_REWIND_ANIM);
        *weight_of(ci, anim) = 0.0;
        *time_of(ci, anim) = (*skel(chr(ci), anim)).start;
    }

    /// 0x5198d0 blend_bone_keys.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_blend_bone_keys(
        _ci: *mut Ci, out: *mut M43, rots: *const Quat, positions: *const V3, weights: *const f32, n: i32,
    ) {
        blend_bone_keys(out, rots, positions, weights, n)
    }
    unsafe fn blend_bone_keys(out: *mut M43, rots: *const Quat, positions: *const V3, weights: *const f32, n: i32) {
        count(C_BLEND_BONE_KEYS);
        // Identity: the Rust builds' value for the original's uninitialised result (see the module comment).
        let mut result = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let mut q = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let mut p = Z3;
        let mut total = 0.0f32;
        match n {
            1 => rs_cb_ci_m43_set(out, rots, positions),
            2 => {
                let mut q2 = MaybeUninit::<Quat>::uninit();
                rs_cb_ci_slerp(q2.as_mut_ptr(), rots, rots.add(1), *weights.add(1));
                let p2 = vadd(vmul(*positions, *weights), vmul(*positions.add(1), *weights.add(1)));
                rs_cb_ci_m43_set(out, q2.as_ptr(), &p2);
            }
            _ => {
                let mut written = false;
                for i in 0..n.max(0) as usize {
                    let wt = *weights.add(i);
                    if wt != 0.0 {
                        total += wt;
                        rs_cb_ci_slerp(&mut result, &q, rots.add(i), wt / total);
                        p = vadd(p, vmul(*positions.add(i), wt));
                        q = result;
                        written = true;
                    }
                }
                if !written {
                    count(E_UNSET_QUAT);
                }
                rs_cb_ci_m43_set(out, &result, &p);
            }
        }
        if (*out).m[0][0] == 0.0 {
            (*out).m[0][0] = 0.000001;
        }
    }

    /// 0x519ac0 build_bone_matrices.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_build_bone_matrices(ci: *mut Ci, out: *mut M43, bone: i32, n: i32, anims: *const u8) {
        build_bone_matrices(ci, out, bone, n, anims)
    }
    unsafe fn build_bone_matrices(ci: *mut Ci, out: *mut M43, b: i32, n: i32, anims: *const u8) {
        count(C_BUILD_BONE_MATRICES);
        if b < 0 {
            *out = IDENTITY43;
            return;
        }
        let ch = chr(ci);
        let sk = skin(ch);
        if b >= (*sk).num_bones {
            if b.wrapping_sub((*sk).num_bones) >= (*sk).num_ext {
                rs_cb_ci_print_bad_bone(ch);
            }
            let sk = skin(chr(ci));
            let k = b.wrapping_sub((*sk).num_bones);
            if k >= (*sk).num_ext {
                *out = IDENTITY43;
                return;
            }
            let ext: *mut BoneExt = p32((*sk).ext, k, size_of::<BoneExt>() as u32);
            let mut parent_m = MaybeUninit::<M43>::uninit();
            build_bone_matrices(ci, parent_m.as_mut_ptr(), (*ext).parent, n, anims);
            let sk = skin(chr(ci));
            let ext: *mut BoneExt = p32((*sk).ext, b.wrapping_sub((*sk).num_bones), size_of::<BoneExt>() as u32);
            rs_cb_ci_m43_mul(out, addr_of!((*ext).m), parent_m.as_ptr());
            return;
        }

        let cache = cache_of(ci, b);
        if (*cache).frame == (*ci).frame {
            *out = (*cache).m;
            return;
        }

        let aa = (*ci).action_anim;
        let action_fade = aa > -1 && *weight_of(ci, aa) != 0.0;
        let mut total = 0.0f32;
        let mut rots = MaybeUninit::<[Quat; MAX_BLEND]>::uninit();
        let mut positions = MaybeUninit::<[V3; MAX_BLEND]>::uninit();
        let mut blend = MaybeUninit::<[f32; MAX_BLEND]>::uninit();
        let mut used = MaybeUninit::<[u8; MAX_BLEND]>::uninit();
        let rots = rots.as_mut_ptr() as *mut Quat;
        let positions = positions.as_mut_ptr() as *mut V3;
        let blend = blend.as_mut_ptr() as *mut f32;
        let used = used.as_mut_ptr() as *mut u8;

        let mut k = 0usize;
        for i in 0..n.max(0) as usize {
            let a = *anims.add(i) as i32;
            let mut f = 1.0f32;
            if action_fade {
                let action = skel(ch, (*ci).action_anim);
                if (*action).root_rotation != 0 && (*skin(chr(ci))).root_bone == b {
                    if a != (*ci).action_anim {
                        f = 0.0;
                    }
                } else {
                    f = fade(blend_weight(action, b, *time_of(ci, (*ci).action_anim)));
                }
            }
            let s = skel(chr(ci), a);
            if (*s).is_state != 0 {
                f = (w(f) * bone_weight(s, b) as f64) as f32;
            } else if a == (*ci).held_anim {
                f = 10.0;
            } else {
                f = blend_weight(skel(ch, a), b, *time_of(ci, a));
            }
            f *= *weight_of(ci, a);
            total += f;
            if f != 0.0 {
                *blend.add(k) = f;
                *used.add(k) = a as u8;
                k += 1;
            }
        }
        if total <= 0.0 {
            total = 1.0;
            let aa = (*ci).action_anim;
            if aa >= 0 && (aa as usize) < MAX_BLEND {
                *blend.add(aa as usize) = 1.0;
            } else {
                count(E_BLEND_INDEX);
            }
        }

        let inv = 1.0f32 / total;
        for j in 0..k {
            *blend.add(j) *= inv;
            let a = *used.add(j) as i32;
            rs_cb_ci_track_rotation(track(skel(ch, a), b), *time_of(ci, a), rots.add(j));
            rs_cb_ci_track_position(track(skel(ch, a), b), *time_of(ci, a), positions.add(j));
        }

        let mut m = MaybeUninit::<M43>::uninit();
        blend_bone_keys(m.as_mut_ptr(), rots, positions, blend, k as i32);
        let mut m = m.assume_init();
        let parent = (*bone(skin(chr(ci)), b)).parent;
        if parent > -1 {
            let mut parent_m = MaybeUninit::<M43>::uninit();
            build_bone_matrices(ci, parent_m.as_mut_ptr(), parent, n, anims);
            let mut prod = MaybeUninit::<M43>::uninit();
            rs_cb_ci_m43_mul(prod.as_mut_ptr(), &m, parent_m.as_ptr());
            (*cache_of(ci, b)).m = prod.assume_init();
        } else {
            let root = get_position(&m);
            if ci_root_to_position != 0 {
                set_position(&mut m, vadd((*ci).pos, root));
            } else {
                let aa = (*ci).action_anim;
                if aa > -1 && (*skel(ch, aa)).root_rotation != 0 {
                    let mut rot = MaybeUninit::<Mat>::uninit();
                    rs_cb_ci_m43_get_rotation(&m, rot.as_mut_ptr());
                    let (mut p, mut bb, mut h) = (0.0f32, 0.0f32, 0.0f32);
                    rs_cb_ci_mat_extract_angles(rot.as_ptr(), &mut p, &mut bb, &mut h);
                    if (*ci).turn_start.to_bits() == ANGLE_UNSET {
                        (*ci).turn_start = 0.0;
                    }
                    (*ci).turn_end = h;
                }
                (*ci).motion_cur = (*ci).motion_prev;
                (*ci).motion_prev = root;
                (*ci).motion_prev.y = 0.0;
                if (*ci).motion_valid == 0 {
                    (*ci).motion_valid = 1;
                    (*ci).motion_cur = (*ci).motion_prev;
                }
                (*ci).pos.y += root.y;
                set_position(&mut m, (*ci).pos);
            }
            (*ci).pos = Z3;
            (*cache_of(ci, b)).m = m;
        }
        let c = cache_of(ci, b);
        (*c).frame = (*ci).frame;
        *out = (*c).m;
    }

    /// 0x51a130 skeleton_get_bone_blend_weight.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_skeleton_get_bone_blend_weight(s: *mut Skel, b: i32, time: i32) -> f32 {
        blend_weight(s, b, time)
    }
    unsafe fn blend_weight(s: *const Skel, b: i32, time: i32) -> f32 {
        count(C_BLEND_WEIGHT);
        let mut wv = bone_weight(s, b) as i32;
        if wv == 0 {
            return 0.0;
        }
        if (*s).is_state == 0 {
            wv = 10;
        }
        let time = time.wrapping_sub((*s).start);
        let len = (*s).end.wrapping_sub((*s).start);
        let fade_in = (*s).fade_in;
        let fade_out = (*s).fade_out;
        let f = if time < fade_in {
            ramp(time, fade_in, wv)
        } else if time > len.wrapping_sub(fade_out) {
            ramp(len.wrapping_sub(time), fade_out, wv)
        } else {
            wv as f32
        };
        cap(f, wv)
    }

    /// 0x51a1e0 advance_anim_time.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_advance_anim_time(ci: *mut Ci, anim: i32, dt: i32) {
        advance_anim_time(ci, anim, dt)
    }
    unsafe fn advance_anim_time(ci: *mut Ci, anim: i32, dt: i32) {
        count(C_ADVANCE_ANIM_TIME);
        let mut scale = 1.0f32;
        for i in 0..5 {
            if (*ci).speeds[i].anim == anim {
                scale = (*ci).speeds[i].scale;
                break;
            }
        }
        let t = time_of(ci, anim);
        *t = (*t).wrapping_add(scaled_ticks(dt, scale));
    }

    /// 0x51a230 increment_tick (the profile_label local is an empty inline: nothing to port).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_increment_tick(ci: *mut Ci, dt: i32) {
        increment_tick(ci, dt)
    }
    unsafe fn increment_tick(ci: *mut Ci, dt: i32) {
        count(C_INCREMENT_TICK);
        let num = num_anims(chr(ci));
        let skels = chr(ci).add(CHR_SKELETONS) as *const *mut Skel;
        let sk = |i: i32| *skels.offset(i as isize);
        let mut anims = [0u8; 8];
        let mut lengths = [0i32; MAX_BLEND];
        let mut max_weight = 0.0f32;
        let mut rate = 0.0f32;
        let mut total = 0.0f32;

        (*ci).trigger_anim = -1;
        let n = get_active_anims(ci, anims.as_mut_ptr());
        let mut scratch = MaybeUninit::<M43>::uninit();
        build_bone_matrices(ci, scratch.as_mut_ptr(), (*skin(chr(ci))).root_bone, n, anims.as_ptr());

        let lp = lengths.as_mut_ptr();
        let len_at = |i: i32| lp.offset(i as isize);
        for i in 0..num {
            let s = sk(i);
            *len_at(i) = (*s).end.wrapping_sub((*s).start);
            if ((*len_at(i)) as f32) < 1440.0 {
                *len_at(i) = 4800;
            }
            if (*s).is_state != 0 {
                rate = rate_step(rate, *len_at(i), *weight_of(ci, i));
                total += *weight_of(ci, i);
                if *weight_of(ci, i) > max_weight {
                    (*ci).trigger_anim = i;
                    max_weight = *weight_of(ci, i);
                }
            }
        }

        if total != 0.0 {
            let mut wrapped = false;
            (*ci).phase = phase_step((*ci).phase, rate, total, dt);
            if (*ci).phase >= 1.0 {
                wrapped = true;
                loop {
                    (*ci).phase -= 1.0;
                    if !((*ci).phase >= 1.0) {
                        break;
                    }
                }
            }
            for i in 0..num {
                let s = sk(i);
                if (*s).is_state != 0 {
                    let old_time = *time_of(ci, i);
                    if *weight_of(ci, i) != 0.0 {
                        *time_of(ci, i) = phase_time((*s).start, (*s).end, (*ci).phase);
                    }
                    if i == (*ci).trigger_anim {
                        for k in 0..5 {
                            let t = (*s).triggers[k].time;
                            let now = *time_of(ci, i);
                            if (now >= t && t > old_time) || (wrapped && (t > old_time || t < now)) {
                                (*ci).trigger_hit[k] = 1;
                            }
                        }
                    }
                } else if *weight_of(ci, i) != 0.0 {
                    advance_anim_time(ci, i, dt);
                    if (*ci).action_anim == -1 {
                        (*ci).turn_from = 0.0;
                        (*ci).turn_to = 0.0;
                        (*ci).action_anim = i;
                    } else {
                        let root = (*skin(chr(ci))).root_bone;
                        let wi = blend_weight(sk(i), root, *time_of(ci, i));
                        let aa = (*ci).action_anim;
                        let root = (*skin(chr(ci))).root_bone;
                        let wa = blend_weight(sk(aa), root, *time_of(ci, aa));
                        if wi > wa {
                            (*ci).turn_from = 0.0;
                            (*ci).turn_to = 0.0;
                            (*ci).action_anim = i;
                        }
                    }
                }
            }
        } else {
            (*ci).phase = 0.0;
            for i in 0..num {
                if (*sk(i)).is_state == 0 && *weight_of(ci, i) != 0.0 {
                    advance_anim_time(ci, i, dt);
                }
            }
        }

        for i in 0..num {
            let s = sk(i);
            if (*s).is_state == 0 && *time_of(ci, i) >= (*s).end {
                if i == (*ci).held_anim {
                    *time_of(ci, i) = (*s).end;
                } else {
                    if i == (*ci).action_anim {
                        (*ci).action_anim = -1;
                    }
                    if *weight_of(ci, i) != 0.0 && (*skel(chr(ci), i)).root_rotation != 0 {
                        (*ci).turn_from = (*ci).turn_start;
                        (*ci).turn_to = (*ci).turn_end;
                        (*ci).turn_start = f32::from_bits(ANGLE_UNSET);
                        (*ci).turn_end = f32::from_bits(ANGLE_UNSET);
                    }
                    *weight_of(ci, i) = 0.0;
                    *time_of(ci, i) = (*s).end;
                    if i == (*ci).action_anim {
                        (*ci).action_anim = -1;
                    }
                }
                for k in 0..5 {
                    if (*ci).speeds[k].anim == i {
                        (*ci).speeds[k].anim = -1;
                        (*ci).speeds[k].scale = 1.0;
                    }
                }
            }
            if *time_of(ci, i) > (*s).end {
                *time_of(ci, i) = (*s).end;
            }
            if *time_of(ci, i) < (*s).start {
                *time_of(ci, i) = (*s).start;
            }
        }
    }

    /// 0x51a6a0 get_active_anims (static, cdecl): the first 8 anims with a nonzero weight.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_active_anims(ci: *mut Ci, out: *mut u8) -> i32 {
        get_active_anims(ci, out)
    }
    unsafe fn get_active_anims(ci: *mut Ci, out: *mut u8) -> i32 {
        count(C_GET_ACTIVE_ANIMS);
        let mut n = 0i32;
        let num = num_anims(chr(ci));
        let mut wp = (*ci).weights;
        let mut i = 0i32;
        while i < num {
            if *wp != 0.0 {
                *out.offset(n as isize) = i as u8;
                n += 1;
                if n == 8 {
                    break;
                }
            }
            wp = wp.add(1);
            i += 1;
        }
        n
    }

    /// 0x51a6f0 setup_matrices (the results are dropped).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_setup_matrices(ci: *mut Ci) {
        count(C_SETUP_MATRICES);
        let mut anims = [0u8; 8];
        let n = get_active_anims(ci, anims.as_mut_ptr());
        let nb = (*skin(chr(ci))).num_bones;
        for i in 0..nb {
            let mut m = MaybeUninit::<M43>::uninit();
            build_bone_matrices(ci, m.as_mut_ptr(), i, n, anims.as_ptr());
        }
    }

    /// 0x51a780 setup_matrices_b: skin_matrices[i] = bind * bone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_setup_matrices_b(ci: *mut Ci) {
        count(C_SETUP_MATRICES_B);
        if (*ci).culled != 0 {
            return;
        }
        let mut anims = [0u8; 8];
        let n = get_active_anims(ci, anims.as_mut_ptr());
        let sk = skin(chr(ci));
        let bones_base = (*sk).bones;
        let nb = (*sk).num_bones;
        for i in 0..nb {
            let mut m = MaybeUninit::<M43>::uninit();
            build_bone_matrices(ci, m.as_mut_ptr(), i, n, anims.as_ptr());
            let bn: *mut Bone = p32(bones_base, i, size_of::<Bone>() as u32);
            let mut prod = MaybeUninit::<M43>::uninit();
            rs_cb_ci_m43_mul(prod.as_mut_ptr(), addr_of!((*bn).bind), m.as_ptr());
            *(*ci).skin_matrices.offset(i as isize) = prod.assume_init();
        }
    }

    /// 0x51a870 ca_noop_1arg (empty).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_noop_1arg(_ci: *mut Ci, _frametime: f32) {
        count(C_NOOP_1ARG);
    }

    /// 0x51a880 ca_noop_2arg (empty).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_noop_2arg(_ci: *mut Ci, _a: i32, _b: i32) {
        count(C_NOOP_2ARG);
    }

    /// 0x51a890 process.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_process(ci: *mut Ci, frametime: f32, is_culled: bool, new_lod: i32) {
        count(C_PROCESS);
        (*ci).lod = new_lod;
        if High_lod != 0 {
            (*ci).lod = 0;
        }
        (*ci).frame = (*ci).frame.wrapping_add(1);
        if (*ci).frame > 100 {
            (*ci).frame = 0;
        }
        increment_tick(ci, frame_ticks(frametime));
        (*ci).culled = is_culled as u8;
        count(C_NOOP_1ARG);
    }

    /// 0x51a950 get_root_velocity (returns &root_velocity).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_root_velocity(ci: *mut Ci) -> *const V3 {
        get_root_velocity(ci)
    }
    unsafe fn get_root_velocity(ci: *mut Ci) -> *const V3 {
        count(C_GET_ROOT_VELOCITY);
        (*ci).root_velocity = Z3;
        let mut total = 0.0f32;
        let mut state_scale = 1.0f32;
        let aa = (*ci).action_anim;
        if aa > -1 && *weight_of(ci, aa) != 0.0 {
            state_scale = fade(blend_weight(skel(chr(ci), aa), (*skin(chr(ci))).root_bone, *time_of(ci, aa)));
        }
        let mut i = 0i32;
        while i < num_anims(chr(ci)) {
            let mut v = MaybeUninit::<V3>::uninit();
            rs_cb_ci_skel_root_velocity(skel(chr(ci), i), v.as_mut_ptr());
            let v = v.assume_init();
            if i != (*ci).held_anim || *time_of(ci, i) < (*skel(chr(ci), i)).end {
                let wt = if (*skel(chr(ci), i)).is_state != 0 {
                    state_scale * *weight_of(ci, i)
                } else {
                    blend_weight(skel(chr(ci), i), (*skin(chr(ci))).root_bone, *time_of(ci, i)) * *weight_of(ci, i)
                };
                total += wt;
                (*ci).root_velocity = vadd((*ci).root_velocity, vmul(v, wt));
            }
            i += 1;
        }
        if total != 0.0 {
            let s = 1.0f32 / total;
            (*ci).root_velocity = vmul((*ci).root_velocity, s);
        }
        addr_of!((*ci).root_velocity)
    }

    /// 0x51aab0 get_motion_delta.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_motion_delta(ci: *mut Ci, out: *mut V3, dt: f32) {
        count(C_GET_MOTION_DELTA);
        let delta = if (*ci).motion_valid == 0 {
            Z3
        } else {
            let mut d = vsub((*ci).motion_prev, (*ci).motion_cur);
            let mp = (*ci).motion_prev;
            (*ci).root_offset = V3 { x: -mp.x, y: -mp.y, z: -mp.z };
            d = vadd(d, vmul(*get_root_velocity(ci), dt));
            if rs_cb_ci_v3_is_valid(&d) == 0 {
                let a = vsub((*ci).motion_prev, (*ci).motion_cur);
                d = vadd(a, vmul(*get_root_velocity(ci), dt));
            }
            d
        };
        *out = delta;
    }

    /// 0x51abb0 get_root_offset.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_root_offset(ci: *mut Ci, out: *mut V3, _unused: f32) {
        count(C_GET_ROOT_OFFSET);
        *out = (*ci).root_offset;
    }

    /// 0x51abd0 sum_root_velocity (a NULL skeleton is the fatal error of line 1435).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_sum_root_velocity(ci: *mut Ci, out: *mut V3) {
        count(C_SUM_ROOT_VELOCITY);
        (*ci).root_velocity = Z3;
        let mut i = 0i32;
        while i < num_anims(chr(ci)) {
            if skel(chr(ci), i).is_null() {
                rs_cb_ci_null_anim(chr(ci), i);
            }
            let s = skel(chr(ci), i);
            if (*s).is_state != 0 {
                let mut v = MaybeUninit::<V3>::uninit();
                rs_cb_ci_skel_root_velocity(s, v.as_mut_ptr());
                let v = v.assume_init();
                if i != (*ci).held_anim || *time_of(ci, i) < (*skel(chr(ci), i)).end {
                    (*ci).root_velocity = vadd((*ci).root_velocity, vmul(v, *weight_of(ci, i)));
                }
            }
            i += 1;
        }
        *out = (*ci).root_velocity;
    }

    /// 0x51acb0 take_turn_delta: quaternion (0, 0, 0, to - from), then both cleared.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_take_turn_delta(ci: *mut Ci, out: *mut Quat, _unused: f32) {
        count(C_TAKE_TURN_DELTA);
        let d = (*ci).turn_to - (*ci).turn_from;
        (*ci).turn_to = 0.0;
        (*ci).turn_from = 0.0;
        *out = Quat { x: 0.0, y: 0.0, z: 0.0, w: d };
    }

    /// 0x51ad00 get_tag_pos.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_tag_pos(ci: *mut Ci, out: *mut V3, value: *mut i32, b: i32) {
        count(C_GET_TAG_POS);
        if b >= (*skin(chr(ci))).num_bones {
            *out = Z3;
            *value = 0;
            return;
        }
        let m = (*cache_of(ci, b)).m;
        let bn = bone(skin(chr(ci)), b);
        let v = (*bn).tag_offset;
        let mm = &m.m;
        *out = V3 {
            x: transform_row(v.x, v.y, v.z, mm[0][0], mm[1][0], mm[2][0], mm[3][0]),
            y: transform_row(v.x, v.y, v.z, mm[0][1], mm[1][1], mm[2][1], mm[3][1]),
            z: transform_row(v.x, v.y, v.z, mm[0][2], mm[1][2], mm[2][2], mm[3][2]),
        };
        *value = (*bone(skin(chr(ci)), b)).tag_value;
    }

    /// 0x51adc0 get_bounding_sphere.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_bounding_sphere(ci: *mut Ci, center: *mut V3, radius: *mut f32) {
        count(C_GET_BOUNDING_SPHERE);
        *center = (*vim(chr(ci))).center;
        *radius = (*vim(chr(ci))).radius;
    }

    /// 0x51ae00 get_bone_bind_inverse (the inverse is computed and dropped).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_bone_bind_inverse(ci: *mut Ci, _u1: i32, _u2: i32, out_pos: *mut V3, m: *mut M43, b: i32) {
        count(C_GET_BONE_BIND_INVERSE);
        *out_pos = (*bone(skin(chr(ci)), b)).base_pos;
        *m = (*cache_of(ci, b)).m;
        rs_cb_ci_m43_inverse(m);
    }

    /// 0x51ae70 ca_system_init_stub (empty).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_system_init_stub() {
        count(C_SYSTEM_INIT_STUB);
    }

    /// 0x51ae80 ca_system_close_stub (empty).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_system_close_stub() {
        count(C_SYSTEM_CLOSE_STUB);
    }

    /// 0x51ae90 set_state_weight.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_set_state_weight(ci: *mut Ci, anim: i32, weight: f32) {
        count(C_SET_STATE_WEIGHT);
        let s = skel(chr(ci), anim);
        if !s.is_null() && (*s).is_state != 0 {
            *weight_of(ci, anim) = weight;
            if weight > 0.0 {
                (*ci).state_anim = anim;
            } else if (*ci).state_anim == anim {
                (*ci).state_anim = -1;
            }
        }
    }

    /// 0x51aee0 start_anim (a speed other than 1 goes into every free slot: no break).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_start_anim(ci: *mut Ci, anim: i32, weight: f32, held: bool, speed: f32) {
        count(C_START_ANIM);
        stop_anim(ci, anim);
        *weight_of(ci, anim) = weight;
        let s = skel(chr(ci), anim);
        *time_of(ci, anim) = (*s).start;
        if held {
            (*ci).held_anim = anim;
        }
        if (*ci).action_anim == -1 {
            (*ci).action_anim = anim;
            (*ci).turn_from = 0.0;
            (*ci).turn_to = 0.0;
        }
        if (*s).root_rotation != 0 {
            (*ci).turn_start = f32::from_bits(ANGLE_UNSET);
            (*ci).turn_end = f32::from_bits(ANGLE_UNSET);
        }
        if speed != 1.0 {
            for i in 0..5 {
                if (*ci).speeds[i].anim == -1 {
                    (*ci).speeds[i].anim = anim;
                    (*ci).speeds[i].scale = speed;
                }
            }
        }
    }

    /// 0x51af70 set_anim_speed.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_set_anim_speed(ci: *mut Ci, anim: i32, scale: f32) {
        count(C_SET_ANIM_SPEED);
        if get_anim_time_left(ci, anim) != 0.0 {
            let mut free_slot = -1i32;
            for i in 0..5 {
                if (*ci).speeds[i].anim == anim {
                    (*ci).speeds[i].scale = scale;
                    return;
                }
                if (*ci).speeds[i].anim == -1 && free_slot == -1 {
                    free_slot = i as i32;
                }
            }
            if free_slot != -1 {
                (*ci).speeds[free_slot as usize].anim = anim;
                (*ci).speeds[free_slot as usize].scale = scale;
            }
        }
    }

    /// 0x51afe0 get_set_time.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_set_time(ci: *mut Ci, value: *mut f32, set: bool) {
        count(C_GET_SET_TIME);
        if set {
            (*ci).phase = *value;
        } else {
            *value = (*ci).phase;
        }
    }

    /// 0x51b000 get_anim_time_left (seconds).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_anim_time_left(ci: *mut Ci, anim: i32) -> f32 {
        get_anim_time_left(ci, anim)
    }
    unsafe fn get_anim_time_left(ci: *mut Ci, anim: i32) -> f32 {
        count(C_GET_ANIM_TIME_LEFT);
        note_anim(chr(ci), anim);
        let s = skel(chr(ci), anim);
        if s.is_null() {
            return 0.0;
        }
        if *weight_of(ci, anim) == 0.0 {
            return 0.0;
        }
        let left = (*s).end.wrapping_sub(*time_of(ci, anim));
        ticks_to_seconds(imax(0, left))
    }

    /// 0x51b070 get_anim_elapsed (frames: seconds times 30).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_anim_elapsed(ci: *mut Ci, anim: i32) -> f32 {
        count(C_GET_ANIM_ELAPSED);
        if *weight_of(ci, anim) == 0.0 {
            return 0.0;
        }
        let secs = ticks_to_seconds((*time_of(ci, anim)).wrapping_sub((*skel(chr(ci), anim)).start));
        secs * 30.0
    }

    /// 0x51b0c0 get_anim_length (seconds).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_anim_length(ci: *mut Ci, anim: i32) -> f32 {
        count(C_GET_ANIM_LENGTH);
        note_anim(chr(ci), anim);
        let s = skel(chr(ci), anim);
        let len = (*s).end.wrapping_sub((*s).start);
        ticks_to_seconds(imax(0, len))
    }

    /// 0x51b100 clear_state_anims.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_clear_state_anims(ci: *mut Ci) {
        count(C_CLEAR_STATE_ANIMS);
        let ch = chr(ci);
        let n = num_anims(ch);
        for i in 0..n {
            if (*skel(ch, i)).is_state != 0 {
                *weight_of(ci, i) = 0.0;
            }
        }
        (*ci).state_anim = -1;
    }

    /// 0x51b140 clear_action_anims.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_clear_action_anims(ci: *mut Ci) {
        count(C_CLEAR_ACTION_ANIMS);
        let ch = chr(ci);
        let n = num_anims(ch);
        for i in 0..n {
            if (*skel(ch, i)).is_state == 0 {
                *weight_of(ci, i) = 0.0;
            }
        }
        (*ci).action_anim = -1;
        (*ci).held_anim = -1;
        (*ci).motion_valid = 0;
        (*ci).motion_cur = Z3;
        (*ci).motion_prev = (*ci).motion_cur;
    }

    /// 0x51b1c0 stop_anim.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_stop_anim(ci: *mut Ci, anim: i32) {
        stop_anim(ci, anim)
    }
    unsafe fn stop_anim(ci: *mut Ci, anim: i32) {
        count(C_STOP_ANIM);
        *weight_of(ci, anim) = 0.0;
        if anim == (*ci).action_anim {
            (*ci).action_anim = -1;
        }
    }

    /// 0x51b1e0 get_anim_root_velocity (the zero is overwritten at once).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_anim_root_velocity(ci: *mut Ci, anim: i32, out: *mut V3) {
        count(C_GET_ANIM_ROOT_VELOCITY);
        if (*skel(chr(ci), anim)).is_state == 0 {
            *out = Z3;
        }
        let mut v = MaybeUninit::<V3>::uninit();
        rs_cb_ci_skel_root_velocity(skel(chr(ci), anim), v.as_mut_ptr());
        *out = v.assume_init();
    }

    /// 0x51b250 get_anim_root_speed. With anim -1 (ai_think-stealth) the C++ reads skeletons[-1]; so does this.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_anim_root_speed(ci: *mut Ci, anim: i32) -> f32 {
        count(C_GET_ANIM_ROOT_SPEED);
        note_anim(chr(ci), anim);
        if (*skel(chr(ci), anim)).is_state == 0 {
            return 0.0;
        }
        let mut v = MaybeUninit::<V3>::uninit();
        rs_cb_ci_skel_root_velocity(skel(chr(ci), anim), v.as_mut_ptr());
        let v = v.assume_init();
        len(v.x, v.y, v.z)
    }

    /// 0x51b290 anim_trigger_hit: true once per latched trigger of trigger_anim with that name.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_anim_trigger_hit(ci: *mut Ci, name: *const u8) -> bool {
        count(C_ANIM_TRIGGER_HIT);
        let a = (*ci).trigger_anim;
        if a >= 0 && a < num_anims(chr(ci)) {
            let s = skel(chr(ci), a);
            for i in 0..5 {
                let tn = (*s).triggers[i].name;
                if tn != 0 && strcmp(name, tn as usize as *const u8) == 0 {
                    if (*ci).trigger_hit[i] != 0 {
                        (*ci).trigger_hit[i] = 0;
                        return true;
                    }
                    return false;
                }
            }
        }
        false
    }
    /// strcmp's sign (unsigned bytes).
    unsafe fn strcmp(a: *const u8, b: *const u8) -> i32 {
        let mut i = 0usize;
        loop {
            let (x, y) = (*a.add(i), *b.add(i));
            if x != y {
                return if x < y { -1 } else { 1 };
            }
            if x == 0 {
                return 0;
            }
            i += 1;
        }
    }

    /// 0x51b330 page_in_textures.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_page_in_textures(ci: *mut Ci) {
        count(C_PAGE_IN_TEXTURES);
        let mut i = 0i32;
        while i < (*vim(chr(ci))).num_textures {
            rs_cb_ci_page_in(*addr_of!((*vim(chr(ci))).textures).cast::<i32>().offset(i as isize));
            rs_cb_ci_progress();
            i += 1;
        }
    }

    /// 0x51b380 ca_stub_ret30_51b380 (empty; a matrix43 by value).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_stub_ret30(_ci: *mut Ci, _m: *const M43) {
        count(C_STUB_RET30);
    }

    /// 0x51b390 set_pos.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_set_pos(ci: *mut Ci, v: *const V3) {
        count(C_SET_POS);
        (*ci).pos = *v;
    }

    /// 0x51b3b0 compute_bone_matrix.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_compute_bone_matrix(ci: *mut Ci, out: *mut M43, b: i32) {
        compute_bone_matrix(ci, out, b)
    }
    unsafe fn compute_bone_matrix(ci: *mut Ci, out: *mut M43, b: i32) {
        count(C_COMPUTE_BONE_MATRIX);
        let mut anims = [0u8; 8];
        let n = get_active_anims(ci, anims.as_mut_ptr());
        build_bone_matrices(ci, out, b, n, anims.as_ptr());
    }

    /// 0x51b3f0 get_bone_world_transform.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_bone_world_transform(
        ci: *mut Ci, b: i32, inst_orient: *mut Mat, inst_pos: *mut V3, out_orient: *mut Mat, out_pos: *mut V3,
    ) {
        count(C_GET_BONE_WORLD_TRANSFORM);
        let mut m = MaybeUninit::<M43>::uninit();
        compute_bone_matrix(ci, m.as_mut_ptr(), b);
        let m = m.assume_init();
        rs_cb_ci_m43_get_rotation(&m, out_orient);
        *out_pos = get_position(&m);
        let mut prod = MaybeUninit::<Mat>::uninit();
        rs_cb_ci_mat_mul(prod.as_mut_ptr(), inst_orient, out_orient);
        *out_orient = prod.assume_init();
        rs_cb_ci_v3_unrotate(out_pos, inst_orient);
        *out_pos = vadd(*out_pos, *inst_pos);
    }

    /// 0x51b460 get_bone_transform (parameter order D302).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_get_bone_transform(ci: *mut Ci, out_pos: *mut V3, out_orient: *mut Mat, b: i32) {
        count(C_GET_BONE_TRANSFORM);
        let mut m = MaybeUninit::<M43>::uninit();
        compute_bone_matrix(ci, m.as_mut_ptr(), b);
        let m = m.assume_init();
        rs_cb_ci_m43_get_rotation(&m, out_orient);
        *out_pos = get_position(&m);
    }

    /// 0x51b4a0 report_memory (the verbose lines never print in the game).
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_report_memory(ci: *mut Ci) -> i32 {
        count(C_REPORT_MEMORY);
        rs_cb_ci_mem_indent();
        rs_cb_ci_mem_line_empty(chr(ci));
        rs_cb_ci_mem_indent();
        let ch = chr(ci);
        let n = num_anims(ch);
        let nb = (*skin(ch)).num_bones;
        let time_size = n.wrapping_mul(4);
        let pct_size = n.wrapping_mul(4);
        if rs_cb_ci_mem_is_verbose() != 0 {
            rs_cb_ci_mem_line_int(b"cur tiume :\0".as_ptr(), time_size);
        }
        if rs_cb_ci_mem_is_verbose() != 0 {
            rs_cb_ci_mem_line_int(b"anim pct :\0".as_ptr(), pct_size);
        }
        let bone_size = nb.wrapping_mul(size_of::<BoneCache>() as i32);
        if rs_cb_ci_mem_is_verbose() != 0 {
            rs_cb_ci_mem_line_int(b"bone info :\0".as_ptr(), bone_size);
        }
        rs_cb_ci_mem_unindent();
        let total = bone_size.wrapping_add(time_size).wrapping_add(pct_size);
        rs_cb_ci_mem_line_int(b"TOTAL :\0".as_ptr(), total);
        rs_cb_ci_mem_unindent();
        total
    }

    /// 0x51b560 ca_system_init.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_system_init(arg: i32) {
        count(C_SYSTEM_INIT);
        count(C_SYSTEM_INIT_STUB);
        rs_cb_ci_ca_init(arg);
        rs_cb_ci_ca_init_globals();
    }

    /// 0x51b580 ca_system_close.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_ca_system_close() {
        count(C_SYSTEM_CLOSE);
        count(C_SYSTEM_CLOSE_STUB);
        rs_cb_ci_ca_close();
        rs_cb_ci_ca_close_globals();
    }

    /// 0x51b590 set_tint.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_set_tint(ci: *mut Ci, r: u8, g: u8, b: u8) {
        count(C_SET_TINT);
        (*ci).tint_r = r;
        (*ci).tint_g = g;
        (*ci).tint_b = b;
    }

    /// 0x51b750 imax.
    #[no_mangle]
    pub unsafe extern "C" fn rs_ci_imax(a: i32, b: i32) -> i32 {
        imax(a, b)
    }
    #[inline(always)]
    unsafe fn imax(a: i32, b: i32) -> i32 {
        count(C_IMAX);
        if a > b {
            a
        } else {
            b
        }
    }

}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn ticks_and_seconds() {
        // 4800 ticks are exactly one second.
        assert_eq!(ticks_to_seconds(4800), 1.0);
        assert_eq!(ticks_to_seconds(0), 0.0);
        // The constants folded in double give another float for some counts.
        let folded = |n: i32| (((n as f64 * (1.0f64 / 160.0)) as f32) as f64 * (1.0f64 / 30.0)) as f32;
        assert!((0..100000).any(|n| ticks_to_seconds(n).to_bits() != folded(n).to_bits()));
        // get_anim_elapsed (seconds * 30) reaches every whole frame at its tick, as Sum.exe does (D27670).
        assert_eq!((1..=600).filter(|&k| ticks_to_seconds(160 * k) * 30.0 < k as f32).count(), 0);
        assert!(folded(160 * 63) * 30.0 < 63.0);
    }

    #[test]
    fn blend_weight_ramp() {
        assert_eq!(ramp(5, 10, 10), 5.0);
        assert_eq!(cap(11.0, 10), 10.0);
        assert_eq!(cap(9.5, 10), 9.5);
        // fade_in 0 with a negative time: -inf, capped no further
        assert_eq!(ramp(-1, 0, 10), f32::NEG_INFINITY);
    }

    #[test]
    fn phase_and_ticks() {
        assert_eq!(phase_time(0, 4800, 0.5), 2400);
        assert_eq!(scaled_ticks(160, 0.5), 80);
        assert_eq!(scaled_ticks(160, f32::NAN), i32::MIN);
        assert_eq!(frame_ticks(1.0 / 30.0), 160);
        assert_eq!(fade(10.0), 0.0);
        assert_eq!(fade(0.0), 1.0);
        let r = rate_step(0.0, 4800, 1.0);
        assert_eq!(r, (1.0f64 / 4800.0) as f32);
        assert_eq!(phase_step(0.5, r, 1.0, 2400), (0.5f64 + (r as f64) * 2400.0) as f32);
    }

    #[test]
    fn len_and_transform() {
        assert_eq!(len(3.0, 4.0, 0.0), 5.0);
        assert_eq!(transform_row(1.0, 2.0, 3.0, 1.0, 1.0, 1.0, 1.0), 7.0);
    }
}
