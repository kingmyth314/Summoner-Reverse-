//! game/unnamed_cutscene_script_0x4ed050.cpp: the restore of the actors when a cutscene script is unloaded, the
//! per-frame driver of the cutscene script objects, and two getters. cutscene_script_load (File / TextFile locals with
//! destructors) stays C++ in every build; cutscene_script_rewind_actors (the script editor's only) is not ported.

use super::ffi::*;
use super::*;
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};

#[inline(always)]
unsafe fn object(i: i32) -> *mut script_object {
    (addr_of_mut!(cutscene_script_objects) as *mut script_object).add(i as usize)
}

/// The saved equipment of the replace weapon / armor actions put back (what the actor wore instead is freed); shared
/// by unload (the rewind, not ported, has the same loop).
unsafe fn restore_saved_equipment() {
    let mut i = 0;
    while i < cutscene_saved_equipment_count {
        let s = (addr_of_mut!(cutscene_saved_equipment) as *mut cutscene_saved_item).add(i as usize);
        let mut old1: *mut c_void = null_mut();
        let mut old2: *mut c_void = null_mut();
        if !(*s).item.is_null() {
            game_misc_cb_character_equip_item(&mut old1, &mut old2, (*s).c, (*s).slot, (*s).item);
            if !old1.is_null() {
                game_misc_cb_item_free(old1);
            }
            if !old2.is_null() {
                game_misc_cb_item_free(old2);
            }
        } else {
            old1 = game_misc_cb_character_unequip_slot((*s).c, (*s).slot);
            if !old1.is_null() {
                game_misc_cb_item_free(old1);
            }
        }
        i += 1;
    }
}

/// The actors that exist only for the cutscene (start navpoint of type cutscene, not a party member) are deleted;
/// every other living entity runs its cutscene script object to the end, leaves it, gets its AI reset (not type 9
/// and not flag 0x800) and loses flag 0x1000 (not with 0x800) and its action animations. Then the tables are
/// emptied, the name cleared and the camera put back on cur_character.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_cutscene_script_unload() {
    count(C_CS_UNLOAD);
    restore_saved_equipment();
    cutscene_saved_equipment_count = 0;
    let sentinel = game_misc_cb_living_sentinel();
    let mut c = game_misc_cb_char_live_next(sentinel);
    let mut next = game_misc_cb_char_live_next(c);
    while c != sentinel {
        'body: {
            let nav = game_misc_cb_char_start_navpoint(c);
            if !nav.is_null() && (*nav).kind == NAVPOINT_TYPE_CUTSCENE && game_misc_cb_char_type(c) != 7 {
                game_misc_cb_char_deinit(c);
                break 'body;
            }
            let o = game_misc_cb_char_cutscene_object(c);
            if o != -1 {
                let so = object(o);
                while (*so).cur_action < (*so).num_actions {
                    game_misc_cb_script_entry_advance(so, c);
                }
            }
            game_misc_cb_char_set_cutscene_object(c, -1);
            if game_misc_cb_char_type(c) != 9 && game_misc_cb_char_flags(c) & 0x800 == 0 {
                game_misc_cb_char_ai_reset(c);
            }
            if game_misc_cb_char_flags(c) & 0x800 == 0 {
                game_misc_cb_char_set_flags(c, game_misc_cb_char_flags(c) & !0x1000);
            }
            game_misc_cb_char_clear_action_anims(c);
        }
        c = next;
        next = game_misc_cb_char_live_next(next);
    }
    cutscene_script_object_count = 0;
    cutscene_navpoint_count = 0;
    game_misc_cb_cutscene_stringpool_reset();
    (*addr_of_mut!(cutscene_script_name))[0] = 0;
    cutscene_time = 0.0;
    game_misc_cb_camera_target_cur_character();
    crate::editor_undo::cutscene_changed();
}

/// Advances the cutscene clock and each live, not suspended cutscene script object whose character exists (the
/// object is freed when it does not): while its timer runs it waits, unless the next action is a synch / synch-
/// teleport; else after a sequence start it jumps to the sequence, or advances when the current action is done.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_cutscene_script_entries_frame() {
    count(C_CS_ENTRIES_FRAME);
    cutscene_time += reported_frametime;
    let mut i = 0;
    while i < cutscene_script_object_count {
        let so = object(i);
        i += 1;
        if (*so).end_mode == -1 || (*so).suspended != 0 {
            continue;
        }
        let c = game_misc_cb_living_from_handle((*so).handle);
        if c.is_null() {
            count(C_EV_CS_OBJECT_FREED);
            (*so).end_mode = -1;
            continue;
        }
        if game_misc_cb_timer_valid(addr_of_mut!((*so).timer))
            && !game_misc_cb_timer_elapsed(addr_of_mut!((*so).timer))
            && (*so).cur_action + 1 < (*so).num_actions
        {
            let next = (addr_of_mut!((*so).actions) as *mut script_action).offset(((*so).cur_action + 1) as isize);
            if (*next).kind != SCRIPT_ACTION_SYNCH && (*next).kind != SCRIPT_ACTION_SYNCH_TELEPORT {
                continue;
            }
        }
        if game_misc_cb_cutscene_sequence_started() {
            game_misc_cb_script_entry_jump_to_sequence(so, c);
        } else if game_misc_cb_script_entry_check_done(so, c) {
            game_misc_cb_script_entry_advance(so, c);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_cutscene_script_table() -> *mut u8 {
    count(C_CS_TABLE);
    addr_of_mut!(cutscene_script_name) as *mut u8
}

/// A cutscene runs or a cutscene script is loaded.
#[no_mangle]
pub unsafe extern "C" fn rs_game_misc_cutscene_script_is_active() -> bool {
    count(C_CS_IS_ACTIVE);
    game_flags & GF_CUTSCENE != 0 || (*addr_of_mut!(cutscene_script_name))[0] != 0
}
