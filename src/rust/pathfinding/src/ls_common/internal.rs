//! ls_common, part 2: game/script_internal.cpp (0x4db250-0x4ddc60): the two file name helpers, the #Navpoints /
//! #Objects parsers, the navpoint lookups, the script actions and the script entry state machine, the guard spline.

use super::defs::*;
use crate::lsg;
use core::ffi::{c_char, c_int};
use core::ptr::{null, null_mut};

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_str_copy_append_32(out: *mut c_char, base: *const c_char, suffix: *const c_char) {
    cnt(C_STR_COPY_APPEND_32);
    let mut n = strlen(base);
    let room = 32usize.wrapping_sub(strlen(suffix));
    if room < n {
        n = room;
    }
    strncpy(out, base, n);
    strcpy(out.wrapping_add(n), suffix);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_filename_has_cscript_suffix(name: *const c_char) -> bool {
    cnt(C_FILENAME_HAS_CSCRIPT_SUFFIX);
    let suffix_len = strlen(c"_cscript.tbl".as_ptr()) as i32;
    if name.is_null() {
        return false;
    }
    let len = strlen(name) as i32;
    if len < suffix_len + 1 {
        return false;
    }
    strcmp(name.wrapping_offset((len - suffix_len) as isize), c"_cscript.tbl".as_ptr()) == 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_spawn_at_navpoint(char_info: c_int, ty: c_int, np: P, level: c_int) -> c_int {
    cnt(C_SCRIPT_OBJECT_SPAWN_AT_NAVPOINT);
    let mut pos = V3::default();
    let mut orient = M3::default();
    // settled: pos and orient stay zero when the navpoint is missing (the C++ under RUST_LS_COMMON / SETTLE_UNINIT)
    if !rs_ls_common_navpoint_get_position(np as *const c_char, &mut pos, &mut orient) {
        cnt(C_EV_SPAWN_NO_NAVPOINT);
    }
    let ls = lsg!(living_list);
    let mut c = rp(ls, CH_LIVE_NEXT);
    while c != ls {
        if rp(c, OBJ_START_NAVPOINT) == np {
            wv3(c, OBJ_POS, pos);
            wr::<M3>(c, OBJ_ORIENT, orient);
            return ch_handle(c);
        }
        c = rp(c, CH_LIVE_NEXT);
    }
    let c = rs_ls_common_cb_living_entity_create(ty, char_info, &pos, &orient, true, rd::<i32>(np, NP_LAYER), level, 0, false);
    wr::<P>(c, OBJ_START_NAVPOINT, np);
    ch_handle(c)
}

/// The navpoint type from $Type: or from the name.
unsafe fn navpoint_type(tf: P, np: P) {
    let name = at(np, NP_NAME) as *const c_char;
    let ty = if rs_ls_common_cb_tf_accept(tf, c"$Type:".as_ptr()) {
        rs_ls_common_cb_tf_parse_type_string(tf, core::ptr::addr_of_mut!(script_navpoint_type_names) as *const *const c_char, 4)
    } else if _strnicmp(name, c"$npc".as_ptr(), 4) == 0 || _strnicmp(name, c"$player".as_ptr(), 7) == 0 {
        NAVPOINT_TYPE_LEVEL
    } else if _strnicmp(name, c"$c_npc".as_ptr(), 6) == 0 {
        NAVPOINT_TYPE_CUTSCENE
    } else if _strnicmp(name, c"$camera".as_ptr(), 7) == 0 {
        NAVPOINT_TYPE_CAMERA
    } else {
        NAVPOINT_TYPE_LEVEL
    };
    wr::<i32>(np, NP_TYPE, ty);
}

/// The common part after the name and the type: +Plane:, $Position:, $Orientation:, the heading.
unsafe fn navpoint_place(tf: P, np: P) {
    let (mut p, mut b, mut h) = (0f32, 0f32, 0f32);
    let mut orient = M3::default();
    wr::<i32>(np, NP_LAYER, -1);
    if rs_ls_common_cb_tf_accept(tf, c"+Plane:".as_ptr()) {
        wr::<i32>(np, NP_LAYER, rs_ls_common_cb_tf_parse_int(tf));
    }
    rs_ls_common_cb_tf_expect(tf, c"$Position:".as_ptr());
    rs_ls_common_cb_tf_parse_vector(tf, at(np, NP_POS) as *mut V3);
    rs_ls_common_cb_tf_expect(tf, c"$Orientation:".as_ptr());
    rs_ls_common_cb_tf_parse_matrix(tf, &mut orient);
    rs_ls_common_cb_matrix_extract_angles(&orient, &mut p, &mut b, &mut h);
    wr::<f32>(np, NP_HEADING, h);
    wr::<f32>(np, NP_GROUND_HEIGHT, 0.0);
}

/// The 1000-unit ray down from 2 units above the navpoint (lobj flag 0x40 required), hit record cleared.
unsafe fn ground_ray(np: P) -> (LobjRay, LobjHit) {
    let mut ray: LobjRay = core::mem::zeroed();
    ray.min_radius = 0.0;
    ray.start = rv3(np, NP_POS);
    ray.start.y += 2.0;
    ray.dir = V3::new(0.0, -1000.0, 0.0);
    ray.unk18 = 0.0;
    ray.flags = 0;
    ray.require_flags = 0x40;
    ray.exclude_flags = 0;
    let mut hit: LobjHit = core::mem::zeroed();
    rs_ls_common_cb_lobj_raycast_all(&mut ray, &mut hit);
    (ray, hit)
}

/// TextFile::cursor.
const TF_CURSOR: usize = 0x8;

/// The end of both parsers: the layer of the floor, the snap onto it, level_item -1.
unsafe fn navpoint_snap(np: P, hit: &LobjHit, hit_pos: V3) {
    let l = rs_ls_common_cb_lobj_from_index(hit.face);
    wr::<i32>(np, NP_LAYER, rs_ls_common_cb_lobj_pick_layer(l, &hit_pos, 1));
    if rd::<f32>(np, NP_GROUND_HEIGHT) < 0.0 {
        wv3(np, NP_POS, hit_pos);
        wr::<f32>(np, NP_GROUND_HEIGHT, 0.0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_parse_navpoint(np: P, tf: P) {
    cnt(C_SCRIPT_PARSE_NAVPOINT);
    let mut buf = [0 as c_char; 256];
    rs_ls_common_cb_tf_expect(tf, c"$Name:".as_ptr());
    rs_ls_common_cb_tf_parse_string(tf, at(np, NP_NAME) as *mut c_char, 0xf);
    navpoint_type(tf, np);
    navpoint_place(tf, np);
    match rd::<i32>(np, NP_TYPE) {
        NAVPOINT_TYPE_LEVEL | NAVPOINT_TYPE_CUTSCENE => {
            let (ray, hit) = ground_ray(np);
            if hit.num_hits == 0 {
                sprintf!(
                    buf.as_mut_ptr(),
                    c"Couldn't collide navpoint %s with the ground -- chances are that\nit is below ground or above a mesh not in a $layer set.".as_ptr(),
                    at(np, NP_NAME),
                );
                rs_ls_common_cb_vsdk_error(1, 899, buf.as_ptr());
            }
            // hit_pos = ray.start + ray.dir * hit.t: vector3's operators, each component rounded.
            let hit_pos = ray.start.add(ray.dir.scale(hit.t));
            wr::<f32>(np, NP_GROUND_HEIGHT, rd::<f32>(np, NP_POS + 4) - hit_pos.y);
            navpoint_snap(np, &hit, hit_pos);
        }
        NAVPOINT_TYPE_CAMERA | NAVPOINT_TYPE_AMBIENT => wr::<i32>(np, NP_LAYER, -1),
        _ => {}
    }
    wr::<i32>(np, NP_LEVEL_ITEM, -1);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_parse_navpoints(tf: P) {
    cnt(C_SCRIPT_PARSE_NAVPOINTS);
    let mut name = [0 as c_char; 80];
    rs_ls_common_cb_tf_expect(tf, c"$Name:".as_ptr());
    rs_ls_common_cb_tf_parse_string(tf, name.as_mut_ptr(), 0xf);
    let mut np: P = null_mut();
    let mut i = 0;
    while i < navpoint_count {
        let e = elem(lsg!(navpoints), i as i64, NP_SIZE);
        if _stricmp(e as *const c_char, name.as_ptr()) == 0 {
            np = e;
        }
        i += 1;
    }
    if np.is_null() {
        if navpoint_count >= 750 {
            cnt(C_EV_TABLE_OVER);
        }
        np = elem(lsg!(navpoints), navpoint_count as i64, NP_SIZE);
        navpoint_count += 1;
        strcpy(np as *mut c_char, name.as_ptr());
    }
    navpoint_type(tf, np);
    navpoint_place(tf, np);
    match rd::<i32>(np, NP_TYPE) {
        NAVPOINT_TYPE_LEVEL | NAVPOINT_TYPE_CUTSCENE => {
            let (ray, hit) = ground_ray(np);
            let mut hit_pos = ray.start.add(ray.dir.scale(hit.t));
            // MODERN_BUILD (L3b): each step rounded where the original stores it, in double.
            let dy = (ray.dir.y as f64 * hit.t as f64) as f32;
            let hy = (ray.start.y as f64 + dy as f64) as f32;
            let gh = (rd::<f32>(np, NP_POS + 4) as f64 - hy as f64) as f32;
            hit_pos.y = hy;
            wr::<f32>(np, NP_GROUND_HEIGHT, gh);
            navpoint_snap(np, &hit, hit_pos);
        }
        NAVPOINT_TYPE_CAMERA | NAVPOINT_TYPE_AMBIENT => wr::<i32>(np, NP_LAYER, -1),
        _ => {}
    }
    wr::<i32>(np, NP_LEVEL_ITEM, -1);
}

pub(crate) unsafe fn equip_and_free(c: P, slot: c_int, it: P) {
    let mut old1: P = null_mut();
    let mut old2: P = null_mut();
    rs_ls_common_cb_character_equip_item(&mut old1, &mut old2, c, slot, it);
    if !old1.is_null() {
        rs_ls_common_cb_item_free(old1);
    }
    if !old2.is_null() {
        rs_ls_common_cb_item_free(old2);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_parse_objects(tf: P, level: bool) {
    cnt(C_SCRIPT_PARSE_OBJECTS);
    let mut navname = [0 as c_char; 16];
    let mut name = [0 as c_char; 32];
    let mut propname = [0 as c_char; 32];
    let mut charname = [0 as c_char; 32];
    let mut text = [0 as c_char; 256];
    // The C++ leaves `trigger` unwritten on the +No create path and copies it into the script object; settled to ""
    // here and in the C++ under RUST_LS_COMMON / SETTLE_UNINIT (counted when that path allocates an object).
    let mut trigger = [0 as c_char; 256];
    let mut itemname = [0 as c_char; 256];
    let mut trigger_level: i32 = -1;
    let mut hidden = false;
    let mut no_create = false;
    let c: P;
    let ls = lsg!(living_list);
    let party = lsg!(party_list);
    // EDITOR_FIX: G227, G220 what the file says and the game does not keep, for the script editor's Save (editor_keep.rs)
    let mut kept = crate::editor_keep::Kept::default();
    let record = rp(tf, TF_CURSOR);
    let bytes = |s: &[c_char]| core::ffi::CStr::from_ptr(s.as_ptr()).to_bytes().to_vec();

    rs_ls_common_cb_tf_expect(tf, c"$Name:".as_ptr());
    rs_ls_common_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x20);

    if rs_ls_common_cb_tf_accept(tf, c"+No create".as_ptr()) {
        no_create = true;
        rs_ls_common_cb_tf_expect(tf, c"$Start position:".as_ptr());
        rs_ls_common_cb_tf_parse_string(tf, navname.as_mut_ptr(), 0xf);
        kept.start = bytes(&navname);
        let mut cc = rp(ls, CH_LIVE_NEXT);
        while cc != ls {
            if _stricmp(rs_ls_common_cb_get_name(cc), name.as_ptr()) == 0 {
                break;
            }
            cc = rp(cc, CH_LIVE_NEXT);
        }
        if cc == ls || (ch_type(cc) == 7 && rd::<f32>(cc, CH_HP) <= 0.0) {
            let mut p = party_first();
            while p != party {
                cc = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                if _stricmp(rs_ls_common_cb_get_name(cc), name.as_ptr()) == 0 {
                    if rd::<f32>(cc, CH_HP) <= 0.0 {
                        rs_ls_common_cb_resurrect(cc);
                        wr::<f32>(cc, CH_HP, 1.0);
                    }
                    break;
                }
                p = rp(p, PL_NEXT);
            }
            if p == party {
                if !rs_ls_common_cb_tf_skip_to(tf, c"$Name".as_ptr(), c"#End".as_ptr()) {
                    rs_ls_common_cb_tf_skip_to(tf, c"#End".as_ptr(), null());
                }
                if !level {
                    let n = (rp(tf, TF_CURSOR) as usize).wrapping_sub(record as usize);
                    crate::editor_keep::keep().skipped(core::slice::from_raw_parts(record, n));
                }
                return;
            }
        }
        c = cc;
    } else {
        rs_ls_common_cb_tf_expect(tf, c"$Character:".as_ptr());
        rs_ls_common_cb_tf_parse_string(tf, charname.as_mut_ptr(), 0x20);
        let ci = rs_ls_common_cb_charinfo_find_by_name(charname.as_ptr());
        if rs_ls_common_cb_tf_accept(tf, c"+Hidden".as_ptr()) {
            hidden = true;
        }
        if rs_ls_common_cb_tf_accept(tf, c"+Trigger:".as_ptr()) {
            rs_ls_common_cb_tf_parse_string(tf, text.as_mut_ptr(), 0xff);
            trigger_level = rs_ls_common_cb_level_script_find(text.as_ptr());
            rs_ls_common_cb_tf_parse_string(tf, trigger.as_mut_ptr(), 0xff);
        } else {
            trigger_level = -1;
            trigger[0] = 0;
        }
        let mut ty = if rs_ls_common_cb_tf_accept(tf, c"+Monster".as_ptr()) {
            5
        } else if rs_ls_common_cb_tf_accept(tf, c"+Boss".as_ptr()) {
            9
        } else {
            4
        };
        let file_type = ty;
        let mut miniboss = false;
        if rs_ls_common_cb_tf_accept(tf, c"+Miniboss".as_ptr()) {
            miniboss = true;
        }
        if rs_ls_common_cb_tf_accept(tf, c"+Hidden".as_ptr()) {
            hidden = true;
        }
        if rs_ls_common_cb_tf_accept(tf, c"+Trigger:".as_ptr()) {
            rs_ls_common_cb_tf_parse_string(tf, text.as_mut_ptr(), 0xff);
            trigger_level = rs_ls_common_cb_level_script_find(text.as_ptr());
            rs_ls_common_cb_tf_parse_string(tf, trigger.as_mut_ptr(), 0xff);
        }
        let info = elem(lsg!(char_infos), ci as i64, CI_SIZEOF);
        if rs_ls_common_cb_species_is_boss(rd::<i32>(info, CI_SPECIES)) != 0 {
            ty = 9;
        }
        let mut team = rd::<i32>(elem(lsg!(char_infos), ci as i64, CI_SIZEOF), CI_TEAM);
        if rs_ls_common_cb_tf_accept(tf, c"+Team:".as_ptr()) {
            team = rs_ls_common_cb_tf_parse_type_string(tf, core::ptr::addr_of_mut!(team_names) as *const *const c_char, 4);
        } else if game_flags & 2 != 0 && ty == 5 {
            team = 2;
        }
        let mut char_level = 0;
        let mut level_set = false;
        if rs_ls_common_cb_tf_accept(tf, c"+Level:".as_ptr()) {
            char_level = rs_ls_common_cb_tf_parse_int(tf);
            if char_level >= 0 {
                level_set = true;
            }
        }
        let mut prop = -1;
        if rs_ls_common_cb_tf_accept(tf, c"+Prop:".as_ptr()) {
            rs_ls_common_cb_tf_parse_string(tf, propname.as_mut_ptr(), 0x20);
            kept.prop = Some(bytes(&propname));
            prop = rs_ls_common_cb_item_type_find(propname.as_ptr());
            if prop < 0 {
                sprintf!(lsg!(string_buffer) as *mut c_char, c"Unable to find prop %s for character %s\n".as_ptr(), propname.as_ptr(), name.as_ptr());
            }
        }
        rs_ls_common_cb_tf_expect(tf, c"$Start position:".as_ptr());
        rs_ls_common_cb_tf_parse_string(tf, navname.as_mut_ptr(), 0xf);
        let np = rs_ls_common_navpoint_find(navname.as_ptr());
        let cc = rs_ls_common_cb_living_from_handle(rs_ls_common_script_object_spawn_at_navpoint(ci, ty, np, char_level));
        // EDITOR_FIX: G314 the script editor's Save writes these two, not what the running game makes of them (editor_values.rs)
        crate::editor_values::values().parsed(ch_handle(cc), file_type, if level_set { Some(char_level) } else { None });
        if level_set {
            wr::<u32>(cc, CH_FLAGS, ch_flags(cc) | 0x400000);
        }
        if miniboss {
            wr::<u32>(cc, CH_FLAGS, ch_flags(cc) | 0x40);
        }
        rs_ls_common_cb_set_team(cc, team);
        rs_ls_common_cb_set_name(cc, name.as_ptr());
        kept.hidden = hidden;
        if trigger_level != -1 {
            kept.trigger = Some((bytes(&text), bytes(&trigger)));
        }
        if rs_ls_common_cb_species_is_hero(rd::<i32>(ch_info(cc), CI_SPECIES)) != 0 {
            for list in [party, lsg!(player_list_other)] {
                let mut p = rp(list, PL_NEXT);
                while p != list {
                    let t = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                    if !t.is_null() && rd::<i32>(ch_info(t), CI_SPECIES) == rd::<i32>(ch_info(cc), CI_SPECIES) {
                        rs_ls_common_script_object_copy_from_template(t, cc);
                        break;
                    }
                    p = rp(p, PL_NEXT);
                }
            }
        } else if prop != -1 {
            let it = rs_ls_common_cb_item_create_weapon(prop);
            equip_and_free(cc, 5, it);
        }
        c = cc;
    }
    crate::editor_keep::keep().object(ch_handle(c), level, kept, &|h| !rs_ls_common_cb_obj_from_handle(h).is_null()); // the dead count: Save writes them

    let mut so: P = null_mut();
    while rs_ls_common_cb_tf_accept(tf, c"+Action:".as_ptr()) {
        if so.is_null() {
            if level {
                if script_object_count >= 200 {
                    cnt(C_EV_TABLE_OVER);
                }
                wr::<i32>(c, CH_SCRIPT_OBJECT, script_object_count);
                so = so_at(script_object_count);
                wr::<i32>(so, SO_END_MODE, 0);
                script_object_count += 1;
            } else {
                wr::<i32>(c, CH_CUTSCENE_OBJECT, cutscene_script_object_count);
                printf!(c"Assigning %s curscent script %d\n".as_ptr(), at(c, CH_NAME), cutscene_script_object_count);
                so = elem(lsg!(cutscene_script_objects), cutscene_script_object_count as i64, SO_SIZE);
                wr::<i32>(so, SO_END_MODE, 2);
                cutscene_script_object_count += 1;
            }
            wr::<i32>(so, SO_NUM_ACTIONS, 0);
            wr::<i32>(so, SO_CUR_ACTION, -1);
            rs_ls_common_cb_timer_invalidate(at(so, SO_TIMER));
            wr::<i32>(so, SO_HANDLE, ch_handle(c));
            wr::<P>(so, SO_PATH, null_mut());
            wr::<i32>(so, SO_TRIGGER_LEVEL, trigger_level);
            if no_create {
                cnt(C_EV_TRIGGER_UNSET);
            }
            strcpy(at(so, SO_TRIGGER) as *mut c_char, trigger.as_ptr());
            wr::<u8>(so, SO_HIDDEN, hidden as u8);
            if hidden {
                rs_ls_common_cb_set_ai_active(c, false);
            }
            if trigger_level != -1 {
                if !rs_ls_common_cb_savegame_get_flag(trigger_level, trigger.as_ptr()) {
                    rs_ls_common_cb_set_ai_active(c, false);
                } else {
                    rs_ls_common_cb_set_ai_active(c, true);
                }
            }
        }
        let na = rd::<i32>(so, SO_NUM_ACTIONS);
        if na >= 54 {
            cnt(C_EV_TABLE_OVER);
        }
        let a = action_at(so, na);
        wr::<i32>(a, SA_TYPE, -1);
        wr::<P>(a, SA_NAV, null_mut());
        wr::<i32>(a, SA_ARG0C, 0xcdcdcd);
        wr::<i32>(so, SO_NUM_ACTIONS, na + 1);
        let ty = rs_ls_common_cb_tf_parse_type_string(tf, core::ptr::addr_of_mut!(script_action_names) as *const *const c_char, NUM_SCRIPT_ACTIONS);
        wr::<i32>(a, SA_TYPE, ty);
        match ty {
            SA_WALK_TO | SA_RUN_TO | SA_MOVE_THROUGH | SA_TELEPORT_TO => {
                rs_ls_common_cb_tf_parse_string(tf, navname.as_mut_ptr(), 0xf);
                wr::<P>(a, SA_NAV, rs_ls_common_navpoint_find(navname.as_ptr()));
            }
            SA_WAIT_AT | SA_TRIGGER_NAV => {
                rs_ls_common_cb_tf_parse_string(tf, navname.as_mut_ptr(), 0xf);
                wr::<P>(a, SA_NAV, rs_ls_common_navpoint_find(navname.as_ptr()));
                wr::<i32>(a, SA_ARG0C, rs_ls_common_cb_tf_parse_int(tf));
            }
            SA_WANDER | SA_WANDER_FOR => {
                rs_ls_common_cb_tf_parse_string(tf, navname.as_mut_ptr(), 0xf);
                wr::<P>(a, SA_NAV, rs_ls_common_navpoint_find(navname.as_ptr()));
                wr::<i32>(a, SA_ARG0C, rs_ls_common_cb_tf_parse_int(tf));
                wr::<i32>(a, SA_ARG10, -1);
                if rd::<i32>(a, SA_TYPE) == SA_WANDER_FOR {
                    wr::<i32>(a, SA_ARG10, rs_ls_common_cb_tf_parse_int(tf));
                }
                wr::<u8>(a, SA_FLAG14, 1);
                if rs_ls_common_cb_tf_peek(tf, c"run".as_ptr()) {
                    rs_ls_common_cb_tf_expect(tf, c"run".as_ptr());
                    wr::<u8>(a, SA_FLAG14, 0);
                }
            }
            SA_DO_STATE => {
                let v = rs_ls_common_cb_tf_parse_type_string(tf, core::ptr::addr_of_mut!(locomotion_anim_names) as *const *const c_char, NUM_LOCO_ANIMS);
                wr::<i32>(a, SA_ARG0C, v);
            }
            SA_PLAY_ACTION => {
                let n = rs_ls_common_cb_tf_parse_int(tf);
                let m = rs_ls_common_cb_charinfo_find_move(ch_info(c), 8, n, true);
                wr::<i32>(a, SA_ARG0C, if !m.is_null() { rd::<i32>(m, MV_ANIM) } else { -1 });
            }
            SA_DIE => {
                let n = rs_ls_common_cb_tf_parse_int(tf);
                let mut m = if ch_type(c) == 4 {
                    rs_ls_common_cb_charinfo_find_move(ch_info(c), 8, n, true)
                } else {
                    rs_ls_common_cb_charinfo_find_move(ch_info(c), 6, 0x22, true)
                };
                if !m.is_null() {
                    wr::<i32>(a, SA_ARG0C, rd::<i32>(m, MV_ANIM));
                } else {
                    m = rs_ls_common_cb_charinfo_find_move(ch_info(c), 6, 0x22, true);
                    if m.is_null() {
                        m = rs_ls_common_cb_charinfo_find_move(ch_info(c), 8, n, true);
                    }
                    wr::<i32>(a, SA_ARG0C, if !m.is_null() { rd::<i32>(m, MV_ANIM) } else { -1 });
                }
                if rd::<i32>(so, SO_END_MODE) != 2 {
                    wr::<i32>(so, SO_END_MODE, 1);
                }
            }
            SA_WAIT_GO => wr::<i32>(a, SA_ARG0C, 0),
            SA_PLAY_MVF | SA_PLAY_EFFECT | SA_SAY | SA_PASS_GO | SA_FOLLOW => {
                rs_ls_common_cb_tf_parse_string(tf, text.as_mut_ptr(), 0x100);
                let s = if level {
                    if rd::<i32>(a, SA_TYPE) == SA_SAY {
                        rs_ls_common_cb_localize_remap_charset(text.as_mut_ptr(), 1);
                    }
                    rs_ls_common_cb_level_stringpool_add(text.as_ptr())
                } else {
                    rs_ls_common_cb_cutscene_stringpool_add(text.as_ptr())
                };
                // A __ptr32 __uptr field: the pointer truncated to 32 bits, as the C++ stores it.
                wr::<u32>(a, SA_TEXT, s as usize as u32);
                let t = rd::<i32>(a, SA_TYPE);
                if t == SA_SAY {
                    wr::<i32>(a, SA_ARG0C, rs_ls_common_cb_tf_parse_int(tf));
                } else if t == SA_PLAY_MVF {
                    let v = rs_ls_common_cb_charinfo_load_script_anim(ch_info(c), action_text(a), rs_ls_common_cb_cutscene_path_id());
                    wr::<i32>(a, SA_ARG0C, v);
                } else if t == SA_FOLLOW {
                    wr::<i32>(a, SA_ARG0C, rs_ls_common_cb_tf_parse_int(tf));
                }
            }
            SA_TURN_HOSTILE | SA_LABEL | SA_GOTO | SA_NO_BLOCK | SA_TRIGGER | SA_TRIGGER_VISIT | SA_SHOW_HIDE | SA_SYNCH | SA_SYNCH_TELEPORT
            | SA_COMBAT_MODE | SA_GUARD_SPLINE | SA_ONE_HAND => {
                wr::<i32>(a, SA_ARG0C, rs_ls_common_cb_tf_parse_int(tf));
                if rd::<i32>(a, SA_TYPE) == SA_SYNCH_TELEPORT {
                    rs_ls_common_cb_tf_parse_string(tf, navname.as_mut_ptr(), 0xf);
                    wr::<P>(a, SA_NAV, rs_ls_common_navpoint_find(navname.as_ptr()));
                }
            }
            SA_REPLACE_WEAPON | SA_REPLACE_ARMOR => {
                rs_ls_common_cb_tf_parse_string(tf, itemname.as_mut_ptr(), 0x100);
                if _stricmp(itemname.as_ptr(), c"(none)".as_ptr()) == 0 {
                    wr::<i32>(a, SA_ARG0C, -1);
                } else {
                    wr::<i32>(a, SA_ARG0C, rs_ls_common_cb_item_type_find(itemname.as_ptr()));
                }
            }
            _ => {}
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_copy_from_template(tmpl: P, c: P) {
    cnt(C_SCRIPT_OBJECT_COPY_FROM_TEMPLATE);
    printf!(c"Copying data from %s\n".as_ptr(), rp(ch_info(tmpl), CI_NAME));
    if ch_flags(tmpl) & 0x2000000 != 0 {
        wr::<u32>(c, CH_FLAGS, ch_flags(c) | 0x2000000);
    } else {
        wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x2000000);
    }
    for i in 0..9usize {
        let e = rp(tmpl, CH_EQUIPMENT + i * 8);
        if !e.is_null() {
            let it = rs_ls_common_cb_item_create_by_name(rp(rp(e, II_TYPE), IT_NAME) as *const c_char);
            equip_and_free(c, i as c_int, it);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_navpoint_find(name: *const c_char) -> P {
    cnt(C_NAVPOINT_FIND);
    let mut i = 0;
    while i < navpoint_count {
        let e = elem(lsg!(navpoints), i as i64, NP_SIZE);
        if _stricmp(e as *const c_char, name) == 0 {
            return e;
        }
        i += 1;
    }
    let mut i = 0;
    while i < cutscene_navpoint_count {
        let e = elem(lsg!(cutscene_navpoints), i as i64, NP_SIZE);
        if _stricmp(e as *const c_char, name) == 0 {
            return e;
        }
        i += 1;
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_navpoint_get_position(name: *const c_char, pos: *mut V3, orient: *mut M3) -> bool {
    cnt(C_NAVPOINT_GET_POSITION);
    if name.is_null() {
        return false;
    }
    for (table, count) in [(lsg!(navpoints), navpoint_count), (lsg!(cutscene_navpoints), cutscene_navpoint_count)] {
        let mut i = 0;
        while i < count {
            let e = elem(table, i as i64, NP_SIZE);
            if _stricmp(e as *const c_char, name) == 0 {
                *pos = rv3(e, NP_POS);
                rs_ls_common_cb_matrix_set_from_angles(orient as P, 0.0, 0.0, rd::<f32>(e, NP_HEADING));
                return true;
            }
            i += 1;
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_walk_to(c: P, so: P) -> bool {
    cnt(C_SCRIPT_ACTION_WALK_TO);
    let cur = rd::<i32>(so, SO_CUR_ACTION);
    let a = action_at(so, cur);
    if cur == 0 || rd::<i32>(action_at(so, cur - 1), SA_TYPE) != SA_MOVE_THROUGH {
        rs_ls_common_cb_ai_path_free(rp(so, SO_PATH));
        wr::<P>(so, SO_PATH, null_mut());
    }
    let np = rp(a, SA_NAV);
    let goal = at(np, NP_POS) as *mut V3;
    let mut last = rp(so, SO_PATH);
    while !last.is_null() {
        if rp(last, AP_NEXT).is_null() {
            break;
        }
        last = rp(last, AP_NEXT);
    }
    let size = rd::<i32>(ch_info(c), CI_SIZE);
    let path;
    if !last.is_null() {
        path = rs_ls_common_cb_ai_path_find(at(last, AP_POS) as *const V3, rd::<i32>(last, AP_LAYER), goal, rd::<i32>(np, NP_LAYER), size, 0.0);
        wr::<P>(last, AP_NEXT, path);
    } else {
        path = rs_ls_common_cb_ai_path_find(at(c, OBJ_POS) as *const V3, rd::<i32>(c, CH_LAYER), goal, rd::<i32>(np, NP_LAYER), size, 0.0);
        wr::<P>(so, SO_PATH, path);
    }
    if rd::<i32>(a, SA_TYPE) == SA_MOVE_THROUGH {
        if !path.is_null() {
            wr::<i32>(path, AP_FLAGS, rd::<i32>(path, AP_FLAGS) | 2);
            return true;
        }
        return false;
    }
    let walk = rd::<i32>(a, SA_TYPE) == SA_WALK_TO;
    let g = rs_ls_common_cb_ai_add_move_to(c, goal, rd::<i32>(np, NP_LAYER), walk, 100);
    if g == -1 {
        return false;
    }
    let goal_rec = elem(at(c, CH_AI + AI_GOALS), g as i64, AI_GOAL_SIZE);
    wr::<u32>(goal_rec, GOAL_FLAGS, rd::<u32>(goal_rec, GOAL_FLAGS) | 0x20);
    if !rp(so, SO_PATH).is_null() {
        wr::<P>(goal_rec, GOAL_PATH, rp(so, SO_PATH));
        wr::<P>(so, SO_PATH, null_mut());
        if rd::<i32>(so, SO_END_MODE) == 2 {
            rs_ls_common_cb_timer_invalidate(at(c, CH_AI + AI_PERCEPTION_TIMER));
        } else {
            rs_ls_common_cb_timer_set_timeout(at(c, CH_AI + AI_PERCEPTION_TIMER), 0);
        }
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_wait_at(c: P, so: P) -> bool {
    cnt(C_SCRIPT_ACTION_WAIT_AT);
    let mut pos = V3::default();
    let mut orient = M3::default();
    let a = action_at(so, rd::<i32>(so, SO_CUR_ACTION));
    rs_ls_common_cb_timer_set_timeout(at(so, SO_TIMER), rd::<i32>(a, SA_ARG0C).wrapping_mul(1000));
    rs_ls_common_navpoint_get_position(rp(a, SA_NAV) as *const c_char, &mut pos, &mut orient);
    let fvec = V3::new(orient.m[6], orient.m[7], orient.m[8]);
    pos = fvec.add(ch_pos(c));
    rs_ls_common_cb_walk_to_point(c, &pos, 100);
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_do_state(c: P, a: P) -> bool {
    cnt(C_SCRIPT_ACTION_DO_STATE);
    let anim = rd::<i32>(c.wrapping_offset(CH_LOCO_ANIMS as isize + 4 * rd::<i32>(a, SA_ARG0C) as isize), 0);
    rs_ls_common_cb_set_state_weight(c, anim, 1.0);
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_play_action(c: P, a: P, hold: bool) -> bool {
    cnt(C_SCRIPT_ACTION_PLAY_ACTION);
    if rd::<i32>(a, SA_ARG0C) >= 0 {
        let m = rs_ls_common_cb_charinfo_find_move_any(ch_info(c), rd::<i32>(a, SA_ARG0C), true);
        rs_ls_common_cb_play_move(c, m, 1.0, true, true, hold);
        rs_ls_common_cb_find_ground(c);
        if game_flags & 0x20 != 0 {
            wr::<u32>(c, CH_FLAGS, ch_flags(c) | 0x1000);
        }
        return true;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_die(c: P, a: P) -> bool {
    cnt(C_SCRIPT_ACTION_DIE);
    if rd::<i32>(a, SA_ARG0C) >= 0 {
        let m = rs_ls_common_cb_charinfo_find_move_any(ch_info(c), rd::<i32>(a, SA_ARG0C), true);
        if ch_type(c) == 4 {
            rs_ls_common_cb_play_move(c, m, 1.0, false, false, true);
            rs_ls_common_cb_kill(c, rd::<i32>(m, MV_ID));
            wr::<u32>(c, CH_FLAGS, ch_flags(c) | 0x80);
        } else {
            if ch_type(c) == 9 {
                wr::<i32>(c, OBJ_TYPE, 5);
            }
            rs_ls_common_cb_kill(c, rd::<i32>(m, MV_ID));
        }
        return true;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_goto(c: P, a: P, so: P) -> bool {
    cnt(C_SCRIPT_ACTION_GOTO);
    if !c.is_null() {
        let mut i = 0;
        while i < rd::<i32>(so, SO_NUM_ACTIONS) {
            let l = action_at(so, i);
            if rd::<i32>(l, SA_TYPE) == SA_LABEL && rd::<i32>(l, SA_ARG0C) == rd::<i32>(a, SA_ARG0C) {
                wr::<i32>(so, SO_CUR_ACTION, i);
                rs_ls_common_script_entry_advance(so, c);
                return true;
            }
            i += 1;
        }
        let af = ai_flags_p(c);
        if rd::<u32>(af, 0) & 0x40 != 0 {
            wr::<f32>(c, CH_FRAMETIME, reported_frametime);
            wr::<u32>(af, 0, rd::<u32>(af, 0) & !0x40);
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_wander(c: P, a: P, walk: bool) -> bool {
    cnt(C_SCRIPT_ACTION_WANDER);
    let np = rp(a, SA_NAV);
    if !np.is_null() {
        let mut pos = rv3(np, NP_POS);
        let layer = rd::<i32>(np, NP_LAYER);
        let g = rs_ls_common_cb_ai_add_move_to_timed(c, &mut pos, layer, rd::<i32>(a, SA_ARG0C) as f32, walk, 100);
        if g != -1 {
            let goal_rec = elem(at(c, CH_AI + AI_GOALS), g as i64, AI_GOAL_SIZE);
            wr::<u32>(goal_rec, GOAL_FLAGS, rd::<u32>(goal_rec, GOAL_FLAGS) | 0x20);
            return true;
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_follow(so: P, c: P, leader: *const c_char, seconds: c_int) -> bool {
    cnt(C_SCRIPT_ACTION_FOLLOW);
    let i = rs_ls_common_script_object_find(leader);
    if i == -1 {
        return false;
    }
    let l = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(i), SO_HANDLE));
    if l.is_null() {
        return false;
    }
    if rp(l, CH_AI + AI_GROUP).is_null() {
        rs_ls_common_cb_ai_group_create(l);
    }
    rs_ls_common_cb_ai_group_add_member(rp(l, CH_AI + AI_GROUP), c);
    if seconds != -1 {
        rs_ls_common_cb_timer_set_timeout(at(so, SO_TIMER), seconds.wrapping_mul(1000));
    }
    rs_ls_common_cb_ai_goal_add(c, AI_GOAL_FOLLOW, 100, 0x21, ch_handle(l), null(), 0, AI_NO_SPELL, 0.0);
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_combat_mode(a: P, so: P, c: P) -> bool {
    cnt(C_SCRIPT_ACTION_COMBAT_MODE);
    let on = rd::<i32>(a, SA_ARG0C) == 1;
    let mut skip = false;
    if ch_type(c) == 9 && rd::<i32>(ch_info(c), CI_SPECIES) == 0x93 {
        skip = true;
    }
    let mut teleports_only = true;
    let mut i = 0;
    while i < rd::<i32>(so, SO_CUR_ACTION) {
        if !teleports_only {
            break;
        }
        match rd::<i32>(action_at(so, i), SA_TYPE) {
            SA_TELEPORT_TO | SA_SYNCH | SA_SYNCH_TELEPORT => {}
            _ => teleports_only = false,
        }
        i += 1;
    }
    if !teleports_only && rd::<u32>(ai_flags_p(c), 0) & 0x40 == 0 && ch_flags(c) & 8 == 0 && !skip {
        return rs_ls_common_cb_ai_set_combat_mode_goal(c, on, 100) != -1;
    }
    if on {
        wr::<u32>(c, CH_FLAGS, ch_flags(c) | 1);
        wr::<i32>(c, CH_PROP_TAG, 0);
    } else {
        wr::<i32>(c, CH_PROP_TAG, rd::<i32>(c, CH_DEFAULT_PROP_TAG));
        wr::<u32>(c, CH_FLAGS, ch_flags(c) & !1);
    }
    true
}

/// Appends a cutscene_saved_equipment record (no bound, as the C++); `slot` None leaves the slot field as it is.
unsafe fn saved_equip_push(c: P, item: P, slot: Option<i32>) {
    let n = cutscene_saved_equipment_count;
    if n >= 16 {
        cnt(C_EV_SAVED_EQUIP_OVER);
    }
    let r = saved_equip_at(n);
    wr::<P>(r, CSI_C, c);
    wr::<P>(r, CSI_ITEM, item);
    if let Some(s) = slot {
        wr::<i32>(r, CSI_SLOT, s);
    }
    cutscene_saved_equipment_count = n + 1;
}

/// Whether c already has a saved record of one of the slots (then the replaced items are freed, not saved).
unsafe fn saved_equip_has(c: P, slots: &[i32]) -> bool {
    let mut i = 0;
    while i < cutscene_saved_equipment_count {
        let r = saved_equip_at(i);
        if rp(r, CSI_C) == c && slots.contains(&rd::<i32>(r, CSI_SLOT)) {
            return true;
        }
        i += 1;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_replace_weapon(a: P, c: P) -> bool {
    cnt(C_SCRIPT_ACTION_REPLACE_WEAPON);
    let mut old1: P = null_mut();
    let mut old2: P = null_mut();
    let save = !saved_equip_has(c, &[5, 9, 6]);
    if rd::<i32>(a, SA_ARG0C) >= 0 {
        let it = rs_ls_common_cb_item_create(rd::<i32>(a, SA_ARG0C));
        rs_ls_common_cb_character_equip_item(&mut old1, &mut old2, c, 5, it);
    } else {
        old1 = rs_ls_common_cb_character_unequip_slot(c, 5, 1);
    }
    for old in [old1, old2] {
        if !old.is_null() {
            if save {
                let s = rd::<i32>(rp(old, II_TYPE), IT_SLOT);
                let slot = if s == 4 || s == 9 {
                    Some(5)
                } else if s == 5 {
                    Some(6)
                } else {
                    None
                };
                saved_equip_push(c, old, slot);
            } else {
                rs_ls_common_cb_item_free(old);
            }
        }
    }
    if rd::<i32>(a, SA_ARG0C) < 0 && !rp(c, CH_EQUIPMENT + 9 * 8).is_null() {
        let off = rs_ls_common_cb_character_unequip_slot(c, 9, 1);
        saved_equip_push(c, off, Some(9));
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_action_replace_armor(a: P, c: P) -> bool {
    cnt(C_SCRIPT_ACTION_REPLACE_ARMOR);
    let mut old1: P = null_mut();
    let mut old2: P = null_mut();
    let had7 = !rp(c, CH_EQUIPMENT + 7 * 8).is_null();
    let had8 = !rp(c, CH_EQUIPMENT + 8 * 8).is_null();
    let arg = rd::<i32>(a, SA_ARG0C);
    let e7 = rp(c, CH_EQUIPMENT + 7 * 8);
    if !e7.is_null() {
        if arg < 0 {
            cnt(C_EV_ITEM_TYPE_NEG);
        }
        if rd::<i32>(rp(e7, II_TYPE), IT_SLOT) == 8 {
            if rd::<i32>(item_type_at(arg), IT_SLOT) == 8 {
                return true;
            }
        } else if rd::<i32>(item_type_at(arg), IT_SLOT) == 6 {
            return true;
        }
    } else {
        if arg < 0 {
            return true;
        }
        if rd::<i32>(item_type_at(arg), IT_SLOT) == 6 {
            return true;
        }
    }
    let save = !saved_equip_has(c, &[7, 8]);
    let it;
    if arg >= 0 {
        it = rs_ls_common_cb_item_create(arg);
        rs_ls_common_cb_character_equip_item(&mut old1, &mut old2, c, 7, it);
    } else {
        it = null_mut();
        old1 = rs_ls_common_cb_character_unequip_slot(c, 7, 1);
    }
    for old in [old1, old2] {
        if !old.is_null() {
            if save {
                let s = rd::<i32>(rp(old, II_TYPE), IT_SLOT);
                let slot = if s == 6 || s == 8 {
                    Some(7)
                } else if s == 7 {
                    Some(8)
                } else {
                    None
                };
                saved_equip_push(c, old, slot);
            } else {
                rs_ls_common_cb_item_free(old);
            }
        }
    }
    if !it.is_null() {
        if !had7 {
            saved_equip_push(c, null_mut(), Some(7));
        }
        if !had8 {
            saved_equip_push(c, null_mut(), Some(8));
        }
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_entry_start(so: P, c: P) {
    cnt(C_SCRIPT_ENTRY_START);
    let mut name = [0 as c_char; 256];
    let mut msg = [0 as c_char; 512];
    let ok: bool;
    if rd::<i32>(so, SO_END_MODE) == -1 || rd::<i32>(so, SO_CUR_ACTION) < 0 {
        return;
    }
    rs_ls_common_cb_timer_invalidate(at(so, SO_TIMER));
    let cur = rd::<i32>(so, SO_CUR_ACTION);
    let a = action_at(so, cur);
    match rd::<i32>(a, SA_TYPE) {
        -1 => return,
        SA_WALK_TO | SA_RUN_TO | SA_MOVE_THROUGH => ok = rs_ls_common_script_action_walk_to(c, so),
        SA_WAIT_AT => ok = rs_ls_common_script_action_wait_at(c, so),
        SA_WANDER | SA_WANDER_FOR => {
            ok = rs_ls_common_script_action_wander(c, a, rd::<u8>(a, SA_FLAG14) != 0);
            if rd::<i32>(a, SA_TYPE) == SA_WANDER_FOR {
                rs_ls_common_cb_timer_set_timeout(at(so, SO_TIMER), rd::<i32>(a, SA_ARG10).wrapping_mul(1000));
            }
        }
        SA_DO_STATE => ok = rs_ls_common_script_action_do_state(c, a),
        SA_PLAY_ACTION | SA_PLAY_MVF => {
            let cur = rd::<i32>(so, SO_CUR_ACTION);
            if ch_type(c) == 9 && cur > 0 {
                let prev = rd::<i32>(action_at(so, cur - 1), SA_TYPE);
                if prev == SA_MOUNT_ANIM {
                    rs_ls_common_cb_boss_set_ride_anims(c);
                } else if prev == SA_DISMOUNT_ANIM {
                    rs_ls_common_cb_boss_set_foot_anims(c);
                }
            }
            let cur = rd::<i32>(so, SO_CUR_ACTION);
            if cur + 1 < rd::<i32>(so, SO_NUM_ACTIONS) {
                let na = action_at(so, cur + 1);
                let nt = rd::<i32>(na, SA_TYPE);
                if nt == SA_SYNCH || nt == SA_SYNCH_TELEPORT {
                    ok = rs_ls_common_script_action_play_action(c, a, true);
                } else {
                    let mut hold = false;
                    if game_flags & 0x20 != 0
                        && rd::<i32>(ch_info(c), CI_SPECIES) == 0
                        && _stricmp(rs_ls_common_cb_cutscene_data_name(rs_ls_common_cb_cutscene_data()), c"game-intro".as_ptr()) == 0
                    {
                        let m = rs_ls_common_cb_charinfo_find_move_any(ch_info(c), rd::<i32>(a, SA_ARG0C), true);
                        if _stricmp(rp(m, MV_ACTION) as *const c_char, c"gi-Josp-Sneak-Ready.mvf".as_ptr()) == 0 {
                            hold = true;
                        }
                    }
                    ok = rs_ls_common_script_action_play_action(c, a, hold);
                }
            } else {
                ok = rs_ls_common_script_action_play_action(c, a, false);
            }
        }
        SA_PLAY_EFFECT => {
            rs_ls_common_cb_fx_attach_to_character(action_text(a), ch_handle(c));
            rs_ls_common_script_entry_advance(so, c);
            return;
        }
        SA_TURN_HOSTILE => {
            if rd::<i32>(a, SA_ARG0C) != 0 {
                if rs_ls_common_cb_species_is_boss(rd::<i32>(ch_info(c), CI_SPECIES)) != 0 {
                    wr::<i32>(c, OBJ_TYPE, 9);
                } else {
                    wr::<i32>(c, OBJ_TYPE, 5);
                }
                return;
            }
            wr::<i32>(c, OBJ_TYPE, 4);
            return;
        }
        SA_NO_BLOCK => {
            if rd::<i32>(a, SA_ARG0C) != 0 {
                wr::<u32>(c, CH_FLAGS, ch_flags(c) | 0x20);
            } else {
                wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x20);
            }
            return;
        }
        SA_SAY => {
            rs_ls_common_cb_say(c, action_text(a), rd::<i32>(a, SA_ARG0C) as f32);
            return;
        }
        SA_DIE => {
            ok = rs_ls_common_script_action_die(c, a);
            wr::<i32>(so, SO_END_MODE, -1);
        }
        SA_GOTO => ok = rs_ls_common_script_action_goto(c, a, so),
        SA_TELEPORT_TO => {
            teleport(c, a);
            rs_ls_common_cb_find_ground(c);
            rs_ls_common_script_entry_advance(so, c);
            return;
        }
        SA_PASS_GO => {
            rs_ls_common_script_npc_send_go(action_text(a));
            rs_ls_common_script_entry_advance(so, c);
            return;
        }
        SA_FOLLOW => ok = rs_ls_common_script_action_follow(so, c, action_text(a), rd::<i32>(a, SA_ARG0C)),
        SA_SHOW_HIDE => {
            // FIXED_BUILD: G313 TriggeredShow (the 64-bit player build).
            let tl = rd::<i32>(so, SO_TRIGGER_LEVEL);
            if rd::<i32>(a, SA_ARG0C) != 0 || (tl != -1 && rs_ls_common_cb_savegame_get_flag(tl, at(so, SO_TRIGGER) as *const c_char)) {
                rs_ls_common_cb_set_ai_active(c, true);
                rs_ls_common_cb_clear_flag_2_4(c);
                rs_ls_common_script_entry_advance(so, c);
                return;
            }
            rs_ls_common_cb_set_ai_active(c, false);
            rs_ls_common_cb_set_flag_2_4(c, -1);
            rs_ls_common_script_entry_advance(so, c);
            return;
        }
        t @ (SA_SYNCH_TELEPORT | SA_SYNCH) => {
            if t == SA_SYNCH_TELEPORT {
                teleport(c, a);
                rs_ls_common_cb_find_ground(c);
            }
            rs_ls_common_cb_anim_reset(c);
            if rs_ls_common_script_entry_check_done(so, c) {
                rs_ls_common_script_entry_advance(so, c);
            }
            return;
        }
        SA_COMBAT_MODE => ok = rs_ls_common_script_action_combat_mode(a, so, c),
        SA_MOUNT_ANIM | SA_DISMOUNT_ANIM => {
            rs_ls_common_script_entry_advance(so, c);
            return;
        }
        SA_REPLACE_WEAPON => ok = rs_ls_common_script_action_replace_weapon(a, c),
        SA_REPLACE_ARMOR => ok = rs_ls_common_script_action_replace_armor(a, c),
        SA_GUARD_SPLINE => {
            if rd::<i32>(a, SA_ARG0C) != 0 {
                super::common::rs_ls_common_script_alloc_avoid_spline(ch_handle(c), ch_handle(cur_character));
                return;
            }
            super::common::rs_ls_common_script_free_avoid_spline(ch_handle(c));
            return;
        }
        SA_ONE_HAND => {
            rs_ls_common_cb_set_armour_alt_texture(c, rd::<i32>(a, SA_ARG0C) != 0, false);
            return;
        }
        _ => ok = true,
    }
    if !ok {
        let o = rs_ls_common_cb_living_from_handle(rd::<i32>(so, SO_HANDLE));
        if !o.is_null() {
            strcpy(name.as_mut_ptr(), rp(ch_info(o), CI_NAME) as *const c_char);
        } else {
            strcpy(name.as_mut_ptr(), rs_ls_common_cb_xstr(352));
        }
        sprintf!(
            msg.as_mut_ptr(),
            c"Unable to start script entry %d for %s.  Try again in 5 seconds\n".as_ptr(),
            rd::<i32>(so, SO_CUR_ACTION),
            name.as_ptr(),
        );
        rs_ls_common_cb_timer_set_timeout(at(so, SO_TIMER), 5000);
    }
}

/// The teleport of actions 20 and 24: flag 0x1000 off, the navpoint's position, heading and layer.
unsafe fn teleport(c: P, a: P) {
    wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x1000);
    wv3(c, OBJ_POS, rv3(rp(a, SA_NAV), NP_POS));
    rs_ls_common_cb_matrix_set_from_angles(at(c, OBJ_ORIENT), 0.0, 0.0, rd::<f32>(rp(a, SA_NAV), NP_HEADING));
    wr::<i32>(c, CH_LAYER, rd::<i32>(rp(a, SA_NAV), NP_LAYER));
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_entry_advance(so: P, c: P) {
    cnt(C_SCRIPT_ENTRY_ADVANCE);
    if rd::<i32>(so, SO_CUR_ACTION) < -1 {
        wr::<i32>(so, SO_CUR_ACTION, -1);
    }
    wr::<i32>(so, SO_CUR_ACTION, rd::<i32>(so, SO_CUR_ACTION).wrapping_add(1));
    if rd::<i32>(so, SO_CUR_ACTION) >= rd::<i32>(so, SO_NUM_ACTIONS) {
        match rd::<i32>(so, SO_END_MODE) {
            0 => wr::<i32>(so, SO_CUR_ACTION, -1),
            1 => wr::<i32>(so, SO_END_MODE, -1),
            _ => {}
        }
        return;
    }
    rs_ls_common_script_entry_start(so, c);
}

/// The boss hooks after a play action that followed a mount or dismount action.
unsafe fn boss_after_play(so: P, c: P) {
    let cur = rd::<i32>(so, SO_CUR_ACTION);
    if ch_type(c) == 9 && cur > 0 {
        let prev = rd::<i32>(action_at(so, cur - 1), SA_TYPE);
        if prev == SA_MOUNT_ANIM {
            rs_ls_common_cb_boss_script_hook_stub(c);
        } else if prev == SA_DISMOUNT_ANIM {
            rs_ls_common_cb_boss_dismount_dispatch(c);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_entry_check_done(so: P, c: P) -> bool {
    cnt(C_SCRIPT_ENTRY_CHECK_DONE);
    let cur = rd::<i32>(so, SO_CUR_ACTION);
    if cur < 0 {
        return true;
    }
    if rd::<i32>(so, SO_END_MODE) == 2 && cur >= rd::<i32>(so, SO_NUM_ACTIONS) {
        return false;
    }
    if !rs_ls_common_cb_cutscene_data().is_null() && cur < rd::<i32>(so, SO_NUM_ACTIONS) - 1 {
        let nt = rd::<i32>(action_at(so, cur + 1), SA_TYPE);
        if nt == SA_SYNCH || nt == SA_SYNCH_TELEPORT {
            return false;
        }
    }
    let a = action_at(so, cur);
    let done;
    match rd::<i32>(a, SA_TYPE) {
        SA_WALK_TO | SA_RUN_TO => {
            let nav = rp(a, SA_NAV);
            done = rs_ls_common_cb_ai_goal_find(c, 9, AI_GOAL_GOTO_NAVPOINT, 0, 0, -1, at(nav, NP_POS) as *const V3, rd::<i32>(nav, NP_LAYER), AI_NO_SPELL) == -1;
        }
        SA_PLAY_ACTION | SA_PLAY_MVF => {
            let arg = rd::<i32>(a, SA_ARG0C);
            if arg >= 0 && rs_ls_common_cb_get_anim_time_left(c, arg) > reported_frametime {
                done = false;
            } else {
                done = true;
                wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x1000);
                boss_after_play(so, c);
            }
        }
        SA_WAIT_GO => {
            done = rd::<i32>(a, SA_ARG0C) != 0;
            if done {
                rs_ls_common_cb_ai_group_remove_member(c);
            }
        }
        SA_TRIGGER => done = rs_ls_common_script_object_near_player_dist(c, rd::<i32>(a, SA_ARG0C) as f32),
        SA_TRIGGER_NAV => done = rs_ls_common_script_navpoint_near_player_dist(rp(a, SA_NAV), rd::<i32>(a, SA_ARG0C) as f32),
        SA_TRIGGER_VISIT => done = rs_ls_common_script_check_visit_count(rd::<i32>(a, SA_ARG0C)),
        -1 | SA_MOVE_THROUGH | SA_WAIT_AT | SA_DO_STATE | SA_TURN_HOSTILE | SA_SAY | SA_LABEL | SA_GOTO | SA_NO_BLOCK | SA_TELEPORT_TO
        | SA_PASS_GO | SA_SHOW_HIDE | SA_MOUNT_ANIM | SA_DISMOUNT_ANIM | SA_REPLACE_WEAPON | SA_GUARD_SPLINE | SA_REPLACE_ARMOR
        | SA_ONE_HAND => done = true,
        SA_WANDER | SA_DIE => done = false,
        SA_WANDER_FOR => {
            done = true;
            let g = rs_ls_common_cb_ai_goal_find(c, 1, AI_GOAL_WANDER, 0, 0, -1, null(), 0, AI_NO_SPELL);
            rs_ls_common_cb_ai_goal_remove(c, g);
        }
        SA_FOLLOW => {
            if !rs_ls_common_cb_timer_valid(at(so, SO_TIMER)) {
                done = false;
            } else {
                done = true;
                let g = rs_ls_common_cb_ai_goal_find(c, 1, AI_GOAL_FOLLOW, 0, 0, -1, null(), 0, AI_NO_SPELL);
                rs_ls_common_cb_ai_goal_remove(c, g);
            }
        }
        SA_SYNCH | SA_SYNCH_TELEPORT => done = rs_ls_common_cb_cutscene_data().is_null(),
        SA_COMBAT_MODE => {
            done = rs_ls_common_cb_ai_goal_find(c, 1, AI_GOAL_SWITCH_COMBAT, 0, 0, -1, null(), 0, AI_NO_SPELL) == -1;
        }
        _ => done = false,
    }
    done
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_near_player_dist(c: P, dist: f32) -> bool {
    cnt(C_SCRIPT_OBJECT_NEAR_PLAYER_DIST);
    if c.is_null() {
        return false;
    }
    if cur_character.is_null() {
        return false;
    }
    ch_pos(c).sub(ch_pos(cur_character)).len_sq() as f64 <= dist as f64 * dist as f64
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_navpoint_near_player_dist(np: P, dist: f32) -> bool {
    cnt(C_SCRIPT_NAVPOINT_NEAR_PLAYER_DIST);
    if cur_character.is_null() {
        return false;
    }
    ch_pos(cur_character).sub(rv3(np, NP_POS)).len_sq() as f64 <= dist as f64 * dist as f64
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_check_visit_count(count: c_int) -> bool {
    cnt(C_SCRIPT_CHECK_VISIT_COUNT);
    rs_ls_common_cb_savegame_get_visit_count(cur_level_index) >= count
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_entry_jump_to_sequence(so: P, c: P) {
    cnt(C_SCRIPT_ENTRY_JUMP_TO_SEQUENCE);
    let mut a: P = null_mut();
    let mut i = 0;
    while i < rd::<i32>(so, SO_NUM_ACTIONS) {
        a = action_at(so, i);
        let t = rd::<i32>(a, SA_TYPE);
        if (t == SA_SYNCH || t == SA_SYNCH_TELEPORT) && rs_ls_common_cb_cutscene_cur_sequence() == rd::<i32>(a, SA_ARG0C) {
            break;
        }
        i += 1;
    }
    if i >= rd::<i32>(so, SO_NUM_ACTIONS) {
        return;
    }
    let cur = rd::<i32>(so, SO_CUR_ACTION);
    if cur < 0 {
        cnt(C_EV_ACTION_NEG);
    }
    let ca = action_at(so, cur);
    let ct = rd::<i32>(ca, SA_TYPE);
    if ct == SA_PLAY_ACTION || ct == SA_PLAY_MVF {
        wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x1000);
        boss_after_play(so, c);
    }
    rs_ls_common_cb_ai_goals_remove_unmarked(c);
    rs_ls_common_cb_ai_go_idle(c);
    rs_ls_common_cb_anim_reset(c);
    if rd::<i32>(a, SA_TYPE) == SA_SYNCH_TELEPORT {
        wv3(c, OBJ_POS, rv3(rp(a, SA_NAV), NP_POS));
        rs_ls_common_cb_matrix_set_from_angles(at(c, OBJ_ORIENT), 0.0, 0.0, rd::<f32>(rp(a, SA_NAV), NP_HEADING));
        wr::<i32>(c, CH_LAYER, rd::<i32>(rp(a, SA_NAV), NP_LAYER));
    }
    wr::<i32>(so, SO_CUR_ACTION, i);
    rs_ls_common_script_entry_advance(so, c);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_build_avoid_spline(c: P, target: P) -> c_int {
    cnt(C_SCRIPT_BUILD_AVOID_SPLINE);
    let mut dir = V3::new(rd::<f32>(target, OBJ_POS) - rd::<f32>(c, OBJ_POS), 0.0, rd::<f32>(target, OBJ_POS + 8) - rd::<f32>(c, OBJ_POS + 8));
    rs_ls_common_cb_vector3_normalize_safe(&mut dir);
    let start = ch_pos(c).add(dir.scale(0.5));
    let check = start;
    let mut layer = rs_ls_common_cb_pf_trace_edge_crossings(at(c, OBJ_POS) as *const V3, rd::<i32>(c, CH_LAYER), &check);
    if !check.same(start) {
        layer = rs_ls_common_cb_pf_trace_edge_crossings(&check, layer, &start);
    }
    let up = V3::new(0.0, 1.0, 0.0);
    let mut m = M3::default();
    rs_ls_common_cb_matrix_set_from_forward_up(&mut m, &dir, &up);
    let (rvx, rvz) = (m.m[0], m.m[2]);
    let rz = rvz * 20.0;
    // The segment's two ends are written only through the pointers the segment holds (the callee reads them).
    let mut seg_ends = [V2::default(); 2];
    let pa: *mut V2 = seg_ends.as_mut_ptr();
    let pb: *mut V2 = pa.wrapping_add(1);
    let mut hit = V2::default();
    let seg = Seg2d { a: pa, b: pb };
    let mut right_found = false;
    let (mut rhx, mut rhz) = (0f32, 0f32);
    let mut right_layer = layer;
    (*pa).x = start.x;
    (*pa).y = start.z;
    // D27233 (MODERN_BUILD): rvec.x * 20 unrounded for the x sums.
    let rxd = rvx as f64 * 20.0;
    let right_end = V2 { x: (start.x as f64 + rxd) as f32, y: start.z + rz };
    (*pb).x = right_end.x;
    (*pb).y = right_end.y;
    let left_end = V2 { x: (start.x as f64 - rxd) as f32, y: start.z - rz };
    if rs_ls_common_cb_pf_first_edge_crossing(&seg, layer, &mut hit, &mut right_layer) {
        rhx = hit.x;
        rhz = hit.y;
        right_found = true;
    }
    (*pa).x = start.x;
    (*pa).y = start.z;
    (*pb).x = left_end.x;
    (*pb).y = left_end.y;
    let mut left_found = false;
    let mut left_layer = layer;
    let (mut lhx, mut lhz) = (0f32, 0f32);
    if rs_ls_common_cb_pf_first_edge_crossing(&seg, layer, &mut hit, &mut left_layer) {
        lhx = hit.x;
        lhz = hit.y;
        left_found = true;
    }
    let mut def: AvoidSplineDef = core::mem::zeroed();
    let mut n: usize = 0;
    def.p0[0] = right_end;
    def.cell_y[0] = right_layer;
    def.cell_x[0] = 1;
    if right_found {
        let oxd = rvx as f64 * 0.1f32 as f64;
        n = 1;
        def.cell_y[1] = layer;
        def.cell_x[1] = 1;
        def.p1[0].x = (rhx as f64 - oxd) as f32;
        let oz = rvz * 0.1;
        def.p1[0].y = rhz - oz;
        def.p0[1].x = (oxd + rhx as f64) as f32;
        def.p0[1].y = oz + rhz;
    }
    if left_found {
        let oxd = rvx as f64 * 0.1f32 as f64;
        n += 1;
        def.p1[n - 1].x = (lhx as f64 - oxd) as f32;
        let oz = rvz * 0.1;
        def.p1[n - 1].y = lhz - oz;
        def.p0[n].x = (oxd + lhx as f64) as f32;
        def.p0[n].y = oz + lhz;
        def.cell_y[n] = layer;
        def.cell_x[n] = 1;
    }
    def.p1[n] = left_end;
    def.cell_y[n] = left_layer;
    def.cell_x[n] = 1;
    n += 1;
    for i in 0..n {
        def.p0[n + i] = def.p0[i];
        def.p1[n + i] = def.p1[i];
        def.cell_y[n + i] = def.cell_y[i];
        def.cell_x[n + i] = 2;
    }
    def.count = (n * 2) as i32;
    rs_ls_common_cb_avoid_spline_create(&def)
}

// The Rust functions of part 1 that part 2 calls.
pub use super::common::{rs_ls_common_script_npc_send_go, rs_ls_common_script_object_find};
