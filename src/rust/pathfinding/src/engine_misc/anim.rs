//! anim_track (vsdk/unnamed_anim_track_0x550660.cpp): the key tracks of skeletons, cutscene cameras and vfx meshes.
//! The track and its keys are the C++'s (loaded files: PTR32 pointer fields); the cquat maths is the quaternion unit's
//! (through shims).
use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnimPosKey {
    pub time: i32,
    pub pos: V3,
    pub in_: V3,
    pub out: V3,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnimRotKey {
    pub time: i32,
    pub q: Cquat,
    pub tangent: [i8; 3],
    pub ease_in: i8,
    pub ease_out: i8,
    pub _pad: [u8; 3],
}
#[repr(C)]
pub struct AnimTrack {
    pub num_pos_keys: u16,
    pub num_rot_keys: u16,
    pub num_scale_keys: u16,
    pub _unk06: u16,
    pub pos_keys: u32,
    pub rot_keys: u32,
    pub scale_keys: u32,
    pub pos_aux_a: u32,
    pub pos_aux_b: u32,
    pub rot_aux_a: u32,
    pub rot_aux_b: u32,
    pub scale_aux_a: u32,
    pub scale_aux_b: u32,
}
const _: () = assert!(size_of::<AnimPosKey>() == 0x28 && size_of::<AnimRotKey>() == 0x14 && size_of::<AnimTrack>() == 0x2c);
const _: () = assert!(offset_of!(AnimRotKey, tangent) == 0xc && offset_of!(AnimTrack, scale_aux_b) == 0x28);

// The inline accessors (vsdk/ca/skeleton.h).
#[inline(always)]
unsafe fn pk(t: *const AnimTrack, i: i32) -> *mut AnimPosKey {
    p32::<AnimPosKey>((*t).pos_keys).offset(i as isize)
}
#[inline(always)]
unsafe fn sk(t: *const AnimTrack, i: i32) -> *mut AnimPosKey {
    p32::<AnimPosKey>((*t).scale_keys).offset(i as isize)
}
#[inline(always)]
unsafe fn rk(t: *const AnimTrack, i: i32) -> *mut AnimRotKey {
    p32::<AnimRotKey>((*t).rot_keys).offset(i as isize)
}
#[inline(always)]
unsafe fn aux<T>(field: u32, i: i32) -> *mut T {
    p32::<T>(field).offset(i as isize)
}
/// signed char * (1.0f / 127.0f): the constant folded in double (1/127), the product rounded to float.
#[inline(always)]
fn by127(c: i8) -> f32 {
    (c as f64 * (1.0 / 127.0)) as f32
}
#[inline(always)]
unsafe fn rot_time(t: *const AnimTrack, i: i32) -> i32 {
    (*rk(t, i)).time
}
#[inline(always)]
unsafe fn rot_quat(t: *const AnimTrack, i: i32) -> *mut Cquat {
    core::ptr::addr_of_mut!((*rk(t, i)).q)
}
/// (short) of a double as clang lowers it here: cvttpd2dq (int indefinite when out of range), packssdw (saturating).
#[inline(always)]
fn sat16(x: f64) -> i16 {
    let i = crate::glue::cvtt(x);
    i.clamp(-32768, 32767) as i16
}
#[inline(always)]
fn cq_neg(q: Cquat) -> Cquat {
    Cquat { x: q.x.wrapping_neg(), y: q.y.wrapping_neg(), z: q.z.wrapping_neg(), w: q.w.wrapping_neg() }
}
/// quaternion::unpack_short4: each short times (1.0f / 16383.0f) folded in double, rounded to float.
#[inline(always)]
fn unpack(q: Cquat) -> Quat {
    let k = 1.0 / 16383.0;
    Quat { x: (q.x as f64 * k) as f32, y: (q.y as f64 * k) as f32, z: (q.z as f64 * k) as f32, w: (q.w as f64 * k) as f32 }
}

#[inline(always)]
unsafe fn calc_pos_controls(t: *mut AnimTrack, key: i32) {
    let k = pk(t, key);
    *aux::<V3>((*t).pos_aux_b, key) = add((*k).out, (*k).pos);
    *aux::<V3>((*t).pos_aux_a, key) = add((*k).pos, (*k).in_);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_calc_pos_controls(t: *mut AnimTrack, key: i32) {
    cnt(C_CALC_POS_CONTROLS);
    calc_pos_controls(t, key);
}
#[inline(always)]
unsafe fn calc_scale_controls(t: *mut AnimTrack, key: i32) {
    let k = sk(t, key);
    *aux::<V3>((*t).scale_aux_b, key) = add((*k).out, (*k).pos);
    *aux::<V3>((*t).scale_aux_a, key) = add((*k).pos, (*k).in_);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_calc_scale_controls(t: *mut AnimTrack, key: i32) {
    cnt(C_CALC_SCALE_CONTROLS);
    calc_scale_controls(t, key);
}
#[inline(always)]
unsafe fn get_rot_time_range(t: *const AnimTrack, first: *mut i32, last: *mut i32) {
    let k = p32::<AnimRotKey>((*t).rot_keys);
    *first = (*k).time;
    *last = (*k.offset((*t).num_rot_keys as isize - 1)).time;
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_get_rot_time_range(t: *mut AnimTrack, first: *mut i32, last: *mut i32) {
    cnt(C_GET_ROT_TIME_RANGE);
    get_rot_time_range(t, first, last);
}

unsafe fn calc_rot_tangents(t: *mut AnimTrack, key: i32, lp: bool) {
    let n = (*t).num_rot_keys as i32;
    let mut log_prev = Cquat::default();
    let mut log_next = Cquat::default();
    if key >= 0 {
        let mut prev_q = if key == 0 {
            if lp {
                *rot_quat(t, n - 1)
            } else {
                *rot_quat(t, 0)
            }
        } else {
            *rot_quat(t, key - 1)
        };
        if engine_misc_cb_cquat_dot(&prev_q, rot_quat(t, key)) < 0.0 {
            prev_q = cq_neg(prev_q);
        }
        engine_misc_cb_cquat_log_of_delta(&prev_q, rot_quat(t, key), &mut log_prev);
    }
    let ni = if key == n - 1 {
        if lp {
            0
        } else {
            key
        }
    } else {
        key + 1
    };
    let mut next_q = *rot_quat(t, ni);
    if engine_misc_cb_cquat_dot(&next_q, rot_quat(t, key)) < 0.0 {
        next_q = cq_neg(next_q);
    }
    engine_misc_cb_cquat_log_of_delta(rot_quat(t, key), &next_q, &mut log_next);

    let rkey = rk(t, key);
    let c = 1.0f32 - by127((*rkey).tangent[1]);
    let half: f32;
    let mut adj_in: f32;
    let mut adj_out: f32;
    if key == 0 {
        let (mut first, mut last) = (0, 0);
        cnt(C_GET_ROT_TIME_RANGE);
        get_rot_time_range(t, &mut first, &mut last);
        let gap = last.wrapping_sub(first).wrapping_sub(rot_time(t, n - 1)).wrapping_add(rot_time(t, key)) as f32;
        half = ((w(rot_time(t, 1) as f32) + w(gap) - w(rot_time(t, key) as f32)) * 0.5) as f32;
        adj_in = gap / half;
        adj_out = rot_time(t, 1).wrapping_sub(rot_time(t, key)) as f32 / half;
    } else if key == n - 1 {
        let (mut first, mut last) = (0, 0);
        cnt(C_GET_ROT_TIME_RANGE);
        get_rot_time_range(t, &mut first, &mut last);
        let gap = last.wrapping_sub(first).wrapping_sub(rot_time(t, n - 1)).wrapping_add(rot_time(t, 0)) as f32;
        half = ((w(rot_time(t, n - 1) as f32) + w(gap) - w(rot_time(t, n - 2) as f32)) * 0.5) as f32;
        adj_in = gap / half;
        adj_out = rot_time(t, n - 1).wrapping_sub(rot_time(t, n - 2)) as f32 / half;
    } else {
        half = rot_time(t, key + 1).wrapping_sub(rot_time(t, key - 1)) as f32 * 0.5;
        adj_in = rot_time(t, key).wrapping_sub(rot_time(t, key - 1)) as f32 / half;
        adj_out = rot_time(t, key + 1).wrapping_sub(rot_time(t, key)) as f32 / half;
    }
    let ac = crate::glue::fabsf(by127((*rkey).tangent[1]));
    adj_in = (w(ac) + w(adj_in) - w(ac) * w(adj_in)) as f32;
    adj_out = (w(ac) + w(adj_out) - w(ac) * w(adj_out)) as f32;
    let tt = ((1.0 - w(by127((*rkey).tangent[0]))) * 0.5) as f32;
    let b1 = 1.0f32 - by127((*rkey).tangent[2]);
    let b2 = 2.0f32 - b1;
    let tc = tt * c;
    let t2c = ((2.0 - w(c)) * w(tt)) as f32;
    let k1 = (1.0 - w(tc) * w(b2) * w(adj_in)) as f32;
    let k2 = (-(w(t2c) * w(b1) * w(adj_in))) as f32;
    let k3 = (w(t2c) * w(b2) * w(adj_out)) as f32;
    let k4 = (w(b1) * w(tc) * w(adj_out) - 1.0) as f32;
    let ta = |p: i16, q: i16| sat16((p as f64 * w(k3) + q as f64 * w(k4)) * 0.5);
    let tb = |p: i16, q: i16| sat16((p as f64 * w(k1) + q as f64 * w(k2)) * 0.5);
    let tan_a = Cquat { x: ta(log_prev.x, log_next.x), y: ta(log_prev.y, log_next.y), z: ta(log_prev.z, log_next.z), w: ta(log_prev.w, log_next.w) };
    let tan_b = Cquat { x: tb(log_prev.x, log_next.x), y: tb(log_prev.y, log_next.y), z: tb(log_prev.z, log_next.z), w: tb(log_prev.w, log_next.w) };
    let mut exp_a = Cquat::default();
    let mut exp_b = Cquat::default();
    engine_misc_cb_cquat_exp(&tan_a, &mut exp_a);
    engine_misc_cb_cquat_exp(&tan_b, &mut exp_b);
    let mut r = Cquat::default();
    engine_misc_cb_cquat_multiply(rot_quat(t, key), &exp_a, &mut r);
    *aux::<Cquat>((*t).rot_aux_a, key) = r;
    engine_misc_cb_cquat_multiply(rot_quat(t, key), &exp_b, &mut r);
    *aux::<Cquat>((*t).rot_aux_b, key) = r;
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_calc_rot_tangents(t: *mut AnimTrack, key: i32, lp: bool) {
    cnt(C_CALC_ROT_TANGENTS);
    calc_rot_tangents(t, key, lp);
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_init_tangents(t: *mut AnimTrack, lp: bool) {
    cnt(C_INIT_TANGENTS);
    let np = (*t).num_pos_keys as i32;
    for i in 0..np {
        cnt(C_CALC_POS_CONTROLS);
        calc_pos_controls(t, i);
    }
    for i in 0..np {
        (*pk(t, i)).out = *aux::<V3>((*t).pos_aux_b, i);
        (*pk(t, i)).in_ = *aux::<V3>((*t).pos_aux_a, i);
    }
    for i in 0..(*t).num_rot_keys as i32 {
        cnt(C_CALC_ROT_TANGENTS);
        calc_rot_tangents(t, i, lp);
    }
    let ns = (*t).num_scale_keys as i32;
    for i in 0..ns {
        cnt(C_CALC_SCALE_CONTROLS);
        calc_scale_controls(t, i);
    }
    for i in 0..ns {
        (*sk(t, i)).out = *aux::<V3>((*t).scale_aux_b, i);
        (*sk(t, i)).in_ = *aux::<V3>((*t).scale_aux_a, i);
    }
}

/// The cubic Bezier of k0 -> k1: every vector3 operator rounds its components, so the whole sum is float arithmetic.
#[inline(always)]
unsafe fn eval_bezier(v0: V3, o0: V3, i1: V3, v1: V3, k0: i32, t: f32) -> V3 {
    let _ = k0;
    let u = 1.0f32 - t;
    let a = scale(scale(scale(v0, u), u), u);
    let b = scale(scale(scale(scale(o0, 3.0), t), u), u);
    let c = scale(scale(scale(scale(i1, 3.0), t), t), u);
    let d = scale(scale(scale(v1, t), t), t);
    add(add(add(a, b), c), d)
}
#[inline(always)]
unsafe fn eval_pos_bezier(t: *const AnimTrack, out: *mut V3, k0: i32, k1: i32, f: f32) {
    if k0 < 0 {
        *out = (*pk(t, k1)).pos;
        return;
    }
    *out = eval_bezier((*pk(t, k0)).pos, (*pk(t, k0)).out, (*pk(t, k1)).in_, (*pk(t, k1)).pos, k0, f);
}
#[inline(always)]
unsafe fn eval_scale_bezier(t: *const AnimTrack, out: *mut V3, k0: i32, k1: i32, f: f32) {
    if k0 < 0 {
        *out = (*sk(t, k1)).pos;
        return;
    }
    *out = eval_bezier((*sk(t, k0)).pos, (*sk(t, k0)).out, (*sk(t, k1)).in_, (*sk(t, k1)).pos, k0, f);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_eval_scale_bezier(t: *mut AnimTrack, out: *mut V3, k0: i32, k1: i32, f: f32) {
    cnt(C_EVAL_SCALE_BEZIER);
    eval_scale_bezier(t, out, k0, k1, f);
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_get_position(t: *mut AnimTrack, time: i32, out: *mut V3) {
    cnt(C_GET_POSITION);
    let n = (*t).num_pos_keys as i32;
    if n == 0 {
        *out = v3(0.0, 0.0, 0.0);
        return;
    }
    if time <= (*pk(t, 0)).time {
        *out = (*pk(t, 0)).pos;
        return;
    }
    if time >= (*pk(t, n - 1)).time {
        *out = (*pk(t, n - 1)).pos;
        return;
    }
    let mut i = 0;
    while i < n && (*pk(t, i)).time <= time {
        i += 1;
    }
    let t0 = (*pk(t, i - 1)).time;
    let f = (w(time.wrapping_sub(t0) as f32) / (*pk(t, i)).time.wrapping_sub(t0) as f64) as f32;
    cnt(C_EVAL_POS_BEZIER);
    eval_pos_bezier(t, out, i - 1, i, f);
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_get_scale(t: *mut AnimTrack, time: i32, out: *mut V3) {
    cnt(C_GET_SCALE);
    let n = (*t).num_scale_keys as i32;
    if n == 0 {
        *out = v3(0.0, 0.0, 0.0);
        return;
    }
    if time <= (*sk(t, 0)).time {
        *out = (*sk(t, 0)).pos;
        return;
    }
    if time >= (*sk(t, n - 1)).time {
        *out = (*sk(t, n - 1)).pos;
        return;
    }
    let mut i = 0;
    while i < n && (*sk(t, i)).time <= time {
        i += 1;
    }
    let t0 = (*sk(t, i - 1)).time;
    let f = time.wrapping_sub(t0) as f32 / (*sk(t, i)).time.wrapping_sub(t0) as f32;
    cnt(C_EVAL_SCALE_BEZIER);
    eval_scale_bezier(t, out, i - 1, i, f);
}

pub(crate) fn tcb_ease(t: f32, mut ease_from: f32, mut ease_to: f32) -> f32 {
    if t == 0.0 || t == 1.0 {
        return t;
    }
    let s = ease_from + ease_to;
    if s == 0.0 {
        return t;
    }
    if s > 1.0 {
        ease_from /= s;
        ease_to /= s;
    }
    let k = (1.0 / (2.0 - w(ease_from) - w(ease_to))) as f32;
    if t < ease_from {
        return (w(k) / w(ease_from) * w(t) * w(t)) as f32;
    }
    if 1.0 - w(ease_to) > w(t) {
        return (w(k) * (w(t) + w(t) - w(ease_from))) as f32;
    }
    let u = 1.0f32 - t;
    (1.0 - w(k) / w(ease_to) * w(u) * w(u)) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_tcb_ease(t: f32, ease_from: f32, ease_to: f32) -> f32 {
    cnt(C_TCB_EASE);
    tcb_ease(t, ease_from, ease_to)
}

unsafe fn interp_rotation(t: *const AnimTrack, out: *mut Quat, k0: i32, k1: i32, mut f: f32, squad: bool) {
    if k0 < 0 {
        *out = unpack(*rot_quat(t, k1));
        return;
    }
    if k0 != k1 {
        cnt(C_TCB_EASE);
        f = tcb_ease(f, by127((*rk(t, k0)).ease_out), by127((*rk(t, k1)).ease_in));
    }
    if squad {
        engine_misc_cb_cquat_squad(out, rot_quat(t, k0), aux::<Cquat>((*t).rot_aux_a, k0), aux::<Cquat>((*t).rot_aux_b, k1), rot_quat(t, k1), f);
        return;
    }
    let mut q = Cquat::default();
    engine_misc_cb_cquat_slerp(&mut q, rot_quat(t, k0), rot_quat(t, k1), f);
    *out = unpack(q);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_get_rotation(t: *mut AnimTrack, time: i32, squad: bool, out: *mut Quat) {
    cnt(C_GET_ROTATION);
    let n = (*t).num_rot_keys as i32;
    if n == 0 {
        *out = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        return;
    }
    let i;
    let f: f32;
    if time <= (*rk(t, 0)).time {
        i = 1;
        f = 0.0;
    } else if time >= (*rk(t, n - 1)).time {
        i = n - 1;
        f = 1.0;
    } else {
        let mut j = 0;
        while j < n && (*rk(t, j)).time <= time {
            j += 1;
        }
        i = j;
        let t0 = (*rk(t, i - 1)).time;
        f = time.wrapping_sub(t0) as f32 / (*rk(t, i)).time.wrapping_sub(t0) as f32;
    }
    let mut q = Quat::default();
    cnt(C_INTERP_ROTATION);
    interp_rotation(t, &mut q, i - 1, i, f, squad);
    *out = q;
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_track_relocate(t: *mut AnimTrack, base: *mut u8) {
    cnt(C_TRACK_RELOCATE);
    let b = base as usize as u32;
    let slots = [
        core::ptr::addr_of_mut!((*t).pos_keys),
        core::ptr::addr_of_mut!((*t).rot_keys),
        core::ptr::addr_of_mut!((*t).scale_keys),
        core::ptr::addr_of_mut!((*t).pos_aux_a),
        core::ptr::addr_of_mut!((*t).pos_aux_b),
        core::ptr::addr_of_mut!((*t).rot_aux_a),
        core::ptr::addr_of_mut!((*t).rot_aux_b),
        core::ptr::addr_of_mut!((*t).scale_aux_a),
        core::ptr::addr_of_mut!((*t).scale_aux_b),
    ];
    for s in slots {
        if *s != 0 {
            *s = (*s).wrapping_add(b);
        }
    }
}
