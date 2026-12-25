//! modern/rust_ai_think.cpp in Rust, for the builds that retire the module (`retired_ai_think`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.

/// `void rs_cb_at_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `float rs_cb_at_distance_between_edges(Character *c, Character *o) { return c->distance_between_edges(o, false, -1); }`: argument 3 = 0; argument 4 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_distance_between_edges(a0: *mut u8, a1: *mut u8) -> f32 {
    #[inline(always)]
    unsafe fn rs_char_motion_distance_between_edges(a0: *mut u8, a1: *mut u8, a2: bool, a3: i32) -> f32 { crate::char_motion::rs_char_motion_distance_between_edges(a0.cast(), a1.cast(), a2, a3) }
    rs_char_motion_distance_between_edges(a0, a1, false, -1)
}

/// `float rs_cb_at_attack_rating(Character *c) { return c->combat.attack_rating(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_attack_rating(c: *mut u8) -> f32 {
    extern "C" { fn rs_combat_attack_rating(c: *mut u8) -> f32; }
    rs_combat_attack_rating(c.wrapping_offset(0x5a8))
}

/// `void rs_cb_at_combat_set_38(Character *c, int skill) { c->combat.set_38(skill); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_combat_set_38(c: *mut u8, n: i32) {
    extern "C" { fn rs_combat_set_38(c: *mut u8, n: i32); }
    rs_combat_set_38(c.wrapping_offset(0x5a8), n)
}

/// `void rs_cb_at_combat_set_target(Character *owner, Character *t) { owner->combat.set_target((int)(intptr_t)owner, t); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_combat_set_target(owner: *mut u8, t: *mut u8) {
    extern "C" { fn rs_combat_set_target(c: *mut u8, unused: i32, t: *mut u8); }
    rs_combat_set_target(owner.wrapping_offset(0x5a8), owner as usize as i32, t)
}

/// `bool rs_cb_at_has_weapon_skill(Character *c) { return c->combat.has_weapon_skill(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_has_weapon_skill(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_has_weapon_skill(c: *mut u8) -> bool; }
    rs_combat_has_weapon_skill(c.wrapping_offset(0x5a8))
}

/// `bool rs_cb_at_mp_is_client() { return MP_IS_CLIENT() ? true : false; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_is_client() -> bool {
    super::world::mp_is_client()
}

/// `bool rs_cb_at_mp_is_host() { return MP_IS_HOST() ? true : false; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_is_host() -> bool {
    super::world::mp_is_host()
}

/// `void rs_cb_at_mp_send_character_attack(Character *c) { mp_send_character_attack(c); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_send_character_attack(c: *mut u8) {
    extern "C" { #[link_name = "_Z24mp_send_character_attackP9Character"] fn target(c: *mut u8); }
    target(c)
}

/// `void rs_cb_at_mp_send_character_walk(Character *c, bool walk) { mp_send_character_walk(c, walk); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_send_character_walk(c: *mut u8, walk: bool) {
    extern "C" { #[link_name = "_Z22mp_send_character_walkP9Characterb"] fn target(c: *mut u8, walk: bool); }
    target(c, walk)
}

/// `void rs_cb_at_mp_send_summon_quick(int h) { mp_send_summon_quick(h); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_send_summon_quick(h: i32) {
    extern "C" { #[link_name = "_Z20mp_send_summon_quicki"] fn target(h: i32); }
    target(h)
}

/// `void rs_cb_at_mp_send_swi_hide(Character *c) { mp_send_swi_hide(c); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_send_swi_hide(c: *mut u8) {
    extern "C" { #[link_name = "_Z16mp_send_swi_hideP9Character"] fn target(c: *mut u8); }
    target(c)
}

/// `void rs_cb_at_mp_send_swi_sneak(Character *c) { mp_send_swi_sneak(c); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_mp_send_swi_sneak(c: *mut u8) {
    extern "C" { #[link_name = "_Z17mp_send_swi_sneakP9Character"] fn target(c: *mut u8); }
    target(c)
}

/// `int rs_cb_at_party_leader_handle() { return party_leader->handle; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_party_leader_handle() -> i32 {
    extern "C" { static mut party_leader: u8; }
    (((((((&raw const party_leader as i64)) as *const i64).read()) + 0x14) as *const u32).read() as i64) as i32
}

/// `int rs_cb_at_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_pf_trace_edge_crossings(p: *mut u8, layer: i32, dest: *const [f32; 3]) -> i32 {
    extern "C" { fn rs_pf_trace_edge_crossings(p: *mut u8, layer: i32, dest: *mut [f32; 3]) -> i32; }
    let mut to = *dest;   // by value in the C++
    rs_pf_trace_edge_crossings(p, layer, &mut to)
}

/// `bool rs_cb_at_player_owner_is_local(int h) { return player_from_handle(h)->mp_owner == mp_local_player; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_player_owner_is_local(h: i32) -> bool {
    extern "C" { static mut mp_local_player: *mut u8;  }
    #[inline(always)]
    unsafe fn rs_player_from_handle(h: i32) -> *mut u8 { crate::player::rs_player_from_handle(h).cast() }
    rs_player_from_handle(h).wrapping_offset(0x20).cast::<*mut u8>().read() == mp_local_player
}

/// `void rs_cb_at_prof_think(int a, int c, bool mouse_target) { ai_prof_think_a_us += a; ai_prof_think_c_us += c; if (mouse_target) { ai_prof_think_b_us += a; ai_prof_think_d_us += c; } }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_at_prof_think(a: i32, c: i32, mouse_target: bool) {
    extern "C" { static mut ai_prof: [i32; 0x14]; }
    let p = (&raw mut ai_prof).cast::<i32>();
    let add = |i: usize, us: i32| p.add(i).write(p.add(i).read().wrapping_add(us));
    add(0x10, a);        // ai_prof_think_a_us, +0x40
    add(0x12, c);        // ai_prof_think_c_us, +0x48
    if mouse_target {
        add(0x11, a);    // ai_prof_think_b_us, +0x44
        add(0x13, c);    // ai_prof_think_d_us, +0x4c
    }
}

/// `GameTimer rs_ai_think_spread_timer;`: ai_party_spread_attackers' function-static timer. A GameTimer is one int, and its constructor writes -1.
#[no_mangle]
pub static mut rs_ai_think_spread_timer: i32 = -1;
