//! game/level_script_wolong.cpp (0x4fe8f0-0x4feb4d): the village of Wolong, stage 10. Notes: src/rust/notes/ls_wolong.md.

use super::*;
use core::ffi::c_char;

extern "C" {
    static mut ls_wolong_place_pending: u8; // 0x257ed7c
}

/// "got_ring_of_wind" is a flag of wolong2 (level 0x1c).
const LEVEL_WOLONG2: i32 = 0x1c;

/// 0x4fe8f0 ls_wolong_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong_init() {
    super::count(C_WOLONG_INIT);
    set_level_music(rs_ls_wolong_cb_music_find_by_name(s!("wolong")));
    rs_ls_wolong_cb_game_stage_set(0xa);
    if rs_ls_wolong_cb_get_flag(LEVEL_WOLONG2, s!("got_ring_of_wind")) == 0 {
        rs_ls_wolong_cb_party_remove_member(s!("Jekhar"));
    }
    if !flag(s!("found_rosalind2")) {
        rs_ls_wolong_cb_party_remove_member(s!("Rosalind"));
    } else {
        rs_ls_wolong_cb_npc_set_disabled(s!("Rosalind#npc"), true);
    }
    if flag(s!("got_draught")) {
        rs_ls_wolong_cb_trigger_set_exit(s!("wolongcaverns"), core::ptr::null());
    } else {
        rs_ls_wolong_cb_trigger_set_script_use(s!("wolongcaverns"), core::ptr::null());
    }
}

/// 0x4fe9a0 ls_wolong_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong_frame() {
    super::count(C_WOLONG_FRAME);
    if !flag(s!("wolong_intro")) {
        set_flag(s!("wolong_intro"), true);
        rs_ls_wolong_cb_play_cutscene(s!("Nar-Wolong"), None);
    }
    if getb(core::ptr::addr_of!(ls_wolong_place_pending)) && no_game_flag(GF_CONVERSATION) {
        rs_ls_wolong_cb_npc_set_disabled(s!("Rosalind#npc"), true);
        let p = rs_ls_wolong_cb_party_add_member(s!("Rosalind"));
        let c = rs_ls_wolong_cb_living_from_handle(rs_ls_wolong_cb_player_handle(p));
        rs_ls_wolong_cb_set_level_entry_point(3);
        rs_ls_wolong_cb_place_at_marker(c, rs_ls_wolong_cb_navpoint_find(s!("$npc003")));
        setb(core::ptr::addr_of_mut!(ls_wolong_place_pending), false);
    }
}

/// 0x4fea40 ls_wolong_use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong_use(name: *const c_char) -> c_char {
    super::count(C_WOLONG_USE);
    if ieq(name, s!("wolongcaverns")) {
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(560), 5.0);
    }
    0
}

/// 0x4fea80 ls_wolong_action.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolong_action(action: *mut dialogue_action) {
    super::count(C_WOLONG_ACTION);
    let name = rs_ls_wolong_cb_action_name(action);
    if ieq(name, s!("AddRosalind")) {
        setb(core::ptr::addr_of_mut!(ls_wolong_place_pending), true);
    } else if ieq(name, s!("CheckItems")) {
        let all = rs_ls_wolong_cb_party_count_item_by_name(s!("Onyx Carp")) != 0
            && rs_ls_wolong_cb_party_count_item_by_name(s!("Gulan's Knife")) != 0
            && rs_ls_wolong_cb_party_count_item_by_name(s!("Stick of Charcoal")) != 0
            && rs_ls_wolong_cb_party_count_item_by_name(s!("Minhe's Bowl")) != 0;
        rs_ls_wolong_cb_set_topic_available(s!("Sizhe"), s!("\"I brought the things you asked for.\""), all);
    } else if ieq(name, s!("GotDraught")) {
        rs_ls_wolong_cb_trigger_set_exit(s!("wolongcaverns"), core::ptr::null());
    }
}
