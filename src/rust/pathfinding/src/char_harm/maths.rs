//! Module char_harm: the arithmetic, with host tests. Each expression of more than one operation is evaluated in f64 and
//! rounded once at the C++'s store (`-ffp-eval-method=double`).

use super::layout::vector3;
use crate::glue::{cvtt, sqrt_f64};

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// add_hp: `(float)max_hp - (hp - delta)`, what the hit point text shows when the gain is cut at the maximum.
pub fn overflow(max_hp: i32, hp: f32, delta: f32) -> f32 {
    (w(max_hp as f32) - (w(hp) - w(delta))) as f32
}

/// `(a - b).len_sq()`: the difference rounded per component, the sum rounded once.
pub fn dist_sq(a: vector3, b: vector3) -> f32 {
    let (x, y, z) = (w(a.x - b.x), w(a.y - b.y), w(a.z - b.z));
    (x * x + y * y + z * z) as f32
}

/// on_death: the victim's experience scaled by its level (sqrt(sqrt(r)) * r above 1).
pub fn death_xp(level: i16, info_level: i32, xp_gained: i32) -> f32 {
    let ratio = (level as f64 / info_level as f64) as f32;
    let scale = if ratio < 1.0 {
        ratio
    } else {
        let a = sqrt_f64(w(ratio)) as f32;
        (w(sqrt_f64(w(a)) as f32) * w(ratio)) as f32
    };
    (xp_gained as f64 * w(scale)) as f32
}

/// on_death: one member's share, at most 2^31.
pub fn xp_share(total: f32, n: i32) -> f32 {
    let share = (w(total) / n as f64) as f32;
    if !(share < 2147483648.0) {
        return 2147483648.0;
    }
    share
}

/// `(1 - res) * v`.
pub fn resisted(v: f32, res: f32) -> f32 {
    ((1.0 - w(res)) * w(v)) as f32
}

/// update_regen_and_status: 5% of the maximum AP times the items' factor, at least 1.
pub fn regen_amount(mult: f32, max_ap: i32) -> i32 {
    let v = cvtt(w(mult) * w(0.05) * max_ap as f64);
    if 1 > v {
        1
    } else {
        v
    }
}

/// The light level of the floor's light map sample.
pub fn light_level(r: u8, g: u8, b: u8) -> f32 {
    let v = ((r as f64 + g as f64 + b as f64) / 3.0) as f32;
    (v / 255.0) * 0.55
}

/// is_badly_hurt: `max * 0.3f > hp`, the product not rounded.
pub fn below_30_percent(max_hp: i32, hp: f32) -> bool {
    max_hp as f64 * w(0.3) > w(hp)
}

/// get_skill: steps of 0.05, at least 0.05.
pub fn skill_step(r: f32) -> f32 {
    let r = (cvtt((w(r) + w(0.025)) * 20.0) as f64 * w(0.05)) as f32;
    if r <= 0.05 {
        return 0.05;
    }
    r
}

/// get_resistance of magic: `skill_part + equip - curse + lv`, lv = level * 0.02f rounded first.
pub fn magic_resist(skill_part: f32, equip: f32, curse: f32, level: i16) -> f32 {
    let lv = (level as f64 * w(0.02)) as f32;
    (w(skill_part) + w(equip) - w(curse) + w(lv)) as f32
}

/// get_hit_by_spell, source type 6: `(int)((int)(level / div) * (chain * 0.15f + 1.0f))`.
pub fn chain_level(level: i16, div: f32, chain: i32) -> i32 {
    let l = cvtt(level as f64 / w(div));
    cvtt(l as f64 * (chain as f64 * w(0.15) + 1.0))
}

/// get_hit_by_spell: the chance to resist.
pub fn resistance(mag: f32, lvl: i32, hit_chance: f32) -> f32 {
    let r = ((0.5 + w(mag)) - lvl as f64 * w(0.04)) as f32;
    (1.0 - (1.0 - w(r)) * w(hit_chance)) as f32
}

/// `(int)(count * (skill + 1.0f))`: the dice of a caster's skill.
pub fn skilled_dice(count: i32, skill: f32) -> i32 {
    cvtt(count as f64 * (w(skill) + 1.0))
}

/// The AP a mind leech (0x11) takes: `(int)(ap * (lvl * 0.01f) + 0.5f)`, not below 0.
pub fn leech(ap: i16, lvl: i32) -> i32 {
    cvtt(ap as f64 * (lvl as f64 * w(0.01)) + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps() {
        assert_eq!(skill_step(0.01), 0.05);
        assert_eq!(skill_step(0.07), (w(0.05) * 1.0) as f32);
        assert_eq!(skill_step(0.08), (w(0.05) * 2.0) as f32);
        assert_eq!(regen_amount(1.0, 10), 1);
        assert_eq!(regen_amount(1.0, 100), 5);
    }
    #[test]
    fn xp() {
        assert_eq!(death_xp(5, 10, 100), 50.0);
        assert_eq!(death_xp(160, 10, 1), 32.0); // 16 * sqrt(sqrt(16))
        assert_eq!(xp_share(10.0, 4), 2.5);
        assert_eq!(xp_share(f32::NAN, 1), 2147483648.0);
    }
    #[test]
    fn spell_levels() {
        // The chain bonus is not rounded (D27208's value): 10 * 1.30000001788 is 13.
        assert_eq!(chain_level(30, 3.0, 2), 13);
        assert_eq!(leech(100, 50), 50);
        assert_eq!(resistance(0.0, 0, 1.0), 0.5);
        assert_eq!(overflow(100, 120.0, 50.0), 30.0);
    }
}
