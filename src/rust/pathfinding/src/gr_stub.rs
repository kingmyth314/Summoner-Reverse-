//! Round 15 (2026-12-23): Direct3D 7 and Glide are not in the 64-bit game (owner): `[Display] Renderer` and -direct3d select OpenGL
//! (registry.rs, main_loop.rs), so gr_screen.mode is never 0x66 or 0x67 and nothing here is reached. Compiled only with
//! `--retire gr_stub` (feature retired_gr_stub): the C++ of vsdk/gr_direct3d.cpp, vsdk/gr_glide.cpp, vsdk/unnamed_d3d_tcache_0x54bb30.cpp
//! and the two draw lists of game/levelrender.cpp is then left out, and these are the names the rest of the exe still refers to
//! (measured with llvm-nm on the --retire 80 objects). Each logs once and returns 0. Notes: src/rust/notes/mp_shared.md.
//!
//! The arguments and results are declared as the Rust callers of src/rewire/ have them (glue-rewire.mjs --abi-check with the retired features).
use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, Ordering};

extern "C" {
    fn mp_shared_cb_log(text: *const c_char);
    #[cfg_attr(feature = "retired_gr_stub", link_name = "rs_console_saves_process_command")] fn mp_shared_cb_process_command(arg_types: i32);
}

/// The console command whee: it takes a float (and refuses anything else as before); only the Glide back end read it.
#[export_name = "_Z8cmd_wheev"]
pub unsafe extern "C" fn cmd_whee() {
    mp_shared_cb_process_command(0x10); console_stop!(); // ARG_FLOAT
}

macro_rules! stubs {
    ($($f:ident $sym:literal $name:literal ($($t:ty),*) -> $r:ty;)*) => { $(
        #[export_name = $sym]
        pub unsafe extern "C" fn $f($(_: $t),*) -> $r {
            static TOLD: AtomicBool = AtomicBool::new(false);
            if !TOLD.swap(true, Ordering::Relaxed) {
                mp_shared_cb_log(concat!("the 64-bit game has no Direct3D or Glide: ", $name, " called\0").as_ptr() as *const c_char);
            }
            core::mem::zeroed()
        }
    )* };
}
stubs! {
    ddraw_error_string "_Z18ddraw_error_stringl" "ddraw_error_string" (i32) -> *const c_char;
    gr_d3d_bitmap "_Z13gr_d3d_bitmapiiiiiiiiiN2gr4ModeE" "gr_d3d_bitmap" (i32, i32, i32, i32, i32, i32, i32, i32, i32, u32) -> ();
    gr_d3d_clear "_Z12gr_d3d_clearv" "gr_d3d_clear" () -> ();
    gr_d3d_close_thunk "_Z18gr_d3d_close_thunkv" "gr_d3d_close_thunk" () -> ();
    gr_d3d_flip_thunk "_Z17gr_d3d_flip_thunkv" "gr_d3d_flip_thunk" () -> ();
    gr_d3d_flush_pipeline "_Z21gr_d3d_flush_pipelinev" "gr_d3d_flush_pipeline" () -> ();
    gr_d3d_get_video_memory_mb "_Z26gr_d3d_get_video_memory_mbv" "gr_d3d_get_video_memory_mb" () -> i32;
    gr_d3d_init "_Z11gr_d3d_initP6HWND__" "gr_d3d_init" (*mut c_void) -> ();
    gr_d3d_is_mode_supported "_Z24gr_d3d_is_mode_supportedPN2gr4ModeE" "gr_d3d_is_mode_supported" (*mut c_void) -> u8;
    gr_d3d_line_3d "_Z14gr_d3d_line_3dP9gr_vertexS0_N2gr4ModeE" "gr_d3d_line_3d" (*mut c_void, *mut c_void, u32) -> ();
    gr_d3d_line "_Z11gr_d3d_lineffffN2gr4ModeE" "gr_d3d_line" (f32, f32, f32, f32, u32) -> ();
    gr_d3d_page_in "_Z14gr_d3d_page_ini" "gr_d3d_page_in" (i32) -> ();
    gr_d3d_read_backbuffer "_Z22gr_d3d_read_backbufferiiiiPv" "gr_d3d_read_backbuffer" (i32, i32, i32, i32, *mut c_void) -> i32;
    gr_d3d_set_alpha_test "_Z21gr_d3d_set_alpha_testb" "gr_d3d_set_alpha_test" (u8) -> ();
    gr_d3d_set_antialias "_Z20gr_d3d_set_antialiasb" "gr_d3d_set_antialias" (u8) -> ();
    gr_d3d_set_color "_Z16gr_d3d_set_colorv" "gr_d3d_set_color" () -> ();
    gr_d3d_set_default_transforms "_Z29gr_d3d_set_default_transformsP16IDirect3DDevice7f" "gr_d3d_set_default_transforms" (*mut c_void, f32) -> ();
    gr_d3d_set_fog "_Z14gr_d3d_set_fogi" "gr_d3d_set_fog" (i32) -> ();
    gr_d3d_set_gamma "_Z16gr_d3d_set_gammav" "gr_d3d_set_gamma" () -> ();
    gr_d3d_set_state "_Z16gr_d3d_set_stateN2gr4ModeE" "gr_d3d_set_state" (u32) -> ();
    gr_d3d_set_viewport "_Z19gr_d3d_set_viewportv" "gr_d3d_set_viewport" () -> ();
    gr_d3d_set_window "_Z17gr_d3d_set_windowP6HWND__" "gr_d3d_set_window" (*mut c_void) -> ();
    gr_d3d_tmapper_multipass "_Z24gr_d3d_tmapper_multipassiPP19gr_multipass_vertexiP15gr_tmapper_pass" "gr_d3d_tmapper_multipass" (i32, *mut c_void, i32, *mut c_void) -> ();
    gr_d3d_tmapper "_Z14gr_d3d_tmapperiPP9gr_vertexN2gr4ModeE" "gr_d3d_tmapper" (i32, *mut c_void, u32) -> ();
    gr_d3d_zbuffer_clear "_Z20gr_d3d_zbuffer_clearv" "gr_d3d_zbuffer_clear" () -> ();
    gr_glide_bitmap "_Z15gr_glide_bitmapiiiiiiiiiN2gr4ModeE" "gr_glide_bitmap" (i32, i32, i32, i32, i32, i32, i32, i32, i32, u32) -> ();
    gr_glide_clear "_Z14gr_glide_clearv" "gr_glide_clear" () -> ();
    gr_glide_close "_Z14gr_glide_closev" "gr_glide_close" () -> ();
    gr_glide_deactivate "_Z19gr_glide_deactivatev" "gr_glide_deactivate" () -> ();
    gr_glide_finish "_Z15gr_glide_finishv" "gr_glide_finish" () -> ();
    gr_glide_flip "_Z13gr_glide_flipv" "gr_glide_flip" () -> ();
    gr_glide_flush_pipeline "_Z23gr_glide_flush_pipelinev" "gr_glide_flush_pipeline" () -> ();
    gr_glide_get_video_memory_mb "_Z28gr_glide_get_video_memory_mbv" "gr_glide_get_video_memory_mb" () -> i32;
    gr_glide_init "_Z13gr_glide_initP6HWND__" "gr_glide_init" (*mut c_void) -> ();
    gr_glide_is_mode_supported "_Z26gr_glide_is_mode_supportedPN2gr4ModeE" "gr_glide_is_mode_supported" (*mut c_void) -> u8;
    gr_glide_line_3d "_Z16gr_glide_line_3dP9gr_vertexS0_N2gr4ModeE" "gr_glide_line_3d" (*mut c_void, *mut c_void, u32) -> ();
    gr_glide_line "_Z13gr_glide_lineffffN2gr4ModeE" "gr_glide_line" (f32, f32, f32, f32, u32) -> ();
    gr_glide_mark_texture_dirty "_Z27gr_glide_mark_texture_dirtyi" "gr_glide_mark_texture_dirty" (i32) -> ();
    gr_glide_page_in "_Z16gr_glide_page_inii" "gr_glide_page_in" (i32, i32) -> ();
    gr_glide_read_backbuffer "_Z24gr_glide_read_backbufferiiiiPv" "gr_glide_read_backbuffer" (i32, i32, i32, i32, *mut c_void) -> i32;
    gr_glide_set_alpha_test "_Z23gr_glide_set_alpha_testb" "gr_glide_set_alpha_test" (u8) -> ();
    gr_glide_set_antialias "_Z22gr_glide_set_antialiasb" "gr_glide_set_antialias" (u8) -> ();
    gr_glide_set_fog "_Z16gr_glide_set_fogi" "gr_glide_set_fog" (i32) -> ();
    gr_glide_set_gamma "_Z18gr_glide_set_gammav" "gr_glide_set_gamma" () -> ();
    gr_glide_set_mode "_Z17gr_glide_set_modeN2gr4ModeE" "gr_glide_set_mode" (u32) -> ();
    gr_glide_set_viewport "_Z21gr_glide_set_viewportv" "gr_glide_set_viewport" () -> ();
    gr_glide_tcache_flush "_Z21gr_glide_tcache_flushv" "gr_glide_tcache_flush" () -> ();
    gr_glide_tcache_free "_Z20gr_glide_tcache_freei" "gr_glide_tcache_free" (i32) -> ();
    gr_glide_tcache_set "_Z19gr_glide_tcache_setiiiPfS_b" "gr_glide_tcache_set" (i32, i32, i32, *mut c_void, *mut c_void, bool) -> i32;
    gr_glide_tmapper_multitexture "_Z29gr_glide_tmapper_multitextureiPP19gr_multipass_vertexiP15gr_tmapper_pass" "gr_glide_tmapper_multitexture" (i32, *mut c_void, i32, *mut c_void) -> ();
    gr_glide_tmapper "_Z16gr_glide_tmapperiPP9gr_vertexN2gr4ModeE" "gr_glide_tmapper" (i32, *mut c_void, u32) -> ();
    gr_glide_zbuffer_clear "_Z22gr_glide_zbuffer_clearv" "gr_glide_zbuffer_clear" () -> ();
    gr_d3d_mark_texture_dirty "_Z25gr_d3d_mark_texture_dirtyi" "gr_d3d_mark_texture_dirty" (i32) -> ();
    gr_d3d_tcache_flush "_Z19gr_d3d_tcache_flushv" "gr_d3d_tcache_flush" () -> ();
    gr_d3d_tcache_free "_Z18gr_d3d_tcache_freei" "gr_d3d_tcache_free" (i32) -> ();
    gr_d3d_tcache_set "_Z17gr_d3d_tcache_setiiiPfS_b" "gr_d3d_tcache_set" (i32, i32, i32, *mut c_void, *mut c_void, bool) -> i32;
    levelrender_draw_list_glide "_Z27levelrender_draw_list_glideP4lobjijPP14attached_light" "levelrender_draw_list_glide" (*mut c_void, i32, u32, *mut c_void) -> ();
    levelrender_draw_list_d3d "_Z25levelrender_draw_list_d3dP4lobjijPP14attached_light" "levelrender_draw_list_d3d" (*mut c_void, i32, u32, *mut c_void) -> ();
}

/// Called every frame a full-screen interface screen is up, whatever the renderer: they act only on S3 cards under Direct3D
/// (d3d_s3_depth, set by the Direct3D start alone).
#[export_name = "_Z24gr_d3d_invert_depth_testv"]
pub unsafe extern "C" fn gr_d3d_invert_depth_test() {}
#[export_name = "_Z25gr_d3d_restore_depth_testv"]
pub unsafe extern "C" fn gr_d3d_restore_depth_test() {}

// The data other code refers to, with its start values.
macro_rules! data { ($($n:ident: $t:ty = $v:expr;)*) => { $( #[no_mangle] pub static mut $n: $t = $v; )* }; }
data! {
    d3d_back_surface: *mut c_void = core::ptr::null_mut();
    d3d_device: *mut c_void = core::ptr::null_mut();
    d3d_direct3d: *mut c_void = core::ptr::null_mut();
    d3d_vertex_buffer: *mut c_void = core::ptr::null_mut();
    d3d_fog_mode: i32 = 0;
    d3d_s3_depth: bool = false;
    d3d_use_vertex_buffer: bool = false;
    d3d_vertex_buffer_pos: i32 = 0;
    gr_d3d_lock_discard: u32 = 0x2820;
    gr_d3d_lock_nooverwrite: u32 = 0x1820;
    glide_close_on_deactivate: bool = false;
    glide_pending_deactivations: i32 = 0;
    glide_grDrawPlanarPolygon: *const c_void = core::ptr::null();
    glide_grDrawPlanarPolygonVertexList: *const c_void = core::ptr::null();
    glide_grLfbLock: *const c_void = core::ptr::null();
    glide_grLfbUnlock: *const c_void = core::ptr::null();
}
