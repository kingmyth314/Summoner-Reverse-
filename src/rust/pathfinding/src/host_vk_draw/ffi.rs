//! What vk_b's units read and call of the game (C++ or its Rust ports, by the C++ names): the gr state, the OpenGL back end's
//! shared CPU state, the level and mesh work buffers, and the C++ helpers the C++ units call (mangled names, as clang emits them
//! for the declarations in vsdk/ and engine/ headers; llvm-nm of the C++ objects, 2026-12-22).
#![allow(non_upper_case_globals, dead_code)]

use core::ffi::{c_char, c_void};

pub use crate::levelrender::{Face, Geometry, Group, LevelLight, Lobj, LobjFace, Mat, Vertex as GrVertex, V2, V3};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// gr__Screen (vsdk/gr/gr.h), all 0xa8 bytes.
#[repr(C)]
pub struct Screen {
    pub signature: i32,
    pub max_w: i32,
    pub max_h: i32,
    pub mode: i32,
    pub window_mode: i32,
    pub dual_monitors: u8,
    _pad15: [u8; 3],
    pub aspect: f32,
    pub rowsize: i32,
    pub bits_per_pixel: i32,
    pub bytes_per_pixel: i32,
    pub far_zvalue: f32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub clip_width: i32,
    pub clip_height: i32,
    pub max_bitmap_w: i32,
    pub max_bitmap_h: i32,
    pub clip_left: i32,
    pub clip_right: i32,
    pub clip_top: i32,
    pub clip_bottom: i32,
    pub current_color: Color,
    pub current_bitmap: i32,
    pub current_bitmap_2: i32,
    pub fog_enabled: u8,
    pub fog_color: Color,
    _pad65: [u8; 3],
    pub fog_near: f32,
    pub fog_far: f32,
    pub fog_z_near: f32,
    pub fog_z_far: f32,
    pub fog_z_inv_range: f32,
    pub fog_alpha_near: f32,
    pub fog_alpha_far: f32,
    pub fog_alpha_inv_range: f32,
    pub fog_vertex_near: f32,
    pub fog_vertex_far: f32,
    pub tint_enabled: u8,
    _pad91: [u8; 3],
    pub tint_r: f32,
    pub tint_g: f32,
    pub tint_b: f32,
    pub vsync: u8,
    _pada1: [u8; 3],
    pub poly_arg_a4: i32,
}
const _: () = assert!(core::mem::size_of::<Screen>() == 0xa8);
const _: () = assert!(core::mem::offset_of!(Screen, offset_x) == 0x2c && core::mem::offset_of!(Screen, current_color) == 0x54);
const _: () = assert!(core::mem::offset_of!(Screen, fog_enabled) == 0x60 && core::mem::offset_of!(Screen, fog_color) == 0x61);
const _: () = assert!(core::mem::offset_of!(Screen, fog_near) == 0x68 && core::mem::offset_of!(Screen, fog_alpha_near) == 0x7c);
const _: () = assert!(core::mem::offset_of!(Screen, tint_enabled) == 0x90 && core::mem::offset_of!(Screen, tint_b) == 0x9c);
const _: () = assert!(core::mem::offset_of!(Screen, max_bitmap_w) == 0x3c && core::mem::offset_of!(Screen, clip_bottom) == 0x50);

/// s3d_level, the fields read here (levelrender.rs's mirror has them private): the lightmap and texture bitmap tables.
#[repr(C)]
pub struct Level {
    _a: [u8; 216],
    pub face_bitmaps: *const i32,
    pub texture_bms: *const i32,
}
const _: () = assert!(core::mem::offset_of!(Level, face_bitmaps) == 216 && core::mem::offset_of!(Level, texture_bms) == 224);

// The mesh records (64-bit layouts, as ca_mesh.rs asserts them; PTR32 fields are u32).
#[repr(C)]
pub struct Submesh {
    pub block: [u32; 6],
    pub unk18: i32,
    pub vertex_extra: u32,
    pub size0: u16,
    pub size1: u16,
    pub size2: u16,
    pub size3: u16,
    pub size4: u16,
    pub size5: u16,
    pub size6: u16,
    pub pad2e: u16,
}
#[repr(C)]
pub struct Vim {
    pub data_size: i32,
    pub data: u32,
    pub submeshes: u32,
    pub num_submeshes: u16,
    pub pad0e: u16,
    pub textures: [i32; 6],
    pub num_textures: i32,
    pub flags: i32,
    pub num_vertices: i32,
    pub unk34: i32,
    pub skin: [u8; 0x18],
    pub center: V3,
    pub radius: f32,
    pub tags: u32,
    pub num_tags: i32,
}
#[repr(C)]
pub struct M43 {
    pub m: [[f32; 3]; 4],
}
#[repr(C)]
pub struct Tri {
    pub v: [i32; 3],
    pub flags: i16,
    pub pad: i16,
}
const _: () = assert!(core::mem::size_of::<Submesh>() == 0x30 && core::mem::size_of::<Vim>() == 0x68);
const _: () = assert!(core::mem::size_of::<Tri>() == 0x10 && core::mem::size_of::<M43>() == 0x30);
pub const CI_SKIN: usize = 0x60;
pub const CI_ACTION_ANIM: usize = 0x70;
pub const CI_STATE_ANIM: usize = 0x74;
pub const CH_NUM_ANIMS: usize = 0x48;
pub const CH_SKELETONS: usize = 0x58;
pub const SK_NUM_MORPHS: usize = 0x94;
pub const LD_UNK08: usize = 0x08;
pub const LD_APPEARANCE: usize = 0x10;
pub const LD_TINT: usize = 0x1c;
pub const LD_MODEL_PREFIX: usize = 0x20;
pub const CA_MAX_MESH_VERTS: usize = 2000;
pub const CA_TRI_TWO_SIDED: i32 = 0x20;
pub const CA_SHADE_UNUSED_255: i32 = 0x437f0000;

pub const MAX_BITMAPS: usize = 0xaf0;
pub const BM_FORMAT_8_ALPHA: i32 = 2;
pub const BM_FORMAT_565: i32 = 3;
pub const BM_FORMAT_4444: i32 = 4;
pub const BM_FORMAT_1555: i32 = 5;
pub const BM_FORMAT_888: i32 = 6;
pub const BM_FORMAT_8888: i32 = 7;

pub const LEVELRENDER_MAX_VERTS: usize = 4000;
pub const LEVELRENDER_MAX_POLY_VERTS: usize = 4512;
pub const LEVELRENDER_MAX_INDICES: usize = 9000;
pub const LEVELRENDER_GL_BATCH_LIMIT: i32 = 4000;

extern "C" {
    pub static mut gr_screen: Screen;
    pub static mut gr_opengl_current_mode: u32;
    pub static mut gr_opengl_vertex_color: bool;
    pub static mut gr_opengl_vertex_alpha: bool;
    pub static mut gr_opengl_texture_u_scale: f32;
    pub static mut gr_opengl_texture_v_scale: f32;
    pub static gl_blend_add_one_one: i32;
    pub static gr_color_gamma_lut: [f32; 256];
    pub static gl_min_texture_w: i32;
    pub static gl_min_texture_h: i32;
    pub static mut gr_opengl_packed_pixels: i32;
    pub static mut gl_packed_pixels_supported: bool;
    pub static gr_depth_scale: f32;
    pub static Gr_3d_zmult: f32;
    pub static Gr_3d_zmax: f32;
    pub static gr_mode_lightmap_multitexture: u32;
    pub static gr_mode_level_alpha_add: u32;
    pub static gr_mode_mesh_alpha: u32;
    pub static gr_mode_flat_alpha: u32;
    pub static gr_view_pos: V3;
    pub static gr_view_matrix: Mat;
    pub static gr_projection_xmul: f32;
    pub static gr_projection_ymul: f32;
    pub static gr_far_clip_enabled: bool;
    pub static gr_far_clip_z: f32;

    // levelrender.cpp's (or its glue's) globals
    pub static levelrender_fan_tables: [*const i32; 9];
    pub static Small_mesh_threshold: f32;
    pub static level_s3d: Level;
    pub static mut levelrender_wave_vertices: [V3; 1];
    pub static mut levelrender_view_verts: [V3; LEVELRENDER_MAX_VERTS];
    pub static mut levelrender_gl_vert_lit: [u8; LEVELRENDER_MAX_VERTS];
    pub static mut levelrender_gl_vert_point_light: [u8; LEVELRENDER_MAX_VERTS];
    pub static mut levelrender_gl_texcoords0: [[f32; 4]; LEVELRENDER_MAX_POLY_VERTS];
    pub static mut levelrender_gl_texcoords1: [[f32; 4]; LEVELRENDER_MAX_POLY_VERTS];
    pub static mut levelrender_gl_color_array: [[u8; 4]; LEVELRENDER_MAX_POLY_VERTS];
    pub static mut levelrender_gl_vertex_array: [V3; LEVELRENDER_MAX_POLY_VERTS];
    pub static mut levelrender_gl_indices: [u16; LEVELRENDER_MAX_INDICES];

    // the character mesh unit's work buffers (vsdk/unnamed_ca_mesh_0x50af80.cpp)
    pub static mut ca_skin_positions: [V3; CA_MAX_MESH_VERTS];
    pub static mut ca_skin_normals: [V3; CA_MAX_MESH_VERTS];
    pub static mut ca_model_verts: [V3; 4000];
    pub static mut ca_gl_mesh_colors: [[u8; 4]; CA_MAX_MESH_VERTS];
    pub static mut ca_gl_mesh_texcoords: [[f32; 4]; CA_MAX_MESH_VERTS];
    pub static mut ca_vertex_done: [u8; CA_MAX_MESH_VERTS];
    pub static mut ca_morph_vertices: [V3; CA_MAX_MESH_VERTS];
    pub static ca_render_instance: *mut u8;
    pub static ca_render_character: *mut u8;
    pub static vfx_render_bitmap: i32;
    pub static vfx_render_alpha: u8;

    // [Debug] GrTrace (modern/gr_trace.cpp or traces_a's glue)
    pub static grt_on: i32;
    pub static mut grt_depth: i32;
}

// The C++ helpers (mangled names).
extern "C" {
    #[cfg_attr(not(feature = "retired_host_display"), link_name = "_Z14modern_ini_intPKcS0_i")] #[cfg_attr(feature = "retired_host_display", link_name = "rs_host_display_ini_int")]
    pub fn modern_ini_int(section: *const c_char, key: *const c_char, def: i32) -> i32;
    #[cfg_attr(not(feature = "retired_host_display"), link_name = "_Z14modern_ini_strPKcS0_S0_Pci")] #[cfg_attr(feature = "retired_host_display", link_name = "rs_host_display_ini_str")]
    pub fn modern_ini_str(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: i32);
    #[cfg(feature = "retired_host_display")] #[link_name = "rs_host_display_log"] pub fn modern_log(msg: *const c_char); // the C++ one formats; the only call passes a plain text
    #[cfg(not(feature = "retired_host_display"))] #[link_name = "_Z10modern_logPKcz"] pub fn modern_log(fmt: *const c_char, ...);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z17bm_get_dimensionsiPiS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_bitmaps_get_dimensions")] pub fn bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z7bm_lockiPPhS0_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_bitmaps_lock")] pub fn bm_lock(bm: i32, data: *mut *mut u8, palette: *mut *mut u8) -> i32;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z9bm_unlocki")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_bitmaps_unlock")] pub fn bm_unlock(bm: i32);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z18bm_get_mipmap_infoiPiS_S_S_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_bitmaps_get_mipmap_info")] pub fn bm_get_mipmap_info(bm: i32, w: *mut i32, h: *mut i32, num_pixels: *mut i32, levels: *mut i32);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z18bm_bytes_per_pixeli")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_bitmaps_bytes_per_pixel")] pub fn bm_bytes_per_pixel(format: i32) -> i32;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z20bm_get_current_framei")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_bitmaps_get_current_frame")] pub fn bm_get_current_frame(bm: i32) -> i32;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z19get_current_mempoolv")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_allocators_get_current_mempool")] pub fn get_current_mempool() -> *mut c_void;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z19set_current_mempoolP7Mempool")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_allocators_set_current_mempool")] pub fn set_current_mempool(pool: *mut c_void);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z22os_registry_read_dwordPKcS0_Pmm")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_files_reg_read_dword")] pub fn os_registry_read_dword(subkey: *const c_char, name: *const c_char, out: *mut u32, def: u32) -> i32;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z16gl_build_mipmapsiiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_build_mipmaps")] pub fn gl_build_mipmaps(format: i32, levels: i32, w: i32, h: i32, src: *mut u8, dst: *mut u8) -> *mut u8;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z25gl_convert_a8_to_rgba8888iiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_a8_to_rgba8888")] pub fn gl_convert_a8_to_rgba8888(th: i32, tw: i32, h: i32, w: i32, src: *mut u8, dst: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z24gl_convert_888_to_rgb888iiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_888_to_rgb888")] pub fn gl_convert_888_to_rgb888(th: i32, tw: i32, h: i32, w: i32, src: *mut u8, dst: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z27gl_convert_4444_to_rgba8888iiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_4444_to_rgba8888")] pub fn gl_convert_4444_to_rgba8888(th: i32, tw: i32, h: i32, w: i32, src: *mut u8, dst: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z27gl_convert_1555_to_rgba8888iiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_1555_to_rgba8888")] pub fn gl_convert_1555_to_rgba8888(th: i32, tw: i32, h: i32, w: i32, src: *mut u8, dst: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z24gl_convert_565_to_rgb888iiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_565_to_rgb888")] pub fn gl_convert_565_to_rgb888(th: i32, tw: i32, h: i32, w: i32, src: *mut u8, dst: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z27gl_convert_8888_to_rgba8888iiiiPhS_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_8888_to_rgba8888")] pub fn gl_convert_8888_to_rgba8888(th: i32, tw: i32, h: i32, w: i32, src: *mut u8, dst: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z23gr_opengl_apply_tint_glPh")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gl_backend_apply_tint")] pub fn gr_opengl_apply_tint_gl(rgb: *mut u8);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z20gr_scale_by_far_clipf")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gr3d_scale_by_far_clip")] pub fn gr_scale_by_far_clip(f: f32) -> f32;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z22gr_check_normal_facingPK7vector3S1_")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gr3d_check_normal_facing")] pub fn gr_check_normal_facing(normal: *const V3, point: *const V3) -> bool;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_ZN7vector36rotateERK6matrix")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_vq_v3_rotate")] pub fn vector3_rotate(this: *mut V3, m: *const Mat);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_ZN7vector38unrotateERK6matrix")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_vq_v3_unrotate")] pub fn vector3_unrotate(this: *mut V3, m: *const Mat);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_ZN7vector39normalizeEv")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_vq_v3_normalize")] pub fn vector3_normalize(this: *mut V3);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z21levelrender_wave_lobjP4lobjP7vector3")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_levelrender_wave_lobj")] pub fn levelrender_wave_lobj(l: *const Lobj, out: *mut V3);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z28levelrender_sum_point_lightsP7vector3PKS_S2_iPP8gr_light")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_levelrender_sum_point_lights")] pub fn levelrender_sum_point_lights(out: *mut V3, pos: *const V3, normal: *const V3, count: i32, lights: *mut *mut c_void) -> i32;
    #[link_name = "_Z30levelrender_face_vertex_colorsP4lobjP8s3d_faceiPfPhP7vector3PiS6_i"]
    pub fn levelrender_face_vertex_colors(
        l: *const Lobj, face: *const Face, unused: i32, lightmap_uv: *mut f32, codes: *mut u8, verts: *mut V3, n: *mut i32,
        colors: *mut V3, lit: i32,
    ) -> *mut *mut GrVertex;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z17gr_start_instancePK7vector3PK6matrixi")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gr3d_start_instance")] pub fn gr_start_instance(pos: *const V3, orient: *const Mat, lighting: i32);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z16gr_stop_instancev")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_gr3d_stop_instance")] pub fn gr_stop_instance();
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z21lights_select_nearestiPK7vector3f")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_lights_select_nearest")] pub fn lights_select_nearest(a: i32, pos: *const V3, radius: f32) -> i32;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z26lights_transform_selectionv")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_lights_transform_selection")] pub fn lights_transform_selection();
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z20lights_pop_selectionv")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_lights_pop_selection")] pub fn lights_pop_selection();
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z21lights_shade_verticesPhS_S_PK7vector3S2_bbi")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_lights_shade_vertices")] pub fn lights_shade_vertices(r: *mut u8, g: *mut u8, b: *mut u8, pos: *const V3, n: *const V3, a: bool, b2: bool, c: i32);
    /// The game's operator new[] / delete[] (they allocate from the current memory pool): for the C++'s two new[] of the lane.
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Znay")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_allocators_new")] pub fn operator_new_array(n: u64) -> *mut c_void;
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_ZdaPv")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_allocators_delete_array")] pub fn operator_delete_array(p: *mut c_void);
    #[cfg_attr(not(feature = "retired_host_vk_draw"), link_name = "_Z24ca_render_morph_verticesP11vim_submesh")]
    #[cfg_attr(feature = "retired_host_vk_draw", link_name = "rs_ca_mesh_morph_vertices")] pub fn ca_render_morph_vertices(sm: *mut Submesh);
}

/// A NUL-terminated literal.
macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}
pub(crate) use cs;
