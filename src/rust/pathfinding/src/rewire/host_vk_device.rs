//! The callbacks of modern/rust_host_vk_device.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_vk_device`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void vkh_tcache_unbind(int stage) { vk_gr_opengl_tcache_set(-1, NULL, NULL, stage); }`: argument 1 = 4294967295; argument 2 = 0; argument 3 = 0; argument 4 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn vkh_tcache_unbind(a0: i32) {
    extern "C" { fn vk_gr_opengl_tcache_set(a0: i32, a1: *mut u8, a2: *mut u8, a3: i32) -> i32; }
    vk_gr_opengl_tcache_set(-1, core::ptr::null_mut(), core::ptr::null_mut(), a0);
}
