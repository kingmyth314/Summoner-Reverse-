//! The callbacks of modern/rust_characterinfo.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_characterinfo`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;

/// `const char *rs_characterinfo_cb_pool_add_unique(const char *s) { return charinfo_string_pool.AddUnique(s); }`: argument 1 = &charinfo_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_pool_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut charinfo_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add_unique(a0.cast(), a1.cast_const()).cast_mut() }
    rs_files_sp_add_unique(&raw mut charinfo_string_pool, a0)
}

/// `const char *rs_characterinfo_cb_pool_add_unique_quoted(TextFile *tf) { return charinfo_string_pool.AddUniqueQuoted(tf); }`: argument 1 = &charinfo_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_pool_add_unique_quoted(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut charinfo_string_pool: u8; fn rs_files_sp_add_unique_quoted(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_files_sp_add_unique_quoted(&raw mut charinfo_string_pool, a0)
}

/// `void rs_characterinfo_cb_print_to_console(const char *text) { print_to_console(text, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_print_to_console(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(a0.cast_const(), a1) }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void rs_characterinfo_cb_reset_anims(Character *c) { c->instance->reset_anims(true); }`: argument 1 = *(argument 1 + 0x328); argument 2 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_reset_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_reset_anims(a0: *mut u8, a1: bool); }
    rs_ci_reset_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), true)
}

/// `void rs_characterinfo_cb_rewind_anim(Character *c, int anim) { c->instance->rewind_anim(anim); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_rewind_anim(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_ci_rewind_anim(a0: *mut u8, a1: i32); }
    rs_ci_rewind_anim((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1)
}

/// `int rs_characterinfo_cb_savegame_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_savegame_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int rs_characterinfo_cb_savegame_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_savegame_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `void rs_characterinfo_cb_savegame_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_savegame_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_characterinfo_cb_snd_load(int handle) { snd_load(handle, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_snd_load(a0: i32) {
    extern "C" { fn _Z8snd_loadib(a0: i32, a1: bool) -> i32; }
    _Z8snd_loadib(a0, false);
}

/// `void rs_characterinfo_cb_sound_ref_load(sound_ref *r) { sound_ref_load(r, false); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_sound_ref_load(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_game_sound_sound_ref_load(a0: *mut u8, a1: bool) { crate::game_sound::rs_game_sound_sound_ref_load(a0.cast(), a1) }
    rs_game_sound_sound_ref_load(a0, false)
}

/// `int rs_characterinfo_cb_tf_open(TextFile *tf, const char *name) { return tf->Open(name, PATH_ANY); }`: argument 3 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_tf_open(a0: *mut u8, a1: *mut u8) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_Open(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 { crate::file_objects::rs_file_objects_TextFile_Open(a0.cast(), a1.cast_const().cast(), a2) }
    rs_file_objects_TextFile_Open(a0, a1, 9999999)
}

/// `void rs_characterinfo_cb_vfx_preload(const char *name) { vfx_preload(name, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_vfx_preload(a0: *mut u8) {
    extern "C" { fn rs_effect_mem_vfx_preload(a0: *mut u8, a1: *mut u8) -> *mut u8; }
    rs_effect_mem_vfx_preload(a0, core::ptr::null_mut());
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_characterinfo.cpp is empty under
// `retired_characterinfo`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `const char *rs_characterinfo_cb_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `const char *rs_characterinfo_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `void rs_characterinfo_cb_tf_parse_float_list(TextFile *tf, float *out, int n) { tf->ParseFloatList(out, n); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_tf_parse_float_list(a0: *mut u8, a1: *mut u8, a2: i32) {
    extern "C" { fn rs_parse_strings_ParseFloatList(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_parse_strings_ParseFloatList(a0, a1, a2);
}

/// `void rs_characterinfo_cb_tf_read_line(TextFile *tf, char *buf, int size) { tf->ReadLine(buf, size); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_tf_read_line(a0: *mut u8, a1: *mut u8, a2: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ReadLine(a0: *mut u8, a1: *mut u8, a2: i32) -> bool { crate::parse_strings::rs_parse_strings_ReadLine(a0.cast(), a1.cast(), a2) }
    rs_parse_strings_ReadLine(a0, a1, a2);
}

/// `int rs_characterinfo_cb_ca_add_skeleton(ca_character *ca, const char *file, const char *name, bool is_state, int folder) { return ca->add_skeleton(file, name, is_state, folder, true, false); }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_ca_add_skeleton(ca: *mut u8, file: *const u8, name: *const u8, is_state: bool, folder: i32) -> i32 {
    extern "C" { fn rs_path_assets_add_skeleton(this: *mut u8, filename: *const u8, name: *const u8, is_state: bool, unused: i32, check_dup: bool, root_rotation: bool) -> i32; }
    rs_path_assets_add_skeleton(ca, file, name, is_state, folder, true, false)
}

/// `void rs_characterinfo_cb_error(int line, const char *msg) { for (;;) DebugError(CHARACTERINFO_CPP, line, msg); }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_error(line: i32, msg: *const c_char) -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\Engine\\characterinfo\\characterinfo.cpp".as_ptr(), line, msg)
    }
}

/// `float rs_characterinfo_cb_head_height(character_instance *ci, int tag) { vector3 pos(0.0f, 0.0f, 0.0f); matrix orient(vector3(1.0f, 0.0f, 0.0f), vector3(0.0f, 1.0f, 0.0f), vector3(0.0f, 0.0f, 1.0f)); matrix out_orient; vector3 out_pos; ci->get_bone_world_transform(tag, &orient, &pos, &out_orient, &out_pos); return out_pos.len(); }`
/// vector3::len as the clang build computes it: the sum and the root in double, rounded once.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_head_height(ci: *mut u8, tag: i32) -> f32 {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_world_transform(ci: *mut u8, b: i32, inst_orient: *mut [f32; 9], inst_pos: *mut [f32; 3], out_orient: *mut [f32; 9], out_pos: *mut [f32; 3]) { crate::character_instance::rs_ci_get_bone_world_transform(ci.cast(), b, inst_orient.cast(), inst_pos.cast(), out_orient.cast(), out_pos.cast()) }
    let mut pos = [0f32; 3];
    let mut orient = [1f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut out_orient = [0f32; 9];
    let mut out_pos = [0f32; 3];
    rs_ci_get_bone_world_transform(ci, tag, &mut orient, &mut pos, &mut out_orient, &mut out_pos);
    let (x, y, z) = (out_pos[0] as f64, out_pos[1] as f64, out_pos[2] as f64);
    crate::glue::sqrt_f64((x * x + y * y) + z * z) as f32
}

/// `bool rs_characterinfo_cb_heavy_armour(Character *c) { return c->equipment[7] && c->equipment[7]->type->slot == 8; }`
/// equipment[7] at +0x800, item_info::type at +8, ItemType::slot at +0x2c.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_heavy_armour(c: *mut u8) -> bool {
    let item = *(c.add(0x800) as *const *const u8);
    !item.is_null() && ((*(item.add(8) as *const *const u8)).add(0x2c) as *const i32).read() == 8
}

/// `void rs_characterinfo_cb_message_box(const char *title, const char *text, char **buttons) { ui_message_box_show(title, text, -1, -1, 1, buttons, NULL, 1); }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_message_box(title: *const u8, text: *const u8, buttons: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ui_core_ui_message_box_show(title: *const u8, text: *const u8, x: i32, y: i32, num_buttons: i32, buttons: *mut u8, callback: *const u8, flags: i32) { crate::ui_core::rs_ui_core_ui_message_box_show(title.cast(), text.cast(), x, y, num_buttons, buttons.cast(), core::mem::transmute(callback), flags) }
    rs_ui_core_ui_message_box_show(title, text, -1, -1, 1, buttons, core::ptr::null(), 1)
}

/// `char_info *rs_characterinfo_cb_parse_table(const char *filename) { return characterinfo_parse_table(filename); }`
/// characterinfo_parse_table (modern/rust_characterinfo.cpp) owns the File and the TextFile: constructed in this order, destroyed in the other.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_parse_table(filename: *const u8) -> *mut u8 {
    extern "C" {
        fn rs_characterinfo_characterinfo_parse_table(tf: *mut u8, filename: *const u8) -> *mut u8;
    }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_File_ctor(f: *mut u8) { crate::file_objects::rs_file_objects_File_ctor(f.cast()) }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_File_dtor(f: *mut u8) { crate::file_objects::rs_file_objects_File_dtor(f.cast()) }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_ctor(t: *mut u8) { crate::file_objects::rs_file_objects_TextFile_ctor(t.cast()) }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_dtor(t: *mut u8) { crate::file_objects::rs_file_objects_TextFile_dtor(t.cast()) }
    let mut file = core::mem::MaybeUninit::<[u64; 0x118 / 8]>::uninit();
    let mut text = core::mem::MaybeUninit::<[u64; 0x58 / 8]>::uninit();
    let (f, t) = (file.as_mut_ptr() as *mut u8, text.as_mut_ptr() as *mut u8);
    rs_file_objects_File_ctor(f);
    rs_file_objects_TextFile_ctor(t);
    let r = rs_characterinfo_characterinfo_parse_table(t, filename);
    rs_file_objects_TextFile_dtor(t);
    rs_file_objects_File_dtor(f);
    r
}

/// `void rs_characterinfo_cb_reinit_instance(Character *c) { c->instance->reset_anims(true); c->fill_locomotion_anims(); c->instance->clear_state_anims(); c->instance->clear_action_anims(); }`
/// instance at +0x328, read again for each call as in the C++.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_reinit_instance(c: *mut u8) {
    extern "C" {
        fn rs_ci_reset_anims(ci: *mut u8, clear_weights: bool);
        fn rs_object_life_fill_locomotion_anims(c: *mut u8);
    }
    #[inline(always)]
    unsafe fn rs_ci_clear_state_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_state_anims(ci.cast()) }
    #[inline(always)]
    unsafe fn rs_ci_clear_action_anims(ci: *mut u8) { crate::character_instance::rs_ci_clear_action_anims(ci.cast()) }
    let inst = c.add(0x328) as *const *mut u8;
    rs_ci_reset_anims(inst.read(), true);
    rs_object_life_fill_locomotion_anims(c);
    rs_ci_clear_state_anims(inst.read());
    rs_ci_clear_action_anims(inst.read())
}

/// `int rs_characterinfo_cb_snd_get_handle(const char *name, float a, float b, float c) { return snd_get_handle(name, a, b, c, 0, false); }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_snd_get_handle(name: *const u8, a: f32, b: f32, c: f32) -> i32 {
    extern "C" { fn _Z14snd_get_handlePKcfffib(name: *const u8, min_range: f32, volume: f32, rolloff: f32, group: i32, from_start: bool) -> i32; }
    _Z14snd_get_handlePKcfffib(name, a, b, c, 0, false)
}

/// `void rs_characterinfo_cb_tf_parse_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }`
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_tf_parse_string(tf: *mut u8, buf: *mut c_char, size: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(t: *mut u8, dest: *mut c_char, size: i32, open_quote: c_char, close_quote: c_char) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest, size, open_quote, close_quote) }
    rs_parse_strings_ParseString(tf, buf, size, b'"' as c_char, b'"' as c_char);
}

/// `int rs_characterinfo_cb_weapon_class(Character *c) { return c->equipment[5] ? c->equipment[5]->type->weapon_class : 0; }`
/// equipment[5] at +0x7f0, ItemType::weapon_class at +0xc8.
#[no_mangle]
pub unsafe extern "C" fn rs_characterinfo_cb_weapon_class(c: *mut u8) -> i32 {
    let item = *(c.add(0x7f0) as *const *const u8);
    if item.is_null() { 0 } else { ((*(item.add(8) as *const *const u8)).add(0xc8) as *const i32).read() }
}

/// One row of the glue's pool table, `struct rs_characterinfo_party_pool { Mempool *pool; char *buffer; int size; const char *name; }`.
#[repr(C)]
pub struct PartyPool {
    pool: *const u8,
    buffer: *const u8,
    size: i32,
    name: *const c_char,
}
unsafe impl Sync for PartyPool {}

extern "C" {
    static joseph_char_mempool: u8;
    static joseph_char_buffer: u8;
    static jekhar_char_mempool: u8;
    static jekhar_char_buffer: u8;
    static flece_char_mempool: u8;
    static flece_char_buffer: u8;
    static rosalind_char_mempool: u8;
    static rosalind_char_buffer: u8;
    static joseph_model_mempool: u8;
    static joseph_model_buffer: u8;
    static jekhar_model_mempool: u8;
    static jekhar_model_buffer: u8;
    static flece_model_mempool: u8;
    static flece_model_buffer: u8;
    static rosalind_model_mempool: u8;
    static rosalind_model_buffer: u8;
    static player_instance_mempool: u8;
    static player_instance_buffer: u8;
}

/// The nine pools characterinfo_load_party copies onto their buffers, in its order; the sizes are the buffers' (twice the original's: POOL64).
#[no_mangle]
pub static rs_characterinfo_party_pools: [PartyPool; 9] = [
    PartyPool { pool: &raw const joseph_char_mempool, buffer: &raw const joseph_char_buffer, size: 0x2a800 * 2, name: c"Joseph char".as_ptr() },
    PartyPool { pool: &raw const jekhar_char_mempool, buffer: &raw const jekhar_char_buffer, size: 0x2a800 * 2, name: c"Jekhar char".as_ptr() },
    PartyPool { pool: &raw const flece_char_mempool, buffer: &raw const flece_char_buffer, size: 0x2f800 * 2, name: c"Flece char".as_ptr() },
    PartyPool { pool: &raw const rosalind_char_mempool, buffer: &raw const rosalind_char_buffer, size: 0x2f800 * 2, name: c"Rosalind char".as_ptr() },
    PartyPool { pool: &raw const joseph_model_mempool, buffer: &raw const joseph_model_buffer, size: 0x38400 * 2, name: c"Joseph model".as_ptr() },
    PartyPool { pool: &raw const jekhar_model_mempool, buffer: &raw const jekhar_model_buffer, size: 0x49c00 * 2, name: c"Jekhar model".as_ptr() },
    PartyPool { pool: &raw const flece_model_mempool, buffer: &raw const flece_model_buffer, size: 0x4d800 * 2, name: c"Flece model".as_ptr() },
    PartyPool { pool: &raw const rosalind_model_mempool, buffer: &raw const rosalind_model_buffer, size: 0x37000 * 2, name: c"Rosalind model".as_ptr() },
    PartyPool { pool: &raw const player_instance_mempool, buffer: &raw const player_instance_buffer, size: 0xa000 * 2, name: c"Player instance".as_ptr() },
];
