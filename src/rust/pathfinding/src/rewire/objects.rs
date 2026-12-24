//! The callbacks of modern/rust_objects.cpp as Rust, written by hand only (round 15 stage 2, 2026-12-23). Compiled only with `retired_objects`, under which the
//! C++ definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the comment is the C++ line.

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use crate::object_life::whole::vfn;
use core::ffi::c_char;

/// `o->deinit();`: slot 0 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ob_deinit(p: *mut u8) {
    let f: unsafe extern "C" fn(*mut u8) = core::mem::transmute(vfn(p, 0));
    f(p)
}

/// `return &lobjs[i];` (lobjs is level_s3d's pointer at 0x40, a lobj has 0x90 bytes)
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ob_lobj(i: i32) -> *mut u8 {
    extern "C" { static mut level_s3d: u8; }
    ((&raw mut level_s3d).add(0x40) as *const *mut u8).read().wrapping_offset(i as isize * 0x90)
}
/// `return num_lobjs;` (level_s3d's int at 0x38)
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ob_num_lobjs() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((&raw mut level_s3d).add(0x38) as *const i32).read()
}
/// `return mp_local_player && (mp_local_player->flags & 1);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ob_mp_local_flag1() -> bool {
    extern "C" { static mut mp_local_player: *mut u8; }
    let p = (&raw const mp_local_player).read();
    !p.is_null() && p.add(0x18).read() & 1 != 0
}
/// `VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\Objects\\objects.cpp", 384, "No more free objects.  Please increase MAX_OBJECTS");`: the error
/// box again and again.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ob_no_free_objects() -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\Engine\\Objects\\objects.cpp".as_ptr(), 384,
                               c"No more free objects.  Please increase MAX_OBJECTS".as_ptr());
    }
}

/// `o->obj::~obj(); ::operator delete(o);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ob_delete(o: *mut u8) {
    crate::object_life::whole::rs_delete_obj(o)
}
