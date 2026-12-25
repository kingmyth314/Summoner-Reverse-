//! modern/rust_phoenix.cpp in Rust, for the builds that retire the module (`retired_phoenix`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ptr::null_mut;

/// `void rs_cb_px_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_orient, inst`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(a0.cast(), a1, a2.cast(), a3.cast(), a4.cast(), a5.cast()) }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `void rs_cb_px_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `void rs_cb_px_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_clear_state_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(a0.cast()) }
    rs_ci_clear_state_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `int rs_cb_px_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `bool rs_cb_px_fx_is_finished(int fx) { return fx_is_finished(fx, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_fx_is_finished(a0: i32) -> bool {
    extern "C" { fn rs_fx_fx_is_finished(a0: i32, a1: *mut u8) -> bool; }
    rs_fx_fx_is_finished(a0, core::ptr::null_mut())
}

/// `void rs_cb_px_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { fn rs_ci_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool); }
    rs_ci_get_set_time((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `bool rs_cb_px_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `void rs_cb_px_get_hit_by_spell(Character *c, int spell, int source) { c->get_hit_by_spell(spell, source, NULL, NULL, 0, NULL, 0.0f, false); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_get_hit_by_spell(c: *mut u8, spell: i32, source: i32) {
    #[inline(always)]
    unsafe fn rs_char_harm_get_hit_by_spell(c: *mut u8, spell: i32, source: i32, pos: *mut u8, orient: *mut u8, source_type: i32, item: *mut u8, power: f32, preloaded: i32) { crate::char_harm::spell_hit::rs_char_harm_get_hit_by_spell(c.cast(), spell, source, pos.cast(), orient.cast(), source_type, item.cast(), power, preloaded) }
    rs_char_harm_get_hit_by_spell(c, spell, source, null_mut(), null_mut(), 0, null_mut(), 0.0, 0)
}

/// `const char *rs_cb_px_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `int rs_cb_px_spell_fire_missile(int spell, int missile, Character *caster, Character *target) { return spell_fire_missile(spell, missile, caster, target, NULL, NULL); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_px_spell_fire_missile(spell: i32, missile: i32, caster: *mut u8, target: *mut u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_spells_spell_fire_missile(spell: i32, missile: i32, caster: *mut u8, target: *mut u8, start: *mut u8, orient: *mut u8) -> i32 { crate::spells::rs_spells_spell_fire_missile(spell, missile, caster, target, start.cast_const().cast(), orient.cast_const().cast()) }
    rs_spells_spell_fire_missile(spell, missile, caster, target, null_mut(), null_mut())
}
