//! scene_effects: the C++ structures (the 64-bit build's layouts; the same numbers are asserted on the C++ side in
//! src/decomp/include/engine/rust/scene_effects_rust.h), the C++ globals and the glue's shims.

use core::mem::{offset_of, size_of};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mat {
    pub rvec: V3,
    pub uvec: V3,
    pub fvec: V3,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quat {
    pub v: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Plane {
    pub normal: V3,
    pub d: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Face {
    pub flags: u16,
    pub v: [u16; 3],
    pub normal: V3,
}
#[repr(C)]
pub struct GeomBlock {
    pub lists: *mut u16,
    pub nodes: *mut BspNode,
    pub num_nodes: u32,
    pub _unk0c: u32,
    pub num_lists: u32,
}
#[repr(C)]
pub struct Geometry {
    pub name: *const u8,
    pub _unk04: i32,
    pub num_vertices: i32,
    pub vertices: *const V3,
    pub normals: *const V3,
    pub uvs: *const V2,
    pub vertex_dup: *const i16,
    pub num_faces: i32,
    pub faces: *mut Face,
    pub _unk24: V3,
    pub radius: f32,
    pub _unk34: i32,
    pub block: GeomBlock,
}
#[repr(C)]
pub struct Lobj {
    pub name: *const u8,
    pub mesh: *mut Geometry,
    pub flags: u32,
    pub faces: *mut u8,
    pub lightmap_boxes: *mut u8,
    pub pos: V3,
    pub orient: Mat,
    pub centre: V3,
    pub bbox_min: V3,
    pub bbox_max: V3,
    pub vertex_rgb: *mut u8,
    pub layers: [i8; 4],
}
/// bits: nx 0-9, ny 10-19, nz 20-29, has_back 30, has_front 31; link: child 0-15, faces 16-30, face_list 31.
#[repr(C)]
pub struct BspNode {
    pub bits: u32,
    pub d: f32,
    pub link: u32,
}
// projector_record's flag word: bit 0 used, 1-3 num_planes, 4 inside, 5 shadow, 6-8 lobj_count
pub const P_USED: u32 = 1;
pub const P_PLANES: u32 = 0xe;
pub const P_INSIDE: u32 = 0x10;
pub const P_SHADOW: u32 = 0x20;
pub const P_LOBJS: u32 = 0x1c0;
pub const MAX_PLANES: u32 = 6;
#[repr(C)]
pub struct Projector {
    pub flags: u32,
    pub radius: f32,
    pub pos: V3,
    pub planes: [Plane; 6],
    pub local_pos: V3,
    pub local_planes: [Plane; 6],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowFrame {
    pub m0: Mat,
    pub v24: V3,
    pub f30: [f32; 3],
    pub m3c: Mat,
    pub i60: i32,
}
#[repr(C)]
pub struct ShadowRecord {
    pub base: Projector,
    pub lobj_list: [*mut Lobj; 7],
    pub _unkfc: [u8; 0x24],
    pub frame: ShadowFrame,
}
pub const S_FULL_ALPHA: u32 = 1;
pub const S_ACTIVE: u32 = 2;
pub const MAX_BLOB_SHADOWS: usize = 16;
#[repr(C)]
pub struct BlobShadow {
    pub pos: V3,
    pub orient: Mat,
    pub tan_fov: f32,
    pub near_dist: f32,
    pub far_dist: f32,
    pub bitmap: i32,
    pub flags: u32,
    pub local_pos: V3,
    pub local_orient: Mat,
    pub proj: ShadowRecord,
}
// decal_record's bit word: 0-28 lifetime, 29 clipped, 30 in_use, 31 lit
pub const D_LIFETIME: u32 = 0x1fff_ffff;
pub const D_CLIPPED: u32 = 1 << 29;
pub const D_IN_USE: u32 = 1 << 30;
pub const D_LIT: u32 = 1 << 31;
pub const MAX_DECALS: usize = 32;
#[repr(C)]
pub struct Decal {
    pub timer: i32,
    pub bitmap: i32,
    pub pos: V3,
    pub radius: f32,
    pub normal: V3,
    pub bits: u32,
    pub next: *mut Decal,
    pub prev: *mut Decal,
    pub colour: i32,
    pub depth: f32,
    pub proj: Projector,
    pub u_plane: i32,
    pub v_plane: i32,
    pub u_scale: f32,
    pub v_scale: f32,
}
#[repr(C)]
pub struct DecalNode {
    pub next: *mut DecalNode,
    pub prev: *mut DecalNode,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub sx: f32,
    pub sy: f32,
    pub sw: f32,
    pub codes: u8,
    pub flags: u8,
    pub attrs: u8,
    pub index: u8,
    pub u: f32,
    pub v: f32,
    pub u2: f32,
    pub v2: f32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
#[repr(C)]
pub struct DrawEntry {
    pub kind: i8,
    pub _unk01: i8,
    pub lobj: i16,
    pub depth: f32,
    pub dist: f32,
    pub object: *mut u8,
}
#[repr(C)]
pub struct DoorInfo {
    pub lobj_index: i32,
    pub named_path: i16,
    pub _unk06: i16,
    pub duration: f32,
    pub closed_pos: V3,
    pub closed_orient: Quat,
    pub open_pos: V3,
    pub open_orient: Quat,
    pub timer: i32,
    pub _unk48: [f32; 3],
    pub state: u32,
}
pub const MAX_SHADOW_ENTRIES: usize = 0xaf;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowEntry {
    pub name: [u8; 0x40],
    pub _unk40: i32,
    pub radius: f32,
    pub scale: f32,
    pub flags: u8,
    pub _pad4d: [u8; 3],
}
#[repr(C)]
pub struct LampGlow {
    pub pos: V3,
    pub size: f32,
    pub alpha: f32,
    pub _unk14: i32,
}
#[repr(C)]
pub struct Flake {
    pub pos: V3,
    pub dir: u8,
    pub _pad0d: [u8; 3],
}
pub const GRID: usize = 15;
pub const FLAKES: usize = 32;
pub const POOL_BLOCKS: usize = 100;
#[repr(C)]
pub struct SnowCell {
    pub x: i32,
    pub z: i32,
    pub flakes: *mut Flake,
}
#[repr(C)]
pub struct PfEdge {
    pub a: *const V2,
    pub b: *const V2,
    pub flags: u16,
    pub door: u8,
    pub _pad0b: u8,
    pub search_id: i32,
}
#[repr(C)]
pub struct PfWall {
    pub a: *const V2,
    pub b: *const V2,
    pub layer_a: i32,
    pub layer_b: i32,
    pub next: *mut PfWall,
}
#[repr(C)]
pub struct PfCell {
    pub num_edges: i32,
    pub edges: *const PfEdge,
    pub _unk08: i32,
    pub bounds: [f32; 4],
    pub next: *const PfCell,
}
#[repr(C)]
pub struct AvoidSeg {
    pub a: i16,
    pub b: i16,
    pub wall: *const PfEdge,
    pub side: i32,
    pub normal: V2,
}
#[repr(C)]
pub struct AvoidCorner {
    pub pos: V2,
    pub pushed: V2,
    pub offset: V2,
    pub node: [u64; 8], // the pf_vis_node, not read here
    pub offset_state: i32,
}
#[repr(C)]
pub struct AvoidSeglist {
    pub _unk00: i32,
    pub flags: u32,
    pub poly: i32,
    pub num_segs: i16,
    pub num_corners: i16,
    pub size: i32,
    pub layer: i32,
    pub segs: [AvoidSeg; 30],
    pub corners: [AvoidCorner; 30],
    pub bounds: [f32; 4],
}
/// level_s3d: only the level objects' count and array are read here.
#[repr(C)]
pub struct LevelS3d {
    pub _unk00: [u8; 56],
    pub num_meshes: i32,
    pub meshes: *mut Lobj,
}

const _: () = {
    assert!(size_of::<Face>() == 0x14 && size_of::<Vertex>() == 0x30 && size_of::<BspNode>() == 0xc);
    assert!(offset_of!(Geometry, vertices) == 16 && offset_of!(Geometry, num_faces) == 48 && offset_of!(Geometry, faces) == 56);
    assert!(offset_of!(Geometry, radius) == 76 && offset_of!(Geometry, block) == 88 && offset_of!(GeomBlock, num_lists) == 24);
    assert!(size_of::<Lobj>() == 144 && offset_of!(Lobj, mesh) == 8 && offset_of!(Lobj, flags) == 16);
    assert!(offset_of!(Lobj, pos) == 40 && offset_of!(Lobj, orient) == 52 && offset_of!(Lobj, centre) == 88);
    assert!(size_of::<Projector>() == 0xe0 && offset_of!(Projector, local_pos) == 0x74 && offset_of!(Projector, local_planes) == 0x80);
    assert!(size_of::<ShadowRecord>() == 0x1a0 && offset_of!(ShadowRecord, lobj_list) == 0xe0 && offset_of!(ShadowRecord, frame) == 0x13c);
    assert!(size_of::<BlobShadow>() == 0x218 && offset_of!(BlobShadow, local_pos) == 0x44 && offset_of!(BlobShadow, proj) == 0x78);
    assert!(size_of::<Decal>() == 0x130 && offset_of!(Decal, bits) == 0x24 && offset_of!(Decal, next) == 0x28 && offset_of!(Decal, proj) == 0x40);
    assert!(offset_of!(Decal, u_plane) == 0x120 && offset_of!(Decal, v_scale) == 0x12c);
    assert!(size_of::<DrawEntry>() == 24 && offset_of!(DrawEntry, dist) == 8 && offset_of!(DrawEntry, object) == 16);
    assert!(offset_of!(DoorInfo, open_pos) == 0x28 && offset_of!(DoorInfo, timer) == 0x44 && offset_of!(DoorInfo, state) == 0x54);
    assert!(size_of::<ShadowEntry>() == 0x50 && size_of::<LampGlow>() == 0x18 && size_of::<Flake>() == 0x10 && size_of::<SnowCell>() == 16);
    assert!(size_of::<PfEdge>() == 24 && size_of::<PfWall>() == 32 && size_of::<PfCell>() == 48 && offset_of!(PfCell, next) == 40);
    assert!(size_of::<AvoidSeg>() == 32 && size_of::<AvoidCorner>() == 96 && offset_of!(AvoidSeglist, corners) == 0x3d8);
    assert!(size_of::<AvoidSeglist>() == 0xf28 && offset_of!(LevelS3d, meshes) == 64);
};

extern "C" {
    // the units' data (static mut throughout: the C++ writes all of it)
    pub static mut obstacles_debug_size: i32;
    pub static mut obstacles_debug_follow: i32;
    pub static mut obstacles_debug_highlight: i32;
    pub static mut obstacles_debug_all_layers: i32;
    pub static mut obstacle_height_offset: f32;
    pub static mut obstacles_debug_axis_lines: i32;
    pub static mut num_blob_shadows: i32;
    pub static mut blob_shadows: [BlobShadow; MAX_BLOB_SHADOWS];
    pub static mut shadows_enabled: bool;
    pub static mut move_target_bm: i32;
    pub static mut shadow_anchor_height: f32;
    pub static mut shadow_fov: f32;
    pub static mut shadow_near: f32;
    pub static mut shadow_far: f32;
    pub static mut shadow_entries: [ShadowEntry; MAX_SHADOW_ENTRIES];
    pub static mut shadows_num_entries: i32;
    pub static mut shadow_bm: i32;
    pub static mut decal_nodes: [DecalNode; MAX_DECALS];
    pub static mut decal_records: [Decal; MAX_DECALS];
    pub static mut decal_verts: [Vertex; MAX_DECALS];
    pub static mut decal_free: *mut Decal;
    pub static mut decal_active: *mut Decal;
    pub static mut decal_age: *mut DecalNode;
    pub static mut decal_vert_ptrs: [*mut Vertex; MAX_DECALS];
    pub static mut lobj_face_marks: [u8; 0x2000];
    pub static mut lobj_face_mark_offsets: [i16; 8000];
    pub static mut lamp_glow_bitmap: i32;
    pub static mut lamp_glows: [LampGlow; 300];
    pub static mut lamp_glow_count: i32;
    pub static mut snow_grid_x: i32;
    pub static mut snow_grid_z: i32;
    pub static mut snow_cell_records: [[SnowCell; GRID]; GRID];
    pub static mut snow_offsets: [V3; FLAKES];
    pub static mut snow_camera_y: f32;
    pub static mut snow_reset_cells: bool;
    pub static mut snow_cells: [[*mut SnowCell; GRID]; GRID];
    pub static mut snow_cell_pool: [[Flake; FLAKES]; POOL_BLOCKS];
    pub static mut snow_base_y: f32;
    pub static mut snow_cell_used: [u8; 13];
    pub static mut snow_scroll_row: i32;
    pub static mut snow_scroll_accum: f32;
    pub static mut snow_active: bool;
    pub static mut Snow_enabled: bool;
    pub static mut Snow_render: bool;
    pub static mut snow_flake_bm: i32;
    // other units' data
    pub static mut level_s3d: LevelS3d;
    pub static mut levelrender_attach_count: i32;
    pub static mut levelrender_opaque_count: i32;
    pub static mut levelrender_sort_count: i32;
    pub static mut levelrender_attach_list: [*mut DrawEntry; 1];
    pub static mut levelrender_opaque_list: [*mut DrawEntry; 1];
    pub static mut levelrender_sort_list: [*mut DrawEntry; 1];
    pub static mut pf_walls: *const PfWall;
    pub static mut pf_wall_count: i32;
    pub static mut avoid_seglists: [AvoidSeglist; 14];
    pub static mut gr_mode_particle_alpha: u32;
    pub static mut gr_mode_shadow: u32;
    pub static mut gr_mode_lamp_glow: u32;
    pub static mut gr_mode_particle_additive: u32;
    pub static mut gr_line_3d_mode: u32;
    pub static mut calling_a_command_function: i32;
    pub static mut doing_help_for_comand: i32;
    pub static mut checking_status_for_command: i32;
    pub static mut command_argument_float: f32;
    pub static mut arg_type: u32;
    // the C library
    pub fn tanf(x: f32) -> f32;
    pub fn atanf(x: f32) -> f32;
    pub fn atan(x: f64) -> f64;
    pub fn sin(x: f64) -> f64;
    // the glue's shims
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_input_os_timer_wait")] pub fn scene_effects_cb_timer_wait(ms: i32);
    pub fn scene_effects_cb_hero(layer: *mut i32) -> *const V3;
    pub fn scene_effects_cb_pf_cells(size: i32, layer: i32) -> *const PfCell;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_avoidance_avoid_record_axis_at")] pub fn scene_effects_cb_avoid_axis(sl: *const AvoidSeglist, corner: i32) -> *const V2;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_vfx_lines_line_3d_world")] pub fn scene_effects_cb_line_3d_world(a: *const V3, b: *const V3, mode: u32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr2d_set_color")] pub fn scene_effects_cb_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr2d_set_texture")] pub fn scene_effects_cb_set_texture(bm: i32, bm2: i32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_console_saves_process_command")] pub fn scene_effects_cb_process_command(types: i32);
    pub fn scene_effects_cb_print(text: *const u8);
    pub fn scene_effects_cb_printf_ss(fmt: *const u8, a: *const u8, b: *const u8);
    pub fn scene_effects_cb_printf_f(fmt: *const u8, f: f32);
    pub fn scene_effects_cb_touches(n: i32, pts: *const V3, planes: *const Plane, num: i32) -> i32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_polygon_clip_to_planes")] pub fn scene_effects_cb_clip(n: i32, pts: *const V3, out: *mut V3, planes: *const Plane, num: i32) -> i32;
    pub fn scene_effects_cb_poly_begin();
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_poly_vertex")] pub fn scene_effects_cb_poly_vertex(v: *mut Vertex);
    pub fn scene_effects_cb_poly_texture(mode: u32, bm: i32, rgb: u8, a: u8);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_poly_uv")] pub fn scene_effects_cb_poly_uv(u: f32, v: f32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_poly_alpha")] pub fn scene_effects_cb_poly_alpha(a: u8);
    pub fn scene_effects_cb_poly_end();
    pub fn scene_effects_cb_rotate_vertex(v: *mut Vertex, p: *const V3);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_offset_point_depth")] pub fn scene_effects_cb_offset_depth(v: *mut Vertex, d: f32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_rotate_vertices")] pub fn scene_effects_cb_rotate_vertices(v: *mut Vertex, p: *const V3, n: i32);
    pub fn scene_effects_cb_poly(n: i32, verts: *mut *mut Vertex, mode: u32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_buf_flush")] pub fn scene_effects_cb_poly_flush();
    pub fn scene_effects_cb_bitmap_3d(pos: *mut V3, angle: f32, size: f32, mode: u32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_goals_doors_door_from_lobj")] pub fn scene_effects_cb_door_from_lobj(l: *mut Lobj) -> *mut DoorInfo;
    pub fn scene_effects_cb_two_stage_open(l: *mut Lobj) -> bool;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_mem_time_gt_GetElapsedTime")] pub fn scene_effects_cb_timer_elapsed(t: *mut i32) -> i32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_mem_time_gt_SetTimeout")] pub fn scene_effects_cb_timer_set(t: *mut i32, ms: i32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_vq_q_slerp")] pub fn scene_effects_cb_slerp(out: *mut Quat, a: *const Quat, b: *const Quat, t: f32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_vq_q_to_matrix_b")] pub fn scene_effects_cb_quat_to_matrix(q: *const Quat, m: *mut Mat);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_matrix_set_from_angles")] pub fn scene_effects_cb_matrix_from_angles(m: *mut Mat, p: f32, b: f32, h: f32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_render_scene_fog_get_far_current")] pub fn scene_effects_cb_fog_far() -> f32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_goals_doors_lobj_get_count")] pub fn scene_effects_cb_lobj_count() -> i32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_goals_doors_lobj_from_index")] pub fn scene_effects_cb_lobj_from_index(i: i32) -> *mut Lobj;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_game_misc_lobj_raycast")] pub fn scene_effects_cb_lobj_raycast(i: i32, ray: *mut u8, hit: *mut i32, clear: bool);
    pub fn scene_effects_cb_root_bone(c: *mut u8, pos: *mut V3, orient: *mut Mat);
    pub fn scene_effects_cb_char_pos(c: *mut u8) -> *const V3;
    pub fn scene_effects_cb_char_species(c: *mut u8) -> i32;
    pub fn scene_effects_cb_char_mode6(c: *mut u8) -> bool;
    pub fn scene_effects_cb_char_type(c: *mut u8) -> i32;
    pub fn scene_effects_cb_char_mesh_name(c: *mut u8) -> *const u8;
    pub fn scene_effects_cb_no_shadow(mesh: *const u8) -> bool;
    pub fn scene_effects_cb_shadow_sizes() -> i32;
    pub fn scene_effects_cb_stricmp(a: *const u8, b: *const u8) -> i32;
    pub fn scene_effects_cb_move_target(out: *mut V3) -> bool;
    pub fn scene_effects_cb_tf_open(tf: *mut u8) -> i32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_parse_strings_Expect")] pub fn scene_effects_cb_tf_expect(tf: *mut u8, s: *const u8);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_parse_strings_Accept")] pub fn scene_effects_cb_tf_accept(tf: *mut u8, s: *const u8) -> bool;
    pub fn scene_effects_cb_tf_string(tf: *mut u8, buf: *mut u8, size: i32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_parse_strings_ParseFloat")] pub fn scene_effects_cb_tf_float(tf: *mut u8) -> f32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_parse_strings_Close")] pub fn scene_effects_cb_tf_close(tf: *mut u8);
    pub fn scene_effects_cb_lights_select(pos: *const V3, radius: f32);
    pub fn scene_effects_cb_lights_shade(v: *mut Vertex, pos: *const V3, normal: *const V3, colour: i32);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_lights_pop_selection")] pub fn scene_effects_cb_lights_pop();
    pub fn scene_effects_cb_file_uint(f: *mut u8) -> u32;
    pub fn scene_effects_cb_file_read(f: *mut u8, buf: *mut u8, len: i32);
    pub fn scene_effects_cb_new_bytes(n: u32) -> *mut u8;
    pub fn scene_effects_cb_new_ushorts(n: u32) -> *mut u16;
    pub fn scene_effects_cb_bm_load(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_engine_misc_frand")] pub fn scene_effects_cb_frand() -> f32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_engine_misc_frand_range")] pub fn scene_effects_cb_frand_range(lo: f32, hi: f32) -> f32;
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_vq_v3_random_unit_vector")] pub fn scene_effects_cb_random_unit_vector(v: *mut V3);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_cull_bounding_box")] pub fn scene_effects_cb_cull_box(mins: *mut V3, maxs: *mut V3) -> bool;
    pub fn scene_effects_cb_view(pos: *mut V3, fvec: *mut V3);
    #[cfg_attr(feature = "retired_scene_effects", link_name = "rs_gr3d_get_view_fov")] pub fn scene_effects_cb_view_fov(h: *mut f32, v: *mut f32);
}
