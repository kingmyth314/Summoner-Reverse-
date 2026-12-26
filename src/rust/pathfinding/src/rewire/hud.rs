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

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::{c_char, c_void};
extern "C" {
    fn rs_hud_level_exit_step_back_thunk(button: i32);
    fn rs_hud_confirm_level_exit_cb(button: i32);
    fn rs_hud_key_h_cb(button: i32);
    fn rs_hud_confirm_quit_cb(button: i32);
}
/// `const int rs_hud_plant = 0;` (the planted faults are scratch builds of the C++ glue only)
#[no_mangle]
pub static rs_hud_plant: i32 = 0;
/// `void (*const hud_cb_ptr_level_exit_step_back_thunk)(int) = hud_level_exit_step_back_thunk;`
#[no_mangle]
pub static hud_cb_ptr_level_exit_step_back_thunk: unsafe extern "C" fn(i32) = rs_hud_level_exit_step_back_thunk;
/// `void (*const hud_cb_ptr_confirm_level_exit_cb)(int) = hud_confirm_level_exit_cb;`
#[no_mangle]
pub static hud_cb_ptr_confirm_level_exit_cb: unsafe extern "C" fn(i32) = rs_hud_confirm_level_exit_cb;
/// `void (*const hud_cb_ptr_key_h_cb)(int) = hud_key_h_cb;`
#[no_mangle]
pub static hud_cb_ptr_key_h_cb: unsafe extern "C" fn(i32) = rs_hud_key_h_cb;
/// `void (*const hud_cb_ptr_confirm_quit_cb)(int) = hud_confirm_quit_cb;`
#[no_mangle]
pub static hud_cb_ptr_confirm_quit_cb: unsafe extern "C" fn(i32) = rs_hud_confirm_quit_cb;

/// hud_cb_char_step_back (cur_character is read again for every line, as the C++):
/// `cur_character->last_pos = level_exit_return_pos; cur_character->pos = level_exit_return_pos; CHAR_HM(cur_character)->set_6ac(0);
/// CHAR_HM(cur_character)->set_locomotion_speed(0); CHARINST_HM(cur_character)->clear_action_anims(); CHARINST_HM(cur_character)->clear_state_anims();
/// CHAR_HM(cur_character)->update_locomotion_anim(); AI_HM(cur_character)->goals_clear(); AI_HM(cur_character)->go_idle();`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_char_step_back() {
    extern "C" {
        static mut cur_character: *mut u8;
        static mut level_exit_return_pos: [f32; 3];
        fn rs_char_motion_set_locomotion_speed(c: *mut u8, v: f32);
        fn rs_goals_doors_goals_clear(ai: *mut u8);
        fn rs_ai_go_idle(ai: *mut u8);
    }
    #[inline(always)]
    unsafe fn rs_char_motion_set_6ac(c: *mut u8, v: f32) { crate::char_motion::rs_char_motion_set_6ac(c.cast(), v) }
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_char_motion_update_locomotion_anim(c: *mut u8) { crate::char_motion::rs_char_motion_update_locomotion_anim(c.cast()) }
    *(cur_character.add(0x28) as *mut [f32; 3]) = level_exit_return_pos;
    *(cur_character.add(0x1c) as *mut [f32; 3]) = level_exit_return_pos;
    rs_char_motion_set_6ac(cur_character, 0.0);
    rs_char_motion_set_locomotion_speed(cur_character, 0.0);
    rs_ci_clear_action_anims(*(cur_character.add(0x328) as *const *mut u8));
    rs_ci_clear_state_anims(*(cur_character.add(0x328) as *const *mut u8));
    rs_char_motion_update_locomotion_anim(cur_character);
    rs_goals_doors_goals_clear(cur_character.add(0x348));
    rs_ai_go_idle(cur_character.add(0x348));
}

/// `void hud_cb_mp_remove_player(void *mp, int reason) { mp_remove_player((mp_player *)mp, reason); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_remove_player(mp: *mut u8, reason: i32) {
    extern "C" { #[link_name = "_Z16mp_remove_playerP9mp_playeri"] fn mp_remove_player(mp: *mut u8, reason: i32); }
    mp_remove_player(mp, reason)
}

/// `void hud_cb_mp_respawn_and_notify(int id) { mp_respawn_and_notify(id); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_respawn_and_notify(id: i32) {
    extern "C" { #[link_name = "_Z21mp_respawn_and_notifyi"] fn mp_respawn_and_notify(id: i32); }
    mp_respawn_and_notify(id)
}

/// `void hud_cb_mp_player_disconnected(int reason, bool quit) { mp_player_disconnected(reason, quit); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_mp_player_disconnected(reason: i32, quit: bool) {
    extern "C" { #[link_name = "_Z22mp_player_disconnectedib"] fn mp_player_disconnected(reason: i32, quit: bool); }
    mp_player_disconnected(reason, quit)
}

/// `return SAVEGAME_HM->hot_button_get(kind, id, member, slot);`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_hot_button_get(kind: *mut i32, id: *mut i32, member: i32, slot: i32) -> bool {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_hot_button_get(s: *mut u8, kind: *mut i32, id: *mut i32, member: i32, slot: i32) -> bool; }
    rs_ls_core_hot_button_get(&raw mut savegame_state, kind, id, member, slot)
}

/// `void hud_cb_hot_button_set(int kind, int id, int member, int slot) { SAVEGAME_HM->hot_button_set(kind, id, member, slot); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_hot_button_set(kind: i32, id: i32, member: i32, slot: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_hot_button_set(s: *mut u8, kind: i32, id: i32, member: i32, slot: i32); }
    rs_ls_core_hot_button_set(&raw mut savegame_state, kind, id, member, slot)
}

/// `ai_service_req req; req.type = type; ai_service_request(&req);` (three ints; the C++ leaves the other two unwritten)
#[no_mangle]
pub unsafe extern "C" fn hud_cb_ai_service_request(ty: i32) {
    extern "C" { fn rs_goals_doors_ai_service_request(req: *const i32); }
    let req = [ty, 0, 0];
    rs_goals_doors_ai_service_request(req.as_ptr())
}

/// `int hud_cb_sprintf_s(char *out, const char *f, const char *s) { return sprintf(out, f, s); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_sprintf_s(out: *mut c_char, f: *const c_char, s: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, s)
}

/// `int hud_cb_sprintf_sis(char *out, const char *f, const char *a, int i, const char *b) { return sprintf(out, f, a, i, b); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_sprintf_sis(out: *mut c_char, f: *const c_char, a: *const c_char, i: i32, b: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, i, b)
}

/// `return sprintf(out, f, s, a, b, c, d);`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_sprintf_s4i(out: *mut c_char, f: *const c_char, s: *const c_char, a: i32, b: i32, c: i32, d: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, s, a, b, c, d)
}

/// `int hud_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `return SAVEGAME_HM->read_info(name, level_file, level_name, a, b, desc, 0) != 0;`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_savegame_read_info(name: *const c_char, level_file: *mut c_char, level_name: *mut c_char, a: *mut i32, b: *mut f32,
                                                   desc: *mut c_char) -> bool {
    extern "C" {
        static mut savegame_state: u8;
        fn rs_console_saves_savegame_read_info(sg: *mut u8, filename: *const c_char, level_name: *mut c_char, script_name: *mut c_char,
                                               unk_a8: *mut i32, level_time: *mut f32, description: *mut c_char, version: *mut i32) -> i32;
    }
    let r = rs_console_saves_savegame_read_info(&raw mut savegame_state, name, level_file, level_name, a, b, desc, core::ptr::null_mut());
    crate::mods::game::quick_loaded(r);
    r != 0
}

/// hud_cb_quicksave_count_files: `file_find_files(&files, path_savegame, "*.sav", 0, 0); count = 0; for (e = files.next; e != &files; e = e->next) count++;
/// while (files.next != &files) { files.prev = files.next; files.next = files.prev->next; delete files.prev; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_quicksave_count_files() -> i32 {
    /// file_find_node (vsdk/vfile/file.h), 0x48 bytes.
    #[repr(C)]
    struct Node {
        next: *mut Node,
        prev: *mut Node,
        rest: [u64; 7],
    }
    const _: () = assert!(core::mem::size_of::<Node>() == 0x48);
    extern "C" {
        static path_savegame: i32;
        fn rs_allocators_delete(p: *mut c_void);
    }
    #[inline(always)]
    unsafe fn rs_vfile_file_find_files(list: *mut c_void, path_id: i32, pattern: *const c_char, flags: i32, cb: *const c_void) { crate::vfile::rs_vfile_file_find_files(list.cast(), path_id, pattern.cast(), flags, core::mem::transmute(cb)) }
    let mut store = core::mem::MaybeUninit::<Node>::uninit();
    let files = store.as_mut_ptr();
    rs_vfile_file_find_files(files as *mut c_void, path_savegame, c"*.sav".as_ptr(), 0, core::ptr::null());
    let mut count = 0;
    let mut e = (*files).next;
    while e != files {
        count += 1;
        e = (*e).next;
    }
    while (*files).next != files {
        (*files).prev = (*files).next;
        (*files).next = (*(*files).prev).next;
        rs_allocators_delete((*files).prev as *mut c_void);
    }
    count
}

/// `return SAVEGAME_HM->write(name, n, desc) != 0;`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_savegame_write(name: *const c_char, n: i32, desc: *const c_char) -> bool {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_write(sg: *mut u8, filename: *const c_char, unk: i32, description: *const c_char) -> i32; }
    rs_console_saves_savegame_write(&raw mut savegame_state, name, n, desc) != 0
}

/// `bool hud_cb_camera_high_view_suppressed() { return game_camera.high_view_suppressed != 0; }`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_camera_high_view_suppressed() -> bool {
    extern "C" { static game_camera: u8; }
    *(&raw const game_camera).add(8) != 0
}

/// `Color k(r, g, b, a); memcpy(c, &k, sizeof k);`
#[no_mangle]
pub unsafe extern "C" fn hud_cb_color_ctor(c: *mut u8, r: i32, g: i32, b: i32, a: i32) {
    extern "C" { fn rs_object_life_color_ctor(c: *mut u8, r: i32, g: i32, b: i32, a: i32); }
    rs_object_life_color_ctor(c, r, g, b, a)
}
