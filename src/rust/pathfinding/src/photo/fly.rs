//! The camera's movement, and the line of help.
use alloc::vec::Vec;

pub type V3 = [f32; 3];

/// How far the camera may be from the party's chosen member (or as far as it was when the mode began, if that is more). The levels are drawn from
/// parts chosen by that member's floor, so further away there is less and less to see.
pub const REACH: f32 = 20.0;
/// Metres a second; Shift and Ctrl.
const SPEED: f32 = 4.0;
const FAST: f32 = 3.0;
const SLOW: f32 = 0.25;
/// Degrees for one pixel of the mouse at the game's own angle of view; less when zoomed in, so that the picture moves as much.
const TURN: f32 = 0.12;
const TURN_FOV: f32 = 74.0;
const PITCH: f32 = 89.0;
pub const FOV: (f32, f32) = (10.0, 110.0);
const DEG: f32 = core::f32::consts::PI / 180.0;

extern "C" {
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn asinf(x: f32) -> f32;
    fn atanf(x: f32) -> f32;
    fn atan2f(y: f32, x: f32) -> f32;
    fn sqrtf(x: f32) -> f32;
    fn powf(x: f32, y: f32) -> f32;
}
fn sin(d: f32) -> f32 {
    unsafe { sinf(d * DEG) }
}
fn cos(d: f32) -> f32 {
    unsafe { cosf(d * DEG) }
}

/// Angles in degrees; yaw 0 looks along +z and grows to the right (+x).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub pos: V3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
}

/// One frame's wishes: -1..1 each, the mouse in pixels, the wheel in notches (forward: closer).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    pub ahead: f32,
    pub right: f32,
    pub up: f32,
    pub mouse: (i32, i32),
    pub wheel: f32,
    pub fast: bool,
    pub slow: bool,
}

impl Camera {
    /// From the game's camera: where it looks, and its angle of view (below 2 the game takes it as the tangent of the half).
    pub fn new(pos: V3, ahead: V3, fov: f32) -> Camera {
        let fov = if fov < 2.0 { 2.0 * unsafe { atanf(fov) } / DEG } else { fov };
        Camera { pos, yaw: unsafe { atan2f(ahead[0], ahead[2]) } / DEG, pitch: unsafe { asinf(ahead[1].clamp(-1.0, 1.0)) } / DEG, fov }
    }
    pub fn ahead(&self) -> V3 {
        [sin(self.yaw) * cos(self.pitch), sin(self.pitch), cos(self.yaw) * cos(self.pitch)]
    }
    pub fn right(&self) -> V3 {
        [cos(self.yaw), 0.0, -sin(self.yaw)]
    }
    /// The game's matrix: right, up, ahead.
    pub fn orient(&self) -> [V3; 3] {
        let (r, f) = (self.right(), self.ahead());
        [r, [f[1] * r[2] - f[2] * r[1], f[2] * r[0] - f[0] * r[2], f[0] * r[1] - f[1] * r[0]], f]
    }
    /// `dt` seconds later, inside the ball of radius `reach` round `centre`.
    pub fn step(&self, w: &Wish, dt: f32, centre: V3, reach: f32) -> Camera {
        let mut c = *self;
        let turn = TURN * (self.fov / TURN_FOV).min(1.0);
        c.yaw = (self.yaw + w.mouse.0 as f32 * turn) % 360.0;
        c.pitch = (self.pitch - w.mouse.1 as f32 * turn).clamp(-PITCH, PITCH);
        if w.wheel != 0.0 {
            c.fov = (self.fov * unsafe { powf(0.92, w.wheel) }).clamp(FOV.0, FOV.1);
        }
        let (f, r) = (c.ahead(), c.right());
        let d: V3 = core::array::from_fn(|i| f[i] * w.ahead + r[i] * w.right + if i == 1 { w.up } else { 0.0 });
        let len = length(d);
        if len > 0.0001 {
            let speed = SPEED * if w.fast { FAST } else { 1.0 } * if w.slow { SLOW } else { 1.0 };
            let far = speed * dt / len;
            c.pos = core::array::from_fn(|i| self.pos[i] + d[i] * far);
            c.pos = inside(c.pos, centre, reach);
        }
        c
    }
}

fn length(d: V3) -> f32 {
    unsafe { sqrtf(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) }
}
pub fn distance(a: V3, b: V3) -> f32 {
    length([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}
/// The nearest place in the ball: at its edge the camera slides along.
fn inside(p: V3, centre: V3, reach: f32) -> V3 {
    let l = distance(p, centre);
    if l <= reach {
        return p;
    }
    core::array::from_fn(|i| centre[i] + (p[i] - centre[i]) * (reach / l))
}

/// How visible the help is `ms` after it was asked for: 6 seconds, then it fades for one.
pub fn help_alpha(ms: u32) -> i32 {
    match ms {
        0..=6000 => 255,
        6001..=6999 => (255 * (7000 - ms) / 1000) as i32,
        _ => 0,
    }
}

/// Puts pieces of text into lines no wider than `room`, `gap` between two; a piece is never cut. The numbers of the first piece of each line and its width.
pub fn lines(widths: &[i32], gap: i32, room: i32) -> Vec<(usize, i32)> {
    let mut out: Vec<(usize, i32)> = Vec::new();
    for (i, &w) in widths.iter().enumerate() {
        match out.last_mut() {
            Some(l) if l.1 + gap + w <= room => l.1 += gap + w,
            _ => out.push((i, w)),
        }
    }
    out
}

/// The brightness pass for a picture that was read before it: the game's curve, `c ^ (1 / gamma)`.
pub fn brighten(gamma: f32) -> [u8; 256] {
    core::array::from_fn(|i| if gamma > 0.0 { (unsafe { powf(i as f32 / 255.0, 1.0 / gamma) } * 255.0 + 0.5) as u8 } else { i as u8 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: V3, b: V3) -> bool {
        distance(a, b) < 0.001
    }
    fn at(yaw: f32, pitch: f32) -> Camera {
        Camera { pos: [0.0; 3], yaw, pitch, fov: 74.0 }
    }

    #[test]
    fn starts_where_the_game_looks() {
        for (yaw, pitch) in [(0.0, 0.0), (90.0, -30.0), (-135.0, 60.0), (179.0, -80.0)] {
            let a = at(yaw, pitch);
            let b = Camera::new(a.pos, a.ahead(), 74.0);
            assert!((b.yaw - yaw).abs() < 0.01 && (b.pitch - pitch).abs() < 0.01, "{b:?}");
        }
        assert!((Camera::new([0.0; 3], [0.0, 0.0, 1.0], 0.75).fov - 73.74).abs() < 0.01);
        assert_eq!(Camera::new([0.0; 3], [0.0, 0.0, 1.0], 60.0).fov, 60.0);
    }
    #[test]
    fn the_matrix_is_the_games() {
        // matrix::set_from_forward: rvec = (f.z, 0, -f.x) normalised, uvec = f x r
        let c = at(30.0, 20.0);
        let [r, u, f] = c.orient();
        let l = unsafe { sqrtf(f[0] * f[0] + f[2] * f[2]) };
        assert!(near(r, [f[2] / l, 0.0, -f[0] / l]));
        assert!(u[1] > 0.0 && (u[0] * f[0] + u[1] * f[1] + u[2] * f[2]).abs() < 0.0001);
        assert!((length(u) - 1.0).abs() < 0.0001);
    }
    #[test]
    fn mouse_turns_and_stops_at_the_poles() {
        let w = Wish { mouse: (100, 50), ..Default::default() };
        let c = at(0.0, 0.0).step(&w, 0.1, [0.0; 3], 20.0);
        assert!(c.yaw > 0.0 && c.pitch < 0.0 && c.pos == [0.0; 3]);
        let c = c.step(&Wish { mouse: (0, -9000), ..Default::default() }, 0.1, [0.0; 3], 20.0);
        assert_eq!(c.pitch, PITCH);
        let mut z = at(0.0, 0.0);
        z.fov = 18.5;
        assert!((z.step(&w, 0.1, [0.0; 3], 20.0).yaw - 100.0 * TURN / 4.0).abs() < 0.001);
    }
    #[test]
    fn moves_as_far_whatever_the_keys_and_frames() {
        let far = |w: Wish, n: u32| (0..n).fold(at(40.0, -20.0), |c, _| c.step(&w, 1.0 / n as f32, [0.0; 3], 20.0)).pos;
        let w = Wish { ahead: 1.0, ..Default::default() };
        assert!((length(far(w, 1)) - SPEED).abs() < 0.001);
        assert!(near(far(w, 1), far(w, 60)));
        assert!((length(far(Wish { right: 1.0, up: 1.0, ..w }, 10)) - SPEED).abs() < 0.001);
        assert!((length(far(Wish { fast: true, ..w }, 10)) - SPEED * FAST).abs() < 0.001);
        assert!((length(far(Wish { slow: true, ..w }, 10)) - SPEED * SLOW).abs() < 0.001);
    }
    #[test]
    fn stays_in_the_ball_and_slides() {
        let mut c = at(0.0, 0.0);
        for _ in 0..1000 {
            c = c.step(&Wish { ahead: 1.0, fast: true, ..Default::default() }, 0.05, [0.0, 1.0, 0.0], 20.0);
            assert!(distance(c.pos, [0.0, 1.0, 0.0]) <= 20.001);
        }
        let x = c.step(&Wish { right: 1.0, ..Default::default() }, 0.5, [0.0, 1.0, 0.0], 20.0);
        assert!(x.pos[0] > 1.5);
        // a camera that is turned only is never moved, even from outside
        let mut far = at(0.0, 0.0);
        far.pos = [0.0, 0.0, 50.0];
        assert_eq!(far.step(&Wish { mouse: (5, 5), wheel: 1.0, ..Default::default() }, 0.1, [0.0; 3], 20.0).pos, far.pos);
    }
    #[test]
    fn the_wheel_zooms_within_limits() {
        let z = |n: f32| at(0.0, 0.0).step(&Wish { wheel: n, ..Default::default() }, 0.0, [0.0; 3], 20.0).fov;
        assert!(z(1.0) < 74.0 && z(-1.0) > 74.0);
        assert_eq!((z(100.0), z(-100.0)), FOV);
    }
    #[test]
    fn help_fades_and_wraps() {
        assert_eq!((help_alpha(0), help_alpha(6000), help_alpha(7000), help_alpha(u32::MAX)), (255, 255, 0, 0));
        assert!((1..255).contains(&help_alpha(6500)));
        assert_eq!(lines(&[10, 10, 10], 5, 100), [(0, 40)]);
        assert_eq!(lines(&[10, 10, 10], 5, 25), [(0, 25), (2, 10)]);
        assert_eq!(lines(&[50, 10], 5, 25), [(0, 50), (1, 10)]);
        assert_eq!(lines(&[], 5, 25), []);
    }
    #[test]
    fn brightness_curve() {
        let same = brighten(0.0);
        assert!((0..256).all(|i| same[i] == i as u8));
        let b = brighten(2.0);
        assert_eq!((b[0], b[255]), (0, 255));
        assert_eq!(b[64], 128);
    }
}
