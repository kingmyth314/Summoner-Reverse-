//! game/objects.cpp's start-up object (round 13, data_c): obj_active_list, the head of the active object list, built by obj(0)'s
//! C++ constructor (a virtual table; type 0 links nothing).
use core::ffi::c_void;

extern "C" {
    #[cfg_attr(feature = "retired_startup", link_name = "_ZN3objC1Ei")] fn startup_c_obj(p: *mut c_void, type_: i32);
    static mut obj_active_list: [u8; 168];
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_objects() {
    startup_c_obj((&raw mut obj_active_list) as *mut c_void, 0);
}

/// The item object pool (item_obj_pool, 0x946790; the 1000 records and the spare, objects.rs) in index order, as the C++ array's
/// initialiser does. Its own slot in modern/rust_objects.cpp, only under link-build --retire objects (round 15, 2026-12-23); without it
/// the glue's C++ loop does this at the same place.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_startup_item_obj_pool() {
    use crate::objects::{item_obj_pool, ITEM_OBJ_SIZE, MAX_ITEM_OBJS};
    let pool = (&raw mut item_obj_pool) as *mut u8;
    for i in 0..=MAX_ITEM_OBJS {
        super::startup_c_item_obj(pool.add(i * ITEM_OBJ_SIZE) as *mut c_void);
    }
}
