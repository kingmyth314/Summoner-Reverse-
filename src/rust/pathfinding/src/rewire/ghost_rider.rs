//! modern/rust_ghost_rider.cpp in Rust, for the builds that retire the module (`retired_ghost_rider`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.

/// `void rs_cb_gr_bone_world_transform(Character *c, int bone, matrix *inst_orient, vector3 *inst_pos, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, inst_orient, inst`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(a0: *mut u8, a1: i32, a2: *mut u8, a3: *mut u8, a4: *mut u8, a5: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(a0.cast(), a1, a2.cast(), a3.cast(), a4.cast(), a5.cast()) }
    rs_ci_get_bone_world_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3, a4, a5)
}

/// `void rs_cb_gr_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `void rs_cb_gr_clear_state_anims(Character *c) { c->instance->clear_state_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_clear_state_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(a0.cast()) }
    rs_ci_clear_state_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `int rs_cb_gr_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `void rs_cb_gr_get_set_time(Character *c, float *t, bool set) { c->instance->get_set_time(t, set); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { fn rs_ci_get_set_time(a0: *mut u8, a1: *mut u8, a2: bool); }
    rs_ci_get_set_time((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `bool rs_cb_gr_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `layer_lobj_list *rs_cb_gr_layer_ground(int layer) { return level_layer_ground[layer]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_layer_ground(a0: i32) -> *mut u8 {
    extern "C" { static mut level_layer_ground: u8; }
    ((((&raw const level_layer_ground as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `int rs_cb_gr_layer_list_count(layer_lobj_list *list) { return list->count; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_layer_list_count(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x8) as *const u16).read() as i64) as i32
}

/// `int rs_cb_gr_layer_list_index(layer_lobj_list *list, int i) { return list->indices[i]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_layer_list_index(a0: *mut u8, a1: i32) -> i32 {
    (((((((a0 as i64) + 0x10) as *const i64).read()) + ((a1 as u32 as i64) as i32 as i64) * 4) as *const u32).read() as i64) as i32
}

/// `const char *rs_cb_gr_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `int rs_cb_gr_lobj_layer_n(int i, int n) { return lobjs[i].get_layer_n(n); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_lobj_layer_n(i: i32, n: i32) -> i32 {
    extern "C" { static mut level_s3d: u8; fn rs_goals_doors_get_layer_n(l: *mut u8, n: i32) -> i32; }
    // lobjs = level_s3d + 0x40; sizeof(lobj) = 0x90
    let lobjs = (&raw mut level_s3d).wrapping_offset(0x40).cast::<*mut u8>().read();
    rs_goals_doors_get_layer_n(lobjs.wrapping_offset(i as isize * 0x90), n)
}

/// `int rs_cb_gr_num_lobjs() { return num_lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_num_lobjs() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x38) as *const u32).read() as i64) as i32
}

/// `bool rs_cb_gr_resolve_hit_vs(Character *c, Character *t) { return living_combat_resolve_hit_vs(&c->combat, &t->combat); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_resolve_hit_vs(c: *mut u8, t: *mut u8) -> bool {
    extern "C" { fn rs_combat_resolve_hit_vs(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_resolve_hit_vs(c.wrapping_offset(0x5a8), t.wrapping_offset(0x5a8))
}

/// `bool rs_cb_gr_test_defense(Character *c, Character *t) { return living_combat_test_defense(&c->combat, &t->combat); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gr_test_defense(c: *mut u8, t: *mut u8) -> bool {
    extern "C" { fn rs_combat_test_defense(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_test_defense(c.wrapping_offset(0x5a8), t.wrapping_offset(0x5a8))
}
