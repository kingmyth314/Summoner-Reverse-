//! The callbacks of modern/rust_sound_lib.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_sound_lib`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `bool sound_lib_nosound_found() { return cmdline_param_nosound.found(); }`: argument 1 = &cmdline_param_nosound.
#[no_mangle]
pub unsafe extern "C" fn sound_lib_nosound_found() -> bool {
    extern "C" { static mut cmdline_param_nosound: u8; fn rs_files_clp_found(a0: *mut u8) -> bool; }
    rs_files_clp_found(&raw mut cmdline_param_nosound)
}

// ---- Round 15 stage 2 (s2_system, 2026-12-23), written by hand: the rest of the file. Its wrappers record and replay in check mode;
// outside it a wrapper is the call. The comment above each body is the C++ line.
#[allow(clashing_extern_declarations)]
mod work {
use core::ffi::{c_char, c_int, c_long, c_ulong, c_void};
/// `int sound_lib_fixed_build = 1;` (FIXED_BUILD, which every retired build is)
#[no_mangle]
pub static sound_lib_fixed_build: c_int = 1;
/// `int sound_lib_plant_fault = 0;`
#[no_mangle]
pub static sound_lib_plant_fault: c_int = 0;
extern "C" {
    static DSPROPSETID_EAX20_ListenerProperties: u8;
    static DSPROPSETID_EAX20_BufferProperties: u8;
    static IID_IKsPropertySet: u8;
    static mut string_buffer: c_char;
    fn rs_sound_lib_snd_close();
    fn atexit(f: unsafe extern "C" fn()) -> c_int;
    fn fscanf(f: *mut c_void, fmt: *const c_char, ...) -> c_int;
}
/// `fprintf(f, "%d\n", v);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_fprintf_d(f: *mut c_void, v: c_int) {
    crate::glue::cfmt::fprintf!(f, c"%d\n".as_ptr(), v);
}
/// `fprintf(f, "%f\n", v);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_fprintf_f(f: *mut c_void, v: f32) {
    crate::glue::cfmt::fprintf!(f, c"%f\n".as_ptr(), v as f64);
}
/// `fscanf(f, "%d\n", v);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_fscanf_d(f: *mut c_void, v: *mut c_int) {
    fscanf(f, c"%d\n".as_ptr(), v);
}
/// `fscanf(f, "%f\n", v);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_fscanf_f(f: *mut c_void, v: *mut f32) {
    fscanf(f, c"%f\n".as_ptr(), v);
}
/// `sprintf(string_buffer, "Sound filename %s too long\n", name);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_name_too_long(name: *const c_char) {
    crate::glue::cfmt::sprintf!(&raw mut string_buffer, c"Sound filename %s too long\n".as_ptr(), name);
}
/// `(void)fn; .. W_CALL(v = atexit(snd_close));`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_w_atexit(_f: *const c_void) -> c_int {
    atexit(rs_sound_lib_snd_close)
}

/// `static inline const GUID &sl_set(int set) { return set ? DSPROPSETID_EAX20_BufferProperties : DSPROPSETID_EAX20_ListenerProperties; }`
unsafe fn sl_set(set: c_int) -> *const u8 {
    if set != 0 { &raw const DSPROPSETID_EAX20_BufferProperties } else { &raw const DSPROPSETID_EAX20_ListenerProperties }
}
/// Entry `byte / 8` of a COM object's table (IKsPropertySet: Release +0x10, Get +0x18, Set +0x20, QuerySupport +0x28).
unsafe fn slot(o: *mut c_void, byte: usize) -> *const c_void {
    *(*(o as *const *const u8)).add(byte).cast::<*const c_void>()
}
/// `return ps->Set(sl_set(set), id, NULL, 0, data, len);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_ks_set(ps: *mut c_void, set: c_int, id: c_ulong, data: *mut c_void, len: c_ulong) -> c_long {
    type F = unsafe extern "C" fn(*mut c_void, *const u8, c_ulong, *mut c_void, c_ulong, *mut c_void, c_ulong) -> c_long;
    core::mem::transmute::<_, F>(slot(ps, 0x20))(ps, sl_set(set), id, core::ptr::null_mut(), 0, data, len)
}
/// `return ps->Get(sl_set(set), id, NULL, 0, data, len, returned);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_ks_get(ps: *mut c_void, set: c_int, id: c_ulong, data: *mut c_void, len: c_ulong,
                                          returned: *mut c_ulong) -> c_long {
    type F = unsafe extern "C" fn(*mut c_void, *const u8, c_ulong, *mut c_void, c_ulong, *mut c_void, c_ulong, *mut c_ulong) -> c_long;
    core::mem::transmute::<_, F>(slot(ps, 0x18))(ps, sl_set(set), id, core::ptr::null_mut(), 0, data, len, returned)
}
/// `return ps->QuerySupport(sl_set(set), id, support);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_ks_query_support(ps: *mut c_void, set: c_int, id: c_ulong, support: *mut c_ulong) -> c_long {
    type F = unsafe extern "C" fn(*mut c_void, *const u8, c_ulong, *mut c_ulong) -> c_long;
    core::mem::transmute::<_, F>(slot(ps, 0x28))(ps, sl_set(set), id, support)
}
/// `return ps->Release();`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_ks_release(ps: *mut c_void) -> c_ulong {
    type F = unsafe extern "C" fn(*mut c_void) -> c_ulong;
    core::mem::transmute::<_, F>(slot(ps, 0x10))(ps)
}
/// `return obj->QueryInterface(IID_IKsPropertySet, (void **)out);`
#[no_mangle]
pub unsafe extern "C" fn sound_lib_unknown_query_ks(obj: *mut c_void, out: *mut *mut c_void) -> c_long {
    type F = unsafe extern "C" fn(*mut c_void, *const u8, *mut *mut c_void) -> c_long;
    core::mem::transmute::<_, F>(slot(obj, 0))(obj, &raw const IID_IKsPropertySet, out)
}
}
