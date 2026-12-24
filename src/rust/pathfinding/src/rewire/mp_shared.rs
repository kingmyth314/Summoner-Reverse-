//! The callbacks of modern/rust_mp_shared.cpp as Rust, written by hand only (round 15 stage 2, 2026-12-23). Compiled only with `retired_mp_stub`, under which the
//! C++ definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the comment is the C++ line.

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use core::ffi::c_char;

/// `return ((File *)f)->read_int(0, 0);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_f_read_int(f: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(f: *mut u8, min_ver: i32, def: i32) -> i32; }
    rs_vfile_File_read_int(f, 0, 0)
}
/// `((File *)f)->read_string_buf(buf, max, 0, NULL);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_f_read_string_buf(f: *mut u8, buf: *mut u8, max: i32) {
    extern "C" { fn rs_vfile_File_read_string_buf(f: *mut u8, buf: *mut u8, max: i32, min_ver: i32, def: *const u8); }
    rs_vfile_File_read_string_buf(f, buf, max, 0, core::ptr::null())
}
/// `((File *)f)->read_vector((vector3 *)v, 0, &file_zero_vector);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_f_read_vector(f: *mut u8, v: *mut f32) {
    extern "C" { static file_zero_vector: [f32; 3]; fn rs_vfile_File_read_vector(f: *mut u8, v: *mut f32, min_ver: i32, def: *const f32); }
    rs_vfile_File_read_vector(f, v, 0, &raw const file_zero_vector as *const f32)
}
/// `((File *)f)->read_matrix((matrix *)m, 0, &file_default_matrix);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_f_read_matrix(f: *mut u8, m: *mut f32) {
    extern "C" { static file_default_matrix: [f32; 9]; fn rs_vfile_File_read_matrix(f: *mut u8, m: *mut f32, min_ver: i32, def: *const f32); }
    rs_vfile_File_read_matrix(f, m, 0, &raw const file_default_matrix as *const f32)
}
/// `((File *)f)->write_string(s, -1);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_f_write_string(f: *mut u8, s: *const u8) {
    extern "C" { fn rs_vfile_File_write_string(f: *mut u8, s: *const u8, len: i32); }
    rs_vfile_File_write_string(f, s, -1)
}
/// `return &living_list;`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_living_head() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    &raw mut living_list
}
/// `return ((Character *)c)->live_next;`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_living_next(c: *mut u8) -> *mut u8 {
    (c.add(0x330) as *const *mut u8).read()
}
/// `return ((Character *)c)->type;`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_char_type(c: *mut u8) -> i32 {
    (c.add(0x18) as *const i32).read()
}
/// `return ((Character *)c)->instance->character->name;` (an array, the first member)
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_char_file_name(c: *mut u8) -> *const c_char {
    let instance = (c.add(0x328) as *const *mut u8).read();
    let character = (instance.add(0x40) as *const *mut u8).read();
    character as *const c_char
}
/// `return &((Character *)c)->pos;`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_char_pos(c: *mut u8) -> *mut u8 {
    c.wrapping_add(0x1c)
}
/// `return &((Character *)c)->orient;`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_char_orient(c: *mut u8) -> *mut u8 {
    c.wrapping_add(0x48)
}
/// `((Character *)c)->ai.reset();`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_char_ai_reset(c: *mut u8) {
    extern "C" { fn rs_ai_reset(s: *mut u8); }
    rs_ai_reset(c.wrapping_add(0x348))
}
/// `delete (Character *)c;`: nothing for a null pointer.
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_char_delete(c: *mut u8) {
    if !c.is_null() {
        crate::object_life::whole::rs_delete_Character(c)
    }
}
/// `return living_entity_create(type, info, pos, orient, true, 0, 0, 0, false);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_living_entity_create(ty: i32, info: i32, pos: *const u8, orient: *const u8) -> *mut u8 {
    extern "C" { fn rs_living_entity_create(type_: i32, info_index: i32, pos: *const u8, orient: *const u8, a: bool, layer: i32, level: i32, unused: i32, placed: bool) -> *mut u8; }
    rs_living_entity_create(ty, info, pos, orient, true, 0, 0, 0, false)
}
/// `return level_filename;` (an array, the first member of level_info)
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_level_filename() -> *const c_char {
    {
    extern "C" { static mut level_info: u8; }
    &raw const level_info as *const c_char
    }
}
/// `return MP_IS_HOST();`: `(game_flags & 2) && mp_local_player && (mp_local_player->flags & 1)`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_is_host() -> bool {
    extern "C" { static game_flags: i32; static mut mp_local_player: *mut u8; }
    let p = (&raw const mp_local_player).read();
    (&raw const game_flags).read() & 2 != 0 && !p.is_null() && p.add(0x18).read() & 1 != 0
}
/// Nothing: the multiplayer units are not in the exe.
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_mp_send_new_lep(_c: *mut u8) {}
/// `return os_registry_read_string_nodefault(NULL, name, out);`
#[no_mangle]
pub unsafe extern "C" fn mp_stub_cb_registry_read(name: *const u8, out: *mut u8) -> i32 {
    extern "C" { fn rs_files_reg_read_string_nodefault(subkey: *const u8, name: *const u8, out: *mut u8) -> i32; }
    rs_files_reg_read_string_nodefault(core::ptr::null(), name, out)
}
/// `modern_log("%s", text);`: summonerfix.log.
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_log(text: *const c_char) {
    crate::host_api::log(text)
}

/// `progress_update(a);`
#[no_mangle]
pub unsafe extern "C" fn mp_shared_cb_progress_update(a: i32) {
    extern "C" { fn rs_ui_gadget_progress_update(a: i32) -> bool; }
    rs_ui_gadget_progress_update(a);
}
