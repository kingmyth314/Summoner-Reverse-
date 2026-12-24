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
