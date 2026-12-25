//! The callbacks of modern/rust_ls_iona.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_iona`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" void ls_iona_cb_camera_set_mode(int mode) { game_camera.set_mode(mode); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_set_mode(a0: i32) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_mode(a0: *mut u8, a1: i32); }
    rs_camera_set_mode(&raw mut game_camera, a0)
}

/// `extern "C" void ls_iona_cb_camera_set_target_cur_character() { game_camera.set_target(cur_character); }`: argument 1 = &game_camera; argument 2 = *(&cur_character).
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_set_target_cur_character() {
    extern "C" { static mut game_camera: u8; static mut cur_character: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, ((&raw mut cur_character)).cast::<*mut u8>().read())
}

/// `extern "C" void ls_iona_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_snap_to_target(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a0, a1)
}

/// `extern "C" void ls_iona_cb_character_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_character_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `extern "C" int ls_iona_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `extern "C" Character *ls_iona_cb_player_character(Player *p) { return living_from_handle(p->handle); }`: argument 1 = *(argument 1 + 0x14).
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_player_character(a0: *mut u8) -> *mut u8 {
    extern "C" { fn rs_living_from_handle(a0: i32) -> *mut u8; }
    rs_living_from_handle((a0.wrapping_offset(0x14)).cast::<i32>().read())
}

/// `extern "C" void ls_iona_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" int ls_iona_cb_set_topic_available(const char *speaker, const char *topic, bool available) { return conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) -> i32 {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2)
}

/// `extern "C" void ls_iona_cb_trigger_trip_cur_character(int *out_id, int *out_index) { level_trigger_trip(cur_character, out_id, out_index); }`: argument 1 = *(&cur_character); argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_trigger_trip_cur_character(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut cur_character: u8; fn rs_ls_common_level_trigger_trip(a0: *mut u8, a1: *mut u8, a2: *mut u8); }
    rs_ls_common_level_trigger_trip(((&raw mut cur_character)).cast::<*mut u8>().read(), a0, a1)
}

/// `extern "C" void ls_iona_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" int ls_iona_cb_action_kind(dialogue_action *a) { return a->kind; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_action_kind(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x8) as *const u32).read() as i64) as i32
}

/// `extern "C" const char *ls_iona_cb_action_name(dialogue_action *a) { return a->name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_action_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const u32).read() as i64) as *mut u8
}

/// `extern "C" item_info *ls_iona_cb_character_equipment(Character *c, int slot) { return c->equipment[slot]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_character_equipment(a0: *mut u8, a1: i32) -> *mut u8 {
    ((((a0 as i64) + ((a1 as u32 as i64) as i32 as i64) * 8 + 0x7c8) as *const i64).read()) as *mut u8
}

/// `extern "C" const char *ls_iona_cb_level_prev_filename() { return level_prev_filename; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_level_prev_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x40) as *mut u8
}

/// `extern "C" const char *ls_iona_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `extern "C" lobj *ls_iona_cb_lobj_at(int index) { return &lobjs[index]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_lobj_at(a0: i32) -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    (((((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) << 4) + ((((&raw const level_s3d as i64) + 0x40) as *const i64).read())) as *mut u8
}

/// `extern "C" vector3 *ls_iona_cb_lobj_pos(lobj *l) { return &l->pos; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_lobj_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x28) as *mut u8
}

/// `extern "C" Player *ls_iona_cb_party_first() { return party_list.next; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_party_first() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    ((((&raw const party_list as i64)) as *const i64).read()) as *mut u8
}

/// `extern "C" Player *ls_iona_cb_party_next(Player *p) { return p->next; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_party_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `extern "C" Player *ls_iona_cb_party_sentinel() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_party_sentinel() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `extern "C" Character *ls_iona_cb_tentacle_character(int i) { return tentacle_beast_tentacles[i].character; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_tentacle_character(a0: i32) -> *mut u8 {
    extern "C" { static mut tentacle_beast_tentacles: u8; }
    ((((&raw const tentacle_beast_tentacles as i64) + ((((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) << 5) + 0x88) as *const i64).read()) as *mut u8
}

/// `extern "C" const char *ls_iona_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `game_camera.cut_to_view_stub(pos, orient, distance, a, b);`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_cut_to_view_stub(pos: *mut u8, orient: *mut u8, distance: f32, a: f32, b: f32) {
    extern "C" { static mut game_camera: [u8; 696]; fn rs_camera_cut_to_view_stub(c: *mut u8, pos: *mut u8, orient: *mut u8, d: f32, a: f32, b: f32); }
    rs_camera_cut_to_view_stub((&raw mut game_camera).cast::<u8>(), pos, orient, distance, a, b)
}

/// `c->prop_tag = 0;`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_character_clear_prop_tag(c: *mut u8) {
    c.add(0x790).cast::<u32>().write(0);
}

/// `c->flags |= flags;`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_character_or_flags(c: *mut u8, flags: u32) {
    *c.add(0x340).cast::<u32>() |= flags;
}

/// `empty_frame_hook_40acc0();` (mp_stub.rs has it under its C++ name)
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_empty_frame_hook_40acc0() {
    extern "C" { #[link_name = "_Z23empty_frame_hook_40acc0v"] fn empty_frame_hook_40acc0(); }
    empty_frame_hook_40acc0()
}

/// `return item->type - item_types;`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_item_type_index(item: *const u8) -> i32 {
    extern "C" { static mut item_types: [u8; 170888]; }
    ((item.add(8).cast::<isize>().read() - (&raw const item_types).cast::<u8>() as isize) / 0x148) as i32
}

/// `return &obj_from_handle(handle)->pos;`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_obj_pos_from_handle(handle: i32) -> *mut u8 {
    extern "C" { fn rs_obj_from_handle(handle: i32) -> *mut u8; }
    rs_obj_from_handle(handle).wrapping_add(0x1c)
}

/// `level_info.entry_point = entry;`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_set_level_entry_point(entry: i32) {
    extern "C" { static mut level_info: [u8; 344]; }
    (&raw mut level_info).cast::<u8>().add(0x88).cast::<i32>().write(entry);
}

/// `titus.combat_enabled = on;`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_set_titus_combat_enabled(on: bool) {
    extern "C" { static mut titus: [u8; 1472]; }
    *(&raw mut titus).cast::<u8>().add(0xc) = on as u8;
}

/// `return _stricmp(a, b);`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_stricmp(a: *const u8, b: *const u8) -> i32 {
    extern "C" { fn _stricmp(a: *const u8, b: *const u8) -> i32; }
    _stricmp(a, b)
}

/// `tentacle_begin_sink(&tentacle_beast_tentacles[i], ms);`
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_tentacle_begin_sink(i: i32, ms: i32) {
    extern "C" { static mut tentacle_beast_tentacles: [u8; 1152]; fn rs_tentacle_begin_sink(t: *mut u8, ms: i32); }
    rs_tentacle_begin_sink((&raw mut tentacle_beast_tentacles).cast::<u8>().offset(i as isize * 0x120), ms)
}
