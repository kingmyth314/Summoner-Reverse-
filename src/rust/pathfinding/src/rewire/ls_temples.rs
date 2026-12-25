//! The callbacks of modern/rust_ls_temples.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_temples`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" void ls_temples_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `extern "C" void ls_temples_cb_char_instance_process(Character *c, float t, bool a, int b) { c->instance->process(t, a, b); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_instance_process(a0: *mut u8, a1: f32, a2: bool, a3: i32) {
    #[inline(always)]
    unsafe fn rs_ci_process(a0: *mut u8, a1: f32, a2: bool, a3: i32) { crate::character_instance::rs_ci_process(a0.cast(), a1, a2, a3) }
    rs_ci_process((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `extern "C" void ls_temples_cb_char_orient_from_angles(Character *c, float p, float b, float h) { c->orient.set_from_angles(p, b, h); }`: argument 1 = argument 1 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_orient_from_angles(a0: *mut u8, a1: f32, a2: f32, a3: f32) {
    #[inline(always)]
    unsafe fn rs_matrix_set_from_angles(a0: *mut u8, a1: f32, a2: f32, a3: f32) { crate::matrix::rs_matrix_set_from_angles(a0.cast(), a1, a2, a3) }
    rs_matrix_set_from_angles(a0.wrapping_offset(0x48), a1, a2, a3)
}

/// `extern "C" void ls_temples_cb_char_predict_owner_position(Character *c, vector3 *out, float seconds) { c->ai.predict_owner_position(out, seconds); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_predict_owner_position(a0: *mut u8, a1: *mut u8, a2: f32) {
    extern "C" { fn rs_late_bosses_predict_owner_position(a0: *mut u8, a1: *mut u8, a2: f32); }
    rs_late_bosses_predict_owner_position(a0.wrapping_offset(0x348), a1, a2)
}

/// `extern "C" bool ls_temples_cb_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `extern "C" void ls_temples_cb_dialogue_show_line(const char *text) { dialogue_show_line(text, 1, NULL); }`: argument 2 = 1; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_dialogue_show_line(a0: *mut u8) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, 1, core::ptr::null_mut())
}

/// `extern "C" int ls_temples_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `extern "C" int ls_temples_cb_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `extern "C" void ls_temples_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" void ls_temples_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" void ls_temples_cb_set_topic_available(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `extern "C" const char *ls_temples_cb_action_name(dialogue_action *a) { return a->name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_action_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const u32).read() as i64) as *mut u8
}

/// `extern "C" int ls_temples_cb_char_ai_flags(Character *c) { return (int)c->ai.flags; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_ai_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x3a0) as *const u32).read() as i64) as i32
}

/// `extern "C" int ls_temples_cb_char_flags(Character *c) { return (int)c->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `extern "C" int ls_temples_cb_char_handle(Character *c) { return c->handle; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `extern "C" int ls_temples_cb_char_layer(Character *c) { return c->layer; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_layer(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x6f0) as *const u32).read() as i64) as i32
}

/// `extern "C" const char *ls_temples_cb_char_name_field(Character *c) { return c->name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_name_field(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x308) as *mut u8
}

/// `extern "C" int ls_temples_cb_char_script_object(Character *c) { return c->script_object; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_script_object(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x748) as *const u32).read() as i64) as i32
}

/// `extern "C" int ls_temples_cb_char_species(Character *c) { return c->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `extern "C" navpoint *ls_temples_cb_char_start_navpoint(Character *c) { return (navpoint *)c->start_navpoint; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_start_navpoint(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `extern "C" int ls_temples_cb_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `extern "C" Character *ls_temples_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `extern "C" float ls_temples_cb_frametime() { return reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_frametime() -> f32 {
    extern "C" { static mut reported_frametime: u8; }
    (((&raw const reported_frametime as i64)) as *const f32).read()
}

/// `extern "C" Character *ls_temples_cb_inactive_sentinel() { return &living_list_inactive; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_inactive_sentinel() -> *mut u8 {
    extern "C" { static mut living_list_inactive: u8; }
    (&raw const living_list_inactive as i64) as *mut u8
}

/// `extern "C" Character *ls_temples_cb_live_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `extern "C" Character *ls_temples_cb_living_sentinel() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_living_sentinel() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `extern "C" int ls_temples_cb_object_handle(int index) { return script_objects[index].handle; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_object_handle(a0: i32) -> i32 {
    extern "C" { static mut script_objects: u8; }
    ((((&raw const script_objects as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x708) + 0x6dc) as *const u32).read() as i64) as i32
}

/// `extern "C" Player *ls_temples_cb_party_sentinel() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_party_sentinel() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `extern "C" int ls_temples_cb_player_handle(Player *p) { return p->handle; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `extern "C" Player *ls_temples_cb_player_next(Player *p) { return p->next; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `extern "C" char *ls_temples_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `extern "C" void ls_temples_cb_party_member_join(const char *name, int level, bool leader, bool place, int index) { party_member_join(name, level, leader, place, index); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_party_member_join(a0: *mut u8, a1: i32, a2: bool, a3: bool, a4: i32) {
    #[inline(always)]
    unsafe fn rs_gameplay_party_member_join(a0: *mut u8, a1: i32, a2: bool, a3: bool, a4: i32) -> *mut u8 { crate::gameplay::rs_gameplay_party_member_join(a0.cast_const().cast(), a1, a2, a3, a4) }
    rs_gameplay_party_member_join(a0, a1, a2, a3, a4);
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `case 0: game_camera.reset_default(); case 1: game_camera.snap_to_target(1, 1); case 2: game_camera.set_mode(2);`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_camera(op: i32) {
    extern "C" {
        static mut game_camera: [u8; 696];
        fn rs_camera_reset_default(c: *mut u8);
        fn rs_camera_snap_to_target(c: *mut u8, update_target: bool, full: bool);
        fn rs_camera_set_mode(c: *mut u8, m: i32);
    }
    let cam = (&raw mut game_camera).cast::<u8>();
    match op {
        0 => rs_camera_reset_default(cam),
        1 => rs_camera_snap_to_target(cam, true, true),
        2 => rs_camera_set_mode(cam, 2),
        _ => {}
    }
}

/// `case 0: c->instance->clear_state_anims(); case 1: c->instance->clear_action_anims(); case 2: c->update_locomotion_anim();`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_anim(c: *mut u8, op: i32) {
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_char_motion_update_locomotion_anim(c: *mut u8) { crate::char_motion::rs_char_motion_update_locomotion_anim(c.cast()) }
    match op {
        0 => rs_ci_clear_state_anims(c.add(0x328).cast::<*mut u8>().read()),
        1 => rs_ci_clear_action_anims(c.add(0x328).cast::<*mut u8>().read()),
        2 => rs_char_motion_update_locomotion_anim(c),
        _ => {}
    }
}

/// `c->ai.flags = (unsigned)flags;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_set_ai_flags(c: *mut u8, flags: i32) {
    c.add(0x3a0).cast::<i32>().write(flags);
}

/// `c->flags = (unsigned)flags;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_set_flags(c: *mut u8, flags: i32) {
    c.add(0x340).cast::<i32>().write(flags);
}

/// `c->hp = hp;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_set_hp(c: *mut u8, hp: f32) {
    c.add(0x65c).cast::<f32>().write(hp);
}

/// `c->layer = layer;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_set_layer(c: *mut u8, layer: i32) {
    c.add(0x6f0).cast::<i32>().write(layer);
}

/// `c->pos = *pos;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_set_pos(c: *mut u8, pos: *const [u32; 3]) {
    c.add(0x1c).cast::<[u32; 3]>().write(*pos);
}

extern "C" {
    static mut level_music: i32;
    static mut cur_level_index: i32;
    static mut game_flags: i32;
    static mut level_info: [u8; 344];
    static mut level_script_event_active: u8;
    static mut jekhar_joined: u8;
    static mut evil_urath_combat_enabled: u8;
    static mut evil_joseph: [u8; 856];
    static mut machival: [u8; 880];
    static mut tiger: [u8; 576];
}

/// `switch (id) { case 0: return level_music; case 1: return cur_level_index; ... case 11: return tiger.dismount_stage_reached; } return 0;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_get_var(id: i32) -> i32 {
    match id {
        0 => level_music,
        1 => cur_level_index,
        2 => game_flags,
        3 => (&raw const level_info).cast::<u8>().add(0x88).cast::<i32>().read(),
        4 => level_script_event_active as i32,
        5 => jekhar_joined as i32,
        6 => evil_urath_combat_enabled as i32,
        7 => evil_joseph[0] as i32, // .combat_enabled, at 0
        8 => *(&raw const machival).cast::<u8>().add(4) as i32,  // .combat_enabled
        9 => *(&raw const tiger).cast::<u8>().add(0xa) as i32,   // .combat
        10 => *(&raw const tiger).cast::<u8>().add(9) as i32,    // .stage_trigger
        11 => *(&raw const tiger).cast::<u8>().add(8) as i32,    // .dismount_stage_reached
        _ => 0,
    }
}

/// `return id == 0 ? level_info.filename : id == 1 ? level_info.script_name : level_info.prev_filename;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_level_str(id: i32) -> *mut u8 {
    (&raw mut level_info).cast::<u8>().add(match id {
        0 => 0,
        1 => 0x20,
        _ => 0x40,
    })
}

/// `*pos = np->pos; *heading = np->heading; *layer = np->layer;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_navpoint_get(np: *const u8, pos: *mut [u32; 3], heading: *mut f32, layer: *mut i32) {
    *pos = np.add(0x14).cast::<[u32; 3]>().read();
    *heading = np.add(0x10).cast::<f32>().read();
    *layer = np.add(0x20).cast::<i32>().read();
}

/// `switch (id) { case 0: level_music = value; break; case 3: level_info.entry_point = value; break; case 4: level_script_event_active = value != 0; ... }`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_var(id: i32, value: i32) {
    let on = (value != 0) as u8;
    match id {
        0 => level_music = value,
        3 => (&raw mut level_info).cast::<u8>().add(0x88).cast::<i32>().write(value),
        4 => level_script_event_active = on,
        5 => jekhar_joined = on,
        6 => evil_urath_combat_enabled = on,
        7 => evil_joseph[0] = on, // .combat_enabled, at 0
        8 => *(&raw mut machival).cast::<u8>().add(4) = on,
        9 => *(&raw mut tiger).cast::<u8>().add(0xa) = on,
        10 => *(&raw mut tiger).cast::<u8>().add(9) = on,
        _ => {}
    }
}

/// `return tiger_find_rider()->hp;`
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_tiger_rider_hp() -> f32 {
    extern "C" { fn rs_tiger_find_rider() -> *mut u8; }
    rs_tiger_find_rider().add(0x65c).cast::<f32>().read()
}
