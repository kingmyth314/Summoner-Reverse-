//! What is left of modern/rust_allocators.cpp in a retired build (round 15 stage 2, s2_system, 2026-12-23): the global operators under
//! their C++ names, real definitions and not aliases (libc++ defines the same names, and an alias only takes a name nobody defines), and
//! one text. The comment above each body is the C++ line.
use core::ffi::{c_char, c_int, c_void};
extern "C" {
    fn rs_allocators_new_dbg(size: usize, file: *const c_char, line: c_int) -> *mut c_void;
    fn rs_allocators_new_array_dbg(size: usize, file: *const c_char, line: c_int) -> *mut c_void;
    fn rs_allocators_delete(p: *mut c_void);
    fn rs_allocators_delete_array(p: *mut c_void);
}
#[inline(always)]
unsafe fn rs_allocators_new(size: usize) -> *mut c_void { crate::allocators::rs_allocators_new(size as _) }
/// `void *operator new(size_t size) { return rs_allocators_new(size); }`
#[export_name = "_Znwy"]
pub unsafe extern "C" fn operator_new(size: usize) -> *mut c_void {
    rs_allocators_new(size)
}
/// `void *operator new(size_t size, const char *file, int line) { return rs_allocators_new_dbg(size, file, line); }`
#[export_name = "_ZnwyPKci"]
pub unsafe extern "C" fn operator_new_dbg(size: usize, file: *const c_char, line: c_int) -> *mut c_void {
    rs_allocators_new_dbg(size, file, line)
}
/// `void *operator new[](size_t size, const char *file, int line) { return rs_allocators_new_array_dbg(size, file, line); }`
#[export_name = "_ZnayPKci"]
pub unsafe extern "C" fn operator_new_array_dbg(size: usize, file: *const c_char, line: c_int) -> *mut c_void {
    rs_allocators_new_array_dbg(size, file, line)
}
/// `void operator delete(void *p) throw() { rs_allocators_delete(p); }`
#[export_name = "_ZdlPv"]
pub unsafe extern "C" fn operator_delete(p: *mut c_void) {
    rs_allocators_delete(p)
}
/// `void operator delete[](void *p) throw() { rs_allocators_delete_array(p); }`
#[export_name = "_ZdaPv"]
pub unsafe extern "C" fn operator_delete_array(p: *mut c_void) {
    rs_allocators_delete_array(p)
}
/// `void allocators_cb_sprintf_size(char *buf, size_t size) { sprintf(buf, "Failed to allocate %d bytes\n", size); }`: %d takes the low 32
/// bits; the caller's buffer is char[128].
#[no_mangle]
pub unsafe extern "C" fn allocators_cb_sprintf_size(buf: *mut c_char, size: u64) {
    crate::glue::cfmt::snprintf_ms!(buf, 128, c"Failed to allocate %d bytes\n".as_ptr(), size as c_int);
}
