// vk_device_cnames.h - round 14 stage 2 (vk_a, 2026-12-22; src/rust/notes/vk_host.md, notes/host-cnames.md). Not original source.
// Included first by modern/vk_device.cpp and modern/vk_post.cpp under RUST_HOST_VK_DEVICE: their public functions are
// renamed cpp_* (the C++ host, the reference, kept whole), so the public names are the Rust's
// (src/rust/pathfinding/src/host_vk_device/), which picks [Debug] RustHost. The names are renamed before the headers, so
// the headers declare the cpp_* forms and the calls inside these two files stay in the C++ host. vk_internal.h's names
// have C linkage; vk.h's six (vk_init ... vk_window_active) keep C++ linkage and get their public definitions in the glue
// file modern/rust_host_vk_device.cpp.
#ifndef MODERN_VK_DEVICE_CNAMES_H
#define MODERN_VK_DEVICE_CNAMES_H
#endif
