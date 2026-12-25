//! The callbacks of modern/rust_ls_core.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_core`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_ls_core_cb_cam_get_state(uint *st) { game_camera.get_state(st); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cam_get_state(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_get_state(a0: *mut u8, a1: *mut u8); }
    rs_camera_get_state(&raw mut game_camera, a0)
}

/// `void rs_ls_core_cb_cam_reset_default() { game_camera.reset_default(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cam_reset_default() {
    extern "C" { static mut game_camera: u8; fn rs_camera_reset_default(a0: *mut u8); }
    rs_camera_reset_default(&raw mut game_camera)
}

/// `void rs_ls_core_cb_char_add_xp(Character *c, int xp) { c->add_xp(xp, 0, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_add_xp(a0: *mut u8, a1: i32) {
    #[inline(always)]
    unsafe fn rs_char_records_add_xp(a0: *mut u8, a1: i32, a2: bool, a3: bool) { crate::char_records::game::rs_char_records_add_xp(a0.cast(), a1, a2, a3) }
    rs_char_records_add_xp(a0, a1, false, false)
}

/// `void rs_ls_core_cb_char_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `void rs_ls_core_cb_char_ai_goals_clear(Character *c) { c->ai.goals_clear(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_goals_clear(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_goals_clear(a0: *mut u8); }
    rs_goals_doors_goals_clear(a0.wrapping_offset(0x348))
}

/// `bool rs_ls_core_cb_char_ai_is_mode(Character *c, int mode) { return c->ai.is_mode(mode, -1); }`: argument 1 = argument 1 + 0x348; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_is_mode(a0: *mut u8, a1: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, -1)
}

/// `void rs_ls_core_cb_char_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `void rs_ls_core_cb_char_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `void rs_ls_core_cb_dialogue_show_line(const char *buf) { dialogue_show_line(buf, 1, 0); }`: argument 2 = 1; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_dialogue_show_line(a0: *mut u8) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, 1, core::ptr::null_mut())
}

/// `void rs_ls_core_cb_hud_quest_updated() { hud_show_message(XSTR("Quest Journal Updated", 476)); }`: argument 1 = *(&localize_strings + 0xee0).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_hud_quest_updated() {
    extern "C" { static mut localize_strings: u8;  }
    #[inline(always)]
    unsafe fn rs_ui_core_hud_show_message(a0: *mut u8) { crate::ui_core::rs_ui_core_hud_show_message(a0.cast_const().cast()) }
    rs_ui_core_hud_show_message(((&raw mut localize_strings).wrapping_offset(0xee0)).cast::<*mut u8>().read())
}

/// `void rs_ls_core_cb_inv_add_type(int t, int count, int charges) { party_inventory_add_type(t, count, charges, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_add_type(a0: i32, a1: i32, a2: i32) {
    extern "C" { fn rs_party_inventory_add_type(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_party_inventory_add_type(a0, a1, a2, 1)
}

/// `void rs_ls_core_cb_inv_remove(int slot) { party_inventory_remove(slot, 1, 1); }`: argument 2 = 1; argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_remove(a0: i32) {
    extern "C" { fn rs_party_inventory_remove(a0: i32, a1: bool, a2: i32); }
    rs_party_inventory_remove(a0, true, 1)
}

/// `void rs_ls_core_cb_party_acquire_item(const char *name) { script_party_acquire_item(name, 1); }`: argument 2 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_party_acquire_item(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ls_common_script_party_acquire_item(a0: *mut u8, a1: i32) { crate::ls_common::common::rs_ls_common_script_party_acquire_item(a0.cast_const().cast(), a1) }
    rs_ls_common_script_party_acquire_item(a0, 1)
}

/// `void rs_ls_core_cb_print_to_console(const char *s) { print_to_console(s, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_print_to_console(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(a0.cast_const(), a1) }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `int rs_ls_core_cb_savegame_read(const char *filename, int slot) { return savegame_state.read(filename, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_savegame_read(a0: *mut u8, a1: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_read(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_console_saves_savegame_read(&raw mut savegame_state, a0, a1)
}

/// `int rs_ls_core_cb_savegame_write(const char *filename, const char *desc) { return savegame_state.write(filename, 0, desc); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = 0; argument 4 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_savegame_write(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_write(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8) -> i32; }
    rs_console_saves_savegame_write(&raw mut savegame_state, a0, 0, a1)
}

/// `void rs_ls_core_cb_set_topic_available(const char *topic, bool on) { conversation_db.set_topic_available(conversation_db.speaker->name, topic, on); }`: argument 1 = &conversation_db; argument 2 = *(*(&conversation_db + 0x408) + 0x10); argument 3 = argument 1; argument 4 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_set_topic_available(a0: *mut u8, a1: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, (((&raw mut conversation_db).wrapping_offset(0x408)).cast::<*mut u8>().read().wrapping_offset(0x10)).cast::<*mut u8>().read(), a0, a1);
}

/// `int rs_ls_core_cb_ambient_count() { return level_ambient_count; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_ambient_count() -> i32 {
    extern "C" { static mut level_ambient_count: u8; }
    ((((&raw const level_ambient_count as i64)) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_char_ai_target(Character *c) { return c->ai.target; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_target(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x3b0) as *const u32).read() as i64) as i32
}

/// `unsigned rs_ls_core_cb_char_flags(Character *c) { return c->flags; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_char_handle(Character *c) { return c->handle; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_char_level(Character *c) { return c->level; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_level(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x664) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `Character *rs_ls_core_cb_char_live_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `const char *rs_ls_core_cb_char_name_field(Character *c) { return c->name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_name_field(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x308) as *mut u8
}

/// `unsigned rs_ls_core_cb_char_obj_flags(Character *c) { return c->obj_flags; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_obj_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x94) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_char_species(Character *c) { return c->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `const char *rs_ls_core_cb_charinfo_name(int ci) { return char_infos[ci].name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_charinfo_name(a0: i32) -> *mut u8 {
    extern "C" { static mut char_infos: u8; }
    ((((&raw const char_infos as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x488)) as *const i64).read()) as *mut u8
}

/// `float rs_ls_core_cb_cont_lock(container *c) { return c->lock; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cont_lock(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x134) as *const f32).read()
}

/// `int rs_ls_core_cb_cont_num_items(container *c) { return c->num_items; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cont_num_items(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x128) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_cont_type(container *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cont_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `lobj *rs_ls_core_cb_door_lobj(int d) { return &lobjs[doors[d].lobj_index]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_door_lobj(a0: i32) -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((((((((&raw const level_s3d as i64) + 0xb0) as *const i64).read()) + (((a0 as u32 as i64) as i32 as i64) * 0x98)) as *const i32).read() as i64) + (((((((&raw const level_s3d as i64) + 0xb0) as *const i64).read()) + (((a0 as u32 as i64) as i32 as i64) * 0x98)) as *const i32).read() as i64) * 8) << 4) + ((((&raw const level_s3d as i64) + 0x40) as *const i64).read())) as *mut u8
}

/// `unsigned rs_ls_core_cb_door_state(int d) { return doors[d].state; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_door_state(a0: i32) -> i32 {
    extern "C" { static mut level_s3d: u8; }
    (((((((&raw const level_s3d as i64) + 0xb0) as *const i64).read()) + (((a0 as u32 as i64) as i32 as i64) * 0x98) + 0x54) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_inv_slot_count(int slot) { return party_inventory[slot].count; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_slot_count(a0: i32) -> i32 {
    extern "C" { static mut party_inventory: u8; }
    ((((&raw const party_inventory as i64) + (((a0 as u32 as i64) as i32 as i64) << 4)) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_item_count(item_obj *it) { return it->count; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_count(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0xb0) as *const u32).read() as i64) as i32
}

/// `container *rs_ls_core_cb_item_in_container(item_obj *it) { return it->in_container; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_in_container(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0xb8) as *const i64).read()) as *mut u8
}

/// `int rs_ls_core_cb_item_level_item(item_obj *it) { return it->level_item; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_level_item(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0xb4) as *const u32).read() as i64) as i32
}

/// `unsigned rs_ls_core_cb_item_type_flags(int i) { return item_types[i].flags; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_type_flags(a0: i32) -> i32 {
    extern "C" { static mut item_types: u8; }
    ((((&raw const item_types as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x148) + 0x98) as *const u16).read() as i64) as i32
}

/// `const char *rs_ls_core_cb_item_type_name(int i) { return item_types[i].name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_type_name(a0: i32) -> *mut u8 {
    extern "C" { static mut item_types: u8; }
    ((((&raw const item_types as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x148)) as *const i64).read()) as *mut u8
}

/// `lobj *rs_ls_core_cb_lc_object(int lc) { return lc_entries[lc].object; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_lc_object(a0: i32) -> *mut u8 {
    extern "C" { static mut lc_entries: u8; }
    ((((&raw const lc_entries as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x110)) as *const i64).read()) as *mut u8
}

/// `char *rs_ls_core_cb_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `char *rs_ls_core_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `unsigned rs_ls_core_cb_lobj_flags(lobj *o) { return o->flags; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_lobj_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x10) as *const u32).read() as i64) as i32
}

/// `const char *rs_ls_core_cb_lobj_name(lobj *o) { return o->name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_lobj_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `int rs_ls_core_cb_num_doors() { return num_doors; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_num_doors() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0xa8) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_num_item_types() { return num_item_types; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_num_item_types() -> i32 {
    extern "C" { static mut num_item_types: u8; }
    ((((&raw const num_item_types as i64)) as *const u32).read() as i64) as i32
}

/// `obj *rs_ls_core_cb_obj_end() { return &obj_active_list; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_obj_end() -> *mut u8 {
    extern "C" { static mut obj_active_list: u8; }
    (&raw const obj_active_list as i64) as *mut u8
}

/// `obj *rs_ls_core_cb_obj_first() { return obj_active_list.next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_obj_first() -> *mut u8 {
    extern "C" { static mut obj_active_list: u8; }
    ((((&raw const obj_active_list as i64) + 0x8) as *const i64).read()) as *mut u8
}

/// `obj *rs_ls_core_cb_obj_next(obj *o) { return o->next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_obj_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x8) as *const i64).read()) as *mut u8
}

/// `int rs_ls_core_cb_obj_type(obj *o) { return o->type; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_obj_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_player_handle(Player *p) { return p->handle; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `float rs_ls_core_cb_player_lent_max_hp(Player *p) { return p->lent_max_hp; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_lent_max_hp(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x190) as *const f32).read()
}

/// `Player *rs_ls_core_cb_player_next(Player *p) { return p->next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `int rs_ls_core_cb_player_skill_points(Player *p) { return p->skill_points; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_skill_points(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x194) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_so_handle(int so) { return script_objects[so].handle; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_so_handle(a0: i32) -> i32 {
    extern "C" { static mut script_objects: u8; }
    ((((&raw const script_objects as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x708) + 0x6dc) as *const u32).read() as i64) as i32
}

/// `int rs_ls_core_cb_so_suspended(int so) { return script_objects[so].suspended; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_so_suspended(a0: i32) -> i32 {
    extern "C" { static mut script_objects: u8; }
    ((((&raw const script_objects as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x708) + 0x6e0) as *const u8).read() as i64) as i32
}

/// `char *rs_ls_core_cb_string_buffer() { return string_buffer; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_string_buffer() -> *mut u8 {
    extern "C" { static mut string_buffer: u8; }
    (&raw const string_buffer as i64) as *mut u8
}

/// `const void *rs_ls_core_cb_thumb_pixels() { return saveload_thumbnail_pixels; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_thumb_pixels() -> *mut u8 {
    extern "C" { static mut saveload_thumbnail_pixels: u8; }
    (&raw const saveload_thumbnail_pixels as i64) as *mut u8
}

/// `void rs_ls_core_cb_party_remove_member(const char *name) { party_remove_member(name); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_party_remove_member(a0: *mut u8) {
    extern "C" { fn rs_party_remove_member(a0: *mut u8) -> bool; }
    rs_party_remove_member(a0);
}

/// `void rs_ls_core_cb_party_toggle_hold() { party_toggle_hold(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_party_toggle_hold() {
    extern "C" { fn rs_gameplay_party_toggle_hold() -> i32; }
    rs_gameplay_party_toggle_hold();
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

extern "C" {
    static mut ai_groups: [u8; 0x54 * 10];
    static mut automap_labels: [u8; 0x30 * 32];
    static mut containers: [u8; 0x138 * 40];
    static mut game_camera: [u8; 0x2b8];
    static mut item_types: [u8; 0x148 * 521];
    static mut lc_entries: [u8; 0x110 * 50];
    static mut level_ambients: [u8; 0x10 * 128];
    static mut level_display_names: [u8; 0x10 * 51];
    static mut level_effect_count: i32;
    static mut level_effects: [u8; 0x28 * 10];
    static mut level_items: [u8; 0x80 * 32];
    static mut living_list: [u8; 0x828];
    static mut living_list_inactive: [u8; 0x828];
    static mut navpoints: [u8; 0x30 * 750];
    static mut party_inventory: [u8; 0x10 * 521];
    static mut party_list: [u8; 0x1a0];
    static mut player_list_other: [u8; 0x1a0];
    static mut script_objects: [u8; 0x708 * 200];
}

/// `&array[i]`, for records of `size` bytes.
unsafe fn rec<const N: usize>(array: *mut [u8; N], i: i32, size: isize) -> *mut u8 {
    array.cast::<u8>().offset(i as isize * size)
}
/// `*(T *)(p + at)`, read and written.
unsafe fn rd<T: Copy>(p: *const u8, at: usize) -> T {
    p.add(at).cast::<T>().read()
}
unsafe fn wr<T>(p: *mut u8, at: usize, v: T) {
    p.add(at).cast::<T>().write(v)
}
/// A 4-byte pointer field (PTR32) of a relocated file format.
unsafe fn ptr32(p: *const u8, at: usize) -> *const u8 {
    rd::<u32>(p, at) as usize as *const u8
}
/// `o->obj_flags |= 1;` or `o->obj_flags &= ~1;`
unsafe fn obj_active(o: *mut u8, on: bool) {
    let f = rd::<u32>(o, 0x94);
    wr(o, 0x94, if on { f | 1 } else { f & !1 });
}
/// `o->deinit();` (virtual, the table's first function)
unsafe fn deinit(o: *mut u8) {
    let vt = o.cast::<*const unsafe extern "C" fn(*mut u8)>().read();
    (*vt)(o)
}

/// `*kind = a->kind; *value = a->value; *species = a->species; *flag = a->flag; return a->name;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_action(a: *const u8, kind: *mut i32, value: *mut i32, species: *mut i32, flag: *mut *const u8) -> *const u8 {
    *kind = rd(a, 8);
    *value = rd(a, 0xc);
    *species = rd(a, 0x10);
    *flag = ptr32(a, 4);
    ptr32(a, 0)
}

/// `if (pause) sound_emitter_pause(level_ambients[i].emitter); else sound_emitter_unpause(level_ambients[i].emitter);` (C++ names: the sound trace's entries)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_ambient_pause(i: i32, pause: bool) {
    extern "C" {
        #[link_name = "_Z19sound_emitter_pausei"] fn sound_emitter_pause(emitter: i32);
        #[link_name = "_Z21sound_emitter_unpausei"] fn sound_emitter_unpause(emitter: i32);
    }
    let emitter = rd::<i32>(rec(&raw mut level_ambients, i, 0x10), 0);
    if pause { sound_emitter_pause(emitter) } else { sound_emitter_unpause(emitter) }
}

/// `f(a);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_call_action_hook(f: usize, a: *mut u8) {
    core::mem::transmute::<usize, unsafe extern "C" fn(*mut u8)>(f)(a)
}

/// `return f(name);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_call_use_hook(f: usize, name: *const u8) -> i8 {
    core::mem::transmute::<usize, unsafe extern "C" fn(*const u8) -> i8>(f)(name)
}

/// `memcpy(state, src, sizeof(state)); game_camera.reset_default(); game_camera.set_state(state); game_camera.set_target(target); game_camera.mode = -1;
/// game_camera.set_mode(state[7]); game_camera.prev_mode = state[8]; game_camera.snap_to_target(1, 1);
/// if ((ubyte)~game_camera.flags & 1) { set_target(target); resume_follow(); sync_yaw_to_target(); snap_to_target(1, 1); }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cam_restore(src: *const [u32; 9], target: *mut u8) {
    extern "C" {
        fn rs_camera_reset_default(c: *mut u8);
        fn rs_camera_set_state(c: *mut u8, inp: *const u32);
        fn rs_camera_set_mode(c: *mut u8, m: i32);
        fn rs_camera_snap_to_target(c: *mut u8, update_target: bool, full: bool);
        fn rs_camera_resume_follow(c: *mut u8);
        fn rs_camera_sync_yaw_to_target(c: *mut u8);
    }
    #[inline(always)]
    unsafe fn rs_camera_set_target(c: *mut u8, ch: *mut u8) { crate::camera::rs_camera_set_target(c.cast(), ch.cast()) }
    let state = src.read_unaligned();
    let cam = (&raw mut game_camera).cast::<u8>();
    rs_camera_reset_default(cam);
    rs_camera_set_state(cam, state.as_ptr());
    rs_camera_set_target(cam, target);
    wr(cam, 0, -1i32); // mode
    rs_camera_set_mode(cam, state[7] as i32);
    wr(cam, 4, state[8]); // prev_mode
    rs_camera_snap_to_target(cam, true, true);
    if rd::<u32>(cam, 0xc) & 1 == 0 {
        rs_camera_set_target(cam, target);
        rs_camera_resume_follow(cam);
        rs_camera_sync_yaw_to_target(cam);
        rs_camera_snap_to_target(cam, true, true);
    }
}

/// `c->deinit();`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cont_deinit(c: *mut u8) {
    deinit(c)
}

/// `out[0] = c->pos.x; out[1] = c->pos.y; out[2] = c->pos.z;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cont_pos(c: *const u8, out: *mut [u32; 3]) {
    *out = rd(c, 0x1c);
}

/// `c->lock = v;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cont_set_lock(c: *mut u8, v: f32) {
    wr(c, 0x134, v)
}

/// `return &containers[ci];`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_container(ci: i32) -> *mut u8 {
    rec(&raw mut containers, ci, 0x138)
}

/// `vector3 pos; pos.x = p[0]; pos.y = p[1]; pos.z = p[2]; return container_obj_create(&pos, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_container_create(p: *const [u32; 3]) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_game_misc_container_obj_create(pos: *const [u32; 3], lock: f32) -> *mut u8 { crate::game_misc::gameseq::rs_game_misc_container_obj_create(pos.cast(), lock) }
    let pos = *p;
    rs_game_misc_container_obj_create(&pos, 0.0)
}

/// `if (on) c->obj_flags |= 1; else c->obj_flags &= ~1;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_container_set_active(c: *mut u8, on: bool) {
    obj_active(c, on)
}

/// `Crc32 crc; crc.init(); return crc.update(buf, len);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_crc32(buf: *const u8, len: i32) -> u32 {
    extern "C" { fn rs_files_crc_init(c: *mut u32); fn rs_files_crc_update(c: *mut u32, buf: *const u8, len: i32) -> u32; }
    let mut crc = 0u32;
    rs_files_crc_init(&mut crc);
    rs_files_crc_update(&mut crc, buf, len)
}

/// `*text = localize_string_or_invalid(level_display_names[i].text); return level_display_names[i].name;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_display_name(i: i32, text: *mut *const u8) -> *const u8 {
    extern "C" { fn rs_localize_string_or_invalid(p: *mut *mut u8) -> *mut u8; }
    let d = rec(&raw mut level_display_names, i, 0x10);
    *text = rs_localize_string_or_invalid(rd(d, 8));
    rd(d, 0)
}

/// `door_info *door = &level_s3d.door_records[d]; if (open) { l->pos = door->open_pos; door->open_orient.to_matrix_b(&l->orient); }
/// else { l->pos = door->closed_pos; door->closed_orient.to_matrix_b(&l->orient); }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_door_apply_pose(d: i32, l: *mut u8, open: bool) {
    extern "C" { static mut level_s3d: [u8; 0x170];  }
    #[inline(always)]
    unsafe fn rs_vq_q_to_matrix_b(s: *const u8, out: *mut u8) { crate::vecquat::rs_vq_q_to_matrix_b(s.cast(), out.cast()) }
    let door = rd::<*mut u8>((&raw const level_s3d).cast(), 0xb0).offset(d as isize * 0x98);
    let at = if open { 0x28 } else { 0xc };
    wr::<[u32; 3]>(l, 0x28, rd(door, at));
    rs_vq_q_to_matrix_b(door.add(at + 0xc), l.add(0x34));
}

/// `if (which == 0) door_set_open(l, -1.0f, 1, 1); else if (which == 1) door_set_closed(l); else door_toggle_state(l, 1);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_door_command(l: *mut u8, which: i32) {
    extern "C" {
        fn rs_goals_doors_door_set_open(l: *mut u8, close_delay: f32, force: bool, sound: bool) -> bool;
        fn rs_goals_doors_door_set_closed(l: *mut u8);
        fn rs_goals_doors_door_toggle_state(l: *mut u8, force: bool) -> bool;
    }
    match which {
        0 => { rs_goals_doors_door_set_open(l, -1.0, true, true); }
        1 => rs_goals_doors_door_set_closed(l),
        _ => { rs_goals_doors_door_toggle_state(l, true); }
    }
}

/// `lobj *l = 0; door_info *d; door_find_by_name(name, &l, &d); return l;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_door_find(name: *const u8) -> *mut u8 {
    extern "C" { fn rs_goals_doors_door_find_by_name(name: *const u8, out_lobj: *mut *mut u8, out_door: *mut *mut u8) -> i32; }
    let mut l = core::ptr::null_mut();
    let mut d = core::ptr::null_mut();
    rs_goals_doors_door_find_by_name(name, &mut l, &mut d);
    l
}

/// `return level_effects[level_effect_count].name;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_effect_name_slot() -> *mut u8 {
    rec(&raw mut level_effects, level_effect_count, 0x28)
}

/// `return lobj_from_index(face)->get_layer_n(0);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_face_layer(face: i32) -> i32 {
    extern "C" { fn rs_goals_doors_lobj_from_index(index: i32) -> *mut u8; fn rs_goals_doors_get_layer_n(l: *mut u8, n: i32) -> i32; }
    rs_goals_doors_get_layer_n(rs_goals_doors_lobj_from_index(face), 0)
}

/// `ai_group *g = &ai_groups[k]; *count = g->count; *leader = g->leader; *flags = g->flags; return g;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_group(k: i32, count: *mut i32, leader: *mut i32, flags: *mut u32) -> *mut u8 {
    let g = rec(&raw mut ai_groups, k, 0x54);
    *count = rd(g, 0);
    *leader = rd(g, 0x48);
    *flags = rd(g, 0x4c);
    g
}

/// `return ai_groups[k].members[i];`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_group_member(k: i32, i: i32) -> i32 {
    rec(&raw mut ai_groups, k, 0x54).add(4).cast::<i32>().offset(i as isize).read()
}

/// `g->flags = flags; g->timer.SetTimeout(0);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_group_set_flags(g: *mut u8, flags: u32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_mem_time_gt_SetTimeout(t: *mut u8, ms: i32) { crate::mem_time::rs_mem_time_gt_SetTimeout(t.cast(), ms) }
    wr(g, 0x4c, flags);
    rs_mem_time_gt_SetTimeout(g.add(0x50), 0)
}

/// `return party_inventory_find_type(&item_types[t]);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_find_type(t: i32) -> i32 {
    extern "C" { fn rs_party_inventory_find_type(t: *mut u8) -> i32; }
    rs_party_inventory_find_type(rec(&raw mut item_types, t, 0x148))
}

/// `*count = party_inventory[i].count; *charges = party_inventory[i].item->charges; return party_inventory[i].item->type->name;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_item(i: i32, count: *mut i32, charges: *mut i32) -> *const u8 {
    let slot = rec(&raw mut party_inventory, i, 0x10);
    *count = rd(slot, 0);
    let item = rd::<*const u8>(slot, 8);
    *charges = rd(item, 0x10);
    rd(rd::<*const u8>(item, 8), 0)
}

/// `party_inventory[slot].count = v;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_slot_set_count(slot: i32, v: i32) {
    wr(rec(&raw mut party_inventory, slot, 0x10), 0, v)
}

/// `it->deinit();`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_deinit(it: *mut u8) {
    deinit(it)
}

/// `item_get_display_name(buf, &item_types[t]);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_display_name(buf: *mut u8, t: i32) {
    #[inline(always)]
    unsafe fn rs_item_get_display_name(buf: *mut u8, t: *mut u8) { crate::items::rs_item_get_display_name(buf.cast(), t) }
    rs_item_get_display_name(buf, rec(&raw mut item_types, t, 0x148))
}

/// `return it->is_gold();` (int to bool)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_is_gold(it: *mut u8) -> bool {
    extern "C" { fn rs_item_obj_is_gold(it: *mut u8) -> i32; }
    rs_item_obj_is_gold(it) != 0
}

/// `matrix orient(vector3(1.0f, 0.0f, 0.0f), vector3(0.0f, 1.0f, 0.0f), vector3(0.0f, 0.0f, 1.0f)); vector3 pos = p[0..2];
/// return item_obj_spawn(item, &pos, &orient, num, -1, -1);` (the constructor stores the three vectors in this order)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_obj_spawn(item: *mut u8, p: *const [u32; 3], num: i32) -> *mut u8 {
    extern "C" { fn rs_item_obj_spawn(item: *mut u8, pos: *const [u32; 3], orient: *const [f32; 9], cnt: i32, level_item: i32, layer: i32) -> *mut u8; }
    let orient = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0f32];
    let pos = *p;
    rs_item_obj_spawn(item, &pos, &orient, num, -1, -1)
}

/// `out[0] = it->pos.x; out[1] = it->pos.y; out[2] = it->pos.z;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_pos(it: *const u8, out: *mut [u32; 3]) {
    *out = rd(it, 0x1c);
}

/// `if (on) it->obj_flags |= 1; else it->obj_flags &= ~1;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_set_active(it: *mut u8, on: bool) {
    obj_active(it, on)
}

/// `return (int)(it->item->type - item_types);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_type_index(it: *const u8) -> i32 {
    let ty = rd::<isize>(rd::<*const u8>(it, 0xa8), 8);
    ((ty - &raw const item_types as isize) / 0x148) as i32
}

/// `if (on) item_types[i].flags |= 1; else item_types[i].flags &= ~1;` (a word)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_item_type_set_flag0(i: i32, on: bool) {
    let t = rec(&raw mut item_types, i, 0x148);
    let f = rd::<u16>(t, 0x98);
    wr(t, 0x98, if on { f | 1 } else { f & !1 });
}

/// `xz[0] = l->x; xz[1] = l->z; *layer = l->layer; return l->text;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_label_get(l: *const u8, xz: *mut u32, layer: *mut i32) -> *const u8 {
    *xz = rd(l, 4);
    *xz.add(1) = rd(l, 8);
    *layer = rd(l, 0xc);
    l.add(0x10)
}

/// `automap_label *l = &automap_labels[index]; l->x = x; l->type = 1; l->z = z; l->layer = layer; strcpy(l->text, text);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_label_set(index: i32, x: f32, z: f32, layer: i32, text: *const u8) {
    extern "C" { fn strcpy(d: *mut u8, s: *const u8) -> *mut u8; }
    let l = rec(&raw mut automap_labels, index, 0x30);
    wr(l, 4, x);
    wr(l, 0, 1i32);
    wr(l, 8, z);
    wr(l, 0xc, layer);
    strcpy(l.add(0x10), text);
}

/// `lc_entries[lc].flags |= 1;` (a byte)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_lc_mark_flag(lc: i32) {
    *rec(&raw mut lc_entries, lc, 0x110).add(0x108) |= 1;
}

/// `*level = level_items[i].flag_level; return level_items[i].flag;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_level_item_flag(i: i32, level: *mut i32) -> *const u8 {
    let it = rec(&raw mut level_items, i, 0x80);
    *level = rd(it, 0x58);
    it.add(0x5c)
}

/// `return level_items[i].name;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_level_item_name(i: i32) -> *const u8 {
    rec(&raw mut level_items, i, 0x80)
}

/// `return living_entity_create(kind, ci, &vector3_zero, &identity_matrix, 1, 0, 0, a8, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_living_create(kind: i32, ci: i32, a8: i32) -> *mut u8 {
    extern "C" {
        static vector3_zero: [f32; 3];
        static identity_matrix: [f32; 9];
    }
    #[inline(always)]
    unsafe fn rs_living_entity_create(type_: i32, info_index: i32, pos: *const [f32; 3], orient: *const [f32; 9], a: bool, layer: i32, level: i32, unused: i32, placed: bool) -> *mut u8 { crate::characters::rs_living_entity_create(type_, info_index, pos.cast(), orient.cast(), a, layer, level, unused, placed) }
    rs_living_entity_create(kind, ci, &raw const vector3_zero, &raw const identity_matrix, true, 0, 0, a8, false)
}

/// `return list ? &living_list_inactive : &living_list;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_living_end(list: i32) -> *mut u8 {
    if list != 0 { (&raw mut living_list_inactive).cast() } else { (&raw mut living_list).cast() }
}

/// `return list ? living_list_inactive.live_next : living_list.live_next;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_living_first(list: i32) -> *mut u8 {
    rd(rs_ls_core_cb_living_end(list), 0x330)
}

/// `return &navpoints[n];`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_navpoint_rec(n: i32) -> *mut u8 {
    rec(&raw mut navpoints, n, 0x30)
}

/// `return party_count_item_by_name(item_types[t].name);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_party_count_item_type(t: i32) -> i32 {
    #[inline(always)]
    unsafe fn rs_ls_common_party_count_item_by_name(name: *const u8) -> i32 { crate::ls_common::common::rs_ls_common_party_count_item_by_name(name.cast()) }
    rs_ls_common_party_count_item_by_name(rd(rec(&raw mut item_types, t, 0x148), 0))
}

/// `party_member_join(name, 1, 0, 1, -1);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_party_member_join(name: *const u8) {
    #[inline(always)]
    unsafe fn rs_gameplay_party_member_join(name: *const u8, level: i32, leader: bool, place_at_start: bool, char_index: i32) -> *mut u8 { crate::gameplay::rs_gameplay_party_member_join(name.cast(), level, leader, place_at_start, char_index) }
    rs_gameplay_party_member_join(name, 1, false, true, -1);
}

/// `return list ? &player_list_other : &party_list;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_end(list: i32) -> *mut u8 {
    if list != 0 { (&raw mut player_list_other).cast() } else { (&raw mut party_list).cast() }
}

/// `return list ? player_list_other.next : party_list.next;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_first(list: i32) -> *mut u8 {
    rd(rs_ls_core_cb_player_end(list), 0)
}

/// `p->lent_max_hp = v;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_set_lent_max_hp(p: *mut u8, v: f32) {
    wr(p, 0x190, v)
}

/// `p->skill_cap = (int)xp_level_skill_cap(level);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_set_skill_cap(p: *mut u8, level: i32) {
    extern "C" { fn rs_gameplay_xp_level_skill_cap(level: i32) -> f32; }
    wr(p, 0x198, crate::glue::cvtt(rs_gameplay_xp_level_skill_cap(level) as f64))
}

/// `p->skill_points = v;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_player_set_skill_points(p: *mut u8, v: i32) {
    wr(p, 0x194, v)
}

/// `lobj_ray ray; lobj_hit hit; ray.start = r[0..2]; ray.dir = vector3(r[3], r[4], r[5]); ray._unk18 = r[6]; ray.flags = (int)flags[0];
/// ray.require_flags = flags[1]; ray.exclude_flags = flags[2]; lobj_raycast_all(&ray, &hit);
/// if (hit.num_hits != 0) { *t = hit.t; *face = hit.face; } return hit.num_hits;` (the constructor sets ray.min_radius to 0; the rest starts as 0 here)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_raycast(r: *const [u32; 7], flags: *const [u32; 3], t: *mut u32, face: *mut i32) -> i32 {
    #[inline(always)]
    unsafe fn rs_game_misc_lobj_raycast_all(ray: *mut u32, hit: *mut u32) { crate::game_misc::lobj::rs_game_misc_lobj_raycast_all(ray.cast(), hit.cast()) }
    let mut ray = [0u32; 19];
    let mut hit = [0u32; 11];
    ray[..7].copy_from_slice(&*r);
    ray[7..10].copy_from_slice(&*flags);
    rs_game_misc_lobj_raycast_all(ray.as_mut_ptr(), hit.as_mut_ptr());
    if hit[0] != 0 {
        *t = hit[1];
        *face = hit[9] as i32;
    }
    hit[0] as i32
}

/// `pos[0..2] = src->pos; src->orient.extract_angles(&p, &b, &h); *heading = h; return src->name;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_s3dnav(src: *const u8, pos: *mut [u32; 3], heading: *mut f32) -> *const u8 {
    #[inline(always)]
    unsafe fn rs_matrix_extract_angles(s: *const u8, p: *mut f32, b: *mut f32, h: *mut f32) { crate::matrix::rs_matrix_extract_angles(s.cast(), p, b, h) }
    let (mut p, mut b, mut h) = (0f32, 0f32, 0f32);
    *pos = rd(src, 0x2c);
    rs_matrix_extract_angles(src.add(8), &mut p, &mut b, &mut h);
    *heading = h;
    rd(src, 0)
}

/// `saveload_capture_thumbnail(); conversation_db.save_state();`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_save_prepare() {
    extern "C" { static mut conversation_db: [u8; 1552]; fn rs_saveload_capture_thumbnail(); fn rs_conversation_save_state(this: *mut u8); }
    rs_saveload_capture_thumbnail();
    rs_conversation_save_state((&raw mut conversation_db).cast())
}

/// `return savegame_state.read_info(filename, ln, sn, unk, t, desc, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_savegame_read_info(filename: *const u8, ln: *mut u8, sn: *mut u8, unk: *mut i32, t: *mut f32, desc: *mut u8) -> i32 {
    extern "C" {
        static mut savegame_state: [u8; 7704];
        fn rs_console_saves_savegame_read_info(sg: *mut u8, filename: *const u8, level_name: *mut u8, script_name: *mut u8, unk_a8: *mut i32,
                                               level_time_out: *mut f32, description: *mut u8, version: *mut i32) -> i32;
    }
    rs_console_saves_savegame_read_info((&raw mut savegame_state).cast(), filename, ln, sn, unk, t, desc, core::ptr::null_mut())
}

/// `level_music = music_find_by_name(name);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_set_level_music(name: *const u8) {
    extern "C" { static mut level_music: i32;  }
    #[inline(always)]
    unsafe fn rs_game_sound_music_find_by_name(name: *const u8) -> i32 { crate::game_sound::rs_game_sound_music_find_by_name(name.cast()) }
    level_music = rs_game_sound_music_find_by_name(name);
}

/// `script_object_resume(&script_objects[so]);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_so_resume(so: i32) {
    extern "C" { fn rs_ls_common_script_object_resume(so: *mut u8); }
    rs_ls_common_script_object_resume(rec(&raw mut script_objects, so, 0x708))
}

/// `script_objects[so].suspended = 1;` (a byte)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_so_set_suspended(so: i32) {
    wr(rec(&raw mut script_objects, so, 0x708), 0x6e0, 1u8)
}

/// `*level = script_objects[so].trigger_level; return script_objects[so].trigger;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_so_trigger(so: i32, level: *mut i32) -> *const u8 {
    let o = rec(&raw mut script_objects, so, 0x708);
    *level = rd(o, 0x6e4);
    o.add(0x6e8)
}

/// `switch (id) { case 352: return localize_strings[352]; case 469: ... case 475: ...; default: return localize_strings[476]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_xstr(id: i32) -> *const u8 {
    extern "C" { static mut localize_strings: [*const u8; 1000]; }
    localize_strings[match id {
        352 | 469..=475 => id as usize,
        _ => 476,
    }]
}

/// `return _stricmp(a, b);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_stricmp(a: *const u8, b: *const u8) -> i32 {
    extern "C" { fn _stricmp(a: *const u8, b: *const u8) -> i32; }
    _stricmp(a, b)
}

/// `return tolower(c);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_tolower(c: i32) -> i32 {
    extern "C" { fn tolower(c: i32) -> i32; }
    tolower(c)
}

use crate::glue::cfmt;
use core::ffi::c_char;

/// `printf("%s", f);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_printf(f: *const u8) {
    cfmt::printf!(c"%s".as_ptr(), f);
}

/// `printf(f, v);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_printf_i(f: *const c_char, v: i32) {
    cfmt::printf!(f, v);
}

/// `printf(f, a, b);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_printf_ii(f: *const c_char, a: i32, b: i32) {
    cfmt::printf!(f, a, b);
}

/// `printf("bit_flag = %u, byte_number = %d, data_pointers[%d(%s)].size = %d\n", index, byte, level, name, size);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_printf_set_bit(index: i32, byte: i32, level: i32, name: *const u8, size: i32) {
    cfmt::printf!(c"bit_flag = %u, byte_number = %d, data_pointers[%d(%s)].size = %d\n".as_ptr(), index, byte, level, name, size);
}

/// `printf(f, s, v);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_printf_si(f: *const c_char, s: *const u8, v: i32) {
    cfmt::printf!(f, s, v);
}

/// `printf(f, v);` (unsigned)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_printf_u(f: *const c_char, v: u32) {
    cfmt::printf!(f, v);
}

/// `return sprintf(b, f, v);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_sprintf_i(b: *mut c_char, f: *const c_char, v: i32) -> i32 {
    cfmt::sprintf!(b, f, v)
}

/// `return sprintf(b, f, s);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_sprintf_s(b: *mut c_char, f: *const c_char, s: *const u8) -> i32 {
    cfmt::sprintf!(b, f, s)
}

/// `return sprintf(b, f, s, v);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_sprintf_si(b: *mut c_char, f: *const c_char, s: *const u8, v: i32) -> i32 {
    cfmt::sprintf!(b, f, s, v)
}

/// `return sprintf(b, f, x, y);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_sprintf_ss(b: *mut c_char, f: *const c_char, x: *const u8, y: *const u8) -> i32 {
    cfmt::sprintf!(b, f, x, y)
}

/// `return sprintf(b, f, v, s);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_sprintf_us(b: *mut c_char, f: *const c_char, v: u32, s: *const u8) -> i32 {
    cfmt::sprintf!(b, f, v, s)
}
