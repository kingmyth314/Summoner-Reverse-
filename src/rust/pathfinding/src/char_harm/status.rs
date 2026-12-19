//! Module char_harm: the status effects and the per-frame update.

use super::ffi::*;
use super::layout::*;
use super::life::*;
use super::maths;
use super::spell_hit::rs_char_harm_get_hit_by_spell;
use super::stats::*;
use crate::glue::fabsf;
use core::ptr::{addr_of, addr_of_mut, null_mut};

/// The text of a status that starts (first = 326) or ends (first = 339); none for 7, 8 and 14-17.
unsafe fn status_text(c: Ch, id: i32, first: usize, r: u8, g: u8, b: u8) {
    let k = match id {
        ST_SILENCE => 0,
        ST_BLIND => 1,
        ST_FAITH => 2,
        ST_CURSE => 3,
        ST_BLESS => 4,
        ST_REGEN => 5,
        ST_POWER => 6,
        ST_SLEEP => 7,
        ST_PARALYZE => 8,
        ST_POISON => 9,
        ST_CRIPPLE => 10,
        ST_SLOW => 11,
        _ => return,
    };
    char_harm_w_set_floating_text(c, xstr(first + k), 2.0, r, g, b);
}

/// The tick timer of a status that starts.
unsafe fn start_tick(s: *mut status_effect, id: i32) {
    (*s).tick_ms = char_harm_p_status_effect_duration(id);
    if !valid(addr_of!((*s).tick_timer)) && (*s).tick_ms > 0 {
        char_harm_p_timer_set(addr_of_mut!((*s).tick_timer), (*s).tick_ms);
    }
}

/// The character stops for a disabling status.
unsafe fn disable(c: Ch) {
    char_harm_w_ai_go_inactive(ai_of(c));
    char_harm_w_inst_clear_action_anims((*c).instance);
    char_harm_w_inst_clear_state_anims((*c).instance);
    char_harm_w_update_locomotion_anim(c);
    char_harm_w_inst_process((*c).instance, 0.0, 0, 0);
    (*c).flags |= CF_SUMMONLIKE;
}

/// 0x454700
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_effect_add(c: Ch, id: i32, ms: i32, spell: i32, value: f32, source: i32, permanent: bool) {
    hit(C_STATUS_ADD);
    if id == -1 || cur_level_index == -1 || cur_level_index == 4 {
        return;
    }
    let info_flags = (*(*c).info).flags;
    let boss = (*c).type_ == 9;
    let tough = boss || (*c).flags & 0x40 != 0;
    let immune = match id {
        ST_BLIND => info_flags & 0x80 != 0,
        ST_SILENCE => info_flags & 0x100 != 0 || tough,
        ST_CURSE | ST_SLEEP | ST_PARALYZE | ST_SLOW | ST_ICE_COFFIN => tough,
        ST_POISON => boss,
        _ => false,
    };
    if immune || (id == ST_SLOW && !char_harm_w_get_mount(c).is_null()) {
        return;
    }
    let s = st(c, id);
    let mut remain_ms = 0;
    let mut time = ms;
    match (*s).kind {
        2 => {}
        -1 | 0 => {
            if valid(addr_of!((*s).timer)) {
                remain_ms = char_harm_p_timer_remaining(addr_of_mut!((*s).timer));
                if remain_ms > ms {
                    time = remain_ms;
                }
            }
        }
        _ => return,
    }
    if mp_is_host() {
        char_harm_w_mp_broadcast_status_add(c, id, ms, spell, value, source);
    }
    if id == ST_PARALYZE {
        if spell == 0x49 {
            if ms > remain_ms {
                (*c).flags |= 0x80000;
            }
        } else {
            (*c).flags &= !0x80000;
        }
    }
    (*s).kind = if permanent { 2 } else { 0 };
    (*s).spell = spell;
    char_harm_p_timer_set(addr_of_mut!((*s).timer), time);
    (*s).source = source;
    if fabsf(value) > fabsf((*s).value) {
        (*s).value = value;
    }
    let caster = char_harm_w_living_from_handle(source);
    if caster.is_null() || (*caster).flags & 0x800 == 0 {
        match id {
            ST_LIGHT => (*s).fx = char_harm_w_fx_create_status_effect((*c).handle),
            ST_INVISIBLE => (*s).fx = char_harm_w_status_effect_update_fx((*c).handle, 5),
            ST_FIREWALL | ST_BLIZZARD | ST_DARK_WALL => (*s).fx = -1,
            _ => {
                if spell != -1 && !(*sp(spell)).hit_effect.is_null() {
                    char_harm_w_fx_stop_status_effects((*c).handle);
                    (*s).fx = attach((*sp(spell)).hit_effect, c);
                    if (*s).fx != -1 {
                        let f = char_harm_w_obj_from_handle_b((*s).fx);
                        if !f.is_null() {
                            *at::<i32>(f, FX_SPELL) = spell;
                        }
                    } else {
                        char_harm_w_print(c"BOGUS STATUS EFFECT HANDLE\n".as_ptr());
                    }
                }
            }
        }
    }
    start_tick(s, id);
    match id {
        ST_SLEEP | ST_PARALYZE | ST_ICE_COFFIN => {
            if mp_is_client() {
                char_harm_w_ai_go_idle(ai_of(c));
            }
            disable(c);
        }
        ST_SLOW => char_harm_w_set_speed_scale(c, (*c).walk_speed, 1),
        _ => {}
    }
    status_text(c, id, 326, 0xb4, 0xb4, 0xb4);
}

/// 0x454ff0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_effect_add_from_item(c: Ch, id: i32, item: *mut item_info, value: f32) {
    hit(C_STATUS_ADD_ITEM);
    if id == -1 || cur_level_index == -1 || cur_level_index == 4 {
        return;
    }
    let immune = match id {
        ST_BLIND => (*(*c).info).flags & 0x80 != 0,
        ST_SILENCE => (*(*c).info).flags & 0x100 != 0,
        ST_ICE_COFFIN => (*c).type_ == 9,
        _ => false,
    };
    if immune || (id == ST_SLOW && !char_harm_w_get_mount(c).is_null()) || item.is_null() {
        return;
    }
    let s = st(c, id);
    let item32 = item as usize as u32 as i32; // the union's 32-bit item pointer
    match (*s).kind {
        0 | -1 => {
            if (*s).kind == 0 {
                rs_char_harm_status_effect_cure(c, id, true, false);
            }
            (*s).kind = 1;
            (*s).timer.value = -1;
            (*s).spell = item32;
            (*s).value = value;
        }
        1 => {
            if !(fabsf(value) > fabsf((*s).value)) {
                return;
            }
            (*s).spell = item32;
            (*s).value = value;
        }
        _ => return,
    }
    (*s).fx = -1;
    char_harm_p_timer_set(addr_of_mut!((*s).timer), 1000000);
    match id {
        ST_LIGHT => (*s).fx = char_harm_w_fx_create_status_effect((*c).handle),
        ST_INVISIBLE => (*s).fx = char_harm_w_status_effect_update_fx((*c).handle, 5),
        _ => (*s).fx = -1,
    }
    start_tick(s, id);
    match id {
        ST_SLEEP | ST_PARALYZE | ST_ICE_COFFIN => disable(c),
        ST_SLOW => char_harm_w_set_speed_scale(c, (*c).walk_speed, 1),
        _ => {}
    }
}

/// 0x4553a0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_effect_cure(c: Ch, id: i32, force: bool, restore_fx: bool) {
    hit(C_STATUS_CURE);
    if id == -1 {
        return;
    }
    let s = st(c, id);
    if !force && (*s).kind == 2 {
        char_harm_w_set_floating_text(c, xstr(338), 2.0, 0xb4, 0xb4, 0xb4);
        return;
    }
    if ((*s).spell == 0x22 || (*s).spell == 0x24) && (*s).fx != -1 {
        char_harm_w_fx_stop((*s).fx);
    }
    // An item's status keeps the item's address in `spell`: the C++ would read spells[] far out of range with it, and so
    // does this (only with restore_fx, which is passed for expired timed statuses alone).
    if restore_fx && (*s).spell != -1 && !(*sp((*s).spell)).hit_effect.is_null() && (*s).spell != 0x50 {
        if id == ST_INVISIBLE {
            char_harm_w_status_effect_update_fx((*c).handle, 6);
        } else if (*s).spell >= 0 && (*s).spell < MAX_SPELLS {
            attach((*sp((*s).spell)).hit_effect, c);
        }
    }
    let had = rs_char_harm_has_status(c, id);
    (*s).kind = -1;
    (*s).timer.value = -1;
    (*s).fx = -1;
    (*s).tick_timer.value = -1;
    (*s).tick_ms = 0;
    (*s).value = 0.0;
    if !had {
        return;
    }
    if id == ST_PARALYZE || id == ST_SLEEP || id == ST_ICE_COFFIN {
        (*c).flags &= !CF_SUMMONLIKE;
        char_harm_w_ai_go_idle(ai_of(c));
    } else if id == ST_SLOW {
        char_harm_w_set_speed_scale(c, (*c).run_speed, 1);
    }
    status_text(c, id, 339, 0xb4, 0x32, 0x32);
    if mp_is_host() {
        char_harm_w_mp_broadcast_status_cure(c, id, restore_fx as u8);
    }
}

/// 0x455950
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_has_status(c: Ch, id: i32) -> bool {
    hit(C_HAS_STATUS);
    valid(addr_of!((*st(c, id)).timer))
}
/// 0x455990
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_active(c: Ch, id: i32) -> bool {
    hit(C_STATUS_ACTIVE);
    valid(addr_of!((*st(c, id)).timer)) && (*st(c, id)).kind != 2
}
/// 0x4559e0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_time_left(c: Ch, id: i32) -> i32 {
    hit(C_STATUS_TIME_LEFT);
    if valid(addr_of!((*st(c, id)).timer)) {
        return char_harm_p_timer_remaining(addr_of_mut!((*st(c, id)).timer));
    }
    0
}
/// 0x455a30
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_value(c: Ch, id: i32) -> f32 {
    hit(C_STATUS_VALUE);
    (*st(c, id)).value
}
/// 0x455a50
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_set_1c(c: Ch, id: i32, value: f32) {
    hit(C_STATUS_SET_1C);
    (*st(c, id)).value = value;
}
/// 0x455a70
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_status_set_8(c: Ch, id: i32, fx: i32) {
    hit(C_STATUS_SET_8);
    (*st(c, id)).fx = fx;
}

/// 0x455a90
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_clear_all_effects(c: Ch) {
    hit(C_CLEAR_ALL);
    for i in 0..NUM_STATUS {
        rs_char_harm_status_effect_cure(c, i, true, false);
    }
    char_harm_w_fx_stop_status_effects((*c).handle);
    char_harm_w_fx_stop_status_aura((*c).handle);
    char_harm_w_inst_set_tint((*c).instance, 0xff, 0xff, 0xff);
    (*c).float_text_scale = 0.0;
}

/// type->status_effects[id] of an item: -1 none, 0 the character's level.
#[inline(always)]
unsafe fn item_effect(it: *mut item_info, id: i32) -> i32 {
    *(addr_of!((*(*it).type_).status_effects) as *const i8).add(id as usize) as i32
}
/// The best item effect for a status among the equipment slots 0-8 (NULL, -1 none).
unsafe fn best_item(c: Ch, id: i32) -> (*mut item_info, i32) {
    let mut pick = null_mut();
    let mut best = -1;
    for e in 0..9 {
        let it = eq(c, e);
        if it.is_null() {
            continue;
        }
        let mut l = item_effect(it, id);
        if l < 0 {
            continue;
        }
        if l == 0 {
            l = (*c).level as i32;
        }
        if l > best {
            pick = it;
            best = l;
        }
    }
    (pick, best)
}
/// 0x455b20
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_refresh_item_status_effects(c: Ch) {
    hit(C_REFRESH_ITEMS);
    for id in 0..9i32 {
        let s = st(c, id);
        if (*s).kind == 1 {
            let item = (*s).spell as u32 as usize;
            let mut e = 0;
            while e < 9 && item != eq(c, e) as usize {
                e += 1;
            }
            if e < 9 {
                let mut l = item_effect(eq(c, e), id);
                if l == 0 {
                    l = (*c).level as i32;
                }
                (*s).value = char_harm_p_status_effect_modifier(id, l);
            } else {
                let (pick, best) = best_item(c, id);
                if !pick.is_null() {
                    (*s).spell = pick as usize as u32 as i32;
                    (*s).value = char_harm_p_status_effect_modifier(id, best);
                } else {
                    rs_char_harm_status_effect_cure(c, id, true, false);
                }
            }
        } else if (*s).kind == -1 && cur_level_index != -1 && cur_level_index != 4 {
            let (fill, _) = best_item(c, id);
            if !fill.is_null() {
                let mut l = item_effect(fill, id);
                if l >= 0 {
                    if l == 0 {
                        l = (*c).level as i32;
                    }
                    rs_char_harm_status_effect_add_from_item(c, id, fill, char_harm_p_status_effect_modifier(id, l));
                }
            }
        }
    }
}

/// One tick of a status.
unsafe fn status_tick(c: Ch, id: i32) {
    let s = st(c, id);
    match id {
        ST_REGEN | ST_POISON => {
            rs_char_harm_add_hp(c, (*s).value, (*s).source, 0, false);
        }
        ST_FIREWALL | ST_BLIZZARD => {
            let mut v = (*s).value;
            if No_resist == 0 {
                if v < 0.0 {
                    v = maths::resisted(v, rs_char_harm_get_resistance(c, (*sp((*s).spell)).damage_type));
                }
                if v < 0.0 {
                    v = maths::resisted(v, rs_char_harm_get_resistance(c, 3));
                    if !(v < 0.0) {
                        v = 0.0;
                    }
                }
            }
            rs_char_harm_add_hp(c, v, (*s).source, 0, false);
        }
        ST_DARK_WALL => {
            if game_flags & GF_MULTIPLAYER != 0 {
                let src = char_harm_w_living_from_handle((*s).source);
                for spell in [7, 8, 0x17] {
                    char_harm_w_spell_cast_execute(src, spell, (*c).handle, null_mut(), -1, 0, 0, 0);
                }
            } else {
                for spell in [7, 8, 0x17] {
                    rs_char_harm_get_hit_by_spell(c, spell, (*s).source, null_mut(), null_mut(), 8, null_mut(), 0.0, 0);
                }
            }
        }
        _ => {}
    }
}

/// The colour a status gives the model.
fn status_tint(id: i32) -> Option<(u8, u8, u8)> {
    match id {
        ST_BLIND => Some((0, 0, 0)),
        ST_SILENCE => Some((0x80, 0, 0x80)),
        ST_FAITH | ST_BLESS => Some((0xff, 0xff, 0xff)),
        ST_CURSE => Some((0, 0, 0xff)),
        ST_REGEN => Some((0xff, 0xff, 0)),
        ST_POWER => Some((0xff, 0, 0)),
        ST_SLEEP => Some((0, 0xc8, 0xc8)),
        ST_POISON => Some((0, 0xff, 0)),
        ST_CRIPPLE | ST_SLOW => Some((0x80, 0x37, 0)),
        _ => None,
    }
}

/// 0x45b6e0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_update_status_effects(c: Ch) {
    hit(C_UPDATE_STATUS);
    if !mp_is_client() {
        rs_char_harm_refresh_item_status_effects(c);
    }
    if game_flags & GF_CUTSCENE != 0 {
        return;
    }
    let mut n_active = 0;
    for id in 0..NUM_STATUS {
        let s = st(c, id);
        if (*s).kind == -1 {
            continue;
        }
        if let Some((r, g, b)) = status_tint(id) {
            char_harm_w_inst_set_tint((*c).instance, r, g, b);
        }
        if (*s).fx != -1 && char_harm_w_fx_is_finished((*s).fx, null_mut()) != 0 {
            (*s).fx = -1;
        }
        if (*s).kind != 1 && !valid(addr_of!((*s).timer)) {
            continue;
        }
        if !mp_is_client() && char_harm_p_timer_elapsed(addr_of_mut!((*s).tick_timer)) != 0 && (*s).tick_ms > 0 {
            status_tick(c, id);
            char_harm_p_timer_set(addr_of_mut!((*s).tick_timer), (*s).tick_ms);
        }
        if (*s).kind != 0 && (*s).kind != 2 {
            continue;
        }
        if id == ST_ICE_COFFIN {
            if !mp_is_client() && valid(addr_of!((*s).timer)) && (*s).value <= 0.0 {
                rs_char_harm_status_effect_cure(c, id, true, true);
            } else {
                n_active += 1;
            }
        } else if !mp_is_client() && char_harm_p_timer_elapsed(addr_of_mut!((*s).timer)) != 0 {
            rs_char_harm_status_effect_cure(c, id, true, true);
            if id == ST_SILENCE {
                (*c).ai.flags &= !0x80;
            }
        } else if !matches!(id, ST_INVISIBLE | ST_PARALYZE | ST_FIREWALL | ST_BLIZZARD) {
            n_active += 1;
        }
    }
    let petrified = (*st(c, ST_PARALYZE)).kind != -1;
    let invis = (*st(c, ST_INVISIBLE)).kind != -1;
    if !petrified && invis {
        let mut aura = *at::<*mut u8>(char_harm_w_fx_active_list(), FX_NEXT);
        // The C++ names fx_active_list again in the loop test and after the loop: one call of the shim each time.
        while aura != char_harm_w_fx_active_list() {
            let kind = *at::<i32>(aura, FX_KIND);
            if (kind == 6 || kind == 5) && *at::<i32>(aura, FX_OWNER) == (*c).handle {
                break;
            }
            aura = *at::<*mut u8>(aura, FX_NEXT);
        }
        if aura == char_harm_w_fx_active_list() {
            char_harm_w_inst_set_b4((*c).instance, 0x14);
        }
    } else if (*c).flags & 0x400 == 0 && char_harm_w_ai_is_mode(ai_of(c), 9, -1) == 0 {
        char_harm_w_inst_set_b4((*c).instance, 0xff);
    }
    if petrified {
        char_harm_w_inst_set_tint((*c).instance, 0xff, 0xff, 0xff);
        let me = char_harm_w_living_from_handle((*c).handle);
        if me.is_null() || (*me).flags & 0x80000 == 0 {
            char_harm_w_status_stone_fx((*c).handle);
        }
    } else {
        char_harm_w_fx_stop_status_aura((*c).handle);
    }
    if n_active <= 0 {
        char_harm_w_fx_stop_status_effects((*c).handle);
    } else if !petrified && !invis {
        char_harm_w_fx_get_status_holder((*c).handle);
    }
}

/// 0x45bf70 (the C++'s profile_label has an empty constructor and destructor: nothing to keep).
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_update_regen_and_status(c: Ch) {
    hit(C_UPDATE_REGEN);
    if !rs_char_harm_has_status(c, ST_PARALYZE) && !rs_char_harm_has_status(c, ST_SLEEP) && !rs_char_harm_has_status(c, ST_ICE_COFFIN) {
        char_harm_w_process_anim(c, (*c).frametime);
    } else {
        char_harm_w_process_anim(c, 0.0);
        (*c).flags |= CF_SUMMONLIKE;
        char_harm_w_ai_go_inactive(ai_of(c));
    }
    let ft = if (*c).frametime > 0.0 { (*c).frametime } else { reported_frametime };
    for t in [addr_of_mut!((*c).hp_text_timer), addr_of_mut!((*c).pos_mod_text_timer), addr_of_mut!((*c).float_text_scale)] {
        *t -= ft;
        if *t < 0.0 {
            *t = 0.0;
        }
    }
    if (*c).cur_anim == -1 || char_harm_w_move_playing(c, (*c).cur_anim) == 0 {
        if (*c).flags & 4 != 0 {
            char_harm_w_clear_flag_2_4(c);
        }
        (*c).cur_anim = -1;
    }
    let regen = addr_of_mut!((*c).timer2ec);
    if valid(regen) && char_harm_p_timer_elapsed(regen) != 0 {
        let mult = rs_char_harm_ap_regen_mult(c);
        let mut amount = maths::regen_amount(mult, rs_char_harm_get_max_stat(c, 1));
        if game_flags & GF_MULTIPLAYER != 0 {
            amount = amount.wrapping_mul(2);
        }
        (*c).ap = ((*c).ap as i32).wrapping_add(amount) as i16;
        let top = rs_char_harm_get_max_stat(c, 1) as i16;
        if !((*c).ap < top) {
            (*c).ap = top;
        }
        char_harm_p_timer_set(regen, 7500);
    }
    rs_char_harm_update_status_effects(c);
    let lobj = (*c).ground_lobj as i32;
    if (*c).flags & CF_DEAD == 0 && lobj >= 0 && lobj < char_harm_p_num_lobjs() && (*c).ground_face >= 0 {
        let (mut r, mut g, mut b) = (0u8, 0u8, 0u8);
        char_harm_w_lighting_sample(lobj, (*c).ground_face as i32, addr_of!((*c).ground_hit) as *const f32, &mut r, &mut g, &mut b);
        (*c).light_level = maths::light_level(r, g, b);
    }
}
