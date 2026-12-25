//! The callbacks of modern/rust_combat.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_combat`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt::{printf, sprintf};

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
    #[inline(always)]
    unsafe fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) { crate::character_instance::rs_ci_get_bone_transform(a0.cast(), a1.cast(), a2.cast(), a3) }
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
    extern "C" { static mut localize_strings: u8;  }
    #[inline(always)]
    unsafe fn rs_ui_core_hud_show_message(a0: *mut u8) { crate::ui_core::rs_ui_core_hud_show_message(a0.cast_const().cast()) }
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
    #[inline(always)]
    unsafe fn rs_char_motion_move_playing(a0: *mut u8, a1: i32, a2: *mut u8) -> bool { crate::char_motion::rs_char_motion_move_playing(a0.cast(), a1, a2.cast()) }
    rs_char_motion_move_playing(a0, a1, core::ptr::null_mut())
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_combat.cpp is empty under
// `retired_combat`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `bool rsc_config_combat_flag() { return config_combat_flag; }`
#[no_mangle]
pub unsafe extern "C" fn rsc_config_combat_flag() -> bool {
    extern "C" { static mut Summoner_options: u8; }
    ((((&raw const Summoner_options as i64) + 0xc) as *const u8).read() as i64) as u8 != 0
}

/// `int rsc_num_bones(Character *c) { return c->instance->character->mesh->skin->num_bones; }`
#[no_mangle]
pub unsafe extern "C" fn rsc_num_bones(a0: *mut u8) -> i32 {
    ((((((((((((((((a0 as i64) + 0x328) as *const i64).read()) + 0x40) as *const i64).read()) + 0x378) as *const i64).read()) + 0x8) as *const i64).read())) as *const u32).read() as i64) as i32
}

/// `int rsc_play_move(Character *c, move_info *m, float speed, bool keep, bool clear, bool held) { return c->play_move((int)(intptr_t)m, speed, keep, clear, held); }`: argument 2: ptr to i32.
#[no_mangle]
pub unsafe extern "C" fn rsc_play_move(a0: *mut u8, a1: *mut u8, a2: f32, a3: bool, a4: bool, a5: bool) -> i32 {
    #[inline(always)]
    unsafe fn rs_char_motion_play_move(a0: *mut u8, a1: i32, a2: f32, a3: bool, a4: bool, a5: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(a0.cast(), a1, a2, a3, a4, a5) }
    rs_char_motion_play_move(a0, a1 as usize as i32, a2, a3, a4, a5)
}

/// `void rsc_chain_message(int s) { char buf_[0x50]; strcpy(buf_, XSTR("Chain ", 215)); strcat(buf_, localize_string_or_invalid(skill_table[s].name)); strcat(buf_, "!"); hud_show_message(buf_); }`
/// The C++ buffer is 0x50 bytes; the texts of all game versions fit it. A longer one here than the C++ would allow is cut by nothing: room for 0x400.
#[no_mangle]
pub unsafe extern "C" fn rsc_chain_message(s: i32) {
    extern "C" {
        static mut localize_strings: *const c_char;
        static mut skill_table: u8;
        fn rs_localize_string_or_invalid(p: *mut *mut u8) -> *mut u8;
        fn rs_ui_core_hud_show_message(text: *const c_char);
    }
    let mut buf = [0 as c_char; 0x400];
    let name = *((&raw const skill_table).wrapping_offset(s as isize * 0x48) as *const *mut *mut u8);
    let name = rs_localize_string_or_invalid(name) as *const c_char;
    sprintf!(buf.as_mut_ptr(), c"%s%s!".as_ptr(), (&raw const localize_strings).add(215).read(), name);
    rs_ui_core_hud_show_message(buf.as_ptr())
}

/// `void rsc_counter_message(Character *c) { sprintf(string_buffer, "Queueing counter attack for %s\n", c->info->name); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_counter_message(c: *mut u8) {
    extern "C" { static mut string_buffer: c_char; }
    let name = **(c.add(0x788) as *const *const *const c_char);
    sprintf!(&raw mut string_buffer, c"Queueing counter attack for %s\n".as_ptr(), name);
}

/// `void rsc_m3_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn rsc_m3_mul(out: *mut [f32; 9], a: *const [f32; 9], b: *const [f32; 9]) {
    extern "C" { fn rs_matrix_mul(s: *const [f32; 9], m: *const [f32; 9], out: *mut [f32; 9]); }
    let mut t = [0f32; 9];
    rs_matrix_mul(a, b, &mut t);
    *out = t;
}

/// `void rsc_m43_mul(matrix43 *out, const matrix43 *a, const matrix43 *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn rsc_m43_mul(out: *mut [f32; 12], a: *const [f32; 12], b: *const [f32; 12]) {
    extern "C" { fn rs_matrix43_mul(s: *const [f32; 12], b: *const [f32; 12], out: *mut [f32; 12]); }
    let mut t = [0f32; 12];
    rs_matrix43_mul(a, b, &mut t);
    *out = t;
}

/// `void rsc_m43_pos_rot(matrix43 *out, const vector3 *pos, const matrix *rot) { *out = matrix43(*pos, *rot); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_m43_pos_rot(out: *mut [f32; 12], pos: *const u8, rot: *const u8) {
    extern "C" { fn rs_object_life_matrix43_ctor_pos_rot(m: *mut f32, pos: *const u8, rot: *const u8); }
    let mut t = [0f32; 12];
    rs_object_life_matrix43_ctor_pos_rot(t.as_mut_ptr(), pos, rot);
    *out = t;
}

/// `void rsc_mug_message(int gold, bool show) { char buf[0x80]; sprintf(buf, XSTR("Stole %d gold!", 217), gold); if (show) hud_show_message(buf); }`
/// The C++ buffer is 0x80 bytes (room for 0x400 here).
#[no_mangle]
pub unsafe extern "C" fn rsc_mug_message(gold: i32, show: bool) {
    extern "C" { static mut localize_strings: *const c_char; fn rs_ui_core_hud_show_message(text: *const c_char); }
    let mut buf = [0 as c_char; 0x400];
    sprintf!(buf.as_mut_ptr(), (&raw const localize_strings).add(217).read(), gold);
    if show {
        rs_ui_core_hud_show_message(buf.as_ptr())
    }
}

/// `void rsc_print_local_combat(Character *a, Character *b) { printf("Local combat sith %s and %s\n", a->get_name(), b->get_name()); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_print_local_combat(a: *mut u8, b: *mut u8) {
    #[inline(always)]
    unsafe fn rs_char_records_get_name(c: *mut u8) -> *mut c_char { crate::char_records::game::rs_char_records_get_name(c.cast()) }
    let na = rs_char_records_get_name(a);
    let nb = rs_char_records_get_name(b);
    printf!(c"Local combat sith %s and %s\n".as_ptr(), na, nb);
}

/// `float rsc_rgb_to_lightened_grey(ubyte r, ubyte g, ubyte b) { return rgb_to_lightened_grey(r, g, b); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_rgb_to_lightened_grey(r: u8, g: u8, b: u8) -> f32 {
    extern "C" { fn rs_gr2d_rgb_to_lightened_grey(r: f32, g: f32, b: f32) -> f32; }
    rs_gr2d_rgb_to_lightened_grey(r as f32, g as f32, b as f32)
}

/// `void rsc_self_cast_mp(Character *owner, int sp) { spell_cast_request req_; req_.caster = owner; req_.spell = sp; req_.target = owner->handle; req_.target_pos = &owner->pos; req_.layer = owner->layer; req_._unk14 = 0; req_.source_type = 6; req_.params = spell_prepare_cast(owner, sp, owner->handle, 0, 6, 0); mp_spell_cast_sync(&req_); spell_cast_launch_effects(&req_); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_self_cast_mp(c: *mut u8, spell: i32) {
    let handle = (c.add(0x90) as *const i32).read();
    let layer = (c.add(0x6f0) as *const i32).read();
    cast_mp(c, spell, handle, c.add(0x1c), layer, core::ptr::null_mut(), 6, 0.0)
}

/// `void rsc_send_living_combat(int a, int b, int variant, move_info *defence, bool state_arg, int skill, bool special) { int net_a = mp_handle_to_net(a); int net_b = mp_handle_to_net(b); mp_send_living_combat(net_a, net_b, variant, defence, state_arg, skill, special); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_send_living_combat(a: i32, b: i32, variant: i32, defence: *mut u8, state_arg: bool, skill: i32, special: bool) {
    extern "C" {
        fn rs_goals_doors_mp_handle_to_net(handle: i32) -> i32;
        fn rs_game_misc_mp_send_living_combat(attacker: i32, defender: i32, variant: u8, defence: *mut u8, hit: u8, skill: u8, special: bool);
    }
    let net_a = rs_goals_doors_mp_handle_to_net(a);
    let net_b = rs_goals_doors_mp_handle_to_net(b);
    rs_game_misc_mp_send_living_combat(net_a, net_b, variant as u8, defence, state_arg as u8, skill as u8, special)
}

/// `void rsc_trigger_cast_mp(Character *c, int sp, int tgt, vector3 *tpos, int tlayer, ItemType *itype, int src, float damage) { spell_cast_request req_(-1); req_.caster = c; req_.spell = sp; req_.target = tgt; req_.target_pos = tpos; req_.layer = tlayer; req_.item = itype; req_.source_type = src; req_.params = spell_prepare_cast(c, sp, tgt, itype, src, damage); mp_spell_cast_sync(&req_); spell_cast_launch_effects(&req_); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_trigger_cast_mp(c: *mut u8, spell: i32, target: i32, tpos: *mut u8, layer: i32, item: *mut u8, source_type: i32, damage: f32) {
    cast_mp(c, spell, target, tpos, layer, item, source_type, damage)
}

/// `void rsc_trip_mp(Character *owner, Character *c) { spell_cast_request req; req.caster = owner; req.spell = SPELL_TRIP; req.target = c->handle; req.target_pos = &c->pos; req.layer = c->layer; req._unk14 = 0; req.source_type = 6; req.params = spell_prepare_cast(owner, SPELL_TRIP, c->handle, 0, 6, 0); mp_spell_cast_sync(&req); spell_cast_launch_effects(&req); }`
#[no_mangle]
pub unsafe extern "C" fn rsc_trip_mp(caster: *mut u8, target: *mut u8) {
    let handle = (target.add(0x90) as *const i32).read();
    let layer = (target.add(0x6f0) as *const i32).read();
    cast_mp(caster, 0x3b, handle, target.add(0x1c), layer, core::ptr::null_mut(), 6, 0.0)
}

/// The three *_cast_mp shims' common part: spell_cast_request (engine/spells/spells.h) filled in the C++ order, then spell_prepare_cast, the
/// multiplayer notice and the launch. The C++ leaves _unk1c[3] and the padding unwritten; here they are 0 (only the multiplayer unit read them).
/// The item goes into the request as 32 bits (ItemType *PTR32), as the C++ stores it, and whole into spell_prepare_cast.
#[repr(C)]
struct CastRequest {
    caster: *mut u8,      // +0x00
    spell: i32,           // +0x08
    target: i32,          // +0x0c
    target_pos: *mut u8,  // +0x10
    layer: i32,           // +0x18
    item: u32,            // +0x1c
    source_type: i32,     // +0x20
    _unk1c: [i32; 3],     // +0x24
    params: [u32; 13],    // +0x30
}
const _: () = assert!(core::mem::offset_of!(CastRequest, params) == 0x30 && core::mem::size_of::<CastRequest>() == 0x68);

unsafe fn cast_mp(c: *mut u8, spell: i32, target: i32, target_pos: *mut u8, layer: i32, item: *mut u8, source_type: i32, power: f32) {
    extern "C" {
        fn rs_spells_spell_prepare_cast(out: *mut [u32; 13], caster: *mut u8, spell: i32, target: i32, item: *mut u8, source_type: i32, power: f32);
        fn _Z18mp_spell_cast_syncP18spell_cast_request(req: *mut core::ffi::c_void);
        fn rs_spells_spell_cast_launch_effects(req: *mut u8);
    }
    let mut req = CastRequest { caster: c, spell, target, target_pos, layer, item: item as usize as u32, source_type, _unk1c: [0; 3], params: [0; 13] };
    rs_spells_spell_prepare_cast(&mut req.params, c, spell, target, item, source_type, power);
    _Z18mp_spell_cast_syncP18spell_cast_request((&raw mut req).cast());
    rs_spells_spell_cast_launch_effects(&raw mut req as *mut u8)
}
