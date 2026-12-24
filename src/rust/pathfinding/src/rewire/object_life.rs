//! The callbacks of modern/rust_object_life.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_object_life`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void object_life_cb_ai_begin_emerge(Character *c) { c->ai.begin_emerge(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ai_begin_emerge(a0: *mut u8) {
    extern "C" { fn rs_ai_begin_emerge(a0: *mut u8); }
    rs_ai_begin_emerge(a0.wrapping_offset(0x348))
}

/// `bool object_life_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void object_life_cb_ai_summon_emerge_update(Character *c) { c->ai.summon_emerge_update(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ai_summon_emerge_update(a0: *mut u8) {
    extern "C" { fn rs_am_summon_emerge_update(a0: *mut u8); }
    rs_am_summon_emerge_update(a0.wrapping_offset(0x348))
}

/// `char *object_life_cb_ca_pool_add_unique(const char *name) { return (char *)ca_string_pool.AddUnique(name); }`: argument 1 = &ca_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ca_pool_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut ca_string_pool: u8; fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique(&raw mut ca_string_pool, a0)
}

/// `void object_life_cb_get_bone_transform(Character *c, vector3 *pos, matrix *orient, int bone) { c->instance->get_bone_transform(pos, orient, bone); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `void object_life_cb_load_party_anims(char_info *info, int weapon_class) { characterinfo_load_party_anims(info, weapon_class, true, true); }`: argument 3 = 1; argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_load_party_anims(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_characterinfo_characterinfo_load_party_anims(a0: *mut u8, a1: i32, a2: bool, a3: i32); }
    rs_characterinfo_characterinfo_load_party_anims(a0, a1, true, 1)
}

/// `void object_life_cb_script_anim_pool_reset() { charinfo_script_anim_pool.Reset(); }`: argument 1 = &charinfo_script_anim_pool.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_script_anim_pool_reset() {
    extern "C" { static mut charinfo_script_anim_pool: u8; fn rs_files_sp_reset(a0: *mut u8); }
    rs_files_sp_reset(&raw mut charinfo_script_anim_pool)
}
