//! modern/rust_game_misc.cpp in Rust, for the builds that retire the module (`retired_game_misc`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use core::ptr::null_mut;
use crate::file_objects::FileReader;
use crate::glue::cfmt;

/// `void game_misc_cb_ai_attack_target(Character *a, Character *t) { a->ai.attack_target(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_attack_target(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_ai_attack_target(a0: *mut u8, a1: *mut u8); }
    rs_ai_attack_target(a0.wrapping_offset(0x348), a1)
}

/// `void game_misc_cb_ai_attack_target_sub10(Character *a, Character *t) { a->ai.attack_target_sub10(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_attack_target_sub10(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_ai_attack_target_sub10(a0: *mut u8, a1: *mut u8); }
    rs_ai_attack_target_sub10(a0.wrapping_offset(0x348), a1)
}

/// `void game_misc_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool game_misc_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void game_misc_cb_ai_net_attack_target(Character *a, Character *t) { a->ai.net_attack_target(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_net_attack_target(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_ai_net_attack_target(a0: *mut u8, a1: *mut u8); }
    rs_ai_net_attack_target(a0.wrapping_offset(0x348), a1)
}

/// `void game_misc_cb_char_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `void game_misc_cb_char_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_clear_action_anims(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(a0: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(a0.cast()) }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `item_info *game_misc_cb_character_unequip_slot(Character *c, int slot) { return character_unequip_slot(c, slot, 1); }`: argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_character_unequip_slot(a0: *mut u8, a1: i32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_character_unequip_slot(a0: *mut u8, a1: i32, a2: bool) -> *mut u8 { crate::party_inventory::rs_character_unequip_slot(a0, a1, a2).cast() }
    rs_character_unequip_slot(a0, a1, true)
}

/// `void game_misc_cb_cutscene_stringpool_reset() { cutscene_script_stringpool.Reset(); }`: argument 1 = &cutscene_script_stringpool.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_cutscene_stringpool_reset() {
    extern "C" { static mut cutscene_script_stringpool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_reset(a0: *mut u8) { crate::files::rs_files_sp_reset(a0.cast()) }
    rs_files_sp_reset(&raw mut cutscene_script_stringpool)
}

/// `int game_misc_cb_file_async_status() { return effect_stream_file.get_async_status(); }`: argument 1 = &effect_stream_file.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_async_status() -> i32 {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_get_async_status(a0: *mut u8) -> i32; }
    rs_vfile_File_get_async_status(&raw mut effect_stream_file)
}

/// `int game_misc_cb_file_close() { return effect_stream_file.close(); }`: argument 1 = &effect_stream_file.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_close() -> i32 {
    extern "C" { static mut effect_stream_file: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_close(a0: *mut u8) -> i32 { crate::vfile::rs_vfile_File_close(a0.cast()) }
    rs_vfile_File_close(&raw mut effect_stream_file)
}

/// `bool game_misc_cb_file_is_open() { return effect_stream_file.is_open(); }`: argument 1 = &effect_stream_file.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_is_open() -> bool {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_is_open(a0: *mut u8) -> bool; }
    rs_vfile_File_is_open(&raw mut effect_stream_file)
}

/// `int game_misc_cb_file_open(const char *name, int mode, int path) { return effect_stream_file.open(name, mode, path); }`: argument 1 = &effect_stream_file; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_open(a0: *mut u8, a1: i32, a2: i32) -> i32 {
    extern "C" { static mut effect_stream_file: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_open(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32) -> i32 { crate::vfile::rs_vfile_File_open(a0.cast(), a1.cast_const(), a2, a3) }
    rs_vfile_File_open(&raw mut effect_stream_file, a0, a1, a2)
}

/// `int game_misc_cb_file_seek(int pos, int origin) { return effect_stream_file.seek(pos, origin); }`: argument 1 = &effect_stream_file; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_seek(a0: i32, a1: i32) -> i32 {
    extern "C" { static mut effect_stream_file: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_seek(a0: *mut u8, a1: i32, a2: i32) -> i32 { crate::vfile::rs_vfile_File_seek(a0.cast(), a1, a2) }
    rs_vfile_File_seek(&raw mut effect_stream_file, a0, a1)
}

/// `int game_misc_cb_file_size() { return effect_stream_file.size(NULL, PATH_ANY); }`: argument 1 = &effect_stream_file; argument 2 = 0; argument 3 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_size() -> i32 {
    extern "C" { static mut effect_stream_file: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_size(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 { crate::vfile::rs_vfile_File_size(a0.cast(), a1.cast_const(), a2) }
    rs_vfile_File_size(&raw mut effect_stream_file, core::ptr::null_mut(), 9999999)
}

/// `int game_misc_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void game_misc_cb_mouse_get_pos() { #ifdef FIXED_BUILD exp_ws_mouse_tick(&game_mouse_x, &game_mouse_y, &game_mouse_z); #else mouse_get_pos(&game_mouse_x, &game_mouse_y, &game_mouse_z); #endif }`: argument 1 = &game_mouse_x; argument 2 = &game_mouse_y; argument 3 = &game_mouse_z.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mouse_get_pos() {
    extern "C" { static mut game_mouse_x: u8; static mut game_mouse_y: u8; static mut game_mouse_z: u8; fn _Z17exp_ws_mouse_tickPiS_S_(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32; }
    _Z17exp_ws_mouse_tickPiS_S_(&raw mut game_mouse_x, &raw mut game_mouse_y, &raw mut game_mouse_z);
}

/// `const char *game_misc_cb_action_name(dialogue_action *a) { return a->name; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_action_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const u32).read() as i64) as *mut u8
}

/// `int game_misc_cb_ai_target(Character *c) { return c->ai.target; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_target(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x3b0) as *const u32).read() as i64) as i32
}

/// `void game_misc_cb_apply_net_exchange(Character *a, int hit, int variant, int defence, int skill, bool special) { a->combat.apply_net_exchange(hit, variant, defence, skill, special); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_apply_net_exchange(a: *mut u8, hit: i32, variant: i32, defence: i32, skill: i32, special: bool) {
    extern "C" { fn rs_combat_apply_net_exchange(c: *mut u8, hit: i32, variant: i32, defence: i32, skill: i32, special: bool); }
    rs_combat_apply_net_exchange(a.wrapping_offset(0x5a8), hit, variant, defence, skill, special)
}

/// `void game_misc_cb_camera_target_cur_character() { game_camera.set_target(cur_character); game_camera.snap_to_target(1, 1); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_camera_target_cur_character() {
    extern "C" {
        static mut game_camera: u8;
        static mut cur_character: *mut u8;
        fn rs_camera_snap_to_target(c: *mut u8, update_target: bool, full: bool);
    }
    #[inline(always)]
    unsafe fn rs_camera_set_target(c: *mut u8, ch: *mut u8) { crate::camera::rs_camera_set_target(c.cast(), ch.cast()) }
    rs_camera_set_target(&raw mut game_camera, cur_character);
    rs_camera_snap_to_target(&raw mut game_camera, true, true)
}

/// `int game_misc_cb_char_cutscene_object(Character *c) { return c->cutscene_object; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_cutscene_object(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x744) as *const u32).read() as i64) as i32
}

/// `unsigned game_misc_cb_char_flags(Character *c) { return c->flags; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int game_misc_cb_char_handle(Character *c) { return c->handle; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `Character *game_misc_cb_char_live_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `void game_misc_cb_char_set_cutscene_object(Character *c, int v) { c->cutscene_object = v; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_set_cutscene_object(c: *mut u8, v: i32) {
    c.wrapping_offset(0x744).cast::<i32>().write(v)
}

/// `void game_misc_cb_char_set_flags(Character *c, unsigned v) { c->flags = v; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_set_flags(c: *mut u8, v: u32) {
    c.wrapping_offset(0x340).cast::<u32>().write(v)
}

/// `void game_misc_cb_char_set_skill(Character *c, int skill, int v) { c->skill[skill] = (ubyte)v; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_set_skill(c: *mut u8, skill: i32, v: i32) {
    c.wrapping_offset(0x678 + skill as isize).write(v as u8)
}

/// `int game_misc_cb_char_species(Character *c) { return c->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `navpoint *game_misc_cb_char_start_navpoint(Character *c) { return (navpoint *)c->start_navpoint; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_start_navpoint(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `int game_misc_cb_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `void game_misc_cb_container_deinit(container *c) { c->deinit(); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_container_deinit(c: *mut u8) {
    // a virtual function, slot 0 of the container's table
    let table = c.cast::<*const unsafe extern "C" fn(*mut u8)>().read();
    (*table)(c)
}

/// `Character *game_misc_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `bool game_misc_cb_cutscene_sequence_started() { return cutscene_sequence_started; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_cutscene_sequence_started() -> bool {
    extern "C" { static mut the_cutscene: u8; }
    ((((&raw const the_cutscene as i64) + 0x1794) as *const u8).read() as i64) as u8 != 0
}

/// `int game_misc_cb_file_read(void *buf, int len, int min_ver, int unused) { return effect_stream_file.read(buf, len, min_ver, unused); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_read(buf: *mut u8, len: i32, min_ver: i32, unused: i32) -> i32 {
    extern "C" { static mut effect_stream_file: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_read(f: *mut u8, buf: *mut u8, len: i32, min_ver: i32, unused: i32) -> i32 { crate::vfile::rs_vfile_File_read(f.cast(), buf.cast(), len, min_ver, unused) }
    rs_vfile_File_read(&raw mut effect_stream_file, buf, len, min_ver, unused)
}

/// `const char *game_misc_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `Character *game_misc_cb_living_sentinel() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_living_sentinel() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `lobj *game_misc_cb_lobjs() { return lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_lobjs() -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `int game_misc_cb_move_info_category(move_info *m) { return (char)m->category; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_move_info_category(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const i8).read() as i32 as u32 as i64) as i32
}

/// `void game_misc_cb_mp_broadcast_packet(ubyte *data, ushort size, bool skip) { mp_broadcast_packet(data, size, skip); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_broadcast_packet(data: *mut u8, size: u16, skip: bool) {
    extern "C" { #[link_name = "_Z19mp_broadcast_packetPhib"] fn target(data: *mut u8, size: i32, skip: bool); }
    target(data, size as i32, skip)
}

/// `void game_misc_cb_mp_broadcast_packet_buffered(ubyte *data, ushort size, bool skip) { mp_broadcast_packet_buffered(data, size, skip); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_broadcast_packet_buffered(data: *mut u8, size: u16, skip: bool) {
    extern "C" { #[link_name = "_Z28mp_broadcast_packet_bufferedPhib"] fn target(data: *mut u8, size: i32, skip: bool); }
    target(data, size as i32, skip)
}

/// `void game_misc_cb_mp_forward_cur_packet_buffered(void *from) { mp_forward_cur_packet_buffered(from); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_forward_cur_packet_buffered(from: *mut u8) {
    extern "C" { #[link_name = "_Z30mp_forward_cur_packet_bufferedPv"] fn target(from: *mut u8); }
    target(from)
}

/// `bool game_misc_cb_mp_is_client() { return MP_IS_CLIENT(); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_is_client() -> bool {
    super::world::mp_is_client()
}

/// `bool game_misc_cb_mp_is_host() { return MP_IS_HOST(); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_is_host() -> bool {
    super::world::mp_is_host()
}

/// `mp_player *game_misc_cb_mp_player_next(mp_player *p) { return p->next; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `unsigned game_misc_cb_mp_player_profile_flags(mp_player *p) { return p->profile_flags; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_player_profile_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x3c) as *const u32).read() as i64) as i32
}

/// `mp_player *game_misc_cb_mp_player_sentinel() { return &mp_player_list; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_player_sentinel() -> *mut u8 {
    extern "C" { static mut mp_player_list: u8; }
    (&raw const mp_player_list as i64) as *mut u8
}

/// `void game_misc_cb_mp_player_set_profile_flags(mp_player *p, unsigned v) { p->profile_flags = v; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mp_player_set_profile_flags(p: *mut u8, v: u32) {
    p.wrapping_offset(0x3c).cast::<u32>().write(v)
}

/// `void game_misc_cb_multi_do_frame() { multi_do_frame(); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_multi_do_frame() {
    extern "C" { #[link_name = "_Z14multi_do_framev"] fn target(); }
    target()
}

/// `void game_misc_cb_multi_send_packet_buffered(ubyte *data, ushort size, bool flush) { multi_send_packet_buffered(data, size, NULL, flush); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_multi_send_packet_buffered(data: *mut u8, size: u16, flush: bool) {
    extern "C" { #[link_name = "_Z26multi_send_packet_bufferedPhiP9mp_playerb"] fn target(data: *mut u8, size: i32, to: *mut u8, flush: bool); }
    target(data, size as i32, null_mut(), flush)
}

/// `int game_misc_cb_num_lobjs() { return num_lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_num_lobjs() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x38) as *const u32).read() as i64) as i32
}

/// `void game_misc_cb_packet_print(int t, int sent) { sprintf(string_buffer, "Packet type %d created %d time(s)\n", t, sent); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_packet_print(t: i32, sent: i32) {
    extern "C" { static mut string_buffer: u8; }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), c"Packet type %d created %d time(s)\n".as_ptr(), t, sent);
}

/// `int game_misc_cb_packet_sent(int t) { return mp_packet_table[t].sent; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_packet_sent(a0: i32) -> i32 {
    extern "C" { static mut mp_packet_table: u8; }
    ((((&raw const mp_packet_table as i64) + (((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 4) * 8 + 0x14) as *const u32).read() as i64) as i32
}

/// `void game_misc_cb_packet_sent_set(int t, int v) { mp_packet_table[t].sent = v; }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_packet_sent_set(t: i32, v: i32) {
    extern "C" { static mut mp_packet_table: u8; }
    (&raw mut mp_packet_table).wrapping_offset(t as isize * 0x28 + 0x14).cast::<i32>().write(v)
}

/// `void game_misc_cb_print_resetting(Character *t, Character *a) { printf("resetting %s to attack %s\n", t->name, a->name); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_print_resetting(t: *mut u8, a: *mut u8) {
    // Character::name = +0x308
    cfmt::printf!(c"resetting %s to attack %s\n".as_ptr(), t.wrapping_offset(0x308).cast::<c_char>(), a.wrapping_offset(0x308).cast::<c_char>());
}

/// `void game_misc_cb_repro_tick() { exp_repro_tick(); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_repro_tick() {
    extern "C" { #[link_name = "_Z14exp_repro_tickv"] fn exp_repro_tick(); }
    exp_repro_tick()
}

/// `void game_misc_cb_rotated(const vector3 *v, const matrix *m, vector3 *out) { *out = v->rotated(*m); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_rotated(v: *mut u8, m: *mut u8, out: *mut [f32; 3]) {
    extern "C" { fn rs_vq_v3_rotated(v: *mut u8, m: *mut u8, out: *mut [f32; 3]); }
    let mut r = [0.0f32; 3];   // the C++'s temporary
    rs_vq_v3_rotated(v, m, &mut r);
    *out = r;
}

/// `void game_misc_cb_skeleton_read(void *target, int size) { FileReader reader; reader.attach_memory(effect_stream_buffer, size); ((skeleton *)target)->read(&reader, NULL, -1); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_skeleton_read(target: *mut u8, size: i32) {
    extern "C" {
        static mut effect_stream_buffer: u8;
        fn rs_file_objects_FileReader_ctor(r: *mut FileReader);
        fn rs_vfile_FileReader_attach_memory(r: *mut FileReader, buf: *mut u8, size: i32);
        fn rs_skeleton_read(s: *mut u8, r: *mut FileReader, name: *mut u8, path_id: i32) -> bool;
    }
    let mut reader = core::mem::MaybeUninit::<FileReader>::zeroed();
    rs_file_objects_FileReader_ctor(reader.as_mut_ptr());
    rs_vfile_FileReader_attach_memory(reader.as_mut_ptr(), &raw mut effect_stream_buffer, size);
    rs_skeleton_read(target, reader.as_mut_ptr(), null_mut(), -1);
}

/// `void *game_misc_cb_vim_load(int size) { FileReader reader; reader.attach_memory(effect_stream_buffer, size); return vim_load_file(&reader, -1); }`
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_vim_load(size: i32) -> *mut u8 {
    extern "C" {
        static mut effect_stream_buffer: u8;
        fn rs_file_objects_FileReader_ctor(r: *mut FileReader);
        fn rs_vfile_FileReader_attach_memory(r: *mut FileReader, buf: *mut u8, size: i32);
        fn rs_skeleton_vim_load_file(r: *mut FileReader, bm: i32) -> *mut u8;
    }
    let mut reader = core::mem::MaybeUninit::<FileReader>::zeroed();
    rs_file_objects_FileReader_ctor(reader.as_mut_ptr());
    rs_vfile_FileReader_attach_memory(reader.as_mut_ptr(), &raw mut effect_stream_buffer, size);
    rs_skeleton_vim_load_file(reader.as_mut_ptr(), -1)
}
