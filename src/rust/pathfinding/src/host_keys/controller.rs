//! `experimental/controller.cpp` in Rust (round 14 stage 2, 2026-12-22, notes/keys_host.md): [Controller], an XInput pad
//! driving the game's own mouse and keyboard input, on the game thread every frame (exp_controller_frame), plus agent
//! mode's synthetic pad state (ExpControllerSetSynthetic / ExpControllerSyntheticDone, any thread). XInput is loaded at run
//! time, as in the C++. The game thread's state is plain statics (one thread); the synthetic state shared with the agent
//! thread keeps the C++'s spin lock and its interlocked flags (atomics).
#![allow(static_mut_refs)]

use super::keynames::{self, KEY_MOUSE_BASE};
use super::mutant;
use super::sys::*;
use core::ffi::{c_char, c_int};
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering::*};

// Bits of one "down" word: the low 16 are XINPUT_GAMEPAD wButtons bits, then the triggers and the right stick.
pub const PAD_DPAD_UP: u32 = 0x0001;
pub const PAD_DPAD_DOWN: u32 = 0x0002;
pub const PAD_DPAD_LEFT: u32 = 0x0004;
pub const PAD_DPAD_RIGHT: u32 = 0x0008;
pub const PAD_START: u32 = 0x0010;
pub const PAD_BACK: u32 = 0x0020;
pub const PAD_LTHUMB: u32 = 0x0040;
pub const PAD_RTHUMB: u32 = 0x0080;
pub const PAD_LSHOULDER: u32 = 0x0100;
pub const PAD_RSHOULDER: u32 = 0x0200;
pub const PAD_A: u32 = 0x1000;
pub const PAD_B: u32 = 0x2000;
pub const PAD_X: u32 = 0x4000;
pub const PAD_Y: u32 = 0x8000;
pub const PAD_LTRIGGER: u32 = 0x10000;
pub const PAD_RTRIGGER: u32 = 0x20000;
pub const PAD_CAM_LEFT: u32 = 0x40000;
pub const PAD_CAM_RIGHT: u32 = 0x80000;
pub const PAD_CAM_UP: u32 = 0x100000;
pub const PAD_CAM_DOWN: u32 = 0x200000;
pub const PAD_BUTTON_BITS: u32 = 0xF3FF;

const PAD_DEF_DEADZONE: i32 = 7849;
const PAD_DEF_CURSOR_SPEED: i32 = 800;
const PAD_DEF_CAMERA_THRESHOLD: i32 = 16000;
const PAD_DEF_TRIGGER_THRESHOLD: i32 = 30;

struct PadInput {
    ini_key: *const c_char,
    mask: u32,
    def: *const c_char,
}
unsafe impl Sync for PadInput {}

macro_rules! pi {
    ($k:literal, $m:expr, $d:literal) => {
        PadInput { ini_key: cs!($k), mask: $m, def: cs!($d) }
    };
}

static PAD_INPUTS: [PadInput; 20] = [
    pi!("A", PAD_A, "MouseLeft"),
    pi!("B", PAD_B, "MouseRight"),
    pi!("X", PAD_X, "X"),
    pi!("Y", PAD_Y, "I"),
    pi!("LB", PAD_LSHOULDER, "Tab"),
    pi!("RB", PAD_RSHOULDER, "H"),
    pi!("LT", PAD_LTRIGGER, "LShift"),
    pi!("RT", PAD_RTRIGGER, "Space"),
    pi!("Start", PAD_START, "Esc"),
    pi!("Back", PAD_BACK, "M"),
    pi!("DPadUp", PAD_DPAD_UP, "1"),
    pi!("DPadRight", PAD_DPAD_RIGHT, "2"),
    pi!("DPadDown", PAD_DPAD_DOWN, "3"),
    pi!("DPadLeft", PAD_DPAD_LEFT, "4"),
    pi!("LS", PAD_LTHUMB, "C"),
    pi!("RS", PAD_RTHUMB, "F12"),
    pi!("CameraLeft", PAD_CAM_LEFT, "Left"),
    pi!("CameraRight", PAD_CAM_RIGHT, "Right"),
    pi!("CameraUp", PAD_CAM_UP, "Up"),
    pi!("CameraDown", PAD_CAM_DOWN, "Down"),
];
const PAD_INPUT_COUNT: usize = 20;

/// XINPUT_GAMEPAD.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PadGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}
/// XINPUT_STATE.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PadState {
    pub packet: u32,
    pub gamepad: PadGamepad,
}
const _: () = assert!(core::mem::size_of::<PadGamepad>() == 12 && core::mem::size_of::<PadState>() == 16);

type XInputGetState = unsafe extern "system" fn(u32, *mut PadState) -> u32;

// ---- state (the game thread's) -----------------------------------------------------------------------------------------
static mut PAD_GET_STATE: Option<XInputGetState> = None;
static PAD_INITED: AtomicBool = AtomicBool::new(false);
static mut PAD_ENABLED: i32 = 0;
static mut PAD_DEAD_ZONE: i32 = PAD_DEF_DEADZONE;
static mut PAD_CURSOR_SPEED: i32 = PAD_DEF_CURSOR_SPEED;
static mut PAD_CAM_THRESHOLD: i32 = PAD_DEF_CAMERA_THRESHOLD;
static mut PAD_TRIG_THRESHOLD: i32 = PAD_DEF_TRIGGER_THRESHOLD;
static mut PAD_TARGET: [i32; PAD_INPUT_COUNT] = [0; PAD_INPUT_COUNT];
static mut PAD_SLOT: i32 = -1;
static mut PAD_NEXT_SCAN: u32 = 0;
static mut PAD_LOGGED_NONE: bool = false;
static mut PAD_DOWN: u32 = 0;
static mut PAD_LAST_FRAME: i64 = 0;
static mut PAD_FREQ: i64 = 0;
static mut PAD_CUR_X: f64 = 0.0;
static mut PAD_CUR_Y: f64 = 0.0;
static mut PAD_SET_X: i32 = -1;
static mut PAD_SET_Y: i32 = -1;

// Synthetic pad state (agent mode): the agent thread writes, the game thread reads, under a spin lock.
static PAD_SYNTH_LOCK: AtomicI32 = AtomicI32::new(0);
static mut PAD_SYNTH: PadGamepad = PadGamepad { buttons: 0, left_trigger: 0, right_trigger: 0, thumb_lx: 0, thumb_ly: 0, thumb_rx: 0, thumb_ry: 0 };
static mut PAD_SYNTH_START: u32 = 0;
static mut PAD_SYNTH_MS: u32 = 0;
static PAD_SYNTH_ACTIVE: AtomicI32 = AtomicI32::new(0);
static PAD_SYNTH_DONE: AtomicI32 = AtomicI32::new(1);

fn synth_lock() {
    while PAD_SYNTH_LOCK.swap(1, SeqCst) != 0 {
        unsafe { Sleep(0) };
    }
}
fn synth_unlock() {
    PAD_SYNTH_LOCK.swap(0, SeqCst);
}
fn synth_active() -> i32 {
    PAD_SYNTH_ACTIVE.load(SeqCst)
}

fn clamp_i(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo { lo } else if v > hi { hi } else { v }
}

#[inline]
fn sqrt(x: f64) -> f64 {
    use core::arch::x86_64::{_mm_cvtsd_f64, _mm_set_sd, _mm_sqrt_pd};
    unsafe { _mm_cvtsd_f64(_mm_sqrt_pd(_mm_set_sd(x))) }
}

// ---- configuration -------------------------------------------------------------------------------------------------
unsafe fn parse_target(ini_key: *const c_char, def: *const c_char) -> i32 {
    let mut name = [0u8; 32];
    host_keys_c_exp_ini_string(cs!("Controller"), ini_key, def, name.as_mut_ptr() as *mut c_char, 32);
    if name[0] == 0 || keynames::cieq(name.as_ptr(), b"none") {
        return -1;
    }
    let mut code = keynames::key_parse(name.as_ptr());
    if code < 0 || code >= KEY_MOUSE_BASE + 3 {
        xlog!("controller: %s=%s is not a game key or MouseLeft/MouseRight/MouseMiddle; using %s", ini_key,
              name.as_ptr() as *const c_char, def);
        code = keynames::key_parse(def as *const u8);
    }
    code
}

unsafe fn load_config() {
    PAD_ENABLED = host_keys_c_exp_ini_int(cs!("Controller"), cs!("Enabled"), 0);
    PAD_DEAD_ZONE = clamp_i(host_keys_c_exp_ini_int(cs!("Controller"), cs!("DeadZone"), PAD_DEF_DEADZONE), 0, 30000);
    PAD_CURSOR_SPEED = clamp_i(host_keys_c_exp_ini_int(cs!("Controller"), cs!("CursorSpeed"), PAD_DEF_CURSOR_SPEED), 50, 5000);
    PAD_CAM_THRESHOLD = clamp_i(host_keys_c_exp_ini_int(cs!("Controller"), cs!("CameraThreshold"), PAD_DEF_CAMERA_THRESHOLD), 1000, 32000);
    PAD_TRIG_THRESHOLD = clamp_i(host_keys_c_exp_ini_int(cs!("Controller"), cs!("TriggerThreshold"), PAD_DEF_TRIGGER_THRESHOLD), 1, 254);
    for i in 0..PAD_INPUT_COUNT {
        PAD_TARGET[i] = parse_target(PAD_INPUTS[i].ini_key, PAD_INPUTS[i].def);
    }
}

unsafe fn load_xinput() {
    let dlls = [cs!("xinput1_4.dll"), cs!("xinput1_3.dll"), cs!("xinput9_1_0.dll")];
    let mut i = 0;
    while i < 3 && PAD_GET_STATE.is_none() {
        let m = LoadLibraryA(dlls[i]);
        if !m.is_null() {
            let p = GetProcAddress(m, cs!("XInputGetState"));
            if !p.is_null() {
                PAD_GET_STATE = Some(core::mem::transmute::<*mut core::ffi::c_void, XInputGetState>(p));
                xlog!("controller: using %s", dlls[i]);
            } else {
                FreeLibrary(m);
            }
        }
        i += 1;
    }
    if PAD_GET_STATE.is_none() {
        xlog!("controller: no XInput DLL found; controller support off");
    }
}

// ---- output to the game --------------------------------------------------------------------------------------------
/// Press or release what an input is mapped to: a game key through key_mark (the layout swap held off), a mouse button
/// through mouse_mark_button.
unsafe fn send(input: usize, down: bool) {
    let t = PAD_TARGET[input];
    if t < 0 {
        return;
    }
    xlog!("controller: %s %s", PAD_INPUTS[input].ini_key, if down { cs!("down") } else { cs!("up") });
    if t >= KEY_MOUSE_BASE {
        host_keys_c_mouse_mark_button(t - KEY_MOUSE_BASE, down as c_int);
    } else {
        let g = &*host_keys_c_globals();
        let layout = *g.key_layout;
        *g.key_layout = 0;
        super::key_mark_raw(t, down as c_int); // a game key code: not through [KeyBindings]
        *g.key_layout = layout;
    }
}

/// Shift, Ctrl, Alt and CapsLock: held modifiers.
fn is_modifier(code: i32) -> bool {
    matches!(code, 0x2a | 0x36 | 0x1d | 0x9d | 0x38 | 0xb8 | 0x3a)
}

/// Move the cursor by (dx, dy) game pixels, inside the game's mouse area.
unsafe fn move_cursor(dx: f64, dy: f64) {
    let g = &*host_keys_c_globals();
    let mut w = *g.mouse_screen_w;
    let h = *g.mouse_screen_h;
    if *g.mouse_inited == 0 || w <= 0 || h <= 0 {
        return;
    }
    // Outside game play the UI is a 1024-wide layout: keep the cursor on it.
    if *g.gameseq_state_cur != 4 && w > 1024 {
        w = 1024;
    }
    let (gx, gy) = (*g.game_mouse_x, *g.game_mouse_y);
    if PAD_SET_X < 0 || (gx.wrapping_sub(PAD_SET_X)).wrapping_abs() > 1 || (gy.wrapping_sub(PAD_SET_Y)).wrapping_abs() > 1 {
        PAD_CUR_X = gx as f64 + 0.5;
        PAD_CUR_Y = gy as f64 + 0.5;
    }
    PAD_CUR_X += dx;
    PAD_CUR_Y += dy;
    if PAD_CUR_X < 0.0 {
        PAD_CUR_X = 0.0;
    }
    if PAD_CUR_X > w as f64 - 0.001 {
        PAD_CUR_X = w as f64 - 0.001;
    }
    if PAD_CUR_Y < 0.0 {
        PAD_CUR_Y = 0.0;
    }
    if PAD_CUR_Y > h as f64 - 0.001 {
        PAD_CUR_Y = h as f64 - 0.001;
    }
    let x = PAD_CUR_X as i32;
    let y = PAD_CUR_Y as i32;
    PAD_SET_X = x;
    PAD_SET_Y = y;
    if x == gx && y == gy {
        return;
    }
    *g.mouse_x = x;
    *g.mouse_y = y;
    *g.game_mouse_x = x;
    *g.game_mouse_y = y;
    host_keys_c_mouse_set_pos(x, y);
}

// ---- input ---------------------------------------------------------------------------------------------------------
/// The real controller's state, or None (none connected, or not looked for this frame).
unsafe fn read_real_pad() -> Option<PadGamepad> {
    let get = PAD_GET_STATE?;
    let mut s = PadState::default();
    if PAD_SLOT < 0 {
        // XInputGetState on an empty slot is slow, so look for a controller only once a second.
        let now = GetTickCount();
        if (now.wrapping_sub(PAD_NEXT_SCAN) as i32) < 0 {
            return None;
        }
        PAD_NEXT_SCAN = now.wrapping_add(1000);
        for i in 0..4u32 {
            if get(i, &mut s) == ERROR_SUCCESS {
                PAD_SLOT = i as i32;
                xlog!("controller: connected (XInput user %lu)", i);
                break;
            }
        }
        if PAD_SLOT < 0 {
            if !PAD_LOGGED_NONE {
                xlog!("controller: none connected (checking once a second)");
            }
            PAD_LOGGED_NONE = true;
            return None;
        }
    } else if get(PAD_SLOT as u32, &mut s) != ERROR_SUCCESS {
        xlog!("controller: disconnected (XInput user %d)", PAD_SLOT);
        PAD_SLOT = -1;
        PAD_NEXT_SCAN = GetTickCount().wrapping_add(1000);
        return None;
    }
    Some(s.gamepad)
}

unsafe fn read_synthetic() -> Option<PadGamepad> {
    if synth_active() == 0 {
        return None;
    }
    synth_lock();
    let on = GetTickCount().wrapping_sub(PAD_SYNTH_START) < PAD_SYNTH_MS;
    let pad = PAD_SYNTH;
    if !on {
        PAD_SYNTH_ACTIVE.swap(0, SeqCst);
    }
    synth_unlock();
    if on { Some(pad) } else { None }
}

/// One stick axis held past the threshold (3/4 of it to stay held, so a key does not chatter at the edge).
unsafe fn axis_held(v: i32, sign: i32, was_down: bool) -> bool {
    let t = if was_down && !mutant(10) { PAD_CAM_THRESHOLD * 3 / 4 } else { PAD_CAM_THRESHOLD };   // mutant 10: no hysteresis
    if sign > 0 { v > t } else { v < -t }
}

// ---- entry points --------------------------------------------------------------------------------------------------
/// exp_controller_init.
pub unsafe fn controller_init() {
    QueryPerformanceFrequency(&raw mut PAD_FREQ);
    load_config(); // the mapping also serves the synthetic state (agent mode)
    PAD_INITED.store(true, SeqCst);
    if PAD_ENABLED == 0 {
        xlog!("controller: off ([Controller] Enabled=0)");
        return;
    }
    load_xinput();
    if PAD_GET_STATE.is_none() {
        PAD_ENABLED = 0;
        return;
    }
    xlog!("controller: on (dead zone %d, cursor speed %d, camera threshold %d, trigger threshold %d)", PAD_DEAD_ZONE,
          PAD_CURSOR_SPEED, PAD_CAM_THRESHOLD, PAD_TRIG_THRESHOLD);
}

/// exp_controller_frame: GameTick, after mouse_get_pos, before the state's frame handler.
pub unsafe fn controller_frame() {
    if PAD_ENABLED == 0 && synth_active() == 0 && PAD_DOWN == 0 {
        return; // off (and no agent "pad" state): the game's own input only
    }
    let mut now = 0i64;
    QueryPerformanceCounter(&mut now);
    let mut dt = if PAD_LAST_FRAME != 0 && PAD_FREQ != 0 { (now - PAD_LAST_FRAME) as f64 / PAD_FREQ as f64 } else { 0.0 };
    PAD_LAST_FRAME = now;
    if dt > 0.05 {
        dt = 0.05; // after a stall (loading) do not jump the cursor across the screen
    }

    let mut have = read_synthetic();
    if have.is_none() && PAD_ENABLED != 0 {
        have = read_real_pad();
        // A real pad only counts while the game is in front (it pauses otherwise); agent mode keeps it in front.
        if have.is_some() && host_keys_c_foreground() == 0 {
            have = None;
        }
    }
    let pad = match have {
        Some(p) => p,
        None => {
            if PAD_DOWN == 0 {
                if synth_active() == 0 {
                    PAD_SYNTH_DONE.swap(1, SeqCst);
                }
                return; // idle: touch nothing
            }
            PadGamepad::default() // release whatever is still held
        }
    };

    let trig = PAD_TRIG_THRESHOLD;
    let mut down = pad.buttons as u32 & PAD_BUTTON_BITS;
    let lt = pad.left_trigger as i32;
    if if mutant(11) { lt >= trig } else { lt > trig } {   // mutant 11: >= for the trigger
        down |= PAD_LTRIGGER;
    }
    if pad.right_trigger as i32 > trig {
        down |= PAD_RTRIGGER;
    }
    if axis_held(pad.thumb_rx as i32, -1, PAD_DOWN & PAD_CAM_LEFT != 0) {
        down |= PAD_CAM_LEFT;
    }
    if axis_held(pad.thumb_rx as i32, 1, PAD_DOWN & PAD_CAM_RIGHT != 0) {
        down |= PAD_CAM_RIGHT;
    }
    if axis_held(pad.thumb_ry as i32, 1, PAD_DOWN & PAD_CAM_UP != 0) {
        down |= PAD_CAM_UP;
    }
    if axis_held(pad.thumb_ry as i32, -1, PAD_DOWN & PAD_CAM_DOWN != 0) {
        down |= PAD_CAM_DOWN;
    }

    // Press on down, release on up. Order: other releases, modifier releases, modifier presses, other presses.
    let changed = down ^ PAD_DOWN;
    let mut pass = 0;
    while pass < 4 && changed != 0 {
        let press = pass >= 2;
        let want_mod = if mutant(12) { pass == 1 || pass == 3 } else { pass == 1 || pass == 2 };   // mutant 12: modifier last
        for i in 0..PAD_INPUT_COUNT {
            let m = PAD_INPUTS[i].mask;
            if changed & m != 0 && press == (down & m != 0) && is_modifier(PAD_TARGET[i]) == want_mod {
                send(i, press);
            }
        }
        pass += 1;
    }
    PAD_DOWN = down;

    // Left stick: cursor speed proportional to the deflection beyond the (radial) dead zone.
    let x = pad.thumb_lx as f64;
    let y = pad.thumb_ly as f64;
    let mag = sqrt(x * x + y * y);
    let dz = PAD_DEAD_ZONE as f64;
    if mag > dz && dt > 0.0 {
        let mut n = (mag - dz) / (32767.0 - dz);
        if n > 1.0 {
            n = 1.0;
        }
        let v = n * PAD_CURSOR_SPEED as f64 * dt / mag;
        if mutant(13) {
            move_cursor(x * v, y * v); // mutant 13: stick up = screen down
        } else {
            move_cursor(x * v, -y * v); // stick up = screen up
        }
    }

    if synth_active() == 0 && PAD_DOWN == 0 {
        PAD_SYNTH_DONE.swap(1, SeqCst);
    }
}

/// ExpControllerSetSynthetic: lx..ry as XInput thumb values, buttons as wButtons bits plus 0x10000 (LT) / 0x20000 (RT)
/// fully pressed, for ms milliseconds. Any thread.
pub unsafe fn set_synthetic(lx: c_int, ly: c_int, rx: c_int, ry: c_int, buttons: u32, ms: u32) {
    let p = PadGamepad {
        thumb_lx: clamp_i(lx, -32768, 32767) as i16,
        thumb_ly: clamp_i(ly, -32768, 32767) as i16,
        thumb_rx: clamp_i(rx, -32768, 32767) as i16,
        thumb_ry: clamp_i(ry, -32768, 32767) as i16,
        buttons: (buttons & PAD_BUTTON_BITS) as u16,
        left_trigger: if buttons & PAD_LTRIGGER != 0 { 255 } else { 0 },
        right_trigger: if buttons & PAD_RTRIGGER != 0 { 255 } else { 0 },
    };
    synth_lock();
    PAD_SYNTH = p;
    PAD_SYNTH_START = GetTickCount();
    PAD_SYNTH_MS = ms;
    PAD_SYNTH_ACTIVE.swap(1, SeqCst); // before clearing "done": the game thread sets it only while inactive
    PAD_SYNTH_DONE.swap(0, SeqCst);
    synth_unlock();
}

/// ExpControllerSyntheticDone: 1 once the synthetic state has ended and a frame has released its inputs.
pub fn synthetic_done() -> c_int {
    (PAD_INITED.load(SeqCst) && PAD_SYNTH_DONE.load(SeqCst) != 0) as c_int
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_controller_init() {
    super::fault();
    controller_init();
}
#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_controller_frame() {
    controller_frame();
}
#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_set_synthetic(lx: c_int, ly: c_int, rx: c_int, ry: c_int, buttons: u32, ms: u32) {
    set_synthetic(lx, ly, rx, ry, buttons, ms);
}
#[no_mangle]
pub extern "C" fn rs_host_keys_synthetic_done() -> c_int {
    synthetic_done()
}

/// The difftest's reset of this file's statics.
#[cfg(host_keys_difftest)]
pub unsafe fn test_reset() {
    PAD_GET_STATE = None;
    PAD_INITED.store(false, SeqCst);
    PAD_ENABLED = 0;
    PAD_DEAD_ZONE = PAD_DEF_DEADZONE;
    PAD_CURSOR_SPEED = PAD_DEF_CURSOR_SPEED;
    PAD_CAM_THRESHOLD = PAD_DEF_CAMERA_THRESHOLD;
    PAD_TRIG_THRESHOLD = PAD_DEF_TRIGGER_THRESHOLD;
    PAD_TARGET = [0; PAD_INPUT_COUNT];
    PAD_SLOT = -1;
    PAD_NEXT_SCAN = 0;
    PAD_LOGGED_NONE = false;
    PAD_DOWN = 0;
    PAD_LAST_FRAME = 0;
    PAD_FREQ = 0;
    PAD_CUR_X = 0.0;
    PAD_CUR_Y = 0.0;
    PAD_SET_X = -1;
    PAD_SET_Y = -1;
    PAD_SYNTH_LOCK.store(0, SeqCst);
    PAD_SYNTH = PadGamepad::default();
    PAD_SYNTH_START = 0;
    PAD_SYNTH_MS = 0;
    PAD_SYNTH_ACTIVE.store(0, SeqCst);
    PAD_SYNTH_DONE.store(1, SeqCst);
}
