//! The callbacks of modern/rust_player.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_player`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_pl_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pl_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `int rs_cb_pl_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pl_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_player.cpp is empty under
// `retired_player`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `const char *rs_cb_pl_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pl_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `void rs_cb_pl_deinit(obj *o) { o->deinit(); }`
/// Table slot 0 (obj::deinit).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pl_deinit(o: *mut u8) {
    let vt = *(o as *const *const unsafe extern "C" fn(*mut u8));
    (*vt)(o)
}

/// `int rs_cb_pl_atexit(void (*f)()) { return atexit(f); }` (the check mode's count of requests is not carried over)
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pl_atexit(f: unsafe extern "C" fn()) -> i32 {
    extern "C" {
        fn atexit(f: unsafe extern "C" fn()) -> i32;
    }
    atexit(f)
}
