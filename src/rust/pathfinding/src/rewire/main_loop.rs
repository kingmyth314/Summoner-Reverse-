//! The callbacks of modern/rust_main_loop.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_main_loop`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_main_loop_cb_conversation_active_frame() { return conversation_active.frame(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_conversation_active_frame() -> i32 {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_frame(a0: *mut u8) -> i32; }
    rs_conversation_frame(&raw mut conversation_active)
}

/// `void rs_main_loop_cb_conversation_db_alloc_storage() { conversation_db.alloc_storage(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_conversation_db_alloc_storage() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_alloc_storage(a0: *mut u8) -> i32; }
    rs_conversation_alloc_storage(&raw mut conversation_db);
}

/// `void rs_main_loop_cb_conversation_db_free() { conversation_db.free(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_conversation_db_free() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_free(a0: *mut u8); }
    rs_conversation_free(&raw mut conversation_db)
}

/// `bool rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() { return gr_is_mode_supported(&gr_mode_lightmap_multitexture); }`: argument 1 = &gr_mode_lightmap_multitexture.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() -> bool {
    extern "C" { static mut gr_mode_lightmap_multitexture: u8; fn rs_gr2d_is_mode_supported(a0: *mut u8) -> u8; }
    rs_gr2d_is_mode_supported(&raw mut gr_mode_lightmap_multitexture) != 0
}
