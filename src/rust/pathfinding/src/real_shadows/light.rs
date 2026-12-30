//! Where the light of a character comes from: the game's list of lights, read only (`lights_select_nearest` would write the selection).

use super::math::{self, Sum, V};
use core::ptr::addr_of;

/// lights.rs `light`, the fields read here.
#[repr(C)]
struct Light {
    next: *const Light,
    prev: *const Light,
    bits: u16,
    _pad: i16,
    pos: V,
    dir: V,
    angles: [f32; 2],
    inner: f32,
    outer: f32,
    rgb: V,
    _inst: [f32; 6],
    _sq: [f32; 2],
    cos_a: f32,
    cos_b: f32,
}
const _: () = assert!(core::mem::offset_of!(Light, pos) == 20 && core::mem::offset_of!(Light, rgb) == 60 && core::mem::offset_of!(Light, cos_b) == 108);
const ENABLED: u16 = 0x4000;
const DYNAMIC: u16 = 0x8000;

extern "C" {
    static light_list_head: Light;
    static light_ambient_r: f32;
    static light_ambient_g: f32;
    static light_ambient_b: f32;
    static reported_frametime: f32;
}

#[derive(Clone, Copy)]
pub struct Lit {
    pub to_light: V,
    pub darkness: f32,
}
#[derive(Clone, Copy)]
struct Known {
    c: *const u8,
    seen: u32,
    lit: Lit,
}
static mut KNOWN: [Known; 64] = [Known { c: core::ptr::null(), seen: 0, lit: Lit { to_light: math::FROM_ABOVE, darkness: 0.0 } }; 64];
static mut FRAME: u32 = 1;
/// Seconds in which the direction goes most of the way to a new one.
const PACE: f32 = 0.6;

/// The photo mode (photo/keep.rs) draws frames of its own: what is remembered from frame to frame, to be put back.
#[derive(Clone, Copy)]
pub struct Memory([Known; 64], u32);
pub unsafe fn memory() -> Memory {
    Memory(KNOWN, FRAME)
}
pub unsafe fn remember(m: &Memory) {
    (KNOWN, FRAME) = (m.0, m.1);
}

pub unsafe fn frame_end() {
    FRAME = FRAME.wrapping_add(1);
}

/// The lights at a place, as lights_shade_point weighs them without a normal. Spells' lights are left out: they flicker.
unsafe fn sum(at: V) -> Sum {
    let mut s = Sum::default();
    let head = addr_of!(light_list_head);
    let mut l = (*head).next;
    let mut left = 400;
    while l != head && !l.is_null() && left > 0 {
        left -= 1;
        let (bits, kind) = ((*l).bits, (*l).bits & 0x3fff);
        if bits & ENABLED != 0 && bits & DYNAMIC == 0 && (kind == 2 || kind == 3) {
            let to = math::sub((*l).pos, at);
            let dist = math::sqrt(math::dot(to, to));
            let mut f = if dist < (*l).inner { 1.0 } else { math::fade(dist, (*l).inner, (*l).outer.max((*l).inner + 1e-3)) };
            if kind == 3 {
                // Inside the cone the cosine to the light's own direction is below cos_b, in its bright part below cos_a.
                let cos = math::dot(math::unit(to, math::FROM_ABOVE), (*l).dir);
                f = if cos < (*l).cos_a { f } else { f * math::fade(cos, (*l).cos_a, (*l).cos_b.max((*l).cos_a + 1e-4)) };
            }
            let c = (*l).rgb;
            s.light(to, f * c[0].max(c[1]).max(c[2]).min(4.0));
        }
        l = (*l).next;
    }
    s
}

/// The light of the character `c` at `at`, turning slowly when it changes. A character not seen in the last frame starts with what is there.
pub unsafe fn at(c: *const u8, at: V) -> Lit {
    let s = sum(at);
    let want = Lit { to_light: s.direction(), darkness: s.darkness(light_ambient_r.max(light_ambient_g).max(light_ambient_b)) };
    let known = &mut *core::ptr::addr_of_mut!(KNOWN);
    let i = known.iter().position(|k| k.c == c).unwrap_or_else(|| (0..known.len()).min_by_key(|i| known[*i].seen).unwrap_or(0));
    let k = &mut known[i];
    if k.c == c && FRAME.wrapping_sub(k.seen) <= 1 {
        let p = math::pace(reported_frametime, PACE);
        let d = math::add(math::mul(k.lit.to_light, 1.0 - p), math::mul(want.to_light, p));
        k.lit = Lit { to_light: math::raise(d), darkness: k.lit.darkness * (1.0 - p) + want.darkness * p };
    } else {
        k.lit = want;
    }
    k.c = c;
    k.seen = FRAME;
    k.lit
}
