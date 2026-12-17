//! The intersection tests of vsdk/unnamed_ix_0x53ac20.cpp that have a caller in the source. The C++'s function-local
//! `static vector3` temporaries are written before they are read on every path, so the Rust uses locals.
use super::*;

#[inline(always)]
unsafe fn ray_polygon(out: *mut IxHit, p: *const V3, d: *const V3, q: *const V3, n: *const V3) -> bool {
    let den = -dot(*n, *d);
    if den == 0.0 {
        return false;
    }
    let tmp = sub(*p, *q);
    let t = dot(*n, tmp) / den;
    if t < 0.0 {
        return false;
    }
    if t > 1.0 {
        return false;
    }
    (*out).pos = add(*p, scale(*d, t));
    (*out).t = t;
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_ray_polygon(out: *mut IxHit, p: *const V3, d: *const V3, q: *const V3, n: *const V3) -> bool {
    cnt(C_IX_RAY_POLYGON);
    ray_polygon(out, p, d, q, n)
}

const AXIS_PAIRS: [[usize; 2]; 3] = [[2, 1], [0, 2], [1, 0]];

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_point_in_polygon(p: *const V3, n: i32, verts: *const *const V3, pl: *const Plane) -> bool {
    cnt(C_IX_POINT_IN_POLYGON);
    let nr = (*pl).normal;
    let an = v3(crate::glue::fabsf(nr.x), crate::glue::fabsf(nr.y), crate::glue::fabsf(nr.z));
    let axis = if an.x > an.y {
        if an.x > an.z {
            0
        } else {
            2
        }
    } else if an.y > an.z {
        1
    } else {
        2
    };
    let nc = &nr as *const V3 as *const f32;
    let (u, v) = if *nc.add(axis) > 0.0 { (AXIS_PAIRS[axis][0], AXIS_PAIRS[axis][1]) } else { (AXIS_PAIRS[axis][1], AXIS_PAIRS[axis][0]) };
    let mut inside = false;
    let pc = p as *const f32;
    let v0 = *verts as *const f32;
    let pu = *pc.add(u) - *v0.add(u);
    let pv = *pc.add(v) - *v0.add(v);
    let mut i: i32 = 2;
    loop {
        let v1 = *verts.offset(i as isize - 1) as *const f32;
        let e1u = *v1.add(u) - *v0.add(u);
        let e1v = *v1.add(v) - *v0.add(v);
        let v2 = *verts.offset(i as isize) as *const f32;
        let e2u = *v2.add(u) - *v0.add(u);
        let e2v = *v2.add(v) - *v0.add(v);
        let beta;
        let alpha;
        let mut skip = false;
        if e1u > -0.0001 && e1u < 0.0001 {
            beta = pu / e2u;
            if beta < 0.0 || beta > 1.0 {
                skip = true;
                alpha = 0.0;
            } else {
                alpha = ((w(pv) - w(beta) * w(e2v)) / w(e1v)) as f32;
            }
        } else {
            beta = ((w(e1u) * w(pv) - w(e1v) * w(pu)) / (w(e2v) * w(e1u) - w(e2u) * w(e1v))) as f32;
            if beta < 0.0 || beta > 1.0 {
                skip = true;
                alpha = 0.0;
            } else {
                alpha = ((w(pu) - w(beta) * w(e2u)) / w(e1u)) as f32;
            }
        }
        if !skip {
            inside = alpha >= 0.0 && w(beta) + w(alpha) <= 1.0;
            if inside {
                break;
            }
        }
        i += 1;
        if i >= n {
            break;
        }
    }
    inside
}

#[inline(always)]
unsafe fn sphere_polygon_plane(out: *mut V3, p0: *const V3, d: *const V3, r: f32, n: *const V3, pp: *const V3, t: *mut f32, span: *mut f32) -> bool {
    let pd = -dot(*n, *pp);
    let s = dot(*n, *p0);
    let v = dot(*n, *d);
    if crate::glue::fabsf(v) > 1e-30 {
        let mut t0 = ((w(r) - (w(s) + w(pd))) / w(v)) as f32;
        let mut t1 = ((-w(pd) - w(s) - w(r)) / w(v)) as f32;
        if t1 < t0 {
            core::mem::swap(&mut t0, &mut t1);
        }
        *t = t0;
        if t0 > 0.0 && t0 < 1.0 {
            let touch = add(*p0, scale(*d, t0));
            engine_misc_cb_project_onto_plane(out, &touch, n, pp);
        }
        *span = t1 - t0;
        return t0 < 1.0 && t1 > 0.0;
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_sphere_polygon_plane(
    out: *mut V3,
    p0: *const V3,
    d: *const V3,
    r: f32,
    n: *const V3,
    pp: *const V3,
    t: *mut f32,
    span: *mut f32,
) -> bool {
    cnt(C_IX_SPHERE_POLYGON_PLANE);
    sphere_polygon_plane(out, p0, d, r, n, pp, t, span)
}

/// ix_sphere_polygon_edge: the moving sphere against the cylinder around a-b, then the sphere around a.
unsafe fn sphere_polygon_edge(hit: *mut V3, p0: *const V3, d: *const V3, r: f32, a: *const V3, b: *const V3, t: *mut f32, best: f32) -> bool {
    let e = sub(*b, *a);
    let wv = sub(*p0, *a);
    let we = dot(wv, e);
    let wd = dot(wv, *d);
    let ww = len_sq(wv);
    let ed = dot(e, *d);
    let ee = len_sq(e);
    let dd = len_sq(*d);
    let qa = (w(ed) * w(ed) - w(dd) * w(ee)) as f32;
    let qb = ((w(ed) * w(we) - w(ee) * w(wd)) * 2.0) as f32;
    let near_pt: V3;
    let mut t0: f32;
    'edge: {
        if qa != 0.0 {
            let disc = (w(qb) * w(qb) - (w(ee) * w(r) * w(r) + w(we) * w(we) - w(ee) * w(ww)) * w(qa) * 4.0) as f32;
            if disc <= 0.0 {
                return false;
            }
            let s = crate::glue::sqrt_f64(w(disc)) as f32;
            t0 = ((w(s) - w(qb)) / (w(qa) + w(qa))) as f32;
            let mut t1 = ((-w(qb) - w(s)) / (w(qa) + w(qa))) as f32;
            if t1 < t0 {
                core::mem::swap(&mut t0, &mut t1);
            }
            if t0 >= -0.05 && t0 < 0.0 {
                t0 = 1e-6;
            } else if t0 < 0.0 {
                if t0 > 1.0 || t1 < 0.0 {
                    return false;
                }
                break 'edge;
            } else if t0 > 1.0 {
                return false;
            }
            if !(t0 < best) {
                return false;
            }
            let centre_pt = add(*p0, scale(*d, t0));
            let u = dot(sub(centre_pt, *a), e) / ee;
            if u >= 0.0 && u <= 1.0 {
                near_pt = add(*a, scale(e, u));
                *t = t0;
                *hit = near_pt;
                return true;
            }
        }
    }
    // vertex:
    let qb = wd * 2.0;
    let disc = (w(qb) * w(qb) - (w(ww) - w(r) * w(r)) * w(dd) * 4.0) as f32;
    if disc <= 0.0 {
        return false;
    }
    let s = crate::glue::sqrt_f64(w(disc)) as f32;
    t0 = ((w(s) - w(qb)) / (w(dd) + w(dd))) as f32;
    let t1 = ((-w(qb) - w(s)) / (w(dd) + w(dd))) as f32;
    if t0 > t1 {
        t0 = t1;
    }
    if t0 < 0.0 || t0 > 1.0 || !(t0 < best) {
        return false;
    }
    *t = t0;
    *hit = *a;
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_sphere_polygon_edge(
    hit: *mut V3,
    p0: *const V3,
    d: *const V3,
    r: f32,
    a: *const V3,
    b: *const V3,
    t: *mut f32,
    best: f32,
) -> bool {
    cnt(C_IX_SPHERE_POLYGON_EDGE);
    sphere_polygon_edge(hit, p0, d, r, a, b, t, best)
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_sphere_polygon(
    hit: *mut V3,
    p0: *const V3,
    d: *const V3,
    r: f32,
    n: i32,
    verts: *const *const V3,
    t: *mut f32,
) -> bool {
    cnt(C_IX_SPHERE_POLYGON);
    let mut best: f32 = 3.4028235e38;
    let mut i = 0;
    while i < n {
        let edge_a = **verts.offset(i as isize);
        let edge_b = if i + 1 == n { **verts } else { **verts.offset(i as isize + 1) };
        let mut hit_pt = V3::default();
        let mut box_min = V3::default();
        let mut box_max = V3::default();
        let p = *p0;
        let lo = v3(p.x - r, p.y - r, p.z - r);
        let hi = v3(p.x + r, p.y + r, p.z + r);
        engine_misc_cb_bbox_from_points(&mut box_min, &mut box_max, &lo, &hi);
        engine_misc_cb_bbox_expand_by_vector(&mut box_min, &mut box_max, d);
        let mut te: f32 = 0.0;
        cnt(C_IX_LINESEGMENT_BOUNDINGBOX);
        if linesegment_boundingbox(&box_min, &box_max, &edge_a, &edge_b, &mut hit_pt) {
            cnt(C_IX_SPHERE_POLYGON_EDGE);
            if sphere_polygon_edge(&mut hit_pt, p0, d, r, &edge_a, &edge_b, &mut te, best) && te < best {
                best = te;
                *hit = hit_pt;
            }
        }
        i += 1;
    }
    if best <= 1.0 {
        *t = best;
        return true;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_ray_plane(ray: *const IxRay, pl: *const Plane, out: *mut V3) -> bool {
    cnt(C_IX_RAY_PLANE);
    let den = dot((*ray).dir, (*pl).normal);
    if den == 0.0 {
        return false;
    }
    let dist = dot((*ray).origin, (*pl).normal) + (*pl).d;
    let t = -(dist / den);
    *out = add((*ray).origin, scale((*ray).dir, t));
    if t < 0.0 {
        return false;
    }
    true
}

#[inline(always)]
unsafe fn slab_clip(mn: *const V3, mx: *const V3, p: *const V3) -> i32 {
    let mut code = 0;
    if (*p).x > (*mx).x {
        code = 1;
    } else if (*p).x < (*mn).x {
        code = 2;
    }
    if (*p).y > (*mx).y {
        code |= 4;
    } else if (*p).y < (*mn).y {
        code |= 8;
    }
    if (*p).z > (*mx).z {
        code |= 0x20;
    } else if (*p).z < (*mn).z {
        code |= 0x10;
    }
    code
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_slab_clip(mn: *const V3, mx: *const V3, p: *const V3) -> i32 {
    cnt(C_IX_SLAB_CLIP);
    slab_clip(mn, mx, p)
}

/// (b.y - a.y) * s / d + a.y in double, the difference not rounded.
#[inline(always)]
fn lerp_coord(b: f32, a: f32, s: f32, d: f32) -> f32 {
    ((w(b) - w(a)) * w(s) / w(d) + w(a)) as f32
}
pub(crate) unsafe fn linesegment_boundingbox(mn: *const V3, mx: *const V3, a: *const V3, b: *const V3, out: *mut V3) -> bool {
    cnt(C_IX_SLAB_CLIP);
    let ca = slab_clip(mn, mx, a) as u32;
    if ca == 0 {
        *out = *a;
        return true;
    }
    cnt(C_IX_SLAB_CLIP);
    let cb = slab_clip(mn, mx, b) as u32;
    if cb == 0 {
        *out = *b;
        return true;
    }
    if (ca & cb) > 0 {
        return false;
    }
    let (a, b, mn, mx) = (&*a, &*b, &*mn, &*mx);
    if ca & 3 != 0 {
        (*out).x = if ca & 1 != 0 { mx.x } else { mn.x };
        let d = b.x - a.x;
        let s = (*out).x - a.x;
        let u = lerp_coord(b.y, a.y, s, d);
        (*out).y = u;
        let v = lerp_coord(b.z, a.z, s, d);
        (*out).z = v;
        if u <= mx.y && u >= mn.y && v <= mx.z && v >= mn.z {
            return true;
        }
    }
    if ca & 0xc != 0 {
        (*out).y = if ca & 4 != 0 { mx.y } else { mn.y };
        let d = b.y - a.y;
        let s = (*out).y - a.y;
        let u = lerp_coord(b.x, a.x, s, d);
        (*out).x = u;
        let v = lerp_coord(b.z, a.z, s, d);
        (*out).z = v;
        if u <= mx.x && u >= mn.x && v <= mx.z && v >= mn.z {
            return true;
        }
    }
    if ca & 0x30 != 0 {
        (*out).z = if ca & 0x20 != 0 { mx.z } else { mn.z };
        let d = b.z - a.z;
        let s = (*out).z - a.z;
        let u = lerp_coord(b.x, a.x, s, d);
        (*out).x = u;
        let v = lerp_coord(b.y, a.y, s, d);
        (*out).y = v;
        if u <= mx.x && u >= mn.x && v <= mx.y && v >= mn.y {
            return true;
        }
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_linesegment_boundingbox(mn: *const V3, mx: *const V3, a: *const V3, b: *const V3, out: *mut V3) -> bool {
    cnt(C_IX_LINESEGMENT_BOUNDINGBOX);
    linesegment_boundingbox(mn, mx, a, b, out)
}

/// seg2d_intersect: c and d by value in the C++ (by pointer here).
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_seg2d_intersect(a: *const V2, b: *const V2, c: *const V2, d: *const V2) -> bool {
    cnt(C_SEG2D_INTERSECT);
    let (a, b, c, d) = (*a, *b, *c, *d);
    let dx1 = b.x - a.x;
    let ey = d.y - c.y;
    let dy1 = b.y - a.y;
    let ex = d.x - c.x;
    let den = (w(ey) * w(dx1) - w(ex) * w(dy1)) as f32;
    if den == 0.0 {
        return false;
    }
    let fy = a.y - c.y;
    let fx = a.x - c.x;
    let s = ((w(fy) * w(ex) - w(fx) * w(ey)) / w(den)) as f32;
    if s < 0.0 || s > 1.0 {
        return false;
    }
    if den == 0.0 {
        return false;
    }
    let u = ((w(fy) * w(dx1) - w(fx) * w(dy1)) / w(den)) as f32;
    if u < 0.0 || u > 1.0 {
        return false;
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_ix_point_linesegment(p: *const V3, a: *const V3, b: *const V3, closest: *mut V3) -> f32 {
    cnt(C_IX_POINT_LINESEGMENT);
    let d = sub(*b, *a);
    let l = len(d);
    if l == 0.0 {
        *closest = *a;
        return 0.0;
    }
    let s = (1.0 / w(l)) as f32;
    let n = v3(d.x * s, d.y * s, d.z * s);
    let wv = sub(*p, *a);
    let mut t = dot(n, wv);
    t = float_min(float_max(t, 0.0), l);
    *closest = add(*a, scale(n, t));
    t
}
