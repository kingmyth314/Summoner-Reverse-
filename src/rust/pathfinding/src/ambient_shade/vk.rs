//! The Vulkan half of the soft shading: four passes (shaders/ambient_*) over three half-size pictures. The pipelines are made at the first
//! frame that needs them, the pictures at the first one of a size; `close` and `depth_gone` free them.
#![allow(static_mut_refs, unused_must_use)]

use super::math::{self, Push};
use crate::host_ffi::shaders::{ambient_blur_frag::*, ambient_depth_frag::*, ambient_depth_ms_frag::*, ambient_full_vert::*, ambient_picture_frag::*, ambient_picture_ms_frag::*, ambient_shade_frag::*};
use crate::host_vk_device::sys::vlog;
use crate::host_vk_shared::*;
use ash::vk;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null;

// Every GPU can draw into and read these.
const NEAR: vk::Format = vk::Format::R32_SFLOAT;
const DARK: vk::Format = vk::Format::R8_UNORM;

#[derive(Clone, Copy)]
struct Picture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
}
const NO_PICTURE: Picture = Picture { image: vk::Image::null(), memory: vk::DeviceMemory::null(), view: vk::ImageView::null() };
/// The pictures and the sets that name them, for one size of the depth picture.
#[derive(Clone, Copy)]
struct Sized {
    pool: vk::DescriptorPool,
    /// The first reads dark[0], the second dark[1]; both the depth picture and `near`.
    sets: [vk::DescriptorSet; 2],
    near: Picture,
    dark: [Picture; 2],
    extent: vk::Extent2D,
}
const NO_SIZE: Sized =
    Sized { pool: vk::DescriptorPool::null(), sets: [vk::DescriptorSet::null(); 2], near: NO_PICTURE, dark: [NO_PICTURE; 2], extent: vk::Extent2D { width: 0, height: 0 } };
struct Made {
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    sampler: vk::Sampler,
    shade: vk::Pipeline,
    blur: vk::Pipeline,
    /// These two for `samples`.
    depth: vk::Pipeline,
    picture: vk::Pipeline,
    samples: vk::SampleCountFlags,
    size: Sized,
}
const NONE: Made = Made {
    set_layout: vk::DescriptorSetLayout::null(),
    layout: vk::PipelineLayout::null(),
    sampler: vk::Sampler::null(),
    shade: vk::Pipeline::null(),
    blur: vk::Pipeline::null(),
    depth: vk::Pipeline::null(),
    picture: vk::Pipeline::null(),
    samples: vk::SampleCountFlags::empty(),
    size: NO_SIZE,
};
static mut M: Made = NONE;
/// Something could not be made: no shading until the device is made again.
static mut FAILED: bool = false;

macro_rules! gone {
    ($f:ident, $h:expr) => {
        if $h != Default::default() {
            vkf!($f)(vkc.device, $h, null());
            $h = Default::default();
        }
    };
}
fn ok(r: vk::Result) -> bool {
    r == vk::Result::SUCCESS
}

pub unsafe fn close() {
    if vkc.device != vk::Device::null() {
        depth_gone();
        for p in [&raw mut M.shade, &raw mut M.blur, &raw mut M.depth, &raw mut M.picture] {
            gone!(vkDestroyPipeline, *p);
        }
        gone!(vkDestroyPipelineLayout, M.layout);
        gone!(vkDestroyDescriptorSetLayout, M.set_layout);
        gone!(vkDestroySampler, M.sampler);
    }
    M = NONE;
    FAILED = false;
}
pub unsafe fn depth_gone() {
    let s = &raw mut M.size;
    gone!(vkDestroyDescriptorPool, (*s).pool);
    for p in [&raw mut (*s).near, &raw mut (*s).dark[0], &raw mut (*s).dark[1]] {
        gone!(vkDestroyImageView, (*p).view);
        gone!(vkDestroyImage, (*p).image);
        gone!(vkFreeMemory, (*p).memory);
    }
    *s = NO_SIZE;
}

pub unsafe fn failed() -> bool {
    FAILED
}
/// All of it is there for the depth picture in use.
pub unsafe fn ready() -> bool {
    if FAILED || vkc.device == vk::Device::null() || vkc.depth_view == vk::ImageView::null() {
        return false;
    }
    let first = M.set_layout == vk::DescriptorSetLayout::null();
    let samples = if vkc.samples.as_raw() > 1 { vkc.samples } else { vk::SampleCountFlags::TYPE_1 };
    let made = (!first || make()) && (M.samples == samples || for_samples(samples)) && (M.size.pool != vk::DescriptorPool::null() || for_size());
    if !made {
        vkf!(vkDeviceWaitIdle)(vkc.device);
        close();
        FAILED = true;
        vlog!("AmbientShade=1 could not be set up; the picture stays as it is");
    } else if first {
        vlog!("AmbientShade=1: %ux%u, %d sample(s)", M.size.extent.width, M.size.extent.height, samples.as_raw() as i32);
    }
    made
}

unsafe fn make() -> bool {
    let d = vkc.device;
    let si = vk::SamplerCreateInfo {
        address_mode_u: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        address_mode_v: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        address_mode_w: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        ..Default::default()
    };
    if !ok(vkf!(vkCreateSampler)(d, &si, null(), &raw mut M.sampler)) {
        return false;
    }
    // the set: 0 the depth picture, 1 the half-size depths, 2 the shading so far, 3 the sampler
    let b = |binding, ty, s| vk::DescriptorSetLayoutBinding {
        binding,
        descriptor_type: ty,
        descriptor_count: 1,
        stage_flags: vk::ShaderStageFlags::FRAGMENT,
        p_immutable_samplers: s,
        ..Default::default()
    };
    let bindings = [
        b(0, vk::DescriptorType::SAMPLED_IMAGE, null()),
        b(1, vk::DescriptorType::SAMPLED_IMAGE, null()),
        b(2, vk::DescriptorType::SAMPLED_IMAGE, null()),
        b(3, vk::DescriptorType::SAMPLER, &raw const M.sampler),
    ];
    let li = vk::DescriptorSetLayoutCreateInfo { binding_count: 4, p_bindings: bindings.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkCreateDescriptorSetLayout)(d, &li, null(), &raw mut M.set_layout)) {
        return false;
    }
    let pr = vk::PushConstantRange { stage_flags: vk::ShaderStageFlags::FRAGMENT, offset: 0, size: size_of::<Push>() as u32 };
    let pli = vk::PipelineLayoutCreateInfo { set_layout_count: 1, p_set_layouts: &raw const M.set_layout, push_constant_range_count: 1, p_push_constant_ranges: &pr, ..Default::default() };
    if !ok(vkf!(vkCreatePipelineLayout)(d, &pli, null(), &raw mut M.layout)) {
        return false;
    }
    let one = vk::SampleCountFlags::TYPE_1;
    M.shade = pipeline(&vk_spv_ambient_shade_frag, DARK, one, false);
    M.blur = pipeline(&vk_spv_ambient_blur_frag, DARK, one, false);
    M.shade != vk::Pipeline::null() && M.blur != vk::Pipeline::null()
}
/// Antialiasing can be given up for want of memory while the game runs (vk_create_swapchain).
unsafe fn for_samples(samples: vk::SampleCountFlags) -> bool {
    if M.samples != vk::SampleCountFlags::empty() {
        vkf!(vkDeviceWaitIdle)(vkc.device);
    }
    gone!(vkDestroyPipeline, M.depth);
    gone!(vkDestroyPipeline, M.picture);
    let one = vk::SampleCountFlags::TYPE_1;
    let (depth, picture) = if samples == one { (&vk_spv_ambient_depth_frag[..], &vk_spv_ambient_picture_frag[..]) } else { (&vk_spv_ambient_depth_ms_frag[..], &vk_spv_ambient_picture_ms_frag[..]) };
    M.depth = pipeline(depth, NEAR, one, false);
    M.picture = pipeline(picture, vkc.swap_format, samples, true);
    M.samples = samples;
    M.depth != vk::Pipeline::null() && M.picture != vk::Pipeline::null()
}
unsafe fn for_size() -> bool {
    let d = vkc.device;
    let s = &raw mut M.size;
    let [width, height] = math::half([vkc.target_extent.width, vkc.target_extent.height]);
    (*s).extent = vk::Extent2D { width, height };
    if !picture(&raw mut (*s).near, NEAR) || !picture(&raw mut (*s).dark[0], DARK) || !picture(&raw mut (*s).dark[1], DARK) {
        return false;
    }
    let sizes = [
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLED_IMAGE, descriptor_count: 6 },
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLER, descriptor_count: 2 },
    ];
    let pi = vk::DescriptorPoolCreateInfo { max_sets: 2, pool_size_count: 2, p_pool_sizes: sizes.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkCreateDescriptorPool)(d, &pi, null(), &raw mut (*s).pool)) {
        return false;
    }
    let layouts = [M.set_layout; 2];
    let ai = vk::DescriptorSetAllocateInfo { descriptor_pool: (*s).pool, descriptor_set_count: 2, p_set_layouts: layouts.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkAllocateDescriptorSets)(d, &ai, (*s).sets.as_mut_ptr())) {
        return false;
    }
    for i in 0..2 {
        let img = |view, image_layout| vk::DescriptorImageInfo { sampler: vk::Sampler::null(), image_view: view, image_layout };
        let read = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        let images = [img(vkc.depth_view, vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL), img((*s).near.view, read), img((*s).dark[i].view, read)];
        let w = vk::WriteDescriptorSet { dst_set: (*s).sets[i], descriptor_count: 3, descriptor_type: vk::DescriptorType::SAMPLED_IMAGE, p_image_info: images.as_ptr(), ..Default::default() };
        vkf!(vkUpdateDescriptorSets)(d, 1, &w, 0, null()); // bindings 0, 1 and 2
    }
    true
}
unsafe fn picture(p: *mut Picture, format: vk::Format) -> bool {
    let d = vkc.device;
    let e = M.size.extent;
    let ii = vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format,
        extent: vk::Extent3D { width: e.width, height: e.height, depth: 1 },
        mip_levels: 1,
        array_layers: 1,
        samples: vk::SampleCountFlags::TYPE_1,
        tiling: vk::ImageTiling::OPTIMAL,
        usage: vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        ..Default::default()
    };
    if !ok(vkf!(vkCreateImage)(d, &ii, null(), &raw mut (*p).image)) {
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetImageMemoryRequirements)(d, (*p).image, &mut req);
    let ai = vk::MemoryAllocateInfo { allocation_size: req.size, memory_type_index: vk_memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL), ..Default::default() };
    if !ok(vkf!(vkAllocateMemory)(d, &ai, null(), &raw mut (*p).memory)) || !ok(vkf!(vkBindImageMemory)(d, (*p).image, (*p).memory, 0)) {
        return false;
    }
    let vi = vk::ImageViewCreateInfo {
        image: (*p).image,
        view_type: vk::ImageViewType::TYPE_2D,
        format,
        subresource_range: vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 },
        ..Default::default()
    };
    ok(vkf!(vkCreateImageView)(d, &vi, null(), &raw mut (*p).view))
}

/// One triangle with this fragment shader; `over` blends it over what is there.
unsafe fn pipeline(frag: &[u32], format: vk::Format, samples: vk::SampleCountFlags, over: bool) -> vk::Pipeline {
    let module = |code: &[u32]| {
        let ci = vk::ShaderModuleCreateInfo { code_size: code.len() * 4, p_code: code.as_ptr(), ..Default::default() };
        let mut m = vk::ShaderModule::null();
        vkf!(vkCreateShaderModule)(vkc.device, &ci, null(), &mut m);
        m
    };
    let (vm, fm) = (module(&vk_spv_ambient_full_vert), module(frag));
    let stage = |stage, module| vk::PipelineShaderStageCreateInfo { stage, module, p_name: c"main".as_ptr(), ..Default::default() };
    let stages = [stage(vk::ShaderStageFlags::VERTEX, vm), stage(vk::ShaderStageFlags::FRAGMENT, fm)];
    let vi = vk::PipelineVertexInputStateCreateInfo::default();
    let ia = vk::PipelineInputAssemblyStateCreateInfo { topology: vk::PrimitiveTopology::TRIANGLE_LIST, ..Default::default() };
    let vp = vk::PipelineViewportStateCreateInfo { viewport_count: 1, scissor_count: 1, ..Default::default() };
    let rs = vk::PipelineRasterizationStateCreateInfo { line_width: 1.0, ..Default::default() };
    let ms = vk::PipelineMultisampleStateCreateInfo { rasterization_samples: samples, ..Default::default() };
    // the picture times alpha, plus the colour (the fog's part); the picture's own alpha stays
    let att = vk::PipelineColorBlendAttachmentState {
        blend_enable: over as u32,
        src_color_blend_factor: vk::BlendFactor::ONE,
        dst_color_blend_factor: vk::BlendFactor::SRC_ALPHA,
        color_blend_op: vk::BlendOp::ADD,
        src_alpha_blend_factor: vk::BlendFactor::ZERO,
        dst_alpha_blend_factor: vk::BlendFactor::ONE,
        alpha_blend_op: vk::BlendOp::ADD,
        color_write_mask: vk::ColorComponentFlags::RGBA,
    };
    let cb = vk::PipelineColorBlendStateCreateInfo { attachment_count: 1, p_attachments: &att, ..Default::default() };
    let dynamic = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dy = vk::PipelineDynamicStateCreateInfo { dynamic_state_count: 2, p_dynamic_states: dynamic.as_ptr(), ..Default::default() };
    let ri = vk::PipelineRenderingCreateInfo { color_attachment_count: 1, p_color_attachment_formats: &format, ..Default::default() };
    let pi = vk::GraphicsPipelineCreateInfo {
        p_next: &ri as *const _ as *const c_void,
        stage_count: 2,
        p_stages: stages.as_ptr(),
        p_vertex_input_state: &vi,
        p_input_assembly_state: &ia,
        p_viewport_state: &vp,
        p_rasterization_state: &rs,
        p_multisample_state: &ms,
        p_color_blend_state: &cb,
        p_dynamic_state: &dy,
        layout: M.layout,
        ..Default::default()
    };
    let mut p = vk::Pipeline::null();
    if vm != vk::ShaderModule::null() && fm != vk::ShaderModule::null() && !ok(vkf!(vkCreateGraphicsPipelines)(vkc.device, vk::PipelineCache::null(), 1, &pi, null(), &mut p)) {
        p = vk::Pipeline::null();
    }
    for m in [vm, fm] {
        if m != vk::ShaderModule::null() {
            vkf!(vkDestroyShaderModule)(vkc.device, m, null());
        }
    }
    p
}

/// One pass: what is drawn into, its size, the part drawn, the pipeline, the set and the numbers.
unsafe fn pass(cmd: vk::CommandBuffer, view: vk::ImageView, extent: vk::Extent2D, part: vk::Rect2D, keep: bool, pipeline: vk::Pipeline, set: &vk::DescriptorSet, push: &Push) {
    let ca = vk::RenderingAttachmentInfo {
        image_view: view,
        image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        load_op: if keep { vk::AttachmentLoadOp::LOAD } else { vk::AttachmentLoadOp::DONT_CARE },
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    let area = vk::Rect2D { offset: vk::Offset2D::default(), extent };
    let ri = vk::RenderingInfo { render_area: area, layer_count: 1, color_attachment_count: 1, p_color_attachments: &ca, ..Default::default() };
    let vp = vk::Viewport { x: 0.0, y: 0.0, width: extent.width as f32, height: extent.height as f32, min_depth: 0.0, max_depth: 1.0 };
    vkf!(vkCmdBeginRendering)(cmd, &ri);
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
    vkf!(vkCmdBindDescriptorSets)(cmd, vk::PipelineBindPoint::GRAPHICS, M.layout, 0, 1, set, 0, null());
    vkf!(vkCmdPushConstants)(cmd, M.layout, vk::ShaderStageFlags::FRAGMENT, 0, size_of::<Push>() as u32, push as *const _ as *const c_void);
    vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
    vkf!(vkCmdSetScissor)(cmd, 0, 1, &part);
    vkf!(vkCmdDraw)(cmd, 3, 1, 0, 0);
    vkf!(vkCmdEndRendering)(cmd);
}

pub unsafe fn render() {
    let cmd = vk_cmd(); // begins the frame if nothing has, and with it makes the pictures of a new size
    if cmd == vk::CommandBuffer::null() || !ready() {
        return; // minimised, or no shading
    }
    let cam = crate::real_shadows::camera();
    let st = crate::host_vk_draw::state();
    let Some(push) = math::push(&cam, st.fog_color, st.fog, [st.fog_start, st.fog_end]) else { return };
    let s = &raw const M.size;

    vk_suspend_rendering();
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    use vk::PipelineStageFlags2 as P;
    let (depth, colour) = (vk::ImageAspectFlags::DEPTH, vk::ImageAspectFlags::COLOR);
    let tests = P::EARLY_FRAGMENT_TESTS | P::LATE_FRAGMENT_TESTS;
    let depth_rw = A::DEPTH_STENCIL_ATTACHMENT_READ | A::DEPTH_STENCIL_ATTACHMENT_WRITE;
    let (out, reads) = (P::COLOR_ATTACHMENT_OUTPUT, P::FRAGMENT_SHADER);
    let write = |p: &Picture| vk_image_barrier(cmd, p.image, colour, L::UNDEFINED, L::COLOR_ATTACHMENT_OPTIMAL, reads, A::empty(), out, A::COLOR_ATTACHMENT_WRITE);
    let read = |p: &Picture| vk_image_barrier(cmd, p.image, colour, L::COLOR_ATTACHMENT_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, out, A::COLOR_ATTACHMENT_WRITE, reads, A::SHADER_SAMPLED_READ);
    vk_image_barrier(cmd, vkc.depth_image, depth, L::DEPTH_ATTACHMENT_OPTIMAL, L::DEPTH_READ_ONLY_OPTIMAL, tests, depth_rw, reads, A::SHADER_SAMPLED_READ);

    let extent = (*s).extent;
    let whole = vk::Rect2D { offset: vk::Offset2D::default(), extent };
    let half = |to: &Picture, pipeline, set: usize, step: [f32; 2]| {
        let mut push = push;
        (push.blur[0], push.blur[1]) = (step[0], step[1]);
        write(to);
        pass(cmd, to.view, extent, whole, false, pipeline, &(*s).sets[set], &push);
        read(to);
    };
    half(&(*s).near, M.depth, 0, [0.0; 2]);
    half(&(*s).dark[0], M.shade, 1, [0.0; 2]);
    half(&(*s).dark[1], M.blur, 0, [1.0, 0.0]);
    half(&(*s).dark[0], M.blur, 1, [0.0, 1.0]);

    let many = vkc.msaa_view != vk::ImageView::null();
    let (picture, view) = if many { (vkc.msaa_image, vkc.msaa_view) } else { (vk_target_image(), vk_target_view()) };
    let again = || {
        let rw = A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE;
        vk_image_barrier(cmd, picture, colour, L::COLOR_ATTACHMENT_OPTIMAL, L::COLOR_ATTACHMENT_OPTIMAL, out, rw, out, rw);
    };
    again();
    let (x, y, width, height) = crate::host_vk_draw::pure::scissor(cam.view, vkc.target_extent.width, vkc.target_extent.height);
    let part = vk::Rect2D { offset: vk::Offset2D { x, y }, extent: vk::Extent2D { width, height } };
    pass(cmd, view, vkc.target_extent, part, true, M.picture, &(*s).sets[0], &push);
    again();
    vk_image_barrier(cmd, vkc.depth_image, depth, L::DEPTH_READ_ONLY_OPTIMAL, L::DEPTH_ATTACHMENT_OPTIMAL, reads, A::empty(), tests, depth_rw);
    // the game's next draw resumes its own pass and binds its state again (vk_draw_frame_start)
}
