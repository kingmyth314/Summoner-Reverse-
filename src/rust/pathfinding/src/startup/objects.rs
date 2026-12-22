//! game/objects.cpp's start-up object (round 13, data_c): obj_active_list, the head of the active object list, built by obj(0)'s
//! C++ constructor (a virtual table; type 0 links nothing).
use core::ffi::c_void;

extern "C" {
    fn startup_c_obj(p: *mut c_void, type_: i32);
    static mut obj_active_list: [u8; 168];
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_objects() {
    startup_c_obj((&raw mut obj_active_list) as *mut c_void, 0);
}
