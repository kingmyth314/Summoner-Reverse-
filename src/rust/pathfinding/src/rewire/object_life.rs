//! The callbacks of modern/rust_object_life.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_object_life`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void object_life_cb_ai_begin_emerge(Character *c) { c->ai.begin_emerge(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ai_begin_emerge(a0: *mut u8) {
    extern "C" { fn rs_ai_begin_emerge(a0: *mut u8); }
    rs_ai_begin_emerge(a0.wrapping_offset(0x348))
}

/// `bool object_life_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void object_life_cb_ai_summon_emerge_update(Character *c) { c->ai.summon_emerge_update(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ai_summon_emerge_update(a0: *mut u8) {
    extern "C" { fn rs_am_summon_emerge_update(a0: *mut u8); }
    rs_am_summon_emerge_update(a0.wrapping_offset(0x348))
}

/// `char *object_life_cb_ca_pool_add_unique(const char *name) { return (char *)ca_string_pool.AddUnique(name); }`: argument 1 = &ca_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_ca_pool_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut ca_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add_unique(a0.cast(), a1.cast_const()).cast_mut() }
    rs_files_sp_add_unique(&raw mut ca_string_pool, a0)
}

/// `void object_life_cb_get_bone_transform(Character *c, vector3 *pos, matrix *orient, int bone) { c->instance->get_bone_transform(pos, orient, bone); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) { crate::character_instance::rs_ci_get_bone_transform(a0.cast(), a1.cast(), a2.cast(), a3) }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `void object_life_cb_load_party_anims(char_info *info, int weapon_class) { characterinfo_load_party_anims(info, weapon_class, true, true); }`: argument 3 = 1; argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_load_party_anims(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_characterinfo_characterinfo_load_party_anims(a0: *mut u8, a1: i32, a2: bool, a3: i32); }
    rs_characterinfo_characterinfo_load_party_anims(a0, a1, true, 1)
}

/// `void object_life_cb_script_anim_pool_reset() { charinfo_script_anim_pool.Reset(); }`: argument 1 = &charinfo_script_anim_pool.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_script_anim_pool_reset() {
    extern "C" { static mut charinfo_script_anim_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_reset(a0: *mut u8) { crate::files::rs_files_sp_reset(a0.cast()) }
    rs_files_sp_reset(&raw mut charinfo_script_anim_pool)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use crate::object_life::whole::vfn;
use core::ffi::c_char;

/// `*out = spell_prepare_cast(caster, spell, target, item, source_type, power);`: the result (13 words) is built apart and copied, so what the
/// function leaves out does not keep `*out`'s old value. The C++ left those words unwritten on its stack; here they are 0.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_prepare_cast(out: *mut u8, caster: *mut u8, spell: i32, target: i32, item: *mut u8, source_type: i32, power: f32) {
    extern "C" { fn rs_spells_spell_prepare_cast(out: *mut [u32; 13], caster: *mut u8, spell: i32, target: i32, item: *mut u8, source_type: i32, power: f32); }
    let mut t = [0u32; 13];
    rs_spells_spell_prepare_cast(&mut t, caster, spell, target, item, source_type, power);
    (out as *mut [u32; 13]).write(t);
}

/// `return fx_attach_to_character(eff, h, -1, -1, false, false);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_fx_attach(eff: *const c_char, h: i32) -> i32 {
    extern "C" { fn rs_fx_fx_attach_to_character(effect: *const c_char, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32; }
    rs_fx_fx_attach_to_character(eff, h, -1, -1, false, false)
}
/// `fx_attach_to_character(vfx, h, -1, -1, 1, 0);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_fx_attach_vfx(vfx: *const c_char, h: i32) {
    extern "C" { fn rs_fx_fx_attach_to_character(effect: *const c_char, h: i32, tag: i32, source: i32, a: bool, b: bool) -> i32; }
    rs_fx_fx_attach_to_character(vfx, h, -1, -1, true, false);
}
/// `fx_end_owned(h, b);` (its second parameter is an int)
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_fx_end_owned(h: i32, b: bool) {
    extern "C" { fn rs_fx_fx_end_owned(h: i32, destroy: i32); }
    rs_fx_fx_end_owned(h, b as i32)
}
/// `return c->instance->character->mesh->skin->root_bone;`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_root_bone(c: *mut u8) -> i32 {
    let ptr = |p: *mut u8, o: usize| (p.add(o) as *const *mut u8).read();
    let skin = ptr(ptr(ptr(ptr(c, 0x328), 0x40), 0x378), 0x8);
    (skin.add(0x14) as *const i32).read()
}
/// `return character_load(name, 1, false, alt_textures, NULL, NULL);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_character_load(name: *mut *mut c_char, alt_textures: i32) -> *mut u8 {
    extern "C" { fn rs_skeleton_character_load(names: *mut *mut c_char, num_names: i32, keep_loaded: bool, alt_textures: i32, model_pool: *mut u8, char_pool: *mut u8) -> *mut u8; }
    rs_skeleton_character_load(name, 1, false, alt_textures, core::ptr::null_mut(), core::ptr::null_mut())
}
/// `return species_is_hero(species) != 0;`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_species_is_hero(species: i32) -> bool {
    extern "C" { fn rs_characterinfo_species_is_hero(species: i32) -> i32; }
    rs_characterinfo_species_is_hero(species) != 0
}
/// `slot = multi_charinfo_slot(info); if (slot != NULL) for (i = 0; i < ca->mesh->vim->num_textures; i++) slot->textures[i] =
/// bm_reload(ca->mesh->vim->textures[i]);`: every pointer is read again in each turn, as in the C++.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_reload_slot_textures(info: *mut u8, ca: *mut u8) {
    extern "C" { fn rs_characterinfo_multi_charinfo_slot(info: *mut u8) -> *mut u8; fn rs_bitmaps_reload(bm: i32) -> i32; }
    let slot = rs_characterinfo_multi_charinfo_slot(info);
    if slot.is_null() {
        return;
    }
    let vim = || ((ca.add(0x378) as *const *mut u8).read_volatile().add(0x30) as *const *mut u8).read_volatile();
    let mut i = 0usize;
    while (i as i32) < (vim().add(0x28) as *const i32).read_volatile() {
        let bm = (vim().add(0x10 + i * 4) as *const i32).read_volatile();
        (slot.add(0x490 + i * 4) as *mut i32).write(rs_bitmaps_reload(bm));
        i += 1;
    }
}
/// `party_remove_member(c->get_name());`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_party_remove_member(c: *mut u8) {
    extern "C" {  fn rs_party_remove_member(name: *const c_char) -> bool; }
    #[inline(always)]
    unsafe fn rs_char_records_get_name(c: *mut u8) -> *mut c_char { crate::char_records::game::rs_char_records_get_name(c.cast()) }
    rs_party_remove_member(rs_char_records_get_name(c));
}
/// `party_add_member(c->get_name());`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_party_add_member(c: *mut u8) {
    extern "C" {  fn rs_party_add_member(name: *const c_char) -> *mut u8; }
    #[inline(always)]
    unsafe fn rs_char_records_get_name(c: *mut u8) -> *mut c_char { crate::char_records::game::rs_char_records_get_name(c.cast()) }
    rs_party_add_member(rs_char_records_get_name(c));
}
/// `return &level_mempool;`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_level_mempool() -> *mut u8 {
    extern "C" { static mut level_mempool: u8; }
    &raw mut level_mempool
}
/// `return &summon_mempool;`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_summon_mempool() -> *mut u8 {
    extern "C" { static mut summon_mempool: u8; }
    &raw mut summon_mempool
}
/// `printf("deinit for container with handle %d\n", handle);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_printf_container(handle: i32) {
    crate::glue::cfmt::printf!(c"deinit for container with handle %d\n".as_ptr(), handle);
}
/// `printf("Destroying AA\n");`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_printf_destroying_aa() {
    crate::glue::cfmt::printf!(c"Destroying AA\n".as_ptr());
}
/// `delete[] (unsigned char *)p;`: nothing for a null pointer.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_delete_array(p: *mut u8) {
    #[inline(always)]
    unsafe fn rs_allocators_delete_array(p: *mut u8) { crate::allocators::rs_allocators_delete_array(p.cast()) }
    if !p.is_null() {
        rs_allocators_delete_array(p)
    }
}

/// `o->deinit();`: slot 0 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_deinit(p: *mut u8) {
    let f: unsafe extern "C" fn(*mut u8) = core::mem::transmute(vfn(p, 0));
    f(p)
}

/// `DebugError("D:\\projects\\Summoner\\pccode\\vsdk\\ca\\skeleton.cpp", 150, ...);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_skeleton_error() {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\vsdk\\ca\\skeleton.cpp".as_ptr(), 150, c"Too many skeletons".as_ptr())
}

/// `DebugError("D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr.cpp", 0x22f, ...);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_screenshot_error() {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr.cpp".as_ptr(), 0x22f, c"The current screen mode doesn't support print screen... see your graphics guy.\n".as_ptr())
}

/// `return new character_instance(ca);`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_new_character_instance(ca: *mut u8) -> *mut u8 {
    crate::object_life::whole::rs_new_character_instance(ca)
}
/// `new (c) Character;`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_character_ctor(c: *mut u8) {
    crate::object_life::whole::rs_ctor_Character(c)
}
/// `c->~Character();`
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_character_dtor(c: *mut u8) {
    crate::object_life::whole::rs_dtor_Character(c)
}
/// `mp_spell_cast_sync(req);` (no multiplayer in this exe: mp_stub's function logs once)
#[no_mangle]
pub unsafe extern "C" fn object_life_cb_mp_cast_sync(req: *mut u8) {
    extern "C" { fn _Z18mp_spell_cast_syncP18spell_cast_request(req: *mut core::ffi::c_void); }
    _Z18mp_spell_cast_syncP18spell_cast_request(req.cast())
}
