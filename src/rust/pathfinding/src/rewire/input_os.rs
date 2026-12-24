//! The callbacks of modern/rust_input_os.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_input_os`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void input_os_c_camera_frame() { game_camera.frame(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_frame() {
    extern "C" { static mut game_camera: u8; fn rs_camera_frame(a0: *mut u8); }
    rs_camera_frame(&raw mut game_camera)
}

/// `void input_os_c_camera_pop_state() { game_camera.pop_state(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_pop_state() {
    extern "C" { static mut game_camera: u8; fn rs_camera_pop_state(a0: *mut u8); }
    rs_camera_pop_state(&raw mut game_camera)
}

/// `void input_os_c_camera_push_state() { game_camera.push_state(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_push_state() {
    extern "C" { static mut game_camera: u8; fn rs_camera_push_state(a0: *mut u8); }
    rs_camera_push_state(&raw mut game_camera)
}

/// `void input_os_c_camera_set_follow_flags(bool a, bool b) { game_camera.set_follow_flags(a, b); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_set_follow_flags(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_follow_flags(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_set_follow_flags(&raw mut game_camera, a0, a1)
}

// ---- Round 15 stage 2 (s2_system, 2026-12-23), written by hand: the rest of the file. Its 72 wrappers of Windows calls record and
// replay in check mode (WL_CALL); outside it a wrapper is the call, so the declarations in input_os.rs are bound to Windows, to the C
// runtime or to the other modules' Rust, and only what is more than a call stands here. The comment is the C++ line.
use core::ffi::{c_int, c_void};
use core::ptr::null_mut;

extern "C" {
    static mut game_camera: u8;
    static mut Summoner_options: u8;
    static mp_local_player: *const u8;
    static os_msg_handlers: [Option<unsafe extern "C" fn(u32, usize, isize)>; 32];
    static GUID_SysMouse: u8; // libdxguid
    static c_dfDIMouse: u8; // libdinput
    fn GetModuleHandleA(name: *const u8) -> *mut c_void;
    fn DirectInputCreateA(instance: *mut c_void, version: u32, out: *mut *mut c_void, outer: *mut c_void) -> i32;
    fn rs_host_display_window_activate(hwnd: *mut c_void, active: c_int) -> c_int;
    fn rs_host_keys_mouse_button(button: c_int, down: c_int);
    fn rs_camera_set_input(c: *mut u8, yaw: f32, zoom: f32, elevation: f32);
    fn rs_input_os_key_msg_handler(msg: u32, wparam: usize, lparam: isize);
    fn rs_input_os_mouse_msg_handler(msg: u32, wparam: usize, lparam: isize);
    fn rs_input_os_key_close();
    fn rs_input_os_mouse_close();
    fn rs_input_os_os_wndproc(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn rs_input_os_os_find_window_callback(hwnd: *mut c_void, lparam: isize) -> i32;
}

/// `r = (long long)WP_rdtsc();` (__rdtsc)
#[no_mangle]
pub unsafe extern "C" fn input_os_w_rdtsc() -> u64 {
    core::arch::x86_64::_rdtsc()
}
/// `os_msg_handlers[index](msg, wparam, lparam);`
#[no_mangle]
pub unsafe extern "C" fn input_os_w_handler(index: c_int, msg: u32, wparam: usize, lparam: isize) {
    let h = (*(&raw const os_msg_handlers)).as_ptr().offset(index as isize);
    (*h).unwrap_unchecked()(msg, wparam, lparam)
}
/// `r = modern_window_activate(hwnd, active); return r != 0;`, `return rs_host_display_window_activate(hwnd, active) != 0;`
#[no_mangle]
pub unsafe extern "C" fn input_os_w_window_activate(hwnd: *mut c_void, active: bool) -> bool {
    rs_host_display_window_activate(hwnd, active as c_int) != 0
}
/// `modern_mouse_button(button, down);`, `rs_host_keys_mouse_button(button, down);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_mouse_button(button: c_int, down: bool) {
    rs_host_keys_mouse_button(button, down as c_int)
}
/// `game_camera.set_input(yaw, zoom, elevation);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_set_input(yaw: f32, zoom: f32, elevation: f32) {
    rs_camera_set_input(&raw mut game_camera, yaw, zoom, elevation)
}
/// `return game_camera.flags;` (camera +0xc)
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_flags() -> u32 {
    (&raw const game_camera).add(0xc).cast::<u32>().read()
}
/// `return mp_local_player != NULL && mp_local_player->type >= 5;` (mp_player +0x1c)
#[no_mangle]
pub unsafe extern "C" fn input_os_c_mp_local_type_ge5() -> bool {
    let p = (&raw const mp_local_player).read();
    !p.is_null() && p.add(0x1c).cast::<c_int>().read() >= 5
}
/// `return config_invert_camera;` (Summoner_options +9, a bool)
#[no_mangle]
pub unsafe extern "C" fn input_os_c_invert_camera() -> bool {
    (&raw const Summoner_options).add(9).read() != 0
}
/// `return config_camera_speed;` (Summoner_options +0x38)
#[no_mangle]
pub unsafe extern "C" fn input_os_c_camera_speed() -> f32 {
    (&raw const Summoner_options).add(0x38).cast::<f32>().read()
}
/// `case 0: return (void *)key_msg_handler; 1: mouse_msg_handler; 2: key_close; 3: mouse_close; 4: os_wndproc;
/// 5: os_find_window_callback; .. return NULL;`: the public names are the Rust functions behind them.
#[no_mangle]
pub unsafe extern "C" fn input_os_c_fp(which: c_int) -> *const c_void {
    match which {
        0 => rs_input_os_key_msg_handler as *const c_void,
        1 => rs_input_os_mouse_msg_handler as *const c_void,
        2 => rs_input_os_key_close as *const c_void,
        3 => rs_input_os_mouse_close as *const c_void,
        4 => rs_input_os_os_wndproc as *const c_void,
        5 => rs_input_os_os_find_window_callback as *const c_void,
        _ => core::ptr::null(),
    }
}

// ---- DirectInput 5: the slots of the objects' tables (dinput.h, 8-byte entries) -----------------------------------------
/// Entry `byte / 8` of a COM object's table.
unsafe fn slot(o: *mut c_void, byte: usize) -> *const c_void {
    *(*(o as *const *const u8)).add(byte).cast::<*const c_void>()
}
type Unary = unsafe extern "C" fn(*mut c_void) -> i32;

/// `return input_os_w_DirectInputCreateA(input_os_w_GetModuleHandleA(NULL), version, out, NULL);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_create(out: *mut *mut c_void, version: u32) -> i32 {
    DirectInputCreateA(GetModuleHandleA(core::ptr::null()), version, out, null_mut())
}
/// `return di->CreateDevice(GUID_SysMouse, out, NULL);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_create_device(di: *mut c_void, out: *mut *mut c_void) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, *const u8, *mut *mut c_void, *mut c_void) -> i32;
    core::mem::transmute::<_, F>(slot(di, 0x18))(di, &raw const GUID_SysMouse, out, null_mut())
}
/// `return d->SetDataFormat(&c_dfDIMouse);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_set_data_format(d: *mut c_void) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, *const u8) -> i32;
    core::mem::transmute::<_, F>(slot(d, 0x58))(d, &raw const c_dfDIMouse)
}
/// `return d->SetCooperativeLevel(hwnd, flags);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_set_coop(d: *mut c_void, hwnd: *mut c_void, flags: u32) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32;
    core::mem::transmute::<_, F>(slot(d, 0x68))(d, hwnd, flags)
}
/// `return d->Acquire();`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_acquire(d: *mut c_void) -> i32 {
    core::mem::transmute::<_, Unary>(slot(d, 0x38))(d)
}
/// `return d->Unacquire();`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_unacquire(d: *mut c_void) -> i32 {
    core::mem::transmute::<_, Unary>(slot(d, 0x40))(d)
}
/// `return d->Release();`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_release_device(d: *mut c_void) -> u32 {
    core::mem::transmute::<_, Unary>(slot(d, 0x10))(d) as u32
}
/// `return di->Release();`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_release(di: *mut c_void) -> u32 {
    core::mem::transmute::<_, Unary>(slot(di, 0x10))(di) as u32
}
/// `return d->GetDeviceState(size, state);`
#[no_mangle]
pub unsafe extern "C" fn input_os_c_di_get_state(d: *mut c_void, size: u32, state: *mut c_void) -> i32 {
    type F = unsafe extern "C" fn(*mut c_void, u32, *mut c_void) -> i32;
    core::mem::transmute::<_, F>(slot(d, 0x48))(d, size, state)
}
