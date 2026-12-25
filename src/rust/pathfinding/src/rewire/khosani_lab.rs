//! The callbacks of modern/rust_khosani_lab.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_khosani_lab`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" int rs_cb_kl_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `extern "C" void rs_cb_kl_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" bool rs_cb_kl_timer_elapsed() { return ls_khosanilab_timer.elapsed(); }`: argument 1 = &ls_khosanilab_timer.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_timer_elapsed() -> bool {
    extern "C" { static mut ls_khosanilab_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_gt_elapsed(a0: *mut u8) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(a0.cast_const().cast()) }
    rs_mem_time_gt_elapsed(&raw mut ls_khosanilab_timer)
}

/// `extern "C" void rs_cb_kl_timer_invalidate() { ls_khosanilab_timer.invalidate(); }`: argument 1 = &ls_khosanilab_timer.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_timer_invalidate() {
    extern "C" { static mut ls_khosanilab_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_gt_invalidate(a0: *mut u8) { crate::mem_time::rs_mem_time_gt_invalidate(a0.cast()) }
    rs_mem_time_gt_invalidate(&raw mut ls_khosanilab_timer)
}

/// `extern "C" void rs_cb_kl_timer_set_timeout(int ms) { ls_khosanilab_timer.SetTimeout(ms); }`: argument 1 = &ls_khosanilab_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_timer_set_timeout(a0: i32) {
    extern "C" { static mut ls_khosanilab_timer: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_mem_time_gt_SetTimeout(a0: *mut u8, a1: i32) { crate::mem_time::rs_mem_time_gt_SetTimeout(a0.cast(), a1) }
    rs_mem_time_gt_SetTimeout(&raw mut ls_khosanilab_timer, a0)
}

/// `extern "C" int rs_cb_kl_character_type(Character *c) { return c->type; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_character_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `extern "C" Character *rs_cb_kl_living_next(Character *c) { return c->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_living_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `extern "C" Character *rs_cb_kl_living_sentinel() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_living_sentinel() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `extern "C" void rs_cb_kl_character_pos(Character *c, vector3 *out) { *out = c->pos; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_character_pos(c: *const u8, out: *mut [u32; 3]) {
    *out = c.add(0x1c).cast::<[u32; 3]>().read();
}

/// `matrix orient; return navpoint_get_position(name, pos, &orient);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_navpoint_get_position(name: *const u8, pos: *mut u8) -> bool {
    #[inline(always)]
    unsafe fn rs_ls_common_navpoint_get_position(name: *const u8, pos: *mut u8, orient: *mut u8) -> bool { crate::ls_common::internal::rs_ls_common_navpoint_get_position(name.cast(), pos.cast(), orient.cast()) }
    let mut orient = core::mem::MaybeUninit::<[f32; 9]>::uninit();   // the C++'s local, written and not read
    rs_ls_common_navpoint_get_position(name, pos, orient.as_mut_ptr().cast())
}

/// `script_objects[index].end_mode = mode;`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_object_set_end_mode(index: i32, mode: i32) {
    extern "C" { static mut script_objects: [u8; 360000]; }
    (&raw mut script_objects).cast::<u8>().offset(index as isize * 0x708).cast::<i32>().write(mode);
}

/// The byte of `gsal` the C++'s switch names: combat_enabled, stage2_reached, stage2_ack, stage3_reached, stage3_ack.
unsafe fn sal_field(field: i32) -> *mut u8 {
    extern "C" { static mut gsal: [u8; 1568]; }
    let at = match field {
        0 => 0,
        1 => 0xc,
        2 => 0xd,
        3 => 0xe,
        4 => 0xf,
        _ => return core::ptr::null_mut(),
    };
    (&raw mut gsal).cast::<u8>().add(at)
}

/// `switch (field) { case 0: return gsal.combat_enabled; ... } return false;`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_sal_get(field: i32) -> bool {
    let p = sal_field(field);
    !p.is_null() && *p != 0
}

/// `switch (field) { case 0: gsal.combat_enabled = value; break; ... }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_sal_set(field: i32, value: bool) {
    let p = sal_field(field);
    if !p.is_null() {
        *p = value as u8;
    }
}

/// `level_info.entry_point = entry;`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_set_level_entry_point(entry: i32) {
    extern "C" { static mut level_info: [u8; 344]; }
    (&raw mut level_info).cast::<u8>().add(0x88).cast::<i32>().write(entry);
}
