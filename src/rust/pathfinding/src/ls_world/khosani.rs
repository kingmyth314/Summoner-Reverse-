//! The Khosani stronghold's script (game/level_script_khosanistrng.cpp, 0x4f3a80-) and the second laboratory's
//! (game/level_script_khosanilab2.cpp, 0x4f2250-: Pyrul's lair).

use super::ffi::*;
use super::strs::*;
use super::*;
use core::ptr::null;

#[inline(always)]
unsafe fn door(name: *const u8, open: bool) {
    ls_world_cb_door_apply_saved_state(name, open);
}
#[inline(always)]
unsafe fn disable(name: *const u8) {
    ls_world_cb_npc_set_disabled(name, true);
}
#[inline(always)]
unsafe fn has(name: *const u8) -> bool {
    ls_world_cb_party_count_item_by_name(name) != 0
}
#[inline(always)]
unsafe fn script_is(name: *const u8) -> bool {
    stricmp(ls_world_cb_level_script_name(), name) == 0
}
#[inline(always)]
unsafe fn idle() -> bool {
    ls_world_cb_conv_is_idle()
}
const GUARDIAN: *const u8 = c!("Guardian of the Stone Portal");

// ---- KhosaniStrng ------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanistrng_init() {
    count(C_KS_INIT);
    level_music = ls_world_cb_music_find_by_name(c!("KhosaniStrng"));
    if script_is(c!("khosanistrng_v6")) {
        ls_world_cb_game_stage_set(0x14);
        door(c!("door-fliplaby02"), true);
        door(c!("door-fliplaby01"), false);
        set_flag(cli(), c!("khosani_strng_ulsadana2"), false);
        script_use(c!("khosanilab"), null());
        script_use(c!("khosanilab2"), null());
    } else if script_is(c!("khosanistrng_v5")) {
        ls_world_cb_game_stage_set(0x12);
        set_flag(cli(), c!("khosani_strng_talked_to_portal"), true);
        set_flag(cli(), c!("khosani_strng_ulsadana2"), true);
        door(c!("door-fliplaby02"), false);
        door(c!("door-fliplaby01"), false);
        script_use(c!("khosanilab"), null());
        script_use(c!("khosanilab2"), null());
    } else if script_is(c!("khosanistrng_v4")) {
        ls_world_cb_game_stage_set(0x11);
        set_flag(cli(), c!("khosani_strng_talked_to_portal"), true);
        set_flag(cli(), c!("khosani_strng_ulsadana2"), true);
        door(c!("door-fliplaby02"), false);
        door(c!("door-fliplaby01"), true);
        ls_world_cb_print(c!("enabled kl2\n"));
        script_use(c!("khosanilab"), null());
        exit(c!("khosanilab2"), null());
    } else if script_is(c!("khosanistrng_v3")) {
        if !get_flag(cli(), c!("khosanistrng_st_Ulsadana_must_speak")) {
            set_flag(cli(), c!("khosani_strng_talked_to_portal"), false);
        }
        set_flag(cli(), c!("khosani_strng_ulsadana2"), false);
        ls_world_cb_game_stage_set(0xf);
        door(c!("door-fliplaby02"), true);
        door(c!("door-fliplaby01"), false);
        script_use(c!("khosanilab"), null());
        script_use(c!("khosanilab2"), null());
    } else if script_is(c!("khosanistrng_v2")) {
        set_flag(0xe, c!("got_ring_of_fire"), true);
        ls_world_cb_game_stage_set(6);
        set_flag(cli(), c!("khosani_strng_talked_to_portal"), true);
        set_flag(cli(), c!("khosani_strng_ulsadana2"), true);
        door(c!("door-fliplaby02"), false);
        door(c!("door-fliplaby01"), false);
        script_use(c!("khosanilab"), null());
        script_use(c!("khosanilab2"), null());
    } else {
        ls_world_cb_game_stage_set(5);
        if !get_flag(cli(), c!("khosani_strng_gate1")) && get_flag(cli(), c!("khosani_strng_guardian1")) {
            door(c!("door-fliplaby02"), true);
            set_flag(cli(), c!("khosani_strng_gate1"), true);
        }
        if !get_flag(cli(), c!("khosani_strng_gate2")) && get_flag(cli(), c!("khosani_strng_guardian2")) {
            door(c!("door-fliplaby01"), true);
            set_flag(cli(), c!("khosani_strng_gate2"), true);
        }
        ls_world_cb_print(c!("enabled kl1\n"));
        exit(c!("khosanilab"), null());
        script_use(c!("khosanilab2"), null());
    }

    set_flag(4, c!("found_khosani"), true);
    if get_flag(0x12, c!("crone_mq_gave_rose")) {
        disable(c!("Salamanka#1"));
        disable(c!("Salamanka#2"));
    }
    if !get_flag(cli(), c!("buy_seeds")) {
        disable(c!("Elarh the Merchant#act4"));
    }
    if get_flag(2, c!("extra_6")) {
        disable(c!("Saato the Priestess"));
    }
    if get_flag(2, c!("extra_7")) {
        disable(c!("Athodi the Priestess"));
    }
    if get_flag(2, c!("extra_8")) {
        disable(c!("Elarh the Merchant#act4"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanistrng_frame() {
    count(C_KS_FRAME);
    if !get_flag(0xe, c!("got_ring_of_fire")) {
        if !get_flag(cli(), c!("khosani_intro")) {
            set_flag(cli(), c!("khosani_intro"), true);
            ls_world_cb_play_cutscene(c!("Nar-KhosaniStronghold"), None);
        }
        if idle() && !get_flag(cli(), c!("khosani_strng_guardian1")) {
            ls_world_cb_npc_talk(GUARDIAN);
            set_flag(cli(), c!("khosani_strng_guardian1"), true);
        }
        if !get_flag(cli(), c!("khosani_strng_guardian2"))
            && idle()
            && get_flag(cli(), c!("khosani_strng_ulsadana"))
            && ls_world_cb_npc_near_player(GUARDIAN, 7.0)
        {
            ls_world_cb_npc_talk(GUARDIAN);
            set_flag(cli(), c!("khosani_strng_guardian2"), true);
        }
        if !get_flag(cli(), c!("khosani_strng_gate1"))
            && ls_world_cb_check_navpoint(ls_world_cb_object_find(GUARDIAN), c!("$npc059"), 2.0)
            && ls_world_cb_player_near_navpoint(c!("$npc059"), 5.0)
        {
            door(c!("door-fliplaby02"), true);
            set_flag(cli(), c!("khosani_strng_gate1"), true);
        }
        if !get_flag(cli(), c!("khosani_strng_gate2"))
            && ls_world_cb_check_navpoint(ls_world_cb_object_find(GUARDIAN), c!("$npc063"), 2.0)
            && ls_world_cb_player_near_navpoint(c!("$npc063"), 5.0)
        {
            door(c!("door-fliplaby01"), true);
            set_flag(cli(), c!("khosani_strng_gate2"), true);
        }
    } else {
        rs_ls_world_khosanistrng_talked_to_portal();
        if !get_flag(cli(), c!("act4_intro")) && script_is(c!("khosanistrng_v3")) {
            ls_world_cb_play_cutscene(c!("Act4-Intro"), None);
            set_flag(cli(), c!("act4_intro"), true);
        }
    }
    if !get_flag(cli(), c!("khosani_strng_ulsadana2")) && idle() && ls_world_cb_player_near_navpoint(c!("$npc064"), 3.0) {
        ls_world_cb_npc_talk(c!("Ulsadana"));
        set_flag(cli(), c!("khosani_strng_ulsadana2"), true);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanistrng_talked_to_portal() {
    count(C_KS_TALKED_TO_PORTAL);
    if !get_flag(cli(), c!("khosani_strng_talked_to_portal")) && idle() {
        set_flag(cli(), c!("khosani_strng_talked_to_portal"), true);
        ls_world_cb_npc_talk(GUARDIAN);
    }
}

/// The "Hail" to "Hail"#2 switch of the Khosani speakers `<prefix>1` .. `<prefix>last`.
unsafe fn hail2(prefix: *const u8, last: i32) {
    let mut name = [0u8; 0x30];
    let mut i = 1;
    while i <= last {
        fmt_prefix_int(name.as_mut_ptr(), prefix, i);
        ls_world_cb_set_topic_available(name.as_ptr(), c!("\"Hail\"#2"), true);
        ls_world_cb_set_topic_available(name.as_ptr(), c!("\"Hail\""), false);
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanistrng_action(action: *mut dialogue_action) {
    count(C_KS_ACTION);
    let an = ls_world_cb_action_name(action);
    if stricmp(an, c!("Ulsadana")) == 0 {
        hail2(c!("Khosani Master#"), 7);
        hail2(c!("Khosani Merchant#"), 4);
        hail2(c!("Khosani Priestess#"), 9);
        ls_world_cb_set_topic_available(c!("Keeper of Lore"), c!("\"Hail\"#2"), true);
        ls_world_cb_set_topic_available(c!("Keeper of Lore"), c!("\"Hail\""), false);
        set_flag(cli(), c!("khosani_strng_ulsadana"), true);
    } else if stricmp(an, c!("LeadPlayer")) == 0 {
        ls_world_cb_npc_goto_label(GUARDIAN, 1);
    } else if stricmp(an, c!("LeadPlayer2")) == 0 {
        ls_world_cb_npc_goto_label(GUARDIAN, 2);
    } else if stricmp(an, c!("OpenLab2")) == 0 {
        door(c!("door-fliplaby01"), true);
    } else if stricmp(an, c!("CheckItems")) == 0 {
        let all = has(c!("Huk Kinar's Skull")) && has(c!("Udakar's Heart")) && has(c!("Bacite's Gallbladder"));
        ls_world_cb_set_topic_available(
            c!("Ilaru the Priestess#act4"),
            c!("Give her the skull, heart, & gallbladder."),
            all,
        );
    } else if stricmp(an, c!("CheckMaps")) == 0 {
        let all = has(c!("Umakil Carving")) && has(c!("Dehilos Carving")) && has(c!("Muhul Carving"));
        ls_world_cb_set_topic_available(c!("Kiva the Priestess"), c!("Give Kiva the map and carvings."), all);
    } else if stricmp(an, c!("HideSaato")) == 0 {
        set_flag(2, c!("extra_6"), true);
    } else if stricmp(an, c!("HideAthodi")) == 0 {
        set_flag(2, c!("extra_7"), true);
    } else if stricmp(an, c!("HideElarh")) == 0 {
        set_flag(2, c!("extra_8"), true);
    }
}

// ---- KhosaniLab2 --------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanilab2_init() {
    count(C_KL2_INIT);
    level_music = ls_world_cb_music_find_by_name(c!("KhosaniLab"));
    ls_world_cb_game_stage_set(0x11);
    door(c!("BOSS-GateA-Door01"), true);
    door(c!("BOSS-GateB-Door01"), false);
    ls_world_cb_boss_set(B_PYRUL_COMBAT, 0);
    ls_khosanilab2_pyrulstart_done = 0;
    ls_khosanilab2_trapped_pyrul_done = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanilab2_frame() {
    count(C_KL2_FRAME);
    rs_ls_world_khosanilab2_flag_pyrulstart();
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanilab2_flag_pyrulstart() {
    count(C_KL2_PYRULSTART);
    if !get_flag(cli(), c!("pyrulstart")) && ls_world_cb_player_near_navpoint(c!("$salstart"), 4.0) {
        set_flag(cli(), c!("pyrulstart"), true);
        door(c!("BOSS-GateA-Door01"), false);
        ls_world_cb_play_cutscene(c!("Pyrul-Intro"), Some(rs_ls_world_khosanilab2_pyrul_intro_cs_end));
    }
    if ls_khosanilab2_pyrulstart_done == 0 && get_flag(cli(), c!("pyrulstart")) && game_flags & GF_CUTSCENE == 0 {
        ls_khosanilab2_pyrulstart_done = 1;
        let music = ls_world_cb_music_find_by_name(c!("Pyrul"));
        ls_world_cb_music_play(music, true);
    }
    if !get_flag(cli(), c!("trapped_pyrul")) && ls_world_cb_npc_is_dead(c!("Pyrul")) {
        set_flag(cli(), c!("trapped_pyrul"), true);
        ls_world_cb_npc_drop_loot(c!("Pyrul"));
        ls_world_cb_play_cutscene(c!("Pyrul-Death"), Some(rs_ls_world_khosanilab2_pyrul_death_cs_end));
        door(c!("BOSS-GateB-Door01"), true);
    }
    if ls_khosanilab2_trapped_pyrul_done == 0 && get_flag(cli(), c!("trapped_pyrul")) && game_flags & GF_CUTSCENE == 0 {
        ls_khosanilab2_trapped_pyrul_done = 1;
        ls_world_cb_music_play(ls_world_cb_music_find_by_name(c!("KhosaniLab")), true);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanilab2_pyrul_intro_cs_end() {
    count(C_KL2_INTRO_END);
    ls_world_cb_boss_set(B_PYRUL_COMBAT, 1);
    level_script_event_active = 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_khosanilab2_pyrul_death_cs_end() {
    count(C_KL2_DEATH_END);
    disable(c!("Pyrul"));
    ls_world_cb_boss_set(B_PYRUL_COMBAT, 0);
    level_script_event_active = 0;
}
