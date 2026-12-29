//! The lights: round 10 of the parallel Rust port (docs/future/rust-port.md, 2026-12-18; notes in
//! src/rust/notes/lights.md). Three C++ units: vsdk/unnamed_lights_0x51e070.cpp (the dynamic light table and the
//! per-vertex shading, Sum.exe 0x51e0c0-0x51faa0), vsdk/unnamed_attached_lights_0x51fb10.cpp (the effects' light tracks
//! and the 24 attached lights) and vsdk/unnamed_ca_render_0x520420.cpp (character_instance::render).
//!
//! Each `rs_lights_<name>` export behaves as the C++ function of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD), bit for bit;
//! src/decomp/modern/rust_lights.cpp defines the public C++ names. All data stays C++'s (the table, the selections, the
//! attached slots, the gr globals): the Rust reads and writes it through its unmangled symbols, at the 64-bit offsets
//! asserted here and in src/decomp/include/engine/rust/lights_rust.h.
//!
//! **The hot chain.** `lights_shade_vertices` (1.7 billion calls over the round-6 scenarios) runs `shade_point` (6.5
//! billion) for each selected light. Here `shade_point` is inlined into it, the colour sum is a local, and only the
//! spot light's path (rare) is a call. The counters are plain adds; the points are counted once per vertex.
//!
//! Floating point (read from the clang x64 assembly, 2026-12-18): an expression of more than one operation is evaluated
//! in f64 and rounded to f32 where C++ stores it, passes it as a float or returns it (`w()` widens, `as f32` rounds); a
//! single operation on two floats is written in f32. `1.0f / 255.0f` is folded in double. `cos(a * 0.5f)` is the double
//! cos; `acos` of a float call's result is acosf; `atan2` of two floats is atan2f.
//! The x87 original keeps a few of these values unrounded (notes, "Float order"); the 64-bit build rounds them, and
//! so does this.

// Every function here reaches a C++ global, which `cargo test` does not link: the test is tools/rust-lights-difftest.mjs.
#![cfg(not(test))]
#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

use crate::glue::{cvtt, floor_i32, sqrt_f64};
use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

// ---- The C++ layouts (64-bit) ---------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector3 {
    x: f32,
    y: f32,
    z: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct matrix {
    rvec: vector3,
    uvec: vector3,
    fvec: vector3,
}

const MAX_LIGHTS: usize = 400;
const MAX_LIGHT_SELECTIONS: usize = 16;
const LIGHT_TYPE_NONE: i32 = 0;
const LIGHT_TYPE_POINT: i32 = 2;
const LIGHT_TYPE_SPOT: i32 = 3;
const ENABLED: u16 = 0x4000;
const DYNAMIC: u16 = 0x8000;

/// vsdk/gr/unnamed_lights_0x51e070.h `light`. `bits`: type (14 bits, signed), enabled (bit 14), dynamic (bit 15).
#[repr(C)]
pub struct light {
    next: *mut light,
    prev: *mut light,
    bits: u16,
    _pad0a: i16,
    pos: vector3,
    dir: vector3,
    angle_a: f32,
    angle_b: f32,
    inner: f32,
    outer: f32,
    r: f32,
    g: f32,
    b: f32,
    inst_pos: vector3,
    inst_dir: vector3,
    inner_sq: f32,
    outer_sq: f32,
    cos_a: f32,
    cos_b: f32,
    bitmap: i32,
    orient: matrix,
    sort_key: f32,
}
const _: () = assert!(size_of::<light>() == 160 && offset_of!(light, bits) == 16 && offset_of!(light, pos) == 20);
const _: () = assert!(offset_of!(light, r) == 60 && offset_of!(light, inst_pos) == 72 && offset_of!(light, cos_b) == 108);
const _: () = assert!(offset_of!(light, orient) == 116 && offset_of!(light, sort_key) == 152);

/// vsdk/geom/vfx.h `attached_light` (0x98 bytes in every build).
#[repr(C)]
pub struct attached_light {
    kind: i8,
    _pad01: [u8; 3],
    orient: [f32; 4],
    pos: vector3,
    world_pos: vector3,
    r: f32,
    g: f32,
    b: f32,
    intensity: f32,
    angle_a: f32,
    angle_b: f32,
    _unk44: f32,
    has_range: u8,
    _pad49: [u8; 3],
    range_near: f32,
    range_far: f32,
    _unk54: u8,
    _unk55: [u8; 0x98 - 0x55],
}
const _: () = assert!(size_of::<attached_light>() == 0x98 && offset_of!(attached_light, pos) == 0x14);
const _: () = assert!(offset_of!(attached_light, r) == 0x2c && offset_of!(attached_light, has_range) == 0x48);
const _: () = assert!(offset_of!(attached_light, range_far) == 0x50 && offset_of!(attached_light, _unk54) == 0x54);

const MAX_ATTACHED_LIGHTS: usize = 24;

/// vfx.h `vfx_channel` (0xc bytes, file data with a 4-byte pointer). `bits`: frame (14), done (bit 14), bytes (15).
#[repr(C)]
pub struct vfx_channel {
    data: u32,
    size: u16,
    base_value: i16,
    cursor: u16,
    bits: u16,
}
const _: () = assert!(size_of::<vfx_channel>() == 0xc && offset_of!(vfx_channel, bits) == 0xa);

/// vfx.h `vfx_light_track` (0x70 bytes). `frames`: the header's word at +0xc (bit 0, then a 15-bit frame count).
#[repr(C)]
pub struct vfx_light_track {
    name: i32,
    link: i32,
    data: u32,
    frames: u16,
    _unk0e: i16,
    pos: [vfx_channel; 3],
    range: vfx_channel,
    r: vfx_channel,
    g: vfx_channel,
    b: vfx_channel,
    on: [u32; 3],
}
const _: () = assert!(size_of::<vfx_light_track>() == 0x70 && offset_of!(vfx_light_track, pos) == 0x10);
const _: () = assert!(offset_of!(vfx_light_track, range) == 0x34 && offset_of!(vfx_light_track, on) == 0x64);

/// vfx.h `vfx_light_desc` (0x30 bytes). `bits`: bone (23), slot (6, signed), on_bone (bit 29), fixed (30), on (31).
#[repr(C)]
pub struct vfx_light_desc {
    owner: u32,
    bits: u32,
    pos: vector3,
    offset: vector3,
    r: u8,
    g: u8,
    b: u8,
    _pad23: u8,
    range: i16,
    _pad26: i16,
    next: u32,
    prev: u32,
}
const _: () = assert!(size_of::<vfx_light_desc>() == 0x30 && offset_of!(vfx_light_desc, range) == 0x24);

const BONE_MASK: u32 = 0x007f_ffff;
const SLOT_SHIFT: u32 = 23;
const SLOT_MASK: u32 = 0x3f << SLOT_SHIFT;
const ON_BONE: u32 = 1 << 29;
const FIXED: u32 = 1 << 30;
const ON: u32 = 1 << 31;

/// vsdk/gr/gr.h `gr_light_desc`, of which character_instance::render reads the first three words and writes the tint.
#[repr(C)]
pub struct gr_light_desc {
    _unk00: i32,
    _unk04: i32,
    _unk08: i32,
    _unk0c: f32,
    appearance: *mut c_void,
    f14: f32,
    tint: [u8; 3],
    _pad1b: u8,
    model_prefix: *const u8,
}
const _: () = assert!(size_of::<gr_light_desc>() == 40 && offset_of!(gr_light_desc, tint) == 28);

// character_instance, ca_character and ca_mesh (64-bit offsets; static_asserts in lights_rust.h).
const CI_CHARACTER: usize = 64;
const CI_TINT: usize = 225;
const CH_MESH: usize = 888;
const MESH_VIM: usize = 48;
const MESH_SHADOW: usize = 56;

// bmpman.h's BM_FORMAT_* (static_asserts in lights_rust.h).
const BM_8_PALETTED: i32 = 1;
const BM_4444: i32 = 4;
const BM_1555: i32 = 5;
const BM_565: i32 = 3;
const BM_888: i32 = 6;
const BM_8888: i32 = 7;

// ---- The C++ data and functions -----------------------------------------------------------------------------------------

extern "C" {
    // vsdk/unnamed_lights_0x51e070.cpp
    static mut lights_max_per_object: i32;
    static mut light_ambient_r: f32;
    static mut light_ambient_g: f32;
    static mut light_ambient_b: f32;
    static mut lights_selection_counts: [i32; MAX_LIGHT_SELECTIONS];
    static mut lights_selection: [[*mut light; MAX_LIGHTS]; MAX_LIGHT_SELECTIONS];
    static mut lights: [light; MAX_LIGHTS];
    static mut light_list_head: light;
    static mut light_change_count: i32;
    static mut light_count: i32;
    static mut lights_selection_depth: i32;
    static mut lights_detail_flag: u8;
    static mut lights_dynamic_enabled: u8;
    static mut lights_shade_calls: i32;
    static mut lights_shade_light_total: i32;
    // The gr unit's.
    static mut gr_view_pos: vector3;
    static mut gr_light_base: vector3;
    static mut gr_light_matrix: matrix;
    static mut gr_instance_depth: i32;
    // vsdk/unnamed_attached_lights_0x51fb10.cpp
    static mut attached_light_slots: [attached_light; MAX_ATTACHED_LIGHTS];

    // The C runtime's, as the C++ calls them.
    fn acosf(x: f32) -> f32;
    fn atan2f(y: f32, x: f32) -> f32;
    fn cos(x: f64) -> f64;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> i32);

    // modern/rust_lights.cpp: the C++ of other units.
    #[link_name = "rs_bitmaps_get_data"] fn lights_cb_bm_get_data(bm: i32, data: *mut *mut u8, palette: *mut *mut u8) -> i32;
    #[link_name = "rs_bitmaps_lock"] fn lights_cb_bm_lock(bm: i32, data: *mut *mut u8, palette: *mut *mut u8) -> i32;
    #[link_name = "rs_bitmaps_unlock"] fn lights_cb_bm_unlock(bm: i32);
    fn lights_cb_bm_size(bm: i32, width: *mut i32, height: *mut i32);
    #[link_name = "rs_vfx_lines_channel_eval"] fn lights_cb_channel_eval(c: *mut vfx_channel, frame: i32) -> i16;
    fn lights_cb_bone_matrix(owner: *mut c_void, bone: i32, out: *mut [[f32; 3]; 4]);
    #[link_name = "rs_ci_setup_matrices_b"] fn lights_cb_setup_matrices_b(ci: *mut c_void);
    #[link_name = "rs_ca_mesh_set_instance"] fn lights_cb_render_set_instance(character: *mut c_void, ci: *mut c_void);
    #[link_name = "rs_ca_mesh_set_mesh"] fn lights_cb_render_set_mesh(mesh: *mut c_void);
}
#[inline(always)]
unsafe fn lights_cb_quat_to_matrix_b(q: *const c_void, m: *mut matrix) { crate::vecquat::rs_vq_q_to_matrix_b(q.cast(), m.cast()) }
#[inline(always)]
unsafe fn lights_cb_header_relocate(track: *mut vfx_light_track, header_base: *mut u8, base: *mut u8) { crate::vfx_lines::rs_vfx_lines_header_relocate(track.cast(), header_base.cast_const(), base.cast_const()) }
#[inline(always)]
unsafe fn lights_cb_vec_channel_relocate(c: *mut vfx_channel, base: *mut u8) { crate::vfx_lines::rs_vfx_lines_vec_relocate(c.cast(), base.cast_const()) }
#[inline(always)]
unsafe fn lights_cb_bits_get(bits: *mut u32, bit: i32) -> i32 { crate::engine_misc::math::rs_engine_misc_bitarray_get(bits.cast(), bit) }
#[inline(always)]
unsafe fn lights_cb_render_mesh(pos: *mut vector3, orient: *mut matrix, desc: *mut gr_light_desc) { crate::ca_mesh::rs_ca_mesh_render_mesh(pos.cast(), orient.cast(), desc.cast()) }

// ---- The call counters ----------------------------------------------------------------------------------------------

// In the order of LIGHTS_FUNCTIONS in lights_rust.h; then the event.
pub const C_RESET_ALL: usize = 0;
pub const C_SET_ALL_ENABLED: usize = 1;
pub const C_TRANSFORM_TO_INSTANCE: usize = 2;
pub const C_SET_AMBIENT: usize = 3;
pub const C_CREATE_POINT: usize = 4;
pub const C_GET: usize = 5;
pub const C_ALLOC: usize = 6;
pub const C_CREATE_SPOT: usize = 7;
pub const C_DELETE: usize = 8;
pub const C_SET_SPOT_ANGLES: usize = 9;
pub const C_COLLECT_ENABLED: usize = 10;
pub const C_SELECT_NEAREST: usize = 11;
pub const C_COMPARE_BRIGHTNESS: usize = 12;
pub const C_POP_SELECTION: usize = 13;
pub const C_TRANSFORM_SELECTION: usize = 14;
pub const C_SHADE_POINT: usize = 15;
pub const C_SAMPLE_BITMAP: usize = 16;
pub const C_SHADE_VERTICES: usize = 17;
pub const C_SET_MAX_PER_OBJECT: usize = 18;
pub const C_SET_DETAIL_FLAG: usize = 19;
pub const C_SET_DYNAMIC_ENABLED: usize = 20;
pub const C_ENV_MAP_UV: usize = 21;
pub const C_TRACK_RELOCATE: usize = 22;
pub const C_CREATE_LIGHT: usize = 23;
pub const C_FREE_LIGHT: usize = 24;
pub const C_UPDATE_LIGHT: usize = 25;
pub const C_SAMPLE: usize = 26;
pub const C_INIT_SLOTS: usize = 27;
pub const C_CLEAR_SLOTS: usize = 28;
pub const C_ATTACHED_CREATE: usize = 29;
pub const C_ATTACHED_FREE: usize = 30;
pub const C_ATTACHED_RESET: usize = 31;
pub const C_RENDER: usize = 32;
/// Event: light_alloc found no free record (the callers then write the record before the table, as the original).
pub const C_EV_TABLE_FULL: usize = 33;
pub const C_COUNT: usize = 34;

rs_counters!(rs_lights_counters, LightsCounters, C_COUNT);

#[inline(always)]
unsafe fn count_n(i: usize, n: u64) {
    let p = addr_of_mut!(rs_lights_counters) as *mut u64;
    *p.add(i) += n;
}

// ---- Small helpers (the header inlines, each rounding its result as the function does) ---------------------------------

/// 1.0f / 255.0f, folded in double by clang (-ffp-eval-method=double).
const INV_255: f64 = 1.0 / 255.0;

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn v3(x: f32, y: f32, z: f32) -> vector3 {
    vector3 { x, y, z }
}
#[inline(always)]
fn sub3(a: vector3, b: vector3) -> vector3 {
    v3(a.x - b.x, a.y - b.y, a.z - b.z)
}
#[inline(always)]
fn add3(a: vector3, b: vector3) -> vector3 {
    v3(a.x + b.x, a.y + b.y, a.z + b.z)
}
#[inline(always)]
fn scale3(a: vector3, s: f32) -> vector3 {
    v3(a.x * s, a.y * s, a.z * s)
}
#[inline(always)]
fn dot3(a: vector3, b: vector3) -> f32 {
    (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
}
#[inline(always)]
fn len3(a: vector3) -> f32 {
    sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
}
#[inline(always)]
fn float_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}
#[inline(always)]
fn float_min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}
/// v . each row (vector3::rotated, the vector unit).
fn rotated(v: vector3, m: &matrix) -> vector3 {
    v3(dot3(v, m.rvec), dot3(v, m.uvec), dot3(v, m.fvec))
}
/// M^T v (vector3::unrotated: the y and z terms are added first).
fn unrotated(v: vector3, m: &matrix) -> vector3 {
    v3(
        (w(v.x) * w(m.rvec.x) + (w(v.y) * w(m.uvec.x) + w(v.z) * w(m.fvec.x))) as f32,
        (w(v.x) * w(m.rvec.y) + (w(v.y) * w(m.uvec.y) + w(v.z) * w(m.fvec.y))) as f32,
        (w(v.x) * w(m.rvec.z) + (w(v.y) * w(m.uvec.z) + w(v.z) * w(m.fvec.z))) as f32,
    )
}
/// vector3::unrotate (in place: the terms added in order, unlike unrotated's).
fn unrotate(v: vector3, m: &matrix) -> vector3 {
    v3(
        (w(v.x) * w(m.rvec.x) + w(v.y) * w(m.uvec.x) + w(v.z) * w(m.fvec.x)) as f32,
        (w(v.x) * w(m.rvec.y) + w(v.y) * w(m.uvec.y) + w(v.z) * w(m.fvec.y)) as f32,
        (w(v.x) * w(m.rvec.z) + w(v.y) * w(m.uvec.z) + w(v.z) * w(m.fvec.z)) as f32,
    )
}
/// vector3::normalize (no zero check).
fn normalize(v: vector3) -> vector3 {
    scale3(v, 1.0f32 / len3(v))
}
/// vector3::normalize_safe_length: (1, 0, 0) and 1 at length 0.
fn normalize_safe_length(v: vector3) -> (vector3, f32) {
    let l = len3(v);
    if l <= 0.0 {
        return (v3(1.0, 0.0, 0.0), 1.0);
    }
    (scale3(v, 1.0f32 / l), l)
}

/// l->type (the signed 14-bit field).
#[inline(always)]
fn type_of(bits: u16) -> i32 {
    (((bits << 2) as i16) >> 2) as i32
}
#[inline(always)]
unsafe fn set_type(l: *mut light, t: i32) {
    (*l).bits = ((*l).bits & (ENABLED | DYNAMIC)) | (t as u16 & 0x3fff);
}
#[inline(always)]
unsafe fn set_bit(l: *mut light, bit: u16, on: bool) {
    (*l).bits = if on { (*l).bits | bit } else { (*l).bits & !bit };
}
#[inline(always)]
unsafe fn changed() {
    light_change_count = light_change_count.wrapping_add(1);
}
#[inline(always)]
unsafe fn head() -> *mut light {
    addr_of_mut!(light_list_head)
}
#[inline(always)]
unsafe fn count_at(level: i32) -> *mut i32 {
    (addr_of_mut!(lights_selection_counts) as *mut i32).wrapping_offset(level as isize)
}
/// &lights_selection[level][i], raw as the C++'s (no bound on either index).
#[inline(always)]
unsafe fn selection_at(level: i32, i: i32) -> *mut *mut light {
    (addr_of_mut!(lights_selection) as *mut *mut light).wrapping_offset(level as isize * MAX_LIGHTS as isize + i as isize)
}

// ---- The light table (0x51e0c0-0x51e8c0) ----------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_lights_reset_all() {
    count(C_RESET_ALL);
    changed();
    (*head()).next = head();
    (*head()).prev = head();
    light_count = 0;
    core::ptr::write_bytes(addr_of_mut!(lights) as *mut u8, 0, size_of::<light>() * MAX_LIGHTS);
    collect_enabled();
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_set_all_enabled(on: bool) {
    count(C_SET_ALL_ENABLED);
    let mut l = (*head()).next;
    while l != head() {
        set_bit(l, ENABLED, on);
        l = (*l).next;
    }
}

unsafe fn transform_to_instance(l: *mut light) {
    let t = type_of((*l).bits);
    if t == LIGHT_TYPE_POINT || t == LIGHT_TYPE_SPOT {
        let m = &*addr_of!(gr_light_matrix);
        (*l).inst_pos = rotated(sub3((*l).pos, gr_light_base), m);
        if t == LIGHT_TYPE_SPOT {
            (*l).inst_dir = rotated((*l).dir, m);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_transform_to_instance(l: *mut light) {
    count(C_TRANSFORM_TO_INSTANCE);
    transform_to_instance(l);
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_set_ambient(r: f32, g: f32, b: f32) {
    count(C_SET_AMBIENT);
    changed();
    light_ambient_r = r;
    light_ambient_g = g;
    light_ambient_b = b;
}

#[inline(always)]
unsafe fn get(index: i32) -> *mut light {
    (addr_of_mut!(lights) as *mut light).wrapping_offset(index as isize)
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_get(index: i32) -> *mut light {
    count(C_GET);
    get(index)
}

unsafe fn alloc() -> i32 {
    for i in 0..MAX_LIGHTS as i32 {
        let l = get(i);
        if type_of((*l).bits) == LIGHT_TYPE_NONE {
            light_count = light_count.wrapping_add(1);
            (*l).prev = (*head()).prev;
            (*l).next = head();
            (*(*head()).prev).next = l;
            (*head()).prev = l;
            return i;
        }
    }
    count(C_EV_TABLE_FULL);
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_alloc() -> i32 {
    count(C_ALLOC);
    alloc()
}

/// What light_create_point and light_create_spot store alike.
#[inline(always)]
unsafe fn fill(
    l: *mut light, kind: i32, pos: *const vector3, radii: (f32, f32), intensity: f32, rgb: (f32, f32, f32), dynamic: bool,
) {
    let (inner, outer) = radii;
    set_type(l, kind);
    (*l).pos = *pos;
    (*l).inner = inner;
    (*l).r = intensity * rgb.0;
    (*l).g = intensity * rgb.1;
    (*l).b = intensity * rgb.2;
    (*l).outer = float_max(outer, inner + 2.0);
    (*l).inner_sq = inner * inner;
    (*l).outer_sq = (*l).outer * (*l).outer;
    set_bit(l, DYNAMIC, dynamic);
    set_bit(l, ENABLED, true);
}

/// No check of alloc's -1: with 400 lights in use the record before the table is written (the original's bug).
#[no_mangle]
pub unsafe extern "C" fn rs_lights_create_point(
    pos: *const vector3, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32, dynamic: bool,
) -> i32 {
    count(C_CREATE_POINT);
    let i = alloc();
    fill(get(i), LIGHT_TYPE_POINT, pos, (inner, outer), intensity, (r, g, b), dynamic);
    if !dynamic {
        changed();
    }
    i
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_create_spot(
    pos: *const vector3, dir: *const vector3, angle_a: f32, angle_b: f32, inner: f32, outer: f32, intensity: f32, r: f32,
    g: f32, b: f32, dynamic: bool, bm: i32, orient: *const c_void,
) -> i32 {
    count(C_CREATE_SPOT);
    let i = alloc();
    let l = get(i);
    let intensity = float_min(float_max(intensity, 0.0), 1.0);
    fill(l, LIGHT_TYPE_SPOT, pos, (inner, outer), intensity, (r, g, b), dynamic);
    (*l).dir = *dir;
    (*l).bitmap = bm;
    if bm != -1 && !orient.is_null() {
        lights_cb_quat_to_matrix_b(orient, addr_of_mut!((*l).orient));
    }
    set_spot_angles(i, angle_a, float_max(angle_b, angle_a + 0.5));
    if !dynamic {
        changed();
    }
    i
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_delete(index: i32) {
    count(C_DELETE);
    let l = get(index);
    let t = type_of((*l).bits);
    if t == LIGHT_TYPE_NONE {
        return;
    }
    if (*l).bits & DYNAMIC == 0 {
        changed();
    }
    if (t == 1 || t == 4) && (*l).bitmap != -1 {
        let (mut data, mut palette) = (null_mut::<u8>(), null_mut::<u8>());
        lights_cb_bm_get_data((*l).bitmap, &mut data, &mut palette);
        if !data.is_null() {
            lights_cb_bm_unlock((*l).bitmap);
        }
    }
    set_type(l, LIGHT_TYPE_NONE);
    (*(*l).prev).next = (*l).next;
    (*(*l).next).prev = (*l).prev;
    (*l).next = null_mut();
    (*l).prev = null_mut();
    light_count = light_count.wrapping_sub(1);
}

unsafe fn set_spot_angles(index: i32, a: f32, b: f32) {
    let l = get(index);
    if type_of((*l).bits) == LIGHT_TYPE_SPOT {
        (*l).angle_a = a;
        (*l).angle_b = b;
        (*l).cos_a = -(cos(w(a) * 0.5) as f32);
        (*l).cos_b = -(cos(w(b) * 0.5) as f32);
        if (*l).bits & DYNAMIC == 0 {
            changed();
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_set_spot_angles(index: i32, a: f32, b: f32) {
    count(C_SET_SPOT_ANGLES);
    set_spot_angles(index, a, b);
}

// ---- The selections (0x51e910-0x51eb60) -----------------------------------------------------------------------------------

unsafe fn collect_enabled() {
    lights_selection_depth = 1;
    let mut n = 0;
    let mut l = (*head()).next;
    while l != head() {
        let bits = (*l).bits;
        if type_of(bits) != LIGHT_TYPE_NONE && bits & ENABLED != 0 {
            *selection_at(0, n) = l;
            n += 1;
        }
        l = (*l).next;
    }
    *count_at(0) = n;
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_collect_enabled() {
    count(C_COLLECT_ENABLED);
    collect_enabled();
}

/// Brightest first (qsort's comparison; the C runtime's qsort sorts, so that ties fall as in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_lights_compare_brightness(a: *const c_void, b: *const c_void) -> i32 {
    count(C_COMPARE_BRIGHTNESS);
    let ka = (**(a as *const *const light)).sort_key;
    let kb = (**(b as *const *const light)).sort_key;
    if ka > kb {
        return -1;
    }
    if kb > ka {
        return 1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_select_nearest(_a: i32, pos: *const vector3, _radius: f32) -> i32 {
    count(C_SELECT_NEAREST);
    collect_enabled();
    let p = lights_selection_depth - 1;
    let d = lights_selection_depth;
    lights_selection_depth = d + 1;
    let at = *pos;
    let dynamic = lights_dynamic_enabled != 0;
    let n = *count_at(p);
    let mut kept = 0;
    for i in 0..n {
        let l = *selection_at(p, i);
        let bits = (*l).bits;
        if bits & ENABLED == 0 || (!dynamic && bits & DYNAMIC != 0) {
            continue;
        }
        let t = type_of(bits);
        if t < LIGHT_TYPE_POINT || t > LIGHT_TYPE_SPOT {
            continue;
        }
        let v = sub3((*l).pos, at);
        // len_sq rounds to f32 before the compare.
        if dot3(v, v) < (*l).outer_sq {
            *selection_at(d, kept) = l;
            kept += 1;
        }
    }
    for i in 0..kept {
        let l = *selection_at(d, i);
        let mut c = v3(0.0, 0.0, 0.0);
        shade_point(l, &mut c, at, null(), 0);
        (*l).sort_key = float_max(float_max(c.x, c.y), c.z);
    }
    count_n(C_SHADE_POINT, kept as u64);
    qsort(selection_at(d, 0) as *mut c_void, kept as usize, size_of::<*mut light>(), rs_lights_compare_brightness);
    if kept > lights_max_per_object {
        kept = lights_max_per_object;
    }
    *count_at(d) = kept;
    kept
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_pop_selection() {
    count(C_POP_SELECTION);
    lights_selection_depth = lights_selection_depth.wrapping_sub(1);
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_transform_selection() {
    count(C_TRANSFORM_SELECTION);
    if gr_instance_depth != 0 {
        let d = lights_selection_depth.wrapping_sub(1);
        let n = *count_at(d);
        for i in 0..n {
            transform_to_instance(*selection_at(d, i));
        }
        count_n(C_TRANSFORM_TO_INSTANCE, if n > 0 { n as u64 } else { 0 });
    }
}

// ---- The shading (0x51ec70-0x51f3b0, 0x51f960) ----------------------------------------------------------------------------

/// The floats from a light's pos to the position lights_shade_point uses: 0, or to inst_pos inside an instance. Nothing
/// changes gr_instance_depth during a shading call, so shade_vertices takes it once, before its loop.
#[inline(always)]
unsafe fn position_offset(world: bool) -> usize {
    if !world && gr_instance_depth != 0 {
        (offset_of!(light, inst_pos) - offset_of!(light, pos)) / 4
    } else {
        0
    }
}

/// lights_shade_point: the hottest function of the game, inlined into shade_vertices and select_nearest.
#[inline(always)]
unsafe fn shade_point(l: *const light, color: &mut vector3, pos: vector3, normal: *const vector3, position: usize) {
    let p = (addr_of!((*l).pos) as *const f32).add(position);
    let lp = v3(*p, *p.add(1), *p.add(2));
    // The type without its sign: equal to 2 or 3 exactly when the signed field is.
    let t = ((*l).bits & 0x3fff) as i32;
    if t == LIGHT_TYPE_POINT {
        let d = sub3(lp, pos);
        let mut dot = if normal.is_null() { len3(d) } else { dot3(*normal, d) };
        if dot <= 0.0 {
            return;
        }
        let dist = len3(d);
        if dist > 0.0 {
            dot /= dist;
        }
        let f = if dist < (*l).inner {
            dot
        } else if dist < (*l).outer {
            ((1.0 - (w(dist) - w((*l).inner)) / (w((*l).outer) - w((*l).inner))) * w(dot)) as f32
        } else {
            return;
        };
        color.x = (w(color.x) + w(f) * w((*l).r)) as f32;
        color.y = (w(color.y) + w(f) * w((*l).g)) as f32;
        color.z = (w(color.z) + w(f) * w((*l).b)) as f32;
    } else if t == LIGHT_TYPE_SPOT {
        // Copies for the call, so that the point light's values stay in registers (a borrow of lp or pos would keep both
        // in memory in the hot loop).
        let (spot_lp, spot_pos) = (lp, pos);
        let mut rgb = v3(0.0, 0.0, 0.0);
        if shade_spot(l, &spot_lp, &spot_pos, normal, &mut rgb) {
            *color = add3(*color, rgb);
        }
    }
}

/// The spot light's case of lights_shade_point: false when the point is behind it or outside the cone.
#[inline(never)]
unsafe fn shade_spot(l: *const light, lp: &vector3, pos: &vector3, normal: *const vector3, out: &mut vector3) -> bool {
    let d = sub3(*lp, *pos);
    let mut dot = if normal.is_null() { len3(d) } else { dot3(*normal, d) };
    if dot <= 0.0 {
        return false;
    }
    let (d, dist) = normalize_safe_length(d);
    let dir = if gr_instance_depth == 0 { (*l).dir } else { (*l).inst_dir };
    let cosang = dot3(d, dir);
    // A NaN leaves too, as the C++'s `!(cosang < cos_b)`.
    let inside = cosang < (*l).cos_b;
    if !inside {
        return false;
    }
    if dist < (*l).outer {
        dot /= dist;
        let atten = if dist < (*l).inner {
            dot
        } else {
            ((1.0 - (w(dist) - w((*l).inner)) / (w((*l).outer) - w((*l).inner))) * w(dot)) as f32
        };
        let f = if cosang > (*l).cos_a {
            ((1.0 - (w(cosang) - w((*l).cos_a)) / (w((*l).cos_b) - w((*l).cos_a))) * w(dot)) as f32
        } else {
            dot
        };
        let atten = float_min(atten, f);
        *out = v3(atten * (*l).r, atten * (*l).g, atten * (*l).b);
    }
    if (*l).bitmap != -1 {
        // The bitmap's colour at the angles of the point in the light's frame, also outside the outer radius.
        let v = rotated(unrotated(sub3(*pos, *lp), &*addr_of!(gr_light_matrix)), &(*l).orient);
        let down = v3(0.0, -1.0, 0.0);
        let h = normalize(v3(v.x, v.y, 0.0));
        let q = normalize(v3(0.0, v.y, v.z));
        let mut ang_u = acosf(dot3(down, h));
        let mut ang_v = acosf(dot3(down, q));
        if h.x > 0.0 {
            ang_u = -ang_u;
        }
        if q.z < 0.0 {
            ang_v = -ang_v;
        }
        let span = (*l).angle_b + (*l).angle_b;
        *out = sample_projected_bitmap(
            ((w(ang_u) + w((*l).angle_b)) / w(span)) as f32,
            ((w(ang_v) + w((*l).angle_b)) / w(span)) as f32,
            (*l).bitmap,
        );
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_shade_point(
    l: *const light, color: *mut vector3, pos: *const vector3, normal: *const vector3, world: bool,
) {
    count(C_SHADE_POINT);
    let mut c = *color;
    shade_point(l, &mut c, *pos, normal, position_offset(world));
    *color = c;
}

unsafe fn sample_projected_bitmap(u: f32, v: f32, bm: i32) -> vector3 {
    count(C_SAMPLE_BITMAP);
    let (mut width, mut height) = (0i32, 0i32);
    let (mut data, mut palette) = (null_mut::<u8>(), null_mut::<u8>());
    // FIXED_BUILD (HiResInterface): the real size, bm_get_mipmap_info's.
    lights_cb_bm_size(bm, &mut width, &mut height);
    let mut format = lights_cb_bm_get_data(bm, &mut data, &mut palette);
    if data.is_null() {
        format = lights_cb_bm_lock(bm, &mut data, &mut palette);
    }
    // A bitmap of size 0 divides by 0, as the C++ (both stop the game).
    let mut x = cvtt(width as f64 * w(u) + 0.5).wrapping_rem(width);
    if x < 0 {
        x = x.wrapping_add(width);
    }
    let mut y = cvtt(height as f64 * w(v) + 0.5).wrapping_rem(height);
    if y < 0 {
        y = y.wrapping_add(height);
    }
    let i = y.wrapping_mul(width).wrapping_add(x);
    let byte = |p: *const u8| (*p as f64 * INV_255) as f32;
    let field = |px: u32, shift: u32, bits: u32| ((px >> shift) & ((1 << bits) - 1)) as f32 / (1 << bits) as f32;
    match format {
        BM_8_PALETTED => {
            let e = palette.add(*data.offset(i as isize) as usize * 3);
            v3(byte(e), byte(e.add(1)), byte(e.add(2)))
        }
        BM_565 | BM_4444 | BM_1555 => {
            let px = *(data as *const u16).offset(i as isize) as u32;
            match format {
                BM_565 => v3(field(px, 11, 5), field(px, 5, 6), field(px, 0, 5)),
                BM_4444 => v3(field(px, 8, 4), field(px, 4, 4), field(px, 0, 4)),
                _ => v3(field(px, 10, 5), field(px, 5, 5), field(px, 0, 5)),
            }
        }
        BM_888 | BM_8888 => {
            let e = data.offset(i.wrapping_mul(if format == BM_888 { 3 } else { 4 }) as isize);
            v3(byte(e.add(2)), byte(e.add(1)), byte(e))
        }
        // Any other format leaves the original's colour unwritten; settled as 0 (notes, "Settle sites").
        _ => v3(0.0, 0.0, 0.0),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_sample_projected_bitmap(u: f32, v: f32, bm: i32, out: *mut vector3) {
    *out = sample_projected_bitmap(u, v, bm);
}

/// (ubyte)(c * 255.0f) of c clamped to 0..1 (never a NaN: float_max(NaN, 0) is 0).
#[inline(always)]
unsafe fn to_byte(c: f32) -> u8 {
    use core::arch::x86_64::{_mm_cvttsd_si32, _mm_set_sd};
    _mm_cvttsd_si32(_mm_set_sd(w(float_min(float_max(c, 0.0), 1.0)) * 255.0)) as u8
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_shade_vertices(
    r: *mut u8, g: *mut u8, b: *mut u8, pos: *const vector3, normal: *const vector3, dynamic: bool, dynamic_only: bool,
    _colour: i32,
) {
    count(C_SHADE_VERTICES);
    let mut c = if dynamic_only { v3(0.0, 0.0, 0.0) } else { v3(light_ambient_r, light_ambient_g, light_ambient_b) };
    let cur = lights_selection_depth.wrapping_sub(1);
    let n = *count_at(cur);
    lights_shade_light_total = lights_shade_light_total.wrapping_add(n);
    lights_shade_calls = lights_shade_calls.wrapping_add(1);
    let at = *pos;
    let position = position_offset(false);
    let mut shaded = 0u64;
    let mut i = 0;
    while i < n {
        let l = *selection_at(cur, i);
        i += 1;
        // Enabled, and dynamic ones when `dynamic`, static ones unless `dynamic_only`.
        let bits = (*l).bits;
        let wanted = if bits & DYNAMIC != 0 { dynamic } else { !dynamic_only };
        if bits & ENABLED == 0 || !wanted {
            continue;
        }
        shaded += 1;
        shade_point(l, &mut c, at, normal, position);
    }
    count_n(C_SHADE_POINT, shaded);
    *r = to_byte(c.x);
    *g = to_byte(c.y);
    *b = to_byte(c.z);
}

/// For the light per pixel (host_vk_draw/scene_mesh.rs, round 21): the ambient colour and the lights that rs_lights_shade_vertices(.., dynamic
/// true, dynamic_only false) would add up now, in the current instance's space. None: one of them projects a picture (no level of the game
/// has such a light), or `add` has no room; the caller then shades per vertex.
pub unsafe fn selected(mut add: impl FnMut(&crate::host_vk_draw::light_pure::Light) -> bool) -> Option<[f32; 3]> {
    let cur = lights_selection_depth.wrapping_sub(1);
    let v = |v: vector3| crate::levelrender::V3 { x: v.x, y: v.y, z: v.z };
    for i in 0..*count_at(cur) {
        let l = &**selection_at(cur, i);
        let spot = type_of(l.bits) == LIGHT_TYPE_SPOT;
        if l.bits & ENABLED == 0 || !(spot || type_of(l.bits) == LIGHT_TYPE_POINT) {
            continue;
        }
        let (pos, dir) = if gr_instance_depth != 0 { (l.inst_pos, l.inst_dir) } else { (l.pos, l.dir) };
        let light = crate::host_vk_draw::light_pure::Light {
            pos: v(pos),
            inner: l.inner,
            outer: l.outer,
            rgb: [l.r, l.g, l.b],
            spot: if spot { Some((v(dir), l.cos_a, l.cos_b)) } else { None },
        };
        if (spot && l.bitmap != -1) || !add(&light) {
            return None;
        }
    }
    Some([light_ambient_r, light_ambient_g, light_ambient_b])
}
/// The current instance's space to world space: x = m^T p + base, as three rows (for the light per pixel).
pub unsafe fn instance_to_world() -> [[f32; 4]; 3] {
    let (m, b) = (&*addr_of!(gr_light_matrix), gr_light_base);
    [[m.rvec.x, m.uvec.x, m.fvec.x, b.x], [m.rvec.y, m.uvec.y, m.fvec.y, b.y], [m.rvec.z, m.uvec.z, m.fvec.z, b.z]]
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_set_max_per_object(n: i32) {
    count(C_SET_MAX_PER_OBJECT);
    lights_max_per_object = n;
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_set_detail_flag(on: bool) {
    count(C_SET_DETAIL_FLAG);
    lights_detail_flag = on as u8;
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_set_dynamic_enabled(on: bool) {
    count(C_SET_DYNAMIC_ENABLED);
    lights_dynamic_enabled = on as u8;
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_env_map_uv(u: *mut f32, v: *mut f32, pos: *const vector3, normal: *const vector3) {
    count(C_ENV_MAP_UV);
    let n = *normal;
    let e = sub3(gr_view_pos, *pos);
    let r = sub3(scale3(scale3(n, 2.0), dot3(n, e)), e);
    let r = normalize_safe_length(r).0;
    *u = ((w(atan2f(r.z, r.x)) * w(0.31830987) + 1.0) * 0.5) as f32;
    *v = ((1.0 - w(r.y)) * 0.5) as f32;
}

// ---- The effects' light tracks (0x51fb40-0x51fdc0) ------------------------------------------------------------------------

/// The inline vfx_channel::relocate: the cached key reset, the data pointer moved unless 0.
unsafe fn channel_relocate(c: *mut vfx_channel, base: *mut u8) {
    (*c).bits &= 0x8000;
    (*c).cursor = 0;
    slot_relocate(addr_of_mut!((*c).data), base);
}
/// ptr_relocate on a 4-byte pointer slot.
unsafe fn slot_relocate(p: *mut u32, base: *mut u8) {
    if *p != 0 {
        *p = (*p).wrapping_add(base as usize as u32);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_track_relocate(t: *mut vfx_light_track, header_base: *mut u8, base: *mut u8) {
    count(C_TRACK_RELOCATE);
    lights_cb_header_relocate(t, header_base, base);
    lights_cb_vec_channel_relocate(addr_of_mut!((*t).pos) as *mut vfx_channel, base);
    channel_relocate(addr_of_mut!((*t).range), base);
    slot_relocate(addr_of_mut!((*t).on) as *mut u32, base);
    channel_relocate(addr_of_mut!((*t).r), base);
    channel_relocate(addr_of_mut!((*t).g), base);
    channel_relocate(addr_of_mut!((*t).b), base);
}

/// vfx_light_track::get_position: 12.4 fixed; x, y, z in clang's order.
unsafe fn track_position(t: *mut vfx_light_track, frame: i32) -> vector3 {
    let c = addr_of_mut!((*t).pos) as *mut vfx_channel;
    let x = lights_cb_channel_eval(c, frame);
    let y = lights_cb_channel_eval(c.add(1), frame);
    let z = lights_cb_channel_eval(c.add(2), frame);
    v3(x as f32 * 0.0625, y as f32 * 0.0625, z as f32 * 0.0625)
}
/// vfx_light_track::sample_r / _g / _b: the low byte of the channel's value.
unsafe fn eval_byte(c: *mut vfx_channel, frame: i32) -> u8 {
    lights_cb_channel_eval(c, frame) as u8
}
/// A colour byte as 0..1.
#[inline(always)]
fn unit(c: u8) -> f32 {
    (c as f64 * INV_255) as f32
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_create_light(d: *mut vfx_light_desc, t: *mut vfx_light_track, no_light: bool) {
    count(C_CREATE_LIGHT);
    (*d).offset = v3(0.0, 0.0, 0.0);
    (*d).pos = track_position(t, 0);
    // slot = -1; on_bone, fixed and on = 0; the bone stays.
    (*d).bits = ((*d).bits & BONE_MASK) | SLOT_MASK;
    if !no_light {
        // The range unscaled (the 8.8 value); update_light scales it.
        let range = lights_cb_channel_eval(addr_of_mut!((*t).range), 0) as f32;
        let r = unit(eval_byte(addr_of_mut!((*t).r), 0));
        let g = unit(eval_byte(addr_of_mut!((*t).g), 0));
        let b = unit(eval_byte(addr_of_mut!((*t).b), 0));
        let slot = attached_create(addr_of!((*d).pos), 0.0, 0.0, range, r, g, b);
        (*d).bits = ((*d).bits & !SLOT_MASK) | (((slot as u32) & 0x3f) << SLOT_SHIFT);
    }
}

/// d->slot (the signed 6-bit field).
#[inline(always)]
unsafe fn slot_of(d: *const vfx_light_desc) -> i32 {
    (((*d).bits << 3) as i32) >> 26
}
#[inline(always)]
unsafe fn slot_at(i: i32) -> *mut attached_light {
    (addr_of_mut!(attached_light_slots) as *mut attached_light).wrapping_offset(i as isize)
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_free_light(d: *mut vfx_light_desc) {
    count(C_FREE_LIGHT);
    if slot_of(d) >= 0 {
        attached_free(slot_of(d));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_update_light(
    d: *mut vfx_light_desc, t: *mut vfx_light_track, time: f32, offset: *const vector3, orient: *const matrix,
) {
    count(C_UPDATE_LIGHT);
    sample(d, t, time);
    if !offset.is_null() {
        (*d).offset = *offset;
    }
    let mut p = (*d).pos;
    if !orient.is_null() {
        p = unrotate(p, &*orient);
    }
    p = add3(p, (*d).offset);
    if slot_of(d) >= 0 {
        let a = slot_at(slot_of(d));
        (*a).pos = p;
        (*a).range_far = (*d).range as f32 * (1.0 / 256.0);
        (*a).intensity = if (*d).bits & ON != 0 { 1.0 } else { 0.0 };
        (*a).r = unit((*d).r);
        (*a).g = unit((*d).g);
        (*a).b = unit((*d).b);
    }
}

unsafe fn sample(d: *mut vfx_light_desc, t: *mut vfx_light_track, time: f32) {
    count(C_SAMPLE);
    let f0 = floor_i32(time);
    let mut f1 = f0.wrapping_add(1);
    if f1 >= ((*t).frames >> 1) as i32 {
        f1 = f0;
    }
    let frac = (w(time) - f0 as f64) as f32;
    let inv = 1.0f32 - frac;
    let wf = cvtt(w(frac) * 255.0);
    let wi = cvtt(w(inv) * 255.0);
    if (*d).bits & FIXED == 0 {
        let a = scale3(track_position(t, f0), inv);
        let b = scale3(track_position(t, f1), frac);
        (*d).pos = add3(a, b);
    }
    // ((value at f1) * wf >> 8) + ((value at f0) * wi >> 8): the later frame is evaluated first.
    let blend = |k1: i32, k0: i32| (k1.wrapping_mul(wf) >> 8).wrapping_add(k0.wrapping_mul(wi) >> 8);
    let c = addr_of_mut!((*t).range);
    let k1 = lights_cb_channel_eval(c, f1) as i32;
    (*d).range = blend(k1, lights_cb_channel_eval(c, f0) as i32) as i16;
    let c = addr_of_mut!((*t).r);
    let k1 = eval_byte(c, f1) as i32;
    (*d).r = blend(k1, eval_byte(c, f0) as i32) as u8;
    let c = addr_of_mut!((*t).g);
    let k1 = eval_byte(c, f1) as i32;
    (*d).g = blend(k1, eval_byte(c, f0) as i32) as u8;
    let c = addr_of_mut!((*t).b);
    let k1 = eval_byte(c, f1) as i32;
    (*d).b = blend(k1, eval_byte(c, f0) as i32) as u8;
    let on = lights_cb_bits_get(addr_of_mut!((*t).on) as *mut u32, f1);
    (*d).bits = ((*d).bits & !ON) | ((on as u32) << 31);
    if (*d).bits & (FIXED | ON_BONE) == ON_BONE {
        // The position through the owner's bone matrix (its rotation rows and position row, as matrix43::transform).
        let mut m = [[0f32; 3]; 4];
        lights_cb_bone_matrix((*d).owner as usize as *mut c_void, ((*d).bits & BONE_MASK) as i32, &mut m);
        let p = (*d).pos;
        let col = |k: usize| (w(p.x) * w(m[0][k]) + w(p.y) * w(m[1][k]) + w(p.z) * w(m[2][k]) + w(m[3][k])) as f32;
        (*d).pos = v3(col(0), col(1), col(2));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_sample(d: *mut vfx_light_desc, t: *mut vfx_light_track, time: f32) {
    sample(d, t, time);
}

// ---- The attached lights (0x520070-0x520210) ------------------------------------------------------------------------------

unsafe fn free_every_slot() {
    for i in 0..MAX_ATTACHED_LIGHTS as i32 {
        (*slot_at(i)).kind = -1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_init_slots() {
    count(C_INIT_SLOTS);
    free_every_slot();
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_clear_slots() {
    count(C_CLEAR_SLOTS);
    free_every_slot();
}

unsafe fn attached_create(pos: *const vector3, intensity: f32, near: f32, far: f32, r: f32, g: f32, b: f32) -> i32 {
    count(C_ATTACHED_CREATE);
    for i in 0..MAX_ATTACHED_LIGHTS as i32 {
        let a = slot_at(i);
        if (*a).kind == -1 {
            (*a).pos = *pos;
            (*a).has_range = 1;
            (*a).range_near = near;
            (*a).range_far = far;
            (*a).kind = 0;
            (*a).intensity = intensity;
            (*a).r = r;
            (*a).g = g;
            (*a).b = b;
            return i;
        }
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_attached_create(
    pos: *const vector3, intensity: f32, range_near: f32, range_far: f32, r: f32, g: f32, b: f32,
) -> i32 {
    attached_create(pos, intensity, range_near, range_far, r, g, b)
}

unsafe fn attached_free(index: i32) {
    count(C_ATTACHED_FREE);
    let a = slot_at(index);
    if (*a).kind != -1 {
        (*a).kind = -1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_lights_attached_free(index: i32) {
    attached_free(index);
}

/// attached_light::reset (also the constructor's body: it runs before main for the static slots).
#[no_mangle]
pub unsafe extern "C" fn rs_lights_attached_reset(a: *mut attached_light) {
    count(C_ATTACHED_RESET);
    (*a).kind = 0;
    (*a).orient = [0.0, 0.0, 0.0, 1.0];
    (*a).pos = v3(0.0, 0.0, 0.0);
    (*a).r = 0.0;
    (*a).g = 0.0;
    (*a).b = 0.0;
    (*a).intensity = 1.0;
    (*a).angle_a = 0.0;
    (*a).angle_b = 0.0;
    (*a)._unk44 = 0.0;
    (*a).has_range = 0;
    (*a).range_near = 0.0;
    (*a).range_far = 40.0;
    (*a)._unk54 = 0;
}

// ---- character_instance::render (0x520420) --------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_lights_ci_render(ci: *mut u8, pos: *mut vector3, orient: *mut matrix, desc: *mut gr_light_desc) {
    count(C_RENDER);
    if (*desc)._unk08 == 0 {
        return;
    }
    lights_cb_setup_matrices_b(ci as *mut c_void);
    (*desc).tint = *(ci.add(CI_TINT) as *const [u8; 3]);
    lights_cb_render_set_instance(*(ci.add(CI_CHARACTER) as *const *mut c_void), ci as *mut c_void);
    if (*desc)._unk00 & 1 != 0 {
        return; // with the instance still current, as the original
    }
    let character = *(ci.add(CI_CHARACTER) as *const *mut u8);
    let mesh = *(character.add(CH_MESH) as *const *mut u8);
    let shadow = *(mesh.add(MESH_SHADOW) as *const *mut c_void);
    if (*desc)._unk04 != 0 && (*desc)._unk04 != -1 && !shadow.is_null() {
        lights_cb_render_set_mesh(shadow);
    } else {
        lights_cb_render_set_mesh(*(mesh.add(MESH_VIM) as *const *mut c_void));
    }
    lights_cb_render_mesh(pos, orient, desc);
    lights_cb_render_set_instance(null_mut(), null_mut());
}
