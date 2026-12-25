//! The callbacks of modern/rust_char_motion.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_char_motion`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt::{printf, sprintf};

/// `bool char_motion_cb_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `bool char_motion_cb_cull_sphere(const vector3 *pos, float radius) { return gr_cull_sphere(pos, radius, 0); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_cull_sphere(a0: *mut u8, a1: f32) -> bool {
    #[inline(always)]
    unsafe fn rs_gr3d_cull_sphere(a0: *mut u8, a1: f32, a2: bool) -> bool { crate::gr3d::rs_gr3d_cull_sphere(a0.cast_const().cast(), a1, a2) }
    rs_gr3d_cull_sphere(a0, a1, false)
}

/// `float char_motion_cb_effect_time_left(obj *fx) { return ((effect_object *)fx)->instance->get_time_left(); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_effect_time_left(a0: *mut u8) -> f32 {
    extern "C" { fn rs_vfx_get_time_left(a0: *mut u8) -> f32; }
    rs_vfx_get_time_left((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read())
}

/// `move_info *char_motion_cb_find_move(char_info *info, int category, int id) { return charinfo_find_move(info, category, id, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_find_move(a0: *mut u8, a1: i32, a2: i32) -> *mut u8 {
    extern "C" { fn rs_characterinfo_charinfo_find_move(a0: *mut u8, a1: i32, a2: i32, a3: bool) -> *mut u8; }
    rs_characterinfo_charinfo_find_move(a0, a1, a2, true)
}

/// `move_info *char_motion_cb_find_move_alt(char_info *info, int category, int id) { return charinfo_find_move_alt(info, category, id, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_find_move_alt(a0: *mut u8, a1: i32, a2: i32) -> *mut u8 {
    extern "C" { fn rs_characterinfo_charinfo_find_move_alt(a0: *mut u8, a1: i32, a2: i32, a3: bool) -> *mut u8; }
    rs_characterinfo_charinfo_find_move_alt(a0, a1, a2, true)
}

/// `int char_motion_cb_fx_add(const char *effect, const vector3 *pos, const matrix *orient) { return fx_add_effect(effect, pos, orient, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_fx_add(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32 {
    extern "C" { fn rs_fx_fx_add_effect(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_fx_fx_add_effect(a0, a1, a2, true)
}

/// `bool char_motion_cb_fx_is_finished(int fx) { return fx_is_finished(fx, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_fx_is_finished(a0: i32) -> bool {
    extern "C" { fn rs_fx_fx_is_finished(a0: i32, a1: *mut u8) -> bool; }
    rs_fx_fx_is_finished(a0, core::ptr::null_mut())
}

/// `void char_motion_cb_process(character_instance *i, float dt) { i->process(dt, false, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_process(a0: *mut u8, a1: f32) {
    #[inline(always)]
    unsafe fn rs_ci_process(a0: *mut u8, a1: f32, a2: bool, a3: i32) { crate::character_instance::rs_ci_process(a0.cast(), a1, a2, a3) }
    rs_ci_process(a0, a1, false, 0)
}

/// `void char_motion_cb_raycast(int index, lobj_ray *ray, lobj_hit *hit) { lobj_raycast(index, ray, hit, true); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_raycast(a0: i32, a1: *mut u8, a2: *mut u8) {
    #[inline(always)]
    unsafe fn rs_game_misc_lobj_raycast(a0: i32, a1: *mut u8, a2: *mut u8, a3: bool) { crate::game_misc::lobj::rs_game_misc_lobj_raycast(a0, a1.cast(), a2.cast(), a3) }
    rs_game_misc_lobj_raycast(a0, a1, a2, true)
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_char_motion.cpp is empty under
// `retired_char_motion`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `void char_motion_cb_add_travel(ai_state *ai, vector3 *p, int layer, int priority, bool walk) { ai->add_travel(p, layer, priority, walk); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_add_travel(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32, a4: bool) {
    extern "C" { fn rs_ai_add_travel(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32, a4: bool) -> i32; }
    rs_ai_add_travel(a0, a1, a2, a3, a4);
}

/// `void char_motion_cb_fx_remove_missiles_from(int anim) { fx_remove_missiles_from(anim); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_fx_remove_missiles_from(a0: i32) {
    extern "C" { fn rs_fx_fx_remove_missiles_from(a0: i32) -> bool; }
    rs_fx_fx_remove_missiles_from(a0);
}

/// `void char_motion_cb_snd_get_frequency(int sig, unsigned int *out) { snd_get_frequency(sig, out); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_snd_get_frequency(a0: i32, a1: *mut u8) {
    extern "C" { fn _Z17snd_get_frequencyiPj(a0: i32, a1: *mut u8) -> i32; }
    _Z17snd_get_frequencyiPj(a0, a1);
}

/// `int char_motion_cb_fx_attach(const char *effect, int handle) { return fx_attach_to_character(effect, handle, -1, -1, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_fx_attach(effect: *const u8, handle: i32) -> i32 {
    #[inline(always)]
    unsafe fn rs_fx_fx_attach_to_character(effect: *const u8, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32 { crate::fx::rs_fx_fx_attach_to_character(effect.cast(), h, tag, source, a, b) }
    rs_fx_fx_attach_to_character(effect, handle, -1, -1, false, false)
}

/// `int char_motion_cb_goal_find(ai_state *ai, int mask, int type, int f) { return ai->goal_find(mask, type, 0, 0, -1, 0, 0, f); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_goal_find(ai: *mut u8, mask: i32, type_: i32, f: i32) -> i32 {
    extern "C" { fn rs_goals_doors_goal_find(ai: *mut u8, mask: i32, ty: i32, _a: i32, b: i32, c: i32, d: *const f32, e: i32, f: i32) -> i32; }
    rs_goals_doors_goal_find(ai, mask, type_, 0, 0, -1, core::ptr::null(), 0, f)
}

/// `int char_motion_cb_ini_boss_height() { return exp_ini_int("Fixes", "BossHeight", 0); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_ini_boss_height() -> i32 {
    extern "C" { fn _Z11exp_ini_intPKcS0_i(sec: *const c_char, key: *const c_char, def: i32) -> i32; }
    _Z11exp_ini_intPKcS0_i(c"Fixes".as_ptr(), c"BossHeight".as_ptr(), 0)
}

/// `void char_motion_cb_layer_error(int lobj_index) { char text[256]; sprintf(text, "Invalid layer for mesh %s. It is probably not in a $layer selection set.\n" "This problem should be fixed immediately. Problem could also be a hole in " "the world.", lobjs[lobj_index].name); VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp", 3850, text); }`
/// lobjs is level_s3d's +0x40; an entry is 0x90 bytes and begins with its name. The C++ buffer is 256 bytes (room for 0x400 here).
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_layer_error(lobj_index: i32) {
    extern "C" { static mut level_s3d: u8; fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    let lobjs = ((&raw const level_s3d).wrapping_add(0x40) as *const *const u8).read();
    let name = (lobjs.offset(lobj_index as isize * 0x90) as *const *const c_char).read();
    let mut text = [0 as c_char; 0x400];
    sprintf!(text.as_mut_ptr(), c"Invalid layer for mesh %s.  It is probably not in a $layer selection set.\nThis problem should be fixed immediately.  Problem could also be a hole in the world.".as_ptr(), name);
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp".as_ptr(), 3850, text.as_ptr())
    }
}

/// `void char_motion_cb_motion_delta(character_instance *i, float dt, vector3 *out) { *out = i->get_motion_delta(dt); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_motion_delta(i: *mut u8, dt: f32, out: *mut [f32; 3]) {
    extern "C" { fn rs_ci_get_motion_delta(ci: *mut u8, out: *mut [f32; 3], dt: f32); }
    let mut t = [0f32; 3];
    rs_ci_get_motion_delta(i, &mut t, dt);
    *out = t;
}

/// `void char_motion_cb_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_mul(out: *mut [f32; 9], a: *const [f32; 9], b: *const [f32; 9]) {
    extern "C" { fn rs_matrix_mul(s: *const [f32; 9], m: *const [f32; 9], out: *mut [f32; 9]); }
    let mut t = [0f32; 9];
    rs_matrix_mul(a, b, &mut t);
    *out = t;
}

/// `int char_motion_cb_pf_trace(const vector3 *p, int layer, const vector3 *dest) { return pf_trace_edge_crossings(p, layer, *dest); }`
/// The destination goes by value in the C++.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_pf_trace(p: *const u8, layer: i32, dest: *const [f32; 3]) -> i32 {
    extern "C" { fn rs_pf_trace_edge_crossings(pos: *const u8, layer: i32, dest: *const [f32; 3]) -> i32; }
    let d = *dest;
    rs_pf_trace_edge_crossings(p, layer, &d)
}

/// `void char_motion_cb_print_blend(const char *name, float blend) { if (rust_side) return; printf("%s %f\n", name, blend); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_print_blend(name: *const c_char, blend: f32) {
    printf!(c"%s %f\n".as_ptr(), name, blend);
}

/// `void char_motion_cb_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked) { lobj_raycast_draw_lists(ray, hit, index, blocked, 0); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_raycast_draw_lists(ray: *mut u8, hit: *mut u8, index: *mut u8, blocked: *mut u8) {
    #[inline(always)]
    unsafe fn rs_scene_effects_lobj_raycast_draw_lists(ray: *mut u8, hit: *mut u8, index: *mut u8, stage: *mut u8, attach_only: bool) -> i32 { crate::scene_effects::rs_scene_effects_lobj_raycast_draw_lists(ray, hit.cast(), index.cast(), stage.cast(), attach_only) }
    rs_scene_effects_lobj_raycast_draw_lists(ray, hit, index, blocked, false);
}

/// `void char_motion_cb_root_offset(character_instance *i, float dt, vector3 *out) { *out = i->get_root_offset(dt); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_root_offset(i: *mut u8, dt: f32, out: *mut [f32; 3]) {
    extern "C" { fn rs_ci_get_root_offset(ci: *mut u8, out: *mut [f32; 3], _unused: f32); }
    let mut t = [0f32; 3];
    rs_ci_get_root_offset(i, &mut t, dt);
    *out = t;
}

/// `void char_motion_cb_root_velocity(character_instance *i, vector3 *out) { *out = i->get_root_velocity(); }`
/// The one that answers with a pointer to the vector.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_root_velocity(i: *mut u8, out: *mut [f32; 3]) {
    extern "C" { fn rs_ci_get_root_velocity(ci: *mut u8) -> *const [f32; 3]; }
    *out = *rs_ci_get_root_velocity(i);
}

/// `void char_motion_cb_sum_root_velocity(character_instance *i, vector3 *out) { *out = i->sum_root_velocity(); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_sum_root_velocity(i: *mut u8, out: *mut [f32; 3]) {
    extern "C" { fn rs_ci_sum_root_velocity(ci: *mut u8, out: *mut [f32; 3]); }
    let mut t = [0f32; 3];
    rs_ci_sum_root_velocity(i, &mut t);
    *out = t;
}

/// `void char_motion_cb_travel_to_xyz(ai_state *ai, const vector3 *p) { ai->travel_to_xyz(*p); }`
/// The destination goes by value in the C++.
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_travel_to_xyz(ai: *mut u8, p: *const [f32; 3]) {
    extern "C" { fn rs_ai_travel_to_xyz(s: *mut u8, dest: *const [f32; 3]); }
    let d = *p;
    rs_ai_travel_to_xyz(ai, &d)
}

/// `void char_motion_cb_turn_delta(character_instance *i, float dt, quaternion *out) { *out = i->take_turn_delta(dt); }`
#[no_mangle]
pub unsafe extern "C" fn char_motion_cb_turn_delta(i: *mut u8, dt: f32, out: *mut [f32; 4]) {
    extern "C" { fn rs_ci_take_turn_delta(ci: *mut u8, out: *mut [f32; 4], _unused: f32); }
    let mut t = [0f32; 4];
    rs_ci_take_turn_delta(i, &mut t, dt);
    *out = t;
}
