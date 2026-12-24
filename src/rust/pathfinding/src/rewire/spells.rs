//! The callbacks of modern/rust_spells.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_spells`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_spells_cb_ai_class_die(Character *c) { c->ai.class_die(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_ai_class_die(a0: *mut u8) {
    extern "C" { fn rs_ai_class_die(a0: *mut u8); }
    rs_ai_class_die(a0.wrapping_offset(0x348))
}

/// `void rs_spells_cb_camera_sequence(vector3 *pos, matrix *m) { game_camera.set_sequence_transform(pos, m); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_camera_sequence(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_sequence_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8); }
    rs_camera_set_sequence_transform(&raw mut game_camera, a0, a1)
}

/// `void rs_spells_cb_get_bone_transform(Character *c, vector3 *pos, matrix *orient, int bone) { c->instance->get_bone_transform(pos, orient, bone); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `const char *rs_spells_cb_pool_add(const char *s) { return spell_string_pool.Add(s); }`: argument 1 = &spell_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_pool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut spell_string_pool: u8; fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add(&raw mut spell_string_pool, a0)
}

/// `void rs_spells_cb_pool_release() { spell_string_pool.Release(); }`: argument 1 = &spell_string_pool.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_pool_release() {
    extern "C" { static mut spell_string_pool: u8; fn rs_files_sp_release(a0: *mut u8); }
    rs_files_sp_release(&raw mut spell_string_pool)
}

/// `int rs_spells_cb_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_savegame_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `void rs_spells_cb_sound_ref_load(sound_ref *r) { sound_ref_load(r, false); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_sound_ref_load(a0: *mut u8) {
    extern "C" { fn rs_game_sound_sound_ref_load(a0: *mut u8, a1: bool); }
    rs_game_sound_sound_ref_load(a0, false)
}

/// `item_info *rs_spells_cb_unequip_slot(Character *c, int slot) { return character_unequip_slot(c, slot, true); }`: argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_unequip_slot(a0: *mut u8, a1: i32) -> *mut u8 {
    extern "C" { fn rs_character_unequip_slot(a0: *mut u8, a1: i32, a2: bool) -> *mut u8; }
    rs_character_unequip_slot(a0, a1, true)
}

/// `int rs_spells_cb_vfx_find_tag(effect_object *fx, const char *name) { return fx->instance->find_tag(name); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_find_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_vfx_find_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_vfx_find_tag((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read(), a1)
}

/// `void rs_spells_cb_vfx_get_node_transform(effect_object *fx, vector3 *pos, matrix *orient, int node) { fx->instance->get_node_transform(pos, orient, node); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_get_node_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_vfx_get_node_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_vfx_get_node_transform((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `void rs_spells_cb_vfx_get_tag_transform(effect_object *fx, int tag) { fx->instance->get_tag_transform(tag, 1, 1); }`: argument 1 = *(argument 1 + 0xb8); argument 3 = 1; argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_get_tag_transform(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_vfx_get_tag_transform(a0: *mut u8, a1: i32, a2: bool, a3: bool); }
    rs_vfx_get_tag_transform((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read(), a1, true, true)
}
