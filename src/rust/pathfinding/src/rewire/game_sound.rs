//! What is left of modern/rust_game_sound.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23; compiled only with
//! `retired_game_sound`). The comment above each body is the C++ line.
use core::ffi::{c_char, c_int};
extern "C" {
    static game_flags: c_int;
    static level_s3d: u8; // lobjs +0x40 (0x90 bytes each, faces +0x18), texture_bms +0xe0
    static mut string_buffer: c_char;
    fn rs_mem_time_gt_valid(t: *const i32) -> bool;
    fn rs_mem_time_gt_elapsed(t: *const i32) -> bool;
    fn rs_mem_time_rt_elapsed(t: *const i32) -> bool;
}
/// `return game_flags;`
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_game_flags() -> i32 {
    (&raw const game_flags).read()
}
/// `return ((GameTimer *)timer)->valid() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_gt_valid(timer: *mut i32) -> i32 {
    rs_mem_time_gt_valid(timer) as i32
}
/// `return ((GameTimer *)timer)->elapsed() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_gt_elapsed(timer: *mut i32) -> i32 {
    rs_mem_time_gt_elapsed(timer) as i32
}
/// `return ((RealtimeTimer *)timer)->elapsed() ? 1 : 0;`
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_rt_elapsed(timer: *mut i32) -> i32 {
    rs_mem_time_rt_elapsed(timer) as i32
}
/// `return lobjs[lobj_index].faces;` (lobjs: level_s3d's pointer)
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_lobj_faces(lobj_index: i32) -> *const crate::game_sound::LobjFace {
    let lobjs = (&raw const level_s3d).add(0x40).cast::<*const u8>().read();
    lobjs.offset(lobj_index as isize * 0x90 + 0x18).cast::<*const crate::game_sound::LobjFace>().read()
}
/// `return level_texture_bms;` (level_s3d's pointer)
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_texture_bms() -> *const i32 {
    (&raw const level_s3d).add(0xe0).cast::<*const i32>().read()
}
/// `sprintf(string_buffer, "FAILED TO CREATE SOUND BUFFER FOR FILE %s\n", name);`
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_text_no_buffer(name: *const c_char) {
    crate::glue::cfmt::sprintf!(&raw mut string_buffer, c"FAILED TO CREATE SOUND BUFFER FOR FILE %s\n".as_ptr(), name);
}
/// `sprintf(string_buffer, "Failed to create sound emitter since sound file missing: %s\n", name);`
#[no_mangle]
pub unsafe extern "C" fn game_sound_c_text_no_emitter_file(name: *const c_char) {
    crate::glue::cfmt::sprintf!(&raw mut string_buffer, c"Failed to create sound emitter since sound file missing: %s\n".as_ptr(), name);
}
