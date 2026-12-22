//! Round 14 (2026-12-22, notes/host-crates.md): the host's foreign interfaces, for stage 2's lanes, and their checks.
//! - `ffmpeg`: FFmpeg n9.0's structures and constants as modern/bink.cpp uses them (types only);
//! - `vk_pilot` (feature host_vulkan): proves the ash crate builds inside this no_std static library;
//! - `vk_shaders` (feature host_vulkan): the renderer's SPIR-V, compiled by build.rs as link-build does for the C++;
//! - `c_alloc` (feature host_vulkan): the global allocator ash needs (it uses `alloc`: the `Vec`s of its enumerate calls);
//! - tests: `layout` and `vk_layout_gen` (tools/host-ffi-check.mjs's Rust side), `win32_check` (every Win32 function the C++ host calls).
pub mod ffmpeg;
#[cfg(feature = "host_vulkan")]
pub mod vk_pilot;
#[cfg(feature = "host_vulkan")]
pub mod vk_shaders;
#[cfg(all(feature = "host_vulkan", not(any(test, feature = "std_host"))))]
mod c_alloc;
#[cfg(test)]
mod layout;
#[cfg(all(test, feature = "host_vulkan"))]
mod vk_layout_gen;
#[cfg(test)]
mod win32_check;
