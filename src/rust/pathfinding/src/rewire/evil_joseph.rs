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
