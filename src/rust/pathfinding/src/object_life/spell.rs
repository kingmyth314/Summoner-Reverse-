//! The spell cast of game/spells.cpp: spell_cast_execute 0x47c5d0 and spell_spawn_creature 0x47bd30.

use super::lay::*;
use super::*;
use core::ffi::{c_char, c_int};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

type Ch = *mut u8;

extern "C" {
    static mut game_flags: c_int;
    static mut living_list: u8; // Character sentinel
    static mut party_list: u8; // Player sentinel
    static mut fx_active_list: u8; // effect_object sentinel
    static mut cur_character: Ch;
    static mut cur_summon: Ch;
    static mut skill_table: u8; // skill_info[MAX_SKILLS]
    static mut spells: u8; // spell_info[MAX_SPELLS]

    #[cfg_attr(feature = "retired_object_life", link_name = "rand")] fn object_life_cb_rand() -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ctor_Character")] fn object_life_cb_character_ctor(c: Ch);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_dtor_Character")] fn object_life_cb_character_dtor(c: Ch);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_char_records_get_team")] fn object_life_cb_get_team(c: Ch) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_char_motion_has_line_of_sight_to")] fn object_life_cb_has_line_of_sight_to(c: Ch, target: Ch) -> bool;
    fn object_life_cb_prepare_cast(out: *mut u8, caster: Ch, spell: c_int, target: c_int, item: *mut u8,
                                   source_type: c_int, power: f32);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_cast_launch_effects")] fn object_life_cb_launch_effects(req: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "_Z18mp_spell_cast_syncP18spell_cast_request")] fn object_life_cb_mp_cast_sync(req: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_living_from_handle")] fn object_life_cb_living_from_handle(h: c_int) -> Ch;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_characterinfo_skill_is_summon")] fn object_life_cb_skill_is_summon(skill: c_int) -> bool;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_summon_create")] fn object_life_cb_summon_create(caster: Ch, pos: *mut V3, layer: c_int, spell: c_int, existing: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_summon_dismiss")] fn object_life_cb_summon_dismiss(handle: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_char_harm_get_hit_by_spell")] fn object_life_cb_get_hit_by_spell(c: Ch, spell: c_int, source: c_int, pos: *mut V3, orient: *mut M3,
                                       source_type: c_int, item: *mut u8, power: f32, preloaded: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_get_cast_effect")] fn object_life_cb_spell_get_cast_effect(spell: c_int) -> *const c_char;
    fn object_life_cb_fx_attach(eff: *const c_char, handle: c_int) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_set_target")] fn object_life_cb_fx_set_target(fx: c_int, target: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_create_spell_area")] fn object_life_cb_fx_spell_area(spell: c_int, caster: c_int, pos: *const V3, params: *mut u8) -> c_int;
    fn object_life_cb_root_bone(c: Ch) -> c_int;
    fn object_life_cb_get_bone_transform(c: Ch, pos: *mut V3, orient: *mut M3, bone: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_vq_v3_normalize_safe")] fn object_life_cb_normalize_safe(v: *mut V3);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_vq_v3_normalize")] fn object_life_cb_normalize(v: *mut V3);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_fire_missile")] fn object_life_cb_fire_missile(spell: c_int, missile: c_int, caster: Ch, target: Ch, start: *const V3,
                                   orient: *const M3) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_matrix_set_from_forward_up")] fn object_life_cb_set_from_forward_up(m: *mut M3, f: *const V3, u: *const V3);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_place_ground_effect")] fn object_life_cb_place_ground_effect(spell: c_int, caster: c_int, pos: *const V3, owner: c_int,
                                          orient: *const M3) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_spawn_hit_fx")] fn object_life_cb_spawn_hit_fx(caster: c_int, pos: *const V3, owner: c_int, orient: *const M3) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_create_spell_effect_near")] fn object_life_cb_fx_effect_near(spell: c_int, caster: c_int, owner: c_int, ms: c_int) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_create_spell_effect_facing")] fn object_life_cb_fx_effect_facing(spell: c_int, caster: c_int, target: c_int) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_find_spawn_point")] fn object_life_cb_fx_find_spawn_point(out: *mut M3, c: Ch, d: f32);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_fx_fx_create_spell_effect_at")] fn object_life_cb_fx_effect_at(spell: c_int, caster: c_int, owner: c_int, ms: c_int, pos: *const V3,
                                   m: *const M3) -> c_int;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_vq_distance_squared")] fn object_life_cb_distance_squared(a: *const V3, b: *const V3) -> f32;
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_spells_spell_play_hit_sound")] fn object_life_cb_play_hit_sound(spell: c_int, pos: *const V3);
}

#[inline(always)]
unsafe fn live_next(c: Ch) -> Ch {
    rd::<Ch>(c, CH_LIVE_NEXT)
}
#[inline(always)]
unsafe fn live_remove(c: Ch) {
    let next: Ch = rd(c, CH_LIVE_NEXT);
    let prev: Ch = rd(c, CH_LIVE_PREV);
    wr::<Ch>(prev, CH_LIVE_NEXT, next);
    wr::<Ch>(next, CH_LIVE_PREV, prev);
    wr::<Ch>(c, CH_LIVE_NEXT, null_mut());
    wr::<Ch>(c, CH_LIVE_PREV, null_mut());
}
#[inline(always)]
unsafe fn live_append(head: Ch, c: Ch) {
    let hp: Ch = rd(head, CH_LIVE_PREV);
    wr::<Ch>(c, CH_LIVE_PREV, hp);
    wr::<Ch>(c, CH_LIVE_NEXT, head);
    wr::<Ch>(hp, CH_LIVE_NEXT, c);
    wr::<Ch>(head, CH_LIVE_PREV, c);
}
#[inline(always)]
unsafe fn pos(c: Ch) -> V3 {
    rd(c, OB_POS)
}
#[inline(always)]
unsafe fn handle(c: Ch) -> c_int {
    rd(c, OB_HANDLE)
}

/// Moves every element of the local list `head` to the end of living_list.
unsafe fn back_to_living(head: Ch) {
    let living = addr_of_mut!(living_list);
    let mut c = live_next(head);
    let mut next = live_next(c);
    while c != head {
        live_remove(c);
        live_append(living, c);
        c = next;
        next = live_next(c);
    }
}

/// spell_spawn_creature 0x47bd30. The four local list heads are real Characters (constructed and destroyed through
/// the C++, in the C++ order: friends, others; picked_friends, picked_others in the block; destroyed in reverse).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_spell_spawn_creature(out: *mut Ch, caster: Ch, spell: c_int) {
    count(C_SPELL_SPAWN_CREATURE);
    spawn_creature(out, caster, spell);
}

unsafe fn spawn_creature(out: *mut Ch, caster: Ch, spell: c_int) {
    let mut friends_rec = Rec::<CH_SIZE>::zeroed();
    let mut others_rec = Rec::<CH_SIZE>::zeroed();
    let friends = friends_rec.p();
    let others = others_rec.p();
    object_life_cb_character_ctor(friends);
    object_life_cb_character_ctor(others);

    if spell == 0x1c || spell == 0x4f || spell == 0x64 {
        let living = addr_of_mut!(living_list);
        wr::<Ch>(friends, CH_LIVE_NEXT, friends);
        wr::<Ch>(friends, CH_LIVE_PREV, friends);
        let mut n_friends: i32 = 0;
        wr::<Ch>(others, CH_LIVE_NEXT, others);
        wr::<Ch>(others, CH_LIVE_PREV, others);
        let mut n_others: i32 = 0;
        let team = object_life_cb_get_team(caster);
        let sp = addr_of_mut!(spells) as *mut u8;
        let d: f32 = rd(sp, spell as isize as usize * SP_SIZE + SP_DISTANCE);
        let range_sq: f32 = d * d;
        let mut c = live_next(living);
        let mut next = live_next(c);
        while c != living {
            let t = object_life_cb_get_team(c);
            if !(rd::<c_int>(c, OB_TYPE) == 4 || t == 1) {
                let mut friendly = false;
                if team == 0 && t == 0 {
                    friendly = true;
                }
                if caster == c {
                    friendly = true;
                }
                if len_sq(sub(pos(c), pos(caster))) <= range_sq && object_life_cb_has_line_of_sight_to(caster, c) {
                    if friendly {
                        live_remove(c);
                        live_append(friends, c);
                        n_friends += 1;
                    } else {
                        live_remove(c);
                        live_append(others, c);
                        n_others += 1;
                    }
                }
            }
            c = next;
            next = live_next(c);
        }
        if live_next(friends) == friends {
            back_to_living(others);
        } else {
            let mut pf_rec = Rec::<CH_SIZE>::zeroed();
            let mut po_rec = Rec::<CH_SIZE>::zeroed();
            let picked_friends = pf_rec.p();
            let picked_others = po_rec.p();
            object_life_cb_character_ctor(picked_friends);
            object_life_cb_character_ctor(picked_others);
            let mut got_friends: i32 = 0;
            let mut got_others: i32 = 0;
            wr::<Ch>(picked_friends, CH_LIVE_NEXT, picked_friends);
            wr::<Ch>(picked_friends, CH_LIVE_PREV, picked_friends);
            wr::<Ch>(picked_others, CH_LIVE_NEXT, picked_others);
            wr::<Ch>(picked_others, CH_LIVE_PREV, picked_others);
            for i in 0..4usize {
                let mut c: Ch;
                if got_others + n_others > 0 && object_life_cb_rand() % 8 != 0 {
                    if got_others == 0 || (n_others > 0 && object_life_cb_rand() % (n_others * 2) != 0) {
                        let mut r = object_life_cb_rand() % n_others;
                        c = live_next(others);
                        loop {
                            if c == others {
                                break;
                            }
                            r -= 1;
                            if r < 0 {
                                break;
                            }
                            c = live_next(c);
                        }
                        got_others += 1;
                        live_remove(c);
                        live_append(picked_others, c);
                        n_others -= 1;
                    } else {
                        let mut r = object_life_cb_rand() % got_others;
                        c = live_next(picked_others);
                        loop {
                            if c == picked_others {
                                break;
                            }
                            r -= 1;
                            if r < 0 {
                                break;
                            }
                            c = live_next(c);
                        }
                    }
                } else if got_friends == 0 || (n_friends > 0 && object_life_cb_rand() % (n_friends * 2) != 0) {
                    let mut r = object_life_cb_rand() % n_friends;
                    c = live_next(friends);
                    loop {
                        if c == friends {
                            break;
                        }
                        r -= 1;
                        if r < 0 {
                            break;
                        }
                        c = live_next(c);
                    }
                    got_friends += 1;
                    live_remove(c);
                    live_append(picked_friends, c);
                    n_friends -= 1;
                } else {
                    let mut r = object_life_cb_rand() % got_friends;
                    c = live_next(picked_friends);
                    loop {
                        if c == picked_friends {
                            break;
                        }
                        r -= 1;
                        if r < 0 {
                            break;
                        }
                        c = live_next(c);
                    }
                }
                *out.add(i) = c;
            }
            back_to_living(friends);
            back_to_living(others);
            back_to_living(picked_friends);
            back_to_living(picked_others);
            object_life_cb_character_dtor(picked_others);
            object_life_cb_character_dtor(picked_friends);
        }
    }
    object_life_cb_character_dtor(others);
    object_life_cb_character_dtor(friends);
}

/// spell_cast_execute 0x47c5d0 (FIXED_BUILD's K300 start of `where` included).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_spell_cast_execute(caster: Ch, spell: c_int, target: c_int, p: *mut V3,
                                                           layer: c_int, a: c_int, source_type: c_int, _b: c_int) {
    count(C_SPELL_CAST_EXECUTE);
    let item = a as isize as *mut u8; // (ItemType *)a: the int sign-extended to a pointer

    if game_flags & GF_MULTIPLAYER != 0 {
        // The request: the fields the C++ writes; the rest zero (the settled build zeroes the C++'s too).
        let mut req_rec = Rec::<RQ_SIZE>::zeroed();
        let req = req_rec.p();
        wr::<Ch>(req, RQ_CASTER, caster);
        wr::<c_int>(req, RQ_SPELL, spell);
        wr::<c_int>(req, RQ_TARGET, target);
        wr::<*mut V3>(req, RQ_TARGET_POS, p);
        wr::<c_int>(req, RQ_LAYER, layer);
        wr::<c_int>(req, RQ_UNK14, a);
        wr::<c_int>(req, RQ_SOURCE_TYPE, source_type);
        let mut params = Rec::<0x40>::zeroed();
        object_life_cb_prepare_cast(params.p(), caster, spell, target, item, source_type, 0.0);
        core::ptr::copy_nonoverlapping(params.p(), req.add(RQ_PARAMS), PARAMS_SIZE);
        match spell {
            0x1d | 0x1f => {
                wr::<u32>(req, RQ_UNK1C, rd::<u32>(caster, OB_POS));
                wr::<u32>(req, RQ_UNK1C + 4, rd::<u32>(caster, OB_POS + 4));
                wr::<u32>(req, RQ_UNK1C + 8, rd::<u32>(caster, OB_POS + 8));
            }
            0x65 => {
                // params.mode: bits 1-6 of the first word, signed
                let w: u32 = rd(req, RQ_PARAMS);
                if ((w << 25) as i32) >> 26 == 10 {
                    wr::<c_int>(req, RQ_SPELL, 0x67);
                }
            }
            _ => {}
        }
        object_life_cb_launch_effects(req);
        object_life_cb_mp_cast_sync(req);
        return;
    }

    // `where`: zero first (never read so in the game: the K300 start below sets it whenever the caster exists; the
    // settled build zeroes the C++'s too).
    let mut wh = V3::default();
    {
        let hit = if target != -1 { object_life_cb_living_from_handle(target) } else { null_mut() };
        if !hit.is_null() {
            wh = pos(hit);
        } else if !p.is_null() && ((*p).x != 0.0 || (*p).y != 0.0 || (*p).z != 0.0) {
            wh = *p;
        } else if !caster.is_null() {
            wh = pos(caster);
        }
    }
    let mut st: c_int = 5;
    if a == 0 {
        st = source_type;
    }
    if source_type == 4 || source_type == 3 || source_type == 6 || source_type == 7 {
        st = source_type;
    }

    let sk = addr_of_mut!(skill_table) as *mut u8;
    for i in 0..MAX_SKILLS {
        if rd::<c_int>(sk, i as usize * SK_SIZE + SK_SPELL) == spell && object_life_cb_skill_is_summon(i) {
            object_life_cb_summon_create(caster, p, layer, spell, -1);
            wh = *p;
            break;
        }
    }
    let party = addr_of_mut!(party_list);
    if spell == 0x68 || spell == 0x69 || spell == 0x6a || spell == 0x6b {
        let mut pl: *mut u8 = rd(party, PL_NEXT);
        while pl != party {
            let c = object_life_cb_living_from_handle(rd(pl, PL_HANDLE));
            if !c.is_null() && rd::<c_int>(rd::<*mut u8>(c, CH_INFO), CI_SPECIES) == 0 {
                wh = rd(c, CH_AI_CAST_POINT);
                break;
            }
            pl = rd(pl, PL_NEXT);
        }
    }
    let ch = |c: Ch| handle(c);
    let hit = |c: Ch, sp: c_int, h: c_int, hp: *mut V3, ho: *mut M3, st: c_int, it: *mut u8| {
        object_life_cb_get_hit_by_spell(c, sp, h, hp, ho, st, it, 0.0, 1);
    };
    let living = addr_of_mut!(living_list);

    match spell {
        0x04 | 0x15 | 0x16 => {
            if rd::<c_int>(caster, OB_TYPE) == 7 {
                let mut pl: *mut u8 = rd(party, PL_NEXT);
                while pl != party {
                    let c = object_life_cb_living_from_handle(rd(pl, PL_HANDLE));
                    if !c.is_null() && rd::<u32>(c, CH_FLAGS) & 8 == 0 {
                        hit(c, spell, ch(caster), null_mut(), null_mut(), st, item);
                    }
                    pl = rd(pl, PL_NEXT);
                }
            } else {
                let cc = cur_character;
                if cc.is_null() || rd::<*mut u8>(cc, CH_AI_GROUP).is_null() {
                    // break: `where` is set after the case only when the case runs to its end
                    object_life_cb_play_hit_sound(spell, &wh);
                    return;
                }
                let mut found = 0;
                let mut i: c_int = 0;
                loop {
                    let g: *mut u8 = rd(cur_character, CH_AI_GROUP);
                    if i >= rd::<c_int>(g, AG_NUM_ENEMIES) {
                        break;
                    }
                    let e = object_life_cb_living_from_handle(rd(g, AG_ENEMIES + i as usize * 4));
                    if !e.is_null() {
                        if e == caster {
                            found = 1;
                        }
                        if object_life_cb_get_team(e) == object_life_cb_get_team(caster) && rd::<u32>(e, CH_FLAGS) & 8 == 0 {
                            hit(e, spell, ch(caster), null_mut(), null_mut(), st, item);
                        }
                    }
                    i += 1;
                }
                if found == 0 {
                    hit(caster, spell, ch(caster), null_mut(), null_mut(), st, item);
                }
            }
            wh = pos(caster);
        }
        0x00 | 0x01 | 0x02 | 0x06 | 0x07 | 0x08 | 0x0b | 0x0f | 0x10 | 0x13 | 0x21 | 0x22 | 0x24 | 0x25 | 0x50 | 0x55
        | 0x56 | 0x59 | 0x5a => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            hit(t, spell, ch(caster), null_mut(), null_mut(), st, item);
            wh = pos(t);
        }
        0x17 | 0x58 => {
            if a != 0 {
                let eff = object_life_cb_spell_get_cast_effect(spell);
                if !eff.is_null() {
                    object_life_cb_fx_attach(eff, ch(caster));
                }
            }
            object_life_cb_fx_set_target(
                object_life_cb_fx_spell_area(spell, ch(caster), at::<V3>(caster, OB_POS), null_mut()), a);
        }
        0x18 | 0x19 | 0x1a | 0x20 | 0x4e | 0x5b => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            if st == 3 || st == 4 {
                let mut bone_pos = V3::default();
                let mut bone_orient = M3::default();
                object_life_cb_get_bone_transform(t, &mut bone_pos, &mut bone_orient, object_life_cb_root_bone(t));
                let mut hit_pos = add(pos(t), rd(t, OB_CENTRE));
                hit_pos.y += bone_pos.y;
                let mut hit_orient: M3 = rd(t, OB_ORIENT);
                hit(t, spell, ch(caster), &mut hit_pos, &mut hit_orient, st, item);
            } else if st == 5 {
                let mut bone_pos = V3::default();
                let mut bone_orient = M3::default();
                object_life_cb_get_bone_transform(caster, &mut bone_pos, &mut bone_orient,
                                                  object_life_cb_root_bone(caster));
                let cp = pos(caster);
                let cc: V3 = rd(caster, OB_CENTRE);
                let tp = pos(t);
                let tc: V3 = rd(t, OB_CENTRE);
                let mut start = add(cp, cc);
                let mut dir = sub(add(tc, tp), add(cc, cp));
                // D27209 (64-bit build): start.y and dir.x each in double, rounded once
                start.y = (cp.y as f64 + cc.y as f64 + bone_pos.y as f64) as f32;
                dir.x = ((tc.x as f64 + tp.x as f64) - (cc.x as f64 + cp.x as f64)) as f32;
                object_life_cb_normalize_safe(&mut dir);
                let up = V3 { x: 0.0, y: 1.0, z: 0.0 };
                let right = cross(dir, up);
                let orient = M3 { r: right, u: up, f: dir };
                object_life_cb_fx_set_target(
                    object_life_cb_fire_missile(spell, -1, caster, t, &start, &orient), a);
            } else {
                let head = addr_of_mut!(fx_active_list);
                let mut fx: *mut u8 = rd(head, FX_NEXT);
                while fx != head {
                    if rd::<c_int>(fx, FX_OWNER) == ch(caster) && rd::<c_int>(fx, FX_SOURCE) == rd::<c_int>(caster, CH_CUR_ANIM) {
                        break;
                    }
                    fx = rd(fx, FX_NEXT);
                }
                if fx != head {
                    object_life_cb_fx_set_target(
                        object_life_cb_fire_missile(spell, rd(fx, FX_HANDLE), caster, t, null(), null()), a);
                }
            }
            wh = pos(t);
        }
        0x1d | 0x1f => {
            let mut m = M3::default();
            let mut dir = sub(*p, pos(caster));
            object_life_cb_normalize(&mut dir);
            object_life_cb_set_from_forward_up(&mut m, &dir, at::<V3>(caster, OB_ORIENT + 12));
            object_life_cb_fx_set_target(object_life_cb_place_ground_effect(spell, ch(caster), p, layer, &m), a);
            wh = *p;
        }
        0x23 => {
            object_life_cb_fx_set_target(
                object_life_cb_spawn_hit_fx(ch(caster), p, layer, at::<M3>(caster, OB_ORIENT)), a);
            wh = *p;
        }
        0x0e => {
            hit(caster, 0xe, ch(caster), null_mut(), null_mut(), st, item);
            wh = pos(caster);
        }
        0x36 => {
            object_life_cb_summon_dismiss(target);
        }
        0x48 => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            hit(t, 7, ch(caster), null_mut(), null_mut(), st, item);
            hit(t, 8, ch(caster), null_mut(), null_mut(), st, item);
            hit(t, 0x43, ch(caster), null_mut(), null_mut(), st, item);
            wh = pos(t);
        }
        0x1c | 0x4f | 0x64 => {
            // created[]: NULL first (the settled build's C++ too); spell_spawn_creature leaves it unwritten when it
            // lists no friend.
            let mut created: [Ch; 4] = [null_mut(); 4];
            count(C_SPELL_SPAWN_CREATURE);
            spawn_creature(created.as_mut_ptr(), caster, spell);
            let mut delay = 0;
            let mut i = 0usize;
            while delay < 2000 {
                object_life_cb_fx_set_target(
                    object_life_cb_fx_effect_near(spell, ch(caster), handle(created[i]), delay), a);
                delay += 500;
                i += 1;
            }
        }
        0x11 => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            object_life_cb_fx_effect_facing(0x11, ch(caster), handle(t));
            hit(t, 0x11, ch(caster), null_mut(), null_mut(), st, item);
            wh = pos(t);
        }
        0x03 | 0x05 => {
            let mut spawn = M3::default();
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            object_life_cb_fx_find_spawn_point(&mut spawn, t, 4.5);
            object_life_cb_fx_set_target(
                object_life_cb_fx_effect_at(spell, ch(caster), handle(t), 6250, at::<V3>(t, OB_POS), &spawn), a);
            wh = pos(t);
        }
        0x0c | 0x54 | 0x57 => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            object_life_cb_fx_set_target(object_life_cb_fx_effect_at(spell, ch(caster), handle(t), 1000, null(), null()), a);
            wh = pos(t);
        }
        0x1e => {
            if a != 0 {
                let eff = object_life_cb_spell_get_cast_effect(0x1e);
                if !eff.is_null() {
                    object_life_cb_fx_attach(eff, ch(caster));
                }
            }
            object_life_cb_fx_set_target(
                object_life_cb_fx_spell_area(0x1e, ch(caster), at::<V3>(caster, OB_POS), null_mut()), a);
            wh = pos(caster);
        }
        0x51 | 0x52 => {
            object_life_cb_summon_create(caster, p, layer, spell, target);
            wh = *p;
        }
        0x4c => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            hit(t, 0x4c, ch(caster), null_mut(), null_mut(), 0, null_mut());
        }
        0x5c | 0x5d | 0x5e | 0x5f | 0x60 | 0x61 | 0x62 | 0x63 => {
            object_life_cb_summon_create(caster, p, layer, spell, target);
            wh = *p;
        }
        0x65 => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() {
                return;
            }
            object_life_cb_fx_set_target(object_life_cb_fx_effect_at(0x65, ch(caster), handle(t), 1000, null(), null()), a);
            wh = pos(caster);
        }
        0x66 => {
            object_life_cb_fx_set_target(
                object_life_cb_fx_effect_at(0x66, ch(caster), -1, 3350, at::<V3>(caster, OB_POS),
                                            at::<M3>(caster, OB_ORIENT)), a);
            wh = pos(caster);
        }
        0x0d => {
            let t = object_life_cb_living_from_handle(target);
            if t.is_null() || rd::<c_int>(t, OB_TYPE) == 7 {
                return;
            }
            hit(t, 0xd, ch(caster), null_mut(), null_mut(), 0, null_mut());
            wh = pos(caster);
        }
        0x68 => {
            let mut c = live_next(living);
            while c != living {
                let ty: c_int = rd(c, OB_TYPE);
                if (ty == 5 || ty == 9) && object_life_cb_distance_squared(at::<V3>(c, OB_POS), &wh) < 100.0 {
                    let mut hit_orient: M3 = rd(c, OB_ORIENT);
                    let mut hit_pos = pos(c);
                    hit_pos.y = 0.77;
                    hit(c, 0x68, ch(caster), &mut hit_pos, &mut hit_orient, st, item);
                }
                c = live_next(c);
            }
            return;
        }
        0x69 | 0x6a | 0x6b => {
            if spell == 0x6b || spell == 0x69 {
                let mut pl: *mut u8 = rd(party, PL_NEXT);
                while pl != party {
                    let c = object_life_cb_living_from_handle(rd(pl, PL_HANDLE));
                    if c != cur_summon {
                        hit(c, spell, ch(caster), null_mut(), null_mut(), st, item);
                    }
                    pl = rd(pl, PL_NEXT);
                }
            }
            let mut c = live_next(living);
            while c != living {
                let ty: c_int = rd(c, OB_TYPE);
                if (ty == 5 || ty == 9) && object_life_cb_distance_squared(at::<V3>(c, OB_POS), &wh) < 100.0 {
                    hit(c, spell, ch(caster), null_mut(), null_mut(), st, item);
                }
                c = live_next(c);
            }
            return;
        }
        _ => {}
    }
    object_life_cb_play_hit_sound(spell, &wh);
}

#[allow(unused)]
fn _unused() -> *const u8 {
    unsafe { addr_of!(game_flags) as *const u8 }
}
