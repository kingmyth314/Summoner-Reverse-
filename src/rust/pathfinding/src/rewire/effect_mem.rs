//! The callbacks of modern/rust_effect_mem.cpp that do work of their own, and the public names whose arguments the Rust export takes in another order,
//! as Rust (written by hand; round 15 stage 2, 2026-12-23). Compiled only with `retired_effect_mem`, under which the whole glue file is empty.
//! The C++ line stands above each body.
use core::ffi::{c_char, c_int};

/// `int rs_effect_mem_cb_init_nodes(vfx_instance *vi, vfx_base *b, int a, bool level) { return vi->init_nodes(b, a, level); }`
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_cb_init_nodes(vi: *mut u8, base: *mut u8, a: c_int, level: bool) -> c_int {
    extern "C" { fn rs_vfx_init_nodes(vi: *mut u8, base: *mut u8, no_light: bool, level: bool) -> i32; }
    rs_vfx_init_nodes(vi, base, a != 0, level)
}

/// `char *rs_effect_mem_cb_new_chars(int n) { return new char[n]; }` (n sign-extended to size_t)
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_cb_new_chars(n: c_int) -> *mut u8 {
    extern "C" { fn rs_allocators_new(size: u64) -> *mut u8; }
    rs_allocators_new(n as i64 as u64)
}

// effects_load_bases' first statements on the unit's own arrays (vsdk/effect_mem.cpp, for the module path_assets).

const MAX_EFFECT_NAMES: usize = 440;
const MAX_EFFECT_BASES: usize = 192;

/// `extern "C" void path_assets_effects_reset_statics() { memset(effects_stream_slots, 0xff, ..); memset(effects_stream_slots_b, 0xff, ..);
/// memset(effect_base_stream_users, 0, ..); memset(effects_name_map, 0xff, ..); memset(effect_base_names, 0, ..); for (..) effects_name_order[i] = i; }`
/// The two arrays that nothing reads (effects_name_map, effects_name_order) are not kept: clang drops them in the C++ build too.
#[no_mangle]
pub unsafe extern "C" fn path_assets_effects_reset_statics() {
    extern "C" {
        static mut effects_stream_slots: [i32; 8];
        static mut effects_stream_slots_b: [i32; 6];
        static mut effect_base_stream_users: [u8; MAX_EFFECT_BASES];
        static mut effect_base_names: [*const c_char; MAX_EFFECT_NAMES];
    }
    (&raw mut effects_stream_slots).write([-1; 8]);
    (&raw mut effects_stream_slots_b).write([-1; 6]);
    (&raw mut effect_base_stream_users).write([0; MAX_EFFECT_BASES]);
    (&raw mut effect_base_names).write([core::ptr::null(); MAX_EFFECT_NAMES]);
}

/// `extern "C" void path_assets_effects_string_pool_init() { effects_string_pool.Init(effects_string_buffer, sizeof(effects_string_buffer), false); }`
#[no_mangle]
pub unsafe extern "C" fn path_assets_effects_string_pool_init() {
    extern "C" {
        static mut effects_string_pool: u8;
        #[link_name = "vsdk_effect_mem$_ZL21effects_string_buffer"]
        static mut effects_string_buffer: [c_char; 0x3000];
        fn rs_files_sp_init(p: *mut u8, pool: *mut c_char, max_length: c_int, allocated: bool);
    }
    rs_files_sp_init(&raw mut effects_string_pool, (&raw mut effects_string_buffer).cast(), 0x3000, false);
}
