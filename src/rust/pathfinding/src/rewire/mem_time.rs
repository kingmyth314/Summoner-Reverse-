//! The callbacks of modern/rust_mem_time.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_mem_time`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int mem_time_w_read_int(File *f) { MT_SHIM_BEGIN(K_READ_INT, (long long)(size_t)f, 0); int r = real_ ? f->read_int(0, 0) : rp_ ? (int)rp_->res : 0; if (re_) re_->res = r; return r; }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn mem_time_w_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}
