//! modern/rust_ai_groups.cpp in Rust, for the builds that retire the module (`retired_ai_groups`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt;

/// `float rs_cb_ag_attack_rating(living_combat *c) { return c->attack_rating(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ag_attack_rating(c: *mut u8) -> f32 {
    extern "C" { fn rs_combat_attack_rating(c: *mut u8) -> f32; }
    rs_combat_attack_rating(c)
}

/// `void rs_cb_ag_cmd_help() { sprintf(string_buffer, "Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n", "party_controller_check", "Party_controller_check"); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ag_cmd_help() {
    extern "C" { static mut string_buffer: u8;  }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(text: *mut u8, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast_const(), flags) }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(), c"party_controller_check".as_ptr(), c"Party_controller_check".as_ptr());
    rs_engine_misc_print_to_console(&raw mut string_buffer, 0)
}

/// `void rs_cb_ag_cmd_status() { sprintf(string_buffer, "%s is %s\n", "party_controller_check", Party_controller_check ? "TRUE" : "FALSE"); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ag_cmd_status() {
    extern "C" { static mut Party_controller_check: u8; static mut string_buffer: u8;  }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(text: *mut u8, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast_const(), flags) }
    let on = if Party_controller_check != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() };
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), c"%s is %s\n".as_ptr(), c"party_controller_check".as_ptr(), on);
    rs_engine_misc_print_to_console(&raw mut string_buffer, 0)
}

/// `bool rs_cb_ag_mp_local_flag1() { return mp_local_player && (mp_local_player->flags & 1); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ag_mp_local_flag1() -> bool {
    extern "C" { static mut mp_local_player: *mut u8; }
    !mp_local_player.is_null() && mp_local_player.wrapping_offset(0x18).cast::<i32>().read() & 1 != 0
}

/// `bool rs_cb_ag_player_flag4(int h) { Player *p = player_from_handle(h); return p && (p->flags & 4); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ag_player_flag4(h: i32) -> bool {
    #[inline(always)]
    unsafe fn rs_player_from_handle(h: i32) -> *mut u8 { crate::player::rs_player_from_handle(h).cast() }
    let p = rs_player_from_handle(h);
    !p.is_null() && p.wrapping_offset(0x18).cast::<i32>().read() & 4 != 0
}
