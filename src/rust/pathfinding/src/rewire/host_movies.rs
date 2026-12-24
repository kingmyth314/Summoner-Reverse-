//! The callbacks of modern/rust_host_movies.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_movies`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void mv_gr_bitmap_ui(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_mode_ui_bitmap); }`: argument 4 = *(&gr_mode_ui_bitmap).
#[no_mangle]
pub unsafe extern "C" fn mv_gr_bitmap_ui(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_mode_ui_bitmap: u8; fn rs_gr2d_bitmap(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_gr2d_bitmap(a0, a1, a2, ((&raw mut gr_mode_ui_bitmap)).cast::<i32>().read())
}

/// `void mv_make_movie_path(const char *filename, char *out) { file_make_path(path_movies, filename, out); }`: argument 1 = *(&path_movies); argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn mv_make_movie_path(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut path_movies: u8; fn rs_vfile_file_make_path(a0: i32, a1: *mut u8, a2: *mut u8) -> *mut u8; }
    rs_vfile_file_make_path(((&raw mut path_movies)).cast::<i32>().read(), a0, a1);
}
