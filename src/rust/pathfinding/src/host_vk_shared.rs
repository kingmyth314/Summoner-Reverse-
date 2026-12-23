//! The Vulkan back end's shared state (modern/vk_internal.h) for the Rust host: round 14 stage 2, vk_a with vk_b (2026-12-22,
//! notes/vk_host.md). Feature host_vulkan.
//!
//! - The `#[repr(C)]` mirrors of `vk_buffer`, `vk_context`, `vk_frame`, `vk_frame_stats` (ash's `vk` types inside; sizes and
//!   offsets asserted here and, with the same numbers, by `static_assert`s in modern/rust_host_vk_device.cpp).
//! - The shared statics (`vkc`, `vk_frames` ...) and the 93 function pointers: defined here, `#[no_mangle]`, when vk_a's
//!   feature host_vk_device is on (the C++ vk_device.cpp then only declares them, so the C++ host behind RustHost=0 and the
//!   Rust use one storage); else `extern` to vk_device.cpp's. The same path either way.
//! - `extern "C"` declarations of every vk_internal.h function by its public name. Every call across the two lanes uses
//!   them, so each side's RustHost switch applies (notes/host-cnames.md, rule 1).
#![allow(non_upper_case_globals, non_snake_case, non_camel_case_types, static_mut_refs, dead_code)]

use ash::vk;
use core::ffi::{c_char, c_void};

pub const VK_FRAMES: usize = 2;
pub const VK_MAX_TEXTURES: u32 = 4096;

/// vk_buffer
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkBufferRec {
    pub buffer: vk::Buffer,
    pub memory: vk::DeviceMemory,
    pub mapped: *mut c_void,
    pub size: vk::DeviceSize,
}
impl VkBufferRec {
    pub const ZERO: Self = Self { buffer: vk::Buffer::null(), memory: vk::DeviceMemory::null(), mapped: core::ptr::null_mut(), size: 0 };
}

/// vk_context
#[repr(C)]
pub struct VkContext {
    pub instance: vk::Instance,
    pub gpu: vk::PhysicalDevice,
    pub gpu_props: vk::PhysicalDeviceProperties,
    pub mem_props: vk::PhysicalDeviceMemoryProperties,
    pub device: vk::Device,
    pub queue_family: u32,
    pub queue: vk::Queue,
    pub surface: vk::SurfaceKHR,
    pub hwnd: *mut c_void,
    pub swapchain: vk::SwapchainKHR,
    pub swap_format: vk::Format,
    pub extent: vk::Extent2D,
    pub render_scale: f32,
    pub target_extent: vk::Extent2D,
    pub scene_image: vk::Image,
    pub scene_view: vk::ImageView,
    pub image_count: u32,
    pub images: [vk::Image; 8],
    pub views: [vk::ImageView; 8],
    pub depth_format: vk::Format,
    pub depth_image: vk::Image,
    pub depth_memory: vk::DeviceMemory,
    pub depth_view: vk::ImageView,
    pub samples: vk::SampleCountFlags,
    pub msaa_image: vk::Image,
    pub msaa_memory: vk::DeviceMemory,
    pub msaa_view: vk::ImageView,
    pub fse_wanted: bool,
    pub fse_available: bool,
    pub fse_use: bool,
    pub fse_acquired: bool,
    pub fse_reacquire: bool,
    pub messenger: vk::DebugUtilsMessengerEXT,
    pub present_mode: vk::PresentModeKHR,
    pub validation_errors: i32,
}

/// vk_frame
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkFrame {
    pub pool: vk::CommandPool,
    pub cmd: vk::CommandBuffer,
    pub acquired: vk::Semaphore,
    pub done: vk::Fence,
    pub vertices: VkBufferRec,
    pub vertex_used: vk::DeviceSize,
    pub indices: VkBufferRec,
    pub index_used: vk::DeviceSize,
}
impl VkFrame {
    pub const ZERO: Self = Self {
        pool: vk::CommandPool::null(),
        cmd: vk::CommandBuffer::null(),
        acquired: vk::Semaphore::null(),
        done: vk::Fence::null(),
        vertices: VkBufferRec::ZERO,
        vertex_used: 0,
        indices: VkBufferRec::ZERO,
        index_used: 0,
    };
}

/// vk_frame_stats
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkFrameStats {
    pub textures: i32,
    pub upload_bytes: vk::DeviceSize,
    pub texture_ms: f64,
    pub stalls: i32,
    pub stall_ms: f64,
    pub fence_ms: f64,
    pub acquire_ms: f64,
    pub present_ms: f64,
}
impl VkFrameStats {
    pub const ZERO: Self =
        Self { textures: 0, upload_bytes: 0, texture_ms: 0.0, stalls: 0, stall_ms: 0.0, fence_ms: 0.0, acquire_ms: 0.0, present_ms: 0.0 };
}

// The C++ layout (clang x64; the same numbers are static_asserts in modern/rust_host_vk_device.cpp).
const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<VkBufferRec>() == 32);
    assert!(size_of::<VkFrame>() == 112);
    assert!(offset_of!(VkFrame, vertices) == 32);
    assert!(offset_of!(VkFrame, indices) == 72);
    assert!(size_of::<VkFrameStats>() == 64);
    assert!(offset_of!(VkFrameStats, stalls) == 24);
    assert!(offset_of!(VkContext, gpu_props) == 16);
    assert!(offset_of!(VkContext, mem_props) == 840);
    assert!(offset_of!(VkContext, device) == 1360);
    assert!(offset_of!(VkContext, hwnd) == 1392);
    assert!(offset_of!(VkContext, swap_format) == 1408);
    assert!(offset_of!(VkContext, render_scale) == 1420);
    assert!(offset_of!(VkContext, target_extent) == 1424);
    assert!(offset_of!(VkContext, image_count) == 1448);
    assert!(offset_of!(VkContext, images) == 1456);
    assert!(offset_of!(VkContext, depth_format) == 1584);
    assert!(offset_of!(VkContext, samples) == 1616);
    assert!(offset_of!(VkContext, fse_wanted) == 1648);
    assert!(offset_of!(VkContext, messenger) == 1656);
    assert!(offset_of!(VkContext, validation_errors) == 1668);
    assert!(size_of::<VkContext>() == 1672);
};

// ---- the shared statics ----
/// The C++ reads the two arrays with 16-byte aligned stores (clang's `movaps` for `memset(vk_render_done, 0, ...)` and
/// `memset(vk_frames, 0, ...)` in vk_device.cpp's vk_shutdown, as the x86-64 ABI lets it for an array of 16 bytes or more);
/// a Rust array of 8-byte elements is only 8-aligned. Before 2026-12-23 `vk_render_done` sat at an address ending in 8,
/// and `[Debug] RustHost=0` crashed at every Vulkan exit there, before the exclusive mode's release and the desktop mode's
/// host-trace lines (round 15 step 0, src/rust/notes/round15-step0-unknowns.md). AGENTS.md's rule for arrays read from C++.
#[repr(C, align(16))]
pub struct Align16<T>(pub T);

#[cfg(feature = "host_vk_device")]
mod defs {
    use super::*;
    #[no_mangle]
    pub static mut vkc: VkContext = unsafe { core::mem::zeroed() };
    #[no_mangle]
    pub static mut vk_frames: Align16<[VkFrame; VK_FRAMES]> = Align16([VkFrame::ZERO; VK_FRAMES]);
    #[no_mangle]
    pub static mut vk_frame_index: i32 = 0;
    #[no_mangle]
    pub static mut vk_image_index: u32 = 0;
    #[no_mangle]
    pub static mut vk_recording: bool = false;
    #[no_mangle]
    pub static mut vk_render_done: Align16<[vk::Semaphore; 8]> = Align16([vk::Semaphore::null(); 8]);
    #[no_mangle]
    pub static mut vk_stats: VkFrameStats = VkFrameStats::ZERO;
    #[no_mangle]
    pub static mut vk_timing: bool = false;
}
#[cfg(not(feature = "host_vk_device"))]
mod defs {
    use super::*;
    extern "C" {
        pub static mut vkc: VkContext;
        pub static mut vk_frames: Align16<[VkFrame; VK_FRAMES]>;
        pub static mut vk_frame_index: i32;
        pub static mut vk_image_index: u32;
        pub static mut vk_recording: bool;
        pub static mut vk_render_done: Align16<[vk::Semaphore; 8]>;
        pub static mut vk_stats: VkFrameStats;
        pub static mut vk_timing: bool;
    }
}
pub use defs::*;

// ---- the function pointers (vk_internal.h's VK_INSTANCE_FUNCS then VK_DEVICE_FUNCS, in its order) ----
/// Calls `$m!(i|d, name, PFN_name)` for every function pointer, the instance ones (i) first.
macro_rules! for_each_vk_func {
    ($m:ident) => {
        $m!(i, vkDestroyInstance, PFN_vkDestroyInstance);
        $m!(i, vkEnumeratePhysicalDevices, PFN_vkEnumeratePhysicalDevices);
        $m!(i, vkGetPhysicalDeviceProperties, PFN_vkGetPhysicalDeviceProperties);
        $m!(i, vkGetPhysicalDeviceFeatures2, PFN_vkGetPhysicalDeviceFeatures2);
        $m!(i, vkGetPhysicalDeviceQueueFamilyProperties, PFN_vkGetPhysicalDeviceQueueFamilyProperties);
        $m!(i, vkGetPhysicalDeviceMemoryProperties, PFN_vkGetPhysicalDeviceMemoryProperties);
        $m!(i, vkGetPhysicalDeviceFormatProperties, PFN_vkGetPhysicalDeviceFormatProperties);
        $m!(i, vkCreateDevice, PFN_vkCreateDevice);
        $m!(i, vkGetDeviceProcAddr, PFN_vkGetDeviceProcAddr);
        $m!(i, vkEnumerateDeviceExtensionProperties, PFN_vkEnumerateDeviceExtensionProperties);
        $m!(i, vkCreateWin32SurfaceKHR, PFN_vkCreateWin32SurfaceKHR);
        $m!(i, vkDestroySurfaceKHR, PFN_vkDestroySurfaceKHR);
        $m!(i, vkGetPhysicalDeviceSurfaceSupportKHR, PFN_vkGetPhysicalDeviceSurfaceSupportKHR);
        $m!(i, vkGetPhysicalDeviceSurfaceCapabilitiesKHR, PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR);
        $m!(i, vkGetPhysicalDeviceSurfaceFormatsKHR, PFN_vkGetPhysicalDeviceSurfaceFormatsKHR);
        $m!(i, vkGetPhysicalDeviceSurfacePresentModesKHR, PFN_vkGetPhysicalDeviceSurfacePresentModesKHR);
        $m!(i, vkCreateDebugUtilsMessengerEXT, PFN_vkCreateDebugUtilsMessengerEXT);
        $m!(i, vkDestroyDebugUtilsMessengerEXT, PFN_vkDestroyDebugUtilsMessengerEXT);
        $m!(i, vkGetPhysicalDeviceSurfaceCapabilities2KHR, PFN_vkGetPhysicalDeviceSurfaceCapabilities2KHR);
        $m!(i, vkGetPhysicalDeviceSurfacePresentModes2EXT, PFN_vkGetPhysicalDeviceSurfacePresentModes2EXT);
        $m!(d, vkDestroyDevice, PFN_vkDestroyDevice);
        $m!(d, vkGetDeviceQueue, PFN_vkGetDeviceQueue);
        $m!(d, vkDeviceWaitIdle, PFN_vkDeviceWaitIdle);
        $m!(d, vkQueueSubmit2, PFN_vkQueueSubmit2);
        $m!(d, vkQueueWaitIdle, PFN_vkQueueWaitIdle);
        $m!(d, vkCreateSwapchainKHR, PFN_vkCreateSwapchainKHR);
        $m!(d, vkDestroySwapchainKHR, PFN_vkDestroySwapchainKHR);
        $m!(d, vkGetSwapchainImagesKHR, PFN_vkGetSwapchainImagesKHR);
        $m!(d, vkAcquireNextImageKHR, PFN_vkAcquireNextImageKHR);
        $m!(d, vkQueuePresentKHR, PFN_vkQueuePresentKHR);
        $m!(d, vkCreateImageView, PFN_vkCreateImageView);
        $m!(d, vkDestroyImageView, PFN_vkDestroyImageView);
        $m!(d, vkCreateImage, PFN_vkCreateImage);
        $m!(d, vkDestroyImage, PFN_vkDestroyImage);
        $m!(d, vkGetImageMemoryRequirements, PFN_vkGetImageMemoryRequirements);
        $m!(d, vkBindImageMemory, PFN_vkBindImageMemory);
        $m!(d, vkCreateBuffer, PFN_vkCreateBuffer);
        $m!(d, vkDestroyBuffer, PFN_vkDestroyBuffer);
        $m!(d, vkGetBufferMemoryRequirements, PFN_vkGetBufferMemoryRequirements);
        $m!(d, vkBindBufferMemory, PFN_vkBindBufferMemory);
        $m!(d, vkAllocateMemory, PFN_vkAllocateMemory);
        $m!(d, vkFreeMemory, PFN_vkFreeMemory);
        $m!(d, vkMapMemory, PFN_vkMapMemory);
        $m!(d, vkUnmapMemory, PFN_vkUnmapMemory);
        $m!(d, vkCreateCommandPool, PFN_vkCreateCommandPool);
        $m!(d, vkDestroyCommandPool, PFN_vkDestroyCommandPool);
        $m!(d, vkAllocateCommandBuffers, PFN_vkAllocateCommandBuffers);
        $m!(d, vkResetCommandPool, PFN_vkResetCommandPool);
        $m!(d, vkBeginCommandBuffer, PFN_vkBeginCommandBuffer);
        $m!(d, vkEndCommandBuffer, PFN_vkEndCommandBuffer);
        $m!(d, vkCreateFence, PFN_vkCreateFence);
        $m!(d, vkDestroyFence, PFN_vkDestroyFence);
        $m!(d, vkWaitForFences, PFN_vkWaitForFences);
        $m!(d, vkResetFences, PFN_vkResetFences);
        $m!(d, vkCreateSemaphore, PFN_vkCreateSemaphore);
        $m!(d, vkDestroySemaphore, PFN_vkDestroySemaphore);
        $m!(d, vkCmdPipelineBarrier2, PFN_vkCmdPipelineBarrier2);
        $m!(d, vkCmdBeginRendering, PFN_vkCmdBeginRendering);
        $m!(d, vkCmdEndRendering, PFN_vkCmdEndRendering);
        $m!(d, vkCmdCopyBufferToImage, PFN_vkCmdCopyBufferToImage);
        $m!(d, vkCmdCopyImageToBuffer, PFN_vkCmdCopyImageToBuffer);
        $m!(d, vkCmdCopyImage, PFN_vkCmdCopyImage);
        $m!(d, vkCmdClearAttachments, PFN_vkCmdClearAttachments);
        $m!(d, vkCreateShaderModule, PFN_vkCreateShaderModule);
        $m!(d, vkDestroyShaderModule, PFN_vkDestroyShaderModule);
        $m!(d, vkCreatePipelineLayout, PFN_vkCreatePipelineLayout);
        $m!(d, vkDestroyPipelineLayout, PFN_vkDestroyPipelineLayout);
        $m!(d, vkCreateGraphicsPipelines, PFN_vkCreateGraphicsPipelines);
        $m!(d, vkDestroyPipeline, PFN_vkDestroyPipeline);
        $m!(d, vkCreateDescriptorSetLayout, PFN_vkCreateDescriptorSetLayout);
        $m!(d, vkDestroyDescriptorSetLayout, PFN_vkDestroyDescriptorSetLayout);
        $m!(d, vkCreateDescriptorPool, PFN_vkCreateDescriptorPool);
        $m!(d, vkDestroyDescriptorPool, PFN_vkDestroyDescriptorPool);
        $m!(d, vkAllocateDescriptorSets, PFN_vkAllocateDescriptorSets);
        $m!(d, vkUpdateDescriptorSets, PFN_vkUpdateDescriptorSets);
        $m!(d, vkCreateSampler, PFN_vkCreateSampler);
        $m!(d, vkDestroySampler, PFN_vkDestroySampler);
        $m!(d, vkCmdBindPipeline, PFN_vkCmdBindPipeline);
        $m!(d, vkCmdBindDescriptorSets, PFN_vkCmdBindDescriptorSets);
        $m!(d, vkCmdBindVertexBuffers, PFN_vkCmdBindVertexBuffers);
        $m!(d, vkCmdBindIndexBuffer, PFN_vkCmdBindIndexBuffer);
        $m!(d, vkCmdPushConstants, PFN_vkCmdPushConstants);
        $m!(d, vkCmdSetViewport, PFN_vkCmdSetViewport);
        $m!(d, vkCmdSetScissor, PFN_vkCmdSetScissor);
        $m!(d, vkCmdSetDepthTestEnable, PFN_vkCmdSetDepthTestEnable);
        $m!(d, vkCmdSetDepthWriteEnable, PFN_vkCmdSetDepthWriteEnable);
        $m!(d, vkCmdSetDepthCompareOp, PFN_vkCmdSetDepthCompareOp);
        $m!(d, vkCmdSetPrimitiveTopology, PFN_vkCmdSetPrimitiveTopology);
        $m!(d, vkCmdSetCullMode, PFN_vkCmdSetCullMode);
        $m!(d, vkCmdDraw, PFN_vkCmdDraw);
        $m!(d, vkCmdDrawIndexed, PFN_vkCmdDrawIndexed);
        $m!(d, vkAcquireFullScreenExclusiveModeEXT, PFN_vkAcquireFullScreenExclusiveModeEXT);
        $m!(d, vkReleaseFullScreenExclusiveModeEXT, PFN_vkReleaseFullScreenExclusiveModeEXT);
    };
}
pub(crate) use for_each_vk_func;

#[cfg(feature = "host_vk_device")]
mod fns {
    use ash::vk::*;
    macro_rules! def_fn {
        ($k:ident, $n:ident, $t:ident) => {
            #[no_mangle]
            pub static mut $n: Option<$t> = None;
        };
    }
    super::for_each_vk_func!(def_fn);
}
#[cfg(not(feature = "host_vk_device"))]
mod fns {
    use ash::vk::*;
    macro_rules! decl_fn {
        ($k:ident, $n:ident, $t:ident) => {
            extern "C" {
                pub static mut $n: Option<$t>;
            }
        };
    }
    super::for_each_vk_func!(decl_fn);
}
pub use fns::*;

/// The function pointer, or a panic (abort) where the C++ would call a null pointer.
macro_rules! vkf {
    ($n:ident) => {
        match $crate::host_vk_shared::$n {
            Some(f) => f,
            None => panic!(),
        }
    };
}
pub(crate) use vkf;

// ---- vk_internal.h's functions, by their public names (either lane's Rust, or the C++ behind it) ----
extern "C" {
    // vk_a: vk_device.cpp
    pub fn vk_now_ms() -> f64;
    pub fn vk_present_intervals(now_ms: f64);
    pub fn vk_create_buffer(size: vk::DeviceSize, usage: vk::BufferUsageFlags, host_visible: bool, out: *mut VkBufferRec) -> bool;
    pub fn vk_destroy_buffer(b: *mut VkBufferRec);
    pub fn vk_memory_type(type_bits: u32, flags: vk::MemoryPropertyFlags) -> u32;
    pub fn vk_cmd() -> vk::CommandBuffer;
    pub fn vk_begin_frame();
    pub fn vk_end_frame();
    pub fn vk_suspend_rendering();
    pub fn vk_resume_rendering();
    pub fn vk_wait_idle();
    pub fn vk_read_window(x: i32, y: i32, w: i32, h: i32, bgra: *mut u8);
    pub fn vk_read_swapchain(x: i32, y: i32, w: i32, h: i32, bgra: *mut u8);
    pub fn vk_target_image() -> vk::Image;
    pub fn vk_target_view() -> vk::ImageView;
    pub fn vk_begin_transfer() -> vk::CommandBuffer;
    pub fn vk_image_barrier(
        cmd: vk::CommandBuffer, image: vk::Image, aspect: vk::ImageAspectFlags, from: vk::ImageLayout, to: vk::ImageLayout,
        src_stage: vk::PipelineStageFlags2, src_access: vk::AccessFlags2, dst_stage: vk::PipelineStageFlags2, dst_access: vk::AccessFlags2,
    );
    pub fn vk_end_transfer();
    pub fn vk_game_to_window(scale: *mut f32, off_x: *mut f32, off_y: *mut f32);
    // vk_a: vk_post.cpp
    pub fn vk_post_init() -> bool;
    pub fn vk_post_close();
    pub fn vk_post_frame(cmd: vk::CommandBuffer);
    pub fn vk_post_resize() -> bool;
    pub fn vk_post_set_samples() -> bool;
    // vk_b: vk_draw.cpp
    pub fn vk_draw_init() -> bool;
    pub fn vk_draw_close();
    pub fn vk_draw_set_samples() -> bool;
    pub fn vk_draw_frame_start();
    pub fn vk_pack_color(rgba: *const u8) -> u32;
    pub fn vk_draw_pipeline_layout() -> vk::PipelineLayout;
    pub static mut vk_texture_layout: vk::DescriptorSetLayout;
    pub static mut vk_texture_set: vk::DescriptorSet;
    // vk_b: vk_tcache.cpp
    pub fn vk_tcache_init() -> bool;
    pub fn vk_tcache_close_all();
    pub fn vk_tcache_bound(stage: i32) -> i32;
    pub fn vk_tcache_clamps(stage: i32) -> bool;
    pub fn vk_tcache_set_clamp(stage: i32, clamp: bool);
    pub fn vk_tcache_frame_done(frame: i32);
    pub fn vk_tcache_alloc_slot(view: vk::ImageView) -> i32;
    pub fn vk_tcache_free_slot(slot: i32);
    // (vk_log is a C variadic, called from Rust through the glue's vkh_log_line.)
}
/// C char, for the declarations of the lanes.
pub type CChar = c_char;
