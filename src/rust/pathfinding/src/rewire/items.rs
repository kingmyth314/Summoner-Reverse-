//! The callbacks of modern/rust_items.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_items`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_it_pool_init(void *buffer, int size) { items_alloc_pool.Init(buffer, size); }`: argument 1 = &items_alloc_pool; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_it_pool_init(a0: *mut u8, a1: i32) {
    extern "C" { static mut items_alloc_pool: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_allocators_NoRlsAllocPool_Init(a0: *mut u8, a1: *mut u8, a2: i32) { crate::allocators::rs_allocators_NoRlsAllocPool_Init(a0.cast(), a1.cast(), a2) }
    rs_allocators_NoRlsAllocPool_Init(&raw mut items_alloc_pool, a0, a1)
}

/// `void rs_cb_it_pool_reset() { items_alloc_pool.Reset(); }`: argument 1 = &items_alloc_pool.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_it_pool_reset() {
    extern "C" { static mut items_alloc_pool: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_allocators_NoRlsAllocPool_Reset(a0: *mut u8) { crate::allocators::rs_allocators_NoRlsAllocPool_Reset(a0.cast()) }
    rs_allocators_NoRlsAllocPool_Reset(&raw mut items_alloc_pool)
}

/// `int rs_cb_it_savegame_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_it_savegame_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int rs_cb_it_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_it_savegame_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}
