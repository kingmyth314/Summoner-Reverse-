//! The callbacks of modern/rust_ls_common.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_common`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_ls_common_cb_ai_add_move_to(Character *c, vector3 *goal, int layer, bool walk, int prio) { return c->ai.add_move_to(goal, layer, walk, prio); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_add_move_to(a0: *mut u8, a1: *mut u8, a2: i32, a3: bool, a4: i32) -> i32 {
    extern "C" { fn rs_ai_add_move_to(a0: *mut u8, a1: *mut u8, a2: i32, a3: bool, a4: i32) -> i32; }
    rs_ai_add_move_to(a0.wrapping_offset(0x348), a1, a2, a3, a4)
}

/// `int rs_ls_common_cb_ai_add_move_to_timed(Character *c, vector3 *pos, int layer, float t, bool walk, int prio) { return c->ai.add_move_to_timed(pos, layer, t, walk, prio); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_add_move_to_timed(a0: *mut u8, a1: *mut u8, a2: i32, a3: f32, a4: bool, a5: i32) -> i32 {
    extern "C" { fn rs_ai_add_move_to_timed(a0: *mut u8, a1: *mut u8, a2: i32, a3: f32, a4: bool, a5: i32) -> i32; }
    rs_ai_add_move_to_timed(a0.wrapping_offset(0x348), a1, a2, a3, a4, a5)
}

/// `void rs_ls_common_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `int rs_ls_common_cb_ai_goal_add(Character *c, int type, int prio, int flags, int target, vector3 *pos, int layer, int spell, float f) { return c->ai.goal_add(type, prio, flags, target, pos, layer, spe`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_goal_add(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: i32, a5: *mut u8, a6: i32, a7: i32, a8: f32) -> i32 {
    extern "C" { fn rs_goals_doors_goal_add(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: i32, a5: *mut u8, a6: i32, a7: i32, a8: f32) -> i32; }
    rs_goals_doors_goal_add(a0.wrapping_offset(0x348), a1, a2, a3, a4, a5, a6, a7, a8)
}

/// `int rs_ls_common_cb_ai_goal_find(Character *c, int a, int type, int b, int d, int e, vector3 *pos, int layer, int spell) { return c->ai.goal_find(a, type, b, d, e, pos, layer, spell); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_goal_find(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: *mut u8, a7: i32, a8: i32) -> i32 {
    extern "C" { fn rs_goals_doors_goal_find(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: *mut u8, a7: i32, a8: i32) -> i32; }
    rs_goals_doors_goal_find(a0.wrapping_offset(0x348), a1, a2, a3, a4, a5, a6, a7, a8)
}

/// `void rs_ls_common_cb_ai_goal_remove(Character *c, int g) { c->ai.goal_remove(g); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_goal_remove(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_goals_doors_goal_remove(a0: *mut u8, a1: i32) -> bool; }
    rs_goals_doors_goal_remove(a0.wrapping_offset(0x348), a1);
}

/// `void rs_ls_common_cb_ai_goals_remove_unmarked(Character *c) { c->ai.goals_remove_unmarked(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_goals_remove_unmarked(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_goals_remove_unmarked(a0: *mut u8); }
    rs_goals_doors_goals_remove_unmarked(a0.wrapping_offset(0x348))
}

/// `bool rs_ls_common_cb_ai_has_goal_without_flag20(Character *c) { return c->ai.has_goal_without_flag20() == true; }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_has_goal_without_flag20(a0: *mut u8) -> bool {
    extern "C" { fn rs_goals_doors_has_goal_without_flag20(a0: *mut u8) -> bool; }
    rs_goals_doors_has_goal_without_flag20(a0.wrapping_offset(0x348))
}

/// `void rs_ls_common_cb_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `int rs_ls_common_cb_ai_set_combat_mode_goal(Character *c, bool on, int prio) { return c->ai.set_combat_mode_goal(on, prio); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_set_combat_mode_goal(a0: *mut u8, a1: bool, a2: i32) -> i32 {
    extern "C" { fn rs_ai_set_combat_mode_goal(a0: *mut u8, a1: bool, a2: i32) -> i32; }
    rs_ai_set_combat_mode_goal(a0.wrapping_offset(0x348), a1, a2)
}

/// `bool rs_ls_common_cb_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `const char *rs_ls_common_cb_cutscene_stringpool_add(const char *text) { return cutscene_script_stringpool.Add(text); }`: argument 1 = &cutscene_script_stringpool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_cutscene_stringpool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut cutscene_script_stringpool: u8; fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add(&raw mut cutscene_script_stringpool, a0)
}

/// `float rs_ls_common_cb_get_anim_time_left(Character *c, int anim) { return c->instance->get_anim_time_left(anim); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_get_anim_time_left(a0: *mut u8, a1: i32) -> f32 {
    extern "C" { fn rs_ci_get_anim_time_left(a0: *mut u8, a1: i32) -> f32; }
    rs_ci_get_anim_time_left((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1)
}

/// `const char *rs_ls_common_cb_level_stringpool_add(const char *text) { return level_script_stringpool.Add(text); }`: argument 1 = &level_script_stringpool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_level_stringpool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut level_script_stringpool: u8; fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add(&raw mut level_script_stringpool, a0)
}

/// `int rs_ls_common_cb_savegame_get_visit_count(int level) { return savegame_state.get_visit_count(level); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_savegame_get_visit_count(a0: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_visit_count(a0: *mut u8, a1: i32) -> i32; }
    rs_ls_core_get_visit_count(&raw mut savegame_state, a0)
}

/// `void rs_ls_common_cb_savegame_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_savegame_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_ls_common_cb_savegame_two_stage_set(bool a, bool b, lobj *l) { savegame_state.two_stage_set(a, b, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_savegame_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_ls_common_cb_set_state_weight(Character *c, int anim, float w) { c->instance->set_state_weight(anim, w); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_set_state_weight(a0: *mut u8, a1: i32, a2: f32) {
    extern "C" { fn rs_ci_set_state_weight(a0: *mut u8, a1: i32, a2: f32); }
    rs_ci_set_state_weight((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2)
}

/// `void rs_ls_common_cb_set_topic_available(const char *speaker, const char *topic, bool on) { conversation_db.set_topic_available(speaker, topic, on); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `void rs_ls_common_cb_ai_group_create(Character *c) { ai_group_create(c); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_ai_group_create(a0: *mut u8) {
    extern "C" { fn rs_ai_group_create(a0: *mut u8) -> *mut u8; }
    rs_ai_group_create(a0);
}

/// `void rs_ls_common_cb_conversation_begin(const char *name, Character *c) { conversation_begin(name, c); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_conversation_begin(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_conversation_begin(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_conversation_begin(a0, a1);
}

/// `void rs_ls_common_cb_file_make_path(int path, const char *name, char *out) { file_make_path(path, name, out); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_vfile_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) -> *mut u8; }
    rs_vfile_file_make_path(a0, a1, a2);
}

/// `void rs_ls_common_cb_kill(Character *c, int id) { c->kill(id); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_kill(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_char_harm_kill(a0: *mut u8, a1: i32) -> bool; }
    rs_char_harm_kill(a0, a1);
}

/// `void rs_ls_common_cb_localize_remap_charset(char *text, int a) { localize_remap_charset(text, a); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_localize_remap_charset(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_localize_remap_charset(a0: *mut u8, a1: i32) -> *mut u8; }
    rs_localize_remap_charset(a0, a1);
}

/// `void rs_ls_common_cb_play_move(Character *c, move_info *m, float speed, bool a, bool b, bool hold) { c->play_move((int)(intptr_t)m, speed, a, b, hold); }`: argument 2: ptr to i32.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_play_move(a0: *mut u8, a1: *mut u8, a2: f32, a3: bool, a4: bool, a5: bool) {
    extern "C" { fn rs_char_motion_play_move(a0: *mut u8, a1: i32, a2: f32, a3: bool, a4: bool, a5: bool) -> i32; }
    rs_char_motion_play_move(a0, a1 as usize as i32, a2, a3, a4, a5);
}
