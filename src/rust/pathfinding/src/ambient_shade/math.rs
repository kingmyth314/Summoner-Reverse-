//! The arithmetic of the soft shading, without any game data: tested by cargo test.

use crate::real_shadows::math::{dot, sqrt, Camera, V};

/// How far a surface shades another, in units (a character is about 2 high).
pub const REACH: f32 = 0.8;
/// The most a place is darkened.
pub const STRENGTH: f32 = 0.5;
/// The view distance from which the shading fades, and from which there is none.
pub const FAR: [f32; 2] = [25.0, 45.0];
/// Past this many half-size pixels the reach is cut: close to the viewer, for the cost.
pub const MOST_PIXELS: f32 = 64.0;
/// The blur's weights at 0, 1 and 2 pixels: a pattern that repeats every 4 pixels is gone after it (the shader turns its samples in such one).
pub const BLUR: [f32; 3] = [1.0, 1.0, 0.5];

/// The size of the half-size pictures. Pixel q of one is pixel 2q of the full one, so q must stay inside.
pub fn half(full: [u32; 2]) -> [u32; 2] {
    full.map(|n| n.div_ceil(2).max(1))
}

/// shaders/ambient.glsl's push constants.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    /// The way from the eye to a pixel's point at view z 1 is ray0 + x rayx + y rayy. ray0's w: view z = w / z'.
    pub ray0: [f32; 4],
    /// w: the reach in half-size pixels across, for a view z of 1.
    pub rayx: [f32; 4],
    /// w: down.
    pub rayy: [f32; 4],
    /// w: 1 when the fog is on.
    pub fog: [f32; 4],
    /// The fog's start and end (z'); the distances of FAR.
    pub range: [f32; 4],
    /// STRENGTH, REACH, MOST_PIXELS.
    pub shade: [f32; 4],
    /// The blur's step across and down, its weights at 1 and 2.
    pub blur: [f32; 4],
}
const _: () = assert!(core::mem::size_of::<Push>() <= 128); // what every GPU takes

/// None when the camera is no camera.
pub fn push(cam: &Camera, fog: [f32; 3], fog_on: bool, fog_range: [f32; 2]) -> Option<Push> {
    let [r0, rx, ry] = cam.rays()?;
    let v4 = |v: V, w: f32| [v[0], v[1], v[2], w];
    let pixels = |r: V| REACH / (2.0 * sqrt(dot(r, r)).max(1e-9));
    if !(cam.k > 0.0) {
        return None;
    }
    Some(Push {
        ray0: v4(r0, cam.k),
        rayx: v4(rx, pixels(rx)),
        rayy: v4(ry, pixels(ry)),
        fog: v4(fog, fog_on as u32 as f32),
        range: [fog_range[0], fog_range[1], FAR[0], FAR[1]],
        shade: [STRENGTH, REACH, MOST_PIXELS, 0.0],
        blur: [0.0, 0.0, BLUR[1] / BLUR[0], BLUR[2] / BLUR[0]],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_size_pixels_lie_in_the_full_picture_and_reach_its_end() {
        for full in [[1366, 768], [2300, 1290], [683, 385], [1, 1], [2, 3]] {
            let h = half(full);
            for i in 0..2 {
                assert!(2 * (h[i] - 1) < full[i], "{full:?}");
                assert!(2 * (h[i] - 1) + 2 >= full[i], "{full:?}");
            }
        }
    }
    #[test]
    fn the_blur_removes_what_repeats_every_four_pixels() {
        for phase in 0..4 {
            let at = |x: i32| ((x + phase).rem_euclid(4) == 0) as u32 as f32;
            let (mut sum, mut all) = (0.0, 0.0);
            for i in -2i32..=2 {
                let w = BLUR[i.unsigned_abs() as usize];
                sum += w * at(i);
                all += w;
            }
            assert!((sum / all - 0.25).abs() < 1e-6, "phase {phase}: {}", sum / all);
        }
    }
    fn camera() -> Camera {
        // 90 degrees across a picture of 800 x 600, looking along z
        Camera {
            eye: [5.0, 6.0, 7.0],
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            mul: [400.0, 400.0],
            offset: [0.0, -100.0],
            k: 0.25,
            clip: [0.0, 0.0, 800.0, 600.0],
            view: [0.0, 0.0, 800.0, 600.0],
        }
    }
    #[test]
    fn the_reach_is_its_size_on_the_screen() {
        let p = push(&camera(), [0.1, 0.2, 0.3], true, [0.5, 0.1]).unwrap();
        // a unit at distance 1 is 400 pixels wide, 200 of the half-size picture
        assert!((p.rayx[3] - REACH * 200.0).abs() < 1e-2, "{p:?}");
        assert!((p.rayy[3] - REACH * 200.0).abs() < 1e-2, "{p:?}");
        assert_eq!((p.ray0[3], p.fog, p.range), (0.25, [0.1, 0.2, 0.3, 1.0], [0.5, 0.1, FAR[0], FAR[1]]));
        // twice the pixels (a render scale of 2): twice the reach in pixels
        let mut c = camera();
        c.view = [0.0, 0.0, 1600.0, 1200.0];
        assert!((push(&c, [0.0; 3], false, [0.0; 2]).unwrap().rayx[3] - REACH * 400.0).abs() < 1e-2);
    }
    #[test]
    fn no_camera_no_shading() {
        let mut c = camera();
        c.k = 0.0;
        assert_eq!(push(&c, [0.0; 3], false, [0.0; 2]), None);
        c = camera();
        c.m[2] = [1.0, 0.0, 0.0];
        assert_eq!(push(&c, [0.0; 3], false, [0.0; 2]), None);
    }
}
