//! The callbacks of modern/rust_host_features.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_features`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ft_conversation_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn ft_conversation_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `int ft_cur_level_index() { return cur_level_index; }`
#[no_mangle]
pub unsafe extern "C" fn ft_cur_level_index() -> i32 {
    extern "C" { static mut cur_level_index: u8; }
    ((((&raw const cur_level_index as i64)) as *const u32).read() as i64) as i32
}

/// `int ft_experimental() { return 1; }`
#[no_mangle]
pub unsafe extern "C" fn ft_experimental() -> i32 {
    1 as i32
}

/// `const char *ft_font_filename(struct Font *f) { return f->filename; }`
#[no_mangle]
pub unsafe extern "C" fn ft_font_filename(a0: *mut u8) -> *mut u8 {
    (a0 as i64) as *mut u8
}

/// `float ft_fps() { return fps; }`
#[no_mangle]
pub unsafe extern "C" fn ft_fps() -> f32 {
    extern "C" { static mut fps: u8; }
    (((&raw const fps as i64)) as *const f32).read()
}

/// `int ft_game_flags() { return game_flags; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_flags() -> i32 {
    extern "C" { static mut game_flags: u8; }
    ((((&raw const game_flags as i64)) as *const u32).read() as i64) as i32
}

/// `int ft_game_frozen() { return game_frozen ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_frozen() -> i32 {
    extern "C" { static mut game_frozen: u8; }
    ((((&raw const game_frozen as i64)) as *const u8).read() as i64) as i32
}

/// `int *ft_game_mouse_x() { return &game_mouse_x; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_mouse_x() -> *mut u8 {
    extern "C" { static mut game_mouse_x: u8; }
    (&raw const game_mouse_x as i64) as *mut u8
}

/// `int ft_gameseq_state_cur() { return gameseq_state_cur; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gameseq_state_cur() -> i32 {
    extern "C" { static mut gameseq_state_cur: u8; }
    ((((&raw const gameseq_state_cur as i64)) as *const u32).read() as i64) as i32
}

/// `int ft_gameseq_state_pending() { return gameseq_state_pending ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gameseq_state_pending() -> i32 {
    extern "C" { static mut gameseq_state_pending: u8; }
    ((((&raw const gameseq_state_pending as i64)) as *const u8).read() as i64) as i32
}

/// `float *ft_gr_aspect() { return &gr_screen.aspect; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gr_aspect() -> *mut u8 {
    extern "C" { static mut gr_screen: u8; }
    ((&raw const gr_screen as i64) + 0x18) as *mut u8
}

/// `int ft_gr_mode() { return gr_screen.mode; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gr_mode() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    ((((&raw const gr_screen as i64) + 0xc) as *const u32).read() as i64) as i32
}

/// `int ft_interface_cur_screen() { return interface_cur_screen; }`
#[no_mangle]
pub unsafe extern "C" fn ft_interface_cur_screen() -> i32 {
    extern "C" { static mut interface_cur_screen: u8; }
    ((((&raw const interface_cur_screen as i64)) as *const u32).read() as i64) as i32
}

/// `float *ft_interface_view_fov() { return &interface_view_fov; }`
#[no_mangle]
pub unsafe extern "C" fn ft_interface_view_fov() -> *mut u8 {
    extern "C" { static mut interface_view_fov: u8; }
    (&raw const interface_view_fov as i64) as *mut u8
}

/// `const char *ft_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn ft_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `float ft_level_time() { return level_time; }`
#[no_mangle]
pub unsafe extern "C" fn ft_level_time() -> f32 {
    extern "C" { static mut level_time: u8; }
    (((&raw const level_time as i64)) as *const f32).read()
}

/// `int ft_levelrender_list_cap() { return levelrender_list_cap; }`
#[no_mangle]
pub unsafe extern "C" fn ft_levelrender_list_cap() -> i32 {
    extern "C" { static mut levelrender_list_cap: u8; }
    ((((&raw const levelrender_list_cap as i64)) as *const u32).read() as i64) as i32
}

/// `float ft_max_reported_frametime() { return max_reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ft_max_reported_frametime() -> f32 {
    extern "C" { static mut max_reported_frametime: u8; }
    (((&raw const max_reported_frametime as i64)) as *const f32).read()
}

/// `float *ft_min_reported_frametime() { return &min_reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ft_min_reported_frametime() -> *mut u8 {
    extern "C" { static mut min_reported_frametime: u8; }
    (&raw const min_reported_frametime as i64) as *mut u8
}

/// `int *ft_party_gold() { return &party_gold; }`
#[no_mangle]
pub unsafe extern "C" fn ft_party_gold() -> *mut u8 {
    extern "C" { static mut party_gold: u8; }
    (&raw const party_gold as i64) as *mut u8
}

/// `int ft_realtime_ticker() { return Timestamp_realtime_ticker; }`
#[no_mangle]
pub unsafe extern "C" fn ft_realtime_ticker() -> i32 {
    extern "C" { static mut Timestamp_realtime_ticker: u8; }
    ((((&raw const Timestamp_realtime_ticker as i64)) as *const u32).read() as i64) as i32
}

/// `float ft_reported_frametime() { return reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ft_reported_frametime() -> f32 {
    extern "C" { static mut reported_frametime: u8; }
    (((&raw const reported_frametime as i64)) as *const f32).read()
}

/// `int ft_resolution_height() { return resolution_table[resolution_index][1]; }`
#[no_mangle]
pub unsafe extern "C" fn ft_resolution_height() -> i32 {
    extern "C" { static mut resolution_index: u8; static mut resolution_table: u8; }
    ((((&raw const resolution_table as i64) + ((((&raw const resolution_index as i64)) as *const i32).read() as i64) * 8 + 0x4) as *const u32).read() as i64) as i32
}

/// `int ft_ui_input_locked() { return ui_input_locked ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_ui_input_locked() -> i32 {
    extern "C" { static mut ui_input_locked: u8; }
    ((((&raw const ui_input_locked as i64)) as *const u8).read() as i64) as i32
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----
//
// The rest of modern/rust_features.cpp. The File objects are 0x118 bytes (FileStore); the constants and the offsets are the C++ object's.

use crate::features::sys::{FtCpp, EaxListenerProps, FT_CPP_COUNT, K_END, K_END_MARK};
use core::ffi::{c_char, c_int, c_void, VaList};

/// `const FtCpp ft_cpp = {...}` without the C++ reference: the count, then every entry NULL.
#[no_mangle]
pub static ft_cpp: FtCpp = {
    let mut t: FtCpp = unsafe { core::mem::zeroed() };
    t.count = FT_CPP_COUNT;
    t
};

/// `[Debug] RustHost`: `return 1;` when the C++ is retired.
#[no_mangle]
pub unsafe extern "C" fn ft_host() -> c_int {
    1
}

/// `const long long ft_consts[]`: GF_SINGLE_PLAYER, GF_MULTIPLAYER, GF_CUTSCENE, GF_CONVERSATION, GF_NO_INPUT, GF_PARTY_DEAD,
/// GF_ESCAPE_CUTSCENE, GF_NO_RENDER, GF_NO_CLEAR, GF_NO_FLIP, GF_SCREENSHOT, MAX_BITMAPS, GR_OPENGL, GR_DIRECT3D, GR_GLIDE, MAX_TIME,
/// sizeof(EAXLISTENERPROPERTIES), GR_CENTER_X, the end mark.
#[no_mangle]
pub static ft_consts: [i64; K_END + 1] = [
    0x1, 0x2, 0x20, 0x100, 0x10000, 0x40000, 0x10, 0x400, 0x4000, 0x8000, 0x40, 2800, 0x68, 0x66, 0x67, 0x3ff1_a100,
    core::mem::size_of::<EaxListenerProps>() as i64, 0x8000, K_END_MARK,
];

// ---- game values ----

/// `void ft_set_camera_zoom_max(float v) { camera_zoom_max = v; }`
#[no_mangle]
pub unsafe extern "C" fn ft_set_camera_zoom_max(v: f32) {
    extern "C" { static mut camera_zoom_max: f32; }
    camera_zoom_max = v;
}

/// `void ft_skip_intro_movies() { play_intro_movies = false; }`
#[no_mangle]
pub unsafe extern "C" fn ft_skip_intro_movies() {
    extern "C" { static mut play_intro_movies: u8; }
    play_intro_movies = 0;
}

/// `void ft_set_print_screen_targa() { Print_screen_as_targa = true; }`
#[no_mangle]
pub unsafe extern "C" fn ft_set_print_screen_targa() {
    extern "C" { static mut Print_screen_as_targa: u8; }
    Print_screen_as_targa = 1;
}

/// `File` (vsdk/vfile/file.h): 0x118 bytes, constructed and destroyed by the calls below.
#[repr(C, align(16))]
struct FileStore([u8; 0x120]);
extern "C" {
    fn rs_file_objects_File_ctor(f: *mut FileStore);
    fn rs_file_objects_File_dtor(f: *mut FileStore);
    fn rs_vfile_File_open(f: *mut FileStore, name: *const c_char, mode: c_int, path_id: c_int) -> c_int;
    fn rs_vfile_File_read(f: *mut FileStore, buf: *mut c_void, len: c_int, min_ver: c_int, unused: c_int) -> c_int;
    fn rs_vfile_File_close(f: *mut FileStore) -> c_int;
    fn rs_vfile_File_find(f: *mut FileStore, name: *const c_char, path_id: c_int) -> bool;
}

/// `File f; if (f.open(name, 1, path_internal_copy) < 0) return 0; *n = f.read(text, max, 0, 0); f.close(); return 1;`
#[no_mangle]
pub unsafe extern "C" fn ft_reverb_read(name: *const c_char, text: *mut c_char, max: c_int, n: *mut c_int) -> c_int {
    extern "C" { static path_internal_copy: c_int; }
    let mut store = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = store.as_mut_ptr();
    rs_file_objects_File_ctor(f);
    let mut r = 0;
    if rs_vfile_File_open(f, name, 1, path_internal_copy) >= 0 {
        *n = rs_vfile_File_read(f, text as *mut c_void, max, 0, 0);
        rs_vfile_File_close(f);
        r = 1;
    }
    rs_file_objects_File_dtor(f);
    r
}

/// `int ft_snd_is_eax_enabled() { return snd_is_eax_enabled() ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_snd_is_eax_enabled() -> c_int {
    extern "C" { #[link_name = "_Z18snd_is_eax_enabledv"] fn snd_is_eax_enabled() -> bool; }
    snd_is_eax_enabled() as c_int
}

/// `int ft_key_parse(const char *name) { return KeyParse(name); }`: summonerfix/keynames.h, ported in host_keys/keynames.rs.
#[no_mangle]
pub unsafe extern "C" fn ft_key_parse(name: *const c_char) -> c_int {
    crate::host_keys::keynames::key_parse(name as *const u8)
}

/// `if (!cur_character) return NULL; Player *p = player_from_handle(cur_character->handle); return p ? &p->skill_points : NULL;`
#[no_mangle]
pub unsafe extern "C" fn ft_cur_player_skill_points() -> *mut c_int {
    extern "C" { static cur_character: *const u8; fn rs_player_from_handle(handle: c_int) -> *mut u8; }
    if cur_character.is_null() {
        return core::ptr::null_mut();
    }
    let p = rs_player_from_handle(*(cur_character.add(0x90) as *const c_int));
    if p.is_null() { core::ptr::null_mut() } else { p.add(0x194) as *mut c_int }
}

/// `int ft_has_cur_character() { return cur_character ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_has_cur_character() -> c_int {
    extern "C" { static cur_character: *const u8; }
    !cur_character.is_null() as c_int
}

/// `if (!packfile_fopen(e)) return -1; int got = packfile_fread(hdr, 1, n, e, 0); packfile_fclose(e); return got;`
#[no_mangle]
pub unsafe extern "C" fn ft_packfile_read_header(entry: *mut c_void, hdr: *mut u8, n: c_int) -> c_int {
    extern "C" {
        fn rs_files_packfile_fopen(e: *mut c_void) -> c_int;
        fn rs_files_packfile_fread(buf: *mut c_void, size: c_int, cnt: c_int, e: *mut c_void, unused: c_int) -> c_int;
        fn rs_files_packfile_fclose(e: *mut c_void);
    }
    if rs_files_packfile_fopen(entry) == 0 {
        return -1;
    }
    let got = rs_files_packfile_fread(hdr as *mut c_void, 1, n, entry, 0);
    rs_files_packfile_fclose(entry);
    got
}

/// `*w = bm_bitmaps[index].width; *h = bm_bitmaps[index].height;` (unsigned shorts; 0x68 bytes an entry)
#[no_mangle]
pub unsafe extern "C" fn ft_bm_real_size(index: c_int, w: *mut c_int, h: *mut c_int) {
    extern "C" { static bm_bitmaps: u8; }
    let e = (&raw const bm_bitmaps).wrapping_offset(index as isize * 0x68);
    *w = *(e.wrapping_add(0xc) as *const u16) as c_int;
    *h = *(e.wrapping_add(0xe) as *const u16) as c_int;
}

/// `File file; return file.find(name, PATH_ANY) ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ft_file_find_any(name: *const c_char) -> c_int {
    let mut store = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = store.as_mut_ptr();
    rs_file_objects_File_ctor(f);
    let r = rs_vfile_File_find(f, name, 0x98967f);
    rs_file_objects_File_dtor(f);
    r as c_int
}

/// `*w = f->bm_width; *h = f->bm_height;`
#[no_mangle]
pub unsafe extern "C" fn ft_font_atlas(f: *mut u8, w: *mut c_int, h: *mut c_int) {
    *w = *(f.add(0x6c) as *const c_int);
    *h = *(f.add(0x70) as *const c_int);
}

/// `void ft_font_set_bm(struct Font *f, int bm) { f->bm_handle = bm; }`
#[no_mangle]
pub unsafe extern "C" fn ft_font_set_bm(f: *mut u8, bm: c_int) {
    *(f.add(0x68) as *mut c_int) = bm;
}

/// `void ft_game_flags_or(int bits) { game_flags |= bits; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_flags_or(bits: c_int) {
    extern "C" { static mut game_flags: c_int; }
    game_flags |= bits;
}

/// `return savegame_state.pending_load_length() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ft_savegame_pending_load() -> c_int {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_pending_load_length(s: *mut u8) -> c_int; }
    (rs_ls_core_pending_load_length(&raw mut savegame_state) != 0) as c_int
}

/// `return (ui_using_list_item || ui_using_equipped_item) ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ft_ui_using_item() -> c_int {
    extern "C" { static ui_using_list_item: u8; static ui_using_equipped_item: u8; }
    (ui_using_list_item != 0 || ui_using_equipped_item != 0) as c_int
}

/// `return savegame_state.write(filename, 0, description) ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ft_savegame_write(filename: *const c_char, description: *const c_char) -> c_int {
    extern "C" {
        static mut savegame_state: u8;
        fn rs_console_saves_savegame_write(sg: *mut u8, filename: *const c_char, unk: c_int, description: *const c_char) -> c_int;
    }
    (rs_console_saves_savegame_write(&raw mut savegame_state, filename, 0, description) != 0) as c_int
}

/// `return (!hud_message_timer.valid() || hud_message_timer.elapsed()) ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ft_hud_message_free() -> c_int {
    extern "C" {
        static hud_message_timer: c_int;
        fn rs_mem_time_gt_valid(t: *const c_int) -> bool;
        fn rs_mem_time_gt_elapsed(t: *const c_int) -> bool;
    }
    (!rs_mem_time_gt_valid(&raw const hud_message_timer) || rs_mem_time_gt_elapsed(&raw const hud_message_timer)) as c_int
}

/// `file_find_files(&list, path_savegame, "*.sav", 4, 0); for (node = list.next; node != &list; node = node->next) { count++;
/// each(ctx, node->name, (long long)node->time); } while (list.next != &list) { node = list.next; list.next = node->next; delete node; }`
#[no_mangle]
pub unsafe extern "C" fn ft_find_saves(each: unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, time: i64), ctx: *mut c_void) -> c_int {
    /// file_find_node (vsdk/vfile/file.h), 0x48 bytes; the list head is its first two pointers.
    #[repr(C)]
    struct Node {
        next: *mut Node,
        prev: *mut Node,
        name: [c_char; 0x28],
        attributes: c_int,
        time: i64,
    }
    const _: () = assert!(core::mem::size_of::<Node>() == 0x48 && core::mem::offset_of!(Node, time) == 0x40);
    extern "C" {
        static path_savegame: c_int;
        fn rs_vfile_file_find_files(list: *mut Node, path_id: c_int, pattern: *const c_char, flags: c_int, cb: *const c_void);
        fn rs_allocators_delete(p: *mut c_void);
    }
    let mut store = core::mem::MaybeUninit::<Node>::uninit();
    let list = store.as_mut_ptr();
    let mut count = 0;
    rs_vfile_file_find_files(list, path_savegame, c"*.sav".as_ptr(), 4, core::ptr::null());
    let mut node = (*list).next;
    while node != list {
        count += 1;
        each(ctx, (&raw const (*node).name) as *const c_char, (*node).time);
        node = (*node).next;
    }
    while (*list).next != list {
        node = (*list).next;
        (*list).next = (*node).next;
        rs_allocators_delete(node as *mut c_void);
    }
    count
}

/// `*sorted = levelrender_sort_count; *opaque = levelrender_opaque_count; *attach = levelrender_attach_count;`
#[no_mangle]
pub unsafe extern "C" fn ft_levelrender_counts(sorted: *mut c_int, opaque: *mut c_int, attach: *mut c_int) {
    extern "C" { static levelrender_sort_count: c_int; static levelrender_opaque_count: c_int; static levelrender_attach_count: c_int; }
    *sorted = levelrender_sort_count;
    *opaque = levelrender_opaque_count;
    *attach = levelrender_attach_count;
}

// ---- exp_hooks.cpp's lists (experimental/exp_module_hooks.h) ----

/// exp_module_frames: in the C++ glue each module's report, which the retired build does not have. What is left is the planted faults of the
/// acceptance runs, read once at the first frame as the glue did ([Debug] Rust<Module>Fault; 0 or absent in every normal run). The modules
/// with a key of another form (bitmaps, gl_backend, mp_shared, char_harm, char_records, game_sound) are not in the table.
#[no_mangle]
pub unsafe extern "C" fn ft_module_frames() {
    extern "C" {
        static mut rs_automap_fault: c_int;
        static mut rs_char_motion_fault: c_int;
        static mut rs_console_saves_fault: c_int;
        static mut rs_editor_files_fault: c_int;
        static mut rs_editor_windows_fault: c_int;
        static mut rs_editor_world_fault: c_int;
        static mut rs_listbox_fault: c_int;
        static mut rs_options_fault: c_int;
        static mut rs_path_assets_fault: c_int;
        static mut rs_saveload_fault: c_int;
        static mut rs_side_screens_fault: c_int;
        static mut rs_status_fault: c_int;
        static mut rs_ui_widgets_fault: c_int;
        static mut rs_ui_window_fault: c_int;
    }
    static mut DONE: bool = false;
    if DONE {
        return;
    }
    DONE = true;
    let faults: [(&core::ffi::CStr, &core::ffi::CStr, *mut c_int); 14] = [
        (c"RustAutomapFault", c"automap", &raw mut rs_automap_fault),
        (c"RustCharMotionFault", c"char_motion", &raw mut rs_char_motion_fault),
        (c"RustConsoleSavesFault", c"console_saves", &raw mut rs_console_saves_fault),
        (c"RustEditorFilesFault", c"editor_files", &raw mut rs_editor_files_fault),
        (c"RustEditorWindowsFault", c"editor_windows", &raw mut rs_editor_windows_fault),
        (c"RustEditorWorldFault", c"editor_world", &raw mut rs_editor_world_fault),
        (c"RustListboxFault", c"listbox", &raw mut rs_listbox_fault),
        (c"RustOptionsFault", c"options", &raw mut rs_options_fault),
        (c"RustPathAssetsFault", c"path_assets", &raw mut rs_path_assets_fault),
        (c"RustSaveloadFault", c"saveload", &raw mut rs_saveload_fault),
        (c"RustSideScreensFault", c"side_screens", &raw mut rs_side_screens_fault),
        (c"RustStatusFault", c"status", &raw mut rs_status_fault),
        (c"RustUiWidgetsFault", c"ui_widgets", &raw mut rs_ui_widgets_fault),
        (c"RustUiWindowFault", c"ui_window", &raw mut rs_ui_window_fault),
    ];
    for (key, module, p) in faults {
        let v = crate::features::config::exp_ini_int(c"Debug".as_ptr(), key.as_ptr(), 0);
        if v != 0 {
            *p = v;
            crate::features::sys::exp_log!(c"rust %s: PLANTED FAULT %d ([Debug] %s): a test run, not a game".as_ptr(), module.as_ptr(), v, key.as_ptr());
        }
    }
}

/// exp_module_level_loaded: the modules' level hooks, all of them reports or check state.
#[no_mangle]
pub unsafe extern "C" fn ft_module_level_loaded(_ok: c_int) {}

/// exp_instrument_frames: the instruments' frame hooks, in the header's order.
#[no_mangle]
pub unsafe extern "C" fn ft_instrument_frames() {
    extern "C" {
        #[link_name = "_Z25modern_screen_trace_framev"] fn modern_screen_trace_frame();
        #[link_name = "_Z23modern_file_trace_framev"] fn modern_file_trace_frame();
        #[link_name = "_Z26modern_globals_image_framev"] fn modern_globals_image_frame();
        #[link_name = "_Z24modern_table_image_framev"] fn modern_table_image_frame();
        #[link_name = "_Z21modern_gr_trace_framev"] fn modern_gr_trace_frame();
        #[link_name = "_Z24modern_sound_trace_framev"] fn modern_sound_trace_frame();
    }
    modern_screen_trace_frame();
    modern_file_trace_frame();
    modern_globals_image_frame();
    modern_table_image_frame();
    modern_gr_trace_frame();
    modern_sound_trace_frame();
}

/// `modern_table_image_level(ok);`
#[no_mangle]
pub unsafe extern "C" fn ft_instrument_level_loaded(ok: c_int) {
    extern "C" { #[link_name = "_Z24modern_table_image_levelb"] fn modern_table_image_level(ok: bool); }
    modern_table_image_level(ok != 0)
}

/// `void exp_log(const char *fmt, ...)`: `if (rs_ft_log_enabled()) { char line[1024]; _vsnprintf(line, sizeof line - 1, fmt, ap);
/// line[sizeof line - 1] = 0; rs_ft_log_line(line); }`
#[export_name = "_Z7exp_logPKcz"]
pub unsafe extern "C" fn exp_log(fmt: *const c_char, args: ...) {
    extern "C" {
        fn rs_ft_log_enabled() -> c_int;
        fn rs_ft_log_line(line: *const c_char);
        fn _vsnprintf(out: *mut c_char, n: usize, fmt: *const c_char, ap: VaList) -> c_int;
    }
    if rs_ft_log_enabled() != 0 {
        let mut line = [0 as c_char; 1024];
        _vsnprintf(line.as_mut_ptr(), 1023, fmt, args);
        line[1023] = 0;
        rs_ft_log_line(line.as_ptr());
    }
}
