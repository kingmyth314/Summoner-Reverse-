//! The callbacks of modern/rust_tables_levels.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_tables_levels`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int tables_levels_cb_sg_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int tables_levels_cb_sg_level_item_add(const char *name) { return savegame_state.level_item_add(name); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_level_item_add(a0: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8;  }
    #[inline(always)]
    unsafe fn rs_ls_core_level_item_add(a0: *mut u8, a1: *mut u8) -> i32 { crate::ls_core::rs_ls_core_level_item_add(a0.cast(), a1.cast_const()) }
    rs_ls_core_level_item_add(&raw mut savegame_state, a0)
}

/// `int tables_levels_cb_sg_level_item_has(const char *name) { return savegame_state.level_item_has(name); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_level_item_has(a0: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_level_item_has(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_ls_core_level_item_has(&raw mut savegame_state, a0)
}

/// `void tables_levels_cb_sg_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `door_info *tables_levels_cb_doors() { return doors; }`
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_doors() -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0xb0) as *const i64).read()) as *mut u8
}

/// `bool tables_levels_cb_fixed_build() { #ifdef FIXED_BUILD return true; #else return false; #endif }`
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_fixed_build() -> bool {
    1 as u8 != 0
}

/// `lobj *tables_levels_cb_lobjs() { return lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_lobjs() -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `int tables_levels_cb_num_doors() { return num_doors; }`
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_num_doors() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0xa8) as *const u32).read() as i64) as i32
}

/// `int tables_levels_cb_num_lobjs() { return num_lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_num_lobjs() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x38) as *const u32).read() as i64) as i32
}

/// `void tables_levels_cb_file_make_path(int path_id, const char *name, char *out) { file_make_path(path_id, name, out); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_vfile_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) -> *mut u8; }
    rs_vfile_file_make_path(a0, a1, a2);
    // a mod's .eax (the one file asked for here; at most 250 bytes, the buffer has 0x180). "" for a packed one: File::open reads it next
    if let Some(p) = crate::mods::game::loose(a1) {
        core::ptr::copy_nonoverlapping(p, a2, core::ffi::CStr::from_ptr(p.cast()).count_bytes() + 1);
    }
}

/// `void tables_levels_cb_localize_remap_charset(char *text, int to_font) { localize_remap_charset(text, to_font); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_localize_remap_charset(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_localize_remap_charset(a0: *mut u8, a1: i32) -> *mut u8; }
    rs_localize_remap_charset(a0, a1);
}
