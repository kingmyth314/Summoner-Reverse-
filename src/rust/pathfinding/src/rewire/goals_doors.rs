//! modern/rust_goals_doors.cpp in Rust, for the builds that retire the module (`retired_goals_doors`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt;

/// `void goals_doors_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void goals_doors_cb_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `void goals_doors_cb_container_lockpick(int a, int b) { container_lockpick(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_container_lockpick(a: i32, b: i32) {
    extern "C" { #[link_name = "_Z18container_lockpickii"] fn target(a: i32, b: i32); }
    target(a, b)
}

/// `void goals_doors_cb_container_request_open(int a, int b) { container_request_open(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_container_request_open(a: i32, b: i32) {
    extern "C" { #[link_name = "_Z22container_request_openii"] fn target(a: i32, b: i32); }
    target(a, b)
}

/// `void goals_doors_cb_container_take_gold_server(int a, int b) { container_take_gold_server(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_container_take_gold_server(a: i32, b: i32) {
    extern "C" { #[link_name = "_Z26container_take_gold_serverii"] fn target(a: i32, b: i32); }
    target(a, b)
}

/// `void goals_doors_cb_door_find_by_mesh(int a, int b, int open) { door_find_by_mesh(a, b, open); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_door_find_by_mesh(a: i32, b: i32, open: i32) {
    extern "C" { #[link_name = "_Z17door_find_by_meshiii"] fn target(a: i32, b: i32, open: i32); }
    target(a, b, open)
}

/// `void goals_doors_cb_door_pick_by_mesh(int a, int b) { door_pick_by_mesh(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_door_pick_by_mesh(a: i32, b: i32) {
    extern "C" { #[link_name = "_Z17door_pick_by_meshii"] fn target(a: i32, b: i32); }
    target(a, b)
}

/// `void goals_doors_cb_goal_do_approach_party(ai_state *s, int target) { s->goal_do_approach_party(target); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_approach_party(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_goal_do_approach_party(a0: *mut u8, a1: i32) -> i32; }
    rs_goal_do_approach_party(a0, a1);
}

/// `void goals_doors_cb_goal_do_attack(ai_state *s, int target, unsigned int flags) { s->goal_do_attack(target, flags); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_attack(a0: *mut u8, a1: i32, a2: i32) {
    extern "C" { fn rs_goal_do_attack(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_goal_do_attack(a0, a1, a2);
}

/// `void goals_doors_cb_goal_do_cast_at_point(ai_state *s, int spell, vector3 *pos, int layer) { s->goal_do_cast_at_point(spell, pos, layer); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_cast_at_point(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32) {
    extern "C" { fn rs_goal_do_cast_at_point(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32) -> i32; }
    rs_goal_do_cast_at_point(a0, a1, a2, a3);
}

/// `void goals_doors_cb_goal_do_cast_at_target(ai_state *s, int spell, int target) { s->goal_do_cast_at_target(spell, target); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_cast_at_target(a0: *mut u8, a1: i32, a2: i32) {
    extern "C" { fn rs_goal_do_cast_at_target(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_goal_do_cast_at_target(a0, a1, a2);
}

/// `void goals_doors_cb_goal_do_cast_spell(ai_state *s, int spell) { s->goal_do_cast_spell(spell); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_cast_spell(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_goal_do_cast_spell(a0: *mut u8, a1: i32) -> i32; }
    rs_goal_do_cast_spell(a0, a1);
}

/// `void goals_doors_cb_goal_do_combat_mode(ai_state *s) { s->goal_do_combat_mode(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_combat_mode(a0: *mut u8) {
    extern "C" { fn rs_goal_do_combat_mode(a0: *mut u8) -> i32; }
    rs_goal_do_combat_mode(a0);
}

/// `void goals_doors_cb_goal_do_follow(ai_state *s, int target) { s->goal_do_follow(target); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_follow(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_goal_do_follow(a0: *mut u8, a1: i32) -> i32; }
    rs_goal_do_follow(a0, a1);
}

/// `void goals_doors_cb_goal_do_move_to(ai_state *s, vector3 *pos, int layer, bool walk, ai_path *p) { s->goal_do_move_to(pos, layer, walk, p); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_move_to(a0: *mut u8, a1: *mut u8, a2: i32, a3: bool, a4: *mut u8) {
    extern "C" { fn rs_goal_do_move_to(a0: *mut u8, a1: *mut u8, a2: i32, a3: bool, a4: *mut u8) -> i32; }
    rs_goal_do_move_to(a0, a1, a2, a3, a4);
}

/// `void goals_doors_cb_goal_do_nothing(ai_state *s) { s->goal_do_nothing(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_nothing(a0: *mut u8) {
    extern "C" { fn rs_goal_do_nothing(a0: *mut u8) -> i32; }
    rs_goal_do_nothing(a0);
}

/// `void goals_doors_cb_goal_do_travel(ai_state *s, vector3 *pos, int layer, int priority, unsigned int flags) { s->goal_do_travel(pos, layer, priority, flags); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_goal_do_travel(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32, a4: i32) {
    extern "C" { fn rs_goal_do_travel(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32, a4: i32) -> i32; }
    rs_goal_do_travel(a0, a1, a2, a3, a4);
}

/// `void goals_doors_cb_level_script_use(const char *name) { level_script_use(name); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_level_script_use(a0: *mut u8) {
    extern "C" { fn rs_ls_core_level_script_use(a0: *mut u8) -> i8; }
    rs_ls_core_level_script_use(a0);
}

/// `void goals_doors_cb_mp_broadcast_packet(ubyte *data, int len, bool skip_flagged) { mp_broadcast_packet(data, len, skip_flagged); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_mp_broadcast_packet(data: *mut u8, len: i32, skip_flagged: bool) {
    extern "C" { #[link_name = "_Z19mp_broadcast_packetPhib"] fn target(data: *mut u8, len: i32, skip_flagged: bool); }
    target(data, len, skip_flagged)
}

/// `void goals_doors_cb_multi_send_packet(ubyte *data, int len, mp_player *to, bool flush) { multi_send_packet(data, len, to, flush); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_multi_send_packet(data: *mut u8, len: i32, to: *mut u8, flush: bool) {
    extern "C" { #[link_name = "_Z17multi_send_packetPhiP9mp_playerb"] fn target(data: *mut u8, len: i32, to: *mut u8, flush: bool); }
    target(data, len, to, flush)
}

/// `int goals_doors_cb_nw_addr_equal(const void *a, const void *b, bool check_port) { return nw_addr_equal(a, b, check_port); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_nw_addr_equal(a: *mut u8, b: *mut u8, check_port: bool) -> i32 {
    extern "C" { #[link_name = "_Z13nw_addr_equalPKvS0_b"] fn target(a: *mut u8, b: *mut u8, check_port: bool) -> i32; }
    target(a, b, check_port)
}

/// `float goals_doors_cb_session_time() { return level_session_time; }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_session_time() -> f32 {
    extern "C" { static mut level_info: u8; }
    (((&raw const level_info as i64) + 0x60) as *const f32).read()
}

/// `void goals_doors_cb_sound_play_3d_at(int handle, const vector3 *pos) { sound_play_3d_at(handle, pos); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_sound_play_3d_at(a0: i32, a1: *mut u8) {
    extern "C" { fn rs_game_sound_sound_play_3d_at(a0: i32, a1: *mut u8) -> i32; }
    rs_game_sound_sound_play_3d_at(a0, a1);
}

/// `void goals_doors_cb_srv_req_unknown(int type) { sprintf(string_buffer, "WARNING: unknown service request type -- %d\n", type); }`
#[no_mangle]
pub unsafe extern "C" fn goals_doors_cb_srv_req_unknown(ty: i32) {
    extern "C" { static mut string_buffer: u8; }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), c"WARNING: unknown service request type -- %d\n".as_ptr(), ty);
}
