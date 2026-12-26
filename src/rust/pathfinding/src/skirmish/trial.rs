//! A stand-in for the player, for the tests only (agent commands `skirmish play`, `cast`, `near`): orders to the leader through the goals that a click
//! and a quick button give (rs_ai_add_attack, rs_ai_add_cast_*). Works in the story too, for the friendly fire tests. Nothing here runs unless asked.
use super::battle::Ch;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{addr_of, addr_of_mut};
use crate::char_records::layout::{ai_state, vector3};

#[allow(clashing_extern_declarations)]
extern "C" {
    static mut cur_character: *mut u8;
    static mut spells: u8;
    fn rs_ai_add_travel(s: *mut ai_state, p: *mut vector3, layer: i32, priority: i32, walk: bool) -> i32;
    fn rs_ai_add_attack(s: *mut ai_state, t: Ch, priority: i32) -> i32;
    fn rs_ai_add_cast_spell(s: *mut ai_state, spell: i32, priority: i32) -> i32;
    fn rs_ai_add_cast_at_target(s: *mut ai_state, spell: i32, t: Ch, priority: i32) -> i32;
    fn rs_ai_add_cast_at_point(s: *mut ai_state, spell: i32, p: *mut vector3, layer: i32, priority: i32) -> i32;
    fn rs_skill_spell_spell_is_usable(spell: i32, c: Ch, ignore_cost: bool) -> bool;
}
const ORDER: i32 = 999999;
/// Seconds between two orders: a person's pace.
const PACE: f32 = 1.5;
/// 0: nobody plays. 1: casts the strongest spell it can and never walks. 2: weapons only: the weakest foe near it, and a walk out of the fight when it is low.
static mut PLAYS: i32 = 0;
static mut CLOCK: f32 = 0.0;

unsafe fn away(a: Ch, b: Ch) -> f32 {
    let (x, z) = ((*a).pos.x - (*b).pos.x, (*a).pos.z - (*b).pos.z);
    crate::engine_misc::sqrtf_errno(x * x + z * z)
}
unsafe fn foes(me: Ch) -> Vec<(f32, Ch)> {
    let mut v: Vec<(f32, Ch)> = super::battle::living().into_iter()
        .filter(|&c| super::battle::alive(c) && crate::char_records::game::rs_char_records_is_enemy(me, c))
        .map(|c| (away(me, c), c)).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Casts as the quick button does: at a character, at the ground or just so, whatever the spell asks for.
unsafe fn cast(me: Ch, spell: i32, at: Option<Ch>) -> bool {
    let ai = addr_of_mut!((*me).ai);
    let flags = (addr_of!(spells) as *const u8).add(spell as usize * 0xa8 + 0x9c).cast::<u32>().read();
    match at {
        Some(t) if flags & 2 != 0 => rs_ai_add_cast_at_target(ai, spell, t, ORDER) != -1,
        Some(t) if flags & 4 != 0 => {
            let mut p = (*t).pos;
            rs_ai_add_cast_at_point(ai, spell, &mut p, (*t).layer, ORDER) != -1
        }
        None if flags & 6 != 0 => false,
        _ => rs_ai_add_cast_spell(ai, spell, ORDER) != -1,
    }
}

/// Once a frame of a fight: heal when low, a spell when it can, else the nearest foe.
pub unsafe fn frame(dt: f32) {
    if PLAYS == 0 {
        return;
    }
    CLOCK -= dt;
    let me = cur_character as Ch;
    if CLOCK > 0.0 || me.is_null() || !super::battle::alive(me) {
        return;
    }
    CLOCK = PACE;
    let foes = foes(me);
    let Some(&(d, t)) = foes.first() else { return };
    let low = (*me).hp < 0.4 * crate::char_harm::stats::rs_char_harm_get_max_stat(me.cast(), 0) as f32;
    if low && rs_skill_spell_spell_is_usable(0, me, false) && cast(me, 0, Some(me)) {
        return;
    }
    if PLAYS == 2 {
        if low && d < 6.0 && foes.len() > 1 {
            // away from those that are near, 10 m
            let (mut x, mut z) = (0.0, 0.0);
            for f in foes.iter().filter(|f| f.0 < 8.0) {
                x += (*me).pos.x - (*f.1).pos.x;
                z += (*me).pos.z - (*f.1).pos.z;
            }
            let long = crate::engine_misc::sqrtf_errno(x * x + z * z).max(0.1);
            let mut p = vector3 { x: (*me).pos.x + 10.0 * x / long, y: (*me).pos.y, z: (*me).pos.z + 10.0 * z / long };
            if rs_ai_add_travel(addr_of_mut!((*me).ai), &mut p, (*me).layer, ORDER, false) != -1 {
                CLOCK = 2.5;
                return;
            }
        }
        if !foes.iter().any(|f| f.0 < d + 4.0 && (*f.1).handle == (*me).ai.target) {
            let weak = foes.iter().filter(|f| f.0 < d + 4.0).min_by(|a, b| (*a.1).hp.total_cmp(&(*b.1).hp)).map_or(t, |f| f.1);
            rs_ai_add_attack(addr_of_mut!((*me).ai), weak, ORDER);
        }
        return;
    }
    // meteor storm, inferno, blizzard, fireball, lightning, icicle, fire arrow
    for (spell, reach, many) in [(0x1c, 9.0, 2), (0x1e, 4.5, 2), (0x23, 15.0, 2), (0x1a, 15.0, 1), (0x0f, 9.0, 1), (0x20, 15.0, 1), (0x19, 15.0, 1)] {
        if d < reach && foes.iter().filter(|f| f.0 < reach).count() >= many && rs_skill_spell_spell_is_usable(spell, me, false) && cast(me, spell, Some(t)) {
            return;
        }
    }
    if (*me).ai.target != (*t).handle {
        rs_ai_add_attack(addr_of_mut!((*me).ai), t, ORDER);
    }
}

pub unsafe fn command(cmd: &str, arg: &str, out: &mut dyn FnMut(String)) {
    if cmd == "play" {
        PLAYS = arg.trim().parse().unwrap_or(0);
        return out(format!("skirmish play {PLAYS}"));
    }
    let me = cur_character as Ch;
    if me.is_null() {
        return out("no leader".into());
    }
    match cmd {
        // cast SPELL [HANDLE | self]: the nearest foe without the second word; castby HANDLE SPELL ...: somebody else casts
        "cast" | "castby" => {
            let mut w = arg.split_whitespace();
            let me = if cmd == "cast" { me } else { w.next().and_then(|h| h.parse().ok()).map_or(me, |h| crate::objects::rs_living_from_handle(h) as Ch) };
            if me.is_null() {
                return out("nobody has this number".into());
            }
            let spell = w.next().and_then(|s| s.parse().ok()).filter(|s| (0..0x6c).contains(s));
            let at = match w.next() {
                Some("self") => Some(me),
                Some(h) => h.parse().ok().map(|h| crate::objects::rs_living_from_handle(h) as Ch).filter(|c| !c.is_null()),
                None => foes(me).first().map(|f| f.1),
            };
            (*me).ap = 500;
            match spell {
                Some(s) => out(format!("skirmish cast {s}: {}", if cast(me, s, at) { "ordered" } else { "not possible" })),
                None => out("skirmish cast SPELL [HANDLE | self]".into()),
            }
        }
        // strike CASTER SPELL TARGET: the spell's effect at once, without the caster's move (any spell by anybody, for the friendly fire table)
        "strike" => {
            let w: Vec<i32> = arg.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let [by, spell, at] = w[..] else { return out("skirmish strike CASTER SPELL TARGET".into()) };
            let (by, t) = (crate::objects::rs_living_from_handle(by) as Ch, crate::objects::rs_living_from_handle(at) as Ch);
            if by.is_null() || t.is_null() || !(0..0x6c).contains(&spell) {
                return out("skirmish strike: nobody has this number".into());
            }
            let mut p = (*t).pos;
            crate::object_life::spell::rs_object_life_spell_cast_execute(by.cast(), spell, at, addr_of_mut!(p).cast(), (*t).layer, 0, 0, 0);
            out(format!("skirmish strike {spell}: done"));
        }
        "slay" => match arg.trim().parse().ok().map(|h| crate::objects::rs_living_from_handle(h) as Ch).filter(|c| !c.is_null()) {
            Some(c) => _ = crate::char_harm::life::rs_char_harm_add_hp(c.cast(), -1e6, -1, 0, false),
            None => out("skirmish slay HANDLE".into()),
        },
        // refill: everybody has all hit points and no status
        "refill" => {
            for c in super::battle::living().into_iter().filter(|&c| super::battle::alive(c)) {
                for s in 0..18 {
                    crate::char_harm::status::rs_char_harm_status_effect_cure(c.cast(), s, true, false);
                }
                (*c).hp = crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), 0) as f32;
            }
        }
        // near [METRES]: everybody around the leader with side and hit points
        _ => {
            let reach: f32 = arg.trim().parse().unwrap_or(10.0);
            for c in super::battle::living() {
                let d = away(me, c);
                if d <= reach {
                    let burning: Vec<String> = (0..18).filter(|&s| crate::char_harm::status::rs_char_harm_has_status(c.cast(), s)).map(|s| format!("{s}")).collect();
                    out(format!("near {} type {} team {} hp {:.0} d {d:.1} target {} mode {}/{} at {:.1} {:.1} {:.1} status [{}] {}", (*c).handle, (*c).type_, (*c).team, (*c).hp, (*c).ai.target, (*c).ai.mode, (*c).ai.submode, (*c).pos.x, (*c).pos.y, (*c).pos.z,
                                burning.join(" "), super::battle::name_of(c)));
                }
            }
        }
    }
}
