//! The callbacks of modern/rust_saveload.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_saveload`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int saveload_cb_read_thumbnail_file(const char *filename, int unk) { return savegame_state.read_thumbnail_file(filename, unk); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_read_thumbnail_file(a0: *mut u8, a1: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_read_thumbnail_file(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_console_saves_savegame_read_thumbnail_file(&raw mut savegame_state, a0, a1)
}

/// `void saveload_cb_set_pending_load(const char *filename, int slot) { savegame_state.set_pending_load(filename, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_set_pending_load(a0: *mut u8, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_pending_load(a0: *mut u8, a1: *mut u8, a2: i32); }
    rs_ls_core_set_pending_load(&raw mut savegame_state, a0, a1)
}

/// `float saveload_cb_camera_fov() { return camera_fov; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_camera_fov() -> f32 {
    extern "C" { static mut game_camera: u8; }
    (((&raw const game_camera as i64) + 0x19c) as *const f32).read()
}

/// `void *saveload_cb_conversation_save_entry(int index) { return conversation_save_table[index]; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_conversation_save_entry(a0: i32) -> *mut u8 {
    extern "C" { static mut conversation_save_table: u8; }
    ((((&raw const conversation_save_table as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `const char *saveload_cb_level_script_name(int level) { return level_script_table[level].name; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_level_script_name(a0: i32) -> *mut u8 {
    extern "C" { static mut level_script_table: u8; }
    ((((&raw const level_script_table as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x78)) as *const i64).read()) as *mut u8
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::{c_char, c_void};
extern "C" {
    fn rs_saveload_confirm_overwrite_cb(button: i32);
    fn rs_console_saves_saveload_delete_save(button: i32);
    static mut saveload_cursor_timer: i32;
    static mut saveload_button_timer: i32;
    static game_camera: u8;
}
/// `void (*const saveload_cb_ptr_confirm_overwrite_cb)(int) = saveload_confirm_overwrite_cb;`
#[no_mangle]
pub static saveload_cb_ptr_confirm_overwrite_cb: unsafe extern "C" fn(i32) = rs_saveload_confirm_overwrite_cb;
/// `void (*const saveload_cb_ptr_delete_save)(int) = saveload_delete_save;`
#[no_mangle]
pub static saveload_cb_ptr_delete_save: unsafe extern "C" fn(i32) = rs_console_saves_saveload_delete_save;

/// `static RealtimeTimer *timer_of(int t) { return t ? &saveload_cursor_timer : &saveload_button_timer; }`
unsafe fn timer_of(t: i32) -> *mut i32 {
    if t != 0 { &raw mut saveload_cursor_timer } else { &raw mut saveload_button_timer }
}

/// `file_find_files(list, path_id, pattern, flags, 0);`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_file_find_files(list: *mut c_void, path_id: i32, pattern: *const c_char, flags: i32) {
    #[inline(always)]
    unsafe fn rs_vfile_file_find_files(list: *mut c_void, path_id: i32, pattern: *const c_char, flags: i32, cb: *const c_void) { crate::vfile::rs_vfile_file_find_files(list.cast(), path_id, pattern.cast(), flags, core::mem::transmute(cb)) }
    rs_vfile_file_find_files(list, path_id, pattern, flags, core::ptr::null())
}

/// `void saveload_cb_delete_node(file_find_node *node) { delete node; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_delete_node(node: *mut c_void) {
    extern "C" { fn rs_allocators_delete(p: *mut c_void); }
    if !node.is_null() {
        rs_allocators_delete(node)
    }
}

/// `int saveload_cb_strnicmp(const char *a, const char *b, int n) { return _strnicmp(a, b, n); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_strnicmp(a: *const c_char, b: *const c_char, n: i32) -> i32 {
    extern "C" { fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> i32; }
    _strnicmp(a, b, n as isize as usize)
}

/// `int saveload_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `return savegame_state.read_info(filename, level_name, script_name, unk_a8, level_time, description, version);`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_read_info(filename: *const c_char, level_name: *mut c_char, script_name: *mut c_char, unk_a8: *mut i32,
                                               level_time: *mut f32, description: *mut c_char, version: *mut i32) -> i32 {
    extern "C" {
        static mut savegame_state: u8;
        fn rs_console_saves_savegame_read_info(sg: *mut u8, filename: *const c_char, level_name: *mut c_char, script_name: *mut c_char,
                                               unk_a8: *mut i32, level_time: *mut f32, description: *mut c_char, version: *mut i32) -> i32;
    }
    let r = rs_console_saves_savegame_read_info(&raw mut savegame_state, filename, level_name, script_name, unk_a8, level_time, description, version);
    crate::mods::game::listed(r);
    r
}

/// `exp_repro_epoch();`, which is `rs_tb_rp_epoch(1);` (modern/rust_traces_b.cpp)
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_exp_repro_epoch() {
    extern "C" { fn rs_tb_rp_epoch(drive: i32); }
    rs_tb_rp_epoch(1)
}

/// `time_t now; modern_repro_time(&now); *t = (long long)now; return (long long)now;`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_time(t: *mut i64) -> i64 {
    extern "C" { fn modern_repro_time(t: *mut i64) -> i64; }
    let mut now = 0i64;
    modern_repro_time(&mut now);
    *t = now;
    now
}

/// `time_t v = (time_t)*t; return localtime(&v);`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_localtime(t: *const i64) -> *mut c_void {
    extern "C" { fn _localtime64(t: *const i64) -> *mut c_void; }
    let v = *t;
    _localtime64(&v)
}

/// `void saveload_cb_timer_invalidate(int t) { timer_of(t)->invalidate(); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_timer_invalidate(t: i32) {
    extern "C" { fn rs_mem_time_rt_invalidate(t: *mut i32); }
    rs_mem_time_rt_invalidate(timer_of(t))
}

/// `void saveload_cb_timer_set_timeout(int t, int ms) { timer_of(t)->SetTimeout(ms); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_timer_set_timeout(t: i32, ms: i32) {
    extern "C" { fn rs_mem_time_rt_SetTimeout(t: *mut i32, ms: i32); }
    rs_mem_time_rt_SetTimeout(timer_of(t), ms)
}

/// `bool saveload_cb_timer_valid(int t) { return timer_of(t)->valid(); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_timer_valid(t: i32) -> bool {
    extern "C" { fn rs_mem_time_rt_valid(t: *const i32) -> bool; }
    rs_mem_time_rt_valid(timer_of(t))
}

/// `bool saveload_cb_timer_elapsed(int t) { return timer_of(t)->elapsed(); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_timer_elapsed(t: i32) -> bool {
    extern "C" { fn rs_mem_time_rt_elapsed(t: *const i32) -> bool; }
    rs_mem_time_rt_elapsed(timer_of(t))
}

/// `int saveload_cb_sprintf_ii(char *out, const char *f, int a, int b) { return sprintf(out, f, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_sprintf_ii(out: *mut c_char, f: *const c_char, a: i32, b: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, b)
}

/// `int saveload_cb_sprintf_iis(char *out, const char *f, int a, int b, const char *s) { return sprintf(out, f, a, b, s); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_sprintf_iis(out: *mut c_char, f: *const c_char, a: i32, b: i32, s: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, b, s)
}

/// `int saveload_cb_sprintf_sii(char *out, const char *f, const char *s, int a, int b) { return sprintf(out, f, s, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_sprintf_sii(out: *mut c_char, f: *const c_char, s: *const c_char, a: i32, b: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, s, a, b)
}

/// `int saveload_cb_sprintf_s(char *out, const char *f, const char *s) { return sprintf(out, f, s); }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_sprintf_s(out: *mut c_char, f: *const c_char, s: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, s)
}

/// `void *saveload_cb_camera_view_orient() { return &camera_view_orient; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_camera_view_orient() -> *mut c_void {
    (&raw const game_camera).add(0x294) as *mut c_void
}

/// `void *saveload_cb_camera_view_pos() { return &camera_view_pos; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_camera_view_pos() -> *mut c_void {
    (&raw const game_camera).add(0x288) as *mut c_void
}
