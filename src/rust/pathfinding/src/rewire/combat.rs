//! The callbacks of modern/rust_combat.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_combat`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rsc_ai_disable_2f(Character *c) { c->ai.disable_2f(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_disable_2f(a0: *mut u8) {
    extern "C" { fn rs_ai_disable_2f(a0: *mut u8); }
    rs_ai_disable_2f(a0.wrapping_offset(0x348))
}

/// `int rsc_ai_get_mode(Character *c) { return c->ai.get_mode(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_get_mode(a0: *mut u8) -> i32 {
    extern "C" { fn rs_ai_get_mode(a0: *mut u8) -> i32; }
    rs_ai_get_mode(a0.wrapping_offset(0x348))
}

/// `bool rsc_ai_is_attacking(Character *c) { return c->ai.is_attacking(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_is_attacking(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_attacking(a0: *mut u8) -> bool; }
    rs_ai_is_attacking(a0.wrapping_offset(0x348))
}

/// `bool rsc_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool; }
    rs_ai_is_combat_e_or_sneak_attack(a0.wrapping_offset(0x348))
}

/// `bool rsc_ai_is_combat_sub10(Character *c) { return c->ai.is_combat_sub10(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_is_combat_sub10(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_sub10(a0: *mut u8) -> bool; }
    rs_ai_is_combat_sub10(a0.wrapping_offset(0x348))
}

/// `bool rsc_ai_is_combat_sub11(Character *c) { return c->ai.is_combat_sub11(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_is_combat_sub11(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_sub11(a0: *mut u8) -> bool; }
    rs_ai_is_combat_sub11(a0.wrapping_offset(0x348))
}

/// `bool rsc_ai_is_disabled_any(Character *c) { return c->ai.is_disabled_any(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_is_disabled_any(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_disabled_any(a0: *mut u8) -> bool; }
    rs_ai_is_disabled_any(a0.wrapping_offset(0x348))
}

/// `bool rsc_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void rsc_ai_knock_down(Character *c, int ms) { c->ai.knock_down(ms); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_knock_down(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_ai_knock_down(a0: *mut u8, a1: i32); }
    rs_ai_knock_down(a0.wrapping_offset(0x348), a1)
}

/// `void rsc_ai_retaliate_on_hit(Character *c, int attacker) { c->ai.retaliate_on_hit(attacker); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rsc_ai_retaliate_on_hit(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_retaliate_on_hit(a0: *mut u8, a1: i32); }
    rs_retaliate_on_hit(a0.wrapping_offset(0x348), a1)
}

/// `void rsc_get_bone_transform(Character *c, vector3 *out_pos, matrix *out_orient, int bone) { c->instance->get_bone_transform(out_pos, out_orient, bone); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rsc_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `int rsc_get_chain_skill(int slot) { return character_get_chain_skill(party_leader, slot); }`: argument 1 = *(&party_leader); argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rsc_get_chain_skill(a0: i32) -> i32 {
    extern "C" { static mut party_leader: u8; fn rs_characterinfo_character_get_chain_skill(a0: *mut u8, a1: i32) -> i32; }
    rs_characterinfo_character_get_chain_skill(((&raw mut party_leader)).cast::<*mut u8>().read(), a0)
}

/// `void rsc_hud_counterattack() { hud_show_message(XSTR("Counterattack!", 216)); }`: argument 1 = *(&localize_strings + 0x6c0).
#[no_mangle]
pub unsafe extern "C" fn rsc_hud_counterattack() {
    extern "C" { static mut localize_strings: u8; fn rs_ui_core_hud_show_message(a0: *mut u8); }
    rs_ui_core_hud_show_message(((&raw mut localize_strings).wrapping_offset(0x6c0)).cast::<*mut u8>().read())
}

/// `void rsc_learn_chain_skill(int skill, int count) { character_learn_chain_skill(party_leader, skill, count); }`: argument 1 = *(&party_leader); argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rsc_learn_chain_skill(a0: i32, a1: i32) {
    extern "C" { static mut party_leader: u8; fn rs_characterinfo_character_learn_chain_skill(a0: *mut u8, a1: i32, a2: i32); }
    rs_characterinfo_character_learn_chain_skill(((&raw mut party_leader)).cast::<*mut u8>().read(), a0, a1)
}

/// `bool rsc_move_playing(Character *c, int anim) { return c->move_playing(anim, NULL); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn rsc_move_playing(a0: *mut u8, a1: i32) -> bool {
    extern "C" { fn rs_char_motion_move_playing(a0: *mut u8, a1: i32, a2: *mut u8) -> bool; }
    rs_char_motion_move_playing(a0, a1, core::ptr::null_mut())
}
