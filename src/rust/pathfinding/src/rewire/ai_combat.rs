//! modern/rust_ai_combat.cpp in Rust, for the builds that retire the module (`retired_ai_combat`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.

/// `ai_path *rs_cb_ac_ai_path_node_create_b(const vector3 *pos, int layer, ai_path *next) { return ai_path_node_create_b(*pos, layer, next); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_ai_path_node_create_b(pos: *const [f32; 3], layer: i32, next: *mut u8) -> *mut u8 {
    extern "C" { fn rs_ai_path_node_create_b(pos: *mut [f32; 3], layer: i32, next: *mut u8) -> *mut u8; }
    let mut at = *pos;   // by value in the C++
    rs_ai_path_node_create_b(&mut at, layer, next)
}

/// `float rs_cb_ac_attack_rating(Character *c) { return c->combat.attack_rating(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_attack_rating(c: *mut u8) -> f32 {
    extern "C" { fn rs_combat_attack_rating(c: *mut u8) -> f32; }
    rs_combat_attack_rating(c.wrapping_offset(0x5a8))
}

/// `void rs_cb_ac_bone_world(Character *c, int bone, matrix *out_orient, vector3 *out_pos) { c->instance->get_bone_world_transform(bone, &c->orient, &c->pos, out_orient, out_pos); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_bone_world(c: *mut u8, bone: i32, out_orient: *mut u8, out_pos: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(ci: *mut u8, bone: i32, orient: *mut u8, pos: *mut u8, out_orient: *mut u8, out_pos: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(ci.cast(), bone, orient.cast(), pos.cast(), out_orient.cast(), out_pos.cast()) }
    rs_ci_get_bone_world_transform(c.wrapping_offset(0x328).cast::<*mut u8>().read(), bone, c.wrapping_offset(0x48), c.wrapping_offset(0x1c), out_orient, out_pos)
}

/// `void rs_cb_ac_combat_frames_watched_inc() { ai_combat_frames_watched++; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_combat_frames_watched_inc() {
    extern "C" { static mut ai_mode_frame_counts: [i32; 4]; }
    let n = (&raw mut ai_mode_frame_counts).cast::<i32>().add(3);   // AI_STATE_COMBAT
    *n = (*n).wrapping_add(1);
}

/// `bool rs_cb_ac_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `bool rs_cb_ac_combat_update(Character *c, int m) { return c->combat.update(m); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_combat_update(c: *mut u8, m: i32) -> bool {
    extern "C" { fn rs_combat_update(c: *mut u8, m: i32) -> bool; }
    rs_combat_update(c.wrapping_offset(0x5a8), m)
}

/// `void rs_cb_ac_mp_send_character_walk(Character *c, bool walk) { mp_send_character_walk(c, walk); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_mp_send_character_walk(c: *mut u8, walk: bool) {
    extern "C" { #[link_name = "_Z22mp_send_character_walkP9Characterb"] fn target(c: *mut u8, walk: bool); }
    target(c, walk)
}

/// `int rs_cb_ac_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_pf_trace_edge_crossings(p: *mut u8, layer: i32, dest: *const [f32; 3]) -> i32 {
    extern "C" { fn rs_pf_trace_edge_crossings(p: *mut u8, layer: i32, dest: *mut [f32; 3]) -> i32; }
    let mut to = *dest;   // by value in the C++
    rs_pf_trace_edge_crossings(p, layer, &mut to)
}

/// `int rs_cb_ac_play_move(Character *c, move_info *m, float speed, bool keep, bool clear, bool held) { return c->play_move((int)(intptr_t)m, speed, keep, clear, held); }`: argument 2: ptr to i32.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_play_move(a0: *mut u8, a1: *mut u8, a2: f32, a3: bool, a4: bool, a5: bool) -> i32 {
    #[inline(always)]
    unsafe fn rs_char_motion_play_move(a0: *mut u8, a1: i32, a2: f32, a3: bool, a4: bool, a5: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(a0.cast(), a1, a2, a3, a4, a5) }
    rs_char_motion_play_move(a0, a1 as usize as i32, a2, a3, a4, a5)
}

/// `spell_info *rs_cb_ac_spell(int spell) { return &spells[spell]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_spell(spell: i32) -> *mut u8 {
    extern "C" { static mut spells: u8; }
    (&raw mut spells).wrapping_offset(spell as isize * 0xa8)
}

/// `GameTimer *rs_cb_ac_spell_timer(int spell) { return &spell_global_timers[spell]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_spell_timer(spell: i32) -> *mut u8 {
    extern "C" { static mut spell_global_timers: u8; }
    (&raw mut spell_global_timers).wrapping_offset(spell as isize * 4)
}

/// `void rs_cb_ac_sum_root_velocity(Character *c, vector3 *out) { *out = c->instance->sum_root_velocity(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_sum_root_velocity(c: *mut u8, out: *mut [f32; 3]) {
    extern "C" { fn rs_ci_sum_root_velocity(ci: *mut u8, out: *mut [f32; 3]); }
    let mut v = [0.0f32; 3];
    rs_ci_sum_root_velocity(c.wrapping_offset(0x328).cast::<*mut u8>().read(), &mut v);
    *out = v;
}

/// `bool rs_cb_ac_titus_turn_lock() { return titus_turn_lock == true; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ac_titus_turn_lock() -> bool {
    extern "C" { static mut titus: u8; }
    ((((&raw const titus as i64) + 0x574) as *const u8).read() as i64) as u8 != 0
}
