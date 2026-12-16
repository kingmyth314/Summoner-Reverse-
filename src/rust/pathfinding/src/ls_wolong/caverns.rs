//! game/level_script_wolong_caverns.cpp (0x4f66c0-0x4f7210): the Wolong caverns: the spear and mist traps, Balis the
//! Demilich's maze, Nali's healing point and the Ring of Water. The static initialisers of the three timers and the
//! two vector3 objects (0x4f6620-0x4f66b0) and the static timer's atexit handler (0x4f6de0) stay C++.
//! Notes: src/rust/notes/ls_wolong.md.

use super::maths::within;
use super::*;
use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut};

extern "C" {
    static mut ls_wolongcaverns_trap1_timer: GameTimer; // 0x257ea84
    static mut ls_wolongcaverns_trap2_timer: GameTimer; // 0x257eaa8
    static mut ls_wolongcaverns_ptrap_timer: GameTimer; // 0x257ea78
    static mut ls_wolongcaverns_ptrap_pos: vector3; // 0x257ea88
    static mut ls_wolongcaverns_spike_pos: [vector3; 6]; // 0x257eab0
    static mut ls_wolongcaverns_poisonmist_sound: i32; // 0x257ea80
    static mut ls_wolongcaverns_speartrap_sound: i32; // 0x257ea94
    static mut ls_wolongcaverns_ptrap_fx: i32; // 0x257ea98
    static mut ls_wolongcaverns_trap2_fx: i32; // 0x257eaa0
    static mut ls_wolongcaverns_trap1_fx: i32; // 0x257eaa4
    static mut ls_wolongcaverns_demilich_step: i32; // 0x257eaf8
    static mut ls_wolongcaverns_demilich_state: i32; // 0x257eafc
    /// The function-local `static GameTimer timer` of ls_wolongcaverns_demilich_sequence (0x257ea7c), defined in the
    /// glue for the Rust builds (constructed to -1 at start; the original constructs it at the first pass, and nothing
    /// reads it before).
    static mut rs_ls_wolong_wc_demilich_timer: GameTimer;
}

/// Character +0x320 bit the trap triggers skip (WC_TRAP_IGNORE_FLAG).
const WC_TRAP_IGNORE_FLAG: u32 = 0x400;

#[inline(always)]
unsafe fn spike(i: usize) -> vector3 {
    core::ptr::read_volatile((addr_of!(ls_wolongcaverns_spike_pos) as *const vector3).add(i))
}
#[inline(always)]
unsafe fn ptrap_pos() -> vector3 {
    core::ptr::read_volatile(addr_of!(ls_wolongcaverns_ptrap_pos))
}
#[inline(always)]
unsafe fn geti(p: *const i32) -> i32 {
    core::ptr::read_volatile(p)
}
#[inline(always)]
unsafe fn seti(p: *mut i32, v: i32) {
    core::ptr::write_volatile(p, v)
}

/// 0x4f66c0 ls_wolongcaverns_init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_init() {
    super::count(C_WC_INIT);
    set_level_music(rs_ls_wolong_cb_music_find_by_name(s!("WolongCaverns")));
    rs_ls_wolong_cb_game_stage_set(0xb);
    if rs_ls_wolong_cb_game_stage_get() < 0xd {
        rs_ls_wolong_cb_party_remove_member(s!("Jekhar"));
    }
    rs_ls_wolong_ls_wolongcaverns_update_triggers();
    seti(addr_of_mut!(ls_wolongcaverns_trap1_fx), -1);
    seti(addr_of_mut!(ls_wolongcaverns_trap2_fx), -1);
    seti(addr_of_mut!(ls_wolongcaverns_ptrap_fx), -1);
    let sp = addr_of_mut!(ls_wolongcaverns_spike_pos) as *mut vector3;
    rs_ls_wolong_cb_navpoint_get_position(s!("$spike1a"), sp.add(0));
    rs_ls_wolong_cb_navpoint_get_position(s!("$spike1b"), sp.add(1));
    rs_ls_wolong_cb_navpoint_get_position(s!("$spike1c"), sp.add(2));
    rs_ls_wolong_cb_navpoint_get_position(s!("$spike2a"), sp.add(3));
    rs_ls_wolong_cb_navpoint_get_position(s!("$spike2b"), sp.add(4));
    rs_ls_wolong_cb_navpoint_get_position(s!("$spike2c"), sp.add(5));
    rs_ls_wolong_cb_navpoint_get_position(s!("$poisontrap"), addr_of_mut!(ls_wolongcaverns_ptrap_pos));
    rs_ls_wolong_cb_timer_invalidate(addr_of_mut!(ls_wolongcaverns_trap1_timer));
    rs_ls_wolong_cb_timer_invalidate(addr_of_mut!(ls_wolongcaverns_trap2_timer));
    rs_ls_wolong_cb_timer_invalidate(addr_of_mut!(ls_wolongcaverns_ptrap_timer));
    seti(addr_of_mut!(ls_wolongcaverns_demilich_step), 0);
    rs_ls_wolong_cb_npc_set_disabled(s!("Balis the Demilich#2"), true);
    rs_ls_wolong_cb_fx_disable_by_effect_name(s!("wc-trap1.vfx"));
    rs_ls_wolong_cb_fx_disable_by_effect_name(s!("wc-trap2.vfx"));
    rs_ls_wolong_cb_fx_disable_by_effect_name(s!("wc-ptrap.vfx"));
    seti(addr_of_mut!(ls_wolongcaverns_speartrap_sound), rs_ls_wolong_cb_snd_get_handle(s!("wolong_caverns_speartrap_up.wav")));
    rs_ls_wolong_cb_snd_load(geti(addr_of!(ls_wolongcaverns_speartrap_sound)));
    seti(addr_of_mut!(ls_wolongcaverns_poisonmist_sound), rs_ls_wolong_cb_snd_get_handle(s!("wolong_caverns_poisonmist.wav")));
    rs_ls_wolong_cb_snd_load(geti(addr_of!(ls_wolongcaverns_poisonmist_sound)));
}

/// 0x4f6850 ls_wolongcaverns_update_triggers.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_update_triggers() {
    super::count(C_WC_UPDATE_TRIGGERS);
    if rs_ls_wolong_cb_game_stage_get() >= 0xd {
        rs_ls_wolong_cb_trigger_set_script_use(s!("wolong"), s!("wolong"));
        rs_ls_wolong_cb_trigger_set_script_use(s!("wolong2"), s!("wolong2"));
        rs_ls_wolong_cb_trigger_set_exit(s!("wolong2"), s!("wolong2_v2"));
        return;
    }
    if rs_ls_wolong_cb_game_stage_get() >= 0xc {
        rs_ls_wolong_cb_trigger_set_script_use(s!("wolong"), s!("wolong"));
        rs_ls_wolong_cb_trigger_set_exit(s!("wolong2"), s!("wolong2"));
        rs_ls_wolong_cb_trigger_set_script_use(s!("wolong2"), s!("wolong2_v2"));
        return;
    }
    rs_ls_wolong_cb_trigger_set_exit(s!("wolong"), s!("wolong"));
    rs_ls_wolong_cb_trigger_set_script_use(s!("wolong2"), s!("wolong2"));
    rs_ls_wolong_cb_trigger_set_script_use(s!("wolong2"), s!("wolong2_v2"));
}

/// 0x4f68f0 ls_wolongcaverns_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_frame() {
    super::count(C_WC_FRAME);
    rs_ls_wolong_ls_wolongcaverns_plants_remark();
    rs_ls_wolong_cb_empty_frame_hook();
    rs_ls_wolong_ls_wolongcaverns_trap1_frame();
    rs_ls_wolong_ls_wolongcaverns_ptrap_frame();
    rs_ls_wolong_ls_wolongcaverns_demilich_sequence();
    rs_ls_wolong_lsf_wc_nali_used();
}

/// Is `c` a party character the trap triggers see (type 7, WC_TRAP_IGNORE_FLAG clear)?
#[inline(always)]
unsafe fn trap_candidate(c: *mut Character) -> bool {
    rs_ls_wolong_cb_character_type(c) == 7 && rs_ls_wolong_cb_character_flags(c) & WC_TRAP_IGNORE_FLAG == 0
}

/// 0x4f6910 ls_wolongcaverns_trap1_frame: a party character within 3 of a trap 1 spike fires the trap (once per
/// spike in reach).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_trap1_frame() {
    super::count(C_WC_TRAP1_FRAME);
    let sentinel = rs_ls_wolong_cb_living_sentinel();
    let mut c = rs_ls_wolong_cb_living_next(sentinel);
    while c != sentinel {
        if trap_candidate(c) {
            for i in 0..3 {
                if within(pos_of(c), spike(i), 9.0) {
                    rs_ls_wolong_ls_wolongcaverns_trap1_fire();
                }
            }
        }
        c = rs_ls_wolong_cb_living_next(c);
    }
}

/// The timer gate of the three traps: true when the trap may fire now (and then its timer is set to `ms`).
unsafe fn trap_gate(t: *mut GameTimer, ms: i32) -> bool {
    if rs_ls_wolong_cb_timer_elapsed(t) {
        rs_ls_wolong_cb_timer_invalidate(t);
    }
    if rs_ls_wolong_cb_timer_valid(t) {
        return false;
    }
    rs_ls_wolong_cb_timer_set_timeout(t, ms);
    super::count(C_EV_TRAP_FIRED);
    true
}

/// The damage pass of a spear trap: everything living within reach of a spike in `spikes` takes `damage`, flinches
/// and is slowed (40 min); one hit per character (the inner loop's break).
unsafe fn spear_pass(spikes: core::ops::Range<usize>, r2: f64, damage: f32) {
    let sentinel = rs_ls_wolong_cb_living_sentinel();
    let mut c = rs_ls_wolong_cb_living_next(sentinel);
    while c != sentinel {
        for i in spikes.clone() {
            if within(pos_of(c), spike(i), r2) {
                rs_ls_wolong_cb_add_hp(c, damage, -1, 1, false);
                rs_ls_wolong_cb_play_flinch(c, 0);
                rs_ls_wolong_cb_status_effect_add(c, STATUS_SLOW, 2400000, -1, 0.0, -1, true);
                break;
            }
        }
        c = rs_ls_wolong_cb_living_next(c);
    }
}

/// 0x4f6990 ls_wolongcaverns_trap1_fire: spear trap 1 (6 s rearm), 140 within 3 of a $spike1 point.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_trap1_fire() {
    super::count(C_WC_TRAP1_FIRE);
    if !trap_gate(addr_of_mut!(ls_wolongcaverns_trap1_timer), 6000) {
        return;
    }
    seti(addr_of_mut!(ls_wolongcaverns_trap1_fx), rs_ls_wolong_cb_fx_create_world(s!("wc-trap1.vfx"), true));
    rs_ls_wolong_cb_snd_play(geti(addr_of!(ls_wolongcaverns_speartrap_sound)));
    spear_pass(0..3, 9.0, -140.0);
}

/// 0x4f6aa0 ls_wolongcaverns_ptrap_frame: a party character within 2 of $poisontrap.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_ptrap_frame() {
    super::count(C_WC_PTRAP_FRAME);
    let sentinel = rs_ls_wolong_cb_living_sentinel();
    let mut c = rs_ls_wolong_cb_living_next(sentinel);
    while c != sentinel {
        if trap_candidate(c) && within(pos_of(c), ptrap_pos(), 4.0) {
            rs_ls_wolong_ls_wolongcaverns_ptrap_fire();
        }
        c = rs_ls_wolong_cb_living_next(c);
    }
}

/// 0x4f6b20 ls_wolongcaverns_ptrap_fire: the poison mist (2 s rearm): 15 and Curse (0.5, 40 min) within 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_ptrap_fire() {
    super::count(C_WC_PTRAP_FIRE);
    if !trap_gate(addr_of_mut!(ls_wolongcaverns_ptrap_timer), 2000) {
        return;
    }
    seti(addr_of_mut!(ls_wolongcaverns_ptrap_fx), rs_ls_wolong_cb_fx_create_world(s!("wc-ptrap.vfx"), true));
    rs_ls_wolong_cb_snd_play(geti(addr_of!(ls_wolongcaverns_poisonmist_sound)));
    let sentinel = rs_ls_wolong_cb_living_sentinel();
    let mut c = rs_ls_wolong_cb_living_next(sentinel);
    while c != sentinel {
        // the original's three passes over one distance: the first decides (break)
        for _ in 0..3 {
            if within(pos_of(c), ptrap_pos(), 4.0) {
                rs_ls_wolong_cb_add_hp(c, -15.0, -1, 1, false);
                rs_ls_wolong_cb_status_effect_add(c, STATUS_CURSE, 2400000, -1, 0.5, -1, true);
                break;
            }
        }
        c = rs_ls_wolong_cb_living_next(c);
    }
}

/// 0x4f6c30 ls_wolongcaverns_demilich_sequence: Balis the Demilich's maze (MazeEnd / MazeStart).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_demilich_sequence() {
    super::count(C_WC_DEMILICH);
    let step = addr_of_mut!(ls_wolongcaverns_demilich_step);
    let state = addr_of_mut!(ls_wolongcaverns_demilich_state);
    if geti(step) == 0 || !no_game_flag(GF_CONVERSATION) {
        return;
    }
    let timer = addr_of_mut!(rs_ls_wolong_wc_demilich_timer);
    match geti(state) {
        0 => {
            rs_ls_wolong_cb_disable_player_input();
            rs_ls_wolong_cb_timer_invalidate(timer);
            seti(state, 1);
        }
        1 => {
            if !rs_ls_wolong_cb_timer_valid(timer) {
                rs_ls_wolong_cb_timer_set_timeout(timer, 500);
            }
            if rs_ls_wolong_cb_timer_elapsed(timer) {
                rs_ls_wolong_cb_gr_fade_out(1000);
                rs_ls_wolong_cb_timer_invalidate(timer);
                seti(state, 2);
            }
        }
        2 => {
            if rs_ls_wolong_cb_gr_get_fade_level() != 1.0 {
                return;
            }
            if !rs_ls_wolong_cb_timer_valid(timer) {
                rs_ls_wolong_cb_timer_set_timeout(timer, 500);
                if geti(step) == 1 {
                    rs_ls_wolong_cb_set_level_entry_point(3);
                    rs_ls_wolong_cb_npc_set_disabled(s!("Balis the Demilich#1"), true);
                    rs_ls_wolong_cb_npc_set_disabled(s!("Balis the Demilich#2"), false);
                } else if geti(step) == 2 {
                    rs_ls_wolong_cb_set_level_entry_point(2);
                    rs_ls_wolong_cb_npc_set_disabled(s!("Balis the Demilich#2"), true);
                    rs_ls_wolong_cb_npc_set_disabled(s!("Balis the Demilich#1"), false);
                }
                rs_ls_wolong_cb_place_party_at_starts();
                rs_ls_wolong_cb_camera_set_target(rs_ls_wolong_cb_cur_character());
                rs_ls_wolong_cb_camera_snap_to_target(true, true);
            }
            if rs_ls_wolong_cb_timer_elapsed(timer) {
                rs_ls_wolong_cb_enable_player_input();
                rs_ls_wolong_cb_gr_fade_in(1000);
                seti(state, 0);
                seti(step, 0);
            }
        }
        _ => {}
    }
}

/// 0x4f6df0 lsf_wc_nali_used: the Ring of Water's summon; Nali's healing point (Hand-Restoration).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_lsf_wc_nali_used() {
    super::count(C_WC_NALI_USED);
    if !flag(s!("wc_picked_up_ring")) && rs_ls_wolong_cb_party_count_item_by_name(s!("Ring of Water")) != 0 {
        set_flag(s!("wc_picked_up_ring"), true);
        rs_ls_wolong_cb_hud_show_message(xstr(564));
    }
    if flag(s!("got_ring_of_water")) || !rs_ls_wolong_cb_player_near_navpoint(s!("$healpoint"), 4.0) {
        return;
    }
    if !flag(s!("wc_nali_used")) {
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(565), 5.0);
        return;
    }
    if !flag(s!("wc_picked_up_ring")) {
        rs_ls_wolong_cb_party_member_say(s!("Joseph"), xstr(566), 5.0);
        return;
    }
    rs_ls_wolong_cb_eleh_strip_party_gear(false);
    set_flag(s!("got_ring_of_water"), true);
    rs_ls_wolong_cb_play_cutscene(s!("Hand-Restoration"), None);
    rs_ls_wolong_ls_wolongcaverns_update_triggers();
}

/// 0x4f6f10 ls_wolongcaverns_plants_remark.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_plants_remark() {
    super::count(C_WC_PLANTS_REMARK);
    if !flag(s!("wc_near_plants")) && rs_ls_wolong_cb_player_near_navpoint(s!("$nearplants"), 6.0) {
        rs_ls_wolong_cb_party_member_say(s!("Rosalind"), xstr(567), 5.0);
        set_flag(s!("wc_near_plants"), true);
    }
}

/// 0x4f6f80 ls_wolongcaverns_action.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_action(action: *mut dialogue_action) {
    super::count(C_WC_ACTION);
    let name = rs_ls_wolong_cb_action_name(action);
    if ieq(name, s!("MazeEnd")) {
        seti(addr_of_mut!(ls_wolongcaverns_demilich_step), 1);
        return;
    }
    if ieq(name, s!("MazeStart")) {
        seti(addr_of_mut!(ls_wolongcaverns_demilich_step), 2);
        return;
    }
    if ieq(name, s!("LichHostile")) {
        rs_ls_wolong_cb_npc_goto_label(s!("Azha the Archlich"), 1);
    }
}

/// 0x4f6ff0 ls_wolongcaverns_use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_use(name: *const c_char) -> c_char {
    super::count(C_WC_USE);
    let plant = s!("Plant01-");
    if _strnicmp(name, plant, strlen(plant)) == 0 {
        rs_ls_wolong_cb_lobjs_hide_by_prefix(name);
        let cc = rs_ls_wolong_cb_cur_character();
        rs_ls_wolong_cb_get_hit_by_spell_cure(cc, rs_ls_wolong_cb_character_handle(cc));
        set_flag(s!("wc_nali_used"), true);
        return 1;
    }
    if ieq(name, s!("SkeletonSummoner")) {
        rs_ls_wolong_cb_npc_talk(s!("Ngaru's Ghost"));
        return 1;
    }
    if ieq(name, s!("Switch-01")) {
        rs_ls_wolong_cb_door_apply_saved_state(s!("StoreRoomDoor"), true);
    }
    if ieq(name, s!("Switch-02")) {
        rs_ls_wolong_cb_door_apply_saved_state(s!("StoreRoomDoor"), true);
    }
    if ieq(name, s!("Switch-04")) {
        rs_ls_wolong_cb_door_apply_saved_state(s!("Door01"), true);
    }
    if ieq(name, s!("Switch-03")) {
        rs_ls_wolong_ls_wolongcaverns_trap2_fire();
    }
    0
}

/// 0x4f7110 ls_wolongcaverns_trap2_fire: spear trap 2 (6 s), 150 within 4 of a $spike2 point.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_ls_wolongcaverns_trap2_fire() {
    super::count(C_WC_TRAP2_FIRE);
    if !trap_gate(addr_of_mut!(ls_wolongcaverns_trap2_timer), 6000) {
        return;
    }
    seti(addr_of_mut!(ls_wolongcaverns_trap2_fx), rs_ls_wolong_cb_fx_create_world(s!("wc-trap2.vfx"), true));
    rs_ls_wolong_cb_snd_play(geti(addr_of!(ls_wolongcaverns_speartrap_sound)));
    spear_pass(3..6, 16.0, -150.0);
}
