//! The callbacks of modern/rust_gameplay.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_gameplay`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use crate::glue::cfmt::{printf};

/// `void rs_gameplay_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool rs_gameplay_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void rs_gameplay_cb_ai_process_goals(Character *c) { c->ai.process_goals(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_process_goals(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_process_goals(a0: *mut u8); }
    rs_goals_doors_process_goals(a0.wrapping_offset(0x348))
}

/// `void rs_gameplay_cb_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `void rs_gameplay_cb_ai_reset_party_member(Character *c) { c->ai.reset_party_member(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_reset_party_member(a0: *mut u8) {
    extern "C" { fn rs_ai_reset_party_member(a0: *mut u8); }
    rs_ai_reset_party_member(a0.wrapping_offset(0x348))
}

/// `void rs_gameplay_cb_ai_set_combat_mode_goal(Character *c, bool on, int priority) { c->ai.set_combat_mode_goal(on, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_set_combat_mode_goal(a0: *mut u8, a1: bool, a2: i32) {
    extern "C" { fn rs_ai_set_combat_mode_goal(a0: *mut u8, a1: bool, a2: i32) -> i32; }
    rs_ai_set_combat_mode_goal(a0.wrapping_offset(0x348), a1, a2);
}

/// `void rs_gameplay_cb_camera_reset_default() { game_camera.reset_default(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_reset_default() {
    extern "C" { static mut game_camera: u8; fn rs_camera_reset_default(a0: *mut u8); }
    rs_camera_reset_default(&raw mut game_camera)
}

/// `void rs_gameplay_cb_camera_resume_follow() { game_camera.resume_follow(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_resume_follow() {
    extern "C" { static mut game_camera: u8; fn rs_camera_resume_follow(a0: *mut u8); }
    rs_camera_resume_follow(&raw mut game_camera)
}

/// `void rs_gameplay_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `void rs_gameplay_cb_camera_sync_yaw_to_target() { game_camera.sync_yaw_to_target(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_sync_yaw_to_target() {
    extern "C" { static mut game_camera: u8; fn rs_camera_sync_yaw_to_target(a0: *mut u8); }
    rs_camera_sync_yaw_to_target(&raw mut game_camera)
}

/// `void rs_gameplay_cb_conversation_db_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_conversation_db_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `void rs_gameplay_cb_conversation_load_for_level(const char *level, const char *script) { conversation_active.load_for_level(level, script); }`: argument 1 = &conversation_active; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_conversation_load_for_level(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_load_for_level(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32; }
    rs_conversation_load_for_level(&raw mut conversation_active, a0, a1);
}

/// `void rs_gameplay_cb_conversation_reset_state() { conversation_active.reset_state(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_conversation_reset_state() {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_reset_state(a0: *mut u8); }
    rs_conversation_reset_state(&raw mut conversation_active)
}

/// `void rs_gameplay_cb_gr_set_color_loading_bar() { gr_set_color_ptr(&ui_color_loading_bar); }`: argument 1 = &ui_color_loading_bar.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_gr_set_color_loading_bar() {
    extern "C" { static mut ui_color_loading_bar: u8;  }
    #[inline(always)]
    unsafe fn rs_gr2d_set_color_ptr(a0: *mut u8) { crate::gr2d::rs_gr2d_set_color_ptr(a0.cast_const().cast()) }
    rs_gr2d_set_color_ptr(&raw mut ui_color_loading_bar)
}

/// `void rs_gameplay_cb_inc_visit_count(int level) { savegame_state.inc_visit_count(level); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_inc_visit_count(a0: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_inc_visit_count(a0: *mut u8, a1: i32); }
    rs_ls_core_inc_visit_count(&raw mut savegame_state, a0)
}

/// `void rs_gameplay_cb_level_free_s3d() { level_free_s3d(&level_s3d); }`: argument 1 = &level_s3d.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_level_free_s3d() {
    extern "C" { static mut level_s3d: u8; fn rs_level_load_level_free_s3d(a0: *mut u8); }
    rs_level_load_level_free_s3d(&raw mut level_s3d)
}

/// `int rs_gameplay_cb_load_pending() { return savegame_state.load_pending(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_load_pending() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_load_pending(a0: *mut u8) -> i32; }
    rs_ls_core_load_pending(&raw mut savegame_state)
}

/// `int rs_gameplay_cb_pending_load_length() { return savegame_state.pending_load_length(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_pending_load_length() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_pending_load_length(a0: *mut u8) -> i32; }
    rs_ls_core_pending_load_length(&raw mut savegame_state)
}

/// `void rs_gameplay_cb_read_automap_labels() { savegame_state.read_automap_labels(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_read_automap_labels() {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_read_automap_labels(a0: *mut u8) -> i32; }
    rs_ls_core_read_automap_labels(&raw mut savegame_state);
}

/// `void rs_gameplay_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_ui_bitmap_scaled(int bm, int x, int y) { ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ui_bitmap_scaled(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn rs_ui_core_ui_bitmap_scaled(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_ui_core_ui_bitmap_scaled(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}

/// `void rs_gameplay_cb_ui_poll_and_process_help(bool flag) { ui_poll_and_process(state_help_key_handler, flag); }`: argument 1 = &_Z22state_help_key_handleri; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ui_poll_and_process_help(a0: bool) {
    extern "C" { #[link_name = "rs_gameplay_state_help_key_handler"] fn _Z22state_help_key_handleri(key: i32); fn rs_level_load_ui_poll_and_process(a0: *mut u8, a1: bool) -> i32; }
    rs_level_load_ui_poll_and_process(_Z22state_help_key_handleri as *const () as *mut u8, a0);
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_gameplay.cpp is empty under
// `retired_gameplay`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `const char *rs_gameplay_cb_main_character_name() { return cur_character->instance->character->name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_main_character_name() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((((((((&raw const cur_character as i64)) as *const i64).read()) + 0x328) as *const i64).read()) + 0x40) as *const i64).read()) as *mut u8
}

/// `const char *rs_gameplay_cb_xstr_joined() { return XSTR("%s has joined the party!\n", 622); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_xstr_joined() -> *const u8 {
    extern "C" { static mut localize_strings: *const u8; }
    (&raw const localize_strings).add(622).read()
}

/// `void rs_gameplay_cb_levelrender_level_load() { levelrender_level_load(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_levelrender_level_load() {
    extern "C" { fn rs_render_scene_levelrender_level_load() -> i32; }
    rs_render_scene_levelrender_level_load();
}

/// `void rs_gameplay_cb_camera_snap_to_target(int a, int b) { game_camera.snap_to_target(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_snap_to_target(a: i32, b: i32) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(c: *mut u8, update_target: bool, full: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a != 0, b != 0)
}

/// `void rs_gameplay_cb_door_set_open(lobj *l, float t, int a, int b) { door_set_open(l, t, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_door_set_open(l: *mut u8, t: f32, a: i32, b: i32) {
    extern "C" { fn rs_goals_doors_door_set_open(l: *mut u8, close_delay: f32, force: bool, sound: bool) -> bool; }
    rs_goals_doors_door_set_open(l, t, a != 0, b != 0);
}

/// `void rs_gameplay_cb_gr_rect(int x, int y, int w, int h, float z) { gr_rect(x, y, w, h, gr_rect_mode, z); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, z: f32) {
    extern "C" { static mut gr_rect_mode: u32; fn rs_gr2d_rect(x: i32, y: i32, width: i32, height: i32, mode: u32, z: f32); }
    rs_gr2d_rect(x, y, w, h, gr_rect_mode, z)
}

/// `void rs_gameplay_cb_gr_string(int x, int y, const char *text, int font) { gr_string(x, y, (char *)text, font, gr_string_mode); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_gr_string(x: i32, y: i32, text: *const u8, font: i32) {
    extern "C" { static mut gr_string_mode: u32; fn rs_gr2d_string(x: i32, y: i32, s: *const u8, font: i32, mode: u32); }
    rs_gr2d_string(x, y, text, font, gr_string_mode)
}

/// `int rs_gameplay_cb_level_load_s3d(const char *name, int size) { return level_load_s3d((char *)name, &level_s3d, size); }`
/// level_load_s3d (modern/rust_level_load.cpp) owns the File object: constructed, passed, destroyed.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_level_load_s3d(name: *const u8, size: i32) -> i32 {
    extern "C" {
        static mut level_s3d: u8;
        fn rs_level_load_level_load_s3d(f: *mut u8, filename: *const u8, level: *mut u8, names_size: i32) -> i32;
    }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_File_ctor(f: *mut u8) { crate::file_objects::rs_file_objects_File_ctor(f.cast()) }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_File_dtor(f: *mut u8) { crate::file_objects::rs_file_objects_File_dtor(f.cast()) }
    let mut file = core::mem::MaybeUninit::<[u64; 0x118 / 8]>::uninit();
    let f = file.as_mut_ptr() as *mut u8;
    rs_file_objects_File_ctor(f);
    let r = rs_level_load_level_load_s3d(f, name, &raw mut level_s3d, size);
    rs_file_objects_File_dtor(f);
    r
}

/// `void rs_gameplay_cb_mp_level_start() { mp_level_start(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_mp_level_start() {
    extern "C" { fn _Z14mp_level_startv(); }
    _Z14mp_level_startv()
}

/// `void rs_gameplay_cb_mp_player_disconnected(int reason, int quit) { mp_player_disconnected(reason, quit); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_mp_player_disconnected(reason: i32, quit: i32) {
    extern "C" { fn _Z22mp_player_disconnectedib(reason: i32, quit: bool); }
    _Z22mp_player_disconnectedib(reason, quit != 0)
}

/// `void rs_gameplay_cb_mp_player_file_load(Character *c, const char *name) { mp_player_file_load(c, (char *)name); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_mp_player_file_load(c: *mut u8, name: *const u8) {
    extern "C" { fn _Z19mp_player_file_loadP9CharacterPKc(c: *mut core::ffi::c_void, name: *const core::ffi::c_char) -> i32; }
    _Z19mp_player_file_loadP9CharacterPKc(c.cast(), name.cast());
}

/// `void rs_gameplay_cb_mp_set_local_status(int status) { mp_set_local_status(status); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_mp_set_local_status(status: i32) {
    extern "C" { fn _Z19mp_set_local_statusi(status: i32); }
    _Z19mp_set_local_statusi(status)
}

/// `void rs_gameplay_cb_multi_do_frame() { multi_do_frame(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_multi_do_frame() {
    extern "C" { fn _Z14multi_do_framev(); }
    _Z14multi_do_framev()
}

/// `void rs_gameplay_cb_multi_process_client_status(mp_player *p, int status) { multi_process_client_status(p, status); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_multi_process_client_status(p: *mut u8, status: i32) {
    extern "C" { fn _Z27multi_process_client_statusP9mp_playerb(p: *mut core::ffi::c_void, status: bool); }
    _Z27multi_process_client_statusP9mp_playerb(p.cast(), status != 0)
}

/// `void rs_gameplay_cb_obj_deinit(obj *o) { o->deinit(); }`
/// Table slot 0 (obj::deinit).
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_obj_deinit(o: *mut u8) {
    let vt = *(o as *const *const unsafe extern "C" fn(*mut u8));
    (*vt)(o)
}

/// `int rs_gameplay_cb_pathfinding_load_graph(const char *name) { return pathfinding_load_graph(name); }`
/// pathfinding_load_graph (modern/rust_path_assets.cpp) also reads a planted-fault key of the ini first: a check device, not carried over.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_pathfinding_load_graph(name: *const u8) -> i32 {
    extern "C" { fn rs_path_assets_pathfinding_load_graph(level_name: *const u8) -> i32; }
    rs_path_assets_pathfinding_load_graph(name)
}

/// `void rs_gameplay_cb_printf_releasing() { printf("Releasing from mark!\n"); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_printf_releasing() {
    printf!(c"Releasing from mark!\n".as_ptr());
}

/// `int rs_gameplay_cb_progress_set_callback(bool loading_screen, int num_steps, bool abortable) { return progress_set_callback(loading_screen ? LoadingScreenDraw : NULL, num_steps, abortable); }`
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_progress_set_callback(loading_screen: bool, num_steps: i32, abortable: bool) -> i32 {
    extern "C" {
        fn rs_gameplay_loading_screen_draw(step: i32, flags: i32);
        fn rs_ui_gadget_progress_set_callback(callback: *const u8, num_steps: i32, abortable: bool) -> i32;
    }
    let cb = if loading_screen { rs_gameplay_loading_screen_draw as *const u8 } else { core::ptr::null() };
    rs_ui_gadget_progress_set_callback(cb, num_steps, abortable)
}
