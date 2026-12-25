//! modern/rust_scene_effects.cpp in Rust, for the builds that retire the module (`retired_scene_effects`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use crate::file_objects::TextFile;
use crate::glue::cfmt;

/// `int scene_effects_cb_bm_load(const char *name) { return bm_load(name, -1, -1); }`: argument 2 = 4294967295; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_bm_load(a0: *mut u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_bitmaps_load(a0: *mut u8, a1: i32, a2: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(a0.cast_const(), a1, a2) }
    rs_bitmaps_load(a0, -1, -1)
}

/// `bool scene_effects_cb_char_mode6(Character *c) { return c->ai.is_mode(6, -1); }`: argument 1 = argument 1 + 0x348; argument 2 = 6; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_char_mode6(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), 6, -1)
}

/// `unsigned scene_effects_cb_file_uint(File *f) { return f->read_uint(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_file_uint(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_uint(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_uint(a0, 0, 0)
}

/// `void scene_effects_cb_print(const char *text) { print_to_console(text, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_print(a0: *mut u8) {
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(a0.cast_const(), a1) }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `void scene_effects_cb_root_bone(Character *c, vector3 *pos, matrix *orient) { c->instance->get_bone_transform(pos, orient, c->instance->character->mesh->skin->root_bone); }`: argument 1 = *(argument 1 + 0x328); argument 4 = *(*(*(*(*(argument 1 + 0x328) + 0x40) + 0x378) + 0x8) + 0x14).
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_root_bone(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    #[inline(always)]
    unsafe fn rs_ci_get_bone_transform(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: i32) { crate::character_instance::rs_ci_get_bone_transform(a0.cast(), a1.cast(), a2.cast(), a3) }
    rs_ci_get_bone_transform((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, (((((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read().wrapping_offset(0x378)).cast::<*mut u8>().read().wrapping_offset(0x8)).cast::<*mut u8>().read().wrapping_offset(0x14)).cast::<i32>().read())
}

/// `void scene_effects_cb_bitmap_3d(vector3 *pos, float angle, float size, unsigned mode) { gr_bitmap_3d(pos, angle, size, mode_of(mode)); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_bitmap_3d(a0: *mut u8, a1: f32, a2: f32, a3: i32) {
    extern "C" { fn rs_vfx_lines_bitmap_3d(a0: *mut u8, a1: f32, a2: f32, a3: i32) -> bool; }
    rs_vfx_lines_bitmap_3d(a0, a1, a2, a3);
}

/// `const char *scene_effects_cb_char_mesh_name(Character *c) { return c->instance->character->name; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_char_mesh_name(a0: *mut u8) -> *mut u8 {
    (((((((a0 as i64) + 0x328) as *const i64).read()) + 0x40) as *const i64).read()) as *mut u8
}

/// `const vector3 *scene_effects_cb_char_pos(Character *c) { return &c->pos; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_char_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x1c) as *mut u8
}

/// `int scene_effects_cb_char_species(Character *c) { return c->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `int scene_effects_cb_char_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `void scene_effects_cb_file_read(File *f, void *buf, int len) { f->read(buf, len, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_file_read(f: *mut u8, buf: *mut u8, len: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_read(f: *mut u8, buf: *mut u8, len: i32, min_ver: i32, unused: i32) -> i32 { crate::vfile::rs_vfile_File_read(f.cast(), buf.cast(), len, min_ver, unused) }
    rs_vfile_File_read(f, buf, len, 0, 0);
}

/// `const vector3 *scene_effects_cb_hero(int *layer) { *layer = cur_character->layer; return &cur_character->pos; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_hero(layer: *mut i32) -> *mut u8 {
    extern "C" { static mut cur_character: *mut u8; }
    *layer = cur_character.wrapping_offset(0x6f0).cast::<i32>().read();
    cur_character.wrapping_offset(0x1c)
}

/// `void scene_effects_cb_lights_select(const vector3 *pos, float radius) { lights_select_nearest(-1, pos, radius); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_lights_select(pos: *mut u8, radius: f32) {
    extern "C" { fn rs_lights_select_nearest(a: i32, pos: *mut u8, radius: f32) -> i32; }
    rs_lights_select_nearest(-1, pos, radius);
}

/// `void scene_effects_cb_lights_shade(gr_vertex *v, const vector3 *pos, const vector3 *normal, int colour) { lights_shade_vertices(&v->r, &v->g, &v->b, pos, normal, 1, 0, colour); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_lights_shade(v: *mut u8, pos: *mut u8, normal: *mut u8, colour: i32) {
    extern "C" {
        fn rs_lights_shade_vertices(r: *mut u8, g: *mut u8, b: *mut u8, pos: *mut u8, normal: *mut u8, dynamic: bool, dynamic_only: bool, colour: i32);
    }
    rs_lights_shade_vertices(v.wrapping_offset(0x2c), v.wrapping_offset(0x2d), v.wrapping_offset(0x2e), pos, normal, true, false, colour)
}

/// `bool scene_effects_cb_move_target(vector3 *out) { return cur_character->ai.is_traveling_sub0() && cur_character->ai.goals[0].priority == 999999 && cur_character->ai.path_get_destination(out); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_move_target(out: *mut u8) -> bool {
    extern "C" {
        static mut cur_character: *mut u8;
        fn rs_ai_is_traveling_sub0(ai: *mut u8) -> bool;
    }
    #[inline(always)]
    unsafe fn rs_ai_path_get_destination(ai: *mut u8, out: *mut u8) -> bool { crate::ai::rs_ai_path_get_destination(ai, out.cast()) }
    // ai = +0x348, goals[0].priority = +0x3f0
    rs_ai_is_traveling_sub0(cur_character.wrapping_offset(0x348))
        && cur_character.wrapping_offset(0x3f0).cast::<i32>().read() == 999999
        && rs_ai_path_get_destination(cur_character.wrapping_offset(0x348), out)
}

/// `void *scene_effects_cb_new_bytes(unsigned n) { return new ubyte[n]; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_new_bytes(n: u32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: usize) -> *mut u8 { crate::allocators::rs_allocators_new(size as _).cast() }
    rs_allocators_new(n as usize)
}

/// `ushort *scene_effects_cb_new_ushorts(unsigned n) { return new ushort[n]; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_new_ushorts(n: u32) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: usize) -> *mut u8 { crate::allocators::rs_allocators_new(size as _).cast() }
    rs_allocators_new(n as usize * 2)
}

/// `bool scene_effects_cb_no_shadow(const char *mesh) { int info = charinfo_find_by_name(mesh); return info >= 0 && (char_infos[info].flags & CIF_NO_SHADOW); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_no_shadow(mesh: *mut u8) -> bool {
    extern "C" { static mut char_infos: u8; fn rs_characterinfo_charinfo_find_by_name(name: *mut u8) -> i32; }
    // sizeof(char_info) = 0x488, flags = +0x300, CIF_NO_SHADOW = 1
    let info = rs_characterinfo_charinfo_find_by_name(mesh);
    info >= 0 && (&raw mut char_infos).wrapping_offset(info as isize * 0x488 + 0x300).cast::<i32>().read() & 1 != 0
}

/// `const pf_cell *scene_effects_cb_pf_cells(int size, int layer) { return pf_graphs[size][layer].cells; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_pf_cells(size: i32, layer: i32) -> *mut u8 {
    extern "C" { static mut pf_graphs: u8; }
    (&raw mut pf_graphs).wrapping_offset(size as isize * 0xa00 + layer as isize * 0x80 + 0x30).cast::<*mut u8>().read()
}

/// `void scene_effects_cb_poly(int n, gr_vertex **verts, unsigned mode) { gr_poly(n, verts, mode_of(mode), 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_poly(n: i32, verts: *mut u8, mode: u32) {
    extern "C" { fn rs_vfx_lines_poly(n: i32, verts: *mut u8, mode: u32, fixed_depth: bool, depth: f32) -> bool; }
    rs_vfx_lines_poly(n, verts, mode, false, 0.0);
}

/// `void scene_effects_cb_poly_begin() { gr_poly_begin(0, 0, 0, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_poly_begin() {
    extern "C" { fn rs_gr3d_poly_begin(buffered: bool, z: f32, a2: i32, fixed_depth: bool, depth: f32); }
    rs_gr3d_poly_begin(false, 0.0, 0, false, 0.0)
}

/// `void scene_effects_cb_poly_end() { gr_poly_end(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_poly_end() {
    extern "C" { fn rs_gr3d_poly_end() -> bool; }
    rs_gr3d_poly_end();
}

/// `void scene_effects_cb_poly_texture(unsigned mode, int bm, ubyte rgb, ubyte a) { gr_poly_set_texture(mode_of(mode), bm, rgb, rgb, rgb, a, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_poly_texture(mode: u32, bm: i32, rgb: u8, a: u8) {
    extern "C" { fn rs_gr3d_poly_set_texture(mode: u32, bm: i32, r: u8, g: u8, b: u8, a: u8, stage: i32); }
    rs_gr3d_poly_set_texture(mode, bm, rgb, rgb, rgb, a, 0)
}

/// `void scene_effects_cb_printf_f(const char *fmt, float f) { sprintf(string_buffer, fmt, f); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_printf_f(fmt: *const c_char, f: f32) {
    extern "C" { static mut string_buffer: u8;  }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(text: *mut u8, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast_const(), flags) }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), fmt, f as f64);
    rs_engine_misc_print_to_console(&raw mut string_buffer, 0)
}

/// `void scene_effects_cb_printf_ss(const char *fmt, const char *a, const char *b) { sprintf(string_buffer, fmt, a, b); print_to_console(string_buffer, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_printf_ss(fmt: *const c_char, a: *const c_char, b: *const c_char) {
    extern "C" { static mut string_buffer: u8;  }
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(text: *mut u8, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast_const(), flags) }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), fmt, a, b);
    rs_engine_misc_print_to_console(&raw mut string_buffer, 0)
}

/// `void scene_effects_cb_rotate_vertex(gr_vertex *v, const vector3 *p) { gr_rotate_vertex(v, p); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_rotate_vertex(a0: *mut u8, a1: *mut u8) {
    #[inline(always)]
    unsafe fn rs_gr3d_rotate_vertex(a0: *mut u8, a1: *mut u8) -> u8 { crate::gr3d::rs_gr3d_rotate_vertex(a0.cast(), a1.cast_const().cast()) }
    rs_gr3d_rotate_vertex(a0, a1);
}

/// `int scene_effects_cb_shadow_sizes() { static int sized = -1; if (sized < 0) sized = exp_fix_opt_in("ShadowSizes"); return sized; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_shadow_sizes() -> i32 {
    extern "C" { #[link_name = "_Z14exp_fix_opt_inPKc"] fn exp_fix_opt_in(key: *const c_char) -> i32; }
    static mut SIZED: i32 = -1;   // as the C++'s own (K272, opt-in)
    if SIZED < 0 {
        SIZED = exp_fix_opt_in(c"ShadowSizes".as_ptr());
    }
    SIZED
}

/// `int scene_effects_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `int scene_effects_cb_tf_open(TextFile *tf) { return tf->Open("shadows.tbl", PATH_ANY); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_tf_open(tf: *mut u8) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_Open(t: *mut u8, name: *const c_char, path_id: i32) -> i32 { crate::file_objects::rs_file_objects_TextFile_Open(t.cast(), name, path_id) }
    rs_file_objects_TextFile_Open(tf, c"shadows.tbl".as_ptr(), 9999999)
}

/// `void scene_effects_cb_tf_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_tf_string(tf: *mut u8, buf: *mut u8, size: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(t: *mut u8, dest: *mut u8, size: i32, open_quote: i8, close_quote: i8) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest.cast(), size, open_quote, close_quote) }
    rs_parse_strings_ParseString(tf, buf, size, b'"' as i8, b'"' as i8);
}

/// `int scene_effects_cb_touches(int n, const vector3 *pts, const plane *planes, int num) { return polygon_touches_planes(n, pts, planes, num, 0); }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_touches(n: i32, pts: *mut u8, planes: *mut u8, num: i32) -> i32 {
    extern "C" { fn rs_gr3d_polygon_touches_planes(n: i32, pts: *mut u8, planes: *mut u8, num_planes: i32, offset: f32) -> i32; }
    rs_gr3d_polygon_touches_planes(n, pts, planes, num, 0.0)
}

/// `bool scene_effects_cb_two_stage_open(lobj *l) { bool open, locked; savegame_state.two_stage_get(&open, &locked, l); return open; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_two_stage_open(l: *mut u8) -> bool {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(s: *mut u8, open: *mut bool, locked: *mut bool, l: *mut u8); }
    let (mut open, mut locked) = (false, false);
    rs_ls_core_two_stage_get(&raw mut savegame_state, &mut open, &mut locked, l);
    open
}

/// `void scene_effects_cb_view(vector3 *pos, vector3 *fvec) { *pos = camera_view_pos; *fvec = camera_view_orient.fvec; }`
#[no_mangle]
pub unsafe extern "C" fn scene_effects_cb_view(pos: *mut [f32; 3], fvec: *mut [f32; 3]) {
    extern "C" { static mut game_camera: u8; }
    // camera_view_pos = game_camera + 0x288, camera_view_orient.fvec = + 0x2ac
    *pos = (&raw mut game_camera).wrapping_offset(0x288).cast::<[f32; 3]>().read();
    *fvec = (&raw mut game_camera).wrapping_offset(0x2ac).cast::<[f32; 3]>().read();
}

/// `void shadows_parse_table() { TextFile tf; rs_scene_effects_shadows_parse_table(&tf);`
#[export_name = "_Z19shadows_parse_tablev"]
pub unsafe extern "C" fn shadows_parse_table() {
    extern "C" {
        fn rs_file_objects_TextFile_ctor(t: *mut TextFile);
        fn rs_file_objects_TextFile_dtor(t: *mut TextFile);
        fn rs_scene_effects_shadows_parse_table(t: *mut TextFile);
    }
    let mut tf = core::mem::MaybeUninit::<TextFile>::zeroed();
    rs_file_objects_TextFile_ctor(tf.as_mut_ptr());
    rs_scene_effects_shadows_parse_table(tf.as_mut_ptr());
    rs_file_objects_TextFile_dtor(tf.as_mut_ptr())
}

/// `void shadows_draw_characters(const vector3 *eye_pos, const matrix *eye_orient, int count, levelrender_entry **list) { rs_scene_effects_shadows_draw_characters(count, list); }`
#[export_name = "_Z23shadows_draw_charactersPK7vector3PK6matrixiPP17levelrender_entry"]
pub unsafe extern "C" fn shadows_draw_characters(_eye_pos: *mut u8, _eye_orient: *mut u8, count: i32, list: *mut u8) {
    extern "C" { fn rs_scene_effects_shadows_draw_characters(count: i32, list: *mut u8); }
    rs_scene_effects_shadows_draw_characters(count, list)
}
