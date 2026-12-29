//! The callbacks of modern/rust_char_records.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_char_records`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt::{printf, sprintf};

/// `void char_records_ai_init(Character *c) { c->ai.init(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn char_records_ai_init(a0: *mut u8) {
    extern "C" { fn rs_ai_init(a0: *mut u8); }
    rs_ai_init(a0.wrapping_offset(0x348))
}

/// `int char_records_ai_load(Character *c, const ubyte *in) { return c->ai.load(in); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn char_records_ai_load(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_ai_load(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_ai_load(a0.wrapping_offset(0x348), a1)
}

/// `int char_records_ai_save(Character *c, ubyte *out) { return c->ai.save(out); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn char_records_ai_save(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_ai_save(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_ai_save(a0.wrapping_offset(0x348), a1)
}

/// `void char_records_ai_set_18(Character *c, int style) { c->ai.set_18(style); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn char_records_ai_set_18(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_ai_set_18(a0: *mut u8, a1: i32); }
    rs_ai_set_18(a0.wrapping_offset(0x348), a1)
}

/// `void char_records_ai_shutdown(Character *c) { c->ai.shutdown(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn char_records_ai_shutdown(a0: *mut u8) {
    extern "C" { fn rs_ai_shutdown(a0: *mut u8); }
    rs_ai_shutdown(a0.wrapping_offset(0x348))
}

/// `int char_records_bm_load(const char *name) { return bm_load(name, -1, -1); }`: argument 2 = 4294967295; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn char_records_bm_load(a0: *mut u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_bitmaps_load(a0: *mut u8, a1: i32, a2: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(a0.cast_const(), a1, a2) }
    rs_bitmaps_load(a0, -1, -1)
}

/// `void char_records_command_float() { process_command(ARG_FLOAT); }`: argument 1 = 16.
#[no_mangle]
pub unsafe extern "C" fn char_records_command_float() {
    extern "C" { fn rs_console_saves_process_command(a0: i32); }
    rs_console_saves_process_command(16)
}

/// `void char_records_item_page_in(int type, int slot) { item_page_in(type, slot, 0); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_records_item_page_in(a0: i32, a1: i32) {
    extern "C" { fn rs_shops_item_page_in(a0: i32, a1: i32, a2: i32) -> i32; }
    rs_shops_item_page_in(a0, a1, 0);
}

/// `void char_records_load_party_anims(char_info *info, int weapon_type, int summon) { characterinfo_load_party_anims(info, weapon_type, 1, summon); }`: argument 3 = 1; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn char_records_load_party_anims(a0: *mut u8, a1: i32, a2: i32) {
    extern "C" { fn rs_characterinfo_characterinfo_load_party_anims(a0: *mut u8, a1: i32, a2: bool, a3: i32); }
    rs_characterinfo_characterinfo_load_party_anims(a0, a1, true, a2)
}

/// `int char_records_mesh_tag(character_instance *ci, const char *name) { return ci->character->find_mesh_tag(name); }`: argument 1 = *(argument 1 + 0x40).
#[no_mangle]
pub unsafe extern "C" fn char_records_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag((a0.wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `void char_records_party_remove(Player *p) { party_remove_player(p, false); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_records_party_remove(a0: *mut u8) {
    extern "C" { fn rs_party_remove_player(a0: *mut u8, a1: bool); }
    rs_party_remove_player(a0, false)
}

/// `void char_records_replace_bitmap(int bm, const char *texture) { crw_bm_replace_file(bm, texture, -1); }`: argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn char_records_replace_bitmap(a0: i32, a1: *mut u8) {
    extern "C" { fn rs_bitmaps_replace_file(a0: i32, a1: *mut u8, a2: i32) -> i32; }
    rs_bitmaps_replace_file(a0, a1, -1);
}

/// `int char_records_save_get(const char *name) { return crw_save.get_int(4, name); }`: argument 1 = &savegame_state; argument 2 = 4; argument 3 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn char_records_save_get(a0: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, 4, a0)
}

/// `void char_records_save_set(const char *name, int value) { crw_save.set_int(4, name, value); }`: argument 1 = &savegame_state; argument 2 = 4; argument 3 = argument 1; argument 4 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn char_records_save_set(a0: *mut u8, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, 4, a0, a1)
}

/// `float char_records_summon_level(Character *c) { return c->get_skill(SKILL_SUMMON); }`: argument 2 = 27.
#[no_mangle]
pub unsafe extern "C" fn char_records_summon_level(a0: *mut u8) -> f32 {
    #[inline(always)]
    unsafe fn rs_char_harm_get_skill(a0: *mut u8, a1: i32) -> f32 { crate::char_harm::stats::rs_char_harm_get_skill(a0.cast(), a1) }
    rs_char_harm_get_skill(a0, 27)
}

/// `item_info *char_records_unequip(Character *c, int slot) { return crw_character_unequip_slot(c, slot, 1); }`: argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_records_unequip(a0: *mut u8, a1: i32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_character_unequip_slot(a0: *mut u8, a1: i32, a2: bool) -> *mut u8 { crate::party_inventory::rs_character_unequip_slot(a0, a1, a2).cast() }
    rs_character_unequip_slot(a0, a1, true)
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_char_records.cpp is empty under
// `retired_char_records`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `const char *char_records_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `ca_character *char_records_model(character_instance *ci) { return ci->character; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_model(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `int char_records_mp_difficulty() { return mp_game_difficulty; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_mp_difficulty() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x44) as *const u32).read() as i64) as i32
}

/// `int char_records_mp_num_players() { return mp_netgame_num_players; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_mp_num_players() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x3c) as *const u32).read() as i64) as i32
}

/// `const char *char_records_string(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_string(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `void char_records_sound_at(int sound, const vector3 *pos) { crw_sound_play_3d_at(sound, pos); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn char_records_sound_at(a0: i32, a1: *mut u8) {
    extern "C" { fn rs_game_sound_sound_play_3d_at(a0: i32, a1: *mut u8) -> i32; }
    rs_game_sound_sound_play_3d_at(a0, a1);
}

/// `void char_records_combat_set_owner(Character *c) { c->combat.set_owner(c); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_combat_set_owner(c: *mut u8) {
    extern "C" { fn rs_combat_set_owner(this: *mut u8, c: *mut u8); }
    rs_combat_set_owner(c.add(0x5a8), c)
}

/// `int char_records_attach_coffin(int handle) { return fx_attach_to_character(spells[0x24].misc_effect, handle, -1, -1, 1, 1); }`
/// spells[0x24].misc_effect is at +0x17e8 of the table.
#[no_mangle]
pub unsafe extern "C" fn char_records_attach_coffin(handle: i32) -> i32 {
    extern "C" { static mut spells: u8;  }
    #[inline(always)]
    unsafe fn rs_fx_fx_attach_to_character(effect: *const u8, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32 { crate::fx::rs_fx_fx_attach_to_character(effect.cast(), h, tag, source, a, b) }
    rs_fx_fx_attach_to_character(((&raw const spells).wrapping_add(0x17e8) as *const *const u8).read(), handle, -1, -1, true, true)
}

/// `void char_records_attach_vfx(const char *name, int handle, int summon) { set_current_mempool(summon ? &summon_mempool : &level_mempool); fx_attach_to_character(name, handle, -1, -1, 1, 0); set_current_mempool(NULL); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_attach_vfx(name: *const u8, handle: i32, summon: i32) {
    extern "C" {
        static mut summon_mempool: u8;
        static mut level_mempool: u8;
    }
    #[inline(always)]
    unsafe fn rs_allocators_set_current_mempool(pool: *mut u8) { crate::allocators::rs_allocators_set_current_mempool(pool.cast()) }
    #[inline(always)]
    unsafe fn rs_fx_fx_attach_to_character(effect: *const u8, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32 { crate::fx::rs_fx_fx_attach_to_character(effect.cast(), h, tag, source, a, b) }
    rs_allocators_set_current_mempool(if summon != 0 { &raw mut summon_mempool } else { &raw mut level_mempool });
    rs_fx_fx_attach_to_character(name, handle, -1, -1, true, false);
    rs_allocators_set_current_mempool(core::ptr::null_mut())
}

/// `void char_records_bone_world(Character *c, int bone, matrix *orient, vector3 *pos) { c->instance->get_bone_world_transform(bone, &c->orient, &c->pos, orient, pos); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_bone_world(c: *mut u8, bone: i32, orient: *mut u8, pos: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(ci: *mut u8, b: i32, inst_orient: *mut u8, inst_pos: *mut u8, out_orient: *mut u8, out_pos: *mut u8) { crate::character_instance::rs_ci_get_bone_world_transform(ci.cast(), b, inst_orient.cast(), inst_pos.cast(), out_orient.cast(), out_pos.cast()) }
    rs_ci_get_bone_world_transform(*(c.add(0x328) as *const *mut u8), bone, c.add(0x48), c.add(0x1c), orient, pos)
}

/// `void char_records_command_help() { sprintf(string_buffer, "Usage: %s [float]\nSets %s to the specified value.\n", "chance_gold", "Chance_to_drop_gold"); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_command_help() {
    extern "C" { static mut string_buffer: c_char;  }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(_text: *const c_char, _flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(_text.cast(), _flags) }
    sprintf!(&raw mut string_buffer, c"Usage: %s [float]\nSets %s to the specified value.\n".as_ptr(), c"chance_gold".as_ptr(), c"Chance_to_drop_gold".as_ptr());
    rs_engine_misc_print_to_console(&raw const string_buffer, 0)
}

/// `void char_records_command_status(float value) { sprintf(string_buffer, "%s is %f\n", "chance_gold", value); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_command_status(value: f32) {
    extern "C" { static mut string_buffer: c_char;  }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(_text: *const c_char, _flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(_text.cast(), _flags) }
    sprintf!(&raw mut string_buffer, c"%s is %f\n".as_ptr(), c"chance_gold".as_ptr(), value);
    rs_engine_misc_print_to_console(&raw const string_buffer, 0)
}

/// `void char_records_container_spawn_loot(int n, item_obj **items, int handle, float lock, const vector3 *pos) { crw_container_spawn_loot(n, items, handle, lock, pos); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_container_spawn_loot(n: i32, items: *mut u8, handle: i32, lock: f32, pos: *const u8) {
    extern "C" { fn _Z20container_spawn_lootiPP8item_objifPK7vector3(n: i32, items: *mut *mut core::ffi::c_void, handle: i32, lock: f32, pos: *const core::ffi::c_void); }
    _Z20container_spawn_lootiPP8item_objifPK7vector3(n, items.cast(), handle, lock, pos.cast())
}

/// `float char_records_heading(const matrix *m) { float p, b, h; m->extract_angles(&p, &b, &h); return h; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_heading(m: *const u8) -> f32 {
    #[inline(always)]
    unsafe fn rs_matrix_extract_angles(s: *const u8, p: *mut f32, b: *mut f32, h: *mut f32) { crate::matrix::rs_matrix_extract_angles(s.cast(), p, b, h) }
    let (mut p, mut b, mut h) = (0f32, 0f32, 0f32);
    rs_matrix_extract_angles(m, &mut p, &mut b, &mut h);
    h
}

/// `int char_records_hero_model_index(const char *name) { int i = hero_model_index(name); return i; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_hero_model_index(name: *const u8) -> i32 {
    extern "C" { fn rs_hero_model_index(name: *const u8) -> i32; }
    rs_hero_model_index(name)
}

/// `void char_records_hud_level_message(const char *name, int level) { char msg[80]; sprintf(msg, XSTR("%s gained level %d!", 321), name, level); crw_hud_show_message(msg); }`
/// The C++ buffer is 80 bytes (room for 0x400 here).
#[no_mangle]
pub unsafe extern "C" fn char_records_hud_level_message(name: *const c_char, level: i32) {
    extern "C" { static mut localize_strings: *const c_char; fn rs_ui_core_hud_show_message(text: *const c_char); }
    let mut msg = [0 as c_char; 0x400];
    sprintf!(msg.as_mut_ptr(), (&raw const localize_strings).add(321).read(), name, level);
    rs_ui_core_hud_show_message(msg.as_ptr())
}

/// `void char_records_hud_string(int id) { crw_hud_show_message(localize_strings[id]); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_hud_string(id: i32) {
    extern "C" { static mut localize_strings: *const c_char; fn rs_ui_core_hud_show_message(text: *const c_char); }
    rs_ui_core_hud_show_message((&raw const localize_strings).offset(id as isize).read())
}

/// `item_obj *char_records_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int n) { return crw_item_obj_spawn(item, pos, orient, n, -1, -1); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_item_spawn(item: *mut u8, pos: *const u8, orient: *const u8, n: i32) -> *mut u8 {
    extern "C" { fn rs_item_obj_spawn(item: *mut u8, pos: *const u8, orient: *const u8, cnt: i32, level_item: i32, layer: i32) -> *mut u8; }
    rs_item_obj_spawn(item, pos, orient, n, -1, -1)
}

/// `int char_records_light_create(const vector3 *pos, float atten, float r, float g, float b) { return attached_light_create_from_vfx(pos, 1.0f, atten, r, g, b); }`
/// attached_light_create_from_vfx(pos, intensity, range, r, g, b) passes 0 as the near range.
#[no_mangle]
pub unsafe extern "C" fn char_records_light_create(pos: *const u8, atten: f32, r: f32, g: f32, b: f32) -> i32 {
    extern "C" { fn rs_lights_attached_create(pos: *const u8, intensity: f32, range_near: f32, range_far: f32, r: f32, g: f32, b: f32) -> i32; }
    rs_lights_attached_create(pos, 1.0, 0.0, atten, r, g, b)
}

/// `void char_records_mp_broadcast_xp(Character *c, int xp) { crw_mp_broadcast_xp(c, xp); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_mp_broadcast_xp(c: *mut u8, xp: i32) {
    extern "C" { fn _Z15mp_broadcast_xpP9Characteri(c: *mut core::ffi::c_void, xp: i32); }
    _Z15mp_broadcast_xpP9Characteri(c.cast(), xp)
}

/// `int char_records_mp_local() { return mp_local_player ? (int)(mp_local_player->flags & 1) : -1; }`
/// flags is the player record's +0x18.
#[no_mangle]
pub unsafe extern "C" fn char_records_mp_local() -> i32 {
    extern "C" { static mut mp_local_player: *const u8; }
    let p = mp_local_player;
    if p.is_null() { -1 } else { (p.add(0x18) as *const i32).read() & 1 }
}

/// `void char_records_print_container(container *b, item_obj *first, Character *c) { if (crw_mode != CRW_REPLAY) printf("CONTAINER POS : (%f %f %f) (%f %f %f) (%f %f %f)\n", b->pos.x, b->pos.y, b->pos.z, first->pos.x, first->pos.y, first->pos.z, c->pos.x, c->pos.y, c->pos.z); }`
/// The position is an object's +0x1c. crw_mode (--rust-check's replay) does not exist here: always printed.
#[no_mangle]
pub unsafe extern "C" fn char_records_print_container(b: *mut u8, first: *mut u8, c: *mut u8) {
    let [p, q, r] = [b, first, c].map(|o| (o.add(0x1c) as *const [f32; 3]).read());
    printf!(c"CONTAINER POS : (%f %f %f) (%f %f %f) (%f %f %f)\n".as_ptr(), p[0], p[1], p[2], q[0], q[1], q[2], r[0], r[1], r[2]);
}

/// `void char_records_print_dropping() { if (crw_mode != CRW_REPLAY) printf("Dropping\n"); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_print_dropping() {
    printf!(c"Dropping\n".as_ptr());
}

/// `void char_records_print_medevan() { if (crw_mode != CRW_REPLAY) printf("No drop for Medevan Knights\n"); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_print_medevan() {
    printf!(c"No drop for Medevan Knights\n".as_ptr());
}

/// `void char_records_print_roll(int roll, int chance) { if (crw_mode != CRW_REPLAY) printf("Rolling %d %d\n", roll, chance); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_print_roll(roll: i32, chance: i32) {
    printf!(c"Rolling %d %d\n".as_ptr(), roll, chance);
}

/// `void char_records_print_slot(int slot, const char *name) { printf("%d %s\n", slot, name); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_print_slot(slot: i32, name: *const c_char) {
    printf!(c"%d %s\n".as_ptr(), slot, name);
}

/// `void char_records_reload_mesh(Character *c, int heavy) { crw_instance(c->instance)->character->reload_mesh(heavy); }`
/// The instance's +0x40 is its ca_character.
#[no_mangle]
pub unsafe extern "C" fn char_records_reload_mesh(c: *mut u8, heavy: i32) {
    extern "C" { fn rs_skeleton_reload_mesh(c: *mut u8, lod: i32); }
    let inst = *(c.add(0x328) as *const *const u8);
    rs_skeleton_reload_mesh(*(inst.add(0x40) as *const *mut u8), heavy)
}

/// `void char_records_replace_texture(Character *c, int slot, const char *texture) { crw_instance(c->instance)->character->replace_texture(slot, texture); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_replace_texture(c: *mut u8, slot: i32, texture: *const u8) {
    extern "C" { fn rs_skeleton_replace_texture(c: *mut u8, index: i32, file: *const u8); }
    let inst = *(c.add(0x328) as *const *const u8);
    rs_skeleton_replace_texture(*(inst.add(0x40) as *const *mut u8), slot, texture)
}

/// `void char_records_set_heading(matrix *m, float h) { m->set_from_angles(0.0f, 0.0f, h); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_set_heading(m: *mut u8, h: f32) {
    #[inline(always)]
    unsafe fn rs_matrix_set_from_angles(s: *mut u8, p: f32, b: f32, h: f32) { crate::matrix::rs_matrix_set_from_angles(s.cast(), p, b, h) }
    rs_matrix_set_from_angles(m, 0.0, 0.0, h)
}

/// `int char_records_split(int *lens, int *offsets, const char *text, int width) { return gr_split_str(lens, offsets, text, width, 5, 0, -1); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_split(lens: *mut i32, offsets: *mut i32, text: *const c_char, width: i32) -> i32 {
    extern "C" { fn rs_gr2d_split_str(len_array: *mut i32, offset_array: *mut i32, s: *const c_char, max_w: i32, max_lines: i32, ignore_char: c_char, font: i32) -> i32; }
    // text_size.rs: the lines of the original, or shorter ones when half the screen does not hold them
    let factor = crate::text_size::speech();
    let _size = crate::text_size::Scope::at(factor);
    let width = if factor == 1.0 { width } else { crate::text_size::scaled(width, factor).min(crate::gr2d::rs_gr2d_screen_width() / 2 - 30) };
    rs_gr2d_split_str(lens, offsets, text, width, 5, 0, -1)
}

/// `int char_records_timer_remaining(GameTimer *t) { return t->GetRemainingTime() + (cr_fault == 1 ? 1000 : 0); }`
#[no_mangle]
pub unsafe extern "C" fn char_records_timer_remaining(t: *mut u8) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_mem_time_gt_GetRemainingTime(t: *const u8) -> i32 { crate::mem_time::rs_mem_time_gt_GetRemainingTime(t.cast()) }
    rs_mem_time_gt_GetRemainingTime(t)
}

/// `void char_records_xp_gains(int species, short *level, float *hp, short *ap, int *points, int *cap) { xp_level_up_gains(species, level, hp, ap, points, cap); if (cr_fault == 2) *hp += 1.0f; }`
#[no_mangle]
pub unsafe extern "C" fn char_records_xp_gains(species: i32, level: *mut u8, hp: *mut u8, ap: *mut u8, points: *mut u8, cap: *mut u8) {
    extern "C" { fn rs_gameplay_xp_level_up_gains(species: i32, level: *mut u8, max_hp: *mut u8, max_ap: *mut u8, points: *mut u8, cap: *mut u8); }
    rs_gameplay_xp_level_up_gains(species, level, hp, ap, points, cap)
}

/// `const char *Character::hero_model_prefix()`: the C++ forwarder's symbol for other units' C++. The Rust answers an int, as the original does
/// (a pointer cut to 32 bits); the C++ sign-extends it, and the exe's data stays below 2 GB.
#[no_mangle]
pub unsafe extern "C" fn _ZN9Character17hero_model_prefixEv(c: *mut u8) -> *const u8 {
    extern "C" { fn rs_char_records_model_prefix(c: *mut u8) -> i32; }
    rs_char_records_model_prefix(c) as isize as *const u8
}

/// `void Character::init(int type, int info_index, const vector3 *pos, const matrix *orient, bool, int level)`: as above; the bool is not used.
#[no_mangle]
pub unsafe extern "C" fn _ZN9Character4initEiiPK7vector3PK6matrixbi(c: *mut u8, type_: i32, info_index: i32, pos: *const u8, orient: *const u8, _a: bool, level: i32) {
    extern "C" { fn rs_char_records_init(c: *mut u8, type_: i32, info_index: i32, pos: *const u8, orient: *const u8, level: i32); }
    rs_char_records_init(c, type_, info_index, pos, orient, level)
}
