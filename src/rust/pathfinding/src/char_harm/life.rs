//! Module char_harm: the spell cooldowns, hit points, action points, death and resurrection, casting and flinching.

use super::ffi::*;
use super::layout::*;
use super::maths;
use super::stats::*;
use super::status::*;
use crate::glue::cvtt;
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The spell cooldowns ----------------------------------------------------------------------------------------------------
/// 0x44dbd0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_spell_cooldown_start(spell: i32, c: Ch, ms: i32) {
    hit(C_SPELL_COOLDOWN_START);
    let t = addr_of_mut!(spell_cooldowns) as *mut spell_cooldown;
    let mut i = 0;
    while i < MAX_SPELL_COOLDOWNS && (*t.add(i)).handle != -1 {
        i += 1;
    }
    if i == MAX_SPELL_COOLDOWNS {
        return;
    }
    let r = t.add(i);
    (*r).handle = (*c).handle;
    (*r).spell = spell;
    let ms = ms.wrapping_mul(1000);
    char_harm_p_timer_set(addr_of_mut!((*r).timer), ms);
    char_harm_p_timer_set((addr_of_mut!(spell_global_timers) as *mut GameTimer).offset(spell as isize), ms);
}

/// 0x44dc70
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_start_spell_recovery(c: Ch, spell: i32, extra: i32, mut ms: i32) {
    hit(C_START_SPELL_RECOVERY);
    if (*c).type_ == 5 {
        if matches!(spell, 0x11 | 0x1c | 0x1e) {
            for s in [0x1c, 0x1e, 0x11] {
                rs_char_harm_spell_cooldown_start(s, c, (*sp(s)).ai_recovery_time as i32);
            }
            return;
        }
        ms = (*sp(spell)).ai_recovery_time as i32;
    }
    if ms < 0 || ((*c).type_ == 7 && Max_skills == 1) {
        return;
    }
    rs_char_harm_spell_cooldown_start(spell, c, extra.wrapping_add(ms));
}

/// 0x44dd30
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_spell_on_cooldown(c: Ch, spell: i32) -> i32 {
    hit(C_SPELL_ON_COOLDOWN);
    let t = addr_of_mut!(spell_cooldowns) as *mut spell_cooldown;
    for i in 0..MAX_SPELL_COOLDOWNS {
        let r = t.add(i);
        if (*r).handle == (*c).handle && (*r).spell == spell {
            return (char_harm_p_timer_elapsed(addr_of_mut!((*r).timer)) == 0) as i32;
        }
    }
    0
}

// ---- HP and AP ----------------------------------------------------------------------------------------------------------------
/// 0x450850
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_add_hp(c: Ch, mut delta: f32, source: i32, a: i32, from_net: bool) -> bool {
    hit(C_ADD_HP);
    if (*c).flags & CF_DEAD != 0 {
        return false;
    }
    if (*c).type_ == 4 {
        return true;
    }
    let s = char_harm_w_living_from_handle(source);
    (*c).hit_by_party = (!s.is_null() && (*s).type_ == 7) as u8;
    if game_flags & GF_MULTIPLAYER != 0 && !from_net && delta < 0.0 && !s.is_null() {
        if (*s).flags & 0x40 != 0 || (*s).type_ == 9 {
            delta *= 4.0;
        } else if (*s).type_ != 7 {
            delta *= 2.0;
        }
    }
    if (*c).hp_text_timer <= 0.0 && delta == 0.0 {
        (*c).hp_overflow = delta;
        (*c).hp_text_timer = 2.0;
    }
    if delta != 0.0 {
        if (*c).hp_text_timer >= 1.8 {
            (*c).hp_overflow += delta;
        } else {
            (*c).hp_overflow = delta;
        }
        (*c).hp_text_timer = 2.0;
    }
    if delta < 0.0 {
        (*c).flags |= CF_HURT;
    }
    if delta == 0.0 {
        return true;
    }
    if (*c).type_ == 9 {
        char_harm_w_boss_threat_add(c, delta, source, a);
    }
    if rs_char_harm_has_status(c, ST_SLEEP) && delta < 0.0 {
        rs_char_harm_status_effect_cure(c, ST_SLEEP, true, false);
    }
    if delta < 0.0 && char_harm_w_ai_is_mode(ai_of(c), 8, 0x31) == 1 {
        char_harm_w_clear_flag_2_4(c);
        char_harm_w_ai_go_idle(ai_of(c));
    }
    if (*c).flags & 0x400 != 0 && delta < 0.0 {
        char_harm_w_ai_add_sneak(ai_of(c));
    }
    if rs_char_harm_has_status(c, ST_ICE_COFFIN) {
        if delta < 0.0 && !s.is_null() {
            let mut v = rs_char_harm_status_value(c, ST_ICE_COFFIN);
            v += delta;
            if v < 0.0 {
                v = 0.0;
            }
            rs_char_harm_status_set_1c(c, ST_ICE_COFFIN, v);
        }
    } else {
        let can_apply = if mp_is_client() {
            true
        } else if delta < 0.0 {
            Debug_death != 0 && (Players_immortal == 0 || (*c).type_ != 7)
        } else {
            true
        };
        if can_apply {
            let max_hp = rs_char_harm_get_max_stat(c, 0);
            crate::skirmish::hit(c.cast(), delta, source); // round 19: the battle mode
            (*c).hp += delta;
            if (max_hp as f32) < (*c).hp {
                (*c).hp_overflow = maths::overflow(max_hp, (*c).hp, delta);
                (*c).hp = max_hp as f32;
            }
            if mp_is_host() {
                char_harm_w_mp_broadcast_hp(c, source);
            }
        }
    }
    if (*c).hp <= 0.0 {
        return !rs_char_harm_kill(c, 0x22);
    }
    true
}

/// 0x450c70. The C++'s text buffer is 16 bytes; here 64, so a long translation of "%d AP" does not overflow.
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_add_ap(c: Ch, delta: f32) {
    hit(C_ADD_AP);
    if (*c).type_ == 4 || delta == 0.0 {
        return;
    }
    let d = cvtt(w(delta));
    let mut new_ap = ((*c).ap as i32).wrapping_add(d);
    if new_ap < 0 {
        new_ap = 0;
    }
    let max_ap = rs_char_harm_get_max_stat(c, 1);
    if new_ap > max_ap {
        new_ap = max_ap;
    }
    let mut buf = [0 as c_char; 64];
    sprintf!(buf.as_mut_ptr(), xstr(323), d);
    char_harm_w_set_floating_text(c, buf.as_ptr(), 2.0, 100, 100, 0xb4);
    if mp_is_host() {
        char_harm_w_mp_broadcast_ap(c, new_ap as i16);
    }
    (*c).ap = new_ap as i16;
}

// ---- Death ------------------------------------------------------------------------------------------------------------------
/// 0x450d90
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_kill(c: Ch, death_sub: i32) -> bool {
    hit(C_KILL);
    (*c).death_move_sub = death_sub;
    (*c).hp = 0.0;
    rs_char_harm_clear_all_effects(c);
    if !mp_is_client() && (Debug_death == 0 || ((*c).type_ == 9 && game_flags & GF_SINGLE_PLAYER != 0)) {
        return false;
    }
    if (*c).type_ == 7 {
        return false;
    }
    (*c).flags |= CF_HIDDEN;
    true
}

/// char_infos[p->char_info].species == SPECIES_JOSEPH.
#[inline(always)]
unsafe fn player_is_joseph(p: *mut Player) -> bool {
    (*(addr_of!(char_infos) as *const char_info).offset((*p).char_info as isize)).species == 0
}
unsafe fn return_lent(p: *mut Player) {
    let c = char_harm_w_living_from_handle((*p).handle);
    if !c.is_null() {
        (*c).base_max_hp += (*p).lent_max_hp;
        (*p).lent_max_hp = 0.0;
    }
}
/// 0x4536c0 (`this` is not read).
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_summon_return_lent_max_hp(_c: Ch) {
    hit(C_SUMMON_RETURN);
    let head = addr_of_mut!(party_list);
    let mut p = (*head).next;
    while p != head {
        if player_is_joseph(p) {
            return_lent(p);
            if game_flags & GF_SINGLE_PLAYER != 0 {
                break;
            }
        }
        p = (*p).next;
    }
    if game_flags & GF_SINGLE_PLAYER != 0 && p == head {
        let other = addr_of_mut!(player_list_other);
        p = (*other).next;
        while p != other {
            if player_is_joseph(p) {
                return_lent(p);
                break;
            }
            p = (*p).next;
        }
    }
    char_harm_w_hot_buttons_clear_member(4);
}

/// The experience of on_death: the living, visible party members within 20 m share it. The C++'s killers[4] would
/// overflow with a fifth member (a party has four and the summon, which is left out); a fifth is not counted here.
unsafe fn death_xp(c: Ch) {
    if crate::skirmish::no_xp() { return; } // round 19: the battle mode
    let head = addr_of_mut!(party_list);
    let mut killers: [Ch; 4] = [null_mut(); 4];
    let mut n = 0usize;
    let mut q = (*head).next;
    while q != head {
        let k = char_harm_w_living_from_handle((*q).handle);
        q = (*q).next;
        if k.is_null() || (*k).flags & (CF_DEAD | CF_HIDDEN | CF_SUMMON) != 0 {
            continue;
        }
        if maths::dist_sq(addr_of!((*c).pos).read(), addr_of!((*k).pos).read()) < 400.0 && n < 4 {
            *killers.as_mut_ptr().add(n) = k;
            n += 1;
        }
    }
    let info = (*c).info;
    let mut xp = maths::death_xp((*c).level, (*info).level, (*info).xp_gained);
    if game_flags & GF_MULTIPLAYER != 0 {
        xp = (char_harm_p_num_players() as f64 * w(xp)) as f32;
    }
    if n > 0 {
        let share = maths::xp_share(xp, n as i32);
        let mut text = [0 as c_char; 128];
        sprintf!(text.as_mut_ptr(), xstr(324), cvtt(n as f64 * w(share) + 0.5) as f64);
        char_harm_w_set_floating_text(c, text.as_ptr(), 2.0, 0x32, 0xb4, 0x32);
        if !mp_is_client() {
            for i in 0..n {
                char_harm_w_add_xp(*killers.as_ptr().add(i), cvtt(w(share)), 0, 0);
            }
        }
    }
}

/// Joseph died with his summon out: the summon leaves the party and turns hostile.
unsafe fn summon_turns(c: Ch) {
    let plz = char_harm_w_player_from_handle((*c).handle);
    if game_flags & GF_SINGLE_PLAYER != 0 || (!plz.is_null() && (*summon_player).mp_owner == (*plz).mp_owner) {
        char_harm_w_party_remove_player(summon_player, 0);
        char_harm_w_set_team(cur_summon, 3);
        (*cur_summon).type_ = 5;
        char_harm_w_ai_go_idle(ai_of(cur_summon));
        if char_harm_w_interface_get_screen() == 0 {
            char_harm_w_hud_show_message(xstr(325));
        }
    }
}

/// 0x4537f0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_on_death(c: Ch) {
    hit(C_ON_DEATH);
    if (*c).flags & CF_DEAD != 0 {
        return;
    }
    if !((*c).hp <= 0.0) || ((*c).type_ == 9 && game_flags & GF_SINGLE_PLAYER != 0) {
        return;
    }
    char_harm_p_timer_set(addr_of_mut!((*c).combat.timer) as *mut GameTimer, 0);
    (*c).flags |= CF_HIDDEN;
    if (*c).cur_anim >= 0 {
        if char_harm_w_move_has_trigger(c, 9) != 0 && char_harm_w_move_trigger_time_left(c, 9) <= 0.0001 {
            return;
        }
        char_harm_w_fx_remove_missiles_from((*c).cur_anim);
    }
    (*c).flags &= !(CF_SUMMONLIKE | 0x400);
    char_harm_w_fx_end_owned((*c).handle, 0);
    rs_char_harm_clear_all_effects(c);
    (*c).flags |= CF_DEAD;
    char_harm_w_ai_group_remove_member(c);
    char_harm_w_inst_clear_action_anims((*c).instance);
    char_harm_w_inst_clear_state_anims((*c).instance);
    char_harm_w_update_locomotion_anim(c);
    (*c).death_move = char_harm_w_find_move(c, 6, (*c).death_move_sub);
    char_harm_w_play_move(c, (*c).death_move as usize as i32, 1.0, 1, 1, 0);
    char_harm_w_inst_process((*c).instance, 0.0, 0, 0);
    if (*c).flags & CF_SUMMON != 0 && (*c).type_ == 7 {
        rs_char_harm_summon_return_lent_max_hp(c);
        let p = char_harm_w_player_from_handle((*c).handle);
        if !p.is_null() {
            char_harm_w_party_remove_player(p, 0);
        }
    } else if (*c).hit_by_party != 0 {
        death_xp(c);
    }
    let species = (*(*c).info).species;
    if char_harm_p_species_is_hero(species) != 0 {
        char_harm_w_feedback_play(species, 0xf, addr_of!((*c).pos));
    }
    if species == 0 && !cur_summon.is_null() && (*cur_summon).type_ == 7 {
        summon_turns(c);
    }
    if c == cur_summon {
        let head = addr_of_mut!(party_list);
        let mut p = (*head).next;
        while p != head {
            let m = char_harm_w_living_from_handle((*p).handle); // not tested for NULL, as in the C++
            if (*(*m).info).species == 0 {
                char_harm_w_player_start_skill_cooldown(m, SKILL_SUMMON);
                break;
            }
            p = (*p).next;
        }
        if game_flags & GF_MULTIPLAYER != 0 {
            char_harm_w_mp_summon_claim_release();
        }
        cur_summon = null_mut();
    }
    if (*c).type_ != 7 || (*c).flags & CF_SUMMON != 0 {
        if (*c).flags & CF_SUMMON == 0 && !mp_is_client() {
            char_harm_w_monster_drop_loot(c);
        }
        match (*c).type_ {
            7 => (*c).type_ = 8,
            5 => (*c).type_ = 6,
            9 => (*c).type_ = 10,
            _ => {}
        }
    }
    live_remove(c);
    live_append(addr_of_mut!(living_list_inactive), c);
}

/// 0x454070
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_resurrect(c: Ch) {
    hit(C_RESURRECT);
    match (*c).type_ {
        8 => (*c).type_ = 7,
        6 => (*c).type_ = 5,
        10 => (*c).type_ = 9,
        _ => {}
    }
    (*c).hp = rs_char_harm_get_max_stat(c, 0) as f32;
    (*c).flags &= !(CF_HIDDEN | CF_DEAD);
    (*c).obj_flags |= 1;
    char_harm_w_ai_go_idle(ai_of(c));
    char_harm_w_inst_clear_state_anims((*c).instance);
    char_harm_w_inst_clear_action_anims((*c).instance);
    char_harm_w_update_locomotion_anim(c);
    char_harm_w_inst_process((*c).instance, 0.0, 0, 0);
    if (*c).type_ == 7 {
        if game_flags & GF_SINGLE_PLAYER != 0 && !(*cur_character).ai.group.is_null() {
            char_harm_w_ai_group_add_member((*cur_character).ai.group, c);
        } else {
            char_harm_w_ai_group_create(c);
        }
        if (*(*c).info).species == 0 {
            let p = char_harm_w_player_from_handle((*c).handle);
            if !p.is_null() {
                (*c).base_max_hp += (*p).lent_max_hp;
                (*c).hp = rs_char_harm_get_max_stat(c, 0) as f32;
                (*p).lent_max_hp = 0.0;
            }
        }
    }
    if !(*c).live_next.is_null() && !(*c).live_prev.is_null() {
        live_remove(c);
    }
    live_append(addr_of_mut!(living_list), c);
}

// ---- Casting and flinching ------------------------------------------------------------------------------------------------
/// 0x45d980
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_can_cast_spell(c: Ch, spell: i32) -> bool {
    hit(C_CAN_CAST);
    let group = char_harm_p_spell_get_group(spell);
    if group == -1 || rs_char_harm_has_status(c, ST_SILENCE) {
        return false;
    }
    let s = sp(spell);
    if char_harm_w_find_move(c, 7, (*s).variation).is_null() || (*s).cost > (*c).ap as f32 || rs_char_harm_spell_on_cooldown(c, spell) != 0 {
        return false;
    }
    let skill = *(addr_of!(spell_group_skill) as *const i32).offset(group as isize);
    rs_char_harm_get_skill(c, skill) >= (*s).skill
}

/// 0x45da60
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_perform_spell_cast(c: Ch, spell: i32, arg: bool) -> i32 {
    hit(C_PERFORM_CAST);
    let s = sp(spell);
    let anim;
    if (*c).type_ != 9 {
        let mi = char_harm_w_find_move(c, 7, (*s).variation);
        if mi.is_null() {
            return -1;
        }
        anim = char_harm_w_play_move(c, mi as usize as i32, 1.0, 0, 0, arg as u8);
        if anim == -1 {
            return -1;
        }
    } else {
        anim = (*c).cur_anim;
    }
    if (*c).type_ == 7 && (*s).flags & SPELL_FADE_PROPS != 0 {
        char_harm_w_start_move_fade(c, anim);
    }
    let effect = char_harm_p_spell_get_cast_effect(spell);
    if !effect.is_null() {
        let tag = if (*(*c).info).species == 0xc4 { char_harm_p_pyrul_missile_bone() } else { -1 };
        let fx = char_harm_w_fx_attach_to_character(effect, (*c).handle, tag, anim, 0, 0);
        if fx == -1 {
            return -1;
        }
        char_harm_w_spell_play_cast_sound(spell, c);
        if matches!(spell, 0x18 | 0x19 | 0x1a | 0x20 | 0x4d | 0x4e | 0x5b) {
            char_harm_w_spell_launch_missile(c, fx);
        }
        let o = char_harm_w_obj_from_handle(fx);
        if o.is_null() {
            return -1;
        }
        *at::<i32>(o, FX_SPELL) = spell;
        *at::<u32>(o, FX_BITS) |= 0x100; // fx_flags, the low 17 bits
        let bits = char_harm_p_vfx_id_bits(*at::<*mut u8>(o, FX_INSTANCE));
        let base = char_harm_w_effect_get_base(((bits >> 9) & 0x7fffff) as i32);
        if base.is_null() {
            return -1;
        }
        let recovery = cvtt(char_harm_p_base_num_frames(base) as f64 / 15.0);
        rs_char_harm_start_spell_recovery(c, spell, recovery, (*s).recovery_time as i32);
        char_harm_w_cast_effect_track_add(spell, fx);
    }
    if Use_spell_ap != 0 && !mp_is_client() {
        if spell >= 0x26 && spell < 0x36 {
            // skill_table[spell - 2].ap_cost
            let cost = *((addr_of!(skill_table)).add((spell - 2) as usize * 0x48 + 8) as *const i32);
            rs_char_harm_add_ap(c, cost.wrapping_neg() as f32);
        } else {
            rs_char_harm_add_ap(c, -(*s).cost);
        }
    }
    anim
}

/// 0x45de20
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_play_flinch(c: Ch, variant: i32) {
    hit(C_PLAY_FLINCH);
    if (*c).type_ == 9 {
        return;
    }
    let m = char_harm_w_find_move(c, 4, variant);
    if !m.is_null() && char_harm_w_play_move(c, m as usize as i32, 1.0, 1, 1, 0) != -1 {
        char_harm_w_set_flag_2_4(c, -1);
        (*c).flags |= 4;
        (*c).combat.state = 0; // COMBAT_IDLE
    }
}
