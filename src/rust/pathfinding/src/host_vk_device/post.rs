//! modern/vk_post.cpp in Rust: the end of a frame (the brightness pass, the FAST badge drawn by GDI, [Display]
//! RenderScale's scene image and its pass into the window through FSR 1 or the box filter). Function for function as the
//! C++; the shaders are the same glslc words (host_ffi::vk_shaders, build.rs).
#![allow(non_upper_case_globals, static_mut_refs, unused_must_use, clippy::missing_safety_doc)]

use super::device::{
    color_range, rs_vk_image_barrier as vk_image_barrier, rs_vk_resume_rendering as vk_resume_rendering,
    rs_vk_suspend_rendering as vk_suspend_rendering, rs_vk_target_image as vk_target_image,
};
use super::sys::*;
use crate::host_ffi::vk_shaders::*;
use crate::host_vk_shared::*;
use ash::vk;
use core::ffi::{c_char, c_void};
use core::ptr::{null, null_mut};

#[derive(Clone, Copy)]
struct PostImage {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    slot: i32,
    w: i32,
    h: i32,
}
impl PostImage {
    const ZERO: Self = Self { image: vk::Image::null(), memory: vk::DeviceMemory::null(), view: vk::ImageView::null(), slot: 0, w: 0, h: 0 };
}

static mut vk_post_pipeline: vk::Pipeline = vk::Pipeline::null(); // post.frag with the target's depth attachment format
static mut vk_post_pipeline_window: vk::Pipeline = vk::Pipeline::null(); // post.frag for a colour image alone
static mut vk_easu_pipeline: vk::Pipeline = vk::Pipeline::null();
static mut vk_rcas_pipeline: vk::Pipeline = vk::Pipeline::null();
static mut vk_down_pipeline: vk::Pipeline = vk::Pipeline::null();
static mut vk_copy: PostImage = PostImage::ZERO; // the frame's copy for the brightness pass
static mut vk_scene: PostImage = PostImage::ZERO; // RenderScale: what the game draws into
static mut vk_mid: PostImage = PostImage::ZERO; // RenderScale below 1: EASU's output, RCAS's input
static mut vk_fsr_sharpness: f32 = 0.2;
static mut vk_badge: PostImage = PostImage::ZERO;
static mut vk_badge_staging: VkBufferRec = VkBufferRec::ZERO;
static mut vk_badge_text: [c_char; 32] = [0; 32];
static mut vk_badge_fh: i32 = 0;

#[repr(C)]
struct PostPush {
    origin: [f32; 2],
    e: f32,
    slot: u32,
    mode: u32,
}

// The scale pass's shaders (fsr_easu.frag, fsr_rcas.frag, downscale.frag).
#[repr(C)]
struct ScalePush {
    in_size: [f32; 2],
    out_size: [f32; 2],
    slot: u32,
    sharpness: f32,
}

unsafe fn vk_post_destroy_image(p: *mut PostImage) {
    if (*p).view != vk::ImageView::null() {
        vkf!(vkDestroyImageView)(vkc.device, (*p).view, null());
    }
    if (*p).image != vk::Image::null() {
        vkf!(vkDestroyImage)(vkc.device, (*p).image, null());
    }
    if (*p).memory != vk::DeviceMemory::null() {
        vkf!(vkFreeMemory)(vkc.device, (*p).memory, null());
    }
    vk_tcache_free_slot((*p).slot);
    *p = PostImage::ZERO;
    (*p).slot = -1;
}

const DEFAULT_USAGE: vk::ImageUsageFlags = vk::ImageUsageFlags::from_raw(vk::ImageUsageFlags::SAMPLED.as_raw() | vk::ImageUsageFlags::TRANSFER_DST.as_raw());

unsafe fn vk_post_make_image(p: *mut PostImage, w: i32, h: i32, format: vk::Format, usage: vk::ImageUsageFlags) -> bool {
    // An image in use by the frame before goes once the queue is idle (a resize or a new badge text: rare).
    if (*p).image != vk::Image::null() {
        vkf!(vkQueueWaitIdle)(vkc.queue);
        vk_post_destroy_image(p);
    }
    let ii = vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format,
        extent: vk::Extent3D { width: w as u32, height: h as u32, depth: 1 },
        mip_levels: 1,
        array_layers: 1,
        samples: vk::SampleCountFlags::TYPE_1,
        tiling: vk::ImageTiling::OPTIMAL,
        usage,
        ..Default::default()
    };
    if vkf!(vkCreateImage)(vkc.device, &ii, null(), &raw mut (*p).image) != vk::Result::SUCCESS {
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetImageMemoryRequirements)(vkc.device, (*p).image, &mut req);
    let ai = vk::MemoryAllocateInfo {
        allocation_size: req.size,
        memory_type_index: vk_memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL),
        ..Default::default()
    };
    if vkf!(vkAllocateMemory)(vkc.device, &ai, null(), &raw mut (*p).memory) != vk::Result::SUCCESS {
        vk_post_destroy_image(p);
        return false;
    }
    vkf!(vkBindImageMemory)(vkc.device, (*p).image, (*p).memory, 0);
    let vi = vk::ImageViewCreateInfo {
        image: (*p).image,
        view_type: vk::ImageViewType::TYPE_2D,
        format,
        subresource_range: color_range(vk::ImageAspectFlags::COLOR),
        ..Default::default()
    };
    vkf!(vkCreateImageView)(vkc.device, &vi, null(), &raw mut (*p).view);
    (*p).slot = vk_tcache_alloc_slot((*p).view);
    (*p).w = w;
    (*p).h = h;
    if (*p).slot < 0 {
        vk_post_destroy_image(p);
        return false;
    }
    true
}

// A pipeline drawing post.vert's triangle with the fragment shader: into the target (with its depth attachment
// format, as the game's rendering pass has it) or into a colour image alone.
unsafe fn vk_post_make_pipeline(spv: &[u32], with_depth: bool) -> vk::Pipeline {
    let mut vert = vk::ShaderModule::null();
    let mut frag = vk::ShaderModule::null();
    let mut ci = vk::ShaderModuleCreateInfo { code_size: core::mem::size_of_val(&vk_spv_post_vert), p_code: vk_spv_post_vert.as_ptr(), ..Default::default() };
    vkf!(vkCreateShaderModule)(vkc.device, &ci, null(), &mut vert);
    ci.code_size = core::mem::size_of_val(spv);
    ci.p_code = spv.as_ptr();
    vkf!(vkCreateShaderModule)(vkc.device, &ci, null(), &mut frag);
    let stages = [
        vk::PipelineShaderStageCreateInfo { stage: vk::ShaderStageFlags::VERTEX, module: vert, p_name: c"main".as_ptr(), ..Default::default() },
        vk::PipelineShaderStageCreateInfo { stage: vk::ShaderStageFlags::FRAGMENT, module: frag, p_name: c"main".as_ptr(), ..Default::default() },
    ];
    let vi = vk::PipelineVertexInputStateCreateInfo::default();
    let ia = vk::PipelineInputAssemblyStateCreateInfo { topology: vk::PrimitiveTopology::TRIANGLE_LIST, ..Default::default() };
    let vp = vk::PipelineViewportStateCreateInfo { viewport_count: 1, scissor_count: 1, ..Default::default() };
    let rs = vk::PipelineRasterizationStateCreateInfo {
        polygon_mode: vk::PolygonMode::FILL,
        cull_mode: vk::CullModeFlags::NONE,
        line_width: 1.0,
        ..Default::default()
    };
    // Inside the game's rendering pass (with_depth) the colour attachment is the multisampled image under [Display]
    // Antialiasing; the window passes draw into single-sample images.
    let ms = vk::PipelineMultisampleStateCreateInfo {
        rasterization_samples: if with_depth && vkc.samples.as_raw() != 0 { vkc.samples } else { vk::SampleCountFlags::TYPE_1 },
        ..Default::default()
    };
    let ds = vk::PipelineDepthStencilStateCreateInfo::default();
    let att = vk::PipelineColorBlendAttachmentState { color_write_mask: vk::ColorComponentFlags::RGBA, ..Default::default() };
    let cb = vk::PipelineColorBlendStateCreateInfo { attachment_count: 1, p_attachments: &att, ..Default::default() };
    let dyn_ = [
        vk::DynamicState::VIEWPORT,
        vk::DynamicState::SCISSOR,
        vk::DynamicState::DEPTH_TEST_ENABLE,
        vk::DynamicState::DEPTH_WRITE_ENABLE,
        vk::DynamicState::PRIMITIVE_TOPOLOGY,
    ];
    let dy = vk::PipelineDynamicStateCreateInfo { dynamic_state_count: dyn_.len() as u32, p_dynamic_states: dyn_.as_ptr(), ..Default::default() };
    let rinfo = vk::PipelineRenderingCreateInfo {
        color_attachment_count: 1,
        p_color_attachment_formats: &raw const vkc.swap_format,
        depth_attachment_format: if with_depth { vkc.depth_format } else { vk::Format::UNDEFINED },
        ..Default::default()
    };
    let pi = vk::GraphicsPipelineCreateInfo {
        p_next: &rinfo as *const _ as *const c_void,
        stage_count: 2,
        p_stages: stages.as_ptr(),
        p_vertex_input_state: &vi,
        p_input_assembly_state: &ia,
        p_viewport_state: &vp,
        p_rasterization_state: &rs,
        p_multisample_state: &ms,
        p_depth_stencil_state: &ds,
        p_color_blend_state: &cb,
        p_dynamic_state: &dy,
        layout: vk_draw_pipeline_layout(), // the same set and push range as the game's pipelines
        ..Default::default()
    };
    let mut pipeline = vk::Pipeline::null();
    if vert != vk::ShaderModule::null()
        && frag != vk::ShaderModule::null()
        && vkf!(vkCreateGraphicsPipelines)(vkc.device, vk::PipelineCache::null(), 1, &pi, null(), &mut pipeline) != vk::Result::SUCCESS
    {
        pipeline = vk::Pipeline::null();
    }
    if vert != vk::ShaderModule::null() {
        vkf!(vkDestroyShaderModule)(vkc.device, vert, null());
    }
    if frag != vk::ShaderModule::null() {
        vkf!(vkDestroyShaderModule)(vkc.device, frag, null());
    }
    pipeline
}

/// [Display] FsrSharpness as used: 0 to 2.
pub fn fsr_sharpness(v: f64) -> f32 {
    let v = v as f32;
    if v < 0.0 { 0.0 } else if v > 2.0 { 2.0 } else { v }
}

/// settings/live.rs: read at each frame's scale pass, so a change is there at the next frame.
pub unsafe fn live_sharpness(new: Option<f32>) -> f32 {
    if let Some(v) = new {
        vk_fsr_sharpness = v;
    }
    vk_fsr_sharpness
}

pub unsafe fn rs_vk_post_init() -> bool {
    vk_copy.slot = -1;
    vk_badge.slot = -1;
    vk_scene.slot = -1;
    vk_mid.slot = -1;
    let s = ini_str32(c"Display", c"FsrSharpness", c"0.2");
    vk_fsr_sharpness = fsr_sharpness(atof(s.as_ptr()));
    vk_post_pipeline = vk_post_make_pipeline(&vk_spv_post_frag, true);
    vk_post_pipeline_window = vk_post_make_pipeline(&vk_spv_post_frag, false);
    vk_easu_pipeline = vk_post_make_pipeline(&vk_spv_fsr_easu_frag, false);
    vk_rcas_pipeline = vk_post_make_pipeline(&vk_spv_fsr_rcas_frag, false);
    vk_down_pipeline = vk_post_make_pipeline(&vk_spv_downscale_frag, false);
    let n = vk::Pipeline::null();
    vk_post_pipeline != n && vk_post_pipeline_window != n && vk_easu_pipeline != n && vk_rcas_pipeline != n && vk_down_pipeline != n
}

pub unsafe fn rs_vk_post_set_samples() -> bool {
    if vk_post_pipeline != vk::Pipeline::null() {
        vkf!(vkDestroyPipeline)(vkc.device, vk_post_pipeline, null());
    }
    vk_post_pipeline = vk_post_make_pipeline(&vk_spv_post_frag, true);
    vk_post_pipeline != vk::Pipeline::null()
}

pub unsafe fn rs_vk_post_resize() -> bool {
    vk_post_destroy_image(&raw mut vk_scene);
    vk_post_destroy_image(&raw mut vk_mid);
    vkc.scene_image = vk::Image::null();
    vkc.scene_view = vk::ImageView::null();
    vkc.target_extent = vkc.extent;
    if vkc.render_scale == 1.0 {
        return true;
    }
    let max_size = vkc.gpu_props.limits.max_image_dimension2_d;
    let w = (vkc.extent.width as f32 * vkc.render_scale + 0.5f32) as i32;
    let h = (vkc.extent.height as f32 * vkc.render_scale + 0.5f32) as i32;
    if w < 1 || h < 1 || w as u32 > max_size || h as u32 > max_size {
        return false;
    }
    let target = vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_SRC;
    if !vk_post_make_image(&raw mut vk_scene, w, h, vkc.swap_format, target) {
        return false;
    }
    if vkc.render_scale < 1.0
        && !vk_post_make_image(
            &raw mut vk_mid,
            vkc.extent.width as i32,
            vkc.extent.height as i32,
            vkc.swap_format,
            vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        )
    {
        vk_post_destroy_image(&raw mut vk_scene);
        return false;
    }
    vkc.scene_image = vk_scene.image;
    vkc.scene_view = vk_scene.view;
    vkc.target_extent.width = w as u32;
    vkc.target_extent.height = h as u32;
    true
}

pub unsafe fn rs_vk_post_close() {
    vk_post_destroy_image(&raw mut vk_copy);
    vk_post_destroy_image(&raw mut vk_badge);
    vk_post_destroy_image(&raw mut vk_scene);
    vk_post_destroy_image(&raw mut vk_mid);
    vkc.scene_image = vk::Image::null();
    vkc.scene_view = vk::ImageView::null();
    vk_destroy_buffer(&raw mut vk_badge_staging);
    let pipelines: [*mut vk::Pipeline; 5] =
        [&raw mut vk_post_pipeline, &raw mut vk_post_pipeline_window, &raw mut vk_easu_pipeline, &raw mut vk_rcas_pipeline, &raw mut vk_down_pipeline];
    for p in pipelines {
        if *p != vk::Pipeline::null() {
            vkf!(vkDestroyPipeline)(vkc.device, *p, null());
        }
        *p = vk::Pipeline::null();
    }
    vk_badge_text[0] = 0;
    vk_badge_fh = 0;
}

// Draws the post pipeline's triangle over [x, y, w, h] of an image of size ext, reading image slot with origin at (x, y).
#[allow(clippy::too_many_arguments)]
unsafe fn vk_post_draw(cmd: vk::CommandBuffer, pipeline: vk::Pipeline, ext: vk::Extent2D, x: i32, y: i32, w: i32, h: i32, slot: i32, mode: u32, e: f32) {
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
    let vp = vk::Viewport { x: 0.0, y: 0.0, width: ext.width as f32, height: ext.height as f32, min_depth: 0.0, max_depth: 1.0 };
    vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
    let x0 = if x < 0 { 0 } else { x };
    let y0 = if y < 0 { 0 } else { y };
    let x1 = if x + w > ext.width as i32 { ext.width as i32 } else { x + w };
    let y1 = if y + h > ext.height as i32 { ext.height as i32 } else { y + h };
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let sc = vk::Rect2D { offset: vk::Offset2D { x: x0, y: y0 }, extent: vk::Extent2D { width: (x1 - x0) as u32, height: (y1 - y0) as u32 } };
    vkf!(vkCmdSetScissor)(cmd, 0, 1, &sc);
    vkf!(vkCmdSetDepthTestEnable)(cmd, vk::FALSE);
    vkf!(vkCmdSetDepthWriteEnable)(cmd, vk::FALSE);
    vkf!(vkCmdSetPrimitiveTopology)(cmd, vk::PrimitiveTopology::TRIANGLE_LIST);
    let pc = PostPush { origin: [x as f32, y as f32], e, slot: slot as u32, mode };
    vkf!(vkCmdPushConstants)(
        cmd,
        vk_draw_pipeline_layout(),
        vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
        0,
        core::mem::size_of::<PostPush>() as u32,
        &pc as *const _ as *const c_void,
    );
    vkf!(vkCmdDraw)(cmd, 3, 1, 0, 0);
}

unsafe fn vk_post_brightness(cmd: vk::CommandBuffer, gamma: f32) {
    let w = vkc.target_extent.width as i32;
    let h = vkc.target_extent.height as i32;
    if (vk_copy.w != w || vk_copy.h != h) && !vk_post_make_image(&raw mut vk_copy, w, h, vkc.swap_format, DEFAULT_USAGE) {
        return;
    }
    vk_suspend_rendering();
    let swap = vk_target_image();
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    use vk::PipelineStageFlags2 as P;
    let c = vk::ImageAspectFlags::COLOR;
    vk_image_barrier(cmd, swap, c, L::COLOR_ATTACHMENT_OPTIMAL, L::TRANSFER_SRC_OPTIMAL, P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_WRITE, P::COPY, A::TRANSFER_READ);
    vk_image_barrier(cmd, vk_copy.image, c, L::UNDEFINED, L::TRANSFER_DST_OPTIMAL, P::FRAGMENT_SHADER, A::empty(), P::COPY, A::TRANSFER_WRITE);
    let sub = vk::ImageSubresourceLayers { aspect_mask: c, mip_level: 0, base_array_layer: 0, layer_count: 1 };
    let region = vk::ImageCopy {
        src_subresource: sub,
        src_offset: vk::Offset3D::default(),
        dst_subresource: sub,
        dst_offset: vk::Offset3D::default(),
        extent: vk::Extent3D { width: w as u32, height: h as u32, depth: 1 },
    };
    vkf!(vkCmdCopyImage)(cmd, swap, L::TRANSFER_SRC_OPTIMAL, vk_copy.image, L::TRANSFER_DST_OPTIMAL, 1, &region);
    vk_image_barrier(cmd, vk_copy.image, c, L::TRANSFER_DST_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, P::COPY, A::TRANSFER_WRITE, P::FRAGMENT_SHADER, A::SHADER_SAMPLED_READ);
    vk_image_barrier(cmd, swap, c, L::TRANSFER_SRC_OPTIMAL, L::COLOR_ATTACHMENT_OPTIMAL, P::COPY, A::TRANSFER_READ, P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_WRITE);
    vk_resume_rendering();
    vk_post_draw(cmd, vk_post_pipeline, vkc.target_extent, 0, 0, w, h, vk_copy.slot, 0, 1.0f32 / gamma);
}

#[repr(C)]
struct BitmapInfo {
    // BITMAPINFOHEADER
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
    bmi_colors: [u32; 1],
}
extern "system" {
    fn CreateCompatibleDC(dc: *mut c_void) -> *mut c_void;
    fn CreateDIBSection(dc: *mut c_void, bi: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, section: *mut c_void, offset: u32) -> *mut c_void;
    fn SelectObject(dc: *mut c_void, obj: *mut c_void) -> *mut c_void;
    fn CreateFontA(
        h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out_prec: u32,
        clip_prec: u32, quality: u32, pitch: u32, face: *const c_char,
    ) -> *mut c_void;
    fn SetBkMode(dc: *mut c_void, mode: i32) -> i32;
    fn SetTextColor(dc: *mut c_void, color: u32) -> u32;
    fn TextOutA(dc: *mut c_void, x: i32, y: i32, s: *const c_char, n: i32) -> i32;
    fn GdiFlush() -> i32;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn DeleteDC(dc: *mut c_void) -> i32;
}

// The badge's image: a black box with the text in gold, drawn by GDI (as modern_speed_badge's glCallLists text).
unsafe fn vk_post_badge_image(cmd: vk::CommandBuffer, text: *const c_char, fh: i32, bw: i32, bh: i32, pad: i32) -> bool {
    if strcmp(text, vk_badge_text.as_ptr()) == 0 && fh == vk_badge_fh && vk_badge.image != vk::Image::null() {
        return true;
    }
    let bi = BitmapInfo {
        bi_size: 40,
        bi_width: bw,
        bi_height: -bh, // top-down
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0, // BI_RGB
        bi_size_image: 0,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
        bmi_colors: [0],
    };
    let mut bits: *mut c_void = null_mut();
    let dc = CreateCompatibleDC(null_mut());
    let bmp = CreateDIBSection(dc, &bi, 0 /* DIB_RGB_COLORS */, &mut bits, null_mut(), 0);
    if dc.is_null() || bmp.is_null() || bits.is_null() {
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        if !dc.is_null() {
            DeleteDC(dc);
        }
        return false;
    }
    let old_bmp = SelectObject(dc, bmp);
    core::ptr::write_bytes(bits as *mut u8, 0, bw as usize * bh as usize * 4);
    // FW_BOLD, ANSI_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, DEFAULT_PITCH
    let font = CreateFontA(-fh, 0, 0, 0, 700, 0, 0, 0, 0, 0, 0, 4, 0, c"Arial".as_ptr());
    let old_font = SelectObject(dc, font);
    SetBkMode(dc, 1 /* TRANSPARENT */);
    SetTextColor(dc, 255 | (209 << 8) | (64 << 16)); // RGB(255, 209, 64): gold (1.0, 0.82, 0.25), like the game's highlight text
    TextOutA(dc, pad, pad, text, strlen(text) as i32);
    GdiFlush();
    let mut ok = vk_post_make_image(&raw mut vk_badge, bw, bh, vk::Format::B8G8R8A8_UNORM, DEFAULT_USAGE);
    if ok && (vk_badge_staging.buffer == vk::Buffer::null() || vk_badge_staging.size < bw as u64 * bh as u64 * 4) {
        vk_destroy_buffer(&raw mut vk_badge_staging);
        ok = vk_create_buffer(bw as u64 * bh as u64 * 4, vk::BufferUsageFlags::TRANSFER_SRC, true, &raw mut vk_badge_staging);
    }
    if ok {
        core::ptr::copy_nonoverlapping(bits as *const u8, vk_badge_staging.mapped as *mut u8, bw as usize * bh as usize * 4);
        use vk::AccessFlags2 as A;
        use vk::ImageLayout as L;
        use vk::PipelineStageFlags2 as P;
        let c = vk::ImageAspectFlags::COLOR;
        vk_image_barrier(cmd, vk_badge.image, c, L::UNDEFINED, L::TRANSFER_DST_OPTIMAL, P::NONE, A::empty(), P::COPY, A::TRANSFER_WRITE);
        let region = vk::BufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers { aspect_mask: c, mip_level: 0, base_array_layer: 0, layer_count: 1 },
            image_offset: vk::Offset3D::default(),
            image_extent: vk::Extent3D { width: bw as u32, height: bh as u32, depth: 1 },
        };
        vkf!(vkCmdCopyBufferToImage)(cmd, vk_badge_staging.buffer, vk_badge.image, L::TRANSFER_DST_OPTIMAL, 1, &region);
        vk_image_barrier(cmd, vk_badge.image, c, L::TRANSFER_DST_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, P::COPY, A::TRANSFER_WRITE, P::FRAGMENT_SHADER, A::SHADER_SAMPLED_READ);
        // lstrcpynA(vk_badge_text, text, 32)
        let mut i = 0usize;
        while i < 31 && *text.add(i) != 0 {
            vk_badge_text[i] = *text.add(i);
            i += 1;
        }
        vk_badge_text[i] = 0;
        vk_badge_fh = fh;
    }
    SelectObject(dc, old_font);
    DeleteObject(font);
    SelectObject(dc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(dc);
    ok
}

// The badge in window pixels. At a render scale of 1 it is drawn into the target inside the game's rendering pass;
// otherwise its image is made before the scale pass (prepare) and drawn into the swapchain image inside the scale
// pass's rendering (draw).
#[derive(PartialEq, Eq, Clone, Copy)]
enum BadgeStep {
    Both,
    Prepare,
    Draw,
}

unsafe fn vk_post_badge(cmd: vk::CommandBuffer, factor: f32, step: BadgeStep) {
    let (mut cw, mut ch, mut off_x, mut off_y) = (0, 0, 0, 0);
    let mut scale = 0.0f64;
    if !display_map(&mut cw, &mut ch, &mut scale, &mut off_x, &mut off_y) {
        return;
    }
    let mut text = [0 as c_char; 32];
    crate::glue::cfmt::snprintf_ms!(text.as_mut_ptr(), 32, c"FAST x%g".as_ptr(), factor as f64);
    text[31] = 0;
    // modern_speed_badge's box: 18 game pixels high text, 6 of padding, 12 from the picture's top-left corner.
    let fh = (18.0 * scale + 0.5) as i32;
    let pad = (6.0 * scale) as i32;
    let bw = ((strlen(text.as_ptr()) * fh as usize) as f32 * 0.62f32 + (2 * pad) as f32) as i32;
    let bh = fh + 2 * pad;
    // off_y is from the bottom; the picture's top edge from the top.
    let top = ch - off_y - (vkh_gr_screen_max_h() as f64 * scale + 0.5) as i32;
    let x = off_x + (12.0 * scale) as i32;
    let y = top + (12.0 * scale) as i32;
    if step == BadgeStep::Draw {
        if vk_badge.image != vk::Image::null() && strcmp(text.as_ptr(), vk_badge_text.as_ptr()) == 0 {
            vk_post_draw(cmd, vk_post_pipeline_window, vkc.extent, x, y, vk_badge.w, vk_badge.h, vk_badge.slot, 1, 1.0);
        }
        return;
    }
    vk_suspend_rendering();
    if !vk_post_badge_image(cmd, text.as_ptr(), fh, bw, bh, pad) || step == BadgeStep::Prepare {
        return;
    }
    vk_resume_rendering();
    vk_post_draw(cmd, vk_post_pipeline, vkc.target_extent, x, y, vk_badge.w, vk_badge.h, vk_badge.slot, 1, 1.0);
}

// Begins a rendering pass into a colour image alone (no depth); the pass draws over all of it.
unsafe fn vk_post_begin_window_pass(cmd: vk::CommandBuffer, view: vk::ImageView, ext: vk::Extent2D) {
    let color = vk::RenderingAttachmentInfo {
        image_view: view,
        image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        load_op: vk::AttachmentLoadOp::DONT_CARE,
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    let ri = vk::RenderingInfo {
        render_area: vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: ext },
        layer_count: 1,
        color_attachment_count: 1,
        p_color_attachments: &color,
        ..Default::default()
    };
    vkf!(vkCmdBeginRendering)(cmd, &ri);
}

// Draws one of the scale pass's shaders over all of an image of size ext, reading the image in slot (size in).
unsafe fn vk_post_scale_draw(cmd: vk::CommandBuffer, pipeline: vk::Pipeline, in_: vk::Extent2D, ext: vk::Extent2D, slot: i32) {
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
    let vp = vk::Viewport { x: 0.0, y: 0.0, width: ext.width as f32, height: ext.height as f32, min_depth: 0.0, max_depth: 1.0 };
    vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
    let sc = vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: ext };
    vkf!(vkCmdSetScissor)(cmd, 0, 1, &sc);
    vkf!(vkCmdSetDepthTestEnable)(cmd, vk::FALSE);
    vkf!(vkCmdSetDepthWriteEnable)(cmd, vk::FALSE);
    vkf!(vkCmdSetPrimitiveTopology)(cmd, vk::PrimitiveTopology::TRIANGLE_LIST);
    let pc = ScalePush {
        in_size: [in_.width as f32, in_.height as f32],
        out_size: [ext.width as f32, ext.height as f32],
        slot: slot as u32,
        sharpness: vk_fsr_sharpness,
    };
    vkf!(vkCmdPushConstants)(
        cmd,
        vk_draw_pipeline_layout(),
        vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
        0,
        core::mem::size_of::<ScalePush>() as u32,
        &pc as *const _ as *const c_void,
    );
    vkf!(vkCmdDraw)(cmd, 3, 1, 0, 0);
}

// RenderScale: the scene image into the swapchain image, through FSR 1 (below 1) or the box filter (above 1). Leaves
// the swapchain image's rendering pass open for the badge.
unsafe fn vk_post_scale(cmd: vk::CommandBuffer) {
    vk_suspend_rendering();
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    let out = vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT;
    let frag = vk::PipelineStageFlags2::FRAGMENT_SHADER;
    let c = vk::ImageAspectFlags::COLOR;
    vk_image_barrier(cmd, vk_scene.image, c, L::COLOR_ATTACHMENT_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, out, A::COLOR_ATTACHMENT_WRITE, frag, A::SHADER_SAMPLED_READ);
    let scene = vkc.target_extent;
    let swap_view = vkc.views[vk_image_index as usize];
    if vk_mid.image != vk::Image::null() {
        vk_image_barrier(cmd, vk_mid.image, c, L::UNDEFINED, L::COLOR_ATTACHMENT_OPTIMAL, frag, A::empty(), out, A::COLOR_ATTACHMENT_WRITE);
        vk_post_begin_window_pass(cmd, vk_mid.view, vkc.extent);
        vk_post_scale_draw(cmd, vk_easu_pipeline, scene, vkc.extent, vk_scene.slot);
        vkf!(vkCmdEndRendering)(cmd);
        vk_image_barrier(cmd, vk_mid.image, c, L::COLOR_ATTACHMENT_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, out, A::COLOR_ATTACHMENT_WRITE, frag, A::SHADER_SAMPLED_READ);
        vk_post_begin_window_pass(cmd, swap_view, vkc.extent);
        vk_post_scale_draw(cmd, vk_rcas_pipeline, vkc.extent, vkc.extent, vk_mid.slot);
    } else {
        vk_post_begin_window_pass(cmd, swap_view, vkc.extent);
        vk_post_scale_draw(cmd, vk_down_pipeline, scene, vkc.extent, vk_scene.slot);
    }
}

pub unsafe fn rs_vk_post_frame(cmd: vk::CommandBuffer) {
    if vk_post_pipeline == vk::Pipeline::null() {
        return;
    }
    let gamma = vkh_brightness_pass_gamma(vkc.hwnd);
    let factor = vkh_speed_badge_factor();
    if gamma > 0.0 {
        vk_post_brightness(cmd, gamma);
    }
    if vk_scene.image == vk::Image::null() {
        if factor > 0.0 {
            vk_post_badge(cmd, factor, BadgeStep::Both);
        }
        vk_suspend_rendering(); // the game's draws rebind their state at the next rendering pass
        return;
    }
    if factor > 0.0 {
        vk_post_badge(cmd, factor, BadgeStep::Prepare);
    }
    vk_post_scale(cmd);
    if factor > 0.0 {
        vk_post_badge(cmd, factor, BadgeStep::Draw);
    }
    vkf!(vkCmdEndRendering)(cmd);
}
