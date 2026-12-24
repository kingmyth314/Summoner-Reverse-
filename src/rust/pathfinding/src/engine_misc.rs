//! Round 7 of the parallel Rust port (2026-12-16): the module engine_misc, ten small engine units (src/rust/notes/engine_misc.md).
//!
//! - `console`: the console tokenizer (vsdk/console.cpp; execute_command_line, process_command and the commands stay C++);
//! - `anim`: anim_track, the key tracks (vsdk/unnamed_anim_track_0x550660.cpp);
//! - `math`: the Catmull-Rom spline and the Bezier curve, BitArray, the float helpers, the LFSR cipher, Perlin's noise
//!   (the bezier, bitarray, floatmath, lfsr and perlin units);
//! - `ix`: the intersection tests (vsdk/unnamed_ix_0x53ac20.cpp);
//! - `movement`: the debug camera's slew controller (vsdk/unnamed_movement_0x531d20.cpp);
//! - `vif`: the vif particle systems (vsdk/unnamed_vif_0x5329f0.cpp).
//!
//! The data stays C++'s: the Rust reads and writes the C++ globals (extern statics, and console.cpp's file statics
//! through `engine_misc_console_statics`). Calls out of the module go through `extern "C"` shims named
//! `engine_misc_cb_*` (modern/rust_engine_misc.cpp). Float semantics as the 64-bit build compiles the C++
//! (`-ffp-eval-method=double`): expressions in f64, rounded to f32 at stores, arguments, casts and returns.
//!
//! The cargo test build links no C++ (the shims and globals are the game's), so the module is left out of it; the
//! bit-for-bit test is tools/rust-engine_misc-difftest.mjs.
#![cfg(not(test))]
#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]

pub(crate) use core::ffi::{c_char, c_int, c_void};
pub(crate) use core::mem::{offset_of, size_of};

#[path = "engine_misc/anim.rs"]
pub mod anim;
#[path = "engine_misc/console.rs"]
pub mod console;
#[path = "engine_misc/ix.rs"]
pub mod ix;
#[path = "engine_misc/math.rs"]
pub mod math;
#[path = "engine_misc/movement.rs"]
pub mod movement;
#[path = "engine_misc/vif.rs"]
pub mod vif;

// ---- The counters: one slot per ported function (the glue's fn_names in the same order) ----------------------------
pub const C_SET_COMMAND_LINE: usize = 0;
pub const C_GET_NEXT_CHAR: usize = 1;
pub const C_PRINT_TO_CONSOLE: usize = 2;
pub const C_GET_TOKEN: usize = 3;
pub const C_SKIP_WHITESPACE: usize = 4;
pub const C_MAKE_LOWERCASE_TOKEN: usize = 5;
pub const C_READ_WORD: usize = 6;
pub const C_READ_QUOTED_STRING: usize = 7;
pub const C_INIT_CHAR_TYPES: usize = 8;
pub const C_BUILD_CHAR_TYPES: usize = 9;
pub const C_CONSOLE_SET_FONT: usize = 10;
pub const C_LOAD_SCRIPT: usize = 11;
pub const C_CALC_POS_CONTROLS: usize = 12;
pub const C_CALC_ROT_TANGENTS: usize = 13;
pub const C_CALC_SCALE_CONTROLS: usize = 14;
pub const C_EVAL_SCALE_BEZIER: usize = 15;
pub const C_GET_ROT_TIME_RANGE: usize = 16;
pub const C_INIT_TANGENTS: usize = 17;
pub const C_GET_POSITION: usize = 18;
pub const C_EVAL_POS_BEZIER: usize = 19;
pub const C_GET_ROTATION: usize = 20;
pub const C_INTERP_ROTATION: usize = 21;
pub const C_GET_SCALE: usize = 22;
pub const C_TCB_EASE: usize = 23;
pub const C_TRACK_RELOCATE: usize = 24;
pub const C_FACTORIAL: usize = 25;
pub const C_BEZIER_SET_POINTS: usize = 26;
pub const C_BEZIER_BLEND: usize = 27;
pub const C_BEZIER_EVAL: usize = 28;
pub const C_SPLINE_SET_POINTS: usize = 29;
pub const C_SPLINE_EVAL: usize = 30;
pub const C_BITARRAY_GET: usize = 31;
pub const C_BITARRAY_FREE: usize = 32;
pub const C_FRAND: usize = 33;
pub const C_FRAND_RANGE: usize = 34;
pub const C_ATAN2_FAST: usize = 35;
pub const C_CROSS_2D: usize = 36;
pub const C_IX_RAY_POLYGON: usize = 37;
pub const C_IX_POINT_IN_POLYGON: usize = 38;
pub const C_IX_SPHERE_POLYGON_PLANE: usize = 39;
pub const C_IX_SPHERE_POLYGON_EDGE: usize = 40;
pub const C_IX_SPHERE_POLYGON: usize = 41;
pub const C_IX_RAY_PLANE: usize = 42;
pub const C_IX_LINESEGMENT_BOUNDINGBOX: usize = 43;
pub const C_IX_SLAB_CLIP: usize = 44;
pub const C_SEG2D_INTERSECT: usize = 45;
pub const C_IX_POINT_LINESEGMENT: usize = 46;
pub const C_LFSR_SET_KEY: usize = 47;
pub const C_LFSR_GET_KEY: usize = 48;
pub const C_LFSR_CRYPT: usize = 49;
pub const C_MOVEMENT_INIT: usize = 50;
pub const C_MOVEMENT_READ_CONTROLS: usize = 51;
pub const C_SMOOTH_APPROACH_EXP: usize = 52;
pub const C_PERLIN_INIT: usize = 53;
pub const C_PERLIN_NORMALIZE2: usize = 54;
pub const C_PERLIN_NORMALIZE3: usize = 55;
pub const C_PERLIN_NOISE3: usize = 56;
pub const C_VIF_COMPACT_PARTICLES: usize = 57;
pub const C_VIF_EMITTER_SPAWN_POINT: usize = 58;
pub const C_VIF_RECORDS_RESET: usize = 59;
pub const C_VIF_RESET_ALL: usize = 60;
pub const C_VIF_EMITTER_UPDATE: usize = 61;
pub const C_VIF_DRAW_PARTICLES: usize = 62;
pub const C_VIF_INSTANTIATE_LEVEL: usize = 63;
pub const C_VIF_RECORD_RELEASE: usize = 64;
pub const C_VIF_RECORD_GET_BOUNDS: usize = 65;
pub const C_VIF_DESC_RELOCATE: usize = 66;
pub const C_VIF_DESC_LOAD_BITMAP: usize = 67;
pub const C_VIF_CURVE_EVALUATE: usize = 68;
pub const C_RELOC_PTR: usize = 69;
pub const C_COUNT: usize = 70;
rs_counters!(rs_engine_misc_counters, EngineMiscCounters, C_COUNT);

/// Counts one call (for the submodules: `count` is private to this module).
#[inline(always)]
pub(crate) unsafe fn cnt(i: usize) {
    count(i);
}

// ---- Float helpers ------------------------------------------------------------------------------------------------------
#[inline(always)]
pub(crate) fn w(x: f32) -> f64 {
    x as f64
}

/// C's sqrt as clang calls it with math-errno: sqrtsd when x >= 0, the CRT's sqrt otherwise.
#[inline(always)]
pub(crate) fn sqrt_errno(x: f64) -> f64 {
    if x >= 0.0 {
        crate::glue::sqrt_f64(x)
    } else {
        unsafe { sqrt(x) }
    }
}

/// sqrtf as clang calls it: sqrtss when x >= 0, the CRT's sqrtf otherwise.
#[inline(always)]
pub(crate) fn sqrtf_errno(x: f32) -> f32 {
    if x >= 0.0 {
        crate::glue::sqrt_f64(x as f64) as f32
    } else {
        unsafe { sqrtf(x) }
    }
}

// ---- The C++ layouts (64-bit) ---------------------------------------------------------------------------------------------
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Matrix {
    pub rvec: V3,
    pub uvec: V3,
    pub fvec: V3,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Matrix43 {
    pub m: [[f32; 3]; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Plane {
    pub normal: V3,
    pub d: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct IxRay {
    pub origin: V3,
    pub dir: V3,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct IxHit {
    pub pos: V3,
    pub t: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Cquat {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

const _: () = assert!(size_of::<V3>() == 12 && size_of::<Matrix>() == 36 && size_of::<Matrix43>() == 48);
const _: () = assert!(size_of::<Plane>() == 16 && size_of::<IxRay>() == 24 && size_of::<IxHit>() == 16);
const _: () = assert!(size_of::<Cquat>() == 8 && size_of::<Quat>() == 16);

/// A PTR32 field (vsdk.h, `__ptr32 __uptr`): the pointer zero-extended from 32 bits.
#[inline(always)]
pub(crate) fn p32<T>(v: u32) -> *mut T {
    v as usize as *mut T
}
#[inline(always)]
pub(crate) fn to32<T>(p: *const T) -> u32 {
    p as usize as u32
}

// vector3's header inlines (vsdk/math/vector.h), as the 64-bit build evaluates them.
#[inline(always)]
pub(crate) fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
#[inline(always)]
pub(crate) fn add(a: V3, b: V3) -> V3 {
    v3(a.x + b.x, a.y + b.y, a.z + b.z)
}
#[inline(always)]
pub(crate) fn sub(a: V3, b: V3) -> V3 {
    v3(a.x - b.x, a.y - b.y, a.z - b.z)
}
#[inline(always)]
pub(crate) fn scale(a: V3, s: f32) -> V3 {
    v3(a.x * s, a.y * s, a.z * s)
}
#[inline(always)]
pub(crate) fn dot(a: V3, b: V3) -> f32 {
    (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
}
#[inline(always)]
pub(crate) fn len_sq(a: V3) -> f32 {
    (w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
}
#[inline(always)]
pub(crate) fn len(a: V3) -> f32 {
    crate::glue::sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
}
#[inline(always)]
pub(crate) fn float_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}
#[inline(always)]
pub(crate) fn float_min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

// ---- The C runtime and the shims (modern/rust_engine_misc.cpp) ------------------------------------------------------
extern "C" {
    pub(crate) fn sqrt(x: f64) -> f64;
    pub(crate) fn sqrtf(x: f32) -> f32;
    pub(crate) fn atan(x: f64) -> f64;
    pub(crate) fn exp(x: f64) -> f64;
    pub(crate) fn pow(x: f64, y: f64) -> f64;
    pub(crate) fn floor(x: f64) -> f64;
    pub(crate) fn rand() -> i32;
    pub(crate) fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    pub(crate) fn strlen(s: *const c_char) -> usize;
    pub(crate) fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    pub(crate) fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    pub(crate) fn strstr(s: *const c_char, t: *const c_char) -> *mut c_char;

    // Other units' C++ (each shim calls the public C++ name).
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_cq_dot")] pub(crate) fn engine_misc_cb_cquat_dot(a: *const Cquat, b: *const Cquat) -> f32;
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_cq_log_of_delta")] pub(crate) fn engine_misc_cb_cquat_log_of_delta(a: *const Cquat, b: *const Cquat, out: *mut Cquat);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_cq_exp")] pub(crate) fn engine_misc_cb_cquat_exp(q: *const Cquat, out: *mut Cquat);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_cq_multiply")] pub(crate) fn engine_misc_cb_cquat_multiply(a: *const Cquat, b: *const Cquat, out: *mut Cquat);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_cq_squad")] pub(crate) fn engine_misc_cb_cquat_squad(out: *mut Quat, a: *const Cquat, b: *const Cquat, c: *const Cquat, d: *const Cquat, t: f32);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_cq_slerp")] pub(crate) fn engine_misc_cb_cquat_slerp(out: *mut Cquat, a: *const Cquat, b: *const Cquat, t: f32);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_v3_normalize")] pub(crate) fn engine_misc_cb_vector3_normalize(v: *mut V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_v3_zero")] pub(crate) fn engine_misc_cb_vector3_zero(v: *mut V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_v3_random_unit_vector")] pub(crate) fn engine_misc_cb_vector3_random_unit_vector(v: *mut V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_v3_unrotate")] pub(crate) fn engine_misc_cb_vector3_unrotate(v: *mut V3, m: *const Matrix);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_v3_unrotated")] pub(crate) fn engine_misc_cb_vector3_unrotated(v: *const V3, m: *const Matrix, out: *mut V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vq_project_onto_plane")] pub(crate) fn engine_misc_cb_project_onto_plane(out: *mut V3, v: *const V3, n: *const V3, p: *const V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_gr3d_bbox_from_points")] pub(crate) fn engine_misc_cb_bbox_from_points(mn: *mut V3, mx: *mut V3, a: *const V3, b: *const V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_gr3d_bbox_expand_by_vector")] pub(crate) fn engine_misc_cb_bbox_expand_by_vector(mn: *mut V3, mx: *mut V3, d: *const V3);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_matrix_mul")] pub(crate) fn engine_misc_cb_matrix_mul(a: *const Matrix, b: *const Matrix, out: *mut Matrix);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_object_life_matrix_ctor_angles")] pub(crate) fn engine_misc_cb_matrix_from_angles(out: *mut Matrix, p: f32, b: f32, h: f32);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_matrix_orthogonalize")] pub(crate) fn engine_misc_cb_matrix_orthogonalize(m: *mut Matrix);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_matrix_make_identity")] pub(crate) fn engine_misc_cb_matrix_make_identity(m: *mut Matrix);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_object_life_matrix43_ctor_pos_rot")] pub(crate) fn engine_misc_cb_matrix43_from(out: *mut Matrix43, pos: *const V3, orient: *const Matrix);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_matrix43_get_rotation")] pub(crate) fn engine_misc_cb_matrix43_get_rotation(m: *const Matrix43, out: *mut Matrix);
    pub(crate) fn engine_misc_cb_compute_bone_matrix(ci: *mut u8, bone: i32, out: *mut Matrix43);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_input_os_key_down_time")] pub(crate) fn engine_misc_cb_key_down_time(key: i32) -> f32;
    pub(crate) fn engine_misc_cb_key_is_down(key: i32) -> i32;
    pub(crate) fn engine_misc_cb_text_box_focused() -> i32;
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_object_life_spline_ctor")] pub(crate) fn engine_misc_cb_spline_construct(s: *mut math::Spline, n: i32, pts: *const V3);
    pub(crate) fn engine_misc_cb_gr_point_fog_value(value: i32, pos: *const V3) -> i32;
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_gr2d_set_color")] pub(crate) fn engine_misc_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_gr2d_set_texture")] pub(crate) fn engine_misc_cb_gr_set_texture(bm: i32, bm2: i32);
    pub(crate) fn engine_misc_cb_gr_bitmap_3d(pos: *mut V3, angle: f32, size: f32, additive: i32);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_bitmaps_load")] pub(crate) fn engine_misc_cb_bm_load(name: *const u8, path_id: i32, flag: i32) -> i32;
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_allocators_new")] pub(crate) fn engine_misc_cb_operator_new(n: usize) -> *mut u8;
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_allocators_delete")] pub(crate) fn engine_misc_cb_operator_delete(p: *mut u8);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_vfile_file_get_full_dir")] pub(crate) fn engine_misc_cb_file_get_full_dir(path_id: i32, out: *mut u8) -> *mut u8;
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_files_linefile_open")] pub(crate) fn engine_misc_cb_linefile_open(name: *const u8, size: i32) -> *mut u8;
    pub(crate) fn engine_misc_cb_linefile_read_line(lf: *mut u8, buf: *mut u8, n: i32) -> i32;
    pub(crate) fn engine_misc_cb_linefile_close_delete(lf: *mut u8);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "rs_parse_strings_trim_whitespace")] pub(crate) fn engine_misc_cb_trim_whitespace(dest: *mut u8, src: *const u8, max: i32);
    #[cfg_attr(feature = "retired_engine_misc", link_name = "_Z20execute_command_linePKc")] pub(crate) fn engine_misc_cb_execute_command_line(line: *const u8) -> i32;
    pub(crate) fn engine_misc_cb_string_buffer() -> *mut u8;
}
pub(crate) use crate::glue::cfmt::{printf, sprintf};

#[allow(unused_imports)]
use offset_of as _offset_of_used;
