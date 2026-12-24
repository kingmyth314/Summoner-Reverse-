//! The callbacks of modern/rust_evil_joseph.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_evil_joseph`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_evil_joseph_cb_file_read_int(File *f) { return f->read_int(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_file_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}

/// `void rs_evil_joseph_cb_file_read_quaternion(File *f, quaternion *q) { f->read_quaternion(q, 0, &file_identity_quaternion); }`: argument 3 = 0; argument 4 = &file_identity_quaternion.
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_file_read_quaternion(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_identity_quaternion: u8; fn rs_vfile_File_read_quaternion(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_read_quaternion(a0, a1, 0, &raw mut file_identity_quaternion)
}

/// `void rs_evil_joseph_cb_file_read_vector(File *f, vector3 *v) { f->read_vector(v, 0, &file_zero_vector); }`: argument 3 = 0; argument 4 = &file_zero_vector.
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_file_read_vector(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_zero_vector: u8; fn rs_vfile_File_read_vector(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_read_vector(a0, a1, 0, &raw mut file_zero_vector)
}

/// `int rs_evil_joseph_cb_find_mesh_tag(Character *c, const char *name) { return c->instance->character->find_mesh_tag(name); }`: argument 1 = *(*(argument 1 + 0x328) + 0x40).
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_skeleton_find_mesh_tag(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_skeleton_find_mesh_tag(((a0.wrapping_offset(0x328)).cast::<*mut u8>().read().wrapping_offset(0x40)).cast::<*mut u8>().read(), a1)
}

/// `unsigned int rs_evil_joseph_cb_cutscene_start_time() { return sequence_start_time; }`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_cutscene_start_time() -> i32 {
    extern "C" { static mut the_cutscene: u8; }
    ((((&raw const the_cutscene as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `float rs_evil_joseph_cb_cutscene_time_offset() { return cutscene_time_offset; }`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_cutscene_time_offset() -> f32 {
    extern "C" { static mut the_cutscene: u8; }
    (((&raw const the_cutscene as i64) + 0xc) as *const f32).read()
}

/// `bool rs_evil_joseph_cb_g3_fixed() { #ifdef FIXED_BUILD return true; // the G3 form of sample (the unsigned elapsed time) #else return false; #endif }`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_g3_fixed() -> bool {
    1 as u8 != 0
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `return c->combat.is_busy();`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(this: *mut u8) -> bool; }
    rs_combat_is_busy(c.add(0x5a8))
}

/// `return exp_repro_time_ms();` (modern/rust_traces_b.cpp: `return rs_tb_rp_time_ms(1, 0);` in the retired build).
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_cutscene_clock() -> u32 {
    extern "C" { fn rs_tb_rp_time_ms(drive: i32, cpp: u32) -> u32; }
    rs_tb_rp_time_ms(1, 0)
}

/// `return f->read_float(0, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_file_read_float(f: *mut u8) -> f32 {
    extern "C" { fn rs_vfile_File_read_float(f: *mut u8, min_ver: i32, def: f32) -> f32; }
    rs_vfile_File_read_float(f, 0, 0.0)
}

/// `*out = t->get_position(time);`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_track_get_position(t: *mut u8, time: i32, out: *mut u8) {
    extern "C" { fn rs_engine_misc_get_position(t: *mut u8, time: i32, out: *mut u8); }
    rs_engine_misc_get_position(t, time, out)
}

/// `*out = t->get_rotation(time, squad);`
#[no_mangle]
pub unsafe extern "C" fn rs_evil_joseph_cb_track_get_rotation(t: *mut u8, time: i32, squad: bool, out: *mut u8) {
    extern "C" { fn rs_engine_misc_get_rotation(t: *mut u8, time: i32, squad: bool, out: *mut u8); }
    rs_engine_misc_get_rotation(t, time, squad, out)
}
