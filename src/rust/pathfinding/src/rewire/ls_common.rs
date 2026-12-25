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
    #[inline(always)]
    unsafe fn rs_goals_doors_goal_find(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: *mut u8, a7: i32, a8: i32) -> i32 { crate::goals_doors::rs_goals_doors_goal_find(a0, a1, a2, a3, a4, a5, a6.cast_const().cast(), a7, a8) }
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
    extern "C" { static mut cutscene_script_stringpool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add(a0.cast(), a1.cast_const()) }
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
    extern "C" { static mut level_script_stringpool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add(a0.cast(), a1.cast_const()) }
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
    #[inline(always)]
    unsafe fn rs_ci_set_state_weight(a0: *mut u8, a1: i32, a2: f32) { crate::character_instance::rs_ci_set_state_weight(a0.cast(), a1, a2) }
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
    #[inline(always)]
    unsafe fn rs_char_motion_play_move(a0: *mut u8, a1: i32, a2: f32, a3: bool, a4: bool, a5: bool) -> i32 { crate::char_motion::rs_char_motion_play_move(a0.cast(), a1, a2, a3, a4, a5) }
    rs_char_motion_play_move(a0, a1 as usize as i32, a2, a3, a4, a5);
}

/// `int rs_ls_common_cb_cutscene_cur_sequence() { return cutscene_cur_sequence; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_cutscene_cur_sequence() -> i32 {
    extern "C" { static mut the_cutscene: u8; }
    ((((&raw const the_cutscene as i64) + 0x1790) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `void *rs_ls_common_cb_cutscene_data() { return (void *)cutscene_data; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_cutscene_data() -> *mut u8 {
    extern "C" { static mut the_cutscene: u8; }
    ((((&raw const the_cutscene as i64)) as *const i64).read()) as *mut u8
}

/// `const char *rs_ls_common_cb_cutscene_data_name(void *d) { return ((cutscene_entry *)d)->name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_cutscene_data_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `int rs_ls_common_cb_cutscene_path_id() { return cutscene_path_id; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_cutscene_path_id() -> i32 {
    extern "C" { static mut the_cutscene: u8; }
    ((((&raw const the_cutscene as i64) + 0x8) as *const u32).read() as i64) as i32
}

/// `door_info *rs_ls_common_cb_doors() { return doors; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_doors() -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0xb0) as *const i64).read()) as *mut u8
}

/// `lobj *rs_ls_common_cb_lobjs() { return lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_lobjs() -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `int rs_ls_common_cb_mp_game_difficulty() { return mp_game_difficulty; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_game_difficulty() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x44) as *const u32).read() as i64) as i32
}

/// `int rs_ls_common_cb_mp_netgame_host_level() { return mp_netgame_host_level; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_netgame_host_level() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x48) as *const u32).read() as i64) as i32
}

/// `int rs_ls_common_cb_mp_netgame_level() { return mp_netgame_level; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_netgame_level() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x30) as *const u32).read() as i64) as i32
}

/// `float rs_ls_common_cb_mp_netgame_level_scale() { return mp_netgame_level_scale; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_netgame_level_scale() -> f32 {
    extern "C" { static mut mp_netgame: u8; }
    (((&raw const mp_netgame as i64) + 0x68) as *const f32).read()
}

/// `int rs_ls_common_cb_num_doors() { return num_doors; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_num_doors() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0xa8) as *const u32).read() as i64) as i32
}

/// `void (*rs_ls_common_cb_script_cutscene_done_ptr())() { return script_cutscene_done; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_script_cutscene_done_ptr() -> *mut u8 {
    extern "C" { #[link_name = "rs_ls_common_script_cutscene_done"] fn _Z20script_cutscene_donev(); }
    _Z20script_cutscene_donev as *const () as *mut u8
}

/// `const char *rs_ls_common_cb_xstr(int id) { return XSTR("", id); }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `void rs_ls_common_cb_sound_emitter_delete(int e, int a) { sound_emitter_delete(e, a); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_sound_emitter_delete(a0: i32, a1: i32) {
    extern "C" { fn _Z20sound_emitter_deleteii(a0: i32, a1: i32) -> i32; }
    _Z20sound_emitter_deleteii(a0, a1);
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `inst->clear_action_anims(); inst->clear_state_anims(); c->update_locomotion_anim(); inst->process(0.0f, false, 0);`, inst = c->instance
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_anim_reset(c: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_char_motion_update_locomotion_anim(c: *mut u8) { crate::char_motion::rs_char_motion_update_locomotion_anim(c.cast()) }
    #[inline(always)]
    unsafe fn rs_ci_process(ci: *mut u8, frametime: f32, is_culled: bool, new_lod: i32) { crate::character_instance::rs_ci_process(ci.cast(), frametime, is_culled, new_lod) }
    let inst = c.add(0x328).cast::<*mut u8>().read();
    rs_ci_clear_action_anims(inst);
    rs_ci_clear_state_anims(inst);
    rs_char_motion_update_locomotion_anim(c);
    rs_ci_process(inst, 0.0, false, 0);
}

/// `if (which == 0) titus.combat_enabled = true; else if (which == 1) pyrul.combat_enabled = true; else machival.combat_enabled = true;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_boss_combat_enable(which: i32) {
    extern "C" { static mut titus: [u8; 1472]; static mut pyrul: [u8; 1456]; static mut machival: [u8; 880]; }
    let p = match which {
        0 => (&raw mut titus).cast::<u8>().add(0xc),
        1 => (&raw mut pyrul).cast::<u8>().add(0x10),
        _ => (&raw mut machival).cast::<u8>().add(4),
    };
    *p = 1;
}

/// `camera_reset_to_player(a);` (int to bool)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_camera_reset_to_player(a: i32) {
    extern "C" { fn rs_gameplay_camera_reset_to_player(snap: bool); }
    rs_gameplay_camera_reset_to_player(a != 0)
}

/// `return character_unequip_slot(c, slot, a);` (int to bool)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_character_unequip_slot(c: *mut u8, slot: i32, a: i32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_character_unequip_slot(c: *mut u8, slot: i32, update_model: bool) -> *mut u8 { crate::party_inventory::rs_character_unequip_slot(c, slot, update_model).cast() }
    rs_character_unequip_slot(c, slot, a != 0)
}

/// `return eax_save_props(path) ? true : false;` (by its C++ name: the sound trace's entry)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_eax_save_props(path: *const u8) -> bool {
    extern "C" { #[link_name = "_Z14eax_save_propsPKc"] fn eax_save_props(path: *const u8) -> i32; }
    eax_save_props(path) != 0
}

/// `fx_attach_to_character(name, h, -1, -1, 0, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_fx_attach_to_character(name: *const u8, h: i32) {
    #[inline(always)]
    unsafe fn rs_fx_fx_attach_to_character(effect: *const u8, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32 { crate::fx::rs_fx_fx_attach_to_character(effect.cast(), h, tag, source, a, b) }
    rs_fx_fx_attach_to_character(name, h, -1, -1, false, false);
}

/// `mp_change_level(entry);` (a stub in mp_stub.rs)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_change_level(entry: i32) {
    extern "C" { #[link_name = "_Z15mp_change_leveli"] fn mp_change_level(entry: i32); }
    mp_change_level(entry)
}

/// `return ((game_flags & 2) && mp_local_player && (mp_local_player->flags & 1)) ? true : false;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_is_host() -> bool {
    extern "C" { static mut game_flags: u32; static mut mp_local_player: *mut u8; }
    game_flags & 2 != 0 && !mp_local_player.is_null() && *mp_local_player.add(0x18).cast::<u32>() & 1 != 0
}

/// `mp_netgame.level = level;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_mp_set_netgame_level(level: i32) {
    extern "C" { static mut mp_netgame: [u8; 108]; }
    (&raw mut mp_netgame).cast::<u8>().add(0x30).cast::<i32>().write(level);
}

/// `o->deinit();` (virtual, the table's first function)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_obj_deinit(o: *mut u8) {
    let vt = o.cast::<*const unsafe extern "C" fn(*mut u8)>().read();
    (*vt)(o)
}

/// `party_inventory_remove(slot, a, b);` (a: int to bool)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_party_inventory_remove(slot: i32, a: i32, b: i32) {
    extern "C" { fn rs_party_inventory_remove(slot: i32, free_item: bool, sort_: i32); }
    rs_party_inventory_remove(slot, a != 0, b)
}

/// `return pf_trace_edge_crossings(pos, layer, *dest);` (the last argument by value: a copy)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_pf_trace_edge_crossings(pos: *const u8, layer: i32, dest: *const [u32; 3]) -> i32 {
    extern "C" { fn rs_pf_trace_edge_crossings(pos: *const u8, layer: i32, dest: *const [u32; 3]) -> i32; }
    let d = *dest;
    rs_pf_trace_edge_crossings(pos, layer, &d)
}

/// `return savegame_state.get_flag(level, name) ? true : false;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_savegame_get_flag(level: i32, name: *const u8) -> bool {
    extern "C" { static mut savegame_state: [u8; 7704]; fn rs_ls_core_get_flag(s: *mut u8, level: i32, name: *const u8) -> i32; }
    rs_ls_core_get_flag((&raw mut savegame_state).cast::<u8>(), level, name) != 0
}

/// `c->set_ai_active(on);` (bool to int)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_set_ai_active(c: *mut u8, on: bool) {
    #[inline(always)]
    unsafe fn rs_char_motion_set_ai_active(c: *mut u8, on: i32) { crate::char_motion::rs_char_motion_set_ai_active(c.cast(), on) }
    rs_char_motion_set_ai_active(c, on as i32)
}

/// `return snd_get_handle(sound, p1, p2, p3, 0, false);` (by its C++ name: the sound trace's entry)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_snd_get_handle(sound: *const u8, p1: f32, p2: f32, p3: f32) -> i32 {
    extern "C" { #[link_name = "_Z14snd_get_handlePKcfffib"] fn snd_get_handle(name: *const u8, a: f32, b: f32, c: f32, d: i32, e: bool) -> i32; }
    snd_get_handle(sound, p1, p2, p3, 0, false)
}

/// `return species_is_boss(s);` (bool to int)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_species_is_boss(s: i32) -> i32 {
    extern "C" { fn rs_species_is_boss(species: i32) -> bool; }
    rs_species_is_boss(s) as i32
}

/// `tf->ParseString(buf, n, '"', '"');`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_tf_parse_string(tf: *mut u8, buf: *mut u8, n: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(t: *mut u8, dest: *mut u8, size: i32, open_quote: i8, close_quote: i8) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest.cast(), size, open_quote, close_quote) }
    rs_parse_strings_ParseString(tf, buf, n, b'"' as i8, b'"' as i8);
}

/// `if (file == 1) for (;;) DebugError(".../script_internal.cpp", line, text); for (;;) DebugError(".../level_scripts_common.cpp", line, text);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_vsdk_error(file: i32, line: i32, text: *const core::ffi::c_char) {
    use core::ffi::c_char;
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    let name = if file == 1 {
        c"D:\\projects\\Summoner\\pccode\\levelscripts\\script_internal.cpp".as_ptr()
    } else {
        c"D:\\projects\\Summoner\\pccode\\levelscripts\\Scripts\\level_scripts_common.cpp".as_ptr()
    };
    loop {
        rs_mem_time_DebugError(name, line, text);
    }
}

/// `c->walk_to_point(*pos, prio);` (the point by value: a copy)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_common_cb_walk_to_point(c: *mut u8, pos: *const [u32; 3], prio: i32) {
    extern "C" { fn rs_char_motion_walk_to_point(c: *mut u8, p: *const [u32; 3], priority: i32); }
    let to = *pos;
    rs_char_motion_walk_to_point(c, &to, prio)
}
