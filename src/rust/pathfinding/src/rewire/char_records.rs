//! The callbacks of modern/rust_char_records.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_char_records`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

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
    extern "C" { fn rs_bitmaps_load(a0: *mut u8, a1: i32, a2: i32) -> i32; }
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
    extern "C" { fn rs_char_harm_get_skill(a0: *mut u8, a1: i32) -> f32; }
    rs_char_harm_get_skill(a0, 27)
}

/// `item_info *char_records_unequip(Character *c, int slot) { return crw_character_unequip_slot(c, slot, 1); }`: argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn char_records_unequip(a0: *mut u8, a1: i32) -> *mut u8 {
    extern "C" { fn rs_character_unequip_slot(a0: *mut u8, a1: i32, a2: bool) -> *mut u8; }
    rs_character_unequip_slot(a0, a1, true)
}
