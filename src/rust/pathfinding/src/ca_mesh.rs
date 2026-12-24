//! Round 5 of the parallel Rust port (2026-12-15): vsdk/unnamed_ca_mesh_0x50af80.cpp, the character mesh renderer
//! (Sum.exe 0x50b130-0x50d7d0): the morph targets, the Bezier ramp, the Glide, Direct3D and OpenGL back ends that skin,
//! light, project and draw one .vim mesh of a character (or an item mesh), and the small setters of the render state.
//! Notes: src/rust/notes/ca_mesh.md. Glue: src/decomp/modern/rust_ca_mesh.cpp; header:
//! src/decomp/include/engine/rust/ca_mesh_rust.h.
//!
//! As the 64-bit experimental build compiles the unit (clang x64, `-ffp-eval-method=double`, with D27228's
//! MODERN_BUILD forms; read in its assembly on 2026-12-15):
//! - every float expression is evaluated in double and rounded at a store, a float argument, a cast or a return; the
//!   sums are in source order (the binary's order since D27228), and the values the binary keeps on the x87 stack are
//!   doubles (the morph frame and blend factors, each bone's skinned y, 1 / z for the screen x, Glide's vfx alpha);
//! - `(int)` and `(ubyte)(int)` of a float expression are cvttsd2si (`glue::cvtt`), then the low bits;
//! - the .vim and skeleton records hold 4-byte `__ptr32` pointers (u32 here, zero-extended); indexing one wraps in 32
//!   bits; a cast to an ordinary pointer (the `(short *)`, `(float *)` and `(vector3 *)` of the blocks) indexes in 64;
//! - `character_instance`, `ca_character` and `gr_light_desc` have 8-byte pointers (offsets in the glue's asserts);
//! - the bool fields are compared with 1, as clang does (`cmp byte ptr [..], 1`).
//!
//! All data stays C++'s: the work buffers are the unit's globals, read and written here through their addresses (raw
//! pointer arithmetic, so an index outside an array reaches the same bytes as the C++). Calls out of the unit go through
//! `ca_mesh_cb_*` shims; the OpenGL entry of ca_render_mesh goes through the C name (modern/vk_dispatch.cpp chooses
//! OpenGL or Vulkan), the other two back ends are called in Rust.
//!
//! Index checks: none added. The Rust does the C++'s raw accesses and counts the out-of-range ones as events (a seam
//! copy from before the arrays, a sub-mesh with more vertices than the buffers, an index list past ca_mesh_indices, a
//! morph key or vertex outside its array, a morph animation of length 0).

#![allow(clippy::missing_safety_doc)]

pub const F_LOAD_REFLECTION_MAP: usize = 0;
pub const F_MORPH: usize = 1;
pub const F_RAMP: usize = 2;
pub const F_GLIDE: usize = 3;
pub const F_D3D: usize = 4;
pub const F_OPENGL: usize = 5;
pub const F_SET_INSTANCE: usize = 6;
pub const F_SET_MESH: usize = 7;
pub const F_RENDER_MESH: usize = 8;
pub const F_HAS_MESH: usize = 9;
pub const F_SET_FLAGS: usize = 10;
pub const F_STUB_RET: usize = 11;
pub const F_COUNT: usize = 12;
// Event slots after the functions (the glue's report names them).
pub const E_SEAM_BEFORE: usize = F_COUNT; // a seam copy from a vertex before the arrays (j - d < 0)
pub const E_VERTS_RANGE: usize = F_COUNT + 1; // a sub-mesh with more vertices than the work buffers (2000)
pub const E_INDICES_RANGE: usize = F_COUNT + 2; // an index list past ca_mesh_indices (more than 666 triangles drawn)
pub const E_MORPH_KEYS: usize = F_COUNT + 3; // a morph key read outside the key array (keys[-1], keys[num_keys])
pub const E_MORPH_VERTEX: usize = F_COUNT + 4; // a morph target vertex past ca_morph_vertices
pub const E_MORPH_ZERO_LENGTH: usize = F_COUNT + 5; // a morph animation with end == start (frame inf or NaN)
pub const C_COUNT: usize = F_COUNT + 6;

pub const CA_MAX_MESH_VERTS: i32 = 2000;

rs_counters!(rs_ca_mesh_counters, CaMeshCounters, C_COUNT);

/// The pure arithmetic, testable without the game.
pub mod maths {
    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    /// The float 1/255 of Glide's vfx alpha (0x57f030 = 0x3b808081).
    pub const INV_255_F: f32 = 1.0 / 255.0;
    /// clamp_float (vector.h, inline): `if (*v < lo) *v = lo; else if (*v > hi) *v = hi;`
    #[inline(always)]
    pub fn clamp_float(v: f32, lo: f32, hi: f32) -> f32 {
        if v < lo {
            lo
        } else if v > hi {
            hi
        } else {
            v
        }
    }
    /// float_max (vector.h, inline): `a > b ? a : b`.
    #[inline(always)]
    pub fn float_max(a: f32, b: f32) -> f32 {
        if a > b {
            a
        } else {
            b
        }
    }
    /// gr_calc_depth (inline): `float z = gr_depth_scale * Gr_3d_zmult * w; if (Gr_3d_zmax < z) z = Gr_3d_zmax;`
    #[inline(always)]
    pub fn calc_depth(scale: f32, zmult: f32, zmax: f32, wv: f32) -> f32 {
        let mut z = (w(scale) * w(zmult) * w(wv)) as f32;
        if zmax < z {
            z = zmax;
        }
        z
    }
    /// The grey of the tint: `(r + g + b) * 0.75f`, clamped to 0..255.
    #[inline(always)]
    pub fn tint_grey(r: u8, g: u8, b: u8) -> f32 {
        let s = r as i32 + g as i32 + b as i32;
        clamp_float((s as f64 * 0.75) as f32, 0.0, 255.0)
    }
    /// `(ubyte)(int)(tint * grey)`.
    #[inline(always)]
    pub fn tint_byte(tint: f32, grey: f32) -> u8 {
        crate::glue::cvtt(w(tint) * w(grey)) as u8
    }
    /// RGBA_MAKE(r, g, b, a): `(a << 24) | (r << 16) | (g << 8) | b`, a an int (its high bits shift out).
    #[inline(always)]
    pub fn rgba(r: u8, g: u8, b: u8, a: i32) -> u32 {
        ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::*;
    use super::*;
    use crate::glue::{cvtt, fabsf};
    use core::ffi::{c_char, c_void};
    use core::mem::size_of;
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The mirrors (64-bit layouts; the C++ asserts the same numbers in ca_mesh_rust.h) -----------------------------

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    pub struct Matrix {
        pub rvec: V3,
        pub uvec: V3,
        pub fvec: V3,
    }
    #[repr(C)]
    pub struct M43 {
        pub m: [[f32; 3]; 4],
    }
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
    pub struct VecKey {
        pub time: i16,
        pub pad: i16,
        pub v: V3,
    }
    #[repr(C)]
    pub struct Morph {
        pub num_keys: i16,
        pub unk02: i16,
        pub keys: u32,
        pub unk08: i16,
        pub unk0a: i16,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct TmuVertex {
        pub sow: f32,
        pub tow: f32,
        pub oow: f32,
    }
    #[repr(C)]
    pub struct GrVertex {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub r: f32,
        pub g: f32,
        pub b: f32,
        pub ooz: f32,
        pub a: f32,
        pub oow: f32,
        pub tmuvtx: [TmuVertex; 2],
    }
    #[repr(C)]
    pub struct TlVertex {
        pub sx: f32,
        pub sy: f32,
        pub sz: f32,
        pub rhw: f32,
        pub color: u32,
        pub specular: [u8; 4],
        pub tu: f32,
        pub tv: f32,
        pub tu2: f32,
        pub tv2: f32,
    }
    #[repr(C)]
    pub struct Tri {
        pub v: [i32; 3],
        pub flags: i16,
        pub pad: i16,
    }
    const _: () = assert!(size_of::<Submesh>() == 0x30 && size_of::<Vim>() == 0x68 && size_of::<VecKey>() == 0x10);
    const _: () = assert!(size_of::<Morph>() == 0xc && size_of::<GrVertex>() == 0x3c && size_of::<TlVertex>() == 0x28);
    const _: () = assert!(size_of::<Tri>() == 0x10 && size_of::<M43>() == 0x30 && size_of::<Matrix>() == 0x24);

    // Offsets of the records read by offset (asserted in ca_mesh_rust.h).
    pub const SK_START: usize = 0x60;
    pub const SK_END: usize = 0x64;
    pub const SK_NUM_MORPH_FRAMES: usize = 0x90;
    pub const SK_NUM_MORPHS: usize = 0x94;
    pub const SK_MORPH_IDS: usize = 0x98;
    pub const SK_MORPHS: usize = 0x9c;
    pub const CI_TIMES: usize = 0x48;
    pub const CI_SKIN: usize = 0x60;
    pub const CI_ACTION_ANIM: usize = 0x70;
    pub const CI_STATE_ANIM: usize = 0x74;
    pub const CH_NUM_ANIMS: usize = 0x48;
    pub const CH_SKELETONS: usize = 0x58;
    pub const LD_UNK08: usize = 0x08;
    pub const LD_APPEARANCE: usize = 0x10;
    pub const LD_TINT: usize = 0x1c;
    pub const LD_MODEL_PREFIX: usize = 0x20;
    pub const SC_MODE: usize = 0x0c;
    pub const SC_OFFSET_X: usize = 0x2c;
    pub const SC_OFFSET_Y: usize = 0x30;
    pub const SC_FOG_ENABLED: usize = 0x60;
    pub const SC_FOG_Z_NEAR: usize = 0x70;
    pub const SC_FOG_Z_FAR: usize = 0x74;
    pub const SC_FOG_Z_INV: usize = 0x78;
    pub const SC_FOG_A_NEAR: usize = 0x7c;
    pub const SC_FOG_A_FAR: usize = 0x80;
    pub const SC_FOG_A_INV: usize = 0x84;
    pub const SC_TINT_ENABLED: usize = 0x90;
    pub const SC_TINT_R: usize = 0x94;
    pub const SC_TINT_G: usize = 0x98;
    pub const SC_TINT_B: usize = 0x9c;
    pub const GR_DIRECT3D: i32 = 0x66;
    pub const GR_GLIDE: i32 = 0x67;
    pub const GR_OPENGL: i32 = 0x68;
    const CA_TRI_TWO_SIDED: i32 = 0x20;
    const CA_SHADE_UNUSED_255: i32 = 0x437f0000;

    extern "C" {
        static mut gr_reflection_map_bm: i32;
        static mut ca_morph_vertices: [V3; 2000];
        static mut ca_skin_positions: [V3; 2000];
        static mut ca_skin_normals: [V3; 2000];
        static mut ca_model_verts: [V3; 4000];
        static mut ca_gl_mesh_colors: [[u8; 4]; 2000];
        static mut ca_mesh_indices: [u16; 2000];
        static mut ca_gl_mesh_texcoords: [[f32; 4]; 2000];
        static mut ca_glide_mesh_verts: [GrVertex; 4000];
        static mut ca_vertex_done: [u8; 2000];
        static mut ca_vertex_rgb: [[u8; 3]; 2000];
        static mut ca_render_current_mesh: *mut Vim;
        static mut ca_render_character: *mut u8;
        static mut ca_render_instance: *mut u8;
        static mut ca_render_flags: i32;
        static mut ca_ramp_points: [V3; 10];
        static gr_view_pos: V3;
        static gr_view_matrix: Matrix;
        static gr_projection_xmul: f32;
        static gr_projection_ymul: f32;
        static mut gr_screen: u8;
        static vfx_render_bitmap: i32;
        static vfx_render_alpha: u8;
        static gr_depth_scale: f32;
        static Gr_3d_zmult: f32;
        static Gr_3d_zmax: f32;
        static mut d3d_vertex_buffer_pos: i32;
        static gr_d3d_lock_discard: u32;
        static gr_d3d_lock_nooverwrite: u32;
        static glide_close_on_deactivate: u8;
        static glide_pending_deactivations: i32;

        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_bitmaps_load")] fn ca_mesh_cb_bm_load(name: *const c_char, a: i32, b: i32) -> i32;
        fn ca_mesh_cb_bezier_init(curve: *mut u8);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_engine_misc_bezier_set_points")] fn ca_mesh_cb_bezier_set_points(curve: *mut u8, n: i32, pts: *mut *mut V3);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_engine_misc_bezier_eval")] fn ca_mesh_cb_bezier_eval(curve: *mut u8, out: *mut V3, t: f32);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_vq_v3_unrotate")] fn ca_mesh_cb_unrotate(v: *mut V3, m: *const Matrix);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_vq_v3_rotate")] fn ca_mesh_cb_rotate(v: *mut V3, m: *const Matrix);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_vq_v3_normalize")] fn ca_mesh_cb_normalize(v: *mut V3);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_gr3d_start_instance")] fn ca_mesh_cb_start_instance(pos: *const V3, orient: *const Matrix, lighting: i32);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_gr3d_stop_instance")] fn ca_mesh_cb_stop_instance();
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_lights_select_nearest")] fn ca_mesh_cb_lights_select_nearest(a: i32, pos: *const V3, radius: f32) -> i32;
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_lights_transform_selection")] fn ca_mesh_cb_lights_transform_selection();
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_lights_pop_selection")] fn ca_mesh_cb_lights_pop_selection();
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_lights_shade_vertices")] fn ca_mesh_cb_shade(r: *mut u8, g: *mut u8, b: *mut u8, pos: *const V3, n: *const V3, dynamic: bool,
                            dynamic_only: bool, colour: i32);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "rs_gr3d_check_normal_facing")] fn ca_mesh_cb_check_facing(n: *const V3, p: *const V3) -> bool;
        fn ca_mesh_cb_glide_set_mode(additive: i32);
        fn ca_mesh_cb_glide_tcache_set(tmu: i32, bm: i32, section: i32, us: *mut f32, vs: *mut f32, load: bool) -> i32;
        fn ca_mesh_cb_glide_draw(n: i32, ilist: *const i32, vlist: *const GrVertex);
        fn ca_mesh_cb_d3d_set_state(additive: i32);
        fn ca_mesh_cb_d3d_tcache_set(stage: i32, bm: i32, section: i32, us: *mut f32, vs: *mut f32, bind: bool) -> i32;
        fn ca_mesh_cb_vb_lock(flags: u32, data: *mut *mut TlVertex);
        fn ca_mesh_cb_vb_unlock();
        fn ca_mesh_cb_d3d_draw(vb_pos: i32, nverts: i32, indices: *mut u16, nindices: i32);
        fn ca_mesh_cb_gl_setup();
        fn ca_mesh_cb_gl_set_bitmap(bm: i32, stage: i32);
        fn ca_mesh_cb_gl_draw(count: i32);
        #[cfg_attr(feature = "retired_ca_mesh", link_name = "_Z31gr_opengl_render_character_meshP3vimP7vector3P6matrixP13gr_light_desciiii")] fn ca_mesh_cb_render_opengl(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix, light: *mut u8, a5: i32,
                                    has_instance: i32, a7: i32, a8: i32);
    }

    // ---- Small accessors ----------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn rd<T: Copy>(base: *const u8, off: usize) -> T {
        (base.add(off) as *const T).read_unaligned()
    }
    #[inline(always)]
    unsafe fn scr<T: Copy>(off: usize) -> T {
        rd::<T>(addr_of!(gr_screen), off)
    }
    #[inline(always)]
    fn p32<T>(base: u32, byte_off: u32) -> *mut T {
        base.wrapping_add(byte_off) as usize as *mut T
    }
    #[inline(always)]
    unsafe fn sub(sm: *mut Submesh, k: usize) -> u32 {
        (*sm).block[k]
    }
    #[inline(always)]
    unsafe fn positions() -> *mut V3 {
        addr_of_mut!(ca_skin_positions) as *mut V3
    }
    #[inline(always)]
    unsafe fn normals_buf() -> *mut V3 {
        addr_of_mut!(ca_skin_normals) as *mut V3
    }
    #[inline(always)]
    unsafe fn model() -> *mut V3 {
        addr_of_mut!(ca_model_verts) as *mut V3
    }
    #[inline(always)]
    unsafe fn done() -> *mut u8 {
        addr_of_mut!(ca_vertex_done) as *mut u8
    }
    #[inline(always)]
    unsafe fn rgb() -> *mut [u8; 3] {
        addr_of_mut!(ca_vertex_rgb) as *mut [u8; 3]
    }
    #[inline(always)]
    unsafe fn gl_colors() -> *mut [u8; 4] {
        addr_of_mut!(ca_gl_mesh_colors) as *mut [u8; 4]
    }
    #[inline(always)]
    unsafe fn gl_tex() -> *mut [f32; 4] {
        addr_of_mut!(ca_gl_mesh_texcoords) as *mut [f32; 4]
    }
    #[inline(always)]
    unsafe fn indices() -> *mut u16 {
        addr_of_mut!(ca_mesh_indices) as *mut u16
    }
    #[inline(always)]
    unsafe fn glide_verts() -> *mut GrVertex {
        addr_of_mut!(ca_glide_mesh_verts) as *mut GrVertex
    }
    #[inline(always)]
    unsafe fn instance() -> *mut u8 {
        ca_render_instance
    }
    #[inline(always)]
    unsafe fn tint_enabled() -> u8 {
        scr::<u8>(SC_TINT_ENABLED)
    }

    /// The hide mask: `(int)light->model_prefix << 6` (the pointer's low 32 bits).
    #[inline(always)]
    unsafe fn hide_mask(light: *mut u8) -> i32 {
        (rd::<u64>(light, LD_MODEL_PREFIX) as u32 as i32).wrapping_shl(6)
    }
    /// The texture of a sub-mesh: the appearance table of the light record, else the mesh's.
    #[inline(always)]
    unsafe fn texture(mesh: *mut Vim, light: *mut u8, slot: i32) -> i32 {
        let app: *mut i32 = rd(light, LD_APPEARANCE);
        if !app.is_null() {
            *app.offset(slot as isize)
        } else {
            *(addr_of!((*mesh).textures) as *const i32).offset(slot as isize)
        }
    }
    #[inline(always)]
    unsafe fn submesh(mesh: *mut Vim, i: i32) -> *mut Submesh {
        p32::<Submesh>((*mesh).submeshes, (i as u32).wrapping_mul(0x30))
    }
    /// `vector3 center(mesh->center); center.unrotate(*orient); center += *pos;`, then gr_start_instance and the
    /// light selection, as each back end opens.
    unsafe fn open_instance(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix) {
        let mut c = (*mesh).center;
        ca_mesh_cb_unrotate(&mut c, orient);
        c.x += (*pos).x;
        c.y += (*pos).y;
        c.z += (*pos).z;
        ca_mesh_cb_start_instance(pos, orient, 1);
        ca_mesh_cb_lights_select_nearest(-1, &c, (*mesh).radius);
        ca_mesh_cb_lights_transform_selection();
    }
    /// The morph test of the back ends: an instance whose current anim has morph targets.
    unsafe fn morph_if_needed(sm: *mut Submesh, has_instance: i32, verts: &mut *mut V3) {
        if has_instance == 0 {
            return;
        }
        let ci = instance();
        let aa: i32 = rd(ci, CI_ACTION_ANIM);
        let anim = if aa > -1 { aa } else { rd::<i32>(ci, CI_STATE_ANIM) };
        let ch = ca_render_character;
        if anim > -1 && anim < rd::<i32>(ch, CH_NUM_ANIMS) {
            let sks: *mut *mut u8 = ch.add(CH_SKELETONS) as *mut *mut u8;
            let s = *sks.offset(anim as isize);
            if rd::<i32>(s, SK_NUM_MORPHS) != 0 {
                morph_vertices(sm);
                *verts = addr_of_mut!(ca_morph_vertices) as *mut V3;
            }
        }
    }
    /// vector3::cross of the two edges of a triangle in ca_model_verts (each difference rounded, then the products in
    /// double), and gr_check_normal_facing.
    unsafe fn facing(t: *const Tri) -> bool {
        let m = model();
        let v0 = &*m.offset((*t).v[0] as isize);
        let v1 = &*m.offset((*t).v[1] as isize);
        let v2 = &*m.offset((*t).v[2] as isize);
        let a = V3 { x: v1.x - v0.x, y: v1.y - v0.y, z: v1.z - v0.z };
        let b = V3 { x: v2.x - v1.x, y: v2.y - v1.y, z: v2.z - v1.z };
        let n = V3 {
            x: (w(a.y) * w(b.z) - w(a.z) * w(b.y)) as f32,
            y: (w(a.z) * w(b.x) - w(a.x) * w(b.z)) as f32,
            z: (w(a.x) * w(b.y) - w(a.y) * w(b.x)) as f32,
        };
        ca_mesh_cb_check_facing(&n, v0)
    }
    /// The triangle tests of every pass: hidden group, a vertex not projected, back-facing.
    unsafe fn tri_visible(t: *const Tri, hide: i32) -> bool {
        let flags = (*t).flags as i32;
        if hide & flags != 0 {
            return false;
        }
        let d = done();
        if *d.offset((*t).v[0] as isize) == 0 || *d.offset((*t).v[1] as isize) == 0 || *d.offset((*t).v[2] as isize) == 0 {
            return false;
        }
        if flags & CA_TRI_TWO_SIDED == 0 && !facing(t) {
            return false;
        }
        true
    }
    /// gr_get_fog_alpha (inline): `(int)(float_max(0.0f, (far - z) * inv) * 255.0f)` past the near distance, else 255.
    #[inline(always)]
    unsafe fn fog_alpha(z: f32) -> i32 {
        if scr::<u8>(SC_FOG_ENABLED) == 1 && z > scr::<f32>(SC_FOG_Z_NEAR) {
            let f = float_max(0.0, ((w(scr::<f32>(SC_FOG_Z_FAR)) - w(z)) * w(scr::<f32>(SC_FOG_Z_INV))) as f32);
            return cvtt(w(f) * 255.0);
        }
        255
    }
    #[inline(always)]
    unsafe fn depth(wv: f32) -> f32 {
        calc_depth(gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax, wv)
    }
    #[inline(always)]
    unsafe fn count_verts(n: i32) {
        if n > CA_MAX_MESH_VERTS {
            count(E_VERTS_RANGE);
        }
    }
    #[inline(always)]
    unsafe fn seam(j: i32, d: i32) {
        if j - d < 0 {
            count(E_SEAM_BEFORE);
        }
    }
    /// The tint of the three back ends: the grey of the lit colour times gr_tint_r / g / b.
    #[inline(always)]
    unsafe fn apply_tint(c: *mut u8) {
        let grey = tint_grey(*c, *c.add(1), *c.add(2));
        *c = tint_byte(scr::<f32>(SC_TINT_R), grey);
        *c.add(1) = tint_byte(scr::<f32>(SC_TINT_G), grey);
        *c.add(2) = tint_byte(scr::<f32>(SC_TINT_B), grey);
    }

    // ---- 0x50b130 gr_load_reflection_map --------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_load_reflection_map() {
        count(F_LOAD_REFLECTION_MAP);
        gr_reflection_map_bm = ca_mesh_cb_bm_load(b"refmap01.tga\0".as_ptr() as *const c_char, -1, -1);
    }

    // ---- 0x50b150 ca_render_morph_vertices ----------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_morph_vertices(sm: *mut Submesh) {
        count(F_MORPH);
        morph_vertices(sm);
    }

    unsafe fn morph_vertices(sm: *mut Submesh) {
        let ci = instance();
        let mut anim: i32 = rd(ci, CI_ACTION_ANIM);
        if anim == -1 {
            anim = rd(ci, CI_STATE_ANIM);
        }
        let mv = addr_of_mut!(ca_morph_vertices) as *mut f32;
        let n0 = (*sm).size0 as i32;
        count_verts(n0);
        core::ptr::copy(sub(sm, 0) as usize as *const u8, mv as *mut u8, n0 as usize * 12);
        let ch = ca_render_character;
        let s = *(ch.add(CH_SKELETONS) as *mut *mut u8).offset(anim as isize);
        let num_morphs: i32 = rd(s, SK_NUM_MORPHS);
        let times: *mut i32 = rd(ci, CI_TIMES);
        for i in 0..num_morphs.max(0) {
            let id = *p32::<i32>(rd::<u32>(s, SK_MORPH_IDS), (i as u32).wrapping_mul(4));
            let v = *((*sm).vertex_extra as usize as *const i16).offset(id as isize) as i32;
            if v < 0 {
                continue;
            }
            if v >= CA_MAX_MESH_VERTS {
                count(E_MORPH_VERTEX);
            }
            let m = p32::<Morph>(rd::<u32>(s, SK_MORPHS), (i as u32).wrapping_mul(0xc));
            let start: i32 = rd(s, SK_START);
            let end: i32 = rd(s, SK_END);
            let nframes: i32 = rd(s, SK_NUM_MORPH_FRAMES);
            if end == start {
                count(E_MORPH_ZERO_LENGTH);
            }
            // D27228: frame, t and u in double, the tick difference exact.
            let frame = (*times.offset(anim as isize)).wrapping_sub(start) as f64 / end.wrapping_sub(start) as f64
                * nframes as f64;
            let keys = (*m).keys;
            let key_at = move |k: i32| -> *mut VecKey { p32::<VecKey>(keys, (k as u32).wrapping_mul(0x10)) };
            let nkeys = (*m).num_keys as i32;
            if cvtt(frame) >= nframes.wrapping_sub(1) {
                if nkeys <= 0 {
                    count(E_MORPH_KEYS);
                }
                let k = key_at(nkeys - 1);
                let o = mv.offset((v * 3) as isize);
                *o = (*k).v.x;
                *o.add(1) = (*k).v.y;
                *o.add(2) = (*k).v.z;
                continue;
            }
            let mut key = (*m).unk08 as i32;
            while key < nkeys {
                if key < 1 {
                    count(E_MORPH_KEYS);
                }
                if (*key_at(key)).time as f64 >= frame && frame > (*key_at(key - 1)).time as f64 {
                    break;
                }
                key += 1;
            }
            if key == nkeys {
                key = 1;
                while key <= (*m).unk08 as i32 {
                    if key >= nkeys {
                        count(E_MORPH_KEYS);
                    }
                    if !(((*key_at(key)).time as f64) < frame) {
                        break;
                    }
                    key += 1;
                }
            }
            (*m).unk08 = key as i16;
            if key >= nkeys || key < 1 {
                count(E_MORPH_KEYS);
            }
            let k = key_at(key);
            let p = key_at(key - 1);
            let t = ((*k).time as f64 - frame) / ((*k).time as i32 - (*p).time as i32) as f64;
            let u = 1.0 - t;
            let o = mv.offset((v * 3) as isize);
            *o = (u * w((*k).v.x) + t * w((*p).v.x)) as f32;
            *o.add(1) = (u * w((*k).v.y) + t * w((*p).v.y)) as f32;
            *o.add(2) = (u * w((*k).v.z) + t * w((*p).v.z)) as f32;
        }
    }

    // ---- 0x50b450 ca_ramp_curve_eval ----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_ramp_curve_eval(t: f32) -> i32 {
        count(F_RAMP);
        // bezier: 0xf4 bytes (20 points and a count), constructed by its C++ constructor.
        #[repr(C, align(8))]
        struct Curve([u8; 0xf4]);
        let mut curve = Curve([0; 0xf4]);
        ca_mesh_cb_bezier_init(curve.0.as_mut_ptr());
        let mut points: [*mut V3; 10] = [null_mut(); 10];
        let base = addr_of_mut!(ca_ramp_points) as *mut V3;
        for (i, p) in points.iter_mut().enumerate() {
            *p = base.add(i);
        }
        ca_mesh_cb_bezier_set_points(curve.0.as_mut_ptr(), 10, points.as_mut_ptr());
        let mut out = V3 { x: 0.0, y: 0.0, z: 0.0 };
        ca_mesh_cb_bezier_eval(curve.0.as_mut_ptr(), &mut out, t);
        cvtt(w(out.x) * 255.0)
    }

    // ---- The skinning: each back end's sums (D27228: the binary's order; y kept in double) ------------------------------

    /// One bone's contribution, already in the back end's order: (pos x, pos y unrounded, pos z, normal x, y, z).
    struct Bone {
        px: f32,
        py: f64,
        pz: f32,
        nx: f32,
        ny: f32,
        nz: f32,
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Backend {
        Glide,
        D3d,
        OpenGl,
    }
    #[inline(always)]
    fn bone(b: Backend, v: &V3, n: &V3, m: &M43) -> Bone {
        let m = &m.m;
        let (x, y, z) = (w(v.x), w(v.y), w(v.z));
        let (nx, ny, nz) = (w(n.x), w(n.y), w(n.z));
        let e = |r: usize, c: usize| w(m[r][c]);
        match b {
            Backend::Glide => Bone {
                py: z * e(2, 1) + y * e(1, 1) + x * e(0, 1) + e(3, 1),
                pz: (z * e(2, 2) + y * e(1, 2) + x * e(0, 2) + e(3, 2)) as f32,
                px: (z * e(2, 0) + y * e(1, 0) + x * e(0, 0) + e(3, 0)) as f32,
                ny: (nz * e(2, 1) + ny * e(1, 1) + nx * e(0, 1) + e(3, 1)) as f32,
                nz: (nz * e(2, 2) + ny * e(1, 2) + nx * e(0, 2) + e(3, 2)) as f32,
                nx: (nz * e(2, 0) + ny * e(1, 0) + nx * e(0, 0) + e(3, 0)) as f32,
            },
            Backend::D3d => Bone {
                py: y * e(1, 1) + x * e(0, 1) + z * e(2, 1) + e(3, 1),
                pz: (y * e(1, 2) + x * e(0, 2) + z * e(2, 2) + e(3, 2)) as f32,
                px: (y * e(1, 0) + z * e(2, 0) + x * e(0, 0) + e(3, 0)) as f32,
                ny: (nx * e(0, 1) + nz * e(2, 1) + ny * e(1, 1) + e(3, 1)) as f32,
                nz: (nx * e(0, 2) + nz * e(2, 2) + ny * e(1, 2) + e(3, 2)) as f32,
                nx: (nz * e(2, 0) + ny * e(1, 0) + nx * e(0, 0) + e(3, 0)) as f32,
            },
            Backend::OpenGl => Bone {
                py: z * e(2, 1) + y * e(1, 1) + x * e(0, 1) + e(3, 1),
                pz: (z * e(2, 2) + y * e(1, 2) + x * e(0, 2) + e(3, 2)) as f32,
                px: (z * e(2, 0) + y * e(1, 0) + x * e(0, 0) + e(3, 0)) as f32,
                ny: (nx * e(0, 1) + nz * e(2, 1) + ny * e(1, 1) + e(3, 1)) as f32,
                nz: (nx * e(0, 2) + nz * e(2, 2) + ny * e(1, 2) + e(3, 2)) as f32,
                nx: (nz * e(2, 0) + ny * e(1, 0) + nx * e(0, 0) + e(3, 0)) as f32,
            },
        }
    }
    /// The skinned position and normal of vertex j into ca_skin_positions / ca_skin_normals (with an instance: the
    /// weighted bones, / 16; without: the bind pose).
    unsafe fn skin_vertex(b: Backend, sm: *mut Submesh, j: i32, verts: *mut V3, normals: *mut V3) {
        let p = &mut *positions().offset(j as isize);
        let n = &mut *normals_buf().offset(j as isize);
        let ci = instance();
        let vj = &*verts.offset(j as isize);
        let nj = &*normals.offset(j as isize);
        if !ci.is_null() {
            let skin: *mut M43 = rd(ci, CI_SKIN);
            *p = V3 { x: 0.0, y: 0.0, z: 0.0 };
            *n = V3 { x: 0.0, y: 0.0, z: 0.0 };
            let bw = (sub(sm, 5) as usize as *const u8).offset((j * 8) as isize);
            for k in 0..4 {
                let wb = *bw.add(k);
                if wb == 0 {
                    continue;
                }
                let wt = wb as f32;
                let m = &*skin.add(*bw.add(k + 4) as usize);
                let r = bone(b, vj, nj, m);
                p.x = (w(p.x) + w(r.px) * w(wt)) as f32;
                p.y = (w(p.y) + r.py * w(wt)) as f32;
                p.z = (w(p.z) + w(r.pz) * w(wt)) as f32;
                n.x = (w(n.x) + w(r.nx) * w(wt)) as f32;
                n.y = (w(n.y) + w(r.ny) * w(wt)) as f32;
                n.z = (w(n.z) + w(r.nz) * w(wt)) as f32;
            }
            p.x *= 0.0625;
            p.y *= 0.0625;
            p.z *= 0.0625;
            n.x *= 0.0625;
            n.y *= 0.0625;
            n.z *= 0.0625;
        } else {
            *p = *vj;
            *n = *nj;
        }
    }
    /// The view rotation of each back end (D27228: Glide's and Direct3D's sums in the binary's order): (x, y, z) of
    /// the camera-relative point into (x', vy, vz), each rounded.
    #[inline(always)]
    unsafe fn view(b: Backend, p: &V3) -> (f32, f32, f32) {
        let vm = &gr_view_matrix;
        let (x, y, z) = (w(p.x), w(p.y), w(p.z));
        match b {
            Backend::Glide => (
                (w(vm.rvec.z) * z + w(vm.rvec.x) * x + w(vm.rvec.y) * y) as f32,
                (w(vm.uvec.z) * z + w(vm.uvec.x) * x + w(vm.uvec.y) * y) as f32,
                (w(vm.fvec.z) * z + w(vm.fvec.y) * y + w(vm.fvec.x) * x) as f32,
            ),
            Backend::D3d => (
                (w(vm.rvec.z) * z + w(vm.rvec.x) * x + w(vm.rvec.y) * y) as f32,
                (w(vm.uvec.z) * z + w(vm.uvec.x) * x + w(vm.uvec.y) * y) as f32,
                (w(vm.fvec.y) * y + w(vm.fvec.z) * z + w(vm.fvec.x) * x) as f32,
            ),
            Backend::OpenGl => (
                (w(vm.rvec.y) * y + w(vm.rvec.z) * z + w(vm.rvec.x) * x) as f32,
                (w(vm.uvec.y) * y + w(vm.uvec.z) * z + w(vm.uvec.x) * x) as f32,
                (w(vm.fvec.z) * z + w(vm.fvec.x) * x + w(vm.fvec.y) * y) as f32,
            ),
        }
    }
    /// The common middle of the back ends: model space copy, camera-relative point, view rotation, 1 / z and the
    /// screen x (1 / z unrounded there); returns vz. The screen y is each back end's own.
    #[inline(always)]
    unsafe fn project_x(b: Backend, j: i32) -> f64 {
        let p = &mut *positions().offset(j as isize);
        p.x -= gr_view_pos.x;
        p.y -= gr_view_pos.y;
        p.z -= gr_view_pos.z;
        let (xr, vy, vz) = view(b, p);
        p.x = xr;
        p.y = vy;
        vz as f64
    }
    #[inline(always)]
    unsafe fn screen_x(p: &mut V3, rz: f64) {
        p.x = ((rz * w(p.x) + 1.0) * w(gr_projection_xmul) + scr::<i32>(SC_OFFSET_X) as f64) as f32;
    }
    #[inline(always)]
    unsafe fn screen_y_zy(p: &mut V3) {
        // Glide and Direct3D: (1.0f - z * y) * ymul + offset_y.
        p.y = ((1.0 - w(p.z) * w(p.y)) * w(gr_projection_ymul) + scr::<i32>(SC_OFFSET_Y) as f64) as f32;
    }
    #[inline(always)]
    unsafe fn copy_model(j: i32) {
        *model().offset(j as isize) = *positions().offset(j as isize);
    }

    // ---- 0x50b4c0 gr_glide_render_character_mesh ----------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_glide_render(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix, light: *mut u8,
                                                    _a5: i32, has_instance: i32, _a7: i32, _a8: i32) {
        count(F_GLIDE);
        glide_render(mesh, pos, orient, light, has_instance);
    }

    unsafe fn glide_render(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix, light: *mut u8, has_instance: i32) {
        if glide_close_on_deactivate == 1 && core::ptr::read_volatile(addr_of!(glide_pending_deactivations)) == -1 {
            return;
        }
        if mesh.is_null() {
            return;
        }
        let hide = hide_mask(light);
        open_instance(mesh, pos, orient);
        let mut us: f32 = 0.0;
        let mut vs: f32 = 0.0;
        ca_mesh_cb_glide_set_mode(0);
        let gv = glide_verts();
        let mut i = 0;
        while i < (*mesh).num_submeshes as i32 {
            let sm = submesh(mesh, i);
            i += 1;
            let normals = sub(sm, 1) as usize as *mut V3;
            let mut verts = sub(sm, 0) as usize as *mut V3;
            if (*sm).size1 == 0 || (*sm).unk18 < 0 {
                continue;
            }
            if ca_mesh_cb_glide_tcache_set(0, texture(mesh, light, (*sm).unk18), 0, &mut us, &mut vs, true) == 0 {
                continue;
            }
            morph_if_needed(sm, has_instance, &mut verts);
            let alpha = rd::<i32>(light, LD_UNK08) as f32;
            let dup = sub(sm, 4) as usize as *const i16;
            let n0 = (*sm).size0 as i32;
            count_verts(n0);
            for j in 0..n0 {
                let g = gv.offset(j as isize);
                let dj = *dup.offset(j as isize);
                if dj >= 0 {
                    let d = dj as i32;
                    seam(j, d);
                    *done().offset(j as isize) = *done().offset((j - d) as isize);
                    if *done().offset(j as isize) == 0 {
                        continue;
                    }
                    core::ptr::copy(gv.offset((j - d) as isize) as *const u8, g as *mut u8, 36);
                    *model().offset(j as isize) = *model().offset((j - d) as isize);
                } else {
                    skin_vertex(Backend::Glide, sm, j, verts, normals);
                    copy_model(j);
                    *done().offset(j as isize) = 1;
                    let vz = project_x(Backend::Glide, j);
                    let p = &mut *positions().offset(j as isize);
                    let rz = 1.0 / vz;
                    p.z = rz as f32;
                    screen_x(p, rz);
                    screen_y_zy(p);
                    if !(fabsf(p.x) < 1224.0 && fabsf(p.y) < 1000.0 && p.z >= 0.0) {
                        *done().offset(j as isize) = 0;
                        continue;
                    }
                    if !instance().is_null() {
                        ca_mesh_cb_normalize(normals_buf().offset(j as isize));
                    }
                    let c = rgb().offset(j as isize) as *mut u8;
                    ca_mesh_cb_shade(c, c.add(1), c.add(2), model().offset(j as isize), normals_buf().offset(j as isize),
                                     true, false, CA_SHADE_UNUSED_255);
                    if tint_enabled() == 1 {
                        apply_tint(c);
                    }
                    let p = &*positions().offset(j as isize);
                    (*g).x = p.x + 786432.0;
                    (*g).y = p.y + 786432.0;
                    (*g).r = *c as f32;
                    (*g).g = *c.add(1) as f32;
                    (*g).b = *c.add(2) as f32;
                    (*g).oow = p.z;
                    (*g).a = alpha;
                }
                let uv = (sub(sm, 2) as usize as *const f32).offset((j * 2) as isize);
                (*g).tmuvtx[0].sow = (w((*g).oow) * w(*uv) * w(us)) as f32;
                (*g).tmuvtx[0].tow = (w(*uv.add(1)) * w((*g).oow) * w(vs)) as f32;
                if vfx_render_bitmap >= 0 {
                    (*g).tmuvtx[1] = (*g).tmuvtx[0];
                }
            }

            let tris = sub(sm, 3) as usize as *const Tri;
            let n1 = (*sm).size1 as i32;
            for t in 0..n1 {
                let tri = tris.offset(t as isize);
                if tri_visible(tri, hide) {
                    ca_mesh_cb_glide_draw(3, (*tri).v.as_ptr(), gv);
                }
            }
            if tint_enabled() == 1 {
                ca_mesh_cb_glide_set_mode(1);
                for t in 0..n1 {
                    let tri = tris.offset(t as isize);
                    if tri_visible(tri, hide) {
                        ca_mesh_cb_glide_draw(3, (*tri).v.as_ptr(), gv);
                    }
                }
                ca_mesh_cb_glide_set_mode(0);
            }
            if vfx_render_bitmap >= 0 && ca_mesh_cb_glide_tcache_set(0, vfx_render_bitmap, 0, &mut us, &mut vs, true) != 0 {
                let n = (*sm).size0 as i32;
                if n > 0 {
                    let tint = light.add(LD_TINT);
                    let r = *tint as i32 as f32;
                    let gg = *tint.add(1) as i32 as f32;
                    let b = *tint.add(2) as i32 as f32;
                    // D27228: the float 1/255, the product in double.
                    let a = vfx_render_alpha as f64 * w(INV_255_F);
                    for j in 0..n {
                        let g = gv.offset(j as isize);
                        (*g).r = r;
                        (*g).g = gg;
                        (*g).b = b;
                        (*g).a = (w((*g).a) * a) as f32;
                    }
                }
                for t in 0..(*sm).size1 as i32 {
                    let tri = tris.offset(t as isize);
                    if tri_visible(tri, hide) {
                        ca_mesh_cb_glide_draw(3, (*tri).v.as_ptr(), gv);
                    }
                }
            }
        }
        ca_mesh_cb_lights_pop_selection();
        ca_mesh_cb_stop_instance();
    }

    // ---- 0x50c130 gr_d3d_render_character_mesh ------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_d3d_render(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix, light: *mut u8,
                                                  _a5: i32, has_instance: i32, _a7: i32, _a8: i32) {
        count(F_D3D);
        d3d_render(mesh, pos, orient, light, has_instance);
    }

    unsafe fn d3d_render(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix, light: *mut u8, has_instance: i32) {
        if mesh.is_null() {
            return;
        }
        let hide = hide_mask(light);
        open_instance(mesh, pos, orient);
        ca_mesh_cb_d3d_set_state(0);
        let mut vb_pos = d3d_vertex_buffer_pos;
        let mut vb_data: *mut TlVertex = null_mut();
        // Uninitialised in the C++ (out-parameters of gr_d3d_tcache_set, never read here).
        let mut us: f32 = 0.0;
        let mut vs: f32 = 0.0;
        let mut i = 0;
        while i < (*mesh).num_submeshes as i32 {
            let sm = submesh(mesh, i);
            i += 1;
            if (*sm).unk18 < 0 || (*sm).size1 == 0 {
                continue;
            }
            if ca_mesh_cb_d3d_tcache_set(0, texture(mesh, light, (*sm).unk18), 0, &mut us, &mut vs, true) == 0 {
                continue;
            }
            let mut uv = sub(sm, 2) as usize as *const f32;
            let mut verts = sub(sm, 0) as usize as *mut V3;
            let normals = sub(sm, 1) as usize as *mut V3;
            morph_if_needed(sm, has_instance, &mut verts);
            let n0 = (*sm).size0 as i32;
            count_verts(n0);
            let lock_flags;
            if n0 + vb_pos > 1000 {
                lock_flags = gr_d3d_lock_discard;
                vb_pos = 0;
            } else if vb_pos == 0 {
                lock_flags = gr_d3d_lock_discard;
            } else {
                lock_flags = gr_d3d_lock_nooverwrite;
            }
            ca_mesh_cb_vb_lock(lock_flags, &mut vb_data);
            let dup = sub(sm, 4) as usize as *const i16;
            let mut v = vb_data.offset(vb_pos as isize);
            let mut j = 0;
            while j < n0 {
                let dj = *dup.offset(j as isize);
                if dj >= 0 {
                    let d = dj as i32;
                    seam(j, d);
                    *done().offset(j as isize) = *done().offset((j - d) as isize);
                    if *done().offset(j as isize) != 0 {
                        let src = &*positions().offset((j - d) as isize);
                        (*v).specular[3] = fog_alpha((*normals_buf().offset((j - d) as isize)).z) as u8;
                        (*v).sx = src.x;
                        (*v).sy = src.y;
                        (*v).sz = depth(src.z);
                        (*v).rhw = src.z;
                        *model().offset(j as isize) = *model().offset((j - d) as isize);
                        let c = &*rgb().offset((j - d) as isize);
                        (*v).color = rgba(c[0], c[1], c[2], rd::<i32>(light, LD_UNK08));
                        (*v).tu = *uv;
                        (*v).tv = *uv.add(1);
                    }
                    j += 1;
                    v = v.add(1);
                    uv = uv.add(2);
                    continue;
                }
                skin_vertex(Backend::D3d, sm, j, verts, normals);
                copy_model(j);
                let vz = project_x(Backend::D3d, j);
                let p = &mut *positions().offset(j as isize);
                p.z = vz as f32;
                (*v).specular[3] = fog_alpha(p.z) as u8;
                let rz = 1.0 / w(p.z);
                p.z = rz as f32;
                screen_x(p, rz);
                screen_y_zy(p);
                *done().offset(j as isize) = 1;
                if !(fabsf(p.x) < 2048.0 && fabsf(p.y) < 2048.0 && p.z >= 0.0) {
                    *done().offset(j as isize) = 0;
                    j += 1;
                    v = v.add(1);
                    uv = uv.add(2);
                    continue;
                }
                if !instance().is_null() {
                    ca_mesh_cb_normalize(normals_buf().offset(j as isize));
                }
                let c = rgb().offset(j as isize) as *mut u8;
                ca_mesh_cb_shade(c, c.add(1), c.add(2), model().offset(j as isize), normals_buf().offset(j as isize),
                                 true, false, CA_SHADE_UNUSED_255);
                if tint_enabled() == 1 {
                    apply_tint(c);
                }
                let p = &*positions().offset(j as isize);
                (*v).sx = p.x;
                (*v).sy = p.y;
                (*v).sz = depth(p.z);
                (*v).rhw = p.z;
                (*v).color = rgba(*c, *c.add(1), *c.add(2), rd::<i32>(light, LD_UNK08));
                (*v).tu = *uv;
                (*v).tv = *uv.add(1);
                j += 1;
                v = v.add(1);
                uv = uv.add(2);
            }
            ca_mesh_cb_vb_unlock();

            let tris = sub(sm, 3) as usize as *const Tri;
            let mut num_indices: i32 = 0;
            let idx = indices();
            for t in 0..(*sm).size1 as i32 {
                let tri = tris.offset(t as isize);
                if !tri_visible(tri, hide) {
                    continue;
                }
                if num_indices + 3 > CA_MAX_MESH_VERTS {
                    count(E_INDICES_RANGE);
                }
                *idx.offset(num_indices as isize) = (*tri).v[0] as u16;
                *idx.offset((num_indices + 1) as isize) = (*tri).v[1] as u16;
                *idx.offset((num_indices + 2) as isize) = (*tri).v[2] as u16;
                num_indices += 3;
            }
            if num_indices != 0 {
                ca_mesh_cb_d3d_draw(vb_pos, (*sm).size0 as i32, idx, num_indices);
                if tint_enabled() == 1 {
                    ca_mesh_cb_d3d_set_state(1);
                    ca_mesh_cb_d3d_draw(vb_pos, (*sm).size0 as i32, idx, num_indices);
                    ca_mesh_cb_d3d_set_state(0);
                }
                if vfx_render_bitmap >= 0 {
                    ca_mesh_cb_d3d_tcache_set(0, vfx_render_bitmap, 0, &mut us, &mut vs, true);
                    ca_mesh_cb_vb_lock(0x821, &mut vb_data);
                    let tint = light.add(LD_TINT);
                    let c = rgba(*tint, *tint.add(1), *tint.add(2), vfx_render_alpha as i32);
                    let n = (*sm).size0 as i32;
                    for j in 0..n {
                        (*vb_data.offset((vb_pos + j) as isize)).color = c;
                    }
                    ca_mesh_cb_vb_unlock();
                    ca_mesh_cb_d3d_draw(vb_pos, (*sm).size0 as i32, idx, num_indices);
                }
            }
            vb_pos += (*sm).size0 as i32;
        }
        d3d_vertex_buffer_pos = vb_pos;
        ca_mesh_cb_lights_pop_selection();
        ca_mesh_cb_stop_instance();
    }

    // ---- 0x50cd00 gr_opengl_render_character_mesh (gr_opengl_render_character_mesh_gl in this build) -------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_opengl_render(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix,
                                                     light: *mut u8, _a5: i32, has_instance: i32, _a7: i32, _a8: i32) {
        count(F_OPENGL);
        opengl_render(mesh, pos, orient, light, has_instance);
    }

    unsafe fn opengl_render(mesh: *mut Vim, pos: *mut V3, orient: *mut Matrix, light: *mut u8, has_instance: i32) {
        if mesh.is_null() {
            return;
        }
        let hide = hide_mask(light);
        open_instance(mesh, pos, orient);
        ca_mesh_cb_gl_setup();
        let mut i = 0;
        while i < (*mesh).num_submeshes as i32 {
            let sm = submesh(mesh, i);
            i += 1;
            if (*sm).size1 == 0 || (*sm).unk18 < 0 {
                continue;
            }
            ca_mesh_cb_gl_set_bitmap(texture(mesh, light, (*sm).unk18), 0);
            let mut verts = sub(sm, 0) as usize as *mut V3;
            let normals = sub(sm, 1) as usize as *mut V3;
            morph_if_needed(sm, has_instance, &mut verts);
            let uv = sub(sm, 2) as usize as *const f32;
            let dup = sub(sm, 4) as usize as *const i16;
            let n0 = (*sm).size0 as i32;
            count_verts(n0);
            for j in 0..n0 {
                let wv: f32;
                let dj = *dup.offset(j as isize);
                let col = gl_colors().offset(j as isize);
                if dj >= 0 {
                    let d = dj as i32;
                    seam(j, d);
                    *done().offset(j as isize) = *done().offset((j - d) as isize);
                    if *done().offset(j as isize) == 0 {
                        continue;
                    }
                    *model().offset(j as isize) = *model().offset((j - d) as isize);
                    *positions().offset(j as isize) = *positions().offset((j - d) as isize);
                    (*col)[3] = rd::<i32>(light, LD_UNK08) as u8;
                    let src = gl_colors().offset((j - d) as isize);
                    (*col)[0] = (*src)[0];
                    (*col)[1] = (*src)[1];
                    (*col)[2] = (*src)[2];
                    wv = (*gl_tex().offset((j - d) as isize))[3];
                } else {
                    skin_vertex(Backend::OpenGl, sm, j, verts, normals);
                    copy_model(j);
                    *done().offset(j as isize) = 1;
                    let vz = project_x(Backend::OpenGl, j);
                    let p = &mut *positions().offset(j as isize);
                    let rz = 1.0 / vz;
                    p.z = rz as f32;
                    screen_x(p, rz);
                    p.y = ((1.0 - w(p.y) * w(p.z)) * w(gr_projection_ymul) + scr::<i32>(SC_OFFSET_Y) as f64) as f32;
                    if p.z < 0.0 {
                        *done().offset(j as isize) = 0;
                        continue;
                    }
                    if !instance().is_null() {
                        ca_mesh_cb_normalize(normals_buf().offset(j as isize));
                    }
                    let c = col as *mut u8;
                    ca_mesh_cb_shade(c, c.add(1), c.add(2), model().offset(j as isize), normals_buf().offset(j as isize),
                                     true, false, CA_SHADE_UNUSED_255);
                    (*col)[3] = rd::<i32>(light, LD_UNK08) as u8;
                    if tint_enabled() == 1 {
                        apply_tint(c);
                    }
                    let p = &mut *positions().offset(j as isize);
                    wv = p.z;
                    p.z = (1.0 / w(wv)) as f32;
                    // gr_vertex_depth: gr_calc_depth(1.0f / v->z), its argument rounded.
                    p.z = depth((1.0 / w(p.z)) as f32);
                }
                let tc = gl_tex().offset(j as isize);
                (*tc)[2] = 0.0;
                (*tc)[3] = wv;
                (*tc)[0] = (w(wv) * w(*uv.offset((j * 2) as isize))) as f32;
                (*tc)[1] = (w(wv) * w(*uv.offset((j * 2 + 1) as isize))) as f32;
            }

            let tris = sub(sm, 3) as usize as *const Tri;
            let idx = indices();
            let mut num_tris: i32 = 0;
            for t in 0..(*sm).size1 as i32 {
                let tri = tris.offset(t as isize);
                if !tri_visible(tri, hide) {
                    continue;
                }
                if num_tris * 3 + 3 > CA_MAX_MESH_VERTS {
                    count(E_INDICES_RANGE);
                }
                *idx.offset((num_tris * 3) as isize) = (*tri).v[0] as u16;
                *idx.offset((num_tris * 3 + 1) as isize) = (*tri).v[1] as u16;
                *idx.offset((num_tris * 3 + 2) as isize) = (*tri).v[2] as u16;
                num_tris += 1;
            }
            ca_mesh_cb_gl_draw(num_tris * 3);
            if vfx_render_bitmap >= 0 {
                ca_mesh_cb_gl_set_bitmap(vfx_render_bitmap, 0);
                let n = (*sm).size0 as i32;
                if n > 0 {
                    let tint = light.add(LD_TINT);
                    let (r, g, b) = (*tint, *tint.add(1), *tint.add(2));
                    for j in 0..n {
                        let c = gl_colors().offset(j as isize);
                        (*c)[0] = r;
                        (*c)[1] = g;
                        (*c)[2] = b;
                        (*c)[3] = vfx_render_alpha;
                    }
                }
                ca_mesh_cb_gl_draw(num_tris * 3);
            }
        }
        ca_mesh_cb_lights_pop_selection();
        ca_mesh_cb_stop_instance();
    }

    // ---- 0x50d6c0 .. 0x50d7d0: the render state -----------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_set_instance(character: *mut u8, inst: *mut u8) {
        count(F_SET_INSTANCE);
        ca_render_character = character;
        ca_render_instance = inst;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_set_mesh(mesh: *mut c_void) {
        count(F_SET_MESH);
        ca_render_current_mesh = mesh as *mut Vim;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_render_mesh(pos: *mut V3, orient: *mut Matrix, light: *mut u8) {
        count(F_RENDER_MESH);
        let mesh = ca_render_current_mesh;
        if mesh.is_null() {
            return;
        }
        // gr_get_point_fog_value (inline): the view-space z of the point, then gr_get_fog_value.
        let value: i32 = rd(light, LD_UNK08);
        let mut v = V3 { x: (*pos).x - gr_view_pos.x, y: (*pos).y - gr_view_pos.y, z: (*pos).z - gr_view_pos.z };
        ca_mesh_cb_rotate(&mut v, addr_of!(gr_view_matrix));
        let z = v.z;
        let fog = if scr::<u8>(SC_FOG_ENABLED) == 1 && z > scr::<f32>(SC_FOG_A_NEAR) {
            let f = float_max(0.0, ((w(scr::<f32>(SC_FOG_A_FAR)) - w(z)) * w(scr::<f32>(SC_FOG_A_INV))) as f32);
            cvtt(w(f) * value as f64)
        } else {
            value
        };
        (light.add(LD_UNK08) as *mut i32).write_unaligned(fog);
        let has = (!ca_render_instance.is_null()) as i32;
        match scr::<i32>(SC_MODE) {
            GR_DIRECT3D => d3d_render(mesh, pos, orient, light, has),
            GR_GLIDE => glide_render(mesh, pos, orient, light, has),
            GR_OPENGL => ca_mesh_cb_render_opengl(mesh, pos, orient, light, 1, has, -1, -1),
            _ => {}
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_has_mesh() -> i32 {
        count(F_HAS_MESH);
        (!ca_render_current_mesh.is_null()) as i32
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_set_flags(flags: i32) {
        count(F_SET_FLAGS);
        ca_render_flags = flags;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_ca_mesh_stub_ret() {
        count(F_STUB_RET);
    }

    // The difftest's negative control and the glue's report read these.
    #[no_mangle]
    pub static rs_ca_mesh_event_base: i32 = F_COUNT as i32;
}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn inv_255_is_the_binarys_float() {
        assert_eq!(INV_255_F.to_bits(), 0x3b808081);
    }
    #[test]
    fn clamp_and_max() {
        assert_eq!(clamp_float(-1.0, 0.0, 255.0), 0.0);
        assert_eq!(clamp_float(300.0, 0.0, 255.0), 255.0);
        assert_eq!(clamp_float(f32::NAN, 0.0, 255.0).is_nan(), true);
        assert_eq!(float_max(0.0, -0.5), 0.0);
        assert!(float_max(0.0, f32::NAN).is_nan());
    }
    #[test]
    fn tint() {
        // (255 + 255 + 255) * 0.75 = 573.75, clamped to 255.
        assert_eq!(tint_grey(255, 255, 255), 255.0);
        assert_eq!(tint_grey(10, 20, 30), 45.0);
        assert_eq!(tint_byte(0.5, 45.0), 22);
    }
    #[test]
    fn rgba_shifts_out_high_alpha_bits() {
        assert_eq!(rgba(1, 2, 3, 0x1ff), 0xff010203);
    }
    #[test]
    fn depth_clamps() {
        assert_eq!(calc_depth(0.0001, 0.2, 0.998, 1.0e6), 0.998);
        assert!(calc_depth(0.0001, 0.2, 0.998, 10.0) < 0.001);
    }
}
