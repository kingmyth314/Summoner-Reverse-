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
