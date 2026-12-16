//! game/level_script_jadetemple.cpp (0x4effe0-0x4f0d70): the Jade Temple ("jadetemple": the Tiger and Ghost Riders,
//! Murod and Murod Oni, the trip to the Khosani stronghold, Gongji's dragon scales; "jadetemple_v2": the four riders
//! for the Spirit of Laharah). The static initialiser pair of the two timers (0x4effb0 / 0x4effc0) stays C++.
//! Notes: src/rust/notes/ls_wolong.md.

use super::*;
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut};

extern "C" {
    static mut ls_jadetemple_murod_intro_done: u8; // 0x257e9bc
    static mut ls_jadetemple_tiger_dead_done: u8; // 0x257e9bd
    static mut ls_jadetemple_murod_dead_done: u8; // 0x257e9c4
    static mut ls_jadetemple_tg_intro_done: u8; // 0x257e9c5
    static mut ls_jadetemple_place_pending: u8; // 0x257e9cc
    static mut ls_jadetemple_fade_timer: GameTimer; // 0x257e9c8
    static mut ls_jadetemple_tiger2_timer: GameTimer; // 0x257e9c0
}

/// 0x4effe0 ls_jadetemple_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_init() {
    super::count(C_JT_INIT);
    set_level_music(rs_ls_wolong_cb_music_find_by_name(s!("jadetemple")));
    if ieq(rs_ls_wolong_cb_level_script_name(), s!("jadetemple_v2")) {
        rs_ls_wolong_cb_tiger_set_solo(rs_ls_wolong_cb_object_find_character(s!("Tiger Rider")));
        rs_ls_wolong_cb_ghost_set_solo(rs_ls_wolong_cb_object_find_character(s!("Ghost Rider")));
        rs_ls_wolong_cb_serpent_set_solo(rs_ls_wolong_cb_object_find_character(s!("Serpent Rider")));
        rs_ls_wolong_cb_phoenix_set_solo(rs_ls_wolong_cb_object_find_character(s!("Phoenix Rider")));
        rs_ls_wolong_cb_timer_invalidate(addr_of_mut!(ls_jadetemple_fade_timer));
        rs_ls_wolong_cb_timer_invalidate(addr_of_mut!(ls_jadetemple_tiger2_timer));
        setb(addr_of_mut!(ls_jadetemple_place_pending), false);
        return;
    }
    rs_ls_wolong_cb_game_stage_set(0xe);
    let murod = flag(s!("murod_dead"));
    setb(addr_of_mut!(ls_jadetemple_murod_intro_done), murod);
    setb(addr_of_mut!(ls_jadetemple_murod_dead_done), murod);
    let riders = flag(s!("ghost_dead")) && flag(s!("tiger_dead"));
    setb(addr_of_mut!(ls_jadetemple_place_pending), false);
    setb(addr_of_mut!(ls_jadetemple_tg_intro_done), riders);
    setb(addr_of_mut!(ls_jadetemple_tiger_dead_done), riders);
}

/// 0x4f0110 ls_jadetemple_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_frame() {
    super::count(C_JT_FRAME);
    if ieq(rs_ls_wolong_cb_level_script_name(), s!("jadetemple_v2")) {
        rs_ls_wolong_lsf_tiger2_dead();
    } else {
        rs_ls_wolong_lsf_tg_intro();
        rs_ls_wolong_lsf_murod_intro();
    }
    if getb(addr_of!(ls_jadetemple_place_pending)) && no_game_flag(GF_CONVERSATION) {
        rs_ls_wolong_ls_jadetemple_finish();
        setb(addr_of_mut!(ls_jadetemple_place_pending), false);
    }
}

/// 0x4f0160 lsf_tg_intro.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_tg_intro() {
    super::count(C_JT_TG_INTRO);
    if !getb(addr_of!(ls_jadetemple_tg_intro_done)) && flag(s!("tg_intro")) && no_game_flag(GF_CUTSCENE) {
        setb(addr_of_mut!(ls_jadetemple_tg_intro_done), true);
        let music = rs_ls_wolong_cb_music_find_by_name(s!("Boss"));
        rs_ls_wolong_cb_music_play(music, true);
    }
    if !getb(addr_of!(ls_jadetemple_tiger_dead_done))
        && flag(s!("tiger_dead"))
        && flag(s!("ghost_dead"))
        && no_game_flag(GF_CUTSCENE)
    {
        rs_ls_wolong_cb_door_apply_saved_state(s!("FrontDoor"), true);
        setb(addr_of_mut!(ls_jadetemple_tiger_dead_done), true);
        rs_ls_wolong_cb_music_play(get_level_music(), true);
        set_event_active(false);
    }
    if !flag(s!("tg_intro")) {
        if rs_ls_wolong_cb_player_near_navpoint(s!("$tgtrigger"), 24.0) {
            rs_ls_wolong_cb_play_cutscene(s!("Tiger-Ghost-Intro"), Some(rs_ls_wolong_ls_jadetemple_tiger_ghost_intro_cs_end));
            set_flag(s!("tg_intro"), true);
        }
        return;
    }
    if !flag(s!("tiger_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Tiger Rider")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Tiger Rider"), 2);
        set_flag(s!("tiger_dead"), true);
    }
    if !flag(s!("ghost_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Ghost Rider")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Ghost Rider"), 2);
        set_flag(s!("ghost_dead"), true);
    }
}

/// 0x4f0320 ls_jadetemple_tiger_ghost_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_tiger_ghost_intro_cs_end() {
    super::count(C_JT_TIGER_GHOST_CS_END);
    rs_ls_wolong_cb_npc_send_go(s!("Tiger Rider"));
    rs_ls_wolong_cb_npc_send_go(s!("Ghost Rider"));
    rs_ls_wolong_cb_tiger_set_solo(rs_ls_wolong_cb_object_find_character(s!("Tiger Rider")));
    rs_ls_wolong_cb_ghost_set_solo(rs_ls_wolong_cb_object_find_character(s!("Ghost Rider")));
    set_event_active(true);
}

/// 0x4f0360 lsf_tiger2_dead: jadetemple_v2's four riders, the Spirit of Laharah, then the fade to the world map.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_tiger2_dead() {
    super::count(C_JT_TIGER2_DEAD);
    if !flag(s!("tiger2_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Tiger Rider")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Tiger Rider"), 2);
        set_flag(s!("tiger2_dead"), true);
    }
    if !flag(s!("ghost2_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Ghost Rider")) {
        rs_ls_wolong_cb_ghost_minions_deactivate();
        rs_ls_wolong_cb_npc_goto_label(s!("Ghost Rider"), 2);
        set_flag(s!("ghost2_dead"), true);
    }
    if !flag(s!("serpent2_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Serpent Rider")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Serpent Rider"), 2);
        set_flag(s!("serpent2_dead"), true);
    }
    if !flag(s!("phoenix2_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Phoenix Rider")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Phoenix Rider"), 2);
        set_flag(s!("phoenix2_dead"), true);
    }
    let tiger2 = addr_of_mut!(ls_jadetemple_tiger2_timer);
    let fade = addr_of_mut!(ls_jadetemple_fade_timer);
    if !flag(s!("got_laharah_spirit")) {
        if flag(s!("ghost2_dead")) && flag(s!("tiger2_dead")) && flag(s!("phoenix2_dead")) && flag(s!("serpent2_dead")) {
            set_flag(s!("got_laharah_spirit"), true);
            rs_ls_wolong_cb_hud_show_message(xstr(490));
            rs_ls_wolong_cb_timer_set_timeout(tiger2, 8000);
            set_event_active(false);
        }
    } else if rs_ls_wolong_cb_timer_elapsed(tiger2) {
        rs_ls_wolong_cb_timer_invalidate(tiger2);
        rs_ls_wolong_cb_timer_set_timeout(fade, 5000);
        rs_ls_wolong_cb_gr_fade_out(5000);
    } else if rs_ls_wolong_cb_timer_valid(fade) {
        if rs_ls_wolong_cb_interface_get_screen() == 4 {
            rs_ls_wolong_cb_interface_set_screen_0();
        }
        if rs_ls_wolong_cb_timer_elapsed(fade) {
            rs_ls_wolong_cb_gr_fade_in(2000);
            change_level(s!("worldmap1"), s!("worldmap1"), 5);
        }
    }
}

/// The inline level change: `strcpy(level_prev_filename, level_filename); strcpy(level_filename, file);
/// strcpy(level_script_name, script); level_entry_point = entry; gameseq_set_state(4)`.
unsafe fn change_level(file: *const c_char, script: *const c_char, entry: i32) {
    strcpy(rs_ls_wolong_cb_level_prev_filename(), rs_ls_wolong_cb_level_filename());
    strcpy(rs_ls_wolong_cb_level_filename(), file);
    strcpy(rs_ls_wolong_cb_level_script_name(), script);
    rs_ls_wolong_cb_set_level_entry_point(entry);
    rs_ls_wolong_cb_gameseq_set_state(4);
}

/// 0x4f0680 lsf_murod_intro.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_murod_intro() {
    super::count(C_JT_MUROD_INTRO);
    if !getb(addr_of!(ls_jadetemple_murod_intro_done)) && flag(s!("murod_intro")) && no_game_flag(GF_CUTSCENE) {
        setb(addr_of_mut!(ls_jadetemple_murod_intro_done), true);
        let music = rs_ls_wolong_cb_music_find_by_name(s!("Boss"));
        rs_ls_wolong_cb_music_play(music, true);
    }
    if !getb(addr_of!(ls_jadetemple_murod_dead_done)) && flag(s!("murod_dead")) && no_game_flag(GF_CUTSCENE) {
        setb(addr_of_mut!(ls_jadetemple_murod_dead_done), true);
        rs_ls_wolong_cb_music_play(get_level_music(), true);
    }
    if !flag(s!("murod_intro")) {
        if rs_ls_wolong_cb_player_near_navpoint(s!("$murodtrigger"), 8.0) {
            set_flag(s!("murod_intro"), true);
            rs_ls_wolong_cb_play_cutscene(s!("Murod-Intro"), Some(rs_ls_wolong_ls_jadetemple_murod_intro_cs_end));
        }
        return;
    }
    if !flag(s!("murod_xform")) {
        if rs_ls_wolong_cb_npc_is_dead(s!("Murod")) {
            rs_ls_wolong_cb_npc_drop_loot(s!("Murod"));
            set_flag(s!("murod_xform"), true);
            rs_ls_wolong_cb_play_cutscene(s!("Murod-Trans"), Some(rs_ls_wolong_ls_jadetemple_murod_trans_cs_end));
        }
        return;
    }
    if !flag(s!("murod_dead")) && rs_ls_wolong_cb_npc_is_dead(s!("Murod Oni")) {
        rs_ls_wolong_cb_npc_drop_loot(s!("Murod Oni"));
        set_flag(s!("murod_dead"), true);
        rs_ls_wolong_cb_play_cutscene(s!("Murod-Death"), Some(rs_ls_wolong_ls_jadetemple_murod_death_cs_end));
    }
}

/// 0x4f0840 ls_jadetemple_murod_intro_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_murod_intro_cs_end() {
    super::count(C_JT_MUROD_INTRO_CS_END);
    rs_ls_wolong_cb_npc_send_go(s!("Murod"));
    set_event_active(true);
}

/// 0x4f0860 ls_jadetemple_murod_trans_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_murod_trans_cs_end() {
    super::count(C_JT_MUROD_TRANS_CS_END);
    rs_ls_wolong_cb_npc_set_disabled(s!("Murod"), true);
    rs_ls_wolong_cb_npc_goto_label(s!("Murod Oni"), 1);
}

/// 0x4f0880 ls_jadetemple_murod_death_cs_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_murod_death_cs_end() {
    super::count(C_JT_MUROD_DEATH_CS_END);
    rs_ls_wolong_cb_npc_set_disabled(s!("Murod Oni"), true);
    rs_ls_wolong_cb_party_acquire_item(s!("Ring of Jade"), 1);
    set_flag(s!("got_ring_of_jade"), true);
    set_event_active(false);
    rs_ls_wolong_cb_party_remove_member(s!("Jekhar"));
    rs_ls_wolong_cb_party_remove_member(s!("Flece"));
    rs_ls_wolong_cb_party_remove_member(s!("Rosalind"));
    rs_ls_wolong_cb_hud_show_message(xstr(491));
    for n in [
        s!("Qifeng"),
        s!("Jekhar#npc"),
        s!("Flece#npc"),
        s!("Rosalind#npc"),
        s!("Jade Temple Priest#1"),
        s!("Gongji"),
        s!("Jade Temple Priest#3"),
        s!("Jade Temple Soldier#1"),
        s!("Jade Temple Soldier#2"),
        s!("Jade Temple Soldier#3"),
        s!("Jade Temple Soldier#4"),
        s!("Jade Temple Soldier#5"),
        s!("Jade Temple Soldier#6"),
    ] {
        rs_ls_wolong_cb_npc_goto_label(n, 1);
    }
}

/// 0x4f0990 ls_jadetemple_finish: the companions rejoin; khosanistrng (script khosanistrng_v3, entry 1).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_finish() {
    super::count(C_JT_FINISH);
    rs_ls_wolong_cb_party_add_member(s!("Jekhar"));
    rs_ls_wolong_cb_party_add_member(s!("Rosalind"));
    rs_ls_wolong_cb_party_add_member(s!("Flece"));
    change_level(s!("khosanistrng"), s!("khosanistrng_v3"), 1);
}

/// The inline "lost item" block of LoseScales (jt_lose_item, D13203): the item pointer is formed before the index is
/// checked, as in the C++.
unsafe fn lose_item(name: *const c_char, line: *mut c_char) {
    let mut item_name = [0 as c_char; 256];
    let t = rs_ls_wolong_cb_item_type_find(name);
    let tp = rs_ls_wolong_cb_item_type_ptr(t);
    let slot = rs_ls_wolong_cb_party_inventory_find_type(tp);
    if slot >= 0 && t >= 0 {
        super::count(C_EV_SCALE_LOST);
        let n = rs_ls_wolong_cb_inventory_count(slot);
        if n > 1 {
            rs_ls_wolong_cb_inventory_set_count(slot, n - 1);
        } else {
            rs_ls_wolong_cb_party_inventory_remove(slot, true, 1);
        }
        rs_ls_wolong_cb_item_get_display_name(item_name.as_mut_ptr(), tp);
        rs_ls_wolong_cb_sprintf_s(line, xstr(475), item_name.as_ptr());
        rs_ls_wolong_cb_dialogue_show_line(line, 1);
    }
}

/// 0x4f0a40 ls_jadetemple_action.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_jadetemple_action(action: *mut dialogue_action) {
    super::count(C_JT_ACTION);
    let mut line = [0 as c_char; 256];
    if ieq(rs_ls_wolong_cb_action_name(action), s!("EndCutscene")) {
        setb(addr_of_mut!(ls_jadetemple_place_pending), true);
    }
    if ieq(rs_ls_wolong_cb_action_name(action), s!("CheckScales")) {
        let mut scales = 0;
        if rs_ls_wolong_cb_party_count_item_by_name(s!("Green Dragon Scale")) != 0 {
            scales = 1;
        }
        if rs_ls_wolong_cb_party_count_item_by_name(s!("Red Dragon Scale")) != 0 {
            scales += 1;
        }
        if rs_ls_wolong_cb_party_count_item_by_name(s!("Gray Dragon Scale")) != 0 {
            scales += 1;
        }
        if rs_ls_wolong_cb_party_count_item_by_name(s!("Blue Dragon Scale")) != 0 {
            scales += 1;
        }
        if scales > 0 {
            rs_ls_wolong_cb_set_topic_available(s!("Gongji"), s!("\"I found what you are seeking.\""), true);
            rs_ls_wolong_cb_set_topic_available(s!("Gongji"), s!("Keep the dragon scales"), true);
        }
        match scales {
            1 => rs_ls_wolong_cb_set_topic_available(s!("Gongji"), s!("Give him the dragon scale.#1"), true),
            2 => rs_ls_wolong_cb_set_topic_available(s!("Gongji"), s!("Give him both dragon scales.#2"), true),
            3 => rs_ls_wolong_cb_set_topic_available(s!("Gongji"), s!("Give him the three dragon scales.#3"), true),
            4 => rs_ls_wolong_cb_set_topic_available(s!("Gongji"), s!("Give him the four dragon scales.#4"), true),
            _ => {}
        }
    }
    if ieq(rs_ls_wolong_cb_action_name(action), s!("LoseScales")) {
        lose_item(s!("Red Dragon Scale"), line.as_mut_ptr());
        lose_item(s!("Green Dragon Scale"), line.as_mut_ptr());
        lose_item(s!("Blue Dragon Scale"), line.as_mut_ptr());
        lose_item(s!("Gray Dragon Scale"), line.as_mut_ptr());
    }
}
