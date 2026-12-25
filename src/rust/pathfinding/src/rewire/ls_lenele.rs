//! The callbacks of modern/rust_ls_lenele.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_lenele`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ls_lenele_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `void ls_lenele_camera_snap(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_camera_snap(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a0, a1)
}

/// `bool ls_lenele_conversation_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_conversation_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `void ls_lenele_door_orient_to_lobj(door_info *door, lobj *l) { door->open_orient.to_matrix_b(&l->orient); }`: argument 1 = argument 1 + 0x34; argument 2 = argument 2 + 0x34.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_door_orient_to_lobj(a0: *mut u8, a1: *mut u8) {
    #[inline(always)]
    unsafe fn rs_vq_q_to_matrix_b(a0: *mut u8, a1: *mut u8) { crate::vecquat::rs_vq_q_to_matrix_b(a0.cast_const().cast(), a1.cast()) }
    rs_vq_q_to_matrix_b(a0.wrapping_offset(0x34), a1.wrapping_offset(0x34))
}

/// `int ls_lenele_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void ls_lenele_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_lenele_set_topic(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_topic(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `void ls_lenele_show_line(const char *text, int kind) { dialogue_show_line(text, kind, NULL); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_show_line(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, a1, core::ptr::null_mut())
}

/// `void ls_lenele_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_lenele_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `const char *ls_lenele_action_name(dialogue_action *action) { return action->name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_action_name(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const u32).read() as i64) as *mut u8
}

/// `const char *ls_lenele_char_name(Character *c) { return c->name; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_char_name(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x308) as *mut u8
}

/// `Character *ls_lenele_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `int ls_lenele_cur_level() { return cur_level_index; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_cur_level() -> i32 {
    extern "C" { static mut cur_level_index: u8; }
    ((((&raw const cur_level_index as i64)) as *const u32).read() as i64) as i32
}

/// `bool ls_lenele_entered_by_load() { return level_entered_by_load; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_entered_by_load() -> bool {
    extern "C" { static mut level_entered_by_load: u8; }
    ((((&raw const level_entered_by_load as i64)) as *const u8).read() as i64) as u8 != 0
}

/// `int ls_lenele_game_flags() { return game_flags; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_game_flags() -> i32 {
    extern "C" { static mut game_flags: u8; }
    ((((&raw const game_flags as i64)) as *const u32).read() as i64) as i32
}

/// `int ls_lenele_inventory_count(int slot) { return party_inventory[slot].count; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_inventory_count(a0: i32) -> i32 {
    extern "C" { static mut party_inventory: u8; }
    ((((&raw const party_inventory as i64) + (((a0 as u32 as i64) as i32 as i64) << 4)) as *const u32).read() as i64) as i32
}

/// `int ls_lenele_level_music() { return level_music; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_level_music() -> i32 {
    extern "C" { static mut level_music: u8; }
    ((((&raw const level_music as i64)) as *const u32).read() as i64) as i32
}

/// `Character *ls_lenele_living_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_living_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `Character *ls_lenele_living_sentinel() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_living_sentinel() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `lobj *ls_lenele_lobj_ptr(int index) { return &lobjs[index]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_lobj_ptr(a0: i32) -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    (((((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) << 4) + ((((&raw const level_s3d as i64) + 0x40) as *const i64).read())) as *mut u8
}

/// `int ls_lenele_party_gold() { return party_gold; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_party_gold() -> i32 {
    extern "C" { static mut party_gold: u8; }
    ((((&raw const party_gold as i64)) as *const u32).read() as i64) as i32
}

/// `int ls_lenele_player_handle(Player *p) { return p->handle; } // unchecked as in the C++ (Eleh's join)`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `bool ls_lenele_us_open_demo() { return US_open_demo; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_us_open_demo() -> bool {
    extern "C" { static mut US_open_demo: u8; }
    ((((&raw const US_open_demo as i64)) as *const u8).read() as i64) as u8 != 0
}

/// `const char *ls_lenele_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `void ls_lenele_party_remove_member(const char *name) { party_remove_member(name); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_party_remove_member(a0: *mut u8) {
    extern "C" { fn rs_party_remove_member(a0: *mut u8) -> bool; }
    rs_party_remove_member(a0);
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

extern "C" {
    static mut Max_skills: bool;
    static mut All_summons: bool;
    static mut Give_all_items: bool;
    static mut level_info: [u8; 344];
    static mut item_types: [u8; 170888];
}

/// `return which == 0 ? Max_skills : which == 1 ? All_summons : Give_all_items;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_cheat_get(which: i32) -> bool {
    match which {
        0 => Max_skills,
        1 => All_summons,
        _ => Give_all_items,
    }
}

/// `if (which == 0) Max_skills = value; else if (which == 1) All_summons = value; else Give_all_items = value;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_cheat_set(which: i32, value: bool) {
    match which {
        0 => Max_skills = value,
        1 => All_summons = value,
        _ => Give_all_items = value,
    }
}

/// `game_camera.cut_to_view_stub(pos, orient, distance, a, b);`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_cut_to_view_stub(pos: *mut u8, orient: *mut u8, distance: f32, a: f32, b: f32) {
    extern "C" { static mut game_camera: [u8; 696]; fn rs_camera_cut_to_view_stub(c: *mut u8, pos: *mut u8, orient: *mut u8, d: f32, a: f32, b: f32); }
    rs_camera_cut_to_view_stub((&raw mut game_camera).cast::<u8>(), pos, orient, distance, a, b)
}

/// `sprintf(buf, fmt, value);`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_format_d(buf: *mut core::ffi::c_char, fmt: *const core::ffi::c_char, value: i32) {
    crate::glue::cfmt::sprintf!(buf, fmt, value);
}

/// `sprintf(buf, "%s", s);`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_format_s(buf: *mut core::ffi::c_char, s: *const core::ffi::c_char) {
    crate::glue::cfmt::sprintf!(buf, c"%s".as_ptr(), s);
}

/// `return party_inventory_find_type(&item_types[type]);`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_inventory_find_type(ty: i32) -> i32 {
    extern "C" { fn rs_party_inventory_find_type(t: *mut u8) -> i32; }
    rs_party_inventory_find_type((&raw mut item_types).cast::<u8>().offset(ty as isize * 0x148))
}

/// `return which == 0 ? level_info.filename : which == 1 ? level_info.script_name : level_info.prev_filename;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_level_name(which: i32) -> *mut u8 {
    (&raw mut level_info).cast::<u8>().add(match which {
        0 => 0,
        1 => 0x20,
        _ => 0x40,
    })
}

/// `l->pos = door->open_pos;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_lobj_pos_from_door(l: *mut u8, door: *const u8) {
    l.add(0x28).cast::<[u32; 3]>().write(door.add(0x28).cast::<[u32; 3]>().read());
}

/// `level_info.entry_point = entry;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_entry_point(entry: i32) {
    (&raw mut level_info).cast::<u8>().add(0x88).cast::<i32>().write(entry);
}

/// `flece_joined = value;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_flece_joined(value: bool) {
    extern "C" { static mut flece_joined: bool; }
    flece_joined = value;
}

/// `party_inventory[slot].count = count;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_inventory_count(slot: i32, count: i32) {
    extern "C" { static mut party_inventory: [u8; 8336]; }
    (&raw mut party_inventory).cast::<u8>().offset(slot as isize * 0x10).cast::<i32>().write(count);
}

/// `level_music = index;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_level_music(index: i32) {
    extern "C" { static mut level_music: i32; }
    level_music = index;
}

/// `party_gold = gold;`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_party_gold(gold: i32) {
    extern "C" { static mut party_gold: i32; }
    party_gold = gold;
}

/// `c->skill[skill] = value;` (a byte)
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_skill(c: *mut u8, skill: i32, value: i32) {
    *c.add(0x678).offset(skill as isize) = value as u8;
}

/// `static GameTimer *lsl_timer(int id) { return id == 0 ? &ls_lenele3d_timer : &ls_eleh_cutscene_timer; }`
unsafe fn lsl_timer(id: i32) -> *mut i32 {
    extern "C" { static mut ls_lenele3d_timer: i32; static mut ls_eleh_cutscene_timer: i32; }
    if id == 0 { &raw mut ls_lenele3d_timer } else { &raw mut ls_eleh_cutscene_timer }
}
extern "C" {
    fn rs_mem_time_gt_elapsed(t: *const i32) -> bool;
    fn rs_mem_time_gt_invalidate(t: *mut i32);
    fn rs_mem_time_gt_SetTimeout(t: *mut i32, ms: i32);
    fn rs_mem_time_gt_valid(t: *const i32) -> bool;
}

/// `return lsl_timer(id)->elapsed();`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_timer_elapsed(id: i32) -> bool {
    rs_mem_time_gt_elapsed(lsl_timer(id))
}

/// `lsl_timer(id)->invalidate();`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_timer_invalidate(id: i32) {
    rs_mem_time_gt_invalidate(lsl_timer(id))
}

/// `lsl_timer(id)->SetTimeout(ms);`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_timer_set_timeout(id: i32, ms: i32) {
    rs_mem_time_gt_SetTimeout(lsl_timer(id), ms)
}

/// `return lsl_timer(id)->valid();`
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_timer_valid(id: i32) -> bool {
    rs_mem_time_gt_valid(lsl_timer(id))
}
