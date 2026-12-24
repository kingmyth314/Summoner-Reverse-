//! The callbacks of modern/rust_scene_effects.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_scene_effects`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int scene_effects_cb_bm_load(const char *name) { return bm_load(name, -1, -1); }`: argument 2 = 4294967295; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_bm_load(a0: *mut u8) -> i32 {
    extern "C" { fn rs_bitmaps_load(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_bitmaps_load(a0, -1, -1)
}

/// `bool scene_effects_cb_char_mode6(Character *c) { return c->ai.is_mode(6, -1); }`: argument 1 = argument 1 + 0x348; argument 2 = 6; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_char_mode6(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), 6, -1)
}

/// `unsigned scene_effects_cb_file_uint(File *f) { return f->read_uint(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_file_uint(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_uint(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_uint(a0, 0, 0)
}

/// `void scene_effects_cb_print(const char *text) { print_to_console(text, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_print(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void scene_effects_cb_root_bone(Character *c, vector3 *pos, matrix *orient) { c->instance->get_bone_transform(pos, orient, c->instance->character->mesh->skin->root_bone); }`: argument 1 = *(argument 1 + 0x328); argument 4 = *(*(*(*(*(argument 1 + 0x328) + 0x40) + 0x378) + 0x8) + 0x14).
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_root_bone(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, (((((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read().wrapping_offset(0x378)).cast::<*mut u8>().read().wrapping_offset(0x8)).cast::<*mut u8>().read().wrapping_offset(0x14)).cast::<i32>().read())
}
