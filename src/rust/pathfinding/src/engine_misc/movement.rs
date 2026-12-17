//! The debug camera's slew controller (vsdk/unnamed_movement_0x531d20.cpp). cmd_movement_vel_change stays C++ (it
//! calls process_command, which can longjmp).
use super::*;

extern "C" {
    static mut Allow_movement_vel_change: bool;
    static mut movement_rot_tau: f32;
    static mut movement_max_vel: V3;
    static mut movement_max_rotvel: V3;
    static mut movement_rotvel: V3;
    static mut movement_turn_rate: V3;
    static mut movement_velocity: V3;
    static mut movement_turn_target: V3;
    static mut movement_tau: f32;
    static mut movement_inited: bool;
}

const KEY_LCONTROL: i32 = 0x1d;
const KEY_RCONTROL: i32 = 0x9d;
const KEY_LSHIFT: i32 = 0x2a;
const KEY_RSHIFT: i32 = 0x36;

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_movement_init(max_vel: f32, max_rotvel: f32, a3: f32, a4: f32) {
    cnt(C_MOVEMENT_INIT);
    movement_max_vel = v3(max_vel, max_vel, max_vel);
    movement_max_rotvel = v3(max_rotvel, max_rotvel, max_rotvel);
    engine_misc_cb_vector3_zero(core::ptr::addr_of_mut!(movement_rotvel));
    engine_misc_cb_vector3_zero(core::ptr::addr_of_mut!(movement_velocity));
    engine_misc_cb_vector3_zero(core::ptr::addr_of_mut!(movement_turn_rate));
    engine_misc_cb_vector3_zero(core::ptr::addr_of_mut!(movement_turn_target));
    movement_tau = a3;
    movement_rot_tau = a4;
    movement_inited = true;
}

#[inline(always)]
pub(crate) unsafe fn smooth(tau: f32, target: f32, current: f32, dt: f32, out_current: *mut f32, out_delta: *mut f32) {
    if tau < 0.0001 {
        if !out_delta.is_null() {
            *out_delta = target * dt;
        }
        if !out_current.is_null() {
            *out_current = target;
        }
        return;
    }
    let diff = current - target;
    let e = exp(-(w(dt) / w(tau))) as f32;
    if !out_delta.is_null() {
        *out_delta = ((1.0 - w(e)) * w(diff) * w(tau) + w(target) * w(dt)) as f32;
    }
    if !out_current.is_null() {
        *out_current = (w(e) * w(diff) + w(target)) as f32;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_smooth_approach_exp(tau: f32, target: f32, current: f32, dt: f32, out_current: *mut f32, out_delta: *mut f32) {
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(tau, target, current, dt, out_current, out_delta);
}

#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_movement_read_controls(pos: *mut V3, orient: *mut Matrix, dt: f32) {
    cnt(C_MOVEMENT_READ_CONTROLS);
    if engine_misc_cb_text_box_focused() != 0 {
        return;
    }
    let mut max_vel = movement_max_vel;
    let mut max_rotvel = movement_max_rotvel;
    if Allow_movement_vel_change {
        let a = engine_misc_cb_key_is_down(KEY_RSHIFT);
        let b = engine_misc_cb_key_is_down(KEY_LSHIFT);
        if (a | b) != 0 {
            max_vel = scale(max_vel, 5.0);
            max_rotvel = scale(max_rotvel, 5.0);
        }
        let a = engine_misc_cb_key_is_down(KEY_RCONTROL);
        let b = engine_misc_cb_key_is_down(KEY_LCONTROL);
        if (a | b) != 0 {
            max_vel = scale(max_vel, 0.1);
            max_rotvel = scale(max_rotvel, 0.25);
        }
    }
    let kd = |a: i32, b: i32| {
        let x = engine_misc_cb_key_down_time(a);
        let y = engine_misc_cb_key_down_time(b);
        x - y
    };
    let d = kd(0x51, 0x4f);
    let vx = d * max_vel.x;
    let d = kd(0x4e, 0x9c);
    let vy = d * max_vel.y;
    let d = kd(0x1e, 0x2c);
    let vz = d * max_vel.z;
    let o = *orient;
    let mut mv = scale(o.rvec, vx);
    mv = add(mv, scale(o.uvec, vy));
    mv = add(mv, scale(o.fvec, vz));
    movement_velocity = mv;
    let mut delta = V3::default();
    let rv = core::ptr::addr_of_mut!(movement_rotvel);
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(movement_tau, movement_velocity.x, (*rv).x, dt, &mut (*rv).x, &mut delta.x);
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(movement_tau, movement_velocity.y, (*rv).y, dt, &mut (*rv).y, &mut delta.y);
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(movement_tau, movement_velocity.z, (*rv).z, dt, &mut (*rv).z, &mut delta.z);
    *pos = add(*pos, delta);

    let t = kd(0x48, 0x50);
    movement_turn_target.x = t * max_rotvel.x;
    let t = kd(0x4d, 0x4b);
    movement_turn_target.y = t * max_rotvel.y;
    let t = kd(0x47, 0x49);
    movement_turn_target.z = (w(t) * w(max_rotvel.z) * 0.75) as f32;
    let tr = core::ptr::addr_of_mut!(movement_turn_rate);
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(movement_rot_tau, movement_turn_target.x, (*tr).x, dt, &mut (*tr).x, core::ptr::null_mut());
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(movement_rot_tau, movement_turn_target.y, (*tr).y, dt, &mut (*tr).y, core::ptr::null_mut());
    cnt(C_SMOOTH_APPROACH_EXP);
    smooth(movement_rot_tau, movement_turn_target.z, (*tr).z, dt, &mut (*tr).z, core::ptr::null_mut());
    let mut rot = Matrix::default();
    engine_misc_cb_matrix_from_angles(&mut rot, (*tr).x * dt, (*tr).z * dt, (*tr).y * dt);
    let cur = *orient;
    engine_misc_cb_matrix_mul(&cur, &rot, orient);
    engine_misc_cb_matrix_orthogonalize(orient);
}
