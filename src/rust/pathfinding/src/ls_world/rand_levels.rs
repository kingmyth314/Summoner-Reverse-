//! The random-encounter levels' scripts with code of their own: game/level_script_rand_forest01.cpp (0x4f5910-),
//! _rand_hills01.cpp (0x4fa420-), _rand_forestnite1.cpp (0x4f5670-) and _rand_desert.cpp (0x4f4910). The three riders'
//! levels share one shape: the boss music after the intro, the level music after the kill, and on the _v2 script the
//! intro, dismount and escape cutscenes. The cutscene ends handed to script_play_cutscene are this module's own
//! `extern "C"` functions (the same ABI as `void (*)()`).

use super::ffi::*;
use super::strs::*;
use super::*;
use core::ptr::null;

#[inline(always)]
unsafe fn cs(name: *const u8, done: unsafe extern "C" fn()) {
    ls_world_cb_play_cutscene(name, Some(done));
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
/// The level change of a script exit: the map is remembered, entry 1, game sequence state 4.
unsafe fn change_level(file: *const u8, script: *const u8) {
    strcpy(ls_world_cb_level_prev_filename(), ls_world_cb_level_filename());
    strcpy(ls_world_cb_level_filename(), file);
    strcpy(ls_world_cb_level_script_name(), script);
    ls_world_cb_set_level_entry_point(1);
    ls_world_cb_gameseq_set_state(4);
}

// ---- rand-forest01 (the Serpent Rider on _v2; the Tome of the King of Talas on _v6) ----------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forest01_init() {
    count(C_F01_INIT);
    ls_rand_forest01_exit_pending = 0;
    level_music = ls_world_cb_music_find_by_name(c!("rand-forest01"));
    let mut chance = ls_world_cb_frand();
    if get_flag(cli(), c!("kingtalas_mq_talked_to_king")) {
        chance += 2.0; // one float operation, rounded at the store
    }
    if script_is(c!("rand-forest01_v6")) {
        if has(c!("Parchment#Tome Page 8")) {
            disable(c!("Gesualdo#part1"));
            disable(c!("King of Talas"));
            disable(c!("Crone of Savheo"));
            disable(c!("Trader#1"));
            disable(c!("Trader#2"));
            disable(c!("Trader#3"));
        } else if has(c!("Parchment#Tome Page 1"))
            && has(c!("Parchment#Tome Page 2"))
            && has(c!("Parchment#Tome Page 3"))
            && has(c!("Parchment#Tome Page 4"))
            && has(c!("Parchment#Tome Page 5"))
            && has(c!("Parchment#Tome Page 6"))
            && !has(c!("Parchment#Tome Page 7"))
        {
            disable(c!("Gesualdo#part2"));
            disable(c!("King of Talas"));
            disable(c!("Crone of Savheo"));
            disable(c!("Trader#1"));
            disable(c!("Trader#2"));
            disable(c!("Trader#3"));
        } else if chance < 0.5 && !get_flag(cli(), c!("kingtalas_mq_talked_to_king")) {
            disable(c!("Gesualdo#part1"));
            disable(c!("Gesualdo#part2"));
            disable(c!("Crone of Savheo"));
            disable(c!("Trader#1"));
            disable(c!("Trader#2"));
            disable(c!("Trader#3"));
        } else if get_flag(0x17, c!("crone_active")) && !get_flag(cli(), c!("crone_mq_gave_rose")) {
            disable(c!("Gesualdo#part1"));
            disable(c!("Gesualdo#part2"));
            disable(c!("King of Talas"));
            disable(c!("Trader#1"));
            disable(c!("Trader#2"));
            disable(c!("Trader#3"));
        } else {
            disable(c!("Gesualdo#part1"));
            disable(c!("Gesualdo#part2"));
            disable(c!("King of Talas"));
            disable(c!("Crone of Savheo"));
        }
    }
    if script_is(c!("rand-forest01_v2")) {
        set_flag(0xc, c!("got_ring_of_stone"), true);
        ls_world_cb_game_stage_set(6);
    }
    if get_flag(cli(), c!("serpent_killed")) {
        ls_rand_forest01_serpent_intro_done = 1;
        ls_rand_forest01_serpent_killed_done = 1;
    } else {
        ls_rand_forest01_serpent_intro_done = 0;
        ls_rand_forest01_serpent_killed_done = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forest01_frame() {
    count(C_F01_FRAME);
    if ls_rand_forest01_serpent_intro_done == 0
        && get_flag(cli(), c!("serpent_intro_played"))
        && game_flags & GF_CUTSCENE == 0
    {
        ls_rand_forest01_serpent_intro_done = 1;
        let music = ls_world_cb_music_find_by_name(c!("Boss"));
        ls_world_cb_music_play(music, true);
    }
    if ls_rand_forest01_serpent_killed_done == 0 && get_flag(cli(), c!("serpent_killed")) && game_flags & GF_CUTSCENE == 0 {
        ls_rand_forest01_serpent_killed_done = 1;
        ls_world_cb_music_play(level_music, true);
    }
    if script_is(c!("rand-forest01_v2")) {
        if !get_flag(cli(), c!("serpent_intro_played")) {
            script_use(c!("worldmap1"), null());
            cs(c!("Serpent-Intro"), rs_ls_world_rand_forest01_serpent_intro_cs_end);
            set_flag(cli(), c!("serpent_intro_played"), true);
        }
        if !get_flag(cli(), c!("serpent_dismount_played")) && ls_world_cb_boss_get(B_SERPENT_DISMOUNT_REACHED) == 1 {
            cs(c!("Serpent-Dismount"), rs_ls_world_rand_forest01_serpent_dismount_cs_end);
            set_flag(cli(), c!("serpent_dismount_played"), true);
        }
        if !get_flag(cli(), c!("serpent_killed")) {
            if ls_world_cb_serpent_get_rider().is_null() {
                count(C_EV_SERPENT_RIDER_NULL);
            } else if ls_world_cb_char_hp(ls_world_cb_serpent_get_rider()) <= 0.0 {
                exit(c!("worldmap1"), null());
                cs(c!("Serpent-Escape"), rs_ls_world_rand_forest01_serpent_escape_cs_end);
                set_flag(cli(), c!("serpent_killed"), true);
            }
        }
    }
    if game_flags & GF_CONVERSATION == 0 && ls_rand_forest01_exit_pending != 0 {
        change_level(c!("jadetemple"), c!("jadetemple_v2"));
        ls_rand_forest01_exit_pending = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forest01_serpent_intro_cs_end() {
    count(C_F01_INTRO_END);
    ls_world_cb_boss_set(B_SERPENT_COMBAT, 1);
    level_script_event_active = 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forest01_serpent_dismount_cs_end() {
    count(C_F01_DISMOUNT_END);
    ls_world_cb_boss_set(B_SERPENT_STAGE_TRIGGER, 1);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forest01_serpent_escape_cs_end() {
    count(C_F01_ESCAPE_END);
    if !get_flag(cli(), c!("serpent_killed2")) {
        disable(c!("Serpent Rider"));
        disable(c!("WarHorse1#$WHRS055"));
        set_flag(cli(), c!("serpent_killed2"), true);
        level_script_event_active = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forest01_action(action: *mut dialogue_action) {
    count(C_F01_ACTION);
    if stricmp(ls_world_cb_action_name(action), c!("EnterTome")) == 0 {
        ls_rand_forest01_exit_pending = 1;
    }
}

// ---- rand-hills01 (the Phoenix Rider on _v2; the way to Khosani) -----------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_init() {
    count(C_H01_INIT);
    level_music = ls_world_cb_music_find_by_name(c!("rand-hills01"));
    if script_is(c!("rand-hills01_v2")) {
        set_flag(0xe, c!("got_ring_of_fire"), true);
        ls_world_cb_game_stage_set(6);
    }
    ls_rand_hills01_found_khosani = 0;
    if get_flag(cli(), c!("phoenix_killed")) {
        ls_rand_hills01_phoenix_intro_done = 1;
        ls_rand_hills01_phoenix_killed_done = 1;
    } else {
        ls_rand_hills01_phoenix_intro_done = 0;
        ls_rand_hills01_phoenix_killed_done = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_frame() {
    count(C_H01_FRAME);
    if ls_rand_hills01_phoenix_intro_done == 0 && get_flag(cli(), c!("phoenix_intro_played")) && game_flags & GF_CUTSCENE == 0 {
        ls_rand_hills01_phoenix_intro_done = 1;
        let music = ls_world_cb_music_find_by_name(c!("Boss"));
        ls_world_cb_music_play(music, true);
    }
    if ls_rand_hills01_phoenix_killed_done == 0 && get_flag(cli(), c!("phoenix_killed")) && game_flags & GF_CUTSCENE == 0 {
        ls_rand_hills01_phoenix_killed_done = 1;
        ls_world_cb_music_play(level_music, true);
    }
    if script_is(c!("rand-hills01_v2")) {
        if !get_flag(cli(), c!("phoenix_intro_played")) {
            script_use(c!("worldmap1"), null());
            cs(c!("PHNX-Intro"), rs_ls_world_rand_hills01_phoenix_intro_cs_end);
            set_flag(cli(), c!("phoenix_intro_played"), true);
        }
        if !get_flag(cli(), c!("phoenix_dismount_played")) && ls_world_cb_boss_get(B_PHOENIX_DISMOUNT_REACHED) == 1 {
            cs(c!("PHNX-Dismount"), rs_ls_world_rand_hills01_phoenix_dismount_cs_end);
            set_flag(cli(), c!("phoenix_dismount_played"), true);
        }
        if !get_flag(cli(), c!("phoenix_killed")) {
            let rider = ls_world_cb_phoenix_find_rider();
            if rider.is_null() {
                count(C_EV_RIDER_NULL); // the original reads hp through NULL (the shim faults the same way)
            }
            if ls_world_cb_char_hp(rider) <= 0.0 && ls_world_cb_boss_get(B_PHOENIX_FLAGS) & PHOENIX_F_REBORN != 0 {
                exit(c!("worldmap1"), null());
                cs(c!("PHNX-Escape"), rs_ls_world_rand_hills01_phoenix_escape_cs_end);
                set_flag(cli(), c!("phoenix_killed"), true);
            }
        }
    }
    if game_flags & GF_CONVERSATION == 0 && ls_rand_hills01_found_khosani != 0 {
        rs_ls_world_rand_hills01_goto_khosanistrng();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_phoenix_intro_cs_end() {
    count(C_H01_INTRO_END);
    ls_world_cb_boss_set(B_PHOENIX_COMBAT, 1);
    level_script_event_active = 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_phoenix_dismount_cs_end() {
    count(C_H01_DISMOUNT_END);
    ls_world_cb_boss_set(B_PHOENIX_STAGE_TRIGGER, 1);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_phoenix_escape_cs_end() {
    count(C_H01_ESCAPE_END);
    if !get_flag(cli(), c!("phoenix_killed2")) {
        disable(c!("Phoenix Rider"));
        disable(c!("WarHorse1#$npc023"));
        set_flag(cli(), c!("phoenix_killed2"), true);
        level_script_event_active = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_goto_khosanistrng() {
    count(C_H01_GOTO_KHOSANI);
    change_level(c!("khosanistrng"), c!("khosanistrng"));
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_hills01_action(action: *mut dialogue_action) {
    count(C_H01_ACTION);
    if stricmp(ls_world_cb_action_name(action), c!("GotoKhosani")) == 0 {
        set_flag(4, c!("found_khosani"), true);
        ls_rand_hills01_found_khosani = 1;
    }
}

// ---- rand-forestnite1 (the Ghost Rider on _v2) -----------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forestnite1_init() {
    count(C_FN1_INIT);
    level_music = ls_world_cb_music_find_by_name(c!("rand-forestnite1"));
    if script_is(c!("rand-forestnite1_v2")) {
        ls_world_cb_game_stage_set(4);
    }
    if get_flag(cli(), c!("ghost_killed")) {
        ls_rand_forestnite1_ghost_intro_done = 1;
        ls_rand_forestnite1_ghost_killed_done = 1;
    } else {
        ls_rand_forestnite1_ghost_intro_done = 0;
        ls_rand_forestnite1_ghost_killed_done = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forestnite1_frame() {
    count(C_FN1_FRAME);
    if ls_rand_forestnite1_ghost_intro_done == 0 && get_flag(cli(), c!("ghost_intro_played")) && game_flags & GF_CUTSCENE == 0 {
        ls_rand_forestnite1_ghost_intro_done = 1;
        let music = ls_world_cb_music_find_by_name(c!("Boss"));
        ls_world_cb_music_play(music, true);
    }
    if ls_rand_forestnite1_ghost_killed_done == 0 && get_flag(cli(), c!("ghost_killed")) && game_flags & GF_CUTSCENE == 0 {
        ls_rand_forestnite1_ghost_killed_done = 1;
        ls_world_cb_music_play(level_music, true);
    }
    if !script_is(c!("rand-forestnite1_v2")) {
        return;
    }
    if !get_flag(cli(), c!("ghost_intro_played")) {
        script_use(c!("worldmap1"), null());
        cs(c!("Ghost-Intro"), rs_ls_world_rand_forestnite1_ghost_intro_cs_end);
        set_flag(cli(), c!("ghost_intro_played"), true);
    }
    if !get_flag(cli(), c!("ghost_dismount_played")) && ls_world_cb_boss_get(B_GHOST_DISMOUNT_REQUESTED) == 1 {
        cs(c!("Ghost-Dismount"), rs_ls_world_rand_forestnite1_ghost_dismount_cs_end);
        set_flag(cli(), c!("ghost_dismount_played"), true);
    }
    if !get_flag(cli(), c!("ghost_killed")) {
        let rider = ls_world_cb_ghost_find_rider();
        if rider.is_null() {
            count(C_EV_RIDER_NULL);
        }
        if ls_world_cb_char_hp(rider) <= 0.0 {
            exit(c!("worldmap1"), null());
            ls_world_cb_ghost_minions_deactivate();
            cs(c!("Ghost-Escape"), rs_ls_world_rand_forestnite1_ghost_escape_cs_end);
            set_flag(cli(), c!("ghost_killed"), true);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forestnite1_ghost_intro_cs_end() {
    count(C_FN1_INTRO_END);
    ls_world_cb_boss_set(B_GHOST_COMBAT, 1);
    level_script_event_active = 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forestnite1_ghost_dismount_cs_end() {
    count(C_FN1_DISMOUNT_END);
    ls_world_cb_boss_set(B_GHOST_DISMOUNT_DONE, 1);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_forestnite1_ghost_escape_cs_end() {
    count(C_FN1_ESCAPE_END);
    if !get_flag(cli(), c!("ghost_killed2")) {
        disable(c!("Ghost Rider"));
        disable(c!("WarHorse1#$WHRS055"));
        set_flag(cli(), c!("ghost_killed2"), true);
        level_script_event_active = 0;
    }
}

// ---- Rand-Desert --------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_rand_desert_init() {
    count(C_DESERT_INIT);
    level_music = ls_world_cb_music_find_by_name(c!("rand-desert"));
}
