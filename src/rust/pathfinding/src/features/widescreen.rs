//! experimental/widescreen.cpp: the interface placed on a screen wider than 1024 or taller than 768 ([Display] CenterHud,
//! InterfaceScale). The ui_* wrappers (ui_shift.h points the interface's 2D calls at them) add the shift; the decisions are
//! `pure::Ws`'s. The screen trace's draw hook sees each call first, with the interface's arguments and the shift.
//!
//! ws_get_shift is lazy (the screen size is known after gr_init) and logs once; each function below calls it where the C++'s
//! does (through ws_any), and the game values it reads (the game state, the screen) are plain reads.
use super::config::ini_int;
use super::play_space;
use super::pure::{self, Ws, WS_LAYOUT_HEIGHT, WS_LAYOUT_WIDTH};
use super::sys::*;
use core::ffi::{c_char, c_int};

/// The current clip was set by interface code and includes the shift (gr::set_clip clears it). Data of both hosts.
#[no_mangle]
pub static mut exp_ws_clip_shifted: c_int = 0;
/// The cursor in game pixels, unshifted (read by world code).
#[no_mangle]
pub static mut exp_mouse_raw_x: c_int = 0;
#[no_mangle]
pub static mut exp_mouse_raw_y: c_int = 0;

static mut SHIFT: c_int = -1; // x; -1 = not known yet
static mut SHIFT_Y: c_int = 0;
static mut CENTER_MENUS: c_int = 0;
static mut NO_SHIFT: c_int = 0;
/// `unshifted` runs.
static mut UNSHIFTED: bool = false;
static mut CLIP_DX: c_int = 0;
static mut CLIP_DY: c_int = 0;
/// The size the interface asked for with its clip (play_space: the visible part is smaller).
static mut CLIP_W: c_int = 0;
static mut CLIP_H: c_int = 0;
static mut PANELS_OVER_WORLD: c_int = -1;
static mut WIDE_ASPECT: f32 = 0.0;
static mut SAVED_MOUSE_X: c_int = 0;

unsafe fn get_shift() -> c_int {
    if SHIFT < 0 {
        let w = gr_screen_width(); // the real size
        let h = gr_screen_height();
        if w <= 0 || h <= 0 {
            return 0; // before gr_init
        }
        let on = ini_int(cs!("Display"), cs!("CenterHud"), 1) != 0;
        let (x, y) = pure::ws_shifts(w, h, on);
        SHIFT = x;
        SHIFT_Y = y;
        CENTER_MENUS = ini_int(cs!("Display"), cs!("CenterMenus"), 1);
        PANELS_OVER_WORLD = ini_int(cs!("Display"), cs!("SidePanelsOverWorld"), 1);
        exp_log!(cs!("widescreen: %dx%d, interface shift %d, %d"), w, h, SHIFT, SHIFT_Y);
    }
    SHIFT
}

/// The state after ws_get_shift (what ws_any and everything after it read).
unsafe fn st() -> Ws {
    get_shift();
    Ws {
        shift: SHIFT,
        shift_y: SHIFT_Y,
        center_menus: CENTER_MENUS,
        no_shift: NO_SHIFT,
        clip_shifted: exp_ws_clip_shifted,
        in_game: gameseq_get_state() == 4,
        screen: ft_interface_cur_screen(),
    }
}

/// The shift of the interface now: of its part in play's space (play_space.rs, InterfaceScale above 100), else ws_dx / ws_dy.
unsafe fn dx() -> c_int {
    if play_space::on() { play_space::now().0 } else if UNSHIFTED { 0 } else { st().dx() }
}
unsafe fn dy() -> c_int {
    if play_space::on() { play_space::now().1 } else if UNSHIFTED { 0 } else { st().dy() }
}

/// Runs `f`, which draws with the interface's calls at places of the 3D view (the world map's labels): they get no shift. Without this the labels stood
/// beside their towns on every screen wider than 4:3 or taller than 768 lines.
pub unsafe fn unshifted<R>(f: impl FnOnce() -> R) -> R {
    let was = core::mem::replace(&mut *(&raw mut UNSHIFTED), true);
    let r = f();
    UNSHIFTED = was;
    r
}

/// What is measured once, measured in the game's own space: before play_space changes it for the first time.
pub unsafe fn settle() {
    get_shift();
    if WIDE_ASPECT == 0.0 {
        WIDE_ASPECT = *ft_gr_aspect(); // no full panel has replaced it yet
    }
}

/// The cursor after the coordinate space changed: the raw position is the mouse's, the interface's has the shift.
pub unsafe fn cursor_moved(x: *mut c_int, y: *mut c_int) {
    let mut z = 0;
    mouse_get_pos(&raw mut exp_mouse_raw_x, &raw mut exp_mouse_raw_y, &mut z);
    *x = exp_mouse_raw_x - dx();
    *y = exp_mouse_raw_y - dy();
}

/// ws_draw_dx / ws_draw_dy: no shift (and no ws_get_shift) inside a clip that has it. In play's space the clip may have another part's shift.
unsafe fn draw_dx() -> c_int {
    if play_space::on() {
        return if exp_ws_clip_shifted != 0 { dx() - CLIP_DX } else { dx() };
    }
    if exp_ws_clip_shifted != 0 { 0 } else { dx() }
}
unsafe fn draw_dy() -> c_int {
    if play_space::on() {
        return if exp_ws_clip_shifted != 0 { dy() - CLIP_DY } else { dy() };
    }
    if exp_ws_clip_shifted != 0 { 0 } else { dy() }
}

/// The shift of the interface's drawing now, for our own drawing with calls that have no `ui_gr_` form (round 20: scaled texts).
pub unsafe fn draw_shift() -> (c_int, c_int) {
    (draw_dx(), draw_dy())
}

#[export_name = "_Z17exp_ws_full_panelv"]
pub unsafe extern "C" fn exp_ws_full_panel() -> bool {
    !play_space::on() && st().any() && st().full_panel()
}

/// The screen trace's hook pointer (set by the C++ glue at its first frame).
#[inline]
unsafe fn draw_hook() -> Option<unsafe extern "C" fn(c_char, c_int, *const c_char, *const c_int, c_int, *const f32, c_int, *const u32)> {
    core::ptr::read(&raw const exp_ui_draw_hook)
}

#[inline]
unsafe fn hook(kind: u8, bm: c_int, text: *const c_char, iv: &[c_int], fv: &[f32], mode: *const u32) {
    if let Some(h) = draw_hook() {
        h(kind as c_char, bm, text, iv.as_ptr(), iv.len() as c_int, if fv.is_empty() { core::ptr::null() } else { fv.as_ptr() },
          fv.len() as c_int, mode);
    }
}

#[export_name = "_Z12ui_gr_bitmapiiiN2gr4ModeE"]
pub unsafe extern "C" fn ui_gr_bitmap(bm: c_int, x: c_int, y: c_int, mode: u32) {
    if draw_hook().is_some() {
        hook(b'b', bm, core::ptr::null(), &[x, y, draw_dx(), draw_dy()], &[], &mode);
    }
    gr_bitmap(bm, x + draw_dx(), y + draw_dy(), mode);
}

#[export_name = "_Z15ui_gr_bitmap_exiiiiiiiN2gr4ModeE"]
pub unsafe extern "C" fn ui_gr_bitmap_ex(bm: c_int, x: c_int, y: c_int, w: c_int, h: c_int, sx: c_int, sy: c_int, mode: u32) {
    if draw_hook().is_some() {
        hook(b'e', bm, core::ptr::null(), &[x, y, w, h, sx, sy, draw_dx(), draw_dy()], &[], &mode);
    }
    gr_bitmap_ex(bm, x + draw_dx(), y + draw_dy(), w, h, sx, sy, mode);
}

#[export_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"]
pub unsafe extern "C" fn ui_gr_bitmap_stretched(bm: c_int, x: c_int, y: c_int, w: c_int, h: c_int, sx: c_int, sy: c_int, sw: c_int,
                                                sh: c_int, mode: u32) {
    if draw_hook().is_some() {
        hook(b't', bm, core::ptr::null(), &[x, y, w, h, sx, sy, sw, sh, draw_dx(), draw_dy()], &[], &mode);
    }
    gr_bitmap_stretched(bm, x + draw_dx(), y + draw_dy(), w, h, sx, sy, sw, sh, mode);
}

#[export_name = "_Z18ui_gr_bitmap_floatiffffN2gr4ModeE"]
pub unsafe extern "C" fn ui_gr_bitmap_float(bm: c_int, x: f32, y: f32, scale: f32, angle: f32, mode: u32) {
    if draw_hook().is_some() {
        hook(b'f', bm, core::ptr::null(), &[draw_dx(), draw_dy()], &[x, y, scale, angle], &mode);
    }
    gr_bitmap_float(bm, pure::ws_add_f(x, draw_dx()), pure::ws_add_f(y, draw_dy()), scale, angle, mode);
}

#[export_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"]
pub unsafe extern "C" fn ui_gr_string(x: c_int, y: c_int, s: *const c_char, font: c_int, mode: u32) {
    if draw_hook().is_some() {
        hook(b's', -1, s, &[x, y, font, draw_dx(), draw_dy()], &[], &mode);
    }
    let gx = if x as i64 != k(K_GR_CENTER_X) { x + draw_dx() } else { x };
    gr_string(gx, y + draw_dy(), s, font, mode);
}

#[export_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"]
pub unsafe extern "C" fn ui_gr_rect(x: c_int, y: c_int, w: c_int, h: c_int, mode: u32, z: f32) {
    if draw_hook().is_some() {
        hook(b'r', -1, core::ptr::null(), &[x, y, w, h, draw_dx(), draw_dy()], &[z], &mode);
    }
    gr_rect(x + draw_dx(), y + draw_dy(), w, h, mode, z);
}

#[export_name = "_Z10ui_gr_lineffffN2gr4ModeE"]
pub unsafe extern "C" fn ui_gr_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32) {
    let dx = draw_dx();
    let dy = draw_dy();
    if draw_hook().is_some() {
        hook(b'l', -1, core::ptr::null(), &[draw_dx(), draw_dy()], &[x1, y1, x2, y2], &mode);
    }
    gr_line(pure::ws_add_f(x1, dx), pure::ws_add_f(y1, dy), pure::ws_add_f(x2, dx), pure::ws_add_f(y2, dy), mode);
}

#[export_name = "_ZN2gr11ui_set_clipEiiii"]
pub unsafe extern "C" fn ui_set_clip(x: c_int, y: c_int, w: c_int, h: c_int) {
    let dx = dx();
    let dy = dy();
    if draw_hook().is_some() {
        hook(b'c', -1, core::ptr::null(), &[x, y, w, h, dx, dy], &[], core::ptr::null());
    }
    gr_set_clip(x + dx, y + dy, w, h); // clears exp_ws_clip_shifted
    exp_ws_clip_shifted = (dx != 0 || dy != 0 || play_space::on()) as c_int;
    CLIP_DX = dx;
    CLIP_DY = dy;
    CLIP_W = w;
    CLIP_H = h;
}

#[export_name = "_Z14ui_gr_get_clipPiS_S_S_"]
pub unsafe extern "C" fn ui_gr_get_clip(x: *mut c_int, y: *mut c_int, w: *mut c_int, h: *mut c_int) {
    gr_get_clip(x, y, w, h);
    if play_space::on() {
        // The clip as the interface set it, not its visible part: it is set again with these numbers, perhaps for another part. The 3D view's clip
        // stands for the whole layout.
        let shifted = exp_ws_clip_shifted != 0;
        for (p, v, all) in [(x, if x.is_null() { 0 } else { *x - CLIP_DX }, 0), (y, if y.is_null() { 0 } else { *y - CLIP_DY }, 0),
                            (w, CLIP_W, WS_LAYOUT_WIDTH), (h, CLIP_H, WS_LAYOUT_HEIGHT)] {
            if !p.is_null() {
                *p = if shifted { v } else { all };
            }
        }
        return;
    }
    if exp_ws_clip_shifted != 0 && st().placed() {
        if !x.is_null() {
            *x -= CLIP_DX;
        }
        if !y.is_null() {
            *y -= CLIP_DY;
        }
    }
}

#[export_name = "_Z18ui_gr_screen_widthv"]
pub unsafe extern "C" fn ui_gr_screen_width() -> c_int {
    if play_space::on() || st().active() { WS_LAYOUT_WIDTH } else { gr_screen_width() }
}

/// 768 wherever the layout is placed in a taller screen.
#[export_name = "_Z19ui_gr_screen_heightv"]
pub unsafe extern "C" fn ui_gr_screen_height() -> c_int {
    if play_space::on() {
        return WS_LAYOUT_HEIGHT;
    }
    let h = gr_screen_height();
    if h <= WS_LAYOUT_HEIGHT {
        return h;
    }
    st().screen_height_above(h)
}

#[export_name = "_Z25exp_ws_real_screen_heightv"]
pub unsafe extern "C" fn exp_ws_real_screen_height() -> c_int {
    gr_screen_height()
}

#[export_name = "_Z16ui_mouse_get_posPiS_S_"]
pub unsafe extern "C" fn ui_mouse_get_pos(x: *mut c_int, y: *mut c_int, z: *mut c_int) -> c_int {
    let r = mouse_get_pos(x, y, z);
    if !x.is_null() {
        *x -= dx();
    }
    if !y.is_null() {
        *y -= dy();
    }
    r
}

#[export_name = "_Z17exp_ws_mouse_tickPiS_S_"]
pub unsafe extern "C" fn exp_ws_mouse_tick(x: *mut c_int, y: *mut c_int, z: *mut c_int) -> c_int {
    let r = mouse_get_pos(x, y, z);
    if !x.is_null() {
        exp_mouse_raw_x = *x;
    }
    if !y.is_null() {
        exp_mouse_raw_y = *y;
    }
    if !x.is_null() {
        *x -= dx();
    }
    if !y.is_null() {
        *y -= dy();
    }
    r
}

/// Around interface_draw's / interface_frame's switch: 0 nothing to undo, 1 shifting only, 2 also the cursor's x.
#[export_name = "_Z23exp_ws_side_panel_beginb"]
pub unsafe extern "C" fn exp_ws_side_panel_begin(frame: bool) -> c_int {
    if play_space::on() || !pure::ws_side_panel(ft_interface_cur_screen()) {
        return 0;
    }
    NO_SHIFT += 1;
    if frame && get_shift() > 0 && gameseq_get_state() == 4 {
        let gmx = ft_game_mouse_x();
        SAVED_MOUSE_X = *gmx;
        *gmx = exp_mouse_raw_x;
        return 2;
    }
    1
}

#[export_name = "_Z21exp_ws_side_panel_endi"]
pub unsafe extern "C" fn exp_ws_side_panel_end(undo: c_int) {
    if undo == 0 {
        return;
    }
    NO_SHIFT -= 1;
    if undo == 2 {
        *ft_game_mouse_x() = SAVED_MOUSE_X;
    }
}

#[export_name = "_Z17exp_ws_view_widthv"]
pub unsafe extern "C" fn exp_ws_view_width() -> c_int {
    if play_space::on() {
        // The same shape as the game's own space; a full panel may have left its 4:3.
        *ft_gr_aspect() = WIDE_ASPECT;
        return gr_screen_width();
    }
    let full = st().full_panel();
    if st().any() {
        // The projection scale is the view width over gr_screen.aspect; a 1024-wide view for a full panel uses 4:3 (1.0).
        let aspect = ft_gr_aspect();
        if WIDE_ASPECT == 0.0 && !full {
            WIDE_ASPECT = *aspect;
        }
        if WIDE_ASPECT != 0.0 {
            *aspect = if full { 1.0 } else { WIDE_ASPECT };
        }
    }
    if full { WS_LAYOUT_WIDTH } else { gr_screen_width() }
}

#[export_name = "_Z18exp_ws_view_heightv"]
pub unsafe extern "C" fn exp_ws_view_height() -> c_int {
    if !play_space::on() && st().full_panel() { WS_LAYOUT_HEIGHT } else { gr_screen_height() }
}

#[export_name = "_Z18exp_ws_panel_widthi"]
pub unsafe extern "C" fn exp_ws_panel_width(width: c_int) -> c_int {
    if PANELS_OVER_WORLD != 0 && get_shift() > 0 && gameseq_get_state() == 4 { 0 } else { width }
}
