//! scene_effects: game/unnamed_decals_0x4bbe80.cpp (the level decals, s3d_geom_block) and
//! game/unnamed_projectors_0x4c0250.cpp (the projected records, the walk that marks the faces they fall on).

use super::layout::*;
use super::*;
use crate::glue::{cvtt, fabsf, sqrt_f64};
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- unnamed_decals_0x4bbe80.cpp ----------------------------------------------------------------------------------------------

/// The rings of vsdk.h (plist_append / plist_remove) over the two record types.
macro_rules! plist {
    ($append:ident, $remove:ident, $t:ty) => {
        #[inline(always)]
        unsafe fn $append(head: *mut *mut $t, e: *mut $t) {
            let h = *head;
            if h.is_null() {
                (*e).next = e;
                (*e).prev = e;
                *head = e;
            } else {
                (*e).prev = (*h).prev;
                (*e).next = h;
                (*(*h).prev).next = e;
                (*h).prev = e;
            }
        }
        #[inline(always)]
        unsafe fn $remove(head: *mut *mut $t, e: *mut $t) {
            if *head == e {
                if (*e).next == e {
                    (*e).next = null_mut();
                    (*e).prev = null_mut();
                    *head = null_mut();
                    return;
                }
                *head = (*e).next;
            }
            (*(*e).prev).next = (*e).next;
            (*(*e).next).prev = (*e).prev;
            (*e).next = null_mut();
            (*e).prev = null_mut();
        }
    };
}
plist!(decals_append, decals_remove, Decal);
plist!(nodes_append, nodes_remove, DecalNode);

/// The lifetime in ms: 29 unsigned bits, an int in every expression of the C++.
#[inline(always)]
unsafe fn lifetime(d: *const Decal) -> i32 {
    ((*d).bits & D_LIFETIME) as i32
}
#[inline(always)]
unsafe fn elapsed(d: *mut Decal) -> i32 {
    scene_effects_cb_timer_elapsed(addr_of_mut!((*d).timer))
}
#[inline(always)]
unsafe fn index_of(d: *const Decal) -> isize {
    (d as isize - addr_of!(decal_records) as isize) / size_of::<Decal>() as isize
}
/// A decal's node in the age ring (the same index), and back.
#[inline(always)]
unsafe fn node_of(d: *const Decal) -> *mut DecalNode {
    (addr_of_mut!(decal_nodes) as *mut DecalNode).offset(index_of(d))
}
#[inline(always)]
unsafe fn decal_of(n: *const DecalNode) -> *mut Decal {
    let i = (n as isize - addr_of!(decal_nodes) as isize) / size_of::<DecalNode>() as isize;
    (addr_of_mut!(decal_records) as *mut Decal).offset(i)
}
/// decal_recycle's body.
#[inline(always)]
unsafe fn recycle(d: *mut Decal, n: *mut DecalNode) {
    decals_remove(addr_of_mut!(decal_active), d);
    nodes_remove(addr_of_mut!(decal_age), n);
    decals_append(addr_of_mut!(decal_free), d);
    (*d).bits &= !D_IN_USE;
}
#[inline(always)]
unsafe fn next_active(d: *const Decal) -> *mut Decal {
    if (*d).next != decal_active {
        (*d).next
    } else {
        null_mut()
    }
}

fn cross(a: V3, b: V3) -> V3 {
    v3(
        (w(a.y) * w(b.z) - w(a.z) * w(b.y)) as f32,
        (w(a.z) * w(b.x) - w(a.x) * w(b.z)) as f32,
        (w(a.x) * w(b.y) - w(a.y) * w(b.x)) as f32,
    )
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decal_build_clip_planes(d: *mut Decal, pos: *const V3, u: *const V3, v: *const V3) {
    called(F_DECAL_BUILD);
    (*d).pos = *pos;
    let (u, v) = (*u, *v);
    let un = normalized(u);
    let vn = normalized(v);
    (*d).normal = normalized(cross(u, v));
    let lu = dot(u, u);
    let lv = dot(v, v);
    let longer = if lu > lv { lu } else { lv };
    let depth = scale((*d).normal, sqrt_f64(w(longer)) as f32 * (*d).depth);
    (*d).radius = len(add(add(u, v), depth));
    let at = (*d).pos;
    let normal = (*d).normal;
    let neg = |n: V3| scale(n, -1.0);
    let proj = addr_of_mut!((*d).proj);
    rs_scene_effects_decal_set_frame(d, &plane_at(un, add(at, u)));
    rs_scene_effects_decal_set_v_axis(d, 0.5 / len(u));
    rs_scene_effects_projector_add_plane(proj, &plane_at(neg(un), sub(at, u)));
    rs_scene_effects_projector_add_plane(proj, &plane_at(vn, add(at, v)));
    rs_scene_effects_decal_set_u_axis(d, 0.5 / len(v));
    rs_scene_effects_projector_add_plane(proj, &plane_at(neg(vn), sub(at, v)));
    rs_scene_effects_projector_add_plane(proj, &plane_at(normal, add(at, depth)));
    rs_scene_effects_projector_add_plane(proj, &plane_at(neg(normal), sub(at, depth)));
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decal_set_frame(d: *mut Decal, p: *const Plane) {
    called(F_DECAL_SET_FRAME);
    rs_scene_effects_projector_set(addr_of_mut!((*d).proj), addr_of!((*d).pos), (*d).radius, p);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decal_set_u_axis(d: *mut Decal, s: f32) {
    called(F_DECAL_SET_U);
    (*d).u_plane = num_planes(addr_of!((*d).proj)) as i32 - 1;
    (*d).u_scale = s;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decal_set_v_axis(d: *mut Decal, s: f32) {
    called(F_DECAL_SET_V);
    (*d).v_plane = num_planes(addr_of!((*d).proj)) as i32 - 1;
    (*d).v_scale = s;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decal_place(
    bitmap: i32,
    pos: *const V3,
    u: *const V3,
    v: *const V3,
    ms: i32,
    lit: bool,
    colour: i32,
    depth: f32,
) -> i32 {
    called(F_DECAL_PLACE);
    if decal_free.is_null() && !decal_age.is_null() {
        rs_scene_effects_decal_recycle(decal_of(decal_age), decal_age); // the oldest
    }
    let d = decal_free;
    decals_remove(addr_of_mut!(decal_free), d);
    let index = index_of(d) as i32;
    let node = node_of(d);
    scene_effects_cb_timer_set(addr_of_mut!((*d).timer), 0);
    (*d).bitmap = bitmap;
    let lit = if lit { D_LIT } else { 0 };
    (*d).bits = ((*d).bits & !(D_LIFETIME | D_LIT)) | (ms as u32 & D_LIFETIME) | lit | D_IN_USE;
    (*d).colour = colour;
    (*d).depth = depth;
    rs_scene_effects_decal_build_clip_planes(d, pos, u, v);
    (*d).bits |= D_CLIPPED;
    decals_append(addr_of_mut!(decal_active), d);
    // into the age ring, before the first decal with more time left (an unlimited one: the most)
    let mut n = decal_age;
    while !n.is_null() {
        let other = decal_of(n);
        let left = if lifetime(other) != 0 { lifetime(other).wrapping_sub(elapsed(other)) } else { 0x7fff_ffff };
        if left > lifetime(d).wrapping_sub(elapsed(d)) {
            (*(*n).prev).next = node;
            (*node).prev = (*n).prev;
            (*n).prev = node;
            (*node).next = n;
            if decal_age == n {
                decal_age = node;
            }
            return index;
        }
        n = (*n).next;
        if n == decal_age {
            break;
        }
    }
    nodes_append(addr_of_mut!(decal_age), node);
    index
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decal_recycle(d: *mut Decal, n: *mut DecalNode) {
    called(F_DECAL_RECYCLE);
    recycle(d, n);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decals_reset() {
    called(F_DECALS_RESET);
    decal_active = null_mut();
    decal_free = null_mut();
    decal_age = null_mut();
    for i in 0..MAX_DECALS {
        let d = (addr_of_mut!(decal_records) as *mut Decal).add(i);
        decals_append(addr_of_mut!(decal_free), d);
        (*d).bits &= !D_IN_USE;
    }
}

const DECAL_MODE: u32 = 0x118c21; // gr::Mode(1, 1, 3, 3, 1, 0)

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decals_draw_for_lobj(lobj_index: i32, verts: *const V3) {
    called(F_DECALS_DRAW);
    let lo = lobj_at(lobj_index);
    let mut clipped: MaybeUninit<[V3; MAX_DECALS]> = MaybeUninit::uninit();
    let clipped = clipped.as_mut_ptr() as *mut V3;
    let mut d = decal_active;
    while !d.is_null() {
        let next = next_active(d);
        if elapsed(d) > lifetime(d) {
            recycle(d, node_of(d)); // expired; still drawn this once
        }
        if (*d).proj.flags & P_INSIDE != 0 && (*d).bits & D_CLIPPED != 0 {
            let marks = marks_at(lobj_index as isize);
            let g = (*lo).mesh;
            let planes = addr_of!((*d).proj.local_planes) as *const Plane;
            let np = num_planes(addr_of!((*d).proj)) as i32;
            for b in 0..((*g).num_faces + 7) / 8 {
                let mut bits = *marks.offset(b as isize);
                let mut f = (*g).faces.offset((b * 8) as isize);
                while bits != 0 {
                    if bits & 1 != 0 {
                        let tri = corners_of(f, verts);
                        if scene_effects_cb_touches(3, tri.as_ptr(), planes, np) != 0 {
                            let n = scene_effects_cb_clip(3, tri.as_ptr(), clipped, planes, np);
                            if n >= 3 {
                                draw_clipped(d, n as usize, clipped);
                            }
                        }
                    }
                    f = f.add(1);
                    bits >>= 1;
                }
            }
        }
        d = next;
    }
}

/// One clipped polygon of decals_draw_for_lobj: the fade, the texture coordinates and colours, the draw.
#[inline(always)]
unsafe fn draw_clipped(d: *mut Decal, n: usize, clipped: *const V3) {
    let dv = addr_of_mut!(decal_verts) as *mut Vertex;
    let age = elapsed(d) as u32;
    let lit = (*d).bits & D_LIT != 0;
    if lit {
        scene_effects_cb_lights_select(addr_of!((*d).pos), (*d).radius);
    }
    let life = lifetime(d) as u32;
    let mut attrs = 5u8;
    // unsigned: a lifetime below 1000 ms gives a huge bound, so no fade
    if life != 0 && age > life.wrapping_sub(1000) {
        attrs = 0xd;
        let mut fade = age.wrapping_sub(life).wrapping_add(1000) as f32 * 0.001;
        if 1.0 < fade {
            fade = 1.0;
        }
        let alpha = cvtt((1.0 - w(fade)) * 255.0) as u8;
        for i in 0..n {
            (*dv.add(i)).a = alpha;
        }
    }
    let coord = |q: V3, plane: i32, s: f32| {
        let p = *(addr_of!((*d).proj.local_planes) as *const Plane).offset(plane as isize);
        -((w(p.normal.z) * w(q.z) + w(p.normal.y) * w(q.y) + w(q.x) * w(p.normal.x) + w(p.d)) * w(s)) as f32
    };
    for i in 0..n {
        let v = dv.add(i);
        let c = clipped.add(i);
        (*v).attrs = attrs;
        (*v).u = coord(*c, (*d).u_plane, (*d).u_scale);
        (*v).v = coord(*c, (*d).v_plane, (*d).v_scale);
        if lit {
            scene_effects_cb_lights_shade(v, c, addr_of!((*d).normal), (*d).colour);
        } else {
            (*v).r = 0xff;
            (*v).g = 0xff;
            (*v).b = 0xff;
        }
    }
    scene_effects_cb_rotate_vertices(dv, clipped, n as i32);
    for i in 0..n {
        scene_effects_cb_offset_depth(dv.add(i), -0.25);
    }
    scene_effects_cb_set_texture((*d).bitmap, -1);
    scene_effects_cb_poly(n as i32, addr_of_mut!(decal_vert_ptrs) as *mut *mut Vertex, DECAL_MODE);
    scene_effects_cb_poly_flush();
    if lit {
        scene_effects_cb_lights_pop();
    }
}

/// One record of the two collect functions: tested, listed (64 at most) and counted when it may touch the object.
#[inline(always)]
pub(crate) unsafe fn collect(proj: *mut Projector, lo: *mut Lobj, list: *mut *mut Projector, n: *mut i32) -> i32 {
    rs_scene_effects_projector_test_bounds(proj, lo);
    if (*proj).flags & P_INSIDE == 0 {
        return 0;
    }
    if (*n as u32) < 0x40 {
        *list.offset(*n as isize) = proj;
        *n += 1;
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decals_collect_for_lobj(
    lo: *mut Lobj,
    list: *mut *mut Projector,
    out_count: *mut i32,
) -> i32 {
    called(F_DECALS_COLLECT);
    let mut found = 0;
    let mut d = decal_active;
    while !d.is_null() {
        found += collect(addr_of_mut!((*d).proj), lo, list, out_count);
        d = next_active(d);
    }
    found
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_decals_recycle_unused() {
    called(F_DECALS_RECYCLE_UNUSED);
    let mut d = decal_active;
    while !d.is_null() {
        let next = next_active(d);
        if lifetime(d) == 0 {
            recycle(d, node_of(d));
        }
        d = next;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_geom_block_clear(b: *mut GeomBlock) {
    called(F_GEOM_CLEAR);
    (*b).nodes = null_mut();
    (*b).num_nodes = 0;
    (*b)._unk0c = 0;
    (*b).lists = null_mut();
    (*b).num_lists = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_geom_block_read(b: *mut GeomBlock, f: *mut u8) {
    called(F_GEOM_READ);
    if !(*b).nodes.is_null() {
        return;
    }
    (*b).num_nodes = scene_effects_cb_file_uint(f);
    (*b)._unk0c = scene_effects_cb_file_uint(f);
    (*b).num_lists = scene_effects_cb_file_uint(f);
    if (*b).num_nodes != 0 {
        let bytes = (*b).num_nodes.wrapping_mul(size_of::<BspNode>() as u32);
        (*b).nodes = scene_effects_cb_new_bytes(bytes) as *mut BspNode;
        scene_effects_cb_file_read(f, (*b).nodes as *mut u8, bytes as i32);
    }
    if (*b).num_lists != 0 {
        (*b).lists = scene_effects_cb_new_ushorts((*b).num_lists);
        scene_effects_cb_file_read(f, (*b).lists as *mut u8, (*b).num_lists.wrapping_mul(2) as i32);
    }
}

// ---- unnamed_projectors_0x4c0250.cpp -------------------------------------------------------------------------------------------

const NODE_STACK: usize = 128;

/// projector_record::num_planes
#[inline(always)]
pub(crate) unsafe fn num_planes(p: *const Projector) -> u32 {
    ((*p).flags & P_PLANES) >> 1
}

/// A node's signed distance from a point, unrounded: the packed normal (10 bits each, v * 2 / 1023 - 1) and d.
#[inline(always)]
unsafe fn node_dist(node: *const BspNode, p: V3) -> f64 {
    let bits = (*node).bits;
    let unpack = |v: u32| (v & 0x3ff) as f64 * (2.0 / 1023.0) - 1.0;
    unpack(bits) * w(p.x) + unpack(bits >> 10) * w(p.y) + unpack(bits >> 20) * w(p.z) + w((*node).d)
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_projector_collect_lobj_faces(
    bsp: *mut GeomBlock,
    root: *mut BspNode,
    lobj_index: i32,
    rec: *mut Projector,
) {
    called(F_PROJ_COLLECT);
    if root.is_null() {
        return;
    }
    let lo = lobj_at(lobj_index);
    let mesh = (*lo).mesh;
    let nodes = (*bsp).nodes;
    let mut far_stack: [MaybeUninit<*mut BspNode>; NODE_STACK] = [MaybeUninit::uninit(); NODE_STACK];
    let mut node_stack: [MaybeUninit<*mut BspNode>; NODE_STACK] = [MaybeUninit::uninit(); NODE_STACK];
    let mut sp = 0usize;
    let mut node = root;
    loop {
        let dist = node_dist(node, (*rec).local_pos) as f32;
        let child = (*node).link & 0xffff;
        let has_front = (*node).bits >> 31;
        let has_back = ((*node).bits >> 30) & 1;
        let front = if has_front != 0 { child } else { 0 };
        let back = if has_back != 0 { child + has_front } else { 0 };
        let (near_child, far_child) = if dist < 0.0 { (back, front) } else { (front, back) };
        // a node the sphere straddles is pushed (a full stack stops the descent here)
        let mut descend = near_child != 0;
        if (*rec).radius > fabsf(dist) {
            if sp >= NODE_STACK {
                descend = false;
            } else {
                far_stack[sp].write(if far_child != 0 { nodes.add(far_child as usize) } else { null_mut() });
                node_stack[sp].write(node);
                sp += 1;
            }
        }
        if descend {
            node = nodes.add(near_child as usize);
            continue;
        }
        loop {
            if sp == 0 {
                return;
            }
            sp -= 1;
            mark_faces(bsp, node_stack[sp].assume_init(), lobj_index, lo, mesh, rec);
            let far = far_stack[sp].assume_init();
            if !far.is_null() {
                node = far;
                break;
            }
        }
    }
}

/// The faces of one popped node: those inside the record's planes get their mark bits, and a shadow record collects
/// the level object. (The C++ leaves the whole function when a record's object count reaches 16, which its three bits
/// never do: D3900.)
#[inline(always)]
unsafe fn mark_faces(bsp: *const GeomBlock, node: *const BspNode, lobj_index: i32, lo: *mut Lobj, mesh: *const Geometry, rec: *mut Projector) {
    // The C++ tests this again for every face; neither the node nor the sphere changes between them.
    if node_dist(node, (*rec).local_pos) - w((*rec).radius) >= 0.0 {
        return;
    }
    let faces = ((*node).link >> 16) & 0x7fff;
    let single = faces as u16;
    let (list, n) = if (*node).link >> 31 == 0 {
        (addr_of!(single), 1)
    } else {
        let l = (*bsp).lists.add(faces as usize) as *const u16;
        (l.add(1), *l as usize)
    };
    for i in 0..n {
        (*rec).flags |= P_USED;
        let face = *list.add(i) as usize;
        let tri = corners_of((*mesh).faces.add(face), (*mesh).vertices);
        if scene_effects_cb_touches(3, tri.as_ptr(), addr_of!((*rec).local_planes) as *const Plane, num_planes(rec) as i32) == 0 {
            continue;
        }
        if (*rec).flags & P_SHADOW != 0 {
            // The count is a 3-bit field (K250): the eighth object lands behind the array of seven, the count wraps
            // to 0 and the ninth starts the list again.
            let objects = addr_of_mut!((*(rec as *mut ShadowRecord)).lobj_list) as *mut *mut Lobj;
            let k = ((*rec).flags & P_LOBJS) >> 6;
            if k == 0 || *objects.add(k as usize - 1) != lo {
                *objects.add(k as usize) = lo;
                (*rec).flags = ((*rec).flags & !P_LOBJS) | (((k + 1) << 6) & P_LOBJS);
            }
        }
        *marks_at(lobj_index as isize).add(face / 8) |= 1u8 << (face % 8);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_projector_clear_planes(p: *mut Projector) {
    called(F_PROJ_CLEAR);
    (*p).flags &= !P_PLANES;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_projector_set(p: *mut Projector, pos: *const V3, radius: f32, pl: *const Plane) {
    called(F_PROJ_SET);
    (*p).pos = *pos;
    (*p).radius = radius;
    (*p).flags &= !P_PLANES;
    rs_scene_effects_projector_add_plane(p, pl);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_projector_add_plane(p: *mut Projector, pl: *const Plane) {
    called(F_PROJ_ADD_PLANE);
    let n = num_planes(p);
    if n < MAX_PLANES {
        *(addr_of_mut!((*p).planes) as *mut Plane).add(n as usize) = *pl;
        (*p).flags = ((*p).flags & !P_PLANES) | ((n + 1) << 1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_projector_to_lobj_space(p: *mut Projector, lo: *const Lobj) {
    called(F_PROJ_TO_LOBJ);
    let m = (*lo).orient;
    let at = (*lo).pos;
    (*p).local_pos = rotated(sub((*p).pos, at), &m);
    let planes = addr_of!((*p).planes) as *const Plane;
    let out = addr_of_mut!((*p).local_planes) as *mut Plane;
    for i in 0..num_planes(p) as usize {
        let pl = *planes.add(i);
        let pt = add(scale(pl.normal, pl.d), at);
        *out.add(i) = Plane { normal: rotated(pl.normal, &m), d: dot(pt, pl.normal) };
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_projector_test_bounds(p: *mut Projector, lo: *const Lobj) {
    called(F_PROJ_TEST_BOUNDS);
    let planes = addr_of!((*p).planes) as *const Plane;
    for i in 0..num_planes(p) as usize {
        let pl = *planes.add(i);
        if w(dot(pl.normal, (*lo).centre)) + w(pl.d) > w((*(*lo).mesh).radius) {
            (*p).flags &= !P_INSIDE;
            return;
        }
    }
    (*p).flags |= P_INSIDE;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lobj_project_records(lobj_index: i32, recs: *const *mut Projector, n: u32) {
    called(F_LOBJ_PROJECT);
    if n == 0 {
        return;
    }
    let lo = lobj_at(lobj_index);
    for i in 0..n as usize {
        let r = *recs.add(i);
        rs_scene_effects_projector_to_lobj_space(r, lo);
        (*r).flags |= P_USED;
    }
    let block = addr_of_mut!((*(*lo).mesh).block);
    if !(*block).nodes.is_null() {
        for i in 0..n as usize {
            let r = *recs.add(i);
            (*r).flags &= !P_USED;
            rs_scene_effects_projector_collect_lobj_faces(block, (*block).nodes, lobj_index, r);
        }
    }
    for i in 0..n as usize {
        let r = *recs.add(i);
        if (*r).flags & P_USED == 0 {
            (*r).flags &= !P_INSIDE;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lobj_face_marks_init() {
    called(F_MARKS_INIT);
    let mut offset = 0i32;
    let offsets = addr_of_mut!(lobj_face_mark_offsets) as *mut i16;
    for i in 0..(*addr_of!(level_s3d)).num_meshes {
        let l = lobj_at(i);
        let slot = offsets.offset(i as isize);
        if (*l).flags & 0x440 != 0 {
            *slot = offset as i16;
            offset += ((*(*l).mesh).num_faces + 7) / 8;
        } else {
            *slot = -1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lobj_face_marks_clear() {
    called(F_MARKS_CLEAR);
    lobj_face_marks = [0; 0x2000];
}
