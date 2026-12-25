//! modern/rust_level_load.cpp in Rust, for the builds that retire the module (`retired_level_load`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;
use crate::file_objects::{File, TextFile};
use crate::glue::cfmt;

/// `int level_load_f_open(File *f, const char *name) { return f->open(name, 1, PATH_ANY); }`: argument 3 = 1; argument 4 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn level_load_f_open(a0: *mut u8, a1: *mut u8) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_open(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32) -> i32 { crate::vfile::rs_vfile_File_open(a0.cast(), a1.cast_const(), a2, a3) }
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
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_file_objects_TextFile_Open(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 { crate::file_objects::rs_file_objects_TextFile_Open(a0.cast(), a1.cast_const().cast(), a2) }
    rs_file_objects_TextFile_Open(a0, a1, 9999999)
}

/// `int level_load_f_check_version(File *f, int v) { return f->check_version(v); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_check_version(f: *mut u8, v: i32) -> i32 {
    extern "C" { fn rs_vfile_File_check_version(f: *mut u8, v: i32) -> bool; }
    rs_vfile_File_check_version(f, v) as i32
}

/// `int level_load_f_read(File *f, void *buf, int len) { return f->read(buf, len, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read(f: *mut u8, buf: *mut u8, len: i32) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_read(f: *mut u8, buf: *mut u8, len: i32, min_ver: i32, unused: i32) -> i32 { crate::vfile::rs_vfile_File_read(f.cast(), buf.cast(), len, min_ver, unused) }
    rs_vfile_File_read(f, buf, len, 0, 0)
}

/// `float level_load_f_read_float(File *f) { return f->read_float(0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read_float(f: *mut u8) -> f32 {
    extern "C" { fn rs_vfile_File_read_float(f: *mut u8, min_ver: i32, def: f32) -> f32; }
    rs_vfile_File_read_float(f, 0, 0.0)
}

/// `void level_load_f_read_string_buf(File *f, char *buf, int max) { f->read_string_buf(buf, max, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_read_string_buf(f: *mut u8, buf: *mut u8, max: i32) {
    extern "C" { fn rs_vfile_File_read_string_buf(f: *mut u8, buf: *mut u8, max: i32, min_ver: i32, def: *mut u8); }
    rs_vfile_File_read_string_buf(f, buf, max, 0, null_mut())
}

/// `void level_load_f_sync_float(File *f, float *v) { f->sync_float(v, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_float(f: *mut u8, v: *mut u8) {
    extern "C" { fn rs_vfile_File_sync_float(f: *mut u8, v: *mut u8, min_ver: i32, def: f32); }
    rs_vfile_File_sync_float(f, v, 0, 0.0)
}

/// `void level_load_f_sync_pair_array(File *f, vector2 *v, int n) { file_sync_float_pair_array(f, v, n, 0, &vector2_zero); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_pair_array(f: *mut u8, v: *mut u8, n: i32) {
    extern "C" { static mut vector2_zero: u8; fn rs_vfile_file_sync_float_pair_array(f: *mut u8, v: *mut u8, n: i32, min_ver: i32, def: *mut u8); }
    rs_vfile_file_sync_float_pair_array(f, v, n, 0, &raw mut vector2_zero)
}

/// `void level_load_f_sync_string_buf(File *f, char *buf, int size) { f->sync_string_buf(buf, size, 0, 0); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_string_buf(f: *mut u8, buf: *mut u8, size: i32) {
    extern "C" { fn rs_vfile_File_sync_string_buf(f: *mut u8, buf: *mut u8, size: i32, min_ver: i32, def: *mut u8); }
    rs_vfile_File_sync_string_buf(f, buf, size, 0, null_mut())
}

/// `void level_load_f_sync_vector_array(File *f, vector3 *v, int n) { file_sync_vector_array(f, v, n, 0, &file_zero_vector); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_f_sync_vector_array(f: *mut u8, v: *mut u8, n: i32) {
    extern "C" { static mut file_zero_vector: u8; fn rs_vfile_file_sync_vector_array(f: *mut u8, v: *mut u8, n: i32, min_ver: i32, def: *mut u8); }
    rs_vfile_file_sync_vector_array(f, v, n, 0, &raw mut file_zero_vector)
}

/// `void *level_load_h_new_array(size_t size) { if (!replaying() || get_current_mempool() != NULL) return ::operator new[](size); if (next_block < num_blocks && blocks[next_block].size == size) return blocks[next_block++].p; rg_note(rec_check, " allocation %d: rs %llu bytes, cpp %llu;", next_block, (unsigned long long)size, next_block < num_blocks ? (unsigned long long)blocks[next_block].size : 0ull); next_block = num_blocks; return calloc(1, size ? size : 1); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_h_new_array(size: usize) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: usize) -> *mut u8 { crate::allocators::rs_allocators_new(size as _).cast() }
    // no replay in a retired build: the first line only
    rs_allocators_new(size)
}

/// `int level_load_r_bm_has_alpha(int bm) { return bm_has_alpha(bm); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_bm_has_alpha(bm: i32) -> i32 {
    extern "C" { fn rs_bitmaps_has_alpha(bm: i32) -> bool; }
    rs_bitmaps_has_alpha(bm) as i32
}

/// `void level_load_r_error(int line, const char *msg) { VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\s3d\\s3d.cpp", line, msg); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_error(line: i32, msg: *const c_char) -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\Engine\\s3d\\s3d.cpp".as_ptr(), line, msg);   // VSDK_ERROR: for (;;)
    }
}

/// `void level_load_r_format_fps(char *buf) { sprintf(buf, "FPS=%3.1f", fps); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_format_fps(buf: *mut c_char) {
    extern "C" { static mut fps: f32; }
    cfmt::sprintf!(buf, c"FPS=%3.1f".as_ptr(), fps as f64);
}

/// `void level_load_r_geom_block_ctor(s3d_geom_block *p) { ::new ((void *)p) s3d_geom_block; }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_geom_block_ctor(p: *mut u8) {
    extern "C" { #[link_name = "rs_object_life_s3d_geom_block_ctor"] fn target(p: *mut u8); }
    target(p)
}

/// `int level_load_r_gr_mode() { return gr_screen.mode; }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_gr_mode() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    ((((&raw const gr_screen as i64) + 0xc) as *const u32).read() as i64) as i32
}

/// `void level_load_r_lobj_ctor(lobj *p) { ::new ((void *)p) lobj; }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_lobj_ctor(p: *mut u8) {
    extern "C" { #[link_name = "rs_object_life_lobj_ctor"] fn target(p: *mut u8); }
    target(p)
}

/// `void level_load_r_make_path(int path, const char *name, char *out) { file_make_path(path, name, out); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn level_load_r_make_path(a0: i32, a1: *mut u8, a2: *mut u8) {
    extern "C" { fn rs_vfile_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) -> *mut u8; }
    rs_vfile_file_make_path(a0, a1, a2);
}

/// `int level_load_r_mp_local(unsigned int *flags, int *type) { if (!mp_local_player) return 0; *flags = mp_local_player->flags; *type = mp_local_player->type; return 1; }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_mp_local(flags: *mut u32, ty: *mut i32) -> i32 {
    extern "C" { static mut mp_local_player: *mut u8; }
    if mp_local_player.is_null() {
        return 0;
    }
    *flags = mp_local_player.wrapping_offset(0x18).cast::<u32>().read();
    *ty = mp_local_player.wrapping_offset(0x1c).cast::<i32>().read();
    1
}

/// `void level_load_r_quat_from_matrix(quaternion *q, const matrix *m) { quaternion t(m); *q = t; }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_quat_from_matrix(q: *mut [f32; 4], m: *mut u8) {
    extern "C" { fn rs_object_life_quat_from_matrix_ptr(q: *mut [f32; 4], m: *mut u8); }
    let mut t = [0.0f32; 4];   // the constructor writes all four
    rs_object_life_quat_from_matrix_ptr(&mut t, m);
    *q = t;
}

/// `void level_load_r_set_pool(int on) { set_current_mempool(on ? &level_mempool : NULL); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_set_pool(on: i32) {
    extern "C" { static mut level_mempool: u8;  }
    #[inline(always)]
    unsafe fn rs_allocators_set_current_mempool(pool: *mut u8) { crate::allocators::rs_allocators_set_current_mempool(pool.cast()) }
    rs_allocators_set_current_mempool(if on != 0 { &raw mut level_mempool } else { null_mut() })
}

/// `void level_load_r_sort_names(s3d_door_name *p, int n) { qsort(p, n, sizeof(s3d_door_name), name_ptr_stricmp_compare); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_sort_names(p: *mut u8, n: i32) {
    extern "C" {
        fn qsort(base: *mut u8, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> i32);
        fn rs_goals_doors_name_ptr_stricmp_compare(a: *const c_void, b: *const c_void) -> i32;
    }
    qsort(p, n as isize as usize, 0x10, rs_goals_doors_name_ptr_stricmp_compare)   // sizeof(s3d_door_name) = 0x10
}

/// `int level_load_r_status_showing() { return game_status_message_timer.valid() && !game_status_message_timer.elapsed(); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_status_showing() -> i32 {
    extern "C" {
        static mut game_status_message_timer: i32;
        fn rs_mem_time_rt_valid(t: *const i32) -> bool;
        fn rs_mem_time_rt_elapsed(t: *const i32) -> bool;
    }
    (rs_mem_time_rt_valid(&raw const game_status_message_timer) && !rs_mem_time_rt_elapsed(&raw const game_status_message_timer)) as i32
}

/// `void level_load_r_timer_ctor(GameTimer *p) { ::new ((void *)p) GameTimer; }`
#[no_mangle]
pub unsafe extern "C" fn level_load_r_timer_ctor(p: *mut u8) {
    extern "C" { fn rs_file_objects_GameTimer_ctor(p: *mut u8); }
    rs_file_objects_GameTimer_ctor(p)
}

/// `int level_load_t_accept(TextFile *tf, const char *s) { return tf->Accept(s); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_t_accept(tf: *mut u8, s: *mut u8) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_Accept(tf: *mut u8, s: *mut u8) -> bool { crate::parse_strings::rs_parse_strings_Accept(tf.cast(), s.cast_const().cast()) }
    rs_parse_strings_Accept(tf, s) as i32
}

/// `void level_load_t_parse_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_t_parse_string(tf: *mut u8, buf: *mut u8, size: i32) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(t: *mut u8, dest: *mut u8, size: i32, open_quote: i8, close_quote: i8) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest.cast(), size, open_quote, close_quote) }
    rs_parse_strings_ParseString(tf, buf, size, b'"' as i8, b'"' as i8);
}

/// `int level_load_t_peek(TextFile *tf, const char *s) { return tf->Peek(s); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_t_peek(tf: *mut u8, s: *mut u8) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_Peek(tf: *mut u8, s: *mut u8) -> bool { crate::parse_strings::rs_parse_strings_Peek(tf.cast(), s.cast_const().cast()) }
    rs_parse_strings_Peek(tf, s) as i32
}

/// `void level_load_w_DecrementPauseCounter() { W_VOID(DecrementPauseCounter, FNV0, DecrementPauseCounter()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_DecrementPauseCounter() {
    extern "C" { fn rs_mem_time_DecrementPauseCounter(); }
    rs_mem_time_DecrementPauseCounter()
}

/// `void level_load_w_IncrementPauseCounter() { W_VOID(IncrementPauseCounter, FNV0, IncrementPauseCounter()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_IncrementPauseCounter() {
    extern "C" { fn rs_mem_time_IncrementPauseCounter(); }
    rs_mem_time_IncrementPauseCounter()
}

/// `int level_load_w_bm_create(int format, int w, int h, void *data, void *palette, int a) { unsigned long long k = FNV0; if (check && rec_mode != RM_OFF) { k = hi(hi(hi(hi(k, format), w), h), a); k = hi(k, palette ? 1 : 0); int size = w * h * 2; if (data && size > 0) k = fnv(k, data, (size_t)size); } W_INT(bm_create, k, bm_create(format, w, h, data, palette, a)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_bm_create(format: i32, w: i32, h: i32, data: *mut u8, palette: *mut u8, a: i32) -> i32 {
    extern "C" { fn rs_bitmaps_create(format: i32, w: i32, h: i32, data: *mut u8, palette: *mut u8, a: i32) -> i32; }
    rs_bitmaps_create(format, w, h, data, palette, a)
}

/// `int level_load_w_bm_get_data(int bm, void **data, void **palette) { ll_call c(K_bm_get_data, hi(FNV0, bm)); int r = 0; if (c.live) r = bm_get_data(bm, data, palette); c.aux_p(0, data); c.aux_p(1, palette); return c.result(r); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_bm_get_data(bm: i32, data: *mut u8, palette: *mut u8) -> i32 {
    extern "C" { fn rs_bitmaps_get_data(bm: i32, data: *mut u8, palette: *mut u8) -> i32; }
    rs_bitmaps_get_data(bm, data, palette)
}

/// `void level_load_w_bm_get_dimensions(int bm, int *w, int *h) { ll_call c(K_bm_get_dimensions, hi(FNV0, bm)); if (c.live) bm_get_dimensions(bm, w, h); c.aux(0, w); c.aux(1, h); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_bm_get_dimensions(bm: i32, w: *mut u8, h: *mut u8) {
    extern "C" { fn rs_bitmaps_get_dimensions(bm: i32, w: *mut u8, h: *mut u8); }
    rs_bitmaps_get_dimensions(bm, w, h)
}

/// `int level_load_w_bm_load(const char *name, int path, int flags) { W_INT(bm_load, hi(hi(hs(FNV0, name), path), flags), bm_load(name, path, flags)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_bm_load(name: *mut u8, path: i32, flags: i32) -> i32 {
    #[inline(always)]
    unsafe fn rs_bitmaps_load(name: *mut u8, path: i32, flags: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(name.cast_const(), path, flags) }
    rs_bitmaps_load(name, path, flags)
}

/// `void level_load_w_bm_release(int bm) { W_VOID(bm_release, hi(FNV0, bm), bm_release(bm)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_bm_release(bm: i32) {
    extern "C" { fn rs_bitmaps_release(bm: i32); }
    rs_bitmaps_release(bm)
}

/// `void level_load_w_bm_unlock(int bm) { W_VOID(bm_unlock, hi(FNV0, bm), bm_unlock(bm)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_bm_unlock(bm: i32) {
    extern "C" { fn rs_bitmaps_unlock(bm: i32); }
    rs_bitmaps_unlock(bm)
}

/// `void level_load_w_debug_noop_frame_end(int a, int b, int c) { W_VOID(debug_noop_frame_end, hi(hi(hi(FNV0, a), b), c), debug_noop_frame_end(a, b, c)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_debug_noop_frame_end(a: i32, b: i32, c: i32) {
    extern "C" { fn rs_mem_time_debug_noop_frame_end(a: i32, b: i32, c: i32); }
    rs_mem_time_debug_noop_frame_end(a, b, c)
}

/// `void level_load_w_decrease_animation_pause_counter() { W_VOID(decrease_animation_pause_counter, FNV0, decrease_animation_pause_counter()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_decrease_animation_pause_counter() {
    extern "C" { fn rs_mem_time_decrease_animation_pause_counter(); }
    rs_mem_time_decrease_animation_pause_counter()
}

/// `void level_load_w_effects_reset_level() { W_VOID(effects_reset_level, FNV0, effects_reset_level()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_effects_reset_level() {
    extern "C" { fn rs_effect_mem_effects_reset_level(); }
    rs_effect_mem_effects_reset_level()
}

/// `void level_load_w_file_find_files(file_find_list *list, int path, const char *pattern, int flags, void *cb) { ll_call c(K_file_find_files, hi(hi(hi(hs(FNV0, pattern), path), flags), (long long)(size_t)cb)); if (c.live) file_find_files(list, path, pattern, flags, cb); void *first = list->next == list ? NULL : list->next, *last = list->prev; c.aux_p(0, &first); c.aux_p(1, &last); if (!c.live) { if (first) { list->next = (file_find_node *)first; list->prev = (file_find_node *)last; list->next->prev = (file_find_node *)list; list->prev->next = (file_find_node *)list; } else list->next = list->prev = (file_find_node *)list; } }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_file_find_files(list: *mut u8, path: i32, pattern: *mut u8, flags: i32, cb: *mut u8) {
    #[inline(always)]
    unsafe fn rs_vfile_file_find_files(list: *mut u8, path: i32, pattern: *mut u8, flags: i32, cb: *mut u8) { crate::vfile::rs_vfile_file_find_files(list.cast(), path, pattern.cast_const(), flags, core::mem::transmute(cb)) }
    rs_vfile_file_find_files(list, path, pattern, flags, cb)
}

/// `int level_load_w_gameseq_get_state() { W_INT(gameseq_get_state, FNV0, gameseq_get_state()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gameseq_get_state() -> i32 {
    extern "C" { fn rs_game_misc_gameseq_get_state() -> i32; }
    rs_game_misc_gameseq_get_state()
}

/// `void level_load_w_gameseq_set_state(int state) { W_VOID(gameseq_set_state, hi(FNV0, state), gameseq_set_state(state)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gameseq_set_state(state: i32) {
    extern "C" { fn rs_game_misc_gameseq_set_state(state: i32); }
    rs_game_misc_gameseq_set_state(state)
}

/// `void level_load_w_gr_bitmap(int bm, int x, int y, unsigned mode) { W_VOID(gr_bitmap, hi(hi(hi(hi(FNV0, bm), x), y), mode), gr_bitmap(bm, x, y, mode_of(mode))) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_bitmap(bm: i32, x: i32, y: i32, mode: u32) {
    extern "C" { fn rs_gr2d_bitmap(bm: i32, x: i32, y: i32, mode: u32); }
    rs_gr2d_bitmap(bm, x, y, mode)
}

/// `void level_load_w_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode) { int v[9] = { bm, x, y, w, h, sx, sy, sw, sh }; W_VOID(gr_bitmap_stretched, hi(fnv(FNV0, v, sizeof v), mode), gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode))) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32) {
    extern "C" { fn rs_gr2d_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32); }
    rs_gr2d_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode)
}

/// `void level_load_w_gr_flip() { W_VOID(gr_flip, FNV0, gr_flip()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_flip() {
    extern "C" { fn rs_gr2d_flip(); }
    rs_gr2d_flip()
}

/// `int level_load_w_gr_get_font_height(int font) { W_INT(gr_get_font_height, hi(FNV0, font), gr_get_font_height(font)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_get_font_height(font: i32) -> i32 {
    extern "C" { fn rs_gr2d_get_font_height(font: i32) -> i32; }
    rs_gr2d_get_font_height(font)
}

/// `void level_load_w_gr_get_string_size(int *w, int *h, const char *s, int len, int font) { ll_call c(K_gr_get_string_size, hi(hi(hs(FNV0, s), len), font)); if (c.live) gr_get_string_size(w, h, s, len, font); c.aux(0, w); c.aux(1, h); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_get_string_size(w: *mut u8, h: *mut u8, s: *mut u8, len: i32, font: i32) {
    #[inline(always)]
    unsafe fn rs_gr2d_get_string_size(w: *mut u8, h: *mut u8, s: *mut u8, len: i32, font: i32) { crate::gr2d::rs_gr2d_get_string_size(w.cast(), h.cast(), s.cast_const().cast(), len, font) }
    rs_gr2d_get_string_size(w, h, s, len, font)
}

/// `void level_load_w_gr_page_in(int bm, int flags) { W_VOID(gr_page_in, hi(hi(FNV0, bm), flags), gr_page_in(bm, flags)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_page_in(bm: i32, flags: i32) {
    extern "C" { fn rs_gr2d_page_in(bm: i32, flags: i32); }
    rs_gr2d_page_in(bm, flags)
}

/// `void level_load_w_gr_rect(int x, int y, int w, int h, unsigned mode, float z) { W_VOID(gr_rect, hi(hi(hi(hi(hi(hi(FNV0, x), y), w), h), mode), rg_fbits(z)), gr_rect(x, y, w, h, mode_of(mode), z)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32) {
    extern "C" { fn rs_gr2d_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32); }
    rs_gr2d_rect(x, y, w, h, mode, z)
}

/// `void level_load_w_gr_reset_clip() { W_VOID(gr_reset_clip, FNV0, gr::reset_clip()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_reset_clip() {
    extern "C" { fn rs_gr2d_reset_clip(); }
    rs_gr2d_reset_clip()
}

/// `int level_load_w_gr_screen_height() { W_INT(gr_screen_height, FNV0, gr_screen_height()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_screen_height() -> i32 {
    extern "C" { fn rs_gr2d_screen_height() -> i32; }
    rs_gr2d_screen_height()
}

/// `int level_load_w_gr_screen_width() { W_INT(gr_screen_width, FNV0, gr_screen_width()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_screen_width() -> i32 {
    extern "C" { fn rs_gr2d_screen_width() -> i32; }
    rs_gr2d_screen_width()
}

/// `void level_load_w_gr_screenshot(const char *name, int format, int path) { W_VOID(gr_screenshot, hi(hi(hs(FNV0, name), format), path), gr_screenshot(name, format, path)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_screenshot(name: *mut u8, format: i32, path: i32) {
    extern "C" { fn rs_object_life_gr_screenshot(name: *mut u8, format: i32, path: i32); }
    rs_object_life_gr_screenshot(name, format, path)
}

/// `void level_load_w_gr_set_alpha_test(int on) { W_VOID(gr_set_alpha_test, hi(FNV0, on), gr_set_alpha_test(on != 0)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_set_alpha_test(on: i32) {
    extern "C" { fn rs_gr2d_set_alpha_test(enable: u8); }
    rs_gr2d_set_alpha_test((on != 0) as u8)
}

/// `void level_load_w_gr_set_color(int r, int g, int b, int a) { W_VOID(gr_set_color, hi(hi(hi(hi(FNV0, r), g), b), a), gr_set_color(r, g, b, a)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_set_color(r: i32, g: i32, b: i32, a: i32) {
    extern "C" { fn rs_gr2d_set_color(r: i32, g: i32, b: i32, a: i32); }
    rs_gr2d_set_color(r, g, b, a)
}

/// `void level_load_w_gr_string(int x, int y, const char *s, int font, unsigned mode) { W_VOID(gr_string, hi(hi(hi(hi(hs(FNV0, s), x), y), font), mode), gr_string(x, y, s, font, mode_of(mode))) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_gr_string(x: i32, y: i32, s: *mut u8, font: i32, mode: u32) {
    extern "C" { fn rs_gr2d_string(x: i32, y: i32, s: *mut u8, font: i32, mode: u32); }
    rs_gr2d_string(x, y, s, font, mode)
}

/// `void level_load_w_increase_animation_pause_counter() { W_VOID(increase_animation_pause_counter, FNV0, increase_animation_pause_counter()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_increase_animation_pause_counter() {
    extern "C" { fn rs_mem_time_increase_animation_pause_counter(); }
    rs_mem_time_increase_animation_pause_counter()
}

/// `int level_load_w_interface_get_screen() { W_INT(interface_get_screen, FNV0, interface_get_screen()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_interface_get_screen() -> i32 {
    extern "C" { fn rs_ui_core_interface_get_screen() -> i32; }
    rs_ui_core_interface_get_screen()
}

/// `void level_load_w_key_flush() { W_VOID(key_flush, FNV0, key_flush()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_key_flush() {
    extern "C" { fn rs_input_os_key_flush(); }
    rs_input_os_key_flush()
}

/// `int level_load_w_key_get_press_count(int key) { W_INT(key_get_press_count, hi(FNV0, key), key_get_press_count(key)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_key_get_press_count(key: i32) -> i32 {
    extern "C" { fn rs_input_os_key_get_press_count(key: i32) -> i32; }
    rs_input_os_key_get_press_count(key)
}

/// `void level_load_w_key_handler(void (*f)(int key), int key) { W_VOID(key_handler, hi(hi(FNV0, (long long)(size_t)f), key), f(key)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_key_handler(f: unsafe extern "C" fn(i32), key: i32) {
    f(key)
}

/// `int level_load_w_key_inkey() { W_INT(key_inkey, FNV0, key_inkey()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_key_inkey() -> i32 {
    extern "C" { fn rs_input_os_key_inkey() -> i32; }
    rs_input_os_key_inkey()
}

/// `int level_load_w_level_add_navpoint(s3d_navpoint *np) { W_INT(level_add_navpoint, fnv(hi(FNV0, (long long)(size_t)np), np, sizeof *np), level_add_navpoint(np)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_level_add_navpoint(np: *mut u8) -> i32 {
    extern "C" { fn rs_ls_core_level_add_navpoint(np: *mut u8) -> bool; }
    rs_ls_core_level_add_navpoint(np) as i32
}

/// `void level_load_w_mouse_flush() { W_VOID(mouse_flush, FNV0, mouse_flush()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_mouse_flush() {
    extern "C" { fn rs_input_os_mouse_flush(); }
    rs_input_os_mouse_flush()
}

/// `void level_load_w_mouse_get_pos(int *x, int *y, int *z) { ll_call c(K_mouse_get_pos, FNV0); if (c.live) mouse_get_pos(x, y, z); c.aux(0, x); c.aux(1, y); c.aux(2, z); }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_mouse_get_pos(x: *mut u8, y: *mut u8, z: *mut u8) {
    extern "C" { fn rs_input_os_mouse_get_pos(x: *mut u8, y: *mut u8, z: *mut u8) -> i32; }
    rs_input_os_mouse_get_pos(x, y, z);
}

/// `int level_load_w_mouse_was_pressed(int button) { W_INT(mouse_was_pressed, hi(FNV0, button), mouse_was_pressed(button)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_mouse_was_pressed(button: i32) -> i32 {
    extern "C" { fn rs_input_os_mouse_was_pressed(button: i32) -> bool; }
    rs_input_os_mouse_was_pressed(button) as i32
}

/// `void level_load_w_mp_player_disconnected(int reason, int quit) { W_VOID(mp_player_disconnected, hi(hi(FNV0, reason), quit), mp_player_disconnected(reason, quit != 0)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_mp_player_disconnected(reason: i32, quit: i32) {
    extern "C" { #[link_name = "_Z22mp_player_disconnectedib"] fn target(reason: i32, quit: bool); }
    target(reason, quit != 0)
}

/// `void level_load_w_multi_set_netgame_state(int now) { W_VOID(multi_set_netgame_state, hi(FNV0, now), multi_set_netgame_state(now != 0)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_multi_set_netgame_state(now: i32) {
    extern "C" { #[link_name = "_Z23multi_set_netgame_stateb"] fn target(now: bool); }
    target(now != 0)
}

/// `int level_load_w_os_foreground() { W_INT(os_foreground, FNV0, os_foreground()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_os_foreground() -> i32 {
    extern "C" { fn rs_input_os_os_foreground() -> bool; }
    rs_input_os_os_foreground() as i32
}

/// `void level_load_w_os_poll() { W_VOID(os_poll, FNV0, os_poll()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_os_poll() {
    extern "C" { fn rs_input_os_os_poll(); }
    rs_input_os_os_poll()
}

/// `void level_load_w_print_to_console(const char *s, int flags) { W_VOID(print_to_console, hi(hs(FNV0, s), flags), print_to_console(s, flags)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_print_to_console(s: *mut u8, flags: i32) {
    #[inline(always)]
    unsafe fn rs_engine_misc_print_to_console(s: *mut u8, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(s.cast_const(), flags) }
    rs_engine_misc_print_to_console(s, flags)
}

/// `void level_load_w_printf(const char *fmt, const char *a) { W_VOID(printf, hs(hs(FNV0, fmt), a), printf(fmt, a)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_printf(fmt: *const c_char, a: *const c_char) {
    cfmt::printf!(fmt, a);
}

/// `void level_load_w_process_command(int types) { W_VOID(process_command, hi(FNV0, types), process_command(types)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_process_command(types: i32) {
    extern "C" { fn rs_console_saves_process_command(types: i32); }
    rs_console_saves_process_command(types)
}

/// `int level_load_w_progress_update(int flags) { W_INT(progress_update, hi(FNV0, flags), progress_update(flags)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_progress_update(flags: i32) -> i32 {
    extern "C" { fn rs_ui_gadget_progress_update(flags: i32) -> bool; }
    rs_ui_gadget_progress_update(flags) as i32
}

/// `void level_load_w_snd_do_frame() { W_VOID(snd_do_frame, FNV0, snd_do_frame()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_snd_do_frame() {
    extern "C" { #[link_name = "_Z12snd_do_framev"] fn target(); }
    target()
}

/// `void level_load_w_snd_pause_all(int a, int b) { W_VOID(snd_pause_all, hi(hi(FNV0, a), b), snd_pause_all(a, b)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_snd_pause_all(a: i32, b: i32) {
    extern "C" { #[link_name = "_Z13snd_pause_allii"] fn target(a: i32, b: i32); }
    target(a, b)
}

/// `void level_load_w_snd_unpause_all() { W_VOID(snd_unpause_all, FNV0, snd_unpause_all()) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_snd_unpause_all() {
    extern "C" { #[link_name = "_Z15snd_unpause_allv"] fn target(); }
    target()
}

/// `void level_load_w_timer_wait(int ms) { W_VOID(timer_wait, hi(FNV0, ms), timer_wait(ms)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_timer_wait(ms: i32) {
    extern "C" { fn rs_input_os_timer_wait(ms: i32); }
    rs_input_os_timer_wait(ms)
}

/// `int level_load_w_ui_process(int key, int flag) { W_INT(ui_process, hi(hi(FNV0, key), flag), ui_process(key, flag != 0)) }`
#[no_mangle]
pub unsafe extern "C" fn level_load_w_ui_process(key: i32, flag: i32) -> i32 {
    extern "C" { fn rs_ui_widgets_ui_process(key: i32, clear_clicks: bool) -> i32; }
    rs_ui_widgets_ui_process(key, flag != 0)
}

/// `int level_load_s3d(const char *filename, s3d_level *level, int names_size) { File f; return rs_level_load_level_load_s3d(&f, filename, level, names_size); }`
#[export_name = "_Z14level_load_s3dPKcP9s3d_leveli"]
pub unsafe extern "C" fn level_load_s3d(filename: *mut u8, level: *mut u8, names_size: i32) -> i32 {
    extern "C" {
        fn rs_file_objects_File_ctor(f: *mut File);
        fn rs_file_objects_File_dtor(f: *mut File);
        fn rs_level_load_level_load_s3d(f: *mut File, filename: *mut u8, level: *mut u8, names_size: i32) -> i32;
    }
    let mut f = core::mem::MaybeUninit::<File>::zeroed();
    rs_file_objects_File_ctor(f.as_mut_ptr());
    let r = rs_level_load_level_load_s3d(f.as_mut_ptr(), filename, level, names_size);
    rs_file_objects_File_dtor(f.as_mut_ptr());
    r
}

/// `void alt_textures_parse_table() { TextFile tf; rs_level_load_alt_textures_parse_table(&tf); }`
#[export_name = "_Z24alt_textures_parse_tablev"]
pub unsafe extern "C" fn alt_textures_parse_table() {
    extern "C" {
        fn rs_file_objects_TextFile_ctor(t: *mut TextFile);
        fn rs_file_objects_TextFile_dtor(t: *mut TextFile);
        fn rs_level_load_alt_textures_parse_table(t: *mut TextFile);
    }
    let mut tf = core::mem::MaybeUninit::<TextFile>::zeroed();
    rs_file_objects_TextFile_ctor(tf.as_mut_ptr());
    rs_level_load_alt_textures_parse_table(tf.as_mut_ptr());
    rs_file_objects_TextFile_dtor(tf.as_mut_ptr())
}
