//! The float arithmetic of the ray unit (module game_misc, round 7), pure, as the 64-bit build evaluates the C++
//! (`-ffp-eval-method=double`: every expression in f64, rounded to f32 at a store, a float parameter, a cast or a
//! return; docs/future/rust-port.md, "The floating point"). Observed in the clang x64 assembly of
//! game/unnamed_lobj_raycast_0x4ae890.cpp (2026-12-16): the constants `2.0f / 1023.0f` and `1.0f / 3.0f` are folded
//! as doubles (0x3f60040100401004, 0x3fd5555555555555), not as the original's float constants (0x581ba4, 0x581b9c);
//! the Rust uses the doubles, as the C++ does (an open difference to the original, notes).

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[inline(always)]
pub fn w(x: f32) -> f64 {
    x as f64
}

impl vector3 {
    #[inline(always)]
    pub const fn new(x: f32, y: f32, z: f32) -> vector3 {
        vector3 { x, y, z }
    }
    /// vector3::dot: `x * v.x + y * v.y + z * v.z` in f64 (left to right), rounded at the return.
    #[inline(always)]
    pub fn dot(&self, v: &vector3) -> f32 {
        (w(self.x) * w(v.x) + w(self.y) * w(v.y) + w(self.z) * w(v.z)) as f32
    }
    /// operator+ / operator- / unary minus: one operation per component (equal to the f32 operation).
    #[inline(always)]
    pub fn add(&self, v: &vector3) -> vector3 {
        vector3::new(self.x + v.x, self.y + v.y, self.z + v.z)
    }
    #[inline(always)]
    pub fn sub(&self, v: &vector3) -> vector3 {
        vector3::new(self.x - v.x, self.y - v.y, self.z - v.z)
    }
    #[inline(always)]
    pub fn neg(&self) -> vector3 {
        vector3::new(-self.x, -self.y, -self.z)
    }
}

/// One component of a BSP node's plane normal: `(float)(bits & 0x3ff) * (2.0f / 1023.0f) - 1.0f`, in f64, rounded
/// to float by the vector3 constructor's parameter.
#[inline(always)]
pub fn bsp_normal_component(v10: u32) -> f32 {
    ((v10 & 0x3ff) as f64 * (2.0f64 / 1023.0f64) - 1.0) as f32
}

/// The node's normal from its plane word (x bits 0-9, y 10-19, z 20-29).
#[inline(always)]
pub fn bsp_normal(bits: u32) -> vector3 {
    vector3::new(bsp_normal_component(bits), bsp_normal_component(bits >> 10), bsp_normal_component(bits >> 20))
}

/// One component of a face's centroid: `(p2 + p1 + p0) * (1.0f / 3.0f)` in f64 (the constant a double), rounded at
/// the store.
#[inline(always)]
pub fn centroid_component(p0: f32, p1: f32, p2: f32) -> f32 {
    ((w(p2) + w(p1) + w(p0)) * (1.0f64 / 3.0f64)) as f32
}

/// lobj_raycast's MODERN_BUILD end point (L3b): dir + start rounded to float for y and z, kept in f64 for x, then
/// the object's position taken off.
#[inline(always)]
pub fn ray_end_minus_pos(dir: &vector3, start: &vector3, pos: &vector3) -> vector3 {
    let ty = dir.y + start.y; // a volatile float in the C++: rounded
    let tz = dir.z + start.z;
    vector3::new(
        ((w(dir.x) + w(start.x)) - w(pos.x)) as f32,
        (w(ty) - w(pos.y)) as f32,
        (w(tz) - w(pos.z)) as f32,
    )
}
