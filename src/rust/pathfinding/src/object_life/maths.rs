//! The arithmetic of the module that needs no C++ data: the two quaternion-from-matrix constructors of
//! vsdk/unnamed_quaternion_0x5225b0.cpp (without the final normalize of the pointer form) and the small float
//! functions. As the 64-bit build compiles them: each full expression in double, rounded at the store; `trace` and
//! `s` are float locals (rounded where the original's x87 kept them unrounded: the last-bit class the owner keeps).

/// matrix as nine floats: rvec 0-2, uvec 3-5, fvec 6-8.
pub type M = [f32; 9];
/// quaternion: x, y, z, w.
pub type Q = [f32; 4];

const RX: usize = 0;
const RY: usize = 1;
const RZ: usize = 2;
const UX: usize = 3;
const UY: usize = 4;
const UZ: usize = 5;
const FX: usize = 6;
const FY: usize = 7;
const FZ: usize = 8;

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn sqrtf_of(x: f64) -> f32 {
    crate::glue::sqrt_f64(x) as f32
}

/// The trace branch, shared: returns (x, y, z, w).
#[inline(always)]
fn from_trace(m: &M, trace: f32) -> Q {
    let mut s = sqrtf_of(w(trace) + 1.0);
    let qw = (w(s) * 0.5) as f32;
    s = (0.5 / w(s)) as f32;
    let x = ((w(m[FY]) - w(m[UZ])) * w(s)) as f32;
    let y = ((w(m[RZ]) - w(m[FX])) * w(s)) as f32;
    let z = ((w(m[UX]) - w(m[RY])) * w(s)) as f32;
    [x, y, z, qw]
}

/// The result of a constructor: the quaternion and whether every component was written (the reference form
/// leaves `out` as it was when the switch falls through, which it cannot: i is 0, 1 or 2).
/// quaternion::quaternion(const matrix &) 0x522610.
pub fn quat_from_matrix_ref(m: &M, old: Q) -> Q {
    let trace = (w(m[RX]) + (w(m[UY]) + w(m[FZ]))) as f32;
    if trace >= 0.0 {
        return from_trace(m, trace);
    }
    let mut i = 0usize;
    if m[UY] > m[RX] {
        i = 1;
    }
    // (&m.rvec.x)[i * 4]: the diagonal element i
    if m[FZ] > m[i * 4] {
        i = 2;
    }
    let mut q = old;
    match i {
        0 => {
            let mut s = sqrtf_of(w(m[RX]) - (w(m[UY]) + w(m[FZ])) + 1.0);
            q[0] = (w(s) * 0.5) as f32;
            s = (0.5 / w(s)) as f32;
            q[1] = ((w(m[UX]) + w(m[RY])) * w(s)) as f32;
            q[2] = ((w(m[FX]) + w(m[RZ])) * w(s)) as f32;
            q[3] = ((w(m[FY]) - w(m[UZ])) * w(s)) as f32;
        }
        1 => {
            let mut s = sqrtf_of(w(m[UY]) - (w(m[RX]) + w(m[FZ])) + 1.0);
            q[1] = (w(s) * 0.5) as f32;
            s = (0.5 / w(s)) as f32;
            q[2] = ((w(m[FY]) + w(m[UZ])) * w(s)) as f32;
            q[0] = ((w(m[UX]) + w(m[RY])) * w(s)) as f32;
            q[3] = ((w(m[RZ]) - w(m[FX])) * w(s)) as f32;
        }
        _ => {
            let mut s = sqrtf_of(w(m[FZ]) - (w(m[UY]) + w(m[RX])) + 1.0);
            q[2] = (w(s) * 0.5) as f32;
            s = (0.5 / w(s)) as f32;
            q[0] = ((w(m[FX]) + w(m[RZ])) * w(s)) as f32;
            q[1] = ((w(m[FY]) + w(m[UZ])) * w(s)) as f32;
            q[3] = ((w(m[UX]) - w(m[RY])) * w(s)) as f32;
        }
    }
    q
}

/// quaternion::quaternion(const matrix *) 0x522790, before its normalize (every path normalizes). The
/// largest-diagonal test compares fvec.z with uvec.y, and case 2 reads rvec.y where rvec.x belongs (game bug).
pub fn quat_from_matrix_ptr_raw(m: &M, old: Q) -> Q {
    let trace = (w(m[RX]) + (w(m[UY]) + w(m[FZ]))) as f32;
    if trace >= 0.0 {
        return from_trace(m, trace);
    }
    let mut i = 0usize;
    if m[UY] > m[RX] {
        i = 1;
        if m[FZ] > m[UY] {
            i = 2;
        }
    } else if m[FZ] > m[UY] {
        i = 2;
    }
    let mut q = old;
    match i {
        0 => {
            let mut s = sqrtf_of(w(m[RX]) - (w(m[UY]) + w(m[FZ])) + 1.0);
            q[0] = (w(s) * 0.5) as f32;
            s = (0.5 / w(s)) as f32;
            q[1] = ((w(m[UX]) + w(m[RY])) * w(s)) as f32;
            q[2] = ((w(m[FX]) + w(m[RZ])) * w(s)) as f32;
            q[3] = ((w(m[FY]) - w(m[UZ])) * w(s)) as f32;
        }
        1 => {
            let mut s = sqrtf_of(w(m[UY]) - (w(m[RX]) + w(m[FZ])) + 1.0);
            q[1] = (w(s) * 0.5) as f32;
            s = (0.5 / w(s)) as f32;
            q[2] = ((w(m[FY]) + w(m[UZ])) * w(s)) as f32;
            q[0] = ((w(m[UX]) + w(m[RY])) * w(s)) as f32;
            q[3] = ((w(m[RZ]) - w(m[FX])) * w(s)) as f32;
        }
        _ => {
            let mut s = sqrtf_of(w(m[FZ]) - (w(m[RY]) + w(m[UY])) + 1.0);
            q[2] = (w(s) * 0.5) as f32;
            s = (0.5 / w(s)) as f32;
            q[0] = ((w(m[FX]) + w(m[RZ])) * w(s)) as f32;
            q[1] = ((w(m[FY]) + w(m[UZ])) * w(s)) as f32;
            q[3] = ((w(m[UX]) - w(m[RY])) * w(s)) as f32;
        }
    }
    q
}

/// operator*(float, const vector3 &) 0x468a90: each component one float product.
pub fn scale(s: f32, v: [f32; 3]) -> [f32; 3] {
    [s * v[0], s * v[1], s * v[2]]
}

/// The start time that makes a move's three triggers count as fired now, when the move has just started at `start`: the
/// latest trigger lies 0.1 s in the past (RUST_FIX G70, summon_stash_for_cutscene).
pub fn start_with_triggers_fired(start: f32, times: [f32; 3]) -> f32 {
    let last = times.iter().fold(0.0f64, |a, &t| if t as f64 > a { t as f64 } else { a });
    (start as f64 - (last + 0.1)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_triggers_fired() {
        // move_trigger_time_left: time - (now - start), fired at 0.0001 or less; also after 20 hours of play
        for now in [0.0f32, 12.5, 72000.0] {
            for times in [[0.0f32, 0.0, 0.0], [10.13, 2.7, 0.0], [1.0, 16.6, -1.0]] {
                let start = start_with_triggers_fired(now, times);
                for t in times {
                    assert!((t as f64 - (now as f64 - start as f64)) as f32 <= 0.0001);
                }
            }
        }
    }
    #[test]
    fn identity_and_turns() {
        let id: M = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(quat_from_matrix_ref(&id, [9.0; 4]), [0.0, 0.0, 0.0, 1.0]);
        // 180 degrees about y: trace -1 -> case 1
        let ry: M = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];
        assert_eq!(quat_from_matrix_ref(&ry, [9.0; 4]), [0.0, 1.0, 0.0, 0.0]);
        // 180 degrees about z: case 2 in the reference form; the pointer form's case 2 reads rvec.y (0)
        let rz: M = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(quat_from_matrix_ref(&rz, [9.0; 4]), [0.0, 0.0, 1.0, 0.0]);
        let q = quat_from_matrix_ptr_raw(&rz, [9.0; 4]);
        assert_eq!(q[0], 0.0);
        // the game bug's value: sqrt(1 - (0 + -1) + 1) * 0.5 = sqrt(3) / 2, where the reference form gives 1
        assert_eq!(q[2], (3.0f64.sqrt() as f32 as f64 * 0.5) as f32);
    }
    #[test]
    fn scale_is_per_component() {
        assert_eq!(scale(2.0, [1.0, -3.0, 0.5]), [2.0, -6.0, 1.0]);
    }
}
