//! Round 15 (2026-12-23): the module mp_shared, what the multiplayer units do in a single-player game
//! (src/rust/notes/mp_shared.md). Not original code; ported from the C++ reference bodies (src/decomp/game):
//! - the start-up bitmap loaders of the six multiplayer screens (new_charselect, new_gamecreate, new_gamelist,
//!   new_levelselect, new_pxochat, new_itemtrade): every start, whether or not the player ever opens Multiplayer. They take
//!   bitmap handles, so the order and the number of the loads must stay;
//! - chat_reset (new_multichat), pxo_read_config (multisave: multi.cfg);
//! - the console commands load_mlayout and save_mlayout with the monster layout files (unnamed_mlayout_0x43f9d0),
//!   all_multi_levels (unnamed_mpmenus_0x43eb00) and Multi_path_type (multiendgame).
//!
//! The data stays under its C++ names: the multiplayer units' own in --rust and --rust-check, the module mp_stub's with
//! `--retire mp_stub`. Sizes: `(int)(w * scale + 0.5f)` is evaluated in double (-ffp-eval-method=double), then cvttsd2si.
//! process_command can leave by the console's longjmp: no frame here owns anything to drop.
use crate::glue::cvtt;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut};

pub const C_CHARSELECT_BITMAPS: usize = 0;
pub const C_GAMECREATE_BITMAPS: usize = 1;
pub const C_GAMELIST_BITMAPS: usize = 2;
pub const C_LEVELSELECT_BITMAPS: usize = 3;
pub const C_PXOCHAT_BITMAPS: usize = 4;
pub const C_ITEMTRADE_BITMAPS: usize = 5;
pub const C_CHAT_RESET: usize = 6;
pub const C_PXO_READ_CONFIG: usize = 7;
pub const C_LAYOUT_SAVE: usize = 8;
pub const C_LAYOUT_LOAD: usize = 9;
pub const C_CMD_LOAD_MLAYOUT: usize = 10;
pub const C_CMD_SAVE_MLAYOUT: usize = 11;
pub const C_CMD_ALL_MULTI_LEVELS: usize = 12;
pub const C_CMD_MULTI_PATH_TYPE: usize = 13;
pub const C_COUNT: usize = 14;
rs_counters!(rs_mp_shared_counters, MpSharedCounters, C_COUNT);

/// The planted faults of the acceptance (the glue reads [Debug] RustMpSharedFault at the first call; 0 in every game):
/// 1 the game list's scroll bar bitmap is not loaded; 2 multi.cfg is not opened; 3 save_mlayout leaves out type 9.
#[no_mangle]
pub static mut rs_mp_shared_fault: c_int = 0;

// The records' types, in a file of their own: the difftest also builds mp_stub's data over them.
#[path = "mp_shared/types.rs"]
mod types;
pub use types::*;

/// File and TextFile (devices.md, device 1).
#[repr(C, align(8))]
struct FileStore([u8; 0x118]);
#[repr(C, align(8))]
struct TextFileStore([u8; 0x58]);

/// `(int)(size * scale + 0.5f)`.
#[inline(always)]
fn scaled_round(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}
/// `(int)(size * scale)`: the scroll bar tiles are not rounded.
#[inline(always)]
fn scaled(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64)
}

type P = *mut c_void;

extern "C" {
    // The multiplayer units' data (mp_stub's with --retire mp_stub).
    static mut mp_charselect_button_defs: [ButtonDef; CHARSELECT_NUM_BUTTONS];
    static mut mp_charselect_buttons: [ButtonState; CHARSELECT_NUM_BUTTONS];
    static mut mp_charselect_scrollbar_names: [*const c_char; 2];
    static mut mp_charselect_scrollbar_bm: i32;
    static mut mp_charselect_scrollbar_bm_w: i32;
    static mut mp_charselect_scrollbar_bm_h: i32;
    static mut gamecreate_button_defs: [ButtonDef; GAMECREATE_NUM_BUTTONS];
    static mut gamecreate_buttons: [ButtonState; GAMECREATE_NUM_BUTTONS];
    static mut gamelist_button_defs: [ButtonDef; GAMELIST_NUM_BUTTONS];
    static mut gamelist_buttons: [ButtonState; GAMELIST_NUM_BUTTONS];
    static mut gamelist_scrollbar_names: [*const c_char; 2];
    static mut gamelist_scrollbar_bm: i32;
    static mut gamelist_scrollbar_bm_w: i32;
    static mut gamelist_scrollbar_bm_h: i32;
    static mut mp_levelselect_button_defs: [ButtonDef; LEVELSELECT_NUM_BUTTONS];
    static mut mp_levelselect_buttons: [ButtonState; LEVELSELECT_NUM_BUTTONS];
    static mut mp_levelselect_scrollbar_names: [*const c_char; 2];
    static mut mp_levelselect_scrollbar_bm: i32;
    static mut mp_levelselect_thumb_w: i32;
    static mut mp_levelselect_thumb_h: i32;
    static mut pxochat_button_defs: [ButtonDef; PXOCHAT_NUM_BUTTONS];
    static mut pxochat_buttons: [ButtonState; PXOCHAT_NUM_BUTTONS];
    static mut pxochat_scrollbar_names: [*const c_char; 2];
    static mut pxochat_scrollbar_bm: i32;
    static mut pxochat_thumb_bm_w: i32;
    static mut pxochat_thumb_bm_h: i32;
    static mut pxochat_motd: [u8; 1024];
    static mut itemtrade_button_defs: [ButtonDef; ITEMTRADE_NUM_BUTTONS];
    static mut itemtrade_buttons: [ButtonState; ITEMTRADE_NUM_BUTTONS];
    static mut itemtrade_scrollbar_names: [*const c_char; 2];
    static mut itemtrade_scrollbar_bm: i32;
    static mut itemtrade_scrollbar_bm_w: i32;
    static mut itemtrade_scrollbar_bm_h: i32;
    static mut chat_num_lines: i32;
    static mut chat_input_mode: i32;
    static mut pxo_cfg: PxoConfig;
    static mut All_multi_levels: bool;
    static mut multi_path_type: i32;

    // Other units' data.
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static path_internal_copy: i32;
    static game_flags: u32;
    static mut string_buffer: [u8; 1];
    static next_arg: [u8; 256];
    static arg_type: u32;
    static command_argument_int: i32;
    static calling_a_command_function: i32;
    static mut doing_help_for_comand: i32;
    static mut checking_status_for_command: i32;

    fn file_objects_File_ctor(p: *mut FileStore);
    fn file_objects_File_dtor(p: *mut FileStore);
    fn file_objects_TextFile_ctor(p: *mut TextFileStore);
    fn file_objects_TextFile_dtor(p: *mut TextFileStore);
    fn file_objects_TextFile_Open(p: *mut TextFileStore, name: *const c_char, path_id: c_int) -> c_int;

    // The glue's shims (modern/rust_mp_shared.cpp).
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_ui_core_ui_get_scale")] fn mp_shared_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_bitmaps_load")] fn mp_shared_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_bitmaps_get_dimensions")] fn mp_shared_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    fn mp_shared_cb_progress_update(a: i32);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_automap_pxo_login_reset")] fn mp_shared_cb_pxo_login_reset();
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_console_saves_process_command")] fn mp_shared_cb_process_command(arg_types: i32);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_engine_misc_print_to_console")] fn mp_shared_cb_print_to_console(text: *const c_char, flags: i32);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_level_load_game_pause")] fn mp_shared_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_file_change_ext")] fn mp_shared_cb_file_change_ext(out: *mut c_char, name: *const c_char, ext: *const c_char);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_mp_shared_monster_layout_load")] fn mp_shared_cb_monster_layout_load(filename: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_mp_shared_monster_layout_save")] fn mp_shared_cb_monster_layout_save(filename: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_parse_strings_Accept")] fn mp_shared_cb_tf_accept(tf: *mut TextFileStore, s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_parse_strings_ParseString")] fn mp_shared_cb_tf_parse_string(tf: *mut TextFileStore, buf: *mut c_char, size: i32, open: c_char, close: c_char) -> i32;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_parse_strings_Close")] fn mp_shared_cb_tf_close(tf: *mut TextFileStore);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_open")] fn mp_shared_cb_f_open(f: *mut FileStore, name: *const c_char, mode: i32, path_id: i32) -> i32;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_close")] fn mp_shared_cb_f_close(f: *mut FileStore) -> i32;
    fn mp_shared_cb_f_read_int(f: *mut FileStore) -> i32;
    fn mp_shared_cb_f_read_string_buf(f: *mut FileStore, buf: *mut c_char, max: i32);
    fn mp_shared_cb_f_read_vector(f: *mut FileStore, v: *mut [f32; 3]);
    fn mp_shared_cb_f_read_matrix(f: *mut FileStore, m: *mut [f32; 9]);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_set_version")] fn mp_shared_cb_f_set_version(f: *mut FileStore, v: i32);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_check_version")] fn mp_shared_cb_f_check_version(f: *mut FileStore, v: i32) -> bool;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_write_int")] fn mp_shared_cb_f_write_int(f: *mut FileStore, v: i32);
    fn mp_shared_cb_f_write_string(f: *mut FileStore, s: *const c_char);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_write_vector")] fn mp_shared_cb_f_write_vector(f: *mut FileStore, v: *const [f32; 3]);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_vfile_File_write_matrix")] fn mp_shared_cb_f_write_matrix(f: *mut FileStore, m: *const [f32; 9]);
    fn mp_shared_cb_living_head() -> P;
    fn mp_shared_cb_living_next(c: P) -> P;
    fn mp_shared_cb_char_type(c: P) -> i32;
    fn mp_shared_cb_char_file_name(c: P) -> *const c_char;
    fn mp_shared_cb_char_pos(c: P) -> *mut [f32; 3];
    fn mp_shared_cb_char_orient(c: P) -> *mut [f32; 9];
    fn mp_shared_cb_char_ai_reset(c: P);
    fn mp_shared_cb_char_delete(c: P);
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_characterinfo_charinfo_find_by_name")] fn mp_shared_cb_charinfo_find_by_name(name: *const c_char) -> i32;
    fn mp_shared_cb_living_entity_create(ty: i32, info: i32, pos: *const [f32; 3], orient: *const [f32; 9]) -> P;
    fn mp_shared_cb_level_filename() -> *const c_char;
    fn mp_shared_cb_is_host() -> bool;
    #[cfg_attr(feature = "retired_mp_stub", link_name = "rs_goals_doors_mp_broadcast_packet_3e")] fn mp_shared_cb_mp_broadcast_packet_3e();
    fn mp_shared_cb_mp_send_new_lep(c: P);
}

// ---- C strings (raw bytes, no bounds beyond the C's own) -----------------------------------------------------------------
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
/// strcpy; returns the end (the terminator's place), so a strcat is a second call from there.
unsafe fn c_copy(out: *mut c_char, s: *const c_char) -> *mut c_char {
    let mut i = 0;
    loop {
        let c = *s.add(i);
        *out.add(i) = c;
        if c == 0 {
            return out.add(i);
        }
        i += 1;
    }
}
unsafe fn c_same(a: *const c_char, b: *const c_char) -> bool {
    let mut i = 0;
    loop {
        if *a.add(i) != *b.add(i) {
            return false;
        }
        if *a.add(i) == 0 {
            return true;
        }
        i += 1;
    }
}
/// _stricmp(a, b) == 0 in the "C" locale.
unsafe fn c_same_nocase(a: *const c_char, b: *const c_char) -> bool {
    let mut i = 0;
    loop {
        let (x, y) = (*a.add(i) as u8, *b.add(i) as u8);
        if x.to_ascii_lowercase() != y.to_ascii_lowercase() {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}
unsafe fn pr(s: &core::ffi::CStr) {
    mp_shared_cb_print_to_console(s.as_ptr(), 0);
}
#[inline(always)]
unsafe fn sb() -> *mut c_char {
    addr_of_mut!(string_buffer) as *mut c_char
}

// ---- The start-up bitmaps --------------------------------------------------------------------------------------------------

/// The record cleared as every loader does it first.
const CLEARED: ButtonState = ButtonState { flags: 0, bitmap: -1, x: 0, y: 0, w: 0, h: 0 };

/// bm_load of the record's name with the resolution's suffix.
unsafe fn load_named(name: *const c_char) -> i32 {
    let mut filename = [0 as c_char; 128];
    let f = filename.as_mut_ptr();
    let end = c_copy(f, name);
    c_copy(end, *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize));
    mp_shared_cb_bm_load(f, path_interface, -1)
}
unsafe fn def_pos(d: *const ButtonDef) -> [i32; 2] {
    *(addr_of!((*d).pos) as *const [i32; 2]).offset(resolution_index as isize)
}
unsafe fn measure(b: *mut ButtonState, scale: f32) {
    mp_shared_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
    (*b).w = scaled_round((*b).w, scale);
    (*b).h = scaled_round((*b).h, scale);
}
/// The records of the character, game creation, game list and level select screens: a nameless record stays cleared; `drawn`
/// are the entries that are always drawn (flag 1).
unsafe fn load_buttons(states: *mut ButtonState, defs: *const ButtonDef, n: usize, scale: f32, drawn: &[usize]) {
    for i in 0..n {
        let b = states.add(i);
        let d = defs.add(i);
        *b = CLEARED;
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            (*b).bitmap = load_named(name);
            let p = def_pos(d);
            (*b).x = p[0];
            (*b).y = p[1];
            measure(b, scale);
            if drawn.contains(&i) {
                (*b).flags |= 1;
            }
        }
    }
}
/// The scroll bar's tile: loaded by its full name, its size scaled without rounding.
unsafe fn load_scrollbar(names: *const [*const c_char; 2], bm: *mut i32, w: *mut i32, h: *mut i32, scale: f32) {
    *bm = mp_shared_cb_bm_load(*(names as *const *const c_char).offset(ui_hires as isize), path_interface, -1);
    mp_shared_cb_bm_get_dimensions(*bm, w, h);
    *w = scaled(*w, scale);
    *h = scaled(*h, scale);
}

/// 0x4063f0 mp_charcreate_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_mp_charcreate_load_bitmaps() {
    count(C_CHARSELECT_BITMAPS);
    let scale = mp_shared_cb_ui_get_scale();
    load_buttons(addr_of_mut!(mp_charselect_buttons) as _, addr_of!(mp_charselect_button_defs) as _, CHARSELECT_NUM_BUTTONS, scale, &[0, 19]);
    load_scrollbar(addr_of!(mp_charselect_scrollbar_names), addr_of_mut!(mp_charselect_scrollbar_bm),
                   addr_of_mut!(mp_charselect_scrollbar_bm_w), addr_of_mut!(mp_charselect_scrollbar_bm_h), scale);
}

/// 0x4099d0 gamecreate_load_bitmaps (no scroll bar).
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_gamecreate_load_bitmaps() {
    count(C_GAMECREATE_BITMAPS);
    let scale = mp_shared_cb_ui_get_scale();
    load_buttons(addr_of_mut!(gamecreate_buttons) as _, addr_of!(gamecreate_button_defs) as _, GAMECREATE_NUM_BUTTONS, scale, &[0]);
}

/// 0x40a6a0 gamelist_load_bitmaps: a progress_update between the records and the tile.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_gamelist_load_bitmaps() {
    count(C_GAMELIST_BITMAPS);
    let scale = mp_shared_cb_ui_get_scale();
    load_buttons(addr_of_mut!(gamelist_buttons) as _, addr_of!(gamelist_button_defs) as _, GAMELIST_NUM_BUTTONS, scale, &[0, 13]);
    mp_shared_cb_progress_update(0);
    if rs_mp_shared_fault == 1 {
        return;
    }
    load_scrollbar(addr_of!(gamelist_scrollbar_names), addr_of_mut!(gamelist_scrollbar_bm), addr_of_mut!(gamelist_scrollbar_bm_w),
                   addr_of_mut!(gamelist_scrollbar_bm_h), scale);
}

/// 0x41bee0 mp_levelselect_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_mp_levelselect_load_bitmaps() {
    count(C_LEVELSELECT_BITMAPS);
    let scale = mp_shared_cb_ui_get_scale();
    load_buttons(addr_of_mut!(mp_levelselect_buttons) as _, addr_of!(mp_levelselect_button_defs) as _, LEVELSELECT_NUM_BUTTONS, scale, &[0]);
    load_scrollbar(addr_of!(mp_levelselect_scrollbar_names), addr_of_mut!(mp_levelselect_scrollbar_bm),
                   addr_of_mut!(mp_levelselect_thumb_w), addr_of_mut!(mp_levelselect_thumb_h), scale);
}

/// 0x422dd0 pxochat_load_bitmaps: the close button (23, 24) exists only at 1024 (else flag 4 and nothing more); the banner
/// (25) gets its place here, its bitmap when it arrives; then the message of the day and the login state are cleared.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_pxochat_load_bitmaps() {
    count(C_PXOCHAT_BITMAPS);
    let scale = mp_shared_cb_ui_get_scale();
    for i in 0..PXOCHAT_NUM_BUTTONS {
        let b = (addr_of_mut!(pxochat_buttons) as *mut ButtonState).add(i);
        let d = (addr_of!(pxochat_button_defs) as *const ButtonDef).add(i);
        *b = CLEARED;
        if (i == 23 || i == 24) && resolution_index != 2 {
            (*b).flags = 4;
            continue;
        }
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 || i == 25 {
            let p = def_pos(d);
            (*b).x = p[0];
            (*b).y = p[1];
            if i != 25 {
                (*b).bitmap = load_named(name);
                measure(b, scale);
            }
            if i == 0 || i == 25 || i == 27 {
                (*b).flags |= 1;
            }
        }
    }
    load_scrollbar(addr_of!(pxochat_scrollbar_names), addr_of_mut!(pxochat_scrollbar_bm), addr_of_mut!(pxochat_thumb_bm_w),
                   addr_of_mut!(pxochat_thumb_bm_h), scale);
    *(addr_of_mut!(pxochat_motd) as *mut u8) = 0; // pxochat_clear_motd
    mp_shared_cb_pxo_login_reset();
}

/// 0x4191b0 itemtrade_load_bitmaps (every level load): the place is set for every record, the size only when the bitmap
/// loaded; a progress_update per record and one before the tile.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_itemtrade_load_bitmaps() {
    count(C_ITEMTRADE_BITMAPS);
    let scale = mp_shared_cb_ui_get_scale();
    for i in 0..ITEMTRADE_NUM_BUTTONS {
        let b = (addr_of_mut!(itemtrade_buttons) as *mut ButtonState).add(i);
        let d = (addr_of!(itemtrade_button_defs) as *const ButtonDef).add(i);
        *b = CLEARED;
        mp_shared_cb_progress_update(0);
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            (*b).bitmap = load_named(name);
        }
        let p = def_pos(d);
        (*b).x = p[0];
        (*b).y = p[1];
        if (*b).bitmap >= 0 {
            measure(b, scale);
        }
        if i == 0 || i == 21 {
            (*b).flags |= 1;
        }
    }
    mp_shared_cb_progress_update(0);
    load_scrollbar(addr_of!(itemtrade_scrollbar_names), addr_of_mut!(itemtrade_scrollbar_bm), addr_of_mut!(itemtrade_scrollbar_bm_w),
                   addr_of_mut!(itemtrade_scrollbar_bm_h), scale);
}

/// 0x41e420 chat_reset.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_chat_reset() {
    count(C_CHAT_RESET);
    chat_num_lines = 0;
    chat_input_mode = 0;
}

// ---- multi.cfg ---------------------------------------------------------------------------------------------------------------

/// 0x46da80 pxo_read_config: the defaults, then multi.cfg (any path) may name the three servers; bit 1 of the flags is
/// cleared only when the file was read.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_pxo_read_config() {
    count(C_PXO_READ_CONFIG);
    let mut tf = core::mem::MaybeUninit::<TextFileStore>::uninit();
    let tf = tf.as_mut_ptr();
    let mut buf = [0 as c_char; 0x200];
    file_objects_TextFile_ctor(tf);
    let cfg = addr_of_mut!(pxo_cfg);
    core::ptr::write_bytes(cfg, 0, 1);
    (*cfg).port = 4200;
    c_copy(addr_of_mut!((*cfg).utracker_server) as _, c"ut.pxo.net".as_ptr());
    c_copy(addr_of_mut!((*cfg).gtracker_server) as _, c"gt.pxo.com".as_ptr());
    c_copy(addr_of_mut!((*cfg).chat_server) as _, c"chat.pxo.net".as_ptr());
    c_copy(addr_of_mut!((*cfg).newaccount_url) as _, c"http://www.pxo.net/newaccount.cfm".as_ptr());
    c_copy(addr_of_mut!((*cfg).verify_url) as _, c"http://www.pxo.net/verify.cfm".as_ptr());
    c_copy(addr_of_mut!((*cfg).banners_url) as _, c"http://www.pxo.net/files/banners".as_ptr());
    if rs_mp_shared_fault != 2 && file_objects_TextFile_Open(tf, c"multi.cfg".as_ptr(), PATH_ANY) == 0 {
        let servers: [(&core::ffi::CStr, *mut c_char); 3] = [
            (c"UserTracker:", addr_of_mut!((*cfg).utracker_server) as _),
            (c"GameTracker:", addr_of_mut!((*cfg).gtracker_server) as _),
            (c"ChatTracker:", addr_of_mut!((*cfg).chat_server) as _),
        ];
        for (tag, out) in servers {
            if mp_shared_cb_tf_accept(tf, tag.as_ptr()) {
                mp_shared_cb_tf_parse_string(tf, buf.as_mut_ptr(), 0x200, b'"' as c_char, b'"' as c_char);
                c_copy(out, buf.as_ptr());
            }
        }
        mp_shared_cb_tf_close(tf);
        (*cfg).flags &= !2;
    }
    file_objects_TextFile_dtor(tf);
}

// ---- Monster layouts (.mlo) ----------------------------------------------------------------------------------------------------

const PATH_ANY: c_int = 9999999;
const ARG_NONE: i32 = 0x01;
const ARG_STRING: i32 = 0x02;
const ARG_INT: i32 = 0x08;
const ARG_TRUE: i32 = 0x40;
const ARG_FALSE: i32 = 0x80;
const MLO_VERSION: i32 = 1;
const MLO_NAME_LEN: usize = 0x100;
const MLO_CMD_LINE_LEN: usize = 0x200;
/// The living entity types a layout keeps; 7 (the party members) are only moved.
const MLO_TYPE_FIRST: i32 = 4;
const MLO_TYPE_SECOND: i32 = 5;
const MLO_TYPE_PARTY: i32 = 7;
const MLO_TYPE_LAST: i32 = 9;
const GF_MULTIPLAYER: u32 = 2;

/// 0x43fc90 monster_layout_save: "" (an empty header string), version 1, the level's file name, then per living entity of types
/// 4, 5, 7 and 9 its type, character name, position and orientation; a 0 type ends it.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_monster_layout_save(filename: *const c_char) -> i32 {
    count(C_LAYOUT_SAVE);
    let mut f = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = f.as_mut_ptr();
    file_objects_File_ctor(f);
    if mp_shared_cb_f_open(f, filename, 2, path_internal_copy) != 0 {
        file_objects_File_dtor(f);
        return -1;
    }
    mp_shared_cb_f_write_string(f, c"".as_ptr());
    mp_shared_cb_f_write_int(f, MLO_VERSION);
    mp_shared_cb_f_write_string(f, mp_shared_cb_level_filename());
    let head = mp_shared_cb_living_head();
    let mut c = mp_shared_cb_living_next(head);
    while c != head {
        let ty = mp_shared_cb_char_type(c);
        if matches!(ty, MLO_TYPE_FIRST | MLO_TYPE_SECOND | MLO_TYPE_PARTY | MLO_TYPE_LAST) && !(rs_mp_shared_fault == 3 && ty == MLO_TYPE_LAST) {
            mp_shared_cb_f_write_int(f, ty);
            mp_shared_cb_f_write_string(f, mp_shared_cb_char_file_name(c));
            mp_shared_cb_f_write_vector(f, mp_shared_cb_char_pos(c));
            mp_shared_cb_f_write_matrix(f, mp_shared_cb_char_orient(c));
        }
        c = mp_shared_cb_living_next(c);
    }
    mp_shared_cb_f_write_int(f, 0);
    let r = mp_shared_cb_f_close(f);
    file_objects_File_dtor(f);
    r
}

/// 0x43fe00 monster_layout_load. Game bug kept (D3308): every created entity gets the char_info of the map's name, not of its
/// record's name, which only finds a party member (type 7).
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_monster_layout_load(filename: *const c_char) -> i32 {
    count(C_LAYOUT_LOAD);
    let mut f = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = f.as_mut_ptr();
    file_objects_File_ctor(f);
    let r = layout_load(f, filename);
    file_objects_File_dtor(f);
    r
}
unsafe fn layout_load(f: *mut FileStore, filename: *const c_char) -> i32 {
    let mut name = [0 as c_char; MLO_NAME_LEN];
    let name = name.as_mut_ptr();
    let mut pos = [0f32; 3];
    let mut orient = [0f32; 9];
    if mp_shared_cb_f_open(f, filename, 1, path_internal_copy) != 0 {
        return -1;
    }
    mp_shared_cb_f_read_string_buf(f, name, MLO_NAME_LEN as i32);
    if c_len(name) == 0 {
        let v = mp_shared_cb_f_read_int(f);
        mp_shared_cb_f_set_version(f, v);
        if !mp_shared_cb_f_check_version(f, 0) {
            pr(c"This monster layout is obsolete\n");
            return -1;
        }
        mp_shared_cb_f_read_string_buf(f, name, MLO_NAME_LEN as i32);
    }
    let char_info = mp_shared_cb_charinfo_find_by_name(name);
    if !c_same(mp_shared_cb_level_filename(), name) {
        let e = c_copy(sb(), c"This monster layout is for map \"".as_ptr());
        let e = c_copy(e, name);
        c_copy(e, c"\"\n".as_ptr());
        mp_shared_cb_print_to_console(sb(), 0);
        return -1;
    }
    let head = mp_shared_cb_living_head();
    let mut c = mp_shared_cb_living_next(head);
    while c != head {
        let next = mp_shared_cb_living_next(c);
        if matches!(mp_shared_cb_char_type(c), MLO_TYPE_FIRST | MLO_TYPE_SECOND | MLO_TYPE_LAST) {
            mp_shared_cb_char_delete(c);
        }
        c = next;
    }
    if mp_shared_cb_is_host() {
        mp_shared_cb_mp_broadcast_packet_3e();
    }
    loop {
        let ty = mp_shared_cb_f_read_int(f);
        if ty == 0 {
            break;
        }
        mp_shared_cb_f_read_string_buf(f, name, MLO_NAME_LEN as i32);
        mp_shared_cb_f_read_vector(f, &mut pos);
        mp_shared_cb_f_read_matrix(f, &mut orient);
        if ty == MLO_TYPE_PARTY {
            let mut c = mp_shared_cb_living_next(head);
            while c != head {
                if mp_shared_cb_char_type(c) == MLO_TYPE_PARTY && c_same_nocase(mp_shared_cb_char_file_name(c), name) {
                    *mp_shared_cb_char_pos(c) = pos;
                    *mp_shared_cb_char_orient(c) = orient;
                    mp_shared_cb_char_ai_reset(c);
                    break;
                }
                c = mp_shared_cb_living_next(c);
            }
        } else {
            let c = mp_shared_cb_living_entity_create(ty, char_info, &pos, &orient);
            if game_flags & GF_MULTIPLAYER != 0 {
                mp_shared_cb_mp_send_new_lep(c);
            }
        }
    }
    mp_shared_cb_f_close(f);
    0
}

// ---- The console commands ----------------------------------------------------------------------------------------------------------

/// The file name of load_mlayout / save_mlayout: every word of the line with a space after it, the last space cut, ".mlo". (With
/// no word the C++ clears the byte below its buffer; process_command(ARG_STRING) leaves with an error before that.)
unsafe fn layout_filename(filename: *mut c_char) {
    let mut end = filename;
    mp_shared_cb_process_command(ARG_STRING); console_stop!();
    while addr_of!(arg_type).read_volatile() & ARG_NONE as u32 == 0 {
        end = c_copy(end, addr_of!(next_arg) as *const c_char);
        end = c_copy(end, c" ".as_ptr());
        mp_shared_cb_process_command(ARG_NONE | ARG_STRING); console_stop!();
    }
    if end != filename {
        *end.sub(1) = 0;
    }
    mp_shared_cb_file_change_ext(filename, filename, c".mlo".as_ptr());
}
unsafe fn calling() -> bool {
    addr_of!(calling_a_command_function).read_volatile() != 0
}
unsafe fn help() -> bool {
    addr_of!(doing_help_for_comand).read_volatile() != 0
}
unsafe fn status() -> bool {
    addr_of!(checking_status_for_command).read_volatile() != 0
}

/// 0x4401a0 cmd_load_mlayout: a failed load returns before the help text; a good one pauses the game.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_cmd_load_mlayout() {
    count(C_CMD_LOAD_MLAYOUT);
    let mut filename = [0 as c_char; MLO_CMD_LINE_LEN];
    if calling() {
        layout_filename(filename.as_mut_ptr()); console_stop!();
        if mp_shared_cb_monster_layout_load(filename.as_ptr()) < 0 {
            pr(c"Unable to load that monster layout file\n");
            return;
        }
        mp_shared_cb_game_pause(0, 0);
    }
    if help() {
        pr(c"Usage: load_mlayout <string>\n");
    }
}

/// 0x4402f0 cmd_save_mlayout.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_cmd_save_mlayout() {
    count(C_CMD_SAVE_MLAYOUT);
    let mut filename = [0 as c_char; MLO_CMD_LINE_LEN];
    if calling() {
        layout_filename(filename.as_mut_ptr()); console_stop!();
        if mp_shared_cb_monster_layout_save(filename.as_ptr()) < 0 {
            pr(c"Unable to save that monster layout file\n");
        }
    }
    if help() {
        pr(c"Usage: save_mlayout <string>\n");
    }
}

/// 0x43ecc0 cmd_all_multi_levels: the console's bool command.
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_cmd_all_multi_levels() {
    count(C_CMD_ALL_MULTI_LEVELS);
    if calling() {
        mp_shared_cb_process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); console_stop!();
        let t = addr_of!(arg_type).read_volatile() as i32;
        if t & ARG_TRUE != 0 {
            All_multi_levels = true;
        } else if t & ARG_FALSE != 0 {
            All_multi_levels = false;
        } else if t & ARG_NONE != 0 {
            All_multi_levels = !All_multi_levels;
        }
    }
    if help() {
        c_copy(sb(), c"Usage: all_multi_levels [bool]\nSets All_multi_levels to true or false. If nothing passed, then toggles it\n".as_ptr());
        mp_shared_cb_print_to_console(sb(), 0);
    }
    if status() {
        c_copy(sb(), if All_multi_levels { c"all_multi_levels is TRUE\n" } else { c"all_multi_levels is FALSE\n" }.as_ptr());
        mp_shared_cb_print_to_console(sb(), 0);
    }
}

/// 0x4811d0 cmd_Multi_path_type: a valid value turns on the status print, an invalid one the usage; 2 is accepted but prints
/// "Unknown".
#[no_mangle]
pub unsafe extern "C" fn rs_mp_shared_cmd_Multi_path_type() {
    count(C_CMD_MULTI_PATH_TYPE);
    if calling() {
        mp_shared_cb_process_command(ARG_INT); console_stop!();
        let v = addr_of!(command_argument_int).read_volatile();
        if (0..=2).contains(&v) {
            multi_path_type = v;
            checking_status_for_command = 1;
        } else {
            doing_help_for_comand = 1;
        }
    }
    if status() {
        pr(match multi_path_type {
            0 => c"full path",
            1 => c"generate path",
            _ => c"Unknown",
        });
    }
    if help() {
        pr(c"Usage: multi_path_type <num> where num is 0: use full path; 1: generate paths\n");
    }
}
