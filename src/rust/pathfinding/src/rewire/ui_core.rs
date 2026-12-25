//! The callbacks of modern/rust_ui_core.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ui_core`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `char *ui_core_cb_base_light_tracks(vfx_base *base) { return base->light_tracks; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_base_light_tracks(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x24) as *const u32).read() as i64) as *mut u8
}

/// `float ui_core_cb_camera_fov() { return camera_fov; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_camera_fov() -> f32 {
    extern "C" { static mut game_camera: u8; }
    (((&raw const game_camera as i64) + 0x19c) as *const f32).read()
}

/// `int ui_core_cb_char_anim_statscreen(Character *c) { return c->anim_statscreen; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_anim_statscreen(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x654) as *const u32).read() as i64) as i32
}

/// `void *ui_core_cb_char_equipment(Character *c, int i) { return c->equipment[i]; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_equipment(a0: *mut u8, a1: i32) -> *mut u8 {
    ((((a0 as i64) + ((a1 as u32 as i64) as i32 as i64) * 8 + 0x7c8) as *const i64).read()) as *mut u8
}

/// `unsigned ui_core_cb_char_flags(Character *c) { return c->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int ui_core_cb_char_handle(Character *c) { return c->handle; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `void *ui_core_cb_char_info(Character *c) { return c->info; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_info(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x788) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_char_instance(Character *c) { return c->instance; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_instance(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x328) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_char_live_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `int ui_core_cb_char_loco_anim(Character *c, int i) { return c->loco_anims[i]; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_loco_anim(a0: *mut u8, a1: i32) -> i32 {
    ((((a0 as i64) + ((a1 as u32 as i64) as i32 as i64) * 4 + 0x610) as *const u32).read() as i64) as i32
}

/// `float *ui_core_cb_char_pos(Character *c) { return &c->pos.x; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x1c) as *mut u8
}

/// `int ui_core_cb_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `int ui_core_cb_char_vim_num_textures(Character *c) { return c->instance->character->mesh->vim->num_textures; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_vim_num_textures(a0: *mut u8) -> i32 {
    ((((((((((((((((a0 as i64) + 0x328) as *const i64).read()) + 0x40) as *const i64).read()) + 0x378) as *const i64).read()) + 0x30) as *const i64).read()) + 0x28) as *const u32).read() as i64) as i32
}

/// `int *ui_core_cb_char_vim_textures(Character *c) { return c->instance->character->mesh->vim->textures; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_vim_textures(a0: *mut u8) -> *mut u8 {
    ((((((((((((((a0 as i64) + 0x328) as *const i64).read()) + 0x40) as *const i64).read()) + 0x378) as *const i64).read()) + 0x30) as *const i64).read()) + 0x10) as *mut u8
}

/// `const char *ui_core_cb_charinfo_name(int i) { return char_infos[i].name; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_charinfo_name(a0: i32) -> *mut u8 {
    extern "C" { static mut char_infos: u8; }
    ((((&raw const char_infos as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x488)) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_cur_summon() { return cur_summon; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_cur_summon() -> *mut u8 {
    extern "C" { static mut cur_summon: u8; }
    ((((&raw const cur_summon as i64)) as *const i64).read()) as *mut u8
}

/// `int ui_core_cb_cutscene_data_flags() { return cutscene_data->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_cutscene_data_flags() -> i32 {
    extern "C" { static mut the_cutscene: u8; }
    (((((((&raw const the_cutscene as i64)) as *const i64).read()) + 0x8) as *const u16).read() as i64) as i32
}

/// `unsigned ui_core_cb_info_flags(char_info *info) { return info->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_info_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x300) as *const u32).read() as i64) as i32
}

/// `int ui_core_cb_info_size(char_info *info) { return info->size; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_info_size(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0xe4) as *const u32).read() as i64) as i32
}

/// `int ui_core_cb_item_slot(item_info *item) { return item->type->slot; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_item_slot(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x8) as *const i64).read()) + 0x2c) as *const u32).read() as i64) as i32
}

/// `const char *ui_core_cb_item_type_name(int i) { return item_types[i].name; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_item_type_name(a0: i32) -> *mut u8 {
    extern "C" { static mut item_types: u8; }
    ((((&raw const item_types as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x148)) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_light_next(vfx_light_desc *l) { return l->next; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_light_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x28) as *const u32).read() as i64) as *mut u8
}

/// `void *ui_core_cb_living_list() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_living_list() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `void *ui_core_cb_mp_local_player() { return mp_local_player; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_mp_local_player() -> *mut u8 {
    extern "C" { static mut mp_local_player: u8; }
    ((((&raw const mp_local_player as i64)) as *const i64).read()) as *mut u8
}

/// `int ui_core_cb_mp_local_player_handle() { return mp_local_player->object->handle; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_mp_local_player_handle() -> i32 {
    extern "C" { static mut mp_local_player: u8; }
    ((((((((((&raw const mp_local_player as i64)) as *const i64).read()) + 0x30) as *const i64).read()) + 0x14) as *const u32).read() as i64) as i32
}

/// `void *ui_core_cb_party_leader() { return party_leader; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_party_leader() -> *mut u8 {
    extern "C" { static mut party_leader: u8; }
    ((((&raw const party_leader as i64)) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_party_list() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_party_list() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `int ui_core_cb_player_handle(Player *p) { return p->handle; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `void *ui_core_cb_player_mp_owner(Player *p) { return p->mp_owner; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_player_mp_owner(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x20) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_player_next(Player *p) { return p->next; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `void *ui_core_cb_player_prev(Player *p) { return p->prev; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_player_prev(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x8) as *const i64).read()) as *mut u8
}

/// `int ui_core_cb_texture_quality() { return Summoner_options.texture_quality; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_texture_quality() -> i32 {
    extern "C" { static mut Summoner_options: u8; }
    ((((&raw const Summoner_options as i64) + 0x1c) as *const u32).read() as i64) as i32
}

/// `void *ui_core_cb_vfx_lights(vfx_instance *v) { return v->lights; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_vfx_lights(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x1c) as *const u32).read() as i64) as *mut u8
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::{c_char, c_void};
extern "C" {
    #[link_name = "_Z18exp_ws_panel_widthi"]
    fn exp_ws_panel_width(width: i32) -> i32;
}

/// `const size_t ui_core_sizeof_character_instance = sizeof(character_instance);` (0xe8: render_scene_rust.h's static_assert)
#[no_mangle]
pub static ui_core_sizeof_character_instance: usize = 0xe8;

/// `int ui_core_cb_view_automap_panel_width() { return exp_ws_panel_width(automap_get_panel_width()); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_view_automap_panel_width() -> i32 {
    extern "C" { fn rs_automap_get_panel_width() -> i32; }
    exp_ws_panel_width(rs_automap_get_panel_width())
}

/// `int ui_core_cb_view_spells_panel_width() { return exp_ws_panel_width(spells_get_panel_width()); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_view_spells_panel_width() -> i32 {
    extern "C" { fn rs_skill_spell_spells_get_panel_width() -> i32; }
    exp_ws_panel_width(rs_skill_spell_spells_get_panel_width())
}

/// `int ui_core_cb_view_skills_panel_width() { return exp_ws_panel_width(skills_get_panel_width()); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_view_skills_panel_width() -> i32 {
    extern "C" { fn rs_skill_spell_skills_get_panel_width() -> i32; }
    exp_ws_panel_width(rs_skill_spell_skills_get_panel_width())
}

/// `int ui_core_cb_view_itemtrade_panel_width() { return exp_ws_panel_width(itemtrade_get_panel_width()); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_view_itemtrade_panel_width() -> i32 {
    extern "C" { #[link_name = "_Z25itemtrade_get_panel_widthv"] fn itemtrade_get_panel_width() -> i32; }
    exp_ws_panel_width(itemtrade_get_panel_width())
}

/// `void ui_core_cb_set_camera_fov(float fov) { camera_fov = fov; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_set_camera_fov(fov: f32) {
    extern "C" { static mut game_camera: u8; }
    *((&raw mut game_camera).add(0x19c) as *mut f32) = fov;
}

/// `int ui_core_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `void ui_core_cb_matrix_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }` (the product is made first, then stored)
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_matrix_mul(out: *mut [f32; 9], a: *const [f32; 9], b: *const [f32; 9]) {
    extern "C" { fn rs_matrix_mul(s: *const [f32; 9], m: *const [f32; 9], out: *mut [f32; 9]); }
    let mut t = [0f32; 9];
    rs_matrix_mul(a, b, &mut t);
    *out = t;
}

/// `void ui_core_cb_char_set_instance(Character *c, character_instance *ci) { c->instance = ci; }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_char_set_instance(c: *mut u8, ci: *mut u8) {
    *(c.add(0x328) as *mut *mut u8) = ci;
}

/// `void ui_core_cb_ci_assign(character_instance *dst, character_instance *src) { *dst = *src; }` (the compiler's copy of the members: bytes 0 to
/// 0xe3; the 4 bytes of padding at the end of the 0xe8 stay as they are)
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_ci_assign(dst: *mut u8, src: *mut u8) {
    core::ptr::copy(src, dst, 0xe4);
}

/// `out[0] = l->pos.x; out[1] = l->pos.y; out[2] = l->pos.z;`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_light_pos(l: *mut u8, out: *mut f32) {
    *out = *(l.add(8) as *const f32);
    *out.add(1) = *(l.add(0xc) as *const f32);
    *out.add(2) = *(l.add(0x10) as *const f32);
}

/// `*range = l->range; *r = l->r; *g = l->g; *b = l->b;` (a short and three bytes)
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_light_fields(l: *mut u8, range: *mut i32, r: *mut i32, g: *mut i32, b: *mut i32) {
    *range = *(l.add(0x24) as *const i16) as i32;
    *r = *l.add(0x20) as i32;
    *g = *l.add(0x21) as i32;
    *b = *l.add(0x22) as i32;
}

/// `return light_create_point((vector3 *)pos, a, range, c, r, g, b, d);` (d as a bool)
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_light_create_point(pos: *mut f32, a: f32, range: f32, c: f32, r: f32, g: f32, b: f32, d: i32) -> i32 {
    extern "C" { fn rs_lights_create_point(pos: *const f32, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32, dynamic: bool) -> i32; }
    rs_lights_create_point(pos, a, range, c, r, g, b, d != 0)
}

/// `void ui_core_cb_gr_setup_3d_camera(float fov) { gr_setup_3d(&camera_view_orient, &camera_view_pos, fov, 1, 1); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_gr_setup_3d_camera(fov: f32) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_gr3d_setup_3d(orient: *const u8, pos: *const u8, fov: f32, zbuffer: bool, a5: i32) { crate::gr3d::rs_gr3d_setup_3d(orient.cast(), pos.cast(), fov, zbuffer, a5) }
    rs_gr3d_setup_3d((&raw const game_camera).add(0x294), (&raw const game_camera).add(0x288), fov, true, 1)
}

/// `void ui_core_cb_ui_screen_stop_player() { ui_screen_stop_player(); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_ui_screen_stop_player() {
    extern "C" { #[link_name = "_Z21ui_screen_stop_playerv"] fn ui_screen_stop_player(); }
    ui_screen_stop_player()
}

/// `void ui_core_cb_elevator_popup_frame() { elevator_popup_frame(); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_elevator_popup_frame() {
    extern "C" { #[link_name = "_Z20elevator_popup_framev"] fn elevator_popup_frame(); }
    elevator_popup_frame()
}

/// `int ui_core_cb_chat_input_frame(int key) { return chat_input_frame(key); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_chat_input_frame(key: i32) -> i32 {
    extern "C" { #[link_name = "_Z16chat_input_framei"] fn chat_input_frame(key: i32) -> i32; }
    chat_input_frame(key)
}

/// `void ui_core_cb_chat_draw() { chat_draw(); }`
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_chat_draw() {
    extern "C" { #[link_name = "_Z9chat_drawv"] fn chat_draw(); }
    chat_draw()
}

/// The C++'s switch, the same numbers: `1: inventory_frame(key)` ... `22: help_frame(key)`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_screen_frame(s: i32, key: i32) -> i32 {
    extern "C" {
        #[link_name = "rs_inventory_frame"] fn inventory_frame(key: i32) -> i32;
        #[link_name = "rs_status_frame"] fn status_frame(key: i32) -> i32;
        #[link_name = "rs_automap_frame"] fn automap_frame(key: i32) -> i32;
        #[link_name = "rs_ui_window_pickup_frame"] fn pickup_frame(key: i32) -> i32;
        #[link_name = "rs_skill_spell_spells_frame"] fn spells_frame(key: i32) -> i32;
        #[link_name = "rs_skill_spell_skills_frame"] fn skills_frame(key: i32) -> i32;
        #[link_name = "rs_shops_frame"] fn buysell_frame(key: i32) -> i32;
        #[link_name = "rs_saveload_frame"] fn saveload_frame(key: i32) -> i32;
        #[link_name = "rs_ui_screens_playmenu_frame"] fn playmenu_frame(key: i32) -> i32;
        #[link_name = "rs_side_screens_journal_frame"] fn journal_frame(key: i32) -> i32;
        #[link_name = "_Z13pxochat_framei"] fn pxochat_frame(key: i32) -> i32;
        #[link_name = "rs_options_frame"] fn options_frame(key: i32) -> i32;
        #[link_name = "rs_dialogue_frame"] fn dialogue_frame(key: i32) -> i32;
        #[link_name = "rs_mainmenu_frame"] fn mainmenu_frame(key: i32) -> i32;
        #[link_name = "_Z14gamelist_framei"] fn gamelist_frame(key: i32) -> i32;
        #[link_name = "_Z19mp_charselect_framei"] fn mp_charselect_frame(key: i32) -> i32;
        #[link_name = "_Z16gamecreate_framei"] fn gamecreate_frame(key: i32) -> i32;
        #[link_name = "_Z20mp_levelselect_framei"] fn mp_levelselect_frame(key: i32) -> i32;
        #[link_name = "_Z15itemtrade_framei"] fn itemtrade_frame(key: i32) -> i32;
        #[link_name = "rs_side_screens_assess_frame"] fn assess_frame(key: i32) -> i32;
        #[link_name = "rs_side_screens_credits_frame"] fn credits_frame(key: i32) -> i32;
        #[link_name = "rs_ui_screens_help_frame"] fn help_frame(key: i32) -> i32;
    }
    match s {
        1 => inventory_frame(key),
        2 => status_frame(key),
        3 => automap_frame(key),
        4 => pickup_frame(key),
        5 => spells_frame(key),
        6 => skills_frame(key),
        7 => buysell_frame(key),
        8 => saveload_frame(key),
        9 => playmenu_frame(key),
        10 => journal_frame(key),
        11 => pxochat_frame(key),
        12 => options_frame(key),
        13 => dialogue_frame(key),
        14 => mainmenu_frame(key),
        15 => gamelist_frame(key),
        16 => mp_charselect_frame(key),
        17 => gamecreate_frame(key),
        18 => mp_levelselect_frame(key),
        19 => itemtrade_frame(key),
        20 => assess_frame(key),
        21 => credits_frame(key),
        22 => help_frame(key),
        _ => key,
    }
}

/// The C++'s switch, the same numbers: `1: inventory_draw()` ... `22: help_draw()`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_screen_draw(s: i32) {
    extern "C" {
        #[link_name = "rs_inventory_draw"] fn inventory_draw();
        #[link_name = "rs_status_draw"] fn status_draw();
        #[link_name = "rs_automap_draw"] fn automap_draw();
        #[link_name = "rs_ui_window_pickup_draw"] fn pickup_draw();
        #[link_name = "rs_skill_spell_spells_draw"] fn spells_draw();
        #[link_name = "rs_skill_spell_skills_draw"] fn skills_draw();
        #[link_name = "rs_shops_draw"] fn buysell_draw();
        #[link_name = "rs_saveload_draw"] fn saveload_draw();
        #[link_name = "rs_ui_screens_playmenu_draw"] fn playmenu_draw();
        #[link_name = "rs_side_screens_journal_draw"] fn journal_draw();
        #[link_name = "_Z12pxochat_drawv"] fn pxochat_draw();
        #[link_name = "rs_options_draw"] fn options_draw();
        #[link_name = "rs_dialogue_draw"] fn dialogue_draw();
        #[link_name = "rs_mainmenu_draw"] fn mainmenu_draw();
        #[link_name = "_Z13gamelist_drawv"] fn gamelist_draw();
        #[link_name = "_Z18mp_charselect_drawv"] fn mp_charselect_draw();
        #[link_name = "_Z15gamecreate_drawv"] fn gamecreate_draw();
        #[link_name = "_Z19mp_levelselect_drawv"] fn mp_levelselect_draw();
        #[link_name = "_Z14itemtrade_drawv"] fn itemtrade_draw();
        #[link_name = "rs_side_screens_assess_draw"] fn assess_draw();
        #[link_name = "rs_side_screens_credits_draw"] fn credits_draw();
        #[link_name = "rs_ui_screens_help_draw"] fn help_draw();
    }
    match s {
        1 => inventory_draw(),
        2 => status_draw(),
        3 => automap_draw(),
        4 => pickup_draw(),
        5 => spells_draw(),
        6 => skills_draw(),
        7 => buysell_draw(),
        8 => saveload_draw(),
        9 => playmenu_draw(),
        10 => journal_draw(),
        11 => pxochat_draw(),
        12 => options_draw(),
        13 => dialogue_draw(),
        14 => mainmenu_draw(),
        15 => gamelist_draw(),
        16 => mp_charselect_draw(),
        17 => gamecreate_draw(),
        18 => mp_levelselect_draw(),
        19 => itemtrade_draw(),
        20 => assess_draw(),
        21 => credits_draw(),
        22 => help_draw(),
        _ => (),
    }
}

/// The C++'s switch, the same numbers: `1: inventory_mouse_in_panel(x, y)` ... `22: help_mouse_in_panel(x, y)`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_screen_mouse_in_panel(s: i32, x: i32, y: i32) -> bool {
    extern "C" {
        #[link_name = "rs_inventory_mouse_in_panel"] fn inventory_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_status_mouse_in_panel"] fn status_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_automap_mouse_in_panel"] fn automap_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_ui_window_pickup_mouse_in_panel"] fn pickup_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_skill_spell_spells_mouse_in_panel"] fn spells_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_skill_spell_skills_mouse_in_panel"] fn skills_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_shops_return_true"] fn ui_return_true(x: i32, y: i32) -> bool;
        #[link_name = "rs_saveload_mouse_in_panel"] fn saveload_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_ui_screens_playmenu_mouse_in_panel"] fn playmenu_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_side_screens_journal_mouse_in_panel"] fn journal_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "_Z22pxochat_mouse_in_panelii"] fn pxochat_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_options_mouse_in_panel"] fn options_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_dialogue_mouse_in_panel"] fn dialogue_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_mainmenu_mouse_in_panel"] fn mainmenu_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "_Z23gamelist_mouse_in_panelii"] fn gamelist_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "_Z25charselect_mouse_in_panelii"] fn charselect_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "_Z25gamecreate_mouse_in_panelii"] fn gamecreate_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "_Z26levelselect_mouse_in_panelii"] fn levelselect_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "_Z24itemtrade_mouse_in_panelii"] fn itemtrade_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_side_screens_assess_mouse_in_panel"] fn assess_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_side_screens_credits_mouse_in_panel"] fn credits_mouse_in_panel(x: i32, y: i32) -> bool;
        #[link_name = "rs_ui_screens_help_mouse_in_panel"] fn help_mouse_in_panel(x: i32, y: i32) -> bool;
    }
    match s {
        1 => inventory_mouse_in_panel(x, y),
        2 => status_mouse_in_panel(x, y),
        3 => automap_mouse_in_panel(x, y),
        4 => pickup_mouse_in_panel(x, y),
        5 => spells_mouse_in_panel(x, y),
        6 => skills_mouse_in_panel(x, y),
        7 => ui_return_true(x, y),
        8 => saveload_mouse_in_panel(x, y),
        9 => playmenu_mouse_in_panel(x, y),
        10 => journal_mouse_in_panel(x, y),
        11 => pxochat_mouse_in_panel(x, y),
        12 => options_mouse_in_panel(x, y),
        13 => dialogue_mouse_in_panel(x, y),
        14 => mainmenu_mouse_in_panel(x, y),
        15 => gamelist_mouse_in_panel(x, y),
        16 => charselect_mouse_in_panel(x, y),
        17 => gamecreate_mouse_in_panel(x, y),
        18 => levelselect_mouse_in_panel(x, y),
        19 => itemtrade_mouse_in_panel(x, y),
        20 => assess_mouse_in_panel(x, y),
        21 => credits_mouse_in_panel(x, y),
        22 => help_mouse_in_panel(x, y),
        _ => false,
    }
}

/// The C++'s switch, the same numbers: `0: hud_leave()` ... `22: help_leave()`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_screen_leave(s: i32) {
    extern "C" {
        #[link_name = "rs_hud_leave"] fn hud_leave();
        #[link_name = "rs_inventory_leave"] fn inventory_leave();
        #[link_name = "rs_status_leave"] fn status_leave();
        #[link_name = "rs_automap_leave"] fn automap_leave();
        #[link_name = "rs_ui_window_pickup_leave"] fn pickup_leave();
        #[link_name = "rs_skill_spell_spells_leave"] fn spells_leave();
        #[link_name = "rs_skill_spell_skills_leave"] fn skills_leave();
        #[link_name = "rs_shops_leave"] fn buysell_leave();
        #[link_name = "rs_saveload_leave"] fn saveload_leave();
        #[link_name = "rs_ui_screens_playmenu_leave"] fn playmenu_leave();
        #[link_name = "rs_side_screens_journal_leave"] fn journal_leave();
        #[link_name = "_Z19pxochat_leave_thunkv"] fn pxochat_leave_thunk();
        #[link_name = "rs_options_leave"] fn options_leave();
        #[link_name = "rs_dialogue_leave"] fn dialogue_leave();
        #[link_name = "rs_mainmenu_leave"] fn mainmenu_leave();
        #[link_name = "_Z14gamelist_leavev"] fn gamelist_leave();
        #[link_name = "_Z16charselect_leavev"] fn charselect_leave();
        #[link_name = "_Z16gamecreate_leavev"] fn gamecreate_leave();
        #[link_name = "_Z17levelselect_leavev"] fn levelselect_leave();
        #[link_name = "_Z15itemtrade_leavev"] fn itemtrade_leave();
        #[link_name = "rs_side_screens_assess_leave"] fn assess_leave();
        #[link_name = "rs_side_screens_credits_leave"] fn credits_leave();
        #[link_name = "rs_ui_screens_help_leave"] fn help_leave();
    }
    match s {
        0 => hud_leave(),
        1 => inventory_leave(),
        2 => status_leave(),
        3 => automap_leave(),
        4 => pickup_leave(),
        5 => spells_leave(),
        6 => skills_leave(),
        7 => buysell_leave(),
        8 => saveload_leave(),
        9 => playmenu_leave(),
        10 => journal_leave(),
        11 => pxochat_leave_thunk(),
        12 => options_leave(),
        13 => dialogue_leave(),
        14 => mainmenu_leave(),
        15 => gamelist_leave(),
        16 => charselect_leave(),
        17 => gamecreate_leave(),
        18 => levelselect_leave(),
        19 => itemtrade_leave(),
        20 => assess_leave(),
        21 => credits_leave(),
        22 => help_leave(),
        _ => (),
    }
}

/// The C++'s switch, the same numbers: `0: hud_init()` ... `22: help_init(b != 0)`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_screen_init(s: i32, a: *mut c_void, b: i32) {
    extern "C" {
        #[link_name = "rs_hud_init"] fn hud_init();
        #[link_name = "rs_inventory_init"] fn inventory_init(b: bool);
        #[link_name = "rs_status_init"] fn status_init();
        #[link_name = "rs_automap_init"] fn automap_init();
        #[link_name = "rs_ui_window_pickup_init"] fn pickup_init(a: *mut c_void);
        #[link_name = "rs_skill_spell_spells_init"] fn spells_init();
        #[link_name = "rs_skill_spell_skills_init"] fn skills_init();
        #[link_name = "rs_shops_init"] fn buysell_init();
        #[link_name = "rs_saveload_init"] fn saveload_init(a: bool, b: bool);
        #[link_name = "rs_ui_screens_playmenu_init"] fn playmenu_init();
        #[link_name = "rs_side_screens_journal_init"] fn journal_init();
        #[link_name = "_Z12pxochat_initv"] fn pxochat_init();
        #[link_name = "rs_options_init"] fn options_init(b: bool);
        #[link_name = "rs_dialogue_init"] fn dialogue_init(a: *const c_char);
        #[link_name = "rs_mainmenu_init"] fn mainmenu_init();
        #[link_name = "_Z13gamelist_initv"] fn gamelist_init();
        #[link_name = "_Z18mp_charselect_initv"] fn mp_charselect_init();
        #[link_name = "_Z15gamecreate_initv"] fn gamecreate_init();
        #[link_name = "_Z19mp_levelselect_initv"] fn mp_levelselect_init();
        #[link_name = "_Z14itemtrade_initv"] fn itemtrade_init();
        #[link_name = "rs_side_screens_assess_init"] fn assess_init(a: *mut c_void);
        #[link_name = "rs_side_screens_credits_init"] fn credits_init();
        #[link_name = "rs_ui_screens_help_init"] fn help_init(b: bool);
    }
    match s {
        0 => hud_init(),
        1 => inventory_init(b as u8 != 0),
        2 => status_init(),
        3 => automap_init(),
        4 => pickup_init(a),
        5 => spells_init(),
        6 => skills_init(),
        7 => buysell_init(),
        8 => saveload_init(b as u8 != 0, (b >> 8) != 0),
        9 => playmenu_init(),
        10 => journal_init(),
        11 => pxochat_init(),
        12 => options_init(b != 0),
        13 => dialogue_init(a as *const c_char),
        14 => mainmenu_init(),
        15 => gamelist_init(),
        16 => mp_charselect_init(),
        17 => gamecreate_init(),
        18 => mp_levelselect_init(),
        19 => itemtrade_init(),
        20 => assess_init(a),
        21 => credits_init(),
        22 => help_init(b != 0),
        _ => (),
    }
}

/// The C++'s switch, the same numbers: `0: bs_cameras_parse_table()` ... `10: status_cameras_parse_table()`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_global_init(f: i32) {
    extern "C" {
        #[link_name = "rs_shops_bs_cameras_parse_table"] fn bs_cameras_parse_table();
        #[link_name = "rs_mp_shared_mp_charcreate_load_bitmaps"] fn mp_charcreate_load_bitmaps();
        #[link_name = "rs_mp_shared_gamecreate_load_bitmaps"] fn gamecreate_load_bitmaps();
        #[link_name = "rs_mp_shared_gamelist_load_bitmaps"] fn gamelist_load_bitmaps();
        #[link_name = "rs_inventory_inv_cameras_parse_table"] fn inv_cameras_parse_table();
        #[link_name = "rs_mp_shared_mp_levelselect_load_bitmaps"] fn mp_levelselect_load_bitmaps();
        #[link_name = "rs_mainmenu_load_bitmaps"] fn mainmenu_load_bitmaps();
        #[link_name = "rs_options_load_bitmaps"] fn options_load_bitmaps();
        #[link_name = "rs_mp_shared_pxochat_load_bitmaps"] fn pxochat_load_bitmaps();
        #[link_name = "rs_saveload_load_bitmaps"] fn saveload_load_bitmaps();
        #[link_name = "rs_status_cameras_parse_table"] fn status_cameras_parse_table();
    }
    match f {
        0 => bs_cameras_parse_table(),
        1 => mp_charcreate_load_bitmaps(),
        2 => gamecreate_load_bitmaps(),
        3 => gamelist_load_bitmaps(),
        4 => inv_cameras_parse_table(),
        5 => mp_levelselect_load_bitmaps(),
        6 => mainmenu_load_bitmaps(),
        7 => options_load_bitmaps(),
        8 => pxochat_load_bitmaps(),
        9 => saveload_load_bitmaps(),
        10 => status_cameras_parse_table(),
        _ => (),
    }
}

/// The C++'s switch, the same numbers: `0: assess_load_bitmaps()` ... `17: worldmap_load_overlay()`; the multiplayer screens by their C++ names.
#[no_mangle]
pub unsafe extern "C" fn ui_core_cb_load_all(f: i32) {
    extern "C" {
        #[link_name = "rs_side_screens_assess_load_bitmaps"] fn assess_load_bitmaps();
        #[link_name = "rs_automap_load_bitmaps"] fn automap_load_bitmaps();
        #[link_name = "rs_shops_load_bitmaps"] fn buysell_load_bitmaps();
        #[link_name = "rs_dialogue_load_bitmaps"] fn dialogue_load_bitmaps();
        #[link_name = "rs_hud_load_bitmaps"] fn hud_load_bitmaps();
        #[link_name = "rs_inventory_load_bitmaps"] fn inventory_load_bitmaps();
        #[link_name = "rs_inventory_item_info_popup_load_bitmaps"] fn item_info_popup_load_bitmaps();
        #[link_name = "rs_mp_shared_itemtrade_load_bitmaps"] fn itemtrade_load_bitmaps();
        #[link_name = "rs_side_screens_journal_load_bitmaps"] fn journal_load_bitmaps();
        #[link_name = "rs_mp_shared_chat_reset"] fn chat_reset();
        #[link_name = "rs_ui_window_pickup_load_bitmaps"] fn pickup_load_bitmaps();
        #[link_name = "rs_ui_screens_playmenu_load_bitmaps"] fn playmenu_load_bitmaps();
        #[link_name = "rs_skill_spell_skills_load_bitmaps"] fn skills_load_bitmaps();
        #[link_name = "rs_skill_spell_spells_load_bitmaps"] fn spells_load_bitmaps();
        #[link_name = "rs_status_load_bitmaps"] fn status_load_bitmaps();
        #[link_name = "rs_ui_screens_help_reset_page"] fn help_reset_page();
        #[link_name = "rs_side_screens_tutorial_reset"] fn tutorial_reset();
        #[link_name = "rs_automap_worldmap_load_overlay"] fn worldmap_load_overlay();
    }
    match f {
        0 => assess_load_bitmaps(),
        1 => automap_load_bitmaps(),
        2 => buysell_load_bitmaps(),
        3 => dialogue_load_bitmaps(),
        4 => hud_load_bitmaps(),
        5 => inventory_load_bitmaps(),
        6 => item_info_popup_load_bitmaps(),
        7 => itemtrade_load_bitmaps(),
        8 => journal_load_bitmaps(),
        9 => chat_reset(),
        10 => pickup_load_bitmaps(),
        11 => playmenu_load_bitmaps(),
        12 => skills_load_bitmaps(),
        13 => spells_load_bitmaps(),
        14 => status_load_bitmaps(),
        15 => help_reset_page(),
        16 => tutorial_reset(),
        17 => worldmap_load_overlay(),
        _ => (),
    }
}

