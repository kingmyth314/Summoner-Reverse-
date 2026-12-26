//! ls_common, part 1: game/level_scripts_common.cpp (0x4ca790-0x4cee90). Each `rs_ls_common_<name>` behaves as the
//! C++ function `<name>` of the 64-bit player build (FIXED_BUILD and EXPERIMENTAL_BUILD branches included).

use super::defs::*;
use super::internal::*;
use crate::glue::cvtt;
use crate::lsg;
use core::ffi::{c_char, c_int};
use core::ptr::{addr_of_mut, null, null_mut};

#[inline(always)]
unsafe fn sb() -> *mut c_char {
    lsg!(string_buffer) as *mut c_char
}

/// The console's bool command body (cmd_dont_load_fx, cmd_do_frame_callback, cmd_No_cutscenes).
unsafe fn bool_command(var: *mut u8, cmd: *const c_char, name: *const c_char) {
    if calling_a_command_function != 0 {
        rs_ls_common_cb_process_command(0xc1); console_stop!();
        if arg_type & ARG_TRUE != 0 {
            *var = 1;
        } else if arg_type & ARG_FALSE != 0 {
            *var = 0;
        } else if arg_type & ARG_NONE != 0 {
            *var ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        sprintf!(sb(), c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(), cmd, name);
        rs_ls_common_cb_print_to_console(sb(), 0);
    }
    if checking_status_for_command != 0 {
        let v = if *var != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() };
        sprintf!(sb(), c"%s is %s\n".as_ptr(), cmd, v);
        rs_ls_common_cb_print_to_console(sb(), 0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cmd_dont_load_fx() {
    cnt(C_CMD_DONT_LOAD_FX);
    bool_command(lsg!(Dont_load_fx), c"dont_load_fx".as_ptr(), c"Dont_load_fx".as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cmd_do_frame_callback() {
    cnt(C_CMD_DO_FRAME_CALLBACK);
    bool_command(lsg!(Do_frame_callback), c"do_frame_callback".as_ptr(), c"Do_frame_callback".as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cmd_eax_save_props() {
    cnt(C_CMD_EAX_SAVE_PROPS);
    let mut msg = [0 as c_char; 64];
    let mut name = [0 as c_char; 64];
    let mut path = [0 as c_char; 256];
    if calling_a_command_function != 0 {
        let lf = li(LIB_FILENAME) as *const c_char;
        sprintf!(name.as_mut_ptr(), c"%s.eax".as_ptr(), lf);
        rs_ls_common_cb_file_make_path(path_internal_copy, name.as_ptr(), path.as_mut_ptr());
        if rs_ls_common_cb_eax_save_props(path.as_ptr()) {
            sprintf!(msg.as_mut_ptr(), c"EAX props for %s saved\n".as_ptr(), lf);
        } else {
            sprintf!(msg.as_mut_ptr(), c"Failed to save EAX props for %s\n".as_ptr(), lf);
        }
        rs_ls_common_cb_print_to_console(msg.as_ptr(), 0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_check_triggers() {
    cnt(C_LEVEL_CHECK_TRIGGERS);
    if US_open_demo != 0 || !level_exit_trigger.is_null() || rs_ls_common_cb_ai_is_mode(at(cur_character, CH_AI), 3, -1) {
        return;
    }
    let mut i: i32 = 0;
    while i < level_trigger_count {
        let t = trigger_at(i);
        if rd::<i32>(t, LT_ID) != 0 {
            i += 1;
            continue;
        }
        let plane = rd::<i32>(t, LT_PLANE);
        if plane != -1 && plane != rd::<i32>(cur_character, CH_LAYER) {
            i += 1;
            continue;
        }
        let flags = rd::<u32>(t, LT_FLAGS);
        if (game_flags & GF_MULTIPLAYER) != 0 && flags & LEVEL_TRIGGER_MULTI == 0 {
            i += 1;
            continue;
        }
        if (game_flags & GF_SINGLE_PLAYER) != 0 && flags & LEVEL_TRIGGER_MULTI != 0 {
            i += 1;
            continue;
        }
        let ty = rd::<i32>(t, LT_TYPE);
        if ty == 0 {
            let mut prev = rv3(cur_character, OBJ_LAST_POS);
            let mut cur = rv3(cur_character, OBJ_POS);
            let mut dir = cur.sub(prev);
            rs_ls_common_cb_vector3_normalize(&mut dir);
            dir = dir.scale(0.3);
            prev = prev.sub(dir);
            cur = cur.add(dir);
            let path = rp(t, LT_PATH);
            let pts = rp(path, NPATH_POINTS) as *const V3;
            if rs_ls_common_cb_segments_intersect_xz(&prev, &cur, pts, pts.wrapping_add(1))
                && rs_ls_common_level_trigger_point_left_of_line(path, &prev, &cur) != 0
            {
                if rd::<u32>(t, LT_FLAGS) & LEVEL_TRIGGER_SCRIPT_USE != 0 {
                    rs_ls_common_cb_level_script_use(at(t, LT_REF_NAME) as *const c_char);
                } else {
                    level_exit_return_pos = prev;
                    break;
                }
            }
        } else if ty == 1 {
            let nav = rp(t, LT_PATH);
            let d = rs_ls_common_cb_distance_squared(at(nav, NP_POS) as *const V3, at(cur_character, OBJ_POS) as *const V3);
            let r = rd::<f32>(t, LT_RADIUS);
            if d as f64 <= r as f64 * r as f64 {
                let nav = rp(t, LT_PATH);
                let mut dir = rv3(cur_character, OBJ_POS).sub(rv3(nav, NP_POS));
                rs_ls_common_cb_vector3_normalize(&mut dir);
                let s = rd::<f32>(t, LT_RADIUS) + 0.3f32;
                dir = dir.scale(s);
                if rd::<u32>(t, LT_FLAGS) & LEVEL_TRIGGER_SCRIPT_USE != 0 {
                    rs_ls_common_cb_level_script_use(at(t, LT_REF_NAME) as *const c_char);
                } else {
                    level_exit_return_pos = rv3(rp(t, LT_PATH), NP_POS).add(dir);
                    break;
                }
            }
        }
        i += 1;
    }
    if i == level_trigger_count {
        return;
    }
    let t = trigger_at(i);
    level_exit_block_flags = 0;
    level_exit_trigger = at(t, LT_NAME) as *mut c_char;
    level_pending_exit_name = rp(t, LT_SCRIPT) as *const c_char;
    level_exit_trigger_index = rd::<i32>(t, LT_INDEX);
    if level_is_town == 0 && cur_level_index != 4 && _strnicmp(li(LIB_FILENAME) as *const c_char, c"rand-".as_ptr(), 4) != 0 {
        let sentinel = lsg!(party_list);
        let mut p = party_first();
        while p != sentinel {
            let c = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
            if ch_flags(c) & CF_SUMMON == 0 && ch_flags(c) & CF_DEAD == 0 && c != cur_character {
                let d = ch_pos(c).sub(ch_pos(cur_character));
                if d.len_sq() > 100.0 {
                    level_exit_block_flags |= 1;
                    break;
                }
            }
            p = rp(p, PL_NEXT);
        }
        let ls = lsg!(living_list);
        let mut c = rp(ls, CH_LIVE_NEXT);
        while c != ls {
            let ty = ch_type(c);
            if ty == 5 || ty == 9 {
                if rs_ls_common_cb_ai_is_mode(at(c, CH_AI), 3, -1) {
                    let mut p = party_first();
                    while p != sentinel {
                        if rd::<i32>(p, PL_HANDLE) == rd::<i32>(c, CH_AI + AI_TARGET) {
                            let pc = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
                            let d = ch_pos(pc).sub(ch_pos(c));
                            if d.len_sq() <= 400.0 {
                                level_exit_block_flags |= 2;
                                break;
                            }
                        }
                        p = rp(p, PL_NEXT);
                    }
                }
                if level_exit_block_flags & 2 != 0 {
                    break;
                }
            }
            c = rp(c, CH_LIVE_NEXT);
        }
    }
    game_frozen = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_trigger_point_left_of_line(path: P, _prev: *const V3, cur: *const V3) -> c_int {
    cnt(C_LEVEL_TRIGGER_POINT_LEFT_OF_LINE);
    let mut a = V2::default();
    let mut b = V2::default();
    let mut p = V2::default();
    let pts = rp(path, NPATH_POINTS) as *const V3;
    rs_ls_common_cb_vector2_from_xz(&mut a, pts);
    rs_ls_common_cb_vector2_from_xz(&mut b, pts.wrapping_add(1));
    let seg = PfEdge { a: &mut a, b: &mut b, flags: 0, door: 0, pad: 0, search_id: 0 };
    rs_ls_common_cb_vector2_from_xz(&mut p, cur);
    (rs_ls_common_cb_seg2d_point_left_of(&p, &seg, 0) as c_int != 0) as c_int
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_find_player_starts() {
    cnt(C_LEVEL_FIND_PLAYER_STARTS);
    let mut name = [0 as c_char; 64];
    let ep = li(LIB_ENTRY_POINT) as *mut i32;
    let starts = li(LIB_PLAYER_STARTS) as *mut P;
    if *ep == -1 {
        *ep = 1;
    }
    for i in 0..4i32 {
        sprintf!(name.as_mut_ptr(), c"$player%d-%02d".as_ptr(), *ep, i + 1);
        *starts.add(i as usize) = rs_ls_common_navpoint_find(name.as_ptr());
    }
    if !(*starts).is_null() {
        return;
    }
    for i in 0..4i32 {
        sprintf!(name.as_mut_ptr(), c"$player%02d".as_ptr(), i + 1);
        *starts.add(i as usize) = rs_ls_common_navpoint_find(name.as_ptr());
    }
    // level_player_starts[4]: the 8 bytes after the array (entry_point and the next int), as the 64-bit build reads.
    cnt(C_EV_PLAYER_STARTS_4);
    if rd::<P>(li(LIB_PLAYER_STARTS), 4 * 8).is_null() {
        sprintf!(sb(), c"Unable to locate player starts for level %s\n\nFind Allender.".as_ptr(), li(LIB_FILENAME));
        rs_ls_common_cb_vsdk_error(0, 1462, sb());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_place_party_at_starts() {
    cnt(C_SCRIPT_PLACE_PARTY_AT_STARTS);
    rs_ls_common_level_find_player_starts();
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    let mut slot = 0;
    while p != sentinel {
        let c = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
        rs_ls_common_cb_place_at_party_start(c, slot);
        p = rp(p, PL_NEXT);
        slot += 1;
    }
    rs_ls_common_cb_camera_reset_to_player(0);
}

/// The active-object loop `for (o = first, next = o->next; o != &list; o = next, next = next->next)`.
unsafe fn deinit_objects(keep: impl Fn(P) -> bool) {
    let head = lsg!(obj_active_list);
    let mut o = rp(head, OBJ_NEXT);
    let mut next = rp(o, OBJ_NEXT);
    while o != head {
        if !keep(o) {
            rs_ls_common_cb_obj_deinit(o);
        }
        o = next;
        next = rp(next, OBJ_NEXT);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_restart() {
    cnt(C_LEVEL_SCRIPT_RESTART);
    level_script_restarting = 1;
    if let Some(f) = level_script_leave_fn {
        f();
    }
    if let Some(f) = level_script_init_fn {
        f();
    }
    level_script_restarting = 0;
    wr::<f32>(li(LIB_SESSION_TIME), 0, 0.0);

    let ls = lsg!(living_list);
    let mut c = rp(ls, CH_LIVE_NEXT);
    while c != ls {
        if rd::<i32>(ch_info(c), CI_SPECIES) == 0x59 && rs_ls_common_cb_character_is_serpent_part(c) {
            c = rp(c, CH_LIVE_NEXT);
            continue;
        }
        let np = rp(c, OBJ_START_NAVPOINT);
        if np.is_null() || rd::<i32>(np, NP_TYPE) != 0 {
            c = rp(c, CH_LIVE_NEXT);
            continue;
        }
        wv3(c, OBJ_POS, rv3(np, NP_POS));
        rs_ls_common_cb_matrix_set_from_angles(at(c, OBJ_ORIENT), 0.0, 0.0, rd::<f32>(rp(c, OBJ_START_NAVPOINT), NP_HEADING));
        wr::<i32>(c, CH_LAYER, rd::<i32>(rp(c, OBJ_START_NAVPOINT), NP_LAYER));
        rs_ls_common_cb_ai_reset(c);
        wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x1001);
        wr::<i32>(c, CH_PROP_TAG, rd::<i32>(c, CH_DEFAULT_PROP_TAG));
        rs_ls_common_cb_anim_reset(c);
        let so_i = rd::<i32>(c, CH_SCRIPT_OBJECT);
        if so_i >= 0 {
            let so = so_at(so_i);
            wr::<i32>(so, SO_END_MODE, 0);
            let mut j = 0;
            while j < rd::<i32>(so, SO_NUM_ACTIONS) {
                let a = action_at(so, j);
                let ty = rd::<i32>(a, SA_TYPE);
                if ty == SA_WAIT_GO {
                    wr::<i32>(a, SA_ARG0C, 0);
                } else if ty == SA_DIE {
                    wr::<i32>(so, SO_END_MODE, 1);
                }
                j += 1;
            }
            wr::<i32>(so, SO_CUR_ACTION, -1);
            rs_ls_common_cb_timer_invalidate(at(so, SO_TIMER));
        }
        c = rp(c, CH_LIVE_NEXT);
    }

    let mut i = 0;
    while i < rs_ls_common_cb_num_doors() {
        let d = elem(rs_ls_common_cb_doors(), i as i64, DOOR_SIZE);
        let l = elem(rs_ls_common_cb_lobjs(), rd::<i32>(d, DOOR_LOBJ_INDEX) as i64, LOBJ_SIZE);
        wv3(l, LOBJ_POS, rv3(d, DOOR_CLOSED_POS));
        rs_ls_common_cb_quat_to_matrix_b(at(d, DOOR_CLOSED_ORIENT), at(l, LOBJ_ORIENT));
        rs_ls_common_cb_savegame_two_stage_set(false, (rd::<u32>(d, DOOR_STATE) >> 3) & 1 != 0, l);
        i += 1;
    }
    let mut i = 0;
    while i < lc_entry_count {
        let o = rp(lc_at(i), LC_OBJECT);
        if !o.is_null() {
            rs_ls_common_cb_savegame_two_stage_set(false, false, o);
        }
        i += 1;
    }

    deinit_objects(|o| !(rd::<i32>(o, OBJ_TYPE) == OBJ_TYPE_ITEM && rd::<i32>(o, IO_LEVEL_ITEM) >= 0));
    rs_ls_common_cb_containers_free_all();
    rs_ls_common_cb_containers_reset();

    let mut pos = V3::default();
    let mut orient = M3::default();
    let mut i = 0;
    while i < level_item_count {
        let it = elem(lsg!(level_items), i as i64, LI_SIZE);
        if rs_ls_common_navpoint_get_position(rp(it, LI_NAVPOINT) as *const c_char, &mut pos, &mut orient) {
            let item = rs_ls_common_cb_item_create_by_name(rp(rp(it, LI_TYPE), IT_NAME) as *const c_char);
            rs_ls_common_cb_level_item_spawn(item, &pos, &orient, rd::<i32>(it, LI_COUNT), i, -1);
        }
        i += 1;
    }
    free_script_avoid_splines();
}

unsafe fn free_script_avoid_splines() {
    for i in 0..MAX_SCRIPT_AVOID_SPLINES {
        let s = avoid_at(i);
        if rd::<i32>(s, 0) != -1 {
            rs_ls_common_cb_avoid_spline_free(rd::<i32>(s, 4));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_reload() {
    cnt(C_LEVEL_SCRIPT_RELOAD);
    deinit_objects(|o| rd::<i32>(o, OBJ_TYPE) == 7);
    level_script_restarting = 1;
    rs_ls_common_level_script_leave();
    rs_ls_common_level_script_reparse();
    level_script_restarting = 0;
    wr::<f32>(li(LIB_SESSION_TIME), 0, 0.0);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_reparse() {
    cnt(C_LEVEL_SCRIPT_REPARSE);
    script_ambients_dirty = 0;
    script_level_items_dirty = 0;
    rs_ls_common_cb_timer_set_timeout(lsg!(level_music_stop_timer), 900);
    level_exit_trigger = null_mut();
    level_pending_exit_name = null();
    game_frozen = 0;
    if level_script_restarting == 0 {
        level_ambient_count = 0;
        level_music = -1;
        level_effect_count = 0;
        script_object_count = 0;
        crate::editor_values::values().level_start(); // EDITOR_FIX: G314 Save writes the file's type and level
        level_trigger_count = 0;
        level_shopkeeper_count = 0;
        level_shop_item_count = 0;
        level_unk_2490c78 = 0;
        lc_entry_count = 0;
    }
    crate::editor_keep::keep().level_start(); // EDITOR_FIX: G227 the script's records are read anew
    crate::editor_undo::level_read();
    rs_ls_common_cb_level_script_parse_table();
    rs_ls_common_cb_level_items_parse_table();
    rs_ls_common_cb_level_parse_table();
    rs_ls_common_level_find_player_starts();
    rs_ls_common_script_avoid_splines_reset();
}

/// Tells the script editor's side table (editor_keep.rs) at the end of one `$Ambient:` line, on every path, what became of it.
struct NoteAmbient(*const c_char, i32);
impl Drop for NoteAmbient {
    fn drop(&mut self) {
        unsafe {
            let defined = (0..navpoint_count).any(|i| _stricmp(elem(lsg!(navpoints), i as i64, NP_SIZE) as *const c_char, self.0) == 0);
            crate::editor_keep::keep().ambient(core::ffi::CStr::from_ptr(self.0).to_bytes(), defined, level_ambient_count > self.1);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_parse_ambient(tf: P) {
    cnt(C_LEVEL_PARSE_AMBIENT);
    let mut name = [0 as c_char; 0x80];
    let mut sound = [0 as c_char; 0x80];
    let mut line = [0 as c_char; 0x80];
    let mut pos = V3::default();
    let mut orient = M3::default();
    crate::editor_keep::keep().ambients_start();
    while rs_ls_common_cb_tf_accept(tf, c"$Ambient:".as_ptr()) {
        rs_ls_common_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x80);
        // EDITOR_FIX: G221 which lines the open script does not define, or that give no sound: Save leaves them as they are
        let before = level_ambient_count;
        let _note = NoteAmbient(name.as_ptr(), before);
        rs_ls_common_cb_tf_parse_string(tf, sound.as_mut_ptr(), 0x80);
        let p1 = rs_ls_common_cb_tf_parse_float(tf);
        let p2 = rs_ls_common_cb_tf_parse_float(tf);
        let p3 = rs_ls_common_cb_tf_parse_float(tf);
        let mut delay: f32 = 0.0;
        if !rs_ls_common_cb_tf_read_line(tf, line.as_mut_ptr(), 0x80) {
            continue;
        }
        if strlen(line.as_ptr()) != 0 && sscanf!(line.as_ptr(), c"%f".as_ptr(), &mut delay as *mut f32) != 1 {
            continue;
        }
        if rs_ls_common_navpoint_get_position(name.as_ptr(), &mut pos, &mut orient)
            || rs_ls_common_cb_level_marker_find(name.as_ptr(), &mut pos, &mut orient)
        {
            let handle = rs_ls_common_cb_snd_get_handle(sound.as_ptr(), p1, p2, p3);
            if handle != -1 {
                rs_ls_common_level_ambient_add(handle, &pos, cvtt(delay as f64 * 1000.0));
            }
        } else {
            sprintf!(sb(), c"Ambient sound navpoint not found: %s\n".as_ptr(), name.as_ptr());
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_parse_trigger(tf: P) {
    cnt(C_LEVEL_PARSE_TRIGGER);
    let mut buf = [0 as c_char; 0x100];
    let mut t = trigger_at(0);
    while rs_ls_common_cb_tf_accept(tf, c"$Trigger:".as_ptr()) {
        level_trigger_count += 1;
        if level_trigger_count > MAX_LEVEL_TRIGGERS {
            cnt(C_EV_TABLE_OVER);
        }
        wr::<u32>(t, LT_FLAGS, LEVEL_TRIGGER_ON);
        rs_ls_common_cb_tf_parse_string(tf, at(t, LT_NAME) as *mut c_char, 0x20);
        if rs_ls_common_cb_tf_accept(tf, c"+Multi".as_ptr()) {
            wr::<u32>(t, LT_FLAGS, rd::<u32>(t, LT_FLAGS) | LEVEL_TRIGGER_MULTI);
        }
        rs_ls_common_cb_tf_expect(tf, c"+Id:".as_ptr());
        let id = rs_ls_common_cb_tf_parse_type_string(tf, addr_of_mut!(level_trigger_id_names) as *const *const c_char, 3);
        wr::<i32>(t, LT_ID, id);
        if id == 0 {
            if rs_ls_common_cb_tf_accept(tf, c"+Script:".as_ptr()) {
                rs_ls_common_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x100);
            } else {
                strcpy(buf.as_mut_ptr(), at(t, LT_NAME) as *const c_char);
                if rd::<u32>(t, LT_FLAGS) & LEVEL_TRIGGER_MULTI != 0 {
                    strcat(buf.as_mut_ptr(), c"_m1".as_ptr());
                }
            }
            let mut set = false;
            if _stricmp(at(t, LT_NAME) as *const c_char, c"level select".as_ptr()) != 0 {
                let level = rs_ls_common_cb_level_script_find(at(t, LT_NAME) as *const c_char);
                let slot = rs_ls_common_cb_level_script_find_index(level, buf.as_ptr());
                if slot >= 0 {
                    wr::<P>(t, LT_SCRIPT, rp(conv_save_info(level, slot), CSI_NAME));
                    set = true;
                }
            }
            if !set {
                wr::<*const c_char>(t, LT_SCRIPT, c"".as_ptr());
            }
            if rs_ls_common_cb_tf_accept(tf, c"+RefName:".as_ptr()) {
                rs_ls_common_cb_tf_parse_string(tf, at(t, LT_REF_NAME) as *mut c_char, 0x20);
            } else {
                strcpy(at(t, LT_REF_NAME) as *mut c_char, at(t, LT_NAME) as *const c_char);
            }
        }
        wr::<i32>(t, LT_INDEX, 0);
        if rs_ls_common_cb_tf_accept(tf, c"+Index:".as_ptr()) {
            wr::<i32>(t, LT_INDEX, rs_ls_common_cb_tf_parse_int(tf));
        }
        rs_ls_common_cb_tf_expect(tf, c"+Type:".as_ptr());
        let ty = rs_ls_common_cb_tf_parse_type_string(tf, addr_of_mut!(level_trigger_type_names) as *const *const c_char, 2);
        wr::<i32>(t, LT_TYPE, ty);
        wr::<i32>(t, LT_PLANE, -1);
        if rs_ls_common_cb_tf_accept(tf, c"+Plane:".as_ptr()) {
            wr::<i32>(t, LT_PLANE, rs_ls_common_cb_tf_parse_int(tf));
        }
        match ty {
            0 => {
                if rs_ls_common_cb_tf_accept(tf, c"+Spline name:".as_ptr()) {
                    rs_ls_common_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x20);
                } else {
                    strcpy(buf.as_mut_ptr(), at(t, LT_NAME) as *const c_char);
                }
                let path = rs_ls_common_cb_level_trigger_record_find(buf.as_ptr());
                wr::<P>(t, LT_PATH, path);
                if path.is_null() {
                    sprintf!(sb(), c"Couldn't find level trigger: %s\n".as_ptr(), at(t, LT_NAME));
                    level_trigger_count -= 1;
                } else {
                    t = t.wrapping_add(LT_SIZE);
                }
            }
            1 => {
                rs_ls_common_cb_tf_expect(tf, c"+Location:".as_ptr());
                rs_ls_common_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x20);
                let nav = rs_ls_common_navpoint_find(buf.as_ptr());
                wr::<P>(t, LT_PATH, nav);
                if nav.is_null() {
                    sprintf!(sb(), c"Couldn't find level trigger: %s\n".as_ptr(), at(t, LT_NAME));
                    rs_ls_common_cb_tf_expect(tf, c"+Radius:".as_ptr());
                    wr::<f32>(t, LT_RADIUS, rs_ls_common_cb_tf_parse_float(tf));
                    level_trigger_count -= 1;
                } else {
                    rs_ls_common_cb_tf_expect(tf, c"+Radius:".as_ptr());
                    wr::<f32>(t, LT_RADIUS, rs_ls_common_cb_tf_parse_float(tf));
                    t = t.wrapping_add(LT_SIZE);
                }
            }
            _ => {}
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_parse_shopkeeper(tf: P) {
    cnt(C_LEVEL_PARSE_SHOPKEEPER);
    let mut name = [0 as c_char; 0x80];
    let mut item = [0 as c_char; 0x100];
    let items = lsg!(level_shop_items);
    while rs_ls_common_cb_tf_accept(tf, c"$Shopkeeper:".as_ptr()) {
        if level_shopkeeper_count >= 15 {
            cnt(C_EV_TABLE_OVER);
        }
        let s = elem(lsg!(level_shopkeepers), level_shopkeeper_count as i64, SK_SIZE);
        level_shopkeeper_count += 1;
        rs_ls_common_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x80);
        let obj = rs_ls_common_script_object_find(name.as_ptr());
        if obj == -1 {
            let ls = lsg!(living_list);
            let mut c = rp(ls, CH_LIVE_NEXT);
            while c != ls {
                if _stricmp(rs_ls_common_cb_get_name(c), name.as_ptr()) == 0 {
                    wr::<*const c_char>(s, SK_NAME, rs_ls_common_cb_get_name(c));
                    break;
                }
                c = rp(c, CH_LIVE_NEXT);
            }
            if c == ls {
                sprintf!(sb(), c"Unable to locate character %s for shopkeeper support".as_ptr(), name.as_ptr());
                wr::<*const c_char>(s, SK_NAME, c"".as_ptr());
            }
        } else {
            let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(obj), SO_HANDLE));
            wr::<*const c_char>(s, SK_NAME, rs_ls_common_cb_get_name(c));
        }
        wr::<i32>(s, SK_NUM_SELL, 0);
        wr::<i32>(s, SK_NUM_BUY, 0);
        wr::<P>(s, SK_SELL, null_mut());
        wr::<P>(s, SK_BUY, null_mut());
        while rs_ls_common_cb_tf_peek(tf, c"+Sell List:".as_ptr()) || rs_ls_common_cb_tf_peek(tf, c"+Buy List:".as_ptr()) {
            let sell;
            if rs_ls_common_cb_tf_peek(tf, c"+Sell List:".as_ptr()) {
                rs_ls_common_cb_tf_expect(tf, c"+Sell List:".as_ptr());
                sell = true;
                wr::<P>(s, SK_SELL, elem(items, level_shop_item_count as i64, SHI_SIZE));
            } else {
                rs_ls_common_cb_tf_expect(tf, c"+Buy List:".as_ptr());
                sell = false;
                wr::<P>(s, SK_BUY, elem(items, level_shop_item_count as i64, SHI_SIZE));
            }
            'items: while !rs_ls_common_cb_tf_peek(tf, c"$End".as_ptr()) {
                rs_ls_common_cb_tf_parse_string(tf, item.as_mut_ptr(), 0x100);
                let ty = rs_ls_common_cb_item_type_find(item.as_ptr());
                let mut price: i32 = 0;
                if ty != -1 {
                    if rp(item_type_at(ty), IT_NAME).is_null() {
                        continue;
                    }
                    price = rd::<i32>(item_type_at(ty), IT_VALUE);
                }
                if ty != -1 && sell {
                    let list = rp(s, SK_SELL);
                    let mut i = 0;
                    while i < rd::<i32>(s, SK_NUM_SELL) {
                        if rd::<i32>(elem(list, i as i64, SHI_SIZE), 0) == ty {
                            continue 'items;
                        }
                        i += 1;
                    }
                } else if ty == -1 {
                    sprintf!(sb(), c"Unable to locate item %s in any table file.\n".as_ptr(), item.as_ptr());
                    continue;
                } else {
                    let list = rp(s, SK_BUY);
                    let mut i = 0;
                    while i < rd::<i32>(s, SK_NUM_BUY) {
                        if rd::<i32>(elem(list, i as i64, SHI_SIZE), 0) == ty {
                            continue 'items;
                        }
                        i += 1;
                    }
                    if game_flags & GF_MULTIPLAYER != 0 {
                        price = cvtt(price as f64 * 0.1f32 as f64);
                        if price <= 1 {
                            price = 1;
                        }
                    } else {
                        price = cvtt(price as f64 * 0.7f32 as f64);
                    }
                }
                if level_shop_item_count >= 1000 {
                    cnt(C_EV_TABLE_OVER);
                }
                let e = elem(items, level_shop_item_count as i64, SHI_SIZE);
                wr::<i32>(e, 0, ty);
                wr::<i32>(e, 4, price);
                level_shop_item_count += 1;
                if sell {
                    wr::<i32>(s, SK_NUM_SELL, rd::<i32>(s, SK_NUM_SELL) + 1);
                } else {
                    wr::<i32>(s, SK_NUM_BUY, rd::<i32>(s, SK_NUM_BUY) + 1);
                }
            }
            rs_ls_common_cb_tf_expect(tf, c"$End".as_ptr());
        }
        if !rp(s, SK_SELL).is_null() {
            rs_ls_common_cb_shop_inventory_sort(rp(s, SK_SELL), rd::<i32>(s, SK_NUM_SELL));
        }
        if !rp(s, SK_BUY).is_null() {
            rs_ls_common_cb_shop_inventory_sort(rp(s, SK_BUY), rd::<i32>(s, SK_NUM_BUY));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_init(scale_levels: bool) {
    cnt(C_LEVEL_SCRIPT_INIT);
    if let Some(f) = level_script_init_fn {
        f();
    }
    let mut i = 0;
    while i < lc_entry_count {
        let mut open = false;
        let mut locked = false;
        let e = lc_at(i);
        rs_ls_common_cb_savegame_two_stage_get(&mut open, &mut locked, rp(e, LC_OBJECT));
        if open {
            wr::<u8>(e, LC_FLAGS, rd::<u8>(e, LC_FLAGS) | 1);
        } else {
            wr::<u8>(e, LC_FLAGS, rd::<u8>(e, LC_FLAGS) & !1);
        }
        i += 1;
    }
    let level = rs_ls_common_cb_level_script_find(li(LIB_FILENAME) as *const c_char);
    let slot = rs_ls_common_cb_level_script_find_index(level, li(LIB_SCRIPT_NAME) as *const c_char);
    if scale_levels {
        let ls = lsg!(living_list);
        if game_flags & GF_SINGLE_PLAYER != 0 {
            let cap = rd::<i32>(conv_save_info(level, slot), CSI_LEVEL_CAP);
            let r = rs_ls_common_cb_frand_range(0.8, 1.2);
            let target = (r as f64 * rd::<i16>(cur_character, CH_LEVEL) as f64) as f32;
            let mut c = rp(ls, CH_LIVE_NEXT);
            while c != ls {
                if !cur_character.is_null() {
                    if ch_type(c) != 7 && rd::<i16>(cur_character, CH_LEVEL) >= rd::<i16>(c, CH_LEVEL) {
                        let mut lv = cvtt(target as f64 + 0.5) as i16;
                        wr::<i16>(c, CH_LEVEL, lv);
                        lv = if 1i16 > lv { 1 } else { lv };
                        wr::<i16>(c, CH_LEVEL, lv);
                        let capv = cap as i16;
                        lv = if capv < lv { capv } else { lv };
                        wr::<i16>(c, CH_LEVEL, lv);
                        rs_ls_common_cb_scale_stats_to_level(c);
                    }
                } else if ch_type(c) != 7 {
                    wr::<i16>(c, CH_LEVEL, rd::<i32>(ch_info(c), CI_LEVEL) as i16);
                    rs_ls_common_cb_scale_stats_to_level(c);
                }
                c = rp(c, CH_LIVE_NEXT);
            }
        } else {
            let (lo, hi) = match rs_ls_common_cb_mp_game_difficulty() {
                1 => (25, rd::<i32>(conv_save_info(level, slot), CSI_LEVEL_CAP).wrapping_add(25)),
                2 => (50, rd::<i32>(conv_save_info(level, slot), CSI_LEVEL_CAP).wrapping_add(50)),
                _ => (1, rd::<i32>(conv_save_info(level, slot), CSI_LEVEL_CAP)),
            };
            let target = (rs_ls_common_cb_mp_netgame_host_level() as f64 * rs_ls_common_cb_mp_netgame_level_scale() as f64) as f32;
            let mut c = rp(ls, CH_LIVE_NEXT);
            while c != ls {
                if ch_type(c) != 7 {
                    let mut lv = cvtt(target as f64 + 0.5) as i16;
                    wr::<i16>(c, CH_LEVEL, lv);
                    let lo16 = lo as i16;
                    lv = if lo16 > lv { lo16 } else { lv };
                    wr::<i16>(c, CH_LEVEL, lv);
                    let hi16 = hi as i16;
                    lv = if hi16 < lv { hi16 } else { lv };
                    wr::<i16>(c, CH_LEVEL, lv);
                    rs_ls_common_cb_scale_stats_to_level(c);
                }
                c = rp(c, CH_LIVE_NEXT);
            }
        }
    }
    if game_flags & GF_MULTIPLAYER != 0 {
        let l = rs_ls_common_cb_mp_netgame_level();
        if l == 16 {
            rs_ls_common_cb_fx_disable_by_effect_name(c"wc-trap1.vfx".as_ptr());
            rs_ls_common_cb_fx_disable_by_effect_name(c"wc-trap2.vfx".as_ptr());
            rs_ls_common_cb_fx_disable_by_effect_name(c"wc-ptrap.vfx".as_ptr());
        } else if l == 0x15 {
            rs_ls_common_cb_boss_combat_enable(0);
        } else if l == 0x13 {
            rs_ls_common_cb_boss_combat_enable(1);
        } else if l == 0x19 {
            rs_ls_common_cb_boss_combat_enable(2);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_frame() {
    cnt(C_LEVEL_SCRIPT_FRAME);
    rs_ls_common_level_ambient_sounds_frame();
    if game_flags & GF_CUTSCENE == 0 && rs_ls_common_cb_timer_elapsed(lsg!(level_music_stop_timer)) {
        if level_music >= 0 {
            rs_ls_common_cb_music_play(level_music, true);
        } else {
            rs_ls_common_cb_music_stop(200);
        }
        rs_ls_common_cb_timer_invalidate(lsg!(level_music_stop_timer));
    }
    if crate::skirmish::running() { return; } // round 19: the battle mode: no script, trigger or exit of the story
    rs_ls_common_level_script_entries_frame();
    if crate::editor_levels::editing() { return; } // round 20: a level opened from the script editor: no trigger or exit of the story
    if game_flags & GF_CUTSCENE == 0 && strlen(rs_ls_common_cb_cutscene_script_table()) == 0 {
        rs_ls_common_level_check_triggers();
        if let Some(f) = level_script_frame_fn {
            if Do_frame_callback != 0 {
                f();
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_ambient_sounds_frame() {
    cnt(C_LEVEL_AMBIENT_SOUNDS_FRAME);
    let vel = V3::new(0.0, 0.0, 0.0);
    let mut i = 0;
    while i < level_ambient_count {
        let a = ambient_at(i);
        rs_ls_common_cb_sound_emitter_update_position(rd::<i32>(a, LA_EMITTER), at(a, LA_POS) as *const V3, &vel, 1.75);
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_entries_frame() {
    cnt(C_LEVEL_SCRIPT_ENTRIES_FRAME);
    let mut i = 0;
    while i < script_object_count {
        let so = so_at(i);
        i += 1;
        if rd::<i32>(so, SO_END_MODE) == -1 || rd::<u8>(so, SO_SUSPENDED) != 0 {
            continue;
        }
        let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so, SO_HANDLE));
        if c.is_null() {
            wr::<i32>(so, SO_END_MODE, -1);
            continue;
        }
        if rs_ls_common_cb_ai_suspended(c) || rd::<i32>(c, CH_CUTSCENE_OBJECT) >= 0 {
            continue;
        }
        if rs_ls_common_script_character_has_pending_goal(c) {
            continue;
        }
        if rs_ls_common_cb_timer_valid(at(so, SO_TIMER)) && !rs_ls_common_cb_timer_elapsed(at(so, SO_TIMER)) {
            continue;
        }
        if rs_ls_common_script_entry_check_done(so, c) {
            rs_ls_common_script_entry_advance(so, c);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_character_has_pending_goal(c: P) -> bool {
    cnt(C_SCRIPT_CHARACTER_HAS_PENDING_GOAL);
    rs_ls_common_cb_ai_has_goal_without_flag20(c)
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_script_leave() {
    cnt(C_LEVEL_SCRIPT_LEAVE);
    if level_script_restarting == 0 {
        let mut i = 0;
        while i < level_effect_count {
            let e = elem(lsg!(level_effects), i as i64, LE_SIZE);
            if rd::<i32>(e, LE_HANDLE) != -1 && rd::<u8>(e, LE_FLAG) == 0 {
                rs_ls_common_cb_fx_stop(rd::<i32>(e, LE_HANDLE));
            }
            i += 1;
        }
        // FIXED_BUILD: K110 AmbientSounds (the 64-bit player build): remove record 0 until the table is empty.
        while level_ambient_count > 0 {
            rs_ls_common_level_ambient_remove(0);
        }
        level_effect_count = 0;
    } else {
        rs_ls_common_cb_fx_level_restart();
    }
    free_script_avoid_splines();
    if let Some(f) = level_script_leave_fn {
        f();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_apply_pending_change() {
    cnt(C_LEVEL_APPLY_PENDING_CHANGE);
    if !level_exit_trigger.is_null() && game_frozen != 0 {
        strcpy(li(LIB_PREV_FILENAME) as *mut c_char, li(LIB_FILENAME) as *const c_char);
        strcpy(li(LIB_FILENAME) as *mut c_char, level_exit_trigger);
        strcpy(li(LIB_SCRIPT_NAME) as *mut c_char, level_pending_exit_name);
        wr::<i32>(li(LIB_ENTRY_POINT), 0, level_exit_trigger_index);
        if rs_ls_common_cb_mp_is_host() {
            let l = rs_ls_common_cb_level_table_find_id(rs_ls_common_cb_level_script_find(li(LIB_FILENAME) as *const c_char));
            rs_ls_common_cb_mp_set_netgame_level(l);
            rs_ls_common_cb_mp_change_level(rd::<i32>(li(LIB_ENTRY_POINT), 0));
        } else {
            rs_ls_common_cb_gameseq_set_state(4);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_cutscene_done() {
    cnt(C_SCRIPT_CUTSCENE_DONE);
    if game_flags & GF_CUTSCENE == 0 {
        level_script_frame_fn = cutscene_saved_frame_fn;
        if let Some(f) = cutscene_done_callback {
            f();
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cmd_No_cutscenes() {
    cnt(C_CMD_NO_CUTSCENES);
    bool_command(lsg!(No_cutscenes), c"No_cutscenes".as_ptr(), c"No_cutscenes".as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_play_cutscene(name: *const c_char, done: Hook) {
    cnt(C_SCRIPT_PLAY_CUTSCENE);
    if crate::editor_levels::story_rests() { return; } // round 20: a level opened from the script editor
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    while p != sentinel {
        let c = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
        if !c.is_null() && ch_flags(c) & CF_SUMMON == 0 && ch_flags(c) & CF_DEAD == 0 {
            break;
        }
        p = rp(p, PL_NEXT);
    }
    if p == sentinel {
        return;
    }
    if No_cutscenes == 0 && game_flags & GF_MULTIPLAYER == 0 {
        cutscene_saved_frame_fn = level_script_frame_fn;
        // The public C++ symbol script_cutscene_done (the trace compares the hook with it).
        level_script_frame_fn = rs_ls_common_cb_script_cutscene_done_ptr();
        cutscene_done_callback = done;
        rs_ls_common_cb_cutscene_play(name);
    } else if let Some(f) = done {
        f();
    }
}

unsafe fn trigger_name_match(t: P, name: *const c_char, script: *const c_char) -> bool {
    _stricmp(name, at(t, LT_NAME) as *const c_char) == 0 && (script.is_null() || _stricmp(script, rp(t, LT_SCRIPT) as *const c_char) == 0)
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_trigger_set_exit(name: *const c_char, script: *const c_char) {
    cnt(C_LEVEL_TRIGGER_SET_EXIT);
    let mut i = 0;
    while i < level_trigger_count {
        let t = trigger_at(i);
        if trigger_name_match(t, name, script) {
            wr::<u32>(t, LT_FLAGS, rd::<u32>(t, LT_FLAGS) & !LEVEL_TRIGGER_SCRIPT_USE);
        }
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_trigger_set_script_use(name: *const c_char, script: *const c_char) {
    cnt(C_LEVEL_TRIGGER_SET_SCRIPT_USE);
    let mut found = false;
    let mut i = 0;
    while i < level_trigger_count {
        let t = trigger_at(i);
        if trigger_name_match(t, name, script) {
            found = true;
            wr::<u32>(t, LT_FLAGS, rd::<u32>(t, LT_FLAGS) | LEVEL_TRIGGER_SCRIPT_USE);
        }
        i += 1;
    }
    if !found {
        printf!(c"Loadarea or table file trigger missing!\n".as_ptr());
    }
}

unsafe fn trigger_by_refname(ref_name: *const c_char, set: bool) {
    let mut i = 0;
    while i < level_trigger_count {
        let t = trigger_at(i);
        if _stricmp(ref_name, at(t, LT_REF_NAME) as *const c_char) == 0 {
            let f = rd::<u32>(t, LT_FLAGS);
            wr::<u32>(t, LT_FLAGS, if set { f | LEVEL_TRIGGER_SCRIPT_USE } else { f & !LEVEL_TRIGGER_SCRIPT_USE });
            return;
        }
        i += 1;
    }
    printf!(c"Loadarea or table file trigger missing!\n".as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_trigger_set_exit_by_refname(ref_name: *const c_char) {
    cnt(C_LEVEL_TRIGGER_SET_EXIT_BY_REFNAME);
    trigger_by_refname(ref_name, false);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_trigger_set_script_use_by_refname(ref_name: *const c_char) {
    cnt(C_LEVEL_TRIGGER_SET_SCRIPT_USE_BY_REFNAME);
    trigger_by_refname(ref_name, true);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_trigger_trip(o: P, out_id: *mut c_int, out_index: *mut c_int) {
    cnt(C_LEVEL_TRIGGER_TRIP);
    let mut tripped = false;
    let mut i = 0;
    while i < level_trigger_count {
        let t = trigger_at(i);
        i += 1;
        let flags = rd::<u32>(t, LT_FLAGS);
        if flags & LEVEL_TRIGGER_SCRIPT_USE != 0 {
            continue;
        }
        if game_flags & GF_MULTIPLAYER != 0 && flags & LEVEL_TRIGGER_MULTI == 0 {
            continue;
        }
        if game_flags & GF_SINGLE_PLAYER != 0 && flags & LEVEL_TRIGGER_MULTI != 0 {
            continue;
        }
        if rd::<i32>(t, LT_ID) == 0 {
            continue;
        }
        match rd::<i32>(t, LT_TYPE) {
            0 => {
                let pts = rp(rp(t, LT_PATH), NPATH_POINTS) as *const V3;
                tripped = rs_ls_common_cb_segments_intersect_xz(at(o, OBJ_LAST_POS) as *const V3, at(o, OBJ_POS) as *const V3, pts, pts.wrapping_add(1));
            }
            1 => {
                if flags & LEVEL_TRIGGER_ON != 0 && flags & LEVEL_TRIGGER_TRIPPED == 0 {
                    let d = rs_ls_common_cb_distance_squared(at(rp(t, LT_PATH), NP_POS) as *const V3, at(o, OBJ_POS) as *const V3);
                    let r = rd::<f32>(t, LT_RADIUS);
                    tripped = d as f64 <= r as f64 * r as f64;
                }
            }
            _ => {}
        }
        if tripped {
            *out_id = rd::<i32>(t, LT_ID);
            *out_index = rd::<i32>(t, LT_INDEX);
            sprintf!(sb(), c"Tripped trigger:  %s\n".as_ptr(), at(t, LT_NAME));
            if rd::<u32>(t, LT_FLAGS) & LEVEL_TRIGGER_ON != 0 {
                wr::<u32>(t, LT_FLAGS, rd::<u32>(t, LT_FLAGS) | LEVEL_TRIGGER_TRIPPED);
            }
            return;
        }
    }
    *out_id = -1;
    *out_index = -1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_ambient_add(sound: c_int, pos: *const V3, delay_ms: c_int) {
    cnt(C_LEVEL_AMBIENT_ADD);
    if level_ambient_count < 0x80 {
        let e = rs_ls_common_cb_sound_create_emitter(sound, 100, delay_ms);
        let a = ambient_at(level_ambient_count);
        wr::<i32>(a, LA_EMITTER, e);
        wv3(a, LA_POS, *pos);
        if rd::<i32>(ambient_at(level_ambient_count), LA_EMITTER) != -1 {
            level_ambient_count += 1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_ambient_remove(index: c_int) {
    cnt(C_LEVEL_AMBIENT_REMOVE);
    let a = ambient_at(index);
    if rd::<i32>(a, LA_EMITTER) >= 0 {
        rs_ls_common_cb_sound_emitter_delete(rd::<i32>(a, LA_EMITTER), 0);
    }
    let mut i = index;
    while i < level_ambient_count - 1 {
        let rec: [u8; LA_SIZE] = rd(ambient_at(i + 1), 0);
        wr(ambient_at(i), 0, rec);
        i += 1;
    }
    level_ambient_count -= 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_ambient_find_at(pos: *const V3) -> c_int {
    cnt(C_LEVEL_AMBIENT_FIND_AT);
    let mut i = 0;
    while i < level_ambient_count {
        if rv3(ambient_at(i), LA_POS).same(*pos) {
            return i;
        }
        i += 1;
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_lc_entry_add(object: P) {
    cnt(C_LC_ENTRY_ADD);
    let mut i = 0;
    while i < lc_entry_count {
        let e = lc_at(i);
        if rp(e, LC_OBJECT).is_null() {
            wr::<P>(e, LC_OBJECT, object);
            wr::<u8>(e, LC_FLAGS, 0);
            *(at(e, LC_NAME)) = 0;
            wr::<i32>(e, LC_GOLD, 0);
            return;
        }
        i += 1;
    }
    if lc_entry_count >= 50 {
        cnt(C_EV_LC_OVER);
    }
    let e = lc_at(lc_entry_count);
    wr::<P>(e, LC_OBJECT, object);
    wr::<u8>(e, LC_FLAGS, 0);
    *(at(e, LC_NAME)) = 0;
    wr::<i32>(e, LC_GOLD, 0);
    lc_entry_count += 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_lc_entry_clear(object: P) {
    cnt(C_LC_ENTRY_CLEAR);
    let mut i = 0;
    while i < lc_entry_count {
        let e = lc_at(i);
        if rp(e, LC_OBJECT) == object {
            wr::<P>(e, LC_OBJECT, null_mut());
            return;
        }
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_lc_entry_exists(object: P) -> bool {
    cnt(C_LC_ENTRY_EXISTS);
    let mut i = 0;
    while i < lc_entry_count {
        if rp(lc_at(i), LC_OBJECT) == object {
            return true;
        }
        i += 1;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_lc_entry_mark_used(index: c_int) {
    cnt(C_LC_ENTRY_MARK_USED);
    let e = lc_at(index);
    wr::<u8>(e, LC_FLAGS, rd::<u8>(e, LC_FLAGS) | 1);
    if !rp(e, LC_OBJECT).is_null() {
        rs_ls_common_cb_savegame_two_stage_set(true, false, rp(e, LC_OBJECT));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_lc_find_by_name(name: *const c_char) -> c_int {
    cnt(C_LC_FIND_BY_NAME);
    let mut i = 0;
    while i < lc_entry_count {
        let o = rp(lc_at(i), LC_OBJECT);
        if !o.is_null() && _stricmp(rp(o, LOBJ_NAME) as *const c_char, name) == 0 {
            return i;
        }
        i += 1;
    }
    -1
}

#[inline(always)]
unsafe fn rs_ls_common_cb_name_hash_nocase(s: *const c_char) -> u32 { crate::ls_core::rs_ls_core_name_hash_nocase(s.cast()) as _ }

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_lc_find_by_hash(hash: u32) -> c_int {
    cnt(C_LC_FIND_BY_HASH);
    // The C++'s buffer is 0x44 bytes; strncpy(0x40) then strncat(0x40) can write 0x81. The Rust's is large enough
    // for that, so a name that would overrun the C++'s frame is hashed whole here (counted).
    let mut name = [0 as c_char; 0x84];
    let mut i = 0;
    while i < lc_entry_count {
        let o = rp(lc_at(i), LC_OBJECT);
        if o.is_null() {
            i += 1;
            continue;
        }
        strncpy(name.as_mut_ptr(), li(LIB_SCRIPT_NAME) as *const c_char, 0x40);
        strncat(name.as_mut_ptr(), rp(o, LOBJ_NAME) as *const c_char, 0x40);
        if strlen(name.as_ptr()) >= 0x44 {
            cnt(C_EV_LC_HASH_LONG);
        }
        if rs_ls_common_cb_name_hash_nocase(name.as_ptr()) == hash {
            return i;
        }
        i += 1;
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_resume(so: P) {
    cnt(C_SCRIPT_OBJECT_RESUME);
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so, SO_HANDLE));
    rs_ls_common_script_entry_start(so, c);
    wr::<u8>(so, SO_SUSPENDED, 0);
}

/// The object of script object i when it is a living or dead character with that name.
unsafe fn script_object_named(i: i32, name: *const c_char) -> P {
    let o = rs_ls_common_cb_obj_from_handle(rd::<i32>(so_at(i), SO_HANDLE));
    if !o.is_null() && (rs_ls_common_cb_obj_is_dead_type(o) || rs_ls_common_cb_obj_is_living(o)) && _stricmp(rs_ls_common_cb_get_name(o), name) == 0 {
        o
    } else {
        null_mut()
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_find(name: *const c_char) -> c_int {
    cnt(C_SCRIPT_OBJECT_FIND);
    let mut i = 0;
    while i < script_object_count {
        if !script_object_named(i, name).is_null() {
            return i;
        }
        i += 1;
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_find_character(name: *const c_char) -> P {
    cnt(C_SCRIPT_OBJECT_FIND_CHARACTER);
    let mut i = 0;
    while i < script_object_count {
        let o = script_object_named(i, name);
        if !o.is_null() {
            return o;
        }
        i += 1;
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_say(index: c_int, text: *const c_char, time: f32) {
    cnt(C_SCRIPT_OBJECT_SAY);
    if index >= 0 {
        let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
        if !c.is_null() {
            rs_ls_common_cb_say(c, text, time);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_party_member_say(name: *const c_char, text: *const c_char, time: f32) {
    cnt(C_SCRIPT_PARTY_MEMBER_SAY);
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    while p != sentinel {
        let c = rs_ls_common_cb_obj_from_handle(rd::<i32>(p, PL_HANDLE));
        if (c == cur_character || game_flags & GF_SOLO_MODE == 0) && !c.is_null() && _stricmp(rs_ls_common_cb_get_name(c), name) == 0 {
            rs_ls_common_cb_say(c, text, time);
        }
        p = rp(p, PL_NEXT);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_party_remove_item(name: *const c_char) {
    cnt(C_SCRIPT_PARTY_REMOVE_ITEM);
    let ty = rs_ls_common_cb_item_type_find(name);
    if ty < 0 {
        cnt(C_EV_ITEM_TYPE_NEG);
    }
    let slot = rs_ls_common_cb_party_inventory_find_type(item_type_at(ty));
    if slot >= 0 && ty >= 0 {
        let e = inv_at(slot);
        if rd::<i32>(e, PIE_COUNT) > 1 {
            wr::<i32>(e, PIE_COUNT, rd::<i32>(e, PIE_COUNT) - 1);
        } else {
            rs_ls_common_cb_party_inventory_remove(slot, 1, 1);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_eleh_strip_party_gear(strip: bool) {
    cnt(C_SCRIPT_ELEH_STRIP_PARTY_GEAR);
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    while p != sentinel {
        let c = rs_ls_common_cb_obj_from_handle(rd::<i32>(p, PL_HANDLE));
        p = rp(p, PL_NEXT);
        if c.is_null() || _stricmp(rs_ls_common_cb_get_name(c), c"Joseph".as_ptr()) != 0 {
            continue;
        }
        rs_ls_common_cb_set_armour_alt_texture(c, strip, false);
        if !strip {
            continue;
        }
        let mut old1: P = null_mut();
        let mut old2: P = null_mut();
        let sword = rs_ls_common_cb_item_create_by_name(c"Short Sword".as_ptr());
        rs_ls_common_cb_character_equip_item(&mut old1, &mut old2, c, 5, sword);
        if !old1.is_null() {
            rs_ls_common_cb_party_inventory_add_item(old1, 1, 1);
        }
        if !old2.is_null() {
            rs_ls_common_cb_party_inventory_add_item(old2, 1, 1);
        }
        for slot in [6, 1, 2] {
            let o = rs_ls_common_cb_character_unequip_slot(c, slot, 1);
            if !o.is_null() {
                rs_ls_common_cb_party_inventory_add_item(o, 1, 1);
            }
        }
    }
    if strip {
        rs_ls_common_script_party_remove_item(c"Ring of Darkness".as_ptr());
        rs_ls_common_script_party_remove_item(c"Ring of Light".as_ptr());
        rs_ls_common_script_party_remove_item(c"Ring of Fire".as_ptr());
        rs_ls_common_script_party_remove_item(c"Ring of Stone".as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_set_disabled(index: c_int, disabled: bool) {
    cnt(C_SCRIPT_OBJECT_SET_DISABLED);
    if index < 0 {
        return;
    }
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if c.is_null() {
        return;
    }
    if disabled {
        rs_ls_common_cb_set_flag_2_4(c, -1);
        rs_ls_common_cb_set_ai_active(c, false);
        wr::<u32>(c, CH_FLAGS, ch_flags(c) | 0x20);
    } else {
        wr::<u32>(c, CH_FLAGS, ch_flags(c) & !0x20);
        rs_ls_common_cb_set_ai_active(c, true);
        rs_ls_common_cb_clear_flag_2_4(c);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_set_disabled(name: *const c_char, disabled: bool) {
    cnt(C_SCRIPT_NPC_SET_DISABLED);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        rs_ls_common_script_object_set_disabled(i, disabled);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_is_type5(obj: c_int) -> bool {
    cnt(C_SCRIPT_OBJECT_IS_TYPE5);
    if obj < 0 {
        return false;
    }
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(obj), SO_HANDLE));
    if c.is_null() {
        return false;
    }
    ch_type(c) == 5
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_receive_go(index: c_int) {
    cnt(C_SCRIPT_OBJECT_RECEIVE_GO);
    if index < 0 {
        return;
    }
    let so = so_at(index);
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so, SO_HANDLE));
    if c.is_null() {
        return;
    }
    let af = ai_flags_p(c);
    if rd::<u32>(af, 0) & 0x40 != 0 {
        wr::<f32>(c, CH_FRAMETIME, reported_frametime);
        wr::<u32>(af, 0, rd::<u32>(af, 0) & !0x40);
    }
    // D8602: the action pointer is taken once from cur_action and never advanced.
    let mut i = rd::<i32>(so, SO_CUR_ACTION);
    let a = action_at(so, i);
    if i < 0 && i < rd::<i32>(so, SO_NUM_ACTIONS) {
        cnt(C_EV_ACTION_NEG);
    }
    while i < rd::<i32>(so, SO_NUM_ACTIONS) {
        let ty = rd::<i32>(a, SA_TYPE);
        if ty == 4 || ty == 0x19 {
            let sc = rs_ls_common_cb_living_from_handle(rd::<i32>(so, SO_HANDLE));
            if !sc.is_null() {
                let g = if rd::<i32>(a, SA_TYPE) == 0x19 {
                    rs_ls_common_cb_ai_goal_find(sc, 1, 2, 0, 0, -1, null(), 0, 0x6c)
                } else {
                    rs_ls_common_cb_ai_goal_find(sc, 1, 0xd, 0, 0, -1, null(), 0, 0x6c)
                };
                rs_ls_common_cb_ai_goal_remove(sc, g);
                rs_ls_common_script_entry_advance(so, sc);
                return;
            }
        } else if ty == SA_WAIT_GO {
            wr::<i32>(a, SA_ARG0C, 1);
            return;
        }
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_send_go(name: *const c_char) {
    cnt(C_SCRIPT_NPC_SEND_GO);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        rs_ls_common_script_object_receive_go(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_goto_label(index: c_int, label: c_int) {
    cnt(C_SCRIPT_OBJECT_GOTO_LABEL);
    if index < 0 {
        return;
    }
    // Only the type and the label of the action are set (the rest is never read by script_action_goto).
    let mut a = [0u8; SA_SIZE];
    wr::<i32>(a.as_mut_ptr(), SA_TYPE, SA_GOTO);
    wr::<i32>(a.as_mut_ptr(), SA_ARG0C, label);
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if !c.is_null() {
        rs_ls_common_script_action_goto(c, a.as_mut_ptr(), so_at(index));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_goto_label(name: *const c_char, label: c_int) {
    cnt(C_SCRIPT_NPC_GOTO_LABEL);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        rs_ls_common_script_object_goto_label(i, label);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_check_navpoint(index: c_int, navpoint: *const c_char, dist: f32) -> bool {
    cnt(C_SCRIPT_CHECK_NAVPOINT);
    let mut pos = V3::default();
    let mut orient = M3::default();
    if index < 0 {
        return false;
    }
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if c.is_null() {
        return false;
    }
    if rs_ls_common_navpoint_get_position(navpoint, &mut pos, &mut orient) {
        if ch_pos(c).sub(pos).len() < dist {
            return true;
        }
    } else {
        printf!(c"WARNING: Script trying to check navpoint that doesn't exist!\n".as_ptr());
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_near_player(index: c_int, dist: f32) -> bool {
    cnt(C_SCRIPT_OBJECT_NEAR_PLAYER);
    if index < 0 {
        return false;
    }
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if c.is_null() || cur_character.is_null() {
        return false;
    }
    ch_pos(c).sub(ch_pos(cur_character)).len() < dist
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_player_near_navpoint(navpoint: *const c_char, dist: f32) -> bool {
    cnt(C_SCRIPT_PLAYER_NEAR_NAVPOINT);
    let mut pos = V3::default();
    let mut orient = M3::default();
    if cur_character.is_null() {
        return false;
    }
    if !rs_ls_common_navpoint_get_position(navpoint, &mut pos, &mut orient) {
        return false;
    }
    ch_pos(cur_character).sub(pos).len() < dist
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_near_player(name: *const c_char, dist: f32) -> bool {
    cnt(C_SCRIPT_NPC_NEAR_PLAYER);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        return rs_ls_common_script_object_near_player(i, dist);
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_is_dead(index: c_int) -> bool {
    cnt(C_SCRIPT_OBJECT_IS_DEAD);
    if index < 0 {
        return false;
    }
    let c = rs_ls_common_cb_obj_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if c.is_null() {
        return true;
    }
    if ch_flags(c) & CF_DEAD != 0 {
        return true;
    }
    if ch_type(c) == 9 && rd::<f32>(c, CH_HP) <= 0.0 {
        return true;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_drop_loot(index: c_int) {
    cnt(C_SCRIPT_OBJECT_DROP_LOOT);
    if index < 0 {
        return;
    }
    let c = rs_ls_common_cb_obj_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if !c.is_null() {
        rs_ls_common_cb_monster_drop_loot(c);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_is_dead(name: *const c_char) -> bool {
    cnt(C_SCRIPT_NPC_IS_DEAD);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        return rs_ls_common_script_object_is_dead(i);
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_drop_loot(name: *const c_char) {
    cnt(C_SCRIPT_NPC_DROP_LOOT);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        rs_ls_common_script_object_drop_loot(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_object_talk(index: c_int) {
    cnt(C_SCRIPT_OBJECT_TALK);
    if !rs_ls_common_cb_conversation_is_idle() || !rs_ls_common_cb_conversation_is_idle() {
        return;
    }
    if index < 0 {
        return;
    }
    let c = rs_ls_common_cb_living_from_handle(rd::<i32>(so_at(index), SO_HANDLE));
    if c.is_null() {
        return;
    }
    let mut name = rs_ls_common_cb_get_name(c);
    if name.is_null() || *name == 0 {
        name = rp(ch_info(c), CI_NAME) as *const c_char;
    }
    player_input[0] = 0;
    game_flags |= 0x100;
    rs_ls_common_cb_conversation_begin(name, c);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_npc_talk(name: *const c_char) {
    cnt(C_SCRIPT_NPC_TALK);
    let i = rs_ls_common_script_object_find(name);
    if i >= 0 {
        rs_ls_common_script_object_talk(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_guard_sees_player(guard: P, cone: f32) -> bool {
    cnt(C_SCRIPT_GUARD_SEES_PLAYER);
    if rs_ls_common_cb_ai_is_mode(at(cur_character, CH_AI), 9, -1) {
        return false;
    }
    let dist = rs_ls_common_cb_distance(at(guard, OBJ_POS) as *const V3, at(cur_character, OBJ_POS) as *const V3);
    let mut dir = ch_pos(cur_character).sub(ch_pos(guard));
    rs_ls_common_cb_vector3_normalize(&mut dir);
    let info = ch_info(guard);
    let mut view = rd::<f32>(info, CI_FOV_RANGE);
    if ch_flags(cur_character) & 0x400 != 0 {
        view *= rd::<f32>(cur_character, CH_LIGHT_LEVEL);
    }
    if dist > view {
        return false;
    }
    let dot = dir.dot(rv3(guard, OBJ_ORIENT + 0x18));
    if dist > rd::<f32>(ch_info(guard), CI_DETECTION_RANGE) {
        if dot < cone {
            return false;
        }
        if rs_ls_common_cb_has_status(guard, 0) {
            return false;
        }
    }
    if rs_ls_common_cb_has_status(cur_character, 8) {
        if rs_ls_common_cb_status_value(cur_character, 8) > 0.0 {
            return false;
        }
        if dist > rd::<f32>(ch_info(guard), CI_DETECTION_RANGE) {
            return false;
        }
    }
    if ch_flags(cur_character) & 0x400 != 0 || rs_ls_common_cb_ai_is_mode(at(cur_character, CH_AI), 3, 0x11) {
        if dot < 0.71 {
            return false;
        }
    }
    let mut ray: LobjRay = core::mem::zeroed();
    let mut hit: LobjHit = core::mem::zeroed();
    ray.min_radius = 0.0;
    ray.start = ch_pos(guard);
    ray.start.y = (ray.start.y as f64 + rs_ls_common_cb_size_height(guard) as f64 * 0.5) as f32;
    ray.dir = ch_pos(cur_character).sub(ch_pos(guard));
    ray.unk18 = 0.0;
    ray.flags = 0;
    ray.require_flags = 0;
    ray.exclude_flags = 0;
    rs_ls_common_cb_lobj_raycast_all(&mut ray, &mut hit);
    if hit.num_hits > 0 {
        return false;
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_level_shopkeeper_find(name: *const c_char) -> P {
    cnt(C_LEVEL_SHOPKEEPER_FIND);
    let mut i = 0;
    while i < level_shopkeeper_count {
        let s = elem(lsg!(level_shopkeepers), i as i64, SK_SIZE);
        if _stricmp(rp(s, SK_NAME) as *const c_char, name) == 0 {
            return s;
        }
        i += 1;
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_party_count_item_by_name(name: *const c_char) -> c_int {
    cnt(C_PARTY_COUNT_ITEM_BY_NAME);
    let mut count = 0;
    let ty = rs_ls_common_cb_item_type_find(name);
    if ty < 0 {
        return 0;
    }
    let slot = rs_ls_common_cb_party_inventory_find_type(item_type_at(ty));
    if slot >= 0 && rs_ls_common_cb_item_is_identified(rp(inv_at(slot), PIE_ITEM)) {
        count = rd::<i32>(inv_at(slot), PIE_COUNT);
    }
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    while p != sentinel {
        let c = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
        if !c.is_null() {
            for i in 0..9usize {
                let it = rp(c, CH_EQUIPMENT + i * 8);
                if !it.is_null() {
                    let d = (rp(it, II_TYPE) as isize).wrapping_sub(lsg!(item_types) as isize) / IT_SIZEOF as isize;
                    if d == ty as isize && rs_ls_common_cb_item_is_identified(it) {
                        count += 1;
                    }
                }
            }
        }
        p = rp(p, PL_NEXT);
    }
    count
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_player_has_equipped(item: *const c_char) -> bool {
    cnt(C_SCRIPT_PLAYER_HAS_EQUIPPED);
    let ty = rs_ls_common_cb_item_type_find(item);
    if ty < 0 {
        return false;
    }
    if cur_character.is_null() {
        return false;
    }
    rs_ls_common_cb_character_has_equipped_type(cur_character, item_type_at(ty))
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_party_acquire_item(name: *const c_char, count: c_int) {
    cnt(C_SCRIPT_PARTY_ACQUIRE_ITEM);
    let mut text = [0 as c_char; 256];
    rs_ls_common_cb_party_inventory_add_by_name(name, count, -1, 1);
    let fmt = rs_ls_common_cb_xstr(569);
    sprintf!(text.as_mut_ptr(), fmt, rs_ls_common_cb_localize_item_name(name));
    rs_ls_common_cb_hud_show_message(text.as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_party_gain_xp(xp: c_int) {
    cnt(C_SCRIPT_PARTY_GAIN_XP);
    let mut text = [0 as c_char; 256];
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    while p != sentinel {
        let c = rs_ls_common_cb_living_from_handle(rd::<i32>(p, PL_HANDLE));
        if ch_flags(c) & CF_SUMMON == 0 && ch_flags(c) & CF_HIDDEN == 0 {
            rs_ls_common_cb_add_xp(c, xp, false, false);
        }
        p = rp(p, PL_NEXT);
    }
    sprintf!(text.as_mut_ptr(), rs_ls_common_cb_xstr(570), xp);
    rs_ls_common_cb_hud_show_message(text.as_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_topic_toggle_by_item(item: *const c_char, speaker: *const c_char, topic: *const c_char) {
    cnt(C_SCRIPT_TOPIC_TOGGLE_BY_ITEM);
    if rs_ls_common_party_count_item_by_name(item) != 0 {
        rs_ls_common_cb_set_topic_available(speaker, topic, false);
    } else {
        rs_ls_common_cb_set_topic_available(speaker, topic, true);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_topic_toggle_by_item_inv(item: *const c_char, speaker: *const c_char, topic: *const c_char) {
    cnt(C_SCRIPT_TOPIC_TOGGLE_BY_ITEM_INV);
    if rs_ls_common_party_count_item_by_name(item) != 0 {
        rs_ls_common_cb_set_topic_available(speaker, topic, true);
    } else {
        rs_ls_common_cb_set_topic_available(speaker, topic, false);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_party_set_level(level: c_int) {
    cnt(C_PARTY_SET_LEVEL);
    let sentinel = lsg!(party_list);
    let mut p = party_first();
    while p != sentinel {
        let c = rs_ls_common_cb_obj_from_handle(rd::<i32>(p, PL_HANDLE));
        if ch_flags(c) & CF_SUMMON != 0 || rd::<i16>(c, CH_LEVEL) as i32 > level {
            p = rp(p, PL_NEXT);
            continue;
        }
        let info = ch_info(c);
        wr::<i16>(c, CH_LEVEL, 1);
        wr::<i32>(c, CH_XP, 0);
        wr::<f32>(c, CH_BASE_MAX_HP, rd::<i16>(info, CI_MAX_HP) as f32);
        wr::<f32>(c, CH_HP, rd::<i16>(info, CI_HP) as f32);
        wr::<i16>(c, CH_BASE_MAX_AP, rd::<i16>(info, CI_MAX_AP));
        wr::<i16>(c, CH_AP, rd::<i16>(info, CI_AP));
        wr::<i32>(p, PL_SKILL_POINTS, 0);
        wr::<i32>(p, PL_SKILL_CAP, 10);
        for i in 0..MAX_SKILLS {
            wr::<u8>(c, CH_SKILL + i, rd::<u8>(ch_info(c), CI_SKILL + i));
        }
        rs_ls_common_cb_add_xp(c, rs_ls_common_cb_xp_for_level(level), true, false);
        if Max_skills == 0 {
            let mut j: i32 = 0;
            while rd::<i32>(p, PL_SKILL_POINTS) > 0 {
                let sp = elem(rp(p, PL_PROGRESSION), j as i64, SP_SIZE);
                if rd::<i16>(c, CH_LEVEL) as i32 >= rd::<i32>(sp, SP_LEVEL) {
                    let sk = rd::<i32>(sp, SP_SKILL);
                    let skp = c.wrapping_offset(CH_SKILL as isize + sk as isize);
                    if *skp < 100 {
                        if rd::<i32>(ch_info(c), CI_SPECIES) == 0 {
                            *skp = (*skp).wrapping_add(20);
                        } else {
                            *skp = (*skp).wrapping_add(10);
                        }
                        wr::<i32>(p, PL_SKILL_POINTS, rd::<i32>(p, PL_SKILL_POINTS) - 1);
                    }
                }
                let n = rd::<i32>(p, PL_NUM_PROGRESSION);
                if n == 0 {
                    // The C++ divides by zero here.
                    cnt(C_EV_PROGRESSION_ZERO);
                }
                j = (j + 1) % n;
            }
        } else {
            let mut j = 0;
            while j < rd::<i32>(p, PL_NUM_PROGRESSION) {
                let sk = rd::<i32>(elem(rp(p, PL_PROGRESSION), j as i64, SP_SIZE), SP_SKILL);
                *c.wrapping_offset(CH_SKILL as isize + sk as isize) = 100;
                j += 1;
            }
        }
        p = rp(p, PL_NEXT);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_avoid_spline_find_free() -> c_int {
    cnt(C_SCRIPT_AVOID_SPLINE_FIND_FREE);
    for i in 0..MAX_SCRIPT_AVOID_SPLINES {
        if rd::<i32>(avoid_at(i), 0) == -1 {
            return i;
        }
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_avoid_splines_reset() {
    cnt(C_SCRIPT_AVOID_SPLINES_RESET);
    for i in 0..MAX_SCRIPT_AVOID_SPLINES {
        wr::<i32>(avoid_at(i), 0, -1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_avoid_spline_in_use(key: c_int) -> bool {
    cnt(C_SCRIPT_AVOID_SPLINE_IN_USE);
    for i in 0..MAX_SCRIPT_AVOID_SPLINES {
        if rd::<i32>(avoid_at(i), 0) == key {
            return true;
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_alloc_avoid_spline(handle: c_int, target: c_int) {
    cnt(C_SCRIPT_ALLOC_AVOID_SPLINE);
    let slot = rs_ls_common_script_avoid_spline_find_free();
    if slot == -1 {
        printf!(c"Ran out of level_script_avoid_spline slots\n".as_ptr());
        return;
    }
    let c = rs_ls_common_cb_living_from_handle(handle);
    if c.is_null() {
        return;
    }
    if rs_ls_common_script_avoid_spline_in_use(handle) {
        return;
    }
    if rs_ls_common_script_avoid_spline_in_use(handle) {
        return;
    }
    let mut target = target;
    if target == -1 {
        target = ch_handle(cur_character);
    }
    let t = rs_ls_common_cb_living_from_handle(target);
    if target == 0 {
        return;
    }
    let spline = rs_ls_common_script_build_avoid_spline(c, t);
    if spline != -1 {
        wr::<i32>(avoid_at(slot), 0, ch_handle(c));
        wr::<i32>(avoid_at(slot), 4, spline);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_script_free_avoid_spline(handle: c_int) {
    cnt(C_SCRIPT_FREE_AVOID_SPLINE);
    for i in 0..MAX_SCRIPT_AVOID_SPLINES {
        let s = avoid_at(i);
        if rd::<i32>(s, 0) == handle {
            rs_ls_common_cb_avoid_spline_free(rd::<i32>(s, 4));
            wr::<i32>(s, 0, -1);
        }
    }
}
