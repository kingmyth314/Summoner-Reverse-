//! Round 1 of the parallel Rust port (2026-12-13): the game camera, game/unnamed_camera_0x4778b0.cpp (Sum.exe
//! 0x4778b0-0x479b59), in Rust. 41 of the unit's 55 functions: the input, the auto-turn, the eye and orientation
//! smoothing, the occluder rays, the automatic view, the modes, the state stack and the cutscene shots. Left in C++
//! (src/rust/notes/camera.md has the ledger): the three console commands and their six static initialisers, the
//! constructor and destructor, the two compiler-generated static destructors, and camera::free_sequence (the one
//! function that deletes a C++ object).
//!
//! Each `rs_camera_<name>` export behaves as the C++ member `camera::<name>` (or the free function of that name) of
//! the 64-bit player build (clang x64, `-ffp-eval-method=double -O2`): every float expression of more than one
//! operation is evaluated in f64 and rounded to f32 where C++ stores it (an assignment, a float parameter such as the
//! vector3 constructor's, a cast, a return), as in pfgeom.rs and search.rs. Read in the unit's x64 assembly
//! (2026-12-13):
//! - `(float)sin(yaw)` and `(float)cos(yaw)` are compiled as calls of `sinf` / `cosf` on the float yaw (clang narrows
//!   them); `atan(x / z)` stays the double `atan` of the double quotient. The Rust calls the same CRT functions.
//! - `vector3::len()` is `(float)sqrt` of the double sum; `len_sq()` rounds the double sum to float.
//! - clang compares some just-assigned floats on their unrounded double value against an adjusted constant (the
//!   rounding boundary of the float constant), which is the same result as comparing the stored float; the Rust
//!   compares the stored float.
//! - `yaw - a >= CAM_PI` in the auto-turn loops is compared in double (no store in between), as is `d > 0.0f`.
//! - In the free look the mouse deltas convert straight from int to double (`cvtsi2sd`).
//!
//! All data stays C++'s: the camera object (normally `game_camera`), the occluder list, the frame time and the other
//! globals are the C++ definitions, reached by their plain names or through the camera pointer. The two
//! function-local statics of camera::frame (last_pos, last_target_pos) have no linkable name in the C++ object, so
//! the Rust uses two C++ globals of the glue instead (`rs_camera_last_pos` / `rs_camera_last_target_pos`). Calls out
//! of the unit go through `extern "C"` shims `rs_cb_camera_*` in src/decomp/modern/rust_camera.cpp: the matrix and
//! vector members (by their C names, so they reach whichever side the matrix module links), the level-object ray
//! test, the fog presets, the timers, the object and character fields, the sequences, the input; and
//! camera::free_sequence, which stays C++ (its Rust, rs_camera_free_sequence, runs only under link-build --retire camera).
//!
//! The camera is reached through raw pointers only (never `&mut`): C++ code called from here (the blend sequence's
//! advance) reads the camera through its own pointer.
//!
//! Every ported function counts its invocations, nested ones included, in `rs_camera_counters`.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The C++ layouts (64-bit) -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct cam_vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct cam_matrix {
    pub rvec: cam_vector3,
    pub uvec: cam_vector3,
    pub fvec: cam_vector3,
}

/// class camera (engine/camera/camera.h), 0x2a8 bytes in 32-bit, 0x2b8 in 64-bit (the two pointers grow).
#[repr(C)]
pub struct camera {
    pub mode: i32,
    pub prev_mode: i32,
    pub high_view_suppressed: u8,
    pub high_view_requested: u8,
    pub _unk00a: [u8; 2],
    pub flags: u32,
    pub num_saved_states: u32,
    pub saved_states: [[u32; 9]; 8],
    pub zoom_high: f32,
    pub zoom_low: f32,
    pub sequence: *mut c_void,
    pub look_at: cam_vector3,
    pub target: *mut c_void,
    pub fixed_eye: cam_vector3,
    pub wanted_dir: cam_vector3,
    pub orient_mode: i32,
    pub default_distance: f32,
    pub default_elevation: f32,
    pub default_zoom: f32,
    pub default_look_height: f32,
    pub default_eye_offset: f32,
    pub yaw: f32,
    pub zoom: f32,
    pub elevation: f32,
    pub fov: f32,
    pub distance: f32,
    pub look_height: f32,
    pub eye_offset: f32,
    pub eye_offset_wanted: f32,
    pub saved_zoom: f32,
    pub eye_pos: cam_vector3,
    pub eye_orient: cam_matrix,
    pub auto_view_timer: i32,
    pub enemy_near: u8,
    pub _pad1d9: [u8; 3],
    pub dir_history: [cam_vector3; 4],
    pub dt_history: [f32; 4],
    pub history_index: i32,
    pub history_count: i32,
    pub eye_velocity: cam_vector3,
    pub _unk230: i32,
    pub height: [f32; 2],
    pub input_yaw: f32,
    pub input_zoom: f32,
    pub input_elevation: f32,
    pub seq_origin: cam_vector3,
    pub seq_orient: cam_matrix,
    pub view_pos: cam_vector3,
    pub view_orient: cam_matrix,
}

/// struct lobj_ray (engine/rendering/levelrender.h); `face` is a 4-byte __ptr32 in the 64-bit build too.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct cam_lobj_ray {
    pub start: cam_vector3,
    pub dir: cam_vector3,
    pub _unk18: f32,
    pub flags: i32,
    pub require_flags: u32,
    pub exclude_flags: u32,
    pub _unk28: i32,
    pub _unk2c: i32,
    pub min_radius: f32,
    pub local_start: cam_vector3,
    pub local_dir: cam_vector3,
}

/// struct lobj_hit.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct cam_lobj_hit {
    pub num_hits: i32,
    pub t: f32,
    pub pos: cam_vector3,
    pub normal: cam_vector3,
    pub _unk20: i32,
    pub face: i32,
    pub _unk28: i32,
}

// The same numbers are static_asserts in src/decomp/include/engine/rust/camera_rust.h.
const _: () = {
    assert!(size_of::<cam_vector3>() == 12 && size_of::<cam_matrix>() == 36);
    assert!(size_of::<camera>() == 0x2b8);
    assert!(offset_of!(camera, flags) == 0x0c && offset_of!(camera, saved_states) == 0x14);
    assert!(offset_of!(camera, zoom_high) == 0x134 && offset_of!(camera, sequence) == 0x140);
    assert!(offset_of!(camera, look_at) == 0x148 && offset_of!(camera, target) == 0x158);
    assert!(offset_of!(camera, fixed_eye) == 0x160 && offset_of!(camera, orient_mode) == 0x178);
    assert!(offset_of!(camera, yaw) == 0x190 && offset_of!(camera, saved_zoom) == 0x1b0);
    assert!(offset_of!(camera, eye_pos) == 0x1b4 && offset_of!(camera, eye_orient) == 0x1c0);
    assert!(offset_of!(camera, auto_view_timer) == 0x1e4 && offset_of!(camera, enemy_near) == 0x1e8);
    assert!(offset_of!(camera, dir_history) == 0x1ec && offset_of!(camera, dt_history) == 0x21c);
    assert!(offset_of!(camera, history_index) == 0x22c && offset_of!(camera, eye_velocity) == 0x234);
    assert!(offset_of!(camera, height) == 0x244 && offset_of!(camera, input_yaw) == 0x24c);
    assert!(offset_of!(camera, seq_origin) == 0x258 && offset_of!(camera, seq_orient) == 0x264);
    assert!(offset_of!(camera, view_pos) == 0x288 && offset_of!(camera, view_orient) == 0x294);
    assert!(size_of::<cam_lobj_ray>() == 0x4c && offset_of!(cam_lobj_ray, min_radius) == 0x30);
    assert!(size_of::<cam_lobj_hit>() == 0x2c && offset_of!(cam_lobj_hit, face) == 0x24);
};

// ---- Constants ----------------------------------------------------------------------------------------------------

const CAM_PI: f32 = 3.14159265; // 0x57f028
const CAM_TWO_PI: f32 = 6.28318531; // 0x580e28
const DIK_LCONTROL: i32 = 0x1d;
const DIK_RCONTROL: i32 = 0x9d;

const CAMF_FOLLOW_VIEW: u32 = 0x001;
const CAMF_FOLLOW_TARGET: u32 = 0x002;
const CAMF_SEQUENCE: u32 = 0x008;
const CAMF_FREE_LOOK: u32 = 0x010;
const CAMF_DEFAULTS_SET: u32 = 0x020;
const CAMF_ZOOM_BLOCKED: u32 = 0x040;
const CAMF_SEQ_TRANSFORM: u32 = 0x080;
const CAMF_RESTORE_ZOOM: u32 = 0x100;
const CAMF_BACK_TO_HIGH: u32 = 0x200;
const MAX_CAMERA_OCCLUDERS: i32 = 32;

const GF_PAUSED: i32 = 0x4;
const GF_CUTSCENE: i32 = 0x20;
const GF_CONVERSATION: i32 = 0x100;
const GF_SOLO_MODE: i32 = 0x1000;

// ---- The C++ side ---------------------------------------------------------------------------------------------------

extern "C" {
    // The CRT's, the same functions the C++ calls.
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn atan(x: f64) -> f64;
}

#[cfg(test)]
pub use test_env::*;

#[cfg(not(test))]
extern "C" {
    // Globals (the C++ definitions; plain names).
    static mut game_camera: camera;
    static mut camera_occluders: [i32; 32];
    static mut camera_num_occluders: i32;
    static mut camera_occluders_unk: i32;
    static mut camera_zoom_max: f32;
    static mut camera_eye_offset_speed: f32;
    static mut mlook_sensitivity: f32;
    static mut reported_frametime: f32;
    static mut cur_level_index: i32;
    static mut game_flags: i32;
    static mut Ai_paused: u8;
    static mut cur_character: *mut c_void;
    // camera::frame's two statics, as C++ globals of the glue (see the module comment).
    static mut rs_camera_last_pos: cam_vector3;
    static mut rs_camera_last_target_pos: cam_vector3;

    // Shims (src/decomp/modern/rust_camera.cpp).
    fn rs_cb_camera_obj_pos(o: *mut c_void) -> *const cam_vector3;
    fn rs_cb_camera_obj_centre_offset(o: *mut c_void) -> *const cam_vector3;
    fn rs_cb_camera_obj_bound_radius(o: *mut c_void) -> f32;
    fn rs_cb_camera_obj_orient(o: *mut c_void) -> *const cam_matrix;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_obj_is_living")] fn rs_cb_camera_obj_is_living(o: *mut c_void) -> bool;
    fn rs_cb_camera_char_forward_speed(c: *mut c_void) -> f32;
    fn rs_cb_camera_char_ai_target(c: *mut c_void) -> i32;
    fn rs_cb_camera_char_type(c: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_char_records_is_enemy")] fn rs_cb_camera_char_is_enemy(c: *mut c_void, other: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_living_from_handle")] fn rs_cb_camera_living_from_handle(h: i32) -> *mut c_void;
    fn rs_cb_camera_living_list() -> *mut c_void;
    fn rs_cb_camera_live_next(c: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_vq_v3_is_zero")] fn rs_cb_camera_vector3_is_zero(v: *const cam_vector3) -> i32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_vq_v3_unrotate")] fn rs_cb_camera_vector3_unrotate(v: *mut cam_vector3, m: *const cam_matrix);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_vq_distance")] fn rs_cb_camera_distance(a: *const cam_vector3, b: *const cam_vector3) -> f32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_vq_distance_squared")] fn rs_cb_camera_distance_squared(a: *const cam_vector3, b: *const cam_vector3) -> f32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_object_life_matrix_ctor_copy")] fn rs_cb_camera_matrix_copy(out: *mut cam_matrix, m: *const cam_matrix);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_object_life_matrix_ctor_angles")] fn rs_cb_camera_matrix_from_angles(out: *mut cam_matrix, p: f32, b: f32, h: f32);
    fn rs_cb_camera_matrix_mul(out: *mut cam_matrix, a: *const cam_matrix, b: *const cam_matrix);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_matrix_set_from_forward")] fn rs_cb_camera_matrix_set_from_forward(m: *mut cam_matrix, fwd: *const cam_vector3);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_matrix_set_from_forward_up")] fn rs_cb_camera_matrix_set_from_forward_up(m: *mut cam_matrix, fwd: *const cam_vector3, up: *const cam_vector3);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_matrix_orthogonalize")] fn rs_cb_camera_matrix_orthogonalize(m: *mut cam_matrix);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_matrix_extract_angles")] fn rs_cb_camera_matrix_extract_angles(m: *const cam_matrix, p: *mut f32, b: *mut f32, h: *mut f32);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_mem_time_gt_elapsed")] fn rs_cb_camera_timer_elapsed(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_cb_camera_timer_set_timeout(t: *mut i32, ms: i32);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_render_scene_fog_set_high_camera_default")] fn rs_cb_camera_fog_high();
    #[cfg_attr(feature = "retired_camera", link_name = "rs_render_scene_fog_set_low_camera_default")] fn rs_cb_camera_fog_low();
    #[cfg_attr(feature = "retired_camera", link_name = "rs_scene_effects_lobj_raycast_draw_lists")] fn rs_cb_camera_raycast(ray: *mut cam_lobj_ray, hit: *mut cam_lobj_hit, index: *mut i32, blocked: *mut u8, attach_only: bool) -> i32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_input_os_key_is_down")] fn rs_cb_camera_key_is_down(key: i32) -> bool;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_input_os_mouse_get_delta")] fn rs_cb_camera_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_engine_misc_movement_read_controls")] fn rs_cb_camera_movement_read_controls(pos: *mut cam_vector3, orient: *mut cam_matrix, dt: f32);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_evil_joseph_cam_get_state")] fn rs_cb_camera_seq_get_state(s: *mut c_void) -> i32;
    fn rs_cb_camera_seq_get_pos(s: *mut c_void) -> *const cam_vector3;
    fn rs_cb_camera_seq_get_orient(s: *mut c_void) -> *const cam_matrix;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_evil_joseph_cam_sample")] fn rs_cb_camera_shot_sample(s: *mut c_void);
    fn rs_cb_camera_shot_fov(s: *mut c_void) -> f32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_evil_joseph_cam_time_left")] fn rs_cb_camera_blend_time_left(s: *mut c_void) -> f32;
    #[cfg_attr(feature = "retired_camera", link_name = "rs_evil_joseph_cam_advance")] fn rs_cb_camera_blend_advance(s: *mut c_void, dt: f32);
    #[cfg_attr(feature = "retired_camera", link_name = "rs_camera_free_sequence")] fn rs_cb_camera_free_sequence(c: *mut camera);
    fn rs_cb_camera_seq_delete(s: *mut c_void);
}

// ---- Counters -----------------------------------------------------------------------------------------------------

pub const F_APPLY_INPUT_DELTAS: usize = 0;
pub const F_AUTO_ROTATE_UPDATE: usize = 1;
pub const F_COMPUTE_EYE_POS: usize = 2;
pub const F_GET_TARGET_OFFSET: usize = 3;
pub const F_UPDATE_ORIENTATION: usize = 4;
pub const F_UPDATE_EYE_POSITION: usize = 5;
pub const F_APPROACH_VALUE: usize = 6;
pub const F_ADD_OCCLUDER: usize = 7;
pub const F_FIND_OCCLUDERS: usize = 8;
pub const F_SMOOTH_HEIGHT: usize = 9;
pub const F_AUTO_VIEW_UPDATE: usize = 10;
pub const F_GET_STATE: usize = 11;
pub const F_SET_STATE: usize = 12;
pub const F_VIEW_HIGH: usize = 13;
pub const F_VIEW_LOW: usize = 14;
pub const F_FRAME: usize = 15;
pub const F_LEVEL_RESET: usize = 16;
pub const F_LEAVE_LEVEL: usize = 17;
pub const F_UPDATE_TARGET_POS: usize = 18;
pub const F_SNAP_TO_TARGET: usize = 19;
pub const F_RESET_DEFAULT: usize = 20;
pub const F_SET_HEIGHT: usize = 21;
pub const F_SET_TARGET: usize = 22;
pub const F_COPY_FOLLOW_VIEW: usize = 23;
pub const F_SET_INPUT: usize = 24;
pub const F_FREE_LOOK_UPDATE: usize = 25;
pub const F_START_SEQUENCE: usize = 26;
pub const F_CUT_TO_VIEW_STUB: usize = 27;
pub const F_UPDATE_SEQUENCE: usize = 28;
pub const F_ENEMY_NEAR_LEADER: usize = 29;
pub const F_SET_FOLLOW_FLAGS: usize = 30;
pub const F_RESUME_FOLLOW: usize = 31;
pub const F_PUSH_STATE: usize = 32;
pub const F_POP_STATE: usize = 33;
pub const F_END_SEQUENCE: usize = 34;
pub const F_SET_VIEW_PARAMS: usize = 35;
pub const F_SET_DEFAULT_VIEW_PARAMS: usize = 36;
pub const F_SYNC_YAW_TO_TARGET: usize = 37;
pub const F_SET_MODE: usize = 38;
pub const F_CYCLE_MODE: usize = 39;
pub const F_SET_SEQUENCE_TRANSFORM: usize = 40;
pub const F_COUNT: usize = 41;

// Invocations per ported function (nested calls included), in the order above; read by the glue's report.
// 16-byte aligned: clang assumes an extern array of 16 bytes or more is, and sums it with movdqa (a crash on 2026-12-13).
rs_counters!(safe rs_camera_counters, CamCounters, F_COUNT);

// ---- Arithmetic helpers -------------------------------------------------------------------------------------------

/// Widen: an f32 operand of an expression the C++ evaluates in double.
#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// The camera unit's cam_max / cam_min (by-value inline float functions): `a > b ? a : b`, `a < b ? a : b`.
#[inline(always)]
fn cam_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}
#[inline(always)]
fn cam_min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

use crate::glue::fabsf;

/// vector3 operator- / operator+ / operator*(float): one rounding per component (the vector3(float, float, float)
/// constructor), so plain f32 operations.
#[inline(always)]
fn vsub(a: cam_vector3, b: cam_vector3) -> cam_vector3 {
    cam_vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
}
#[inline(always)]
fn vadd(a: cam_vector3, b: cam_vector3) -> cam_vector3 {
    cam_vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
}
#[inline(always)]
fn vscale(a: cam_vector3, s: f32) -> cam_vector3 {
    cam_vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
}

/// vector3::len_sq: the double sum, rounded to the float result.
#[inline(always)]
fn len_sq(v: cam_vector3) -> f32 {
    (w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32
}

/// vector3::len: (float)sqrt of the double sum.
#[inline(always)]
fn len(v: cam_vector3) -> f32 {
    crate::pfgeom::sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32
}

const ZERO3: cam_vector3 = cam_vector3 { x: 0.0, y: 0.0, z: 0.0 };

// ---- The camera ---------------------------------------------------------------------------------------------------

/// 0x477af0 camera::apply_input_deltas.
pub unsafe fn apply_input_deltas(c: *mut camera) {
    count(F_APPLY_INPUT_DELTAS);
    let rft = reported_frametime;
    let mut turn_time: f32 = 6.0;
    if !((*c).elevation < 4.0) {
        turn_time = 7.5;
    }
    (*c).yaw = (w((*c).yaw) + w(rft) * w(CAM_TWO_PI) / w(turn_time) * w((*c).input_yaw)) as f32;
    (*c).elevation = (w((*c).elevation) + w(rft) * w((*c).input_elevation) * 4.0) as f32;
    if (*c).flags & CAMF_ZOOM_BLOCKED == 0 {
        (*c).zoom = (w((*c).zoom) + w(rft) * w((*c).input_zoom)) as f32;
    }
    if (*c).yaw > CAM_TWO_PI {
        (*c).yaw -= CAM_TWO_PI;
    } else if (*c).yaw < -CAM_TWO_PI {
        (*c).yaw += CAM_TWO_PI;
    }
    // Both branches of the original's elevation test clamp the zoom to 0.3.
    (*c).zoom = cam_max((*c).zoom, 0.3);
    (*c).zoom = cam_min((*c).zoom, camera_zoom_max);
    if cur_level_index == 4 {
        (*c).elevation = cam_max((*c).elevation, 12.0);
        (*c).elevation = cam_min((*c).elevation, 12.0);
        (*c).zoom = 1.0;
        return;
    }
    (*c).elevation = cam_max((*c).elevation, -2.0);
    (*c).elevation = cam_min((*c).elevation, 9.0);
}

/// 0x477ca0 camera::auto_rotate_update.
pub unsafe fn auto_rotate_update(c: *mut camera) {
    count(F_AUTO_ROTATE_UPDATE);
    let was_blocked = ((*c).flags >> 6) & 1;
    (*c).flags &= !CAMF_ZOOM_BLOCKED;
    if rs_cb_camera_vector3_is_zero(addr_of!((*c).wanted_dir)) != 0 {
        if (*c).flags & CAMF_RESTORE_ZOOM != 0 {
            (*c).zoom = (*c).saved_zoom;
            (*c).flags &= !CAMF_RESTORE_ZOOM;
        }
        return;
    }
    let wd = (*c).wanted_dir;
    let mut a: f32 = if wd.z != 0.0 { atan(w(wd.x) / w(wd.z)) as f32 } else { 0.0 };
    if wd.x < 0.0 && wd.z > 0.0 {
        a += CAM_PI;
    }
    if wd.x > 0.0 && wd.z > 0.0 {
        a -= CAM_PI;
    }
    // The loops compare the double difference (no store in between). As in the original, an infinite or NaN yaw
    // never leaves the first loop / never enters them.
    let yaw = (*c).yaw;
    while w(yaw) - w(a) >= w(CAM_PI) {
        a += CAM_TWO_PI;
    }
    while w(yaw) - w(a) < -w(CAM_PI) {
        a -= CAM_TWO_PI;
    }
    let mut d: f32 = yaw - a;
    if fabsf(d) > 0.17453294 {
        if (*c).elevation < 4.0 && (*c).zoom < 0.8 {
            if was_blocked == 0 {
                (*c).saved_zoom = (*c).zoom;
                (*c).flags |= CAMF_RESTORE_ZOOM;
            }
            (*c).flags |= CAMF_ZOOM_BLOCKED;
            (*c).zoom += reported_frametime;
            return;
        }
        // vsdk.h's min / max macros against CAM_PI / 4 (exact in float and double).
        if w(yaw) - w(a) > 0.0 {
            d = if d < CAM_PI / 4.0 { d } else { CAM_PI / 4.0 };
        } else {
            d = if d > -CAM_PI / 4.0 { d } else { -CAM_PI / 4.0 };
        }
        (*c).yaw = (w(yaw) - w(reported_frametime) * w(d)) as f32;
    }
    (*c).wanted_dir = ZERO3;
}

/// 0x477ea0 camera::compute_eye_pos (x, z, y in that order; sinf / cosf as the build calls them).
pub unsafe fn compute_eye_pos(c: *mut camera) -> cam_vector3 {
    count(F_COMPUTE_EYE_POS);
    let s = sinf((*c).yaw);
    let x = (w(s) * w((*c).distance) * w((*c).zoom) + w((*c).look_at.x)) as f32;
    let co = cosf((*c).yaw);
    let z = (w(co) * w((*c).distance) * w((*c).zoom) + w((*c).look_at.z)) as f32;
    let y = (w((*c).elevation) * w((*c).zoom) + w((*c).height[0]) + w((*c).eye_offset)) as f32;
    cam_vector3 { x, y, z }
}

/// 0x477f10 camera::get_target_offset.
pub unsafe fn get_target_offset(c: *mut camera) -> cam_vector3 {
    count(F_GET_TARGET_OFFSET);
    cam_vector3 {
        x: (*c).look_at.x - (*c).eye_pos.x,
        y: (w((*c).height[0]) - w((*c).eye_pos.y) + w((*c).eye_offset)) as f32,
        z: (*c).look_at.z - (*c).eye_pos.z,
    }
}

/// The ring step of update_orientation: `i = i - 1 < 0 ? 3 : i - 1`.
#[inline(always)]
fn ring_prev(i: i32) -> i32 {
    if i.wrapping_sub(1) < 0 {
        3
    } else {
        i - 1
    }
}

/// 0x477f60 camera::update_orientation.
pub unsafe fn update_orientation(c: *mut camera) {
    count(F_UPDATE_ORIENTATION);
    let off = get_target_offset(c);
    let rft = reported_frametime;
    if (*c).orient_mode != 2 {
        (*c).dir_history[0] = off;
        (*c).dt_history[0] = rft;
        (*c).history_index = 1;
        (*c).history_count = 1;
        rs_cb_camera_matrix_set_from_forward(addr_of_mut!((*c).eye_orient), &off);
        return;
    }
    // history_index is always 0..3 here (the original indexes without a check; the Rust keeps the raw indexing).
    let hd = addr_of_mut!((*c).dir_history) as *mut cam_vector3;
    let ht = addr_of_mut!((*c).dt_history) as *mut f32;
    *hd.offset((*c).history_index as isize) = off;
    *ht.offset((*c).history_index as isize) = rft;
    (*c).history_index = ((*c).history_index + 1) % 4;
    if (*c).history_count < 4 {
        (*c).history_count += 1;
    }
    let mut total: f32 = 0.0;
    let mut i = (*c).history_index;
    let mut n = (*c).history_count;
    while n > 0 {
        i = ring_prev(i);
        total += *ht.offset(i as isize);
        n -= 1;
    }
    let mut wt: [f32; 4] = [0.0; 4];
    let wp = wt.as_mut_ptr();
    i = (*c).history_index;
    n = (*c).history_count;
    while n > 0 {
        i = ring_prev(i);
        *wp.offset(i as isize) = *ht.offset(i as isize) / total;
        n -= 1;
    }
    let mut avg = ZERO3; // vector3::zero
    let nn = (*c).history_count;
    i = (*c).history_index;
    let mut k = nn;
    while k > 0 {
        i = ring_prev(i);
        let t = vscale(*hd.offset(i as isize), *wp.offset(i as isize));
        avg.x += t.x;
        avg.y += t.y;
        avg.z += t.z;
        k -= 1;
    }
    // avg *= 1.0f / n: the quotient in double, rounded to the float parameter.
    let s = (1.0f64 / nn as f64) as f32;
    avg.x *= s;
    avg.y *= s;
    avg.z *= s;
    rs_cb_camera_matrix_set_from_forward(addr_of_mut!((*c).eye_orient), &avg);
}

/// 0x478130 camera::update_eye_position.
pub unsafe fn update_eye_position(c: *mut camera) {
    count(F_UPDATE_EYE_POSITION);
    let wanted = if (*c).mode == 5 { (*c).fixed_eye } else { compute_eye_pos(c) };
    let d = vsub(wanted, (*c).eye_pos);
    let mut k: f32 = if (*c).mode == 5 { 0.3 } else { 0.5 };
    if (*c).elevation >= 4.0 {
        let h: f32 = (*c).zoom * (*c).elevation;
        let sq = crate::pfgeom::sqrt_f64(w(d.x) * w(d.x) + w(d.z) * w(d.z)) as f32;
        let r: f32 = ((w(sq) + w((*c).distance) * w((*c).zoom)) / (w(h) + w(d.y))) as f32;
        if r > 1.3 {
            k = 0.25;
        } else if r >= 0.857 {
            k = (w(k) - (w(r) - w(0.857f32)) * (w(k) - w(0.25f32)) * w(2.2573366f32)) as f32;
        }
    }
    let t = vscale(vsub(d, vscale((*c).eye_velocity, k)), 2.0);
    let s = (1.0f64 / (w(k) * w(k))) as f32;
    let accel = vscale(t, s);
    let rft = reported_frametime;
    approach_value(addr_of_mut!((*c).eye_pos.x), addr_of_mut!((*c).eye_velocity.x), accel.x, rft, wanted.x);
    approach_value(addr_of_mut!((*c).eye_pos.y), addr_of_mut!((*c).eye_velocity.y), accel.y, rft, wanted.y);
    approach_value(addr_of_mut!((*c).eye_pos.z), addr_of_mut!((*c).eye_velocity.z), accel.z, rft, wanted.z);
    if w((*c).eye_offset_wanted) - w((*c).eye_offset) >= 0.0 {
        (*c).eye_offset = (w((*c).eye_offset) + w(camera_eye_offset_speed) * w(rft)) as f32;
        if (*c).eye_offset > (*c).eye_offset_wanted {
            (*c).eye_offset = (*c).eye_offset_wanted;
        }
    } else {
        (*c).eye_offset = (w((*c).eye_offset) - w(camera_eye_offset_speed) * w(rft)) as f32;
        if (*c).eye_offset < (*c).eye_offset_wanted {
            (*c).eye_offset = (*c).eye_offset_wanted;
        }
    }
    let target = (*c).target;
    if !target.is_null() {
        if rs_cb_camera_obj_is_living(target) && rs_cb_camera_char_forward_speed(target) > 0.01 {
            (*c).orient_mode = 2;
        } else if len(vsub((*c).eye_pos, wanted)) < 0.001 {
            (*c).orient_mode = 0;
        }
        if (*c).orient_mode == 0 && fabsf((*c).input_yaw) > 0.0 {
            (*c).orient_mode = 1;
        }
    }
}

/// 0x478450 camera_approach_value.
pub unsafe fn approach_value(value: *mut f32, velocity: *mut f32, accel: f32, dt: f32, target: f32) {
    count(F_APPROACH_VALUE);
    // (target - *value < 0) on the double difference: the same as *value > target (as the build compiles it).
    let before: f32 = if w(target) - w(*value) < 0.0 { -1.0 } else { 1.0 };
    let dv: f32 = accel * dt;
    *value = (w(*value) + (w(dv) * 0.5 + w(*velocity)) * w(dt)) as f32;
    *velocity += dv;
    let after: f32 = if w(target) - w(*value) < 0.0 { -1.0 } else { 1.0 };
    if before != after {
        *value = target;
        *velocity = 0.0;
    }
}

/// 0x4784e0 camera::add_occluder (only the index is read).
pub unsafe fn add_occluder(_c: *mut camera, _a: *mut cam_vector3, lobj_index: i32, _start_count: i32, _radius: f32) {
    count(F_ADD_OCCLUDER);
    let n = camera_num_occluders;
    if n >= MAX_CAMERA_OCCLUDERS {
        return;
    }
    let occ = addr_of_mut!(camera_occluders) as *mut i32;
    for i in 0..n {
        if lobj_index == *occ.offset(i as isize) {
            return;
        }
    }
    *occ.offset(n as isize) = lobj_index;
    camera_num_occluders = n + 1;
}

/// 0x478520 camera::find_occluders. The ray's fields the original leaves unset (+0x28, +0x2c, the local ray) are
/// zero here; lobj_raycast reads +0x2c only with flag 2 and writes the local ray before reading it, so nothing reads
/// them (Observed in the code, 2026-12-13).
pub unsafe fn find_occluders(c: *mut camera, a: *mut cam_vector3, b: *mut cam_vector3, radius: f32) -> bool {
    count(F_FIND_OCCLUDERS);
    let start_count = camera_num_occluders;
    let mut index: i32 = 0;
    // The stage byte lobj_raycast_draw_lists keeps through its bool * (0, 1, 2): a u8 here, not a Rust bool.
    let mut blocked: u8 = 0;
    let mut hit = cam_lobj_hit::default();
    if game_flags & GF_CUTSCENE != 0 {
        return false;
    }
    let mut ray = cam_lobj_ray::default(); // the constructor clears min_radius
    ray._unk18 = radius;
    ray.flags = 0;
    ray.require_flags = 2;
    ray.exclude_flags = 0;
    ray.start = *b;
    ray.dir = vsub(*a, *b);
    loop {
        rs_cb_camera_raycast(&mut ray, &mut hit, &mut index, &mut blocked, true);
        if hit.num_hits > 0 {
            add_occluder(c, a, hit.face, start_count, radius);
        }
        if !(hit.num_hits != 0 && camera_num_occluders < MAX_CAMERA_OCCLUDERS) {
            break;
        }
    }
    if camera_num_occluders < MAX_CAMERA_OCCLUDERS {
        index = 0;
        blocked = 0;
        ray.start = *a;
        ray.dir = vsub(*b, *a);
        loop {
            rs_cb_camera_raycast(&mut ray, &mut hit, &mut index, &mut blocked, true);
            if hit.num_hits > 0 {
                add_occluder(c, a, hit.face, start_count, radius);
            }
            if !(hit.num_hits != 0 && camera_num_occluders < MAX_CAMERA_OCCLUDERS) {
                break;
            }
        }
    }
    camera_num_occluders > 0 || camera_occluders_unk > 0
}

/// 0x478700 camera::smooth_height (with the original's overshoot bug, see the C++).
pub unsafe fn smooth_height(c: *mut camera, h: f32) {
    count(F_SMOOTH_HEIGHT);
    if fabsf((*c).height[0] - h) > 0.3 {
        (*c).height[1] = h;
    }
    if (*c).height[0] != (*c).height[1] {
        let d: f32 = (*c).height[1] - (*c).height[0];
        let mut step: f32 = (w(reported_frametime) * w(d) * 4.0) as f32;
        if fabsf(step) > fabsf(d) {
            step = -d;
        }
        (*c).height[0] += step;
        if fabsf((*c).height[1] - (*c).height[0]) < 0.001 {
            (*c).height[0] = (*c).height[1];
        }
    }
}

/// 0x4787b0 camera::auto_view_update.
pub unsafe fn auto_view_update(c: *mut camera) {
    count(F_AUTO_VIEW_UPDATE);
    if (*c).mode != 2 || (*c).target.is_null() {
        return;
    }
    if (game_flags & GF_SOLO_MODE) != 0 && (*c).elevation < 4.0 {
        return;
    }
    if game_flags & GF_CONVERSATION != 0 {
        return;
    }
    if Ai_paused != 0 {
        return;
    }
    if !rs_cb_camera_timer_elapsed(addr_of_mut!((*c).auto_view_timer)) {
        return;
    }
    rs_cb_camera_timer_set_timeout(addr_of_mut!((*c).auto_view_timer), 1000);
    if (*c).flags & CAMF_FOLLOW_TARGET == 0 {
        return;
    }
    let near_enemy = enemy_near_leader(c);
    if (*c).elevation < 4.0 {
        if near_enemy {
            view_high(c);
        }
    } else if !near_enemy {
        if (*c).enemy_near == 1 {
            rs_cb_camera_timer_set_timeout(addr_of_mut!((*c).auto_view_timer), 5000);
        } else {
            view_low(c);
        }
    }
    (*c).enemy_near = near_enemy as u8;
}

/// 0x478890 camera::get_state.
pub unsafe fn get_state(c: *mut camera, out: *mut u32) {
    count(F_GET_STATE);
    *out = (*c).flags;
    *out.add(1) = (*c).distance.to_bits();
    *out.add(2) = (*c).yaw.to_bits();
    *out.add(3) = (*c).zoom.to_bits();
    *out.add(4) = (*c).elevation.to_bits();
    *out.add(5) = (*c).fov.to_bits();
    *out.add(6) = (*c).look_height.to_bits();
    *out.add(7) = (*c).mode as u32;
    *out.add(8) = (*c).prev_mode as u32;
}

/// 0x4788e0 camera::set_state.
pub unsafe fn set_state(c: *mut camera, inp: *const u32) {
    count(F_SET_STATE);
    (*c).flags = *inp;
    (*c).distance = f32::from_bits(*inp.add(1));
    (*c).yaw = f32::from_bits(*inp.add(2));
    (*c).zoom = f32::from_bits(*inp.add(3));
    (*c).elevation = f32::from_bits(*inp.add(4));
    (*c).fov = f32::from_bits(*inp.add(5));
    (*c).look_height = f32::from_bits(*inp.add(6));
    (*c).mode = *inp.add(7) as i32;
    (*c).prev_mode = *inp.add(8) as i32;
}

/// 0x478930 camera::view_high.
pub unsafe fn view_high(c: *mut camera) {
    count(F_VIEW_HIGH);
    set_view_params(c, 6.0, 7.0, 1.0, 0.3, 1.0);
    rs_cb_camera_fog_high();
}

/// 0x478960 camera::view_low.
pub unsafe fn view_low(c: *mut camera) {
    count(F_VIEW_LOW);
    set_view_params(c, 6.0, 2.0, 0.8, 3.3, -1.5);
    rs_cb_camera_fog_low();
}

/// 0x478990 camera::frame. Reads the target without a NULL test, as the original (a NULL target faults on the read
/// of its position in both languages).
pub unsafe fn frame(c: *mut camera) {
    count(F_FRAME);
    let last_pos = addr_of_mut!(rs_camera_last_pos);
    let last_target_pos = addr_of_mut!(rs_camera_last_target_pos);
    if !(*c).target.is_null() && (*c).flags & CAMF_FOLLOW_TARGET != 0 {
        update_target_pos(c);
        apply_input_deltas(c);
        auto_rotate_update(c);
        smooth_height(c, (*c).look_at.y);
        update_eye_position(c);
        update_orientation(c);
    }
    let target = (*c).target;
    let tpos = *rs_cb_camera_obj_pos(target);
    if len_sq(vsub(tpos, *last_target_pos)) > 0.0064 {
        *last_target_pos = tpos;
    }
    if len_sq(vsub((*c).eye_pos, *last_pos)) > 0.0064 {
        *last_pos = (*c).eye_pos;
    }
    camera_num_occluders = 0;
    camera_occluders_unk = 0;
    let mut p = *last_target_pos;
    let mut r: f32 = rs_cb_camera_obj_bound_radius(target) * 0.8;
    let h = (*c).look_height;
    if h < r {
        r = h;
    }
    p.y = (*last_target_pos).y + r;
    find_occluders(c, &mut p, last_pos, 0.0);
    if (*c).elevation < 4.0 {
        (*c).zoom_low = (*c).zoom;
    } else {
        (*c).zoom_high = (*c).zoom;
    }
    (*c).input_yaw = 0.0;
    (*c).input_zoom = 0.0;
    (*c).input_elevation = 0.0;
    auto_view_update(c);
    if !(*c).target.is_null() && (*c).flags & CAMF_FOLLOW_TARGET != 0 && (*c).flags & CAMF_FOLLOW_VIEW != 0 {
        copy_follow_view(c);
        return;
    }
    if (*c).flags & CAMF_SEQUENCE != 0 {
        update_sequence(c);
        let seq = (*c).sequence;
        if rs_cb_camera_seq_get_state(seq) == 1 && rs_cb_camera_blend_time_left(seq) == 0.0 {
            end_sequence(c, true);
        }
    } else if (*c).mode == 5 {
        update_eye_position(c);
        copy_follow_view(c);
        let mut speed: f32 = 0.0;
        let t = (*c).target;
        if rs_cb_camera_obj_is_living(t) {
            speed = rs_cb_camera_char_forward_speed(t);
        }
        if (*c).orient_mode == 0 || speed > 0.01 {
            (*c).flags |= CAMF_FOLLOW_TARGET;
            set_mode(c, 4);
        }
    }
    if (*c).flags & CAMF_FOLLOW_VIEW == 0 && (*c).flags & CAMF_FREE_LOOK != 0 {
        free_look_update(c);
    }
}

/// 0x478d20 camera_level_reset.
pub unsafe fn level_reset() {
    count(F_LEVEL_RESET);
    let c = addr_of_mut!(game_camera);
    (*c).fov = 73.74; // camera_fov
    camera_num_occluders = 0;
    camera_occluders_unk = 0;
    resume_follow(c);
}

/// 0x478d40 camera_leave_level.
pub unsafe fn leave_level() {
    count(F_LEAVE_LEVEL);
    let c = addr_of_mut!(game_camera);
    if (*c).mode == 5 || (*c).mode == 3 {
        resume_follow(c);
        set_mode(c, 4);
    }
}

/// 0x478e00 camera::update_target_pos.
pub unsafe fn update_target_pos(c: *mut camera) {
    count(F_UPDATE_TARGET_POS);
    let t = (*c).target;
    if t.is_null() {
        (*c).look_at = ZERO3;
    } else {
        (*c).look_at = vadd(*rs_cb_camera_obj_pos(t), *rs_cb_camera_obj_centre_offset(t));
    }
    (*c).look_at.y += (*c).look_height;
}

/// 0x478e70 camera::snap_to_target.
pub unsafe fn snap_to_target(c: *mut camera, update_target: bool, full: bool) {
    count(F_SNAP_TO_TARGET);
    if update_target {
        update_target_pos(c);
    }
    set_height(c, (*c).look_at.y);
    (*c).eye_offset = (*c).eye_offset_wanted;
    if full {
        if cur_level_index == 4 {
            (*c).elevation = 12.0;
            (*c).zoom = 1.0;
        }
        (*c).eye_pos = compute_eye_pos(c);
        (*c).history_index = 0;
        let off = get_target_offset(c);
        (*c).history_count = 0;
        (*c).eye_velocity = ZERO3; // vector3::zero
        (*c)._unk230 = 0;
        (*c).orient_mode = 0;
        rs_cb_camera_matrix_set_from_forward(addr_of_mut!((*c).eye_orient), &off);
    }
    rs_cb_camera_timer_set_timeout(addr_of_mut!((*c).auto_view_timer), 0);
    (*c).enemy_near = 0;
    (*c).flags &= !CAMF_RESTORE_ZOOM;
}

/// 0x478f60 camera::reset_default.
pub unsafe fn reset_default(c: *mut camera) {
    count(F_RESET_DEFAULT);
    (*c).target = null_mut();
    (*c).wanted_dir = ZERO3;
    if (*c).flags & CAMF_DEFAULTS_SET == 0 {
        set_default_view_params(c, 6.0, 2.0, 0.8, 3.3, -1.5);
    }
    (*c).mode = -1;
    set_mode(c, 2);
    (*c).prev_mode = 2;
    snap_to_target(c, true, true);
}

/// 0x478fd0 camera::set_height.
pub unsafe fn set_height(c: *mut camera, h: f32) {
    count(F_SET_HEIGHT);
    (*c).height[0] = h;
    (*c).height[1] = h;
}

/// 0x478ff0 camera::set_target.
pub unsafe fn set_target(c: *mut camera, ch: *mut c_void) {
    count(F_SET_TARGET);
    if ch == (*c).target {
        return;
    }
    let mut d: f32 = 999999.0;
    if !(*c).target.is_null() {
        d = rs_cb_camera_distance(rs_cb_camera_obj_pos((*c).target), rs_cb_camera_obj_pos(ch));
    }
    (*c).target = ch;
    if (*c).flags & CAMF_FOLLOW_VIEW == 0 {
        return;
    }
    if d > 10.0 {
        snap_to_target(c, true, true);
        if (*c).flags & CAMF_FOLLOW_VIEW != 0 {
            copy_follow_view(c);
        }
        return;
    }
    snap_to_target(c, true, false);
    (*c).fixed_eye = compute_eye_pos(c);
    (*c).flags &= !CAMF_FOLLOW_TARGET;
    (*c).orient_mode = 2;
    set_mode(c, 5);
}

/// 0x4790d0 camera::copy_follow_view.
pub unsafe fn copy_follow_view(c: *mut camera) {
    count(F_COPY_FOLLOW_VIEW);
    if (*c).flags & CAMF_FOLLOW_VIEW != 0 {
        (*c).view_pos = (*c).eye_pos;
        (*c).view_orient = (*c).eye_orient;
    }
}

/// 0x479170 camera::set_input.
pub unsafe fn set_input(c: *mut camera, yaw_rate: f32, zoom_rate: f32, elevation_rate: f32) {
    count(F_SET_INPUT);
    (*c).input_yaw = yaw_rate;
    (*c).input_zoom = zoom_rate;
    (*c).input_elevation = elevation_rate;
}

/// 0x4791a0 camera::free_look_update.
pub unsafe fn free_look_update(c: *mut camera) {
    count(F_FREE_LOOK_UPDATE);
    if (*c).flags & CAMF_FOLLOW_VIEW != 0 || (*c).flags & CAMF_FREE_LOOK == 0 {
        return;
    }
    let dt = reported_frametime;
    if rs_cb_camera_key_is_down(DIK_LCONTROL) || rs_cb_camera_key_is_down(DIK_RCONTROL) {
        let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
        rs_cb_camera_mouse_get_delta(&mut dx, &mut dy, &mut dz);
        if dx != 0 || dy != 0 {
            let ms = w(mlook_sensitivity);
            let p = (dy as f64 * ms * w(0.01f32)) as f32;
            let h = (dx as f64 * ms * w(0.01f32)) as f32;
            let mut rot = cam_matrix::default();
            rs_cb_camera_matrix_from_angles(&mut rot, p, 0.0, h);
            let mut m = cam_matrix::default();
            rs_cb_camera_matrix_mul(&mut m, addr_of!((*c).view_orient), &rot);
            (*c).view_orient = m;
            rs_cb_camera_matrix_orthogonalize(addr_of_mut!((*c).view_orient));
        }
    }
    rs_cb_camera_movement_read_controls(addr_of_mut!((*c).view_pos), addr_of_mut!((*c).view_orient), dt);
}

/// The shot's first view, shared by start_sequence and update_sequence's case 0: the axes are (right, -forward,
/// -up). The fov is set by each caller in its own order (before or after the transform; it does not change the
/// result).
unsafe fn take_shot_view(c: *mut camera, seq: *mut c_void) {
    let mut m = cam_matrix::default();
    rs_cb_camera_matrix_copy(&mut m, rs_cb_camera_seq_get_orient(seq));
    let up = cam_vector3 { x: -m.fvec.x, y: -m.fvec.y, z: -m.fvec.z };
    let fwd = cam_vector3 { x: -m.uvec.x, y: -m.uvec.y, z: -m.uvec.z };
    rs_cb_camera_matrix_set_from_forward_up(addr_of_mut!((*c).view_orient), &fwd, &up);
    (*c).view_pos = *rs_cb_camera_seq_get_pos(seq);
}

unsafe fn apply_seq_transform(c: *mut camera) {
    if (*c).flags & CAMF_SEQ_TRANSFORM != 0 {
        rs_cb_camera_vector3_unrotate(addr_of_mut!((*c).view_pos), addr_of!((*c).seq_orient));
        (*c).view_pos = vadd((*c).view_pos, (*c).seq_origin);
        let mut m = cam_matrix::default();
        rs_cb_camera_matrix_mul(&mut m, addr_of!((*c).seq_orient), addr_of!((*c).view_orient));
        (*c).view_orient = m;
    }
}

/// 0x4792c0 camera::start_sequence.
pub unsafe fn start_sequence(c: *mut camera, seq: *mut c_void) {
    count(F_START_SEQUENCE);
    if (*c).flags & CAMF_SEQUENCE != 0 {
        end_sequence(c, true);
    }
    (*c).sequence = seq;
    if seq.is_null() {
        return;
    }
    rs_cb_camera_shot_sample(seq);
    push_state(c);
    set_follow_flags(c, false, false);
    take_shot_view(c, seq);
    apply_seq_transform(c);
    (*c).fov = rs_cb_camera_shot_fov(seq) * 0.31830987;
    (*c).flags |= CAMF_SEQUENCE;
}

/// 0x479430 camera::cut_to_view_stub (an empty body).
pub unsafe fn cut_to_view_stub(_c: *mut camera, _pos: *mut cam_vector3, _orient: *mut cam_matrix, _d: f32, _a: f32, _b: f32) {
    count(F_CUT_TO_VIEW_STUB);
}

/// 0x479480 camera::update_sequence.
pub unsafe fn update_sequence(c: *mut camera) {
    count(F_UPDATE_SEQUENCE);
    if (*c).sequence.is_null() || (*c).flags & CAMF_SEQUENCE == 0 || game_flags & GF_PAUSED != 0 {
        return;
    }
    match rs_cb_camera_seq_get_state((*c).sequence) {
        0 => {
            rs_cb_camera_shot_sample((*c).sequence);
            take_shot_view(c, (*c).sequence);
            (*c).fov = rs_cb_camera_shot_fov((*c).sequence) * 0.31830987;
            apply_seq_transform(c);
        }
        1 => {
            rs_cb_camera_blend_advance((*c).sequence, reported_frametime);
            (*c).view_pos = *rs_cb_camera_seq_get_pos((*c).sequence);
            (*c).view_orient = *rs_cb_camera_seq_get_orient((*c).sequence);
        }
        _ => {}
    }
}

/// 0x4796a0 camera::enemy_near_leader (this unused).
pub unsafe fn enemy_near_leader(_c: *mut camera) -> bool {
    count(F_ENEMY_NEAR_LEADER);
    let cc = cur_character;
    if cc.is_null() {
        return false;
    }
    let t = rs_cb_camera_char_ai_target(cc);
    if t != -1 {
        let ch = rs_cb_camera_living_from_handle(t);
        if !ch.is_null() && rs_cb_camera_char_is_enemy(cc, ch) {
            return true;
        }
    }
    let sentinel = rs_cb_camera_living_list();
    let mut ch = rs_cb_camera_live_next(sentinel);
    while ch != sentinel {
        if rs_cb_camera_char_type(ch) != 7
            && rs_cb_camera_char_is_enemy(cc, ch)
            && rs_cb_camera_distance_squared(rs_cb_camera_obj_pos(ch), rs_cb_camera_obj_pos(cc)) < 64.0
        {
            return true;
        }
        ch = rs_cb_camera_live_next(ch);
    }
    false
}

/// 0x479740 camera::set_follow_flags.
pub unsafe fn set_follow_flags(c: *mut camera, a: bool, b: bool) {
    count(F_SET_FOLLOW_FLAGS);
    if (*c).flags & CAMF_SEQUENCE != 0 {
        end_sequence(c, !b);
    }
    (*c).flags = ((*c).flags & !(CAMF_FOLLOW_VIEW | CAMF_FOLLOW_TARGET | CAMF_FREE_LOOK))
        | ((((b as u32) << 3) | (a as u32)) << 1);
}

/// 0x479790 camera::resume_follow.
pub unsafe fn resume_follow(c: *mut camera) {
    count(F_RESUME_FOLLOW);
    if (*c).flags & CAMF_SEQUENCE != 0 {
        end_sequence(c, true);
    }
    (*c).flags |= CAMF_FOLLOW_VIEW | CAMF_FOLLOW_TARGET;
}

/// 0x4797b0 camera::push_state.
pub unsafe fn push_state(c: *mut camera) {
    count(F_PUSH_STATE);
    if (*c).num_saved_states < 8 {
        let s = addr_of_mut!((*c).saved_states) as *mut [u32; 9];
        get_state(c, s.add((*c).num_saved_states as usize) as *mut u32);
        (*c).num_saved_states += 1;
    }
}

/// 0x4797d0 camera::pop_state.
pub unsafe fn pop_state(c: *mut camera) {
    count(F_POP_STATE);
    if (*c).num_saved_states > 0 {
        (*c).num_saved_states -= 1;
        let s = addr_of!((*c).saved_states) as *const [u32; 9];
        set_state(c, s.add((*c).num_saved_states as usize) as *const u32);
    }
}

/// 0x479440 camera::free_sequence (round 15, 2026-12-23): a blend (state 1) is deleted through its virtual destructor, a shot (state 0)
/// only dropped. Called only from the glue under link-build --retire camera; without it the C++ body runs.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_camera_free_sequence(c: *mut camera) {
    let seq = (*c).sequence;
    if seq.is_null() {
        return;
    }
    match rs_cb_camera_seq_get_state(seq) {
        1 => {
            rs_cb_camera_seq_delete(seq);
            (*c).sequence = null_mut();
        }
        0 => (*c).sequence = null_mut(),
        _ => {}
    }
}

/// 0x4797f0 camera::end_sequence (free_sequence through the glue: the C++'s, or rs_camera_free_sequence under --retire camera).
pub unsafe fn end_sequence(c: *mut camera, restore: bool) {
    count(F_END_SEQUENCE);
    rs_cb_camera_free_sequence(c);
    if restore {
        pop_state(c);
    }
    (*c).flags &= !CAMF_SEQUENCE;
    game_flags &= !0x800;
}

/// 0x479830 camera::set_view_params.
pub unsafe fn set_view_params(c: *mut camera, dist: f32, elev: f32, z: f32, lh: f32, eye_off: f32) {
    count(F_SET_VIEW_PARAMS);
    (*c).distance = dist;
    (*c).elevation = elev;
    (*c).zoom = z;
    (*c).look_height = lh;
    (*c).eye_offset_wanted = eye_off;
    (*c).orient_mode = 2;
}

/// 0x479870 camera::set_default_view_params.
pub unsafe fn set_default_view_params(c: *mut camera, dist: f32, elev: f32, z: f32, lh: f32, eye_off: f32) {
    count(F_SET_DEFAULT_VIEW_PARAMS);
    (*c).default_distance = dist;
    (*c).default_elevation = elev;
    (*c).default_zoom = z;
    (*c).default_look_height = lh;
    (*c).default_eye_offset = eye_off;
    (*c).flags |= CAMF_DEFAULTS_SET;
}

/// 0x4798b0 camera::sync_yaw_to_target. As in the original, an infinite heading never leaves the first loop.
pub unsafe fn sync_yaw_to_target(c: *mut camera) {
    count(F_SYNC_YAW_TO_TARGET);
    let t = (*c).target;
    if t.is_null() {
        return;
    }
    let (mut h, mut b, mut p) = (0.0f32, 0.0f32, 0.0f32);
    rs_cb_camera_matrix_extract_angles(rs_cb_camera_obj_orient(t), &mut p, &mut b, &mut h);
    let mut y: f32 = h + CAM_PI;
    while y >= CAM_PI {
        y -= CAM_TWO_PI;
    }
    while y < -CAM_PI {
        y += CAM_TWO_PI;
    }
    (*c).yaw = y;
}

/// 0x479930 camera::set_mode.
pub unsafe fn set_mode(c: *mut camera, m: i32) {
    count(F_SET_MODE);
    if (*c).mode == m {
        return;
    }
    if (*c).high_view_suppressed != 0 && m == 3 {
        (*c).high_view_requested = 1;
        return;
    }
    (*c).high_view_requested = 0;
    let new_mode;
    if m == 4 {
        if (*c).flags & CAMF_FOLLOW_TARGET == 0 {
            (*c).flags |= CAMF_FOLLOW_TARGET;
            new_mode = (*c).prev_mode;
        } else if (*c).flags & CAMF_BACK_TO_HIGH != 0 {
            (*c).flags &= !CAMF_BACK_TO_HIGH;
            new_mode = 3;
        } else {
            new_mode = (*c).prev_mode;
        }
    } else if m == 3 && (*c).flags & CAMF_FOLLOW_TARGET == 0 {
        (*c).flags |= CAMF_FOLLOW_TARGET;
        new_mode = m;
    } else {
        new_mode = m;
    }
    if new_mode == (*c).mode {
        return;
    }
    if (*c).mode == 3 || (*c).mode == 5 {
        if (*c).mode == 3 && m == 5 {
            (*c).flags |= CAMF_BACK_TO_HIGH;
        }
    } else {
        (*c).prev_mode = (*c).mode;
    }
    (*c).mode = new_mode;
    if new_mode == 5 {
        return;
    }
    if new_mode == 1 || new_mode == 3 {
        view_high(c);
    } else if new_mode == 0 {
        view_low(c);
    } else if new_mode == 2 && ((*c).prev_mode != 2 || m == 4) {
        view_low(c);
        rs_cb_camera_timer_set_timeout(addr_of_mut!((*c).auto_view_timer), 0);
        auto_view_update(c);
    }
    (*c).flags &= !CAMF_BACK_TO_HIGH;
    if (*c).elevation < 4.0 {
        (*c).zoom = (*c).zoom_low;
    } else {
        (*c).zoom = (*c).zoom_high;
    }
}

/// 0x479a60 camera::cycle_mode.
pub unsafe fn cycle_mode(c: *mut camera) -> bool {
    count(F_CYCLE_MODE);
    if cur_level_index == 4 {
        return false;
    }
    let mode = (*c).mode;
    let m = if mode == 0 {
        1
    } else if mode == 1 || ((*c).high_view_suppressed != 0 && mode == 3) {
        2
    } else if mode == 2 {
        0
    } else {
        return false;
    };
    set_mode(c, m);
    (*c).prev_mode = (*c).mode;
    true
}

/// 0x479ad0 camera::set_sequence_transform.
pub unsafe fn set_sequence_transform(c: *mut camera, origin: *const cam_vector3, orient: *const cam_matrix) {
    count(F_SET_SEQUENCE_TRANSFORM);
    if !origin.is_null() {
        (*c).seq_origin = *origin;
        (*c).seq_orient = *orient;
        (*c).flags |= CAMF_SEQ_TRANSFORM;
    } else {
        (*c).flags &= !CAMF_SEQ_TRANSFORM;
    }
}

// ---- The exports ----------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_camera_apply_input_deltas(c: *mut camera) {
    apply_input_deltas(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_auto_rotate_update(c: *mut camera) {
    auto_rotate_update(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_compute_eye_pos(c: *mut camera, out: *mut cam_vector3) {
    *out = compute_eye_pos(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_get_target_offset(c: *mut camera, out: *mut cam_vector3) {
    *out = get_target_offset(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_update_orientation(c: *mut camera) {
    update_orientation(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_update_eye_position(c: *mut camera) {
    update_eye_position(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_approach_value(value: *mut f32, velocity: *mut f32, accel: f32, dt: f32, target: f32) {
    approach_value(value, velocity, accel, dt, target)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_add_occluder(c: *mut camera, a: *mut cam_vector3, lobj_index: i32, start_count: i32, radius: f32) {
    add_occluder(c, a, lobj_index, start_count, radius)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_find_occluders(c: *mut camera, a: *mut cam_vector3, b: *mut cam_vector3, radius: f32) -> bool {
    find_occluders(c, a, b, radius)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_smooth_height(c: *mut camera, h: f32) {
    smooth_height(c, h)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_auto_view_update(c: *mut camera) {
    auto_view_update(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_get_state(c: *mut camera, out: *mut u32) {
    get_state(c, out)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_state(c: *mut camera, inp: *const u32) {
    set_state(c, inp)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_view_high(c: *mut camera) {
    view_high(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_view_low(c: *mut camera) {
    view_low(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_frame(c: *mut camera) {
    frame(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_level_reset() {
    level_reset()
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_leave_level() {
    leave_level()
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_update_target_pos(c: *mut camera) {
    update_target_pos(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_snap_to_target(c: *mut camera, update_target: bool, full: bool) {
    snap_to_target(c, update_target, full)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_reset_default(c: *mut camera) {
    reset_default(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_height(c: *mut camera, h: f32) {
    set_height(c, h)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_target(c: *mut camera, ch: *mut c_void) {
    set_target(c, ch)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_copy_follow_view(c: *mut camera) {
    copy_follow_view(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_input(c: *mut camera, yaw_rate: f32, zoom_rate: f32, elevation_rate: f32) {
    set_input(c, yaw_rate, zoom_rate, elevation_rate)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_free_look_update(c: *mut camera) {
    free_look_update(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_start_sequence(c: *mut camera, seq: *mut c_void) {
    start_sequence(c, seq)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_cut_to_view_stub(c: *mut camera, pos: *mut cam_vector3, orient: *mut cam_matrix, d: f32, a: f32, b: f32) {
    cut_to_view_stub(c, pos, orient, d, a, b)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_update_sequence(c: *mut camera) {
    update_sequence(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_enemy_near_leader(c: *mut camera) -> bool {
    enemy_near_leader(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_follow_flags(c: *mut camera, a: bool, b: bool) {
    set_follow_flags(c, a, b)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_resume_follow(c: *mut camera) {
    resume_follow(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_push_state(c: *mut camera) {
    push_state(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_pop_state(c: *mut camera) {
    pop_state(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_end_sequence(c: *mut camera, restore: bool) {
    end_sequence(c, restore)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_view_params(c: *mut camera, dist: f32, elev: f32, z: f32, lh: f32, eye_off: f32) {
    set_view_params(c, dist, elev, z, lh, eye_off)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_default_view_params(c: *mut camera, dist: f32, elev: f32, z: f32, lh: f32, eye_off: f32) {
    set_default_view_params(c, dist, elev, z, lh, eye_off)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_sync_yaw_to_target(c: *mut camera) {
    sync_yaw_to_target(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_mode(c: *mut camera, m: i32) {
    set_mode(c, m)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_cycle_mode(c: *mut camera) -> bool {
    cycle_mode(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_camera_set_sequence_transform(c: *mut camera, origin: *const cam_vector3, orient: *const cam_matrix) {
    set_sequence_transform(c, origin, orient)
}

// ---- cargo test: stand-ins for the C++ globals and shims ------------------------------------------------------------

#[cfg(test)]
#[allow(static_mut_refs, dead_code)]
mod test_env {
    use super::*;
    pub static mut game_camera: camera = unsafe { core::mem::zeroed() };
    pub static mut camera_occluders: [i32; 32] = [0; 32];
    pub static mut camera_num_occluders: i32 = 0;
    pub static mut camera_occluders_unk: i32 = 0;
    pub static mut camera_zoom_max: f32 = 1.0;
    pub static mut camera_eye_offset_speed: f32 = 1.5;
    pub static mut mlook_sensitivity: f32 = 1.0;
    pub static mut reported_frametime: f32 = 0.025;
    pub static mut cur_level_index: i32 = 1;
    pub static mut game_flags: i32 = 0;
    pub static mut Ai_paused: u8 = 0;
    pub static mut cur_character: *mut c_void = null_mut();
    pub static mut rs_camera_last_pos: cam_vector3 = ZERO3;
    pub static mut rs_camera_last_target_pos: cam_vector3 = ZERO3;
    pub static mut FOG_CALLS: u32 = 0;
    pub static mut TIMER_TICKER: i32 = 1000;
    pub static TEST_POS: cam_vector3 = cam_vector3 { x: 1.0, y: 2.0, z: 3.0 };
    pub unsafe fn rs_cb_camera_obj_pos(_: *mut c_void) -> *const cam_vector3 {
        &TEST_POS
    }
    pub unsafe fn rs_cb_camera_obj_centre_offset(_: *mut c_void) -> *const cam_vector3 {
        &ZERO3
    }
    pub unsafe fn rs_cb_camera_obj_bound_radius(_: *mut c_void) -> f32 {
        0.5
    }
    pub unsafe fn rs_cb_camera_obj_orient(_: *mut c_void) -> *const cam_matrix {
        null_mut()
    }
    pub unsafe fn rs_cb_camera_obj_is_living(_: *mut c_void) -> bool {
        false
    }
    pub unsafe fn rs_cb_camera_char_forward_speed(_: *mut c_void) -> f32 {
        0.0
    }
    pub unsafe fn rs_cb_camera_char_ai_target(_: *mut c_void) -> i32 {
        -1
    }
    pub unsafe fn rs_cb_camera_char_type(_: *mut c_void) -> i32 {
        7
    }
    pub unsafe fn rs_cb_camera_char_is_enemy(_: *mut c_void, _: *mut c_void) -> bool {
        false
    }
    pub unsafe fn rs_cb_camera_living_from_handle(_: i32) -> *mut c_void {
        null_mut()
    }
    pub unsafe fn rs_cb_camera_living_list() -> *mut c_void {
        null_mut()
    }
    pub unsafe fn rs_cb_camera_live_next(_: *mut c_void) -> *mut c_void {
        null_mut()
    }
    pub unsafe fn rs_cb_camera_vector3_is_zero(v: *const cam_vector3) -> i32 {
        ((*v).x == 0.0 && (*v).y == 0.0 && (*v).z == 0.0) as i32
    }
    pub unsafe fn rs_cb_camera_vector3_unrotate(_: *mut cam_vector3, _: *const cam_matrix) {}
    pub unsafe fn rs_cb_camera_distance(a: *const cam_vector3, b: *const cam_vector3) -> f32 {
        len(vsub(*a, *b))
    }
    pub unsafe fn rs_cb_camera_distance_squared(a: *const cam_vector3, b: *const cam_vector3) -> f32 {
        len_sq(vsub(*a, *b))
    }
    pub unsafe fn rs_cb_camera_matrix_copy(out: *mut cam_matrix, m: *const cam_matrix) {
        *out = *m;
    }
    pub unsafe fn rs_cb_camera_matrix_from_angles(_: *mut cam_matrix, _: f32, _: f32, _: f32) {}
    pub unsafe fn rs_cb_camera_matrix_mul(_: *mut cam_matrix, _: *const cam_matrix, _: *const cam_matrix) {}
    pub unsafe fn rs_cb_camera_matrix_set_from_forward(m: *mut cam_matrix, fwd: *const cam_vector3) {
        (*m).fvec = *fwd;
    }
    pub unsafe fn rs_cb_camera_matrix_set_from_forward_up(_: *mut cam_matrix, _: *const cam_vector3, _: *const cam_vector3) {}
    pub unsafe fn rs_cb_camera_matrix_orthogonalize(_: *mut cam_matrix) {}
    pub unsafe fn rs_cb_camera_matrix_extract_angles(_: *const cam_matrix, _: *mut f32, _: *mut f32, _: *mut f32) {}
    pub unsafe fn rs_cb_camera_timer_elapsed(t: *mut i32) -> bool {
        *t >= 0 && *t <= TIMER_TICKER
    }
    pub unsafe fn rs_cb_camera_timer_set_timeout(t: *mut i32, ms: i32) {
        *t = TIMER_TICKER + ms;
    }
    pub unsafe fn rs_cb_camera_fog_high() {
        FOG_CALLS += 1;
    }
    pub unsafe fn rs_cb_camera_fog_low() {
        FOG_CALLS += 1;
    }
    pub unsafe fn rs_cb_camera_raycast(_: *mut cam_lobj_ray, hit: *mut cam_lobj_hit, _: *mut i32, _: *mut u8, _: bool) -> i32 {
        (*hit).num_hits = 0;
        0
    }
    pub unsafe fn rs_cb_camera_key_is_down(_: i32) -> bool {
        false
    }
    pub unsafe fn rs_cb_camera_mouse_get_delta(_: *mut i32, _: *mut i32, _: *mut i32) {}
    pub unsafe fn rs_cb_camera_movement_read_controls(_: *mut cam_vector3, _: *mut cam_matrix, _: f32) {}
    pub unsafe fn rs_cb_camera_seq_get_state(_: *mut c_void) -> i32 {
        0
    }
    pub unsafe fn rs_cb_camera_seq_get_pos(_: *mut c_void) -> *const cam_vector3 {
        &ZERO3
    }
    pub unsafe fn rs_cb_camera_seq_get_orient(_: *mut c_void) -> *const cam_matrix {
        null_mut()
    }
    pub unsafe fn rs_cb_camera_shot_sample(_: *mut c_void) {}
    pub unsafe fn rs_cb_camera_shot_fov(_: *mut c_void) -> f32 {
        0.0
    }
    pub unsafe fn rs_cb_camera_blend_time_left(_: *mut c_void) -> f32 {
        0.0
    }
    pub unsafe fn rs_cb_camera_blend_advance(_: *mut c_void, _: f32) {}
    pub unsafe fn rs_cb_camera_free_sequence(c: *mut camera) {
        (*c).sequence = null_mut();
    }
}

#[cfg(test)]
#[allow(static_mut_refs)]
mod camera_tests {
    use super::*;

    // The tests share the stand-in globals (reported_frametime, cur_level_index): one at a time.
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn fresh() -> camera {
        unsafe { core::mem::zeroed() }
    }

    #[test]
    fn approach_value_snaps_when_crossing() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (mut v, mut vel) = (0.0f32, 0.0f32);
        unsafe { approach_value(&mut v, &mut vel, 100.0, 0.1, 0.2) };
        // 0 + (10 * 0.5 + 0) * 0.1 = 0.5 crosses 0.2: snap, velocity 0.
        assert_eq!((v, vel), (0.2, 0.0));
        let (mut v, mut vel) = (0.0f32, 0.0f32);
        unsafe { approach_value(&mut v, &mut vel, 1.0, 0.1, 5.0) };
        assert_eq!(v, ((0.1f32 as f64) * 0.5 * (0.1f32 as f64)) as f32);
        assert_eq!(vel, 0.1);
    }

    #[test]
    fn input_deltas_clamp_and_world_map() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = fresh();
        c.zoom = 0.1;
        c.elevation = 20.0;
        c.yaw = 6.28;
        c.input_yaw = 10.0;
        unsafe {
            reported_frametime = 0.025;
            cur_level_index = 1;
            apply_input_deltas(&mut c);
        }
        assert_eq!(c.zoom, 0.3);
        assert_eq!(c.elevation, 9.0);
        assert!(c.yaw < CAM_TWO_PI && c.yaw > 0.0);
        unsafe {
            cur_level_index = 4;
            apply_input_deltas(&mut c);
            cur_level_index = 1;
        }
        assert_eq!((c.elevation, c.zoom), (12.0, 1.0));
    }

    #[test]
    fn state_roundtrip_and_stack_limit() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = fresh();
        c.flags = 0x23;
        c.yaw = 1.5;
        c.mode = 2;
        c.prev_mode = 0;
        unsafe {
            for _ in 0..10 {
                push_state(&mut c);
            }
            assert_eq!(c.num_saved_states, 8);
            c.yaw = 0.0;
            c.mode = 1;
            pop_state(&mut c);
        }
        assert_eq!((c.yaw, c.mode, c.flags, c.num_saved_states), (1.5, 2, 0x23, 7));
    }

    #[test]
    fn set_mode_back_and_cycle() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = fresh();
        c.flags = CAMF_FOLLOW_TARGET;
        c.zoom_low = 0.8;
        c.zoom_high = 1.0;
        c.mode = 0;
        c.prev_mode = 0;
        unsafe {
            assert!(cycle_mode(&mut c));
            assert_eq!((c.mode, c.prev_mode), (1, 1));
            assert_eq!((c.elevation, c.zoom), (7.0, 1.0)); // view_high's preset, then zoom_high
            set_mode(&mut c, 5);
            set_mode(&mut c, 4);
            assert_eq!(c.mode, 1); // back to the previous mode
            c.high_view_suppressed = 1;
            set_mode(&mut c, 3);
            assert_eq!((c.mode, c.high_view_requested), (1, 1));
        }
    }

    #[test]
    fn follow_flags_bits() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = fresh();
        c.flags = 0xff;
        unsafe { set_follow_flags(&mut c, true, false) };
        assert_eq!(c.flags & (CAMF_FOLLOW_VIEW | CAMF_FOLLOW_TARGET | CAMF_FREE_LOOK | CAMF_SEQUENCE), CAMF_FOLLOW_TARGET);
        unsafe { set_follow_flags(&mut c, false, true) };
        assert_eq!(c.flags & (CAMF_FOLLOW_VIEW | CAMF_FOLLOW_TARGET | CAMF_FREE_LOOK), CAMF_FREE_LOOK);
    }

    #[test]
    fn orientation_history_weights() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = fresh();
        c.orient_mode = 2;
        c.look_at = cam_vector3 { x: 1.0, y: 0.0, z: 0.0 };
        unsafe {
            reported_frametime = 0.02;
            for _ in 0..6 {
                update_orientation(&mut c);
            }
        }
        assert_eq!((c.history_count, c.history_index), (4, 2));
        // Four equal offsets, equal weights 1/4, then times 1/4: (1/16, ...) as the C++ computes it.
        assert_eq!(c.eye_orient.fvec.x, 0.25f32 * 0.25f32 * 4.0f32 * 0.25f32 * 4.0);
    }

    #[test]
    fn smooth_height_overshoot_bug() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = fresh();
        c.height = [0.0, 0.0];
        unsafe {
            reported_frametime = 0.5; // step 4 * 0.5 * d = 2d overshoots: replaced by -d (the original's bug)
            smooth_height(&mut c, 1.0);
            reported_frametime = 0.025;
        }
        assert_eq!(c.height, [-1.0, 1.0]);
    }
}
