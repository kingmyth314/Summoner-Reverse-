//! The callbacks of modern/rust_level_load.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_level_load`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int level_load_f_open(File *f, const char *name) { return f->open(name, 1, PATH_ANY); }`: argument 3 = 1; argument 4 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_open(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_open(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32) -> i32; }
    rs_vfile_File_open(a0, a1, 1, 9999999)
}

/// `int level_load_f_read_int(File *f) { return f->read_int(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}

/// `short level_load_f_read_int16(File *f) { return f->read_int16(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read_int16(a0: *mut u8) -> i16 {
    extern "C" { fn rs_vfile_File_read_int16(a0: *mut u8, a1: i32, a2: i16) -> i16; }
    rs_vfile_File_read_int16(a0, 0, 0)
}

/// `void level_load_f_read_quaternion(File *f, quaternion *q) { f->read_quaternion(q, 0, &file_identity_quaternion); }`: argument 3 = 0; argument 4 = &file_identity_quaternion.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read_quaternion(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_identity_quaternion: u8; fn rs_vfile_File_read_quaternion(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_read_quaternion(a0, a1, 0, &raw mut file_identity_quaternion)
}

/// `void level_load_f_read_vector(File *f, vector3 *v) { f->read_vector(v, 0, &file_zero_vector); }`: argument 3 = 0; argument 4 = &file_zero_vector.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read_vector(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_zero_vector: u8; fn rs_vfile_File_read_vector(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_read_vector(a0, a1, 0, &raw mut file_zero_vector)
}

/// `void level_load_f_sync_bytes(File *f, void *buf, int len) { f->sync_bytes(buf, len, 0); }`: argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_bytes(a0: *mut u8, a1: *mut u8, a2: i32) {
    extern "C" { fn rs_vfile_File_sync_bytes(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32); }
    rs_vfile_File_sync_bytes(a0, a1, a2, 0)
}

/// `void level_load_f_sync_int(File *f, int *v) { f->sync_int(v, 0, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_int(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vfile_File_sync_int(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32); }
    rs_vfile_File_sync_int(a0, a1, 0, 0)
}

/// `void level_load_f_sync_int16(File *f, short *v) { f->sync_int16(v, 0, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_int16(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vfile_File_sync_int16(a0: *mut u8, a1: *mut u8, a2: i32, a3: i16); }
    rs_vfile_File_sync_int16(a0, a1, 0, 0)
}

/// `void level_load_f_sync_matrix(File *f, matrix *m) { f->sync_matrix(m, 0, &file_default_matrix); }`: argument 3 = 0; argument 4 = &file_default_matrix.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_matrix(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_default_matrix: u8; fn rs_vfile_File_sync_matrix(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_sync_matrix(a0, a1, 0, &raw mut file_default_matrix)
}

/// `void level_load_f_sync_quaternion(File *f, quaternion *q) { f->sync_quaternion(q, 0, &file_identity_quaternion); }`: argument 3 = 0; argument 4 = &file_identity_quaternion.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_quaternion(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_identity_quaternion: u8; fn rs_vfile_File_sync_quaternion(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_sync_quaternion(a0, a1, 0, &raw mut file_identity_quaternion)
}

/// `void level_load_f_sync_uint(File *f, unsigned int *v) { f->sync_uint(v, 0, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_uint(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vfile_File_sync_uint(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32); }
    rs_vfile_File_sync_uint(a0, a1, 0, 0)
}

/// `void level_load_f_sync_uint16(File *f, ushort *v) { f->sync_uint16(v, 0, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_uint16(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vfile_File_sync_uint16(a0: *mut u8, a1: *mut u8, a2: i32, a3: u16); }
    rs_vfile_File_sync_uint16(a0, a1, 0, 0)
}

/// `void level_load_f_sync_uint8(File *f, ubyte *v) { f->sync_uint8(v, 0, 0); #ifdef LEVEL_LOAD_PLANT_VERTEX_SET *v ^= 1; // a planted fault for the acceptance runs (notes): only the check mode can see it`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_uint8(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vfile_File_sync_uint8(a0: *mut u8, a1: *mut u8, a2: i32, a3: u8); }
    rs_vfile_File_sync_uint8(a0, a1, 0, 0)
}

/// `void level_load_f_sync_vector(File *f, vector3 *v) { f->sync_vector(v, 0, &file_zero_vector); }`: argument 3 = 0; argument 4 = &file_zero_vector.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_vector(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut file_zero_vector: u8; fn rs_vfile_File_sync_vector(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8); }
    rs_vfile_File_sync_vector(a0, a1, 0, &raw mut file_zero_vector)
}

/// `int level_load_r_lobj_get_layer(lobj *p) { return p->get_layer_n(0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn level_load_r_lobj_get_layer(a0: *mut u8) -> i32 {
    extern "C" { fn rs_goals_doors_get_layer_n(a0: *mut u8, a1: i32) -> i32; }
    rs_goals_doors_get_layer_n(a0, 0)
}

/// `void level_load_r_lobj_set_layer(lobj *p, int layer) { p->set_layer_n(0, layer); }`: argument 2 = 0; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn level_load_r_lobj_set_layer(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_goals_doors_set_layer_n(a0: *mut u8, a1: i32, a2: i32); }
    rs_goals_doors_set_layer_n(a0, 0, a1)
}

/// `void *level_load_r_pool_alloc(unsigned int size) { return level_mempool.allocate_in_mempool(size); }`: argument 1 = &level_mempool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn level_load_r_pool_alloc(a0: i32) -> *mut u8 {
    extern "C" { static mut level_mempool: u8; fn rs_allocators_Mempool_allocate_in_mempool(a0: *mut u8, a1: i32) -> *mut u8; }
    rs_allocators_Mempool_allocate_in_mempool(&raw mut level_mempool, a0)
}

/// `int level_load_t_open(TextFile *tf, const char *name) { return tf->Open(name, 9999999); }`: argument 3 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn level_load_t_open(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { fn rs_file_objects_TextFile_Open(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_file_objects_TextFile_Open(a0, a1, 9999999)
}
