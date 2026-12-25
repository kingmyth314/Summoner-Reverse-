//! modern/rust_pyrul_machival.cpp in Rust, for the builds that retire the module (`retired_pyrul_machival`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.

/// `void pyrul_machival_cb_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_ori`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(a0.cast(), a1, a2.cast(), a3.cast(), a4.cast(), a5.cast()) }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `int pyrul_machival_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `bool pyrul_machival_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `bool pyrul_machival_cb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_resolve_hit_vs(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_resolve_hit_vs(a, b)
}

/// `bool pyrul_machival_cb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_test_defense(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_test_defense(a, b)
}

/// `bool pyrul_machival_cb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_combat_update(c: *mut u8, m: i32) -> bool {
    extern "C" { fn rs_combat_update(c: *mut u8, m: i32) -> bool; }
    rs_combat_update(c.wrapping_offset(0x5a8), m)
}

/// `bool pyrul_machival_cb_mp_is_client() { return MP_IS_CLIENT(); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_mp_is_client() -> bool {
    super::world::mp_is_client()
}

/// `bool pyrul_machival_cb_mp_is_host() { return MP_IS_HOST(); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_mp_is_host() -> bool {
    super::world::mp_is_host()
}

/// `void pyrul_machival_cb_mp_send_swi_boss(Character *boss, int mode, int submode) { mp_send_swi_boss(boss, mode, submode); }`
#[no_mangle]
pub unsafe extern "C" fn pyrul_machival_cb_mp_send_swi_boss(c: *mut u8, mode: i32, sub: i32) {
    extern "C" { #[link_name = "_Z16mp_send_swi_bossP9Characterii"] fn target(c: *mut u8, mode: i32, sub: i32); }
    target(c, mode, sub)
}
