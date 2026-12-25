//! The callbacks of modern/rust_ls_world.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_world`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ls_world_cb_char_extract_angles(Character *c, float *p, float *b, float *h) { c->orient.extract_angles(p, b, h); }`: argument 1 = argument 1 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_extract_angles(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8) {
    #[inline(always)]
    unsafe fn rs_matrix_extract_angles(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8) { crate::matrix::rs_matrix_extract_angles(a0.cast_const().cast(), a1.cast(), a2.cast(), a3.cast()) }
    rs_matrix_extract_angles(a0.wrapping_offset(0x48), a1, a2, a3)
}

/// `bool ls_world_cb_conv_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_conv_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `int ls_world_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `float ls_world_cb_get_float(int level, const char *name) { return savegame_state.get_float(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_get_float(a0: i32, a1: *mut u8) -> f32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_float(a0: *mut u8, a1: i32, a2: *mut u8) -> f32; }
    rs_ls_core_get_float(&raw mut savegame_state, a0, a1)
}

/// `int ls_world_cb_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `void ls_world_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_world_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_world_cb_set_topic_available(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `bool ls_world_cb_wm_timer_elapsed() { return ls_worldmap1_encounter_timer.elapsed(); }`: argument 1 = &ls_worldmap1_encounter_timer.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_wm_timer_elapsed() -> bool {
    extern "C" { static mut ls_worldmap1_encounter_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_gt_elapsed(a0: *mut u8) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(a0.cast_const().cast()) }
    rs_mem_time_gt_elapsed(&raw mut ls_worldmap1_encounter_timer)
}

/// `void ls_world_cb_wm_timer_set_timeout(int ms) { ls_worldmap1_encounter_timer.SetTimeout(ms); }`: argument 1 = &ls_worldmap1_encounter_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_wm_timer_set_timeout(a0: i32) {
    extern "C" { static mut ls_worldmap1_encounter_timer: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_mem_time_gt_SetTimeout(a0: *mut u8, a1: i32) { crate::mem_time::rs_mem_time_gt_SetTimeout(a0.cast(), a1) }
    rs_mem_time_gt_SetTimeout(&raw mut ls_worldmap1_encounter_timer, a0)
}

/// `const char *ls_world_cb_action_name(dialogue_action *action) { return action->name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_action_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const u32).read() as i64) as *mut u8
}

/// `bool ls_world_cb_ai_paused() { return Ai_paused; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_ai_paused() -> bool {
    extern "C" { static mut Ai_paused: u8; }
    ((((&raw const Ai_paused as i64)) as *const u8).read() as i64) as u8 != 0
}

/// `unsigned ls_world_cb_arg_type() { return arg_type; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_arg_type() -> i32 {
    extern "C" { static mut arg_type: u8; }
    ((((&raw const arg_type as i64)) as *const u32).read() as i64) as i32
}

/// `unsigned ls_world_cb_char_flags(Character *c) { return c->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `float ls_world_cb_char_hp(Character *c) { return c->hp; } // NULL faults here, as the original's unchecked read`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_hp(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x65c) as *const f32).read()
}

/// `int ls_world_cb_char_layer(Character *c) { return c->layer; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_layer(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x6f0) as *const u32).read() as i64) as i32
}

/// `Character *ls_world_cb_char_live_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `float ls_world_cb_char_run_speed(Character *c) { return c->run_speed; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_run_speed(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x718) as *const f32).read()
}

/// `int ls_world_cb_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `float ls_world_cb_char_walk_speed(Character *c) { return c->walk_speed; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_walk_speed(a0: *mut u8) -> f32 {
    (((a0 as i64) + 0x71c) as *const f32).read()
}

/// `int ls_world_cb_console_calling() { return calling_a_command_function; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_console_calling() -> i32 {
    extern "C" { static mut calling_a_command_function: u8; }
    ((((&raw const calling_a_command_function as i64)) as *const u32).read() as i64) as i32
}

/// `int ls_world_cb_console_help() { return doing_help_for_comand; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_console_help() -> i32 {
    extern "C" { static mut doing_help_for_comand: u8; }
    ((((&raw const doing_help_for_comand as i64)) as *const u32).read() as i64) as i32
}

/// `int ls_world_cb_console_status() { return checking_status_for_command; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_console_status() -> i32 {
    extern "C" { static mut checking_status_for_command: u8; }
    ((((&raw const checking_status_for_command as i64)) as *const u32).read() as i64) as i32
}

/// `Character *ls_world_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `bool ls_world_cb_fixed_build() { #ifdef FIXED_BUILD return true; #else return false; #endif }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_fixed_build() -> bool {
    1 as u8 != 0
}

/// `char *ls_world_cb_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `char *ls_world_cb_level_prev_filename() { return level_prev_filename; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_level_prev_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x40) as *mut u8
}

/// `char *ls_world_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `Character *ls_world_cb_living_sentinel() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_living_sentinel() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `char *ls_world_cb_string_buffer() { return string_buffer; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_string_buffer() -> *mut u8 {
    extern "C" { static mut string_buffer: u8; }
    (&raw const string_buffer as i64) as *mut u8
}

/// `const char *ls_world_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

extern "C" {
    static mut serpent: [u8; 1640];
    static mut phoenix: [u8; 1528];
    static mut ghost: [u8; 1544];
    static mut pyrul: [u8; 1456];
}

/// The byte (bool) of a boss's record the C++'s two switches name; `phoenix.flags` (6) is a word and handled by the callers.
unsafe fn boss_byte(field: i32) -> *mut u8 {
    match field {
        0 => (&raw mut serpent).cast::<u8>().add(0xa),   // combat
        1 => (&raw mut serpent).cast::<u8>().add(9),     // stage_trigger
        2 => (&raw mut serpent).cast::<u8>().add(8),     // dismount_stage_reached
        3 => (&raw mut phoenix).cast::<u8>().add(0xa),   // combat
        4 => (&raw mut phoenix).cast::<u8>().add(9),     // stage_trigger
        5 => (&raw mut phoenix).cast::<u8>().add(8),     // dismount_stage_reached
        7 => (&raw mut ghost).cast::<u8>().add(0xa),     // combat_enabled
        8 => (&raw mut ghost).cast::<u8>().add(9),       // dismount_done
        9 => (&raw mut ghost).cast::<u8>().add(8),       // dismount_requested
        10 => (&raw mut pyrul).cast::<u8>().add(0x10),   // combat_enabled
        _ => core::ptr::null_mut(),
    }
}

/// `switch (field) { case 0: return serpent.combat; ... case 6: return (int)phoenix.flags; ... } return 0;`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_boss_get(field: i32) -> i32 {
    if field == 6 {
        return (&raw const phoenix).cast::<u8>().add(0x518).cast::<i32>().read();
    }
    let p = boss_byte(field);
    if p.is_null() { 0 } else { *p as i32 }
}

/// `switch (field) { case 0: serpent.combat = value; ... case 6: phoenix.flags = (unsigned)value; ... }` (int to bool)
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_boss_set(field: i32, value: i32) {
    if field == 6 {
        (&raw mut phoenix).cast::<u8>().add(0x518).cast::<i32>().write(value);
        return;
    }
    let p = boss_byte(field);
    if !p.is_null() {
        *p = (value != 0) as u8;
    }
}

/// `*out = c->pos;`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_pos(c: *const u8, out: *mut [u32; 3]) {
    *out = c.add(0x1c).cast::<[u32; 3]>().read();
}

/// `c->flags = flags;`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_set_flags(c: *mut u8, flags: u32) {
    c.add(0x340).cast::<u32>().write(flags);
}

/// `printf("%s", text);`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_print(text: *const u8) {
    crate::glue::cfmt::printf!(c"%s".as_ptr(), text);
}

/// `savegame_state.set_float(level, name, value);`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_float(level: i32, name: *const u8, value: f32) {
    extern "C" { static mut savegame_state: [u8; 7704]; fn rs_ls_core_set_float(s: *mut u8, level: i32, name: *const u8, value: f32); }
    rs_ls_core_set_float((&raw mut savegame_state).cast::<u8>(), level, name, value)
}

/// `level_info.entry_point = entry;`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_level_entry_point(entry: i32) {
    extern "C" { static mut level_info: [u8; 344]; }
    (&raw mut level_info).cast::<u8>().add(0x88).cast::<i32>().write(entry);
}

/// `level_info.player_starts[slot] = nav;`
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_player_start(slot: i32, nav: *mut u8) {
    extern "C" { static mut level_info: [u8; 344]; }
    (&raw mut level_info).cast::<u8>().add(0x68).cast::<*mut u8>().offset(slot as isize).write(nav);
}
