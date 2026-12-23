//! The Vulkan back end's device and end-of-frame passes in Rust: round 14 stage 2, vk_a (2026-12-22, notes/vk_host.md).
//! C++ define RUST_HOST_VK_DEVICE, cargo feature host_vk_device (with ash, host_vulkan).
//!
//! - `device`: modern/vk_device.cpp (the loader, the instance and its validation messenger, the device, the swapchain with
//!   full-screen exclusive, the frames, transfers, read-backs, the frame's end);
//! - `post`: modern/vk_post.cpp (brightness, the FAST badge, RenderScale's scene image, FSR 1 and the box filter);
//! - `sys`: the glue's shims (modern/rust_host_vk_device.cpp) and the log line.
//!
//! The public names (vk_internal.h's, C linkage) are defined here and pick `[Debug] RustHost`: 0 forwards to the C++
//! (`cpp_*`, vk_device_cnames.h), 1 runs the Rust body; under the retire row (feature retired_host_vk_device) the C++ is
//! gone and only the Rust runs. vk.h's six entries keep their public (C++) definitions in the glue, which picks the
//! side and calls the `rs_vk_*` functions at the end of this file. The shared state is `host_vk_shared`'s.
#![allow(clippy::missing_safety_doc)]

#[macro_use]
pub mod sys;
pub mod device;
pub mod post;

use ash::vk;
use core::ffi::c_void;
use crate::host_vk_shared::VkBufferRec;

/// One public name: the C++ (`cpp`) under RustHost=0, else the Rust body.
macro_rules! public {
    ($name:ident, $cpp:ident, $rs:path, ($($a:ident: $t:ty),*) $(-> $r:ty)?) => {
        #[cfg(not(feature = "retired_host_vk_device"))]
        extern "C" {
            fn $cpp($($a: $t),*) $(-> $r)?;
        }
        #[no_mangle]
        pub unsafe extern "C" fn $name($($a: $t),*) $(-> $r)? {
            #[cfg(not(feature = "retired_host_vk_device"))]
            if crate::glue::rust_host() == 0 {
                return $cpp($($a),*);
            }
            $rs($($a),*)
        }
    };
}

// vk_device.cpp's
public!(vk_now_ms, cpp_vk_now_ms, device::rs_vk_now_ms, () -> f64);
public!(vk_present_intervals, cpp_vk_present_intervals, device::rs_vk_present_intervals, (now: f64));
public!(vk_memory_type, cpp_vk_memory_type, device::rs_vk_memory_type, (type_bits: u32, flags: vk::MemoryPropertyFlags) -> u32);
public!(vk_create_buffer, cpp_vk_create_buffer, device::rs_vk_create_buffer,
    (size: vk::DeviceSize, usage: vk::BufferUsageFlags, host_visible: bool, out: *mut VkBufferRec) -> bool);
public!(vk_destroy_buffer, cpp_vk_destroy_buffer, device::rs_vk_destroy_buffer, (b: *mut VkBufferRec));
public!(vk_image_barrier, cpp_vk_image_barrier, device::rs_vk_image_barrier,
    (cmd: vk::CommandBuffer, image: vk::Image, aspect: vk::ImageAspectFlags, from: vk::ImageLayout, to: vk::ImageLayout,
     src_stage: vk::PipelineStageFlags2, src_access: vk::AccessFlags2, dst_stage: vk::PipelineStageFlags2, dst_access: vk::AccessFlags2));
public!(vk_resume_rendering, cpp_vk_resume_rendering, device::rs_vk_resume_rendering, ());
public!(vk_suspend_rendering, cpp_vk_suspend_rendering, device::rs_vk_suspend_rendering, ());
public!(vk_target_image, cpp_vk_target_image, device::rs_vk_target_image, () -> vk::Image);
public!(vk_target_view, cpp_vk_target_view, device::rs_vk_target_view, () -> vk::ImageView);
public!(vk_begin_frame, cpp_vk_begin_frame, device::rs_vk_begin_frame, ());
public!(vk_end_frame, cpp_vk_end_frame, device::rs_vk_end_frame, ());
public!(vk_cmd, cpp_vk_cmd, device::rs_vk_cmd, () -> vk::CommandBuffer);
public!(vk_wait_idle, cpp_vk_wait_idle, device::rs_vk_wait_idle, ());
public!(vk_begin_transfer, cpp_vk_begin_transfer, device::rs_vk_begin_transfer, () -> vk::CommandBuffer);
public!(vk_end_transfer, cpp_vk_end_transfer, device::rs_vk_end_transfer, ());
public!(vk_read_window, cpp_vk_read_window, device::rs_vk_read_window, (x: i32, y: i32, w: i32, h: i32, bgra: *mut u8));
public!(vk_read_swapchain, cpp_vk_read_swapchain, device::rs_vk_read_swapchain, (x: i32, y: i32, w: i32, h: i32, bgra: *mut u8));
public!(vk_game_to_window, cpp_vk_game_to_window, device::rs_vk_game_to_window, (scale: *mut f32, off_x: *mut f32, off_y: *mut f32));
// vk_post.cpp's
public!(vk_post_init, cpp_vk_post_init, post::rs_vk_post_init, () -> bool);
public!(vk_post_close, cpp_vk_post_close, post::rs_vk_post_close, ());
public!(vk_post_frame, cpp_vk_post_frame, post::rs_vk_post_frame, (cmd: vk::CommandBuffer));
public!(vk_post_resize, cpp_vk_post_resize, post::rs_vk_post_resize, () -> bool);
public!(vk_post_set_samples, cpp_vk_post_set_samples, post::rs_vk_post_set_samples, () -> bool);

// ---- vk.h's six, for the glue (it picks the side) ----
#[no_mangle]
pub unsafe extern "C" fn rs_vk_init(hwnd: *mut c_void) -> i32 {
    device::rs_vk_init(hwnd) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_vk_init_context(_hwnd: *mut c_void) {
    device::rs_vk_init_context_body();
}
// gr_opengl_init's place: the same as init_context (the C++'s vk_gr_init calls vk_init_context).
#[no_mangle]
pub unsafe extern "C" fn rs_vk_gr_init(_hwnd: *mut c_void) {
    device::rs_vk_init_context_body();
}
#[no_mangle]
pub unsafe extern "C" fn rs_vk_window_active(active: i32) {
    device::rs_vk_window_active_body(active != 0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vk_gr_opengl_close() {
    device::rs_vk_close_body();
}
#[no_mangle]
pub unsafe extern "C" fn rs_vk_gr_opengl_flip() {
    device::rs_vk_flip_body();
}
