//! experimental/cheats.cpp: [Cheats] (off by default): XpMultiplier, GoldKey / GoldAmount, SkillPointKey / SkillPointAmount.
//! KeyParse is SummonerFix's shared header (summonerfix/keynames.h, C), reached through the glue.
use super::config::{ini_int, ini_string};
use super::pure;
use super::sys::*;
use super::{fault, host_cpp};
use core::ffi::{c_char, c_int};

static mut XP_MULT: f32 = 1.0;
static mut GOLD_SCAN: c_int = 0;
static mut GOLD_AMOUNT: c_int = 1000;
static mut SKILL_SCAN: c_int = 0;
static mut SKILL_AMOUNT: c_int = 1;

unsafe fn key_from_ini(key: *const c_char) -> c_int {
    let mut name = [0 as c_char; 32];
    ini_string(cs!("Cheats"), key, cs!(""), name.as_mut_ptr(), 32);
    if name[0] == 0 || _stricmp(name.as_ptr(), cs!("none")) == 0 {
        return 0;
    }
    let scan = ft_key_parse(name.as_ptr());
    if scan <= 0 || scan > 0xff {
        exp_log!(cs!("cheats: [Cheats] %s=%s is not a key name"), key, name.as_ptr());
        return 0;
    }
    scan
}

unsafe fn load_keys() {
    GOLD_SCAN = key_from_ini(cs!("GoldKey"));
    SKILL_SCAN = key_from_ini(cs!("SkillPointKey"));
    GOLD_AMOUNT = pure::cheat_clamp(ini_int(cs!("Cheats"), cs!("GoldAmount"), 1000), 1, 1000000);
    SKILL_AMOUNT = pure::cheat_clamp(ini_int(cs!("Cheats"), cs!("SkillPointAmount"), 1), 1, 100);
}

#[export_name = "_Z20exp_cheats_load_keysv"]
pub unsafe extern "C" fn exp_cheats_load_keys() {
    if host_cpp() {
        return (ft_cpp.exp_cheats_load_keys.unwrap())();
    }
    load_keys();
}

/// exp_cheats_init's Rust body (hooks.rs calls it directly).
pub unsafe fn init() {
    let mut v = [0 as c_char; 32];
    ini_string(cs!("Cheats"), cs!("XpMultiplier"), cs!("1"), v.as_mut_ptr(), 32);
    let m = pure::cheat_xp_mult(atof(v.as_ptr()));
    XP_MULT = m;
    load_keys();
    if m != 1.0 || GOLD_SCAN != 0 || SKILL_SCAN != 0 {
        exp_log!(cs!("cheats: experience x%.2f, gold key %s (%d), skill point key %s (%d)"), m as f64,
                if GOLD_SCAN != 0 { cs!("set") } else { cs!("none") }, GOLD_AMOUNT,
                if SKILL_SCAN != 0 { cs!("set") } else { cs!("none") }, SKILL_AMOUNT);
    }
}

#[export_name = "_Z15exp_cheats_initv"]
pub unsafe extern "C" fn exp_cheats_init() {
    if host_cpp() {
        return (ft_cpp.exp_cheats_init.unwrap())();
    }
    init();
}

#[export_name = "_Z18exp_cheat_scale_xpi"]
pub unsafe extern "C" fn exp_cheat_scale_xp(xp: c_int) -> c_int {
    if host_cpp() {
        return (ft_cpp.exp_cheat_scale_xp.unwrap())(xp);
    }
    pure::cheat_scale_xp(xp, XP_MULT, fault() == 3)
}

#[export_name = "_Z13exp_cheat_keyi"]
pub unsafe extern "C" fn exp_cheat_key(scan: c_int) {
    if host_cpp() {
        return (ft_cpp.exp_cheat_key.unwrap())(scan);
    }
    let mut msg = [0 as c_char; 64];
    if scan == 0 || (scan != GOLD_SCAN && scan != SKILL_SCAN) || ft_gameseq_state_cur() != 4 {
        return;
    }
    if scan == GOLD_SCAN {
        let gold = ft_party_gold();
        *gold += GOLD_AMOUNT;
        snprintf_ms!(msg.as_mut_ptr(), 64, cs!("Cheat: +%d gold (%d)"), GOLD_AMOUNT, *gold);
        hud_show_message(msg.as_ptr());
        exp_log!(cs!("cheats: +%d gold, now %d"), GOLD_AMOUNT, *gold);
    }
    if scan == SKILL_SCAN && ft_has_cur_character() != 0 {
        let sp = ft_cur_player_skill_points();
        if sp.is_null() {
            return;
        }
        *sp += SKILL_AMOUNT;
        snprintf_ms!(msg.as_mut_ptr(), 64, cs!("Cheat: +%d skill points (%d)"), SKILL_AMOUNT, *sp);
        hud_show_message(msg.as_ptr());
        exp_log!(cs!("cheats: +%d skill points, now %d"), SKILL_AMOUNT, *sp);
    }
}
