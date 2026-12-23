//! Round 14 stage 2 (2026-12-22, lane vk_b): the Vulkan back end's drawing half in Rust, with ash (feature host_vk_draw,
//! which turns on host_vulkan): modern/vk_dispatch.cpp, vk_draw.cpp, vk_tcache.cpp, vk_scene_level.cpp, vk_scene_mesh.cpp.
//! Notes: src/rust/notes/vk_host.md (section vk_b). Glue: src/decomp/modern/rust_host_vk_draw.cpp (the layout asserts).
//!
//! The switch (src/rust/notes/host-cnames.md): the Rust defines every public name of the five units (vk_internal.h's and
//! include/modern/vk.h's C names, vk_dispatch's C++-mangled game names), and under [Debug] RustHost=0 each forwards to the C++
//! reference, renamed cpp_<name> under RUST_HOST_VK_DRAW. Inside the lane the Rust calls its own functions directly; across
//! to vk_a's units (vk_device, vk_post) by C name. Under the --retire row host_vk_draw (cargo feature retired_host_vk_draw)
//! there is no C++ to forward to.
//!
//! The data (vk_texture_layout, vk_texture_set, modern_vk_active) is defined here; the C++ declares it extern under the define.
//! Faults (test only) `[Debug] RustVkDrawFault`, read at vk_draw_init: 1 blend pair 3 (SRC_ALPHA, ONE_MINUS_SRC_ALPHA) gets
//! the destination factor ONE (the forwarding only: the pipeline); 2 a level vertex's red and blue swapped at the conversion
//! (the level draw list); 3 the viewport one pixel lower (gr_opengl_set_viewport's mapping).
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments, dangerous_implicit_autorefs, unused_must_use, static_mut_refs)]

/// The PFN_vk* globals of vk_device.cpp (or vk_a's Rust): `vkf!(vkCmdDraw)(args)` calls through the pointer the loader stored
/// (every one is set before the back end's first call; vk_init fails otherwise).
#[cfg(not(test))]
macro_rules! vkf {
    ($name:ident) => {
        unsafe { (*core::ptr::addr_of!(super::shared::pfn::$name)).unwrap_unchecked() }
    };
}

pub mod ffi;
pub mod pure;
#[cfg(not(test))]
pub mod shared;

#[cfg(not(test))]
mod dispatch;
#[cfg(not(test))]
mod draw;
#[cfg(not(test))]
mod scene_level;
#[cfg(not(test))]
mod scene_mesh;
#[cfg(not(test))]
mod tcache;

/// One public C name of vk_internal.h / vk.h: under [Debug] RustHost=0 the C++ reference (cpp_<name>), else the Rust.
#[cfg(not(test))]
macro_rules! host_fn {
    ($sym:literal, $cpp:literal, fn $f:ident($($a:ident: $t:ty),*) $(-> $r:ty)? => $body:expr) => {
        #[export_name = $sym]
        pub unsafe extern "C" fn $f($($a: $t),*) $(-> $r)? {
            #[cfg(not(feature = "retired_host_vk_draw"))]
            if crate::glue::rust_host() == 0 {
                extern "C" {
                    #[link_name = $cpp]
                    fn cpp($($a: $t),*) $(-> $r)?;
                }
                return cpp($($a),*);
            }
            $body
        }
    };
}

#[cfg(not(test))]
mod exports {
    use super::ffi::{GrVertex, Lobj, Mat, Vim, V3};
    use super::{draw, scene_level, scene_mesh, tcache};
    use super::shared::VkVertex;
    use ash::vk;
    use core::ffi::c_void;

    // ---- vk_draw.cpp ----
    host_fn!("vk_draw_init", "cpp_vk_draw_init", fn x_vk_draw_init() -> bool => draw::init());
    host_fn!("vk_draw_close", "cpp_vk_draw_close", fn x_vk_draw_close() => draw::close());
    host_fn!("vk_draw_set_samples", "cpp_vk_draw_set_samples", fn x_vk_draw_set_samples() -> bool => draw::set_samples());
    host_fn!("vk_draw_frame_start", "cpp_vk_draw_frame_start", fn x_vk_draw_frame_start() => draw::frame_start());
    host_fn!("vk_draw", "cpp_vk_draw",
             fn x_vk_draw(prim: i32, v: *const VkVertex, nv: i32, idx: *const u16, nidx: i32) => draw::draw(prim, v, nv, idx, nidx));
    host_fn!("vk_pack_color", "cpp_vk_pack_color",
             fn x_vk_pack_color(rgba: *const u8) -> u32 => super::pure::pack_color(*(rgba as *const [u8; 4])));
    host_fn!("vk_draw_pipeline_layout", "cpp_vk_draw_pipeline_layout",
             fn x_vk_draw_pipeline_layout() -> vk::PipelineLayout => draw::pipeline_layout());
    host_fn!("vk_gr_opengl_get_current_mode", "cpp_vk_gr_opengl_get_current_mode",
             fn x_vk_gr_opengl_get_current_mode() -> *mut u32 => draw::get_current_mode());
    host_fn!("vk_gr_opengl_set_mode", "cpp_vk_gr_opengl_set_mode", fn x_vk_gr_opengl_set_mode(mode: u32) => draw::set_mode(mode));
    host_fn!("vk_gr_opengl_page_in", "cpp_vk_gr_opengl_page_in", fn x_vk_gr_opengl_page_in(bm: i32, stage: i32) => draw::page_in(bm, stage));
    host_fn!("vk_gr_opengl_set_bitmap", "cpp_vk_gr_opengl_set_bitmap",
             fn x_vk_gr_opengl_set_bitmap(mode: u32, bm: i32, stage: i32) => draw::set_bitmap(mode, bm, stage));
    host_fn!("vk_gr_opengl_set_viewport", "cpp_vk_gr_opengl_set_viewport", fn x_vk_gr_opengl_set_viewport() => draw::set_viewport());
    host_fn!("vk_gr_opengl_set_fog", "cpp_vk_gr_opengl_set_fog", fn x_vk_gr_opengl_set_fog(set_range: i32) => draw::set_fog(set_range));
    host_fn!("vk_gr_opengl_apply_tint", "cpp_vk_gr_opengl_apply_tint", fn x_vk_gr_opengl_apply_tint(rgb: *mut u8) => draw::apply_tint(rgb));
    host_fn!("vk_gr_opengl_set_color", "cpp_vk_gr_opengl_set_color", fn x_vk_gr_opengl_set_color() => ());
    host_fn!("vk_gr_opengl_set_antialias", "cpp_vk_gr_opengl_set_antialias", fn x_vk_gr_opengl_set_antialias(on: bool) => {
        let _ = on;
    });
    host_fn!("vk_gr_opengl_clear", "cpp_vk_gr_opengl_clear", fn x_vk_gr_opengl_clear() => draw::clear());
    host_fn!("vk_gr_opengl_zbuffer_clear", "cpp_vk_gr_opengl_zbuffer_clear", fn x_vk_gr_opengl_zbuffer_clear() => draw::zbuffer_clear());
    host_fn!("vk_gr_opengl_bitmap", "cpp_vk_gr_opengl_bitmap",
             fn x_vk_gr_opengl_bitmap(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32)
             => draw::bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode));
    host_fn!("vk_gr_opengl_line", "cpp_vk_gr_opengl_line",
             fn x_vk_gr_opengl_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32) => draw::line_2d(x1, y1, x2, y2, mode));
    host_fn!("vk_gr_opengl_line_3d", "cpp_vk_gr_opengl_line_3d",
             fn x_vk_gr_opengl_line_3d(v1: *mut GrVertex, v2: *mut GrVertex, mode: u32) => draw::line_3d(v1, v2, mode));
    host_fn!("vk_gr_opengl_tmapper", "cpp_vk_gr_opengl_tmapper",
             fn x_vk_gr_opengl_tmapper(nv: i32, verts: *mut *mut GrVertex, mode: u32) => draw::tmapper(nv, verts, mode));
    host_fn!("vk_gr_opengl_read_backbuffer", "cpp_vk_gr_opengl_read_backbuffer",
             fn x_vk_gr_opengl_read_backbuffer(x: i32, y: i32, w: i32, h: i32, buf: *mut u8) -> i32
             => draw::read_backbuffer(x, y, w, h, buf));

    // ---- vk_tcache.cpp ----
    host_fn!("vk_tcache_init", "cpp_vk_tcache_init", fn x_vk_tcache_init() -> bool => tcache::init());
    host_fn!("vk_tcache_close_all", "cpp_vk_tcache_close_all", fn x_vk_tcache_close_all() => tcache::close_all());
    host_fn!("vk_tcache_bound", "cpp_vk_tcache_bound", fn x_vk_tcache_bound(stage: i32) -> i32 => tcache::bound(stage));
    host_fn!("vk_tcache_clamps", "cpp_vk_tcache_clamps", fn x_vk_tcache_clamps(stage: i32) -> bool => tcache::clamps(stage));
    host_fn!("vk_tcache_set_clamp", "cpp_vk_tcache_set_clamp",
             fn x_vk_tcache_set_clamp(stage: i32, clamp: bool) => tcache::set_clamp(stage, clamp));
    host_fn!("vk_tcache_frame_done", "cpp_vk_tcache_frame_done", fn x_vk_tcache_frame_done(frame: i32) => tcache::frame_done(frame));
    host_fn!("vk_tcache_alloc_slot", "cpp_vk_tcache_alloc_slot",
             fn x_vk_tcache_alloc_slot(view: vk::ImageView) -> i32 => tcache::alloc_slot(view));
    host_fn!("vk_tcache_free_slot", "cpp_vk_tcache_free_slot", fn x_vk_tcache_free_slot(slot: i32) => tcache::free_slot(slot));
    host_fn!("vk_gr_opengl_texture_init", "cpp_vk_gr_opengl_texture_init", fn x_vk_gr_opengl_texture_init() => tcache::texture_init());
    host_fn!("vk_gr_opengl_tcache_close", "cpp_vk_gr_opengl_tcache_close", fn x_vk_gr_opengl_tcache_close() => tcache::tcache_close());
    host_fn!("vk_gr_opengl_tcache_flush", "cpp_vk_gr_opengl_tcache_flush", fn x_vk_gr_opengl_tcache_flush() => tcache::tcache_flush());
    host_fn!("vk_gr_opengl_tcache_frame", "cpp_vk_gr_opengl_tcache_frame", fn x_vk_gr_opengl_tcache_frame() => tcache::tcache_frame());
    host_fn!("vk_gr_opengl_tcache_set", "cpp_vk_gr_opengl_tcache_set",
             fn x_vk_gr_opengl_tcache_set(bm: i32, us: *mut f32, vs: *mut f32, stage: i32) -> i32 => tcache::tcache_set(bm, us, vs, stage));
    host_fn!("vk_gr_opengl_mark_texture_dirty", "cpp_vk_gr_opengl_mark_texture_dirty",
             fn x_vk_gr_opengl_mark_texture_dirty(bm: i32) => tcache::mark_texture_dirty(bm));
    host_fn!("vk_gr_opengl_tcache_free", "cpp_vk_gr_opengl_tcache_free", fn x_vk_gr_opengl_tcache_free(bm: i32) => tcache::tcache_free(bm));

    // ---- vk_scene_level.cpp, vk_scene_mesh.cpp ----
    host_fn!("vk_levelrender_draw_list", "cpp_vk_levelrender_draw_list",
             fn x_vk_levelrender_draw_list(l: *const Lobj, alpha: i32, num_lights: u32, lights: *mut *mut c_void)
             => scene_level::draw_list(l, alpha, num_lights, lights));
    host_fn!("vk_render_character_mesh", "cpp_vk_render_character_mesh",
             fn x_vk_render_character_mesh(mesh: *mut Vim, pos: *mut V3, orient: *mut Mat, light: *mut u8, a5: i32,
                                           has_instance: i32, a7: i32, a8: i32)
             => scene_mesh::render(mesh, pos, orient, light, a5, has_instance, a7, a8));
}
