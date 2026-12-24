//! The callbacks of modern/rust_inventory.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_inventory`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int inventory_cb_add_cast_spell(Character *c, int spell, int priority) { return AI_GOAL_M(c)->add_cast_spell(spell, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) -> i32 {
    extern "C" { fn rs_ai_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ai_add_cast_spell(a0.wrapping_offset(0x348), a1, a2)
}
