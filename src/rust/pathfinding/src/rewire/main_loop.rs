//! The callbacks of modern/rust_main_loop.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_main_loop`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_main_loop_cb_conversation_active_frame() { return conversation_active.frame(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_conversation_active_frame() -> i32 {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_frame(a0: *mut u8) -> i32; }
    rs_conversation_frame(&raw mut conversation_active)
}

/// `void rs_main_loop_cb_conversation_db_alloc_storage() { conversation_db.alloc_storage(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_conversation_db_alloc_storage() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_alloc_storage(a0: *mut u8) -> i32; }
    rs_conversation_alloc_storage(&raw mut conversation_db);
}

/// `void rs_main_loop_cb_conversation_db_free() { conversation_db.free(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_conversation_db_free() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_free(a0: *mut u8); }
    rs_conversation_free(&raw mut conversation_db)
}

/// `bool rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() { return gr_is_mode_supported(&gr_mode_lightmap_multitexture); }`: argument 1 = &gr_mode_lightmap_multitexture.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() -> bool {
    extern "C" { static mut gr_mode_lightmap_multitexture: u8; fn rs_gr2d_is_mode_supported(a0: *mut u8) -> u8; }
    rs_gr2d_is_mode_supported(&raw mut gr_mode_lightmap_multitexture) != 0
}

/// `int rs_main_loop_cb_cur_character_layer() { return cur_character->layer; }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_cur_character_layer() -> i32 {
    extern "C" { static mut cur_character: u8; }
    (((((((&raw const cur_character as i64)) as *const i64).read()) + 0x6f0) as *const u32).read() as i64) as i32
}

/// `void rs_main_loop_cb_cd_select_drive() { cd_select_drive(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_cd_select_drive() {
    extern "C" { fn rs_files_cd_select_drive() -> i32; }
    rs_files_cd_select_drive();
}

/// `void rs_main_loop_cb_effects_load_bases() { effects_load_bases(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_effects_load_bases() {
    extern "C" { fn rs_path_assets_effects_load_bases() -> i32; }
    rs_path_assets_effects_load_bases();
}

/// `void rs_main_loop_cb_file_close(File *f) { f->close(); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_file_close(a0: *mut u8) {
    extern "C" { fn rs_vfile_File_close(a0: *mut u8) -> i32; }
    rs_vfile_File_close(a0);
}

/// `void rs_main_loop_cb_file_get_full_dir(int path, char *out) { file_get_full_dir(path, out); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_file_get_full_dir(a0: i32, a1: *mut u8) {
    extern "C" { fn rs_vfile_file_get_full_dir(a0: i32, a1: *mut u8) -> *mut u8; }
    rs_vfile_file_get_full_dir(a0, a1);
}

/// `void rs_main_loop_cb_file_make_path(int id, const char *name, char *out) { file_make_path(id, name, out); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_vfile_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) -> *mut u8; }
    rs_vfile_file_make_path(a0, a1, a2);
}

/// `void rs_main_loop_cb_frame_sleep_when_inactive(int a, int b) { frame_sleep_when_inactive(a, b); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_frame_sleep_when_inactive(a0: i32, _a1: i32) {
    extern "C" { fn rs_scene_effects_frame_sleep_when_inactive(a0: i32); }
    rs_scene_effects_frame_sleep_when_inactive(a0)
}

/// `void rs_main_loop_cb_os_registry_set_app_key(const char *a, const char *b) { os_registry_set_app_key(a, b); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_os_registry_set_app_key(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_files_reg_set_app_key(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_files_reg_set_app_key(a0, a1);
}

/// `void rs_main_loop_cb_os_registry_write_dword(const char *s, const char *k, DWORD v) { os_registry_write_dword(s, k, v); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_os_registry_write_dword(a0: *mut u8, a1: *mut u8, a2: i32) {
    extern "C" { fn rs_files_reg_write_dword(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_files_reg_write_dword(a0, a1, a2);
}

/// `void rs_main_loop_cb_os_registry_write_string(const char *s, const char *k, const char *v) { os_registry_write_string(s, k, v); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_os_registry_write_string(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_files_reg_write_string(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32; }
    rs_files_reg_write_string(a0, a1, a2);
}

/// `void rs_main_loop_cb_packfile_add(const char *name) { packfile_add(name); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_packfile_add(a0: *mut u8) {
    extern "C" { fn rs_files_packfile_add(a0: *mut u8) -> i32; }
    rs_files_packfile_add(a0);
}

/// `void rs_main_loop_cb_snd_init(HWND wnd, int rate, int bits, int ch, bool ds3d, bool eax, bool nosnd, bool dsinit) { snd_init(wnd, rate, bits, ch, ds3d, eax, nosnd, dsinit); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_snd_init(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: bool, a5: bool, a6: bool, a7: bool) {
    extern "C" { fn _Z8snd_initP6HWND__iiibbbb(a0: *mut u8, a1: i32, a2: i32, a3: i32, a4: bool, a5: bool, a6: bool, a7: bool) -> i32; }
    _Z8snd_initP6HWND__iiibbbb(a0, a1, a2, a3, a4, a5, a6, a7);
}

// ---- by hand (round 15 stage 2, 2026-12-23): the glue's own work. The C++ line stands above each; its check-mode branches (dry_on) are left out.
use core::ffi::{c_char, c_int, c_void};
use core::mem::MaybeUninit;

extern "system" {
    fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*mut c_void) -> i32) -> *mut c_void;
    fn CreateProcessA(app: *const c_char, cmd: *mut c_char, pa: *mut c_void, ta: *mut c_void, inherit: i32, flags: u32, env: *mut c_void,
        dir: *const c_char, si: *mut c_void, pi: *mut c_void) -> i32;
    fn CreateFileA(name: *const c_char, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, t: *mut c_void) -> *mut c_void;
    fn SetFilePointer(h: *mut c_void, distance: i32, high: *mut i32, how: u32) -> u32;
    fn WriteFile(h: *mut c_void, buf: *const c_void, n: u32, written: *mut u32, ov: *mut c_void) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn GetSystemTimeAsFileTime(ft: *mut u64);
}

/// `void rs_main_loop_cb_atexit_nop() { atexit(atexit_nop_512590); }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_atexit_nop() {
    extern "C" {
        fn atexit(f: unsafe extern "C" fn()) -> c_int;
        fn rs_allocators_atexit_nop_512590();
    }
    atexit(rs_allocators_atexit_nop_512590);
}

/// `bool rs_main_loop_cb_modern_host() { return modern_host(); }`, `bool modern_host() { return rs_host_display_host() != 0; }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_modern_host() -> bool {
    extern "C" { fn rs_host_display_host() -> c_int; }
    rs_host_display_host() != 0
}

/// `void rs_main_loop_cb_set_crash_filter(LONG(WINAPI *f)(PEXCEPTION_POINTERS)) { SetUnhandledExceptionFilter(f); }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_set_crash_filter(f: unsafe extern "system" fn(*mut c_void) -> i32) {
    SetUnhandledExceptionFilter(f);
}

/// `void rs_main_loop_cb_modern_repro_init() { modern_repro_init(); }`, `void modern_repro_init() { rs_harness_repro_init(0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_modern_repro_init() {
    extern "C" { fn rs_harness_repro_init(dual: c_int); }
    rs_harness_repro_init(0);
}

/// `void rs_main_loop_cb_bm_init() { bm_init(); }`; bm_init (rust_bitmaps.cpp): `read_fault(); rs_bitmaps_init();` with
/// `rs_bitmaps_fault = exp_ini_int("Debug", "RustBitmapsFault", 0)` (a planted fault of the test runs; 0 in every game).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_bm_init() {
    extern "C" {
        fn _Z11exp_ini_intPKcS0_i(section: *const c_char, key: *const c_char, def: c_int) -> c_int;
        static mut rs_bitmaps_fault: i32;
        fn rs_bitmaps_init();
    }
    rs_bitmaps_fault = _Z11exp_ini_intPKcS0_i(c"Debug".as_ptr(), c"RustBitmapsFault".as_ptr(), 0);
    rs_bitmaps_init();
}

/// `gr_init(w, h, renderer, mode, wnd, cfg34, b);`; gr_init (rust_gr2d.cpp): `read_fault(); return rs_gr2d_init(...);` with
/// `rs_gr2d_fault = exp_ini_int("Debug", "RustGr2dFault", 0)`. The result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_gr_init(w: c_int, h: c_int, renderer: c_int, mode: c_int, wnd: *mut c_void, cfg34: f32, b: bool) {
    extern "C" {
        fn _Z11exp_ini_intPKcS0_i(section: *const c_char, key: *const c_char, def: c_int) -> c_int;
        static mut rs_gr2d_fault: i32;
        fn rs_gr2d_init(width: i32, height: i32, mode: i32, window_mode: i32, hwnd: *mut c_void, far_z: f32, vsync: u8) -> i32;
    }
    rs_gr2d_fault = _Z11exp_ini_intPKcS0_i(c"Debug".as_ptr(), c"RustGr2dFault".as_ptr(), 0);
    rs_gr2d_init(w, h, renderer, mode, wnd, cfg34, b as u8);
}

/// `void rs_main_loop_cb_log_direct3d(void) { modern_log("display: -direct3d: ..."); }`: the line has no conversion, so it is its own text.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_log_direct3d() {
    extern "C" { fn rs_host_display_log(msg: *const c_char); }
    rs_host_display_log(c"display: -direct3d: the 64-bit game has no Direct3D or Glide; OpenGL is used".as_ptr());
}

/// `void rs_main_loop_cb_ui_button_color_set(int i, int r, int g, int b, int a) { ui_button_colors[i].set(r, g, b, a); }` (a Color is 4 bytes)
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_ui_button_color_set(i: c_int, r: c_int, g: c_int, b: c_int, a: c_int) {
    extern "C" { static mut ui_button_colors: u8; fn rs_gr2d_color_set(c: *mut u8, r: i32, g: i32, b: i32, a: i32); }
    rs_gr2d_color_set((&raw mut ui_button_colors).wrapping_offset(i as isize * 4), r, g, b, a);
}

/// `void rs_main_loop_cb_ui_window_color_set(int i, int r, int g, int b, int a) { ui_window_colors[i].set(r, g, b, a); }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_ui_window_color_set(i: c_int, r: c_int, g: c_int, b: c_int, a: c_int) {
    extern "C" { static mut ui_window_colors: u8; fn rs_gr2d_color_set(c: *mut u8, r: i32, g: i32, b: i32, a: i32); }
    rs_gr2d_color_set((&raw mut ui_window_colors).wrapping_offset(i as isize * 4), r, g, b, a);
}

/// `int rs_main_loop_cb_exp_repro_game_seed() { return exp_repro_game_seed(); }`, `int exp_repro_game_seed() { return rs_tb_rp_game_seed(1, 0); }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_exp_repro_game_seed() -> c_int {
    extern "C" { fn rs_tb_rp_game_seed(drive: c_int, cpp: c_int) -> c_int; }
    rs_tb_rp_game_seed(1, 0)
}

/// `{ TextFile tf; <parse>(&tf); }`: the frame object of the two table parsers below (TextFile, 0x58 bytes: its own constructor and destructor).
unsafe fn with_text_file(parse: unsafe extern "C" fn(*mut u8)) {
    #[repr(C, align(8))]
    struct Store([u8; 0x58]);
    extern "C" { fn rs_file_objects_TextFile_ctor(t: *mut u8); fn rs_file_objects_TextFile_dtor(t: *mut u8); }
    let mut tf = MaybeUninit::<Store>::uninit();
    let p = tf.as_mut_ptr() as *mut u8;
    rs_file_objects_TextFile_ctor(p);
    parse(p);
    rs_file_objects_TextFile_dtor(p);
}

/// `void rs_main_loop_cb_alt_textures_parse_table() { alt_textures_parse_table(); }` (rust_level_load.cpp: `TextFile tf; rs_level_load_alt_textures_parse_table(&tf);`)
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_alt_textures_parse_table() {
    extern "C" { fn rs_level_load_alt_textures_parse_table(tf: *mut u8); }
    with_text_file(rs_level_load_alt_textures_parse_table);
}

/// `void rs_main_loop_cb_shadows_parse_table() { shadows_parse_table(); }` (rust_scene_effects.cpp: `TextFile tf; rs_scene_effects_shadows_parse_table(&tf);`)
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_shadows_parse_table() {
    extern "C" { fn rs_scene_effects_shadows_parse_table(tf: *mut u8); }
    with_text_file(rs_scene_effects_shadows_parse_table);
}

extern "C" {
    static mut joseph_char_mempool: u8;
    static mut jekhar_char_mempool: u8;
    static mut flece_char_mempool: u8;
    static mut rosalind_char_mempool: u8;
    static mut joseph_model_mempool: u8;
    static mut jekhar_model_mempool: u8;
    static mut flece_model_mempool: u8;
    static mut rosalind_model_mempool: u8;
}
/// `static Mempool *const hero_char_pools[4] = { &joseph_char_mempool, &jekhar_char_mempool, &flece_char_mempool, &rosalind_char_mempool };`
unsafe fn hero_char_pool(k: usize) -> *mut u8 {
    [&raw mut joseph_char_mempool, &raw mut jekhar_char_mempool, &raw mut flece_char_mempool, &raw mut rosalind_char_mempool][k]
}
/// `static Mempool *const hero_model_pools[4] = { &joseph_model_mempool, &jekhar_model_mempool, &flece_model_mempool, &rosalind_model_mempool };`
unsafe fn hero_model_pool(k: usize) -> *mut u8 {
    [&raw mut joseph_model_mempool, &raw mut jekhar_model_mempool, &raw mut flece_model_mempool, &raw mut rosalind_model_mempool][k]
}

/// `void rs_main_loop_cb_set_current_mempool_hero(int k) { set_current_mempool(k < 0 ? NULL : hero_char_pools[k]); }`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_set_current_mempool_hero(k: c_int) {
    extern "C" { fn rs_allocators_set_current_mempool(pool: *mut u8); }
    rs_allocators_set_current_mempool(if k < 0 { core::ptr::null_mut() } else { hero_char_pool(k as usize) });
}

/// `character_load(&hero_model_names[2 * k], lods, 1, 0, hero_model_pools[k], hero_char_pools[k]);`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_character_load_hero(k: c_int, lods: c_int) {
    extern "C" {
        static mut hero_model_names: *const c_char;
        fn rs_skeleton_character_load(names: *const *const c_char, num_names: i32, keep_loaded: bool, unused: i32, model_pool: *mut u8, char_pool: *mut u8) -> *mut u8;
    }
    let names = (&raw const hero_model_names).wrapping_offset(2 * k as isize);
    rs_skeleton_character_load(names, lods, true, 0, hero_model_pool(k as usize), hero_char_pool(k as usize));
}

/// `return CreateProcessA(NULL, cmd, NULL, NULL, FALSE, CREATE_DEFAULT_ERROR_MODE, NULL, NULL, si, pi);`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_create_process(cmd: *mut c_char, si: *mut c_void, pi: *mut c_void) -> c_int {
    let n = core::ptr::null_mut();
    CreateProcessA(core::ptr::null(), cmd, n, n, 0, 0x0400_0000, n, core::ptr::null(), si, pi)
}

/// `void rs_main_loop_cb_matrix_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }`: the product is made beside `out`, which may be `a` or `b`.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_matrix_mul(out: *mut f32, a: *const f32, b: *const f32) {
    extern "C" { fn rs_matrix_mul(s: *const f32, m: *const f32, out: *mut f32); }
    let mut t = MaybeUninit::<[f32; 9]>::uninit();
    rs_matrix_mul(a, b, t.as_mut_ptr() as *mut f32);
    core::ptr::copy_nonoverlapping(t.as_ptr() as *const f32, out, 9);
}

/// `void rs_main_loop_cb_gr_string(int x, int y, const char *text, int font) { gr_string(x, y, text, font, gr_string_mode); }`: the mode is
/// one dword (a gr::Mode by value), read at the call.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_gr_string(x: c_int, y: c_int, text: *const c_char, font: c_int) {
    extern "C" { static mut gr_string_mode: u32; fn rs_gr2d_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32); }
    rs_gr2d_string(x, y, text, font, gr_string_mode);
}

/// `bool rs_main_loop_cb_cd_has_level_data() { return cd_has_level_data(); }` (an int)
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_cd_has_level_data() -> bool {
    extern "C" { fn rs_files_cd_has_level_data() -> c_int; }
    rs_files_cd_has_level_data() != 0
}

// the crash handler's log file and clock

/// `return CreateFileA(path, GENERIC_WRITE, 0, NULL, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_WRITE_THROUGH, NULL);`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_log_create(path: *const c_char) -> *mut c_void {
    CreateFileA(path, 0x4000_0000, 0, core::ptr::null_mut(), 4, 0x8000_0080, core::ptr::null_mut())
}

/// `SetFilePointer(h, 0, NULL, FILE_END);`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_log_seek_end(h: *mut c_void) {
    SetFilePointer(h, 0, core::ptr::null_mut(), 2);
}

/// `DWORD written; WriteFile(h, buf, n, &written, NULL);`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_log_write(h: *mut c_void, buf: *const c_char, n: u32) {
    let mut written = 0u32;
    WriteFile(h, buf as *const c_void, n, &mut written, core::ptr::null_mut());
}

/// `CloseHandle(h);`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_log_close(h: *mut c_void) {
    CloseHandle(h);
}

/// `GetSystemTimeAsFileTime((FILETIME *)ft);`
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cb_system_time(ft: *mut u64) {
    GetSystemTimeAsFileTime(ft);
}

/// `int WINAPI WinMain(HINSTANCE h, HINSTANCE p, LPSTR cmd, int show) { return rs_main_loop_WinMain(h, p, cmd, show); }`: called by the C
/// runtime's own `main` (link-build's exe) or by the cargo exe's (src/rust/game). The start-up list is rs_main_loop_WinMain's first call.
#[no_mangle]
pub unsafe extern "system" fn WinMain(h: *mut c_void, p: *mut c_void, cmd: *mut c_char, show: c_int) -> c_int {
    crate::main_loop::rs_main_loop_WinMain(h, p, cmd, show)
}
