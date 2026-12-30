//! The numbers of the glow, without any game data: tested by cargo test.

use crate::host_vk_draw::pure::{self, State};

/// The most lines the light picture has: past that the glow costs no more on a larger screen.
pub const MOST_LINES: u32 = 540;
/// Added light below the first counts nothing, from the second on fully (1 is a full channel; flames lie over each other and reach more).
pub const BRIGHT: [f32; 2] = [0.35, 0.9];
/// The most a place gives.
pub const MOST: f32 = 1.5;
/// The spread of the narrow and of the wide glow, in heights of the picture, so it looks the same at any size.
pub const SPREAD: [f32; 2] = [0.011, 0.035];
/// Their strength, and the most the glow adds.
pub const STRENGTH: [f32; 2] = [0.30, 0.45];
pub const CEILING: f32 = 0.5;

/// The sizes of the light picture and of the two the glow is spread in, for a scene of this size.
pub fn sizes(scene: [u32; 2]) -> [[u32; 2]; 3] {
    let h = scene[1].div_ceil(2).clamp(1, MOST_LINES);
    let w = ((scene[0] as u64 * h as u64 + scene[1] as u64 / 2) / scene[1].max(1) as u64).max(1) as u32;
    let half = |s: [u32; 2]| s.map(|n| n.div_ceil(2));
    [[w, h], half([w, h]), half(half([w, h]))]
}

/// What glow_light's shader gets on top of gr.frag's flags.
pub const TIMES_ALPHA: u32 = 256;
pub const BEHIND: u32 = 512;
/// Counts double: an object the game marks as a lamp is a light even where its picture is dark (the crystals of the Khosani stronghold).
pub const LAMP: u32 = 1024;
/// Depth grows towards the eye as 1 / distance: 2 cm nearer at 10 m.
pub const LAMP_NEARER: f32 = 1.002;
/// Does a draw in this state add light? Its flags. The two blend pairs that only add: what darkens or covers is no light.
pub fn light_flags(s: &State) -> Option<u32> {
    let [_, to, ..] = pure::blend_factors(s.blend_pair as usize);
    if to != pure::BF_ONE {
        return None;
    }
    let alpha = pure::PAIRS[s.blend_pair as usize][0] == pure::BF_SRC_ALPHA;
    Some(if alpha { TIMES_ALPHA } else { 0 } | if s.depth_test { BEHIND } else { 0 })
}

/// shaders/glow_light.glsl's push constants.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightPush {
    pub draw: pure::Push,
    pub to_depth: [f32; 2],
}
const _: () = assert!(core::mem::size_of::<LightPush>() == 64);

/// shaders/glow.glsl's.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    pub to_uv: [f32; 2],
    pub step: [f32; 2],
    pub k: [f32; 4],
}
const _: () = assert!(core::mem::size_of::<Push>() == 32);

fn one_over(size: [u32; 2]) -> [f32; 2] {
    size.map(|n| 1.0 / n.max(1) as f32)
}
pub fn bright(light: [u32; 2], out: [u32; 2]) -> Push {
    Push { to_uv: one_over(out), step: one_over(light), k: [BRIGHT[0], BRIGHT[1], MOST, 0.0] }
}
/// `which`: 0 the narrow glow, 1 the wide one. `part`: how much of the picture's height the scene takes (a save's thumbnail is drawn small in a corner).
pub fn blur(out: [u32; 2], down: bool, which: usize, part: f32) -> Push {
    let [x, y] = one_over(out);
    let spread = SPREAD[which] * out[1] as f32 * part;
    Push { to_uv: [x, y], step: if down { [0.0, y] } else { [x, 0.0] }, k: [spread.max(0.01), (2.5 * spread + 0.999).min(16.0) as u32 as f32, 0.0, 0.0] }
}
pub fn picture(scene: [u32; 2]) -> Push {
    Push { to_uv: one_over(scene), step: [0.0; 2], k: [STRENGTH[0], STRENGTH[1], CEILING, 0.0] }
}
/// A viewport of the scene in the light picture.
pub fn view(v: [f32; 4], scene: [u32; 2], light: [u32; 2]) -> [f32; 4] {
    let [x, y] = [light[0] as f32 / scene[0].max(1) as f32, light[1] as f32 / scene[1].max(1) as f32];
    [v[0] * x, v[1] * y, v[2] * x, v[3] * y]
}

/// The corners of a fan of `n` as triangles.
pub fn fan(n: usize) -> impl Iterator<Item = usize> {
    (2..n).flat_map(|i| [0, i - 1, i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_keep_the_shape_and_are_never_empty() {
        for s in [[640, 480], [1366, 768], [2300, 990], [3840, 2160], [1, 1], [3, 700], [7680, 4320]] {
            let all = sizes(s);
            assert!(all[0][1] <= MOST_LINES);
            for p in all {
                assert!(p[0] >= 1 && p[1] >= 1, "{s:?} {all:?}");
            }
            // within a pixel of the shape
            let want = s[0] as f32 * all[0][1] as f32 / s[1] as f32;
            assert!((all[0][0] as f32 - want).abs() <= 1.0, "{s:?} {all:?}");
            // each pixel of the light picture finds a pixel of the depth picture
            for i in 0..2 {
                let last = (all[0][i] as f32 - 0.5) * (s[i] as f32 / all[0][i] as f32);
                assert!((last as u32) < s[i], "{s:?} {all:?}");
            }
        }
        assert_eq!(sizes([1366, 768]), [[683, 384], [342, 192], [171, 96]]);
        assert_eq!(sizes([3840, 2160])[0], [960, 540]);
    }
    #[test]
    fn only_what_adds_light() {
        let flags = |mode: u32, one| {
            let mut s = State::default();
            pure::apply_mode(&mut s, mode, one, false, &mut false, &mut false);
            light_flags(&s)
        };
        let mode = |t: u32, c: u32, a: u32, blend: u32, z: u32, fog: u32| t | c << 5 | a << 10 | blend << 15 | z << 20 | fog << 25;
        assert_eq!(flags(mode(2, 2, 3, 2, 1, 3), true), Some(TIMES_ALPHA | BEHIND)); // gr_mode_particle_additive
        assert_eq!(flags(mode(1, 2, 3, 2, 0, 0), true), Some(TIMES_ALPHA)); // gr_mode_lamp_glow
        assert_eq!(flags(mode(1, 2, 3, 1, 1, 0), true), Some(BEHIND)); // blend 1 is ONE, ONE
        assert_eq!(flags(mode(2, 2, 3, 3, 1, 0), true), None); // gr_mode_particle_alpha
        assert_eq!(flags(mode(1, 2, 0, 0, 4, 0), true), None); // gr_mode_vfx_mesh_opaque
        assert_eq!(flags(mode(1, 1, 2, 5, 4, 2), true), None); // multiplied
        assert_eq!(flags(mode(1, 1, 2, 4, 4, 2), true), None);
    }
    #[test]
    fn the_glow_is_as_wide_on_every_screen() {
        for which in 0..2 {
            let wide = |s| {
                let p = sizes(s)[which + 1];
                blur(p, true, which, 1.0).k[0] / p[1] as f32
            };
            assert!((wide([640, 480]) - wide([3840, 2160])).abs() < 1e-6);
        }
        // a thumbnail 151 of 768 lines high
        let k = |part| blur([342, 192], true, 1, part).k[0];
        assert!((k(151.0 / 768.0) / k(1.0) - 151.0 / 768.0).abs() < 1e-6);
        // the reach holds the bell: nothing is cut off where it still shows
        let p = sizes([3840, 2160]);
        for (i, which) in [(1, 0), (2, 1)] {
            let b = blur(p[i], false, which, 1.0);
            assert!(b.k[1] >= 2.4 * b.k[0] && b.k[1] <= 16.0, "{b:?}");
            assert_eq!(b.step, [1.0 / p[i][0] as f32, 0.0]);
        }
    }
    #[test]
    fn a_fan_as_triangles() {
        assert_eq!(fan(4).collect::<alloc::vec::Vec<_>>(), [0, 1, 2, 0, 2, 3]);
        assert_eq!(fan(2).count(), 0);
        assert_eq!(fan(0).count(), 0);
    }
    #[test]
    fn a_view_of_the_scene() {
        assert_eq!(view([100.0, 50.0, 400.0, 300.0], [800, 600], [400, 300]), [50.0, 25.0, 200.0, 150.0]);
    }
}
