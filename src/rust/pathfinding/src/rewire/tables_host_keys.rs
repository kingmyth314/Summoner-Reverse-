//! Written by tools/retired-tables.mjs from the objects of a --rust build; do not edit (--check compares). The tables the C++ glue of
//! this module fills with the compiler's offsetof, sizeof and addresses, for the --retire build, which has no glue.
#![allow(non_upper_case_globals, dead_code)]

/// Words of 8 bytes: an address, a string or a number.
#[repr(C, align(16))]
pub struct Table<const N: usize>([*const u8; N]);
unsafe impl<const N: usize> Sync for Table<N> {}
const fn n(v: usize) -> *const u8 {
    core::ptr::without_provenance(v)
}
const fn s(v: &'static core::ffi::CStr) -> *const u8 {
    v.as_ptr().cast()
}
const fn a(v: *const u8, off: isize) -> *const u8 {
    v.wrapping_offset(off)
}

extern "C" {
    #[link_name = "gameseq_state_cur"] static d0: u8;
    #[link_name = "game_flags"] static d1: u8;
    #[link_name = "frametime_divisor"] static d2: u8;
    #[link_name = "key_layout"] static d3: u8;
    #[link_name = "mouse_screen_w"] static d4: u8;
    #[link_name = "mouse_screen_h"] static d5: u8;
    #[link_name = "mouse_inited"] static d6: u8;
    #[link_name = "game_mouse_x"] static d7: u8;
    #[link_name = "game_mouse_y"] static d8: u8;
    #[link_name = "mouse_x"] static d9: u8;
    #[link_name = "mouse_y"] static d10: u8;
}

/// `host_keys_c_globals()`'s `g`: the addresses of the game's input variables (modern_rust_host_keys.obj).
#[no_mangle]
pub static host_keys_globals_table: Table<11> = Table([
    a(&raw const d0, 0),
    a(&raw const d1, 0),
    a(&raw const d2, 0),
    a(&raw const d3, 0),
    a(&raw const d4, 0),
    a(&raw const d5, 0),
    a(&raw const d6, 0),
    a(&raw const d7, 0),
    a(&raw const d8, 0),
    a(&raw const d9, 0),
    a(&raw const d10, 0),
]);
