//! The callbacks of modern/rust_boss_ai.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_boss_ai`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_ba_page_in_textures(Character *c) { c->instance->page_in_textures(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_page_in_textures(a0: *mut u8) {
    extern "C" { fn rs_ci_page_in_textures(a0: *mut u8); }
    rs_ci_page_in_textures((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}
