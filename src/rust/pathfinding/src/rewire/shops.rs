//! The callbacks of modern/rust_shops.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_shops`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `unsigned shops_cb_char_flags(void *c) { return ((Character *)c)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int shops_cb_char_handle(void *c) { return ((Character *)c)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `void *shops_cb_char_live_next(void *c) { return ((Character *)c)->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `const char *shops_cb_char_name(void *c) { return ((Character *)c)->name; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_name(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x308) as *mut u8
}

/// `int shops_cb_char_species(void *c) { return ((Character *)c)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `int shops_cb_char_type(void *c) { return ((Character *)c)->type; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `int shops_cb_player_handle(void *p) { return ((Player *)p)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `void *shops_cb_player_next(void *p) { return ((Player *)p)->next; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `int shops_cb_vim_num_textures(vim *v) { return v->num_textures; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_vim_num_textures(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x28) as *const u32).read() as i64) as i32
}

/// `int shops_cb_vim_texture(vim *v, int i) { return v->textures[i]; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_vim_texture(a0: *mut u8, a1: i32) -> i32 {
    ((((a0 as i64) + ((a1 as u32 as i64) as i32 as i64) * 4 + 0x10) as *const u32).read() as i64) as i32
}
