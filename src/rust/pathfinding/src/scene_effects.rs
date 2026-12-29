//! Round 10 of the parallel Rust port (2026-12-18): the scene's effects, six units of Sum.exe:
//! game/unnamed_shadows_0x4a37d0.cpp (the blob shadows, the obstacle debug lines, the draw-list ray test),
//! game/unnamed_shadow_table_0x487440.cpp (shadows.tbl, the characters' shadows, the ground decals),
//! game/unnamed_decals_0x4bbe80.cpp (the decals, s3d_geom_block), game/unnamed_projectors_0x4c0250.cpp (the projected
//! records and the face marks), game/unnamed_lamp_glow_0x4c0a40.cpp and game/unnamed_snow_0x4946a0.cpp.
//! Notes: src/rust/notes/scene_effects.md. Glue: src/decomp/modern/rust_scene_effects.cpp; header:
//! src/decomp/include/engine/rust/scene_effects_rust.h. Here: the counters, the helpers and the first two units;
//! scene_effects/layout.rs: the structures, globals and shims; scene_effects/decals.rs: decals and projectors;
//! scene_effects/snow.rs: lamp glows and snow.
//!
//! As the 64-bit experimental build compiles the units (clang x64, `-ffp-eval-method=double`; read in its assembly,
//! 2026-12-18):
//! - every expression of more than one float operation is evaluated in double and rounded at the store, the argument,
//!   the cast or the return (`w` widens); the inline vector operators round each component (one operation each);
//! - `2.0f / 1023.0f` is folded in double; `tan` of a float is `tanf`, `atan(fvec.y / horiz)` is `atanf` in the snow
//!   and the double `atan` of the double quotient in shadow_draw_character; `sin(half + pitch)` is the double one;
//! - the vector members rotated / unrotated / rotate / unrotate / normalize / normalized are copies of their bodies
//!   here (vsdk/unnamed_vector_0x523f30.cpp), because the hot chains call them per vertex;
//! - a 29-bit unsigned bit field promotes to int.
//!
//! The data stays the C++'s. Reads and writes the C++ does past an array (the eighth level object of a shadow record,
//! a face-mark offset of -1, a 301st lamp glow) are done the same way, through raw pointers.
//! A ported function calls the other ported ones directly, so the per-face chains stay in Rust.

// Left out of `cargo test` (it calls the C++ globals and shims, which a test does not link), as vfile.rs: the test is
// tools/rust-scene_effects-difftest.mjs.
#![cfg(not(test))]
#![allow(clippy::missing_safety_doc)]
#![allow(non_upper_case_globals)]

use crate::glue::{cvtt, sqrt_f64};
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

#[path = "scene_effects/decals.rs"]
pub mod decals;
#[path = "scene_effects/layout.rs"]
pub mod layout;
#[path = "scene_effects/snow.rs"]
pub mod snow;
use decals::*;
use layout::*;

// ---- The function table (the glue's fn_names, in this order) --------------------------------------------------------

pub const F_FRAME_SLEEP: usize = 0;
pub const F_PF_DEBUG_STEP: usize = 1;
pub const F_OBSTACLES_DEBUG: usize = 2;
pub const F_CMD_OBSTACLE: usize = 3;
pub const F_SHADOW_LIST_CLEAR: usize = 4;
pub const F_SHADOW_RECORD_ADD: usize = 5;
pub const F_SHADOWS_RENDER: usize = 6;
pub const F_SHADOW_RENDER_ON_FACE: usize = 7;
pub const F_SHADOW_PROJECT_FACE: usize = 8;
pub const F_SHADOW_TRANSFORM: usize = 9;
pub const F_SHADOW_COLLECT: usize = 10;
pub const F_RAYCAST_LISTS: usize = 11;
pub const F_V2_NEARLY_EQUAL: usize = 12;
pub const F_V2_TO_VECTOR3: usize = 13;
pub const F_SHADOW_ANCHOR: usize = 14;
pub const F_SHADOWS_PARSE: usize = 15;
pub const F_SHADOW_DRAW_CHARACTER: usize = 16;
pub const F_SHADOWS_DRAW_CHARACTERS: usize = 17;
pub const F_MOVE_TARGET_SET: usize = 18;
pub const F_MOVE_TARGET_DRAW: usize = 19;
pub const F_PLACE_GROUND_DECAL: usize = 20;
pub const F_DECAL_BUILD: usize = 21;
pub const F_DECAL_SET_FRAME: usize = 22;
pub const F_DECAL_SET_U: usize = 23;
pub const F_DECAL_SET_V: usize = 24;
pub const F_DECAL_PLACE: usize = 25;
pub const F_DECAL_RECYCLE: usize = 26;
pub const F_DECALS_RESET: usize = 27;
pub const F_DECALS_DRAW: usize = 28;
pub const F_DECALS_COLLECT: usize = 29;
pub const F_DECALS_RECYCLE_UNUSED: usize = 30;
pub const F_GEOM_CLEAR: usize = 31;
pub const F_GEOM_READ: usize = 32;
pub const F_PROJ_COLLECT: usize = 33;
pub const F_PROJ_CLEAR: usize = 34;
pub const F_PROJ_SET: usize = 35;
pub const F_PROJ_ADD_PLANE: usize = 36;
pub const F_PROJ_TO_LOBJ: usize = 37;
pub const F_PROJ_TEST_BOUNDS: usize = 38;
pub const F_LOBJ_PROJECT: usize = 39;
pub const F_MARKS_INIT: usize = 40;
pub const F_MARKS_CLEAR: usize = 41;
pub const F_GLOW_LOAD: usize = 42;
pub const F_GLOW_ADD: usize = 43;
pub const F_GLOW_FORGET: usize = 44;
pub const F_GLOW_SET: usize = 45;
pub const F_GLOW_DRAW: usize = 46;
pub const F_GLOW_FADE_OUT: usize = 47;
pub const F_GLOW_FADE_IN: usize = 48;
pub const F_SNOW_ALLOC: usize = 49;
pub const F_SNOW_FREE: usize = 50;
pub const F_SNOW_RESET: usize = 51;
pub const F_SNOW_FILL: usize = 52;
pub const F_SNOW_FILL_COUNT: usize = 53;
pub const F_SNOW_CELL_UPDATE: usize = 54;
pub const F_SNOW_START: usize = 55;
pub const F_SNOW_STOP: usize = 56;
pub const F_SNOW_UPDATE: usize = 57;
pub const F_SNOW_RENDER: usize = 58;
pub const F_CMD_SNOW: usize = 59;
pub const F_CMD_SNOW_RENDER: usize = 60;
pub const F_COUNT: usize = 61;
rs_counters!(rs_scene_effects_counters, SceneEffectsCounters, F_COUNT);
/// One more call of function f (a plain add, no atomic: the module runs on the game thread).
#[inline(always)]
pub(crate) unsafe fn called(f: usize) {
    count(f);
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr()
    };
}
pub(crate) use cs;

// ---- Vector helpers ------------------------------------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn w(x: f32) -> f64 {
    x as f64
}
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
/// vector3::dot
#[inline(always)]
pub(crate) fn dot(a: V3, b: V3) -> f32 {
    (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
}
#[inline(always)]
pub(crate) fn len(a: V3) -> f32 {
    sqrt_f64(w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
}
/// vector3::rotated and rotate: the dot product with each row.
#[inline(always)]
pub(crate) fn rotated(v: V3, m: &Mat) -> V3 {
    v3(dot(v, m.rvec), dot(v, m.uvec), dot(v, m.fvec))
}
/// vector3::unrotated: each column, the last two terms added first.
#[inline(always)]
fn unrotated(v: V3, m: &Mat) -> V3 {
    v3(
        (w(v.x) * w(m.rvec.x) + (w(v.y) * w(m.uvec.x) + w(v.z) * w(m.fvec.x))) as f32,
        (w(v.x) * w(m.rvec.y) + (w(v.y) * w(m.uvec.y) + w(v.z) * w(m.fvec.y))) as f32,
        (w(v.x) * w(m.rvec.z) + (w(v.y) * w(m.uvec.z) + w(v.z) * w(m.fvec.z))) as f32,
    )
}
/// vector3::unrotate (the in-place one): each column, added left to right.
#[inline(always)]
fn unrotate(v: V3, m: &Mat) -> V3 {
    v3(
        (w(v.x) * w(m.rvec.x) + w(v.y) * w(m.uvec.x) + w(v.z) * w(m.fvec.x)) as f32,
        (w(v.x) * w(m.rvec.y) + w(v.y) * w(m.uvec.y) + w(v.z) * w(m.fvec.y)) as f32,
        (w(v.x) * w(m.rvec.z) + w(v.y) * w(m.uvec.z) + w(v.z) * w(m.fvec.z)) as f32,
    )
}
/// vector3::normalize and normalized: no zero check.
#[inline(always)]
pub(crate) fn normalized(v: V3) -> V3 {
    let s = 1.0f32 / len(v);
    v3(v.x * s, v.y * s, v.z * s)
}
/// plane(normal, point): d = -(p . n), summed y, z, x.
#[inline(always)]
pub(crate) fn plane_at(n: V3, p: V3) -> Plane {
    Plane { normal: n, d: ((w(p.y) * w(n.y) + w(p.z) * w(n.z) + w(p.x) * w(n.x)) * -1.0) as f32 }
}
#[inline(always)]
pub(crate) unsafe fn lobj_at(i: i32) -> *mut Lobj {
    (*addr_of!(level_s3d)).meshes.offset(i as isize)
}
#[inline(always)]
pub(crate) unsafe fn marks_at(lobj_index: isize) -> *mut u8 {
    let o = *(addr_of!(lobj_face_mark_offsets) as *const i16).offset(lobj_index);
    (addr_of_mut!(lobj_face_marks) as *mut u8).offset(o as isize)
}

// ---- unnamed_shadows_0x4a37d0.cpp ----------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn to_v3(p: *const V2) -> V3 {
    v3((*p).x, 0.0, (*p).y)
}
#[inline(always)]
fn add2(a: V2, b: V2) -> V2 {
    V2 { x: a.x + b.x, y: a.y + b.y }
}
#[inline(always)]
fn half2(a: V2) -> V2 {
    V2 { x: 0.5 * a.x, y: 0.5 * a.y }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_frame_sleep_when_inactive(active: i32) {
    count(F_FRAME_SLEEP);
    if active == 0 {
        scene_effects_cb_timer_wait(10);
    }
}

/// An empty hook in this build of the game.
#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_pf_debug_search_step() {
    count(F_PF_DEBUG_STEP);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_obstacles_debug_render() {
    count(F_OBSTACLES_DEBUG);
    let mut hero_layer = 0i32;
    let hero = scene_effects_cb_hero(&mut hero_layer);
    if obstacles_debug_follow != 0 {
        obstacles_debug_highlight = hero_layer;
    }
    let height = || (w(obstacle_height_offset) + w((*hero).y) + w(0.01)) as f32;
    let segment = |pa: *const V2, pb: *const V2| {
        let mut p0 = to_v3(pa);
        let mut p1 = to_v3(pb);
        p1.y = height();
        p0.y = p1.y;
        scene_effects_cb_line_3d_world(&p0, &p1, gr_line_3d_mode);
    };
    for layer in 0..20 {
        if layer == obstacles_debug_highlight {
            scene_effects_cb_set_color(0, 0xff, 0x40, 0xff);
        } else if obstacles_debug_all_layers != 0 {
            scene_effects_cb_set_color(0, 0x80, 0x20, 0xff);
        } else {
            continue;
        }
        let mut cell = scene_effects_cb_pf_cells(obstacles_debug_size, layer);
        while !cell.is_null() {
            let mut e = (*cell).edges;
            let mut i = 0;
            while i < (*cell).num_edges {
                segment((*e).a, (*e).b);
                i += 1;
                e = e.add(1);
            }
            cell = (*cell).next;
        }
    }
    scene_effects_cb_set_color(0x80, 0x20, 0, 0xff);
    let mut wall = pf_walls;
    let mut i = 0;
    while i < pf_wall_count {
        segment((*wall).a, (*wall).b);
        i += 1;
        wall = wall.add(1);
    }
    for j in 0..14 {
        let sl = (addr_of!(avoid_seglists) as *const AvoidSeglist).add(j);
        if (*sl).flags & 1 == 0 {
            continue;
        }
        if (*sl).flags & 2 != 0 {
            scene_effects_cb_set_color(0x20, 0x20, 0x80, 0xff);
        } else {
            scene_effects_cb_set_color(0x80, 0x20, 0x20, 0xff);
        }
        if (*sl).layer != obstacles_debug_highlight || (*sl).size != obstacles_debug_size {
            continue;
        }
        let segs = addr_of!((*sl).segs) as *const AvoidSeg;
        let corners = addr_of!((*sl).corners) as *const AvoidCorner;
        for k in 0..(*sl).num_segs as isize {
            let seg = segs.offset(k);
            let (ia, ib) = ((*seg).a as i32, (*seg).b as i32);
            let ca = corners.offset(ia as isize);
            let cb = corners.offset(ib as isize);
            let y = height();
            let line = |a: V2, b: V2| {
                let (p0, p1) = (v3(a.x, y, a.y), v3(b.x, y, b.y));
                scene_effects_cb_line_3d_world(&p0, &p1, gr_line_3d_mode);
            };
            line((*ca).pos, (*cb).pos);
            let m = half2(add2((*ca).pos, (*cb).pos));
            line(m, add2(m, half2((*seg).normal)));
            let (a, b);
            if obstacles_debug_axis_lines != 0 {
                // corner a's position in both, as the original
                a = add2(half2(*scene_effects_cb_avoid_axis(sl, ia)), (*ca).pos);
                b = add2(half2(*scene_effects_cb_avoid_axis(sl, ib)), (*ca).pos);
            } else {
                a = add2(half2((*ca).offset), (*ca).pos);
                b = add2(half2((*cb).offset), (*cb).pos);
            }
            line((*ca).pos, a);
            line((*cb).pos, b);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_cmd_obstacle_height_offset() {
    count(F_CMD_OBSTACLE);
    if calling_a_command_function != 0 {
        scene_effects_cb_process_command(0x10); console_stop!(); // ARG_FLOAT
        obstacle_height_offset = command_argument_float;
    }
    if checking_status_for_command != 0 {
        scene_effects_cb_printf_f(cs!("Obstacle height offset currently at %.3f meters.\n"), obstacle_height_offset);
    }
    if doing_help_for_comand != 0 {
        scene_effects_cb_print(cs!("Usage: obstacle_height_offset <distance> -- where distance is in meters.\n"));
    }
}

#[inline(always)]
unsafe fn shadow_at(i: i32) -> *mut BlobShadow {
    (addr_of_mut!(blob_shadows) as *mut BlobShadow).offset(i as isize)
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_list_clear() {
    count(F_SHADOW_LIST_CLEAR);
    crate::real_shadows::frame_start();
    for i in 0..num_blob_shadows {
        (*shadow_at(i)).proj.base.flags &= !P_LOBJS;
    }
    num_blob_shadows = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_record_add(
    pos: *const V3,
    orient: *const Mat,
    fov: f32,
    near_dist: f32,
    far_dist: f32,
    bitmap: i32,
    frame: *const ShadowFrame,
    full_alpha: bool,
) {
    count(F_SHADOW_RECORD_ADD);
    if num_blob_shadows >= MAX_BLOB_SHADOWS as i32 {
        return;
    }
    let s = shadow_at(num_blob_shadows);
    num_blob_shadows += 1;
    (*s).pos = *pos;
    (*s).orient = *orient;
    (*s).tan_fov = tanf(fov);
    (*s).near_dist = near_dist;
    (*s).far_dist = far_dist;
    (*s).bitmap = bitmap;
    (*s).flags = ((*s).flags & !S_FULL_ALPHA) | full_alpha as u32 | S_ACTIVE;
    if !frame.is_null() {
        (*s).proj.frame = *frame;
    }
    let t = -(*s).tan_fov;
    let m = (*s).orient;
    let side = |x: f32, y: f32, z: f32| normalized(unrotate(v3(x, y, z), &m));
    let n_left = side(-1.0, t, 0.0);
    let n_right = side(1.0, t, 0.0);
    let n_front = side(0.0, t, -1.0);
    let n_back = side(0.0, t, 1.0);
    let n_down = side(0.0, -1.0, 0.0);
    let n_up = side(0.0, 1.0, 0.0);
    let p = *pos;
    let h = ((w(near_dist) + w(far_dist)) * 0.5) as f32;
    let centre = add(scale((*orient).uvec, h), p);
    let proj = addr_of_mut!((*s).proj.base);
    rs_scene_effects_projector_clear_planes(proj);
    let radius = ((w(far_dist) - w(near_dist)) * 0.5) as f32;
    rs_scene_effects_projector_set(proj, &centre, radius, &plane_at(n_left, p));
    rs_scene_effects_projector_add_plane(proj, &plane_at(n_right, p));
    rs_scene_effects_projector_add_plane(proj, &plane_at(n_front, p));
    rs_scene_effects_projector_add_plane(proj, &plane_at(n_back, p));
    let near_pt = add(scale(n_up, (*s).near_dist), p);
    rs_scene_effects_projector_add_plane(proj, &plane_at(n_down, near_pt));
    let far_pt = add(scale(n_up, (*s).far_dist), p);
    rs_scene_effects_projector_add_plane(proj, &plane_at(n_up, far_pt));
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadows_render() {
    count(F_SHADOWS_RENDER);
    if crate::real_shadows::real() {
        crate::real_shadows::render(); // [Display] Shadows=Real (round 21)
        return;
    }
    if !shadows_enabled || num_blob_shadows <= 0 {
        return;
    }
    for i in 0..num_blob_shadows {
        let s = shadow_at(i);
        let n = ((*s).proj.base.flags & P_LOBJS) >> 6;
        for k in 0..n as usize {
            let l = *(addr_of!((*s).proj.lobj_list) as *const *mut Lobj).add(k);
            let index = (l as isize - (*addr_of!(level_s3d)).meshes as isize) / size_of::<Lobj>() as isize;
            rs_scene_effects_shadow_transform_to_lobj(s, l);
            let g = (*l).mesh;
            let marks = marks_at(index);
            for b in 0..((*g).num_faces + 7) / 8 {
                let mut m = *marks.offset(b as isize);
                let mut f = (*g).faces.offset((b * 8) as isize);
                while m != 0 {
                    if m & 1 != 0 {
                        rs_scene_effects_shadow_render_on_face(s, l, f);
                    }
                    f = f.add(1);
                    m >>= 1;
                }
            }
        }
    }
}

/// The three corners of a face.
#[inline(always)]
pub(crate) unsafe fn corners_of(f: *const Face, verts: *const V3) -> [V3; 3] {
    let v = (*f).v;
    [*verts.add(v[0] as usize), *verts.add(v[1] as usize), *verts.add(v[2] as usize)]
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_render_on_face(s: *mut BlobShadow, l: *mut Lobj, face: *mut Face) {
    count(F_SHADOW_RENDER_ON_FACE);
    if (*s).flags & S_ACTIVE == 0 {
        return;
    }
    let pts = corners_of(face, (*(*l).mesh).vertices);
    let proj = addr_of!((*s).proj.base);
    if scene_effects_cb_touches(3, pts.as_ptr(), addr_of!((*proj).local_planes) as *const Plane, num_planes(proj) as i32) == 0 {
        return;
    }
    let mut n = 0i32;
    let v = rs_scene_effects_shadow_project_face(l, face, s, pts.as_ptr(), &mut n);
    if v.is_null() || n < 3 {
        return;
    }
    let n = n as usize;
    scene_effects_cb_poly_begin();
    for i in 0..n {
        scene_effects_cb_poly_vertex(v.add(i));
    }
    if (*s).flags & S_FULL_ALPHA != 0 {
        scene_effects_cb_poly_texture(gr_mode_particle_alpha, (*s).bitmap, 0xff, 0xff);
    } else {
        scene_effects_cb_poly_texture(gr_mode_shadow, (*s).bitmap, 0, 0xff);
    }
    for i in 0..n {
        let p = v.add(i);
        scene_effects_cb_poly_uv((*p).u, (*p).v);
        scene_effects_cb_poly_alpha((*p).a);
    }
    scene_effects_cb_poly_end();
}

/// The vertex buffer of shadow_project_face: a function-local static in the C++, which the Rust cannot reach, so the
/// Rust has its own (zeroed at the start, as the static is). The glue's check mode copies the C++'s into it first.
#[repr(C, align(16))]
pub struct ShadowVerts([Vertex; 32]);
const NO_VERTEX: Vertex = Vertex {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    sx: 0.0,
    sy: 0.0,
    sw: 0.0,
    codes: 0,
    flags: 0,
    attrs: 0,
    index: 0,
    u: 0.0,
    v: 0.0,
    u2: 0.0,
    v2: 0.0,
    r: 0,
    g: 0,
    b: 0,
    a: 0,
};
#[no_mangle]
pub static mut rs_scene_effects_shadow_verts: ShadowVerts = ShadowVerts([NO_VERTEX; 32]);

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_project_face(
    l: *mut Lobj,
    _face: *mut Face,
    s: *mut BlobShadow,
    points: *const V3,
    out_count: *mut i32,
) -> *mut Vertex {
    count(F_SHADOW_PROJECT_FACE);
    let mut clipped: MaybeUninit<[V3; 32]> = MaybeUninit::uninit();
    let clipped = clipped.as_mut_ptr() as *mut V3;
    let proj = addr_of!((*s).proj.base);
    let n = scene_effects_cb_clip(3, points, clipped, addr_of!((*proj).local_planes) as *const Plane, num_planes(proj) as i32);
    *out_count = n;
    if n == 0 {
        return null_mut();
    }
    let buf = addr_of_mut!(rs_scene_effects_shadow_verts) as *mut Vertex;
    for i in 0..n as isize {
        let c = *clipped.offset(i);
        let v = buf.offset(i);
        let pr = rotated(sub(c, (*s).local_pos), &(*s).local_orient);
        let world = add((*l).pos, unrotated(c, &(*l).orient));
        scene_effects_cb_rotate_vertex(v, &world);
        scene_effects_cb_offset_depth(v, -0.07);
        let tan = w((*s).tan_fov);
        (*v).u = ((w(pr.x) / (w(pr.y) * tan) + 1.0) * 0.5) as f32;
        (*v).v = (0.5 - w(pr.z) / (w(pr.y) * tan) * 0.5) as f32;
        if (*s).flags & S_FULL_ALPHA != 0 {
            (*v).a = 0xff;
        } else {
            let near = w((*s).near_dist);
            let f = (1.5 - (w(pr.y) - near) * 1.5 / (w((*s).far_dist) - near)) as f32;
            let f = if f > 0.0 { f } else { 0.0 }; // float_max, then float_min: a NaN gives 0
            let f = if f < 1.0 { f } else { 1.0 };
            (*v).a = cvtt(w(sqrt_f64(w(f)) as f32) * 255.0) as u8;
        }
    }
    buf
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_transform_to_lobj(s: *mut BlobShadow, l: *mut Lobj) {
    count(F_SHADOW_TRANSFORM);
    rs_scene_effects_projector_to_lobj_space(addr_of_mut!((*s).proj.base), l);
    if (*l).flags & 0x100 != 0 {
        let door = scene_effects_cb_door_from_lobj(l);
        if door.is_null() {
            return;
        }
        let open = scene_effects_cb_two_stage_open(l);
        let mut m: MaybeUninit<Mat> = MaybeUninit::uninit();
        let pos;
        if (*door).state & 1 != 0 {
            let elapsed = scene_effects_cb_timer_elapsed(addr_of_mut!((*door).timer));
            let mut f = (elapsed as f64 * w(0.001) / w((*door).duration)) as f32;
            if open {
                f = 1.0 - f;
            }
            f = if f > 0.5 { (w(f) * 4.0 - w(f) * w(f) * 2.0 - 1.0) as f32 } else { (w(f) * w(f) * 2.0) as f32 };
            let g = 1.0 - f;
            pos = add(scale((*door).closed_pos, g), scale((*door).open_pos, f));
            let mut q: MaybeUninit<Quat> = MaybeUninit::uninit();
            scene_effects_cb_slerp(q.as_mut_ptr(), addr_of!((*door).open_orient), addr_of!((*door).closed_orient), g);
            scene_effects_cb_quat_to_matrix(q.as_ptr(), m.as_mut_ptr());
        } else if open {
            pos = (*door).open_pos;
            scene_effects_cb_quat_to_matrix(addr_of!((*door).open_orient), m.as_mut_ptr());
        } else {
            pos = (*door).closed_pos;
            scene_effects_cb_quat_to_matrix(addr_of!((*door).closed_orient), m.as_mut_ptr());
        }
        let m = m.assume_init();
        (*s).local_pos = rotated(sub((*s).pos, pos), &m);
        (*s).local_orient.rvec = unrotate((*s).orient.rvec, &m);
        (*s).local_orient.uvec = unrotate((*s).orient.uvec, &m);
        (*s).local_orient.fvec = unrotate((*s).orient.fvec, &m);
        return;
    }
    let m = (*l).orient;
    (*s).local_pos = rotated(sub((*s).pos, (*l).pos), &m);
    (*s).local_orient.rvec = rotated((*s).orient.rvec, &m);
    (*s).local_orient.uvec = rotated((*s).orient.uvec, &m);
    (*s).local_orient.fvec = rotated((*s).orient.fvec, &m);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_collect_for_lobj(
    l: *mut Lobj,
    list: *mut *mut Projector,
    out_count: *mut i32,
) -> i32 {
    count(F_SHADOW_COLLECT);
    let mut n = 0;
    for i in 0..num_blob_shadows {
        let proj = addr_of_mut!((*shadow_at(i)).proj.base);
        n += collect(proj, l, list, out_count);
    }
    n
}

/// One pass over a draw list from *index on: the hit count when an object was hit (*index set behind it).
#[inline(always)]
unsafe fn raycast_list(
    list: *const *mut DrawEntry,
    list_count: *const i32,
    ray: *mut u8,
    hit: *mut i32,
    index: *mut i32,
    fog_far: f32,
    first: &mut bool,
) -> Option<i32> {
    let mut i = *index;
    while i < *list_count {
        let e = *list.offset(i as isize);
        i += 1;
        if (*e).kind != 1 || (*e).dist > fog_far {
            continue;
        }
        let l = scene_effects_cb_lobj_from_index((*e).lobj as i32);
        if (*(*l).mesh).radius < min_radius(ray) {
            continue;
        }
        scene_effects_cb_lobj_raycast((*e).lobj as i32, ray, hit, *first);
        *first = false;
        if *hit > 0 {
            *index = i;
            return Some(*hit);
        }
    }
    None
}
/// lobj_ray::min_radius
#[inline(always)]
unsafe fn min_radius(ray: *const u8) -> f32 {
    *(ray.add(0x30) as *const f32)
}

/// hit: a lobj_hit, as ints (num_hits 0, _unk20 8, _unk28 10); stage: the byte behind the bool pointer (0, 1, 2).
#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lobj_raycast_draw_lists(
    ray: *mut u8,
    hit: *mut i32,
    index: *mut i32,
    stage: *mut i8,
    attach_only: bool,
) -> i32 {
    count(F_RAYCAST_LISTS);
    let fog_far = scene_effects_cb_fog_far();
    let mut local_index = 0i32;
    let mut local_stage = 0i8;
    let index = if index.is_null() { addr_of_mut!(local_index) } else { index };
    let stage = if stage.is_null() { addr_of_mut!(local_stage) } else { stage };
    *hit = 0;
    *hit.add(8) = 0;
    *hit.add(10) = 0;
    let mut first = true;
    if levelrender_attach_count <= 0 {
        if attach_only {
            return 0;
        }
        let n = scene_effects_cb_lobj_count();
        *hit = 0;
        let mut i = *index;
        while i < n {
            if !((*(*scene_effects_cb_lobj_from_index(i)).mesh).radius < min_radius(ray)) {
                scene_effects_cb_lobj_raycast(i, ray, hit, first);
                first = false;
                if *hit > 0 {
                    *index = i + 1;
                    return *hit;
                }
            }
            i += 1;
        }
        return *hit;
    }
    if *stage == 0 {
        let list = addr_of!(levelrender_attach_list) as *const *mut DrawEntry;
        if let Some(n) = raycast_list(list, addr_of!(levelrender_attach_count), ray, hit, index, fog_far, &mut first) {
            return n;
        }
        *stage = 1;
        *index = 0;
    }
    if *stage == 1 {
        let list = addr_of!(levelrender_opaque_list) as *const *mut DrawEntry;
        if let Some(n) = raycast_list(list, addr_of!(levelrender_opaque_count), ray, hit, index, fog_far, &mut first) {
            return n;
        }
        *stage = 2;
        *index = 0;
    }
    let list = addr_of!(levelrender_sort_list) as *const *mut DrawEntry;
    raycast_list(list, addr_of!(levelrender_sort_count), ray, hit, index, fog_far, &mut first).unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_v2_nearly_equal(a: *const V2, b: *const V2) -> bool {
    count(F_V2_NEARLY_EQUAL);
    let dx = (*a).x - (*b).x;
    let dy = (*a).y - (*b).y;
    dx < 0.001 && dx > -0.001 && dy < 0.001 && dy > -0.001
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_v2_to_vector3(v: *const V2, out: *mut V3) {
    count(F_V2_TO_VECTOR3);
    *out = to_v3(v);
}

// ---- unnamed_shadow_table_0x487440.cpp --------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_get_character_anchor(c: *mut u8, pos: *mut V3, orient: *mut Mat) {
    count(F_SHADOW_ANCHOR);
    scene_effects_cb_root_bone(c, pos, orient);
    // the identity with its uvec times -1
    *orient = Mat { rvec: v3(1.0, 0.0, 0.0), uvec: v3(-0.0, -1.0, -0.0), fvec: v3(0.0, 0.0, 1.0) };
    *pos = add(*scene_effects_cb_char_pos(c), *pos);
    (*pos).y = shadow_anchor_height + (*pos).y;
}

/// tf: a TextFile the glue made (its destructor runs there).
#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadows_parse_table(tf: *mut u8) {
    count(F_SHADOWS_PARSE);
    // Zeroed: +0x40 and the bytes behind the name are never written (the C++ copies its stack record whole; settled
    // there the same way under RUST_SCENE_EFFECTS or SETTLE_UNINIT).
    let mut entry = ShadowEntry { name: [0; 0x40], _unk40: 0, radius: 0.0, scale: 0.0, flags: 0, _pad4d: [0; 3] };
    shadows_num_entries = 0;
    if scene_effects_cb_tf_open(tf) != 0 {
        return;
    }
    scene_effects_cb_tf_expect(tf, cs!("#Object Shadow info"));
    while !scene_effects_cb_tf_accept(tf, cs!("#End")) {
        scene_effects_cb_tf_expect(tf, cs!("$Object:"));
        scene_effects_cb_tf_string(tf, entry.name.as_mut_ptr(), 0x40);
        entry.flags = 0;
        scene_effects_cb_tf_expect(tf, cs!("$Radius:"));
        entry.radius = scene_effects_cb_tf_float(tf);
        scene_effects_cb_tf_expect(tf, cs!("$Scale:"));
        entry.scale = scene_effects_cb_tf_float(tf);
        if scene_effects_cb_tf_accept(tf, cs!("+Prop:")) {
            entry.flags |= 1;
        }
        if shadows_num_entries < MAX_SHADOW_ENTRIES as i32 {
            *(addr_of_mut!(shadow_entries) as *mut ShadowEntry).offset(shadows_num_entries as isize) = entry;
            shadows_num_entries += 1;
        }
    }
    scene_effects_cb_tf_close(tf);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadow_draw_character(c: *mut u8) {
    count(F_SHADOW_DRAW_CHARACTER);
    let species = scene_effects_cb_char_species(c);
    if (species == 0xcd || species == 0xce || species == 9) && scene_effects_cb_char_mode6(c) {
        return;
    }
    let mut pos: MaybeUninit<V3> = MaybeUninit::uninit();
    let mut orient: MaybeUninit<Mat> = MaybeUninit::uninit();
    rs_scene_effects_shadow_get_character_anchor(c, pos.as_mut_ptr(), orient.as_mut_ptr());
    let (pos, orient) = (pos.assume_init(), orient.assume_init());
    let mut fov = shadow_fov;
    let mut far_dist = shadow_far;
    // FIXED_BUILD: K272 ShadowSizes (opt-in: [Fixes] ShadowSizes=1)
    if scene_effects_cb_shadow_sizes() != 0 {
        let mesh = scene_effects_cb_char_mesh_name(c);
        let mut e = addr_of!(shadow_entries) as *const ShadowEntry;
        let mut i = 0;
        while i < shadows_num_entries && scene_effects_cb_stricmp(addr_of!((*e).name) as *const u8, mesh) != 0 {
            i += 1;
            e = e.add(1);
        }
        let height = pos.y - (*scene_effects_cb_char_pos(c)).y;
        if i < shadows_num_entries && w(height) > w(shadow_near) + 0.5 && (*e).radius > 0.0 {
            let half = (*e).radius * (*e).scale;
            let depth = height - shadow_near;
            let sphere_far = (w(shadow_near) + (w(depth) * w(depth) + w(half) * w(half)) / w(depth)) as f32;
            fov = atan(w(half) / w(height)) as f32;
            if fov > 1.2 {
                fov = 1.2;
            }
            far_dist = height + 2.0;
            if far_dist < sphere_far {
                far_dist = sphere_far;
            }
            if far_dist < shadow_far {
                far_dist = shadow_far;
            }
        }
    }
    rs_scene_effects_shadow_record_add(&pos, &orient, fov, shadow_near, far_dist, shadow_bm, null(), false);
}

/// The living-entity entries of a draw list, from its end.
#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_shadows_draw_characters(n: i32, list: *mut *mut DrawEntry) {
    count(F_SHADOWS_DRAW_CHARACTERS);
    // [Display] Shadows (round 21): Off, or the characters of the real shadows (from farther away) instead of the round ones.
    let mode = crate::real_shadows::mode();
    if !shadows_enabled || mode == crate::real_shadows::Mode::Off {
        return;
    }
    let real = mode == crate::real_shadows::Mode::Real && crate::real_shadows::real();
    let reach = if real { crate::real_shadows::REACH } else { 20.0 };
    for i in (0..n as isize).rev() {
        let e = *list.offset(i);
        if (*e).kind != 0 || (*e).dist > reach {
            continue;
        }
        let c = (*e).object;
        if !matches!(scene_effects_cb_char_type(c), 4 | 5 | 7) || scene_effects_cb_no_shadow(scene_effects_cb_char_mesh_name(c)) {
            continue;
        }
        if real {
            // as rs_scene_effects_shadow_draw_character
            if matches!(scene_effects_cb_char_species(c), 0xcd | 0xce | 9) && scene_effects_cb_char_mode6(c) {
                continue;
            }
            let p = *scene_effects_cb_char_pos(c);
            crate::real_shadows::character(c, [p.x, p.y, p.z], (*e).dist);
            continue;
        }
        rs_scene_effects_shadow_draw_character(c);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_move_target_set_bitmap(bm: i32) {
    count(F_MOVE_TARGET_SET);
    move_target_bm = bm;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_move_target_draw_decal() {
    count(F_MOVE_TARGET_DRAW);
    let mut dest = v3(0.0, 0.0, 0.0);
    // the hero walks to a clicked point (goal priority 999999) and its path has a destination
    if scene_effects_cb_move_target(&mut dest) {
        rs_scene_effects_decal_place(move_target_bm, &dest, &v3(0.5, 0.0, 0.0), &v3(0.0, 0.0, 0.5), 0, false, 0, 0.75);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_place_ground_decal(bm: i32, pos: *const V3, yaw: f32, width: f32, height: f32) {
    count(F_PLACE_GROUND_DECAL);
    let mut m = Mat { rvec: v3(1.0, 0.0, 0.0), uvec: v3(0.0, 1.0, 0.0), fvec: v3(0.0, 0.0, 1.0) };
    scene_effects_cb_matrix_from_angles(&mut m, 0.0, 0.0, -yaw * 0.017453);
    rs_scene_effects_decal_place(bm, pos, &scale(m.fvec, width), &scale(m.rvec, height), 0, false, 0, 0.75);
}
