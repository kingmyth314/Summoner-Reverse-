//! The callbacks of modern/rust_skill_spell.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_skill_spell`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void skill_spell_cb_ai_add_cast_at_point(void *c, int spell, float *pos, int layer, int priority) { C(c)->ai.add_cast_at_point(spell, (vector3 *)pos, layer, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_cast_at_point(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32, a4: i32) {
    extern "C" { fn rs_ai_add_cast_at_point(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32, a4: i32) -> i32; }
    rs_ai_add_cast_at_point(a0.wrapping_offset(0x348), a1, a2, a3, a4);
}

/// `void skill_spell_cb_ai_add_cast_at_target(void *c, int spell, void *target, int priority) { C(c)->ai.add_cast_at_target(spell, C(target), priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_cast_at_target(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_ai_add_cast_at_target(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32) -> i32; }
    rs_ai_add_cast_at_target(a0.wrapping_offset(0x348), a1, a2, a3);
}

/// `void skill_spell_cb_ai_add_cast_spell(void *c, int spell, int priority) { C(c)->ai.add_cast_spell(spell, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) {
    extern "C" { fn rs_ai_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ai_add_cast_spell(a0.wrapping_offset(0x348), a1, a2);
}

/// `void skill_spell_cb_ai_add_hide(void *c) { C(c)->ai.add_hide(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_hide(a0: *mut u8) {
    extern "C" { fn rs_ai_add_hide(a0: *mut u8) -> i32; }
    rs_ai_add_hide(a0.wrapping_offset(0x348));
}

/// `void skill_spell_cb_ai_add_skill_from_behind(void *c, void *target, int priority) { C(c)->ai.add_skill_from_behind(C(target), priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_skill_from_behind(a0: *mut u8, a1: *mut u8, a2: i32) {
    extern "C" { fn rs_ai_add_skill_from_behind(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_ai_add_skill_from_behind(a0.wrapping_offset(0x348), a1, a2);
}

/// `void skill_spell_cb_ai_add_sneak(void *c) { C(c)->ai.add_sneak(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_sneak(a0: *mut u8) {
    extern "C" { fn rs_ai_add_sneak(a0: *mut u8) -> i32; }
    rs_ai_add_sneak(a0.wrapping_offset(0x348));
}

/// `bool skill_spell_cb_ai_is_attacking(void *c) { return C(c)->ai.is_attacking(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_is_attacking(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_attacking(a0: *mut u8) -> bool; }
    rs_ai_is_attacking(a0.wrapping_offset(0x348))
}

/// `bool skill_spell_cb_ai_is_casting(void *c) { return C(c)->ai.is_casting(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_is_casting(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_casting(a0: *mut u8) -> bool; }
    rs_ai_is_casting(a0.wrapping_offset(0x348))
}

/// `bool skill_spell_cb_ai_is_mode(void *c, int mode, int sub) { return C(c)->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `int skill_spell_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void skill_spell_cb_two_stage_get(bool *open, bool *locked, void *l) { savegame_state.two_stage_get(open, locked, (lobj *)l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void skill_spell_cb_two_stage_set(bool open, bool locked, void *l) { savegame_state.two_stage_set(open, locked, (lobj *)l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}
