//! game/unnamed_lobj_raycast_0x4ae890.cpp: rays and swept spheres against the level objects (the object's node tree,
//! its faces, the nearest hit). The ray is moved into the object's frame (local_start / local_dir, dir as a segment:
//! t in 0..1); a radius below 0.0001 is a thin ray, otherwise a swept sphere. The geometric tests (vsdk/math/ix.cpp)
//! and vector3::rotated (the vector unit) are other modules': reached through the shims. The float arithmetic is in
//! `lobjmath.rs`.

use super::ffi::*;
use super::lobjmath::*;
use super::*;
use core::ptr::{addr_of_mut, null_mut};

const LOBJ_BSP_STACK: usize = 0x80;
const LOBJ_BSP_EPSILON: f32 = 0.03;

#[inline(always)]
fn ptr32<T>(p: u32) -> *mut T {
    p as usize as *mut T // __ptr32 __uptr: zero-extended
}
#[inline(always)]
fn to_ptr32<T>(p: *mut T) -> u32 {
    p as usize as u32 // the store truncates
}

#[inline(always)]
unsafe fn rotated(v: &vector3, m: *const matrix) -> vector3 {
    let mut r = vector3::default();
    game_misc_cb_rotated(v, m, &mut r);
    r
}

/// Tests one level object: its flags against the ray's require / exclude masks, then the one face of ray->face
/// (flag 2) or the tree. An object whose tree is empty (block +0x08 == 0) is skipped.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lobj_raycast(lobj_index: i32, ray: *mut lobj_ray, hit: *mut lobj_hit, clear: bool) {
    count(C_LOBJ_RAYCAST);
    let l = game_misc_cb_lobjs().offset(lobj_index as isize);
    if clear {
        (*hit).num_hits = 0;
        (*hit)._unk20 = 0;
        (*hit).face_ptr = 0;
    }
    if (*ray).require_flags & (*l).flags != (*ray).require_flags {
        return;
    }
    if (*ray).exclude_flags & (*l).flags != 0 {
        return;
    }
    let g = (*l).mesh;
    if (*g).block._unk08 == 0 {
        return;
    }
    let d = (*ray).start.sub(&(*l).pos);
    (*ray).local_start = rotated(&d, addr_of_mut!((*l).orient));
    let d = ray_end_minus_pos(&(*ray).dir, &(*ray).start, &(*l).pos);
    let r = rotated(&d, addr_of_mut!((*l).orient));
    (*ray).local_dir = r.sub(&(*ray).local_start);
    if (*ray).flags & 2 != 0 {
        rs_game_misc_lobj_ray_test_geometry(ptr32((*ray).face), g, lobj_index, ray, hit);
    } else {
        rs_game_misc_lobj_raycast_bsp(addr_of_mut!((*g).block), (*g).block._unk04, g, lobj_index, ray, hit);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lobj_ray_test_geometry(face: *mut s3d_face, g: *mut s3d_geometry, lobj_index: i32,
                                                             ray: *mut lobj_ray, hit: *mut lobj_hit) {
    count(C_LOBJ_TEST_GEOMETRY);
    if (*ray)._unk18 < 0.0001f32 {
        rs_game_misc_lobj_ray_test_faces(face, g, lobj_index, ray, hit);
    } else {
        rs_game_misc_lobj_sphere_test_faces(face, g, lobj_index, ray, hit);
    }
}

#[inline(always)]
unsafe fn vert(g: *mut s3d_geometry, i: u16) -> *mut vector3 {
    (*g).vertices.add(i as usize)
}

/// The face's centroid, component by component, x first.
#[inline(always)]
unsafe fn centroid(g: *mut s3d_geometry, face: *mut s3d_face) -> vector3 {
    let p0 = vert(g, (*face).v[0]);
    let p1 = vert(g, (*face).v[1]);
    let p2 = vert(g, (*face).v[2]);
    vector3::new(
        centroid_component((*p0).x, (*p1).x, (*p2).x),
        centroid_component((*p0).y, (*p1).y, (*p2).y),
        centroid_component((*p0).z, (*p1).z, (*p2).z),
    )
}

/// The thin ray: a face seen from behind counts only with face flag 0x200 (D5215), with the normal turned. Keeps
/// the nearest hit and writes the two last-hit globals.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lobj_ray_test_faces(face: *mut s3d_face, g: *mut s3d_geometry, lobj_index: i32,
                                                          ray: *mut lobj_ray, hit: *mut lobj_hit) {
    count(C_LOBJ_TEST_FACES);
    let mut n: vector3;
    if (*ray).local_dir.dot(&(*face).normal) <= 0.0 {
        n = (*face).normal;
    } else {
        if (*face).flags & 0x200 == 0 {
            return;
        }
        n = (*face).normal.neg();
    }
    let mut ixh = ix_hit::default();
    {
        let centre = centroid(g, face);
        if !game_misc_cb_ix_ray_polygon(&mut ixh, addr_of_mut!((*ray).local_start), addr_of_mut!((*ray).local_dir), &centre, &n) {
            return;
        }
    }
    if (*hit).num_hits != 0 && !(ixh.t < (*hit).t) {
        return;
    }
    let mut verts = [vert(g, (*face).v[0]), vert(g, (*face).v[1]), vert(g, (*face).v[2])];
    if !game_misc_cb_ix_point_in_polygon(&ixh.pos, 3, verts.as_mut_ptr(), &mut n) {
        return;
    }
    (*hit).t = ixh.t;
    (*hit).pos = ixh.pos;
    (*hit).normal = n;
    (*hit).face = lobj_index;
    (*hit)._unk20 = 0;
    (*hit).face_ptr = to_ptr32(face);
    (*hit).num_hits += 1;
    lobj_last_hit_index = lobj_index;
    lobj_last_hit_face = face;
}

/// The swept sphere: against the face's plane (inside the triangle), else against its edges and vertices (hit
/// +0x20 = 1; no normal, the two globals not written). A plane hit farther than the best one falls through to the
/// edge test; an edge hit that is farther still counts (num_hits + 1).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lobj_sphere_test_faces(face: *mut s3d_face, g: *mut s3d_geometry, lobj_index: i32,
                                                             ray: *mut lobj_ray, hit: *mut lobj_hit) {
    count(C_LOBJ_SPHERE_FACES);
    let mut n: vector3;
    if (*ray).local_dir.dot(&(*face).normal) <= 0.0 {
        n = (*face).normal;
    } else {
        if (*face).flags & 0x20 == 0 {
            return;
        }
        n = (*face).normal.neg();
    }
    let centre = centroid(g, face);
    let mut touch = vector3::default();
    let mut t: f32 = 0.0;
    let mut span: f32 = 0.0;
    if !game_misc_cb_ix_sphere_polygon_plane(&mut touch, addr_of_mut!((*ray).local_start), addr_of_mut!((*ray).local_dir),
                                             (*ray)._unk18, &n, &centre, &mut t, &mut span) {
        return;
    }
    let mut verts = [vert(g, (*face).v[0]), vert(g, (*face).v[1]), vert(g, (*face).v[2])];
    let inside = !(t < 0.0 || t > 1.0);
    if ((*hit).num_hits == 0 || t < (*hit).t) && inside && game_misc_cb_ix_point_in_polygon(&touch, 3, verts.as_mut_ptr(), &mut n) {
        (*hit).t = t;
        (*hit).pos = touch;
        (*hit).normal = n;
        (*hit).face = lobj_index;
        (*hit)._unk20 = 0;
        (*hit).face_ptr = to_ptr32(face);
        (*hit).num_hits += 1;
        lobj_last_hit_face = face;
        lobj_last_hit_index = lobj_index;
        return;
    }
    if t > 1.0 {
        return;
    }
    if t + span < 0.0 {
        return; // one float operation: its sign is the f64 sum's
    }
    let mut t2: f32 = 0.0;
    if !game_misc_cb_ix_sphere_polygon(&mut touch, addr_of_mut!((*ray).local_start), addr_of_mut!((*ray).local_dir),
                                       (*ray)._unk18, 3, verts.as_mut_ptr(), &mut t2) {
        return;
    }
    if (*hit).num_hits != 0 && !(t2 < (*hit).t) {
        (*hit).num_hits += 1;
        return;
    }
    (*hit).t = t2;
    (*hit).pos = touch;
    (*hit).face = lobj_index;
    (*hit)._unk20 = 1;
    (*hit).face_ptr = to_ptr32(face);
    (*hit).num_hits += 1;
}

/// The first leaf with a hit ends the walk: the hit replaces the caller's when it is nearer (the hit counts add
/// up), otherwise only the caller's count goes up. Returns true when the walk ends.
#[inline(always)]
unsafe fn merge(local: &mut lobj_hit, hit: *mut lobj_hit) -> bool {
    if local.num_hits == 0 {
        return false;
    }
    if (*hit).num_hits != 0 && (*hit).t < local.t {
        (*hit).num_hits += 1;
        return true;
    }
    local.num_hits += (*hit).num_hits;
    *hit = *local;
    true
}

/// The walk of the geometry's node tree: the segment's end distances from each node plane pick the near child; a
/// node it crosses (within 0.03) is pushed with its far child, and on the way back its faces are tested and the far
/// child walked. A full stack (128) drops the node and its near child (D5216).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lobj_raycast_bsp(block: *mut s3d_geom_block, root: *mut core::ffi::c_void,
                                                       g: *mut s3d_geometry, lobj_index: i32, ray: *mut lobj_ray,
                                                       hit: *mut lobj_hit) {
    count(C_LOBJ_BSP);
    let nodes = (*block)._unk04 as *mut lobj_bsp_node;
    let mut far_stack: [*mut lobj_bsp_node; LOBJ_BSP_STACK] = [null_mut(); LOBJ_BSP_STACK];
    let mut node_stack: [*mut lobj_bsp_node; LOBJ_BSP_STACK] = [null_mut(); LOBJ_BSP_STACK];
    let mut local = lobj_hit::default();
    let mut depth: usize = 0;
    let mut node = root as *mut lobj_bsp_node;
    loop {
        let bits = (*node).plane;
        let n = bsp_normal(bits);
        let d0 = (w(n.dot(&(*ray).local_start)) + w((*node).d)) as f32;
        let end = (*ray).local_dir.add(&(*ray).local_start);
        let d1 = (w(end.dot(&n)) + w((*node).d)) as f32;
        let lo = if d0 < d1 { d0 } else { d1 };
        let hi = if d0 > d1 { d0 } else { d1 };
        let front: usize = if bits & 0x8000_0000 != 0 { ((*node).link & 0xffff) as usize } else { 0 };
        let mut back: usize = 0;
        if bits & 0x4000_0000 != 0 {
            back = ((*node).link & 0xffff) as usize + if bits & 0x8000_0000 != 0 { 1 } else { 0 };
        }
        let (near_i, far_i) = if d0 < 0.0 || d0.is_nan() { (back, front) } else { (front, back) };

        let mut descend = false;
        if lo <= LOBJ_BSP_EPSILON && hi >= -LOBJ_BSP_EPSILON {
            if depth < LOBJ_BSP_STACK {
                far_stack[depth] = if far_i != 0 { nodes.add(far_i) } else { null_mut() };
                node_stack[depth] = node;
                depth += 1;
                if near_i != 0 {
                    node = nodes.add(near_i);
                    descend = true;
                }
            } else {
                count(C_EV_BSP_FULL);
            }
        } else if near_i != 0 {
            node = nodes.add(near_i);
            descend = true;
        }
        if descend {
            continue;
        }

        // Pop: test the faces of the crossed node, then walk its far child.
        loop {
            if depth == 0 {
                return;
            }
            depth -= 1;
            let link = (*node_stack[depth]).link;
            if (link >> 31) & 1 != 0 {
                let list = (*block)._unk00.add(((link >> 16) & 0x7fff) as usize);
                let cnt = *list as u32;
                let mut faces = list.add(1);
                let mut i = 0u32;
                while i < cnt {
                    rs_game_misc_lobj_ray_test_geometry((*g).faces.add(*faces as usize), g, lobj_index, ray, &mut local);
                    if merge(&mut local, hit) {
                        return;
                    }
                    i += 1;
                    faces = faces.add(1);
                }
            } else {
                rs_game_misc_lobj_ray_test_geometry((*g).faces.add(((link >> 16) & 0x7fff) as usize), g, lobj_index, ray,
                                                    &mut local);
                if merge(&mut local, hit) {
                    return;
                }
            }
            node = far_stack[depth];
            if !node.is_null() {
                break;
            }
        }
    }
}

/// Every level object; flag 1 stops at the first object with a hit, flag 4 at a hit nearer than ray->stop_t (the
/// object count is read once).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lobj_raycast_all(ray: *mut lobj_ray, hit: *mut lobj_hit) {
    count(C_LOBJ_RAYCAST_ALL);
    (*hit).num_hits = 0;
    (*hit)._unk20 = 0;
    (*hit).face_ptr = 0;
    let n = game_misc_cb_num_lobjs();
    for i in 0..n.max(0) {
        rs_game_misc_lobj_raycast(i, ray, hit, false);
        if (*ray).flags & 1 != 0 && (*hit).num_hits > 0 {
            return;
        }
        if (*ray).flags & 4 != 0 && (*hit).t < (*ray).stop_t {
            return;
        }
    }
}

/// Full brightness everywhere (the lighting sample is compiled out).
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_lighting_sample_stub(_lobj: i32, _face: i32, _point: *const f32, r: *mut u8, g: *mut u8,
                                                           b: *mut u8) {
    count(C_LIGHTING_STUB);
    *r = 0xff;
    *g = 0xff;
    *b = 0xff;
}
