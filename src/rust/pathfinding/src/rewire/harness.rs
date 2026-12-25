//! The callbacks of modern/rust_harness.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_harness`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void harness_add_xp(Character *c, int xp) { c->add_xp(xp, true, false); }`: argument 3 = 1; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn harness_add_xp(a0: *mut u8, a1: i32) {
    #[inline(always)]
    unsafe fn rs_char_records_add_xp(a0: *mut u8, a1: i32, a2: bool, a3: bool) { crate::char_records::game::rs_char_records_add_xp(a0.cast(), a1, a2, a3) }
    rs_char_records_add_xp(a0, a1, true, false)
}

/// `int harness_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn harness_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int harness_knock(Character *c, int ms) { return c->ai.knock_down_local(ms); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn harness_knock(a0: *mut u8, a1: i32) -> i32 {
    extern "C" { fn rs_ai_knock_down_local(a0: *mut u8, a1: i32) -> i32; }
    rs_ai_knock_down_local(a0.wrapping_offset(0x348), a1)
}

/// `void harness_set_pending_load(const char *file) { savegame_state.set_pending_load(file, 0); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn harness_set_pending_load(a0: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_pending_load(a0: *mut u8, a1: *mut u8, a2: i32); }
    rs_ls_core_set_pending_load(&raw mut savegame_state, a0, 0)
}

// ---- Round 15 stage 2 (s2_system, 2026-12-23), written by hand: the rest of the file. The comment above each body is the C++ line.
// The choice of the side ([Debug] RustHarness) is gone: a retired build has one side.
#[path = "tables_harness.rs"]
mod tables; // rs_harness_fields, rs_harness_script_vars and their counts
#[allow(clashing_extern_declarations)]
mod work {
use core::ffi::{c_char, c_int, c_void};
use core::ptr::null_mut;
use super::tables;

/// `extern "C" const script_var *const rs_harness_script_vars_p = script_vars;`
#[repr(transparent)]
pub struct TableP(*const c_void);
unsafe impl Sync for TableP {}
#[no_mangle]
pub static rs_harness_script_vars_p: TableP = TableP((&raw const tables::rs_harness_script_vars).cast());

/// `struct repro_rand_state { unsigned holdrand, calls; int log_n; };` (modern/repro_rand.h)
#[repr(C)]
struct ReproRand {
    holdrand: u32,
    calls: u32,
    log_n: c_int,
}
extern "C" {
    #[link_name = "_Z10modern_logPKcz"]
    fn modern_log(fmt: *const c_char, ...);
    static mut savegame_state: u8;
    static mut pickup_container: *mut u8;
    fn rs_harness_repro_init();
    fn rs_host_display_host() -> c_int;
    fn rs_host_display_request_capture(path: *const c_char, full: c_int);
    fn rs_host_display_capture_pending() -> c_int;
    fn rs_host_keys_agent_speed(on: c_int);
    fn rs_input_os_mouse_mark_button(button: c_int, down: bool);
    fn rs_obj_is_living(o: *mut u8) -> bool;
    fn rs_goals_doors_door_is_open(d: *mut u8, fraction: f32) -> bool;
    fn rs_goals_doors_door_set_open(l: *mut u8, close_delay: f32, force: bool, sound: bool) -> bool;
    fn rs_gameplay_party_teleport_to(pos: *mut u8, layer: c_int);
    fn rs_console_saves_savegame_read_info(sg: *mut u8, file: *const c_char, level: *mut c_char, script: *mut c_char, unk: *mut c_int,
                                           level_time: *mut f32, desc: *mut c_char, version: *mut c_int) -> c_int;
    fn rs_ls_core_set_flag(s: *mut u8, level: c_int, name: *const c_char, value: bool);
    fn rs_ls_common_script_npc_is_dead(name: *const c_char) -> bool;
    fn rs_ls_common_script_cutscene_done();
    fn rs_ui_core_interface_set_screen(screen: c_int, param: *mut c_void);
    fn rs_spells_summon_create(caster: *mut u8, pos: *mut [f32; 3], layer: c_int, spell: c_int, existing: c_int);
    fn rs_gameplay_party_member_join(name: *const c_char, level: c_int, leader: bool, place_at_start: bool, char_index: c_int) -> *mut u8;
    fn rs_character_use_inventory_item(c: *mut u8, e: *mut u8, handle: c_int, point: *mut [f32; 3], layer: c_int) -> bool;
    fn repro_rand_get(s: *mut ReproRand);
}
#[inline(always)]
unsafe fn rs_ls_common_level_shopkeeper_find(name: *const u8) -> *mut u8 { crate::ls_common::common::rs_ls_common_level_shopkeeper_find(name.cast()) }
#[inline(always)]
unsafe fn rs_shops_set_shopkeeper_from_char(c: *mut u8) { crate::shops::rs_shops_set_shopkeeper_from_char(c.cast()) }
#[inline(always)]
unsafe fn rs_char_harm_add_hp(c: *mut u8, delta: f32, source: c_int, a: c_int, from_net: bool) -> bool { crate::char_harm::life::rs_char_harm_add_hp(c.cast(), delta, source, a, from_net) }
/// `void modern_repro_init() { rs_harness_repro_init(0); }`
#[export_name = "_Z17modern_repro_initv"]
pub unsafe extern "C" fn modern_repro_init() {
    rs_harness_repro_init()
}
/// `modern_log("%s", s);`
#[no_mangle]
pub unsafe extern "C" fn harness_log(s: *const c_char) {
    modern_log(c"%s".as_ptr(), s)
}
/// `return modern_host();`
#[no_mangle]
pub unsafe extern "C" fn harness_host() -> c_int {
    (rs_host_display_host() != 0) as c_int
}
/// `return KeyParse(s);` (summonerfix/keynames.h; host_keys/keynames.rs is its port)
#[no_mangle]
pub unsafe extern "C" fn harness_key_parse(s: *const c_char) -> c_int {
    crate::host_keys::keynames::key_parse(s.cast())
}
/// `mouse_mark_button(b, down != 0);`
#[no_mangle]
pub unsafe extern "C" fn harness_mouse_mark_button(b: c_int, down: c_int) {
    rs_input_os_mouse_mark_button(b, down != 0)
}
/// `modern_request_capture(path, full != 0);`
#[no_mangle]
pub unsafe extern "C" fn harness_request_capture(path: *const c_char, full: c_int) {
    rs_host_display_request_capture(path, (full != 0) as c_int)
}
/// `return modern_capture_pending();`
#[no_mangle]
pub unsafe extern "C" fn harness_capture_pending() -> c_int {
    (rs_host_display_capture_pending() != 0) as c_int
}
/// `modern_keys_agent_speed(on != 0);`
#[no_mangle]
pub unsafe extern "C" fn harness_agent_speed(on: c_int) {
    rs_host_keys_agent_speed((on != 0) as c_int)
}
/// `return o->is_living();`
#[no_mangle]
pub unsafe extern "C" fn harness_is_living(o: *mut u8) -> c_int {
    rs_obj_is_living(o) as c_int
}
/// `return door_is_open(d, f);`
#[no_mangle]
pub unsafe extern "C" fn harness_door_is_open(d: *mut u8, f: f32) -> c_int {
    rs_goals_doors_door_is_open(d, f) as c_int
}
/// `return door_set_open(l, -1.0f, true, true);`
#[no_mangle]
pub unsafe extern "C" fn harness_door_set_open(l: *mut u8) -> c_int {
    rs_goals_doors_door_set_open(l, -1.0, true, true) as c_int
}
/// `vector3 v = *p; party_teleport_to(&v, layer);`
#[no_mangle]
pub unsafe extern "C" fn harness_teleport(p: *const f32, layer: c_int) {
    let mut v = p.cast::<[f32; 3]>().read();
    rs_gameplay_party_teleport_to((&raw mut v).cast(), layer)
}
/// `int unk = 0; float lt = 0.0f; return savegame_state.read_info(file, lname, sname, &unk, &lt, desc, 0);`
#[no_mangle]
pub unsafe extern "C" fn harness_read_info(file: *const c_char, lname: *mut c_char, sname: *mut c_char, desc: *mut c_char) -> c_int {
    let (mut unk, mut lt) = (0, 0.0f32);
    rs_console_saves_savegame_read_info(&raw mut savegame_state, file, lname, sname, &mut unk, &mut lt, desc, null_mut())
}
/// `savegame_state.set_flag(level, name, v != 0);`
#[no_mangle]
pub unsafe extern "C" fn harness_set_flag(level: c_int, name: *const c_char, v: c_int) {
    rs_ls_core_set_flag(&raw mut savegame_state, level, name, v != 0)
}
/// `return script_npc_is_dead(name);`
#[no_mangle]
pub unsafe extern "C" fn harness_npc_is_dead(name: *const c_char) -> c_int {
    rs_ls_common_script_npc_is_dead(name) as c_int
}
/// `return level_shopkeeper_find(c->name) != 0;` (Character::name +0x308)
#[no_mangle]
pub unsafe extern "C" fn harness_is_shopkeeper(c: *mut u8) -> c_int {
    (!rs_ls_common_level_shopkeeper_find(c.wrapping_add(0x308)).is_null()) as c_int
}
/// `shop_set_shopkeeper_from_char(c); interface_set_screen(7, NULL);`
#[no_mangle]
pub unsafe extern "C" fn harness_shop_open(c: *mut u8) {
    rs_shops_set_shopkeeper_from_char(c);
    rs_ui_core_interface_set_screen(7, null_mut())
}
/// `vector3 p = *pos; summon_create(c, &p, layer, spell, -1);`
#[no_mangle]
pub unsafe extern "C" fn harness_summon(c: *mut u8, pos: *const f32, layer: c_int, spell: c_int) {
    let mut p = pos.cast::<[f32; 3]>().read();
    rs_spells_summon_create(c, &mut p, layer, spell, -1)
}
/// `c->add_hp(v, -1, 0, false);`
#[no_mangle]
pub unsafe extern "C" fn harness_add_hp(c: *mut u8, v: f32) {
    rs_char_harm_add_hp(c, v, -1, 0, false);
}
/// `return party_member_join(name, level, false, true, -1);`
#[no_mangle]
pub unsafe extern "C" fn harness_join(name: *const c_char, level: c_int) -> *mut u8 {
    rs_gameplay_party_member_join(name, level, false, true, -1)
}
/// `pickup_container = c; interface_set_screen(4, &pickup_container);`
#[no_mangle]
pub unsafe extern "C" fn harness_open_container(c: *mut u8) {
    pickup_container = c;
    rs_ui_core_interface_set_screen(4, (&raw mut pickup_container).cast())
}
/// `if (point) { vector3 p = *point; return character_use_inventory_item(ch, e, handle, &p, layer); }
/// return character_use_inventory_item(ch, e, handle, NULL, layer);`
#[no_mangle]
pub unsafe extern "C" fn harness_use_item(ch: *mut u8, e: *mut u8, handle: c_int, point: *const f32, layer: c_int) -> c_int {
    if !point.is_null() {
        let mut p = point.cast::<[f32; 3]>().read();
        return rs_character_use_inventory_item(ch, e, handle, &mut p, layer) as c_int;
    }
    rs_character_use_inventory_item(ch, e, handle, null_mut(), layer) as c_int
}
/// `repro_rand_state s; repro_rand_get(&s); *state = s.holdrand; *calls = s.calls;`
#[no_mangle]
pub unsafe extern "C" fn harness_get_rand(state: *mut u32, calls: *mut u32) {
    let mut s = ReproRand { holdrand: 0, calls: 0, log_n: 0 };
    repro_rand_get(&mut s);
    *state = s.holdrand;
    *calls = s.calls;
}
/// `return (void *)script_cutscene_done;`
#[no_mangle]
pub unsafe extern "C" fn harness_script_cutscene_done() -> *mut c_void {
    rs_ls_common_script_cutscene_done as *mut c_void
}
/// `switch (which) { case HB_SE_USED: return e->used; case HB_SE_SLOT: return e->slot; case HB_CSA_SUMMONLIKE: return a->summonlike;
/// case HB_CSA_FLAG_20: return a->flag_20; case HB_CSA_ALT_TEXTURE: return a->alt_texture; case HB_CSA_ACTIVE: return a->active; }
/// return 0;` (spell_effect +0: used : 1, slot : 6; cutscene_saved_actor +4: four one-bit fields)
#[no_mangle]
pub unsafe extern "C" fn harness_bits(which: c_int, record: *const u8) -> c_int {
    let w = |at: usize| record.add(at).cast::<u32>().read();
    let v = match which {
        0 => w(0) & 1,
        1 => w(0) >> 1 & 0x3f,
        2..=5 => w(4) >> (which - 2) & 1,
        _ => 0,
    };
    v as c_int
}
}
