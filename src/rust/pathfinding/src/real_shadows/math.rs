//! The arithmetic of the real shadows, without any game data: tested by cargo test.

use crate::glue::sqrt_f64;

pub type V = [f32; 3];

pub fn sqrt(x: f32) -> f32 {
    sqrt_f64(x as f64) as f32
}
pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V, k: f32) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
/// The unit vector, or `or` for a vector of no length.
pub fn unit(a: V, or: V) -> V {
    let l = sqrt(dot(a, a));
    if l > 1e-6 { mul(a, 1.0 / l) } else { or }
}
/// 1 up to `a`, 0 from `b` on, straight between.
pub fn fade(x: f32, a: f32, b: f32) -> f32 {
    ((b - x) / (b - a)).clamp(0.0, 1.0)
}
/// The part of the way a value goes towards its target in `dt` seconds, at the pace `tau`: two half steps go as far as one whole step.
pub fn pace(dt: f32, tau: f32) -> f32 {
    let x = (dt / tau).max(0.0);
    1.0 - 1.0 / (1.0 + x * (1.0 + x * (0.5 + x * (1.0 / 6.0 + x / 24.0))))
}

// ---- the light ------------------------------------------------------------------------------------------------------------------------------

/// Straight above, slightly off, for a place no light reaches.
pub const FROM_ABOVE: V = [0.29, 0.94, 0.17];
/// The lowest a light may stand: the tangent of 40 degrees.
const LOWEST: f32 = 0.84;

/// The lights of one place summed up.
#[derive(Clone, Copy, Default)]
pub struct Sum {
    dir: V,
    weight: f32,
    pub brightness: f32,
}
impl Sum {
    /// A light in the direction `to` (any length) that lights the place with `brightness`. The bright ones count more than their share.
    pub fn light(&mut self, to: V, brightness: f32) {
        if !(brightness > 0.0) || !brightness.is_finite() {
            return;
        }
        let w = brightness * brightness;
        self.dir = add(self.dir, mul(unit(to, FROM_ABOVE), w));
        self.weight += w;
        self.brightness += brightness;
    }
    /// The one direction towards the light: the lights' mean with a small part from above, never low.
    pub fn direction(&self) -> V {
        let above = mul(FROM_ABOVE, 0.15 * self.weight + 1e-4);
        raise(unit(add(self.dir, above), FROM_ABOVE))
    }
    /// How dark a shadow is here: the more of the light comes from lights and not from everywhere, the darker.
    pub fn darkness(&self, ambient: f32) -> f32 {
        let all = self.brightness + ambient.max(0.0);
        0.35 + if all > 0.0 { 0.3 * self.brightness / all } else { 0.0 }
    }
}
/// The direction lifted to 40 degrees or more above the ground.
pub fn raise(d: V) -> V {
    let flat = sqrt(d[0] * d[0] + d[2] * d[2]);
    unit([d[0], d[1].max(flat * LOWEST).max(1e-3), d[2]], FROM_ABOVE)
}

// ---- the picture's pixels and the world -------------------------------------------------------------------------------------------------------

/// The camera and the mapping of a frame, from the game's globals (gr_view_*, gr_projection_*, the clip rectangle, the viewport).
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: V,
    /// The rows r, u, f: view = m * (world - eye).
    pub m: [V; 3],
    pub mul: [f32; 2],
    pub offset: [f32; 2],
    /// z' = k / view z: gr_depth_scale * Gr_3d_zmult.
    pub k: f32,
    /// x, y, w, h in the game's pixels and in the target's.
    pub clip: [f32; 4],
    pub view: [f32; 4],
}
impl Camera {
    /// (ray0, rayx, rayy): the world's way from the eye to a pixel's point at view z 1 is ray0 + x rayx + y rayy.
    pub fn rays(&self) -> Option<[V; 3]> {
        let [r, u, f] = self.m;
        let (uf, fr, ru) = (cross(u, f), cross(f, r), cross(r, u));
        let det = dot(r, uf);
        if !(det.abs() > 1e-12) || self.view[2] <= 0.0 || self.view[3] <= 0.0 || self.mul[0] == 0.0 || self.mul[1] == 0.0 {
            return None;
        }
        let inv = 1.0 / det;
        let (ir, iu, i_f) = (mul(uf, inv), mul(fr, inv), mul(ru, inv));
        // vx / vz = (sx - offset) / mul - 1 and vy / vz = 1 - (sy - offset) / mul, with sx = clip x + (pixel - view x) * step
        let (stepx, stepy) = (self.clip[2] / self.view[2], self.clip[3] / self.view[3]);
        let x0 = (self.clip[0] - self.view[0] * stepx - self.offset[0]) / self.mul[0] - 1.0;
        let y0 = 1.0 - (self.clip[1] - self.view[1] * stepy - self.offset[1]) / self.mul[1];
        Some([add(add(mul(ir, x0), mul(iu, y0)), i_f), mul(ir, stepx / self.mul[0]), mul(iu, -stepy / self.mul[1])])
    }
    /// World to clip space, in rows, for the viewport `view`.
    pub fn clip_rows(&self) -> [[f32; 4]; 4] {
        let [r, u, f] = self.m;
        let ax = 2.0 * self.mul[0] / self.clip[2];
        let bx = 2.0 * (self.mul[0] + self.offset[0] - self.clip[0]) / self.clip[2] - 1.0;
        let ay = -2.0 * self.mul[1] / self.clip[3];
        let by = 2.0 * (self.mul[1] + self.offset[1] - self.clip[1]) / self.clip[3] - 1.0;
        let row = |v: V| [v[0], v[1], v[2], -dot(v, self.eye)];
        [row(add(mul(r, ax), mul(f, bx))), row(add(mul(u, ay), mul(f, by))), row(mul(f, 0.5)), row(f)]
    }
}

// ---- a character's tile ------------------------------------------------------------------------------------------------------------------------

/// Three axes for the direction to the light: across, down the tile, and along the light's way.
pub fn axes(to_light: V) -> [V; 3] {
    let along = mul(to_light, -1.0);
    // The light stands 40 degrees high or more, so it is never along z.
    let across = unit(cross([0.0, 0.0, 1.0], along), [1.0, 0.0, 0.0]);
    [across, cross(along, across), along]
}

#[derive(Clone, Copy)]
pub struct Bounds {
    pub lo: V,
    pub hi: V,
    /// The lowest and the highest point in the world.
    pub low: f32,
    pub high: f32,
}
impl Bounds {
    pub const NONE: Self = Self { lo: [f32::MAX; 3], hi: [f32::MIN; 3], low: f32::MAX, high: f32::MIN };
    pub fn point(&mut self, axes: &[V; 3], p: V) {
        for i in 0..3 {
            let t = dot(axes[i], p);
            self.lo[i] = self.lo[i].min(t);
            self.hi[i] = self.hi[i].max(t);
        }
        self.low = self.low.min(p[1]);
        self.high = self.high.max(p[1]);
    }
    pub fn usable(&self) -> bool {
        (0..3).all(|i| self.lo[i].is_finite() && self.hi[i].is_finite() && self.lo[i] <= self.hi[i] && self.hi[i] - self.lo[i] < 200.0)
    }
}

/// Room around the character in its tile, for the soft edge.
const ROOM: f32 = 0.25;

/// Where a character's shadow can be, and its tile's mapping.
#[derive(Clone, Copy)]
pub struct Fit {
    /// World to the tile (0 to 1) and units along the light, in rows.
    pub row: [[f32; 4]; 3],
    pub centre: V,
    pub half: [V; 3],
    pub depth0: f32,
    pub depth_range: f32,
    pub width: f32,
    pub fade: [f32; 2],
}
pub fn fit(axes: &[V; 3], b: &Bounds) -> Fit {
    // The width in steps of a quarter unit and the centre in steps of the tile's pixels: a moving limb does not make the edge crawl.
    let wide = (b.hi[0] - b.lo[0]).max(b.hi[1] - b.lo[1]) + 2.0 * ROOM;
    let width = ((wide * 4.0) as i32 + 1) as f32 * 0.25;
    let step = width / super::TILE as f32;
    let snap = |x: f32| (x / step) as i32 as f32 * step;
    let mid = [snap((b.lo[0] + b.hi[0]) * 0.5), snap((b.lo[1] + b.hi[1]) * 0.5)];
    let height = b.high - b.low;
    // Down a stair or a slope the ground is lower than the feet; a storey below it must not show.
    let fade = [(0.25 * height).max(0.6), (0.7 * height).max(1.8)];
    let (depth0, depth1) = (b.lo[2] - 0.1, b.hi[2] + 0.1);
    let reach = (height + fade[1]) / -axes[2][1].min(-0.1);
    let (near, far) = (b.lo[2], b.hi[2] + reach);
    let k = 1.0 / width;
    let row = |a: V, m: f32| [a[0] * k, a[1] * k, a[2] * k, 0.5 - m * k];
    let centre = add(add(mul(axes[0], mid[0]), mul(axes[1], mid[1])), mul(axes[2], (near + far) * 0.5));
    Fit {
        row: [row(axes[0], mid[0]), row(axes[1], mid[1]), [axes[2][0], axes[2][1], axes[2][2], 0.0]],
        centre,
        half: [mul(axes[0], width * 0.5), mul(axes[1], width * 0.5), mul(axes[2], (far - near) * 0.5)],
        depth0,
        depth_range: depth1 - depth0,
        width,
        fade,
    }
}
impl Fit {
    /// A model's points (rows of its matrix `o`, its place `pos`) to the tile's clip space, for shadow_map.vert.
    pub fn model_rows(&self, o: &[V; 3], pos: V) -> [[f32; 4]; 3] {
        let to = |r: &[f32; 4], scale: f32, shift: f32| {
            let a = [r[0], r[1], r[2]];
            [dot(a, o[0]) * scale, dot(a, o[1]) * scale, dot(a, o[2]) * scale, (dot(a, pos) + r[3]) * scale + shift]
        };
        let d = 1.0 / self.depth_range;
        [to(&self.row[0], 2.0, -1.0), to(&self.row[1], 2.0, -1.0), to(&self.row[2], d, -self.depth0 * d)]
    }
    /// The boxes of two characters may touch (by the spheres around them).
    pub fn touches(&self, o: &Fit) -> bool {
        let r = |f: &Fit| sqrt(f.half.iter().map(|h| dot(*h, *h)).sum::<f32>());
        let d = sub(self.centre, o.centre);
        let both = r(self) + r(o);
        dot(d, d) < both * both
    }
}

/// How much of its shadow a character at this distance casts.
pub fn far_fade(dist: f32) -> f32 {
    fade(dist, 24.0, super::REACH)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32, e: f32) -> bool {
        (a - b).abs() < e
    }
    fn camera() -> Camera {
        // Looking down and along x + z, the axes scaled as gr_setup_3d scales them for the field of view.
        let f = unit([0.6, -0.5, 0.7], FROM_ABOVE);
        let r = unit(cross([0.0, 1.0, 0.0], f), FROM_ABOVE);
        let u = cross(f, r);
        Camera {
            eye: [-212.0, 14.5, 72.5], m: [mul(r, 1.3), mul(u, 1.7), f], mul: [683.0, 330.0], offset: [0.0, 12.0], k: 1.0 / 180.0,
            clip: [0.0, 12.0, 1366.0, 660.0], view: [10.0, 20.0, 2732.0, 1320.0],
        }
    }

    #[test]
    fn a_pixel_and_its_depth_give_the_point_back() {
        let c = camera();
        let [r0, rx, ry] = c.rays().unwrap();
        for p in [[-205.0, 8.0, 80.0], [-190.0, 2.0, 91.0], [-211.0, 13.0, 74.5f32]] {
            let v = [0, 1, 2].map(|i| dot(c.m[i], sub(p, c.eye)));
            // as scene_mesh.rs projects and pure::set_viewport maps
            let sx = (v[0] / v[2] + 1.0) * c.mul[0] + c.offset[0];
            let sy = (1.0 - v[1] / v[2]) * c.mul[1] + c.offset[1];
            let px = c.view[0] + (sx - c.clip[0]) * c.view[2] / c.clip[2];
            let py = c.view[1] + (sy - c.clip[1]) * c.view[3] / c.clip[3];
            let z = c.k / v[2];
            let q = add(c.eye, mul(add(r0, add(mul(rx, px), mul(ry, py))), c.k / z));
            assert!((0..3).all(|i| near(p[i], q[i], 0.01)), "{p:?} {q:?}");
            let h = c.clip_rows().map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3]);
            assert!(near(c.view[0] + (h[0] / h[3] + 1.0) * 0.5 * c.view[2], px, 0.2), "{h:?} {px}");
            assert!(near(c.view[1] + (h[1] / h[3] + 1.0) * 0.5 * c.view[3], py, 0.2), "{h:?} {py}");
        }
    }
    /// The sides of shadow_box.vert that vk.rs keeps (Vulkan's counter-clockwise ones) are those away from the viewer.
    #[test]
    fn the_far_sides_of_the_box_are_drawn() {
        let text = include_str!("../../shaders/shadow_box.vert");
        let list = text.split("int[36](").nth(1).unwrap().split(')').next().unwrap();
        let corners: Vec<usize> = list.split(',').map(|n| n.trim().parse().unwrap()).collect();
        assert_eq!(corners.len(), 36);
        let c = camera();
        let ax = axes(unit([0.3, 1.0, -0.5], FROM_ABOVE));
        let mid = add(c.eye, mul(c.m[2], 12.0));
        let at = |k: usize| (0..3).fold(mid, |p, i| add(p, mul(ax[i], if k >> i & 1 != 0 { 1.0 } else { -1.0 })));
        let (mut kept, rows) = (0, c.clip_rows());
        for t in corners.chunks(3) {
            let s: Vec<[f32; 2]> = t.iter().map(|k| { let p = at(*k); let h = rows.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3]); [h[0] / h[3], h[1] / h[3]] }).collect();
            let area = -(0..3).map(|i| s[i][0] * s[(i + 1) % 3][1] - s[(i + 1) % 3][0] * s[i][1]).sum::<f32>();
            let side = mul(add(add(at(t[0]), at(t[1])), at(t[2])), 1.0 / 3.0);
            // which face: the axis all three corners share
            let i = (0..3).find(|i| t.iter().all(|k| k >> i & 1 == t[0] >> i & 1)).unwrap();
            let out = mul(ax[i], if t[0] >> i & 1 != 0 { 1.0 } else { -1.0 });
            assert_eq!(area > 0.0, dot(out, sub(side, c.eye)) > 0.0, "{t:?}");
            kept += (area > 0.0) as i32;
        }
        assert!(kept >= 6);
    }
    #[test]
    fn a_camera_without_a_picture_has_no_rays() {
        assert!(Camera { m: [[0.0; 3]; 3], ..camera() }.rays().is_none());
        assert!(Camera { view: [0.0, 0.0, 0.0, 10.0], ..camera() }.rays().is_none());
    }
    #[test]
    fn the_light_never_stands_low_and_never_fails() {
        for d in [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [-3.0, 0.2, 4.0], [0.0, 0.0, 0.0f32]] {
            let mut s = Sum::default();
            s.light(d, 1.0);
            let v = s.direction();
            assert!(near(dot(v, v), 1.0, 1e-3) && v[1] > 0.64, "{d:?} {v:?}");
        }
        assert!(Sum::default().direction()[1] > 0.9);
        let mut s = Sum::default();
        s.light([1.0, 1.0, 0.0], f32::NAN);
        s.light([1.0, 1.0, 0.0], -1.0);
        assert_eq!(s.brightness, 0.0);
    }
    #[test]
    fn two_lights_that_swap_places_do_not_make_a_jump() {
        let at = |a: f32| {
            let mut s = Sum::default();
            s.light([1.0, 1.0, 0.0], a);
            s.light([-1.0, 1.0, 0.0], 2.0 - a);
            s.direction()
        };
        let d = sub(at(0.99), at(1.01));
        assert!(dot(d, d) < 0.05 * 0.05, "{d:?}"); // brightness by 2 %, direction by about 3 %
        assert!(at(1.8)[0] > 0.5 && at(0.2)[0] < -0.4);
    }
    #[test]
    fn darkness_follows_the_share_of_the_lights() {
        let mut s = Sum::default();
        assert!(near(s.darkness(1.0), 0.35, 1e-6) && near(s.darkness(0.0), 0.35, 1e-6));
        s.light([0.0, 1.0, 0.0], 1.0);
        assert!(near(s.darkness(0.0), 0.65, 1e-6) && near(s.darkness(1.0), 0.5, 1e-6));
    }
    #[test]
    fn the_pace_does_not_depend_on_the_frame_rate() {
        let whole = pace(0.1, 0.5);
        let half = pace(0.05, 0.5);
        assert!(near(whole, 1.0 - (1.0 - half) * (1.0 - half), 1e-3) && pace(0.0, 0.5) == 0.0 && pace(100.0, 0.5) <= 1.0);
    }
    /// A man's shadow is gone two and a half units below his feet (the floors of a house are 4 or more apart), but reaches a stair's next steps.
    #[test]
    fn the_storey_below_gets_no_shadow() {
        let mut b = Bounds::NONE;
        let ax = axes(FROM_ABOVE);
        b.point(&ax, [0.0, 0.0, 0.0]);
        b.point(&ax, [0.3, 1.9, 0.2]);
        let f = fit(&ax, &b).fade;
        assert!(f[0] >= 0.5 && f[0] < f[1] && f[1] < 2.5, "{f:?}");
    }
    #[test]
    fn a_character_fits_its_tile_and_its_shadow_the_box() {
        let l = raise([0.5, 1.0, -0.8]);
        let ax = axes(l);
        assert!(near(dot(ax[0], ax[1]), 0.0, 1e-5) && near(dot(ax[1], ax[2]), 0.0, 1e-5) && near(dot(ax[1], ax[1]), 1.0, 1e-4));
        let o = [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]];
        let pos = [-212.0, -14.0, 72.0];
        let pts: Vec<V> = (0..8).map(|k| [if k & 1 != 0 { 0.4 } else { -0.4 }, if k & 2 != 0 { 1.8 } else { 0.0 }, if k & 4 != 0 { 0.9 } else { -0.2 }]).collect();
        let world = |v: V| add(pos, add(add(mul(o[0], v[0]), mul(o[1], v[1])), mul(o[2], v[2])));
        let mut b = Bounds::NONE;
        pts.iter().for_each(|v| b.point(&ax, world(*v)));
        assert!(b.usable() && near(b.low, -14.0, 1e-4) && near(b.high, -12.2, 1e-4));
        let f = fit(&ax, &b);
        let m = f.model_rows(&o, pos);
        for v in &pts {
            let p = world(*v);
            let c = m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2] + r[3]);
            assert!(c[0].abs() < 1.0 - 0.3 / f.width && c[1].abs() < 1.0 - 0.3 / f.width && c[2] > 0.0 && c[2] < 1.0, "{c:?}");
            let uv = [0, 1].map(|i| dot([f.row[i][0], f.row[i][1], f.row[i][2]], p) + f.row[i][3]);
            assert!(near(uv[0] * 2.0 - 1.0, c[0], 1e-3) && near(uv[1] * 2.0 - 1.0, c[1], 1e-3), "the map and the pass agree");
            // the shadow of the point on the ground, and on ground as deep as the fade goes, is in the box
            for down in [0.0, f.fade[1]] {
                let g = add(p, mul(ax[2], (p[1] - (b.low - down)) / l[1]));
                let d = sub(g, f.centre);
                assert!((0..3).all(|i| dot(d, f.half[i]).abs() <= dot(f.half[i], f.half[i]) * 1.001), "{down} {g:?}");
            }
        }
        assert!(!Bounds::NONE.usable());
        assert!(f.touches(&f) && !f.touches(&Fit { centre: add(f.centre, [40.0, 0.0, 0.0]), ..f }));
    }
    #[test]
    fn shadows_end_with_the_distance() {
        assert!(far_fade(5.0) == 1.0 && far_fade(super::super::REACH) == 0.0 && far_fade(28.0) > 0.0 && far_fade(28.0) < 1.0);
    }
}
