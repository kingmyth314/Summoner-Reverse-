//! The agent's `battle` commands (round 19, 2026-12-25, src/rust/notes/r19-battle.md): two or more groups of creatures in the level that is
//! loaded, to try out the battle simulator. Not in the original. Reached only through agent mode (`[Debug] Agent=1`), and nothing here runs
//! until a `battle` command was given. The commands: docs/tools.md, `tools/agent.mjs`, `battle`.
//!
//! The fighters are ordinary creatures (`living_entity_create`, type 5; a boss species type 9): their AI, their fights and their deaths are
//! the game's own. What this file adds of its own is `hunt` (an idle fighter walks to the nearest enemy) and `awake` (no sleep far
//! from the hero), both off by default, and the measuring.
#![allow(static_mut_refs)]

use super::battle_plan::{formation, summary, widest};
use super::sys::{sqrtf, QueryPerformanceCounter, QueryPerformanceFrequency};
use crate::allocators::Mempool;
use crate::char_records::layout::{ai_state, char_info, matrix, vector3, Character};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;
use core::ffi::{c_char, c_int, CStr};
use core::ptr::{addr_of, addr_of_mut};

type Ch = *mut Character;

const CF_HIDDEN: u32 = 0x8;
const CF_DEAD: u32 = 0x80;
/// ai_state.flags: asleep until seen (ai_update_perception 0x472e80).
const AI_ASLEEP: u32 = 0x40;
const AI_COMBAT: i32 = 3;
const AI_IDLE: i32 = 1;
/// Character types: 4 friendly (never an enemy, never hurt), 5 creature (6 its corpse), 7 party, 9 boss (10 its corpse).
const TYPE_FRIEND: i32 = 4;
const TYPE_CREATURE: i32 = 5;
const TYPE_PARTY: i32 = 7;
const TYPE_BOSS: i32 = 9;
const POOL: usize = crate::characters::MAX_LIVING_ENTITIES;
const TEAMS: usize = 4;

#[allow(clashing_extern_declarations)]
extern "C" {
    static mut living_entity_pool: u8;
    static mut cur_character: *mut u8;
    static mut fx_count: c_int;
    static mut level_mempool: Mempool;
    static mut savegame_state: crate::data::levels_hand::game_level_scripts::savegame;
    fn rs_ai_add_travel(s: *mut ai_state, p: *mut vector3, layer: i32, priority: i32, walk: bool) -> i32;
    fn rs_characterinfo_charinfo_find_by_name(name: *const c_char) -> c_int;
}

/// One creature this module made. The handle tells whether the pool record still holds it.
#[derive(Clone, Copy)]
struct Fighter {
    c: Ch,
    handle: i32,
    /// The team it was made on (the game can change a character's own).
    team: usize,
    was_alive: bool,
}

struct Battle {
    fighters: Vec<Fighter>,
    /// Masks that replace `team_enemy_masks` for the fighters of a team.
    masks: [Option<u32>; TEAMS],
    hunt: bool,
    awake: bool,
    deaths: [u32; TEAMS],
    perf: Option<Perf>,
    ticks: u32,
}

static mut BATTLE: Option<Battle> = None;

unsafe fn battle() -> &'static mut Battle {
    BATTLE.get_or_insert_with(|| Battle {
        fighters: Vec::new(),
        masks: [None; TEAMS],
        hunt: false,
        awake: false,
        deaths: [0; TEAMS],
        perf: None,
        ticks: 0,
    })
}

// ---- small reads ----
unsafe fn text(p: *const i8) -> String {
    if p.is_null() {
        "?".into()
    } else {
        CStr::from_ptr(p as *const c_char).to_string_lossy().into_owned()
    }
}
unsafe fn hero() -> Ch {
    addr_of!(cur_character).read() as Ch
}
unsafe fn info_at(i: c_int) -> *mut char_info {
    (addr_of_mut!(crate::characterinfo::char_infos) as *mut u8).add(i as usize * size_of::<char_info>()) as *mut char_info
}
unsafe fn pool_at(i: usize) -> Ch {
    (addr_of_mut!(living_entity_pool) as *mut Character).add(i)
}
unsafe fn alive(c: Ch) -> bool {
    (*c).flags & (CF_DEAD | CF_HIDDEN) == 0 && (*c).hp > 0.0
}
/// Takes a creature out of the level: its pool record is free afterwards. `Character::deinit` (vtable slot 0) is the game's way. A C++ `delete`,
/// as in `monster_layout_load` (0x43ffb8..0x43ffbe: destructor, then operator delete), hands a record of the static pool to `free` and leaves
/// it in the living list: a crash (Observed 2026-12-25, this command's first form).
unsafe fn remove(c: Ch) {
    crate::char_records::game::rs_char_records_deinit(c);
}
/// The game's living list, as a vector (what a command does can change the list).
unsafe fn living() -> Vec<Ch> {
    let (mut o, end) = super::trace::living_first();
    let mut v = Vec::new();
    while !o.is_null() && o != end {
        v.push(o as Ch);
        o = (*(o as Ch)).live_next as *mut u8;
    }
    v
}
impl Fighter {
    /// The pool record still holds this creature (it may be a corpse).
    unsafe fn present(&self) -> bool {
        (*self.c).type_ != 0 && (*self.c).handle == self.handle
    }
    unsafe fn alive(&self) -> bool {
        self.present() && alive(self.c)
    }
}
fn dist_xz(a: &vector3, b: &vector3) -> f32 {
    unsafe { sqrtf((a.x - b.x) * (a.x - b.x) + (a.z - b.z) * (a.z - b.z)) }
}

// ---- the commands ----
/// battle spawn N KIND TEAM DX DZ [LEVEL] [SPACING] [LOOKDX LOOKDZ]: a block of N, its first row's middle at the hero + (DX, DZ), looking at the
/// hero (or at the hero + (LOOKDX, LOOKDZ)). KIND is a `battle kinds` name with ~ for spaces.
unsafe fn spawn(a: &[&str], out: &mut dyn FnMut(String)) {
    let me = hero();
    if me.is_null() {
        return out("battle spawn: no hero (no level loaded)".into());
    }
    let num = |i: usize, def: f32| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(def);
    if a.len() < 5 {
        return out("battle spawn N KIND TEAM DX DZ [LEVEL] [SPACING] [LOOKDX LOOKDZ]".into());
    }
    let (n, team) = (num(0, 0.0) as usize, num(2, 2.0) as usize);
    let (level, spacing) = (num(5, 1.0) as i32, num(6, 1.5));
    let kind = a[1].replace('~', " ");
    let ci = rs_characterinfo_charinfo_find_by_name(format!("{kind}\0").as_ptr() as *const c_char);
    if ci < 0 || team >= TEAMS {
        return out(format!("battle spawn: no such kind \"{kind}\" or team {team}"));
    }
    let free = (0..POOL).filter(|&i| (*pool_at(i)).type_ == 0).count();
    if n > free {
        return out(format!("battle spawn: {n} asked, {free} of {POOL} character slots free"));
    }
    let base = (*me).pos;
    let centre = vector3 { x: base.x + num(3, 0.0), y: base.y, z: base.z + num(4, 0.0) };
    // They look at the hero's place by default: two groups on two sides of the hero look at each other.
    let (mut fx, mut fz) = (base.x + num(7, 0.0) - centre.x, base.z + num(8, 0.0) - centre.z);
    let l = sqrtf(fx * fx + fz * fz);
    (fx, fz) = if l > 0.01 { (fx / l, fz / l) } else { (0.0, 1.0) };
    let orient = matrix {
        rvec: vector3 { x: fz, y: 0.0, z: -fx },
        uvec: vector3 { x: 0.0, y: 1.0, z: 0.0 },
        fvec: vector3 { x: fx, y: 0.0, z: fz },
    };
    let info = info_at(ci);
    let ty = if crate::boss_ai::rs_species_is_boss((*info).species) { TYPE_BOSS } else { TYPE_CREATURE };
    let mem = (*addr_of!(level_mempool)).offset;
    let t0 = now();
    let mut off_ground = 0;
    for i in 0..n {
        let (side, back) = formation(i, n, spacing);
        let pos = vector3 { x: centre.x + fz * side - fx * back, y: centre.y, z: centre.z - fx * side - fz * back };
        let c = crate::characters::rs_living_entity_create(ty, ci, addr_of!(pos).cast(), addr_of!(orient).cast(), true, (*me).layer, level,
                                                           0, false) as Ch;
        // The game looks for the ground 10 m up and down from the place it is given; the hero's height can be farther from it than that
        // (Rand-Grassland01: 10 m between its start and its widest ground).
        for dy in [-18.0, 18.0, -36.0, 36.0] {
            if (*c).ground_face != -1 {
                break;
            }
            (*c).pos.y = pos.y + dy;
            crate::char_motion::rs_char_motion_find_ground(c.cast());
            (*c).last_pos = (*c).pos;
            if (*c).ground_face == -1 {
                (*c).pos.y = pos.y;
            }
        }
        if (*c).ground_face == -1 {
            off_ground += 1;
        }
        match battle().masks[team] {
            Some(m) => crate::char_records::game::rs_char_records_set_team_mask(c, team as i32, m),
            None => crate::char_records::game::rs_char_records_set_team(c, team as i32),
        }
        crate::char_motion::rs_char_motion_set_ai_active(c.cast(), 1);
        battle().fighters.push(Fighter { c, handle: (*c).handle, team, was_alive: true });
    }
    out(format!("battle spawn: {n} x {} (kind {ci}, type {ty}) team {team} level {level} at {:.1} {:.1} {:.1}: {:.1} ms, {} KB of level memory{}",
                text((*info).name), centre.x, centre.y, centre.z, ms(now() - t0), ((*addr_of!(level_mempool)).offset - mem) / 1024,
                if off_ground != 0 { format!(", {off_ground} without ground below") } else { String::new() }));
}

/// battle mask TEAM MASK: whom the fighters of a team fight (bit n: team n), those there and those still to come.
unsafe fn mask(a: &[&str], out: &mut dyn FnMut(String)) {
    let (Some(team), Some(m)) = (a.first().and_then(|s| s.parse::<usize>().ok()), a.get(1).and_then(|s| u32::from_str_radix(s, 16).ok())) else {
        return out("battle mask TEAM MASK(hex)".into());
    };
    if team >= TEAMS {
        return out(format!("battle mask: no team {team}"));
    }
    battle().masks[team] = Some(m);
    let mut n = 0;
    for f in &battle().fighters {
        if f.team == team && f.present() {
            crate::char_records::game::rs_char_records_set_team_mask(f.c, team as i32, m);
            n += 1;
        }
    }
    out(format!("battle mask: team {team} fights {m:x}, {n} fighters set"));
}

/// battle party TEAM [MASK]: puts the party on a team (by default with that team's own mask).
unsafe fn party(a: &[&str], out: &mut dyn FnMut(String)) {
    let Some(team) = a.first().and_then(|s| s.parse::<usize>().ok()).filter(|&t| t < TEAMS) else {
        return out("battle party TEAM [MASK(hex)]".into());
    };
    let m = a.get(1).and_then(|s| u32::from_str_radix(s, 16).ok());
    for c in living().into_iter().filter(|&c| (*c).type_ == TYPE_PARTY) {
        match m {
            Some(m) => crate::char_records::game::rs_char_records_set_team_mask(c, team as i32, m),
            None => crate::char_records::game::rs_char_records_set_team(c, team as i32),
        }
        out(format!("battle party: {} team {} fights {:x}", text((*c).name.as_ptr()), (*c).team, (*c).enemy_team_mask));
    }
}

unsafe fn status(out: &mut dyn FnMut(String)) {
    let b = battle();
    let all = living();
    let used = (0..POOL).filter(|&i| (*pool_at(i)).type_ != 0).count();
    for team in 0..TEAMS {
        let made: Vec<_> = b.fighters.iter().filter(|f| f.team == team).collect();
        if made.is_empty() {
            continue;
        }
        let (mut up, mut fighting, mut idle, mut asleep, mut hp) = (0, 0, 0, 0, 0.0f64);
        let mut on = [0u32; TEAMS + 1]; // whom they are after: teams 0-3, then the party
        for f in made.iter().filter(|f| f.alive()) {
            let c = &*f.c;
            up += 1;
            hp += c.hp as f64;
            fighting += (c.ai.mode == AI_COMBAT) as u32;
            idle += (c.ai.mode == AI_IDLE) as u32;
            asleep += (c.ai.flags & AI_ASLEEP != 0) as u32;
            if let Some(&t) = all.iter().find(|&&t| c.ai.target != -1 && (*t).handle == c.ai.target) {
                on[if (*t).type_ == TYPE_PARTY { TEAMS } else { (*t).team as usize % TEAMS }] += 1;
            }
        }
        let corpses = made.iter().filter(|f| f.present() && !f.alive()).count();
        out(format!("battle team {team}: {up} of {} up, hp {hp:.0}, combat {fighting}, idle {idle}, asleep {asleep}, corpses {corpses}, after team0 {} team1 {} team2 {} team3 {} party {}",
                    made.len(), on[0], on[1], on[2], on[3], on[4]));
    }
    out(format!("battle: {used} of {POOL} character slots, {} living, effects {}, sounds {}, level memory {} of {} KB, path searches {}",
                all.len(), addr_of!(fx_count).read(), crate::ds_layer::rs_ds_layer_ds_get_num_playing_channels(),
                (*addr_of!(level_mempool)).offset / 1024, (*addr_of!(level_mempool)).size / 1024, path_searches()));
}

/// battle list [TEAM]: one line per fighter; `battle list all` every living character of the level.
unsafe fn list(a: &[&str], out: &mut dyn FnMut(String)) {
    let all = living();
    let want = a.first().copied();
    let team = want.and_then(|s| s.parse::<i32>().ok());
    for &c in &all {
        let r = &*c;
        let ours = battle().fighters.iter().any(|f| f.c == c && f.handle == r.handle);
        if want != Some("all") && (!ours && r.type_ != TYPE_PARTY || team.is_some_and(|t| t != r.team)) {
            continue;
        }
        let target = all.iter().find(|&&t| r.ai.target != -1 && (*t).handle == r.ai.target).map_or("-".into(), |&t| text((*t).name.as_ptr()));
        out(format!("{} type {} team {} mask {:x} lv {} hp {:.0}/{:.0} ap {} pos {:.1} {:.1} {:.1} ai {}/{:x} style {} flags {:x} aiflags {:x} obj {:x} after {}",
                    text(r.name.as_ptr()), r.type_, r.team, r.enemy_team_mask, r.level, r.hp, r.base_max_hp, r.ap, r.pos.x, r.pos.y, r.pos.z, r.ai.mode,
                    r.ai.submode, r.ai.combat_style, r.flags, r.ai.flags, r.obj_flags, target));
    }
}

/// battle kinds [FIRST]: the creature kinds of the game, 60 at a time.
unsafe fn kinds(a: &[&str], out: &mut dyn FnMut(String)) {
    let first = a.first().and_then(|s| s.parse::<c_int>().ok()).unwrap_or(0);
    let n = addr_of!(crate::characterinfo::num_char_infos).read();
    for i in first..n.min(first + 60) {
        let k = &*info_at(i);
        let moves = |list: usize| {
            let (mut m, mut c) = (k.moves[list] as *mut crate::char_records::layout::move_info, 0);
            while !m.is_null() {
                c += 1;
                m = (*m).next;
            }
            c
        };
        out(format!("kind {i} \"{}\" species {:x} team {} hp {} ap {} dmg {} lv {} size {} spells {} weapons {} see {:.0}/{:.0} attacks {} deaths {} of {}", text(k.name),
                    k.species, k.team, k.max_hp, k.max_ap, k.damage, k.level, k.size, k.num_cast_spells, k.num_default_weapons, k.fov_range,
                    k.detection_range, moves(0), moves(6), if k.alt_parent.is_null() { "-".into() } else { text((*k.alt_parent).name) }));
    }
    out(format!("kinds: {n}"));
}

/// battle empty: takes the level's own creatures (types 4, 5 and 9) out of it, not the party.
unsafe fn empty(out: &mut dyn FnMut(String)) {
    let gone: Vec<Ch> = living().into_iter().filter(|&c| matches!((*c).type_, TYPE_FRIEND | TYPE_CREATURE | TYPE_BOSS)).collect();
    for &c in &gone {
        remove(c);
    }
    out(format!("battle empty: {} removed", gone.len()));
}

/// battle room: how much ground a creature of size 1 can reach from the hero's place on the hero's layer, in steps of a metre, the place
/// with the most free ground around it, and a map in cells of 5 m (0-9: tenths of the cell that are free, H the hero's, x to the right).
unsafe fn room(out: &mut dyn FnMut(String)) {
    let me = hero();
    if me.is_null() {
        return out("battle room: no hero (no level loaded)".into());
    }
    const R: i32 = 250;
    const W: usize = (2 * R + 1) as usize;
    let base = (*me).pos;
    let at = |x: i32, z: i32| (z + R) as usize * W + (x + R) as usize;
    let mut free = alloc::vec![false; W * W];
    let mut todo = alloc::vec![(0i32, 0i32)];
    free[at(0, 0)] = true;
    let (mut n, mut edge) = (0, false);
    while let Some((x, z)) = todo.pop() {
        n += 1;
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, z) = (x + dx, z + dz);
            if x.abs() > R || z.abs() > R {
                edge = true;
                continue;
            }
            let p = vector3 { x: base.x + x as f32, y: base.y, z: base.z + z as f32 };
            if !free[at(x, z)] && crate::pfgeom::rs_pf_point_is_navigable(addr_of!(p).cast(), 1, (*me).layer) {
                free[at(x, z)] = true;
                todo.push((x, z));
            }
        }
    }
    const CELL: usize = 5;
    for row in 0..W / CELL {
        let line: String = (0..W / CELL).map(|col| {
            let n = (0..CELL * CELL).filter(|k| free[(row * CELL + k / CELL) * W + col * CELL + k % CELL]).count();
            match n {
                _ if row == R as usize / CELL && col == R as usize / CELL => 'H',
                0 => '.',
                _ => char::from(b'0' + (n * 10 / (CELL * CELL)).min(9) as u8),
            }
        }).collect();
        if line.contains(|c| c != '.') {
            out(format!("room {:5} {}", row as i32 * CELL as i32 - R, line));
        }
    }
    let (r, x, z) = widest(&free, W);
    out(format!("battle room: layer {}, {n} m2 reachable{}, widest free square {} m at {} {} from the hero", (*me).layer,
                if edge { " (more beyond 250 m)" } else { "" }, r, x as i32 - R, z as i32 - R));
}

/// battle order NAME: the player's click on that character: `party_order_attack` (0x43a3a0), which refuses one that is no enemy.
unsafe fn order(a: &[&str], out: &mut dyn FnMut(String)) {
    let name = a.join(" ").replace('~', " ");
    let Some(c) = living().into_iter().find(|&c| text((*c).name.as_ptr()) == name) else {
        return out(format!("battle order: nobody is called \"{name}\""));
    };
    crate::gametarget::rs_party_order_attack(c.cast());
    let me = &*hero();
    out(format!("battle order: {} {}, the hero is after it: {}", name,
                if crate::char_records::game::rs_char_records_is_enemy(hero(), c) { "is an enemy" } else { "is no enemy" }, me.ai.target == (*c).handle));
}

/// battle story: what a story save would keep of the present state: how many bytes of the story buffer (`savegame_state`) changed since the
/// last `battle story`, part by part, gold, item stacks, and each party member.
unsafe fn story(out: &mut dyn FnMut(String)) {
    extern "C" {
        static mut party_gold: i32;
        static mut party_inventory_count: i32;
    }
    static mut LAST: Vec<Vec<u8>> = Vec::new();
    let s = &*addr_of!(savegame_state);
    let copy = |p: *mut core::ffi::c_void, n: i32| if p.is_null() || n <= 0 { Vec::new() } else { core::slice::from_raw_parts(p as *const u8, n as usize).to_vec() };
    let mut levels = Vec::new();
    for l in &s.levels {
        levels.extend(copy(l.data, l.size));
    }
    let mut talks = Vec::new();
    for t in s.conversations.iter().flatten() {
        talks.extend(copy(t.data, t.size));
    }
    let parts = [("levels (variables, map)", levels), ("conversations", talks), ("quests", copy(s.quest_flags.data, s.quest_flags.size)),
                 ("level items", copy(s.level_item_hashes.data, s.level_item_hashes.size)), ("doors", copy(s.two_stage.data, s.two_stage.size)),
                 ("hot buttons", copy(s.hot_buttons.data, s.hot_buttons.size))];
    let mut line = String::from("battle story: bytes changed:");
    for (i, (name, now)) in parts.iter().enumerate() {
        let changed = LAST.get(i).map_or(0, |old| if old.len() != now.len() { now.len() } else { old.iter().zip(now).filter(|(a, b)| a != b).count() });
        line += &format!(" {name} {changed} of {},", now.len());
    }
    LAST = parts.into_iter().map(|p| p.1).collect();
    out(format!("{line} gold {}, item stacks {}", addr_of!(party_gold).read(), addr_of!(party_inventory_count).read()));
    for c in living().into_iter().filter(|&c| (*c).type_ == TYPE_PARTY) {
        let c = &*c;
        out(format!("battle story: {} level {} xp {} hp {:.0}/{:.0} ap {} flags {:x}", text(c.name.as_ptr()), c.level, c.xp, c.hp, c.base_max_hp, c.ap, c.flags));
    }
}

/// battle clear: takes every fighter out of the level, corpses too, and ends hunt, awake and the masks.
unsafe fn clear(out: &mut dyn FnMut(String)) {
    let mut n = 0;
    for f in core::mem::take(&mut battle().fighters) {
        if f.present() {
            remove(f.c);
            n += 1;
        }
    }
    BATTLE = None;
    out(format!("battle clear: {n} removed"));
}

// ---- every frame ----
/// An idle fighter without a target walks to the nearest living enemy, wherever that is; the game's own look-out takes over on the way.
unsafe fn hunt_step() {
    let all = living();
    for f in battle().fighters.iter().filter(|f| f.alive()) {
        let c = f.c;
        if (*c).ai.mode != AI_IDLE || (*c).ai.target != -1 {
            continue;
        }
        let mut best: Option<(f32, Ch)> = None;
        for &o in &all {
            if o != c && alive(o) && crate::char_records::game::rs_char_records_is_enemy(c, o) {
                let d = dist_xz(&(*c).pos, &(*o).pos);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, o));
                }
            }
        }
        if let Some((_, o)) = best {
            let mut p = (*o).pos;
            rs_ai_add_travel(addr_of_mut!((*c).ai), &mut p, (*o).layer, 1, false);
        }
    }
}

/// The game thread, at every frame boundary of frame mode. Nothing without a battle.
pub unsafe fn frame() {
    let Some(b) = (*addr_of_mut!(BATTLE)).as_mut() else { return };
    b.ticks = b.ticks.wrapping_add(1);
    for f in b.fighters.iter_mut() {
        let up = f.alive();
        if f.was_alive && !up {
            b.deaths[f.team] += 1;
        }
        f.was_alive = up;
        if up && b.awake {
            (*f.c).ai.flags &= !AI_ASLEEP;
        }
    }
    if b.hunt && b.ticks % 30 == 0 {
        hunt_step();
    }
    if let Some(p) = b.perf.as_mut() {
        p.step();
    }
}

// ---- measuring ----
pub(super) fn now() -> i64 {
    let mut t = 0;
    unsafe { QueryPerformanceCounter(&mut t) };
    t
}
pub(super) fn ms(ticks: i64) -> f64 {
    let mut f = 0;
    unsafe { QueryPerformanceFrequency(&mut f) };
    ticks as f64 * 1000.0 / f.max(1) as f64
}
unsafe fn path_searches() -> u64 {
    addr_of!(crate::search::rs_pathfinding_counters.0[crate::search::C_PATH_FIND]).read()
}

struct Perf {
    last: i64,
    frames: Vec<f32>,
    paths: u64,
    fx_max: i32,
    sounds_max: i32,
    slots_max: usize,
}
impl Perf {
    unsafe fn step(&mut self) {
        let t = now();
        self.frames.push(ms(t - self.last) as f32);
        self.last = t;
        self.fx_max = self.fx_max.max(addr_of!(fx_count).read());
        self.sounds_max = self.sounds_max.max(crate::ds_layer::rs_ds_layer_ds_get_num_playing_channels());
        self.slots_max = self.slots_max.max((0..POOL).filter(|&i| (*pool_at(i)).type_ != 0).count());
    }
}
/// battle perf on | off: the wall time of each frame between the two.
unsafe fn perf(a: &[&str], out: &mut dyn FnMut(String)) {
    if a.first() == Some(&"on") {
        battle().perf = Some(Perf { last: now(), frames: Vec::with_capacity(1 << 16), paths: path_searches(), fx_max: 0, sounds_max: 0, slots_max: 0 });
        return out("battle perf: on".into());
    }
    let Some(p) = battle().perf.take() else { return out("battle perf: was not on".into()) };
    let (mean, p99, worst) = summary(&p.frames);
    out(format!("battle perf: {} frames, mean {mean:.2} ms, 99% {p99:.2} ms, worst {worst:.2} ms, path searches {}, most effects {}, sounds {}, slots {}",
                p.frames.len(), path_searches() - p.paths, p.fx_max, p.sounds_max, p.slots_max));
}

/// One `battle ...` line, on the game thread. `out` takes the result lines.
pub unsafe fn run(line: &str, out: &mut dyn FnMut(String)) {
    let w: Vec<&str> = line.split_whitespace().collect();
    let (cmd, a) = w.split_first().map_or(("", &[][..]), |(c, a)| (*c, a));
    let on = a.first() != Some(&"0");
    match cmd {
        "spawn" => spawn(a, out),
        "mask" => mask(a, out),
        "party" => party(a, out),
        "status" => status(out),
        "list" => list(a, out),
        "kinds" => kinds(a, out),
        "clear" => clear(out),
        "empty" => empty(out),
        "room" => room(out),
        "order" => order(a, out),
        "story" => story(out),
        "hunt" => {
            battle().hunt = on;
            out(format!("battle hunt: {}", on as i32))
        }
        "awake" => {
            battle().awake = on;
            out(format!("battle awake: {}", on as i32))
        }
        "perf" => perf(a, out),
        _ => out("battle spawn | mask | party | status | list | kinds | clear | empty | room | order | story | hunt | awake | perf".into()),
    }
}
