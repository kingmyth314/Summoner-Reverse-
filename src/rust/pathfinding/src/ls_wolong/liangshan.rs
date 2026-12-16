//! game/level_script_liangshan.cpp (0x4f4930-0x4f5661): Liangshan forest: the Serpent and Phoenix Riders, the poison
//! marsh, the defence of the shrine, the Ring of Forest. FIXED_BUILD K130 (BossMusic) and G132 (LiangshanWave4) are
//! the 64-bit build's branches (compile-time, no runtime key in the in-source build). Notes: src/rust/notes/ls_wolong.md.

use super::*;
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut, null};

extern "C" {
    static mut ls_liangshan_phoenix_serpent_done: u8; // 0x257ea60
    static mut ls_liangshan_phoenix_dead_done: u8; // 0x257ea61
}

/// "wc_piaobo_human" is a flag of wolongcaverns (level 0x10).
const LEVEL_WOLONGCAVERNS: i32 = 0x10;

/// 0x4f4930 ls_liangshan_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_init() {
    super::count(C_LI_INIT);
    set_level_music(rs_ls_wolong_cb_music_find_by_name(s!("Liangshan")));
    rs_ls_wolong_cb_game_stage_set(0xd);
    rs_ls_wolong_cb_serpent_set_solo(rs_ls_wolong_cb_object_find_character(s!("Serpent Rider#1")));
    rs_ls_wolong_cb_phoenix_set_solo(rs_ls_wolong_cb_object_find_character(s!("Phoenix Rider#1")));
    if flag(s!("phoenix_serpent")) {
        rs_ls_wolong_cb_npc_set_disabled(s!("Serpent Rider#1"), true);
        rs_ls_wolong_cb_npc_set_disabled(s!("Phoenix Rider#1"), true);
        setb(addr_of_mut!(ls_liangshan_phoenix_serpent_done), true);
    } else {
        setb(addr_of_mut!(ls_liangshan_phoenix_serpent_done), false);
    }
    // FIXED_BUILD: K130 BossMusic
    let dead_done = flag(s!("phoenix_dead")) && flag(s!("serpent_dead"));
    setb(addr_of_mut!(ls_liangshan_phoenix_dead_done), dead_done);
    if flag(s!("got_ring_of_forest")) && flag(s!("liangshan_flag_give_sword")) {
        rs_ls_wolong_cb_npc_set_disabled(s!("Guardian of the Shrine"), true);
    }
    if rs_ls_wolong_cb_get_flag(LEVEL_WOLONGCAVERNS, s!("wc_piaobo_human")) != 0 {
        rs_ls_wolong_cb_npc_set_disabled(s!("Piaobo#oni"), true);
    }
}

/// 0x4f4a20 ls_liangshan_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_frame() {
    super::count(C_LI_FRAME);
    rs_ls_wolong_lsf_li_intro();
    rs_ls_wolong_lsf_liangshan_flag_lair_comment();
    rs_ls_wolong_lsf_liangshan_flag_shrine_comment();
    rs_ls_wolong_lsf_liangshan_flag_bones_comment();
    rs_ls_wolong_lsf_liangshan_flag_grave_comment();
    rs_ls_wolong_lsf_liangshan_flag_noise_comment();
    rs_ls_wolong_lsf_liangshan_flag_pit_comment();
    rs_ls_wolong_lsf_liangshan_flag_stone_comment();
    rs_ls_wolong_lsf_liangshan_flag_village_comment();
    rs_ls_wolong_lsf_liangshan_flag_wave2();
    rs_ls_wolong_lsf_liangshan_flag_wave3();
    rs_ls_wolong_lsf_liangshan_flag_wave4();
    rs_ls_wolong_lsf_liangshan_flag_finished_quest();
    rs_ls_wolong_ls_liangshan_poison_check();
    if !getb(addr_of!(ls_liangshan_phoenix_serpent_done)) && flag(s!("phoenix_serpent")) && no_game_flag(GF_CUTSCENE) {
        setb(addr_of_mut!(ls_liangshan_phoenix_serpent_done), true);
        set_event_active(true);
        let music = rs_ls_wolong_cb_music_find_by_name(s!("Boss"));
        rs_ls_wolong_cb_music_play(music, true);
    }
    if !getb(addr_of!(ls_liangshan_phoenix_dead_done))
        && flag(s!("phoenix_dead"))
        && flag(s!("serpent_dead"))
        && no_game_flag(GF_CUTSCENE)
    {
        setb(addr_of_mut!(ls_liangshan_phoenix_dead_done), true);
        rs_ls_wolong_cb_music_play(get_level_music(), true);
    }
    if !flag(s!("phoenix_serpent")) {
        if rs_ls_wolong_cb_player_near_navpoint(s!("$sptrigger"), 5.0) {
            rs_ls_wolong_cb_play_cutscene(s!("SERP-PHNX-Intro"), Some(rs_ls_wolong_ls_liangshan_serp_phnx_intro_cs_end));
            set_flag(s!("phoenix_serpent"), true);
        }
    } else {
        if !flag(s!("phoenix_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Phoenix Rider#1")) {
            rs_ls_wolong_cb_npc_goto_label(s!("Phoenix Rider#1"), 2);
            set_flag(s!("phoenix_dead"), true);
        }
        if !flag(s!("serpent_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Serpent Rider#1")) {
            rs_ls_wolong_cb_npc_goto_label(s!("Serpent Rider#1"), 2);
            set_flag(s!("serpent_dead"), true);
        }
        if flag(s!("serpent_dead")) && flag(s!("phoenix_dead")) {
            set_event_active(false);
        }
    }
    if !flag(s!("soldier_talk")) && rs_ls_wolong_cb_npc_near_player(s!("Wounded Soldier"), 8.0) {
        rs_ls_wolong_cb_npc_talk(s!("Wounded Soldier"));
        set_flag(s!("soldier_talk"), true);
    }
    if !flag(s!("shrine_talk")) && rs_ls_wolong_cb_npc_near_player(s!("Guardian of the Shrine"), 5.0) {
        rs_ls_wolong_cb_npc_talk(s!("Guardian of the Shrine"));
        set_flag(s!("shrine_talk"), true);
    }
    if flag(s!("poisoned")) {
        let sentinel = rs_ls_wolong_cb_party_sentinel();
        let mut p = rs_ls_wolong_cb_party_first();
        while p != sentinel {
            let c = rs_ls_wolong_cb_living_from_handle(rs_ls_wolong_cb_player_handle(p));
            if !c.is_null() && !rs_ls_wolong_cb_has_status(c, STATUS_POISON) {
                rs_ls_wolong_cb_status_effect_add(c, STATUS_POISON, 2400000, -1, -24.0, -1, true);
            }
            p = rs_ls_wolong_cb_player_next(p);
        }
    }
    if !flag(s!("got_ring_of_forest"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Guardian of the Shrine"))
        && rs_ls_wolong_cb_party_count_item_by_name(s!("Ring of Forest")) != 0
    {
        set_flag(s!("liangshan_flag_give_sword"), true);
        set_flag(s!("got_ring_of_forest"), true);
        rs_ls_wolong_cb_trigger_set_exit(s!("worldmap1"), null());
        rs_ls_wolong_cb_hud_show_message(xstr(516));
    }
}

/// The remark block: the flag once, at `nav` within 3, then the line (when given).
unsafe fn remark(flag_name: *const c_char, nav: *const c_char, who: *const c_char, line: i32) {
    if !flag(flag_name) && rs_ls_wolong_cb_player_near_navpoint(nav, 3.0) {
        set_flag(flag_name, true);
        rs_ls_wolong_cb_party_member_say(who, xstr(line), 5.0);
    }
}

/// 0x4f4df0 lsf_liangshan_flag_pit_comment.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_pit_comment() {
    super::count(C_LI_PIT);
    remark(s!("liangshan_flag_pit_comment"), s!("$pit"), s!("Joseph"), 505);
}

/// 0x4f4e60 lsf_liangshan_flag_stone_comment.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_stone_comment() {
    super::count(C_LI_STONE);
    remark(s!("liangshan_flag_stone_comment"), s!("$stone"), s!("Rosalind"), 506);
}

/// 0x4f4ed0 lsf_liangshan_flag_village_comment.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_village_comment() {
    super::count(C_LI_VILLAGE);
    remark(s!("liangshan_flag_village_comment"), s!("$village"), s!("Flece"), 507);
}

/// 0x4f4f40 lsf_liangshan_flag_lair_comment: the flag only, no line.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_lair_comment() {
    super::count(C_LI_LAIR);
    if !flag(s!("liangshan_flag_lair_comment")) && rs_ls_wolong_cb_player_near_navpoint(s!("$lair"), 3.0) {
        set_flag(s!("liangshan_flag_lair_comment"), true);
    }
}

/// 0x4f4f90 lsf_liangshan_flag_shrine_comment: the line only before the guardian has talked.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_shrine_comment() {
    super::count(C_LI_SHRINE);
    if !flag(s!("liangshan_flag_shrine_comment")) && rs_ls_wolong_cb_player_near_navpoint(s!("$shrine"), 3.0) {
        set_flag(s!("liangshan_flag_shrine_comment"), true);
        if !flag(s!("shrine_talk")) {
            rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(508), 5.0);
        }
    }
}

/// 0x4f5010 lsf_liangshan_flag_grave_comment.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_grave_comment() {
    super::count(C_LI_GRAVE);
    remark(s!("liangshan_flag_grave_comment"), s!("$grave"), s!("Joseph"), 509);
}

/// 0x4f5080 lsf_liangshan_flag_noise_comment.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_noise_comment() {
    super::count(C_LI_NOISE);
    remark(s!("liangshan_flag_noise_comment"), s!("$noise"), s!("Rosalind"), 510);
}

/// 0x4f50f0 lsf_liangshan_flag_bones_comment.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_bones_comment() {
    super::count(C_LI_BONES);
    remark(s!("liangshan_flag_bones_comment"), s!("$bones"), s!("Flece"), 511);
}

/// 0x4f5160 lsf_liangshan_flag_wave2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_wave2() {
    super::count(C_LI_WAVE2);
    if !flag(s!("liangshan_flag_wave2")) && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Soldier#w1")) {
        set_flag(s!("liangshan_flag_wave2"), true);
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Soldier#w2a"));
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Soldier#w2b"));
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Soldier#w2c"));
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(512), 5.0);
    }
}

/// 0x4f51e0 lsf_liangshan_flag_wave3.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_wave3() {
    super::count(C_LI_WAVE3);
    if !flag(s!("liangshan_flag_wave3"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Soldier#w2a"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Soldier#w2b"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Soldier#w2c"))
    {
        set_flag(s!("liangshan_flag_wave3"), true);
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Samurai#w3a"));
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Samurai#w3b"));
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Mage#w3"));
        rs_ls_wolong_cb_party_member_say(s!("Rosalind"), xstr(513), 5.0);
    }
}

/// 0x4f5280 lsf_liangshan_flag_wave4 (FIXED_BUILD G132 LiangshanWave4: Samurai#w3a must be dead too, or absent).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_wave4() {
    super::count(C_LI_WAVE4);
    if !flag(s!("liangshan_flag_wave4"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Samurai#w3b"))
        && (rs_ls_wolong_cb_object_find(s!("Orenian Samurai#w3a")) < 0 || rs_ls_wolong_cb_npc_is_dead(s!("Orenian Samurai#w3a")))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Mage#w3"))
    {
        set_flag(s!("liangshan_flag_wave4"), true);
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Greater Mage#w4"));
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Soldier#w4a"));
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Soldier#w4b"));
        rs_ls_wolong_cb_npc_send_go(s!("General Wentao#w4"));
        rs_ls_wolong_cb_party_member_say(s!("Flece"), xstr(514), 5.0);
    }
}

/// 0x4f5320 lsf_liangshan_flag_finished_quest.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_liangshan_flag_finished_quest() {
    super::count(C_LI_FINISHED_QUEST);
    if !flag(s!("liangshan_flag_finished_quest"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Greater Mage#w4"))
        && rs_ls_wolong_cb_npc_is_dead(s!("General Wentao#w4"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Soldier#w4a"))
        && rs_ls_wolong_cb_npc_is_dead(s!("Orenian Soldier#w4b"))
    {
        set_flag(s!("liangshan_flag_finished_quest"), true);
        rs_ls_wolong_cb_npc_goto_label(s!("Guardian of the Shrine"), 2);
        rs_ls_wolong_cb_set_topic_available(s!("Guardian of the Shrine"), s!("\"Wentao has been defeated.\""), true);
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(515), 5.0);
    }
}

/// 0x4f53e0 ls_liangshan_poison_check.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_poison_check() {
    super::count(C_LI_POISON_CHECK);
    if !flag(s!("poisoned"))
        && (rs_ls_wolong_cb_player_near_navpoint(s!("$poison1"), 13.0)
            || rs_ls_wolong_cb_player_near_navpoint(s!("$poison2"), 13.0)
            || rs_ls_wolong_cb_player_near_navpoint(s!("$poison3"), 13.0)
            || rs_ls_wolong_cb_player_near_navpoint(s!("$poison4"), 13.0)
            || rs_ls_wolong_cb_player_near_navpoint(s!("$poison5"), 13.0))
    {
        set_flag(s!("poisoned"), true);
    }
}

/// 0x4f5490 ls_liangshan_serp_phnx_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_serp_phnx_intro_cs_end() {
    super::count(C_LI_SERP_PHNX_CS_END);
    rs_ls_wolong_cb_npc_send_go(s!("Serpent Rider#1"));
    rs_ls_wolong_cb_npc_send_go(s!("Phoenix Rider#1"));
}

/// 0x4f54b0 lsf_li_intro.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_li_intro() {
    super::count(C_LI_INTRO);
    if !flag(s!("li_intro")) {
        rs_ls_wolong_cb_play_cutscene(s!("Liangshan-Narrative"), None);
        set_flag(s!("li_intro"), true);
    }
}

/// 0x4f54f0 ls_liangshan_action.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_action(action: *mut dialogue_action) {
    super::count(C_LI_ACTION);
    if ieq(rs_ls_wolong_cb_action_name(action), s!("EnemyAttack")) {
        rs_ls_wolong_cb_trigger_set_script_use(s!("worldmap1"), null());
        rs_ls_wolong_ls_liangshan_start_wave1();
        rs_ls_wolong_cb_npc_goto_label(s!("Guardian of the Shrine"), 1);
    }
    if ieq(rs_ls_wolong_cb_action_name(action), s!("CurePoison")) {
        set_flag(s!("poisoned"), false);
        let sentinel = rs_ls_wolong_cb_party_sentinel();
        let mut p = rs_ls_wolong_cb_party_first();
        while p != sentinel {
            let c = rs_ls_wolong_cb_living_from_handle(rs_ls_wolong_cb_player_handle(p));
            if !c.is_null() {
                rs_ls_wolong_cb_get_hit_by_spell_cure(c, rs_ls_wolong_cb_player_handle(p));
            }
            p = rs_ls_wolong_cb_player_next(p);
        }
    }
    if ieq(rs_ls_wolong_cb_action_name(action), s!("GotRing")) {
        rs_ls_wolong_cb_trigger_set_exit(s!("worldmap1"), null());
        rs_ls_wolong_cb_hud_show_message(xstr(516));
    }
    if ieq(rs_ls_wolong_cb_action_name(action), s!("OniHostile")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Piaobo#Oni"), 1);
    }
}

/// 0x4f55f0 ls_liangshan_start_wave1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_start_wave1() {
    super::count(C_LI_START_WAVE1);
    if !flag(s!("liangshan_flag_wave1")) {
        set_flag(s!("liangshan_flag_wave1"), true);
        rs_ls_wolong_cb_npc_send_go(s!("Orenian Soldier#w1"));
    }
}

/// 0x4f5630 ls_liangshan_use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_liangshan_use(name: *const c_char) -> c_char {
    super::count(C_LI_USE);
    if ieq(name, s!("worldmap1")) {
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(517), 5.0);
    }
    0
}
