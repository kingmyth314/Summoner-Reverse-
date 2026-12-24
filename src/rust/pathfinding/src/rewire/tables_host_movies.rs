//! Written by tools/retired-tables.mjs from the objects of a --rust build; do not edit (--check compares). The tables the C++ glue of
//! this module fills with the compiler's offsetof, sizeof and addresses, for the --retire build, which has no glue.
#![allow(non_upper_case_globals, dead_code)]

/// `mv_consts[]`: GR_GLIDE, GR_DIRECT3D, GR_OPENGL, KEY_ESC, FIXED_BUILD, BM_FORMAT_888, sizeof(File), alignof(File) (modern_rust_movies.obj).
#[no_mangle]
pub static mv_consts: [i32; 8] = [103, 102, 104, 1, 1, 6, 280, 8];

/// `mv_d3d_codes[]`: DDERR_SURFACELOST, DD_OK (modern_rust_movies.obj).
#[no_mangle]
pub static mv_d3d_codes: [i32; 2] = [-2005532222, 0];
