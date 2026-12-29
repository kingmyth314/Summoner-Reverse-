//! The parts of the light per pixel (`pixel_light`) that need neither the game nor Vulkan: the block a draw's shaders read, which
//! faces a light can reach, and where in its triangle a corner lies that the clipping made.
use super::ffi::V3;

/// Lights in a block. The game gives a character 2, 4 or 6 (10 in the inventory) and a level object up to 16.
pub const MAX_LIGHTS: usize = 16;
const HEAD: usize = 5;
const PER_LIGHT: usize = 4;

/// What shaders/light_block.glsl calls KIND_*.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Plain = 0,
    Character = 1,
    Level = 2,
    LevelAdd = 3,
}

/// One light as the shaders take it, in the space of the draw's places.
#[derive(Clone, Copy)]
pub struct Light {
    pub pos: V3,
    pub inner: f32,
    pub outer: f32,
    /// Times the intensity.
    pub rgb: [f32; 3],
    /// A spot's direction, cos_a and cos_b.
    pub spot: Option<(V3, f32, f32)>,
}

/// The block of one draw (the layout: shaders/light_block.glsl).
pub struct Block {
    data: [[f32; 4]; HEAD + PER_LIGHT * MAX_LIGHTS],
    n: usize,
    at_vertex: bool,
}
impl Block {
    pub const fn new() -> Self {
        Block { data: [[0.0; 4]; HEAD + PER_LIGHT * MAX_LIGHTS], n: 0, at_vertex: false }
    }
    pub fn start(&mut self, kind: Kind, ambient: [f32; 3], at_vertex: bool) {
        self.n = 0;
        self.at_vertex = at_vertex;
        self.data[0] = [ambient[0], ambient[1], ambient[2], 0.0];
        self.data[1] = [0.0; 4];
        self.world([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
        self.kind(kind);
    }
    /// The word of kind, number of lights and check mode.
    pub fn kind(&mut self, kind: Kind) {
        self.data[0][3] = f32::from_bits(kind as u32 | (self.n as u32) << 8 | (self.at_vertex as u32) << 16);
    }
    pub fn ambient(&mut self, rgb: [f32; 3]) {
        self.data[0][..3].copy_from_slice(&rgb);
    }
    pub fn tint(&mut self, rgb: [f32; 3]) {
        self.data[1] = [rgb[0], rgb[1], rgb[2], 1.0];
    }
    /// Object space to world space, three rows.
    pub fn world(&mut self, rows: [[f32; 4]; 3]) {
        self.data[2..HEAD].copy_from_slice(&rows);
    }
    /// False when the block is full.
    pub fn push(&mut self, l: &Light) -> bool {
        if self.n == MAX_LIGHTS {
            return false;
        }
        let (dir, spot, cos_a, cos_b) = match l.spot {
            Some((d, a, b)) => (d, 1.0, a, b),
            None => (V3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, 0.0, 0.0),
        };
        let at = HEAD + PER_LIGHT * self.n;
        self.data[at] = [l.pos.x, l.pos.y, l.pos.z, l.inner];
        self.data[at + 1] = [l.rgb[0], l.rgb[1], l.rgb[2], l.outer];
        self.data[at + 2] = [dir.x, dir.y, dir.z, spot];
        self.data[at + 3] = [cos_a, cos_b, -1.0, 0.0];
        self.n += 1;
        true
    }
    pub fn lights(&self) -> usize {
        self.n
    }
    pub fn words(&self) -> &[[f32; 4]] {
        &self.data[..HEAD + PER_LIGHT * self.n]
    }
    /// Whether some light's range touches the box around the triangle. True may be too much, false never is.
    pub fn reaches(&self, a: V3, b: V3, c: V3) -> bool {
        // from the light's coordinate to the nearest one of the box
        let gap = |p: f32, a: f32, b: f32, c: f32| (a.min(b).min(c) - p).max(p - a.max(b).max(c)).max(0.0);
        self.data[HEAD..HEAD + PER_LIGHT * self.n].chunks_exact(PER_LIGHT).any(|l| {
            let (p, outer) = (l[0], l[1][3]);
            let d = [gap(p[0], a.x, b.x, c.x), gap(p[1], a.y, b.y, c.y), gap(p[2], a.z, b.z, c.z)];
            d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= outer * outer
        })
    }
}

/// The weights of a triangle's corners at `p`, a point in its plane. A triangle without an area gives its first corner.
pub fn weights(a: V3, b: V3, c: V3, p: V3) -> [f32; 3] {
    let sub = |a: V3, b: V3| [a.x as f64 - b.x as f64, a.y as f64 - b.y as f64, a.z as f64 - b.z as f64];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (u, v, q) = (sub(b, a), sub(c, a), sub(p, a));
    let (uu, uv, vv, qu, qv) = (dot(u, u), dot(u, v), dot(v, v), dot(q, u), dot(q, v));
    let area = uu * vv - uv * uv;
    if !(area > 1e-12 * uu * vv) {
        return [1.0, 0.0, 0.0];
    }
    let (s, t) = ((qu * vv - qv * uv) / area, (qv * uu - qu * uv) / area);
    [(1.0 - s - t) as f32, s as f32, t as f32]
}

/// The corners' values at those weights.
pub fn blend(k: [f32; 3], a: V3, b: V3, c: V3) -> V3 {
    let f = |a: f32, b: f32, c: f32| k[0] * a + k[1] * b + k[2] * c;
    V3 { x: f(a.x, b.x, c.x), y: f(a.y, b.y, c.y), z: f(a.z, b.z, c.z) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f32, y: f32, z: f32) -> V3 {
        V3 { x, y, z }
    }
    fn point(pos: V3, outer: f32) -> Light {
        Light { pos, inner: 0.0, outer, rgb: [1.0, 0.5, 0.25], spot: None }
    }

    #[test]
    fn a_block_has_the_layout_the_shaders_read() {
        let mut b = Block::new();
        b.start(Kind::Character, [0.1, 0.2, 0.3], false);
        assert!(b.push(&point(v(1.0, 2.0, 3.0), 9.0)));
        assert!(b.push(&Light { spot: Some((v(0.0, 1.0, 0.0), -0.9, -0.8)), ..point(v(4.0, 5.0, 6.0), 7.0) }));
        b.kind(Kind::Character);
        let w = b.words();
        assert_eq!((w.len(), w[0][3].to_bits()), (13, 1 | 2 << 8));
        assert_eq!((w[5], w[6]), ([1.0, 2.0, 3.0, 0.0], [1.0, 0.5, 0.25, 9.0]));
        assert_eq!((w[11], w[12]), ([0.0, 1.0, 0.0, 1.0], [-0.9, -0.8, -1.0, 0.0]));
    }
    #[test]
    fn a_full_block_says_so() {
        let mut b = Block::new();
        b.start(Kind::Level, [0.0; 3], true);
        for _ in 0..MAX_LIGHTS {
            assert!(b.push(&point(v(0.0, 0.0, 0.0), 1.0)));
        }
        assert!(!b.push(&point(v(0.0, 0.0, 0.0), 1.0)));
        b.kind(Kind::LevelAdd);
        assert_eq!((b.lights(), b.words()[0][3].to_bits()), (16, 3 | 16 << 8 | 1 << 16));
    }
    #[test]
    fn a_light_over_the_middle_of_a_large_face_reaches_it() {
        let mut b = Block::new();
        b.start(Kind::Level, [0.0; 3], false);
        b.push(&point(v(0.0, 2.0, 0.0), 3.0));
        let (p, q, r) = (v(-50.0, 0.0, -50.0), v(50.0, 0.0, -50.0), v(0.0, 0.0, 50.0));
        assert!(b.reaches(p, q, r)); // no corner is within 3 of it: the original leaves this face dark
        let up = |p: V3| v(p.x, 5.5, p.z);
        assert!(!b.reaches(up(p), up(q), up(r)));
        assert!(!b.reaches(v(3.0, 2.0, 3.0), v(9.0, 2.0, 3.0), v(3.0, 2.0, 9.0))); // the corner of the box, 4.24 away
    }
    #[test]
    fn weights_give_back_the_point() {
        let (a, b, c) = (v(1.0, 0.0, 2.0), v(7.0, 1.0, 3.0), v(2.0, 5.0, 9.0));
        for k in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.25, 0.5, 0.25], [0.0, 0.3, 0.7]] {
            let w = weights(a, b, c, blend(k, a, b, c));
            assert!((0..3).all(|i| (w[i] - k[i]).abs() < 1e-5), "{k:?} {w:?}");
        }
        assert_eq!(weights(a, a, c, c), [1.0, 0.0, 0.0]);
    }
}
