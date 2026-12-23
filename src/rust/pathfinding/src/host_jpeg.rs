//! Round 14 stage 2 (2026-12-22): libjpeg 6b's compression path in Rust (option A, owner 2026-12-22), the library the
//! screenshot writer (vsdk/unnamed_jpeg_write_0x5565e0.cpp, `jpeg_write_file`, and its Rust port bitmaps/port.rs) calls
//! through eight entry points. Notes: src/rust/notes/jpeg.md. Derived from the Independent JPEG Group's software:
//! "this software is based in part on the work of the Independent JPEG Group" (docs/credits.md has the notice and the
//! list of what was changed).
//!
//! The eight public C names (`jpeg_std_error` ... `jpeg_stdio_dest`) belong to this module (notes/host-cnames.md); under
//! `[Debug] RustHost=0` each forwards to the C library, which link-build compiles with those eight names renamed
//! `cpp_*` (RUST_HOST_JPEG). The Rust bodies are also exported as `rs_jpeg_*`, with the rest of jcparam.c's and
//! jcapimin.c's interface, for tools/rust-jpeg-difftest.mjs.
//!
//! Ported: jcomapi, jutils (the parts used), jerror, jmemmgr + jmemnobs (in memory), jcapimin, jcapistd, jcparam (not
//! jpeg_simple_progression), jdatadst, jcinit, jcmaster, jcmarker, jcmainct, jcprepct, jccoefct, jccolor, jcsample,
//! jchuff, jcdctmgr, jfdctint, jfdctfst, jfdctflt. Not ported: jcphuff.c (progressive JPEG) and jctrans.c
//! (transcoding), which nothing in the game reaches; a progressive script ends with JERR_NOT_COMPILED.
//!
//! Planted faults for the checks, `[Debug] RustJpegFault=1..3` (test only): 1 the luminance table's DC step one larger
//! (jcparam), 2 the 0x00 stuffed after a 0xFF data byte left out (jchuff), 3 the file's last byte not written (the stdio
//! destination: the forwarding to the C runtime only).

#![allow(clippy::missing_safety_doc)]

#[path = "host_jpeg/api.rs"]
mod api;
#[path = "host_jpeg/coef.rs"]
mod coef;
#[path = "host_jpeg/dct.rs"]
mod dct;
#[path = "host_jpeg/err.rs"]
mod err;
#[path = "host_jpeg/huff.rs"]
mod huff;
#[path = "host_jpeg/marker.rs"]
mod marker;
#[path = "host_jpeg/master.rs"]
mod master;
#[path = "host_jpeg/mem.rs"]
mod mem;
#[path = "host_jpeg/messages.rs"]
#[allow(dead_code)]
mod messages;
#[path = "host_jpeg/prep.rs"]
mod prep;
#[path = "host_jpeg/types.rs"]
pub mod types;

use core::ffi::{c_char, c_int, c_uint, c_void};
use core::sync::atomic::{AtomicI32, Ordering};
use types::*;

// ---- The planted faults --------------------------------------------------------------------------------------------------
static FAULT: AtomicI32 = AtomicI32::new(-1);

#[cfg(all(feature = "search", not(test)))]
extern "C" {
    fn host_jpeg_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
}

/// `[Debug] RustJpegFault` (0 none), read once.
pub fn fault() -> i32 {
    let f = FAULT.load(Ordering::Relaxed);
    if f >= 0 {
        return f;
    }
    #[cfg(all(feature = "search", not(test)))]
    let v = unsafe { host_jpeg_ini_int(c"Debug".as_ptr(), c"RustJpegFault".as_ptr(), 0) };
    #[cfg(not(all(feature = "search", not(test))))]
    let v = 0;
    let v = if (1..=3).contains(&v) { v } else { 0 };
    FAULT.store(v, Ordering::Relaxed);
    v
}

/// The difftest's fault switch (the game reads the ini).
#[no_mangle]
pub extern "C" fn rs_jpeg_set_test_fault(f: c_int) {
    FAULT.store(f, Ordering::Relaxed);
}

/// The layout check: the offsets of types::LAYOUT, one call per entry (name and value; NULL past the end).
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_layout(i: c_int, value: *mut usize) -> *const u8 {
    match LAYOUT.get(i as usize) {
        Some((n, v)) => {
            *value = *v;
            n.as_ptr()
        }
        None => core::ptr::null(),
    }
}

/// The length of a name rs_jpeg_layout returned (the names are not NUL-terminated).
#[no_mangle]
pub extern "C" fn rs_jpeg_layout_len(i: c_int) -> usize {
    LAYOUT.get(i as usize).map_or(0, |(n, _)| n.len())
}

/// The three DCTs alone, for the difftest's block comparison (64 values in place, as jpeg_fdct_float / _islow / _ifast).
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_fdct_float(data: *mut f32) {
    dct::fdct_float(&mut *(data as *mut [f32; DCTSIZE2]))
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_fdct_islow(data: *mut i32) {
    dct::fdct_islow(&mut *(data as *mut [i32; DCTSIZE2]))
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_fdct_ifast(data: *mut i32) {
    dct::fdct_ifast(&mut *(data as *mut [i32; DCTSIZE2]))
}

// ---- The Rust bodies -----------------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_std_error(e: *mut ErrorMgr) -> *mut ErrorMgr {
    err::std_error(e)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_CreateCompress(c: *mut Compress, version: c_int, structsize: usize) {
    api::create_compress(c, version, structsize)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_destroy_compress(c: *mut Compress) {
    api::jpeg_destroy(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_abort_compress(c: *mut Compress) {
    api::jpeg_abort(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_finish_compress(c: *mut Compress) {
    api::finish_compress(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_start_compress(c: *mut Compress, write_all_tables: Boolean) {
    api::start_compress(c, write_all_tables)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_write_scanlines(c: *mut Compress, scanlines: JSampArray, num_lines: JDimension) -> JDimension {
    api::write_scanlines(c, scanlines, num_lines)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_write_raw_data(c: *mut Compress, data: JSampImage, num_lines: JDimension) -> JDimension {
    api::write_raw_data(c, data, num_lines)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_set_defaults(c: *mut Compress) {
    api::set_defaults(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_stdio_dest(c: *mut Compress, outfile: *mut c_void) {
    api::stdio_dest(c, outfile)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_set_quality(c: *mut Compress, quality: c_int, force_baseline: Boolean) {
    api::set_quality(c, quality, force_baseline)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_set_linear_quality(c: *mut Compress, scale_factor: c_int, force_baseline: Boolean) {
    api::set_linear_quality(c, scale_factor, force_baseline)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_add_quant_table(c: *mut Compress, which: c_int, basic: *const c_uint, scale: c_int, force_baseline: Boolean) {
    api::add_quant_table(c, which, basic, scale, force_baseline)
}
#[no_mangle]
pub extern "C" fn rs_jpeg_quality_scaling(quality: c_int) -> c_int {
    api::quality_scaling(quality)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_set_colorspace(c: *mut Compress, colorspace: c_int) {
    api::set_colorspace(c, colorspace)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_default_colorspace(c: *mut Compress) {
    api::default_colorspace(c)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_suppress_tables(c: *mut Compress, suppress: Boolean) {
    api::suppress_tables(c, suppress)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_write_marker(c: *mut Compress, marker: c_int, data: *const u8, len: c_uint) {
    api::write_marker(c, marker, data, len)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_write_m_header(c: *mut Compress, marker: c_int, len: c_uint) {
    api::write_m_header(c, marker, len)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_write_m_byte(c: *mut Compress, val: c_int) {
    api::write_m_byte(c, val)
}
#[no_mangle]
pub unsafe extern "C" fn rs_jpeg_write_tables(c: *mut Compress) {
    api::write_tables(c)
}

// ---- The public names: RustHost picks the side ---------------------------------------------------------------------------
#[cfg(not(feature = "retired_host_jpeg"))]
extern "C" {
    fn cpp_jpeg_std_error(e: *mut ErrorMgr) -> *mut ErrorMgr;
    fn cpp_jpeg_CreateCompress(c: *mut Compress, version: c_int, structsize: usize);
    fn cpp_jpeg_destroy_compress(c: *mut Compress);
    fn cpp_jpeg_finish_compress(c: *mut Compress);
    fn cpp_jpeg_start_compress(c: *mut Compress, write_all_tables: Boolean);
    fn cpp_jpeg_write_scanlines(c: *mut Compress, scanlines: JSampArray, num_lines: JDimension) -> JDimension;
    fn cpp_jpeg_set_defaults(c: *mut Compress);
    fn cpp_jpeg_stdio_dest(c: *mut Compress, outfile: *mut c_void);
}

/// The C library under `[Debug] RustHost=0` (never in the --retire rehearsal, which has no C library).
#[inline]
fn cpp_side() -> bool {
    #[cfg(feature = "retired_host_jpeg")]
    {
        false
    }
    #[cfg(not(feature = "retired_host_jpeg"))]
    {
        crate::glue::rust_host() == 0
    }
}

macro_rules! public {
    ($name:ident, $cpp:ident, $rs:ident, ($($a:ident: $t:ty),*) $(-> $r:ty)?) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name($($a: $t),*) $(-> $r)? {
            #[cfg(not(feature = "retired_host_jpeg"))]
            if cpp_side() {
                return $cpp($($a),*);
            }
            $rs($($a),*)
        }
    };
}
public!(jpeg_std_error, cpp_jpeg_std_error, rs_jpeg_std_error, (e: *mut ErrorMgr) -> *mut ErrorMgr);
public!(jpeg_CreateCompress, cpp_jpeg_CreateCompress, rs_jpeg_CreateCompress, (c: *mut Compress, version: c_int, structsize: usize));
public!(jpeg_destroy_compress, cpp_jpeg_destroy_compress, rs_jpeg_destroy_compress, (c: *mut Compress));
public!(jpeg_finish_compress, cpp_jpeg_finish_compress, rs_jpeg_finish_compress, (c: *mut Compress));
public!(jpeg_start_compress, cpp_jpeg_start_compress, rs_jpeg_start_compress, (c: *mut Compress, write_all_tables: Boolean));
public!(jpeg_write_scanlines, cpp_jpeg_write_scanlines, rs_jpeg_write_scanlines, (c: *mut Compress, scanlines: JSampArray, num_lines: JDimension) -> JDimension);
public!(jpeg_set_defaults, cpp_jpeg_set_defaults, rs_jpeg_set_defaults, (c: *mut Compress));
public!(jpeg_stdio_dest, cpp_jpeg_stdio_dest, rs_jpeg_stdio_dest, (c: *mut Compress, outfile: *mut c_void));
