//! experimental/display.cpp: [Experimental] FrameRateCap and VSync, [Display] FieldOfView, and the speed check line of
//! experimental.log. Not the host's display (modern/display.cpp, the display lane).
use super::config::{ini_int, ini_string};
use super::pure;
use super::sys::*;
use super::host_cpp;
use core::ffi::{c_char, c_int, c_void};

/// Read by FrameDone (vsdk/frametime.cpp, and the Rust mem_time through its table): nonzero = carry the millisecond fraction.
#[no_mangle]
pub static mut exp_display_exact_ms: c_int = 0;

const DISPLAY_REPORT_MS: u32 = 5000;

type SwapInterval = unsafe extern "system" fn(c_int) -> i32;
type GetSwapInterval = unsafe extern "system" fn() -> c_int;

static mut CAP_DT: f32 = 0.0; // 0 = no cap set
static mut VSYNC: c_int = 0;
static mut VSYNC_LOOKED_UP: bool = false;
static mut SWAP_INTERVAL: Option<SwapInterval> = None;
static mut GET_SWAP_INTERVAL: Option<GetSwapInterval> = None;
static mut VSYNC_RC: *mut c_void = core::ptr::null_mut();
static mut VSYNC_DC: *mut c_void = core::ptr::null_mut();
static mut REPORT_TICK: u32 = 0;
static mut REPORT_TICKER: c_int = 0;
static mut REPORT_FRAMES: c_int = 0;
static mut MAX_SORTED: c_int = 0;
static mut MAX_OPAQUE: c_int = 0;
static mut MAX_ATTACH: c_int = 0;

unsafe fn renderer_name(mode: c_int) -> *const c_char {
    let m = mode as i64;
    if m == k(K_GR_DIRECT3D) {
        cs!("Direct3D")
    } else if m == k(K_GR_GLIDE) {
        cs!("Glide")
    } else if m == k(K_GR_OPENGL) {
        cs!("OpenGL")
    } else {
        cs!("unknown")
    }
}

/// OpenGL: the swap interval for the current context (looked up once, the first time a context exists).
unsafe fn vsync_apply() {
    let rc = wglGetCurrentContext();
    let dc = wglGetCurrentDC();
    if rc.is_null() || dc.is_null() {
        return;
    }
    if rc == VSYNC_RC && dc == VSYNC_DC {
        return;
    }
    VSYNC_RC = rc;
    VSYNC_DC = dc;
    if !VSYNC_LOOKED_UP {
        VSYNC_LOOKED_UP = true;
        let p = wglGetProcAddress(cs!("wglSwapIntervalEXT"));
        SWAP_INTERVAL = if p.is_null() { None } else { Some(core::mem::transmute::<*mut c_void, SwapInterval>(p)) };
        let q = wglGetProcAddress(cs!("wglGetSwapIntervalEXT"));
        GET_SWAP_INTERVAL = if q.is_null() { None } else { Some(core::mem::transmute::<*mut c_void, GetSwapInterval>(q)) };
        if SWAP_INTERVAL.is_none() {
            exp_log!(cs!("display: VSync: the driver has no wglSwapIntervalEXT"));
        }
    }
    let Some(swap) = SWAP_INTERVAL else { return };
    let ok = swap(1);
    let now = match GET_SWAP_INTERVAL {
        Some(g) => g(),
        None => -1,
    };
    exp_log!(cs!("display: VSync: wglSwapIntervalEXT(1) = %d, interval now %d"), (ok != 0) as c_int, now);
}

/// [Display] FieldOfView: the in-game view's vertical fov scaled once.
unsafe fn fov_init() {
    let mut buf = [0 as c_char; 32];
    ini_string(cs!("Display"), cs!("FieldOfView"), cs!(""), buf.as_mut_ptr(), 32);
    let mut fov = if buf[0] != 0 { atof(buf.as_ptr()) as f32 } else { 0.0 };
    let vfov = ft_interface_view_fov();
    if fov <= 0.0 {
        exp_log!(cs!("display: FieldOfView off (the game's vertical fov %.2f)"), *vfov as f64);
        return;
    }
    if (fov as f64) < pure::DISPLAY_FOV_MIN as f64 || (fov as f64) > pure::DISPLAY_FOV_MAX as f64 {
        let c = pure::display_fov_clamp(fov);
        exp_log!(cs!("display: FieldOfView %.2f is outside %.0f-%.0f; using %.0f"), fov as f64, pure::DISPLAY_FOV_MIN as f64,
                pure::DISPLAY_FOV_MAX as f64, c as f64);
        fov = c;
    }
    let game = *vfov;
    *vfov = pure::display_fov(game, fov, tan, atan);
    exp_log!(cs!("display: FieldOfView %.2f: vertical fov %.2f -> %.2f degrees (draw lists hold %d entries)"), fov as f64, game as f64,
            *vfov as f64, ft_levelrender_list_cap());
}

/// exp_display_init's Rust body.
pub unsafe fn init() {
    fov_init();

    let cap = ini_int(cs!("Experimental"), cs!("FrameRateCap"), 0);
    VSYNC = (ini_int(cs!("Experimental"), cs!("VSync"), 0) != 0) as c_int;

    let minf = ft_min_reported_frametime();
    if cap > 0 {
        let (c, dt) = pure::display_cap(cap);
        if cap < pure::DISPLAY_CAP_MIN {
            exp_log!(cs!("display: FrameRateCap %d is below %d; using %d"), cap, pure::DISPLAY_CAP_MIN, pure::DISPLAY_CAP_MIN);
        } else if cap > pure::DISPLAY_CAP_MAX {
            exp_log!(cs!("display: FrameRateCap %d is above %d; using %d"), cap, pure::DISPLAY_CAP_MAX, pure::DISPLAY_CAP_MAX);
        }
        CAP_DT = dt;
        exp_display_exact_ms = 1;
        exp_log!(cs!("display: FrameRateCap %d (min frame time %.6f s, was %.6f s; max %.3f s kept)"), c, CAP_DT as f64, *minf as f64,
                ft_max_reported_frametime() as f64);
        *minf = CAP_DT;
    } else {
        exp_log!(cs!("display: FrameRateCap off (the game's min frame time %.6f s)"), *minf as f64);
    }

    if VSYNC != 0 {
        if ft_gr_mode() as i64 == k(K_GR_OPENGL) {
            exp_log!(cs!("display: VSync on (OpenGL mode; under Vulkan through VulkanPresent=Auto)"));
            vsync_apply();
        } else {
            exp_log!(cs!("display: VSync is not supported on the %s renderer (only OpenGL); the game's own vsync setting stays in charge"),
                    renderer_name(ft_gr_mode()));
            VSYNC = 0;
        }
    }

    REPORT_TICK = GetTickCount();
    REPORT_TICKER = ft_realtime_ticker();
    REPORT_FRAMES = 0;
}

/// exp_display_frame's Rust body.
pub unsafe fn frame() {
    let minf = ft_min_reported_frametime();
    if CAP_DT != 0.0 && *minf != CAP_DT {
        exp_log!(cs!("display: min frame time was set to %.6f s; FrameRateCap puts back %.6f s"), *minf as f64, CAP_DT as f64);
        *minf = CAP_DT;
    }
    if VSYNC != 0 {
        vsync_apply();
    }

    // The speed check and the draw-list peaks (logging only; nothing here changes the game).
    REPORT_FRAMES += 1;
    let (mut sorted, mut opaque, mut attach) = (0, 0, 0);
    ft_levelrender_counts(&mut sorted, &mut opaque, &mut attach);
    if sorted > MAX_SORTED {
        MAX_SORTED = sorted;
    }
    if opaque > MAX_OPAQUE {
        MAX_OPAQUE = opaque;
    }
    if attach > MAX_ATTACH {
        MAX_ATTACH = attach;
    }
    let now = GetTickCount();
    let wall = now.wrapping_sub(REPORT_TICK);
    if wall >= DISPLAY_REPORT_MS {
        let mut ticker = ft_realtime_ticker().wrapping_sub(REPORT_TICKER);
        if ticker < 0 {
            ticker += k(K_MAX_TIME) as c_int;
        }
        let cap = ft_levelrender_list_cap();
        exp_log!(cs!("display: speed: wall %lu ms, game real-time ticker %d ms (%.1f%%), %d frames, fps %.1f, min dt %.6f; draw lists peak sorted %d opaque %d (of %d) attach %d (of %d)"),
                wall, ticker, ticker as f64 * 100.0 / wall as f64, REPORT_FRAMES, ft_fps() as f64, *minf as f64, MAX_SORTED, MAX_OPAQUE,
                cap, MAX_ATTACH, cap);
        REPORT_TICK = now;
        REPORT_TICKER = ft_realtime_ticker();
        REPORT_FRAMES = 0;
        MAX_SORTED = 0;
        MAX_OPAQUE = 0;
        MAX_ATTACH = 0;
    }
}

#[export_name = "_Z16exp_display_initv"]
pub unsafe extern "C" fn exp_display_init() {
    if host_cpp() {
        return (ft_cpp.exp_display_init.unwrap())();
    }
    init();
}

#[export_name = "_Z17exp_display_framev"]
pub unsafe extern "C" fn exp_display_frame() {
    if host_cpp() {
        return (ft_cpp.exp_display_frame.unwrap())();
    }
    frame();
}
