//! game/level_script_wolong2.cpp (0x4f1950-0x4f224d): Wolong under siege ("wolong2") and after the caverns
//! ("wolong2_v2"). Notes: src/rust/notes/ls_wolong.md.

use super::*;
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut, null};

extern "C" {
    static mut ls_wolong2_alert_pending: u8; // 0x257e9f4
}

/// "die_haidi_die" is a flag of wolong (level 0).
const LEVEL_WOLONG: i32 = 0;

/// One street fight: once all named Orenians are dead, the flag and the soldiers' labels.
unsafe fn fight_won(flag_name: *const c_char, dead: &[*const c_char], labels: [i32; 3]) {
    if flag(flag_name) {
        return;
    }
    for &n in dead {
        if !rs_ls_wolong_cb_npc_is_dead(n) {
            return;
        }
    }
    set_flag(flag_name, true);
    rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#LT"), labels[0]);
    rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#2"), labels[1]);
    rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#3"), labels[2]);
}

/// 0x4f1950 lsf_wolong2_fight1_won.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_wolong2_fight1_won() {
    super::count(C_W2_FIGHT1_WON);
    fight_won(s!("wolong2_fight1_won"),
              &[s!("Orenian Soldier#1"), s!("Orenian Soldier#2"), s!("Orenian Soldier#3"), s!("Orenian Soldier#4")], [2, 1, 1]);
}

/// 0x4f1a00 lsf_wolong2_fight2_won.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_wolong2_fight2_won() {
    super::count(C_W2_FIGHT2_WON);
    fight_won(s!("wolong2_fight2_won"),
              &[s!("Orenian Samurai#1"), s!("Orenian Soldier#5"), s!("Orenian Archer#1"), s!("Orenian Soldier#6")], [3, 2, 2]);
}

/// 0x4f1ab0 lsf_wolong2_fight3_won.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_wolong2_fight3_won() {
    super::count(C_W2_FIGHT3_WON);
    fight_won(s!("wolong2_fight3_won"),
              &[s!("Orenian Soldier#$npc038"), s!("Orenian Soldier#$npc037"), s!("Orenian Soldier#$npc036"),
                s!("Orenian Soldier#$npc035")], [4, 3, 3]);
}

/// 0x4f1b60 lsf_wolong2_fight4_won.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_wolong2_fight4_won() {
    super::count(C_W2_FIGHT4_WON);
    fight_won(s!("wolong2_fight4_won"),
              &[s!("Orenian Soldier#$npc039"), s!("Orenian Soldier#$npc040"), s!("Orenian Soldier#$npc041")], [5, 4, 4]);
}

/// 0x4f1bf0 ls_wolong2_reinforcements.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_reinforcements() {
    super::count(C_W2_REINFORCEMENTS);
    if !flag(s!("wolong2_reinforce"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Jade Temple Soldier#LT"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Jade Temple Soldier#2"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Jade Temple Soldier#3"))
    {
        set_flag(s!("wolong2_reinforce"), true);
        rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#4"), 1);
        rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#5"), 1);
        rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#6"), 1);
    }
}

/// 0x4f1c80 ls_wolong2_force_recruit.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_force_recruit() {
    super::count(C_W2_FORCE_RECRUIT);
    if !flag(s!("wolong2_force_recruit"))
        && rs_ls_wolong_cb_conversation_is_idle()
        && rs_ls_wolong_cb_check_navpoint(rs_ls_wolong_cb_object_find(s!("Jade Temple Soldier#LT")), s!("$npc016"), 4.0)
    {
        set_flag(s!("wolong2_force_recruit"), true);
        rs_ls_wolong_cb_npc_talk(s!("Jade Temple Priest#leader"));
        set_event_active(true);
    }
}

/// 0x4f1d00 lsf_wolong2_pijian_intro.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_wolong2_pijian_intro() {
    super::count(C_W2_PIJIAN_INTRO);
    if flag(s!("wolong2_pijian")) {
        return;
    }
    if !flag(s!("wolong2_pijian_intro")) && rs_ls_wolong_cb_npc_near_player(s!("Pijian"), 15.0) {
        set_flag(s!("wolong2_pijian_intro"), true);
        rs_ls_wolong_cb_play_cutscene(s!("PIJN-Intro"), Some(rs_ls_wolong_ls_wolong2_pijian_intro_cs_end));
    }
    if rs_ls_wolong_cb_npc_is_dead(s!("Pijian")) {
        rs_ls_wolong_cb_resurrect(rs_ls_wolong_cb_object_find_character(s!("Pijian")));
        rs_ls_wolong_cb_play_cutscene(s!("PIJN-Death"), Some(rs_ls_wolong_ls_wolong2_pijian_death_cs_end));
        set_flag(s!("wolong2_pijian"), true);
    }
}

/// 0x4f1dd0 ls_wolong2_pijian_death_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_pijian_death_cs_end() {
    super::count(C_W2_PIJIAN_DEATH_CS_END);
    rs_ls_wolong_cb_npc_set_disabled(s!("Pijian"), true);
    rs_ls_wolong_cb_npc_goto_label(s!("Jekhar#npc"), 1);
    rs_ls_wolong_cb_npc_goto_label(s!("Aoqi#npc"), 1);
    set_event_active(false);
    set_level_music(rs_ls_wolong_cb_music_find_by_name(s!("wolong")));
    rs_ls_wolong_cb_play_cutscene(s!("Truth-About-Aoqi"), None);
}

/// 0x4f1e20 ls_wolong2_pijian_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_pijian_intro_cs_end() {
    super::count(C_W2_PIJIAN_INTRO_CS_END);
    let music = rs_ls_wolong_cb_music_find_by_name(s!("Boss"));
    rs_ls_wolong_cb_music_play(music, true);
}

/// 0x4f1e40 ls_wolong2_force_alert.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_force_alert() {
    super::count(C_W2_FORCE_ALERT);
    if !flag(s!("wolong2_force_alert"))
        && rs_ls_wolong_cb_conversation_is_idle()
        && rs_ls_wolong_cb_player_near_navpoint(s!("$npc004"), 4.0)
    {
        set_flag(s!("wolong2_force_alert"), true);
        rs_ls_wolong_cb_npc_talk(s!("Jade Temple Soldier#alert"));
    }
}

/// 0x4f1eb0 ls_wolong2_force_alert_action.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_force_alert_action(action: *mut dialogue_action) {
    super::count(C_W2_FORCE_ALERT_ACTION);
    let name = rs_ls_wolong_cb_action_name(action);
    if ieq(name, s!("FollowMe")) {
        set_flag(s!("wolong2_force_alert"), true);
        rs_ls_wolong_cb_npc_goto_label(s!("Jade Temple Soldier#alert"), 1);
        return;
    }
    if ieq(name, s!("Charge")) {
        set_flag(s!("wolong2_charge"), false);
        return;
    }
    if ieq(name, s!("JekharJoin")) {
        set_flag(s!("got_ring_of_wind"), true);
        rs_ls_wolong_cb_hud_show_message(xstr(561));
        setb(addr_of_mut!(ls_wolong2_alert_pending), true);
        rs_ls_wolong_cb_trigger_set_exit(s!("worldmap1"), null());
        return;
    }
    if ieq(name, s!("CheckStatue")) {
        let done = flag(s!("return_head"))
            && flag(s!("return_arm1"))
            && flag(s!("return_arm2"))
            && flag(s!("return_leg1"))
            && flag(s!("return_leg2"));
        rs_ls_wolong_cb_set_topic_available(s!("Caishi the Sculptor"), s!("\"Your statue?\""), !done);
        rs_ls_wolong_cb_set_topic_available(s!("Caishi the Sculptor"), s!("\"How is the statue coming?\""), done);
    }
}

/// 0x4f2060 ls_wolong2_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_init() {
    super::count(C_W2_INIT);
    set_level_music(rs_ls_wolong_cb_music_find_by_name(s!("wolong")));
    setb(addr_of_mut!(ls_wolong2_alert_pending), false);
    if ieq(rs_ls_wolong_cb_level_script_name(), s!("wolong2")) {
        set_flag(s!("wolong2_charge"), true);
        rs_ls_wolong_cb_game_stage_set(0xc);
        if rs_ls_wolong_cb_game_stage_get() < 0xd {
            rs_ls_wolong_cb_party_remove_member(s!("Jekhar"));
            rs_ls_wolong_cb_trigger_set_script_use(s!("worldmap1"), null());
            rs_ls_wolong_cb_trigger_set_script_use(s!("wolongcaverns"), null());
            return;
        }
        rs_ls_wolong_cb_npc_set_disabled(s!("Jekhar#npc"), true);
        rs_ls_wolong_cb_trigger_set_exit(s!("worldmap1"), null());
        return;
    }
    rs_ls_wolong_cb_game_stage_set(0xd);
    rs_ls_wolong_cb_trigger_set_exit(s!("wolongcaverns"), null());
    if rs_ls_wolong_cb_get_flag(LEVEL_WOLONG, s!("die_haidi_die")) != 0 {
        rs_ls_wolong_cb_npc_goto_label(s!("Haidi"), 1);
    }
}

/// 0x4f2140 ls_wolong2_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_frame() {
    super::count(C_W2_FRAME);
    if ieq(rs_ls_wolong_cb_level_script_name(), s!("wolong2")) {
        rs_ls_wolong_ls_wolong2_force_recruit();
        rs_ls_wolong_ls_wolong2_force_alert();
        rs_ls_wolong_lsf_wolong2_fight1_won();
        rs_ls_wolong_lsf_wolong2_fight2_won();
        rs_ls_wolong_lsf_wolong2_fight3_won();
        rs_ls_wolong_lsf_wolong2_pijian_intro();
        rs_ls_wolong_lsf_wolong2_fight4_won();
        rs_ls_wolong_ls_wolong2_reinforcements();
        if getb(addr_of!(ls_wolong2_alert_pending)) && no_game_flag(GF_CONVERSATION) {
            rs_ls_wolong_cb_npc_set_disabled(s!("Jekhar#npc"), true);
            let c = rs_ls_wolong_cb_living_from_handle(rs_ls_wolong_cb_player_handle(rs_ls_wolong_cb_party_add_member(s!("Jekhar"))));
            rs_ls_wolong_cb_set_level_entry_point(2);
            rs_ls_wolong_cb_place_at_marker(c, rs_ls_wolong_cb_navpoint_find(s!("$npc093")));
            setb(addr_of_mut!(ls_wolong2_alert_pending), false);
        }
    }
}

/// 0x4f21e0 ls_wolong2_action.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_action(action: *mut dialogue_action) {
    super::count(C_W2_ACTION);
    rs_ls_wolong_ls_wolong2_force_alert_action(action);
}

/// 0x4f21f0 ls_wolong2_use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong2_use(name: *const c_char) -> c_char {
    super::count(C_W2_USE);
    if ieq(name, s!("wolongcaverns")) {
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(562), 5.0);
    }
    if ieq(name, s!("worldmap1")) {
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(563), 5.0);
    }
    0
}
