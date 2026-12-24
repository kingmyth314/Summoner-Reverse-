//! The callbacks of modern/rust_characterinfo.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_characterinfo`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `const char *rs_characterinfo_cb_pool_add_unique(const char *s) { return charinfo_string_pool.AddUnique(s); }`: argument 1 = &charinfo_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_pool_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut charinfo_string_pool: u8; fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique(&raw mut charinfo_string_pool, a0)
}

/// `const char *rs_characterinfo_cb_pool_add_unique_quoted(TextFile *tf) { return charinfo_string_pool.AddUniqueQuoted(tf); }`: argument 1 = &charinfo_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_pool_add_unique_quoted(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut charinfo_string_pool: u8; fn rs_files_sp_add_unique_quoted(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique_quoted(&raw mut charinfo_string_pool, a0)
}

/// `void rs_characterinfo_cb_print_to_console(const char *text) { print_to_console(text, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_print_to_console(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void rs_characterinfo_cb_reset_anims(Character *c) { c->instance->reset_anims(true); }`: argument 1 = *(argument 1 + 0x328); argument 2 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_reset_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_reset_anims(a0: *mut u8, a1: bool); }
    rs_ci_reset_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), true)
}

/// `void rs_characterinfo_cb_rewind_anim(Character *c, int anim) { c->instance->rewind_anim(anim); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_rewind_anim(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_ci_rewind_anim(a0: *mut u8, a1: i32); }
    rs_ci_rewind_anim((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1)
}

/// `int rs_characterinfo_cb_savegame_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_savegame_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int rs_characterinfo_cb_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_savegame_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `void rs_characterinfo_cb_savegame_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_savegame_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_characterinfo_cb_snd_load(int handle) { snd_load(handle, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_snd_load(a0: i32) {
    extern "C" { fn _Z8snd_loadib(a0: i32, a1: bool) -> i32; }
    _Z8snd_loadib(a0, false);
}

/// `void rs_characterinfo_cb_sound_ref_load(sound_ref *r) { sound_ref_load(r, false); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_sound_ref_load(a0: *mut u8) {
    extern "C" { fn rs_game_sound_sound_ref_load(a0: *mut u8, a1: bool); }
    rs_game_sound_sound_ref_load(a0, false)
}

/// `int rs_characterinfo_cb_tf_open(TextFile *tf, const char *name) { return tf->Open(name, PATH_ANY); }`: argument 3 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_tf_open(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_file_objects_TextFile_Open(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_file_objects_TextFile_Open(a0, a1, 9999999)
}

/// `void rs_characterinfo_cb_vfx_preload(const char *name) { vfx_preload(name, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_vfx_preload(a0: *mut u8) {
    extern "C" { fn rs_effect_mem_vfx_preload(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_effect_mem_vfx_preload(a0, core::ptr::null_mut());
}
