//! Round 14 (2026-12-22, notes/host-crates.md): the host's foreign interfaces, for stage 2's lanes, and their checks.
//! - `vk_pilot` (feature host_vulkan): proves the ash crate builds inside this no_std static library;
//! - `vk_shaders` (feature host_vulkan): the renderer's SPIR-V, compiled by build.rs as link-build does for the C++;
//! - `c_alloc` (feature host_vulkan): the global allocator ash needs (it uses `alloc`: the `Vec`s of its enumerate calls);
//! - tests: `win32_check` (every Win32 function the host calls).
pub mod vk_pilot;
pub mod shaders;
pub mod vk_shaders;
#[cfg(not(test))]
mod c_alloc;
#[cfg(test)]
mod win32_check;
