//! The callbacks of modern/rust_skill_spell.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_skill_spell`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void skill_spell_cb_ai_add_cast_at_point(void *c, int spell, float *pos, int layer, int priority) { C(c)->ai.add_cast_at_point(spell, (vector3 *)pos, layer, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_cast_at_point(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32, a4: i32) {
    extern "C" { fn rs_ai_add_cast_at_point(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32, a4: i32) -> i32; }
    rs_ai_add_cast_at_point(a0.wrapping_offset(0x348), a1, a2, a3, a4);
}

/// `void skill_spell_cb_ai_add_cast_at_target(void *c, int spell, void *target, int priority) { C(c)->ai.add_cast_at_target(spell, C(target), priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_cast_at_target(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_ai_add_cast_at_target(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32) -> i32; }
    rs_ai_add_cast_at_target(a0.wrapping_offset(0x348), a1, a2, a3);
}

/// `void skill_spell_cb_ai_add_cast_spell(void *c, int spell, int priority) { C(c)->ai.add_cast_spell(spell, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) {
    extern "C" { fn rs_ai_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ai_add_cast_spell(a0.wrapping_offset(0x348), a1, a2);
}

/// `void skill_spell_cb_ai_add_hide(void *c) { C(c)->ai.add_hide(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_hide(a0: *mut u8) {
    extern "C" { fn rs_ai_add_hide(a0: *mut u8) -> i32; }
    rs_ai_add_hide(a0.wrapping_offset(0x348));
}

/// `void skill_spell_cb_ai_add_skill_from_behind(void *c, void *target, int priority) { C(c)->ai.add_skill_from_behind(C(target), priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_skill_from_behind(a0: *mut u8, a1: *mut u8, a2: i32) {
    extern "C" { fn rs_ai_add_skill_from_behind(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_ai_add_skill_from_behind(a0.wrapping_offset(0x348), a1, a2);
}

/// `void skill_spell_cb_ai_add_sneak(void *c) { C(c)->ai.add_sneak(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_add_sneak(a0: *mut u8) {
    extern "C" { fn rs_ai_add_sneak(a0: *mut u8) -> i32; }
    rs_ai_add_sneak(a0.wrapping_offset(0x348));
}

/// `bool skill_spell_cb_ai_is_attacking(void *c) { return C(c)->ai.is_attacking(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_is_attacking(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_attacking(a0: *mut u8) -> bool; }
    rs_ai_is_attacking(a0.wrapping_offset(0x348))
}

/// `bool skill_spell_cb_ai_is_casting(void *c) { return C(c)->ai.is_casting(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_is_casting(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_casting(a0: *mut u8) -> bool; }
    rs_ai_is_casting(a0.wrapping_offset(0x348))
}

/// `bool skill_spell_cb_ai_is_mode(void *c, int mode, int sub) { return C(c)->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `int skill_spell_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void skill_spell_cb_two_stage_get(bool *open, bool *locked, void *l) { savegame_state.two_stage_get(open, locked, (lobj *)l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void skill_spell_cb_two_stage_set(bool open, bool locked, void *l) { savegame_state.two_stage_set(open, locked, (lobj *)l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `int skill_spell_cb_char_ap(void *c) { return C(c)->ap; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_ap(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x662) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `unsigned skill_spell_cb_char_flags(void *c) { return C(c)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int skill_spell_cb_char_handle(void *c) { return C(c)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `int skill_spell_cb_char_info_level(void *c) { return C(c)->info->level; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_info_level(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x40) as *const u32).read() as i64) as i32
}

/// `int skill_spell_cb_char_level(void *c) { return C(c)->level; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_level(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x664) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `unsigned skill_spell_cb_char_obj_flags(void *c) { return C(c)->obj_flags; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_obj_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x94) as *const u32).read() as i64) as i32
}

/// `int skill_spell_cb_char_obj_type(void *c) { return C(c)->type; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_obj_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `float *skill_spell_cb_char_pos(void *c) { return (float *)&C(c)->pos; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x1c) as *mut u8
}

/// `int skill_spell_cb_char_species(void *c) { return C(c)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `void *skill_spell_cb_char_weapon(void *c) { return C(c)->equipment[5]; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_char_weapon(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x7f0) as *const i64).read()) as *mut u8
}

/// `float skill_spell_cb_container_lock(void *box) { return ((container *)box)->lock; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_container_lock(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x134) as *const f32).read()
}

/// `float skill_spell_cb_door_lock(void *door) { return ((door_info *)door)->lock; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_door_lock(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x58) as *const f32).read()
}

/// `int skill_spell_cb_item_value(void *item) { return ((item_info *)item)->type->value; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_item_value(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x8) as *const i64).read()) + 0x28) as *const u32).read() as i64) as i32
}

/// `int skill_spell_cb_item_weapon_class(void *item) { return ((item_info *)item)->type->weapon_class; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_item_weapon_class(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x8) as *const i64).read()) + 0xc8) as *const u32).read() as i64) as i32
}

/// `int skill_spell_cb_leader_num_progression() { return party_leader->num_progression; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_leader_num_progression() -> i32 {
    extern "C" { static mut party_leader: u8; }
    (((((((&raw const party_leader as i64)) as *const i64).read()) + 0x30) as *const u32).read() as i64) as i32
}

/// `const char *skill_spell_cb_lobj_name(void *l) { return ((lobj *)l)->name; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_lobj_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `void *skill_spell_cb_summon_player_mp_owner() { return summon_player->mp_owner; }`
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_summon_player_mp_owner() -> *mut u8 {
    extern "C" { static mut summon_player: u8; }
    (((((((&raw const summon_player as i64)) as *const i64).read()) + 0x20) as *const i64).read()) as *mut u8
}

/// `void skill_spell_cb_level_script_use(const char *name) { level_script_use(name); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_level_script_use(a0: *mut u8) {
    extern "C" { fn rs_ls_core_level_script_use(a0: *mut u8) -> i8; }
    rs_ls_core_level_script_use(a0);
}

/// `void skill_spell_cb_party_cycle(int dir) { party_cycle(dir); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn skill_spell_cb_party_cycle(a0: i32) {
    extern "C" { fn rs_ui_core_party_cycle(a0: i32) -> i32; }
    rs_ui_core_party_cycle(a0);
}
