//! The callbacks of modern/rust_side_screens.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_side_screens`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int side_screens_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int side_screens_cb_get_quest_bit(int i) { return savegame_state.get_quest_bit(i); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_get_quest_bit(a0: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_quest_bit(a0: *mut u8, a1: i32) -> i32; }
    rs_ls_core_get_quest_bit(&raw mut savegame_state, a0)
}

/// `void side_screens_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void side_screens_cb_two_stage_get(bool *open, bool *locked, void *l) { savegame_state.two_stage_get(open, locked, (lobj *)l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void side_screens_cb_two_stage_set(bool open, bool locked, void *l) { savegame_state.two_stage_set(open, locked, (lobj *)l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `unsigned side_screens_cb_arg_type() { return arg_type; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_arg_type() -> i32 {
    extern "C" { static mut arg_type: u8; }
    ((((&raw const arg_type as i64)) as *const u32).read() as i64) as i32
}

/// `float side_screens_cb_char_hp(void *c) { return C(c)->hp; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_hp(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x65c) as *const f32).read()
}

/// `unsigned side_screens_cb_char_info_flags(void *c) { return C(c)->info->flags; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_info_flags(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x300) as *const u32).read() as i64) as i32
}

/// `const char *side_screens_cb_char_info_name(void *c) { return C(c)->info->name; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_info_name(a0: *mut u8) -> *mut u8 {
    (((((((a0 as i64) + 0x788) as *const i64).read())) as *const i64).read()) as *mut u8
}

/// `int side_screens_cb_char_level(void *c) { return C(c)->level; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_level(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x664) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `void *side_screens_cb_char_live_next(void *c) { return C(c)->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `void *side_screens_cb_char_weapon(void *c) { return C(c)->equipment[5]; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_weapon(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x7f0) as *const i64).read()) as *mut u8
}

/// `int side_screens_cb_console_calling() { return calling_a_command_function; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_console_calling() -> i32 {
    extern "C" { static mut calling_a_command_function: u8; }
    ((((&raw const calling_a_command_function as i64)) as *const u32).read() as i64) as i32
}

/// `int side_screens_cb_console_help() { return doing_help_for_comand; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_console_help() -> i32 {
    extern "C" { static mut doing_help_for_comand: u8; }
    ((((&raw const doing_help_for_comand as i64)) as *const u32).read() as i64) as i32
}

/// `int side_screens_cb_console_status() { return checking_status_for_command; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_console_status() -> i32 {
    extern "C" { static mut checking_status_for_command: u8; }
    ((((&raw const checking_status_for_command as i64)) as *const u32).read() as i64) as i32
}

/// `char **side_screens_cb_damage_type_name_slot(int i) { return damage_type_loc_names[i]; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_damage_type_name_slot(a0: i32) -> *mut u8 {
    extern "C" { static mut damage_type_loc_names: u8; }
    ((((&raw const damage_type_loc_names as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `int side_screens_cb_info_damage(void *c) { return (unsigned short)C(c)->info->damage; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_info_damage(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x48) as *const u16).read() as i64) as i32
}

/// `const char *side_screens_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `float side_screens_cb_level_session_time() { return level_session_time; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_level_session_time() -> f32 {
    extern "C" { static mut level_info: u8; }
    (((&raw const level_info as i64) + 0x60) as *const f32).read()
}

/// `void *side_screens_cb_living_inactive_head() { return &living_list_inactive; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_living_inactive_head() -> *mut u8 {
    extern "C" { static mut living_list_inactive: u8; }
    (&raw const living_list_inactive as i64) as *mut u8
}

/// `void *side_screens_cb_lobj_at(int i) { return &lobjs[i]; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_lobj_at(a0: i32) -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    (((((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) << 4) + ((((&raw const level_s3d as i64) + 0x40) as *const i64).read())) as *mut u8
}

/// `unsigned side_screens_cb_mempool_offset() { return level_mempool.offset; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_mempool_offset() -> i32 {
    extern "C" { static mut level_mempool: u8; }
    ((((&raw const level_mempool as i64) + 0xc) as *const u32).read() as i64) as i32
}

/// `void *side_screens_cb_party_head() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_party_head() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `void *side_screens_cb_player_next(void *p) { return ((Player *)p)->next; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `const char *side_screens_cb_quest_name(void *q) { return Q(q)->name; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_quest_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `unsigned char side_screens_cb_quest_side(void *q) { return Q(q)->side_quest; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_quest_side(a0: *mut u8) -> u8 {
    ((((a0 as i64) + 0x8) as *const u8).read() as i64) as u8
}

/// `const char *side_screens_cb_quest_step_text(void *q, int step) { return Q(q)->steps[step].text; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_quest_step_text(a0: *mut u8, a1: i32) -> *mut u8 {
    ((((a0 as i64) + (((a1 as u32 as i64) as i32 as i64) << 4) + 0x10) as *const i64).read()) as *mut u8
}

/// `char **side_screens_cb_resistance_level_name_slot(int r) { return resistance_level_names[r]; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_resistance_level_name_slot(a0: i32) -> *mut u8 {
    extern "C" { static mut resistance_level_names: u8; }
    ((((&raw const resistance_level_names as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `char *side_screens_cb_string_buffer() { return string_buffer; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_string_buffer() -> *mut u8 {
    extern "C" { static mut string_buffer: u8; }
    (&raw const string_buffer as i64) as *mut u8
}

/// `int side_screens_cb_weapon_damage(void *w) { return (unsigned short)((item_info *)w)->type->damage; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_weapon_damage(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x8) as *const i64).read()) + 0xa8) as *const u16).read() as i64) as i32
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::c_char;
extern "C" {
    static mut quest_table: u8;
    static mut journal_repeat_timer: i32;
    static mut assess_repeat_timer: i32;
    static mut credits_timer: i32;
}

/// `static RealtimeTimer *timer_of(int t) { return t == 0 ? &journal_repeat_timer : t == 1 ? &assess_repeat_timer : &credits_timer; }`
unsafe fn timer_of(t: i32) -> *mut i32 {
    match t {
        0 => &raw mut journal_repeat_timer,
        1 => &raw mut assess_repeat_timer,
        _ => &raw mut credits_timer,
    }
}

/// `void *side_screens_cb_quest_at(int i) { return &quest_table[i]; }` (quest_info: 0xd8 bytes)
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_quest_at(i: i32) -> *mut u8 {
    (&raw mut quest_table).wrapping_offset(i as isize * 0xd8)
}

/// `int side_screens_cb_quest_index(void *q) { return (int)(Q(q) - quest_table); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_quest_index(q: *mut u8) -> i32 {
    ((q as isize - &raw const quest_table as isize) / 0xd8) as i32
}

/// `void side_screens_cb_info_resistance(void *c, int *out) { memcpy(out, &C(c)->info->resistance, sizeof(resistance_set)); }` (0x1c bytes)
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_info_resistance(c: *mut u8, out: *mut i32) {
    let info = *(c.add(0x788) as *const *const u8);
    core::ptr::copy_nonoverlapping(info.add(0x150), out as *mut u8, 0x1c);
}

/// `int side_screens_cb_player_species(void *p) { return living_from_handle(((Player *)p)->handle)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_player_species(p: *mut u8) -> i32 {
    extern "C" { fn rs_living_from_handle(handle: i32) -> *mut u8; }
    let c = rs_living_from_handle(*(p.add(0x14) as *const i32));
    *((*(c.add(0x788) as *const *const u8)).add(0x20) as *const i32)
}

/// `void side_screens_cb_mempool_set_offset(unsigned off) { level_mempool.offset = off; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_mempool_set_offset(off: u32) {
    extern "C" { static mut level_mempool: u8; }
    *((&raw mut level_mempool).add(0xc) as *mut u32) = off;
}

/// `void side_screens_cb_ui_screen_stop_player() { ui_screen_stop_player(); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_ui_screen_stop_player() {
    extern "C" { #[link_name = "_Z21ui_screen_stop_playerv"] fn ui_screen_stop_player(); }
    ui_screen_stop_player()
}

/// `void side_screens_cb_timer_invalidate(int t) { timer_of(t)->invalidate(); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_timer_invalidate(t: i32) {
    extern "C" { fn rs_mem_time_rt_invalidate(t: *mut i32); }
    rs_mem_time_rt_invalidate(timer_of(t))
}

/// `void side_screens_cb_timer_set_timeout(int t, int ms) { timer_of(t)->SetTimeout(ms); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_timer_set_timeout(t: i32, ms: i32) {
    extern "C" { fn rs_mem_time_rt_SetTimeout(t: *mut i32, ms: i32); }
    rs_mem_time_rt_SetTimeout(timer_of(t), ms)
}

/// `bool side_screens_cb_timer_valid(int t) { return timer_of(t)->valid(); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_timer_valid(t: i32) -> bool {
    extern "C" { fn rs_mem_time_rt_valid(t: *const i32) -> bool; }
    rs_mem_time_rt_valid(timer_of(t))
}

/// `bool side_screens_cb_timer_elapsed(int t) { return timer_of(t)->elapsed(); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_timer_elapsed(t: i32) -> bool {
    extern "C" { fn rs_mem_time_rt_elapsed(t: *const i32) -> bool; }
    rs_mem_time_rt_elapsed(timer_of(t))
}

/// `float side_screens_cb_char_get_protection(void *c) { return COMBAT_M(C(c))->get_protection(); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_get_protection(c: *mut u8) -> f32 {
    extern "C" { fn rs_combat_get_protection(m: *mut u8) -> f32; }
    rs_combat_get_protection(c.add(0x5a8))
}

/// `bool side_screens_cb_char_has_current_move(void *c) { return C(c)->get_current_move() != NULL; }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_char_has_current_move(c: *mut u8) -> bool {
    #[inline(always)]
    unsafe fn rs_char_motion_get_current_move(c: *mut u8) -> *mut u8 { crate::char_motion::rs_char_motion_get_current_move(c.cast()).cast() }
    !rs_char_motion_get_current_move(c).is_null()
}

/// `int side_screens_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `size_t side_screens_cb_strcspn(const char *s, const char *set) { return strcspn(s, set); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_strcspn(s: *const c_char, set: *const c_char) -> usize {
    extern "C" { fn strcspn(s: *const c_char, set: *const c_char) -> usize; }
    strcspn(s, set)
}

/// `return sprintf(out, f, name, level, hp, max_hp, damage, protection, magic);`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_sprintf_assess(out: *mut c_char, f: *const c_char, name: *const c_char, level: i32, hp: i32, max_hp: i32,
                                                        damage: i32, protection: i32, magic: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, name, level, hp, max_hp, damage, protection, magic)
}

/// `int side_screens_cb_sprintf_ss(char *out, const char *f, const char *a, const char *b) { return sprintf(out, f, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_sprintf_ss(out: *mut c_char, f: *const c_char, a: *const c_char, b: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, b)
}

/// `l->pos = door->open_pos; door->open_orient.to_matrix_b(&l->orient);`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_lobj_set_open_pose(l: *mut u8, door: *mut u8) {
    #[inline(always)]
    unsafe fn rs_vq_q_to_matrix_b(q: *const u8, out: *mut u8) { crate::vecquat::rs_vq_q_to_matrix_b(q.cast(), out.cast()) }
    *(l.add(0x28) as *mut [f32; 3]) = *(door.add(0x28) as *const [f32; 3]);
    rs_vq_q_to_matrix_b(door.add(0x34), l.add(0x34))
}

/// `void side_screens_cb_movie_play(const char *name) { movie_play(name); }`
#[no_mangle]
pub unsafe extern "C" fn side_screens_cb_movie_play(name: *const c_char) {
    extern "C" { fn rs_movie_play(name: *const c_char); }
    rs_movie_play(name)
}
