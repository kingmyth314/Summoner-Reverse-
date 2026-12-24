//! Module char_harm: skills, resistances, equipment bonuses, maximum HP and AP, and the console commands.

use super::ffi::*;
use super::layout::*;
use super::life::rs_char_harm_kill;
use super::maths;
use super::status::*;
use crate::glue::cvtt;
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut};

/// 0x4617f0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_is_badly_hurt(c: Ch) -> bool {
    hit(C_BADLY_HURT);
    maths::below_30_percent(rs_char_harm_get_max_stat(c, 0), (*c).hp) || rs_char_harm_has_status(c, ST_SLOW)
}

/// 0x462400
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_skill_allowed(c: Ch, skill: i32) -> bool {
    hit(C_SKILL_ALLOWED);
    let p = char_harm_w_player_from_handle((*c).handle);
    if !p.is_null() && (*c).flags & CF_SUMMON == 0 {
        return char_harm_p_skill_unlocked(p, skill) != 0;
    }
    true
}

/// 0x462440
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_get_skill(c: Ch, skill: i32) -> f32 {
    hit(C_GET_SKILL);
    if !rs_char_harm_skill_allowed(c, skill) {
        return -999999.0;
    }
    let levels = addr_of!((*c).skill) as *const u8;
    let v = *levels.offset(skill as isize) as f32 * 0.01;
    if skill == SKILL_SPEED {
        return rs_char_harm_skill_equip_mod(c, skill) * v;
    }
    if skill == SKILL_BANISH_SUMMON {
        return 1.0;
    }
    if char_harm_p_skill_is_summon(skill) != 0 {
        let v = *levels.add(SKILL_SUMMON as usize) as f32 * 0.01;
        return rs_char_harm_skill_equip_mod(c, SKILL_SUMMON) + v;
    }
    let r = rs_char_harm_skill_equip_mod(c, skill) + v;
    if r > 0.0 && skill >= SKILL_SWORD_WEAPONS && skill < SKILL_SUMMON_GOLEM {
        return maths::skill_step(r);
    }
    r
}

/// 0x462540
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_skill_equip_mod(c: Ch, skill: i32) -> f32 {
    hit(C_SKILL_EQUIP_MOD);
    let mut sum = 0.0f32;
    let mut mult = 1.0f32;
    for i in 0..10 {
        let it = eq(c, i);
        if it.is_null() {
            continue;
        }
        let t = (*it).type_;
        for j in 0..4 {
            let m = *(addr_of!((*t).skill_mods) as *const *const ItemMod).add(j);
            if m.is_null() {
                continue;
            }
            let mut id = (*m).id;
            if game_flags & GF_MULTIPLAYER != 0 {
                if id == SKILL_PICK_LOCK {
                    id = SKILL_DARK;
                } else if id == SKILL_APPRAISE {
                    id = SKILL_AIMED_ATTACK;
                }
            }
            if id == skill {
                let p = char_harm_w_player_from_handle((*c).handle);
                if p.is_null() || char_harm_p_skill_unlocked_at_level(p, skill) != 0 {
                    sum += (*m).value;
                }
            }
        }
        if skill == SKILL_SPEED {
            match (*t).kind {
                0 => mult /= (*ItemType::weapon(t)).speed,
                1 => mult /= (*t).armour_speed,
                _ => {}
            }
        }
    }
    if skill == SKILL_SPEED {
        return ((w(sum) + 1.0) * w(mult)) as f32;
    }
    sum
}

/// 0x462660
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_resist_equip_bonus(c: Ch, kind: i32) -> f32 {
    hit(C_RESIST_EQUIP);
    let mut r = 0.0f32;
    for i in 0..10 {
        let it = eq(c, i);
        if !it.is_null() {
            for j in 0..4 {
                let m = *(addr_of!((*(*it).type_).resist_mods) as *const *const ItemMod).add(j);
                if !m.is_null() && (*m).id == kind {
                    r += (*m).value;
                }
            }
        }
    }
    r
}

/// 0x4626b0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_get_resistance(c: Ch, kind: i32) -> f32 {
    hit(C_GET_RESISTANCE);
    if kind == -1 {
        return 0.0;
    }
    if kind == 3 {
        let skill_part = rs_char_harm_get_skill(c, SKILL_MAGIC_RESIST) * 0.5;
        let equip = rs_char_harm_resist_equip_bonus(c, kind);
        let mut curse = 0.0f32;
        if rs_char_harm_has_status(c, ST_CURSE) {
            curse = rs_char_harm_status_value(c, ST_CURSE);
            if curse <= 0.0 {
                curse = 0.0;
            }
        }
        let r = maths::magic_resist(skill_part, equip, curse, (*c).level);
        if rs_char_harm_has_status(c, ST_FAITH) {
            let faith = rs_char_harm_status_value(c, ST_FAITH);
            if !(r > faith) {
                return faith;
            }
        }
        return r;
    }
    let level = *(addr_of!((*(*c).info).resistance) as *const i32).offset(kind as isize);
    let r = char_harm_p_resistance_level_damage_mult(level);
    r + rs_char_harm_resist_equip_bonus(c, kind)
}

/// 0x4627c0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_equip_bonus(c: Ch, stat: i32) -> i32 {
    hit(C_EQUIP_BONUS);
    let mut sum = 0i32;
    for i in 0..10 {
        let it = eq(c, i);
        if !it.is_null() {
            for j in 0..2 {
                let m = *(addr_of!((*(*it).type_).stat_mods) as *const *const ItemStatMod).add(j);
                if !m.is_null() && (*m).stat == stat {
                    sum = sum.wrapping_add((*m).value);
                }
            }
        }
    }
    sum
}

/// 0x462810
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_ap_regen_mult(c: Ch) -> f32 {
    hit(C_AP_REGEN);
    let mut m = 1.0f32;
    for i in 0..10 {
        let it = eq(c, i);
        if !it.is_null() {
            m *= (*(*it).type_).ap_regen;
        }
    }
    m
}

/// 0x462840
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_get_max_stat(c: Ch, stat: i32) -> i32 {
    hit(C_GET_MAX_STAT);
    match stat {
        0 => {
            let v = cvtt(rs_char_harm_equip_bonus(c, 0) as f64 + w((*c).base_max_hp));
            if v > 1 {
                v
            } else {
                1
            }
        }
        1 => {
            let v = rs_char_harm_equip_bonus(c, 1).wrapping_add((*c).base_max_ap as i32);
            if v > 0 {
                v
            } else {
                0
            }
        }
        _ => 0,
    }
}

// ---- The console commands -------------------------------------------------------------------------------------------------
#[inline(always)]
unsafe fn console_buf() -> *mut c_char {
    addr_of_mut!(string_buffer) as *mut c_char
}
/// The console's bool command macro: `name` is the command, `var` the variable's name.
unsafe fn bool_command(name: *const c_char, var: *const c_char, v: *mut u8) {
    if calling_a_command_function != 0 {
        char_harm_w_process_command(0x40 | 0x80 | 1); console_stop!();
        if arg_type & 0x40 != 0 {
            *v = 1;
        } else if arg_type & 0x80 != 0 {
            *v = 0;
        } else if arg_type & 1 != 0 {
            *v ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        sprintf!(console_buf(), c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(), name, var);
        char_harm_w_print_to_console(console_buf(), 0);
    }
    if checking_status_for_command != 0 {
        let text = if *v != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() };
        sprintf!(console_buf(), c"%s is %s\n".as_ptr(), name, text);
        char_harm_w_print_to_console(console_buf(), 0);
    }
}
/// 0x461890
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_cmd_immortal() {
    hit(C_CMD_IMMORTAL);
    bool_command(c"immortal".as_ptr(), c"Players_immortal".as_ptr(), addr_of_mut!(Players_immortal));
}
/// 0x4631b0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_cmd_no_resist() {
    hit(C_CMD_NO_RESIST);
    bool_command(c"no_resist".as_ptr(), c"No_resist".as_ptr(), addr_of_mut!(No_resist));
}
/// 0x4632a0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_cmd_Spell_ap() {
    hit(C_CMD_SPELL_AP);
    bool_command(c"Spell_ap".as_ptr(), c"Use_spell_ap".as_ptr(), addr_of_mut!(Use_spell_ap));
}
/// 0x463140
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_cmd_kill_summon() {
    hit(C_CMD_KILL_SUMMON);
    let head = addr_of_mut!(party_list);
    let mut p = (*head).next;
    let mut next = (*p).next;
    while p != head {
        if p != party_leader && (*p).flags & 2 != 0 {
            char_harm_w_party_remove_player(p, 1);
        }
        p = next;
        next = (*p).next;
    }
}
/// 0x4619b0
#[no_mangle]
pub unsafe extern "C" fn rs_char_harm_cmd_health() {
    hit(C_CMD_HEALTH);
    let c = char_harm_w_living_from_handle(world_mouse_target_handle);
    if calling_a_command_function != 0 {
        char_harm_w_process_command(0x10); console_stop!();
        let v = command_argument_float;
        if v >= 0.0 && v <= 1.0 {
            if !c.is_null() {
                (*c).hp = (*(*c).info).max_hp as f32 * v;
                if v == 0.0 {
                    rs_char_harm_kill(c, 0x22);
                }
            }
        } else {
            doing_help_for_comand = 1;
            checking_status_for_command = 0;
        }
    }
    if checking_status_for_command != 0 {
        if !c.is_null() {
            sprintf!(console_buf(), c"Health: %.3f\n".as_ptr(), w((*c).hp));
            char_harm_w_print_to_console(console_buf(), 0);
        } else {
            char_harm_w_print_to_console(c"No study object selected.\n".as_ptr(), 0);
        }
    }
    if doing_help_for_comand != 0 {
        char_harm_w_print_to_console(c"Usage: health <percentage> -- where percentage is the percent to set the debug\ncharacters health to (i.e. between 0.0 and 1.0).".as_ptr(), 0);
    }
}
