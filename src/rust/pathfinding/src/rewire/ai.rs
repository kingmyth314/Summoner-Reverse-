//! modern/rust_ai.cpp in Rust, for the builds that retire the module (`retired_ai`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use crate::glue::cfmt;

/// `void rs_cb_ai_get_bounding_sphere(Character *c, vector3 *centre, float *radius) { c->instance->get_bounding_sphere(centre, radius); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_get_bounding_sphere(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bounding_sphere(a0: *mut u8, a1: *mut u8, a2: *mut u8) { crate::character_instance::rs_ci_get_bounding_sphere(a0.cast(), a1.cast(), a2.cast()) }
    rs_ci_get_bounding_sphere((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `void rs_cb_ai_hud_knocked_down() { hud_show_message(XSTR("Knocked Down!", 6)); }`: argument 1 = *(&localize_strings + 0x30).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_hud_knocked_down() {
    extern "C" { static mut localize_strings: u8;  }
    #[inline(always)]
    unsafe fn rs_ui_core_hud_show_message(a0: *mut u8) { crate::ui_core::rs_ui_core_hud_show_message(a0.cast_const().cast()) }
    rs_ui_core_hud_show_message(((&raw mut localize_strings).wrapping_offset(0x30)).cast::<*mut u8>().read())
}

/// `void rs_cb_ai_unrotate(vector3 *v, Character *c) { v->unrotate(c->orient); }`: argument 2 = argument 2 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_unrotate(a0: *mut u8, a1: *mut u8) {
    #[inline(always)]
    unsafe fn rs_vq_v3_unrotate(a0: *mut u8, a1: *mut u8) { crate::vecquat::rs_vq_v3_unrotate(a0.cast(), a1.cast_const().cast()) }
    rs_vq_v3_unrotate(a0, a1.wrapping_offset(0x48))
}

/// `void rs_cb_ai_combat_set_target(Character *owner, Character *t) { owner->combat.set_target((int)(intptr_t)owner, t); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_combat_set_target(owner: *mut u8, t: *mut u8) {
    extern "C" { fn rs_combat_set_target(c: *mut u8, unused: i32, t: *mut u8); }
    rs_combat_set_target(owner.wrapping_offset(0x5a8), owner as usize as i32, t)
}

/// `void rs_cb_ai_mp_broadcast_ai_disable(Character *c, int kind, int ms) { mp_broadcast_ai_disable(c, kind, ms); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_mp_broadcast_ai_disable(c: *mut u8, kind: i32, ms: i32) {
    extern "C" { #[link_name = "_Z23mp_broadcast_ai_disableP9Characterii"] fn target(c: *mut u8, kind: i32, ms: i32); }
    target(c, kind, ms)
}

/// `void rs_cb_ai_mp_send_new_path(Character *c) { mp_send_new_path(c); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_mp_send_new_path(c: *mut u8) {
    extern "C" { #[link_name = "_Z16mp_send_new_pathP9Character"] fn target(c: *mut u8); }
    target(c)
}

/// `void rs_cb_ai_mp_send_obj_update(Character *c, int a) { mp_send_obj_update(c, a); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_mp_send_obj_update(c: *mut u8, a: i32) {
    extern "C" { #[link_name = "_Z18mp_send_obj_updateP9Characteri"] fn target(c: *mut u8, a: i32); }
    target(c, a)
}

/// `void rs_cb_ai_mp_send_swi_2dir() { mp_send_swi_2dir(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_mp_send_swi_2dir() {
    extern "C" { #[link_name = "_Z16mp_send_swi_2dirv"] fn target(); }
    target()
}

/// `void rs_cb_ai_mp_send_swi_hide(Character *c) { mp_send_swi_hide(c); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_mp_send_swi_hide(c: *mut u8) {
    extern "C" { #[link_name = "_Z16mp_send_swi_hideP9Character"] fn target(c: *mut u8); }
    target(c)
}

/// `void rs_cb_ai_mp_send_swi_ndir() { mp_send_swi_ndir(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_mp_send_swi_ndir() {
    extern "C" { #[link_name = "_Z16mp_send_swi_ndirv"] fn target(); }
    target()
}

/// `int rs_cb_ai_play_move_emerge(Character *c, move_info *m) { return c->play_move((int)(intptr_t)m, 1.0f, 0, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_play_move_emerge(c: *mut u8, m: *mut u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_char_motion_play_move(c: *mut u8, m: i32, speed: f32, keep: bool, clear: bool, held: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(c.cast(), m, speed, keep, clear, held) }
    rs_char_motion_play_move(c, m as usize as i32, 1.0, false, false, false)
}

/// `void rs_cb_ai_print_class_die(bool dies) { if (dies) printf("AI_CLASS : DIE\n"); else printf("AI_CLASS : OF_SHOULD_BE_DEAD\n"); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_print_class_die(dies: bool) {
    cfmt::puts(if dies { c"AI_CLASS : DIE".as_ptr() } else { c"AI_CLASS : OF_SHOULD_BE_DEAD".as_ptr() });
}

/// `void rs_cb_ai_sound_play_3d_at(int sound, const vector3 *pos) { sound_play_3d_at(sound, pos); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ai_sound_play_3d_at(a0: i32, a1: *mut u8) {
    extern "C" { fn rs_game_sound_sound_play_3d_at(a0: i32, a1: *mut u8) -> i32; }
    rs_game_sound_sound_play_3d_at(a0, a1);
}
