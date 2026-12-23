//! modern/vk_dispatch.cpp in Rust: the OpenGL back end's entry points (the game's names, C++-mangled: the C++ units and the
//! game's Rust glue call them), sent to the Vulkan back end while it is active, else to the OpenGL back end's <name>_gl.
//! Each first gives its arguments to [Debug] GrTrace's grt_<name> at the outermost call only (grt_depth), as the C++'s GRT.
//! [Debug] RustHost=0 sends each to the C++ (cpp_<name>, which traces itself).
use super::ffi::*;
use super::{draw, scene_level, scene_mesh, tcache};
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut};

/// vk_dispatch.cpp's modern_vk_active (declared in include/modern/vk.h): the Vulkan back end is in use.
#[no_mangle]
pub static mut modern_vk_active: bool = false;
static mut DECIDED: bool = false;

// vk_device.cpp's (vk_a; include/modern/vk.h, C names).
extern "C" {
    fn vk_init(hwnd: *mut c_void) -> bool;
    fn vk_init_context(hwnd: *mut c_void);
    fn vk_gr_init(hwnd: *mut c_void);
    fn vk_gr_opengl_close();
    fn vk_gr_opengl_flip();
}

/// _stricmp of two NUL-terminated strings, ASCII (the C runtime's in the "C" locale).
unsafe fn stricmp(a: *const c_char, b: *const c_char) -> i32 {
    let mut i = 0;
    loop {
        let x = (*a.add(i) as u8).to_ascii_lowercase();
        let y = (*b.add(i) as u8).to_ascii_lowercase();
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
        i += 1;
    }
}

/// The first call into the back end, with the game's window: Vulkan if it is asked for and starts.
unsafe fn decide(hwnd: *mut c_void) {
    if DECIDED {
        return;
    }
    DECIDED = true;
    let mut r = [0 as c_char; 32];
    modern_ini_str(cs!("Display"), cs!("Renderer"), cs!("OpenGL"), r.as_mut_ptr(), 32);
    if stricmp(r.as_ptr(), cs!("Vulkan")) != 0 {
        return;
    }
    let on = vk_init(hwnd);
    *addr_of_mut!(modern_vk_active) = on;
    modern_log(if on { cs!("renderer: Vulkan started") } else { cs!("renderer: Vulkan did not start; using OpenGL") });
}

#[inline(always)]
unsafe fn active() -> bool {
    *addr_of!(modern_vk_active)
}
#[inline(always)]
unsafe fn trace_now() -> bool {
    *addr_of!(grt_on) != 0 && *addr_of!(grt_depth) == 0
}
#[inline(always)]
unsafe fn enter() {
    *addr_of_mut!(grt_depth) += 1;
}
#[inline(always)]
unsafe fn leave() {
    *addr_of_mut!(grt_depth) -= 1;
}

/// One entry point: its C++ name, the C++ reference's (cpp_), [Debug] GrTrace's and the OpenGL back end's names; the
/// Vulkan body.
macro_rules! entry {
    ($sym:literal, $cpp:literal, $grt:literal, $gl:literal, fn $f:ident($($a:ident: $t:ty),*) $(-> $r:ty)? => $vk:expr) => {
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
            extern "C" {
                #[link_name = $grt]
                fn grt($($a: $t),*);
                #[link_name = $gl]
                fn gl($($a: $t),*) $(-> $r)?;
            }
            if trace_now() {
                grt($($a),*);
            }
            enter();
            let r = if active() { $vk } else { gl($($a),*) };
            leave();
            r
        }
    };
}

/// The two that choose the back end: GrTrace first, then the decision, then the call (vk_dispatch.cpp).
macro_rules! init_entry {
    ($sym:literal, $cpp:literal, $grt:literal, $gl:literal, fn $f:ident => $vk:ident) => {
        #[export_name = $sym]
        pub unsafe extern "C" fn $f(hwnd: *mut c_void) {
            #[cfg(not(feature = "retired_host_vk_draw"))]
            if crate::glue::rust_host() == 0 {
                extern "C" {
                    #[link_name = $cpp]
                    fn cpp(hwnd: *mut c_void);
                }
                return cpp(hwnd);
            }
            extern "C" {
                #[link_name = $grt]
                fn grt(hwnd: *mut c_void);
                #[link_name = $gl]
                fn gl(hwnd: *mut c_void);
            }
            if trace_now() {
                grt(hwnd);
            }
            enter();
            decide(hwnd);
            if active() {
                $vk(hwnd)
            } else {
                gl(hwnd)
            }
            leave();
        }
    };
}
init_entry!("_Z22gr_opengl_init_contextP6HWND__", "_Z26cpp_gr_opengl_init_contextP6HWND__", "_Z26grt_gr_opengl_init_contextP6HWND__",
            "_Z25gr_opengl_init_context_glP6HWND__", fn gr_opengl_init_context => vk_init_context);
init_entry!("_Z14gr_opengl_initP6HWND__", "_Z18cpp_gr_opengl_initP6HWND__", "_Z18grt_gr_opengl_initP6HWND__",
            "_Z17gr_opengl_init_glP6HWND__", fn gr_opengl_init => vk_gr_init);
entry!("_Z22gr_opengl_tcache_closev", "_Z26cpp_gr_opengl_tcache_closev", "_Z26grt_gr_opengl_tcache_closev",
       "_Z25gr_opengl_tcache_close_glv", fn gr_opengl_tcache_close() => { tcache::tcache_close() });
entry!("_Z22gr_opengl_texture_initv", "_Z26cpp_gr_opengl_texture_initv", "_Z26grt_gr_opengl_texture_initv",
       "_Z25gr_opengl_texture_init_glv", fn gr_opengl_texture_init() => { tcache::texture_init() });
entry!("_Z22gr_opengl_tcache_flushv", "_Z26cpp_gr_opengl_tcache_flushv", "_Z26grt_gr_opengl_tcache_flushv",
       "_Z25gr_opengl_tcache_flush_glv", fn gr_opengl_tcache_flush() => { tcache::tcache_flush() });
entry!("_Z22gr_opengl_tcache_framev", "_Z26cpp_gr_opengl_tcache_framev", "_Z26grt_gr_opengl_tcache_framev",
       "_Z25gr_opengl_tcache_frame_glv", fn gr_opengl_tcache_frame() => { tcache::tcache_frame() });
entry!("_Z20gr_opengl_tcache_setiPfS_i", "_Z24cpp_gr_opengl_tcache_setiPfS_i", "_Z24grt_gr_opengl_tcache_setiPfS_i",
       "_Z23gr_opengl_tcache_set_gliPfS_i", fn gr_opengl_tcache_set(bm: i32, us: *mut f32, vs: *mut f32, stage: i32) -> i32
       => { tcache::tcache_set(bm, us, vs, stage) });
entry!("_Z28gr_opengl_mark_texture_dirtyi", "_Z32cpp_gr_opengl_mark_texture_dirtyi", "_Z32grt_gr_opengl_mark_texture_dirtyi",
       "_Z31gr_opengl_mark_texture_dirty_gli", fn gr_opengl_mark_texture_dirty(bm: i32) => { tcache::mark_texture_dirty(bm) });
entry!("_Z21gr_opengl_tcache_freei", "_Z25cpp_gr_opengl_tcache_freei", "_Z25grt_gr_opengl_tcache_freei",
       "_Z24gr_opengl_tcache_free_gli", fn gr_opengl_tcache_free(bm: i32) => { tcache::tcache_free(bm) });
entry!("_Z26gr_opengl_get_current_modev", "_Z30cpp_gr_opengl_get_current_modev", "_Z30grt_gr_opengl_get_current_modev",
       "_Z29gr_opengl_get_current_mode_glv", fn gr_opengl_get_current_mode() -> *mut u32 => { draw::get_current_mode() });
entry!("_Z18gr_opengl_set_modeN2gr4ModeE", "_Z22cpp_gr_opengl_set_modeN2gr4ModeE", "_Z22grt_gr_opengl_set_modeN2gr4ModeE",
       "_Z21gr_opengl_set_mode_glN2gr4ModeE", fn gr_opengl_set_mode(mode: u32) => { draw::set_mode(mode) });
entry!("_Z17gr_opengl_page_inii", "_Z21cpp_gr_opengl_page_inii", "_Z21grt_gr_opengl_page_inii",
       "_Z20gr_opengl_page_in_glii", fn gr_opengl_page_in(bm: i32, stage: i32) => { draw::page_in(bm, stage) });
entry!("_Z20gr_opengl_set_bitmapN2gr4ModeEii", "_Z24cpp_gr_opengl_set_bitmapN2gr4ModeEii", "_Z24grt_gr_opengl_set_bitmapN2gr4ModeEii",
       "_Z23gr_opengl_set_bitmap_glN2gr4ModeEii", fn gr_opengl_set_bitmap(mode: u32, bm: i32, stage: i32)
       => { draw::set_bitmap(mode, bm, stage) });
entry!("_Z15gr_opengl_closev", "_Z19cpp_gr_opengl_closev", "_Z19grt_gr_opengl_closev",
       "_Z18gr_opengl_close_glv", fn gr_opengl_close() => { vk_gr_opengl_close() });
entry!("_Z14gr_opengl_flipv", "_Z18cpp_gr_opengl_flipv", "_Z18grt_gr_opengl_flipv",
       "_Z17gr_opengl_flip_glv", fn gr_opengl_flip() => { vk_gr_opengl_flip() });
entry!("_Z15gr_opengl_clearv", "_Z19cpp_gr_opengl_clearv", "_Z19grt_gr_opengl_clearv",
       "_Z18gr_opengl_clear_glv", fn gr_opengl_clear() => { draw::clear() });
entry!("_Z23gr_opengl_zbuffer_clearv", "_Z27cpp_gr_opengl_zbuffer_clearv", "_Z27grt_gr_opengl_zbuffer_clearv",
       "_Z26gr_opengl_zbuffer_clear_glv", fn gr_opengl_zbuffer_clear() => { draw::zbuffer_clear() });
entry!("_Z22gr_opengl_set_viewportv", "_Z26cpp_gr_opengl_set_viewportv", "_Z26grt_gr_opengl_set_viewportv",
       "_Z25gr_opengl_set_viewport_glv", fn gr_opengl_set_viewport() => { draw::set_viewport() });
entry!("_Z20gr_opengl_apply_tintPh", "_Z24cpp_gr_opengl_apply_tintPh", "_Z24grt_gr_opengl_apply_tintPh",
       "_Z23gr_opengl_apply_tint_glPh", fn gr_opengl_apply_tint(rgb: *mut u8) => { draw::apply_tint(rgb) });
entry!("_Z16gr_opengl_bitmapiiiiiiiiiN2gr4ModeE", "_Z20cpp_gr_opengl_bitmapiiiiiiiiiN2gr4ModeE",
       "_Z20grt_gr_opengl_bitmapiiiiiiiiiN2gr4ModeE", "_Z19gr_opengl_bitmap_gliiiiiiiiiN2gr4ModeE",
       fn gr_opengl_bitmap(bm: i32, x: i32, y: i32, wd: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32)
       => { draw::bitmap(bm, x, y, wd, h, sx, sy, sw, sh, mode) });
entry!("_Z19gr_opengl_set_colorv", "_Z23cpp_gr_opengl_set_colorv", "_Z23grt_gr_opengl_set_colorv",
       "_Z22gr_opengl_set_color_glv", fn gr_opengl_set_color() => { () });
entry!("_Z14gr_opengl_lineffffN2gr4ModeE", "_Z18cpp_gr_opengl_lineffffN2gr4ModeE", "_Z18grt_gr_opengl_lineffffN2gr4ModeE",
       "_Z17gr_opengl_line_glffffN2gr4ModeE", fn gr_opengl_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32)
       => { draw::line_2d(x1, y1, x2, y2, mode) });
entry!("_Z17gr_opengl_line_3dP9gr_vertexS0_N2gr4ModeE", "_Z21cpp_gr_opengl_line_3dP9gr_vertexS0_N2gr4ModeE",
       "_Z21grt_gr_opengl_line_3dP9gr_vertexS0_N2gr4ModeE", "_Z20gr_opengl_line_3d_glP9gr_vertexS0_N2gr4ModeE",
       fn gr_opengl_line_3d(v1: *mut GrVertex, v2: *mut GrVertex, mode: u32) => { draw::line_3d(v1, v2, mode) });
entry!("_Z17gr_opengl_tmapperiPP9gr_vertexN2gr4ModeE", "_Z21cpp_gr_opengl_tmapperiPP9gr_vertexN2gr4ModeE",
       "_Z21grt_gr_opengl_tmapperiPP9gr_vertexN2gr4ModeE", "_Z20gr_opengl_tmapper_gliPP9gr_vertexN2gr4ModeE",
       fn gr_opengl_tmapper(nv: i32, verts: *mut *mut GrVertex, mode: u32) => { draw::tmapper(nv, verts, mode) });
entry!("_Z25gr_opengl_read_backbufferiiiiPh", "_Z29cpp_gr_opengl_read_backbufferiiiiPh", "_Z29grt_gr_opengl_read_backbufferiiiiPh",
       "_Z28gr_opengl_read_backbuffer_gliiiiPh", fn gr_opengl_read_backbuffer(x: i32, y: i32, wd: i32, h: i32, buf: *mut u8) -> i32
       => { draw::read_backbuffer(x, y, wd, h, buf) });
entry!("_Z17gr_opengl_set_fogi", "_Z21cpp_gr_opengl_set_fogi", "_Z21grt_gr_opengl_set_fogi",
       "_Z20gr_opengl_set_fog_gli", fn gr_opengl_set_fog(set_range: i32) => { draw::set_fog(set_range) });
entry!("_Z23gr_opengl_set_antialiasb", "_Z27cpp_gr_opengl_set_antialiasb", "_Z27grt_gr_opengl_set_antialiasb",
       "_Z26gr_opengl_set_antialias_glb", fn gr_opengl_set_antialias(on: bool) => { let _ = on; });
entry!("_Z28levelrender_draw_list_openglP4lobjijPP14attached_light", "_Z32cpp_levelrender_draw_list_openglP4lobjijPP14attached_light",
       "_Z25grt_levelrender_draw_listP4lobjijPP14attached_light", "_Z31levelrender_draw_list_opengl_glP4lobjijPP14attached_light",
       fn levelrender_draw_list_opengl(l: *const Lobj, alpha: i32, num_lights: u32, lights: *mut *mut c_void)
       => { scene_level::draw_list(l, alpha, num_lights, lights) });
entry!("_Z31gr_opengl_render_character_meshP3vimP7vector3P6matrixP13gr_light_desciiii",
       "_Z35cpp_gr_opengl_render_character_meshP3vimP7vector3P6matrixP13gr_light_desciiii",
       "_Z35grt_gr_opengl_render_character_meshP3vimP7vector3P6matrixP13gr_light_desciiii",
       "_Z34gr_opengl_render_character_mesh_glP3vimP7vector3P6matrixP13gr_light_desciiii",
       fn gr_opengl_render_character_mesh(mesh: *mut Vim, pos: *mut V3, orient: *mut Mat, light: *mut u8, a5: i32,
                                          has_instance: i32, a7: i32, a8: i32)
       => { scene_mesh::render(mesh, pos, orient, light, a5, has_instance, a7, a8) });
