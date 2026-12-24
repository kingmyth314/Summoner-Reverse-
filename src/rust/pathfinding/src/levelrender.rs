//! Round 11 of the parallel Rust port (2026-12-19): the level drawing, game/levelrender.cpp (Sum.exe 0x48db30-0x492af0).
//! Notes: src/rust/notes/levelrender.md. Glue: src/decomp/modern/rust_levelrender.cpp; header:
//! src/decomp/include/engine/rust/levelrender_rust.h.
//!
//! As the 64-bit experimental build compiles the unit (clang x64, `-ffp-eval-method=double`): an expression of more than
//! one float operation is evaluated in double and rounded to float at the store, the argument, the cast or the return;
//! the inline vector3 operators round each component (one operation each, written in f32).
//!
//! The draw list runs per vertex and per face, so:
//! - the functions of this module call each other directly, and the small functions of other units that the loops need
//!   (gr_check_normal_facing, gr_scale_by_far_clip, vector3::rotate, normalize) are written out here;
//! - the view, the projection, the fog range and the tint are read once per call (nothing the loops call writes them);
//! - the calls of the per-vertex functions are added up in locals and counted once per draw list.
//!
//! All data stays the C++'s: the vertex arrays are globals of levelrender.cpp, which the Vulkan back end fills too
//! (modern/vk_scene_level.cpp). The draw list's two function-local arrays are in the glue, so that check mode's two sides
//! share them. OpenGL is reached only through the shims (`levelrender_cb_*`), which check mode records and replays.

#![allow(clippy::missing_safety_doc)]
#![allow(non_upper_case_globals)]

// ---- The function table (the glue's fn_names, in this order) ----------------------------------------------------------

pub const F_CMD_TIME_MULT: usize = 0;
pub const F_CMD_SPACE_MULT: usize = 1;
pub const F_CMD_SMALL_MESH_THRESHOLD: usize = 2;
pub const F_WAVE_LOBJ: usize = 3;
pub const F_CREATE_VERTEX_BUFFER: usize = 4;
pub const F_FREE_VERTEX_BUFFER: usize = 5;
pub const F_LEVEL_LIGHTS_SETUP: usize = 6;
pub const F_DEPTH: usize = 7;
pub const F_FACE_VERTEX_COLORS: usize = 8;
pub const F_SUM_POINT_LIGHTS: usize = 9;
pub const F_DRAW_LIST_OPENGL: usize = 10;
/// Event: a clipped polygon of more than 8 corners on the path without a lightmap, which reads past
/// `levelrender_fan_tables` (the original has no test there).
pub const E_FAN_RANGE: usize = 11;
pub const C_COUNT: usize = 12;

// ---- The C++ layouts (64-bit; the glue asserts the same numbers) ------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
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
    pub r: V3,
    pub u: V3,
    pub f: V3,
}
/// gr_vertex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub p: V3,
    pub sx: f32,
    pub sy: f32,
    pub sw: f32,
    pub codes: u8,
    pub flags: u8,
    pub has: u8, // gr_vertex::_unk1a
    pub index: u8,
    pub u: f32,
    pub v: f32,
    pub u2: f32,
    pub v2: f32,
    pub rgba: [u8; 4],
}
/// s3d_face.
#[repr(C)]
pub struct Face {
    pub flags: u16,
    pub v: [u16; 3],
    pub normal: V3,
}
/// lobj_face: the lightmap index is the low 24 bits, signed.
#[repr(C)]
pub struct LobjFace {
    pub texture: u16,
    _pad: u16,
    bits: i32,
}
impl LobjFace {
    #[inline(always)]
    pub fn lightmap(&self) -> i32 {
        (self.bits << 8) >> 8
    }
}
/// s3d_render_group.
#[repr(C)]
pub struct Group {
    pub num_faces: i16,
    pub num_vertices: i16,
}
/// s3d_geometry, the fields used here.
#[repr(C)]
pub struct Geometry {
    _name: *const u8,
    _unk04: i32,
    pub num_vertices: i32,
    pub vertices: *const V3,
    pub normals: *const V3,
    pub uvs: *const V2,
    pub vertex_dup: *const i16,
    pub num_faces: i32,
    pub faces: *const Face,
    _unk24: V3,
    pub radius: f32, // _unk30
    _unk34: i32,
    _block: [u64; 4],
    pub groups: *const Group,
    pub num_groups: i32,
}
/// lobj, the fields used here.
#[repr(C)]
pub struct Lobj {
    _name: *const u8,
    pub mesh: *const Geometry,
    pub flags: u32,
    pub faces: *const LobjFace,
    pub lightmap_boxes: *const [f32; 6],
    pub pos: V3,
    pub orient: Mat,
    _bbox: [V3; 3],
    pub vertex_rgb: *const u8,
    _layers: [i8; 4],
}
/// s3d_textured_record.
#[repr(C)]
pub struct Textured {
    _lobj: i32,
    pub scale_x: f32,
    pub scale_z: f32,
    pub amplitude: f32,
    pub period: f32,
    _bm: i32,
    _num_weights: u32,
    pub weights: *const f32,
}
/// s3d_light.
#[repr(C)]
pub struct LevelLight {
    pub kind: i32,
    pub orient: [f32; 4],
    pub pos: V3,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub intensity: f32,
    pub angle_a: f32,
    pub angle_b: f32,
    pub range_a: f32,
    pub range_b: f32,
    pub flags: i32,
    _unk44: f32,
    pub texture: i32,
}
/// gr_light, the fields levelrender_sum_point_lights reads.
#[repr(C)]
pub struct Light {
    _a: [u8; 0x20],
    pub pos: V3,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub intensity: f32,
    _b: [u8; 0x0c],
    pub has_range: u8,
    _c: [u8; 3],
    pub range_near: f32,
    pub range_far: f32,
    _d: [u8; 0x44],
}
/// gr__Screen, the fields used here.
#[repr(C)]
pub struct Screen {
    _a: [u8; 0x0c],
    pub mode: i32,
    _b: [u8; 0x1c],
    pub offset_x: i32,
    pub offset_y: i32,
    _c: [u8; 0x48],
    pub fog_alpha_near: f32,
    pub fog_alpha_far: f32,
    pub fog_alpha_inv_range: f32,
    pub fog_vertex_near: f32,
    pub fog_vertex_far: f32,
    pub tint_enabled: u8,
    _d: [u8; 3],
    pub tint_r: f32,
    pub tint_g: f32,
    pub tint_b: f32,
    _e: [u8; 8],
}
/// s3d_level, the fields used here.
#[repr(C)]
pub struct Level {
    _a: [u8; 64],
    pub lobjs: *const Lobj,
    _b: [u8; 48],
    pub num_lights: i32,
    _c: i32,
    pub lights: *const LevelLight,
    _d: [u8; 76],
    pub num_textures: i32,
    pub face_bitmaps: *const i32,
    pub texture_bms: *const i32,
    _e: [u8; 124],
    pub ambient: V3,
}

macro_rules! layout {
    ($t:ty, $size:expr $(, $f:ident = $off:expr)*) => {
        const _: () = assert!(core::mem::size_of::<$t>() == $size $(&& core::mem::offset_of!($t, $f) == $off)*);
    };
}
layout!(Vertex, 0x30, sx = 0x0c, sw = 0x14, codes = 0x18, index = 0x1b, u = 0x1c, u2 = 0x24, rgba = 0x2c);
layout!(Face, 0x14, v = 2, normal = 8);
layout!(LobjFace, 8, bits = 4);
layout!(Group, 4, num_vertices = 2);
layout!(Geometry, 136, num_vertices = 12, vertices = 16, normals = 24, uvs = 32, vertex_dup = 40, num_faces = 48,
        faces = 56, radius = 76, groups = 120, num_groups = 128);
layout!(Lobj, 144, mesh = 8, flags = 16, faces = 24, lightmap_boxes = 32, pos = 40, orient = 52, vertex_rgb = 128);
layout!(Textured, 40, scale_x = 4, amplitude = 12, period = 16, weights = 32);
layout!(LevelLight, 76, pos = 20, r = 32, intensity = 44, range_a = 56, flags = 64, texture = 72);
layout!(Light, 0x98, pos = 0x20, r = 0x2c, intensity = 0x38, has_range = 0x48, range_near = 0x4c, range_far = 0x50);
layout!(Screen, 0xa8, mode = 0x0c, offset_x = 0x2c, fog_alpha_near = 0x7c, fog_vertex_far = 0x8c, tint_enabled = 0x90,
        tint_b = 0x9c);
layout!(Level, 368, lobjs = 64, num_lights = 120, lights = 128, num_textures = 212, face_bitmaps = 216, texture_bms = 224,
        ambient = 356);

// ---- The arithmetic (no C++ global) ---------------------------------------------------------------------------------------

#[cfg_attr(test, allow(dead_code))]
mod maths {
    use super::*;
    use crate::glue::{cvtt, sqrt_f64};

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    #[inline(always)]
    pub fn v3(x: f32, y: f32, z: f32) -> V3 {
        V3 { x, y, z }
    }
    // The vector3 operators: one operation a component, rounded (f32 arithmetic is the same).
    #[inline(always)]
    pub fn add(a: V3, b: V3) -> V3 {
        v3(a.x + b.x, a.y + b.y, a.z + b.z)
    }
    #[inline(always)]
    pub fn sub(a: V3, b: V3) -> V3 {
        v3(a.x - b.x, a.y - b.y, a.z - b.z)
    }
    #[inline(always)]
    pub fn scale(a: V3, s: f32) -> V3 {
        v3(a.x * s, a.y * s, a.z * s)
    }
    #[inline(always)]
    pub fn dot(a: V3, b: V3) -> f32 {
        (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
    }
    #[inline(always)]
    pub fn cross(a: V3, b: V3) -> V3 {
        v3(
            (w(a.y) * w(b.z) - w(a.z) * w(b.y)) as f32,
            (w(a.z) * w(b.x) - w(a.x) * w(b.z)) as f32,
            (w(a.x) * w(b.y) - w(a.y) * w(b.x)) as f32,
        )
    }
    /// vector3::rotate: the dot product with each row.
    #[inline(always)]
    pub fn rotated(v: V3, m: &Mat) -> V3 {
        v3(dot(v, m.r), dot(v, m.u), dot(v, m.f))
    }
    /// vector3::unrotated: the last two products are added first (D15200).
    #[inline(always)]
    pub fn unrotated(v: V3, m: &Mat) -> V3 {
        v3(
            (w(v.x) * w(m.r.x) + (w(v.y) * w(m.u.x) + w(v.z) * w(m.f.x))) as f32,
            (w(v.x) * w(m.r.y) + (w(v.y) * w(m.u.y) + w(v.z) * w(m.f.y))) as f32,
            (w(v.x) * w(m.r.z) + (w(v.y) * w(m.u.z) + w(v.z) * w(m.f.z))) as f32,
        )
    }
    /// vector3::normalize (no zero check).
    #[inline(always)]
    pub fn normalized(v: V3) -> V3 {
        let k = 1.0f32 / (sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32);
        scale(v, k)
    }
    /// `(ubyte)(int)x`.
    #[inline(always)]
    pub fn byte(x: f64) -> u8 {
        cvtt(x) as u8
    }
    /// A byte of the object's colour brightened by a light: `rgb - (int)(c * -255.0f)`, capped at 255 from above only.
    #[inline(always)]
    pub fn brightened(rgb: u8, c: f32) -> u8 {
        let k = (rgb as i32).wrapping_sub(cvtt(w(c) * -255.0));
        (if k > 255 { 255 } else { k }) as u8
    }
    /// The grey of a tinted vertex: the sum of its three bytes, at most 255.
    #[inline(always)]
    pub fn grey(rgb: [u8; 3]) -> f32 {
        let s = (rgb[0] as i32 + rgb[1] as i32 + rgb[2] as i32) as f32;
        if s > 255.0 {
            255.0
        } else {
            s
        }
    }
    /// The fog of one draw list: LEVELRENDER_FOG_ALPHA.
    #[derive(Clone, Copy)]
    pub struct Fog {
        pub near: f32,
        pub far: f32,
        pub inv_range: f32,
        pub alpha: i32,
    }
    impl Fog {
        #[inline(always)]
        pub fn alpha(&self, z: f32) -> u8 {
            if z > self.near {
                let k = ((w(self.far) - w(z)) * w(self.inv_range)) as f32;
                let k = if 0.0 > k { 0.0 } else { k }; // float_max(0.0f, k)
                byte(self.alpha as f64 * w(k))
            } else {
                self.alpha as u8
            }
        }
    }
    /// LEVELRENDER_CODE_POINT.
    #[inline(always)]
    pub fn code_point(p: V3, far_enabled: bool, far_z: f32) -> u8 {
        let mut c = 0;
        if p.x > p.z {
            c = 4;
        }
        if p.y > p.z {
            c |= 0x10;
        }
        if -p.z > p.x {
            c |= 2;
        }
        if -p.z > p.y {
            c |= 8;
        }
        if p.z <= 0.0 {
            c |= 0x20;
        }
        if far_enabled && p.z > far_z {
            c |= 1;
        }
        c
    }
    /// The view, the projection and the depth state, read once per draw list.
    #[derive(Clone, Copy)]
    pub struct View {
        pub pos: V3,
        pub matrix: Mat,
        pub xmul: f32,
        pub ymul: f32,
        pub offset_x: i32,
        pub offset_y: i32,
        pub far_enabled: bool,
        pub far_z: f32,
        /// gr_scale_by_far_clip(0.1f)
        pub push: f32,
        pub depth_scale: f32,
        pub zmult: f32,
        pub zmax: f32,
    }
    impl View {
        #[inline(always)]
        pub fn to_view(&self, p: V3) -> V3 {
            rotated(sub(p, self.pos), &self.matrix)
        }
        #[inline(always)]
        pub fn code(&self, p: V3) -> u8 {
            code_point(p, self.far_enabled, self.far_z)
        }
        /// LEVELRENDER_PROJECT_XY; k = 1 / z.
        #[inline(always)]
        pub fn screen_x(&self, x: f32, k: f32) -> f32 {
            ((w(k) * w(x) + 1.0) * w(self.xmul) + self.offset_x as f64) as f32
        }
        #[inline(always)]
        pub fn screen_y(&self, y: f32, k: f32) -> f32 {
            ((1.0 - w(k) * w(y)) * w(self.ymul) + self.offset_y as f64) as f32
        }
        /// LEVELRENDER_FAR_FADE: 1 / z pushed back by a tenth of the far clip.
        #[inline(always)]
        pub fn far_fade(&self, z: f32) -> f32 {
            (1.0 / (w(z) - w(self.push))) as f32
        }
        /// levelrender_depth.
        #[inline(always)]
        pub fn depth(&self, k: f32) -> f32 {
            let z = (w(self.depth_scale) * w(k) * w(self.zmult)) as f32;
            if self.zmax < z {
                self.zmax
            } else {
                z
            }
        }
        /// gr_check_normal_facing.
        #[inline(always)]
        pub fn facing(&self, normal: V3, p: V3) -> bool {
            dot(sub(self.pos, p), normal) > 0.0
        }
    }
}

// ---- The unit --------------------------------------------------------------------------------------------------------------

#[cfg(not(test))]
mod code {
    use super::maths::*;
    use super::*;
    use crate::glue::sqrt_f64;
    use core::ffi::{c_char, c_int, c_void};
    use core::ptr::{addr_of, addr_of_mut, copy_nonoverlapping, null, null_mut};

    rs_counters!(rs_levelrender_counters, LevelrenderCounters, C_COUNT);

    /// The counter of a function called per vertex, from outside the module: 1 once it has been called.
    #[inline(always)]
    unsafe fn seen(i: usize) {
        let p = (addr_of_mut!(rs_levelrender_counters) as *mut u64).add(i);
        if *p == 0 {
            *p = 1;
        }
    }
    #[inline(always)]
    unsafe fn count_n(i: usize, n: u64) {
        *(addr_of_mut!(rs_levelrender_counters) as *mut u64).add(i) += n;
    }

    const MAX_WAVE_NORMALS: usize = 12000;
    const GL_BATCH_LIMIT: i32 = 4000;
    // levelrender_cb_set_mode's argument (the glue's table of gr_mode_*)
    const MODE_LIGHTMAP: c_int = 0;
    const MODE_ALPHA_ADD: c_int = 1;
    const MODE_MESH_ALPHA: c_int = 2;
    const MODE_FLAT_ALPHA: c_int = 3;
    const GR_DIRECT3D: i32 = 0x66;

    extern "C" {
        // levelrender.cpp's globals
        static level_light_scale: f32;
        static levelrender_fan_tables: [*const c_int; 9];
        static mut Small_mesh_threshold: f32;
        static mut Time_mult: f32;
        static mut Space_mult: f32;
        static mut levelrender_wave_vertex_face_count: [f32; 1];
        static mut levelrender_face_verts: [Vertex; 3];
        static mut levelrender_face_vert_list: [*mut Vertex; 10];
        static mut levelrender_d3d_vertex_buffer: *mut c_void;
        static mut levelrender_wave_vertex_normals: [V3; 1];
        static mut levelrender_wave_vertices: [V3; 1];
        static mut levelrender_view_verts: [V3; 1];
        static mut levelrender_gl_vert_lit: [u8; 1];
        static mut levelrender_gl_vert_point_light: [u8; 1];
        static mut levelrender_gl_texcoords0: [[f32; 4]; 1];
        static mut levelrender_gl_texcoords1: [[f32; 4]; 1];
        static mut levelrender_gl_color_array: [[u8; 4]; 1];
        static mut levelrender_gl_vertex_array: [V3; 1];
        static mut levelrender_gl_indices: [u16; 1];
        // the glue's: the draw list's function-local arrays
        static mut levelrender_gl_proj_verts: [V3; 1];
        static mut levelrender_gl_vert_colors: [V3; 1];
        // the other units'
        static gr_screen: Screen;
        static level_s3d: Level;
        static gr_view_pos: V3;
        static gr_view_matrix: Mat;
        static gr_matrix_scale: V3;
        static gr_projection_xmul: f32;
        static gr_projection_ymul: f32;
        static gr_far_clip_enabled: u8;
        static gr_far_clip_z: f32;
        static gr_depth_scale: f32;
        static Gr_3d_zmult: f32;
        static Gr_3d_zmax: f32;
        static command_argument_float: f32;
        static calling_a_command_function: c_int;
        static doing_help_for_comand: c_int;
        static checking_status_for_command: c_int;
        static mut string_buffer: [c_char; 1];

        fn levelrender_cb_process_float_argument();
        fn levelrender_cb_print(s: *const c_char);
        fn levelrender_cb_d3d_uses_vertex_buffer() -> bool;
        fn levelrender_cb_create_vertex_buffer(desc: *const u32);
        fn levelrender_cb_release_vertex_buffer();
        #[cfg_attr(feature = "retired_levelrender", link_name = "rs_lights_reset_all")] fn levelrender_cb_light_reset_all();
        #[cfg_attr(feature = "retired_levelrender", link_name = "rs_lights_set_ambient")] fn levelrender_cb_light_set_ambient(r: f32, g: f32, b: f32);
        #[allow(clippy::too_many_arguments)]
        fn levelrender_cb_light_create_spot(
            pos: *const V3, dir: *const V3, angle_a: f32, angle_b: f32, inner: f32, outer: f32, intensity: f32, r: f32,
            g: f32, b: f32, bm: c_int, orient: *const [f32; 4],
        );
        fn levelrender_cb_light_create_point(pos: *const V3, inner: f32, outer: f32, intensity: f32, r: f32, g: f32, b: f32);
        #[cfg_attr(feature = "retired_levelrender", link_name = "rs_vq_q_to_matrix_b")] fn levelrender_cb_to_matrix_b(q: *const [f32; 4], out: *mut Mat);
        #[cfg_attr(feature = "retired_levelrender", link_name = "rs_goals_doors_lobj_find_textured_record")] fn levelrender_cb_find_textured_record(index: c_int) -> *const Textured;
        fn levelrender_cb_wave_elapsed() -> c_int;
        fn levelrender_cb_perlin_noise3(v: *const V3) -> f32;
        #[cfg_attr(feature = "retired_levelrender", link_name = "rs_vfx_lines_clip_and_project")] fn levelrender_cb_clip_and_project(n: c_int, verts: *mut *mut Vertex) -> c_int;
        fn levelrender_cb_gl_setup();
        fn levelrender_cb_gl_setup_stage1();
        fn levelrender_cb_gl_stage(stage: c_int);
        fn levelrender_cb_set_mode(which: c_int);
        fn levelrender_cb_tcache_set(bm: c_int, u_scale: *mut f32, v_scale: *mut f32, stage: c_int);
        fn levelrender_cb_draw_arrays(start: c_int, count: c_int);
        fn levelrender_cb_draw_elements(count: c_int);
    }
    use crate::glue::cfmt::sprintf;

    macro_rules! cs {
        ($s:expr) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }

    // ---- The console commands ------------------------------------------------------------------------------------------

    unsafe fn float_command(var: *mut f32, name: *const c_char, label: *const c_char) {
        let buf = addr_of_mut!(string_buffer) as *mut c_char;
        if calling_a_command_function != 0 {
            levelrender_cb_process_float_argument(); console_stop!();
            *var = command_argument_float;
        }
        if doing_help_for_comand != 0 {
            sprintf!(buf, cs!("Usage: %s [float]\nSets %s to the specified value.\n"), name, label);
            levelrender_cb_print(buf);
        }
        if checking_status_for_command != 0 {
            sprintf!(buf, cs!("%s is %f\n"), name, *var as f64);
            levelrender_cb_print(buf);
        }
    }
    /// 0x48dc50
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_cmd_time_mult() {
        count(F_CMD_TIME_MULT);
        float_command(addr_of_mut!(Time_mult), cs!("time_mult"), cs!("Time_mult"));
    }
    /// 0x48dd10
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_cmd_space_mult() {
        count(F_CMD_SPACE_MULT);
        float_command(addr_of_mut!(Space_mult), cs!("space_mult"), cs!("Space_mult"));
    }
    /// 0x48ddd0
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_cmd_small_mesh_threshold() {
        count(F_CMD_SMALL_MESH_THRESHOLD);
        float_command(addr_of_mut!(Small_mesh_threshold), cs!("small_mesh_threshold"), cs!("Small_mesh_threshold"));
    }

    // ---- The waving level objects ----------------------------------------------------------------------------------------

    /// 0x48de60 levelrender_wave_lobj. The second half adds each face's corner normals to accumulators that are never
    /// cleared and never read (as the original); it reads the global vertex array, not `out`.
    unsafe fn wave(l: *const Lobj, out: *mut V3) {
        count(F_WAVE_LOBJ);
        let index = (l as isize - level_s3d.lobjs as isize) / core::mem::size_of::<Lobj>() as isize;
        let rec = &*levelrender_cb_find_textured_record(index as c_int);
        let t = (w(levelrender_cb_wave_elapsed() as f32) * w(0.001f32) / w(rec.period)) as f32;
        let mesh = &*(*l).mesh;
        for i in 0..mesh.num_vertices.max(0) as usize {
            let src = *mesh.vertices.add(i);
            let mut p = add(rotated(src, &(*l).orient), (*l).pos);
            p.x /= rec.scale_x;
            p.z /= rec.scale_z;
            let at = add(scale(p, Space_mult), v3(0.0, 0.0, Time_mult * t));
            let n = levelrender_cb_perlin_noise3(&at);
            let y = (w(src.y) + w(n) * w(*rec.weights.add(i)) * w(rec.amplitude)) as f32;
            *out.add(i) = v3(src.x, y, src.z);
        }
        let verts = addr_of!(levelrender_wave_vertices) as *const V3;
        let normals = addr_of_mut!(levelrender_wave_vertex_normals) as *mut V3;
        let counts = addr_of_mut!(levelrender_wave_vertex_face_count) as *mut f32;
        for i in 0..mesh.num_faces.max(0) as usize {
            let [ia, ib, ic] = (*mesh.faces.add(i)).v;
            let (a, b, c) = (*verts.add(ia as usize), *verts.add(ib as usize), *verts.add(ic as usize));
            let n0 = normalized(cross(sub(b, a), sub(c, a)));
            let n1 = normalized(cross(sub(c, b), sub(a, b)));
            let n2 = normalized(cross(sub(a, c), sub(b, c)));
            for (k, n) in [(ia, n0), (ib, n1), (ic, n2)] {
                let k = k as usize;
                *normals.add(k) = add(*normals.add(k), n);
                *counts.add(k) += 1.0;
            }
        }
        for i in 0..MAX_WAVE_NORMALS {
            if *counts.add(i) != 0.0 {
                *normals.add(i) = normalized(*normals.add(i));
            }
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_wave_lobj(l: *const Lobj, out: *mut V3) {
        wave(l, out)
    }

    // ---- The Direct3D vertex buffer (the back end itself stays in C++) -----------------------------------------------------

    /// 0x48e470
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_create_vertex_buffer() {
        count(F_CREATE_VERTEX_BUFFER);
        if gr_screen.mode == GR_DIRECT3D && levelrender_d3d_vertex_buffer.is_null() {
            // D3DVERTEXBUFFERDESC: size, caps, FVF, vertices
            let caps = if levelrender_cb_d3d_uses_vertex_buffer() { 0x10801 } else { 0x10800 };
            let desc = [0x10u32, caps, 0x2c4, 0x2140];
            levelrender_cb_create_vertex_buffer(desc.as_ptr());
        }
    }
    /// 0x48e4f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_free_d3d_vertex_buffer() {
        count(F_FREE_VERTEX_BUFFER);
        if gr_screen.mode == GR_DIRECT3D && !levelrender_d3d_vertex_buffer.is_null() {
            levelrender_cb_release_vertex_buffer();
            levelrender_d3d_vertex_buffer = null_mut();
        }
    }

    // ---- The level lights ----------------------------------------------------------------------------------------------------

    /// 0x48e520
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_level_lights_setup() {
        count(F_LEVEL_LIGHTS_SETUP);
        levelrender_cb_light_reset_all();
        let a = level_s3d.ambient;
        levelrender_cb_light_set_ambient(a.x * level_light_scale, a.y * level_light_scale, level_light_scale * a.z);
        let n = level_s3d.num_lights;
        for i in 0..n.max(0) as usize {
            let lt = &*level_s3d.lights.add(i);
            let (inner, outer) = if lt.flags & 2 != 0 { (lt.range_a, lt.range_b) } else { (20000.0, 20000.0) };
            match lt.kind {
                1 | 4 => {
                    let zero = v3(0.0, 0.0, 0.0);
                    let mut m = Mat { r: zero, u: zero, f: zero };
                    levelrender_cb_to_matrix_b(&lt.orient, &mut m);
                    let dir = unrotated(v3(0.0, -1.0, 0.0), &m);
                    let bm = if lt.texture != -1 {
                        if lt.texture < 0 || lt.texture >= level_s3d.num_textures {
                            continue;
                        }
                        *level_s3d.texture_bms.add(lt.texture as usize)
                    } else {
                        -1
                    };
                    levelrender_cb_light_create_spot(
                        &lt.pos, &dir, lt.angle_a, lt.angle_b, inner, outer, level_light_scale * lt.intensity, lt.r, lt.g,
                        lt.b, bm, &lt.orient,
                    );
                }
                0 => levelrender_cb_light_create_point(
                    &lt.pos, inner, outer, level_light_scale * lt.intensity, lt.r, lt.g, lt.b,
                ),
                _ => {}
            }
        }
    }

    // ---- The face helpers ------------------------------------------------------------------------------------------------------

    /// levelrender_depth (an inline function of the unit), for the difftest: the draw list uses View::depth.
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_depth(k: f32) -> f32 {
        seen(F_DEPTH);
        view().depth(k)
    }

    #[inline(always)]
    unsafe fn rgb_at(rgb: *const u8, v: usize) -> [u8; 3] {
        let p = rgb.add(v * 3);
        [*p, *p.add(1), *p.add(2)]
    }
    /// 0x48f8c0 levelrender_face_vertex_colors: a face's three corners into levelrender_face_verts, clipped and
    /// projected; returns the number of corners (the list is levelrender_face_vert_list).
    #[inline(always)]
    unsafe fn face_vertices(
        l: *const Lobj, face: *const Face, lightmap_uv: *const f32, codes: *const u8, verts: *const V3, colors: *const V3,
        lit: bool,
    ) -> c_int {
        let list = addr_of_mut!(levelrender_face_vert_list) as *mut *mut Vertex;
        let corners = addr_of_mut!(levelrender_face_verts) as *mut Vertex;
        let uvs = (*(*l).mesh).uvs;
        let tint = gr_screen.tint_enabled != 0;
        for i in 0..3usize {
            let gv = corners.add(i);
            let v = (*face).v[i] as usize;
            *list.add(i) = gv;
            (*gv).p = *verts.add(v);
            (*gv).u = (*uvs.add(v)).x;
            (*gv).v = (*uvs.add(v)).y;
            if !lightmap_uv.is_null() {
                (*gv).u2 = *lightmap_uv.add(i);
                (*gv).v2 = *lightmap_uv.add(i + 3);
            }
            let c = if tint {
                let s = w(grey(rgb_at((*l).vertex_rgb, v)));
                [byte(w(gr_screen.tint_r) * s), byte(w(gr_screen.tint_g) * s), byte(w(gr_screen.tint_b) * s)]
            } else if lit {
                let c = *colors.add(v);
                if !lightmap_uv.is_null() {
                    [byte(w(c.x) * 255.0), byte(w(c.y) * 255.0), byte(w(c.z) * 255.0)]
                } else {
                    let rgb = rgb_at((*l).vertex_rgb, v);
                    [brightened(rgb[0], c.x), brightened(rgb[1], c.y), brightened(rgb[2], c.z)]
                }
            } else {
                rgb_at((*l).vertex_rgb, v)
            };
            (*gv).rgba = [c[0], c[1], c[2], 255];
            (*gv).has = 0x0f;
            (*gv).flags = 0;
            (*gv).index = i as u8;
            (*gv).codes = *codes.add(v);
        }
        levelrender_cb_clip_and_project(3, list)
    }
    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn rs_levelrender_face_vertex_colors(
        l: *const Lobj, face: *const Face, lightmap_uv: *const f32, codes: *const u8, verts: *const V3, num_out: *mut c_int,
        colors: *const V3, lit: c_int,
    ) -> *mut *mut Vertex {
        seen(F_FACE_VERTEX_COLORS);
        *num_out = face_vertices(l, face, lightmap_uv, codes, verts, colors, lit != 0);
        addr_of_mut!(levelrender_face_vert_list) as *mut *mut Vertex
    }

    /// 0x48fbb0 levelrender_sum_point_lights.
    #[inline]
    unsafe fn sum_point_lights(
        out: *mut V3, pos: *const V3, normal: *const V3, count: c_int, lights: *const *const Light,
    ) -> c_int {
        let mut n = 0;
        let mut sum = v3(0.0, 0.0, 0.0);
        let (pos, normal) = (*pos, *normal);
        for i in 0..count.max(0) as usize {
            let lt = &**lights.add(i);
            let d = sub(lt.pos, pos);
            let dist = sqrt_f64(w(d.y) * w(d.y) + (w(d.x) * w(d.x) + w(d.z) * w(d.z))) as f32;
            let ranged = lt.has_range != 0;
            if ranged && dist > lt.range_far {
                continue;
            }
            let mut f = 1.0f32;
            if !(dist < 1.0) {
                f = ((w(d.x) * w(normal.x) + w(d.y) * w(normal.y) + w(d.z) * w(normal.z)) / w(dist)) as f32;
                if f <= 0.0 {
                    continue;
                }
            }
            if ranged && dist > lt.range_near {
                f = (w(f) * ((w(lt.range_far) - w(dist)) / (w(lt.range_far) - w(lt.range_near)))) as f32;
            }
            f = (w(f) * w(lt.intensity) * 0.75) as f32;
            // min(1.0f, f * c), a macro: the product is compared and added unrounded
            let capped = |c: f32| {
                let x = w(f) * w(c);
                if 1.0 < x {
                    1.0
                } else {
                    x
                }
            };
            sum.x = (w(sum.x) + capped(lt.r)) as f32;
            sum.y = (w(sum.y) + capped(lt.g)) as f32;
            sum.z = (w(sum.z) + capped(lt.b)) as f32;
            n += 1;
        }
        let cap = |x: f32| if x < 1.0 { x } else { 1.0 };
        *out = v3(cap(sum.x), cap(sum.y), cap(sum.z));
        n
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_sum_point_lights(
        out: *mut V3, pos: *const V3, normal: *const V3, count: c_int, lights: *const *const Light,
    ) -> c_int {
        seen(F_SUM_POINT_LIGHTS);
        sum_point_lights(out, pos, normal, count, lights)
    }

    // ---- The OpenGL draw list ---------------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn view() -> View {
        View {
            pos: gr_view_pos,
            matrix: gr_view_matrix,
            xmul: gr_projection_xmul,
            ymul: gr_projection_ymul,
            offset_x: gr_screen.offset_x,
            offset_y: gr_screen.offset_y,
            far_enabled: gr_far_clip_enabled != 0,
            far_z: gr_far_clip_z,
            push: gr_matrix_scale.z * 0.1f32,
            depth_scale: gr_depth_scale,
            zmult: Gr_3d_zmult,
            zmax: Gr_3d_zmax,
        }
    }

    /// The per-vertex arrays and the client arrays.
    struct Arrays {
        view: *mut V3,
        codes: *mut u8,
        point_light: *mut u8,
        proj: *mut V3,
        colors: *mut V3,
        pos: *mut V3,
        rgba: *mut [u8; 4],
        tc0: *mut [f32; 4],
        tc1: *mut [f32; 4],
    }
    #[inline(always)]
    unsafe fn arrays() -> Arrays {
        Arrays {
            view: addr_of_mut!(levelrender_view_verts) as *mut V3,
            codes: addr_of_mut!(levelrender_gl_vert_lit) as *mut u8,
            point_light: addr_of_mut!(levelrender_gl_vert_point_light) as *mut u8,
            proj: addr_of_mut!(levelrender_gl_proj_verts) as *mut V3,
            colors: addr_of_mut!(levelrender_gl_vert_colors) as *mut V3,
            pos: addr_of_mut!(levelrender_gl_vertex_array) as *mut V3,
            rgba: addr_of_mut!(levelrender_gl_color_array) as *mut [u8; 4],
            tc0: addr_of_mut!(levelrender_gl_texcoords0) as *mut [f32; 4],
            tc1: addr_of_mut!(levelrender_gl_texcoords1) as *mut [f32; 4],
        }
    }

    /// What both paths read from the object.
    struct Object {
        l: *const Lobj,
        mesh: *const Geometry,
        verts: *const V3,
        far_fade: bool,
        num_lights: u32,
        lights: *const *const Light,
        fog: Fog,
        v: View,
    }
    /// The per-vertex calls of one draw list, counted once at its end.
    #[derive(Default)]
    struct Calls {
        lights: u64,
        faces: u64,
        depths: u64,
    }

    /// 0x491500 levelrender_draw_list_opengl (levelrender_draw_list_opengl_gl in the 64-bit build).
    #[no_mangle]
    pub unsafe extern "C" fn rs_levelrender_draw_list_opengl(
        l: *const Lobj, alpha: c_int, num_lights: u32, lights: *const *const Light,
    ) {
        count(F_DRAW_LIST_OPENGL);
        let mesh = (*l).mesh;
        let verts = if (*l).flags & 0x20 != 0 {
            let out = addr_of_mut!(levelrender_wave_vertices) as *mut V3;
            wave(l, out);
            out as *const V3
        } else {
            (*mesh).vertices
        };
        let (near, far) = if (*mesh).radius <= Small_mesh_threshold {
            (gr_screen.fog_alpha_near, gr_screen.fog_alpha_far)
        } else {
            (gr_screen.fog_vertex_near, gr_screen.fog_vertex_far)
        };
        let o = Object {
            l,
            mesh,
            verts,
            far_fade: (*l).flags & 0x200400 != 0,
            num_lights,
            lights,
            fog: Fog { near, far, inv_range: gr_screen.fog_alpha_inv_range, alpha },
            v: view(),
        };
        let mut calls = Calls::default();
        levelrender_cb_gl_setup();
        if gr_screen.tint_enabled == 0 && (*(*l).faces).lightmap() >= 0 && (*l).flags & 0x80000 == 0 {
            lightmapped(&o, &mut calls);
        } else {
            plain(&o, &mut calls);
        }
        count_n(F_SUM_POINT_LIGHTS, calls.lights);
        count_n(F_FACE_VERTEX_COLORS, calls.faces);
        count_n(F_DEPTH, calls.depths);
    }

    /// None: the face is turned away (and not two-sided), or all its corners are outside one side of the view. Else the
    /// corners' clip codes, or-ed (0: nothing to clip).
    #[inline(always)]
    unsafe fn visible(o: &Object, face: &Face, codes: *const u8) -> Option<u8> {
        if face.flags & 0x200 == 0 && !o.v.facing(face.normal, *o.verts.add(face.v[0] as usize)) {
            return None;
        }
        let c0 = *codes.add(face.v[0] as usize);
        let c1 = *codes.add(face.v[1] as usize);
        let c2 = *codes.add(face.v[2] as usize);
        if c0 & c1 & c2 != 0 {
            return None;
        }
        Some(c0 | c1 | c2)
    }

    /// Batches of triangles, drawn when the lightmap changes, when the batch would pass 4000 vertices and after each group;
    /// a second, additive pass when a corner of the batch had a point light.
    unsafe fn lightmapped(o: &Object, calls: &mut Calls) {
        let a = arrays();
        let (l, mesh, v, lit) = (o.l, o.mesh, &o.v, o.num_lights != 0);
        let list = addr_of!(levelrender_face_vert_list) as *const *mut Vertex;
        let (mut u_scale, mut v_scale) = (0.0f32, 0.0f32);
        let (mut vbase, mut face_base) = (0isize, 0isize);
        levelrender_cb_gl_setup_stage1();
        levelrender_cb_set_mode(MODE_LIGHTMAP);
        levelrender_cb_gl_stage(1);
        let mut cur = -1;
        let (mut start, mut count) = (0i32, 0i32);
        for g in 0..(*mesh).num_groups.max(0) as usize {
            let grp = &*(*mesh).groups.add(g);
            let tex = (*(*l).faces.offset(face_base)).texture as isize;
            levelrender_cb_tcache_set(*level_s3d.texture_bms.offset(tex - 1), &mut u_scale, &mut v_scale, 0);
            levelrender_cb_gl_stage(1);
            for i in vbase..vbase + grp.num_vertices as isize {
                let dup = *(*mesh).vertex_dup.offset(i) as isize;
                if dup >= 0 {
                    let j = i - dup;
                    let c = *a.codes.offset(j);
                    *a.codes.offset(i) = c;
                    *a.view.offset(i) = *a.view.offset(j);
                    if lit {
                        *a.colors.offset(i) = *a.colors.offset(j);
                        *a.point_light.offset(i) = *a.point_light.offset(j);
                    }
                    if c == 0 {
                        *a.proj.offset(i) = *a.proj.offset(j);
                    }
                } else {
                    if lit {
                        calls.lights += 1;
                        *a.point_light.offset(i) = sum_point_lights(
                            a.colors.offset(i), o.verts.offset(i), (*mesh).normals.offset(i), o.num_lights as c_int, o.lights,
                        ) as u8;
                    }
                    let mut p = v.to_view(*o.verts.offset(i));
                    *a.view.offset(i) = p;
                    let c = v.code(p);
                    *a.codes.offset(i) = c;
                    if c == 0 {
                        let k = 1.0 / p.z;
                        p = v3(v.screen_x(p.x, k), v.screen_y(p.y, k), if o.far_fade { v.far_fade(p.z) } else { k });
                    }
                    *a.proj.offset(i) = p;
                }
            }
            let mut lit_sum = 0i32;
            for f in face_base..face_base + grp.num_faces as isize {
                let face = &*(*mesh).faces.offset(f);
                let codes = match visible(o, face, a.codes) {
                    Some(c) => c,
                    None => continue,
                };
                let uv2 = (*l).lightmap_boxes.offset(f) as *const f32;
                let mut face_count = 3;
                let mut n = 3;
                if codes != 0 {
                    calls.faces += 1;
                    n = face_vertices(l, face, uv2, a.codes, a.view, a.colors, lit);
                    if !(3..=8).contains(&n) {
                        continue;
                    }
                    face_count = 3 * (n - 2);
                }
                let bm = *level_s3d.face_bitmaps.offset((*(*l).faces.offset(f)).lightmap() as isize);
                if (bm != cur && count > start) || count + face_count > GL_BATCH_LIMIT {
                    levelrender_cb_draw_arrays(start, count - start);
                    if lit && lit_sum != 0 {
                        levelrender_cb_gl_stage(0);
                        levelrender_cb_set_mode(MODE_ALPHA_ADD);
                        levelrender_cb_draw_arrays(start, count - start);
                        levelrender_cb_set_mode(MODE_LIGHTMAP);
                        cur = -1;
                    }
                    // The batch restarts only when three more vertices would pass the limit (D5804).
                    if count + 3 > GL_BATCH_LIMIT {
                        count = 0;
                    }
                    start = count;
                    lit_sum = 0;
                }
                if lit {
                    for k in face.v {
                        lit_sum += *a.point_light.add(k as usize) as i32;
                    }
                }
                if bm != cur {
                    levelrender_cb_tcache_set(bm, &mut u_scale, &mut v_scale, 1);
                    levelrender_cb_gl_stage(0);
                    cur = bm;
                }
                calls.depths += face_count as u64;
                let at = count as isize;
                if codes != 0 {
                    let fan = levelrender_fan_tables[n as usize];
                    for k in 0..face_count as isize {
                        let gv = *list.offset(*fan.offset(k) as isize);
                        let s = (*gv).sw;
                        if o.far_fade {
                            (*gv).sw = v.far_fade((*gv).p.z); // kept: a later corner of the fan reads it as its 1 / z
                        }
                        *a.pos.offset(at + k) = v3((*gv).sx, (*gv).sy, v.depth((*gv).sw));
                        let cp = &mut *a.rgba.offset(at + k);
                        cp[3] = o.fog.alpha((*gv).p.z);
                        if lit {
                            [cp[0], cp[1], cp[2], _] = (*gv).rgba;
                        }
                        *a.tc0.offset(at + k) = [s * (*gv).u, s * (*gv).v, 0.0, s];
                        *a.tc1.offset(at + k) = [s * (*gv).u2, s * (*gv).v2, 0.0, s];
                    }
                } else {
                    for k in 0..3usize {
                        let i = face.v[k] as usize;
                        let dst = at + k as isize;
                        let p = *a.proj.add(i);
                        let s = p.z;
                        let z = (*a.view.add(i)).z;
                        *a.pos.offset(dst) = v3(p.x, p.y, v.depth(if o.far_fade { v.far_fade(z) } else { s }));
                        let cp = &mut *a.rgba.offset(dst);
                        cp[3] = o.fog.alpha(z);
                        if lit {
                            // All three bytes take the red (the original's slip, D5804).
                            let r = byte(w((*a.colors.add(i)).x) * 255.0);
                            [cp[0], cp[1], cp[2]] = [r; 3];
                        }
                        let uv = *(*mesh).uvs.add(i);
                        *a.tc0.offset(dst) = [s * uv.x, s * uv.y, 0.0, s];
                        *a.tc1.offset(dst) = [s * *uv2.add(k), s * *uv2.add(k + 3), 0.0, s];
                    }
                }
                count += face_count;
            }
            if count > start {
                levelrender_cb_draw_arrays(start, count - start);
                if lit && lit_sum != 0 {
                    levelrender_cb_set_mode(MODE_ALPHA_ADD);
                    levelrender_cb_draw_arrays(start, count - start);
                    levelrender_cb_set_mode(MODE_LIGHTMAP);
                    cur = -1;
                }
                start = count;
            }
            face_base += grp.num_faces as isize;
            vbase += grp.num_vertices as isize;
        }
    }

    /// The group's vertices at their own index, clipped corners appended after the mesh's vertices, one indexed draw per
    /// group (also when it is empty).
    unsafe fn plain(o: &Object, calls: &mut Calls) {
        let a = arrays();
        let (l, mesh, v, lit) = (o.l, o.mesh, &o.v, o.num_lights != 0);
        let list = addr_of!(levelrender_face_vert_list) as *const *mut Vertex;
        let tint = gr_screen.tint_enabled != 0;
        let (mut u_scale, mut v_scale) = (0.0f32, 0.0f32);
        let (mut vbase, mut face_base) = (0isize, 0isize);
        let mut cur = -1;
        let mut next = (*mesh).num_vertices;
        for g in 0..(*mesh).num_groups.max(0) as usize {
            let grp = &*(*mesh).groups.add(g);
            let tex = (*(*l).faces.offset(face_base)).texture as isize;
            let flat = (tex == 0) as i32;
            if flat != cur {
                levelrender_cb_set_mode(if tex != 0 { MODE_MESH_ALPHA } else { MODE_FLAT_ALPHA });
                cur = flat;
            }
            if tex != 0 {
                levelrender_cb_tcache_set(*level_s3d.texture_bms.offset(tex - 1), &mut u_scale, &mut v_scale, 0);
            }
            for i in vbase..vbase + grp.num_vertices as isize {
                let dup = *(*mesh).vertex_dup.offset(i) as isize;
                let vp = a.pos.offset(i);
                if dup >= 0 {
                    let j = i - dup;
                    *a.view.offset(i) = *a.view.offset(j);
                    let c = *a.codes.offset(j);
                    *a.codes.offset(i) = c;
                    if lit {
                        *a.colors.offset(i) = *a.colors.offset(j);
                    }
                    if c != 0 {
                        continue;
                    }
                    *vp = *a.pos.offset(j);
                } else {
                    // The light count is not kept on this path (the vertex colours are).
                    if lit {
                        calls.lights += 1;
                        sum_point_lights(
                            a.colors.offset(i), o.verts.offset(i), (*mesh).normals.offset(i), o.num_lights as c_int, o.lights,
                        );
                    }
                    let p = v.to_view(*o.verts.offset(i));
                    *a.view.offset(i) = p;
                    let c = v.code(p);
                    *a.codes.offset(i) = c;
                    if c != 0 {
                        *vp = p;
                        continue;
                    }
                    let k = 1.0 / p.z;
                    let z = if o.far_fade { p.z - v.push } else { p.z };
                    calls.depths += 1;
                    *vp = v3(v.screen_x(p.x, k), v.screen_y(p.y, k), v.depth(1.0 / z));
                }
                let z = (*a.view.offset(i)).z;
                let k = 1.0 / z;
                let uv = *(*mesh).uvs.offset(i);
                *a.tc0.offset(i) = [k * uv.x, k * uv.y, 0.0, k];
                let rgb = rgb_at((*l).vertex_rgb, i as usize);
                let c = if tint {
                    let s = w(grey(rgb));
                    [byte(s * w(gr_screen.tint_r)), byte(s * w(gr_screen.tint_g)), byte(s * w(gr_screen.tint_b))]
                } else if lit {
                    let c = *a.colors.offset(i);
                    [brightened(rgb[0], c.x), brightened(rgb[1], c.y), brightened(rgb[2], c.z)]
                } else {
                    rgb
                };
                *a.rgba.offset(i) = [c[0], c[1], c[2], o.fog.alpha(z)];
            }
            let mut ip = addr_of_mut!(levelrender_gl_indices) as *mut u16;
            let mut num_idx = 0;
            for f in face_base..face_base + grp.num_faces as isize {
                let face = &*(*mesh).faces.offset(f);
                let codes = match visible(o, face, a.codes) {
                    Some(c) => c,
                    None => continue,
                };
                let mut face_count = 3;
                if codes != 0 {
                    calls.faces += 1;
                    let n = face_vertices(l, face, null(), a.codes, a.view, a.colors, lit);
                    if n < 3 {
                        continue;
                    }
                    if n > 8 {
                        count(E_FAN_RANGE);
                    }
                    face_count = 3 * (n - 2);
                    let fan = *(addr_of!(levelrender_fan_tables) as *const *const c_int).offset(n as isize);
                    for k in 0..face_count as isize {
                        let gv = &**list.offset(*fan.offset(k) as isize);
                        if gv.flags & 4 != 0 {
                            let at = next as isize;
                            *ip.offset(k) = next as u16;
                            next += 1;
                            calls.depths += 1;
                            let s = if o.far_fade { v.far_fade(gv.p.z) } else { gv.sw };
                            *a.pos.offset(at) = v3(gv.sx, gv.sy, v.depth(s));
                            *a.rgba.offset(at) = [gv.rgba[0], gv.rgba[1], gv.rgba[2], o.fog.alpha(gv.p.z)];
                            *a.tc0.offset(at) = [gv.u * gv.sw, gv.v * gv.sw, 0.0, gv.sw];
                        } else {
                            *ip.offset(k) = *face.v.as_ptr().add(gv.index as usize);
                        }
                    }
                } else {
                    copy_nonoverlapping(face.v.as_ptr(), ip, 3);
                }
                ip = ip.offset(face_count as isize);
                num_idx += face_count;
            }
            vbase += grp.num_vertices as isize;
            face_base += grp.num_faces as isize;
            levelrender_cb_draw_elements(num_idx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    use super::*;

    #[test]
    fn lightmap_is_signed_24_bits() {
        let f = |bits| LobjFace { texture: 0, _pad: 0, bits }.lightmap();
        assert_eq!(f(0x7f00_0005), 5);
        assert_eq!(f(0x00ff_ffff), -1);
        assert_eq!(f(0x0080_0000), -0x80_0000);
    }
    #[test]
    fn clip_codes() {
        assert_eq!(code_point(v3(0.0, 0.0, 1.0), false, 0.0), 0);
        assert_eq!(code_point(v3(2.0, 0.0, 1.0), false, 0.0), 4);
        assert_eq!(code_point(v3(0.0, -2.0, 1.0), true, 0.5), 9);
        assert_eq!(code_point(v3(0.0, 0.0, 0.0), false, 0.0), 0x20);
    }
    #[test]
    fn colours() {
        assert_eq!(grey([200, 100, 50]), 255.0);
        assert_eq!(grey([1, 2, 3]), 6.0);
        assert_eq!(brightened(200, 0.5), 255);
        assert_eq!(brightened(10, 0.5), 137);
        assert_eq!(brightened(10, -0.5), (10i32 - 127) as u8); // no lower bound, as the original
    }
    #[test]
    fn fog() {
        let f = Fog { near: 10.0, far: 20.0, inv_range: 0.1, alpha: 200 };
        assert_eq!(f.alpha(5.0), 200);
        assert_eq!(f.alpha(15.0), 100);
        assert_eq!(f.alpha(30.0), 0);
    }
}
