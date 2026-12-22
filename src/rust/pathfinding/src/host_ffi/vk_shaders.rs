//! The Vulkan renderer's shaders as 32-bit SPIR-V words (round 14 step 0, 2026-12-22; feature host_vulkan): build.rs compiles
//! src/decomp/modern/shaders with glslc as tools/link-build.mjs does for the C++ (vk_shaders.h), one static per shader with the
//! C++'s name. tools/host-ffi-check.mjs compares every word with the C++ exe's arrays.
#![allow(non_upper_case_globals)]

/// The words of a SPIR-V file, little-endian (SPIR-V's magic 0x07230203 comes first).
const fn words<const N: usize>(b: &[u8]) -> [u32; N] {
    let mut w = [0u32; N];
    let mut i = 0;
    while i < N {
        w[i] = u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
        i += 1;
    }
    w
}

include!(concat!(env!("OUT_DIR"), "/vk_shaders.rs"));
