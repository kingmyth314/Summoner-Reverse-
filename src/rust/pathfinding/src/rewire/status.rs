//! The callbacks of modern/rust_status.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_status`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int status_cb_ai_get_combat_style(void *c) { return AI_M(C(c))->get_combat_style(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn status_cb_ai_get_combat_style(a0: *mut u8) -> i32 {
    extern "C" { fn rs_ai_get_combat_style(a0: *mut u8) -> i32; }
    rs_ai_get_combat_style(a0.wrapping_offset(0x348))
}

/// `void status_cb_ai_set_18(void *c, int style) { AI_M(C(c))->set_18(style); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn status_cb_ai_set_18(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_ai_set_18(a0: *mut u8, a1: i32); }
    rs_ai_set_18(a0.wrapping_offset(0x348), a1)
}

/// `bool status_cb_timer_elapsed() { return status_button_timer.elapsed(); }`: argument 1 = &status_button_timer.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_elapsed() -> bool {
    extern "C" { static mut status_button_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_rt_elapsed(a0: *mut u8) -> bool { crate::mem_time::rs_mem_time_rt_elapsed(a0.cast_const().cast()) }
    rs_mem_time_rt_elapsed(&raw mut status_button_timer)
}

/// `void status_cb_timer_invalidate() { status_button_timer.invalidate(); }`: argument 1 = &status_button_timer.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_invalidate() {
    extern "C" { static mut status_button_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_rt_invalidate(a0: *mut u8) { crate::mem_time::rs_mem_time_rt_invalidate(a0.cast()) }
    rs_mem_time_rt_invalidate(&raw mut status_button_timer)
}

/// `void status_cb_timer_set_timeout(int ms) { status_button_timer.SetTimeout(ms); }`: argument 1 = &status_button_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_set_timeout(a0: i32) {
    extern "C" { static mut status_button_timer: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_mem_time_rt_SetTimeout(a0: *mut u8, a1: i32) { crate::mem_time::rs_mem_time_rt_SetTimeout(a0.cast(), a1) }
    rs_mem_time_rt_SetTimeout(&raw mut status_button_timer, a0)
}

/// `bool status_cb_timer_valid() { return status_button_timer.valid(); }`: argument 1 = &status_button_timer.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_valid() -> bool {
    extern "C" { static mut status_button_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_rt_valid(a0: *mut u8) -> bool { crate::mem_time::rs_mem_time_rt_valid(a0.cast_const().cast()) }
    rs_mem_time_rt_valid(&raw mut status_button_timer)
}

/// `int status_cb_char_ap(void *c) { return C(c)->ap; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_ap(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x662) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `unsigned status_cb_char_flags(void *c) { return C(c)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int status_cb_char_handle(void *c) { return C(c)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `float status_cb_char_hp(void *c) { return C(c)->hp; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_hp(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x65c) as *const f32).read()
}

/// `void *status_cb_char_info(void *c) { return C(c)->info; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_info(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x788) as *const i64).read()) as *mut u8
}

/// `unsigned status_cb_char_info_flags(void *c) { return C(c)->info->flags; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_info_flags(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x300) as *const u32).read() as i64) as i32
}

/// `const char *status_cb_char_info_name(void *c) { return C(c)->info->name; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_info_name(a0: *mut u8) -> *mut u8 {
    (((((((a0 as i64) + 0x788) as *const i64).read())) as *const i64).read()) as *mut u8
}

/// `void *status_cb_char_instance(void *c) { return C(c)->instance; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_instance(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x328) as *const i64).read()) as *mut u8
}

/// `int status_cb_char_level(void *c) { return C(c)->level; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_level(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x664) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `void *status_cb_char_live_next(void *c) { return C(c)->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `unsigned char *status_cb_char_skill_ptr(void *c) { return C(c)->skill; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_skill_ptr(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x678) as *mut u8
}

/// `int status_cb_char_species(void *c) { return C(c)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `int status_cb_char_type(void *c) { return C(c)->type; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `void *status_cb_char_weapon(void *c) { return C(c)->equipment[5]; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_weapon(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x7f0) as *const i64).read()) as *mut u8
}

/// `int status_cb_char_xp(void *c) { return C(c)->xp; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_char_xp(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x668) as *const u32).read() as i64) as i32
}

/// `int status_cb_gr_max_h() { return gr_screen.max_h; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_gr_max_h() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    ((((&raw const gr_screen as i64) + 0x8) as *const u32).read() as i64) as i32
}

/// `int status_cb_gr_max_w() { return gr_screen.max_w; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_gr_max_w() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    ((((&raw const gr_screen as i64) + 0x4) as *const u32).read() as i64) as i32
}

/// `int *status_cb_gr_offset_ptr(bool y) { return y ? &gr_screen.offset_y : &gr_screen.offset_x; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_gr_offset_ptr(a0: bool) -> *mut u8 {
    extern "C" { static mut gr_screen: u8; }
    (((&raw const gr_screen as i64) + ((a0 as u32 as i64) as u8 as i64) * 4) + 0x2c) as *mut u8
}

/// `int status_cb_player_num_progression(void *p) { return ((Player *)p)->num_progression; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_player_num_progression(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x30) as *const u32).read() as i64) as i32
}

/// `int *status_cb_player_skill_points_ptr(void *p) { return &((Player *)p)->skill_points; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_player_skill_points_ptr(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x194) as *mut u8
}

/// `char **status_cb_skill_description_slot(int skill) { return skill_table[skill].description; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_skill_description_slot(a0: i32) -> *mut u8 {
    extern "C" { static mut skill_table: u8; }
    ((((&raw const skill_table as i64) + (((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) * 8 + 0x38) as *const i64).read()) as *mut u8
}

/// `char **status_cb_skill_name_slot(int skill) { return skill_table[skill].name; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_skill_name_slot(a0: i32) -> *mut u8 {
    extern "C" { static mut skill_table: u8; }
    ((((&raw const skill_table as i64) + (((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) * 8) as *const i64).read()) as *mut u8
}

/// `void *status_cb_summon_player() { return summon_player; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_summon_player() -> *mut u8 {
    extern "C" { static mut summon_player: u8; }
    ((((&raw const summon_player as i64)) as *const i64).read()) as *mut u8
}

/// `int status_cb_weapon_damage(void *w) { return (unsigned short)((item_info *)w)->type->damage; }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_weapon_damage(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x8) as *const i64).read()) + 0xa8) as *const u16).read() as i64) as i32
}

/// `void status_cb_gr_set_alpha_test(bool enable) { gr_set_alpha_test(enable); }`: argument 1: zeroext i1 to zeroext i8.
#[no_mangle]
pub unsafe extern "C" fn status_cb_gr_set_alpha_test(a0: bool) {
    extern "C" { fn rs_gr2d_set_alpha_test(a0: u8); }
    rs_gr2d_set_alpha_test(a0 as u8)
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::c_char;
extern "C" {
    fn rs_status_confirm_skills_cb(button: i32);
    fn rs_status_confirm_skills_b_cb(button: i32);
    fn rs_status_confirm_skills_b_cb2(button: i32);
}
/// `void (*const status_cb_ptr_confirm_skills_cb)(int) = status_confirm_skills_cb;`
#[no_mangle]
pub static status_cb_ptr_confirm_skills_cb: unsafe extern "C" fn(i32) = rs_status_confirm_skills_cb;
/// `void (*const status_cb_ptr_confirm_skills_b_cb)(int) = status_confirm_skills_b_cb;`
#[no_mangle]
pub static status_cb_ptr_confirm_skills_b_cb: unsafe extern "C" fn(i32) = rs_status_confirm_skills_b_cb;
/// `void (*const status_cb_ptr_confirm_skills_b_cb2)(int) = status_confirm_skills_b_cb2;`
#[no_mangle]
pub static status_cb_ptr_confirm_skills_b_cb2: unsafe extern "C" fn(i32) = rs_status_confirm_skills_b_cb2;

/// `*level = ((Player *)p)->progression[i].level; *skill = ((Player *)p)->progression[i].skill;` ({ int skill, level, x; } each)
#[no_mangle]
pub unsafe extern "C" fn status_cb_player_progression(p: *mut u8, i: i32, level: *mut i32, skill: *mut i32) {
    *level = *(*(p.add(0x38) as *const *const i32)).offset(i as isize * 3 + 1);
    *skill = *(*(p.add(0x38) as *const *const i32)).offset(i as isize * 3);
}

/// `void status_cb_new_icam_load(void *table, const char *filename) { new_icam_load(table, filename); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_new_icam_load(table: *mut u8, filename: *const c_char) {
    extern "C" { fn rs_path_assets_new_icam_load(table: *mut u8, name: *const c_char); }
    rs_path_assets_new_icam_load(table, filename)
}

/// `void status_cb_ui_screen_stop_player() { ui_screen_stop_player(); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_ui_screen_stop_player() {
    extern "C" { #[link_name = "_Z21ui_screen_stop_playerv"] fn ui_screen_stop_player(); }
    ui_screen_stop_player()
}

/// `void status_cb_mp_send_character_skills(void *c) { mp_send_character_skills(C(c)); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_mp_send_character_skills(c: *mut u8) {
    extern "C" { #[link_name = "_Z24mp_send_character_skillsP9Character"] fn mp_send_character_skills(c: *mut u8); }
    mp_send_character_skills(c)
}

/// `int status_cb_sprintf_i(char *out, const char *f, int a) { return sprintf(out, f, a); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_sprintf_i(out: *mut c_char, f: *const c_char, a: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a)
}

/// `int status_cb_sprintf_ii(char *out, const char *f, int a, int b) { return sprintf(out, f, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_sprintf_ii(out: *mut c_char, f: *const c_char, a: i32, b: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, b)
}

/// `void status_cb_light_init(gr_light_desc *light) { new (light) gr_light_desc(); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_light_init(light: *mut u8) {
    extern "C" { #[link_name = "rs_object_life_gr_light_desc_ctor"] fn gr_light_desc(p: *mut u8); }
    gr_light_desc(light)
}

/// `const char *status_cb_hero_model_prefix(void *c) { return CHAR_M(C(c))->hero_model_prefix(); }` (the public name widens the Rust's int)
#[no_mangle]
pub unsafe extern "C" fn status_cb_hero_model_prefix(c: *mut u8) -> *const c_char {
    extern "C" { fn rs_char_records_model_prefix(c: *mut u8) -> i32; }
    rs_char_records_model_prefix(c) as isize as *const c_char
}

/// `float status_cb_get_protection(void *c) { return COMBAT_M(C(c))->get_protection(); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_get_protection(c: *mut u8) -> f32 {
    extern "C" { fn rs_combat_get_protection(m: *mut u8) -> f32; }
    rs_combat_get_protection(c.add(0x5a8))
}

/// `void status_cb_strcat(char *dst, const char *src) { strcat(dst, src); }`
#[no_mangle]
pub unsafe extern "C" fn status_cb_strcat(dst: *mut c_char, src: *const c_char) {
    extern "C" { fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char; }
    strcat(dst, src);
}
