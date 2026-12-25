//! modern/rust_ai_move.cpp in Rust, for the builds that retire the module (`retired_ai_move`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use crate::glue::cfmt;

/// `void rs_cb_am_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `float rs_cb_am_fx_time_left(effect_object *fx) { return fx->instance->get_time_left(); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_fx_time_left(a0: *mut u8) -> f32 {
    extern "C" { fn rs_vfx_get_time_left(a0: *mut u8) -> f32; }
    rs_vfx_get_time_left((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read())
}

/// `void rs_cb_am_get_root_velocity(Character *c) { c->instance->get_root_velocity(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_get_root_velocity(a0: *mut u8) {
    extern "C" { fn rs_ci_get_root_velocity(a0: *mut u8) -> *mut u8; }
    rs_ci_get_root_velocity((a0.wrapping_offset(0x328)).cast::<*mut u8>().read());
}

/// `void rs_cb_am_orthogonalize(Character *c) { c->orient.orthogonalize(); }`: argument 1 = argument 1 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_orthogonalize(a0: *mut u8) {
    extern "C" { fn rs_matrix_orthogonalize(a0: *mut u8); }
    rs_matrix_orthogonalize(a0.wrapping_offset(0x48))
}

/// `void rs_cb_am_set_anim_speed(Character *c, int anim, float scale) { c->instance->set_anim_speed(anim, scale); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_set_anim_speed(a0: *mut u8, a1: i32, a2: f32) {
    extern "C" { fn rs_ci_set_anim_speed(a0: *mut u8, a1: i32, a2: f32); }
    rs_ci_set_anim_speed((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `ai_path *rs_cb_am_ai_path_node_create_b(const vector3 *pos, int layer, ai_path *next) { return ai_path_node_create_b(*pos, layer, next); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_ai_path_node_create_b(pos: *const [f32; 3], layer: i32, next: *mut u8) -> *mut u8 {
    extern "C" { fn rs_ai_path_node_create_b(pos: *mut [f32; 3], layer: i32, next: *mut u8) -> *mut u8; }
    let mut at = *pos;   // by value in the C++
    rs_ai_path_node_create_b(&mut at, layer, next)
}

/// `void rs_cb_am_mp_send_cast_anim(Character *c, int spell, bool flag) { mp_send_cast_anim(c, spell, flag); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_mp_send_cast_anim(c: *mut u8, spell: i32, flag: bool) {
    extern "C" { #[link_name = "_Z17mp_send_cast_animP9Characterib"] fn target(c: *mut u8, spell: i32, flag: bool); }
    target(c, spell, flag)
}

/// `void rs_cb_am_mp_send_character_walk(Character *c, bool walk) { mp_send_character_walk(c, walk); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_mp_send_character_walk(c: *mut u8, walk: bool) {
    extern "C" { #[link_name = "_Z22mp_send_character_walkP9Characterb"] fn target(c: *mut u8, walk: bool); }
    target(c, walk)
}

/// `int rs_cb_am_mp_summon_try_claim() { return mp_summon_try_claim(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_mp_summon_try_claim() -> i32 {
    extern "C" { #[link_name = "_Z19mp_summon_try_claimv"] fn target() -> i32; }
    target()
}

/// `void rs_cb_am_orient_mul(Character *c, const matrix *rot) { c->orient = c->orient * *rot; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_orient_mul(c: *mut u8, rot: *mut u8) {
    extern "C" { fn rs_matrix_mul(s: *mut u8, m: *mut u8, out: *mut [f32; 9]); }
    let orient = c.wrapping_offset(0x48);
    let mut m = [0.0f32; 9];   // the C++'s temporary
    rs_matrix_mul(orient, rot, &mut m);
    orient.cast::<[f32; 9]>().write(m);
}

/// `int rs_cb_am_pf_trace_edge_crossings(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_pf_trace_edge_crossings(p: *mut u8, layer: i32, dest: *const [f32; 3]) -> i32 {
    extern "C" { fn rs_pf_trace_edge_crossings(p: *mut u8, layer: i32, dest: *mut [f32; 3]) -> i32; }
    let mut to = *dest;   // by value in the C++
    rs_pf_trace_edge_crossings(p, layer, &mut to)
}

/// `void rs_cb_am_print_destroying_aa() { printf("Destroying AA after emerge anim is over\n"); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_print_destroying_aa() {
    cfmt::puts(c"Destroying AA after emerge anim is over".as_ptr());
}

/// `void rs_cb_am_sum_root_velocity(Character *c, vector3 *out) { vector3 v; v = c->instance->sum_root_velocity(); *out = v; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_am_sum_root_velocity(c: *mut u8, out: *mut [f32; 3]) {
    extern "C" { fn rs_ci_sum_root_velocity(ci: *mut u8, out: *mut [f32; 3]); }
    let mut v = [0.0f32; 3];
    rs_ci_sum_root_velocity(c.wrapping_offset(0x328).cast::<*mut u8>().read(), &mut v);
    *out = v;
}
