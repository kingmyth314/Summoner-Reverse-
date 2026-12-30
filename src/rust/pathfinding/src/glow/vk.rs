//! The Vulkan half of the glow (shaders/glow*): the kept polygons into a small picture, the bright part of it at half that size, spread twice, laid
//! over the scene. The pipelines are made at the first frame with something to draw, the pictures at the first one of a size; a frame without
//! light costs nothing.
#![allow(static_mut_refs, unused_must_use)]

use super::math::{self, LightPush, Push};
use crate::host_ffi::shaders::{ambient_full_vert::*, glow_blur_frag::*, glow_bright_frag::*, glow_light_frag::*, glow_light_ms_frag::*, glow_picture_frag::*};
use crate::host_ffi::vk_shaders::vk_spv_gr_vert;
use crate::host_vk_device::sys::vlog;
use crate::host_vk_draw::shared::VkVertex;
use crate::host_vk_draw::pure;
use crate::host_vk_shared::*;
use alloc::vec::Vec;
use ash::vk;
use core::ffi::c_void;
use core::mem::{size_of, size_of_val};
use core::ptr::null;

/// Every GPU can draw into it with blending and read it smoothly; light over light passes 1.
const LIGHT: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
/// Corners kept in a frame: a third of the frame's ring of vertices.
const MOST_CORNERS: usize = 56_000;

/// Triangles with the same texture, fog and viewport.
#[derive(Clone, Copy)]
struct Batch {
    push: pure::Push,
    view: [f32; 4],
    first: u32,
    count: u32,
}
struct Kept {
    corners: Vec<VkVertex>,
    batches: Vec<Batch>,
}
static mut K: Kept = Kept { corners: Vec::new(), batches: Vec::new() };

pub unsafe fn forget() {
    K.corners.clear();
    K.batches.clear();
}
pub unsafe fn polygon(corners: &[VkVertex]) {
    let st = crate::host_vk_draw::state();
    if let Some(flags) = math::light_flags(&st) {
        keep(&st, flags, math::fan(corners.len()).map(|i| corners[i]));
    }
}
/// The triangles of a lamp: whole, less its fog, a little nearer than they lie (they are in the depth picture themselves).
pub unsafe fn lamp(corners: impl Iterator<Item = VkVertex>) {
    let nearer = |v: VkVertex| VkVertex { z: v.z * math::LAMP_NEARER, ..v };
    keep(&crate::host_vk_draw::state(), math::TIMES_ALPHA | math::BEHIND | math::LAMP, corners.map(nearer));
}
unsafe fn keep(st: &pure::State, flags: u32, corners: impl Iterator<Item = VkVertex>) {
    if K.corners.len() >= MOST_CORNERS {
        return;
    }
    let mut push = pure::push(st, false, |stage| (vk_tcache_bound(stage), vk_tcache_clamps(stage)));
    push.flags = push.flags & (pure::FLAG_TEXTURE0 | pure::FLAG_FOG) | flags;
    let view = [st.view_x, st.view_y, st.view_w, st.view_h];
    let first = K.corners.len() as u32;
    K.corners.extend(corners.take((MOST_CORNERS - first as usize) / 3 * 3));
    let count = K.corners.len() as u32 - first;
    if count == 0 {
        return;
    }
    match K.batches.last_mut() {
        Some(b) if b.push == push && b.view == view => b.count += count,
        _ => K.batches.push(Batch { push, view, first, count }),
    }
}

#[derive(Clone, Copy)]
struct Picture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
}
const NO_PICTURE: Picture = Picture { image: vk::Image::null(), memory: vk::DeviceMemory::null(), view: vk::ImageView::null() };
/// The light picture, then the narrow glow and the wide one, each with a second for its blur.
const LIGHT_AT: usize = 0;
const NARROW: usize = 1;
const NARROW_2: usize = 2;
const WIDE: usize = 3;
const WIDE_2: usize = 4;
const PICTURES: usize = 5;
/// The sets: what each pass reads. The first is the depth picture.
const DEPTH_SET: usize = 0;
const READS: [[usize; 2]; 4] = [[LIGHT_AT, LIGHT_AT], [NARROW, WIDE], [NARROW_2, NARROW_2], [WIDE_2, WIDE_2]];

#[derive(Clone, Copy)]
struct Sized {
    pool: vk::DescriptorPool,
    sets: [vk::DescriptorSet; 1 + READS.len()],
    pictures: [Picture; PICTURES],
    /// The light picture's size, the narrow glow's, the wide one's.
    sizes: [[u32; 2]; 3],
}
const NO_SIZE: Sized =
    Sized { pool: vk::DescriptorPool::null(), sets: [vk::DescriptorSet::null(); 1 + READS.len()], pictures: [NO_PICTURE; PICTURES], sizes: [[0; 2]; 3] };
struct Made {
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    /// The game's textures as set 0, ours as set 1.
    light_layout: vk::PipelineLayout,
    sampler: vk::Sampler,
    bright: vk::Pipeline,
    blur: vk::Pipeline,
    /// These two for `samples`.
    light: vk::Pipeline,
    picture: vk::Pipeline,
    samples: vk::SampleCountFlags,
    size: Sized,
}
const NONE: Made = Made {
    set_layout: vk::DescriptorSetLayout::null(),
    layout: vk::PipelineLayout::null(),
    light_layout: vk::PipelineLayout::null(),
    sampler: vk::Sampler::null(),
    bright: vk::Pipeline::null(),
    blur: vk::Pipeline::null(),
    light: vk::Pipeline::null(),
    picture: vk::Pipeline::null(),
    samples: vk::SampleCountFlags::empty(),
    size: NO_SIZE,
};
static mut M: Made = NONE;
/// Something could not be made: no glow until the device is made again or it is switched on again.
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

pub unsafe fn try_again() {
    FAILED = false;
}
pub unsafe fn close() {
    if vkc.device != vk::Device::null() {
        depth_gone();
        for p in [&raw mut M.bright, &raw mut M.blur, &raw mut M.light, &raw mut M.picture] {
            gone!(vkDestroyPipeline, *p);
        }
        gone!(vkDestroyPipelineLayout, M.layout);
        gone!(vkDestroyPipelineLayout, M.light_layout);
        gone!(vkDestroyDescriptorSetLayout, M.set_layout);
        gone!(vkDestroySampler, M.sampler);
    }
    M = NONE;
    FAILED = false;
    forget();
}
pub unsafe fn depth_gone() {
    let s = &raw mut M.size;
    gone!(vkDestroyDescriptorPool, (*s).pool);
    for i in 0..PICTURES {
        let p = &raw mut (*s).pictures[i];
        gone!(vkDestroyImageView, (*p).view);
        gone!(vkDestroyImage, (*p).image);
        gone!(vkFreeMemory, (*p).memory);
    }
    *s = NO_SIZE;
}

/// All of it is there for the depth picture in use.
unsafe fn ready() -> bool {
    if FAILED || vkc.device == vk::Device::null() || vkc.depth_view == vk::ImageView::null() || !crate::host_vk_device::device::depth_readable() {
        return false;
    }
    let first = M.set_layout == vk::DescriptorSetLayout::null();
    let samples = if vkc.samples.as_raw() > 1 { vkc.samples } else { vk::SampleCountFlags::TYPE_1 };
    let made = (!first || make()) && (M.samples == samples || for_samples(samples)) && (M.size.pool != vk::DescriptorPool::null() || for_size());
    if !made {
        vkf!(vkDeviceWaitIdle)(vkc.device);
        close();
        FAILED = true;
        vlog!("Glow=1 could not be set up; the picture stays as it is");
    } else if first {
        let [w, h] = M.size.sizes[0];
        vlog!("Glow=1: %ux%u, %d sample(s)", w, h, samples.as_raw() as i32);
    }
    made
}

unsafe fn make() -> bool {
    let d = vkc.device;
    let edge = vk::SamplerAddressMode::CLAMP_TO_EDGE;
    let si = vk::SamplerCreateInfo { mag_filter: vk::Filter::LINEAR, min_filter: vk::Filter::LINEAR, address_mode_u: edge, address_mode_v: edge, address_mode_w: edge, ..Default::default() };
    if !ok(vkf!(vkCreateSampler)(d, &si, null(), &raw mut M.sampler)) {
        return false;
    }
    // the set: two pictures and the sampler
    let b = |binding, ty, s| vk::DescriptorSetLayoutBinding {
        binding,
        descriptor_type: ty,
        descriptor_count: 1,
        stage_flags: vk::ShaderStageFlags::FRAGMENT,
        p_immutable_samplers: s,
        ..Default::default()
    };
    let bindings = [b(0, vk::DescriptorType::SAMPLED_IMAGE, null()), b(1, vk::DescriptorType::SAMPLED_IMAGE, null()), b(2, vk::DescriptorType::SAMPLER, &raw const M.sampler)];
    let li = vk::DescriptorSetLayoutCreateInfo { binding_count: 3, p_bindings: bindings.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkCreateDescriptorSetLayout)(d, &li, null(), &raw mut M.set_layout)) {
        return false;
    }
    let layout = |sets: &[vk::DescriptorSetLayout], stage_flags, size: usize, out: *mut vk::PipelineLayout| {
        let pr = vk::PushConstantRange { stage_flags, offset: 0, size: size as u32 };
        let li = vk::PipelineLayoutCreateInfo {
            set_layout_count: sets.len() as u32,
            p_set_layouts: sets.as_ptr(),
            push_constant_range_count: 1,
            p_push_constant_ranges: &pr,
            ..Default::default()
        };
        ok(vkf!(vkCreatePipelineLayout)(d, &li, null(), out))
    };
    let f = vk::ShaderStageFlags::FRAGMENT;
    if !layout(&[M.set_layout], f, size_of::<Push>(), &raw mut M.layout)
        || !layout(&[vk_texture_layout, M.set_layout], f | vk::ShaderStageFlags::VERTEX, size_of::<LightPush>(), &raw mut M.light_layout)
    {
        return false;
    }
    let one = vk::SampleCountFlags::TYPE_1;
    M.bright = pipeline(&vk_spv_ambient_full_vert, &vk_spv_glow_bright_frag, M.layout, LIGHT, one, None, false);
    M.blur = pipeline(&vk_spv_ambient_full_vert, &vk_spv_glow_blur_frag, M.layout, LIGHT, one, None, false);
    M.bright != vk::Pipeline::null() && M.blur != vk::Pipeline::null()
}
/// Antialiasing can be given up for want of memory while the game runs (vk_create_swapchain).
unsafe fn for_samples(samples: vk::SampleCountFlags) -> bool {
    if M.samples != vk::SampleCountFlags::empty() {
        vkf!(vkDeviceWaitIdle)(vkc.device);
    }
    gone!(vkDestroyPipeline, M.light);
    gone!(vkDestroyPipeline, M.picture);
    let one = vk::SampleCountFlags::TYPE_1;
    let light = if samples == one { &vk_spv_glow_light_frag[..] } else { &vk_spv_glow_light_ms_frag[..] };
    let add = (vk::BlendFactor::ONE, vk::BlendFactor::ONE);
    let screen = (vk::BlendFactor::ONE_MINUS_DST_COLOR, vk::BlendFactor::ONE);
    M.light = pipeline(&vk_spv_gr_vert, light, M.light_layout, LIGHT, one, Some(add), true);
    M.picture = pipeline(&vk_spv_ambient_full_vert, &vk_spv_glow_picture_frag, M.layout, vkc.swap_format, samples, Some(screen), false);
    M.samples = samples;
    M.light != vk::Pipeline::null() && M.picture != vk::Pipeline::null()
}
unsafe fn for_size() -> bool {
    let d = vkc.device;
    let s = &raw mut M.size;
    (*s).sizes = math::sizes([vkc.target_extent.width, vkc.target_extent.height]);
    for i in 0..PICTURES {
        if !picture(&raw mut (*s).pictures[i], (*s).sizes[i.div_ceil(2)]) {
            return false;
        }
    }
    let n = (*s).sets.len() as u32;
    let sizes = [
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLED_IMAGE, descriptor_count: 2 * n },
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLER, descriptor_count: n },
    ];
    let pi = vk::DescriptorPoolCreateInfo { max_sets: n, pool_size_count: 2, p_pool_sizes: sizes.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkCreateDescriptorPool)(d, &pi, null(), &raw mut (*s).pool)) {
        return false;
    }
    let layouts = [M.set_layout; 1 + READS.len()];
    let ai = vk::DescriptorSetAllocateInfo { descriptor_pool: (*s).pool, descriptor_set_count: n, p_set_layouts: layouts.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkAllocateDescriptorSets)(d, &ai, (*s).sets.as_mut_ptr())) {
        return false;
    }
    let img = |image_view, image_layout| vk::DescriptorImageInfo { sampler: vk::Sampler::null(), image_view, image_layout };
    let write = |set: usize, images: &[vk::DescriptorImageInfo]| {
        let w = vk::WriteDescriptorSet {
            dst_set: (*s).sets[set],
            descriptor_count: images.len() as u32,
            descriptor_type: vk::DescriptorType::SAMPLED_IMAGE,
            p_image_info: images.as_ptr(),
            ..Default::default()
        };
        vkf!(vkUpdateDescriptorSets)(d, 1, &w, 0, null()); // bindings 0 and, with two, 1
    };
    write(DEPTH_SET, &[img(vkc.depth_view, vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL)]); // its shader has no binding 1
    for (i, r) in READS.iter().enumerate() {
        write(1 + i, &r.map(|p| img((*s).pictures[p].view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)));
    }
    true
}
unsafe fn picture(p: *mut Picture, [width, height]: [u32; 2]) -> bool {
    let d = vkc.device;
    let ii = vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format: LIGHT,
        extent: vk::Extent3D { width, height, depth: 1 },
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
        format: LIGHT,
        subresource_range: vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 },
        ..Default::default()
    };
    ok(vkf!(vkCreateImageView)(d, &vi, null(), &raw mut (*p).view))
}

/// `blend`: the colour's two factors, None to write over; the alpha stays. `corners`: takes the game's vertices, else one triangle over all.
unsafe fn pipeline(
    vert: &[u32], frag: &[u32], layout: vk::PipelineLayout, format: vk::Format, samples: vk::SampleCountFlags, blend: Option<(vk::BlendFactor, vk::BlendFactor)>, corners: bool,
) -> vk::Pipeline {
    let module = |code: &[u32]| {
        let ci = vk::ShaderModuleCreateInfo { code_size: size_of_val(code), p_code: code.as_ptr(), ..Default::default() };
        let mut m = vk::ShaderModule::null();
        vkf!(vkCreateShaderModule)(vkc.device, &ci, null(), &mut m);
        m
    };
    let (vm, fm) = (module(vert), module(frag));
    let stage = |stage, module| vk::PipelineShaderStageCreateInfo { stage, module, p_name: c"main".as_ptr(), ..Default::default() };
    let stages = [stage(vk::ShaderStageFlags::VERTEX, vm), stage(vk::ShaderStageFlags::FRAGMENT, fm)];
    // as draw.rs
    let a = |location, format, offset| vk::VertexInputAttributeDescription { location, binding: 0, format, offset };
    let attrs = [a(0, vk::Format::R32G32B32_SFLOAT, 0), a(1, vk::Format::R8G8B8A8_UNORM, 12), a(2, vk::Format::R32G32B32A32_SFLOAT, 16), a(3, vk::Format::R32G32B32A32_SFLOAT, 32)];
    let binding = vk::VertexInputBindingDescription { binding: 0, stride: size_of::<VkVertex>() as u32, input_rate: vk::VertexInputRate::VERTEX };
    let mut vi = vk::PipelineVertexInputStateCreateInfo::default();
    if corners {
        vi.vertex_binding_description_count = 1;
        vi.p_vertex_binding_descriptions = &binding;
        vi.vertex_attribute_description_count = attrs.len() as u32;
        vi.p_vertex_attribute_descriptions = attrs.as_ptr();
    }
    let ia = vk::PipelineInputAssemblyStateCreateInfo { topology: vk::PrimitiveTopology::TRIANGLE_LIST, ..Default::default() };
    let vp = vk::PipelineViewportStateCreateInfo { viewport_count: 1, scissor_count: 1, ..Default::default() };
    let rs = vk::PipelineRasterizationStateCreateInfo { line_width: 1.0, ..Default::default() };
    let ms = vk::PipelineMultisampleStateCreateInfo { rasterization_samples: samples, ..Default::default() };
    let (from, to) = blend.unwrap_or((vk::BlendFactor::ONE, vk::BlendFactor::ZERO));
    let att = vk::PipelineColorBlendAttachmentState {
        blend_enable: blend.is_some() as u32,
        src_color_blend_factor: from,
        dst_color_blend_factor: to,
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
        layout,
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

/// The kept corners in the frame's ring of vertices: where. When the ring is full, what is recorded goes to the GPU first, as in draw.rs.
unsafe fn upload() -> Option<vk::DeviceSize> {
    let bytes = size_of_val(&K.corners[..]) as u64;
    for full in [false, true] {
        if full {
            vk_wait_idle();
        }
        let f = &raw mut vk_frames.0[vk_frame_index as usize];
        if let Some(at) = pure::ring_start((*f).vertex_used, bytes, (*f).vertices.size) {
            core::ptr::copy_nonoverlapping(K.corners.as_ptr() as *const u8, ((*f).vertices.mapped as *mut u8).add(at as usize), bytes as usize);
            (*f).vertex_used = at + bytes;
            return Some(at);
        }
    }
    None
}

unsafe fn begin(cmd: vk::CommandBuffer, view: vk::ImageView, [width, height]: [u32; 2], load: vk::AttachmentLoadOp) {
    let ca = vk::RenderingAttachmentInfo {
        image_view: view,
        image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        load_op: load,
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    let render_area = vk::Rect2D { offset: vk::Offset2D::default(), extent: vk::Extent2D { width, height } };
    let ri = vk::RenderingInfo { render_area, layer_count: 1, color_attachment_count: 1, p_color_attachments: &ca, ..Default::default() };
    vkf!(vkCmdBeginRendering)(cmd, &ri);
}
unsafe fn viewport(cmd: vk::CommandBuffer, v: [f32; 4], part: [f32; 4], [w, h]: [u32; 2]) {
    let vp = vk::Viewport { x: v[0], y: v[1], width: v[2], height: v[3], min_depth: 0.0, max_depth: 1.0 };
    let (x, y, width, height) = pure::scissor(part, w, h);
    let sc = vk::Rect2D { offset: vk::Offset2D { x, y }, extent: vk::Extent2D { width, height } };
    vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
    vkf!(vkCmdSetScissor)(cmd, 0, 1, &sc);
}
/// One triangle over `part` of a picture.
unsafe fn pass(cmd: vk::CommandBuffer, view: vk::ImageView, size: [u32; 2], part: [f32; 4], load: vk::AttachmentLoadOp, pipeline: vk::Pipeline, set: usize, push: &Push) {
    begin(cmd, view, size, load);
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
    vkf!(vkCmdBindDescriptorSets)(cmd, vk::PipelineBindPoint::GRAPHICS, M.layout, 0, 1, &raw const M.size.sets[set], 0, null());
    vkf!(vkCmdPushConstants)(cmd, M.layout, vk::ShaderStageFlags::FRAGMENT, 0, size_of::<Push>() as u32, push as *const _ as *const c_void);
    viewport(cmd, [0.0, 0.0, size[0] as f32, size[1] as f32], part, size);
    vkf!(vkCmdDraw)(cmd, 3, 1, 0, 0);
    vkf!(vkCmdEndRendering)(cmd);
}
/// The kept polygons into the light picture.
unsafe fn lights(cmd: vk::CommandBuffer, at: vk::DeviceSize, scene: [u32; 2]) {
    let size = M.size.sizes[0];
    let both = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
    begin(cmd, M.size.pictures[LIGHT_AT].view, size, vk::AttachmentLoadOp::CLEAR);
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, M.light);
    let sets = [vk_texture_set, M.size.sets[DEPTH_SET]];
    vkf!(vkCmdBindDescriptorSets)(cmd, vk::PipelineBindPoint::GRAPHICS, M.light_layout, 0, 2, sets.as_ptr(), 0, null());
    vkf!(vkCmdBindVertexBuffers)(cmd, 0, 1, &raw const vk_frames.0[vk_frame_index as usize].vertices.buffer, &at);
    let mut last = None;
    for b in &K.batches {
        if last != Some(b.view) {
            let v = math::view(b.view, scene, size);
            viewport(cmd, v, v, size);
            last = Some(b.view);
        }
        let push = LightPush { draw: b.push, to_depth: [scene[0] as f32 / size[0] as f32, scene[1] as f32 / size[1] as f32] };
        vkf!(vkCmdPushConstants)(cmd, M.light_layout, both, 0, size_of::<LightPush>() as u32, &push as *const _ as *const c_void);
        vkf!(vkCmdDraw)(cmd, b.count, 1, b.first, 0);
    }
    vkf!(vkCmdEndRendering)(cmd);
}

pub unsafe fn render() {
    if K.corners.is_empty() {
        return;
    }
    // begins the frame if nothing has, and with it makes the pictures of a new size
    if vk_cmd() == vk::CommandBuffer::null() || !ready() {
        return; // minimised, or no glow
    }
    let Some(at) = upload() else { return };
    let cmd = vk_cmd(); // a full ring begins a new one
    if cmd == vk::CommandBuffer::null() {
        return;
    }
    vk_suspend_rendering();
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    use vk::PipelineStageFlags2 as P;
    let (depth, colour) = (vk::ImageAspectFlags::DEPTH, vk::ImageAspectFlags::COLOR);
    let tests = P::EARLY_FRAGMENT_TESTS | P::LATE_FRAGMENT_TESTS;
    let depth_rw = A::DEPTH_STENCIL_ATTACHMENT_READ | A::DEPTH_STENCIL_ATTACHMENT_WRITE;
    let (out, reads) = (P::COLOR_ATTACHMENT_OUTPUT, P::FRAGMENT_SHADER);
    let rw = A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE;
    let size = &raw const M.size;
    let image = |p: usize| (*size).pictures[p].image;
    let write = |p| vk_image_barrier(cmd, image(p), colour, L::UNDEFINED, L::COLOR_ATTACHMENT_OPTIMAL, reads, A::empty(), out, rw);
    let read = |p| vk_image_barrier(cmd, image(p), colour, L::COLOR_ATTACHMENT_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, out, A::COLOR_ATTACHMENT_WRITE, reads, A::SHADER_SAMPLED_READ);

    let scene = [vkc.target_extent.width, vkc.target_extent.height];
    vk_image_barrier(cmd, vkc.depth_image, depth, L::DEPTH_ATTACHMENT_OPTIMAL, L::DEPTH_READ_ONLY_OPTIMAL, tests, depth_rw, reads, A::SHADER_SAMPLED_READ);
    write(LIGHT_AT);
    lights(cmd, at, scene);
    read(LIGHT_AT);
    vk_image_barrier(cmd, vkc.depth_image, depth, L::DEPTH_READ_ONLY_OPTIMAL, L::DEPTH_ATTACHMENT_OPTIMAL, reads, A::empty(), tests, depth_rw);

    let [light, narrow, wide] = (*size).sizes;
    let part = K.batches[0].view[3] / scene[1] as f32;
    let step = |to: usize, size_to: [u32; 2], pipeline, set, push: Push| {
        write(to);
        pass(cmd, (*size).pictures[to].view, size_to, [0.0, 0.0, size_to[0] as f32, size_to[1] as f32], vk::AttachmentLoadOp::DONT_CARE, pipeline, set, &push);
        read(to);
    };
    // the sets: 1 + the place in READS
    step(NARROW, narrow, M.bright, 1, math::bright(light, narrow));
    // this set names the wide picture too, which its shader does not read
    step(NARROW_2, narrow, M.blur, 2, math::blur(narrow, false, 0, part));
    step(NARROW, narrow, M.blur, 3, math::blur(narrow, true, 0, part));
    step(WIDE_2, wide, M.blur, 2, math::blur(wide, false, 1, part));
    step(WIDE, wide, M.blur, 4, math::blur(wide, true, 1, part));

    let many = vkc.msaa_view != vk::ImageView::null();
    let (picture, view) = if many { (vkc.msaa_image, vkc.msaa_view) } else { (vk_target_image(), vk_target_view()) };
    let again = || vk_image_barrier(cmd, picture, colour, L::COLOR_ATTACHMENT_OPTIMAL, L::COLOR_ATTACHMENT_OPTIMAL, out, rw, out, rw);
    again();
    pass(cmd, view, scene, K.batches[0].view, vk::AttachmentLoadOp::LOAD, M.picture, 2, &math::picture(scene));
    again();
    // the game's next draw resumes its own pass and binds its state again (vk_draw_frame_start)
}
