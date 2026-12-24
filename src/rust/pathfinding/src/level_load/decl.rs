//! The module level_load's mirrors of the C++ structures (64-bit layout; rust_level_load.cpp asserts the same numbers for
//! the C++) and its extern declarations.
use core::mem::{offset_of, size_of};

pub type File = u8;
pub type TextFile = u8;
pub type cstr = *const u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct quat(pub [f32; 4]);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct mat {
    pub rvec: v3,
    pub uvec: v3,
    pub fvec: v3,
}
#[repr(C)]
pub struct StringPool {
    pub pool: *mut u8,
    pub allocated: u8,
    pub max_length: i32,
    pub length: i32,
    pub count: i32,
}
#[repr(C)]
pub struct s3d_face {
    pub flags: u16,
    pub v: [u16; 3],
    pub normal: v3,
}
#[repr(C)]
pub struct s3d_box {
    pub mins: v3,
    pub maxs: v3,
}
#[repr(C)]
pub struct s3d_geom_block(pub [u64; 4]);
#[repr(C)]
pub struct s3d_geometry {
    pub name: *mut u8,
    pub _unk04: i32,
    pub num_vertices: i32,
    pub vertices: *mut v3,
    pub normals: *mut v3,
    pub uvs: *mut [f32; 2],
    pub _unk18: *mut i16,
    pub num_faces: i32,
    pub faces: *mut s3d_face,
    pub _unk24: v3,
    pub _unk30: f32,
    pub _unk34: i32,
    pub block: s3d_geom_block,
    pub _unk4c: *mut i32,
    pub _unk50: i32,
}
#[repr(C)]
pub struct s3d_vertex_set {
    pub count: i32,
    pub _unk04: i32,
    pub _unk08: [u8; 4],
    pub verts: *mut v3,
}
#[repr(C)]
pub struct s3d_navpoint {
    pub name: *mut u8,
    pub orient: mat,
    pub pos: v3,
}
#[repr(C)]
pub struct s3d_named_path {
    pub name: *mut u8,
    pub _unk04: i32,
    pub count: i32,
    pub points: *mut v3,
}
#[repr(C)]
pub struct s3d_light {
    pub ty: i32,
    pub orient: quat,
    pub pos: v3,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub intensity: f32,
    pub _unk30: f32,
    pub _unk34: f32,
    pub range_a: f32,
    pub range_b: f32,
    pub flags: i32,
    pub _unk44: f32,
    pub texture: i32,
}
#[repr(C)]
pub struct s3d_vis_set {
    pub name: cstr,
    pub count: u16,
    pub indices: *mut i32,
}
#[repr(C)]
pub struct s3d_color_record {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub _unk0c: i32,
}
#[repr(C)]
pub struct s3d_door_name {
    pub name: cstr,
    pub door: i32,
}
#[repr(C)]
pub struct s3d_textured_record {
    pub lobj: i32,
    pub scale_x: f32,
    pub scale_z: f32,
    pub amplitude: f32,
    pub period: f32,
    pub bm: i32,
    pub num_weights: u32,
    pub weights: *mut f32,
}
#[repr(C)]
pub struct lobj_face {
    pub texture: u16,
    pub _pad2: u16,
    /// `int lightmap : 24` (low), `int _unk7 : 8` (high)
    pub bits: u32,
}
#[repr(C)]
pub struct lobj {
    pub name: *mut u8,
    pub mesh: *mut s3d_geometry,
    pub flags: u32,
    pub faces: *mut lobj_face,
    pub lightmap_boxes: *mut s3d_box,
    pub pos: v3,
    pub orient: mat,
    pub centre: v3,
    pub bbox_min: v3,
    pub bbox_max: v3,
    pub vertex_rgb: *mut u8,
    pub layers: [i8; 4],
}
#[repr(C)]
pub struct sound_ref {
    pub name: cstr,
    pub handle: i32,
    pub params: [u8; 3],
    pub _pad: u8,
}
#[repr(C)]
pub struct door_info {
    pub lobj_index: i32,
    pub named_path: i16,
    pub _unk06: i16,
    pub _unk08: f32,
    pub closed_pos: v3,
    pub closed_orient: quat,
    pub open_pos: v3,
    pub open_orient: quat,
    pub timer: i32,
    pub _unk48: [f32; 3],
    pub state: u32,
    pub lock: f32,
    pub _unk5c: i32,
    pub open_sound: sound_ref,
    pub close_sound: sound_ref,
    pub _unk78: [u8; 0x14],
}
#[repr(C)]
pub struct s3d_level {
    pub flags: u8,
    pub _pad01: [u8; 3],
    pub version: i32,
    pub names: StringPool,
    pub filename: *mut u8,
    pub num_geometry: i32,
    pub geometry: *mut s3d_geometry,
    pub num_meshes: i32,
    pub meshes: *mut lobj,
    pub num_vertex_sets: i32,
    pub vertex_sets: *mut s3d_vertex_set,
    pub num_navpoints: i32,
    pub navpoints: *mut s3d_navpoint,
    pub num_named_paths: i32,
    pub named_paths: *mut s3d_named_path,
    pub num_lights: i32,
    pub lights: *mut s3d_light,
    pub num_vis_sets: i32,
    pub vis_sets: *mut s3d_vis_set,
    pub num_color_records: i32,
    pub color_records: *mut s3d_color_record,
    pub num_door_records: i32,
    pub door_records: *mut door_info,
    pub door_names: *mut s3d_door_name,
    pub num_textured: i32,
    pub textured: *mut s3d_textured_record,
    pub num_lightmaps: i32,
    pub num_textures: i32,
    pub lightmap_bms: *mut i32,
    pub texture_bms: *mut i32,
    pub texture_names_size: i32,
    pub texture_names: *mut u8,
    pub _unk8c: i32,
    pub num_pool_faces: i32,
    pub num_pool_mesh_faces: i32,
    pub num_pool_vertices: i32,
    pub num_pool_normals: i32,
    pub num_pool_ints: i32,
    pub num_pool_bytes: i32,
    pub _unka8: i32,
    pub face_pool: *mut s3d_face,
    pub mesh_face_pool: *mut lobj_face,
    pub vertex_pool: *mut v3,
    pub uv_pool: *mut [f32; 2],
    pub int_pool: *mut i32,
    pub normal_pool: *mut v3,
    pub _unkc4: i32,
    pub short_pool: *mut i16,
    pub byte_pool: *mut u8,
    pub _unkd0: i32,
    pub ambient: v3,
}
#[repr(C)]
pub struct Mempool {
    pub destination: *mut u8,
    pub size: u32,
    pub offset: u32,
    pub name: [u8; 16],
}
#[repr(C)]
pub struct alt_texture_set {
    pub name: [u8; 0x28],
    pub _unk28: [u8; 4],
    pub bitmaps: [i32; 15],
    pub count: u16,
    pub names: [[u8; 0x29]; 15],
}
/// file_find_node: {next, prev} of file_find_list, then the name
#[repr(C)]
pub struct file_find_node {
    pub next: *mut file_find_node,
    pub prev: *mut file_find_node,
    pub name: [u8; 0x28],
    pub attributes: i32,
    pub time: i64,
}
#[repr(C)]
pub struct TextFilePosition {
    pub line: i32,
    pub cursor: *mut u8,
}

macro_rules! layout {
    ($t:ty, $n:expr $(, $f:ident $o:expr)*) => {
        const _: () = assert!(size_of::<$t>() == $n $(&& offset_of!($t, $f) == $o)*);
    };
}
layout!(StringPool, 24);
layout!(s3d_face, 20);
layout!(s3d_box, 24);
layout!(s3d_geometry, 136, num_faces 48, _unk24 64, block 88, _unk4c 120, _unk50 128);
layout!(s3d_vertex_set, 24);
layout!(s3d_navpoint, 56);
layout!(s3d_named_path, 24);
layout!(s3d_light, 76);
layout!(s3d_vis_set, 24, count 8, indices 16);
layout!(s3d_color_record, 16);
layout!(s3d_door_name, 16);
layout!(s3d_textured_record, 40, weights 32);
layout!(lobj_face, 8);
layout!(lobj, 144, pos 40, vertex_rgb 128, layers 136);
layout!(door_info, 152, timer 68, _unk48 72, state 84, lock 88, _unk5c 92, open_sound 96, close_sound 112, _unk78 128);
layout!(s3d_level, 368, version 4, names 8, filename 32, num_geometry 40, num_meshes 56, meshes 64, texture_names 240,
    num_pool_faces 252, face_pool 280, byte_pool 344, ambient 356);
layout!(Mempool, 32, offset 12);
layout!(alt_texture_set, 0x2d4, bitmaps 0x2c, count 0x68, names 0x6a);
layout!(file_find_node, 72, name 16);
layout!(TextFilePosition, 16);

// ---- The C++'s data and calls -------------------------------------------------------------------------------------------
extern "C" {
    pub static mut level_s3d: s3d_level;
    pub static mut level_mempool: Mempool;
    pub static mut S3d_load_lightmaps: u8;
    pub static mut Test_meshes_on_load: u8;
    pub static mut P3D_files: u8;
    pub static mut s3d_version_flag: u8;
    pub static mut s3d_lightmaps_loaded: u8;
    pub static mut level_vis_base: s3d_vis_set;
    pub static mut level_vis_base_built: u8;
    pub static mut s3d_lightmap_buffer: [u8; 0x20000];
    pub static mut s3d_vertex_cursor: i32;
    pub static mut s3d_cursor_22c4384: i32;
    pub static mut s3d_normal_cursor: i32;
    pub static mut s3d_cursor_22e43b4: i32;
    pub static mut s3d_short_cursor: i32;
    pub static mut s3d_byte_cursor: i32;
    pub static mut s3d_uv_cursor: i32;
    pub static mut s3d_mesh_face_cursor: i32;
    pub static mut s3d_cursor_22e4414: i32;
    pub static mut s3d_face_cursor: i32;
    pub static mut s3d_int_cursor: i32;
    pub static mut level_s3d_mem: i32;
    pub static mut level_texture_mem: i32;
    pub static mut mem_bytes_allocated: i32;
    pub static path_maps_levels: i32;

    pub static mut alt_texture_lists: [*mut alt_texture_set; 256];
    pub static mut alt_texture_bases: [[u8; 0x21]; 256];
    pub static mut alt_texture_counts: [i32; 256];
    pub static mut num_alt_texture_bases: i32;

    pub static mut Gamewide_show_net_stats: u8;
    pub static mut Gamewide_show_framerate: u8;
    pub static mut Gamewide_show_gr_info: u8;
    pub static mut Gamewide_show_hud_info: u8;
    pub static mut Print_screen_as_targa: u8;
    pub static mut cursor_type: i32;
    pub static mut frame_last_mouse_x: i32;
    pub static mut frame_last_mouse_y: i32;
    pub static mut game_flags: i32;
    pub static mut cursor_url_bm: i32;
    pub static mut cursor_spot_walkto_bm: i32;
    pub static mut cursor_spot_target_bm: i32;
    pub static mut hud_loading_bm: i32;
    pub static mut cursor_spot_invalid_bm: i32;
    pub static mut cursor_target_bm: i32;
    pub static mut game_status_message: [u8; 128];
    pub static mut cursor_walk_bm: i32;
    pub static mut cursor_hover_bm: i32;
    pub static mut cursor_visible: u8;
    pub static mut frame_show_loading_icon: u8;
    pub static mut frame_debug_flag_5fc01e: u8;
    pub static mut game_pause_count: i32;
    pub static mut input_debug_key_used: u8;
    pub static mut input_debug_key_seen: u8;
    pub static mut player_input: [u32; 3];
    pub static mut string_buffer: [u8; 1];
    pub static arg_type: u32;
    pub static calling_a_command_function: i32;
    pub static doing_help_for_comand: i32;
    pub static checking_status_for_command: i32;
    pub static gameplay_no_render_60a630: i32;
    pub static font_small: i32;
    pub static path_root: i32;
    pub static resolution_index: i32;
    pub static mut game_mouse_z: i32;
    pub static mut gr_info_total_time: i32;
    pub static mut gr_info_point_rotation_time: i32;
    pub static mut gr_info_backface_time: i32;
    pub static mut gr_info_zsort_time: i32;
    pub static mut gr_info_smooth_lighting_time: i32;
    pub static mut gr_info_polygon_time: i32;
    pub static mut gr_info_everything_else_time: i32;
    pub static gr_rect_mode: u32;
    pub static gr_string_mode: u32;
    pub static gr_mode_ui_bitmap: u32;
    pub static gr_bitmap_wrap_mode: u32;

    // File (min_ver 0 and default 0 / the units' default objects, as every call here passes)
    pub fn level_load_f_open(f: *mut File, name: cstr) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_close")] pub fn level_load_f_close(f: *mut File) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_error")] pub fn level_load_f_error(f: *mut File) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_check_flags")] pub fn level_load_f_check_flags(f: *mut File, mask: i32) -> i32;
    pub fn level_load_f_check_version(f: *mut File, v: i32) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_get_version")] pub fn level_load_f_get_version(f: *mut File) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_set_version")] pub fn level_load_f_set_version(f: *mut File, v: i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_seek")] pub fn level_load_f_seek(f: *mut File, pos: i32, origin: i32) -> i32;
    pub fn level_load_f_read(f: *mut File, buf: *mut u8, len: i32) -> i32;
    pub fn level_load_f_read_int(f: *mut File) -> i32;
    pub fn level_load_f_read_int16(f: *mut File) -> i16;
    pub fn level_load_f_read_float(f: *mut File) -> f32;
    pub fn level_load_f_read_vector(f: *mut File, v: *mut v3);
    pub fn level_load_f_read_quaternion(f: *mut File, q: *mut quat);
    pub fn level_load_f_read_string_buf(f: *mut File, buf: *mut u8, max: i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_write_int")] pub fn level_load_f_write_int(f: *mut File, v: i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_write_quaternion")] pub fn level_load_f_write_quaternion(f: *mut File, q: *const quat);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_File_write_string")] pub fn level_load_f_write_string(f: *mut File, s: cstr, len: i32);
    pub fn level_load_f_sync_uint8(f: *mut File, v: *mut u8);
    pub fn level_load_f_sync_int16(f: *mut File, v: *mut i16);
    pub fn level_load_f_sync_uint16(f: *mut File, v: *mut u16);
    pub fn level_load_f_sync_int(f: *mut File, v: *mut i32);
    pub fn level_load_f_sync_uint(f: *mut File, v: *mut u32);
    pub fn level_load_f_sync_float(f: *mut File, v: *mut f32);
    pub fn level_load_f_sync_vector(f: *mut File, v: *mut v3);
    pub fn level_load_f_sync_quaternion(f: *mut File, q: *mut quat);
    pub fn level_load_f_sync_matrix(f: *mut File, m: *mut mat);
    pub fn level_load_f_sync_string_buf(f: *mut File, buf: *mut u8, size: i32);
    pub fn level_load_f_sync_bytes(f: *mut File, buf: *mut u8, len: i32);
    pub fn level_load_f_sync_vector_array(f: *mut File, v: *mut v3, n: i32);
    pub fn level_load_f_sync_pair_array(f: *mut File, v: *mut [f32; 2], n: i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vfile_file_sync_int16_array")] pub fn level_load_f_sync_int16_array(f: *mut File, v: *mut i16, n: i32);

    // Live in every mode
    pub fn level_load_r_set_pool(on: i32);
    pub fn level_load_r_pool_alloc(size: u32) -> *mut u8;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_files_sp_add")] pub fn level_load_r_names_add(p: *mut StringPool, s: cstr) -> *mut u8;
    pub fn level_load_r_geom_block_ctor(p: *mut s3d_geom_block);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_scene_effects_geom_block_read")] pub fn level_load_r_geom_block_read(p: *mut s3d_geom_block, f: *mut File);
    pub fn level_load_r_lobj_ctor(p: *mut lobj);
    pub fn level_load_r_lobj_get_layer(p: *mut lobj) -> i32;
    pub fn level_load_r_lobj_set_layer(p: *mut lobj, layer: i32);
    pub fn level_load_r_timer_ctor(p: *mut i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_mem_time_gt_invalidate")] pub fn level_load_r_timer_invalidate(p: *mut i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vq_perp")] pub fn level_load_r_perp(out: *mut v3, a: *const v3, b: *const v3, c: *const v3);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vq_v3_normalize")] pub fn level_load_r_normalize(v: *mut v3);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_vq_q_to_matrix_b")] pub fn level_load_r_quat_to_matrix(q: *const quat, m: *mut mat);
    pub fn level_load_r_quat_from_matrix(q: *mut quat, m: *const mat);
    pub fn level_load_r_bm_has_alpha(bm: i32) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_bitmaps_get_filename")] pub fn level_load_r_bm_get_filename(bm: i32) -> cstr;
    pub fn level_load_r_gr_mode() -> i32;
    pub fn level_load_r_sort_names(p: *mut s3d_door_name, n: i32);
    pub fn level_load_r_error(line: i32, msg: cstr) -> !;
    pub fn level_load_r_make_path(path: i32, name: cstr, out: *mut u8);
    pub fn level_load_r_status_showing() -> i32;
    pub fn level_load_r_format_fps(buf: *mut u8);
    pub fn level_load_r_mp_local(flags: *mut u32, ty: *mut i32) -> i32;

    // The text file of alt_textures_parse_table (live)
    pub fn level_load_t_open(tf: *mut TextFile, name: cstr) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_parse_strings_Close")] pub fn level_load_t_close(tf: *mut TextFile);
    pub fn level_load_t_accept(tf: *mut TextFile, s: cstr) -> i32;
    pub fn level_load_t_peek(tf: *mut TextFile, s: cstr) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_parse_strings_AtEnd")] pub fn level_load_t_at_end(tf: *mut TextFile) -> i32;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_parse_strings_Expect")] pub fn level_load_t_expect(tf: *mut TextFile, s: cstr);
    pub fn level_load_t_parse_string(tf: *mut TextFile, buf: *mut u8, size: i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_parse_strings_GetPosition")] pub fn level_load_t_get_position(tf: *mut TextFile, p: *mut TextFilePosition);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_parse_strings_SetPosition")] pub fn level_load_t_set_position(tf: *mut TextFile, p: *mut TextFilePosition);

    // The heap (the level pool while it is the current one)
    pub fn level_load_h_new_array(size: usize) -> *mut u8;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_allocators_new")] pub fn level_load_h_new(size: usize) -> *mut u8;
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_allocators_delete")] pub fn level_load_h_delete(p: *mut u8);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_files_sp_allocate")] pub fn level_load_h_names_allocate(p: *mut StringPool, n: i32);
    #[cfg_attr(feature = "retired_level_load", link_name = "rs_files_sp_release")] pub fn level_load_h_names_release(p: *mut StringPool);

    // The world
    pub fn level_load_w_effects_reset_level();
    pub fn level_load_w_progress_update(flags: i32) -> i32;
    pub fn level_load_w_bm_load(name: cstr, path: i32, flags: i32) -> i32;
    pub fn level_load_w_bm_create(format: i32, w: i32, h: i32, data: *mut u8, pal: *mut u8, a: i32) -> i32;
    pub fn level_load_w_gr_page_in(bm: i32, flags: i32);
    pub fn level_load_w_bm_get_data(bm: i32, data: *mut *mut u8, pal: *mut *mut u8) -> i32;
    pub fn level_load_w_bm_unlock(bm: i32);
    pub fn level_load_w_bm_release(bm: i32);
    pub fn level_load_w_level_add_navpoint(np: *mut s3d_navpoint) -> i32;
    pub fn level_load_w_printf(fmt: cstr, a: cstr);
    pub fn level_load_w_process_command(types: i32);
    pub fn level_load_w_print_to_console(s: cstr, flags: i32);
    pub fn level_load_w_file_find_files(list: *mut file_find_node, path: i32, pattern: cstr, flags: i32, cb: *mut u8);
    pub fn level_load_w_gr_screenshot(name: cstr, format: i32, path: i32);
    pub fn level_load_w_snd_pause_all(a: i32, b: i32);
    pub fn level_load_w_snd_unpause_all();
    pub fn level_load_w_IncrementPauseCounter();
    pub fn level_load_w_DecrementPauseCounter();
    pub fn level_load_w_increase_animation_pause_counter();
    pub fn level_load_w_decrease_animation_pause_counter();
    pub fn level_load_w_multi_set_netgame_state(now: i32);
    pub fn level_load_w_os_foreground() -> i32;
    pub fn level_load_w_os_poll();
    pub fn level_load_w_timer_wait(ms: i32);
    pub fn level_load_w_gr_set_alpha_test(on: i32);
    pub fn level_load_w_key_inkey() -> i32;
    pub fn level_load_w_key_get_press_count(key: i32) -> i32;
    pub fn level_load_w_mouse_was_pressed(b: i32) -> i32;
    pub fn level_load_w_gameseq_set_state(s: i32);
    pub fn level_load_w_gameseq_get_state() -> i32;
    pub fn level_load_w_mp_player_disconnected(reason: i32, quit: i32);
    pub fn level_load_w_key_flush();
    pub fn level_load_w_mouse_flush();
    pub fn level_load_w_ui_process(key: i32, flag: i32) -> i32;
    pub fn level_load_w_key_handler(f: *const u8, key: i32);
    pub fn level_load_w_gr_get_string_size(w: *mut i32, h: *mut i32, s: cstr, len: i32, font: i32);
    pub fn level_load_w_gr_get_font_height(font: i32) -> i32;
    pub fn level_load_w_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    pub fn level_load_w_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    pub fn level_load_w_gr_string(x: i32, y: i32, s: cstr, font: i32, mode: u32);
    pub fn level_load_w_gr_reset_clip();
    pub fn level_load_w_interface_get_screen() -> i32;
    pub fn level_load_w_gr_screen_width() -> i32;
    pub fn level_load_w_gr_screen_height() -> i32;
    pub fn level_load_w_mouse_get_pos(x: *mut i32, y: *mut i32, z: *mut i32);
    pub fn level_load_w_debug_noop_frame_end(a: i32, b: i32, c: i32);
    pub fn level_load_w_gr_flip();
    pub fn level_load_w_snd_do_frame();
    pub fn level_load_w_gr_bitmap(bm: i32, x: i32, y: i32, mode: u32);
    pub fn level_load_w_gr_bitmap_stretched(
        bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32,
    );
    pub fn level_load_w_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
}
