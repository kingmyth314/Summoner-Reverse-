//! game/unnamed_containers_0x489730.cpp's start-up object (group ai, RUST_DATA_AI_HAND; data_b, round 13, 2026-12-21): `containers[40]`,
//! each built by the C++ `container()` (0x46a890: obj's constructor, the vtable, mesh_item_type -1, num_items 0, type 0) through
//! modern/rust_startup.cpp, in index order as the C++ array initialiser does.
use core::ffi::c_void;

const MAX_CONTAINERS: usize = 40;
const CONTAINER_SIZE: usize = 312; // 64-bit sizeof(container) (data/ai/hand_game_unnamed_containers_0x489730.rs asserts it)

extern "C" {
    static mut containers: [u8; MAX_CONTAINERS * CONTAINER_SIZE];
    #[cfg_attr(feature = "retired_startup", link_name = "_ZN9containerC1Ev")] fn startup_c_container(p: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_containers() {
    let base = &raw mut containers as *mut u8;
    let mut i = 0;
    while i < MAX_CONTAINERS {
        startup_c_container(base.add(i * CONTAINER_SIZE) as *mut c_void);
        i += 1;
    }
}
