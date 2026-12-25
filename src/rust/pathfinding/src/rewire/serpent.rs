//! modern/rust_serpent.cpp in Rust, for the builds that retire the module (`retired_serpent`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.

/// `void rs_cb_sp_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_orient, inst`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(a0.cast(), a1, a2.cast(), a3.cast(), a4.cast(), a5.cast()) }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `void rs_cb_sp_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `void rs_cb_sp_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_clear_state_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(a0.cast()) }
    rs_ci_clear_state_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `int rs_cb_sp_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `float rs_cb_sp_get_anim_length(Character *c, int anim) { return c->instance->get_anim_length(anim); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_get_anim_length(a0: *mut u8, a1: i32) -> f32 {
    extern "C" { fn rs_ci_get_anim_length(a0: *mut u8, a1: i32) -> f32; }
    rs_ci_get_anim_length((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1)
}

/// `void rs_cb_sp_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { fn rs_ci_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool); }
    rs_ci_get_set_time((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `bool rs_cb_sp_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `void rs_cb_sp_combat_set_special_skill(Character *c, int skill) { c->combat.set_special_skill_species89(skill); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_combat_set_special_skill(c: *mut u8, n: i32) {
    extern "C" { fn rs_combat_set_special_skill(c: *mut u8, n: i32); }
    rs_combat_set_special_skill(c.wrapping_offset(0x5a8), n)
}

/// `const char *rs_cb_sp_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `bool rs_cb_sp_resolve_hit_vs(living_combat *c, living_combat *opp) { return living_combat_resolve_hit_vs(c, opp); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_resolve_hit_vs(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_resolve_hit_vs(a, b)
}

/// `bool rs_cb_sp_test_defense(living_combat *c, living_combat *opp) { return living_combat_test_defense(c, opp); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_sp_test_defense(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_test_defense(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_test_defense(a, b)
}
