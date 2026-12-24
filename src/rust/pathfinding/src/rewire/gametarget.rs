//! The callbacks of modern/rust_gametarget.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_gametarget`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_cb_gt_ai_add_attack(Character *c, Character *t, int prio) { return c->ai.add_attack(t, prio); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_add_attack(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 {
    extern "C" { fn rs_ai_add_attack(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_ai_add_attack(a0.wrapping_offset(0x348), a1, a2)
}

/// `bool rs_cb_gt_ai_can_backstab_target(Character *c, Character *t) { return c->ai.can_backstab_target(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_can_backstab_target(a0: *mut u8, a1: *mut u8) -> bool {
    extern "C" { fn rs_ai_can_backstab_target(a0: *mut u8, a1: *mut u8) -> bool; }
    rs_ai_can_backstab_target(a0.wrapping_offset(0x348), a1)
}

/// `void rs_cb_gt_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool rs_cb_gt_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool; }
    rs_ai_is_combat_e_or_sneak_attack(a0.wrapping_offset(0x348))
}

/// `bool rs_cb_gt_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `bool rs_cb_gt_ai_is_traveling_sub1(Character *c) { return c->ai.is_traveling_sub1(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_is_traveling_sub1(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_traveling_sub1(a0: *mut u8) -> bool; }
    rs_ai_is_traveling_sub1(a0.wrapping_offset(0x348))
}

/// `bool rs_cb_gt_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `bool rs_cb_gt_has_speaker(const char *name) { return conversation_db.has_speaker(name); }`: argument 1 = &conversation_db; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_has_speaker(a0: *mut u8) -> bool {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_has_speaker(a0: *mut u8, a1: *mut u8) -> bool; }
    rs_conversation_has_speaker(&raw mut conversation_db, a0)
}

/// `void rs_cb_gt_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_cb_gt_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}
