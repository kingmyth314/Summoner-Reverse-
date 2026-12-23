//! The vif particle systems (vsdk/unnamed_vif_0x5329f0.cpp). The records, the particle pool and the counters are the
//! C++ globals; the record and particle links are PTR32 fields.
use super::math::{frand_range_body, spline_eval_body, Spline};
use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VifParticle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub flags: i32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub next: u32,
    pub prev: u32,
    pub seed: i32,
    pub age: f32,
    pub lifetime: f32,
}
#[repr(C)]
pub struct VifCurve {
    pub values: [f32; 12],
    pub times: [f32; 12],
    pub count: u8,
    pub _pad: [u8; 3],
}
#[repr(C)]
pub struct VifSpawnPath {
    pub points: [V3; 12],
    pub times: [f32; 12],
    pub count: u8,
    pub _pad: [u8; 3],
}
#[repr(C)]
pub struct VfxDesc21c {
    pub name: u32,
    pub parent: u32,
    pub pos: V3,
    pub orient: Matrix,
    pub size: f32,
    pub spread_x: f32,
    pub spread_y: f32,
    pub speed: f32,
    pub speed_spread: f32,
    pub time_a: f32,
    pub time_b: f32,
    pub size_in: f32,
    pub size_out: f32,
    pub alpha_in: f32,
    pub alpha_out: f32,
    pub alpha: f32,
    pub count: u16,
    pub vis_flags: u16,
    pub bitmap: i32,
    pub bitmap_name: u32,
    pub _unk74: i32,
    pub attract_offset: V3,
    pub force_dir: V3,
    pub force_curve: VifCurve,
    pub interval_curve: VifCurve,
    pub path: VifSpawnPath,
}
#[repr(C)]
pub struct VfxInst21c {
    pub pos: V3,
    pub orient: Matrix,
    pub emit_pos: V3,
    pub emit_orient: Matrix,
    pub time: f32,
    pub interval: f32,
    pub flags: u16,
    pub tag: u16,
    pub ci: u32,
    pub count: u16,
    pub num_live: u16,
    pub spawn_timer: f32,
    pub first: i32,
    pub particles: u32,
    pub live: VifParticle,
    pub free: VifParticle,
    pub next: u32,
    pub prev: u32,
}
const _: () = assert!(size_of::<VifParticle>() == 0x30 && offset_of!(VifParticle, next) == 0x1c);
const _: () = assert!(size_of::<VifCurve>() == 0x64 && size_of::<VifSpawnPath>() == 0xc4);
const _: () = assert!(size_of::<VfxDesc21c>() == 0x21c && offset_of!(VfxDesc21c, force_curve) == 0x90 && offset_of!(VfxDesc21c, path) == 0x158);
const _: () = assert!(offset_of!(VfxDesc21c, bitmap_name) == 0x70 && offset_of!(VfxDesc21c, count) == 0x68);
const _: () = assert!(size_of::<VfxInst21c>() == 0xe8 && offset_of!(VfxInst21c, live) == 0x80 && offset_of!(VfxInst21c, free) == 0xb0);
const _: () = assert!(offset_of!(VfxInst21c, next) == 0xe0 && offset_of!(VfxInst21c, ci) == 0x6c && offset_of!(VfxInst21c, first) == 0x78);

pub const VIF_NUM_RECORDS: usize = 100;
pub const VIF_MAX_PARTICLES: usize = 3000;
const VIF_PARTICLE_ALIVE: i32 = 1;
const VIF_ADDITIVE: u16 = 0x0002;
const VIF_SPAWN_BOX: u16 = 0x0004;
const VIF_GRAVITY: u16 = 0x0008;
const VIF_SHOWN_ALONE: u16 = 0x0010;
const VIF_FORCE: u16 = 0x0800;
const VIF_FORCE_ATTRACT: u16 = 0x1000;
const VIF_SPAWN_PATH: u16 = 0x2000;

extern "C" {
    static mut vif_particles: [[VifParticle; VIF_MAX_PARTICLES]; 2];
    static mut vif_particle_top: *mut VifParticle;
    static mut vif_data_top: i32;
    static mut vif_record_list: *mut VfxInst21c;
    static mut vif_records: [VfxInst21c; VIF_NUM_RECORDS];
    static mut vif_particle_half: i32;
    static mut vif_particle_used: i32;
    static mut reported_frametime: f32;
}

#[inline(always)]
unsafe fn half_base(h: i32) -> *mut VifParticle {
    (core::ptr::addr_of_mut!(vif_particles) as *mut VifParticle).offset(h as isize * VIF_MAX_PARTICLES as isize)
}
#[inline(always)]
unsafe fn records() -> *mut VfxInst21c {
    core::ptr::addr_of_mut!(vif_records) as *mut VfxInst21c
}
#[inline(always)]
unsafe fn pp(v: u32) -> *mut VifParticle {
    p32::<VifParticle>(v)
}

unsafe fn compact() {
    let old_base = half_base(vif_particle_half);
    vif_particle_half = (vif_particle_half == 0) as i32;
    let new_base = half_base(vif_particle_half);
    vif_particle_top = half_base(vif_particle_half);
    vif_particle_used = 0;
    let rec = records();
    for k in 0..VIF_NUM_RECORDS {
        let r = rec.add(k);
        if (*r).flags & 1 == 0 || (*r).flags & 0x20 != 0 {
            continue;
        }
        let shift = (*r).first.wrapping_sub(vif_particle_used) as isize;
        let offset = vif_particle_used as isize * size_of::<VifParticle>() as isize;
        memcpy(
            new_base.offset(vif_particle_used as isize) as *mut c_void,
            old_base.offset((*r).first as isize) as *const c_void,
            (*r).count as usize * size_of::<VifParticle>(),
        );
        let live = to32(core::ptr::addr_of!((*r).live));
        let free = to32(core::ptr::addr_of!((*r).free));
        let moved = |v: u32| -> u32 {
            let idx = (pp(v) as isize - old_base as isize) / size_of::<VifParticle>() as isize - shift;
            to32(new_base.offset(idx))
        };
        let end = vif_particle_used + (*r).count as i32;
        let mut i = vif_particle_used;
        while i < end {
            let p = new_base.offset(i as isize);
            if (*p).prev != 0 && (*p).prev != live && (*p).prev != free {
                (*p).prev = moved((*p).prev);
            }
            if (*p).next != 0 && (*p).next != live && (*p).next != free {
                (*p).next = moved((*p).next);
            }
            i += 1;
        }
        if (*r).live.prev != 0 && (*r).live.prev != live {
            (*r).live.prev = moved((*r).live.prev);
        }
        if (*r).live.next != 0 && (*r).live.next != live {
            (*r).live.next = moved((*r).live.next);
        }
        if (*r).free.prev != 0 && (*r).free.prev != free {
            (*r).free.prev = moved((*r).free.prev);
        }
        if (*r).free.next != 0 && (*r).free.next != free {
            (*r).free.next = moved((*r).free.next);
        }
        (*r).first = vif_particle_used as u16 as i32;
        (*r).particles = to32((vif_particle_top as *mut u8).offset(offset));
        vif_particle_used += (*r).count as i32;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_compact_particles() {
    cnt(C_VIF_COMPACT_PARTICLES);
    compact();
}

unsafe fn spawn_point(out: *mut V3, path: *const VifSpawnPath, t: f32) {
    let pa = &*path;
    if pa.count == 1 {
        *out = pa.points[0];
        return;
    }
    let n = pa.count as i32;
    let pts = pa.points.as_ptr();
    let times = pa.times.as_ptr();
    let mut seg = -1;
    let mut i = 0;
    while i < n - 1 {
        if t >= *times.offset(i as isize) && t <= *times.offset(i as isize + 1) {
            seg = i;
            break;
        }
        i += 1;
    }
    if seg < 0 {
        *out = *pts.offset(n as isize - 1);
        return;
    }
    let ti = *times.offset(i as isize);
    let ti1 = *times.offset(i as isize + 1);
    if pa.count > 2 {
        let mut s = core::mem::MaybeUninit::<Spline>::uninit();
        engine_misc_cb_spline_construct(s.as_mut_ptr(), pa.count as i32, pts);
        let fi = i as f32;
        cnt(C_SPLINE_EVAL);
        spline_eval_body(s.as_mut_ptr(), out, ((w(t) - w(ti)) / (w(ti1) - w(ti)) + w(fi)) as f32);
    } else {
        let d = ti1 - ti;
        let dir = sub(*pts.offset(i as isize + 1), *pts.offset(i as isize));
        *out = add(*pts.offset(i as isize), scale(dir, ((w(t) - w(ti)) / w(d)) as f32));
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_emitter_spawn_point(out: *mut V3, path: *const VifSpawnPath, t: f32) {
    cnt(C_VIF_EMITTER_SPAWN_POINT);
    spawn_point(out, path, t);
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_records_reset() {
    cnt(C_VIF_RECORDS_RESET);
    let rec = records();
    for i in 0..VIF_NUM_RECORDS {
        (*rec.add(i)).flags = 0;
    }
}

/// plist_append (vsdk.h) on the record ring: the head a pointer, the links PTR32.
#[inline(always)]
unsafe fn ring_append(r: *mut VfxInst21c) {
    if vif_record_list.is_null() {
        (*r).next = to32(r);
        (*r).prev = to32(r);
        vif_record_list = r;
    } else {
        let head = vif_record_list;
        (*r).prev = (*head).prev;
        (*r).next = to32(head);
        (*p32::<VfxInst21c>((*head).prev)).next = to32(r);
        (*head).prev = to32(r);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_reset_all() {
    cnt(C_VIF_RESET_ALL);
    vif_data_top = 0;
    vif_record_list = core::ptr::null_mut();
    let rec = records();
    for i in 0..VIF_NUM_RECORDS {
        let r = rec.add(i);
        (*r).flags = 0;
        ring_append(r);
    }
    vif_particle_used = 0;
    vif_particle_half = 0;
    vif_particle_top = half_base(0);
    let a = half_base(0);
    let b = half_base(1);
    for i in 0..VIF_MAX_PARTICLES {
        (*a.add(i)).flags = 0;
        (*b.add(i)).flags = 0;
    }
}

pub(crate) unsafe fn curve_evaluate(c: *const VifCurve, t: f32, reciprocal: bool) -> f32 {
    let values = (*c).values.as_ptr();
    let times = (*c).times.as_ptr();
    if (*c).count == 1 {
        return *values;
    }
    let n = (*c).count as i32;
    let mut seg = -1;
    let mut i = 0;
    while i < n - 1 {
        if t >= *times.offset(i as isize) && t <= *times.offset(i as isize + 1) {
            seg = i;
            break;
        }
        i += 1;
    }
    if seg < 0 {
        return *values.offset((*c).count as isize - 1);
    }
    let v0 = *values.offset(i as isize);
    let v1 = *values.offset(i as isize + 1);
    if v0 == 0.0 || v1 == 0.0 {
        return 0.0;
    }
    let t0 = *times.offset(i as isize);
    let dt = *times.offset(i as isize + 1) - t0;
    if reciprocal {
        let r0 = 1.0f32 / v0;
        let u = ((w(t) - w(r0)) / w(dt)) as f32;
        return (1.0 / ((1.0 / w(v1) - w(r0)) * w(u) + w(r0))) as f32;
    }
    ((w(v1) - w(v0)) * ((w(t) - w(t0)) / w(dt)) + w(v0)) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_curve__evaluate(c: *const VifCurve, t: f32, reciprocal: bool) -> f32 {
    cnt(C_VIF_CURVE_EVALUATE);
    curve_evaluate(c, t, reciprocal)
}

/// vif_emitter_update. The last argument is the effect time's raw dword.
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_emitter_update(em: *mut VfxInst21c, rec: *mut VfxDesc21c, flag: i32, pos: *const V3, orient: *const Matrix, unk0c: i32) {
    cnt(C_VIF_EMITTER_UPDATE);
    let elapsed = f32::from_bits(unk0c as u32);
    if (*em).flags & 1 == 0 {
        return;
    }
    let mut attract = V3::default();
    let mut origin = V3::default();
    let mut force: f32 = 0.0;
    let vis = (*rec).vis_flags;
    if vis & 0x180 == 0 && vis & VIF_SHOWN_ALONE == 0 {
        return;
    }
    if !pos.is_null() {
        (*em).emit_pos = *pos;
    }
    if !orient.is_null() {
        (*em).emit_orient = *orient;
    }
    if vis & VIF_SPAWN_PATH != 0 {
        cnt(C_VIF_EMITTER_SPAWN_POINT);
        spawn_point(&mut origin, &(*rec).path, elapsed);
    } else {
        origin = (*rec).pos;
    }
    if (*em).flags & 2 == 0 && (*em).flags & 4 != 0 {
        let mut bone = Matrix43::default();
        engine_misc_cb_compute_bone_matrix(p32::<u8>((*em).ci), (*em).tag as i32, &mut bone);
        let mut bone_orient = Matrix::default();
        engine_misc_cb_matrix43_get_rotation(&bone, &mut bone_orient);
        let bone_pos = v3(bone.m[3][0], bone.m[3][1], bone.m[3][2]);
        let mut frame = Matrix43::default();
        engine_misc_cb_matrix43_from(&mut frame, &bone_pos, &bone_orient);
        let m = &frame.m;
        let o = origin;
        (*em).pos = v3(
            (w(o.x) * w(m[0][0]) + w(o.y) * w(m[1][0]) + w(o.z) * w(m[2][0]) + w(m[3][0])) as f32,
            (w(o.x) * w(m[0][1]) + w(o.y) * w(m[1][1]) + w(o.z) * w(m[2][1]) + w(m[3][1])) as f32,
            (w(o.x) * w(m[0][2]) + w(o.y) * w(m[1][2]) + w(o.z) * w(m[2][2]) + w(m[3][2])) as f32,
        );
        let mut r = Matrix::default();
        engine_misc_cb_matrix_mul(&bone_orient, &(*rec).orient, &mut r);
        (*em).orient = r;
    } else {
        (*em).pos = origin;
        (*em).orient = (*rec).orient;
    }
    let m = (*em).orient;
    let mut world = (*em).pos;
    engine_misc_cb_vector3_unrotate(&mut world, &(*em).emit_orient);
    world = add(world, (*em).emit_pos);
    if vis & VIF_FORCE != 0 {
        if vis & VIF_FORCE_ATTRACT != 0 {
            attract = add((*rec).attract_offset, (*em).emit_pos);
        }
        cnt(C_VIF_CURVE_EVALUATE);
        force = curve_evaluate(&(*rec).force_curve, (*em).time, false);
        force *= reported_frametime;
    }
    cnt(C_VIF_CURVE_EVALUATE);
    let interval = curve_evaluate(&(*rec).interval_curve, (*em).time, true);
    if (*em).interval <= 0.0 && interval > 0.0 {
        (*em).spawn_timer = interval;
    }
    let mut remaining = float_min((*em).spawn_timer, interval) - reported_frametime;
    (*em).spawn_timer = remaining;
    (*em).interval = interval;

    let live = core::ptr::addr_of_mut!((*em).live);
    let free = core::ptr::addr_of_mut!((*em).free);
    if flag != 0 && remaining <= 0.0 && interval > 0.0 {
        remaining = crate::glue::fabsf(remaining);
        let n = crate::glue::cvtt(w(remaining) / w(interval));
        let spawn = if !(remaining > interval) { 1 } else { n };
        if remaining > interval {
            remaining = (w(remaining) - w(n as f32) * w(interval)) as f32;
        }
        (*em).spawn_timer = interval - remaining;
        let mut i = 0;
        while i < spawn {
            let p = pp((*free).next);
            if p == free {
                break;
            }
            (*pp((*p).prev)).next = (*p).next;
            (*pp((*p).next)).prev = (*p).prev;
            (*p).age = 0.0;
            (*p).next = (*live).next;
            (*pp((*live).next)).prev = to32(p);
            (*p).prev = to32(live);
            (*live).next = to32(p);
            (*p).flags |= VIF_PARTICLE_ALIVE;
            cnt(C_FRAND_RANGE);
            (*p).lifetime = frand_range_body(-(*rec).time_b, (*rec).time_b) + (*rec).time_a;
            (*p).seed = rand();
            (*em).num_live = (*em).num_live.wrapping_add(1);
            if vis & VIF_SPAWN_BOX != 0 {
                cnt(C_FRAND_RANGE);
                let rx = frand_range_body(-(*rec).spread_x, (*rec).spread_x);
                cnt(C_FRAND_RANGE);
                let ry = frand_range_body(-(*rec).spread_y, (*rec).spread_y);
                (*p).x = (w(m.fvec.x) * w(ry) + w(m.rvec.x) * w(rx) + w(world.x)) as f32;
                (*p).y = (w(m.fvec.y) * w(ry) + w(m.rvec.y) * w(rx) + w(world.y)) as f32;
                (*p).z = (w(m.fvec.z) * w(ry) + w(m.rvec.z) * w(rx) + w(world.z)) as f32;
                if (*rec).speed_spread == 0.0 {
                    (*p).vx = m.uvec.x * (*rec).speed;
                    (*p).vy = m.uvec.y * (*rec).speed;
                    (*p).vz = m.uvec.z * (*rec).speed;
                } else {
                    cnt(C_FRAND_RANGE);
                    let speed = frand_range_body(-(*rec).speed_spread, (*rec).speed_spread) + (*rec).speed;
                    (*p).vx = speed * m.uvec.x;
                    (*p).vy = speed * m.uvec.y;
                    (*p).vz = speed * m.uvec.z;
                }
            } else {
                let mut dir = V3::default();
                engine_misc_cb_vector3_random_unit_vector(&mut dir);
                (*p).x = (w(dir.x) * w((*rec).spread_x) * 2.0 + w(world.x)) as f32;
                (*p).y = (w(dir.y) * w((*rec).spread_x) * 2.0 + w(world.y)) as f32;
                (*p).z = (w(dir.z) * w((*rec).spread_x) * 2.0 + w(world.z)) as f32;
                if (*rec).speed_spread == 0.0 {
                    (*p).vx = dir.x * (*rec).speed;
                    (*p).vy = dir.y * (*rec).speed;
                    (*p).vz = dir.z * (*rec).speed;
                } else {
                    cnt(C_FRAND_RANGE);
                    let speed = frand_range_body(-(*rec).speed_spread, (*rec).speed_spread) + (*rec).speed;
                    (*p).vx = dir.x * speed;
                    (*p).vy = dir.y * speed;
                    (*p).vz = dir.z * speed;
                }
            }
            i += 1;
        }
    }

    let rft = reported_frametime;
    let mut p = pp((*live).next);
    let mut next = pp((*p).next);
    while p != live {
        if (*p).age >= (*p).lifetime {
            (*pp((*p).prev)).next = (*p).next;
            (*pp((*p).next)).prev = (*p).prev;
            (*p).next = (*free).next;
            (*pp((*free).next)).prev = to32(p);
            (*free).next = to32(p);
            (*p).prev = to32(free);
            (*p).flags &= !VIF_PARTICLE_ALIVE;
            (*em).num_live = (*em).num_live.wrapping_sub(1);
        } else {
            if vis & VIF_GRAVITY != 0 {
                (*p).vy = (w((*p).vy) - w(rft) * w(9.8f32)) as f32;
            }
            if vis & VIF_FORCE != 0 {
                if vis & VIF_FORCE_ATTRACT != 0 {
                    let mut ta = v3((*p).x - attract.x, (*p).y - attract.y, (*p).z - attract.z);
                    engine_misc_cb_vector3_normalize(&mut ta);
                    (*p).vx = (w((*p).vx) + w(ta.x) * w(force)) as f32;
                    (*p).vy = (w((*p).vy) + w(ta.y) * w(force)) as f32;
                    (*p).vz = (w((*p).vz) + w(ta.z) * w(force)) as f32;
                } else {
                    (*p).vx = (w((*p).vx) + w(force) * w((*rec).force_dir.x)) as f32;
                    (*p).vy = (w((*p).vy) + w(force) * w((*rec).force_dir.y)) as f32;
                    (*p).vz = (w((*p).vz) + w(force) * w((*rec).force_dir.z)) as f32;
                }
            }
            (*p).x = (w((*p).x) + w(rft) * w((*p).vx)) as f32;
            (*p).y = (w((*p).y) + w(rft) * w((*p).vy)) as f32;
            (*p).z = (w((*p).z) + w(rft) * w((*p).vz)) as f32;
            (*p).age += rft;
            (*p).age = float_min((*p).lifetime, (*p).age);
        }
        p = next;
        next = pp((*next).next);
    }
    (*em).time = elapsed;
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_draw_particles(em: *mut VfxInst21c, rec: *mut VfxDesc21c) {
    cnt(C_VIF_DRAW_PARTICLES);
    if (*em).flags & 1 == 0 {
        return;
    }
    let size = (*rec).size * 2.0;
    let mut ur = V3::default();
    engine_misc_cb_vector3_unrotated(&(*em).pos, &(*em).emit_orient, &mut ur);
    let fp = add((*em).emit_pos, ur);
    let fog = (engine_misc_cb_gr_point_fog_value(0xff, &fp) as f64 * (1.0 / 255.0)) as f32;
    let live = core::ptr::addr_of_mut!((*em).live);
    let mut p = pp((*live).next);
    while p != live {
        if (*p).flags & VIF_PARTICLE_ALIVE != 0 {
            let f = (*p).age / (*p).lifetime;
            let mut s = if f < (*rec).size_in {
                f / (*rec).size_in
            } else if f > (*rec).size_out {
                ((1.0 - w(f)) / (1.0 - w((*rec).size_out))) as f32
            } else {
                1.0
            };
            s *= size;
            let a = if f < (*rec).alpha_in {
                f / (*rec).alpha_in
            } else if f > (*rec).alpha_out {
                ((1.0 - w(f)) / (1.0 - w((*rec).alpha_out))) as f32
            } else {
                1.0
            };
            let mut pt = v3((*p).x, (*p).y, (*p).z);
            engine_misc_cb_gr_set_color(0xff, 0xff, 0xff, crate::glue::cvtt(w(a) * w((*rec).alpha) * w(fog) * 128.0) & 0xff);
            engine_misc_cb_gr_set_texture((*rec).bitmap, -1);
            engine_misc_cb_gr_bitmap_3d(&mut pt, 0.0, s, ((*rec).vis_flags & VIF_ADDITIVE != 0) as i32);
        }
        p = pp((*p).next);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_instantiate_level(desc: *mut VfxDesc21c, level: bool) -> *mut VfxInst21c {
    cnt(C_VIF_INSTANTIATE_LEVEL);
    let r = vif_record_list;
    if r.is_null() {
        return core::ptr::null_mut();
    }
    (*r).flags = 0;
    let cnt_ = (*desc).count as i32;
    if level {
        printf!(b"VIF INSTANTIATE : LEVEL\n\0".as_ptr() as *const c_char);
        (*r).flags |= 0x20;
        (*r).first = -1;
        (*r).particles = to32(engine_misc_cb_operator_new(cnt_ as usize * size_of::<VifParticle>()));
        if (*r).particles == 0 {
            return core::ptr::null_mut();
        }
        vif_data_top += cnt_ * size_of::<VifParticle>() as i32;
    } else {
        printf!(b"VIF INSTANTIATE : STATIC\n\0".as_ptr() as *const c_char);
        if cnt_ + vif_particle_used > VIF_MAX_PARTICLES as i32 {
            printf!(b"COMPACTING VIF PARTICLES\n\0".as_ptr() as *const c_char);
            cnt(C_VIF_COMPACT_PARTICLES);
            compact();
            printf!(b"DONE COMPACTING\n\0".as_ptr() as *const c_char);
        }
        let total = cnt_ + vif_particle_used;
        let used = vif_particle_used;
        if total > VIF_MAX_PARTICLES as i32 {
            printf!(
                b"Skipping vif particle instantiation due to lack of static particles (needed : %d   available : %d)!\n\0".as_ptr() as *const c_char,
                cnt_,
                VIF_MAX_PARTICLES as i32 - used,
            );
            return core::ptr::null_mut();
        }
        (*r).first = used;
        vif_particle_used = total;
        (*r).particles = to32(vif_particle_top.offset(used as isize));
    }
    (*r).flags |= 1;
    let live = core::ptr::addr_of_mut!((*r).live);
    let free = core::ptr::addr_of_mut!((*r).free);
    (*live).next = to32(live);
    (*live).prev = to32(live);
    (*free).next = to32(free);
    (*free).prev = to32(free);
    (*r).count = (*desc).count;
    (*r).spawn_timer = 0.0;
    (*r).emit_pos = V3::default(); // vector3_zero
    engine_misc_cb_matrix_make_identity(&mut (*r).emit_orient);
    (*r).num_live = 0;
    (*r).interval = 0.0;
    (*r).time = 0.0;
    let parts = pp((*r).particles);
    let mut i = 0;
    while i < (*r).count as i32 {
        let last = pp((*free).prev);
        let pi = parts.offset(i as isize);
        (*free).prev = to32(pi);
        (*pi).prev = to32(last);
        (*pi).next = to32(free);
        (*last).next = to32(pi);
        i += 1;
    }
    if vif_record_list == r {
        if (*r).next != to32(r) {
            vif_record_list = p32::<VfxInst21c>((*r).next);
        } else {
            (*r).next = 0;
            (*r).prev = 0;
            vif_record_list = core::ptr::null_mut();
            return r;
        }
    }
    let prev = p32::<VfxInst21c>((*r).prev);
    let next = p32::<VfxInst21c>((*r).next);
    (*r).next = 0;
    (*prev).next = to32(next);
    (*next).prev = to32(prev);
    (*r).prev = 0;
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_record_release(em: *mut VfxInst21c, desc: *mut VfxDesc21c) {
    cnt(C_VIF_RECORD_RELEASE);
    if (*em).flags & 0x20 != 0 {
        vif_data_top -= (*desc).count as i32 * size_of::<VifParticle>() as i32;
    }
    let live = core::ptr::addr_of_mut!((*em).live);
    let free = core::ptr::addr_of_mut!((*em).free);
    let mut p = pp((*live).next);
    while p != live {
        (*p).flags = 0;
        p = pp((*p).next);
    }
    let mut p = pp((*free).next);
    while p != free {
        (*p).flags = 0;
        p = pp((*p).next);
    }
    (*live).next = to32(live);
    (*live).prev = to32(live);
    (*free).next = to32(free);
    (*free).prev = to32(free);
    (*em).particles = 0;
    (*em).flags = 0;
    let index = ((em as isize - records() as isize) / size_of::<VfxInst21c>() as isize) as i32;
    if index < 0 || index >= VIF_NUM_RECORDS as i32 {
        return;
    }
    ring_append(em);
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_record_get_bounds(rec: *mut VfxDesc21c, centre: *mut V3, radius: *mut f32) {
    cnt(C_VIF_RECORD_GET_BOUNDS);
    let mut r = (*rec).spread_x * 2.0;
    if (*rec).vis_flags & VIF_SPAWN_BOX != 0 {
        let d = (*rec).spread_y * 2.0;
        r = crate::glue::sqrt_f64(w(d) * w(d) * 0.25 + w(r) * w(r) * 0.25) as f32;
    }
    *radius = r;
    *centre = (*rec).pos;
    if (*rec).vis_flags & VIF_SPAWN_PATH != 0 {
        let mut c = V3::default();
        engine_misc_cb_vector3_zero(&mut c);
        let n = (*rec).path.count as u32;
        let pts = (*rec).path.points.as_ptr();
        let mut i = 0u32;
        while i < n {
            c = add(c, *pts.add(i as usize));
            i += 1;
        }
        let s = 1.0f32 / (*rec).path.count as i32 as f32;
        c = scale(c, s);
        let mut farthest = 0.0f32;
        let mut i = 0u32;
        while i < n {
            let l = len(sub(*pts.add(i as usize), c));
            farthest = float_max(farthest, l);
            i += 1;
        }
        *centre = c;
        *radius += farthest;
    }
}

/// reloc_ptr, 64-bit build: a 4-byte PTR32 slot; 0 stays, 0xffffffff becomes the base, else the base is added.
#[inline(always)]
pub(crate) unsafe fn reloc(p: *mut u32, base: *mut u8) {
    if *p == 0 {
        return;
    }
    if *p == 0xffff_ffff {
        *p = base as usize as u32;
    } else {
        *p = (*p).wrapping_add(base as usize as u32);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_reloc_ptr(p: *mut u32, base: *mut u8) {
    cnt(C_RELOC_PTR);
    reloc(p, base);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_desc_relocate(d: *mut VfxDesc21c, base: *mut u8) {
    cnt(C_VIF_DESC_RELOCATE);
    cnt(C_RELOC_PTR);
    reloc(core::ptr::addr_of_mut!((*d).name), base);
    cnt(C_RELOC_PTR);
    reloc(core::ptr::addr_of_mut!((*d).parent), base);
    cnt(C_RELOC_PTR);
    reloc(core::ptr::addr_of_mut!((*d).bitmap_name), base);
    (*d).bitmap = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_vif_desc_load_bitmap(d: *mut VfxDesc21c, flag: i32) {
    cnt(C_VIF_DESC_LOAD_BITMAP);
    (*d).bitmap = engine_misc_cb_bm_load(p32::<u8>((*d).bitmap_name), -1, flag);
    if (*d).bitmap == 0 {
        (*d).bitmap = engine_misc_cb_bm_load(p32::<u8>((*d).bitmap_name), -1, -1);
    }
}
