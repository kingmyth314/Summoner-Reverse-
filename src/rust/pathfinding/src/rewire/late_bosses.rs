//! modern/rust_late_bosses.cpp in Rust, for the builds that retire the module (`retired_late_bosses`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ptr::null_mut;

/// `void rs_late_bosses_cb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_ori`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(a0.cast(), a1, a2.cast(), a3.cast(), a4.cast(), a5.cast()) }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `void rs_late_bosses_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `int rs_late_bosses_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `bool rs_late_bosses_cb_fx_is_finished(int fx) { return fx_is_finished(fx, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_fx_is_finished(a0: i32) -> bool {
    extern "C" { fn rs_fx_fx_is_finished(a0: i32, a1: *mut u8) -> bool; }
    rs_fx_fx_is_finished(a0, core::ptr::null_mut())
}

/// `bool rs_late_bosses_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `void rs_late_bosses_cb_combat_play_flinch(Character *c, int variant) { c->combat.play_flinch(variant); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_combat_play_flinch(c: *mut u8, n: i32) {
    extern "C" { fn rs_combat_play_flinch(c: *mut u8, n: i32); }
    rs_combat_play_flinch(c.wrapping_offset(0x5a8), n)
}

/// `bool rs_late_bosses_cb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_resolve_hit_vs(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_resolve_hit_vs(a, b)
}

/// `void rs_late_bosses_cb_combat_set_owner(Character *c, Character *o) { c->combat.set_owner(o); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_combat_set_owner(c: *mut u8, o: *mut u8) {
    extern "C" { fn rs_combat_set_owner(c: *mut u8, o: *mut u8); }
    rs_combat_set_owner(c.wrapping_offset(0x5a8), o)
}

/// `bool rs_late_bosses_cb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_test_defense(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_test_defense(a, b)
}

/// `bool rs_late_bosses_cb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_combat_update(c: *mut u8, m: i32) -> bool {
    extern "C" { fn rs_combat_update(c: *mut u8, m: i32) -> bool; }
    rs_combat_update(c.wrapping_offset(0x5a8), m)
}

/// `bool rs_late_bosses_cb_mp_is_client() { return MP_IS_CLIENT(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_mp_is_client() -> bool {
    super::world::mp_is_client()
}

/// `bool rs_late_bosses_cb_mp_is_host() { return MP_IS_HOST(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_mp_is_host() -> bool {
    super::world::mp_is_host()
}

/// `void rs_late_bosses_cb_mp_send_obj_update(Character *c, int a) { mp_send_obj_update(c, a); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_mp_send_obj_update(c: *mut u8, a: i32) {
    extern "C" { #[link_name = "_Z18mp_send_obj_updateP9Characteri"] fn target(c: *mut u8, a: i32); }
    target(c, a)
}

/// `void rs_late_bosses_cb_mp_send_swi_boss(Character *c, int mode, int sub) { mp_send_swi_boss(c, mode, sub); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_mp_send_swi_boss(c: *mut u8, mode: i32, sub: i32) {
    extern "C" { #[link_name = "_Z16mp_send_swi_bossP9Characterii"] fn target(c: *mut u8, mode: i32, sub: i32); }
    target(c, mode, sub)
}

/// `void rs_late_bosses_cb_spell_cast_execute(Character *caster, int spell, int target) { spell_cast_execute(caster, spell, target, NULL, -1, 0, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_late_bosses_cb_spell_cast_execute(caster: *mut u8, spell: i32, target: i32) {
    #[inline(always)]
    unsafe fn rs_object_life_spell_cast_execute(caster: *mut u8, spell: i32, target: i32, p: *mut u8, layer: i32, a: i32, source_type: i32, b: i32) { crate::object_life::rs_object_life_spell_cast_execute(caster, spell, target, p.cast(), layer, a, source_type, b) }
    rs_object_life_spell_cast_execute(caster, spell, target, null_mut(), -1, 0, 0, 0)
}
