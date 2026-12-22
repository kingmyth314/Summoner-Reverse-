//! The data of game/s3d.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPool {
    pub pool: *mut core::ffi::c_void,
    pub allocated: u8,
    pub max_length: i32,
    pub length: i32,
    pub count: i32,
}
const _: () = assert!(core::mem::size_of::<StringPool>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const _: () = assert!(core::mem::size_of::<vector3>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct s3d_level {
    pub flags: u8,
    pub _pad01: [u8; 3],
    pub version: i32,
    pub names: StringPool,
    pub filename: *mut core::ffi::c_void,
    pub num_geometry: i32,
    pub geometry: *mut core::ffi::c_void,
    pub num_meshes: i32,
    pub meshes: *mut core::ffi::c_void,
    pub num_vertex_sets: i32,
    pub vertex_sets: *mut core::ffi::c_void,
    pub num_navpoints: i32,
    pub navpoints: *mut core::ffi::c_void,
    pub num_named_paths: i32,
    pub named_paths: *mut core::ffi::c_void,
    pub num_lights: i32,
    pub lights: *mut core::ffi::c_void,
    pub num_vis_sets: i32,
    pub vis_sets: *mut core::ffi::c_void,
    pub num_color_records: i32,
    pub color_records: *mut core::ffi::c_void,
    pub num_door_records: i32,
    pub door_records: *mut core::ffi::c_void,
    pub door_names: *mut core::ffi::c_void,
    pub num_textured: i32,
    pub textured: *mut core::ffi::c_void,
    pub num_lightmaps: i32,
    pub num_textures: i32,
    pub lightmap_bms: *mut core::ffi::c_void,
    pub texture_bms: *mut core::ffi::c_void,
    pub texture_names_size: i32,
    pub texture_names: *mut core::ffi::c_void,
    pub _unk8c: i32,
    pub num_pool_faces: i32,
    pub num_pool_mesh_faces: i32,
    pub num_pool_vertices: i32,
    pub num_pool_normals: i32,
    pub num_pool_ints: i32,
    pub num_pool_bytes: i32,
    pub _unka8: i32,
    pub face_pool: *mut core::ffi::c_void,
    pub mesh_face_pool: *mut core::ffi::c_void,
    pub vertex_pool: *mut core::ffi::c_void,
    pub uv_pool: *mut core::ffi::c_void,
    pub int_pool: *mut core::ffi::c_void,
    pub normal_pool: *mut core::ffi::c_void,
    pub _unkc4: i32,
    pub short_pool: *mut core::ffi::c_void,
    pub byte_pool: *mut core::ffi::c_void,
    pub _unkd0: i32,
    pub ambient: vector3,
}
const _: () = assert!(core::mem::size_of::<s3d_level>() == 368);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mempool {
    pub destination: *mut core::ffi::c_void,
    pub size: u32,
    pub offset: u32,
    pub name: [u8; 16],
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct console_command {
    pub name: *mut core::ffi::c_void,
    pub description: *mut core::ffi::c_void,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 24);

// start-up: the implicit s3d_level constructor (StringPool::StringPool() on names) stores only zeros: the zero start value is it (data_c)
#[export_name = "level_s3d"]
pub static mut level_s3d: s3d_level = unsafe { core::mem::zeroed() };

// start-up: Mempool(level_mempool_buffer, POOL64(0x186a000), "level") = Copy (strcpy of the name, destination, size, offset 0): a constant start value (data_c)
#[export_name = "level_mempool"]
pub static mut level_mempool: Mempool = Mempool { destination: (&raw mut level_mempool_buffer) as *mut core::ffi::c_void, size: 0x186a000 * 2, offset: 0, name: *b"level\0\0\0\0\0\0\0\0\0\0\0" };

// BY HAND: start-up
#[export_name = "ccmd_test_meshes_on_load"]
pub static mut ccmd_test_meshes_on_load: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_load_lightmaps"]
pub static mut ccmd_load_lightmaps: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_p3d_files"]
pub static mut ccmd_p3d_files: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_lmap_reset"]
pub static mut ccmd_lmap_reset: console_command = unsafe { core::mem::zeroed() };

// BY HAND: start-up
#[export_name = "ccmd_lmap_off"]
pub static mut ccmd_lmap_off: console_command = unsafe { core::mem::zeroed() };

extern "C" {
    static mut level_mempool_buffer: [u8; 0x186a000 * 2];
}
