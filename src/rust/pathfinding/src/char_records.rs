//! Round 11 of the parallel Rust port (2026-12-19): the module char_records, the record functions of
//! game/living_entity.cpp (0x44ddb0-0x463080): a character's creation (`init`) and end (`deinit`), name, experience
//! and the rings', loot, team, speech and floating text, hero models and textures, and the LENT save record.
//! 29 functions; notes: src/rust/notes/char_records.md; glue: src/decomp/modern/rust_char_records.cpp.
//!
//! - `layout`: the `#[repr(C)]` mirrors of the records (shared with char_harm and char_motion, which keep copies).
//! - `maths`: the float expressions, evaluated in f64 and rounded where the C++ stores (`-ffp-eval-method=double`).
//! - `game`: the functions. The data stays C++'s; every call out goes through a `char_records_*` shim of the glue.

pub mod layout;

pub mod maths {
    use super::layout::vector3;
    use crate::glue::{cvtt, sqrt_f64};

    #[inline(always)]
    fn w(x: f32) -> f64 {
        x as f64
    }
    /// The C++'s inline round_to_step: `(float)(int)((x + step * 0.5f) / step) * step`.
    #[inline]
    pub fn round_to_step(x: f32, step: f32) -> f32 {
        (w(cvtt((w(x) + w(step) * 0.5) / w(step)) as f32) * w(step)) as f32
    }
    /// scale_stats_to_level: (hp_mult, ap_mult) of a character's level over its char_info's.
    #[inline]
    pub fn level_mults(level: i32, info_level: i32) -> (f32, f32) {
        let hp = (w(level as f32) / w(info_level as f32)) as f32;
        let ap = if hp < 1.0 { hp } else { (w(sqrt_f64(w(hp)) as f32) * w(hp)) as f32 };
        (hp, ap)
    }
    /// `round_to_step(stat * mult, 1.0f)`: the product is an argument, so it is rounded to float first.
    #[inline]
    pub fn scaled_hp(stat: i16, mult: f32) -> f32 {
        round_to_step((w(stat as f32) * w(mult)) as f32, 1.0)
    }
    /// `min((int)(stat * mult + 0.5f), 0x7fff)` as a short.
    #[inline]
    pub fn scaled_ap(stat: i16, mult: f32) -> i16 {
        let v = cvtt(w(stat as f32) * w(mult) + 0.5);
        (if v < 0x7fff { v } else { 0x7fff }) as i16
    }
    /// One skill level: scaled, clamped to 0..100, rounded to the nearest.
    #[inline]
    pub fn scaled_skill(level: u8, mult: f32) -> u8 {
        let mut sk = (w(level as f32) * w(mult)) as f32;
        if 0.0 > sk {
            sk = 0.0;
        }
        if 100.0 < sk {
            sk = 100.0;
        }
        cvtt(w(sk) + 0.5) as u8
    }
    /// add_xp: `(int)((float)(xp * 2) * skill)`.
    #[inline]
    pub fn ring_share(xp: i32, skill: f32) -> i32 {
        cvtt(w(xp.wrapping_mul(2) as f32) * w(skill))
    }
    /// monster_drop_loot: `(int)(frand() * level * 10.0f) + 1`.
    #[inline]
    pub fn gold(frand: f32, level: i16) -> i32 {
        cvtt(w(frand) * w(level as f32) * 10.0).wrapping_add(1)
    }
    /// monster_drop_loot: the second draw times 100, as a float.
    #[inline]
    pub fn percent(frand: f32) -> f32 {
        (w(frand) * 100.0) as f32
    }
    /// monster_drop_loot: the roll, mirrored when the second draw's whole percent is odd, minus 0.01f.
    #[inline]
    pub fn roll(frand: f32, t: f32) -> f32 {
        let mut r = frand;
        if cvtt(w(t)) % 2 != 0 {
            r = (1.0 - w(r)) as f32;
        }
        (w(r) - w(0.01f32)) as f32
    }
    /// `(int)(x * 100.0f)` (the loot's printf).
    #[inline]
    pub fn whole_percent(x: f32) -> i32 {
        cvtt(w(x) * 100.0)
    }
    /// `0.5f - frand()` as the argument of vector3::operator*.
    #[inline]
    pub fn scatter(frand: f32) -> f32 {
        (0.5 - w(frand)) as f32
    }
    /// `p += v * s`: the product's components are rounded to float, then the sums.
    #[inline]
    pub fn add_scaled(p: vector3, v: vector3, s: f32) -> vector3 {
        add(p, vector3 { x: (w(v.x) * w(s)) as f32, y: (w(v.y) * w(s)) as f32, z: (w(v.z) * w(s)) as f32 })
    }
    /// `p += v`.
    #[inline]
    pub fn add(p: vector3, v: vector3) -> vector3 {
        vector3 { x: (w(p.x) + w(v.x)) as f32, y: (w(p.y) + w(v.y)) as f32, z: (w(p.z) + w(v.z)) as f32 }
    }
    /// `p -= v`.
    #[inline]
    pub fn sub(p: vector3, v: vector3) -> vector3 {
        vector3 { x: (w(p.x) - w(v.x)) as f32, y: (w(p.y) - w(v.y)) as f32, z: (w(p.z) - w(v.z)) as f32 }
    }
    /// `v + s`: a scalar on every component (the original's `rvec + 0.5f` at a hand without a tag).
    #[inline]
    pub fn plus_scalar(v: vector3, s: f32) -> vector3 {
        vector3 { x: (w(v.x) + w(s)) as f32, y: (w(v.y) + w(s)) as f32, z: (w(v.z) + w(s)) as f32 }
    }
    /// `level / 100.0f`.
    #[inline]
    pub fn lock_chance(level: i16) -> f32 {
        (w(level as f32) / 100.0) as f32
    }
    /// `y += 0.2f`.
    #[inline]
    pub fn raise(y: f32) -> f32 {
        (w(y) + w(0.2f32)) as f32
    }
}

#[cfg(not(test))]
pub mod game;
#[cfg(not(test))]
pub mod shims;

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn steps_and_levels() {
        assert_eq!(round_to_step(10.5, 1.0), 11.0);
        assert_eq!(round_to_step(10.49, 1.0), 10.0);
        assert_eq!(level_mults(1, 2), (0.5, 0.5));
        assert_eq!(level_mults(8, 2), (4.0, 8.0));
        assert_eq!(scaled_ap(30000, 2.0), 0x7fff);
        assert_eq!(scaled_skill(60, 2.0), 100);
        assert_eq!(scaled_skill(5, 0.5), 3);
        assert_eq!(scaled_skill(0, f32::NAN), 0);
    }

    #[test]
    fn loot() {
        assert_eq!(gold(0.0, 50), 1);
        assert_eq!(gold(0.5, 4), 21);
        assert!((roll(0.25, 2.5) - 0.24).abs() < 1e-6);
        assert!((roll(0.25, 3.5) - 0.74).abs() < 1e-6);
        assert_eq!(ring_share(i32::MAX, 1.0), -2);
        assert_eq!(lock_chance(50), 0.5);
    }
}
