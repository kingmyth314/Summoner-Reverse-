//! game/unnamed_fx_0x489c40.cpp's start-up objects (round 13, data_c), in the unit's definition order: fx_active_list, then the 48
//! fx_pool records, each built by effect_object's C++ constructor (a virtual table), in index order as the vector constructor does.
use core::ffi::c_void;

extern "C" {
    #[cfg_attr(feature = "retired_startup", link_name = "_ZN13effect_objectC1Ev")] fn startup_c_effect_object(p: *mut c_void);
    static mut fx_active_list: [u8; 304];
    static mut fx_pool: [[u8; 304]; 48];
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_fx() {
    startup_c_effect_object((&raw mut fx_active_list) as *mut c_void);
    for i in 0..48 {
        startup_c_effect_object((&raw mut fx_pool[i]) as *mut c_void);
    }
}
