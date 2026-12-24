//! Round 12 of the parallel Rust port (2026-12-20): the path graph loader and the asset files: pathfinding_load_graph and
//! its readers, fonts, cameras, effect bases, skeletons, cutscene files (src/rust/notes/path_assets.md).
//!
//! The 64-bit player build's code (`FIXED_BUILD`, `EXPERIMENTAL_BUILD`), from the C++ of game/pathfinding.cpp,
//! game/characterinfo.cpp, game/unnamed_cutscene_0x434900.cpp, game/unnamed_cutscene_script_0x4ed050.cpp,
//! game/unnamed_icam_0x410760.cpp, vsdk/character.cpp, vsdk/effect_mem.cpp, vsdk/gr_font.cpp, vsdk/skeleton.cpp and the
//! inline `vfx_face_uv_anim::relocate` of vsdk/geom/vfx.h. Layouts are the x64 C++'s (asserted in
//! engine/rust/path_assets_rust.h and below). Calls out of the module go through `path_assets_*` shims in
//! src/decomp/modern/rust_path_assets.cpp; the frame objects (File, TextFile, FileReader) are built and destroyed through
//! helper_a's device (`file_objects_*`), in the C++ order, on every exit path.
//! Not in `cargo test` (as effect_mem.rs): its calls out of the module are the glue's C functions, which only the game
//! exe and the difftest link.
#![cfg(not(test))]
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, clippy::missing_safety_doc)]

use core::ffi::{c_char, c_int, c_void};
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of_mut, null_mut};

// ---- counters -------------------------------------------------------------------------------------------------------
pub const C_CHARINFO_LOAD_SCRIPT_ANIM: usize = 0;
pub const C_PATHFINDING_LOAD_GRAPH: usize = 1;
pub const C_PF_READ_REGION: usize = 2;
pub const C_PF_READ_TYPED_REFS: usize = 3;
pub const C_PATHFINDING_FREE_GRAPH: usize = 4;
pub const C_PF_COMPUTE_GRAPH_BOUNDS: usize = 5;
pub const C_PF_READ_EDGES: usize = 6;
pub const C_PF_READ_EDGE_LIST: usize = 7;
pub const C_PATHFINDING_INIT: usize = 8;
pub const C_AI_PATH_POOL_INIT: usize = 9;
pub const C_PF_SKIP_NODE_FLOATS: usize = 10;
pub const C_PATHFINDING_ATEXIT_FREE: usize = 11;
pub const C_CUTSCENE_LOAD_FILES: usize = 12;
pub const C_CUTSCENE_SCRIPT_LOAD: usize = 13;
pub const C_NEW_ICAM_LOAD: usize = 14;
pub const C_ADD_SKELETON: usize = 15;
pub const C_CA_LOAD_PRELOAD_INDEX: usize = 16;
pub const C_EFFECTS_LOAD_BASES: usize = 17;
pub const C_EFFECT_BASE_READ: usize = 18;
pub const C_GR_FONT_READ_FILE: usize = 19;
pub const C_VIM_LOAD: usize = 20;
pub const C_VIM_RELOAD_BITMAPS: usize = 21;
pub const C_FACE_UV_ANIM_RELOCATE: usize = 22;
pub const C_FUNCS: usize = 23;
/// Events (slots after the functions): a buffer the C++ would overrun (counted, the Rust stops at its size).
pub const C_EV_OVERFLOW: usize = 23;
pub const C_COUNT: usize = 24;
rs_counters!(rs_path_assets_counters, PathAssetsCounters, C_COUNT);

/// A planted fault of the acceptance runs ([Debug] RustPathAssetsFault, read by the glue before the first graph or icam
/// load): 1 = the loader drops the reverse direction of each wall's layer link in pf_layer_links (easy: the table image,
/// the check build's twice-load compare; paths between layers in the state trace); 2 = new_icam_load stores the heading
/// as the bank of the item entries (hard: the check build's compare, the icam tables in the table image, the item camera's
/// picture in PixTrace when an item is shown).
#[no_mangle]
pub static mut rs_path_assets_fault: i32 = 0;

// ---- the x64 layouts (path_assets_rust.h asserts each against the C++) ------------------------------------------------
#[repr(C)]
pub struct vector2 { pub x: f32, pub y: f32 }
#[repr(C)]
pub struct pf_edge { pub a: *mut vector2, pub b: *mut vector2, pub flags: u16, pub door: u8, pub pad0b: u8, pub search_id: i32 }
#[repr(C)]
pub struct pf_wall { pub a: *mut vector2, pub b: *mut vector2, pub layer_a: i32, pub layer_b: i32, pub next: *mut pf_wall }
#[repr(C)]
pub struct pf_vis_node {
    pub pos: *mut vector2, pub flags: u16, pub layer: i16, pub num_links: i16, pub pad0a: i16,
    pub links: *mut *mut pf_vis_node, pub edges: [*mut pf_edge; 2], pub next_open: *mut pf_vis_node,
    pub parent: *mut pf_vis_node, pub g: f32, pub f: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct rect2d { pub max_y: f32, pub min_y: f32, pub min_x: f32, pub max_x: f32 }
#[repr(C)]
pub struct pf_cell { pub num_edges: i32, pub edges: *mut pf_edge, pub unk08: i32, pub bounds: rect2d, pub next: *mut pf_cell }
#[repr(C)]
pub struct pf_bsp { pub type_: i32, pub data: *mut c_void, pub front: *mut pf_bsp, pub back: *mut pf_bsp }
#[repr(C)]
pub struct pf_grid_cell { pub unk00: i32, pub num_walls: u16, pub pad06: u16, pub walls: *mut *mut pf_edge }
#[repr(C)]
pub struct pf_grid_row { pub num_cells: u16, pub pad02: u16, pub cells: *mut pf_grid_cell }
#[repr(C)]
pub struct pf_grid { pub bounds: [f32; 6], pub unk18: i32, pub unk1c: i32, pub num_rows: i32, pub rows: *mut pf_grid_row, pub unk28: i32 }
#[repr(C)]
pub struct pf_graph {
    pub count: i32, pub count_b: i32, pub unk08: i32, pub num_bsp: i32, pub points: *mut pf_vis_node,
    pub points_b: *mut pf_vis_node, pub unk18: i32, pub bsp: *mut pf_bsp, pub cells: *mut pf_cell, pub grid: pf_grid,
    pub unk50: [u8; 0x10],
}
#[repr(C)]
pub struct pf_layer_list { pub count: i32, pub list: *mut i32 }
#[repr(C)]
pub struct ai_path { pub pos: [f32; 3], pub layer: i32, pub dir: [f32; 3], pub cost: f32, pub flags: i32, pub next: *mut ai_path }
#[repr(C)]
pub struct Mempool { pub destination: *mut c_char, pub size: u32, pub offset: u32, pub name: [c_char; 0x10] }
#[repr(C)]
pub struct FontCharInfo { pub spacing: i32, pub width: i32, pub pixel_data_offset: i32, pub kerning_entry: i16, pub user_data: i16 }
#[repr(C)]
pub struct Font {
    pub filename: [c_char; 32], pub signature: i32, pub format: i32, pub num_chars: i32, pub first_ascii: i32,
    pub default_spacing: i32, pub height: i32, pub height2: i32, pub num_kern_pairs: i32, pub pixel_data_size: i32,
    pub kern_data: *mut u8, pub chars: *mut FontCharInfo, pub pixel_data: *mut u8, pub palette: *mut i32,
    pub bm_handle: i32, pub bm_width: i32, pub bm_height: i32, pub char_x_coords: *mut i32, pub char_y_coords: *mut i32,
    pub bm_bits: *mut u16,
}
/// effect_base: two PTR32 fields (`__ptr32 __uptr`: 32-bit, zero-extended).
#[repr(C)]
pub struct effect_base { pub num_nodes: u16, pub version: u16, pub table_size: i32, pub bits: u32, pub data: u32, pub name: u32 }
#[repr(C)]
pub struct vfx_channel { pub data: u32, pub size: u16, pub base_value: i16, pub cursor: u16, pub bits: u16 }

pub const PF_NUM_SIZES: usize = 3;
pub const PF_MAX_LAYERS: usize = 20;
pub const AI_PATH_MAX_NODES: usize = 1000;
pub const PFG_VERSION: i32 = 0x6d;
pub const PFN_NO_EDGES: u16 = 0x80;
const FONT_FORMAT_ALPHA4: i32 = 0xF;
const FONT_FORMAT_PAL8: i32 = -0x10;  // gr_font.h
const CA_MAX_SKELETONS: i32 = 100;
const CA_PRELOAD_DATA_SIZE: i32 = 0x100000;
const MAX_EFFECT_BASES: u32 = 192;
const MAX_EFFECT_NAMES: u32 = 440;
const MAX_ARR_NAMES: usize = 32;
const ARR_NAME_LEN: usize = 41;
const ICAM_MAX_ENTRIES: i32 = 0x200;
const VIM_NAME_LEN: usize = 41;
const MOVE_TYPE_SCRIPT: usize = 15;
const PATH_ANY: c_int = 9999999;

// Offsets of the records reached by offset (x64, asserted in path_assets_rust.h).
pub const CS_PATH_ID: usize = 8;
pub const CS_TIME_OFFSET: usize = 12;
pub const CS_END_TIME: usize = 16;
pub const CS_NUM_SEQUENCES: usize = 24;
pub const CS_SEQUENCES: usize = 32;
pub const CS_CUR_SEQUENCE: usize = 6032;
pub const CS_CUR_FADE_EVENT: usize = 6034;
pub const CSQ_SIZE: usize = 120;
pub const CSQ_END: usize = 20;
pub const CSE_NUM_CAMERAS: usize = 32;
pub const CSE_CAMERAS: usize = 40;
pub const SK_FILENAME: usize = 8;
pub const SK_START: usize = 96;
pub const CA_NUM_ANIMS: usize = 72;
pub const CA_SKELETONS: usize = 88;
pub const CI_MOVES: usize = 96;
pub const CI_ALT_PARENT: usize = 800;
pub const MI_ACTION: usize = 0;
pub const MI_ANIM_FILE: usize = 8;
pub const MI_ANIM: usize = 16;
pub const MI_ANIM_CLASS: usize = 20;
pub const MI_CATEGORY: usize = 24;
pub const MI_ID: usize = 28;
pub const MI_VARIANT: usize = 32;
pub const MI_TRIGGERS: usize = 36;
pub const MI_SOUND: usize = 64;
pub const MI_NEXT: usize = 80;
pub const MI_EFFECT: usize = 96;
pub const SR_HANDLE: usize = 8;
pub const CH_INSTANCE: usize = 808;
pub const CH_LIVE_NEXT: usize = 816;
pub const INST_CHARACTER: usize = 64;
pub const INST_TIMES: usize = 72;
pub const INST_WEIGHTS: usize = 80;
pub const VIM_HEADER_SIZE: usize = 0x24;
pub const ICAM_FILENAME: usize = 4;
pub const ICAM_IS_ITEM: usize = 0x25;
pub const ICAM_INDEX: usize = 0x226;
pub const ICAM_OFFSET: usize = 0x628;
pub const ICAM_PBH: usize = 0x1e28;

const _: () = {
    assert!(size_of::<pf_edge>() == 24);
    assert!(size_of::<pf_wall>() == 32);
    assert!(size_of::<pf_vis_node>() == 64);
    assert!(size_of::<pf_cell>() == 48);
    assert!(size_of::<pf_bsp>() == 32);
    assert!(size_of::<pf_grid_cell>() == 16);
    assert!(size_of::<pf_grid_row>() == 16);
    assert!(size_of::<pf_grid>() == 56);
    assert!(size_of::<pf_graph>() == 128);
    assert!(size_of::<pf_layer_list>() == 16);
    assert!(size_of::<ai_path>() == 48);
    assert!(size_of::<Mempool>() == 32);
    assert!(size_of::<Font>() == 144);
    assert!(size_of::<FontCharInfo>() == 16);
    assert!(size_of::<effect_base>() == 20);
    assert!(size_of::<vfx_channel>() == 12);
};

// The frame objects' storage (helper_a's device 1: sizes File 0x118, TextFile 0x58, FileReader 0x20, align 8).
#[repr(C, align(8))]
pub struct FileStore([u8; 0x118]);
#[repr(C, align(8))]
pub struct TextFileStore([u8; 0x58]);
#[repr(C, align(8))]
pub struct FileReaderStore([u8; 0x20]);
type File = FileStore;
type TextFile = TextFileStore;
type FileReader = FileReaderStore;

#[inline(always)]
unsafe fn fld<T>(base: *mut c_void, off: usize) -> *mut T { (base as *mut u8).add(off) as *mut T }

// ---- calls out of the module ----------------------------------------------------------------------------------------
extern "C" {
    // helper_a's frame objects
    fn file_objects_File_ctor(p: *mut File);
    fn file_objects_File_dtor(p: *mut File);
    fn file_objects_TextFile_ctor(p: *mut TextFile);
    fn file_objects_TextFile_dtor(p: *mut TextFile);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_file_objects_TextFile_Open")] fn file_objects_TextFile_Open(p: *mut TextFile, name: *const c_char, path_id: c_int) -> c_int;
    fn file_objects_FileReader_ctor(p: *mut FileReader);

    // File's members (vfile's public C++ names, through the glue)
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_File_open")] fn path_assets_File_open(f: *mut File, name: *const c_char, mode: c_int, path_id: c_int) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_File_close")] fn path_assets_File_close(f: *mut File) -> c_int;
    fn path_assets_File_read_int(f: *mut File) -> i32;
    fn path_assets_File_read_uint(f: *mut File) -> u32;
    fn path_assets_File_read_uint16(f: *mut File) -> u16;
    fn path_assets_File_read_int16(f: *mut File) -> i16;
    fn path_assets_File_read_int8(f: *mut File) -> i8;
    fn path_assets_File_read_float(f: *mut File) -> f32;
    fn path_assets_File_read_bool(f: *mut File, def: bool) -> bool;
    fn path_assets_File_read(f: *mut File, buf: *mut c_void, len: c_int) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_File_set_version")] fn path_assets_File_set_version(f: *mut File, v: c_int);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_File_seek")] fn path_assets_File_seek(f: *mut File, pos: c_int, origin: c_int) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_File_eof")] fn path_assets_File_eof(f: *mut File) -> bool;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_File_size")] fn path_assets_File_size(f: *mut File, name: *const c_char, path_id: c_int) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_FileReader_attach_memory")] fn path_assets_FileReader_attach_memory(r: *mut FileReader, buf: *mut c_void, size: c_int);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_FileReader_attach_file")] fn path_assets_FileReader_attach_file(r: *mut FileReader, f: *mut File);
    // TextFile's parse helpers
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_parse_strings_Expect")] fn path_assets_TextFile_Expect(tf: *mut TextFile, s: *const c_char);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_parse_strings_Accept")] fn path_assets_TextFile_Accept(tf: *mut TextFile, s: *const c_char) -> bool;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_parse_strings_Peek")] fn path_assets_TextFile_Peek(tf: *mut TextFile, s: *const c_char) -> bool;
    fn path_assets_TextFile_ParseString(tf: *mut TextFile, buf: *mut c_char, max: c_int, open: c_char, close: c_char);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_parse_strings_ParseFloat")] fn path_assets_TextFile_ParseFloat(tf: *mut TextFile) -> f32;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_parse_strings_ParseInt")] fn path_assets_TextFile_ParseInt(tf: *mut TextFile) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_parse_strings_Close")] fn path_assets_TextFile_Close(tf: *mut TextFile);

    // the engine
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_mem_time_DebugError")] fn path_assets_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_allocators_new")] fn path_assets_operator_new(size: usize) -> *mut c_void;
    fn path_assets_operator_new_array(size: usize) -> *mut c_void;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_allocators_set_current_mempool")] fn path_assets_set_current_mempool(pool: *mut Mempool);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_mem_time_timer_get")] fn path_assets_timer_get(scale: c_int) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_file_change_ext")] fn path_assets_file_change_ext(out: *mut c_char, name: *const c_char, ext: *const c_char);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_vfile_file_strip_ext")] fn path_assets_file_strip_ext(out: *mut c_char, name: *const c_char);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_ui_gadget_progress_update")] fn path_assets_progress_update(flags: c_int) -> bool;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_avoidance_avoid_reset")] fn path_assets_avoid_reset();
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_avoidance_avoid_seglists_clear_refs")] fn path_assets_avoid_seglists_clear_refs();
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_pf_select_graph")] fn path_assets_pf_select_graph(size: c_int, layer: c_int);
    fn path_assets_vector2_nearly_equal(a: *const vector2, b: *const vector2) -> bool;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_ai_path_free")] fn path_assets_ai_path_free(p: *mut ai_path);
    fn path_assets_atexit_pathfinding();
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_item_type_find")] fn path_assets_item_type_find(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_characterinfo_charinfo_find_by_name")] fn path_assets_charinfo_find_by_name(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_evil_joseph_cam_tracks_clear")] fn path_assets_cutscene_camera_tracks_clear();
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_evil_joseph_cam_read_track")] fn path_assets_cutscene_read_track(seq: *mut c_void, f: *mut File, start: f32);
    fn path_assets_cutscene_path_id() -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_game_misc_cutscene_script_unload")] fn path_assets_cutscene_script_unload();
    fn path_assets_navpoint_at(i: c_int) -> *mut c_void;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_ls_common_script_parse_navpoint")] fn path_assets_script_parse_navpoint(nav: *mut c_void, tf: *mut TextFile);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_ls_common_script_parse_objects")] fn path_assets_script_parse_objects(tf: *mut TextFile, level: bool);
    fn path_assets_level_filename() -> *const c_char;
    fn path_assets_cutscene_script_stringpool_length() -> c_int;
    fn path_assets_skeleton_new(filename: *const c_char, name: *const c_char, is_state: bool, unused: c_int, root_rotation: bool) -> *mut c_void;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_read")] fn path_assets_skeleton_read(s: *mut c_void, r: *mut FileReader, name: *const c_char, path_id: c_int) -> bool;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_ca_preload_find")] fn path_assets_ca_preload_find(name: *const c_char, offset: *mut c_int, size: *mut c_int) -> c_int;
    fn path_assets_ca_preload_offsets() -> *mut i32;
    fn path_assets_ca_preload_sizes() -> *mut i32;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_vim_load_file")] fn path_assets_vim_load_file(r: *mut FileReader, bm_arg: c_int) -> *mut c_void;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_vim_read_header")] fn path_assets_vim_read_header(r: *mut FileReader, hdr: *mut c_void);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_vim_read")] fn path_assets_vim_read(r: *mut FileReader, mesh: *mut c_void, reload: c_int, bm_arg: c_int, hdr: *mut c_void) -> c_int;
    fn path_assets_effects_reset_statics();
    fn path_assets_effects_string_pool_init();
    fn path_assets_effects_add_unique(s: *const c_char) -> *const c_char;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_effect_mem_effects_init_pools")] fn path_assets_effects_init_pools();
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_effect_mem_effects_parse_arr_line")] fn path_assets_effects_parse_arr_line(f: *mut File, line: *mut c_int, name: *mut c_char, category: *mut c_int,
                                         num: *mut u32, names: *mut [c_char; ARR_NAME_LEN]) -> c_int;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_ca_find_character")] fn path_assets_ca_find_character(name: *const c_char) -> *mut c_void;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_skeleton_lock_skeleton_count")] fn path_assets_ca_lock_skeleton_count(ca: *mut c_void);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_characterinfo_characterinfo_add_move")] fn path_assets_characterinfo_add_move() -> *mut c_void;
    fn path_assets_script_anim_pool_add(s: *const c_char) -> *const c_char;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_ci_reset_anims")] fn path_assets_instance_reset_anims(ci: *mut c_void, clear_weights: bool);
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_char_motion_update_locomotion_anim")] fn path_assets_update_locomotion_anim(c: *mut c_void);
    fn path_assets_living_list() -> *mut c_void;
    #[cfg_attr(feature = "retired_path_assets", link_name = "rs_path_assets_add_skeleton")] fn path_assets_ca_character_add_skeleton(ca: *mut c_void, filename: *const c_char, name: *const c_char, is_state: bool,
                                             unused: c_int, check_dup: bool, root_rotation: bool) -> c_int;
    fn path_assets_vfx_channel_relocate(ch: *mut vfx_channel, base: *mut c_char);

    // the C library (the game's own: msvcrt through mingw)
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn _strlwr(s: *mut c_char) -> *mut c_char;
    fn strstr(a: *const c_char, b: *const c_char) -> *mut c_char;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;

    // data (C++'s)
    static mut pf_layer_links: [u32; PF_MAX_LAYERS];
    static mut ai_path_free_list: *mut ai_path;
    static mut ai_path_peak_used: i32;
    static mut ai_path_used: i32;
    static mut ai_path_nodes: [ai_path; AI_PATH_MAX_NODES];
    static mut pf_mem_size: i32;
    static mut pf_bounds: rect2d;
    static mut pf_word_pool: *mut i16;
    static mut pf_cell_pool: *mut pf_cell;
    static mut pf_vis_node_pool: *mut pf_vis_node;
    static mut pf_link_pool: *mut *mut pf_vis_node;
    static mut pf_pool_9c0: *mut c_void;
    static mut pf_bsp_pool: *mut pf_bsp;
    static mut pf_grid_row_pool: *mut pf_grid_row;
    static mut pf_grid_cell_pool: *mut pf_grid_cell;
    static mut pf_edge_ref_pool: *mut *mut pf_edge;
    static mut pf_dword_pool: *mut i32;
    static mut pf_cell_pool_remaining: i32;
    static mut pf_vis_node_pool_remaining: i32;
    static mut pf_layer_lists: [pf_layer_list; PF_MAX_LAYERS];
    static mut pf_graphs: [[pf_graph; PF_MAX_LAYERS]; PF_NUM_SIZES];
    static mut pf_dword_pool_remaining: i32;
    static mut pf_cur_graph: *mut pf_graph;
    static mut pf_row_pool_remaining: i32;
    static mut pf_link_pool_remaining: i32;
    static mut pf_bsp_pool_remaining: i32;
    static mut pf_region_pool_remaining: i32;
    static mut pf_word_pool_remaining: i32;
    static mut pf_edge_ref_pool_remaining: i32;
    static mut pf_unused_count_c90: i32;
    static mut pf_node_count: i32;
    static mut pf_edge_count: i32;
    static mut pf_border_edge_count: i32;
    static mut pf_wall_count: i32;
    static mut pf_nodes: *mut vector2;
    static mut pf_unk_cac: *mut c_void;
    static mut pf_edges: *mut pf_edge;
    static mut pf_border_edges: *mut pf_edge;
    static mut pf_walls: *mut pf_wall;
    static mut pf_debug_path: *mut ai_path;
    static mut level_mempool: Mempool;
    static mut summon_mempool: Mempool;
    static mut string_buffer: [c_char; 0x200];
    static mut path_internal_copy: c_int;
    static mut path_scripts: c_int;
    static mut path_tables: c_int;
    static mut cutscene_navpoint_count: c_int;
    static mut cutscene_script_name: [c_char; 0x24];
    static mut ca_current_character: *mut c_void;
    static mut ca_preload_loaded: c_int;
    static mut ca_preload_count: c_int;
    static mut ca_preload_size: c_int;
    static mut ca_preload_data: [u8; CA_PRELOAD_DATA_SIZE as usize];
    static mut effects_num_bases: c_int;
    static mut effects_num_names: c_int;
    static mut effect_bases: [effect_base; MAX_EFFECT_BASES as usize];
    static mut effect_base_names: [*const c_char; MAX_EFFECT_NAMES as usize];
    static mut effect_base_record_index: [u8; MAX_EFFECT_NAMES as usize];
    static mut effect_base_slot: [u8; MAX_EFFECT_NAMES as usize];
    static mut cur_summon: *mut c_void;
    static mut game_flags: c_int;
}
use crate::glue::cfmt::{printf, sprintf};

const PATHFINDING_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\Engine\\ai\\pathfinding.cpp\0";
const CHARACTER_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character.cpp\0";
const EFFECT_MEM_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\geom\\effect_mem.cpp\0";
const GR_FONT_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\gr\\gr_font.cpp\0";

#[inline(always)]
fn cs(s: &[u8]) -> *const c_char { s.as_ptr() as *const c_char }

/// `for (;;) DebugError(file, line, msg)` (VSDK_ERROR): DebugError does not return in the game.
unsafe fn vsdk_error(file: &[u8], line: c_int, msg: *const c_char) -> ! {
    loop {
        path_assets_debug_error(cs(file), line, msg);
    }
}

#[inline(always)]
unsafe fn new_array<T>(n: i32) -> *mut T {
    // `new T[n]` of a trivially constructed T: operator new[](n * sizeof(T)) (sizes as the C++'s, int times size_t)
    path_assets_operator_new_array((n as i64 as usize).wrapping_mul(size_of::<T>())) as *mut T
}

// ===================================================================================================================
// game/pathfinding.cpp
// ===================================================================================================================

/// 0x49c950 pathfinding_atexit_free
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pathfinding_atexit_free() {
    count(C_PATHFINDING_ATEXIT_FREE);
    path_assets_ai_path_free(pf_debug_path);
    rs_path_assets_pathfinding_free_graph();
}

/// 0x49c970 pf_read_edges. max_edges is unused.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pf_read_edges(cnt: *mut c_int, f: *mut File, _max_edges: c_int) -> *mut pf_edge {
    count(C_PF_READ_EDGES);
    *cnt = path_assets_File_read_int(f);
    if *cnt == 0 {
        return null_mut();
    }
    let first = pf_edges.offset(pf_edge_count as isize);
    let mut n = *cnt;
    loop {
        let e = pf_edges.offset(pf_edge_count as isize);
        pf_edge_count += 1;
        (*e).a = pf_nodes.offset(path_assets_File_read_int(f) as isize);
        (*e).b = pf_nodes.offset(path_assets_File_read_int(f) as isize);
        (*e).flags = path_assets_File_read_uint16(f);
        (*e).door = path_assets_File_read_uint16(f) as u8;
        (*e).pad0b = 0;
        (*e).search_id = 0;
        n = n.wrapping_sub(1);
        if n == 0 {
            break;
        }
    }
    first
}

/// 0x49ca20 pf_read_typed_refs
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pf_read_typed_refs(f: *mut File, cnt: c_int, nodes: *mut pf_bsp) {
    count(C_PF_READ_TYPED_REFS);
    let mut i = 0;
    while i < cnt {
        let b = nodes.offset(i as isize);
        (*b).type_ = path_assets_File_read_int(f);
        match (*b).type_ {
            1 => (*b).data = pf_nodes.offset(path_assets_File_read_int(f) as isize) as *mut c_void,
            2 => (*b).data = pf_edges.offset(path_assets_File_read_int(f) as isize) as *mut c_void,
            3 => {
                path_assets_File_read_int(f);
            }
            _ => {}
        }
        let idx = path_assets_File_read_int(f);
        (*b).front = if idx != -1 { nodes.offset(idx as isize) } else { null_mut() };
        let idx = path_assets_File_read_int(f);
        (*b).back = if idx != -1 { nodes.offset(idx as isize) } else { null_mut() };
        i += 1;
    }
}

/// 0x49caf0 pf_compute_graph_bounds
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pf_compute_graph_bounds() {
    count(C_PF_COMPUTE_GRAPH_BOUNDS);
    let mut have = false;
    for size in 0..PF_NUM_SIZES as c_int {
        for layer in 0..PF_MAX_LAYERS as c_int {
            path_assets_pf_select_graph(size, layer);
            let mut c = (*pf_cur_graph).cells;
            while !c.is_null() {
                let b = (*c).bounds;
                if have {
                    if b.min_x < pf_bounds.min_x {
                        pf_bounds.min_x = b.min_x;
                    }
                    if b.max_x > pf_bounds.max_x {
                        pf_bounds.max_x = b.max_x;
                    }
                    if b.max_y > pf_bounds.max_y {
                        pf_bounds.max_y = b.max_y;
                    }
                    if b.min_y < pf_bounds.min_y {
                        pf_bounds.min_y = b.min_y;
                    }
                } else {
                    have = true;
                    pf_bounds = b;
                }
                c = (*c).next;
            }
        }
    }
}

/// 0x49cbd0 pf_read_edge_list
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pf_read_edge_list(f: *mut File, cell: *mut pf_grid_cell) {
    count(C_PF_READ_EDGE_LIST);
    (*cell).unk00 = path_assets_File_read_int(f);
    (*cell).num_walls = path_assets_File_read_uint16(f);
    let n = (*cell).num_walls as i32;
    if n > 0 {
        pf_edge_ref_pool_remaining -= n;
        (*cell).walls = pf_edge_ref_pool.offset(pf_edge_ref_pool_remaining as isize);
    }
    for i in 0..n {
        *(*cell).walls.offset(i as isize) = pf_edges.offset(path_assets_File_read_int(f) as isize);
    }
}

/// 0x49cc50 pf_read_region
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pf_read_region(f: *mut File, grid: *mut pf_grid) {
    count(C_PF_READ_REGION);
    for k in 0..6 {
        (*grid).bounds[k] = path_assets_File_read_float(f);
    }
    (*grid).unk18 = path_assets_File_read_int(f);
    (*grid).unk1c = path_assets_File_read_int(f);
    (*grid).num_rows = path_assets_File_read_int(f);
    if (*grid).num_rows > 0 {
        pf_row_pool_remaining -= (*grid).num_rows;
        (*grid).rows = pf_grid_row_pool.offset(pf_row_pool_remaining as isize);
    }
    (*grid).unk28 = path_assets_File_read_int(f);
    let mut i = 0;
    while i < (*grid).num_rows {
        let row = (*grid).rows.offset(i as isize);
        (*row).num_cells = path_assets_File_read_uint16(f);
        let n = (*row).num_cells as i32;
        (*row).pad02 = 0;
        if n > 0 {
            pf_region_pool_remaining -= n;
            (*row).cells = pf_grid_cell_pool.offset(pf_region_pool_remaining as isize);
            for k in 0..n {
                rs_path_assets_pf_read_edge_list(f, (*row).cells.offset(k as isize));
            }
        }
        i += 1;
    }
}

/// 0x49cd90 pf_skip_node_floats
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pf_skip_node_floats(f: *mut File) {
    count(C_PF_SKIP_NODE_FLOATS);
    let mut i = 0;
    while i < pf_node_count {
        path_assets_File_read_float(f);
        path_assets_File_read_float(f);
        i += 1;
    }
}

/// 0x49cdd0 pathfinding_load_graph: the File object is the function's own (helper_a's device), constructed first and
/// destroyed on each return.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pathfinding_load_graph(level_name: *const c_char) -> c_int {
    count(C_PATHFINDING_LOAD_GRAPH);
    let mut store = MaybeUninit::<File>::uninit();
    let f = store.as_mut_ptr();
    file_objects_File_ctor(f);
    let r = load_graph_body(f, level_name);
    file_objects_File_dtor(f);
    r
}

unsafe fn load_graph_body(f: *mut File, level_name: *const c_char) -> c_int {
    let mut filename = [0 as c_char; 256];
    let mut msg = [0 as c_char; 256];
    let mut dummy: c_int = 0;

    path_assets_avoid_reset();
    rs_path_assets_ai_path_pool_init();
    path_assets_timer_get(1000);
    path_assets_file_change_ext(filename.as_mut_ptr(), level_name, cs(b".pfg\0"));
    let err = path_assets_File_open(f, filename.as_ptr(), 1, path_internal_copy);
    if err != 0 {
        if err != -4 {
            sprintf!(msg.as_mut_ptr(), cs(b"Couldn't open pathfinding graph data file %s\0"), filename.as_ptr());
            vsdk_error(PATHFINDING_CPP, 0x284, msg.as_ptr());
        }
        return 0;
    }
    path_assets_set_current_mempool(addr_of_mut!(level_mempool));
    let mem_start = level_mempool.offset;
    let version = path_assets_File_read_int(f);
    if version > PFG_VERSION || version < PFG_VERSION {
        path_assets_File_close(f);
        vsdk_error(PATHFINDING_CPP, 0x292, cs(b"Pathfinding graph data is obsolete.  Continuing without pathfinding data\0"));
    }
    path_assets_File_set_version(f, version);
    path_assets_File_read_uint(f);

    pf_word_pool_remaining = path_assets_File_read_int(f);
    if pf_word_pool_remaining > 0 {
        pf_word_pool = new_array::<i16>(pf_word_pool_remaining);
    }
    pf_cell_pool_remaining = path_assets_File_read_int(f);
    if pf_cell_pool_remaining > 0 {
        pf_cell_pool = new_array::<pf_cell>(pf_cell_pool_remaining);
    }
    pf_vis_node_pool_remaining = path_assets_File_read_int(f);
    if pf_vis_node_pool_remaining > 0 {
        pf_vis_node_pool = new_array::<pf_vis_node>(pf_vis_node_pool_remaining);
        core::ptr::write_bytes(pf_vis_node_pool as *mut u8, 0,
                               (pf_vis_node_pool_remaining as i64 as usize).wrapping_mul(size_of::<pf_vis_node>()));
    }
    pf_link_pool_remaining = path_assets_File_read_int(f);
    if pf_link_pool_remaining > 0 {
        pf_link_pool = new_array::<*mut pf_vis_node>(pf_link_pool_remaining);
    }
    pf_unused_count_c90 = path_assets_File_read_int(f);
    pf_bsp_pool_remaining = path_assets_File_read_int(f);
    if pf_bsp_pool_remaining > 0 {
        pf_bsp_pool = new_array::<pf_bsp>(pf_bsp_pool_remaining);
    }
    pf_row_pool_remaining = path_assets_File_read_int(f);
    if pf_row_pool_remaining > 0 {
        pf_grid_row_pool = new_array::<pf_grid_row>(pf_row_pool_remaining);
    }
    pf_region_pool_remaining = path_assets_File_read_int(f);
    if pf_region_pool_remaining > 0 {
        pf_grid_cell_pool = new_array::<pf_grid_cell>(pf_region_pool_remaining);
    }
    pf_edge_ref_pool_remaining = path_assets_File_read_int(f);
    if pf_edge_ref_pool_remaining > 0 {
        pf_edge_ref_pool = new_array::<*mut pf_edge>(pf_edge_ref_pool_remaining);
    }

    pf_node_count = path_assets_File_read_int(f);
    if pf_node_count > 0 {
        // D22404: a plain operator new
        pf_nodes = path_assets_operator_new((pf_node_count as i64 as usize).wrapping_mul(size_of::<vector2>())) as *mut vector2;
        let mut i = 0;
        while i < pf_node_count {
            (*pf_nodes.offset(i as isize)).x = path_assets_File_read_float(f);
            (*pf_nodes.offset(i as isize)).y = path_assets_File_read_float(f);
            i += 1;
        }
    }
    let num_edges = path_assets_File_read_int(f);
    if num_edges > 0 {
        pf_edges = new_array::<pf_edge>(num_edges);
    }
    pf_edge_count = 0;
    pf_border_edges = rs_path_assets_pf_read_edges(addr_of_mut!(pf_border_edge_count), f, num_edges);

    pf_wall_count = path_assets_File_read_int(f);
    if pf_wall_count > 0 {
        pf_walls = new_array::<pf_wall>(pf_wall_count);
        let mut i = 0;
        while i < pf_wall_count {
            let w = pf_walls.offset(i as isize);
            (*w).next = if i + 1 < pf_wall_count { pf_walls.offset(i as isize + 1) } else { null_mut() };
            (*w).a = pf_nodes.offset(path_assets_File_read_int(f) as isize);
            (*w).b = pf_nodes.offset(path_assets_File_read_int(f) as isize);
            (*w).layer_a = path_assets_File_read_int(f);
            (*w).layer_b = path_assets_File_read_int(f);
            // the C++ indexes the 20-entry array with the file's numbers (no check), as here through raw pointers
            let links = addr_of_mut!(pf_layer_links) as *mut u32;
            *links.offset((*w).layer_a as isize) |= 1u32.wrapping_shl((*w).layer_b as u32);
            if rs_path_assets_fault != 1 {
                *links.offset((*w).layer_b as isize) |= 1u32.wrapping_shl((*w).layer_a as u32);
            }
            i += 1;
        }
    }

    pf_dword_pool_remaining = path_assets_File_read_int(f);
    if pf_dword_pool_remaining > 0 {
        pf_dword_pool = new_array::<i32>(pf_dword_pool_remaining);
    }
    for layer in 0..PF_MAX_LAYERS {
        let n = path_assets_File_read_int(f);
        let ll = addr_of_mut!(pf_layer_lists[layer]);
        if n != 0 {
            pf_dword_pool_remaining -= n;
            (*ll).list = pf_dword_pool.offset(pf_dword_pool_remaining as isize);
            (*ll).count = n; // D22404: the list before the count
            for k in 0..n {
                *(*ll).list.offset(k as isize) = path_assets_File_read_int(f);
            }
        } else {
            (*ll).count = 0;
            (*ll).list = null_mut();
        }
    }

    for size in 0..PF_NUM_SIZES as c_int {
        for layer in 0..PF_MAX_LAYERS as c_int {
            path_assets_pf_select_graph(size, layer);
            let g = pf_cur_graph;
            let n = path_assets_File_read_int(f);
            if n != 0 {
                pf_cell_pool_remaining -= n;
                (*g).cells = pf_cell_pool.offset(pf_cell_pool_remaining as isize);
                for i in 0..n {
                    let c = (*pf_cur_graph).cells.offset(i as isize);
                    (*c).next = if i + 1 < n { (*pf_cur_graph).cells.offset(i as isize + 1) } else { null_mut() };
                    (*c).edges = rs_path_assets_pf_read_edges(addr_of_mut!((*c).num_edges), f, num_edges);
                    (*c).bounds.min_x = path_assets_File_read_float(f);
                    (*c).bounds.max_x = path_assets_File_read_float(f);
                    (*c).bounds.max_y = path_assets_File_read_float(f);
                    (*c).bounds.min_y = path_assets_File_read_float(f);
                }
            }
            path_assets_progress_update(0);

            (*pf_cur_graph).count = path_assets_File_read_int(f);
            if (*pf_cur_graph).count > 0 {
                pf_vis_node_pool_remaining -= (*pf_cur_graph).count;
                (*pf_cur_graph).points = pf_vis_node_pool.offset(pf_vis_node_pool_remaining as isize);
            }
            let mut i = 0;
            while i < (*pf_cur_graph).count {
                let node = (*pf_cur_graph).points.offset(i as isize);
                (*node).layer = layer as i16;
                (*node).pos = pf_nodes.offset(path_assets_File_read_int(f) as isize);
                (*node).num_links = path_assets_File_read_int(f) as i16;
                if (*node).num_links != 0 {
                    pf_link_pool_remaining -= (*node).num_links as i32;
                    (*node).links = pf_link_pool.offset(pf_link_pool_remaining as isize);
                }
                if version >= 0x6c {
                    if path_assets_File_read_bool(f, true) {
                        (*node).flags |= PFN_NO_EDGES;
                    } else {
                        (*node).edges[0] = pf_edges.offset(path_assets_File_read_int(f) as isize);
                        (*node).edges[1] = pf_edges.offset(path_assets_File_read_int(f) as isize);
                    }
                }
                i += 1;
            }

            (*pf_cur_graph).count_b = path_assets_File_read_int(f);
            if (*pf_cur_graph).count_b > 0 {
                pf_vis_node_pool_remaining -= (*pf_cur_graph).count_b;
                (*pf_cur_graph).points_b = pf_vis_node_pool.offset(pf_vis_node_pool_remaining as isize);
            }
            let mut i = 0;
            while i < (*pf_cur_graph).count_b {
                let node = (*pf_cur_graph).points_b.offset(i as isize);
                (*node).pos = pf_nodes.offset(path_assets_File_read_int(f) as isize);
                (*node).num_links = path_assets_File_read_int(f) as i16;
                if (*node).num_links != 0 {
                    pf_link_pool_remaining -= (*node).num_links as i32;
                    (*node).links = pf_link_pool.offset(pf_link_pool_remaining as isize);
                }
                let mut k = 0;
                while k < (*node).num_links as i32 {
                    *(*node).links.offset(k as isize) = (*pf_cur_graph).points_b.offset(path_assets_File_read_int(f) as isize);
                    k += 1;
                }
                i += 1;
            }
            path_assets_progress_update(0);

            // A block of records that is read and dropped.
            let n = path_assets_File_read_int(f);
            for _ in 0..n.max(0) {
                path_assets_File_read_float(f);
                path_assets_File_read_float(f);
                let m = path_assets_File_read_int(f);
                for _ in 0..m.max(0) {
                    path_assets_File_read_int(f);
                }
                let m = path_assets_File_read_int(f);
                if m != 0 {
                    pf_word_pool_remaining -= m;
                    for _ in 0..m.max(0) {
                        path_assets_File_read_int16(f);
                    }
                }
            }
            path_assets_progress_update(0);

            (*pf_cur_graph).num_bsp = path_assets_File_read_int(f);
            pf_bsp_pool_remaining -= (*pf_cur_graph).num_bsp;
            (*pf_cur_graph).bsp = pf_bsp_pool.offset(pf_bsp_pool_remaining as isize);
            rs_path_assets_pf_read_typed_refs(f, (*pf_cur_graph).num_bsp, (*pf_cur_graph).bsp);
        }
    }

    rs_path_assets_pf_read_edges(&mut dummy, f, num_edges);
    for size in 0..PF_NUM_SIZES as c_int {
        for layer in 0..PF_MAX_LAYERS as c_int {
            path_assets_pf_select_graph(size, layer);
            rs_path_assets_pf_read_region(f, addr_of_mut!((*pf_cur_graph).grid));
        }
    }

    // The visibility links between the layers of one size class; before version 0x6c the wall edges meeting at each
    // point were searched for here (dead: only 0x6d passes the test above).
    let graphs0 = addr_of_mut!(pf_graphs) as *mut pf_graph;
    let mut size20 = 0i32;
    for size in 0..PF_NUM_SIZES as c_int {
        for layer in 0..PF_MAX_LAYERS as c_int {
            path_assets_pf_select_graph(size, layer);
            let mut i = 0;
            while i < (*pf_cur_graph).count {
                let node = (*pf_cur_graph).points.offset(i as isize);
                let mut k = 0;
                while k < (*node).num_links as i32 {
                    let l = path_assets_File_read_uint16(f) as i32;
                    let idx = path_assets_File_read_int(f);
                    *(*node).links.offset(k as isize) = (*graphs0.offset((size20 + l) as isize)).points.offset(idx as isize);
                    k += 1;
                }
                if version < 0x6c && ((*node).flags & PFN_NO_EDGES) == 0 {
                    let mut found = 0usize;
                    let mut c = (*pf_cur_graph).cells;
                    while !c.is_null() {
                        let mut e = (*c).edges;
                        let mut j = 0;
                        while j < (*c).num_edges {
                            if path_assets_vector2_nearly_equal((*e).a, (*node).pos) || path_assets_vector2_nearly_equal((*e).b, (*node).pos) {
                                if found >= 2 {
                                    vsdk_error(PATHFINDING_CPP, 0x411, cs(b"More than 2 segs connected to a single point\0"));
                                }
                                (*node).edges[found] = e;
                                found += 1;
                            }
                            j += 1;
                            e = e.add(1);
                        }
                        c = (*c).next;
                    }
                }
                i += 1;
            }
        }
        size20 += PF_MAX_LAYERS as i32;
    }

    path_assets_set_current_mempool(null_mut());
    let mem_end = level_mempool.offset;
    path_assets_timer_get(1000);
    rs_path_assets_pf_skip_node_floats(f);
    rs_path_assets_pf_compute_graph_bounds();
    pf_mem_size = mem_end.wrapping_sub(mem_start) as i32;
    sprintf!(addr_of_mut!(string_buffer) as *mut c_char, cs(b"PFG memory size: %d\n\0"), pf_mem_size);
    path_assets_File_close(f)
}

/// 0x49d930 ai_path_pool_init
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_ai_path_pool_init() {
    count(C_AI_PATH_POOL_INIT);
    let nodes = addr_of_mut!(ai_path_nodes) as *mut ai_path;
    let mut prev: *mut ai_path = null_mut();
    for i in 0..AI_PATH_MAX_NODES {
        (*nodes.add(i)).next = prev;
        prev = nodes.add(i);
    }
    ai_path_free_list = prev;
    ai_path_used = 0;
    ai_path_peak_used = 500;
}

/// 0x49d980 pathfinding_init
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pathfinding_init() {
    count(C_PATHFINDING_INIT);
    pf_nodes = null_mut();
    pf_unk_cac = null_mut();
    pf_border_edges = null_mut();
    pf_walls = null_mut();
    pf_word_pool = null_mut();
    pf_cell_pool = null_mut();
    pf_vis_node_pool = null_mut();
    pf_link_pool = null_mut();
    pf_pool_9c0 = null_mut();
    pf_bsp_pool = null_mut();
    pf_dword_pool = null_mut();
    pf_edge_ref_pool = null_mut();
    pf_grid_cell_pool = null_mut();
    pf_grid_row_pool = null_mut();
    core::ptr::write_bytes(addr_of_mut!(pf_graphs) as *mut u8, 0, size_of::<[[pf_graph; PF_MAX_LAYERS]; PF_NUM_SIZES]>());
    core::ptr::write_bytes(addr_of_mut!(pf_layer_links) as *mut u8, 0, size_of::<[u32; PF_MAX_LAYERS]>());
    path_assets_atexit_pathfinding();
}

/// 0x49d9f0 pathfinding_free_graph. Nothing is freed: the arrays live in level_mempool.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_pathfinding_free_graph() {
    count(C_PATHFINDING_FREE_GRAPH);
    if pf_node_count != 0 && !pf_nodes.is_null() {
        pf_nodes = null_mut();
        pf_node_count = 0;
    }
    if pf_edge_count != 0 && !pf_edges.is_null() {
        pf_edges = null_mut();
        pf_edge_count = 0;
    }
    pf_border_edges = null_mut();
    pf_border_edge_count = 0;
    if pf_wall_count != 0 {
        pf_walls = null_mut();
        pf_wall_count = 0;
    }
    pf_word_pool = null_mut();
    pf_cell_pool = null_mut();
    pf_vis_node_pool = null_mut();
    pf_link_pool = null_mut();
    pf_pool_9c0 = null_mut();
    pf_bsp_pool = null_mut();
    pf_dword_pool = null_mut();
    pf_edge_ref_pool = null_mut();
    pf_grid_cell_pool = null_mut();
    pf_grid_row_pool = null_mut();
    pf_word_pool_remaining = 0;
    pf_cell_pool_remaining = 0;
    pf_vis_node_pool_remaining = 0;
    pf_link_pool_remaining = 0;
    pf_unused_count_c90 = 0;
    pf_bsp_pool_remaining = 0;
    pf_edge_ref_pool_remaining = 0;
    pf_region_pool_remaining = 0;
    pf_row_pool_remaining = 0;
    core::ptr::write_bytes(addr_of_mut!(pf_graphs) as *mut u8, 0, size_of::<[[pf_graph; PF_MAX_LAYERS]; PF_NUM_SIZES]>());
    core::ptr::write_bytes(addr_of_mut!(pf_layer_links) as *mut u8, 0, size_of::<[u32; PF_MAX_LAYERS]>());
    path_assets_avoid_seglists_clear_refs();
}

// ===================================================================================================================
// game/characterinfo.cpp
// ===================================================================================================================

/// 0x4482a0 charinfo_load_script_anim
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_charinfo_load_script_anim(info: *mut c_void, name: *const c_char, path_id: c_int) -> c_int {
    count(C_CHARINFO_LOAD_SCRIPT_ANIM);
    if !cur_summon.is_null() && (*fld::<u32>(cur_summon, CH_FLAGS) & 0x800) != 0 {
        return -1;
    }
    if (game_flags & 0x80) == 0 {
        let mut store = MaybeUninit::<File>::uninit();
        let f = store.as_mut_ptr();
        file_objects_File_ctor(f);
        // (int)(f.size(name, path_id) * 1.2f): evaluated in double (the build's -ffp-eval-method=double), truncated
        let need = crate::glue::cvtt(path_assets_File_size(f, name, path_id) as f64 * (1.2f32 as f64));
        if summon_mempool.size.wrapping_sub(summon_mempool.offset) > need as u32 {
            path_assets_set_current_mempool(addr_of_mut!(summon_mempool));
        } else {
            path_assets_set_current_mempool(addr_of_mut!(level_mempool));
        }
        file_objects_File_dtor(f);
    }
    let alt = *fld::<*mut c_void>(info, CI_ALT_PARENT);
    let ca = if alt.is_null() {
        path_assets_ca_find_character(*fld::<*const c_char>(info, 0))
    } else {
        path_assets_ca_find_character(*fld::<*const c_char>(alt, 0))
    };
    path_assets_ca_lock_skeleton_count(ca);
    let m = path_assets_characterinfo_add_move();
    *fld::<*const c_char>(m, MI_ACTION) = path_assets_script_anim_pool_add(name);
    *fld::<*const c_char>(m, MI_ANIM_FILE) = path_assets_script_anim_pool_add(name);
    *fld::<i32>(m, MI_ANIM) = path_assets_ca_character_add_skeleton(ca, name, name, false, path_id, true, true);
    *fld::<i32>(m, MI_ANIM_CLASS) = 1;
    *fld::<i32>(m, MI_CATEGORY) = MOVE_TYPE_SCRIPT as i32;
    *fld::<i32>(m, MI_ID) = 0;
    *fld::<i32>(m, MI_VARIANT) = 0;
    for i in 0..3 {
        *fld::<i32>(m, MI_TRIGGERS + i * 8) = 0;
    }
    *fld::<*const c_char>(m, MI_SOUND) = core::ptr::null();
    *fld::<i32>(m, MI_SOUND + SR_HANDLE) = -1;
    *fld::<*const c_char>(m, MI_EFFECT) = core::ptr::null();
    let moves = fld::<*mut c_void>(info, CI_MOVES + MOVE_TYPE_SCRIPT * 8);
    *fld::<*mut c_void>(m, MI_NEXT) = *moves;
    *moves = m;
    let head = path_assets_living_list();
    let mut c = *fld::<*mut c_void>(head, CH_LIVE_NEXT);
    while c != head {
        let ci = *fld::<*mut c_void>(c, CH_INSTANCE);
        if *fld::<*mut c_void>(ci, INST_CHARACTER) == ca {
            path_assets_instance_reset_anims(ci, false);
            let anim = *fld::<i32>(m, MI_ANIM) as isize;
            *(*fld::<*mut f32>(ci, INST_WEIGHTS)).offset(anim) = 0.0;
            let character = *fld::<*mut c_void>(ci, INST_CHARACTER);
            let sk = *fld::<*mut c_void>(character, CA_SKELETONS + anim as usize * 8);
            *(*fld::<*mut i32>(ci, INST_TIMES)).offset(anim) = *fld::<i32>(sk, SK_START);
            path_assets_update_locomotion_anim(c);
        }
        c = *fld::<*mut c_void>(c, CH_LIVE_NEXT);
    }
    path_assets_set_current_mempool(null_mut());
    *fld::<i32>(m, MI_ANIM)
}
/// Character::flags (+0x320 in 32-bit; x64 asserted in path_assets_rust.h).
pub const CH_FLAGS: usize = 832;

// ===================================================================================================================
// game/unnamed_cutscene_0x434900.cpp: cutscene::load_files
// ===================================================================================================================

/// 0x434b40 cutscene::load_files (this = the cutscene object)
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_cutscene_load_files(this: *mut c_void, e: *mut c_void) -> bool {
    count(C_CUTSCENE_LOAD_FILES);
    let mut first: f32 = 0.0;
    if *fld::<i32>(this, CS_PATH_ID) < 0 {
        return false;
    }
    *fld::<i16>(this, CS_NUM_SEQUENCES) = 0;
    *fld::<i16>(this, CS_CUR_SEQUENCE) = -1;
    *fld::<i16>(this, CS_CUR_FADE_EVENT) = 0;
    path_assets_cutscene_camera_tracks_clear();
    let mut ix: c_int = 0;
    while ix < *fld::<i16>(e, CSE_NUM_CAMERAS) as c_int {
        let mut store = MaybeUninit::<File>::uninit();
        let f = store.as_mut_ptr();
        file_objects_File_ctor(f);
        let cam = *fld::<*const c_char>(e, CSE_CAMERAS + ix as usize * 8);
        if path_assets_File_open(f, cam, 1, path_assets_cutscene_path_id()) < 0 {
            file_objects_File_dtor(f);
            return false;
        }
        let ident = path_assets_File_read_int(f);
        if ident != 0x52435343 {
            path_assets_File_close(f);
            file_objects_File_dtor(f);
            return false;
        }
        let version = path_assets_File_read_int(f);
        if version < 0x20000 {
            path_assets_File_close(f);
            file_objects_File_dtor(f);
            return false;
        }
        path_assets_File_set_version(f, version);
        path_assets_File_read_float(f);
        path_assets_File_read_float(f);
        if ix == 0 {
            *fld::<f32>(this, CS_TIME_OFFSET) = first;
        }
        let num = path_assets_File_read_int(f);
        if num <= 0 {
            path_assets_File_close(f);
            file_objects_File_dtor(f);
            return false;
        }
        let nseq = *fld::<i16>(this, CS_NUM_SEQUENCES) as i32;
        for j in 0..num {
            let seq = fld::<c_void>(this, CS_SEQUENCES + ((nseq + j) as isize as usize).wrapping_mul(CSQ_SIZE));
            path_assets_cutscene_read_track(seq, f, first);
            first = *fld::<f32>(seq, CSQ_END);
        }
        if ix == *fld::<i16>(e, CSE_NUM_CAMERAS) as c_int - 1 {
            *fld::<f32>(this, CS_END_TIME) = first;
        }
        *fld::<i16>(this, CS_NUM_SEQUENCES) = (nseq + num) as i16;
        path_assets_File_close(f);
        file_objects_File_dtor(f);
        ix += 1;
    }
    true
}

// ===================================================================================================================
// game/unnamed_cutscene_script_0x4ed050.cpp: cutscene_script_load
// ===================================================================================================================

/// 0x4ed0f0 cutscene_script_load. The unused File is constructed first and destroyed last, as in the C++.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_cutscene_script_load(name: *const c_char) -> bool {
    count(C_CUTSCENE_SCRIPT_LOAD);
    let mut ustore = MaybeUninit::<File>::uninit();
    let unused = ustore.as_mut_ptr();
    file_objects_File_ctor(unused);
    let mut tstore = MaybeUninit::<TextFile>::uninit();
    let tf = tstore.as_mut_ptr();
    file_objects_TextFile_ctor(tf);
    let r = cutscene_script_load_body(tf, name);
    file_objects_TextFile_dtor(tf);
    file_objects_File_dtor(unused);
    r
}

unsafe fn cutscene_script_load_body(tf: *mut TextFile, name: *const c_char) -> bool {
    // filename[0x24] in the C++: a longer name overruns its frame there; here the buffer is larger and the event counted.
    let mut filename = [0 as c_char; 0x124];
    let mut level = [0 as c_char; 0x100];
    if name.is_null() || path_assets_cutscene_path_id() < 0 {
        return false;
    }
    if c_strlen(name) + 1 > 0x24 {
        count(C_EV_OVERFLOW);
    }
    if c_strlen(name) + 13 > filename.len() {
        return false;
    }
    strcpy(filename.as_mut_ptr(), name);
    if strstr(filename.as_ptr(), cs(b"_cscript.tbl\0")).is_null() {
        strcat(filename.as_mut_ptr(), cs(b"_cscript.tbl\0"));
    }
    path_assets_cutscene_script_unload();
    let err = file_objects_TextFile_Open(tf, filename.as_ptr(), path_scripts);
    if err != 0 {
        return false;
    }
    path_assets_TextFile_Expect(tf, cs(b"$Level: \0"));
    path_assets_TextFile_ParseString(tf, level.as_mut_ptr(), 0x100, b'"' as c_char, b'"' as c_char);
    if _stricmp(level.as_ptr(), path_assets_level_filename()) != 0 {
        return false;
    }
    path_assets_TextFile_Expect(tf, cs(b"#Navpoints\0"));
    if path_assets_TextFile_Accept(tf, cs(b"$Num navpoints:\0")) {
        path_assets_TextFile_ParseInt(tf);
    }
    cutscene_navpoint_count = 0;
    while !path_assets_TextFile_Accept(tf, cs(b"#Objects\0")) {
        let i = cutscene_navpoint_count;
        cutscene_navpoint_count += 1;
        path_assets_script_parse_navpoint(path_assets_navpoint_at(i), tf);
    }
    while path_assets_TextFile_Peek(tf, cs(b"$Name:\0")) {
        path_assets_script_parse_objects(tf, false);
    }
    path_assets_TextFile_Expect(tf, cs(b"#end\0"));
    path_assets_TextFile_Close(tf);
    // strcpy into the 0x24-byte name: the C++ overruns with a longer name; here at most 0x23 characters and counted
    let n = c_strlen(filename.as_ptr());
    let dst = addr_of_mut!(cutscene_script_name) as *mut c_char;
    let m = if n > 0x23 { count(C_EV_OVERFLOW); 0x23 } else { n };
    core::ptr::copy_nonoverlapping(filename.as_ptr(), dst, m);
    *dst.add(m) = 0;
    // the debug text "Cutscene script string pool usage: %d bytes" is formatted into a local and never shown
    path_assets_cutscene_script_stringpool_length();
    true
}

unsafe fn c_strlen(s: *const c_char) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}

// ===================================================================================================================
// game/unnamed_icam_0x410760.cpp: new_icam_load
// ===================================================================================================================

/// 0x410760 new_icam_load (table = new_icam_data, 0x3628 bytes, no pointers)
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_new_icam_load(table: *mut c_void, filename: *const c_char) {
    count(C_NEW_ICAM_LOAD);
    let mut tstore = MaybeUninit::<TextFile>::uninit();
    let tf = tstore.as_mut_ptr();
    file_objects_TextFile_ctor(tf);
    let mut name = [0 as c_char; 512];
    // strcpy into the 0x21-byte name field (never read): a longer name overruns into is_item in the C++, here too
    strcpy(fld::<c_char>(table, ICAM_FILENAME), filename);
    file_objects_TextFile_Open(tf, filename, path_tables);
    *fld::<i32>(table, 0) = 0;
    for section in 0..2 {
        while !path_assets_TextFile_Accept(tf, cs(b"#End\0")) {
            path_assets_TextFile_Expect(tf, cs(b"$Name:\0"));
            path_assets_TextFile_ParseString(tf, name.as_mut_ptr(), 0x1ff, b'"' as c_char, b'"' as c_char);
            path_assets_TextFile_Expect(tf, cs(b"$Offset:\0"));
            let ox = path_assets_TextFile_ParseFloat(tf);
            let oy = path_assets_TextFile_ParseFloat(tf);
            let oz = path_assets_TextFile_ParseFloat(tf);
            path_assets_TextFile_Expect(tf, cs(b"$PBH:\0"));
            let p = path_assets_TextFile_ParseFloat(tf);
            let b = path_assets_TextFile_ParseFloat(tf);
            let h = path_assets_TextFile_ParseFloat(tf);
            let cnt = *fld::<i32>(table, 0);
            if cnt < ICAM_MAX_ENTRIES {
                let idx = if section == 0 { path_assets_item_type_find(name.as_ptr()) } else { path_assets_charinfo_find_by_name(name.as_ptr()) };
                if idx >= 0 {
                    let c = cnt as usize;
                    *fld::<bool>(table, ICAM_IS_ITEM + c) = section == 0;
                    *fld::<u16>(table, ICAM_INDEX + c * 2) = idx as u16;
                    let o = fld::<f32>(table, ICAM_OFFSET + c * 12);
                    *o = ox;
                    *o.add(1) = oy;
                    *o.add(2) = oz;
                    let q = fld::<f32>(table, ICAM_PBH + c * 12);
                    *q = p;
                    *q.add(1) = if section == 0 && rs_path_assets_fault == 2 { h } else { b };
                    *q.add(2) = h;
                    *fld::<i32>(table, 0) = cnt + 1;
                }
                // the character section's "Unable to parse item" text goes to msg[64], never shown; a name longer
                // than 19 characters overruns it in the C++ (counted)
                else if section == 1 && c_strlen(name.as_ptr()) + 45 > 64 {
                    count(C_EV_OVERFLOW);
                }
            }
        }
    }
    path_assets_TextFile_Close(tf);
    file_objects_TextFile_dtor(tf);
}

// ===================================================================================================================
// vsdk/character.cpp: ca_character::add_skeleton, ca_load_preload_index
// ===================================================================================================================

/// 0x540970 ca_character::add_skeleton (this = the ca_character)
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_add_skeleton(this: *mut c_void, filename: *const c_char, name: *const c_char, is_state: bool,
                                                     unused: c_int, check_dup: bool, root_rotation: bool) -> c_int {
    count(C_ADD_SKELETON);
    ca_current_character = this;
    let num_anims = fld::<i32>(this, CA_NUM_ANIMS);
    if *num_anims == CA_MAX_SKELETONS {
        sprintf!(addr_of_mut!(string_buffer) as *mut c_char, cs(b"No more room for skeletons in character %s -- see allender\n\0"), this as *const c_char);
        vsdk_error(CHARACTER_CPP, 641, addr_of_mut!(string_buffer) as *const c_char);
    }
    if check_dup {
        let mut i = 0;
        while i < *num_anims {
            let s = *fld::<*mut c_void>(this, CA_SKELETONS + i as usize * 8);
            if _stricmp(fld::<c_char>(s, SK_FILENAME), filename) == 0 {
                return i;
            }
            i += 1;
        }
    }
    let s = path_assets_skeleton_new(filename, name, is_state, unused, root_rotation);
    let mut rstore = MaybeUninit::<FileReader>::uninit();
    let reader = rstore.as_mut_ptr();
    file_objects_FileReader_ctor(reader);
    let mut fstore = MaybeUninit::<File>::uninit();
    let f = fstore.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut offset: c_int = 0;
    let mut size: c_int = 0;
    if ca_preload_loaded != 0 && path_assets_ca_preload_find(filename, &mut offset, &mut size) != 0 && size < CA_PRELOAD_DATA_SIZE {
        path_assets_FileReader_attach_memory(reader, (addr_of_mut!(ca_preload_data) as *mut u8).offset(offset as isize) as *mut c_void, size);
        path_assets_skeleton_read(s, reader, filename, PATH_ANY);
    } else if path_assets_File_open(f, filename, 1, PATH_ANY) == 0 {
        path_assets_FileReader_attach_file(reader, f);
        path_assets_skeleton_read(s, reader, filename, PATH_ANY);
        path_assets_File_close(f);
    } else {
        let mut buf = [0 as c_char; 0x80 + 0x200];
        sprintf!(buf.as_mut_ptr(), cs(b"Error opening : %s\n\0"), filename);
        vsdk_error(CHARACTER_CPP, 692, buf.as_ptr());
    }
    let n = *num_anims;
    *fld::<*mut c_void>(this, CA_SKELETONS + n as usize * 8) = s;
    *num_anims += 1;
    let i = *num_anims - 1;
    file_objects_File_dtor(f);
    i
}

/// 0x541790 ca_load_preload_index. Neither the entry count (70 slots) nor the size (1 MB) is checked, as in the C++.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_ca_load_preload_index(name: *const c_char) {
    count(C_CA_LOAD_PRELOAD_INDEX);
    let mut fstore = MaybeUninit::<File>::uninit();
    let f = fstore.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut buf = [0 as c_char; 0x80];
    if path_assets_File_open(f, name, 1, PATH_ANY) == 0 {
        path_assets_File_read_int(f);
        path_assets_File_read_int(f);
        ca_preload_count = path_assets_File_read_int(f);
        ca_preload_size = path_assets_File_read_int(f);
        let offs = path_assets_ca_preload_offsets();
        let sizes = path_assets_ca_preload_sizes();
        let mut i = 0;
        while i < ca_preload_count {
            path_assets_File_read(f, buf.as_mut_ptr() as *mut c_void, 0x40);
            *offs.offset(i as isize) = path_assets_File_read_int(f);
            *sizes.offset(i as isize) = path_assets_File_read_int(f);
            i += 1;
        }
        path_assets_File_seek(f, 0, 0);
        path_assets_File_read(f, addr_of_mut!(ca_preload_data) as *mut c_void, ca_preload_size);
        ca_preload_loaded = 1;
        path_assets_File_close(f);
    }
    // else: "Error opening : %s" is formatted into buf and dropped
    file_objects_File_dtor(f);
}

// ===================================================================================================================
// vsdk/effect_mem.cpp: effects_load_bases, effect_base_read
// ===================================================================================================================

/// 0x51c8b0 effect_base_read
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_effect_base_read(index: u32, out_nodes: *mut c_int, out_table_size: *mut c_int,
                                                         out_size: *mut c_int, out_version: *mut c_int) {
    count(C_EFFECT_BASE_READ);
    if index < effects_num_bases as u32 {
        let b = addr_of_mut!(effect_bases[index as usize]);
        let mut fstore = MaybeUninit::<File>::uninit();
        let f = fstore.as_mut_ptr();
        file_objects_File_ctor(f);
        let mut hdr = MaybeUninit::<effect_base>::uninit();
        if path_assets_File_open(f, (*b).name as usize as *const c_char, 1, PATH_ANY) != 0 {
            file_objects_File_dtor(f);
            return;
        }
        if path_assets_File_read(f, hdr.as_mut_ptr() as *mut c_void, size_of::<effect_base>() as c_int) != size_of::<effect_base>() as c_int {
            file_objects_File_dtor(f);
            return;
        }
        let h = hdr.assume_init_ref();
        (*b).num_nodes = h.num_nodes;
        *out_nodes = h.num_nodes as c_int;
        (*b).table_size = h.table_size;
        *out_table_size = h.table_size;
        let size = h.bits & 0x7fffff;
        (*b).bits = ((*b).bits & !0x7fffff) | size;
        *out_size = size as c_int;
        (*b).version = h.version;
        *out_version = h.version as c_int;
        file_objects_File_dtor(f);
    }
}

/// 0x51cf60 effects_load_bases. Returns -1 (File destructor only, no close) when a parse fails.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_effects_load_bases() -> c_int {
    count(C_EFFECTS_LOAD_BASES);
    // the five memsets, effects_name_order = 0..439 (unit statics: done by the unit's accessor), the pool's Init
    path_assets_effects_reset_statics();
    path_assets_effects_string_pool_init();
    path_assets_effects_init_pools();
    effects_num_bases = 0;

    let mut fstore = MaybeUninit::<File>::uninit();
    let f = fstore.as_mut_ptr();
    file_objects_File_ctor(f);
    let r = effects_load_bases_body(f);
    file_objects_File_dtor(f);
    r
}

unsafe fn effects_load_bases_body(f: *mut File) -> c_int {
    let mut num: u32;
    let mut category: c_int = 0;
    let mut line: c_int;
    let mut name = [0 as c_char; 0x2c];
    // MAX_ARR_NAMES + 1: the parser can write one more (effect_mem.h), as the C++'s neighbouring frame absorbs it
    let mut names = [[0 as c_char; ARR_NAME_LEN]; MAX_ARR_NAMES + 1];

    if path_assets_File_open(f, cs(b"effects.arr\0"), 1, PATH_ANY) != 0 {
        return -1;
    }
    line = 0;
    while !path_assets_File_eof(f) {
        num = 0; // D24701: category is not reset per line
        if path_assets_effects_parse_arr_line(f, &mut line, name.as_mut_ptr(), &mut category, &mut num, names.as_mut_ptr()) != 0 {
            return -1;
        }
        let mut found: i32 = -1;
        let mut i: u32 = 0;
        while i < effects_num_bases as u32 {
            let b = addr_of_mut!(effect_bases[i as usize]);
            if _stricmp((*b).name as usize as *const c_char, name.as_ptr()) == 0 {
                found = i as i32;
                let cat = ((*b).bits >> 27) & 7;
                if category != cat as c_int {
                    category = cat as c_int;
                }
            }
            i += 1;
        }
        if found < 0 {
            if effects_num_bases as u32 >= MAX_EFFECT_BASES {
                return -1;
            }
            found = effects_num_bases;
            let b = addr_of_mut!(effect_bases[found as usize]);
            (*b).name = path_assets_effects_add_unique(name.as_ptr()) as usize as u32;
            // category (bits 27-29), resident (31), data, level (23), bitmaps_pending (24)
            (*b).bits = ((*b).bits & 0x47ffffff) | (((category as u32) & 7) << 27);
            (*b).data = 0;
            (*b).bits &= 0xfe7fffff;
            effects_num_bases += 1;
        }
        let mut i: u32 = 0;
        while i < num {
            let ii = (i as usize).min(MAX_ARR_NAMES);
            if (i as usize) > MAX_ARR_NAMES {
                count(C_EV_OVERFLOW);
            }
            let mut j: i32 = 0;
            while j < i as i32 {
                _stricmp(effect_base_names[(j as usize).min(MAX_EFFECT_NAMES as usize - 1)], names[ii].as_ptr());
                j += 1;
            }
            if effects_num_names as u32 >= MAX_EFFECT_NAMES {
                vsdk_error(EFFECT_MEM_CPP, 1783, cs(b"Too many effects! MAX_EFFECT_BASES needs to be increased!\0"));
            }
            _strlwr(names[ii].as_mut_ptr());
            let k = effects_num_names as usize;
            effect_base_names[k] = path_assets_effects_add_unique(names[ii].as_ptr());
            effect_base_record_index[k] = found as u8;
            effect_base_slot[k] = 0xff;
            effects_num_names += 1;
            i += 1;
        }
    }
    path_assets_File_close(f);
    0
}

// ===================================================================================================================
// vsdk/gr_font.cpp: gr_font_read_file
// ===================================================================================================================

/// 0x508970 gr_font_read_file
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_gr_font_read_file(name: *const c_char, fo: *mut Font) -> bool {
    count(C_GR_FONT_READ_FILE);
    let mut fstore = MaybeUninit::<File>::uninit();
    let file = fstore.as_mut_ptr();
    file_objects_File_ctor(file);
    if path_assets_File_open(file, name, 1, PATH_ANY) < 0 {
        file_objects_File_dtor(file);
        return false;
    }
    // strcpy into filename[32]: a longer name overruns into signature in the C++ (and is then overwritten): kept
    strcpy((*fo).filename.as_mut_ptr(), name);
    (*fo).signature = path_assets_File_read_int(file);
    let version = path_assets_File_read_int(file);
    if version > 1 {
        vsdk_error(GR_FONT_CPP, 532, cs(b"Trying to read a newer font version than supported!!\n\0"));
    }
    if version < 1 {
        (*fo).format = FONT_FORMAT_ALPHA4;
    } else {
        (*fo).format = path_assets_File_read_uint(file) as i32;
    }
    (*fo).num_chars = path_assets_File_read_int(file);
    (*fo).first_ascii = path_assets_File_read_int(file);
    (*fo).default_spacing = path_assets_File_read_int(file);
    let h = path_assets_File_read_int(file);
    (*fo).height = h;
    (*fo).height2 = h;
    (*fo).num_kern_pairs = path_assets_File_read_int(file);
    if version < 1 {
        path_assets_File_read_int(file);
        path_assets_File_read_int(file);
    }
    (*fo).pixel_data_size = path_assets_File_read_int(file);

    if (*fo).num_kern_pairs != 0 {
        (*fo).kern_data = path_assets_operator_new_array(((*fo).num_kern_pairs.wrapping_mul(3)) as i64 as usize) as *mut u8;
        let mut i = 0;
        while i < (*fo).num_kern_pairs {
            let k = (*fo).kern_data.offset((i * 3) as isize);
            *k = path_assets_File_read_int8(file) as u8;
            *k.add(1) = path_assets_File_read_int8(file) as u8;
            path_assets_File_read(file, k.add(2) as *mut c_void, 1);
            i += 1;
        }
    } else {
        (*fo).kern_data = null_mut();
    }

    if (*fo).num_chars != 0 {
        (*fo).chars = new_array::<FontCharInfo>((*fo).num_chars);
        let mut i = 0;
        while i < (*fo).num_chars {
            let c = (*fo).chars.offset(i as isize);
            (*c).spacing = path_assets_File_read_int(file);
            (*c).width = path_assets_File_read_int(file);
            (*c).pixel_data_offset = path_assets_File_read_int(file);
            (*c).kerning_entry = path_assets_File_read_int16(file);
            (*c).user_data = path_assets_File_read_int16(file);
            i += 1;
        }
    } else {
        (*fo).chars = null_mut();
    }

    if (*fo).pixel_data_size != 0 {
        (*fo).pixel_data = path_assets_operator_new_array((*fo).pixel_data_size as i64 as usize) as *mut u8;
        path_assets_File_read(file, (*fo).pixel_data as *mut c_void, (*fo).pixel_data_size);
    } else {
        (*fo).pixel_data = null_mut();
    }

    if (*fo).format == FONT_FORMAT_PAL8 {
        (*fo).palette = new_array::<i32>(256);
        path_assets_File_read(file, (*fo).palette as *mut c_void, 0x400);
    }

    path_assets_File_close(file);
    file_objects_File_dtor(file);
    true
}

// ===================================================================================================================
// vsdk/skeleton.cpp: vim_load, vim_reload_bitmaps
// ===================================================================================================================

/// 0x543920 vim_load. The C++ frame: File, FileReader (trivial destructor), the name buffers.
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_vim_load(name: *const c_char, bm_arg: c_int) -> *mut c_void {
    count(C_VIM_LOAD);
    let mut fstore = MaybeUninit::<File>::uninit();
    let f = fstore.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut rstore = MaybeUninit::<FileReader>::uninit();
    let r = rstore.as_mut_ptr();
    file_objects_FileReader_ctor(r);
    let mut base = [0 as c_char; VIM_NAME_LEN + 0x200];
    let mut fname = [0 as c_char; VIM_NAME_LEN + 0x200];
    if c_strlen(name) >= VIM_NAME_LEN {
        count(C_EV_OVERFLOW);
    }
    path_assets_file_strip_ext(base.as_mut_ptr(), name);
    path_assets_file_change_ext(fname.as_mut_ptr(), base.as_ptr(), cs(b"vim\0"));
    printf!(cs(b"VIF LOADING : %s\n\0"), name);
    if path_assets_File_open(f, fname.as_ptr(), 1, PATH_ANY) != 0 {
        // "Unable to load vim: %s" is formatted into a local and dropped
        file_objects_File_dtor(f);
        return null_mut();
    }
    path_assets_FileReader_attach_file(r, f);
    let mesh = path_assets_vim_load_file(r, bm_arg);
    path_assets_File_close(f);
    file_objects_File_dtor(f);
    mesh
}

/// 0x543a80 vim_reload_bitmaps
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_vim_reload_bitmaps(name: *const c_char, mesh: *mut c_void) {
    count(C_VIM_RELOAD_BITMAPS);
    let mut fstore = MaybeUninit::<File>::uninit();
    let f = fstore.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut rstore = MaybeUninit::<FileReader>::uninit();
    let r = rstore.as_mut_ptr();
    file_objects_FileReader_ctor(r);
    let mut base = [0 as c_char; VIM_NAME_LEN + 0x200];
    let mut fname = [0 as c_char; VIM_NAME_LEN + 0x200];
    #[repr(C, align(8))]
    struct Hdr([u8; VIM_HEADER_SIZE]);
    let mut hstore = MaybeUninit::<Hdr>::uninit();
    let hdr = hstore.as_mut_ptr() as *mut c_void;
    // vim_header's constructor is empty: a short header leaves fields unwritten that vim_read copies (settled: both
    // sides start from zeros, the C++ under RUST_PATH_ASSETS || SETTLE_UNINIT)
    core::ptr::write_bytes(hdr as *mut u8, 0, VIM_HEADER_SIZE);
    if c_strlen(name) >= VIM_NAME_LEN {
        count(C_EV_OVERFLOW);
    }
    path_assets_file_strip_ext(base.as_mut_ptr(), name);
    path_assets_file_change_ext(fname.as_mut_ptr(), base.as_ptr(), cs(b"vim\0"));
    if path_assets_File_open(f, fname.as_ptr(), 1, PATH_ANY) == 0 {
        path_assets_FileReader_attach_file(r, f);
        path_assets_vim_read_header(r, hdr);
        path_assets_vim_read(r, mesh, 1, -1, hdr);
        path_assets_File_close(f);
    }
    file_objects_File_dtor(f);
}

// ===================================================================================================================
// vsdk/geom/vfx.h: vfx_face_uv_anim::relocate (inline)
// ===================================================================================================================

/// 0x564810 vfx_face_uv_anim::relocate: u[0], v[0], u[1], v[1], u[2], v[2] (the binary's order).
#[no_mangle]
pub unsafe extern "C" fn rs_path_assets_face_uv_anim_relocate(this: *mut c_void, base: *mut c_char) {
    count(C_FACE_UV_ANIM_RELOCATE);
    let ch = this as *mut vfx_channel;
    for i in 0..3 {
        path_assets_vfx_channel_relocate(ch.add(i), base);
        path_assets_vfx_channel_relocate(ch.add(3 + i), base);
    }
}
