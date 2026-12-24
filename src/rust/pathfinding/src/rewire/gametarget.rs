//! modern/rust_gametarget.cpp in Rust, for the builds that retire the module (`retired_gametarget`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt;

/// `int rs_cb_gt_ai_add_attack(Character *c, Character *t, int prio) { return c->ai.add_attack(t, prio); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_add_attack(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 {
    extern "C" { fn rs_ai_add_attack(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_ai_add_attack(a0.wrapping_offset(0x348), a1, a2)
}

/// `bool rs_cb_gt_ai_can_backstab_target(Character *c, Character *t) { return c->ai.can_backstab_target(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_can_backstab_target(a0: *mut u8, a1: *mut u8) -> bool {
    extern "C" { fn rs_ai_can_backstab_target(a0: *mut u8, a1: *mut u8) -> bool; }
    rs_ai_can_backstab_target(a0.wrapping_offset(0x348), a1)
}

/// `void rs_cb_gt_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool rs_cb_gt_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool; }
    rs_ai_is_combat_e_or_sneak_attack(a0.wrapping_offset(0x348))
}

/// `bool rs_cb_gt_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `bool rs_cb_gt_ai_is_traveling_sub1(Character *c) { return c->ai.is_traveling_sub1(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_is_traveling_sub1(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_traveling_sub1(a0: *mut u8) -> bool; }
    rs_ai_is_traveling_sub1(a0.wrapping_offset(0x348))
}

/// `bool rs_cb_gt_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `bool rs_cb_gt_has_speaker(const char *name) { return conversation_db.has_speaker(name); }`: argument 1 = &conversation_db; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_has_speaker(a0: *mut u8) -> bool {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_has_speaker(a0: *mut u8, a1: *mut u8) -> bool; }
    rs_conversation_has_speaker(&raw mut conversation_db, a0)
}

/// `void rs_cb_gt_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_cb_gt_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `float rs_cb_gt_acosf(float x) { return acosf(x); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_acosf(x: f32) -> f32 {
    extern "C" { fn acosf(x: f32) -> f32; }
    acosf(x)
}

/// `void rs_cb_gt_ai_travel_offset(Character *c, const vector3 *offset) { c->ai_travel_offset(*offset); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_ai_travel_offset(c: *mut u8, offset: *const [f32; 3]) {
    extern "C" { fn rs_char_motion_ai_travel_offset(c: *mut u8, offset: *mut [f32; 3]); }
    let mut by = *offset;   // by value in the C++
    rs_char_motion_ai_travel_offset(c, &mut by)
}

/// `float rs_cb_gt_chain_check_window(Character *c, int skill) { return c->combat.chain_check_window(skill); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_chain_check_window(c: *mut u8, skill: i32) -> f32 {
    extern "C" { fn rs_combat_chain_check_window(c: *mut u8, skill: i32) -> f32; }
    rs_combat_chain_check_window(c.wrapping_offset(0x5a8), skill)
}

/// `int rs_cb_gt_click_radius_fix() { static int click_radius_fix = -1; if (click_radius_fix < 0) click_radius_fix = exp_ini_int("Fixes", "ClickRadius", 0) != 0; return click_radius_fix; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_click_radius_fix() -> i32 {
    extern "C" { #[link_name = "_Z11exp_ini_intPKcS0_i"] fn exp_ini_int(section: *const c_char, key: *const c_char, def: i32) -> i32; }
    static mut CLICK_RADIUS_FIX: i32 = -1;
    if CLICK_RADIUS_FIX < 0 {
        CLICK_RADIUS_FIX = (exp_ini_int(c"Fixes".as_ptr(), c"ClickRadius".as_ptr(), 0) != 0) as i32;
    }
    CLICK_RADIUS_FIX
}

/// `void rs_cb_gt_door_find_by_mesh(int id, int lobj_index, int open) { door_find_by_mesh(id, lobj_index, open); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_door_find_by_mesh(id: i32, lobj_index: i32, open: i32) {
    extern "C" { #[link_name = "_Z17door_find_by_meshiii"] fn target(id: i32, lobj_index: i32, open: i32); }
    target(id, lobj_index, open)
}

/// `lobj *rs_cb_gt_lobjs() { return lobjs; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_lobjs() -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `void rs_cb_gt_mp_broadcast_container_gold(int id, int handle) { mp_broadcast_container_gold(id, handle); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_mp_broadcast_container_gold(id: i32, handle: i32) {
    extern "C" { #[link_name = "_Z27mp_broadcast_container_goldii"] fn target(id: i32, handle: i32); }
    target(id, handle)
}

/// `bool rs_cb_gt_mp_is_client() { return MP_IS_CLIENT(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_mp_is_client() -> bool {
    super::world::mp_is_client()
}

/// `bool rs_cb_gt_mp_is_host() { return MP_IS_HOST(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_mp_is_host() -> bool {
    super::world::mp_is_host()
}

/// `void rs_cb_gt_mp_send_container_open(int id, int handle) { mp_send_container_open(id, handle); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_mp_send_container_open(id: i32, handle: i32) {
    extern "C" { #[link_name = "_Z22mp_send_container_openii"] fn target(id: i32, handle: i32); }
    target(id, handle)
}

/// `void rs_cb_gt_mp_send_it_rqst(Player *p) { mp_send_it_rqst(p); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_mp_send_it_rqst(p: *mut u8) {
    extern "C" { #[link_name = "_Z15mp_send_it_rqstP6Player"] fn target(p: *mut u8); }
    target(p)
}

/// `int rs_cb_gt_sprintf_d(char *buf, const char *fmt, int a) { return sprintf(buf, fmt, a); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_sprintf_d(buf: *mut c_char, fmt: *const c_char, a: i32) -> i32 {
    cfmt::sprintf!(buf, fmt, a)
}

/// `int rs_cb_gt_sprintf_ds(char *buf, const char *fmt, int a, const char *s) { return sprintf(buf, fmt, a, s); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_sprintf_ds(buf: *mut c_char, fmt: *const c_char, a: i32, s: *const c_char) -> i32 {
    cfmt::sprintf!(buf, fmt, a, s)
}

/// `int rs_cb_gt_sprintf_s(char *buf, const char *fmt, const char *s) { return sprintf(buf, fmt, s); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_sprintf_s(buf: *mut c_char, fmt: *const c_char, s: *const c_char) -> i32 {
    cfmt::sprintf!(buf, fmt, s)
}

/// `int rs_cb_gt_stricmp(const char *a, const char *b) { return stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `double rs_cb_gt_tan(double x) { return tan(x); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_tan(x: f64) -> f64 {
    extern "C" { fn tan(x: f64) -> f64; }
    tan(x)
}

/// `char *rs_cb_gt_xstr(int id) { return XSTR("", id); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_gt_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}
