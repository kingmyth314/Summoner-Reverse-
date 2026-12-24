//! Round 5 of the parallel Rust port (2026-12-15): the particle systems, three vsdk\geom objects of Sum.exe:
//! vsdk/unnamed_vfx_0x536950.cpp (the vfx object: instances, tags, the effect camera, the render state),
//! vsdk/unnamed_vfx_emitter_0x55ff00.cpp (the particle emitters) and vsdk/unnamed_vfx_mesh_0x562a30.cpp (the mesh
//! instances). Notes: src/rust/notes/vfx.md. Glue: src/decomp/modern/rust_vfx.cpp; header:
//! src/decomp/include/engine/rust/vfx_rust.h.
//!
//! As the 64-bit experimental build compiles the units (clang x64, `-ffp-eval-method=double`; read in its assembly,
//! 2026-12-15):
//! - every expression of more than one float operation is evaluated in double and rounded to float at the store, the
//!   argument, the cast or the return; constant expressions such as `1.0f / 15.0f`, `1.0f / 4800.0f`, `1.0f / 255.0f`
//!   and `1.0f / 16383.0f` are folded in double (the constant is the double quotient), except
//!   `INV_15` below;
//! - the inline vector3 operators round each component (one operation each: written in f32 here); the out-of-line
//!   vector, matrix and quaternion members (unrotate, rotate, normalize_safe, normalize, random_unit_vector,
//!   to_matrix_b, make_identity, the matrix43 members, quaternion_slerp) and the key channels, materials, lights,
//!   forces, dummies, cameras, vif records, bitmaps and gr_* calls are called through `vfx_cb_*` shims (their C++);
//! - `__ptr32` record pointers are `u32` here; indexing one is a 32-bit add (clang's `imul` + `add` of 32-bit
//!   registers), indexing a pointer cast to an ordinary one (the light tracks) is a 64-bit add of the sign-extended
//!   index;
//! - function arguments are evaluated left to right (the mingw target), which fixes the order of the rand draws.
//!
//! A ported function that calls another ported one calls the Rust directly, except where a trace-only function
//! (process, render_node, the renderers, init_nodes) calls a compared one: those go through the public C++ name, so
//! the check mode compares the inner call.

#![allow(clippy::missing_safety_doc)]
#![allow(non_upper_case_globals)]

// ---- The function table (the glue's fn_names, in this order) ------------------------------------------------------

pub const F_BASE_CLEAR: usize = 0;
pub const F_RELEASE_NODES: usize = 1;
pub const F_INIT_NODES: usize = 2;
pub const F_RELOCATE_NODE: usize = 3;
pub const F_LOAD_BITMAPS: usize = 4;
pub const F_INIT_VIS_FLAGS: usize = 5;
pub const F_PROCESS: usize = 6;
pub const F_STOP: usize = 7;
pub const F_IS_STOPPED: usize = 8;
pub const F_SET_STOPPED: usize = 9;
pub const F_DECODE_TAG: usize = 10;
pub const F_GET_NODE_NAME: usize = 11;
pub const F_GET_TAG_NAME: usize = 12;
pub const F_BIND_NODE: usize = 13;
pub const F_NODE_CAN_BIND: usize = 14;
pub const F_RESET_FLAGS: usize = 15;
pub const F_GET_NODE_TRANSFORM: usize = 16;
pub const F_GET_NODE_WORLD_TRANSFORM: usize = 17;
pub const F_FIND_TAG: usize = 18;
pub const F_GET_TAG_TRANSFORM: usize = 19;
pub const F_RENDER_NODE: usize = 20;
pub const F_GET_NUM_TAGS: usize = 21;
pub const F_PAGE_IN: usize = 22;
pub const F_GET_CAMERA: usize = 23;
pub const F_SETUP_RENDER_STATE: usize = 24;
pub const F_RENDER_STATE_RESET: usize = 25;
pub const F_GET_TIME_LEFT: usize = 26;
pub const F_EM_SPAWN: usize = 27;
pub const F_EM_INIT_PARTICLE: usize = 28;
pub const F_EM_APPLY_FORCES: usize = 29;
pub const F_EM_MOVE_PARTICLES: usize = 30;
pub const F_EMD_RELOCATE: usize = 31;
pub const F_EM_INIT: usize = 32;
pub const F_EM_GET_TRANSFORM: usize = 33;
pub const F_EM_UPDATE: usize = 34;
pub const F_EM_RENDER: usize = 35;
pub const F_CMD_DUMP_MESH_FRAMES: usize = 36;
pub const F_M_INIT: usize = 37;
pub const F_M_STUB_RET10: usize = 38;
pub const F_M_RENDER: usize = 39;
pub const F_M_RENDER_BILLBOARDS: usize = 40;
pub const F_M_UPDATE_FRAME: usize = 41;
pub const F_ND_RELOCATE: usize = 42;
pub const F_ND_LOAD_BITMAP: usize = 43;
pub const F_M_RENDER_MESH: usize = 44;
pub const F_COUNT: usize = 45;
// Event slots after the functions (the glue's report names them).
pub const E_NAME_LONG: usize = 45; // a tag name of 68 bytes or more copied into the 68-byte buffer (the C++ overflows too)
pub const C_COUNT: usize = 46;

rs_counters!(rs_vfx_counters, VfxCounters, C_COUNT);

// ---- The records (64-bit layout; vfx_rust.h asserts the same sizes and offsets on the C++ side) -------------------

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct M3 {
    pub r: V3,
    pub u: V3,
    pub f: V3,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Q4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct M43 {
    pub m: [[f32; 3]; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CQ {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}

/// vfx_instance (0x48).
#[repr(C)]
pub struct Inst {
    pub id_bits: u32,
    pub unk04: i32, // render_alpha: the low byte
    pub category: i32,
    pub elapsed: f32, // _unk0c
    pub time: f32,
    pub length: f32,
    pub nodes: u32,
    pub lights: u32,
    pub emitters: u32,
    pub insts21c: u32,
    pub rec2c_list: u32,
    pub rec4c_list: u32,
    pub pos: V3,
    pub unk3c: f32,
    pub next: u32,
    pub prev: u32,
}

/// vfx_base (0x58).
#[repr(C)]
pub struct Base {
    pub name: u32,
    pub num_nodes: i16,
    pub num_lights: i16,
    pub num_emitters: i16,
    pub num_rec2c: i16,
    pub num_rec4c: i16,
    pub num_cameras: i16,
    pub num_tags: i16,
    pub num_frames: i16,
    pub num_materials: i16,
    pub num_desc21c: i16,
    pub flags: i16,
    pub pad1a: i16,
    pub category: i32,
    pub node_descs: u32,
    pub light_tracks: u32,
    pub emitters: u32,
    pub descs21c: u32,
    pub dummies: u32,
    pub rec4c_table: u32,
    pub cameras: u32,
    pub tags: u32,
    pub unk40: u32,
    pub materials: u32,
    pub pos: V3,
    pub unk54: f32,
}

/// vfx_light_desc (0x30): only the fields the units touch.
#[repr(C)]
pub struct Light {
    pub owner: u32,
    pub w04: u32, // bone:23, slot:6 (signed, bits 23-28), on_bone bit 29, fixed bit 30, on bit 31
    pub pos: V3,
    pub offset: V3,
    pub rgb: [u8; 4],
    pub range: i16,
    pub pad26: i16,
    pub next: u32,
    pub prev: u32,
}

/// fx_rec98, the mesh instance (0x98).
#[repr(C)]
pub struct Rec98 {
    pub v00: V3,
    pub width: f32,
    pub height: f32,
    pub alpha: f32,
    pub ci: u32,
    pub w1c: u32, // tag:28, level bit 28, bound bit 29, placed bit 30, hidden bit 31
    pub v20: V3,
    pub m2c: M3,
    pub v50: V3,
    pub m5c: M3,
    pub v80: V3,
    pub glow: i32,
    pub next: u32,
    pub prev: u32,
}

/// fx_rec2c, the dummy state (0x2c).
#[repr(C)]
pub struct Rec2c {
    pub ci: u32,
    pub w04: u32, // tag:29, bound bit 29, placed bit 30, hidden bit 31
    pub v08: V3,
    pub q14: Q4,
    pub next: u32,
    pub prev: u32,
}

/// vfx_inst21c, the vif record (0xe8).
#[repr(C)]
pub struct Inst21c {
    pub pos: V3,
    pub orient: M3,
    pub emit_pos: V3,
    pub emit_orient: M3,
    pub time: f32,
    pub interval: f32,
    pub flags: u16,
    pub tag: u16,
    pub ci: u32,
    pub count: u16,
    pub num_live: u16,
    pub spawn_timer: f32,
    pub first: i32,
    pub particles: u32,
    pub live: [u8; 0x30],
    pub free: [u8; 0x30],
    pub next: u32,
    pub prev: u32,
}

/// fx_recb0, the emitter instance (0xb0).
#[repr(C)]
pub struct Recb0 {
    pub links: [u32; 3],
    pub flags: u32, // bit 0 stopped, bits 24-31 alpha
    pub w10: u32,   // tag:28, bound bit 28, placed bit 29, hidden bit 30, _bit31 bit 31
    pub ci: u32,
    pub time: f32,
    pub v1c: V3,
    pub m28: M3,
    pub v4c: V3,
    pub v58: V3,
    pub v64: V3,
    pub v70: V3,
    pub q7c: Q4,
    pub width: i16,
    pub depth: i16,
    pub size: i16,
    pub speed: i16,
    pub speed_var: i16,
    pub num_live: u16,
    pub unk98: u32,
    pub particles: u32,
    pub last_t: f32,
    pub spawn_accum: f32,
    pub next: u32,
    pub prev: u32,
}

/// fx_rec28, a particle (0x28).
#[repr(C)]
pub struct Rec28 {
    pub life: i16,
    pub lifetime: u16,
    pub angle: i16,
    pub pad06: i16,
    pub vel: V3,
    pub pos: V3,
    pub next: u32,
    pub prev: u32,
}

/// vfx_channel (0xc) and its vector / quaternion groups (opaque here: evaluated by the C++).
#[repr(C)]
pub struct Channel {
    pub data: u32,
    pub size: u16,
    pub base_value: i16,
    pub cursor: u16,
    pub frame_bits: u16,
}

/// vfx_emitter_desc (0xe8).
#[repr(C)]
pub struct EmDesc {
    pub name: u32,
    pub parent: u32,
    pub base: u32,
    pub links: [u32; 3],
    pub w18: u32, // num_links:31, _bit31
    pub w1c: i32, // num_particles: low 16 (signed), start_frame: high 16 (signed)
    pub frames: i32,
    pub rate: f32,
    pub vis_flags: u32, // shape:2 (signed), material:14 (signed), white 16, gravity 17, life_anim 18,
    // add_velocity 19, random_rot 20, _bit21, vis_tag 22, always_shown 23, flat 24
    pub size_fade_in: u8,
    pub size_fade_out: u8,
    pub alpha_fade_in: i16,
    pub alpha_fade_out: i16,
    pub stretch: i16,
    pub unk34: u32,
    pub w38: i32, // _bits38: low 16, end_frame: high 16 (signed)
    pub centre: V3,
    pub radius: f32,
    pub offset: [Channel; 3],
    pub orient: [Channel; 4],
    pub ch_a0: Channel,
    pub ch_ac: Channel,
    pub ch_b8: Channel,
    pub ch_c4: Channel,
    pub ch_d0: Channel,
    pub rate_ch: Channel,
}

impl EmDesc {
    #[inline(always)]
    fn num_links(&self) -> i32 {
        (self.w18 & 0x7fff_ffff) as i32
    }
    #[inline(always)]
    fn num_particles(&self) -> i32 {
        (self.w1c << 16) >> 16
    }
    #[inline(always)]
    fn start_frame(&self) -> i32 {
        self.w1c >> 16
    }
    #[inline(always)]
    fn end_frame(&self) -> i32 {
        self.w38 >> 16
    }
    #[inline(always)]
    fn shape(&self) -> i32 {
        ((self.vis_flags as i32) << 30) >> 30
    }
    #[inline(always)]
    fn material(&self) -> i32 {
        ((self.vis_flags as i32) << 16) >> 18
    }
    #[inline(always)]
    fn bit(&self, b: u32) -> bool {
        (self.vis_flags >> b) & 1 != 0
    }
}

/// vfx_tex_layer (0x14).
#[repr(C)]
pub struct TexLayer {
    pub bitmap: i32,
    pub name: u32,
    pub start: i32,
    pub rate: f32,
    pub mode: i32,
}

/// vfx_material (0x4c).
#[repr(C)]
pub struct Material {
    pub flags: u16,
    pub num34: u16,
    pub num44: u16,
    pub num48: u16,
    pub color: [u8; 3],
    pub unk0b: u8,
    pub layers: [TexLayer; 2],
    pub curve34: u32,
    pub name: u32,
    pub bitmap: i32,
    pub unk40: f32,
    pub curve44: u32,
    pub curve48: u32,
}

/// vfx_node_desc, the mesh descriptor (0xa8).
#[repr(C)]
pub struct NodeDesc {
    pub name: u32,
    pub parent: u32,
    pub base: u32,
    pub mesh_flags: u16, // bind_flags: the low byte
    pub num_frames: u16,
    pub num_verts: u16,
    pub num_faces: u16,
    pub num_materials: u16,
    pub num_vnormals: u16,
    pub flags: i32, // vis_flags: the low 16 bits
    pub pos: V3,
    pub glow_radius: f32,
    pub cull_radius: f32,
    pub start_time: f32,
    pub unk34: i32,
    pub faces: u32,
    pub materials: u32,
    pub vnormals: u32,
    pub frames_data: u32, // +0x44 BitArray
    pub frames_num_bytes: u32,
    pub frames_owned: u32,
    pub morph: u32,
    pub anim: u32,
    pub uv_anims: u32,
    pub vertices: u32,
    pub sprite: u32,
    pub face_uvs: u32,
    pub xform: u32,
    pub track: u32,
    pub rest_pos: V3,
    pub rest_rot: CQ,
    pub rest_scale: V3,
    pub unk90: i32,
    pub glow_name: u32,
    pub glow_bm: i32,
    pub line_axis: V3,
}

impl NodeDesc {
    #[inline(always)]
    fn vis(&self) -> u32 {
        (self.flags as u32) & 0xffff
    }
    #[inline(always)]
    fn is_billboard(&self) -> bool {
        self.vis() & (1 | 0x800) != 0
    }
}

const _: () = {
    assert!(core::mem::size_of::<V3>() == 0xc);
    assert!(core::mem::size_of::<M3>() == 0x24);
    assert!(core::mem::size_of::<M43>() == 0x30);
    assert!(core::mem::size_of::<Inst>() == 0x48);
    assert!(core::mem::size_of::<Base>() == 0x58);
    assert!(core::mem::size_of::<Light>() == 0x30);
    assert!(core::mem::size_of::<Rec98>() == 0x98);
    assert!(core::mem::size_of::<Rec2c>() == 0x2c);
    assert!(core::mem::size_of::<Inst21c>() == 0xe8);
    assert!(core::mem::size_of::<Recb0>() == 0xb0);
    assert!(core::mem::size_of::<Rec28>() == 0x28);
    assert!(core::mem::size_of::<EmDesc>() == 0xe8);
    assert!(core::mem::size_of::<Material>() == 0x4c);
    assert!(core::mem::size_of::<NodeDesc>() == 0xa8);
    assert!(core::mem::offset_of!(Recb0, q7c) == 0x7c);
    assert!(core::mem::offset_of!(Recb0, particles) == 0x9c);
    assert!(core::mem::offset_of!(EmDesc, offset) == 0x4c);
    assert!(core::mem::offset_of!(EmDesc, rate_ch) == 0xdc);
    assert!(core::mem::offset_of!(NodeDesc, rest_rot) == 0x7c);
    assert!(core::mem::offset_of!(NodeDesc, glow_name) == 0x94);
    assert!(core::mem::offset_of!(Material, curve48) == 0x48);
    assert!(core::mem::offset_of!(Rec98, m5c) == 0x5c);
    assert!(core::mem::offset_of!(Inst21c, ci) == 0x6c);
};

// Everything below calls the C++ (the shims, the game's globals): not in the crate's unit tests, which link no C++.
#[cfg(not(test))]
pub use game::*;
#[cfg(not(test))]
mod game {
use super::*;
use crate::glue::{ceil_i32, cvtt, floor_i32, sqrt_f64};
use core::ffi::c_void;

// ---- The C++ the units call (the shims are in modern/rust_vfx.cpp; the data is the C++'s) -------------------------

extern "C" {
    static mut vfx_active_instance: *mut c_void;
    static mut vfx_camera_pos: V3;
    static mut vfx_camera_orient: Q4;
    static mut vfx_render_alpha: u8;
    static mut vfx_render_value_b: u8;
    static mut vfx_render_flag: i32;
    static mut vfx_render_bitmap: i32;
    static mut vfx_render_blend: i32;
    static mut vfx_last_mesh_instance: *mut Rec98;
    static mut vfx_mesh_verts: [V3; 1820];
    static mut vfx_mesh_face_uvs: [[i16; 6]; 2200];
    static mut light_ambient_r: f32;
    static mut light_ambient_g: f32;
    static mut light_ambient_b: f32;
    static mut identity_matrix: M3;
    static mut Dump_mesh_frames: bool;

    // effect_mem, the instance records' methods of other units, the vif unit.
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_effect_mem_effect_get_base")] fn vfx_cb_get_base(id: i32) -> *mut Base;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_create_light")] fn vfx_cb_light_create(l: *mut Light, track: *mut c_void, no_light: bool);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_free_light")] fn vfx_cb_light_free(l: *mut Light);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_update_light")] fn vfx_cb_light_update(l: *mut Light, track: *mut c_void, t: f32, pos: *const V3, orient: *const M3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_dummy_reset")] fn vfx_cb_dummy_reset(d: *mut Rec2c);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_dummy_update")] fn vfx_cb_dummy_update(d: *mut Rec2c, desc: *mut c_void, t: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_vif_instantiate_level")] fn vfx_cb_vif_instantiate(desc: *mut c_void, level: bool) -> *mut Inst21c;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_vif_record_release")] fn vfx_cb_vif_release(rec: *mut Inst21c, desc: *mut c_void);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_vif_emitter_update")] fn vfx_cb_vif_update(rec: *mut Inst21c, desc: *mut c_void, flag: i32, pos: *const V3, orient: *const M3, unk0c: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_camera_get_transform")] fn vfx_cb_camera_get_transform(cam: *mut c_void, t: f32, pos: *mut V3, rot: *mut Q4) -> bool;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_attached_free")] fn vfx_cb_attached_light_free(slot: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr2d_page_in")] fn vfx_cb_gr_page_in(bm: i32, a: i32);
    // the public names of the ported functions (check mode compares these calls)
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_m_init")] fn vfx_cb_pub_node_init(m: *mut Rec98, desc: *mut NodeDesc);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_m_render")] fn vfx_cb_pub_node_render(m: *mut Rec98, desc: *mut NodeDesc, t: f32, pos: *const V3, orient: *const M3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_em_init")] fn vfx_cb_pub_em_init(e: *mut Recb0, desc: *mut EmDesc);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_em_update")] fn vfx_cb_pub_em_update(e: *mut Recb0, desc: *mut EmDesc, t: f32, pos: *const V3, orient: *const M3, wrapped: bool);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_em_render")] fn vfx_cb_pub_em_render(e: *mut Recb0, desc: *mut EmDesc, t: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_stop")] fn vfx_cb_pub_stop(vi: *mut Inst);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_emd_relocate")] fn vfx_cb_pub_emd_relocate(d: *mut EmDesc, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_nd_relocate")] fn vfx_cb_pub_nd_relocate(d: *mut NodeDesc, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_nd_load_bitmap")] fn vfx_cb_pub_nd_load_bitmap(d: *mut NodeDesc, flags: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_m_update_frame")] fn vfx_cb_pub_update_frame(m: *mut Rec98, desc: *mut NodeDesc, t: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_m_render_billboards")] fn vfx_cb_pub_render_billboards(m: *mut Rec98, desc: *mut NodeDesc, t: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_m_render_mesh")] fn vfx_cb_pub_render_mesh(m: *mut Rec98, desc: *mut NodeDesc, t: f32);
    // relocation and bitmaps of the other record kinds
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_reloc_ptr")] fn vfx_cb_reloc_ptr(p: *mut c_void, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_track_relocate")] fn vfx_cb_light_track_relocate(t: *mut c_void, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_vif_desc_relocate")] fn vfx_cb_desc21c_relocate(d: *mut c_void, header_base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_dummy_relocate")] fn vfx_cb_dummy_relocate(d: *mut c_void, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_force_relocate")] fn vfx_cb_force_relocate(d: *mut c_void, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_camera_relocate")] fn vfx_cb_camera_relocate(d: *mut c_void, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_tag_relocate")] fn vfx_cb_tag_relocate(d: *mut c_void, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_material_relocate")] fn vfx_cb_material_relocate(d: *mut Material, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_material_load_bitmaps")] fn vfx_cb_material_load_bitmaps(d: *mut Material, flags: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_vif_desc_load_bitmap")] fn vfx_cb_desc21c_load_bitmap(d: *mut c_void, flags: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_header_relocate")] fn vfx_cb_node_header_relocate(h: *mut c_void, header_base: *mut u8, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_vec_relocate")] fn vfx_cb_vec_channel_relocate(c: *mut c_void, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_quat_relocate")] fn vfx_cb_quat_channel_relocate(c: *mut c_void, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_path_assets_face_uv_anim_relocate")] fn vfx_cb_face_uv_anim_relocate(c: *mut c_void, base: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_track_relocate")] fn vfx_cb_anim_track_relocate(c: *mut c_void, base: *mut u8);
    // strings
    fn vfx_cb_strnicmp_vis(s: *const u8) -> i32;
    fn vfx_cb_stricmp(a: *const u8, b: *const u8) -> i32;
    fn vfx_cb_strcmp(a: *const u8, b: *const u8) -> i32;
    fn vfx_cb_strcpy(d: *mut u8, s: *const u8);
    fn vfx_cb_print_failed_tag(name: *const u8);
    // maths
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_v3_unrotate")] fn vfx_cb_v_unrotate(v: *mut V3, m: *const M3);
    fn vfx_cb_v_rotate(v: *mut V3, m: *const M3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_v3_normalize_safe")] fn vfx_cb_v_normalize_safe(v: *mut V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_v3_normalize")] fn vfx_cb_v_normalize(v: *mut V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_v3_random_unit_vector")] fn vfx_cb_v_random_unit_vector(v: *mut V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_v3_zero")] fn vfx_cb_v_zero(v: *mut V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_matrix_make_identity")] fn vfx_cb_m_make_identity(m: *mut M3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_q_to_matrix_b")] fn vfx_cb_q_to_matrix_b(q: *const Q4, m: *mut M3);
    fn vfx_cb_q_from_matrix_ptr(q: *mut Q4, m: *const M3);
    fn vfx_cb_q_from_matrix_ref(q: *mut Q4, m: *const M3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_q_slerp")] fn vfx_cb_q_slerp(out: *mut Q4, a: *const Q4, b: *const Q4, t: f32);
    fn vfx_cb_m43_bone(ci: *mut c_void, tag: i32, out: *mut M43);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_matrix43_get_rotation")] fn vfx_cb_m43_get_rotation(m: *const M43, out: *mut M3);
    fn vfx_cb_m43_from_pos_rot(out: *mut M43, pos: *const V3, rot: *const M3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_matrix43_set")] fn vfx_cb_m43_set(m: *mut M43, q: *const Q4, pos: *const V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_matrix43_set_product_4x4")] fn vfx_cb_m43_set_product(m: *mut M43, a: *const M43, b: *const M43);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_frand_range")] fn vfx_cb_frand_range(lo: f32, hi: f32) -> f32;
    fn vfx_cb_perlin_noise3(v: *const V3) -> f32;
    fn vfx_cb_exp(x: f64) -> f64;
    // the key channels, materials, bit arrays
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_channel_eval")] fn vfx_cb_ch_eval(c: *mut Channel, frame: i32) -> i16;
    fn vfx_cb_vec_ch_eval(c: *mut Channel, frame: i32, out: *mut V3);
    fn vfx_cb_quat_ch_eval(c: *mut Channel, frame: i32, out: *mut CQ);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_curve34")] fn vfx_cb_mat_curve34(m: *mut Material, t: f32) -> f32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_curve44")] fn vfx_cb_mat_curve44(m: *mut Material, t: f32) -> f32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_curve48")] fn vfx_cb_mat_curve48(m: *mut Material, t: f32) -> f32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_frame_bitmap")] fn vfx_cb_layer_frame_bitmap(l: *mut TexLayer, t: f32) -> i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_frame_bitmap_frac")] fn vfx_cb_layer_frame_bitmap_frac(l: *mut TexLayer, f: f32) -> i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_engine_misc_bitarray_get")] fn vfx_cb_bitarray_get(b: *mut c_void, bit: i32) -> i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_force_update")] fn vfx_cb_force_state_update(r: *mut c_void, f: *mut c_void, t: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vfx_lines_force_get_transform")] fn vfx_cb_force_state_get_transform(r: *mut c_void, f: *mut c_void, out: *mut ForceParams, t: f32);
    fn vfx_cb_track_num_keys(track: *mut c_void, which: i32) -> i32;
    fn vfx_cb_track_get_position(track: *mut c_void, t: i32, out: *mut V3);
    fn vfx_cb_track_get_rotation(track: *mut c_void, t: i32, out: *mut Q4);
    fn vfx_cb_track_get_scale(track: *mut c_void, t: i32, out: *mut V3);
    // drawing (modes by number: see the glue's vfx_cb_mode)
    fn vfx_cb_mode(which: i32) -> u32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_start_instance")] fn vfx_cb_gr_start_instance(pos: *const V3, orient: *const M3, a: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_stop_instance")] fn vfx_cb_gr_stop_instance();
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr2d_set_texture")] fn vfx_cb_gr_set_texture(bm: i32, a: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr2d_set_color")] fn vfx_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    fn vfx_cb_gr_bitmap_3d(pos: *mut V3, angle: f32, size: f32, mode: u32);
    fn vfx_cb_gr_bitmap_3d_oriented(pos: *const V3, angle: f32, w: f32, h: f32, mode: u32);
    fn vfx_cb_gr_line_quad_3d(p0: *const V3, p1: *const V3, w: f32, mode: u32);
    fn vfx_cb_gr_get_point_fog_value(a: i32, p: *const V3) -> i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_get_eye")] fn vfx_cb_gr_get_eye(pos: *mut V3, m: *mut M3);
    fn vfx_cb_gr_flat_triangle(va: *const V3, vb: *const V3, vc: *const V3, rgb: *const u8, a: u8, mode: u32);
    // the console
    fn vfx_cb_dump_mesh_frames_command(which: i32) -> i32;
}

/// vfx_force_params (0x2c).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ForceParams {
    pub pos: V3,
    pub dir: V3,
    pub strength: f32,
    pub v1c: f32,
    pub v20: f32,
    pub v24: f32,
    pub v28: f32,
}
const _: () = assert!(core::mem::size_of::<ForceParams>() == 0x2c);

// ---- Helpers ---------------------------------------------------------------------------------------------------

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn p32<T>(base: u32, byte_off: u32) -> *mut T {
    base.wrapping_add(byte_off) as usize as *mut T
}
#[inline(always)]
fn pp<T>(p: u32) -> *mut T {
    p as usize as *mut T
}
#[inline(always)]
fn up<T>(p: *const T) -> u32 {
    p as usize as u32
}
/// `base->arr[i]` for a `__ptr32` array: the 32-bit add.
#[inline(always)]
fn idx<T>(arr: u32, i: i32, size: u32) -> *mut T {
    arr.wrapping_add((i as u32).wrapping_mul(size)) as usize as *mut T
}

impl V3 {
    #[inline(always)]
    pub const fn new(x: f32, y: f32, z: f32) -> V3 {
        V3 { x, y, z }
    }
    #[inline(always)]
    fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    #[inline(always)]
    fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    #[inline(always)]
    fn mul(self, s: f32) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }
    #[inline(always)]
    fn div(self, s: f32) -> V3 {
        V3::new(self.x / s, self.y / s, self.z / s)
    }
    #[inline(always)]
    fn neg(self) -> V3 {
        V3::new(-self.x, -self.y, -self.z)
    }
    /// vector3::cross: each component one difference of two products, evaluated in double.
    #[inline(always)]
    fn cross(self, v: V3) -> V3 {
        V3::new(
            (w(self.y) * w(v.z) - w(self.z) * w(v.y)) as f32,
            (w(self.z) * w(v.x) - w(self.x) * w(v.z)) as f32,
            (w(self.x) * w(v.y) - w(self.y) * w(v.x)) as f32,
        )
    }
    /// vector3::len: `(double)(float)sqrt(x * x + y * y + z * z)`.
    #[inline(always)]
    fn len(self) -> f32 {
        sqrt_f64(w(self.x) * w(self.x) + w(self.y) * w(self.y) + w(self.z) * w(self.z)) as f32
    }
    /// vector3::dot (inline): rounded at its return.
    #[inline(always)]
    fn dot(self, v: V3) -> f32 {
        (w(self.x) * w(v.x) + w(self.y) * w(v.y) + w(self.z) * w(v.z)) as f32
    }
    #[inline(always)]
    unsafe fn unrotate(&mut self, m: &M3) {
        vfx_cb_v_unrotate(self, m);
    }
}

#[inline(always)]
unsafe fn get_base(vi: *mut Inst) -> *mut Base {
    vfx_cb_get_base(((*vi).id_bits >> 9) as i32)
}
unsafe fn list18_item(vi: *mut Inst, mut n: i32) -> *mut Rec98 {
    let mut p: *mut Rec98 = pp((*vi).nodes);
    while !p.is_null() && n > 0 {
        p = pp((*p).next);
        n -= 1;
    }
    p
}
unsafe fn list1c_item(vi: *mut Inst, mut n: i32) -> *mut Light {
    let mut p: *mut Light = pp((*vi).lights);
    while !p.is_null() && n > 0 {
        p = pp((*p).next);
        n -= 2;
    }
    p
}
unsafe fn list20_item(vi: *mut Inst, mut n: i32) -> *mut Recb0 {
    let mut p: *mut Recb0 = pp((*vi).emitters);
    while !p.is_null() && n > 0 {
        p = pp((*p).next);
        n -= 1;
    }
    p
}
unsafe fn list24_item(vi: *mut Inst, mut n: i32) -> *mut Inst21c {
    let mut p: *mut Inst21c = pp((*vi).insts21c);
    while !p.is_null() && n > 0 {
        p = pp((*p).next);
        n -= 1;
    }
    p
}
unsafe fn list28_item(vi: *mut Inst, mut n: i32) -> *mut Rec2c {
    let mut p: *mut Rec2c = pp((*vi).rec2c_list);
    while !p.is_null() && n > 0 {
        p = pp((*p).next);
        n -= 1;
    }
    p
}

const LIGHT_TRACK_SIZE: isize = 0x70;
/// `&((vfx_light_track *)base->light_tracks)[i]`: an ordinary pointer, a 64-bit add.
#[inline(always)]
unsafe fn light_track(b: *mut Base, i: i32) -> *mut u8 {
    ((*b).light_tracks as usize as *mut u8).offset(i as isize * LIGHT_TRACK_SIZE)
}

const TAG_MESH: i32 = 0;
const TAG_EMITTER_PART: i32 = 1;
const TAG_LIGHT: i32 = 2;
const TAG_DUMMY: i32 = 3;
const TAG_EMITTER: i32 = 4;
const TAG_VIF: i32 = 5;

const SZ_NODE_DESC: u32 = 0xa8;
const SZ_EM_DESC: u32 = 0xe8;
const SZ_DESC21C: u32 = 0x21c;
const SZ_DUMMY: u32 = 0x64;
const SZ_FORCE: u32 = 0xa0;
const SZ_CAMERA: u32 = 0x64;
const SZ_TAG: u32 = 0x14;
const SZ_MATERIAL: u32 = 0x4c;

// =================================================================================================================
// vsdk/unnamed_vfx_0x536950.cpp
// =================================================================================================================

/// 0x5369c0 vfx_base::clear
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_base_clear(b: *mut Base) {
    count(F_BASE_CLEAR);
    (*b).flags = ((*b).flags as i32 & 0xe000) as i16;
    (*b).num_nodes = 0;
    (*b).num_lights = 0;
    (*b).num_emitters = 0;
    (*b).num_desc21c = 0;
    (*b).num_frames = 0;
    (*b).num_rec2c = 0;
    (*b).num_rec4c = 0;
    (*b).num_cameras = 0;
    (*b).num_tags = 0;
    (*b).unk40 = 0;
}

/// 0x5369f0 vfx_instance::release_nodes
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_release_nodes(vi: *mut Inst) {
    count(F_RELEASE_NODES);
    let mut light: *mut Light = pp((*vi).lights);
    while !light.is_null() {
        vfx_cb_light_free(light);
        light = pp((*light).next);
        if up(light) == (*vi).lights {
            break;
        }
    }
    if (*vi).insts21c != 0 {
        let base = get_base(vi);
        let mut next: *mut Inst21c = pp((*vi).insts21c);
        let mut i = 0;
        loop {
            let rec = next;
            next = pp((*next).next);
            vfx_cb_vif_release(rec, idx((*base).descs21c, i, SZ_DESC21C));
            i += 1;
            if up(next) == (*vi).insts21c {
                break;
            }
        }
        (*vi).insts21c = 0;
    }
    if vfx_active_instance == vi as *mut c_void {
        vfx_active_instance = core::ptr::null_mut();
    }
}

/// 0x536a70 vfx_instance::init_nodes
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_init_nodes(vi: *mut Inst, base: *mut Base, no_light: bool, level: bool) -> i32 {
    count(F_INIT_NODES);
    (*vi).time = (*base).num_frames as f32;
    (*vi).elapsed = (w((*vi).time) * (1.0f64 / 15.0)) as f32;
    let mut node: *mut Rec98 = pp((*vi).nodes);
    let mut i = 0;
    while !node.is_null() {
        vfx_cb_pub_node_init(node, idx((*base).node_descs, i, SZ_NODE_DESC));
        node = pp((*node).next);
        i += 1;
        if up(node) == (*vi).nodes {
            break;
        }
    }
    let mut light: *mut Light = pp((*vi).lights);
    i = 0;
    while !light.is_null() {
        vfx_cb_light_create(light, light_track(base, i) as *mut c_void, no_light);
        light = pp((*light).next);
        i += 1;
        if up(light) == (*vi).lights {
            break;
        }
    }
    let mut em: *mut Recb0 = pp((*vi).emitters);
    i = 0;
    while !em.is_null() {
        vfx_cb_pub_em_init(em, idx((*base).emitters, i, SZ_EM_DESC));
        em = pp((*em).next);
        i += 1;
        if up(em) == (*vi).emitters {
            break;
        }
    }
    let mut d: *mut Rec2c = pp((*vi).rec2c_list);
    while !d.is_null() {
        vfx_cb_dummy_reset(d);
        d = pp((*d).next);
        if up(d) == (*vi).rec2c_list {
            break;
        }
    }
    (*vi).id_bits = ((*vi).id_bits & !0xb) | 0x24;
    i = 0;
    while i < (*base).num_desc21c as i32 {
        let rec = vfx_cb_vif_instantiate(idx((*base).descs21c, i, SZ_DESC21C), level);
        if !rec.is_null() {
            // plist_append(insts21c, rec)
            if (*vi).insts21c == 0 {
                (*rec).next = up(rec);
                (*rec).prev = up(rec);
                (*vi).insts21c = up(rec);
            } else {
                let head: *mut Inst21c = pp((*vi).insts21c);
                (*rec).prev = (*head).prev;
                (*rec).next = up(head);
                (*pp::<Inst21c>((*head).prev)).next = up(rec);
                (*head).prev = up(rec);
            }
        }
        i += 1;
    }
    0
}

/// 0x536bc0 vfx_base::relocate_node
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_relocate_node(b: *mut Base, header_base: *mut u8, base: *mut u8) {
    count(F_RELOCATE_NODE);
    vfx_cb_reloc_ptr(&mut (*b).name as *mut u32 as *mut c_void, header_base);
    let bb = base as usize as u32;
    for f in [
        &mut (*b).node_descs,
        &mut (*b).light_tracks,
        &mut (*b).emitters,
        &mut (*b).descs21c,
        &mut (*b).dummies,
        &mut (*b).rec4c_table,
        &mut (*b).cameras,
        &mut (*b).tags,
        &mut (*b).unk40,
        &mut (*b).materials,
    ] {
        if *f != 0 {
            *f = f.wrapping_add(bb);
        }
    }
    let mut i = 0;
    while i < (*b).num_nodes as i32 {
        vfx_cb_pub_nd_relocate(idx((*b).node_descs, i, SZ_NODE_DESC), header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_lights as i32 {
        vfx_cb_light_track_relocate(light_track(b, i) as *mut c_void, header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_emitters as i32 {
        vfx_cb_pub_emd_relocate(idx((*b).emitters, i, SZ_EM_DESC), header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_desc21c as i32 {
        vfx_cb_desc21c_relocate(idx((*b).descs21c, i, SZ_DESC21C), header_base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_rec2c as i32 {
        vfx_cb_dummy_relocate(idx((*b).dummies, i, SZ_DUMMY), header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_rec4c as i32 {
        // ((vfx_force_desc *)rec4c_table)[i]: a cast to an ordinary pointer, the 64-bit add
        let p = ((*b).rec4c_table as usize as *mut u8).offset(i as isize * SZ_FORCE as isize);
        vfx_cb_force_relocate(p as *mut c_void, header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_cameras as i32 {
        vfx_cb_camera_relocate(idx((*b).cameras, i, SZ_CAMERA), header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_tags as i32 {
        vfx_cb_tag_relocate(idx((*b).tags, i, SZ_TAG), header_base, base);
        i += 1;
    }
    i = 0;
    while i < (*b).num_materials as i32 {
        vfx_cb_material_relocate(idx((*b).materials, i, SZ_MATERIAL), header_base, base);
        i += 1;
    }
    if (*b).num_nodes > 300 {
        (*b).num_nodes = 300;
    }
    if (*b).num_lights > 15 {
        (*b).num_lights = 15;
    }
    if (*b).num_emitters > 90 {
        (*b).num_emitters = 90;
    }
    if (*b).num_rec2c > 50 {
        (*b).num_rec2c = 50;
    }
    if (*b).num_rec4c > 100 {
        (*b).num_rec4c = 100;
    }
}

/// 0x536e50 vfx_base::load_bitmaps
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_load_bitmaps(b: *mut Base, flag: i32) {
    count(F_LOAD_BITMAPS);
    let mut i = 0;
    while i < (*b).num_nodes as i32 {
        vfx_cb_pub_nd_load_bitmap(idx((*b).node_descs, i, SZ_NODE_DESC), flag);
        i += 1;
    }
    i = 0;
    while i < (*b).num_materials as i32 {
        vfx_cb_material_load_bitmaps(idx((*b).materials, i, SZ_MATERIAL), flag);
        i += 1;
    }
    i = 0;
    while i < (*b).num_desc21c as i32 {
        vfx_cb_desc21c_load_bitmap(idx((*b).descs21c, i, SZ_DESC21C), flag);
        i += 1;
    }
}

/// 0x536ed0 vfx_base::init_vis_flags
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_init_vis_flags(b: *mut Base) {
    count(F_INIT_VIS_FLAGS);
    let mut i = 0;
    while i < (*b).num_nodes as i32 {
        let d: *mut NodeDesc = idx((*b).node_descs, i, SZ_NODE_DESC);
        let v = ((*d).flags as u32 & 0xffff) | 0x400;
        (*d).flags = (((*d).flags as u32 & 0xffff_0000) | (v & 0xffff)) as i32;
        i += 1;
    }
    i = 0;
    while i < (*b).num_emitters as i32 {
        let d: *mut EmDesc = idx((*b).emitters, i, SZ_EM_DESC);
        (*d).vis_flags |= 0x800000;
        i += 1;
    }
    i = 0;
    while i < (*b).num_desc21c as i32 {
        let p: *mut u16 = p32(up(idx::<u8>((*b).descs21c, i, SZ_DESC21C)), 0x6a);
        *p |= 0x80;
        i += 1;
    }
    i = 0;
    while i < (*b).num_tags as i32 {
        let t: u32 = up(idx::<u8>((*b).tags, i, SZ_TAG));
        if vfx_cb_strnicmp_vis(pp(*p32::<u32>(t, 0))) == 0 {
            let cnt = *p32::<i32>(t, 0xc);
            let refs = *p32::<u32>(t, 0x10);
            let mut j = 0;
            while j < cnt {
                let e = idx::<u8>(refs, j, 8);
                let kind = *(e as *mut i32);
                let rec = *(e.add(4) as *mut u32);
                match kind {
                    0 => {
                        let d: *mut NodeDesc = pp(rec);
                        let v = ((*d).flags as u32 & 0xffff) & !0x400;
                        (*d).flags = (((*d).flags as u32 & 0xffff_0000) | v) as i32;
                    }
                    1 => {
                        let d: *mut EmDesc = pp(rec);
                        (*d).vis_flags &= !0x800000;
                    }
                    2 => {
                        let p: *mut u16 = p32(rec, 0x6a);
                        *p &= !0x80;
                    }
                    _ => {}
                }
                j += 1;
            }
        }
        i += 1;
    }
}

/// 0x536fb0 vfx_instance::process
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_process(vi: *mut Inst, frametime: f32, pos: *const V3, orient: *const M3) -> bool {
    count(F_PROCESS);
    let base = get_base(vi);
    if base.is_null() || ((*base).flags as i32 & 0x4000) != 0 || ((*vi).id_bits & 4) != 0 {
        return false;
    }
    (*vi).elapsed += frametime;
    (*vi).time = (*vi).elapsed * 15.0;
    let mut frames = (*base).num_frames as f32;
    if (*vi).time >= frames {
        if (*vi).id_bits & 2 != 0 {
            frames = (w(frames) * INV_15) as f32;
            while (*vi).elapsed >= frames {
                (*vi).elapsed -= frames;
            }
            (*vi).id_bits |= 0x10;
            (*vi).time = (*vi).elapsed * 15.0;
        } else {
            vfx_cb_pub_stop(vi);
        }
    } else {
        (*vi).id_bits &= !0x10;
    }

    if (*vi).id_bits & 1 != 0 {
        if vfx_active_instance == vi as *mut c_void {
            vfx_active_instance = core::ptr::null_mut();
        }
        let mut em: *mut Recb0 = pp((*vi).emitters);
        let mut i = 0;
        if !em.is_null() {
            loop {
                if (*em).num_live > 0 {
                    vfx_cb_pub_em_update(
                        em,
                        idx((*base).emitters, i, SZ_EM_DESC),
                        (*vi).time,
                        pos,
                        orient,
                        ((*vi).id_bits >> 4) & 1 != 0,
                    );
                    let mut rec: *mut Inst21c = pp((*vi).insts21c);
                    i = 0;
                    while !rec.is_null() {
                        if (*rec).num_live != 0 {
                            vfx_cb_vif_update(rec, idx((*base).descs21c, i, SZ_DESC21C), 0, pos, orient, (*vi).elapsed.to_bits() as i32);
                        }
                        rec = pp((*rec).next);
                        i += 1;
                        if up(rec) == (*vi).insts21c {
                            break;
                        }
                    }
                    return true;
                }
                em = pp((*em).next);
                i += 1;
                if up(em) == (*vi).emitters {
                    break;
                }
                if em.is_null() {
                    break;
                }
            }
        }
        (*vi).id_bits |= 4;
        (*vi).time = (*base).num_frames as f32;
        return false;
    }

    if (*vi).id_bits & 0x20 != 0 {
        let mut light: *mut Light = pp((*vi).lights);
        let mut i = 0;
        while !light.is_null() {
            vfx_cb_light_update(light, light_track(base, i) as *mut c_void, (*vi).time, pos, orient);
            light = pp((*light).next);
            i += 1;
            if up(light) == (*vi).lights {
                break;
            }
        }
    }
    let mut d: *mut Rec2c = pp((*vi).rec2c_list);
    let mut i = 0;
    while !d.is_null() {
        vfx_cb_dummy_update(d, idx((*base).dummies, i, SZ_DUMMY), (*vi).time);
        d = pp((*d).next);
        i += 1;
        if up(d) == (*vi).rec2c_list {
            break;
        }
    }
    if vfx_active_instance.is_null() || vfx_active_instance == vi as *mut c_void {
        vfx_active_instance = core::ptr::null_mut();
        if (*base).num_cameras > 0 {
            let mut i = 0;
            while i < (*base).num_cameras as i32 {
                if vfx_cb_camera_get_transform(
                    idx((*base).cameras, i, SZ_CAMERA),
                    (*vi).time,
                    core::ptr::addr_of_mut!(vfx_camera_pos),
                    core::ptr::addr_of_mut!(vfx_camera_orient),
                ) {
                    vfx_active_instance = vi as *mut c_void;
                    break;
                }
                i += 1;
            }
        }
    }
    true
}

/// 0x537230 vfx_instance::stop
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_stop(vi: *mut Inst) {
    count(F_STOP);
    stop_body(vi);
}
unsafe fn stop_body(vi: *mut Inst) {
    if (*vi).id_bits & 1 != 0 {
        return;
    }
    (*vi).id_bits |= 1;
    let mut em: *mut Recb0 = pp((*vi).emitters);
    while !em.is_null() {
        (*em).flags |= 1;
        em = pp((*em).next);
        if up(em) == (*vi).emitters {
            break;
        }
    }
}

/// 0x537270 vfx_instance::is_stopped
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_is_stopped(vi: *mut Inst) -> bool {
    count(F_IS_STOPPED);
    (*vi).id_bits & 1 != 0
}

/// 0x537280 vfx_instance::set_stopped
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_set_stopped(vi: *mut Inst, stopped: bool) {
    count(F_SET_STOPPED);
    (*vi).id_bits = ((*vi).id_bits & !1) | (stopped as u32 & 1);
}

/// 0x5372a0 vfx_base::decode_tag
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_decode_tag(b: *mut Base, index: i32, kind: *mut i32, list: *mut i32, sub: *mut i32) {
    decode_tag(b, index, kind, list, sub);
}
// The inner functions count their calls: the C++ calls the public names there (the report's Rust calls).
unsafe fn decode_tag(b: *mut Base, mut index: i32, kind: *mut i32, list: *mut i32, sub: *mut i32) {
    count(F_DECODE_TAG);
    if index < (*b).num_nodes as i32 {
        *kind = TAG_MESH;
        *list = index;
        return;
    }
    index = index.wrapping_sub((*b).num_nodes as i32);
    let mut i: i32 = 0;
    if (*b).num_emitters != 0 {
        loop {
            let e: *mut EmDesc = idx((*b).emitters, i, SZ_EM_DESC);
            if index < (*e).num_particles() {
                break;
            }
            index = index.wrapping_sub((*e).num_particles());
            i += 1;
            if i == (*b).num_emitters as i32 {
                break;
            }
        }
        if i < (*b).num_emitters as i32 {
            *kind = TAG_EMITTER_PART;
            *list = i;
            *sub = index;
            return;
        }
    }
    if index < (*b).num_desc21c as i32 {
        *list = index;
        *kind = TAG_VIF;
        return;
    }
    index = index.wrapping_sub((*b).num_desc21c as i32);
    if index < (*b).num_lights as i32 {
        *list = index;
        *kind = TAG_LIGHT;
        return;
    }
    index = index.wrapping_sub((*b).num_lights as i32);
    if index < (*b).num_rec2c as i32 {
        *list = index;
        *kind = TAG_DUMMY;
        return;
    }
    *kind = TAG_EMITTER;
    *list = index.wrapping_sub((*b).num_rec2c as i32);
}

/// The `name` (+0) or `parent` (+4) of the record a tag decodes to (get_tag_name / get_node_name).
unsafe fn tag_string(vi: *mut Inst, tag: i32, field: u32) -> *const u8 {
    count(if field == 4 { F_GET_NODE_NAME } else { F_GET_TAG_NAME });
    let base = get_base(vi);
    let (mut kind, mut list, mut sub) = (0i32, 0i32, 0i32);
    decode_tag(base, tag, &mut kind, &mut list, &mut sub);
    match kind {
        TAG_MESH => pp(*p32::<u32>(up(idx::<u8>((*base).node_descs, list, SZ_NODE_DESC)), field)),
        // header.name / header.link are `int`s cast to a pointer: sign-extended
        TAG_LIGHT => *(light_track(base, list).add(field as usize) as *const i32) as isize as usize as *const u8,
        TAG_EMITTER_PART | TAG_EMITTER => pp(*p32::<u32>(up(idx::<u8>((*base).emitters, list, SZ_EM_DESC)), field)),
        TAG_VIF => pp(*p32::<u32>(up(idx::<u8>((*base).descs21c, list, SZ_DESC21C)), field)),
        TAG_DUMMY => pp(*p32::<u32>(up(idx::<u8>((*base).dummies, list, SZ_DUMMY)), field)),
        _ => core::ptr::null(),
    }
}

/// 0x5373a0 vfx_instance::get_node_name
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_node_name(vi: *mut Inst, node: i32) -> *const u8 {
    tag_string(vi, node, 4)
}

/// 0x537490 vfx_instance::get_tag_name
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_tag_name(vi: *mut Inst, tag: i32) -> *const u8 {
    tag_string(vi, tag, 0)
}

/// 0x537580 vfx_instance::bind_node
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_bind_node(vi: *mut Inst, node: i32, ci: *mut c_void, tag: i32) {
    count(F_BIND_NODE);
    let base = get_base(vi);
    if base.is_null() {
        return;
    }
    let (mut kind, mut list, mut sub) = (0i32, 0i32, 0i32);
    decode_tag(base, node, &mut kind, &mut list, &mut sub);
    let ci32 = ci as usize as u32;
    match kind {
        TAG_MESH => {
            let m = list18_item(vi, list);
            if !m.is_null() {
                (*m).w1c = ((*m).w1c & !(1 << 29)) | (1 << 29);
                (*m).ci = ci32;
                (*m).w1c = ((*m).w1c & 0xf000_0000) | (tag as u32 & 0x0fff_ffff);
            }
        }
        TAG_LIGHT => {
            let l = list1c_item(vi, list);
            if !l.is_null() {
                (*l).w04 |= 1 << 29;
                (*l).owner = ci32;
                (*l).w04 = ((*l).w04 & !0x7f_ffff) | (tag as u32 & 0x7f_ffff);
            }
        }
        TAG_EMITTER_PART | TAG_EMITTER => {
            let e = list20_item(vi, list);
            if !e.is_null() {
                (*e).w10 |= 1 << 28;
                (*e).ci = ci32;
                (*e).w10 = ((*e).w10 & 0xf000_0000) | (tag as u32 & 0x0fff_ffff);
            }
        }
        TAG_VIF => {
            let v = list24_item(vi, list);
            if !v.is_null() {
                (*v).flags |= 4;
                (*v).ci = ci32;
                (*v).tag = tag as u16;
            }
        }
        TAG_DUMMY => {
            let d = list28_item(vi, list);
            if !d.is_null() {
                (*d).w04 |= 1 << 29;
                (*d).ci = ci32;
                (*d).w04 = ((*d).w04 & 0xe000_0000) | (tag as u32 & 0x1fff_ffff);
            }
        }
        _ => {}
    }
}

/// 0x537700 vfx_instance::node_can_bind
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_node_can_bind(vi: *mut Inst, node: i32) -> bool {
    count(F_NODE_CAN_BIND);
    let base = get_base(vi);
    let (mut kind, mut list, mut sub) = (0i32, 0i32, 0i32);
    decode_tag(base, node, &mut kind, &mut list, &mut sub);
    match kind {
        TAG_MESH => *p32::<u8>(up(idx::<u8>((*base).node_descs, list, SZ_NODE_DESC)), 0xc) & 1 != 0,
        TAG_LIGHT => *(light_track(base, list).add(0xc) as *const u16) & 1 != 0,
        TAG_EMITTER_PART | TAG_EMITTER => (*idx::<EmDesc>((*base).emitters, list, SZ_EM_DESC)).w18 >> 31 != 0,
        TAG_VIF => (*p32::<u16>(up(idx::<u8>((*base).descs21c, list, SZ_DESC21C)), 0x6a) >> 9) & 1 != 0,
        TAG_DUMMY => *p32::<u16>(up(idx::<u8>((*base).dummies, list, SZ_DUMMY)), 0xc) >> 15 != 0,
        _ => false,
    }
}

/// 0x537800 vfx_instance::reset_flags
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_reset_flags(vi: *mut Inst, a: bool, b: bool) {
    count(F_RESET_FLAGS);
    (*vi).id_bits &= !1; // set_stopped(false)
    (*vi).id_bits = ((*vi).id_bits & !0xe) | ((((b as u32 & 1) << 2) | (a as u32 & 1)) << 1);
    (*vi).time = 0.0;
    (*vi).elapsed = 0.0;
}

#[inline(always)]
unsafe fn make_identity(m: *mut M3) {
    vfx_cb_m_make_identity(m);
}

/// 0x537840 vfx_instance::get_node_transform
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_node_transform(vi: *mut Inst, pos: *mut V3, orient: *mut M3, node: i32) {
    get_node_transform(vi, pos, orient, node);
}
unsafe fn get_node_transform(vi: *mut Inst, pos: *mut V3, orient: *mut M3, node: i32) {
    count(F_GET_NODE_TRANSFORM);
    if node >= 0 {
        let (mut kind, mut list, mut sub) = (0i32, 0i32, 0i32);
        decode_tag(get_base(vi), node, &mut kind, &mut list, &mut sub);
        match kind {
            TAG_MESH => {
                let m = list18_item(vi, list);
                if !m.is_null() {
                    *pos = (*m).v50;
                    *orient = (*m).m5c;
                    return;
                }
            }
            TAG_LIGHT => {
                let l = list1c_item(vi, list);
                if !l.is_null() {
                    *pos = (*l).pos;
                    make_identity(orient);
                    return;
                }
            }
            TAG_DUMMY => {
                let d = list28_item(vi, list);
                if !d.is_null() {
                    *pos = (*d).v08;
                    vfx_cb_q_to_matrix_b(&(*d).q14, orient);
                    return;
                }
            }
            TAG_EMITTER => {
                let e = list20_item(vi, list);
                if !e.is_null() {
                    *pos = (*e).v70;
                    vfx_cb_q_to_matrix_b(&(*e).q7c, orient);
                    return;
                }
            }
            TAG_VIF => {
                let v = list24_item(vi, list);
                if !v.is_null() {
                    *pos = (*v).pos;
                    *orient = (*v).orient;
                    return;
                }
            }
            _ => {}
        }
    }
    if (*vi).nodes == 0 {
        vfx_cb_v_zero(pos);
        make_identity(orient);
        return;
    }
    let n: *mut Rec98 = pp((*vi).nodes);
    *pos = (*n).v50;
    *orient = (*n).m5c;
}

/// get_num_tags's sum (inline here as in the units' callers).
unsafe fn num_tags(b: *mut Base) -> i32 {
    count(F_GET_NUM_TAGS);
    let mut n = (*b).num_nodes as i32;
    let mut i = 0;
    while i < (*b).num_emitters as i32 {
        n += (*idx::<EmDesc>((*b).emitters, i, SZ_EM_DESC)).num_particles();
        i += 1;
    }
    (*b).num_lights as i32 + (*b).num_rec2c as i32 + (*b).num_emitters as i32 + (*b).num_desc21c as i32 + n
}

/// 0x537a10 vfx_instance::get_node_world_transform
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_node_world_transform(
    vi: *mut Inst,
    node: i32,
    pos: *const V3,
    orient: *const M3,
    a: i32,
    b: i32,
    c: bool,
) {
    get_node_world_transform(vi, node, *pos, *orient, a, b, c);
}
unsafe fn copy_name(name: &mut [u8; 68], s: *const u8) {
    // strcpy into the 68-byte frame buffer, as the C++ (a longer name overflows there too: counted)
    let mut n = 0usize;
    while *s.add(n) != 0 {
        n += 1;
    }
    if n >= 68 {
        count(E_NAME_LONG);
    }
    vfx_cb_strcpy(name.as_mut_ptr(), s);
}
unsafe fn get_node_world_transform(vi: *mut Inst, node: i32, pos: V3, orient: M3, a: i32, b: i32, c: bool) {
    count(F_GET_NODE_WORLD_TRANSFORM);
    let base = get_base(vi);
    let (mut kind, mut list, mut sub) = (0i32, 0i32, 0i32);
    let mut name = [0u8; 68];
    let mut delta = V3::default(); // read uninitialised by the C++ when the record is missing (see notes)
    decode_tag(base, node, &mut kind, &mut list, &mut sub);
    match kind {
        TAG_MESH => {
            let m = list18_item(vi, list);
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).node_descs, list, SZ_NODE_DESC)), 0)));
            if m.is_null() {
                return;
            }
            (*m).v20 = pos;
            (*m).m2c = orient;
            (*m).w1c |= 1 << 30;
            return;
        }
        TAG_EMITTER_PART => return,
        TAG_LIGHT => {
            let l = list1c_item(vi, list);
            copy_name(&mut name, *(light_track(base, list) as *const i32) as isize as usize as *const u8);
            if !l.is_null() {
                delta = (*l).pos.sub(pos);
                (*l).pos = pos;
                (*l).w04 |= 1 << 30;
            }
        }
        TAG_EMITTER => {
            let e = list20_item(vi, list);
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).emitters, list, SZ_EM_DESC)), 0)));
            if !e.is_null() {
                delta = (*e).v70.sub(pos);
                (*e).v70 = pos;
                vfx_cb_q_from_matrix_ptr(&mut (*e).q7c, &orient);
                (*e).w10 |= 1 << 29;
            }
        }
        TAG_VIF => {
            let v = list24_item(vi, list);
            let d = up(idx::<u8>((*base).descs21c, list, SZ_DESC21C));
            copy_name(&mut name, pp(*p32::<u32>(d, 0)));
            delta = (*p32::<V3>(d, 8)).sub(pos);
            if !v.is_null() {
                (*v).pos = pos;
                (*v).orient = orient;
                (*v).flags |= 2;
            }
        }
        TAG_DUMMY => {
            let d = list28_item(vi, list);
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).dummies, list, SZ_DUMMY)), 0)));
            if !d.is_null() {
                delta = (*d).v08.sub(pos);
                (*d).v08 = pos;
                vfx_cb_q_from_matrix_ptr(&mut (*d).q14, &orient);
                (*d).w04 |= 1 << 30;
            }
        }
        _ => {}
    }
    if c {
        let n = num_tags(base);
        let mut i = 0;
        while i < n {
            if i != node && vfx_cb_strcmp(name.as_ptr(), tag_string(vi, i, 4)) == 0 {
                let (mut k2, mut l2, mut s2) = (0i32, 0i32, 0i32);
                let mut cpos = V3::default();
                let mut corient = M3::default();
                get_node_transform(vi, &mut cpos, &mut corient, i);
                decode_tag(base, i, &mut k2, &mut l2, &mut s2);
                if k2 == TAG_MESH {
                    get_node_world_transform(vi, i, delta.neg(), corient, a, b, true);
                } else if k2 != TAG_EMITTER_PART {
                    cpos = cpos.sub(delta);
                    get_node_world_transform(vi, i, cpos, corient, a, b, true);
                }
            }
            i += 1;
        }
    }
}

/// 0x537f10 vfx_instance::find_tag
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_find_tag(vi: *mut Inst, name: *const u8) -> i32 {
    count(F_FIND_TAG);
    let n = num_tags(get_base(vi));
    let mut i = 0;
    while i < n {
        let tag = tag_string(vi, i, 0);
        if vfx_cb_stricmp(tag, name) == 0 {
            return i;
        }
        i += 1;
    }
    vfx_cb_print_failed_tag(name);
    -1
}

/// 0x537f70 vfx_instance::get_tag_transform
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_tag_transform(vi: *mut Inst, tag: i32, a: bool, b: bool) {
    get_tag_transform(vi, tag, a, b);
}
unsafe fn get_tag_transform(vi: *mut Inst, tag: i32, a: bool, b: bool) {
    count(F_GET_TAG_TRANSFORM);
    let base = get_base(vi);
    let (mut kind, mut list, mut sub) = (0i32, 0i32, 0i32);
    let mut name = [0u8; 68];
    decode_tag(base, tag, &mut kind, &mut list, &mut sub);
    match kind {
        TAG_MESH => {
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).node_descs, list, SZ_NODE_DESC)), 0)));
            let m = list18_item(vi, list);
            if !m.is_null() {
                (*m).w1c = ((*m).w1c & 0x7fff_ffff) | ((a as u32) << 31);
            }
        }
        TAG_LIGHT => {
            let l = list1c_item(vi, list);
            copy_name(&mut name, *(light_track(base, list) as *const i32) as isize as usize as *const u8);
            if !l.is_null() {
                (*l).w04 = ((*l).w04 & 0x7fff_ffff) | (((!a) as u32) << 31);
                if a {
                    // the slot: a signed 6-bit field (bits 23-28)
                    let slot = (((*l).w04 << 3) as i32) >> 26;
                    vfx_cb_attached_light_free(slot);
                }
            }
        }
        TAG_EMITTER => {
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).emitters, list, SZ_EM_DESC)), 0)));
            let e = list20_item(vi, list);
            if !e.is_null() {
                (*e).w10 = ((*e).w10 & !(1 << 30)) | ((a as u32) << 30);
            }
        }
        TAG_VIF => {
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).descs21c, list, SZ_DESC21C)), 0)));
            let v = list24_item(vi, list);
            if !v.is_null() {
                if a {
                    (*v).flags |= 8;
                } else {
                    (*v).flags &= !8;
                }
            }
        }
        TAG_DUMMY => {
            copy_name(&mut name, pp(*p32::<u32>(up(idx::<u8>((*base).dummies, list, SZ_DUMMY)), 0)));
            let d = list28_item(vi, list);
            if !d.is_null() {
                (*d).w04 = ((*d).w04 & 0x7fff_ffff) | ((a as u32) << 31);
            }
        }
        _ => {}
    }
    if b {
        let n = num_tags(base);
        let mut i = 0;
        while i < n {
            if i != tag && vfx_cb_strcmp(name.as_ptr(), tag_string(vi, i, 4)) == 0 {
                get_tag_transform(vi, i, a, true);
            }
            i += 1;
        }
    }
}

/// 0x538260 vfx_instance::render_node (ref: vfx_node_ref {short index, ubyte kind, pad, PTR32 inst})
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_render_node(vi: *mut Inst, r: *mut u8, pos: *const V3, orient: *const M3) {
    count(F_RENDER_NODE);
    if ((*vi).id_bits & 4) != 0 && ((*vi).id_bits & 8) == 0 {
        return;
    }
    let base = get_base(vi);
    let kind = *r.add(2);
    let index = *(r as *const u16) as i32;
    let inst = *(r.add(4) as *const u32);
    if kind as i32 != TAG_MESH {
        if kind as i32 == TAG_EMITTER {
            let e: *mut Recb0 = pp(inst);
            let d: *mut EmDesc = idx((*base).emitters, index, SZ_EM_DESC);
            vfx_cb_pub_em_update(e, d, (*vi).time, pos, orient, ((*vi).id_bits >> 4) & 1 != 0);
            vfx_cb_pub_em_render(e, d, (*vi).time);
        }
    } else {
        if ((*vi).id_bits & 1) != 0 && ((*vi).id_bits & 8) == 0 {
            return;
        }
        let m: *mut Rec98 = pp(inst);
        (*m).alpha = ((*vi).unk04 as u32 & 0xff) as f32;
        vfx_cb_pub_node_render(m, idx((*base).node_descs, index, SZ_NODE_DESC), (*vi).time, pos, orient);
    }
}

/// 0x538340 vfx_base::get_num_tags
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_num_tags(b: *mut Base) -> i32 {
    num_tags(b)
}

/// 0x538390 vfx_base::page_in_particle_bitmaps
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_page_in_particle_bitmaps(b: *mut Base) {
    count(F_PAGE_IN);
    let mut i = 0;
    while i < (*b).num_materials as i32 {
        let m: *mut Material = idx((*b).materials, i, SZ_MATERIAL);
        for j in 0..2 {
            if (*m).layers[j].bitmap >= 0 {
                vfx_cb_gr_page_in((*m).layers[j].bitmap, 0);
            }
        }
        i += 1;
    }
}

/// 0x5383e0 vfx_get_camera
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_camera(pos: *mut V3, rot: *mut Q4) {
    count(F_GET_CAMERA);
    if !vfx_active_instance.is_null() {
        *pos = vfx_camera_pos;
        *rot = vfx_camera_orient;
    } else {
        vfx_cb_v_zero(pos);
        *rot = Q4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    }
}

/// 0x538430 vfx_instance__setup_render_state
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_setup_render_state(out: *mut u8, vi: *mut Inst) {
    count(F_SETUP_RENDER_STATE);
    if vi.is_null() {
        return;
    }
    let base = get_base(vi);
    if base.is_null() || (*base).unk40 == 0 {
        return;
    }
    let link = *p32::<u8>((*base).unk40, 0xc) as i32;
    let mat: *mut Material = idx((*base).materials, link, SZ_MATERIAL);
    vfx_render_alpha = cvtt(w(vfx_cb_mat_curve34(mat, (*vi).time)) * 255.0) as u8;
    *out = cvtt(w(vfx_cb_mat_curve48(mat, (*vi).time)) * 255.0) as u8;
    vfx_render_value_b = cvtt(w(vfx_cb_mat_curve44(mat, (*vi).time)) * 255.0) as u8;
    let flags = (*mat).flags as u32;
    vfx_render_bitmap = (*mat).layers[1].bitmap;
    vfx_render_blend = ((flags >> 3) & 7) as i32;
    vfx_render_flag = ((flags >> 6) & 1) as i32;
}

/// 0x5384f0 vfx_render_state_reset
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_render_state_reset() {
    count(F_RENDER_STATE_RESET);
    vfx_render_bitmap = -1;
    vfx_render_alpha = 0;
    vfx_render_value_b = 0;
    vfx_render_flag = 0;
}

/// 0x538510 vfx_instance::get_time_left
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_get_time_left(vi: *mut Inst) -> f32 {
    count(F_GET_TIME_LEFT);
    if (*vi).id_bits & 4 != 0 {
        return 0.0;
    }
    let base = get_base(vi);
    if base.is_null() {
        return 0.0;
    }
    let t = ((((*base).num_frames as f64) - w((*vi).time)) * (1.0f64 / 15.0) + w((*vi).length)) as f32;
    if 0.0 > t {
        0.0
    } else {
        t
    }
}

// =================================================================================================================
// vsdk/unnamed_vfx_emitter_0x55ff00.cpp
// =================================================================================================================

#[inline(always)]
fn fixed12(v: i16) -> f32 {
    v as f32 * (1.0 / 4096.0)
}
#[inline(always)]
fn fixed8(v: i16) -> f32 {
    v as f32 * (1.0 / 256.0)
}
#[inline(always)]
fn fixed4(v: i16) -> f32 {
    v as f32 * (1.0 / 16.0)
}
/// float_to_fixed8: `(int)(f * 256.0f)` in double, cvttsd2si.
#[inline(always)]
fn to_fixed8(f: f32) -> i32 {
    cvtt(w(f) * 256.0)
}
#[inline(always)]
fn to_fixed12(f: f32) -> i32 {
    cvtt(w(f) * 4096.0)
}
#[inline(always)]
unsafe fn age(p: *const Rec28) -> f32 {
    fixed8((*p).life)
}
/// get_lifetime: the ushort passed as fixed8_to_float's short.
#[inline(always)]
unsafe fn lifetime(p: *const Rec28) -> f32 {
    fixed8((*p).lifetime as i16)
}
#[inline(always)]
unsafe fn set_life(p: *mut Rec28, f: f32) {
    (*p).life = to_fixed8(f) as i16;
}
#[inline(always)]
unsafe fn ch_eval(c: *mut Channel, frame: i32) -> i16 {
    vfx_cb_ch_eval(c, frame)
}
/// vfx_vec_channel::sample: x, y, z (left to right), each `(short)` then 1/16.
#[inline(always)]
unsafe fn sample(c: *mut Channel, frame: i32) -> V3 {
    let x = fixed4(ch_eval(c, frame));
    let y = fixed4(ch_eval(c.add(1), frame));
    let z = fixed4(ch_eval(c.add(2), frame));
    V3::new(x, y, z)
}
#[inline(always)]
unsafe fn get_rate(d: *mut EmDesc, frame: i32) -> f32 {
    fixed12(ch_eval(&mut (*d).rate_ch, frame))
}
#[inline(always)]
unsafe fn em_material(d: *mut EmDesc) -> *mut Material {
    idx((*pp::<Base>((*d).base)).materials, (*d).material(), SZ_MATERIAL)
}
#[inline(always)]
fn imax(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

/// 0x55ff30 fx_recb0::spawn
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_spawn(e: *mut Recb0, desc: *mut EmDesc, t: f32, dt: f32, vel: *const V3) {
    spawn(e, desc, t, dt, &*vel);
}
unsafe fn spawn(e: *mut Recb0, desc: *mut EmDesc, t: f32, dt: f32, vel: &V3) {
    count(F_EM_SPAWN);
    let ef = (*desc).end_frame();
    if !((ef as f64) > w(t) && ((*desc).start_frame() as f64) < w(t)) {
        return;
    }
    let prev = (*e).last_t;
    let first = ceil_i32((*e).last_t);
    let last = floor_i32(t);
    if prev < t && ((first as f64) > w(t) || (last as f64) < w(prev)) {
        let rate = get_rate(desc, imax(floor_i32(prev), 0));
        (*e).spawn_accum = (w((*e).spawn_accum) + (w(t) - w(prev)) * w(rate) * 320.0) as f32;
    } else {
        if (w(prev)) < first as f64 {
            let rate = get_rate(desc, imax(floor_i32(prev), 0));
            (*e).spawn_accum = (w((*e).spawn_accum) + (first as f64 - w(prev)) * w(rate) * 320.0) as f32;
        }
        let mut i = first.wrapping_rem(ef);
        while i < last.wrapping_rem(ef) {
            (*e).spawn_accum = (w((*e).spawn_accum) + w(get_rate(desc, imax(i, 0))) * 320.0) as f32;
            i = (i + 1).wrapping_rem(ef);
        }
        if (last as f64) < w(t) {
            let rate = get_rate(desc, imax(last, 0));
            (*e).spawn_accum = (w((*e).spawn_accum) + (w(t) - last as f64) * w(rate) * 320.0) as f32;
        }
    }
    let mut n = floor_i32((*e).spawn_accum);
    let cnt = n;
    if n > 0 {
        (*e).spawn_accum = (w((*e).spawn_accum) - n as f64) as f32;
        let mut p: *mut Rec28 = pp((*e).particles);
        while !p.is_null() {
            if age(p) == -1.0 {
                let frac = ((n as f32) as f64 / cnt as f64) as f32;
                init_particle(e, desc, p, frac, ((1.0 - w(frac)) * w(dt)) as f32, vel);
                n -= 1;
                if n <= 0 {
                    break;
                }
            }
            p = pp((*p).next);
            if up(p) == (*e).particles {
                break;
            }
        }
    }
}

/// 0x5601f0 fx_recb0::init_particle
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_init_particle(e: *mut Recb0, desc: *mut EmDesc, p: *mut Rec28, frac: f32, age: f32, vel: *const V3) {
    init_particle(e, desc, p, frac, age, &*vel);
}
unsafe fn init_particle(e: *mut Recb0, desc: *mut EmDesc, p: *mut Rec28, frac: f32, agev: f32, vel: &V3) {
    count(F_EM_INIT_PARTICLE);
    let mut pos = V3::default();
    let mut rm = M3::default();
    match (*desc).shape() {
        0 => {
            let mut v;
            let s94 = fixed12((*e).speed_var);
            if s94 == 0.0 {
                v = V3::new(0.0, -fixed12((*e).speed), 0.0);
            } else {
                let x = vfx_cb_frand_range(-fixed12((*e).speed_var), fixed12((*e).speed_var));
                let y = vfx_cb_frand_range(-fixed12((*e).speed_var), fixed12((*e).speed_var)) - fixed12((*e).speed);
                let z = vfx_cb_frand_range(-fixed12((*e).speed_var), fixed12((*e).speed_var));
                v = V3::new(x, y, z);
            }
            vfx_cb_q_to_matrix_b(&(*e).q7c, &mut rm);
            v.unrotate(&rm);
            v.unrotate(&(*e).m28);
            if (*desc).bit(19) {
                v = v.add(*vel);
            }
            (*p).vel = v;
            pos.x = vfx_cb_frand_range(fixed12((*e).width) * -0.5, fixed12((*e).width) * 0.5);
            pos.z = vfx_cb_frand_range(fixed12((*e).depth) * -0.5, fixed12((*e).depth) * 0.5);
            pos.y = 0.0;
            pos.unrotate(&rm);
            pos.unrotate(&(*e).m28);
            pos = pos.add((*e).v4c.sub((*e).v64).add((*e).v58.sub((*e).v4c).mul(frac)));
            set_life(p, agev);
            (*p).pos = pos.add(v.mul(agev));
            let spread = ((*desc).frames as f64 * w((*desc).rate)) as f32;
            let r = vfx_cb_frand_range(-spread, spread);
            (*p).lifetime = to_fixed8((((*desc).frames as f64 + w(r)) * (1.0f64 / 4800.0)) as f32) as u16;
        }
        1 => {
            vfx_cb_v_random_unit_vector(&mut pos);
            let r = vfx_cb_frand_range(-fixed12((*e).speed_var), fixed12((*e).speed_var));
            let mut v = pos.mul(r + fixed12((*e).speed));
            if (*desc).bit(19) {
                v = v.add(*vel);
            }
            (*p).vel = v;
            pos = pos.mul(fixed12((*e).width));
            pos = pos.add((*e).v4c.sub((*e).v64).add((*e).v58.sub((*e).v4c).mul(frac)));
            set_life(p, agev);
            (*p).pos = pos.add(v.mul(agev));
            let spread = ((*desc).frames as f64 * w((*desc).rate)) as f32;
            let r = vfx_cb_frand_range(-spread, spread);
            (*p).lifetime = to_fixed8((((*desc).frames as f64 + w(r)) * (1.0f64 / 4800.0)) as f32) as u16;
        }
        _ => {}
    }
    if (*desc).bit(20) {
        (*p).angle = to_fixed12(vfx_cb_frand_range(0.0, 6.2831855)) as i16;
    } else {
        (*p).angle = 0;
    }
    (*e).num_live = (*e).num_live.wrapping_add(1);
}

/// 0x5605f0 fx_recb0::apply_forces
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_apply_forces(e: *mut Recb0, desc: *mut EmDesc, p: *mut Rec28, forces: *mut ForceParams, cnt: i32, dt: f32) {
    apply_forces(e, desc, p, forces, cnt, dt);
}
unsafe fn apply_forces(e: *mut Recb0, desc: *mut EmDesc, p: *mut Rec28, forces: *mut ForceParams, cnt: i32, dt: f32) {
    count(F_EM_APPLY_FORCES);
    let pos = (*p).pos;
    if age(p) >= 0.0 {
        let mut acc = V3::new(0.0, 0.0, 0.0);
        if (*desc).bit(17) {
            acc.y -= 9.8;
        }
        let mut i = 0;
        while i < cnt {
            let li = (*e).links[i as usize];
            let dl = (*desc).links[i as usize];
            if li != 0 && dl != 0 {
                let fp = &*forces.add(i as usize);
                let d;
                let mut f;
                let dist;
                if *p32::<u8>(dl, 0xc) == 1 {
                    d = pos.add((*e).v64).sub(fp.pos);
                    dist = d.len();
                    f = d;
                    vfx_cb_v_normalize_safe(&mut f);
                    f = f.mul(fp.strength);
                } else {
                    // plane pl(&dir, &pos): d = (p.y n.y + p.z n.z + p.x n.x) * -1; distance_to_point: q . n + d.
                    // clang folds the two into one subtraction of the rounded sums (subps), which also keeps a NaN's
                    // sign (a negation would flip it).
                    let n = fp.dir;
                    let q = pos.add((*e).v64);
                    let sum = (w(fp.pos.y) * w(n.y) + w(fp.pos.z) * w(n.z) + w(fp.pos.x) * w(n.x)) as f32;
                    dist = q.dot(n) - sum;
                    d = n.mul(dist);
                    f = n.mul(fp.strength);
                }
                if fp.v1c != 0.0 {
                    let c = fp.v1c;
                    f = f.mul(vfx_cb_exp(-(w(c) * w(dist))) as f32);
                }
                if fp.v20 != 0.0 {
                    let mut q = V3::default();
                    let base = d.div(0.0254);
                    let s = (w(fp.v24) * w((*e).time) * 48.0) as f32;
                    let mut nn = base;
                    nn.x = s;
                    q.x = vfx_cb_perlin_noise3(&nn.mul(fp.v28));
                    nn = base;
                    nn.y = s;
                    q.y = vfx_cb_perlin_noise3(&nn.mul(fp.v28));
                    nn = base;
                    nn.z = s;
                    q.z = vfx_cb_perlin_noise3(&nn.mul(fp.v28));
                    f = f.add(q.mul(fp.v20));
                }
                acc = acc.add(f.mul(0.0001).mul(0.0625));
            }
            i += 1;
        }
        let vel = (*p).vel;
        let nvel = vel.add(acc.mul(dt));
        let npos = pos.add(vel.add(nvel).mul(0.5).mul(dt));
        (*p).pos = npos;
        (*p).vel = nvel;
    }
}

/// EMITTER_FORCE_TRANSFORMS(frame)
unsafe fn force_transforms(e: *mut Recb0, desc: *mut EmDesc, forces: &mut [ForceParams; 3], frame: i32) {
    let mut i = 0;
    while i < (*desc).num_links() {
        let li = (*e).links[i as usize];
        let dl = (*desc).links[i as usize];
        if li != 0 && dl != 0 {
            vfx_cb_force_state_get_transform(pp(li), pp(dl), &mut forces[i as usize], frame as f32);
            forces[i as usize].pos.unrotate(&(*e).m28);
            forces[i as usize].pos = forces[i as usize].pos.add((*e).v1c);
            if *p32::<u8>(dl, 0xc) != 1 {
                forces[i as usize].dir.unrotate(&(*e).m28);
            }
        }
        i += 1;
    }
}
/// The binary's float constant 1/15 (0x581e68), in process and update_frame only (D27670).
const INV_15: f64 = (1.0f64 / 15.0) as f32 as f64;

/// EMITTER_SUBSTEPS(total): `total` is a float variable, or the constant `1.0f / 15.0f` (a double quotient).
unsafe fn substeps(e: *mut Recb0, desc: *mut EmDesc, forces: &mut [ForceParams; 3], total: f64) {
    let mut elapsed: f32 = 0.0;
    while w(elapsed) < total {
        let rest = total - w(elapsed);
        let step = (if (1.0f64 / 30.0) < rest { 1.0f64 / 30.0 } else { rest }) as f32;
        let mut p: *mut Rec28 = pp((*e).particles);
        while !p.is_null() {
            apply_forces(e, desc, p, forces.as_mut_ptr(), (*desc).num_links(), step);
            p = pp((*p).next);
            if up(p) == (*e).particles {
                break;
            }
        }
        elapsed += 0.5;
    }
}
/// EMITTER_DRIFT(total)
unsafe fn drift(e: *mut Recb0, desc: *mut EmDesc, total: f32) {
    let mut p: *mut Rec28 = pp((*e).particles);
    while !p.is_null() {
        apply_forces(e, desc, p, core::ptr::null_mut(), 0, total);
        p = pp((*p).next);
        if up(p) == (*e).particles {
            break;
        }
    }
}

/// 0x560a00 fx_recb0::move_particles
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_move_particles(e: *mut Recb0, desc: *mut EmDesc, t: f32, dt: f32) {
    move_particles(e, desc, t, dt);
}
unsafe fn move_particles(e: *mut Recb0, desc: *mut EmDesc, t: f32, dt: f32) {
    count(F_EM_MOVE_PARTICLES);
    if (*desc).num_links() > 0 {
        let prev = (*e).last_t;
        let mut first = ceil_i32((*e).last_t);
        let last = floor_i32(t);
        let mut forces = [ForceParams::default(); 3];
        let wrapped = t < prev;
        let stop = (*e).flags & 1 != 0;
        let ef = (*desc).end_frame();
        if prev < t && ((first as f64) > w(t) || (last as f64) < w(prev)) {
            force_transforms(e, desc, &mut forces, floor_i32(prev));
            let total = ((w(t) - w(prev)) * (1.0f64 / 15.0)) as f32;
            substeps(e, desc, &mut forces, w(total));
            return;
        }
        if w(prev) < first as f64 {
            force_transforms(e, desc, &mut forces, floor_i32(prev));
            let total = ((first as f64 - w(prev)) * (1.0f64 / 15.0)) as f32;
            substeps(e, desc, &mut forces, w(total));
        }
        while first.wrapping_rem(ef) < last.wrapping_rem(ef) {
            if wrapped && stop && first >= ef {
                let total = ((last.wrapping_sub(first)) as f64 * (1.0f64 / 15.0)) as f32;
                drift(e, desc, total);
                break;
            }
            force_transforms(e, desc, &mut forces, first.wrapping_rem(ef));
            substeps(e, desc, &mut forces, 1.0f64 / 15.0);
            first = first.wrapping_add(1);
        }
        if (last as f64) < w(t) {
            if wrapped && stop && last >= ef {
                let total = ((w(t) - last as f64) * (1.0f64 / 15.0)) as f32;
                drift(e, desc, total);
                return;
            }
            force_transforms(e, desc, &mut forces, last);
            let total = ((w(t) - last as f64) * (1.0f64 / 15.0)) as f32;
            substeps(e, desc, &mut forces, w(total));
        }
    } else {
        drift(e, desc, dt);
    }
}

/// vfx_channel::relocate (inline): frame and done cleared, the cursor 0, the data pointer moved.
unsafe fn channel_relocate(c: *mut Channel, base: *mut u8) {
    (*c).frame_bits &= 0x8000;
    (*c).cursor = 0;
    if (*c).data != 0 {
        (*c).data = (*c).data.wrapping_add(base as usize as u32);
    }
}

/// 0x561190 vfx_emitter_desc::relocate
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_emd_relocate(d: *mut EmDesc, header_base: *mut u8, base: *mut u8) {
    count(F_EMD_RELOCATE);
    vfx_cb_node_header_relocate(d as *mut c_void, header_base, base);
    vfx_cb_vec_channel_relocate((*d).offset.as_mut_ptr() as *mut c_void, base);
    vfx_cb_quat_channel_relocate((*d).orient.as_mut_ptr() as *mut c_void, base);
    channel_relocate(&mut (*d).ch_a0, base);
    channel_relocate(&mut (*d).ch_ac, base);
    channel_relocate(&mut (*d).ch_b8, base);
    channel_relocate(&mut (*d).ch_c4, base);
    channel_relocate(&mut (*d).ch_d0, base);
    channel_relocate(&mut (*d).rate_ch, base);
    for i in 0..3 {
        if (*d).links[i] != 0 {
            (*d).links[i] = (*d).links[i].wrapping_add(base as usize as u32);
        }
    }
}

/// 0x561220 fx_recb0::init
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_init(e: *mut Recb0, desc: *mut EmDesc) {
    count(F_EM_INIT);
    (*e).flags &= 0xff00_0000;
    (*e).w10 &= !(7 << 28);
    vfx_cb_v_zero(&mut (*e).v1c);
    make_identity(&mut (*e).m28);
    (*e).time = 0.0;
    if (*desc).start_frame() < 0 {
        (*e).last_t = (*desc).start_frame() as f32;
    } else {
        (*e).last_t = 0.0;
    }
    (*e).spawn_accum = 0.0;
    (*e).v64 = sample((*desc).offset.as_mut_ptr(), 0);
    (*e).w10 &= !(1 << 31);
}

/// 0x5612b0 fx_recb0::get_transform
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_get_transform(e: *mut Recb0, desc: *mut EmDesc, t: f32, wrapped: bool) {
    get_transform(e, desc, t, wrapped);
}
unsafe fn get_transform(e: *mut Recb0, desc: *mut EmDesc, t: f32, wrapped: bool) {
    count(F_EM_GET_TRANSFORM);
    let ef = (*desc).end_frame();
    let mut frame = cvtt(w(t));
    let mut next = frame.wrapping_add(1);
    if (frame as f32) >= (ef as f32) {
        if wrapped {
            frame = frame.wrapping_rem(ef);
        } else {
            frame = ef - 1;
        }
    }
    if (next as f32) >= (ef as f32) {
        if wrapped {
            next = next.wrapping_rem(ef);
        } else {
            next = frame;
        }
    }
    let frac = (w(t) - frame as f64) as f32;
    let w1 = cvtt(w(frac) * 255.0);
    let w0 = 255 - w1;
    let placed = (*e).w10 & (1 << 29) != 0;
    if !placed {
        let a = sample((*desc).offset.as_mut_ptr(), frame).mul(1.0 - frac);
        let b = sample((*desc).offset.as_mut_ptr(), next).mul(frac);
        (*e).v70 = a.add(b);
        let mut ca = CQ::default();
        let mut cb = CQ::default();
        vfx_cb_quat_ch_eval((*desc).orient.as_mut_ptr(), frame, &mut ca);
        let qa = unpack_short4(&ca);
        vfx_cb_quat_ch_eval((*desc).orient.as_mut_ptr(), next, &mut cb);
        let qb = unpack_short4(&cb);
        vfx_cb_q_slerp(&mut (*e).q7c, &qa, &qb, frac);
    }
    let blend = |c: *mut Channel| -> i16 {
        let a = ch_eval(c, frame) as i32;
        let b = ch_eval(c, next) as i32;
        (a.wrapping_mul(w0).wrapping_add(b.wrapping_mul(w1)) >> 8) as i16
    };
    (*e).size = blend(&mut (*desc).ch_b8);
    (*e).width = blend(&mut (*desc).ch_a0);
    (*e).depth = blend(&mut (*desc).ch_ac);
    (*e).speed = blend(&mut (*desc).ch_c4);
    (*e).speed_var = blend(&mut (*desc).ch_d0);
    let a = cvtt(w(vfx_cb_mat_curve48(em_material(desc), t)) * 255.0) as u32 & 0xff;
    (*e).flags = ((*e).flags & 0x00ff_ffff) | (a << 24);
    let bound = (*e).w10 & (1 << 28) != 0;
    if !placed && bound {
        let mut m = M43::default();
        let mut bm = M43::default();
        let mut brot = M3::default();
        vfx_cb_m43_bone(pp((*e).ci), ((*e).w10 & 0x0fff_ffff) as i32, &mut bm);
        vfx_cb_m43_get_rotation(&bm, &mut brot);
        let bpos = V3::new(bm.m[3][0], bm.m[3][1], bm.m[3][2]);
        let mut world = M43::default();
        vfx_cb_m43_from_pos_rot(&mut world, &bpos, &brot);
        (*e).v70 = m43_transform(&world, (*e).v70);
        vfx_cb_m43_set(&mut m, &(*e).q7c, &(*e).v70);
        let mp: *mut M43 = &mut m;
        vfx_cb_m43_set_product(mp, mp, &world); // m.set_product_4x4(m, world): this and a alias
        let mut r = Q4::default();
        vfx_cb_q_from_matrix_ref(&mut r, mp as *const M3);
        (*e).q7c = r;
    }
}

/// quaternion::unpack_short4 (inline): each component * (1.0f / 16383.0f), the constant folded in double.
#[inline(always)]
fn unpack_short4(q: &CQ) -> Q4 {
    const K: f64 = 1.0 / 16383.0;
    Q4 {
        x: (q.x as f64 * K) as f32,
        y: (q.y as f64 * K) as f32,
        z: (q.z as f64 * K) as f32,
        w: (q.w as f64 * K) as f32,
    }
}

/// matrix43::transform (inline): each component one sum in double.
#[inline(always)]
fn m43_transform(m: &M43, v: V3) -> V3 {
    let r = &m.m;
    V3::new(
        (w(v.x) * w(r[0][0]) + w(v.y) * w(r[1][0]) + w(v.z) * w(r[2][0]) + w(r[3][0])) as f32,
        (w(v.x) * w(r[0][1]) + w(v.y) * w(r[1][1]) + w(v.z) * w(r[2][1]) + w(r[3][1])) as f32,
        (w(v.x) * w(r[0][2]) + w(v.y) * w(r[1][2]) + w(v.z) * w(r[2][2]) + w(r[3][2])) as f32,
    )
}

/// 0x561670 fx_recb0::update
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_update(e: *mut Recb0, desc: *mut EmDesc, t: f32, pos: *const V3, orient: *const M3, wrapped: bool) {
    count(F_EM_UPDATE);
    if t == (*e).last_t {
        return;
    }
    let bound = (*e).w10 & (1 << 28) != 0;
    let stopped = (*e).flags & 1 != 0;
    if !bound || !stopped {
        if (*e).time > 0.0 {
            (*e).v4c = (*e).v70;
            (*e).v4c.unrotate(&(*e).m28);
            (*e).v4c = (*e).v4c.add((*e).v1c);
        }
        if !pos.is_null() {
            (*e).v1c = *pos;
        } else {
            vfx_cb_v_zero(&mut (*e).v1c);
        }
        if !orient.is_null() {
            (*e).m28 = *orient;
        }
        if (*e).w10 >> 31 == 0 {
            (*e).w10 |= 1 << 31;
            (*e).v64 = (*e).v64.add((*e).v1c);
        }
        get_transform(e, desc, t, wrapped);
        (*e).v58 = (*e).v70;
        (*e).v58.unrotate(&(*e).m28);
        (*e).v58 = (*e).v58.add((*e).v1c);
        if (*e).time == 0.0 {
            (*e).v4c = (*e).v58;
        }
        let mut i = 0;
        while i < (*desc).num_links() {
            let li = (*e).links[i as usize];
            let dl = (*desc).links[i as usize];
            if li != 0 && dl != 0 {
                vfx_cb_force_state_update(pp(li), pp(dl), t);
            }
            i += 1;
        }
    }
    let ef = (*desc).end_frame();
    let dt = ((if wrapped { ef as f64 - w((*e).last_t) + w(t) } else { w(t) - w((*e).last_t) }) * (1.0f64 / 15.0)) as f32;
    let add = if (*e).last_t < 0.0 { w(t) * (1.0f64 / 15.0) } else { w(dt) };
    (*e).time = (w((*e).time) + add) as f32;
    let mut n = 0;
    let mut p: *mut Rec28 = pp((*e).particles);
    while !p.is_null() {
        let a = age(p);
        if a >= 0.0 {
            n += 1;
            set_life(p, a + dt);
            if ((*p).life as u16) >= (*p).lifetime {
                set_life(p, -1.0);
                (*e).num_live = (*e).num_live.wrapping_sub(1);
            }
        }
        p = pp((*p).next);
        if up(p) == (*e).particles {
            break;
        }
    }
    if n == 0 {
        (*e).num_live = 0;
    }
    let vel = (*e).v58.sub((*e).v4c).div(dt);
    move_particles(e, desc, t, dt);
    if (*e).flags & 1 == 0 {
        spawn(e, desc, t, dt, &vel);
    }
    (*e).last_t = t;
}

/// get_fade (inline in the emitter object): (size, fade, alpha).
unsafe fn get_fade(e: *mut Recb0, desc: *mut EmDesc, agev: f32, life: f32) -> (f32, f32, f32) {
    let a = agev / life;
    let mut size = fixed12((*e).size) * 4.0;
    let fin = ((*desc).size_fade_in as f64 * (1.0f64 / 255.0)) as f32;
    let fade;
    if fin > a {
        fade = a / fin;
    } else {
        let fout = ((*desc).size_fade_out as f64 * (1.0f64 / 255.0)) as f32;
        if fout < a {
            fade = ((1.0 - w(a)) / (1.0 - w(fout))) as f32;
        } else {
            fade = 1.0;
        }
    }
    size *= fade;
    let ab = ((*e).flags >> 24) as f64;
    let mut alpha = ab as f32;
    let f2e = fixed8((*desc).alpha_fade_in);
    if f2e > a {
        alpha = (ab * (w(a) / w(f2e))) as f32;
    } else {
        let f30 = fixed8((*desc).alpha_fade_out);
        if f30 < a {
            alpha = (ab * ((1.0 - w(a)) / (1.0 - w(f30)))) as f32;
        }
    }
    (size, fade, alpha)
}
/// get_bitmaps: layer 0's bitmap (the only one render uses; layer 1's is fetched too, as the C++).
unsafe fn get_bitmaps(desc: *mut EmDesc, p: *mut Rec28) -> (i32, i32) {
    let mat = em_material(desc);
    if (*desc).bit(18) {
        let f = age(p) / lifetime(p);
        (
            vfx_cb_layer_frame_bitmap_frac(&mut (*mat).layers[0], f),
            vfx_cb_layer_frame_bitmap_frac(&mut (*mat).layers[1], f),
        )
    } else {
        let f = age(p) * 15.0;
        (vfx_cb_layer_frame_bitmap(&mut (*mat).layers[0], f), vfx_cb_layer_frame_bitmap(&mut (*mat).layers[1], f))
    }
}
unsafe fn get_color(desc: *mut EmDesc, mat: *mut Material, t: f32) -> [u8; 3] {
    if (*desc).bit(16) {
        return [255, 255, 255];
    }
    let v = vfx_cb_mat_curve44(mat, t);
    let c = |amb: f32| -> u8 { cvtt(w(if v > amb { v } else { amb }) * 255.0) as u8 };
    [c(light_ambient_r), c(light_ambient_g), c(light_ambient_b)]
}

/// 0x561ec0 fx_recb0::render
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_em_render(e: *mut Recb0, desc: *mut EmDesc, t: f32) {
    count(F_EM_RENDER);
    if (*e).w10 & (1 << 30) != 0 {
        return;
    }
    vfx_cb_gr_start_instance(&(*e).v64, core::ptr::addr_of!(identity_matrix), 1);
    let mat = em_material(desc);
    let flat = (*desc).bit(24);
    let mode = if !flat {
        vfx_cb_mode(if ((*mat).flags & 0x40) != 0 || (*desc).bit(16) { 0 } else { 1 })
    } else {
        vfx_cb_mode(if ((*mat).flags & 0x40) != 0 { 2 } else { 3 })
    };
    let mut p: *mut Rec28 = pp((*e).particles);
    while !p.is_null() {
        let a = age(p);
        let life = lifetime(p);
        if a >= 0.0 && a < life {
            let (size, fade, alpha) = get_fade(e, desc, a, life);
            if alpha >= 0.03 {
                let mut pos = (*p).pos;
                if !flat {
                    let (bm0, _bm1) = get_bitmaps(desc, p);
                    let c = get_color(desc, mat, t);
                    let al = cvtt(w(alpha)) as u8;
                    vfx_cb_gr_set_texture(bm0, -1);
                    vfx_cb_gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, al as i32);
                    vfx_cb_gr_bitmap_3d(&mut pos, fixed12((*p).angle), size, mode);
                } else {
                    // get_billboard_axes
                    let mut eye = V3::default();
                    let mut eye_m = M3::default();
                    vfx_cb_gr_get_eye(&mut eye, &mut eye_m);
                    let vel = (*p).vel;
                    let ppos = (*p).pos;
                    let mut side = eye_m.f.cross(vel);
                    vfx_cb_v_normalize_safe(&mut side);
                    let va = ppos.add(side.mul(size).mul(0.25));
                    let vb = ppos.sub(side.mul(size).mul(0.25));
                    let _ = fade; // the first tip (scaled by fade) is overwritten at once (D13601)
                    let vc = ppos.sub(vel.div(15.0).mul(1.6).mul(fixed8((*desc).stretch)));
                    let c = get_color(desc, mat, t);
                    let k = |m: u8, x: u8| -> u8 { cvtt((m as i32 * x as i32) as f64 * (1.0f64 / 255.0)) as u8 };
                    let rgb = [k((*mat).color[0], c[0]), k((*mat).color[1], c[1]), k((*mat).color[2], c[2])];
                    vfx_cb_gr_flat_triangle(&va, &vb, &vc, rgb.as_ptr(), cvtt(w(alpha)) as u8, mode);
                }
            }
        }
        if (*p).next == (*e).particles {
            break;
        }
        p = pp((*p).next);
    }
    vfx_cb_gr_stop_instance();
}

// =================================================================================================================
// vsdk/unnamed_vfx_mesh_0x562a30.cpp
// =================================================================================================================

/// 0x562a60 cmd_dump_mesh_frames (the console's bool command macro; the console state through the shim:
/// 0 calling_a_command_function, 1 process_command then arg_type, 2 doing_help_for_comand, 3 the help text,
/// 4 checking_status_for_command, 5 the status text).
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_cmd_dump_mesh_frames() {
    count(F_CMD_DUMP_MESH_FRAMES);
    const ARG_TRUE: i32 = 0x40;
    const ARG_FALSE: i32 = 0x80;
    const ARG_NONE: i32 = 0x01;
    if vfx_cb_dump_mesh_frames_command(0) != 0 {
        let at = vfx_cb_dump_mesh_frames_command(1); console_stop!();
        if at & ARG_TRUE != 0 {
            Dump_mesh_frames = true;
        } else if at & ARG_FALSE != 0 {
            Dump_mesh_frames = false;
        } else if at & ARG_NONE != 0 {
            Dump_mesh_frames = !Dump_mesh_frames;
        }
    }
    if vfx_cb_dump_mesh_frames_command(2) != 0 {
        vfx_cb_dump_mesh_frames_command(3);
    }
    if vfx_cb_dump_mesh_frames_command(4) != 0 {
        vfx_cb_dump_mesh_frames_command(5);
    }
}

/// 0x562b20 fx_rec98::init
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_m_init(m: *mut Rec98, desc: *mut NodeDesc) {
    count(F_M_INIT);
    (*m).v00 = (*desc).pos;
    (*m).w1c = ((*m).w1c & !(7 << 29)) | (1 << 31);
    make_identity(&mut (*m).m5c);
    (*m).v20 = V3::new(0.0, 0.0, 0.0);
    make_identity(&mut (*m).m2c);
    (*m).glow = 0;
}

/// 0x562b90 fx_rec98::stub_ret10
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_m_stub_ret10(_m: *mut Rec98, _a: i32, _b: i32, _c: i32, _d: i32) {
    count(F_M_STUB_RET10);
}

/// 0x562ba0 fx_rec98::render
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_m_render(m: *mut Rec98, desc: *mut NodeDesc, t: f32, pos: *const V3, orient: *const M3) {
    count(F_M_RENDER);
    if m != vfx_last_mesh_instance {
        vfx_last_mesh_instance = m;
        vfx_cb_pub_update_frame(m, desc, t);
    }
    if (*m).w1c >> 31 != 0 {
        return;
    }
    if !pos.is_null() {
        (*m).v50 = *pos;
    }
    if !orient.is_null() {
        (*m).m5c = *orient;
    }
    if (*desc).is_billboard() {
        vfx_cb_pub_render_billboards(m, desc, t);
    } else {
        vfx_cb_pub_render_mesh(m, desc, t);
    }
    if (*desc).glow_name != 0 {
        let mut p = (*m).v00;
        p.unrotate(&(*m).m5c);
        p = p.add((*m).v50);
        vfx_cb_gr_set_texture((*desc).glow_bm, -1);
        vfx_cb_gr_set_color(255, 255, 255, vfx_cb_gr_get_point_fog_value(255, &p));
        vfx_cb_gr_bitmap_3d(&mut p, 0.0, (*desc).glow_radius, vfx_cb_mode(0));
    }
}

#[inline(always)]
unsafe fn nd_material(desc: *mut NodeDesc, i: i32) -> *mut Material {
    let mi = *p32::<u8>((*desc).materials, i as u32) as i32;
    idx((*pp::<Base>((*desc).base)).materials, mi, SZ_MATERIAL)
}
#[inline(always)]
unsafe fn curve34_mode(m: *mut Material) -> i32 {
    (((*m).flags << 13) as i16 >> 13) as i32
}

/// 0x562ca0 fx_rec98::render_billboards
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_m_render_billboards(m: *mut Rec98, desc: *mut NodeDesc, t: f32) {
    count(F_M_RENDER_BILLBOARDS);
    let mat = nd_material(desc, 0);
    let a = vfx_cb_mat_curve48(mat, t) * (*m).alpha;
    if (*desc).vis() & 1 != 0 {
        let mut p = (*m).v00;
        p.unrotate(&(*m).m5c);
        p = p.add((*m).v50);
        let mode = vfx_cb_mode(if (*mat).flags & 0x40 != 0 { 0 } else { 1 });
        vfx_cb_gr_set_texture(vfx_cb_layer_frame_bitmap(&mut (*mat).layers[0], t), -1);
        vfx_cb_gr_set_color(255, 255, 255, vfx_cb_gr_get_point_fog_value(cvtt(w(a)), &p));
        vfx_cb_gr_bitmap_3d_oriented(&p, 0.0, (*m).width, (*m).height, mode);
        if curve34_mode(mat) == 1 {
            let c = vfx_cb_mat_curve34(mat, t);
            vfx_cb_gr_set_texture(vfx_cb_layer_frame_bitmap(&mut (*mat).layers[1], t), -1);
            let k = cvtt(w(c) * 255.0);
            vfx_cb_gr_set_color(k, k, k, vfx_cb_gr_get_point_fog_value(cvtt(w(c) * w(a)), &p));
            vfx_cb_gr_bitmap_3d_oriented(&p, 0.0, (*m).width, (*m).height, mode);
        }
        return;
    }
    if (*desc).vis() & 0x800 != 0 {
        let mut p0 = (*m).v00.add((*m).v80.mul((*m).height).mul(0.5));
        p0.unrotate(&(*m).m5c);
        p0 = p0.add((*m).v50);
        let mut p1 = (*m).v00.sub((*m).v80.mul((*m).height).mul(0.5));
        p1.unrotate(&(*m).m5c);
        p1 = p1.add((*m).v50);
        vfx_cb_gr_set_texture(vfx_cb_layer_frame_bitmap(&mut (*mat).layers[0], t), -1);
        vfx_cb_gr_set_color(255, 255, 255, vfx_cb_gr_get_point_fog_value(cvtt(w(a)), &p1));
        vfx_cb_gr_line_quad_3d(&p0, &p1, (*m).width, vfx_cb_mode(0));
        if curve34_mode(mat) == 1 {
            let c = vfx_cb_mat_curve34(mat, t);
            vfx_cb_gr_set_texture(vfx_cb_layer_frame_bitmap(&mut (*mat).layers[1], t), -1);
            let k = cvtt(w(c) * 255.0);
            vfx_cb_gr_set_color(k, k, k, vfx_cb_gr_get_point_fog_value(cvtt(w(c) * w(a)), &p1));
            vfx_cb_gr_line_quad_3d(&p0, &p1, (*m).width, vfx_cb_mode(0));
        }
    }
}

// The mesh records' inline accessors.
#[inline(always)]
unsafe fn vec_eval(c: u32, frame: i32) -> V3 {
    let mut v = V3::default();
    vfx_cb_vec_ch_eval(pp(c), frame, &mut v);
    v
}
#[inline(always)]
unsafe fn get_vertex(vertices: u32, i: i32) -> V3 {
    let data = *p32::<u32>(vertices, 0);
    let r = |k: i32| -> f32 { fixed8(*idx::<i16>(data, i.wrapping_mul(3).wrapping_add(k), 2)) };
    V3::new(r(0), r(1), r(2))
}
#[inline(always)]
unsafe fn sprite_pos(s: u32) -> V3 {
    V3::new(fixed8(*p32::<i16>(s, 4)), fixed8(*p32::<i16>(s, 6)), fixed8(*p32::<i16>(s, 8)))
}
/// vfx_mesh_xform::get_pos: `(fixed4 ? pos.eval(f) * 0.0625f : pos.eval(f)) + origin`.
#[inline(always)]
unsafe fn xform_get_pos(x: u32, fixed4: i32, frame: i32) -> V3 {
    let v = vec_eval(x.wrapping_add(0xc), frame);
    let v = if fixed4 != 0 { v.mul(0.0625) } else { v };
    v.add(*p32::<V3>(x, 0))
}
#[inline(always)]
unsafe fn xform_get_rot(x: u32, frame: i32) -> Q4 {
    let mut c = CQ::default();
    vfx_cb_quat_ch_eval(p32(x, 0x54), frame, &mut c);
    unpack_short4(&c)
}
#[inline(always)]
fn vmul(a: V3, b: V3) -> V3 {
    V3::new(a.x * b.x, a.y * b.y, a.z * b.z)
}

/// 0x563a40 fx_rec98::update_frame
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_m_update_frame(m: *mut Rec98, desc: *mut NodeDesc, t: f32) {
    count(F_M_UPDATE_FRAME);
    let d = &mut *desc;
    let tsec = (w(t) * INV_15) as f32;
    let mut frame = ((d.mesh_flags >> 6) as i32) as f32;
    frame = (w(frame) * (w(tsec) - w(d.start_time))) as f32;
    if frame < 0.0 || (d.num_frames as f32) < frame {
        (*m).w1c |= 1 << 31;
        return;
    }
    let f0 = cvtt(w(frame));
    let mut frac = (w(frame) - f0 as f64) as f32;
    let mut f1 = f0.wrapping_add(1);
    if d.vis() & 2 != 0 {
        frac = 0.0;
    }
    if f1 >= d.num_frames as i32 {
        f1 = d.num_frames as i32 - 1;
    }
    let verts = core::ptr::addr_of_mut!(vfx_mesh_verts) as *mut V3;
    let nv = d.num_verts as i32;
    let x64 = d.mesh_flags & 4 != 0;
    let billboard = d.is_billboard();

    if (d.vis() >> 2) & 1 != 0 {
        if billboard {
            let u = 1.0 - frac;
            let an = d.anim;
            (*m).v00 = vec_eval(an.wrapping_add(0x18), f0).mul(u).add(vec_eval(an.wrapping_add(0x18), f1).mul(frac));
            let a0 = fixed8(ch_eval(pp(an), f0)) * u;
            (*m).width = (w(a0) + w(fixed8(ch_eval(pp(an), f1))) * w(frac)) as f32;
            let b0 = fixed8(ch_eval(pp(an.wrapping_add(0xc)), f0)) * u;
            (*m).height = (w(b0) + w(fixed8(ch_eval(pp(an.wrapping_add(0xc)), f1))) * w(frac)) as f32;
        } else if d.mesh_flags & 0x10 == 0 {
            let mo = d.morph;
            (*m).v00 = *p32::<V3>(mo, 4);
            let ch = *p32::<u32>(mo, 0);
            let mut i = 0;
            while i < nv {
                let u = 1.0 - frac;
                let c = ch.wrapping_add((i as u32).wrapping_mul(0x24));
                let mut v = vec_eval(c, f0).mul(u).add(vec_eval(c, f1).mul(frac));
                if x64 {
                    v = v.mul(64.0);
                }
                *verts.add(i as usize) = v.add((*m).v00);
                i += 1;
            }
        } else {
            (*m).v00 = *p32::<V3>(d.vertices, 4);
            let mut i = 0;
            while i < nv {
                let mut v = get_vertex(d.vertices, i);
                if x64 {
                    v = v.mul(64.0);
                }
                *verts.add(i as usize) = v.add((*m).v00);
                i += 1;
            }
        }
    } else if d.mesh_flags & 2 != 0 {
        let tf = tsec * 30.0;
        let ticks = cvtt(w(tf) * 160.0);
        let sf = d.start_time * 30.0;
        let start = cvtt(w(sf) * 160.0);
        let rest_pos = d.rest_pos;
        let mut rest_rot = M3::default();
        let rq = unpack_short4(&d.rest_rot);
        vfx_cb_q_to_matrix_b(&rq, &mut rest_rot);
        let rest_scale = d.rest_scale;
        let track: *mut c_void = pp(d.track);
        let fx4 = ((d.mesh_flags >> 3) & 1) as i32;
        let mut pos = V3::default();
        if vfx_cb_track_num_keys(track, 0) > 0 {
            vfx_cb_track_get_position(track, ticks.wrapping_sub(start), &mut pos);
        } else {
            pos = xform_get_pos(d.xform, fx4, 0);
        }
        let mut rot = M3::default();
        if vfx_cb_track_num_keys(track, 1) > 0 {
            let mut tq = Q4::default();
            vfx_cb_track_get_rotation(track, ticks.wrapping_sub(start), &mut tq);
            vfx_cb_q_to_matrix_b(&tq, &mut rot);
        } else {
            let q = xform_get_rot(d.xform, 0);
            vfx_cb_q_to_matrix_b(&q, &mut rot);
        }
        let mut scale = V3::default();
        if vfx_cb_track_num_keys(track, 2) > 0 {
            vfx_cb_track_get_scale(track, ticks.wrapping_sub(start), &mut scale);
        } else {
            scale = vec_eval(d.xform.wrapping_add(0x30), 0);
        }
        if billboard {
            (*m).v00 = sprite_pos(d.sprite);
        } else {
            (*m).v00 = *p32::<V3>(d.vertices, 4);
        }
        if !billboard {
            let mut i = 0;
            while i < nv {
                let mut v = get_vertex(d.vertices, i);
                if x64 {
                    v = v.mul(64.0);
                }
                v = v.add((*m).v00);
                v = vmul(rest_scale, v);
                v.unrotate(&rest_rot);
                v = v.add(rest_pos);
                v = vmul(scale, v);
                v.unrotate(&rot);
                v = v.add(pos);
                *verts.add(i as usize) = v;
                i += 1;
            }
        } else {
            let sw = fixed8(*p32::<i16>(d.sprite, 0));
            let sh = fixed8(*p32::<i16>(d.sprite, 2));
            (*m).width = fabs_f64(w(sw) * w(scale.x) * w(rest_scale.x)) as f32;
            (*m).height = fabs_f64(w(sh) * w(scale.z) * w(rest_scale.z)) as f32;
        }
        let mut v = vmul(rest_scale, (*m).v00);
        v.unrotate(&rest_rot);
        v = v.add(rest_pos);
        v = vmul(scale, v);
        v.unrotate(&rot);
        (*m).v00 = v.add(pos);
    } else {
        let mut rot = M3::default();
        let q0 = xform_get_rot(d.xform, f0);
        let q1 = xform_get_rot(d.xform, f1);
        let mut q = Q4::default();
        vfx_cb_q_slerp(&mut q, &q0, &q1, frac);
        vfx_cb_q_to_matrix_b(&q, &mut rot);
        let u = 1.0 - frac;
        let sc = d.xform.wrapping_add(0x30);
        let scale = vec_eval(sc, f0).mul(u).add(vec_eval(sc, f1).mul(frac));
        if billboard {
            let sw = fixed8(*p32::<i16>(d.sprite, 0));
            let sh = fixed8(*p32::<i16>(d.sprite, 2));
            (*m).width = fabs_f64(w(sw) * w(scale.x)) as f32;
            (*m).height = fabs_f64(w(sh) * w(scale.z)) as f32;
            (*m).v00 = sprite_pos(d.sprite);
        } else {
            (*m).v00 = *p32::<V3>(d.vertices, 4);
        }
        let mut v = vmul(scale, (*m).v00);
        v.unrotate(&rot);
        let fx4 = ((d.mesh_flags >> 3) & 1) as i32;
        let pos = xform_get_pos(d.xform, fx4, f0).mul(u).add(xform_get_pos(d.xform, fx4, f1).mul(frac));
        (*m).v00 = v.add(pos);
        if !billboard {
            let mut i = 0;
            while i < nv {
                let mut v = get_vertex(d.vertices, i);
                v = vmul(scale, v);
                v.unrotate(&rot);
                v = v.add(pos);
                if x64 {
                    v = v.mul(64.0);
                }
                *verts.add(i as usize) = v;
                i += 1;
            }
        }
    }

    let shown = vfx_cb_bitarray_get(core::ptr::addr_of_mut!(d.frames_data) as *mut c_void, f1) != 0;
    (*m).w1c = ((*m).w1c & 0x7fff_ffff) | (((!shown) as u32) << 31);

    if !billboard {
        let uvs = core::ptr::addr_of_mut!(vfx_mesh_face_uvs) as *mut [i16; 6];
        let nf = d.num_faces as i32;
        if (d.vis() & 0x100) != 0 && (d.mesh_flags & 0x20) == 0 {
            let mut i = 0;
            while i < nf {
                let u = 1.0 - frac;
                let an = d.uv_anims.wrapping_add((i as u32).wrapping_mul(0x48));
                for j in 0..3u32 {
                    let cu = an.wrapping_add(j * 0xc);
                    let cv = an.wrapping_add(0x24 + j * 0xc);
                    let su = (w(fixed12(ch_eval(pp(cu), f0))) * w(u) + w(fixed12(ch_eval(pp(cu), f1))) * w(frac)) as f32;
                    (*uvs.add(i as usize))[j as usize] = to_fixed12(su) as i16;
                    let sv = (w(fixed12(ch_eval(pp(cv), f0))) * w(u) + w(fixed12(ch_eval(pp(cv), f1))) * w(frac)) as f32;
                    (*uvs.add(i as usize))[3 + j as usize] = to_fixed12(sv) as i16;
                }
                i += 1;
            }
        } else {
            let mut i = 0;
            while i < nf {
                let src = idx::<i16>(d.face_uvs, i, 0xc);
                for j in 0..3usize {
                    (*uvs.add(i as usize))[j] = to_fixed12(fixed12(*src.add(j))) as i16;
                    (*uvs.add(i as usize))[3 + j] = to_fixed12(fixed12(*src.add(3 + j))) as i16;
                }
                i += 1;
            }
        }
    }
    let line = d.vis() & 0x800 != 0;
    if line {
        (*m).v80 = d.line_axis;
    }

    if (*m).w1c & (1 << 30) != 0 {
        if !billboard {
            let mut i = 0;
            while i < nv {
                let v = &mut *verts.add(i as usize);
                v.unrotate(&(*m).m2c);
                *v = v.add((*m).v20);
                i += 1;
            }
        }
        (*m).v00.unrotate(&(*m).m2c);
        (*m).v00 = (*m).v00.add((*m).v20);
        if line {
            (*m).v80.unrotate(&(*m).m2c);
        }
        return;
    }
    if (*m).w1c & (1 << 29) != 0 {
        let mut bone = M43::default();
        vfx_cb_m43_bone(pp((*m).ci), ((*m).w1c & 0x0fff_ffff) as i32, &mut bone);
        if !billboard {
            let mut i = 0;
            while i < nv {
                *verts.add(i as usize) = m43_transform(&bone, *verts.add(i as usize));
                i += 1;
            }
        }
        (*m).v00 = m43_transform(&bone, (*m).v00);
        if line {
            let mut r = M3::default();
            vfx_cb_m43_get_rotation(&bone, &mut r);
            (*m).v80.unrotate(&r);
        }
    }
}
#[inline(always)]
fn fabs_f64(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & 0x7fff_ffff_ffff_ffff)
}

/// 0x5645b0 vfx_node_desc::relocate
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_nd_relocate(d: *mut NodeDesc, header_base: *mut u8, base: *mut u8) {
    count(F_ND_RELOCATE);
    let bb = base as usize as u32;
    let rel = |f: &mut u32| {
        if *f != 0 {
            *f = f.wrapping_add(bb);
        }
    };
    rel(&mut (*d).frames_data);
    vfx_cb_node_header_relocate(d as *mut c_void, header_base, base);
    rel(&mut (*d).faces);
    rel(&mut (*d).vnormals);
    rel(&mut (*d).materials);
    rel(&mut (*d).morph);
    rel(&mut (*d).anim);
    rel(&mut (*d).uv_anims);
    rel(&mut (*d).vertices);
    rel(&mut (*d).sprite);
    rel(&mut (*d).face_uvs);
    rel(&mut (*d).track);
    rel(&mut (*d).xform);
    vfx_cb_reloc_ptr(&mut (*d).glow_name as *mut u32 as *mut c_void, header_base);
    (*d).glow_bm = -1;
    if (*d).uv_anims != 0 {
        let mut i: u32 = 0;
        while i < (*d).num_faces as u32 {
            vfx_cb_face_uv_anim_relocate(p32((*d).uv_anims, i.wrapping_mul(0x48)), base);
            i += 1;
        }
    }
    if (*d).vnormals != 0 {
        let mut i: u32 = 0;
        while i < (*d).num_vnormals as u32 {
            rel(&mut *p32::<u32>((*d).vnormals, i.wrapping_mul(0xc).wrapping_add(4)));
            i += 1;
        }
    }
    if (*d).anim != 0 {
        let an = (*d).anim;
        channel_relocate(pp(an), base);
        channel_relocate(pp(an.wrapping_add(0xc)), base);
        vfx_cb_vec_channel_relocate(p32(an, 0x18), base);
    }
    if (*d).morph != 0 {
        let mo = (*d).morph;
        rel(&mut *p32::<u32>(mo, 0));
        let ch = *p32::<u32>(mo, 0);
        let mut i = 0;
        while i < (*d).num_verts as i32 {
            vfx_cb_vec_channel_relocate(idx(ch, i, 0x24), base);
            i += 1;
        }
    }
    if (*d).vertices != 0 {
        rel(&mut *p32::<u32>((*d).vertices, 0));
    }
    if ((*d).mesh_flags & 2) != 0 && (*d).track != 0 {
        vfx_cb_anim_track_relocate(pp((*d).track), base);
    }
    if (*d).xform != 0 {
        let x = (*d).xform;
        vfx_cb_vec_channel_relocate(p32(x, 0xc), base);
        vfx_cb_vec_channel_relocate(p32(x, 0x30), base);
        vfx_cb_quat_channel_relocate(p32(x, 0x54), base);
    }
    (*d).glow_bm = 0;
}

extern "C" {
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_bitmaps_load")] fn vfx_cb_bm_load(name: *const u8, path: i32, flags: i32) -> i32;
}

/// 0x564720 vfx_node_desc::load_bitmap
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_nd_load_bitmap(d: *mut NodeDesc, flags: i32) {
    count(F_ND_LOAD_BITMAP);
    if (*d).glow_name != 0 {
        (*d).glow_bm = vfx_cb_bm_load(pp((*d).glow_name), -1, flags);
        if (*d).glow_bm == 0 {
            (*d).glow_bm = vfx_cb_bm_load(pp((*d).glow_name), -1, -1);
        }
    }
}

extern "C" {
    static mut gr_vertex_pool: [[u8; 0x30]; 4000];
    static mut vfx_mesh_sort_buf: [SortEntry; 8000];
    static mut vfx_mesh_sort_count: i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_collect_enabled")] fn vfx_cb_lights_collect_enabled();
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_select_nearest")] fn vfx_cb_lights_select_nearest(a: i32, pos: *const V3, radius: f32) -> i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_transform_selection")] fn vfx_cb_lights_transform_selection();
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_pop_selection")] fn vfx_cb_lights_pop_selection();
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_shade_vertices")] fn vfx_cb_lights_shade_vertices(r: *mut u8, g: *mut u8, b: *mut u8, pos: *const V3, n: *const V3, dynamic: bool, dynamic_only: bool, colour: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_rotate_vertices")] fn vfx_cb_gr_rotate_vertices(out: *mut u8, inp: *const V3, n: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_vq_perp")] fn vfx_cb_vector3_perp(out: *mut V3, p0: *const V3, p1: *const V3, p2: *const V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_check_normal_facing")] fn vfx_cb_gr_check_normal_facing(n: *const V3, p: *const V3) -> bool;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_sort_by_float_key")] fn vfx_cb_sort_by_float_key(e: *mut SortEntry, n: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_begin")] fn vfx_cb_gr_poly_begin(buffered: bool, z: f32, a2: i32, fixed_depth: bool, depth: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_vertex")] fn vfx_cb_gr_poly_vertex(v: *mut u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_lights_env_map_uv")] fn vfx_cb_gr_env_map_uv(u: *mut f32, v: *mut f32, pos: *const V3, n: *const V3);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_set_texture")] fn vfx_cb_gr_poly_set_texture(mode: u32, bm: i32, r: u8, g: u8, b: u8, a: u8, stage: i32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_uv")] fn vfx_cb_gr_poly_uv(u: f32, v: f32);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_rgb")] fn vfx_cb_gr_poly_rgb(r: u8, g: u8, b: u8);
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_alpha")] fn vfx_cb_gr_poly_alpha(a: u8);
    fn vfx_cb_gr_get_fog_value(a: i32, z: f32) -> i32;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_bitmaps_has_alpha")] fn vfx_cb_bm_has_alpha(bm: i32) -> bool;
    #[cfg_attr(feature = "retired_vfx", link_name = "rs_gr3d_poly_end")] fn vfx_cb_gr_poly_end() -> bool;
}

/// gr_sort_entry (8 bytes: the key, the face index in the low word of the second).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortEntry {
    pub key: f32,
    pub value: i32,
}

/// gr::Mode(1, 1, 0, 3, 1, 0), the environment pass.
const MODE_ENV: u32 = ((((((0u32 << 5) | 1) << 5 | 3) << 5 | 0) << 5 | 1) << 5) | 1;

/// vfx_vnormal (0xc): dword 0 done:1, vertex:11, nx:8, ny:8, count:4; faces (PTR32 ushort *) +4; r, g, b, nz +8.
#[inline(always)]
unsafe fn vn_unpack_normal(n: *const u8) -> V3 {
    const K: f64 = 1.0 / 127.5;
    let d = *(n as *const u32);
    let nx = (d >> 12) & 0xff;
    let ny = (d >> 20) & 0xff;
    let nz = *n.add(11) as u32;
    V3::new((nx as f64 * K - 1.0) as f32, (ny as f64 * K - 1.0) as f32, (nz as f64 * K - 1.0) as f32)
}
#[inline(always)]
fn pack_component(c: f32) -> u32 {
    let v = ((w(c) + 1.0) * 127.5) as f32;
    let v = if 255.0 < v { 255.0 } else { v };
    let v = if 0.0 > v { 0.0 } else { v };
    cvtt(w(v)) as u32
}
#[inline(always)]
unsafe fn vn_pack_normal(n: *mut u8, s: &V3) {
    let d = n as *mut u32;
    let nx = pack_component(s.x) & 0xff;
    *d = (*d & !(0xff << 12)) | (nx << 12);
    let ny = pack_component(s.y) & 0xff;
    *d = (*d & !(0xff << 20)) | (ny << 20);
    *n.add(11) = pack_component(s.z) as u8;
}
/// vfx_face::get_normal: the signed bytes of dword 0 (bits 8-15, 16-23, 24-31).
#[inline(always)]
unsafe fn face_normal(f: *const u8) -> V3 {
    const K: f64 = 1.0 / 127.5;
    let d = *(f as *const i32);
    let nx = (d << 16) >> 24;
    let ny = (d << 8) >> 24;
    let nz = d >> 24;
    V3::new((nx as f64 * K - 1.0) as f32, (ny as f64 * K - 1.0) as f32, (nz as f64 * K - 1.0) as f32)
}
#[inline(always)]
unsafe fn face_material(f: *const u8) -> i32 {
    *(f as *const i8) as i32
}
#[inline(always)]
fn round_to_int(f: f32) -> i32 {
    cvtt(w(f) + 0.5)
}

/// 0x562f60 fx_rec98::render_mesh
#[no_mangle]
pub unsafe extern "C" fn rs_vfx_m_render_mesh(m: *mut Rec98, desc: *mut NodeDesc, t: f32) {
    count(F_M_RENDER_MESH);
    let d = &mut *desc;
    if d.num_faces == 0 {
        return;
    }
    let mut center = (*m).v00;
    center.unrotate(&(*m).m5c);
    center = center.add((*m).v50);
    vfx_cb_gr_start_instance(&(*m).v50, &(*m).m5c, 1);
    vfx_cb_lights_collect_enabled();
    vfx_cb_lights_select_nearest(-1, &center, d.glow_radius);
    vfx_cb_lights_transform_selection();
    let mut i = 0;
    while i < d.num_vnormals as i32 {
        *idx::<u32>(d.vnormals, i, 0xc) &= !1;
        i += 1;
    }
    let verts = core::ptr::addr_of_mut!(vfx_mesh_verts) as *mut V3;
    let pool = core::ptr::addr_of_mut!(gr_vertex_pool) as *mut [u8; 0x30];
    vfx_cb_gr_rotate_vertices(pool as *mut u8, verts, d.num_verts as i32);
    vfx_mesh_sort_count = 0;
    let buf = core::ptr::addr_of_mut!(vfx_mesh_sort_buf) as *mut SortEntry;
    let mut sort = buf;
    let level = (*m).w1c & (1 << 28) != 0;

    i = 0;
    while i < d.num_faces as i32 {
        let face: *mut u8 = idx(d.faces, i, 0x1c);
        let fm = face_material(face);
        if fm < 0 {
            // sprintf(msg, "Face is missing a material -- mesh %s\n", desc->name) into a local nothing reads
            i += 1;
            continue;
        }
        let mat = nd_material(desc, fm);
        if (*mat).layers[0].bitmap <= 0 && (*mat).layers[1].bitmap <= 0 {
            i += 1;
            continue;
        }
        let mut gv: [*mut u8; 3] = [core::ptr::null_mut(); 3];
        let mut vn: [*mut u8; 3] = [core::ptr::null_mut(); 3];
        let mut codes: u8 = 0xff;
        for k in 0..3 {
            let vi = *(face.add(4 + 2 * k) as *const u16) as usize;
            gv[k] = (*pool.add(vi)).as_mut_ptr();
            vn[k] = idx(d.vnormals, *(face.add(0x16 + 2 * k) as *const u16) as i32, 0xc);
            codes &= *gv[k].add(0x18);
        }
        if codes != 0 {
            i += 1;
            continue;
        }
        let fv = |k: usize| -> *mut V3 { verts.add(*(face.add(4 + 2 * k) as *const u16) as usize) };
        let mut normal = V3::default();
        vfx_cb_vector3_perp(&mut normal, fv(0), fv(1), fv(2));
        vfx_cb_v_normalize(&mut normal);
        if !vfx_cb_gr_check_normal_facing(&normal, fv(0)) {
            i += 1;
            continue;
        }
        let min_light = cvtt(w(vfx_cb_mat_curve44(mat, t)) * 255.0) as u8;
        for k in 0..3 {
            let n = vn[k];
            let dw = n as *mut u32;
            if *dw & 1 != 0 {
                continue;
            }
            *dw |= 1;
            if (d.vis() & 0x10) == 0 && min_light < 0xfe {
                let mut sum = V3::default();
                vfx_cb_v_zero(&mut sum);
                let cnt = (*dw >> 28) as i32;
                let faces = *(n.add(4) as *const u32);
                let mut j = 0;
                while j < cnt {
                    let fi = *idx::<u16>(faces, j, 2) as i32;
                    sum = sum.add(face_normal(idx(d.faces, fi, 0x1c)));
                    j += 1;
                }
                sum = sum.mul((1.0 / cnt as f64) as f32);
                vfx_cb_v_normalize_safe(&mut sum);
                vn_pack_normal(n, &sum);
                let vtx = ((*dw >> 1) & 0x7ff) as usize;
                vfx_cb_lights_shade_vertices(n.add(8), n.add(9), n.add(10), verts.add(vtx), &sum, true, false, 0xbf80_0000u32 as i32);
                for c in 8..11 {
                    if *n.add(c) < min_light {
                        *n.add(c) = min_light;
                    }
                }
            } else {
                *n.add(8) = 0xff;
                *n.add(9) = 0xff;
                *n.add(10) = 0xff;
            }
        }
        let bias = (fm as f64 * 61.0) as f32;
        let z = |k: usize| -> f32 { bias + *(gv[k].add(8) as *const f32) };
        let (z0, z1, z2) = (z(0), z(1), z(2));
        let fmax = |a: f32, b: f32| -> f32 { if a > b { a } else { b } };
        (*sort).key = fmax(fmax(z0, z1), fmax(z1, z2));
        *(core::ptr::addr_of_mut!((*sort).value) as *mut u16) = i as u16;
        sort = sort.add(1);
        vfx_mesh_sort_count += 1;
        i += 1;
    }

    if !level {
        vfx_cb_sort_by_float_key(buf, vfx_mesh_sort_count);
    }
    let mut n = vfx_mesh_sort_count;
    vfx_cb_gr_set_color(255, 255, 255, 255);
    sort = buf;
    while n != 0 {
        let fi = *(core::ptr::addr_of!((*sort).value) as *const u16) as i32;
        let face: *mut u8 = idx(d.faces, fi, 0x1c);
        let fm = face_material(face);
        if fm < 0 || fm >= d.num_materials as i32 {
            sort = sort.add(1);
            n -= 1;
            continue;
        }
        let mat = nd_material(desc, fm);
        let g = |k: usize| -> *mut u8 { (*pool.add(*(face.add(4 + 2 * k) as *const u16) as usize)).as_mut_ptr() };
        let (g0, g1, g2) = (g(0), g(1), g(2));
        let vn: [*mut u8; 3] = [
            idx(d.vnormals, *(face.add(0x16) as *const u16) as i32, 0xc),
            idx(d.vnormals, *(face.add(0x18) as *const u16) as i32, 0xc),
            idx(d.vnormals, *(face.add(0x1a) as *const u16) as i32, 0xc),
        ];
        vfx_cb_gr_poly_begin(level, (*sort).key, 0, false, 0.0);
        vfx_cb_gr_poly_vertex(g0);
        vfx_cb_gr_poly_vertex(g1);
        vfx_cb_gr_poly_vertex(g2);
        let mut eu = [0f32; 3];
        let mut ev = [0f32; 3];
        if (*mat).bitmap > 0 {
            for k in 0..3 {
                let nrm = vn_unpack_normal(vn[k]);
                let vtx = ((*(vn[k] as *const u32) >> 1) & 0x7ff) as usize;
                vfx_cb_gr_env_map_uv(&mut eu[k], &mut ev[k], verts.add(vtx), &nrm);
            }
        }
        if (*mat).bitmap > 0 {
            if w(eu[1]) - w(eu[0]) > 0.5 {
                eu[1] -= 1.0;
            }
            if w(eu[1]) - w(eu[0]) < -0.5 {
                eu[1] += 1.0;
            }
            if w(eu[2]) - w(eu[0]) > 0.5 {
                eu[2] -= 1.0;
            }
            if w(eu[2]) - w(eu[0]) < -0.5 {
                eu[2] += 1.0;
            }
        }
        let a = vfx_cb_mat_curve48(mat, t) * (*m).alpha;
        let mode = vfx_cb_mode(if (*mat).flags & 0x40 != 0 { 4 } else { 5 });
        vfx_cb_gr_poly_set_texture(mode, vfx_cb_layer_frame_bitmap(&mut (*mat).layers[0], t), 255, 255, 255, 255, 0);
        let uv = (core::ptr::addr_of_mut!(vfx_mesh_face_uvs) as *mut [i16; 6]).add(fi as usize);
        let us = V3::new(fixed12((*uv)[0]), fixed12((*uv)[1]), fixed12((*uv)[2]));
        let vs = V3::new(fixed12((*uv)[3]), fixed12((*uv)[4]), fixed12((*uv)[5]));
        vfx_cb_gr_poly_uv(us.x, vs.x);
        vfx_cb_gr_poly_uv(us.y, vs.y);
        vfx_cb_gr_poly_uv(us.z, vs.z);
        for k in 0..3 {
            vfx_cb_gr_poly_rgb(*vn[k].add(8), *vn[k].add(9), *vn[k].add(10));
        }
        let ia = cvtt(w(a)) as u8;
        if level {
            vfx_cb_gr_poly_alpha(ia);
            vfx_cb_gr_poly_alpha(ia);
            vfx_cb_gr_poly_alpha(ia);
        } else {
            vfx_cb_gr_poly_alpha(vfx_cb_gr_get_fog_value(ia as i32, *(g0.add(8) as *const f32)) as u8);
            vfx_cb_gr_poly_alpha(vfx_cb_gr_get_fog_value(ia as i32, *(g1.add(8) as *const f32)) as u8);
            vfx_cb_gr_poly_alpha(vfx_cb_gr_get_fog_value(ia as i32, *(g2.add(8) as *const f32)) as u8);
        }
        if curve34_mode(mat) == 1 {
            let c = vfx_cb_mat_curve34(mat, t - d.start_time);
            let bm = vfx_cb_layer_frame_bitmap(&mut (*mat).layers[1], t);
            if vfx_cb_bm_has_alpha(bm) {
                vfx_cb_gr_poly_set_texture(vfx_cb_mode(5), bm, 255, 255, 255,
                    vfx_cb_gr_get_point_fog_value(cvtt(w(c) * w(a)), &center) as u8, 0);
            } else {
                let md = vfx_cb_mode(if (*mat).flags & 0x40 != 0 { 4 } else { 6 });
                vfx_cb_gr_poly_set_texture(md, bm, 255, 255, 255, round_to_int((w(c) * w(a)) as f32) as u8, 0);
            }
            vfx_cb_gr_poly_uv(us.x, vs.x);
            vfx_cb_gr_poly_uv(us.y, vs.y);
            vfx_cb_gr_poly_uv(us.z, vs.z);
            for k in 0..3 {
                let s = |x: u8| -> u8 { cvtt(x as f64 * w(c)) as u8 };
                vfx_cb_gr_poly_rgb(s(*vn[k].add(8)), s(*vn[k].add(9)), s(*vn[k].add(10)));
            }
        }
        if (*mat).bitmap > 0 {
            let env_alpha = (*mat).unk0b as i32;
            vfx_cb_gr_poly_set_texture(MODE_ENV, (*mat).bitmap, 255, 255, 255,
                vfx_cb_gr_get_point_fog_value(round_to_int((env_alpha as f64 * w(a)) as f32), &center) as u8, 0);
            vfx_cb_gr_poly_uv(eu[0], ev[0]);
            vfx_cb_gr_poly_uv(eu[1], ev[1]);
            vfx_cb_gr_poly_uv(eu[2], ev[2]);
        }
        vfx_cb_gr_poly_end();
        sort = sort.add(1);
        n -= 1;
    }
    vfx_cb_lights_pop_selection();
    vfx_cb_gr_stop_instance();
}

} // mod game

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        assert_eq!(core::mem::size_of::<Recb0>(), 0xb0);
        assert_eq!(core::mem::size_of::<EmDesc>(), 0xe8);
        assert_eq!(core::mem::size_of::<NodeDesc>(), 0xa8);
    }

    #[test]
    fn emitter_bitfields() {
        let mut d: EmDesc = unsafe { core::mem::zeroed() };
        d.w1c = (-3i32 << 16) | 0xfffe; // start_frame -3, num_particles -2 (signed 16-bit fields)
        assert_eq!(d.start_frame(), -3);
        assert_eq!(d.num_particles(), -2);
        d.vis_flags = 0x3 | (5 << 2) | (1 << 24);
        assert_eq!(d.shape(), -1);
        assert_eq!(d.material(), 5);
        assert!(d.bit(24) && !d.bit(16));
        d.w38 = 40 << 16;
        assert_eq!(d.end_frame(), 40);
    }
}
