//! The callbacks of modern/rust_conversation.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_conversation`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_conversation_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `void rs_conversation_cb_ai_goals_clear(Character *c) { c->ai.goals_clear(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_goals_clear(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_goals_clear(a0: *mut u8); }
    rs_goals_doors_goals_clear(a0.wrapping_offset(0x348))
}

/// `bool rs_conversation_cb_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool; }
    rs_ai_is_combat_e_or_sneak_attack(a0.wrapping_offset(0x348))
}

/// `bool rs_conversation_cb_ai_is_traveling_sub0(Character *c) { return c->ai.is_traveling_sub0(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_is_traveling_sub0(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_traveling_sub0(a0: *mut u8) -> bool; }
    rs_ai_is_traveling_sub0(a0.wrapping_offset(0x348))
}

/// `void rs_conversation_cb_camera_pop_state() { game_camera.pop_state(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_pop_state() {
    extern "C" { static mut game_camera: u8; fn rs_camera_pop_state(a0: *mut u8); }
    rs_camera_pop_state(&raw mut game_camera)
}

/// `void rs_conversation_cb_camera_push_state() { game_camera.push_state(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_push_state() {
    extern "C" { static mut game_camera: u8; fn rs_camera_push_state(a0: *mut u8); }
    rs_camera_push_state(&raw mut game_camera)
}

/// `void rs_conversation_cb_camera_resume_follow() { game_camera.resume_follow(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_resume_follow() {
    extern "C" { static mut game_camera: u8; fn rs_camera_resume_follow(a0: *mut u8); }
    rs_camera_resume_follow(&raw mut game_camera)
}

/// `void rs_conversation_cb_camera_set_follow_flags(bool a, bool b) { game_camera.set_follow_flags(a, b); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_set_follow_flags(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_follow_flags(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_set_follow_flags(&raw mut game_camera, a0, a1)
}

/// `float rs_conversation_cb_distance_between_edges(Character *c, Character *other) { return c->distance_between_edges(other, false, -1); }`: argument 3 = 0; argument 4 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_distance_between_edges(a0: *mut u8, a1: *mut u8) -> f32 {
    #[inline(always)]
    unsafe fn rs_char_motion_distance_between_edges(a0: *mut u8, a1: *mut u8, a2: bool, a3: i32) -> f32 { crate::char_motion::rs_char_motion_distance_between_edges(a0.cast(), a1.cast(), a2, a3) }
    rs_char_motion_distance_between_edges(a0, a1, false, -1)
}

/// `int rs_conversation_cb_first_visible_line() { return dialogue_text_box.first_visible_line(); }`: argument 1 = &dialogue_text_box.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_first_visible_line() -> i32 {
    extern "C" { static mut dialogue_text_box: u8; fn rs_dialogue_first_visible_line(a0: *mut u8) -> i32; }
    rs_dialogue_first_visible_line(&raw mut dialogue_text_box)
}

/// `int rs_conversation_cb_font_height() { return gr_get_font_height(-1); }`: argument 1 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_font_height() -> i32 {
    extern "C" { fn rs_gr2d_get_font_height(a0: i32) -> i32; }
    let _size = crate::text_size::Scope::at(crate::text_size::talk()); // text_size.rs
    rs_gr2d_get_font_height(-1)
}

/// `void rs_conversation_cb_interface_set_screen(int screen) { interface_set_screen(screen, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_interface_set_screen(a0: i32) {
    #[inline(always)]
    unsafe fn rs_ui_core_interface_set_screen(a0: i32, a1: *mut u8) { crate::ui_core::rs_ui_core_interface_set_screen(a0, a1.cast()) }
    rs_ui_core_interface_set_screen(a0, core::ptr::null_mut())
}

/// `int rs_conversation_cb_last_visible_line() { return dialogue_text_box.last_visible_line(); }`: argument 1 = &dialogue_text_box.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_last_visible_line() -> i32 {
    extern "C" { static mut dialogue_text_box: u8; fn rs_dialogue_last_visible_line(a0: *mut u8) -> i32; }
    rs_dialogue_last_visible_line(&raw mut dialogue_text_box)
}

/// `void rs_conversation_cb_print_to_console(const char *msg) { print_to_console(msg, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_print_to_console(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(a0.cast_const(), a1) }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `bool rs_conversation_cb_sg_has_data(int level, int slot) { return savegame_state.has_conversation_data(level, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_has_data(a0: i32, a1: i32) -> bool {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_has_conversation_data(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ls_core_has_conversation_data(&raw mut savegame_state, a0, a1)
}

/// `void rs_conversation_cb_sg_init_slot(int level, int slot, conversation_speaker *s) { savegame_state.init_conversation_slot(level, slot, s); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_init_slot(a0: i32, a1: i32, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_init_conversation_slot(a0: *mut u8, a1: i32, a2: i32, a3: *mut u8); }
    rs_ls_core_init_conversation_slot(&raw mut savegame_state, a0, a1, a2)
}

/// `float rs_conversation_cb_stopping_distance(Character *c) { return c->stopping_distance(NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_stopping_distance(a0: *mut u8) -> f32 {
    extern "C" { fn rs_char_motion_stopping_distance(a0: *mut u8, a1: *mut u8) -> f32; }
    rs_char_motion_stopping_distance(a0, core::ptr::null_mut())
}

/// `const char *rs_conversation_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `const char *rs_conversation_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `void rs_conversation_cb_status_effect_update_fx(int handle, int status) { status_effect_update_fx(handle, status); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_status_effect_update_fx(a0: i32, a1: i32) {
    extern "C" { fn rs_fx_status_effect_update_fx(a0: i32, a1: i32) -> i32; }
    rs_fx_status_effect_update_fx(a0, a1);
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `return c->ai.goal_find(mask, type, 0, 0, -1, 0, 0, 0x6c);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_goal_find(c: *mut u8, mask: i32, ty: i32) -> i32 {
    extern "C" { fn rs_goals_doors_goal_find(ai: *mut u8, mask: i32, ty: i32, a: i32, b: i32, c: i32, d: *const f32, e: i32, f: i32) -> i32; }
    rs_goals_doors_goal_find(c.add(0x348), mask, ty, 0, 0, -1, core::ptr::null(), 0, 0x6c)
}

/// `return ai_path_find(from, from_layer, to, to_layer, size, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_path_find(from: *mut u8, from_layer: i32, to: *mut u8, to_layer: i32, size: i32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_ai_path_find(from: *const u8, from_layer: i32, to: *mut u8, to_layer: i32, size: i32, cost_bias: f32) -> *mut u8 { crate::search::rs_ai_path_find(from.cast(), from_layer, to.cast(), to_layer, size, cost_bias).cast() }
    rs_ai_path_find(from, from_layer, to, to_layer, size, 0.0)
}

extern "C" { static mut game_camera: [u8; 696]; }

/// `return &game_camera.get_orient();` (eye_orient)
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_eye_orient() -> *const f32 {
    (&raw const game_camera).cast::<u8>().add(0x1c0).cast()
}

/// `return &game_camera.get_pos();` (eye_pos)
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_eye_pos() -> *const u8 {
    (&raw const game_camera).cast::<u8>().add(0x1b4)
}

/// `return &game_camera.view_pos;`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_view_pos() -> *mut u8 {
    (&raw mut game_camera).cast::<u8>().add(0x288)
}

/// `game_camera.view_orient.set_from_forward(*dir);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_view_orient_set_from_forward(dir: *const u8) {
    #[inline(always)]
    unsafe fn rs_matrix_set_from_forward(s: *mut u8, fwd: *const u8) { crate::matrix::rs_matrix_set_from_forward(s.cast(), fwd.cast()) }
    rs_matrix_set_from_forward((&raw mut game_camera).cast::<u8>().add(0x294), dir)
}

/// `return level_shopkeeper_find(name) != 0;`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_level_shopkeeper_find(name: *const u8) -> bool {
    #[inline(always)]
    unsafe fn rs_ls_common_level_shopkeeper_find(name: *const u8) -> *mut u8 { crate::ls_common::common::rs_ls_common_level_shopkeeper_find(name.cast()) }
    !rs_ls_common_level_shopkeeper_find(name).is_null()
}

/// `return pf_trace_edge_crossings(p, layer, *dest);` (the last argument by value: a copy)
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_pf_trace_edge_crossings(p: *const u8, layer: i32, dest: *const [u32; 3]) -> i32 {
    extern "C" { fn rs_pf_trace_edge_crossings(pos: *const u8, layer: i32, dest: *const [u32; 3]) -> i32; }
    let d = *dest;
    rs_pf_trace_edge_crossings(p, layer, &d)
}

extern "C" { static mut savegame_state: [u8; 7704]; }

/// `return savegame_state.get_speaker_bit(level, slot, s, kind);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_get_speaker_bit(level: i32, slot: i32, s: *const u8, kind: i32) -> i32 {
    extern "C" { fn rs_ls_core_get_speaker_bit(sg: *mut u8, level: i32, slot: i32, speaker: *const u8, kind: i32) -> i32; }
    rs_ls_core_get_speaker_bit((&raw mut savegame_state).cast::<u8>(), level, slot, s, kind)
}

/// `return savegame_state.get_topic_bit(level, slot, s, t, kind);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_get_topic_bit(level: i32, slot: i32, s: *const u8, t: *const u8, kind: i32) -> i32 {
    extern "C" { fn rs_ls_core_get_topic_bit(sg: *mut u8, level: i32, slot: i32, speaker: *const u8, topic: *const u8, kind: i32) -> i32; }
    rs_ls_core_get_topic_bit((&raw mut savegame_state).cast::<u8>(), level, slot, s, t, kind)
}

/// `savegame_state.set_speaker_bit(level, slot, s, kind, v, p);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_set_speaker_bit(level: i32, slot: i32, s: *const u8, kind: i32, v: bool, p: bool) {
    extern "C" { fn rs_ls_core_set_speaker_bit(sg: *mut u8, level: i32, slot: i32, speaker: *const u8, kind: i32, value: bool, propagate: bool); }
    rs_ls_core_set_speaker_bit((&raw mut savegame_state).cast::<u8>(), level, slot, s, kind, v, p)
}

/// `savegame_state.set_topic_bit(level, slot, s, t, kind, v, p);`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_set_topic_bit(level: i32, slot: i32, s: *const u8, t: *const u8, kind: i32, v: bool, p: bool) {
    extern "C" { fn rs_ls_core_set_topic_bit(sg: *mut u8, level: i32, slot: i32, speaker: *const u8, topic: *const u8, kind: i32, value: bool, propagate: bool); }
    rs_ls_core_set_topic_bit((&raw mut savegame_state).cast::<u8>(), level, slot, s, t, kind, v, p)
}

/// `DebugError("D:\\projects\\Summoner\\pccode\\levelscripts\\conversation.cpp", 305, "Unable to allocate space for conversation storage");`
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_storage_error() {
    use core::ffi::c_char;
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\levelscripts\\conversation.cpp".as_ptr(), 305,
                           c"Unable to allocate space for conversation storage".as_ptr())
}

/// `c->walk_to_point(*p, priority);` (the point by value: a copy)
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_walk_to_point(c: *mut u8, p: *const [u32; 3], priority: i32) {
    extern "C" { fn rs_char_motion_walk_to_point(c: *mut u8, p: *const [u32; 3], priority: i32); }
    let to = *p;
    rs_char_motion_walk_to_point(c, &to, priority)
}
