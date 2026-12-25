//! The callbacks of modern/rust_ls_wolong.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_wolong`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_ls_wolong_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `void rs_ls_wolong_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_camera_snap_to_target(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a0, a1)
}

/// `bool rs_ls_wolong_cb_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `void rs_ls_wolong_cb_dialogue_show_line(const char *text, int kind) { dialogue_show_line(text, kind, NULL); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_dialogue_show_line(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, a1, core::ptr::null_mut())
}

/// `int rs_ls_wolong_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void rs_ls_wolong_cb_interface_set_screen_0() { interface_set_screen(0, 0); }`: argument 1 = 0; argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_interface_set_screen_0() {
    #[inline(always)]
    unsafe fn rs_ui_core_interface_set_screen(a0: i32, a1: *mut u8) { crate::ui_core::rs_ui_core_interface_set_screen(a0, a1.cast()) }
    rs_ui_core_interface_set_screen(0, core::ptr::null_mut())
}

/// `void rs_ls_wolong_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_ls_wolong_cb_set_topic_available(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `void rs_ls_wolong_cb_snd_load(int handle) { snd_load(handle, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_snd_load(a0: i32) {
    extern "C" { fn _Z8snd_loadib(a0: i32, a1: bool) -> i32; }
    _Z8snd_loadib(a0, false);
}

/// `const char *rs_ls_wolong_cb_action_name(dialogue_action *action) { return action->name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_action_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const u32).read() as i64) as *mut u8
}

/// `unsigned rs_ls_wolong_cb_character_flags(Character *c) { return c->flags; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_character_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int rs_ls_wolong_cb_character_handle(Character *c) { return c->handle; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_character_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `int rs_ls_wolong_cb_character_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_character_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `Character *rs_ls_wolong_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `int rs_ls_wolong_cb_inventory_count(int slot) { return party_inventory[slot].count; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_inventory_count(a0: i32) -> i32 {
    extern "C" { static mut party_inventory: u8; }
    ((((&raw const party_inventory as i64) + (((a0 as u32 as i64) as i32 as i64) << 4)) as *const u32).read() as i64) as i32
}

/// `char *rs_ls_wolong_cb_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `char *rs_ls_wolong_cb_level_prev_filename() { return level_prev_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_level_prev_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x40) as *mut u8
}

/// `char *rs_ls_wolong_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `Character *rs_ls_wolong_cb_living_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_living_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `Character *rs_ls_wolong_cb_living_sentinel() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_living_sentinel() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `Player *rs_ls_wolong_cb_party_first() { return party_list.next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_party_first() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    ((((&raw const party_list as i64)) as *const i64).read()) as *mut u8
}

/// `Player *rs_ls_wolong_cb_party_sentinel() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_party_sentinel() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `int rs_ls_wolong_cb_player_handle(Player *p) { return p->handle; } // unchecked, as the C++ (NULL crashes here)`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `Player *rs_ls_wolong_cb_player_next(Player *p) { return p->next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `const char *rs_ls_wolong_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// The glue's `GameTimer rs_ls_wolong_wc_demilich_timer;` (constructed to -1 at start).
#[no_mangle]
pub static mut rs_ls_wolong_wc_demilich_timer: i32 = -1;

/// `*out = c->pos;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_character_pos(c: *const u8, out: *mut [u32; 3]) {
    *out = c.add(0x1c).cast::<[u32; 3]>().read();
}

/// `empty_frame_hook_40acc0();` (mp_stub.rs has it under its C++ name)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_empty_frame_hook() {
    extern "C" { #[link_name = "_Z23empty_frame_hook_40acc0v"] fn empty_frame_hook_40acc0(); }
    empty_frame_hook_40acc0()
}

/// `c->get_hit_by_spell(1, source, 0, 0, 7, 0, 0, false);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_get_hit_by_spell_cure(c: *mut u8, source: i32) {
    use core::ptr::null_mut;
    #[inline(always)]
    unsafe fn rs_char_harm_get_hit_by_spell(c: *mut u8, spell: i32, source: i32, pos: *mut u8, orient: *mut u8, source_type: i32, item: *mut u8, power: f32, preloaded: i32) { crate::char_harm::spell_hit::rs_char_harm_get_hit_by_spell(c.cast(), spell, source, pos.cast(), orient.cast(), source_type, item.cast(), power, preloaded) }
    rs_char_harm_get_hit_by_spell(c, 1, source, null_mut(), null_mut(), 7, null_mut(), 0.0, 0)
}

/// `party_inventory[slot].count = count;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_inventory_set_count(slot: i32, count: i32) {
    extern "C" { static mut party_inventory: [u8; 8336]; }
    (&raw mut party_inventory).cast::<u8>().offset(slot as isize * 0x10).cast::<i32>().write(count);
}

/// `return &item_types[index];`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_item_type_ptr(index: i32) -> *mut u8 {
    extern "C" { static mut item_types: [u8; 170888]; }
    (&raw mut item_types).cast::<u8>().offset(index as isize * 0x148)
}

/// `matrix orient; return navpoint_get_position(name, pos, &orient);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_navpoint_get_position(name: *const u8, pos: *mut u8) -> bool {
    #[inline(always)]
    unsafe fn rs_ls_common_navpoint_get_position(name: *const u8, pos: *mut u8, orient: *mut u8) -> bool { crate::ls_common::internal::rs_ls_common_navpoint_get_position(name.cast(), pos.cast(), orient.cast()) }
    let mut orient = core::mem::MaybeUninit::<[f32; 9]>::uninit();   // the C++'s local, written and not read
    rs_ls_common_navpoint_get_position(name, pos, orient.as_mut_ptr().cast())
}

/// `level_info.entry_point = entry;`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_set_level_entry_point(entry: i32) {
    extern "C" { static mut level_info: [u8; 344]; }
    (&raw mut level_info).cast::<u8>().add(0x88).cast::<i32>().write(entry);
}

/// `return snd_get_handle(name, 1.0f, 1.0f, 1.0f, 0, false);` (by its C++ name: the sound trace's entry)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_snd_get_handle(name: *const u8) -> i32 {
    extern "C" { #[link_name = "_Z14snd_get_handlePKcfffib"] fn snd_get_handle(name: *const u8, a: f32, b: f32, c: f32, d: i32, e: bool) -> i32; }
    snd_get_handle(name, 1.0, 1.0, 1.0, 0, false)
}

/// `snd_play(handle, 1.0f, 0, 0, 0);` (by its C++ name: the sound trace's entry)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_snd_play(handle: i32) {
    extern "C" { #[link_name = "_Z8snd_playiffii"] fn snd_play(handle: i32, volume: f32, pan: f32, a: i32, unused: i32) -> i32; }
    snd_play(handle, 1.0, 0.0, 0, 0);
}

/// `sprintf(buf, fmt, arg);`
#[no_mangle]
pub unsafe extern "C" fn rs_ls_wolong_cb_sprintf_s(buf: *mut core::ffi::c_char, fmt: *const core::ffi::c_char, arg: *const core::ffi::c_char) {
    crate::glue::cfmt::sprintf!(buf, fmt, arg);
}
