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
    #[link_name = "sounds"] static d0: u8;
    #[link_name = "savegame_state"] static d1: u8;
    #[link_name = "item_types"] static d2: u8;
    #[link_name = "num_item_types"] static d3: u8;
    #[link_name = "materials"] static d4: u8;
    #[link_name = "xp_level_table"] static d5: u8;
    #[link_name = "music_tracks"] static d6: u8;
    #[link_name = "num_music_tracks"] static d7: u8;
    #[link_name = "localize_strings"] static d8: u8;
    #[link_name = "spells"] static d9: u8;
    #[link_name = "char_infos"] static d10: u8;
    #[link_name = "num_char_infos"] static d11: u8;
    #[link_name = "charinfo_cast_spells"] static d12: u8;
    #[link_name = "level_script_table"] static d13: u8;
    #[link_name = "cmdline_param_port"] static d14: u8;
    #[link_name = "Console_commands"] static d15: u8;
    #[link_name = "current_command_count"] static d16: u8;
    #[link_name = "ui_window_sentinel"] static d17: u8;
    #[link_name = "loading_screen_active"] static d18: u8;
    #[link_name = "interface_pulse_time"] static d19: u8;
    #[link_name = "milliseconds_unpaused"] static d20: u8;
    #[link_name = "Timestamp_ticker"] static d21: u8;
    #[link_name = "Timestamp_realtime_ticker"] static d22: u8;
    #[link_name = "is_main_wnd_active"] static d23: u8;
}

/// `tb_layout[]`: addresses, offsets and sizes in traces_b/layout.rs's order (modern_rust_traces_b.obj).
#[no_mangle]
pub static tb_layout: Table<153> = Table([
    a(&raw const d0, 0),
    n(0x280),
    n(0x40),
    n(0x0),
    n(0x28),
    n(0x7b000000),
    a(&raw const d1, 0),
    n(0x0),
    n(0xc),
    n(0x10),
    n(0x20),
    n(0x30),
    n(0x38),
    n(0x20),
    n(0x0),
    n(0x18),
    n(0x6a0),
    n(0x10),
    n(0x0),
    n(0x8),
    n(0x33),
    n(0x7),
    n(0x1cf0),
    n(0x1d00),
    n(0x1d10),
    n(0x1d20),
    n(0x1d30),
    n(0x1d40),
    n(0x1d50),
    n(0x1d60),
    n(0x1d70),
    n(0x1d80),
    n(0x7b000001),
    a(&raw const d2, 0),
    a(&raw const d3, 0),
    n(0x209),
    n(0x148),
    n(0x0),
    n(0x10),
    n(0x18),
    n(0x20),
    n(0x30),
    n(0x50),
    n(0x70),
    n(0x90),
    n(0x8),
    n(0xa8),
    n(0x4),
    n(0xd8),
    n(0x138),
    n(0x140),
    n(0x8),
    n(0x8),
    n(0x18),
    n(0xc),
    n(0x7b000002),
    a(&raw const d4, 0),
    n(0x11),
    n(0x14),
    a(&raw const d5, 0),
    n(0x15),
    n(0x18),
    a(&raw const d6, 0),
    a(&raw const d7, 0),
    n(0x40),
    n(0x10),
    n(0x0),
    n(0x8),
    a(&raw const d8, 0),
    n(0x7b000003),
    a(&raw const d9, 0),
    n(0x6c),
    n(0xa8),
    n(0x8),
    n(0x10),
    n(0x18),
    n(0x28),
    n(0x30),
    n(0x40),
    n(0x48),
    n(0x50),
    n(0x60),
    n(0x68),
    n(0x0),
    n(0x8),
    n(0x7b000004),
    a(&raw const d10, 0),
    a(&raw const d11, 0),
    n(0x488),
    n(0x0),
    n(0x8),
    n(0x10),
    n(0x18),
    n(0x140),
    n(0x180),
    n(0x2b8),
    n(0x2e8),
    n(0x310),
    n(0x320),
    n(0x60),
    a(&raw const d12, 0),
    n(0x0),
    n(0x68),
    n(0x0),
    n(0x8),
    n(0x10),
    n(0x40),
    n(0x50),
    n(0x58),
    n(0x60),
    n(0x7b000005),
    a(&raw const d13, 0),
    n(0x33),
    n(0x78),
    n(0x0),
    n(0x8),
    n(0x10),
    n(0x18),
    n(0x20),
    n(0x28),
    n(0x30),
    n(0x40),
    n(0x50),
    n(0x60),
    n(0x70),
    n(0x48),
    n(0x5c),
    n(0x68),
    n(0x7b000006),
    a(&raw const d14, 0),
    n(0x0),
    n(0x8),
    n(0x10),
    n(0x18),
    n(0x28),
    n(0x29),
    a(&raw const d15, 0),
    a(&raw const d16, 0),
    n(0x0),
    n(0x8),
    n(0x10),
    a(&raw const d17, 0),
    n(0x558),
    n(0x560),
    n(0x124),
    n(0x7b000007),
    a(&raw const d18, 0),
    a(&raw const d19, 0),
    a(&raw const d20, 0),
    a(&raw const d21, 0),
    a(&raw const d22, 0),
    a(&raw const d23, 0),
    n(0x7b000008),
]);

/// its length (modern_rust_traces_b.obj).
#[no_mangle]
pub static tb_layout_count: i32 = 153;
