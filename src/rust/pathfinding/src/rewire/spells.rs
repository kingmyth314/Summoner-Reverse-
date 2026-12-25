//! The callbacks of modern/rust_spells.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_spells`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;

/// `void rs_spells_cb_ai_class_die(Character *c) { c->ai.class_die(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_ai_class_die(a0: *mut u8) {
    extern "C" { fn rs_ai_class_die(a0: *mut u8); }
    rs_ai_class_die(a0.wrapping_offset(0x348))
}

/// `void rs_spells_cb_camera_sequence(vector3 *pos, matrix *m) { game_camera.set_sequence_transform(pos, m); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_camera_sequence(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_sequence_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8); }
    rs_camera_set_sequence_transform(&raw mut game_camera, a0, a1)
}

/// `void rs_spells_cb_get_bone_transform(Character *c, vector3 *pos, matrix *orient, int bone) { c->instance->get_bone_transform(pos, orient, bone); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) { crate::character_instance::rs_ci_get_bone_transform(a0.cast(), a1.cast(), a2.cast(), a3) }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `const char *rs_spells_cb_pool_add(const char *s) { return spell_string_pool.Add(s); }`: argument 1 = &spell_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_pool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut spell_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add(a0.cast(), a1.cast_const()) }
    rs_files_sp_add(&raw mut spell_string_pool, a0)
}

/// `void rs_spells_cb_pool_release() { spell_string_pool.Release(); }`: argument 1 = &spell_string_pool.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_pool_release() {
    extern "C" { static mut spell_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_release(a0: *mut u8) { crate::files::rs_files_sp_release(a0.cast()) }
    rs_files_sp_release(&raw mut spell_string_pool)
}

/// `int rs_spells_cb_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_savegame_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `void rs_spells_cb_sound_ref_load(sound_ref *r) { sound_ref_load(r, false); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_sound_ref_load(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_game_sound_sound_ref_load(a0: *mut u8, a1: bool) { crate::game_sound::rs_game_sound_sound_ref_load(a0.cast(), a1) }
    rs_game_sound_sound_ref_load(a0, false)
}

/// `item_info *rs_spells_cb_unequip_slot(Character *c, int slot) { return character_unequip_slot(c, slot, true); }`: argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_unequip_slot(a0: *mut u8, a1: i32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_character_unequip_slot(a0: *mut u8, a1: i32, a2: bool) -> *mut u8 { crate::party_inventory::rs_character_unequip_slot(a0, a1, a2).cast() }
    rs_character_unequip_slot(a0, a1, true)
}

/// `int rs_spells_cb_vfx_find_tag(effect_object *fx, const char *name) { return fx->instance->find_tag(name); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_find_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_vfx_find_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_vfx_find_tag((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read(), a1)
}

/// `void rs_spells_cb_vfx_get_node_transform(effect_object *fx, vector3 *pos, matrix *orient, int node) { fx->instance->get_node_transform(pos, orient, node); }`: argument 1 = *(argument 1 + 0xb8).
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_get_node_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_vfx_get_node_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32); }
    rs_vfx_get_node_transform((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `void rs_spells_cb_vfx_get_tag_transform(effect_object *fx, int tag) { fx->instance->get_tag_transform(tag, 1, 1); }`: argument 1 = *(argument 1 + 0xb8); argument 3 = 1; argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_get_tag_transform(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_vfx_get_tag_transform(a0: *mut u8, a1: i32, a2: bool, a3: bool); }
    rs_vfx_get_tag_transform((a0.wrapping_offset(0xb8)).cast::<*mut u8>().read(), a1, true, true)
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_spells.cpp is empty under
// `retired_spells`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `int rs_spells_cb_ghost_stage() { return ghost_stage; }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_ghost_stage() -> i32 {
    extern "C" { static mut ghost: u8; }
    ((((&raw const ghost as i64)) as *const u32).read() as i64) as i32
}

/// `int rs_spells_cb_root_bone(Character *c) { return c->instance->character->mesh->skin->root_bone; }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_root_bone(a0: *mut u8) -> i32 {
    ((((((((((((((((a0 as i64) + 0x328) as *const i64).read()) + 0x40) as *const i64).read()) + 0x378) as *const i64).read()) + 0x8) as *const i64).read()) + 0x14) as *const u32).read() as i64) as i32
}

/// `void rs_spells_cb_console_unknown_summon(const char *arg) { console_printf("Unknown summon type : \"%s\"", arg); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_console_unknown_summon(arg: *const c_char) {
    extern "C" { fn rs_console_saves_console_printf(fmt: *const c_char, ...); }
    rs_console_saves_console_printf(c"Unknown summon type : \"%s\"".as_ptr(), arg)
}

/// `int rs_spells_cb_fx_add_effect(const char *name, const vector3 *pos, const matrix *m, int flag) { return fx_add_effect(name, pos, m, flag); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_fx_add_effect(name: *const u8, pos: *const u8, m: *const u8, flag: i32) -> i32 {
    extern "C" { fn rs_fx_fx_add_effect(effect: *const u8, pos: *const u8, orient: *const u8, flag: bool) -> i32; }
    rs_fx_fx_add_effect(name, pos, m, flag != 0)
}

/// `int rs_spells_cb_fx_attach(const char *eff, int h) { return fx_attach_to_character(eff, h, -1, -1, false, false); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_fx_attach(eff: *const u8, h: i32) -> i32 {
    #[inline(always)]
    unsafe fn rs_fx_fx_attach_to_character(effect: *const u8, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32 { crate::fx::rs_fx_fx_attach_to_character(effect.cast(), h, tag, source, a, b) }
    rs_fx_fx_attach_to_character(eff, h, -1, -1, false, false)
}

/// `int rs_spells_cb_game_play_sound(int h) { return game_play_sound(h, 1.0f, 0.0f, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_game_play_sound(h: i32) -> i32 {
    extern "C" { fn rs_game_sound_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32; }
    rs_game_sound_game_play_sound(h, 1.0, 0.0, 0, 0)
}

/// `Character *rs_spells_cb_living_entity_create(int ty, int ci, const vector3 *p, const matrix *m, int layer, int level, bool placed) { return living_entity_create(ty, ci, p, m, true, layer, level, 1, placed); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_living_entity_create(ty: i32, ci: i32, p: *const u8, m: *const u8, layer: i32, level: i32, placed: bool) -> *mut u8 {
    extern "C" { fn rs_living_entity_create(type_: i32, info_index: i32, pos: *const u8, orient: *const u8, a: bool, layer: i32, level: i32, _unused: i32, placed: bool) -> *mut u8; }
    rs_living_entity_create(ty, ci, p, m, true, layer, level, 1, placed)
}

/// `void rs_spells_cb_mp_broadcast_summon_handle(int h) { mp_broadcast_summon_handle(h); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_mp_broadcast_summon_handle(h: i32) {
    extern "C" { fn _Z26mp_broadcast_summon_handlei(h: i32); }
    _Z26mp_broadcast_summon_handlei(h)
}

/// `long long rs_spells_cb_mp_local_flags() { return mp_local_player ? (long long)mp_local_player->flags : -1; }`
/// flags is the player record's +0x18, unsigned.
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_mp_local_flags() -> i64 {
    extern "C" { static mut mp_local_player: *const u8; }
    let p = mp_local_player;
    if p.is_null() { -1 } else { (p.add(0x18) as *const u32).read() as i64 }
}

/// `void rs_spells_cb_mp_summon_claim_release() { mp_summon_claim_release(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_mp_summon_claim_release() {
    extern "C" { fn _Z23mp_summon_claim_releasev(); }
    _Z23mp_summon_claim_releasev()
}

/// `void rs_spells_cb_mp_summon_map_handle(int h) { mp_summon_map_handle(h); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_mp_summon_map_handle(h: i32) {
    extern "C" { fn _Z20mp_summon_map_handlei(h: i32); }
    _Z20mp_summon_map_handlei(h)
}

/// `void rs_spells_cb_rotated(vector3 *out, const vector3 *v, const matrix *m) { *out = v->rotated(*m); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_rotated(out: *mut [f32; 3], v: *const [f32; 3], m: *const u8) {
    extern "C" { fn rs_vq_v3_rotated(s: *const [f32; 3], m: *const u8, out: *mut [f32; 3]); }
    let mut t = [0f32; 3];
    rs_vq_v3_rotated(v, m, &mut t);
    *out = t;
}

/// `void rs_spells_cb_tf_parse_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_tf_parse_string(tf: *mut u8, buf: *mut c_char, size: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(t: *mut u8, dest: *mut c_char, size: i32, open_quote: c_char, close_quote: c_char) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest, size, open_quote, close_quote) }
    rs_parse_strings_ParseString(tf, buf, size, b'"' as c_char, b'"' as c_char);
}

/// `void rs_spells_cb_unrotated(vector3 *out, const vector3 *v, const matrix *m) { *out = v->unrotated(*m); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_unrotated(out: *mut [f32; 3], v: *const [f32; 3], m: *const u8) {
    extern "C" { fn rs_vq_v3_unrotated(s: *const [f32; 3], m: *const u8, out: *mut [f32; 3]); }
    let mut t = [0f32; 3];
    rs_vq_v3_unrotated(v, m, &mut t);
    *out = t;
}

/// `void rs_spells_cb_vfx_process(effect_object *fx) { fx->instance->process(0, &fx->pos, &fx->orient); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_process(fx: *mut u8) {
    extern "C" { fn rs_vfx_process(vi: *mut u8, frametime: f32, pos: *const u8, orient: *const u8) -> bool; }
    let inst = *(fx.add(0xb8) as *const *mut u8);
    rs_vfx_process(inst, 0.0, fx.add(0x1c), fx.add(0x48));
}

/// `void rs_spells_cb_vfx_set_node_world(effect_object *fx, int node, const vector3 *pos, const matrix *orient) { fx->instance->get_node_world_transform(node, *pos, *orient, 0, 0, 1); }`
#[no_mangle]
pub unsafe extern "C" fn rs_spells_cb_vfx_set_node_world(fx: *mut u8, node: i32, pos: *const [f32; 3], orient: *const [f32; 9]) {
    extern "C" { fn rs_vfx_get_node_world_transform(vi: *mut u8, node: i32, pos: *const [f32; 3], orient: *const [f32; 9], a: i32, b: i32, c: bool); }
    let inst = *(fx.add(0xb8) as *const *mut u8);
    let (p, m) = (*pos, *orient); // by value in the C++
    rs_vfx_get_node_world_transform(inst, node, &p, &m, 0, 0, true)
}

/// `spell_cast_params spell_prepare_cast(Character *, int, int, ItemType *, int, float)`: the C++ forwarder's symbol for other units' C++ (result
/// pointer first, returned).
#[no_mangle]
pub unsafe extern "C" fn _Z18spell_prepare_castP9CharacteriiP8ItemTypeif(out: *mut u8, caster: *mut u8, spell: i32, target: i32, item: *mut u8, source_type: i32, power: f32) -> *mut u8 {
    extern "C" { fn rs_spells_spell_prepare_cast(out: *mut u8, caster: *mut u8, spell: i32, target: i32, item: *mut u8, source_type: i32, power: f32); }
    rs_spells_spell_prepare_cast(out, caster, spell, target, item, source_type, power);
    out
}
