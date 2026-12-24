//! The callbacks of modern/rust_hud.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_hud`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int hud_cb_ai_get_mode(void *c) { return AI_HM((Character *)c)->get_mode(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_ai_get_mode(a0: *mut u8) -> i32 {
    extern "C" { fn rs_ai_get_mode(a0: *mut u8) -> i32; }
    rs_ai_get_mode(a0.wrapping_offset(0x348))
}

/// `bool hud_cb_ai_is_combat_e_or_sneak_attack(void *c) { return AI_HM((Character *)c)->is_combat_e_or_sneak_attack(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool; }
    rs_ai_is_combat_e_or_sneak_attack(a0.wrapping_offset(0x348))
}

/// `bool hud_cb_ai_is_mode(void *c, int a, int b) { return AI_HM((Character *)c)->is_mode(a, b); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `int hud_cb_bm_get_num_frames(int bm) { return bm_get_num_frames(bm, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_bm_get_num_frames(a0: i32) -> i32 {
    extern "C" { fn rs_bitmaps_get_num_frames(a0: i32, a1: *mut u8) -> i32; }
    rs_bitmaps_get_num_frames(a0, core::ptr::null_mut())
}

/// `void hud_cb_camera_cycle_mode() { CAMERA_HM->cycle_mode(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_camera_cycle_mode() {
    extern "C" { static mut game_camera: u8; fn rs_camera_cycle_mode(a0: *mut u8) -> bool; }
    rs_camera_cycle_mode(&raw mut game_camera);
}

/// `void hud_cb_conversation_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_conversation_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `void hud_cb_hot_button_clear(int member, int slot) { SAVEGAME_HM->hot_button_clear(member, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_hot_button_clear(a0: i32, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_hot_button_clear(a0: *mut u8, a1: i32, a2: i32); }
    rs_ls_core_hot_button_clear(&raw mut savegame_state, a0, a1)
}

/// `void hud_cb_savegame_set_pending_load(const char *name, int n) { SAVEGAME_HM->set_pending_load(name, n); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_savegame_set_pending_load(a0: *mut u8, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_pending_load(a0: *mut u8, a1: *mut u8, a2: i32); }
    rs_ls_core_set_pending_load(&raw mut savegame_state, a0, a1)
}

/// `int hud_cb_camera_mode() { return game_camera.mode; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_camera_mode() -> i32 {
    extern "C" { static mut game_camera: u8; }
    ((((&raw const game_camera as i64)) as *const u32).read() as i64) as i32
}

/// `int hud_cb_camera_prev_mode() { return game_camera.prev_mode; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_camera_prev_mode() -> i32 {
    extern "C" { static mut game_camera: u8; }
    ((((&raw const game_camera as i64) + 0x4) as *const u32).read() as i64) as i32
}

/// `int hud_cb_char_ap(void *c) { return ((Character *)c)->ap; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_char_ap(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x662) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `unsigned hud_cb_char_flags(void *c) { return ((Character *)c)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `float hud_cb_char_hp(void *c) { return ((Character *)c)->hp; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_char_hp(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x65c) as *const f32).read()
}

/// `int hud_cb_char_species(void *c) { return ((Character *)c)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `void *hud_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `void *hud_cb_cur_summon() { return cur_summon; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_cur_summon() -> *mut u8 {
    extern "C" { static mut cur_summon: u8; }
    ((((&raw const cur_summon as i64)) as *const i64).read()) as *mut u8
}

/// `int hud_cb_lc_entry_count() { return lc_entry_count; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lc_entry_count() -> i32 {
    extern "C" { static mut lc_entry_count: u8; }
    ((((&raw const lc_entry_count as i64)) as *const u32).read() as i64) as i32
}

/// `unsigned hud_cb_lc_flags(int i) { return lc_entries[i].flags; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lc_flags(a0: i32) -> i32 {
    extern "C" { static mut lc_entries: u8; }
    ((((&raw const lc_entries as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x110) + 0x108) as *const u8).read() as i64) as i32
}

/// `int hud_cb_lc_gold(int i) { return lc_entries[i].gold; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lc_gold(a0: i32) -> i32 {
    extern "C" { static mut lc_entries: u8; }
    ((((&raw const lc_entries as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x110) + 0x10c) as *const u32).read() as i64) as i32
}

/// `void *hud_cb_lc_object(int i) { return lc_entries[i].object; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lc_object(a0: i32) -> *mut u8 {
    extern "C" { static mut lc_entries: u8; }
    ((((&raw const lc_entries as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x110)) as *const i64).read()) as *mut u8
}

/// `void *hud_cb_lobj(int i) { return &lobjs[i]; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lobj(a0: i32) -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    (((((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) << 4) + ((((&raw const level_s3d as i64) + 0x40) as *const i64).read())) as *mut u8
}

/// `float *hud_cb_lobj_bbox_max(void *l) { return &((lobj *)l)->bbox_max.x; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lobj_bbox_max(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x70) as *mut u8
}

/// `float *hud_cb_lobj_bbox_min(void *l) { return &((lobj *)l)->bbox_min.x; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lobj_bbox_min(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x64) as *mut u8
}

/// `float *hud_cb_lobj_centre(void *l) { return &((lobj *)l)->centre.x; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lobj_centre(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x58) as *mut u8
}

/// `unsigned hud_cb_lobj_flags(void *l) { return ((lobj *)l)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lobj_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x10) as *const u32).read() as i64) as i32
}

/// `float *hud_cb_lobj_pos(void *l) { return &((lobj *)l)->pos.x; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_lobj_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x28) as *mut u8
}

/// `void *hud_cb_mp_local_player() { return mp_local_player; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_local_player() -> *mut u8 {
    extern "C" { static mut mp_local_player: u8; }
    ((((&raw const mp_local_player as i64)) as *const i64).read()) as *mut u8
}

/// `int hud_cb_mp_netgame_state() { return mp_netgame_state; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_netgame_state() -> i32 {
    extern "C" { static mut mp_netgame: u8; }
    ((((&raw const mp_netgame as i64) + 0x54) as *const u32).read() as i64) as i32
}

/// `unsigned hud_cb_mp_player_flags(void *mp) { return ((mp_player *)mp)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_player_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `int hud_cb_mp_player_id(void *mp) { return MP_PLAYER_ID((mp_player *)mp); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_player_id(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x24) as *const u32).read() as i64) as i32
}

/// `const char *hud_cb_mp_player_name(void *mp) { return MP_PLAYER_NAME((mp_player *)mp); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_player_name(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x40) as *mut u8
}

/// `int hud_cb_mp_player_state(void *mp) { return MP_PLAYER_STATE((mp_player *)mp); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_player_state(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x1c) as *const u32).read() as i64) as i32
}

/// `int hud_cb_num_lobjs() { return num_lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_num_lobjs() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x38) as *const u32).read() as i64) as i32
}

/// `unsigned hud_cb_obj_flags(void *o) { return ((obj *)o)->obj_flags; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_obj_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x94) as *const u32).read() as i64) as i32
}

/// `int hud_cb_obj_handle(void *o) { return ((Character *)o)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_obj_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `void *hud_cb_obj_list_head() { return &obj_active_list; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_obj_list_head() -> *mut u8 {
    extern "C" { static mut obj_active_list: u8; }
    (&raw const obj_active_list as i64) as *mut u8
}

/// `void *hud_cb_obj_next(void *o) { return ((obj *)o)->next; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_obj_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x8) as *const i64).read()) as *mut u8
}

/// `float *hud_cb_obj_pos(void *o) { return &((obj *)o)->pos.x; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_obj_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x1c) as *mut u8
}

/// `int hud_cb_obj_type(void *o) { return ((obj *)o)->type; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_obj_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `void *hud_cb_party_head() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_party_head() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `unsigned hud_cb_player_flags(void *p) { return ((Player *)p)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_player_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `int hud_cb_player_handle(void *p) { return ((Player *)p)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `void *hud_cb_player_mp_owner(void *p) { return ((Player *)p)->mp_owner; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_player_mp_owner(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x20) as *const i64).read()) as *mut u8
}

/// `void *hud_cb_player_next(void *p) { return ((Player *)p)->next; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `int hud_cb_player_skill_points(void *p) { return ((Player *)p)->skill_points; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_player_skill_points(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x194) as *const u32).read() as i64) as i32
}

/// `char **hud_cb_skill_name_slot(int id) { return skill_table[id].name; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_skill_name_slot(a0: i32) -> *mut u8 {
    extern "C" { static mut skill_table: u8; }
    ((((&raw const skill_table as i64) + (((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) * 8) as *const i64).read()) as *mut u8
}

/// `bool hud_cb_solo_confirm() { return config_solo_confirm; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_solo_confirm() -> bool {
    extern "C" { static mut Summoner_options: u8; }
    ((((&raw const Summoner_options as i64) + 0xd) as *const u8).read() as i64) as u8 != 0
}

/// `char **hud_cb_spell_name_slot(int id) { return spell_display_names[id]; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_spell_name_slot(a0: i32) -> *mut u8 {
    extern "C" { static mut spell_display_names: u8; }
    ((((&raw const spell_display_names as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `void hud_cb_gr_string_truncate_ellipsis(char *out, const char *s, int w, int font) { gr_string_truncate_ellipsis(out, s, w, font); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_gr_string_truncate_ellipsis(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32) {
    extern "C" { fn rs_parse_strings_gr_string_truncate_ellipsis(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32) -> *mut u8; }
    rs_parse_strings_gr_string_truncate_ellipsis(a0, a1, a2, a3);
}

/// `void hud_cb_party_cycle(int dir) { party_cycle(dir); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_party_cycle(a0: i32) {
    extern "C" { fn rs_ui_core_party_cycle(a0: i32) -> i32; }
    rs_ui_core_party_cycle(a0);
}

/// `void hud_cb_party_toggle_hold() { party_toggle_hold(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn hud_cb_party_toggle_hold() {
    extern "C" { fn rs_gameplay_party_toggle_hold() -> i32; }
    rs_gameplay_party_toggle_hold();
}
