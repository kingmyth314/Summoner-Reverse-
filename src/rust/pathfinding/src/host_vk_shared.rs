//! Round 14 stage 2 (2026-12-22): what the Vulkan back end's units share (src/decomp/modern/vk_internal.h), for the two Vulkan
//! lanes (vk_a: vk_device.cpp, vk_post.cpp; vk_b: vk_dispatch, vk_draw, vk_tcache, vk_scene_level, vk_scene_mesh). Notes:
//! src/rust/notes/vk_host.md.
//!
//! - The structures of vk_internal.h with the C layout (`#[repr(C)]`, ash's types); the sizes and offsets below are asserted
//!   with the same numbers by the C++ (modern/rust_vk_draw.cpp, static_assert).
//! - The data and functions of vk_device.cpp / vk_post.cpp, reached by their C names (vk_internal.h declares them extern "C" since round 14 stage 2,
//!   vk_a). Which side defines them (the C++ or vk_a's Rust) does not matter here: the link resolves the name.
//! - The PFN_vk* pointers vk_device.cpp loads (C names, plain globals), read through `vkf!`.
#![allow(non_upper_case_globals, non_snake_case, dead_code)]

use ash::vk;
use core::ffi::{c_char, c_void};

pub const VK_FRAMES: usize = 2;
pub const VK_MAX_TEXTURES: u32 = 4096;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkBuffer {
    pub buffer: vk::Buffer,
    pub memory: vk::DeviceMemory,
    pub mapped: *mut c_void,
    pub size: vk::DeviceSize,
}
impl VkBuffer {
    pub const fn zero() -> Self {
        VkBuffer { buffer: vk::Buffer::null(), memory: vk::DeviceMemory::null(), mapped: core::ptr::null_mut(), size: 0 }
    }
}

/// vk_context (vkc).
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

/// vk_frame: one frame in flight.
#[repr(C)]
pub struct VkFrame {
    pub pool: vk::CommandPool,
    pub cmd: vk::CommandBuffer,
    pub acquired: vk::Semaphore,
    pub done: vk::Fence,
    pub vertices: VkBuffer,
    pub vertex_used: vk::DeviceSize,
    pub indices: VkBuffer,
    pub index_used: vk::DeviceSize,
}

/// vk_frame_stats ([Debug] VulkanTiming).
#[repr(C)]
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

/// vk_vertex: one vertex as modern/shaders/gr.vert takes it.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct VkVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: u32,
    pub uv0: [f32; 4],
    pub uv1: [f32; 4],
}

// The numbers the C++ asserts too (modern/rust_vk_draw.cpp).
const _: () = assert!(core::mem::size_of::<VkBuffer>() == 32);
const _: () = assert!(core::mem::size_of::<VkFrame>() == 112 && core::mem::offset_of!(VkFrame, vertices) == 32);
const _: () = assert!(core::mem::offset_of!(VkFrame, index_used) == 104);
const _: () = assert!(core::mem::size_of::<VkFrameStats>() == 64 && core::mem::offset_of!(VkFrameStats, present_ms) == 56);
const _: () = assert!(core::mem::size_of::<VkVertex>() == 48 && core::mem::offset_of!(VkVertex, uv1) == 32);
pub const VKC_SIZE: usize = core::mem::size_of::<VkContext>();
pub const VKC_OFF_DEVICE: usize = core::mem::offset_of!(VkContext, device);
pub const VKC_OFF_SWAP_FORMAT: usize = core::mem::offset_of!(VkContext, swap_format);
pub const VKC_OFF_TARGET_EXTENT: usize = core::mem::offset_of!(VkContext, target_extent);
pub const VKC_OFF_DEPTH_FORMAT: usize = core::mem::offset_of!(VkContext, depth_format);
pub const VKC_OFF_SAMPLES: usize = core::mem::offset_of!(VkContext, samples);
pub const VKC_OFF_FSE_WANTED: usize = core::mem::offset_of!(VkContext, fse_wanted);
pub const VKC_OFF_VALIDATION_ERRORS: usize = core::mem::offset_of!(VkContext, validation_errors);
// Observed 2026-12-22 with clang++ x86_64-w64-mingw32 on vk_internal.h (the C++ asserts the same in rust_vk_draw.cpp).
const _: () = assert!(VKC_SIZE == 1672);
const _: () = assert!(VKC_OFF_DEVICE == 1360 && VKC_OFF_SWAP_FORMAT == 1408 && VKC_OFF_TARGET_EXTENT == 1424);
const _: () = assert!(VKC_OFF_DEPTH_FORMAT == 1584 && VKC_OFF_SAMPLES == 1616 && VKC_OFF_FSE_WANTED == 1648);
const _: () = assert!(VKC_OFF_VALIDATION_ERRORS == 1668);

// vk_device.cpp's data (C names).
extern "C" {
    pub static mut vkc: VkContext;
    pub static mut vk_frames: [VkFrame; VK_FRAMES];
    pub static mut vk_frame_index: i32;
    pub static mut vk_image_index: u32;
    pub static mut vk_recording: bool;
    pub static mut vk_stats: VkFrameStats;
    pub static mut vk_timing: bool;
}

// vk_device.cpp's functions (C names: vk_internal.h declares them extern "C" since round 14 stage 2).
extern "C" {
    pub fn vk_cmd() -> vk::CommandBuffer;
    pub fn vk_wait_idle();
    pub fn vk_memory_type(type_bits: u32, flags: vk::MemoryPropertyFlags) -> u32;
    pub fn vk_create_buffer(size: vk::DeviceSize, usage: vk::BufferUsageFlags, host_visible: bool, out: *mut VkBuffer) -> bool;
    pub fn vk_destroy_buffer(b: *mut VkBuffer);
    pub fn vk_begin_transfer() -> vk::CommandBuffer;
    pub fn vk_end_transfer();
    pub fn vk_read_window(x: i32, y: i32, w: i32, h: i32, bgra: *mut u8);
    pub fn vk_game_to_window(scale: *mut f32, off_x: *mut f32, off_y: *mut f32);
    pub fn vk_now_ms() -> f64;
    pub fn vk_log(fmt: *const c_char, ...);
}

/// The PFN_vk* globals of vk_device.cpp: `vkf!(vkCmdDraw)(args)` calls through the pointer the loader stored.
#[macro_export]
macro_rules! vkf {
    ($name:ident) => {
        // The loader filled every pointer before the back end's first call (vk_init fails otherwise).
        unsafe { (*core::ptr::addr_of!($crate::host_vk_shared::pfn::$name)).unwrap_unchecked() }
    };
}

pub mod pfn {
    use ash::vk;
    // Only the ones vk_b's units call; vk_a may add its own.
    extern "C" {
        pub static mut vkCreateShaderModule: Option<vk::PFN_vkCreateShaderModule>;
        pub static mut vkDestroyShaderModule: Option<vk::PFN_vkDestroyShaderModule>;
        pub static mut vkCreateGraphicsPipelines: Option<vk::PFN_vkCreateGraphicsPipelines>;
        pub static mut vkDestroyPipeline: Option<vk::PFN_vkDestroyPipeline>;
        pub static mut vkCreateSampler: Option<vk::PFN_vkCreateSampler>;
        pub static mut vkDestroySampler: Option<vk::PFN_vkDestroySampler>;
        pub static mut vkCreateDescriptorSetLayout: Option<vk::PFN_vkCreateDescriptorSetLayout>;
        pub static mut vkDestroyDescriptorSetLayout: Option<vk::PFN_vkDestroyDescriptorSetLayout>;
        pub static mut vkCreateDescriptorPool: Option<vk::PFN_vkCreateDescriptorPool>;
        pub static mut vkDestroyDescriptorPool: Option<vk::PFN_vkDestroyDescriptorPool>;
        pub static mut vkAllocateDescriptorSets: Option<vk::PFN_vkAllocateDescriptorSets>;
        pub static mut vkUpdateDescriptorSets: Option<vk::PFN_vkUpdateDescriptorSets>;
        pub static mut vkCreatePipelineLayout: Option<vk::PFN_vkCreatePipelineLayout>;
        pub static mut vkDestroyPipelineLayout: Option<vk::PFN_vkDestroyPipelineLayout>;
        pub static mut vkCmdBindDescriptorSets: Option<vk::PFN_vkCmdBindDescriptorSets>;
        pub static mut vkCmdBindPipeline: Option<vk::PFN_vkCmdBindPipeline>;
        pub static mut vkCmdSetPrimitiveTopology: Option<vk::PFN_vkCmdSetPrimitiveTopology>;
        pub static mut vkCmdSetDepthTestEnable: Option<vk::PFN_vkCmdSetDepthTestEnable>;
        pub static mut vkCmdSetDepthWriteEnable: Option<vk::PFN_vkCmdSetDepthWriteEnable>;
        pub static mut vkCmdSetDepthCompareOp: Option<vk::PFN_vkCmdSetDepthCompareOp>;
        pub static mut vkCmdSetViewport: Option<vk::PFN_vkCmdSetViewport>;
        pub static mut vkCmdSetScissor: Option<vk::PFN_vkCmdSetScissor>;
        pub static mut vkCmdPushConstants: Option<vk::PFN_vkCmdPushConstants>;
        pub static mut vkCmdBindVertexBuffers: Option<vk::PFN_vkCmdBindVertexBuffers>;
        pub static mut vkCmdBindIndexBuffer: Option<vk::PFN_vkCmdBindIndexBuffer>;
        pub static mut vkCmdDraw: Option<vk::PFN_vkCmdDraw>;
        pub static mut vkCmdDrawIndexed: Option<vk::PFN_vkCmdDrawIndexed>;
        pub static mut vkCmdClearAttachments: Option<vk::PFN_vkCmdClearAttachments>;
        pub static mut vkAllocateMemory: Option<vk::PFN_vkAllocateMemory>;
        pub static mut vkFreeMemory: Option<vk::PFN_vkFreeMemory>;
        pub static mut vkCreateImage: Option<vk::PFN_vkCreateImage>;
        pub static mut vkDestroyImage: Option<vk::PFN_vkDestroyImage>;
        pub static mut vkGetImageMemoryRequirements: Option<vk::PFN_vkGetImageMemoryRequirements>;
        pub static mut vkBindImageMemory: Option<vk::PFN_vkBindImageMemory>;
        pub static mut vkCreateImageView: Option<vk::PFN_vkCreateImageView>;
        pub static mut vkDestroyImageView: Option<vk::PFN_vkDestroyImageView>;
        pub static mut vkCmdPipelineBarrier2: Option<vk::PFN_vkCmdPipelineBarrier2>;
        pub static mut vkCmdCopyBufferToImage: Option<vk::PFN_vkCmdCopyBufferToImage>;
    }
}
