//! Module char_harm: a spell that hits a character: get_hit_by_spell (the direct hits) and spell_apply_hit_effects (the hits
//! prepared by spell_prepare_cast: combat skills, effects and missiles, multiplayer).
//!
//! get_hit_by_spell is split by spell group; the groups keep the C++'s order of calls and of random draws. `preloaded`
//! is an int that is only tested.

use super::ffi::*;
use super::layout::*;
use super::life::*;
use super::maths;
use super::stats::*;
use super::status::*;
use crate::glue::{ceil_i32, cvtt};
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut, null_mut};

/// The call's arguments and what is worked out before the switch.
struct Hit {
    c: Ch,
    src: Ch,
    spell: i32,
    source: i32,
    pos: *mut vector3,
    orient: *mut matrix,
    source_type: i32,
    item: *mut ItemType,
    power: f32,
    preloaded: bool,
    lvl: i32,
    status: i32,
    mag: f32,
    resistance: f32,
}
/// What a spell's case leaves for the end of the function.
struct Out {
    count: i32,
    die: i32,
    amount: f32,
    wince: i32,
    play_fx: bool,
    use_resist: bool,
    retaliate: bool,
    /// The leech (0x3e, fix G100) has dealt its amount: no roll, no add_hp.
    drained: bool,
}

impl Hit {
    #[inline(always)]
    unsafe fn info(&self) -> *mut SpellInfo {
        sp(self.spell)
    }
    #[inline(always)]
    unsafe fn src_level(&self) -> i32 {
        (*self.src).level as i32
    }
    #[inline(always)]
    unsafe fn src_species(&self) -> i32 {
        (*(*self.src).info).species
    }
    /// The dice of the spell's table entry, as damage.
    #[inline(always)]
    unsafe fn damage_die(&self) -> i32 {
        (*self.info()).die.wrapping_neg()
    }
    /// The hit effect's file: the preloaded one, or spell_get_hit_effect's.
    unsafe fn effect(&self) -> *const c_char {
        if self.preloaded {
            (*self.info()).hit_effect
        } else {
            char_harm_p_spell_get_hit_effect(self.spell)
        }
    }
    /// One frand() against the resistance; the spell misses when it returns true. The draw is always made.
    unsafe fn resisted(&self) -> bool {
        let roll = char_harm_w_frand();
        No_resist == 0 && roll < self.resistance
    }
    /// status_effect_add with the spell when it is preloaded, else with -1 (no effect object).
    unsafe fn add_status(&self, ms: i32, value: f32, permanent: bool) {
        let spell = if self.preloaded { self.spell } else { -1 };
        rs_char_harm_status_effect_add(self.c, self.status, ms, spell, value, (*self.src).handle, permanent);
    }
    /// The same spell context, another spell (the spells made of others); never preloaded.
    unsafe fn sub(&self, spell: i32) {
        rs_char_harm_get_hit_by_spell(self.c, spell, self.source, self.pos, self.orient, self.source_type, self.item, self.power, 0);
    }
    unsafe fn flinch_if_idle(&self) {
        char_harm_w_flinch_if_idle(addr_of_mut!((*self.c).combat), 2);
    }
    unsafe fn set_timer(&self, fx: i32) {
        char_harm_w_spell_effect_obj_set_timer((*self.src).handle, fx, self.pos, (*self.c).layer, addr_of!((*self.c).orient));
    }
}

/// The spell's level by the source type; None: the call does nothing more.
unsafe fn spell_level(src: Ch, spell: i32, source_type: i32, item: *mut ItemType) -> Option<i32> {
    let level = (*src).level as i32;
    Some(match source_type {
        0 | 8 => level,
        6 => {
            let div = match spell {
                0x00 => 3.0,
                0x04 => 4.0,
                _ => 2.0,
            };
            maths::chain_level((*src).level, div, (*src).combat.chain_count)
        }
        7 => 100,
        1 => {
            let l = (*(*src).info).special_arg as i32;
            if l <= 0 {
                level
            } else {
                l
            }
        }
        2 => {
            let l = (*(*src).info).reflex_arg as i32;
            if l == 0 {
                level
            } else {
                l
            }
        }
        3 => {
            char_harm_w_print(c"Item special\n".as_ptr());
            let e = if item.is_null() { null_mut() } else { (*ItemType::weapon(item)).triggered_effect };
            if e.is_null() {
                char_harm_w_print(c"Item special failure 2!\n".as_ptr());
                return None;
            }
            char_harm_w_print(c"Item special item found!\n".as_ptr());
            let l = *at::<i32>(e, 8);
            if l == 0 {
                char_harm_w_print(c"Item special failure 1!\n".as_ptr());
                (*src).level as i32
            } else {
                l
            }
        }
        4 => {
            let e = if item.is_null() { null_mut() } else { (*item).armour_triggered_effect };
            if e.is_null() {
                return None;
            }
            let l = *at::<i32>(e, 8);
            char_harm_w_print(c"Reflex abil\n".as_ptr());
            if l == 0 {
                level
            } else {
                l
            }
        }
        5 => {
            let e = if item.is_null() { null_mut() } else { (*item).charge_effect };
            if e.is_null() {
                return None;
            }
            let l = *at::<i32>(e, 0xc);
            if l <= 0 {
                level
            } else {
                l
            }
        }
        _ => return None,
    })
}

/// The statuses a cure (spell 1) ends.
const CURED: [i32; 9] = [ST_BLIND, ST_SILENCE, ST_CURSE, ST_SLEEP, ST_PARALYZE, ST_POISON, ST_CRIPPLE, ST_SLOW, ST_ICE_COFFIN];
/// Spell 0x67: the spells and the statuses they give.
const MANY_SPELLS: [i32; 5] = [0x3d, 7, 0x3c, 8, 0x17];
const MANY_STATUS: [i32; 5] = [ST_PARALYZE, ST_BLIND, ST_POISON, ST_SILENCE, ST_CURSE];

/// The spells that give one status.
unsafe fn status_spell(h: &Hit, o: &mut Out) {
    let (c, src, spell) = (h.c, h.src, h.spell);
    let offensive = (*h.info()).flags & SPELL_OFFENSIVE != 0;
    o.play_fx = false;
    if spell == 0x17 && (*src).flags & 0x800 == 0 {
        // The curse's effect, turned towards the caster.
        let (a, b) = (addr_of!((*src).pos).read(), addr_of!((*c).pos).read());
        let mut dir = vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z };
        char_harm_p_normalize(&mut dir);
        let mut mat = matrix::default();
        char_harm_p_set_from_forward(&mut mat, &dir);
        let fx = if h.preloaded {
            attach((*sp(0x17)).hit_effect, c)
        } else {
            char_harm_w_print(c"Preloaded curse\n".as_ptr());
            attach(char_harm_p_spell_get_hit_effect(spell), c)
        };
        let f = char_harm_w_obj_from_handle_b(fx);
        if !f.is_null() {
            at::<matrix>(f, FX_ORIENT).write(mat);
        }
    }
    if No_resist == 0 && offensive {
        // `<=` here, and no draw for a spell that is not offensive.
        if char_harm_w_frand() <= h.resistance {
            if !(*h.info()).hit_effect.is_null() && spell != 0x17 && spell != 0x24 && (*src).flags & 0x800 == 0 {
                attach(h.effect(), c);
            }
            return;
        }
    }
    let duration = match h.src_species() {
        0xc3 => cvtt(h.src_level() as f64 * 3.0 * 1000.0),
        0xb6 => cvtt(h.src_level() as f64 * 4.0 * 1000.0),
        _ => char_harm_p_spell_get_duration_ms(spell, h.lvl),
    };
    let value = char_harm_p_status_effect_modifier(h.status, h.lvl);
    if char_harm_w_spell_target_value(c, spell) > 0.01 {
        let with = if (h.source_type == 0 && (*src).ai.mode_target != spell) || !h.preloaded { -1 } else { spell };
        rs_char_harm_status_effect_add(c, h.status, duration, with, value, (*src).handle, h.source_type == 7);
        if offensive && spell != 0x24 {
            o.wince = 0x81;
        }
    }
}

/// Spell 0x67: five statuses, each with its own roll.
unsafe fn many_statuses(h: &Hit, o: &mut Out) {
    o.play_fx = false;
    for i in 0..5 {
        let sub = *MANY_SPELLS.as_ptr().add(i);
        if No_resist == 0 && (*h.info()).flags & SPELL_OFFENSIVE != 0 && char_harm_w_frand() < h.resistance {
            continue;
        }
        let length = char_harm_p_spell_get_duration_ms(sub, h.lvl);
        let status = *MANY_STATUS.as_ptr().add(i);
        let value = char_harm_p_status_effect_modifier(status, h.lvl);
        if char_harm_w_spell_target_value(h.c, sub) > 0.01 {
            o.wince = 0x81;
            rs_char_harm_status_effect_add(h.c, status, length, if h.preloaded { sub } else { -1 }, value, (*h.src).handle, false);
        }
    }
}

/// The fire, ice and energy missiles, and the jade dragon's breath on a boss.
unsafe fn missile_spell(h: &Hit, o: &mut Out) {
    o.retaliate = true;
    o.play_fx = false;
    o.count = h.lvl;
    if h.source_type == 0 {
        if h.spell == 0x19 {
            o.count = maths::skilled_dice(o.count, rs_char_harm_get_skill(h.src, SKILL_FIRE));
        } else if h.spell == 0x20 {
            o.count = maths::skilled_dice(o.count, rs_char_harm_get_skill(h.src, SKILL_ICE));
        }
    }
    o.die = h.damage_die();
    h.flinch_if_idle();
    if h.preloaded {
        let fx = char_harm_w_fx_add_effect((*h.info()).hit_effect, h.pos, h.orient, 1);
        if h.spell == 0x1a && fx != -1 {
            h.set_timer(fx);
        }
    } else {
        char_harm_w_print(c"Trying to get_hit_by_spell by an invalid method!!\n".as_ptr());
        char_harm_w_fx_add_effect(char_harm_p_spell_get_hit_effect(h.spell), h.pos, h.orient, 1);
    }
}

/// Spell 0x18 on anyone but a boss: half the hit points, at once (the roll after it has no dice).
unsafe fn jade_breath(h: &Hit, o: &mut Out) {
    o.retaliate = true;
    o.play_fx = false;
    o.use_resist = false;
    h.flinch_if_idle();
    char_harm_w_fx_add_effect(h.effect(), h.pos, h.orient, 1);
    let dmg = (*h.c).hp * 0.5;
    let mut text = [0 as c_char; 64];
    sprintf!(text.as_mut_ptr(), c"jade dmg: %d\n".as_ptr(), cvtt(w(dmg)));
    char_harm_w_print(text.as_ptr());
    rs_char_harm_add_hp(h.c, -dmg, h.source, 1, false);
}

/// The other dragons' breath: 0x4e knocks down, 0x38 only places the effect, 0x39 has none.
unsafe fn dragon_breath(h: &Hit, o: &mut Out) {
    o.retaliate = true;
    o.play_fx = false;
    o.count = 3;
    o.die = h.damage_die();
    h.flinch_if_idle();
    if h.spell == 0x39 {
        return;
    }
    let fx = char_harm_w_fx_add_effect(h.effect(), h.pos, h.orient, 1);
    if h.preloaded {
        if fx == -1 {
            return;
        }
        h.set_timer(fx);
    }
    if h.spell == 0x4e {
        let stun = char_harm_w_random_stun_duration();
        char_harm_w_ai_knock_down(ai_of(h.c), stun);
    }
}

/// Spells 0x0c, 0x54, 0x57 and 0x65: death; a monster's equipment goes with it.
unsafe fn death_spell(h: &Hit, o: &mut Out) {
    let c = h.c;
    o.retaliate = true;
    o.play_fx = h.spell == 0x65;
    if (*c).type_ == 9 || (*c).flags & 0x40 != 0 {
        return;
    }
    if h.resisted() {
        if h.spell == 0x65 {
            rs_char_harm_get_hit_by_spell(c, 0x67, h.source, null_mut(), null_mut(), 0, null_mut(), 0.0, 0);
        }
        return;
    }
    if h.spell == 0x54 {
        o.play_fx = true;
    }
    o.count = ceil_i32((*c).hp);
    o.die = 0;
    o.use_resist = false;
    if (*c).type_ != 7 {
        for i in 0..9 {
            if !eq(c, i).is_null() {
                let it = char_harm_w_character_unequip_slot(c, i as i32, 1);
                char_harm_w_item_free(it);
            }
        }
    }
    o.wince = 0x82;
}

/// The level-scaled hit of the late bosses' spells: the dice count is level * k, no die.
unsafe fn level_hit(h: &Hit, o: &mut Out, k: i32) {
    o.count = h.src_level().wrapping_mul(k);
    o.die = 0;
    o.wince = 0x82;
}

/// One spell's case. False: the function ends here (0x49). The C++ also stores an `amount` in several cases
/// (0x3e before the fix, 0x40-0x42, 0x66, 0x68, 0x69, 0x6a, 0x6b, 0x0c ...) that the roll overwrites: left out.
unsafe fn spell_case(h: &Hit, o: &mut Out) -> bool {
    let (c, src, spell) = (h.c, h.src, h.spell);
    match spell {
        0x0f => {
            o.retaliate = true;
            o.count = h.lvl;
            if h.source_type == 0 {
                o.count = maths::skilled_dice(o.count, rs_char_harm_get_skill(src, SKILL_ENERGY));
            }
            o.die = h.damage_die();
            o.wince = 0x82;
        }
        0x00 | 0x04 => {
            o.count = h.lvl;
            o.die = (*h.info()).die;
        }
        0x01 => {
            for s in CURED {
                rs_char_harm_status_effect_cure(c, s, h.lvl >= 100, false);
            }
        }
        0x49 => {
            let ms = match h.src_species() {
                0x59 => 3000,
                0x57 => 8000,
                _ => 5000,
            };
            rs_char_harm_status_effect_add(c, ST_PARALYZE, ms, spell, 0.0, (*src).handle, false);
            return false;
        }
        0x02 | 0x06 | 0x07 | 0x08 | 0x10 | 0x13 | 0x15 | 0x16 | 0x17 | 0x22 | 0x24 | 0x25 | 0x3c | 0x3d | 0x43 | 0x50 | 0x55 | 0x56
        | 0x58 | 0x59 | 0x5a => status_spell(h, o),
        0x67 => many_statuses(h, o),
        0x21 => {
            o.die = h.damage_die();
            o.count = h.lvl;
        }
        0x0b => {
            let ms = char_harm_p_spell_get_duration_ms(0x0b, h.lvl);
            o.play_fx = false;
            let value = if game_flags & GF_SINGLE_PLAYER != 0 && h.lvl >= 50 { 1.0 } else { 0.0 };
            h.add_status(ms, value, false);
        }
        0x0e => {
            let ms = char_harm_p_spell_get_duration_ms(0x0e, h.lvl);
            o.play_fx = false;
            h.add_status(ms, 0.0, false);
        }
        0x19 | 0x1a | 0x20 | 0x4d | 0x5b => missile_spell(h, o),
        0x18 => {
            if (*c).type_ == 9 || (*c).flags & 0x40 != 0 {
                missile_spell(h, o);
            } else {
                jade_breath(h, o);
            }
        }
        0x4e | 0x38 | 0x39 => dragon_breath(h, o),
        0x40 | 0x41 | 0x42 => {
            o.count = h.lvl;
            o.play_fx = false;
        }
        0x3e => {
            o.play_fx = false;
            if h.resisted() {
                return true;
            }
            // FIXED_BUILD: G100 LeechDrain: the amount goes from this character to the caster; no roll follows.
            let amount = (w(h.power) * w(0.05) * h.lvl as f64) as f32;
            if amount > 0.0 {
                rs_char_harm_add_hp(c, -amount, h.source, 0, false);
                let drainer = char_harm_w_living_from_handle(h.source);
                if !drainer.is_null() && drainer != c {
                    rs_char_harm_add_hp(drainer, amount, h.source, 0, false);
                }
                o.amount = -amount;
            }
            o.drained = true;
        }
        0x3f => {
            o.play_fx = false;
            if !h.resisted() {
                rs_char_harm_add_ap(c, (-w(h.power) * w(0.05) * h.lvl as f64) as f32);
            }
        }
        0x44 => {
            o.play_fx = false;
            if !h.resisted() {
                rs_char_harm_add_ap(c, h.lvl.wrapping_neg() as f32);
            }
        }
        0x3a => {
            o.play_fx = false;
            if !h.resisted() {
                char_harm_w_ai_disable_2f(ai_of(c));
            }
        }
        0x3b => {
            o.play_fx = false;
            if !h.resisted() {
                let ms = char_harm_w_rand_int_range(3000, 7000);
                char_harm_w_ai_knock_down(ai_of(c), ms);
            }
        }
        0x4c => {
            o.play_fx = false;
            if !h.resisted() {
                rs_char_harm_status_effect_add(c, ST_PARALYZE, 180000, if h.preloaded { 0x4c } else { -1 }, 0.0, -1, false);
            }
        }
        0x1c | 0x1e | 0x4f | 0x64 => {
            o.count = h.lvl;
            o.die = if h.src_species() == 0x58 { -10 } else { h.damage_die() };
            o.wince = 0x82;
            o.play_fx = false;
            o.retaliate = true;
        }
        0x11 => {
            o.play_fx = false;
            o.retaliate = true;
            if h.resisted() {
                return true;
            }
            let mut leech = if char_harm_w_frand() < 0.05 { (*c).ap as i32 } else { maths::leech((*c).ap, h.lvl) };
            if leech < 0 {
                leech = 0;
            }
            rs_char_harm_add_ap(c, leech.wrapping_neg() as f32);
            let mut gain = leech as f32;
            if !(gain < 20.0) {
                gain = 20.0;
            }
            rs_char_harm_add_ap(src, gain);
            rs_char_harm_play_flinch(c, 0x82);
        }
        0x03 | 0x05 | 0x69 => {
            if spell == 0x69 && (*c).type_ != 7 {
                level_hit(h, o, 7);
                return true;
            }
            o.play_fx = false;
            rs_char_harm_resurrect(c);
            (*c).hp = match spell {
                5 => rs_char_harm_get_max_stat(c, 0) as f32,
                0x69 => {
                    let mut heal = (*src).level as f32 * 2.0;
                    if !(heal > (*c).hp) {
                        heal = (*c).hp;
                    }
                    let max = rs_char_harm_get_max_stat(c, 0) as f32;
                    if !(heal < max) {
                        heal = max;
                    }
                    heal
                }
                _ => 1.0,
            };
        }
        0x68 => {
            o.retaliate = true;
            o.play_fx = false;
            level_hit(h, o, 20);
            char_harm_w_fx_add_effect((*h.info()).hit_effect, h.pos, h.orient, 1);
        }
        0x6a => {
            for s in [0x17, 7, 8, 0x3c] {
                h.sub(s);
            }
            level_hit(h, o, 10);
            o.play_fx = has_any(c, [ST_CURSE, ST_BLIND, ST_SILENCE, ST_POISON]);
        }
        0x6b => {
            if (*c).type_ == 7 {
                for s in [0x16, 0x13, 2, 0x10] {
                    h.sub(s);
                }
                o.play_fx = has_any(c, [ST_FAITH, ST_BLESS, ST_REGEN, ST_POWER]);
            } else {
                o.play_fx = false;
                level_hit(h, o, 8);
            }
        }
        0x66 => {
            o.retaliate = true;
            o.play_fx = false;
            if h.resisted() {
                return true;
            }
            o.count = h.lvl;
            o.die = h.damage_die();
        }
        0x0c | 0x54 | 0x57 | 0x65 => death_spell(h, o),
        0x0d => {
            if !h.resisted() && (*c).level > 1 {
                (*c).level -= 1;
                char_harm_w_scale_stats_to_level(c);
            }
        }
        _ => {}
    }
    true
}

unsafe fn has_any(c: Ch, ids: [i32; 4]) -> bool {
    for id in ids {
        if rs_char_harm_has_status(c, id) {
            return true;
        }
    }
    false
}

/// 0x45dea0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_get_hit_by_spell(c: Ch, spell: i32, source: i32, pos: *mut vector3, orient: *mut matrix,
                                                       source_type: i32, item: *mut ItemType, power: f32, preloaded: i32) {
    hit(C_GET_HIT);
    if crate::friendly_fire::spares_spell(c.cast(), spell, (*sp(spell)).flags & SPELL_OFFENSIVE != 0, source) { return; } // round 19: friendly fire
    if ((*c).flags & CF_DEAD != 0 || (*c).hp <= 0.0) && spell != 5 && spell != 3 && spell != 0x69 {
        return;
    }
    // Nothing once the whole party is dead.
    let head = addr_of_mut!(party_list);
    let mut p = (*head).next;
    while p != head {
        let who = char_harm_w_living_from_handle((*p).handle);
        if !who.is_null() && (*who).flags & CF_DEAD == 0 {
            break;
        }
        p = (*p).next;
    }
    if p == head {
        return;
    }
    if char_harm_w_serpent_part_on_hit(c) != 0 {
        return;
    }
    if (*c).type_ == 9 {
        char_harm_w_boss_threat_add(c, 0.0, source, 0);
    }
    if spell == 0x48 {
        // SPELL_NIGHTMARE
        for s in [7, 8, 0x43] {
            rs_char_harm_get_hit_by_spell(c, s, source, pos, orient, source_type, item, power, 0);
        }
        if rs_char_harm_has_status(c, ST_BLIND) || rs_char_harm_has_status(c, ST_SILENCE) || rs_char_harm_has_status(c, ST_SLEEP) {
            attach((*sp(7)).hit_effect, c);
        }
        return;
    }
    let src = char_harm_w_living_from_handle(source);
    if src.is_null() {
        return;
    }
    let info = sp(spell);
    if (*info).flags & SPELL_OFFENSIVE != 0 && (*c).type_ == 7 && char_harm_p_get_team(src) != 0 {
        char_harm_w_combat_mode_set(1);
    }
    if (*info).distance > 0.0 && char_harm_p_distance(addr_of!((*c).pos), addr_of!((*src).pos)) > (*info).distance {
        return;
    }
    let lvl = match spell_level(src, spell, source_type, item) {
        Some(l) => l,
        None => return,
    };
    let status = char_harm_p_damage_type_to_status(spell);
    let hit_chance = if (*(*src).info).species == 0xb6 {
        ((*src).level as f64 * 2.0 / 100.0) as f32
    } else if spell == 0x50 && char_harm_p_ghost_stage() == 3 {
        0.5
    } else if source_type == 8 {
        0.3
    } else {
        (*info).hit_chance
    };
    let mag = rs_char_harm_get_resistance(c, 3);
    let resistance = maths::resistance(mag, lvl, hit_chance);
    let h = Hit { c, src, spell, source, pos, orient, source_type, item, power, preloaded: preloaded != 0, lvl, status, mag, resistance };
    let mut o = Out { count: 0, die: 0, amount: 0.0, wince: 0, play_fx: true, use_resist: true, retaliate: false, drained: false };
    if !spell_case(&h, &mut o) {
        return;
    }
    if !o.drained {
        o.amount = char_harm_w_spell_roll_amount(c, spell, o.count, o.die, if o.use_resist { mag } else { 0.0 });
        rs_char_harm_add_hp(c, o.amount, source, 0, false);
    }
    if o.amount < 0.0 && o.wince != 0 {
        rs_char_harm_play_flinch(c, o.wince);
    }
    if o.play_fx && !(*info).hit_effect.is_null() {
        attach(h.effect(), c);
    }
    if spell == 0x21 {
        let roll = char_harm_w_frand();
        if No_resist != 0 || !(roll <= h.mag) {
            let ms = char_harm_p_spell_get_duration_ms(0x21, lvl);
            h.add_status(ms, 0.0, false);
            rs_char_harm_play_flinch(c, 0x81);
        } else {
            h.flinch_if_idle();
        }
    }
    if o.retaliate {
        char_harm_w_ai_retaliate_on_hit(ai_of(c), source);
    }
}

// ---- spell_apply_hit_effects ------------------------------------------------------------------------------------------------
/// spell_hit's fields: the bit-field word (kind bits 1-6, the hit mask bits 7-28, the flinch bits 29-31) and the union.
impl SpellHit {
    #[inline(always)]
    unsafe fn kind(h: *mut Self) -> i32 {
        (((*h).bits << 25) as i32) >> 26
    }
    /// hit_mask & (1 << n)
    #[inline(always)]
    unsafe fn hits(h: *mut Self, n: i32) -> bool {
        ((*h).bits >> 7) & 0x3f_ffff & (1 << n) != 0
    }
    #[inline(always)]
    unsafe fn flinch(h: *mut Self) -> i32 {
        ((*h).bits >> 29) as i32
    }
    #[inline(always)]
    unsafe fn i(h: *mut Self, k: usize) -> i32 {
        *(addr_of!((*h).u) as *const i32).add(k)
    }
    #[inline(always)]
    unsafe fn f(h: *mut Self, k: usize) -> f32 {
        *(addr_of!((*h).u) as *const f32).add(k)
    }
}

/// What the spell's case decides about the sound and the effect.
struct Show {
    sound: bool,
    fx: bool,
    has_pos: bool,
    flinch: bool,
    at: vector3,
}

/// The spell's own part of a prepared hit. False: an unknown spell, nothing more happens.
unsafe fn apply_case(c: Ch, h: *mut SpellHit, origin: Ch, s: &mut Show) -> bool {
    let spell = (*h).spell;
    let main_hit = SpellHit::hits(h, 0);
    match spell {
        0x00 | 0x0c | 0x0d | 0x0f | 0x11 | 0x3e | 0x3f | 0x40 | 0x41 | 0x42 | 0x66 | 0x65 => {}
        0x02 | 0x06 | 0x07 | 0x08 | 0x0b | 0x0e | 0x10 | 0x13 | 0x15 | 0x16 | 0x22 | 0x24 | 0x25 | 0x3c | 0x3d | 0x4c => {
            if main_hit {
                let status = char_harm_p_damage_type_to_status(spell);
                if mp_is_host() {
                    rs_char_harm_status_effect_add(c, status, SpellHit::i(h, 0), spell, SpellHit::f(h, 1), (*h).source, false);
                }
                if (*sp(spell)).flags & SPELL_OFFENSIVE != 0 && spell != 0x24 {
                    s.flinch = true;
                }
            } else if spell == 0x24 {
                s.fx = false;
            }
        }
        0x01 => {
            if mp_is_host() && main_hit {
                let force = SpellHit::f(h, 1) != 0.0;
                for id in CURED {
                    rs_char_harm_status_effect_cure(c, id, force, false);
                }
            }
        }
        0x17 => {
            for n in 0..6 {
                if SpellHit::i(h, n) == (*c).handle {
                    if SpellHit::hits(h, n as i32) {
                        if mp_is_host() {
                            rs_char_harm_status_effect_add(c, ST_CURSE, SpellHit::i(h, 6), spell, SpellHit::f(h, 7), (*h).source, false);
                        }
                        s.flinch = true;
                    } else {
                        s.fx = false;
                    }
                    break;
                }
            }
            s.sound = false;
        }
        0x18 | 0x19 | 0x1a | 0x20 | 0x4d | 0x4e | 0x5b => {
            if !(*h).pos.is_null() && !(*h).orient.is_null() {
                s.has_pos = true;
            }
        }
        0x21 => {
            if main_hit {
                s.flinch = SpellHit::f(h, 0) > 0.0 || SpellHit::i(h, 1) > 0;
            }
        }
        0x1c | 0x1e | 0x4f | 0x64 => {
            s.fx = false;
            s.sound = false;
        }
        0x3a => {
            if main_hit {
                char_harm_w_ai_disable_2f(ai_of(c));
            }
            s.fx = false;
            s.sound = false;
        }
        0x03 | 0x05 => {
            if main_hit {
                rs_char_harm_resurrect(c);
                (*c).hp = if spell == 5 { rs_char_harm_get_max_stat(c, 0) as f32 } else { 1.0 };
                if c == cur_character {
                    char_harm_w_hud_mode_reset();
                }
            }
            s.fx = false;
            s.sound = false;
        }
        0x3b => {
            if main_hit {
                let ms = char_harm_w_rand_int_range(3000, 7000);
                char_harm_w_ai_knock_down(ai_of(c), ms);
            }
            s.fx = false;
            s.sound = false;
        }
        0x04 => {
            s.at = addr_of!((*origin).pos).read();
            s.sound = c == origin;
        }
        0x67 => {
            for k in 0..5 {
                if SpellHit::i(h, k) != 0 {
                    rs_char_harm_status_effect_add(c, *MANY_STATUS.as_ptr().add(k), SpellHit::i(h, k), *MANY_SPELLS.as_ptr().add(k),
                                                   SpellHit::f(h, 5 + k), (*origin).handle, false);
                }
            }
        }
        _ => return false,
    }
    true
}

/// The hit effect of a prepared hit.
unsafe fn apply_fx(c: Ch, h: *mut SpellHit, origin: Ch, has_pos: bool) {
    let spell = (*h).spell;
    let effect = (*sp(spell)).hit_effect;
    if spell == 0x17 || spell == 0x1e {
        if !origin.is_null() {
            char_harm_w_fx_create_spell_effect_facing(spell, (*origin).handle, (*c).handle);
        }
    } else if has_pos {
        let fx = char_harm_w_fx_add_effect(effect, (*h).pos, (*h).orient, 1);
        if spell == 0x1a && mp_is_host() && fx != -1 {
            char_harm_w_spell_effect_obj_set_timer((*h).source, fx, (*h).pos, (*c).layer, addr_of!((*c).orient));
        }
    } else if spell != 0x1a {
        attach(effect, c);
    }
}

/// 0x460190. The flinch argument of flinch_if_idle is the hit's; only the host (never a single player) changes HP, AP and
/// statuses here.
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_spell_apply_hit_effects(c: Ch, h: *mut SpellHit) {
    hit(C_APPLY_HIT);
    let spell = (*h).spell;
    if ((*c).flags & CF_DEAD != 0 || (*c).hp <= 0.0) && spell != 5 && spell != 3 && spell != 0x69 {
        return;
    }
    let origin = char_harm_w_living_from_handle((*h).source);
    let mut s = Show { sound: true, fx: true, has_pos: false, flinch: false, at: addr_of!((*c).pos).read() };
    if !apply_case(c, h, origin, &mut s) {
        return;
    }
    if s.sound {
        char_harm_w_spell_play_hit_sound(spell, &s.at);
    }
    if s.fx && !(*sp(spell)).hit_effect.is_null() {
        apply_fx(c, h, origin, s.has_pos);
    }
    let variant = SpellHit::flinch(h);
    let flinch_if = |on: bool| {
        if on && variant != 0 {
            char_harm_w_flinch_if_idle(addr_of_mut!((*c).combat), variant);
        }
    };
    let amount = SpellHit::f(h, 0);
    match SpellHit::kind(h) {
        1 => {
            if mp_is_host() {
                rs_char_harm_add_hp(c, amount, (*h).source, 0, false);
            }
            flinch_if(amount < 0.0);
        }
        2 => {
            if mp_is_host() {
                rs_char_harm_add_ap(c, amount);
            }
            flinch_if(amount < 0.0);
        }
        3 | 5 => flinch_if(s.flinch),
        4 => {
            for k in 0..6 {
                if (*c).handle == SpellHit::i(h, k) && SpellHit::hits(h, k as i32) {
                    let a = SpellHit::f(h, 6 + k);
                    if mp_is_host() {
                        rs_char_harm_add_hp(c, a, (*h).source, 0, false);
                    }
                    flinch_if(a < 0.0);
                    break;
                }
            }
        }
        6 => {
            if SpellHit::hits(h, 0) {
                if mp_is_host() {
                    rs_char_harm_add_ap(c, -amount);
                    let ms = SpellHit::i(h, 1);
                    if ms as f32 > 0.0 {
                        rs_char_harm_status_effect_add(c, ST_SLEEP, ms, 0x21, 0.0, (*h).source, false);
                    }
                }
                flinch_if(s.flinch);
            }
        }
        7 => {
            if mp_is_host() {
                rs_char_harm_add_hp(c, amount, (*h).source, 0, false);
                rs_char_harm_add_hp(origin, SpellHit::f(h, 1), -1, 0, false);
            }
            flinch_if(amount < 0.0);
        }
        8 => {
            if (*c).level > 1 {
                (*c).level -= 1;
                char_harm_w_scale_stats_to_level(c);
            }
        }
        9 => {
            if SpellHit::hits(h, 0) {
                if mp_is_host() {
                    let taken = SpellHit::i(h, 0) as f32;
                    rs_char_harm_add_ap(c, -taken);
                    rs_char_harm_add_ap(origin, if taken < 20.0 { taken } else { 20.0 });
                }
                flinch_if(true);
            }
        }
        _ => {}
    }
    if mp_is_host() && (*sp(spell)).flags & SPELL_OFFENSIVE != 0 {
        char_harm_w_ai_retaliate_on_hit(ai_of(c), (*h).source);
    }
}
