//! The callbacks of modern/rust_mainmenu.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_mainmenu`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `const char *rs_mainmenu_cb_level_name(int index) { return level_script_table[index].name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_cb_level_name(a0: i32) -> *mut u8 {
    extern "C" { static mut level_script_table: u8; }
    ((((&raw const level_script_table as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x78)) as *const i64).read()) as *mut u8
}
