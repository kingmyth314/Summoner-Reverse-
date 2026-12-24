//! What is left of modern/rust_traces_a.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_traces_a`): the hooks of [Debug] ScreenTrace, GrTrace and PixTrace. The C++ asked `ta_rust_traces()` which side writes; a
//! retired build has one side (m == 1), so what stands here is the branch `m == 1`. The comment above each body is the C++ line.
#![allow(clashing_extern_declarations, non_upper_case_globals)]
use core::ffi::{c_char, c_int, c_void};
#[path = "tables_traces_a.rs"]
mod tables; // rs_traces_a_fields, rs_traces_a_field_count

type DrawHook = unsafe extern "C" fn(c_char, c_int, *const c_char, *const c_int, c_int, *const f32, c_int, *const u32);

/// `void (*exp_ui_draw_hook)(char kind, int bm, const char *text, const int *iv, int ni, const float *fv, int nf, const gr::Mode *mode);`
#[no_mangle]
pub static mut exp_ui_draw_hook: Option<DrawHook> = None;
/// `int grt_on = -1;`
#[no_mangle]
pub static mut grt_on: c_int = -1;
/// `int grt_depth;`
#[no_mangle]
pub static mut grt_depth: c_int = 0;
/// `int st_snap_state_cur;`
#[no_mangle]
pub static mut st_snap_state_cur: c_int = 0;
/// `bool st_snap_state_pending;`
#[no_mangle]
pub static mut st_snap_state_pending: bool = false;

extern "C" {
    #[link_name = "_Z10modern_logPKcz"]
    fn modern_log(fmt: *const c_char, ...);
    static gameseq_state_cur: c_int;
    static gameseq_state_pending: u8;
    static credits_timer: c_int; // RealtimeTimer: its value
    fn rs_screen_trace_frame();
    fn rs_screen_trace_draws_on() -> c_int;
    fn rs_screen_trace_draw(kind: c_char, bm: c_int, text: *const c_char, iv: *const c_int, ni: c_int, fv: *const f32, nf: c_int,
                            mode: *const u32);
    fn gl_trace_frame();
    fn rs_gr_trace_frame();
    fn rs_gr_trace_on() -> c_int;
    fn rs_pix_trace_wanted() -> c_int;
    fn rs_pix_trace_picture(px: *const u8, w: c_int, h: c_int, bottom_up: c_int, renderer: *const c_char);
    fn rs_pix_trace_gl(w: c_int, h: c_int);
    fn rs_bitmaps_get_current_frame(bm: c_int) -> c_int;
    fn rs_bitmaps_handle_to_index(bm: c_int) -> c_int;
    fn rs_mem_time_rt_valid(t: *const c_int) -> bool;
    fn rs_host_display_host() -> c_int;
    fn rs_host_display_log(msg: *const c_char);
    fn rs_grt_simple(kind: c_int);
    fn rs_grt_bm_call(kind: c_int, bm: c_int);
    fn rs_grt_tcache_set(bm: c_int, stage: c_int);
    fn rs_grt_set_mode(mode: u32);
    fn rs_grt_page_in(bm: c_int, stage: c_int);
    fn rs_grt_set_bitmap(mode: u32, bm: c_int, stage: c_int);
    fn rs_grt_apply_tint(rgb: *const u8);
    fn rs_grt_bitmap(bm: c_int, x: c_int, y: c_int, w: c_int, h: c_int, sx: c_int, sy: c_int, sw: c_int, sh: c_int, mode: u32);
    fn rs_grt_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
    fn rs_grt_line_3d(v1: *const u8, v2: *const u8, mode: u32);
    fn rs_grt_tmapper(nv: c_int, verts: *const *const u8, mode: u32);
    fn rs_grt_read_back(x: c_int, y: c_int, w: c_int, h: c_int);
    fn rs_grt_set_fog(set_range: c_int);
    fn rs_grt_set_aa(on: c_int);
    fn rs_grt_level(l: *const u8, alpha: c_int, num_lights: u32, lights: *const *const u8);
    fn rs_grt_mesh(mesh: *const u8, pos: *const u8, orient: *const u8, light: *const u8, a5: c_int, has_instance: c_int, a7: c_int,
                   a8: c_int);
}

/// `return modern_host() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ta_host() -> c_int {
    (rs_host_display_host() != 0) as c_int
}
/// `modern_log("%s", line);` (cut at 2,047 bytes, as modern_log's buffer)
#[no_mangle]
pub unsafe extern "C" fn ta_log(line: *const c_char) {
    modern_log(c"%s".as_ptr(), line)
}
/// `return gl_shim_mode();`: 0 when there are no C++ shims to replay (modern/gl_shims.cpp, RUST_GL_TRACE_RETIRED)
#[no_mangle]
pub unsafe extern "C" fn ta_gl_shim_mode() -> c_int {
    0
}
/// `return bm_get_current_frame(bm) - bm_handle_to_index(bm);`
#[no_mangle]
pub unsafe extern "C" fn ta_bm_anim_frame(bm: c_int) -> c_int {
    rs_bitmaps_get_current_frame(bm).wrapping_sub(rs_bitmaps_handle_to_index(bm))
}
/// `return credits_timer.valid() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn ta_credits_timer_valid() -> c_int {
    rs_mem_time_rt_valid(&raw const credits_timer) as c_int
}

/// `static bool ta_rs_draws;`
static mut TA_RS_DRAWS: bool = false;
/// `static void ta_draw(..) { .. if (ta_rs_draws) rs_screen_trace_draw(kind, bm, text, iv, ni, fv, nf, (const unsigned *)mode); }`
unsafe extern "C" fn ta_draw(kind: c_char, bm: c_int, text: *const c_char, iv: *const c_int, ni: c_int, fv: *const f32, nf: c_int,
                             mode: *const u32) {
    if TA_RS_DRAWS {
        rs_screen_trace_draw(kind, bm, text, iv, ni, fv, nf, mode)
    }
}
/// `st_snap_state_cur = gameseq_state_cur; st_snap_state_pending = gameseq_state_pending; .. if (m != 0) { rs_screen_trace_frame();
/// ta_rs_draws = rs_screen_trace_draws_on() != 0; } exp_ui_draw_hook = cpp_exp_ui_draw_hook || ta_rs_draws ? ta_draw : NULL;`
#[export_name = "_Z25modern_screen_trace_framev"]
pub unsafe extern "C" fn modern_screen_trace_frame() {
    st_snap_state_cur = (&raw const gameseq_state_cur).read();
    st_snap_state_pending = (&raw const gameseq_state_pending).read() != 0;
    rs_screen_trace_frame();
    TA_RS_DRAWS = rs_screen_trace_draws_on() != 0;
    exp_ui_draw_hook = if TA_RS_DRAWS { Some(ta_draw) } else { None };
}
/// `else gl_trace_frame(); if (m != 0) { rs_gr_trace_frame(); if (m == 1) grt_on = rs_gr_trace_on(); }`
#[export_name = "_Z21modern_gr_trace_framev"]
pub unsafe extern "C" fn modern_gr_trace_frame() {
    gl_trace_frame();
    rs_gr_trace_frame();
    grt_on = rs_gr_trace_on();
}

/// `static bool ta_pix_rs;`: this picture is wanted by the Rust writer
static mut TA_PIX_RS: bool = false;
/// `ta_pix_rs = m != 0 && rs_pix_trace_wanted() != 0; return ta_pix_cpp || ta_pix_rs;`
#[export_name = "_Z23modern_pix_trace_wantedv"]
pub unsafe extern "C" fn modern_pix_trace_wanted() -> bool {
    TA_PIX_RS = rs_pix_trace_wanted() != 0;
    TA_PIX_RS
}
/// `if (ta_pix_rs) rs_pix_trace_picture(px, w, h, bottom_up ? 1 : 0, renderer);`
#[export_name = "_Z24modern_pix_trace_picturePKhiibPKc"]
pub unsafe extern "C" fn modern_pix_trace_picture(px: *const u8, w: c_int, h: c_int, bottom_up: bool, renderer: *const c_char) {
    if TA_PIX_RS {
        rs_pix_trace_picture(px, w, h, bottom_up as c_int, renderer)
    }
}
/// `if (ta_pix_rs) rs_pix_trace_gl(w, h);`
#[export_name = "_Z19modern_pix_trace_glii"]
pub unsafe extern "C" fn modern_pix_trace_gl(w: c_int, h: c_int) {
    if TA_PIX_RS {
        rs_pix_trace_gl(w, h)
    }
}

// ---- GrTrace's hooks ------------------------------------------------------------------------------------------------------------
/// `#define GRT_SIDES(cpp_call, rs_call) { .. if (m != 0) { rs_call; if (m == 1) grt_on = rs_gr_trace_on(); } }`
macro_rules! grt {
    ($sym:literal, $f:ident($($a:ident: $t:ty),*), $e:expr) => {
        #[doc = concat!("`void ", stringify!($f), "(..) GRT_SIDES(.., ", stringify!($e), ")`")]
        #[export_name = $sym]
        pub unsafe extern "C" fn $f($($a: $t),*) {
            $e;
            grt_on = rs_gr_trace_on();
        }
    };
}
// The kinds: rust_traces_a.cpp's `enum { K_STATE, K_TCACHE_CLOSE, .. K_MESH }`, numbered from 0.
grt!("_Z26grt_gr_opengl_tcache_closev", grt_tcache_close(), rs_grt_simple(1));
grt!("_Z26grt_gr_opengl_texture_initv", grt_texture_init(), rs_grt_simple(2));
grt!("_Z26grt_gr_opengl_tcache_flushv", grt_tcache_flush(), rs_grt_simple(3));
grt!("_Z26grt_gr_opengl_tcache_framev", grt_tcache_frame(), rs_grt_simple(4));
grt!("_Z24grt_gr_opengl_tcache_setiPfS_i", grt_tcache_set(bm: c_int, _u: *mut f32, _v: *mut f32, stage: c_int), rs_grt_tcache_set(bm, stage));
grt!("_Z32grt_gr_opengl_mark_texture_dirtyi", grt_mark_texture_dirty(bm: c_int), rs_grt_bm_call(6, bm));
grt!("_Z25grt_gr_opengl_tcache_freei", grt_tcache_free(bm: c_int), rs_grt_bm_call(7, bm));
grt!("_Z30grt_gr_opengl_get_current_modev", grt_get_current_mode(), rs_grt_simple(8));
grt!("_Z22grt_gr_opengl_set_modeN2gr4ModeE", grt_set_mode(mode: u32), rs_grt_set_mode(mode));
grt!("_Z21grt_gr_opengl_page_inii", grt_page_in(bm: c_int, stage: c_int), rs_grt_page_in(bm, stage));
grt!("_Z24grt_gr_opengl_set_bitmapN2gr4ModeEii", grt_set_bitmap(mode: u32, bm: c_int, stage: c_int), rs_grt_set_bitmap(mode, bm, stage));
grt!("_Z19grt_gr_opengl_closev", grt_close(), rs_grt_simple(12));
grt!("_Z18grt_gr_opengl_flipv", grt_flip(), rs_grt_simple(13));
grt!("_Z19grt_gr_opengl_clearv", grt_clear(), rs_grt_simple(14));
grt!("_Z27grt_gr_opengl_zbuffer_clearv", grt_zbuffer_clear(), rs_grt_simple(15));
grt!("_Z26grt_gr_opengl_set_viewportv", grt_set_viewport(), rs_grt_simple(16));
grt!("_Z24grt_gr_opengl_apply_tintPh", grt_apply_tint(rgb: *mut u8), rs_grt_apply_tint(rgb));
grt!("_Z20grt_gr_opengl_bitmapiiiiiiiiiN2gr4ModeE",
     grt_bitmap(bm: c_int, x: c_int, y: c_int, w: c_int, h: c_int, sx: c_int, sy: c_int, sw: c_int, sh: c_int, mode: u32),
     rs_grt_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode));
grt!("_Z23grt_gr_opengl_set_colorv", grt_set_color(), rs_grt_simple(19));
grt!("_Z18grt_gr_opengl_lineffffN2gr4ModeE", grt_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32), rs_grt_line(x1, y1, x2, y2, mode));
grt!("_Z21grt_gr_opengl_line_3dP9gr_vertexS0_N2gr4ModeE", grt_line_3d(v1: *const u8, v2: *const u8, mode: u32), rs_grt_line_3d(v1, v2, mode));
grt!("_Z21grt_gr_opengl_tmapperiPP9gr_vertexN2gr4ModeE", grt_tmapper(nv: c_int, verts: *const *const u8, mode: u32), rs_grt_tmapper(nv, verts, mode));
grt!("_Z29grt_gr_opengl_read_backbufferiiiiPh", grt_read_backbuffer(x: c_int, y: c_int, w: c_int, h: c_int, _buf: *mut u8), rs_grt_read_back(x, y, w, h));
grt!("_Z21grt_gr_opengl_set_fogi", grt_set_fog(set_range: c_int), rs_grt_set_fog(set_range));
grt!("_Z27grt_gr_opengl_set_antialiasb", grt_set_antialias(on: bool), rs_grt_set_aa(on as c_int));
grt!("_Z26grt_gr_opengl_init_contextP6HWND__", grt_init_context(_h: *mut c_void), rs_grt_simple(26));
grt!("_Z18grt_gr_opengl_initP6HWND__", grt_init(_h: *mut c_void), rs_grt_simple(27));
grt!("_Z25grt_levelrender_draw_listP4lobjijPP14attached_light",
     grt_draw_list(l: *const u8, alpha: c_int, num_lights: u32, lights: *const *const u8), rs_grt_level(l, alpha, num_lights, lights));
grt!("_Z35grt_gr_opengl_render_character_meshP3vimP7vector3P6matrixP13gr_light_desciiii",
     grt_mesh(mesh: *const u8, pos: *const u8, orient: *const u8, light: *const u8, a5: c_int, has_instance: c_int, a7: c_int, a8: c_int),
     rs_grt_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8));
