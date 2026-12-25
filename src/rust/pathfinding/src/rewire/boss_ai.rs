//! modern/rust_boss_ai.cpp in Rust, for the builds that retire the module (`retired_boss_ai`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use core::ptr::null_mut;

/// `void rs_cb_ba_page_in_textures(Character *c) { c->instance->page_in_textures(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_page_in_textures(a0: *mut u8) {
    extern "C" { fn rs_ci_page_in_textures(a0: *mut u8); }
    rs_ci_page_in_textures((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `int rs_cb_ba_fx_create_spell_effect_at(int spell, int caster, int owner, int ms) { return fx_create_spell_effect_at(spell, caster, owner, ms, NULL, NULL); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_fx_create_spell_effect_at(spell: i32, caster: i32, owner: i32, ms: i32) -> i32 {
    extern "C" { fn rs_fx_fx_create_spell_effect_at(spell: i32, caster: i32, owner: i32, ms: i32, pos: *mut u8, orient: *mut u8) -> i32; }
    rs_fx_fx_create_spell_effect_at(spell, caster, owner, ms, null_mut(), null_mut())
}

/// `void rs_cb_ba_get_hit_by_spell(Character *c, int spell, int source) { c->get_hit_by_spell(spell, source, 0, 0, 0, 0, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_get_hit_by_spell(c: *mut u8, spell: i32, source: i32) {
    #[inline(always)]
    unsafe fn rs_char_harm_get_hit_by_spell(c: *mut u8, spell: i32, source: i32, pos: *mut u8, orient: *mut u8, source_type: i32, item: *mut u8, power: f32, preloaded: i32) { crate::char_harm::spell_hit::rs_char_harm_get_hit_by_spell(c.cast(), spell, source, pos.cast(), orient.cast(), source_type, item.cast(), power, preloaded) }
    rs_char_harm_get_hit_by_spell(c, spell, source, null_mut(), null_mut(), 0, null_mut(), 0.0, 0)
}

/// `int rs_cb_ba_get_special_skill(living_combat *lc) { return lc->get_special_skill(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_get_special_skill(lc: *mut u8) -> i32 {
    extern "C" { fn rs_combat_get_special_skill(c: *mut u8) -> i32; }
    rs_combat_get_special_skill(lc)
}

/// `Character *rs_cb_ba_living_entity_create(int type, int info, const vector3 *pos, const matrix *orient, bool a, int layer) { return living_entity_create(type, info, pos, orient, a, layer, 0, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_living_entity_create(ty: i32, info: i32, pos: *mut u8, orient: *mut u8, a: bool, layer: i32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_living_entity_create(ty: i32, info: i32, pos: *mut u8, orient: *mut u8, a: bool, layer: i32, level: i32, unused: i32, placed: bool) -> *mut u8 { crate::characters::rs_living_entity_create(ty, info, pos.cast_const(), orient.cast_const(), a, layer, level, unused, placed) }
    rs_living_entity_create(ty, info, pos, orient, a, layer, 0, 0, false)
}

/// `bool rs_cb_ba_mp_is_client() { return MP_IS_CLIENT() ? true : false; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_mp_is_client() -> bool {
    super::world::mp_is_client()
}

/// `void rs_cb_ba_set_40(living_combat *lc, int n) { lc->set_40(n); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_set_40(lc: *mut u8, n: i32) {
    extern "C" { fn rs_combat_set_40(c: *mut u8, n: i32); }
    rs_combat_set_40(lc, n)
}

/// `int rs_cb_ba_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ba_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `const rs_ba_refs_t rs_ba_refs = { &living_list, ... };`: the addresses of the data the module reads and writes (boss_ai.rs, rs_ba_refs_t; the
/// same order). The offsets are the fields' places in the Rust statics, from the relocations of the C++ table.
#[repr(transparent)]
pub struct Refs([*const u8; 40]);
unsafe impl Sync for Refs {}
#[no_mangle]
pub static rs_ba_refs: Refs = {
    extern "C" {
        static living_list: u8;
        static party_list: u8;
        static cur_character: u8;
        static game_flags: u8;
        static level_info: u8;
        static num_char_infos: u8;
        static char_infos: u8;
        static character_size_heights: u8;
        static character_size_radii: u8;
        static boss_rider_sound_timer: u8;
        static lamp_glow_bitmap: u8;
        static pf_graphs: u8;
        static serpent: u8;
        static tiger: u8;
        static phoenix: u8;
        static ghost: u8;
        static gsal: u8;
        static titus: u8;
        static pyrul: u8;
        static murod_oni: u8;
        static murod_threat_table: u8;
        static evil_urath_threat_table: u8;
        static evil_joseph: u8;
        static evil_urath_current_move: u8;
        static machival: u8;
    }
    // The address of a static plus a constant: nothing is read.
    Refs([
        &raw const living_list,                             // a_living_list
        &raw const party_list,                              // a_party_list
        &raw const cur_character,                           // a_cur_character
        &raw const game_flags,                              // a_game_flags
        &raw const level_info,                              // a_level_filename
        &raw const num_char_infos,                          // a_num_char_infos
        &raw const char_infos,                              // a_char_infos
        &raw const character_size_heights,                  // a_size_heights
        &raw const character_size_radii,                    // a_size_radii
        &raw const boss_rider_sound_timer,                  // a_sound_timer
        &raw const lamp_glow_bitmap,                        // a_lamp_glow_bitmap
        &raw const pf_graphs,                               // a_pf_graphs
        (&raw const serpent).wrapping_offset(0x5f0),        // a_serpent_part_busy
        (&raw const serpent).wrapping_offset(0x608),        // a_serpent_part_move
        (&raw const serpent).wrapping_offset(0x514),        // a_serpent_handle
        (&raw const serpent).wrapping_offset(0x500),        // a_serpent_timer_attack
        &raw const serpent,                                 // a_serpent_stage
        &raw const tiger,                                   // a_tiger_stage
        &raw const phoenix,                                 // a_phoenix_stage
        &raw const ghost,                                   // a_ghost_stage
        (&raw const gsal).wrapping_offset(0x1c),            // a_threat[0] giant_salamanka_threat_table
        (&raw const tiger).wrapping_offset(0x38),           // a_threat[1] tiger_threat_table
        (&raw const serpent).wrapping_offset(0x550),        // a_threat[2] serpent_threat_table
        (&raw const phoenix).wrapping_offset(0x51c),        // a_threat[3] phoenix_threat_table
        (&raw const ghost).wrapping_offset(0x510),          // a_threat[4] ghost_rider_threat_table
        (&raw const titus).wrapping_offset(0x10),           // a_threat[5] titus_threat_table
        (&raw const pyrul).wrapping_offset(0x14),           // a_threat[6] pyrul_threat_table
        (&raw const murod_oni).wrapping_offset(0x4),        // a_threat[7] murod_oni_threat_table
        &raw const murod_threat_table,                      // a_threat[8] murod_threat_table
        &raw const evil_urath_threat_table,                 // a_threat[9] evil_urath_threat_table
        (&raw const evil_joseph).wrapping_offset(0x4),      // a_threat[10] evil_joseph_threat_table
        (&raw const tiger).wrapping_offset(0x1c8),          // a_cur_move[0] tiger_cur_move
        (&raw const phoenix).wrapping_offset(0x500),        // a_cur_move[1] phoenix_cur_attack
        (&raw const ghost).wrapping_offset(0x500),          // a_cur_move[2] ghost_cur_move
        (&raw const titus).wrapping_offset(0x568),          // a_cur_move[3] titus_current_move
        (&raw const pyrul).wrapping_offset(0x568),          // a_cur_move[4] pyrul_cur_move
        (&raw const murod_oni).wrapping_offset(0x2d8),      // a_cur_move[5] murod_oni_current_move
        &raw const evil_urath_current_move,                 // a_cur_move[6] evil_urath_current_move
        (&raw const evil_joseph).wrapping_offset(0x2d8),    // a_cur_move[7] evil_joseph_current_move
        (&raw const machival).wrapping_offset(0x2e0),       // a_cur_move[8] machival_current_move
    ])
};
