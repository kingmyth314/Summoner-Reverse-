//! game/level_script_worldmap.cpp (Sum.exe 0x4fb510-0x4fd6e1): the world map's script. Every function is a
//! transliteration of the C++ (the same calls in the same order: game_stage_get is called again in each else-if,
//! frand is drawn exactly where the C++ draws it, short-circuits included).

use super::ffi::*;
use super::strs::*;
use super::*;
use crate::glue::sqrt_f64;
use core::ptr::{addr_of_mut, null, null_mut};

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_init() {
    count(C_WM_INIT);
    ls_world_cb_game_stage_get();
    let mut i = 0;
    while i < ls_worldmap1_num_encounter_levels {
        if stricmp(ls_world_cb_level_prev_filename(), ls_worldmap1_encounter_levels[i as usize]) == 0 {
            let start = addr_of_mut!(ls_worldmap1_start);
            (*start).pos.x = ls_world_cb_get_float(cli(), c!("worldmap_last_pos_x"));
            (*start).pos.y = ls_world_cb_get_float(cli(), c!("worldmap_last_pos_y"));
            (*start).pos.z = ls_world_cb_get_float(cli(), c!("worldmap_last_pos_z"));
            (*start).layer = ls_world_cb_get_int(cli(), c!("worldmap_last_pos_plane"));
            (*start).heading = ls_world_cb_get_float(cli(), c!("worldmap_last_pos_heading"));
            ls_world_cb_set_player_start(0, start);
            ls_world_cb_set_player_start(1, start);
            ls_world_cb_set_player_start(2, start);
            ls_world_cb_set_player_start(3, start);
            break;
        }
        i += 1;
    }
    rs_ls_world_worldmap1_setup_lenele();
    rs_ls_world_worldmap1_setup_masad();
    rs_ls_world_worldmap1_setup_iona();
    rs_ls_world_worldmap1_setup_ikaemos();
    rs_ls_world_worldmap1_setup_khosani();
    rs_ls_world_worldmap1_setup_jadetemple();
    rs_ls_world_worldmap1_setup_wolong();
    rs_ls_world_worldmap1_setup_liangshan();
    ls_world_cb_wm_timer_set_timeout(20000);
    level_music = ls_world_cb_music_find_by_name(c!("worldmap1"));
    let cc = ls_world_cb_cur_character();
    // (walk_speed + run_speed) * 0.5f: one double expression, rounded at the float parameter.
    let speed = ((w(ls_world_cb_char_walk_speed(cc)) + w(ls_world_cb_char_run_speed(cc))) * 0.5) as f32;
    ls_world_cb_char_set_speed_scale(cc, speed, true);
    let sentinel = ls_world_cb_living_sentinel();
    let mut c = ls_world_cb_char_live_next(sentinel);
    while c != sentinel {
        if ls_world_cb_char_type(c) == 7 && c != ls_world_cb_cur_character() {
            ls_world_cb_char_set_ai_active(c, 0);
            ls_world_cb_char_set_flags(c, ls_world_cb_char_flags(c) | CF_HIDDEN);
        } else if ls_world_cb_char_type(c) == 7 && c == ls_world_cb_cur_character() {
            ls_world_cb_char_set_ai_active(c, 1);
            ls_world_cb_char_set_flags(c, ls_world_cb_char_flags(c) & !CF_HIDDEN);
        }
        c = ls_world_cb_char_live_next(c);
    }
}

// ---- the location exits ----------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_lenele() {
    count(C_WM_SETUP_LENELE);
    if stage() >= 15 {
        exit(c!("lenele3d"), null());
        script_use(c!("lenele2d"), null());
        script_use(c!("lenele1d"), c!("lenele1d"));
        script_use(c!("lenele1d"), c!("lenele1d_v2"));
        script_use(c!("lenele1d"), c!("lenele1d_v3"));
    } else if stage() >= 7 {
        script_use(c!("lenele3d"), null());
        exit(c!("lenele2d"), null());
        script_use(c!("lenele1d"), c!("lenele1d"));
        script_use(c!("lenele1d"), c!("lenele1d_v2"));
        script_use(c!("lenele1d"), c!("lenele1d_v3"));
    } else if stage() >= 6 {
        script_use(c!("lenele3d"), null());
        script_use(c!("lenele2d"), null());
        script_use(c!("lenele1d"), c!("lenele1d"));
        script_use(c!("lenele1d"), c!("lenele1d_v2"));
        exit(c!("lenele1d"), c!("lenele1d_v3"));
    } else if stage() >= 4 {
        script_use(c!("lenele3d"), null());
        script_use(c!("lenele2d"), null());
        script_use(c!("lenele1d"), c!("lenele1d"));
        exit(c!("lenele1d"), c!("lenele1d_v2"));
        script_use(c!("lenele1d"), c!("lenele1d_v3"));
    } else {
        script_use(c!("lenele3d"), null());
        script_use(c!("lenele2d"), null());
        exit(c!("lenele1d"), c!("lenele1d"));
        script_use(c!("lenele1d"), c!("lenele1d_v2"));
        script_use(c!("lenele1d"), c!("lenele1d_v3"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_masad() {
    count(C_WM_SETUP_MASAD);
    if stage() >= 9 {
        script_use(c!("masad"), c!("masad_v2"));
        ls_world_cb_lobjs_hide_by_prefix(c!("Masad"));
    } else {
        exit(c!("masad"), c!("masad_v2"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_iona() {
    count(C_WM_SETUP_IONA);
    if stage() >= 16 {
        script_use(c!("ionaext"), null());
        script_use(c!("ionaext02"), c!("ionaext02"));
        exit(c!("ionaext02"), c!("ionaext02_v2"));
    } else if stage() >= 9 {
        script_use(c!("ionaext"), null());
        exit(c!("ionaext02"), c!("ionaext02"));
        script_use(c!("ionaext02"), c!("ionaext02_v2"));
    } else if stage() >= 2 {
        exit(c!("ionaext"), null());
        script_use(c!("ionaext02"), c!("ionaext02"));
        script_use(c!("ionaext02"), c!("ionaext02_v2"));
    } else {
        script_use(c!("ionaext"), null());
        script_use(c!("ionaext02"), c!("ionaext02"));
        script_use(c!("ionaext02"), c!("ionaext02_v2"));
        ls_world_cb_lobjs_hide_by_prefix(c!("Iona"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_ikaemos() {
    count(C_WM_SETUP_IKAEMOS);
    if stage() >= 9 {
        script_use(c!("ikaemosext"), null());
        exit(c!("ikaemosext2"), null());
    } else if get_flag(5, c!("got_ikaemos_map")) {
        exit(c!("ikaemosext"), null());
        script_use(c!("ikaemosext2"), null());
    } else {
        script_use(c!("ikaemosext"), null());
        script_use(c!("ikaemosext2"), null());
        ls_world_cb_lobjs_hide_by_prefix(c!("Ikaemos"));
    }
}

/// The six khosanistrng triggers: the one numbered `exit_at` (1-6) is the exit, the rest script uses (0: none).
unsafe fn khosani_triggers(exit_at: i32) {
    const V: [*const u8; 6] = [
        c!("khosanistrng"),
        c!("khosanistrng_v2"),
        c!("khosanistrng_v3"),
        c!("khosanistrng_v4"),
        c!("khosanistrng_v5"),
        c!("khosanistrng_v6"),
    ];
    let mut k = 0;
    while k < 6 {
        if k as i32 + 1 == exit_at {
            exit(c!("khosanistrng"), V[k]);
        } else {
            script_use(c!("khosanistrng"), V[k]);
        }
        k += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_khosani() {
    count(C_WM_SETUP_KHOSANI);
    if stage() >= 20 {
        khosani_triggers(6);
    } else if stage() >= 18 {
        khosani_triggers(5);
    } else if stage() >= 17 {
        khosani_triggers(4);
    } else if stage() >= 9 {
        khosani_triggers(3);
    } else if get_flag(14, c!("got_ring_of_fire")) {
        khosani_triggers(2);
    } else if get_flag(cli(), c!("found_khosani")) {
        khosani_triggers(1);
    } else {
        khosani_triggers(0);
        ls_world_cb_lobjs_hide_by_prefix(c!("Khosani"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_jadetemple() {
    count(C_WM_SETUP_JADETEMPLE);
    if stage() >= 14 {
        script_use(c!("eleh"), null());
        exit(c!("jadetemple"), null());
    } else {
        script_use(c!("eleh"), null());
        script_use(c!("jadetemple"), null());
        ls_world_cb_lobjs_hide_by_prefix(c!("JTE"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_wolong() {
    count(C_WM_SETUP_WOLONG);
    if stage() >= 13 {
        script_use(c!("wolong"), null());
        exit(c!("wolong2"), c!("wolong2_v2"));
    } else {
        exit(c!("wolong"), null());
        script_use(c!("wolong2"), c!("wolong2_v2"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_setup_liangshan() {
    count(C_WM_SETUP_LIANGSHAN);
    if stage() >= 13 {
        exit(c!("liangshan"), null());
    } else {
        script_use(c!("liangshan"), null());
        ls_world_cb_lobjs_hide_by_prefix(c!("Liangshan"));
    }
}

// ---- random encounters ----------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_frame() {
    count(C_WM_FRAME);
    if rs_ls_world_worldmap1_roll_encounter() {
        ls_world_cb_hud_show_message(ls_world_cb_xstr(568));
        let (mut p, mut b, mut h) = (0.0f32, 0.0f32, 0.0f32);
        ls_world_cb_char_extract_angles(ls_world_cb_cur_character(), &mut p, &mut b, &mut h);
        (*addr_of_mut!(ls_worldmap1_start)).heading = h;
        let mut pos = vector3::default();
        ls_world_cb_char_pos(ls_world_cb_cur_character(), &mut pos);
        ls_world_cb_set_float(cli(), c!("worldmap_last_pos_x"), pos.x);
        ls_world_cb_char_pos(ls_world_cb_cur_character(), &mut pos);
        ls_world_cb_set_float(cli(), c!("worldmap_last_pos_y"), pos.y);
        ls_world_cb_char_pos(ls_world_cb_cur_character(), &mut pos);
        ls_world_cb_set_float(cli(), c!("worldmap_last_pos_z"), pos.z);
        ls_world_cb_set_int(cli(), c!("worldmap_last_pos_plane"), ls_world_cb_char_layer(ls_world_cb_cur_character()));
        ls_world_cb_set_float(cli(), c!("worldmap_last_pos_heading"), h);
        if stage() >= 15 {
            rs_ls_world_worldmap1_pick_encounter_stage15();
        } else if stage() >= 9 {
            rs_ls_world_worldmap1_pick_encounter_stage9();
        } else if stage() >= 4 {
            rs_ls_world_worldmap1_pick_encounter_stage4();
        } else {
            rs_ls_world_worldmap1_pick_encounter_early();
        }
        // printf("loading %s\n", level_script_name)
        let mut line = [0u8; 64];
        let mut n = append(line.as_mut_ptr(), 0, c!("loading "));
        let name = ls_world_cb_level_script_name();
        let mut k = 0;
        while *name.add(k) != 0 && n < 60 {
            line[n] = *name.add(k);
            n += 1;
            k += 1;
        }
        line[n] = b'\n';
        line[n + 1] = 0;
        ls_world_cb_print(line.as_ptr());
        ls_world_cb_set_level_entry_point(1);
        ls_world_cb_gameseq_set_state(4);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_roll_encounter() -> bool {
    count(C_WM_ROLL);
    if Random_encounters_enabled == 0 {
        return false;
    }
    if !ls_world_cb_wm_timer_elapsed() {
        return false;
    }
    ls_world_cb_wm_timer_set_timeout(10000);
    if ls_world_cb_char_get_698(ls_world_cb_cur_character()) == 0.0 {
        return false;
    }
    if ls_world_cb_ai_paused() {
        return false;
    }
    let mut roll = ls_world_cb_frand();
    if get_flag(1, c!("got_ring_of_light")) && !get_flag(19, c!("ghost_intro_played")) {
        roll = 0.0;
    }
    if get_flag(14, c!("got_ring_of_fire")) && !get_flag(10, c!("phoenix_intro_played")) {
        roll = 0.0;
    }
    if (get_flag(12, c!("got_ring_of_stone")) && !get_flag(18, c!("serpent_intro_played"))) || roll <= 0.5 {
        return true;
    }
    false
}

/// strcpy(level_filename, file); strcpy(level_script_name, script).
unsafe fn set_level(file: *const u8, script: *const u8) {
    strcpy(ls_world_cb_level_filename(), file);
    strcpy(ls_world_cb_level_script_name(), script);
}
/// strcpy(level_prev_filename, level_filename) first: the ring bosses remember the map.
unsafe fn remember_map() {
    strcpy(ls_world_cb_level_prev_filename(), ls_world_cb_level_filename());
}
unsafe fn suffix(s: *const u8) {
    strcat(ls_world_cb_level_script_name(), s);
}
#[inline(always)]
unsafe fn frand() -> f32 {
    ls_world_cb_frand()
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_pick_encounter_early() {
    count(C_WM_PICK_EARLY);
    let mut best = 0.0f32;
    let mut dist = 0.0f32;
    rs_ls_world_worldmap1_nearest_hills_nav(&mut best);
    let mut terrain = 0;
    rs_ls_world_worldmap1_nearest_forest_nav(&mut dist);
    if dist < best {
        terrain = 1;
        best = dist;
    }
    rs_ls_world_worldmap1_nearest_grass_nav(&mut dist);
    if dist < best {
        best = dist;
        terrain = 2;
    }
    let _ = best;
    if terrain == 0 {
        if frand() < 0.5 {
            set_level(c!("rand-hills01"), c!("rand-hills01"));
        } else {
            set_level(c!("rand-hillsnite01"), c!("rand-hillsnite01"));
        }
    } else if terrain == 1 {
        if frand() < 0.5 {
            set_level(c!("rand-forest01"), c!("rand-forest01"));
        } else {
            set_level(c!("rand-forestnite1"), c!("rand-forestnite1"));
        }
    } else if terrain == 2 {
        if get_flag(35, c!("unhide_korel")) && !get_flag(42, c!("no_more_korel")) {
            ls_world_cb_print(c!("Korel active.\n"));
            if frand() < 0.5 {
                set_level(c!("rand-grassland01"), c!("rand-grassland01_v3"));
                return;
            }
        } else if get_flag(7, c!("unhide_zane")) && !get_flag(42, c!("no_more_zane")) {
            ls_world_cb_print(c!("Zane active.\n"));
            if frand() < 0.5 {
                set_level(c!("rand-grassland01"), c!("rand-grassland01_v3"));
                return;
            }
        }
        let roll = frand();
        if roll < 0.45 {
            set_level(c!("rand-grassland01"), c!("rand-grassland01"));
        } else if roll < 0.55 {
            set_level(c!("rand-grassland01"), c!("rand-grassland01_v2"));
        } else {
            set_level(c!("rand-grasslandnite01"), c!("rand-grasslandnite01"));
        }
    }
}

/// The five navpoint searches: the nearest navpoint whose name starts with `prefix` (case folded, `n` bytes) to the
/// leader, and its distance (10000 when there is none). `vector3::len` is `(float)sqrt(x*x + y*y + z*z)` evaluated in
/// double (-ffp-eval-method=double) on the float difference vector (operator- rounds each component to float).
unsafe fn nearest(prefix: *const u8, n: usize, out_dist: *mut f32) -> *mut navpoint {
    let mut best = 10000.0f32;
    let mut found = -1;
    let base = addr_of_mut!(navpoints) as *mut navpoint;
    let mut i = 0;
    while i < navpoint_count {
        let np = base.add(i as usize);
        if strnicmp((*np).name.as_ptr(), prefix, n) == 0 {
            let mut cp = vector3::default();
            ls_world_cb_char_pos(ls_world_cb_cur_character(), &mut cp);
            let vx = cp.x - (*np).pos.x;
            let vy = cp.y - (*np).pos.y;
            let vz = cp.z - (*np).pos.z;
            let d = sqrt_f64(w(vx) * w(vx) + w(vy) * w(vy) + w(vz) * w(vz)) as f32;
            if d < best {
                best = d;
                found = i;
            }
        }
        i += 1;
    }
    *out_dist = best;
    if found == -1 {
        return null_mut();
    }
    base.add(found as usize)
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_nearest_hills_nav(out_dist: *mut f32) -> *mut navpoint {
    count(C_WM_NEAR_HILLS);
    nearest(c!("$hills"), 6, out_dist)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_nearest_forest_nav(out_dist: *mut f32) -> *mut navpoint {
    count(C_WM_NEAR_FOREST);
    nearest(c!("$forest"), 7, out_dist)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_nearest_grass_nav(out_dist: *mut f32) -> *mut navpoint {
    count(C_WM_NEAR_GRASS);
    nearest(c!("$grass"), 6, out_dist)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_nearest_desert_nav(out_dist: *mut f32) -> *mut navpoint {
    count(C_WM_NEAR_DESERT);
    nearest(c!("$desert"), 7, out_dist)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_nearest_orenian_nav(out_dist: *mut f32) -> *mut navpoint {
    count(C_WM_NEAR_ORENIAN);
    nearest(c!("$orenian"), 8, out_dist)
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_pick_encounter_stage4() {
    count(C_WM_PICK_STAGE4);
    if get_flag(1, c!("got_ring_of_light")) && !get_flag(19, c!("ghost_killed")) {
        remember_map();
        set_level(c!("rand-forestnite1"), c!("rand-forestnite1_v2"));
        return;
    }
    if get_flag(14, c!("got_ring_of_fire")) && !get_flag(10, c!("phoenix_killed")) {
        remember_map();
        set_level(c!("rand-hills01"), c!("rand-hills01_v2"));
        return;
    }
    if get_flag(12, c!("got_ring_of_stone")) && !get_flag(18, c!("serpent_killed")) {
        remember_map();
        set_level(c!("rand-forest01"), c!("rand-forest01_v2"));
        return;
    }
    let mut best = 0.0f32;
    let mut dist = 0.0f32;
    let mut nearest_nav = rs_ls_world_worldmap1_nearest_hills_nav(&mut best);
    let mut terrain = 0;
    let nav = rs_ls_world_worldmap1_nearest_forest_nav(&mut dist);
    if dist < best {
        best = dist;
        nearest_nav = nav;
        terrain = 1;
    }
    rs_ls_world_worldmap1_nearest_grass_nav(&mut dist);
    if dist < best {
        best = dist;
        terrain = 2;
    }
    let _ = best;
    if terrain == 0 {
        let roll = frand();
        if nearest_nav.is_null() {
            count(C_EV_NEAREST_NULL); // the original reads the name through NULL here (and faults)
        }
        if stricmp(nearest_nav as *const u8, c!("$hills001")) == 0
            && roll < 0.7
            && !get_flag(cli(), c!("found_khosani"))
        {
            remember_map();
            set_level(c!("rand-hills01"), c!("rand-hills01_v3"));
            return;
        }
        let r = frand();
        if r < 0.33 {
            set_level(c!("rand-hillsnite01"), c!("rand-hillsnite01_v2"));
        } else if r < 0.66 {
            set_level(c!("rand-hillsnite01"), c!("rand-hillsnite01_v3"));
        } else {
            set_level(c!("rand-hills01"), c!("rand-hills01"));
        }
    } else if terrain == 1 {
        let r = frand();
        if r < 0.25 {
            set_level(c!("rand-forest01"), c!("rand-forest01_v3"));
        } else if r < 0.5 {
            set_level(c!("rand-forest01"), c!("rand-forest01_v4"));
        } else if r < 0.75 && stage() >= 7 {
            set_level(c!("rand-forestnite1"), c!("rand-forestnite1_v3"));
        } else {
            set_level(c!("rand-forestnite1"), c!("rand-forestnite1"));
        }
    } else if terrain == 2 {
        let roll = frand();
        if get_flag(35, c!("unhide_korel")) && !get_flag(42, c!("no_more_korel")) {
            if frand() < 0.5 {
                set_level(c!("rand-grassland01"), c!("rand-grassland01_v3"));
                return;
            }
        } else if get_flag(7, c!("unhide_zane")) && !get_flag(42, c!("no_more_zane")) && frand() < 0.5 {
            set_level(c!("rand-grassland01"), c!("rand-grassland01_v3"));
            // FIXED_BUILD: G6 ZaneEncounter (the C++'s #ifdef): return, as the Korel case does.
            if ls_world_cb_fixed_build() {
                return;
            }
        }
        if roll < 0.1 {
            set_level(c!("rand-grassland01"), c!("rand-grassland01_v3"));
        } else if roll < 0.55 {
            set_level(c!("rand-grasslandnite01"), c!("rand-grasslandnite012"));
        } else {
            set_level(c!("rand-grasslandnite01"), c!("rand-grasslandnite01"));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_pick_encounter_stage9() {
    count(C_WM_PICK_STAGE9);
    let mut best = 0.0f32;
    let mut dist = 0.0f32;
    rs_ls_world_worldmap1_nearest_orenian_nav(&mut best);
    rs_ls_world_worldmap1_nearest_desert_nav(&mut dist);
    let desert = dist < best;
    if desert {
        best = dist;
    }
    let _ = best;
    if desert && frand() < 0.5 {
        set_level(c!("rand-desert"), c!("rand-desert"));
    } else if !desert {
        if frand() < 0.5 {
            set_level(c!("rand-orenia01"), c!("rand-orenia01"));
        } else {
            set_level(c!("rand-orenianite01"), c!("rand-orenianite01"));
        }
        frand();
        if frand() < 0.45 {
            suffix(c!("_v2"));
        } else if frand() < 0.55 {
            suffix(c!("_v3"));
        }
        return;
    } else {
        set_level(c!("rand-desertnite01"), c!("rand-desertnite01"));
    }
    frand();
    if frand() < 0.35 {
        suffix(c!("_v2"));
    } else if frand() < 0.65 {
        suffix(c!("_v3"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_pick_encounter_stage15() {
    count(C_WM_PICK_STAGE15);
    let mut best = 0.0f32;
    let mut dist = 0.0f32;
    let count_item = |n: *const u8| ls_world_cb_party_count_item_by_name(n) != 0;
    rs_ls_world_worldmap1_nearest_hills_nav(&mut best);
    let mut terrain = 0;
    rs_ls_world_worldmap1_nearest_forest_nav(&mut dist);
    if dist < best {
        terrain = 1;
        best = dist;
    }
    rs_ls_world_worldmap1_nearest_grass_nav(&mut dist);
    if dist < best {
        terrain = 2;
        best = dist;
    }
    let _ = best;
    if get_flag(18, c!("nhuvasarim_mq_bought_page7"))
        && !count_item(c!("Parchment#Tome Page 8"))
        && !get_flag(34, c!("got_laharah_spirit"))
    {
        set_level(c!("rand-icelandnite01"), c!("rand-icelandnite01_v2"));
        return;
    }
    if terrain == 0 {
        if get_flag(23, c!("khosanistrng_haenulquest"))
            && !get_flag(2, c!("extra_5"))
            && !count_item(c!("Eraekor Gemstone"))
        {
            set_level(c!("rand-iceland01"), c!("rand-iceland01_v4"));
            set_flag(2, c!("extra_5"), true);
            return;
        }
        let r1 = frand();
        if r1 < 0.05 {
            set_level(c!("rand-hills01"), c!("rand-hills01_v4"));
        } else if r1 < 0.5 {
            set_level(c!("rand-iceland01"), c!("rand-iceland01"));
            if r1 < 0.16 {
                suffix(c!("_v2"));
            } else if r1 < 0.33 {
                suffix(c!("_v3"));
            }
        } else {
            set_level(c!("rand-icelandnite01"), c!("rand-icelandnite01"));
            if r1 < 0.75 {
                suffix(c!("_v3"));
            }
        }
    } else if terrain == 1 {
        let r1 = frand();
        let r2 = frand();
        if count_item(c!("Parchment#Tome Page 1"))
            && count_item(c!("Parchment#Tome Page 2"))
            && count_item(c!("Parchment#Tome Page 3"))
            && count_item(c!("Parchment#Tome Page 4"))
            && count_item(c!("Parchment#Tome Page 5"))
            && count_item(c!("Parchment#Tome Page 6"))
            && !get_flag(34, c!("got_laharah_spirit"))
        {
            set_level(c!("rand-forest01"), c!("rand-forest01_v6"));
        } else if r1 < 0.5 {
            set_level(c!("rand-forest01"), c!("rand-forest01"));
            if r2 < 0.2 {
                suffix(c!("_v5"));
            } else {
                suffix(c!("_v6"));
            }
        } else {
            set_level(c!("rand-forestnite1"), c!("rand-forestnite1"));
            if r2 < 0.2 {
                suffix(c!("_v3"));
            } else if r2 < 0.4 {
                suffix(c!("_v4"));
            } else if r2 < 0.6 {
                suffix(c!("_v5"));
            } else if r2 < 0.7 {
                suffix(c!("_v6"));
            } else {
                suffix(c!("_v7"));
            }
        }
    } else if terrain == 2 {
        let r = frand();
        if r < 0.1 && get_flag(23, c!("ready_for_end")) && get_flag(34, c!("got_laharah_spirit")) {
            set_level(c!("rand-grassland01"), c!("rand-grassland01_v5"));
        } else if r < 0.5 && !get_flag(2, c!("extra_1")) {
            set_flag(2, c!("extra_1"), true);
            set_level(c!("rand-grassland01"), c!("rand-grassland01_v4"));
        } else {
            set_level(c!("rand-grasslandnite01"), c!("rand-grasslandnite013"));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_worldmap1_leave() {
    count(C_WM_LEAVE);
    let cc = ls_world_cb_cur_character();
    if !cc.is_null() {
        ls_world_cb_char_set_speed_scale(cc, ls_world_cb_char_run_speed(cc), false);
    }
    let sentinel = ls_world_cb_living_sentinel();
    let mut c = ls_world_cb_char_live_next(sentinel);
    while c != sentinel {
        if ls_world_cb_char_type(c) == 7 {
            ls_world_cb_char_set_ai_active(c, 1);
            ls_world_cb_char_set_flags(c, ls_world_cb_char_flags(c) & !CF_HIDDEN);
        }
        c = ls_world_cb_char_live_next(c);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_cmd_iw() {
    count(C_CMD_IW);
    rs_ls_world_worldmap1_init();
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_world_cmd_random_encounters() {
    count(C_CMD_RANDOM_ENCOUNTERS);
    if ls_world_cb_console_calling() != 0 {
        ls_world_cb_process_command(0xc1); console_stop!();
        let t = ls_world_cb_arg_type();
        if t & ARG_TRUE != 0 {
            Random_encounters_enabled = 1;
        } else if t & ARG_FALSE != 0 {
            Random_encounters_enabled = 0;
        } else if t & ARG_NONE != 0 {
            Random_encounters_enabled = ((Random_encounters_enabled != 0) as u8 ^ 1 != 0) as u8;
        }
    }
    if ls_world_cb_console_help() != 0 {
        // sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n", ...)
        let buf = ls_world_cb_string_buffer();
        let mut n = append(buf, 0, c!("Usage: "));
        n = append(buf, n, c!("random_encounters"));
        n = append(buf, n, c!(" [bool]\nSets "));
        n = append(buf, n, c!("Random_encounters_enabled"));
        append(buf, n, c!(" to true or false. If nothing passed, then toggles it\n"));
        ls_world_cb_print_to_console(buf, 0);
    }
    if ls_world_cb_console_status() != 0 {
        let buf = ls_world_cb_string_buffer();
        let mut n = append(buf, 0, c!("random_encounters"));
        n = append(buf, n, c!(" is "));
        n = append(buf, n, if Random_encounters_enabled != 0 { c!("TRUE") } else { c!("FALSE") });
        append(buf, n, c!("\n"));
        ls_world_cb_print_to_console(buf, 0);
    }
}
