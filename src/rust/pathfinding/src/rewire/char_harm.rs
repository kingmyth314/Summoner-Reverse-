//! The callbacks of modern/rust_char_harm.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_char_harm`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt::{printf};

/// `void char_harm_w_hot_buttons_clear_member(int member) W(hot_buttons_clear_member, savegame_state.hot_buttons_clear_member(member), member)`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_hot_buttons_clear_member(a0: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_hot_buttons_clear_member(a0: *mut u8, a1: i32); }
    rs_ls_core_hot_buttons_clear_member(&raw mut savegame_state, a0)
}

/// `bool char_harm_w_move_playing(Character *c, int anim) W(move_playing, c->move_playing(anim, NULL), c, anim)`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_move_playing(a0: *mut u8, a1: i32) -> u8 {
    #[inline(always)]
    unsafe fn rs_char_motion_move_playing(a0: *mut u8, a1: i32, a2: *mut u8) -> bool { crate::char_motion::rs_char_motion_move_playing(a0.cast(), a1, a2.cast()) }
    rs_char_motion_move_playing(a0, a1, core::ptr::null_mut()) as u8
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_char_harm.cpp is empty under
// `retired_char_harm`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `int char_harm_p_base_num_frames(vfx_base *b) { return b->num_frames; }`
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_base_num_frames(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x12) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `int char_harm_p_ghost_stage() { return ghost_stage; }`
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_ghost_stage() -> i32 {
    extern "C" { static mut ghost: u8; }
    ((((&raw const ghost as i64)) as *const u32).read() as i64) as i32
}

/// `int char_harm_p_num_lobjs() { return num_lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_num_lobjs() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x38) as *const u32).read() as i64) as i32
}

/// `int char_harm_p_num_players() { return mp_netgame_num_players; }`
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_num_players() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x3c) as *const u32).read() as i64) as i32
}

/// `int char_harm_p_pyrul_missile_bone() { return pyrul_missile_bone; }`
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_pyrul_missile_bone() -> i32 {
    extern "C" { static mut pyrul: u8; }
    ((((&raw const pyrul as i64) + 0xc) as *const u32).read() as i64) as i32
}

/// `unsigned int char_harm_p_vfx_id_bits(vfx_instance *v) { return v->id_bits; }`
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_vfx_id_bits(a0: *mut u8) -> i32 {
    ((((a0 as i64)) as *const u32).read() as i64) as i32
}

/// `effect_object *char_harm_w_fx_active_list() W0(fx_active_list, &fx_active_list)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_fx_active_list() -> *mut u8 {
    extern "C" { static mut fx_active_list: u8; }
    (&raw const fx_active_list as i64) as *mut u8
}

/// `bool char_harm_p_skill_is_summon(int skill) { return skill_is_summon(skill); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_skill_is_summon(a0: i32) -> u8 {
    extern "C" { fn rs_characterinfo_skill_is_summon(a0: i32) -> bool; }
    rs_characterinfo_skill_is_summon(a0) as u8
}

/// `bool char_harm_p_skill_unlocked(Player *p, int skill) { return p->skill_unlocked(skill); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_skill_unlocked(a0: *mut u8, a1: i32) -> u8 {
    extern "C" { fn rs_player_skill_unlocked(a0: *mut u8, a1: i32) -> bool; }
    rs_player_skill_unlocked(a0, a1) as u8
}

/// `bool char_harm_p_timer_elapsed(GameTimer *t) { return t->elapsed(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_harm_p_timer_elapsed(a0: *mut u8) -> u8 {
    #[inline(always)]
    unsafe fn rs_mem_time_gt_elapsed(a0: *mut u8) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(a0.cast_const().cast()) }
    rs_mem_time_gt_elapsed(a0) as u8
}

/// `void char_harm_w_add_xp(Character *c, int xp, bool quiet, bool net) W(add_xp, c->add_xp(xp, quiet, net), c, xp, quiet, net)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_add_xp(c: *mut u8, xp: i32, quiet: u8, from_net: u8) {
    #[inline(always)]
    unsafe fn rs_char_records_add_xp(c: *mut u8, xp: i32, quiet: bool, from_net: bool) { crate::char_records::game::rs_char_records_add_xp(c.cast(), xp, quiet, from_net) }
    rs_char_records_add_xp(c, xp, quiet != 0, from_net != 0)
}

/// `bool char_harm_w_ai_is_mode(ai_state *a, int m, int sub) W(ai_is_mode, a->is_mode(m, sub), a, m, sub)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_ai_is_mode(a: *mut u8, mode: i32, sub: i32) -> u8 {
    extern "C" { fn rs_ai_is_mode(a: *mut u8, mode: i32, sub: i32) -> bool; }
    rs_ai_is_mode(a, mode, sub) as u8
}

/// `item_info *char_harm_w_character_unequip_slot(Character *c, int slot, bool update)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_character_unequip_slot(c: *mut u8, slot: i32, update_model: u8) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_character_unequip_slot(c: *mut u8, slot: i32, update_model: bool) -> *mut u8 { crate::party_inventory::rs_character_unequip_slot(c, slot, update_model).cast() }
    rs_character_unequip_slot(c, slot, update_model != 0)
}

/// `void char_harm_w_combat_mode_set(bool on) W(combat_mode_set, combat_mode_set(on), on)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_combat_mode_set(on: u8) {
    extern "C" { fn rs_gameplay_combat_mode_set(on: bool); }
    rs_gameplay_combat_mode_set(on != 0)
}

/// `int char_harm_w_fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_fx_add_effect(e: *const u8, pos: *const u8, orient: *const u8, flag: u8) -> i32 {
    extern "C" { fn rs_fx_fx_add_effect(effect: *const u8, pos: *const u8, orient: *const u8, flag: bool) -> i32; }
    rs_fx_fx_add_effect(e, pos, orient, flag != 0)
}

/// `int char_harm_w_fx_attach_to_character(const char *effect, int h, int tag, int source, bool a, bool b)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_fx_attach_to_character(e: *const u8, h: i32, tag: i32, source: i32, a: u8, b: u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_fx_fx_attach_to_character(effect: *const u8, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32 { crate::fx::rs_fx_fx_attach_to_character(effect.cast(), h, tag, source, a, b) }
    rs_fx_fx_attach_to_character(e, h, tag, source, a != 0, b != 0)
}

/// `bool char_harm_w_fx_is_finished(int fx, float *progress) W(fx_is_finished, fx_is_finished(fx, progress), fx)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_fx_is_finished(fx: i32, progress: *mut f32) -> u8 {
    extern "C" { fn rs_fx_fx_is_finished(fx: i32, progress: *mut f32) -> bool; }
    rs_fx_fx_is_finished(fx, progress) as u8
}

/// `bool char_harm_w_fx_remove_missiles_from(int h) W(fx_remove_missiles_from, fx_remove_missiles_from(h), h)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_fx_remove_missiles_from(h: i32) -> u8 {
    extern "C" { fn rs_fx_fx_remove_missiles_from(h: i32) -> bool; }
    rs_fx_fx_remove_missiles_from(h) as u8
}

/// `void char_harm_w_inst_process(character_instance *ci, float ft, bool culled, int lod)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_inst_process(ci: *mut u8, ft: f32, culled: u8, lod: i32) {
    #[inline(always)]
    unsafe fn rs_ci_process(ci: *mut u8, ft: f32, culled: bool, lod: i32) { crate::character_instance::rs_ci_process(ci.cast(), ft, culled, lod) }
    rs_ci_process(ci, ft, culled != 0, lod)
}

/// `bool char_harm_w_move_has_trigger(Character *c, int t) W(move_has_trigger, c->move_has_trigger(t), c, t)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_move_has_trigger(c: *mut u8, t: i32) -> u8 {
    extern "C" { fn rs_char_motion_move_has_trigger(c: *mut u8, t: i32) -> bool; }
    rs_char_motion_move_has_trigger(c, t) as u8
}

/// `void char_harm_w_party_remove_player(Player *p, bool del) W(party_remove_player, party_remove_player(p, del), p, del)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_party_remove_player(p: *mut u8, delete_obj: u8) {
    extern "C" { fn rs_party_remove_player(p: *mut u8, delete_obj: bool); }
    rs_party_remove_player(p, delete_obj != 0)
}

/// `int char_harm_w_play_move(Character *c, int m, float speed, bool keep, bool clear, bool held)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_play_move(c: *mut u8, m: i32, speed: f32, keep: u8, clear: u8, held: u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_char_motion_play_move(c: *mut u8, m: i32, speed: f32, keep: bool, clear: bool, held: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(c.cast(), m, speed, keep, clear, held) }
    rs_char_motion_play_move(c, m, speed, keep != 0, clear != 0, held != 0)
}

/// `bool char_harm_w_serpent_part_on_hit(Character *c) W(serpent_part_on_hit, serpent_part_on_hit(c), c)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_serpent_part_on_hit(c: *mut u8) -> u8 {
    extern "C" { fn rs_serpent_part_on_hit(c: *mut u8) -> bool; }
    rs_serpent_part_on_hit(c) as u8
}

/// `void char_harm_w_set_speed_scale(Character *c, float s, bool now) W(set_speed_scale, c->set_speed_scale(s, now), c, s, now)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_set_speed_scale(c: *mut u8, speed: f32, now: u8) {
    #[inline(always)]
    unsafe fn rs_char_motion_set_speed_scale(c: *mut u8, speed: f32, now: bool) { crate::char_motion::rs_char_motion_set_speed_scale(c.cast(), speed, now) }
    rs_char_motion_set_speed_scale(c, speed, now != 0)
}

/// `void char_harm_w_inst_set_b4(character_instance *ci, ubyte v) W(inst_set_b4, (void)(ci->_unkb4 = v), ci, v)`
/// _unkb4 is the instance's +0xcc in 64 bits.
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_inst_set_b4(ci: *mut u8, v: u8) { ci.add(0xcc).write(v) }

/// `void char_harm_w_mp_broadcast_ap(Character *c, short ap) W(mp_broadcast_ap, mp_broadcast_ap(c, ap), c, ap)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_mp_broadcast_ap(c: *mut u8, ap: i16) {
    extern "C" { fn _Z15mp_broadcast_apP9Characters(c: *mut core::ffi::c_void, ap: i16); }
    _Z15mp_broadcast_apP9Characters(c.cast(), ap)
}

/// `void char_harm_w_mp_broadcast_hp(Character *c, int source) W(mp_broadcast_hp, mp_broadcast_hp(c, source), c, source)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_mp_broadcast_hp(c: *mut u8, source: i32) {
    extern "C" { fn _Z15mp_broadcast_hpP9Characteri(c: *mut core::ffi::c_void, source: i32); }
    _Z15mp_broadcast_hpP9Characteri(c.cast(), source)
}

/// `void char_harm_w_mp_broadcast_status_add(Character *c, int status, int ms, int spell, float value, int source)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_mp_broadcast_status_add(c: *mut u8, status: i32, ms: i32, spell: i32, value: f32, source: i32) {
    extern "C" { fn _Z23mp_broadcast_status_addP9Characteriiifi(c: *mut core::ffi::c_void, status: i32, ms: i32, spell: i32, value: f32, source: i32); }
    _Z23mp_broadcast_status_addP9Characteriiifi(c.cast(), status, ms, spell, value, source)
}

/// `void char_harm_w_mp_broadcast_status_cure(Character *c, int status, bool restore_fx)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_mp_broadcast_status_cure(c: *mut u8, status: i32, restore_fx: u8) {
    extern "C" { fn _Z24mp_broadcast_status_cureP9Characterib(c: *mut core::ffi::c_void, status: i32, restore_fx: bool); }
    _Z24mp_broadcast_status_cureP9Characterib(c.cast(), status, restore_fx != 0)
}

/// `void char_harm_w_mp_summon_claim_release() W0(mp_summon_claim_release, mp_summon_claim_release())`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_mp_summon_claim_release() {
    extern "C" { fn _Z23mp_summon_claim_releasev(); }
    _Z23mp_summon_claim_releasev()
}

/// `void char_harm_w_print(const char *text) W(print, (void)printf("%s", text), text)`
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_print(text: *const c_char) {
    printf!(c"%s".as_ptr(), text);
}
