//! The Vulkan half of the real shadows: the atlas, the two passes (shaders/shadow_*), and their buffers. Everything is made at the first
//! frame that needs it and goes with the device (`close`).
#![allow(static_mut_refs, unused_must_use)]

use super::game::{Caster, Draw, Meshes};
use super::math::{self, V};
use super::{ACROSS, DOWN, MOST, TILE};
use crate::host_ffi::shaders::{shadow_box_vert::*, shadow_map_vert::*, shadow_receive_frag::*, shadow_receive_ms_frag::*};
use crate::host_vk_device::sys::vlog;
use crate::host_vk_draw::ffi as game;
use crate::host_vk_shared::*;
use ash::vk;
use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use core::ptr::null;

const ATLAS_FORMAT: vk::Format = vk::Format::D16_UNORM; // every GPU can draw into and read it

/// shaders/shadow_scene.glsl's Caster and Scene.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuCaster {
    row: [[f32; 4]; 3],
    tile: [f32; 4],
    centre: [f32; 4],
    half: [[f32; 4]; 3],
    to_light: [f32; 4],
    fade: [f32; 4],
    others: [u32; 4],
}
#[repr(C)]
struct GpuScene {
    eye: [f32; 4],
    ray: [[f32; 4]; 3],
    clip: [[f32; 4]; 4],
    fog: [f32; 4],
    fog_range: [f32; 4],
    casters: [GpuCaster; MOST],
}
const _: () = assert!(size_of::<GpuCaster>() == 176 && offset_of!(GpuScene, casters) == 160);

/// What one frame in flight writes.
#[derive(Clone, Copy)]
struct Frame {
    set: vk::DescriptorSet,
    scene: VkBufferRec,
    vertices: VkBufferRec,
    indices: VkBufferRec,
}
struct Made {
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    sampler: vk::Sampler,
    atlas: vk::Image,
    atlas_memory: vk::DeviceMemory,
    atlas_view: vk::ImageView,
    map: vk::Pipeline,
    receive: vk::Pipeline,
    /// The sample count `receive` is made for.
    samples: vk::SampleCountFlags,
    frames: [Frame; VK_FRAMES],
}
const NONE: Made = Made {
    set_layout: vk::DescriptorSetLayout::null(),
    layout: vk::PipelineLayout::null(),
    pool: vk::DescriptorPool::null(),
    sampler: vk::Sampler::null(),
    atlas: vk::Image::null(),
    atlas_memory: vk::DeviceMemory::null(),
    atlas_view: vk::ImageView::null(),
    map: vk::Pipeline::null(),
    receive: vk::Pipeline::null(),
    samples: vk::SampleCountFlags::empty(),
    frames: [Frame { set: vk::DescriptorSet::null(), scene: VkBufferRec::ZERO, vertices: VkBufferRec::ZERO, indices: VkBufferRec::ZERO }; VK_FRAMES],
};
#[derive(Clone, Copy, PartialEq)]
enum Is {
    NotYet,
    Ready,
    Failed,
}
static mut M: Made = NONE;
static mut IS: Is = Is::NotYet;
/// The frame in flight the last pass belonged to, and whether one was drawn in it already.
static mut LAST_CMD: (i32, u64) = (-1, 0);
static mut SERIAL: u64 = 0;

/// All of it is there; made at the first call. When something cannot be made the round shadows stay, with one line in the log.
pub unsafe fn ready() -> bool {
    if vkc.device == vk::Device::null() {
        return false;
    }
    if IS == Is::NotYet {
        IS = if make() { Is::Ready } else { Is::Failed };
        if IS == Is::Failed {
            close();
            IS = Is::Failed;
            vlog!("Shadows=Real could not be set up; the round shadows are drawn");
        } else {
            vlog!("Shadows=Real: an atlas of %ux%u, %d sample(s)", ACROSS * TILE, DOWN * TILE, vkc.samples.as_raw() as i32);
        }
    }
    if IS == Is::Ready && M.samples != samples() {
        // Antialiasing was given up for want of memory (vk_create_swapchain); the GPU is idle after that or made so here.
        vkf!(vkDeviceWaitIdle)(vkc.device);
        vkf!(vkDestroyPipeline)(vkc.device, M.receive, null());
        M.receive = receive_pipeline();
        M.samples = samples();
        if M.receive == vk::Pipeline::null() {
            IS = Is::Failed;
        }
    }
    IS == Is::Ready
}
unsafe fn samples() -> vk::SampleCountFlags {
    if vkc.samples.as_raw() > 1 { vkc.samples } else { vk::SampleCountFlags::TYPE_1 }
}

pub unsafe fn failed() -> bool {
    IS == Is::Failed
}

pub unsafe fn close() {
    let d = vkc.device;
    if d != vk::Device::null() {
        for f in 0..VK_FRAMES {
            vk_destroy_buffer(&raw mut M.frames[f].scene);
            vk_destroy_buffer(&raw mut M.frames[f].vertices);
            vk_destroy_buffer(&raw mut M.frames[f].indices);
        }
        macro_rules! gone {
            ($f:ident, $h:expr) => {
                if $h != Default::default() {
                    vkf!($f)(d, $h, null());
                }
            };
        }
        gone!(vkDestroyPipeline, M.map);
        gone!(vkDestroyPipeline, M.receive);
        gone!(vkDestroyPipelineLayout, M.layout);
        gone!(vkDestroyDescriptorPool, M.pool);
        gone!(vkDestroyDescriptorSetLayout, M.set_layout);
        gone!(vkDestroySampler, M.sampler);
        gone!(vkDestroyImageView, M.atlas_view);
        gone!(vkDestroyImage, M.atlas);
        gone!(vkFreeMemory, M.atlas_memory);
    }
    M = NONE;
    IS = Is::NotYet;
    LAST_CMD = (-1, 0);
}

unsafe fn make() -> bool {
    let d = vkc.device;
    if samples().as_raw() > 1 {
        let mut f = vk::PhysicalDeviceFeatures2::default();
        vkf!(vkGetPhysicalDeviceFeatures2)(vkc.gpu, &mut f);
        if f.features.sample_rate_shading == 0 {
            vlog!("Shadows=Real needs per-sample shading for Antialiasing, which this GPU lacks");
            return false;
        }
    }
    let ok = |r: vk::Result| r == vk::Result::SUCCESS;
    // the atlas
    let ii = vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format: ATLAS_FORMAT,
        extent: vk::Extent3D { width: ACROSS * TILE, height: DOWN * TILE, depth: 1 },
        mip_levels: 1,
        array_layers: 1,
        samples: vk::SampleCountFlags::TYPE_1,
        tiling: vk::ImageTiling::OPTIMAL,
        usage: vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        ..Default::default()
    };
    if !ok(vkf!(vkCreateImage)(d, &ii, null(), &raw mut M.atlas)) {
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetImageMemoryRequirements)(d, M.atlas, &mut req);
    let ai = vk::MemoryAllocateInfo {
        allocation_size: req.size,
        memory_type_index: vk_memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL),
        ..Default::default()
    };
    if !ok(vkf!(vkAllocateMemory)(d, &ai, null(), &raw mut M.atlas_memory)) || !ok(vkf!(vkBindImageMemory)(d, M.atlas, M.atlas_memory, 0)) {
        return false;
    }
    let vi = vk::ImageViewCreateInfo {
        image: M.atlas,
        view_type: vk::ImageViewType::TYPE_2D,
        format: ATLAS_FORMAT,
        subresource_range: vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::DEPTH, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 },
        ..Default::default()
    };
    let si = vk::SamplerCreateInfo {
        mag_filter: vk::Filter::NEAREST,
        min_filter: vk::Filter::NEAREST,
        address_mode_u: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        address_mode_v: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        address_mode_w: vk::SamplerAddressMode::CLAMP_TO_EDGE,
        ..Default::default()
    };
    if !ok(vkf!(vkCreateImageView)(d, &vi, null(), &raw mut M.atlas_view)) || !ok(vkf!(vkCreateSampler)(d, &si, null(), &raw mut M.sampler)) {
        return false;
    }
    // the set: 0 the atlas, 1 the depth picture, 2 the sampler, 3 the scene
    let b = |binding, ty, stages, s: *const vk::Sampler| vk::DescriptorSetLayoutBinding {
        binding,
        descriptor_type: ty,
        descriptor_count: 1,
        stage_flags: stages,
        p_immutable_samplers: s,
        ..Default::default()
    };
    let (vs, fs) = (vk::ShaderStageFlags::VERTEX, vk::ShaderStageFlags::FRAGMENT);
    let bindings = [
        b(0, vk::DescriptorType::SAMPLED_IMAGE, fs, null()),
        b(1, vk::DescriptorType::SAMPLED_IMAGE, fs, null()),
        b(2, vk::DescriptorType::SAMPLER, fs, &raw const M.sampler),
        b(3, vk::DescriptorType::STORAGE_BUFFER, vs | fs, null()),
    ];
    let li = vk::DescriptorSetLayoutCreateInfo { binding_count: 4, p_bindings: bindings.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkCreateDescriptorSetLayout)(d, &li, null(), &raw mut M.set_layout)) {
        return false;
    }
    let n = VK_FRAMES as u32;
    let sizes = [
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLED_IMAGE, descriptor_count: 2 * n },
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLER, descriptor_count: n },
        vk::DescriptorPoolSize { ty: vk::DescriptorType::STORAGE_BUFFER, descriptor_count: n },
    ];
    let pi = vk::DescriptorPoolCreateInfo { max_sets: n, pool_size_count: 3, p_pool_sizes: sizes.as_ptr(), ..Default::default() };
    if !ok(vkf!(vkCreateDescriptorPool)(d, &pi, null(), &raw mut M.pool)) {
        return false;
    }
    for f in 0..VK_FRAMES {
        let ai = vk::DescriptorSetAllocateInfo { descriptor_pool: M.pool, descriptor_set_count: 1, p_set_layouts: &raw const M.set_layout, ..Default::default() };
        if !ok(vkf!(vkAllocateDescriptorSets)(d, &ai, &raw mut M.frames[f].set))
            || !vk_create_buffer(size_of::<GpuScene>() as u64, vk::BufferUsageFlags::STORAGE_BUFFER, true, &raw mut M.frames[f].scene)
        {
            return false;
        }
    }
    let pr = vk::PushConstantRange { stage_flags: vs, offset: 0, size: 48 };
    let pli = vk::PipelineLayoutCreateInfo {
        set_layout_count: 1,
        p_set_layouts: &raw const M.set_layout,
        push_constant_range_count: 1,
        p_push_constant_ranges: &pr,
        ..Default::default()
    };
    if !ok(vkf!(vkCreatePipelineLayout)(d, &pli, null(), &raw mut M.layout)) {
        return false;
    }
    M.map = pipeline(&vk_spv_shadow_map_vert, None);
    M.receive = receive_pipeline();
    M.samples = samples();
    M.map != vk::Pipeline::null() && M.receive != vk::Pipeline::null()
}

unsafe fn receive_pipeline() -> vk::Pipeline {
    pipeline(&vk_spv_shadow_box_vert, Some(if samples().as_raw() > 1 { &vk_spv_shadow_receive_ms_frag[..] } else { &vk_spv_shadow_receive_frag[..] }))
}

/// Without a fragment shader the atlas's pipeline, with one the pass over the picture.
unsafe fn pipeline(vert: &[u32], frag: Option<&[u32]>) -> vk::Pipeline {
    let module = |code: &[u32]| {
        let ci = vk::ShaderModuleCreateInfo { code_size: code.len() * 4, p_code: code.as_ptr(), ..Default::default() };
        let mut m = vk::ShaderModule::null();
        vkf!(vkCreateShaderModule)(vkc.device, &ci, null(), &mut m);
        m
    };
    let (vm, fm) = (module(vert), frag.map_or(vk::ShaderModule::null(), module));
    let map = frag.is_none();
    let stage = |stage, module| vk::PipelineShaderStageCreateInfo { stage, module, p_name: c"main".as_ptr(), ..Default::default() };
    let stages = [stage(vk::ShaderStageFlags::VERTEX, vm), stage(vk::ShaderStageFlags::FRAGMENT, fm)];
    let binding = vk::VertexInputBindingDescription { binding: 0, stride: 12, input_rate: vk::VertexInputRate::VERTEX };
    let attr = vk::VertexInputAttributeDescription { location: 0, binding: 0, format: vk::Format::R32G32B32_SFLOAT, offset: 0 };
    let vi = vk::PipelineVertexInputStateCreateInfo {
        vertex_binding_description_count: map as u32,
        p_vertex_binding_descriptions: &binding,
        vertex_attribute_description_count: map as u32,
        p_vertex_attribute_descriptions: &attr,
        ..Default::default()
    };
    let ia = vk::PipelineInputAssemblyStateCreateInfo { topology: vk::PrimitiveTopology::TRIANGLE_LIST, ..Default::default() };
    let vp = vk::PipelineViewportStateCreateInfo { viewport_count: 1, scissor_count: 1, ..Default::default() };
    let rs = vk::PipelineRasterizationStateCreateInfo {
        polygon_mode: vk::PolygonMode::FILL,
        // The box: only its far sides, so each pixel is drawn once wherever the viewer is (math.rs tests which these are).
        cull_mode: if map { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK },
        front_face: vk::FrontFace::COUNTER_CLOCKWISE,
        line_width: 1.0,
        ..Default::default()
    };
    let ms = vk::PipelineMultisampleStateCreateInfo { rasterization_samples: if map { vk::SampleCountFlags::TYPE_1 } else { samples() }, ..Default::default() };
    let ds = vk::PipelineDepthStencilStateCreateInfo {
        depth_test_enable: map as u32,
        depth_write_enable: map as u32,
        depth_compare_op: vk::CompareOp::GREATER,
        ..Default::default()
    };
    // the picture times alpha, plus the colour (the fog's part); the picture's own alpha stays
    let att = vk::PipelineColorBlendAttachmentState {
        blend_enable: vk::TRUE,
        src_color_blend_factor: vk::BlendFactor::ONE,
        dst_color_blend_factor: vk::BlendFactor::SRC_ALPHA,
        color_blend_op: vk::BlendOp::ADD,
        src_alpha_blend_factor: vk::BlendFactor::ZERO,
        dst_alpha_blend_factor: vk::BlendFactor::ONE,
        alpha_blend_op: vk::BlendOp::ADD,
        color_write_mask: vk::ColorComponentFlags::RGBA,
    };
    let cb = vk::PipelineColorBlendStateCreateInfo { attachment_count: !map as u32, p_attachments: &att, ..Default::default() };
    let dynamic = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dy = vk::PipelineDynamicStateCreateInfo { dynamic_state_count: 2, p_dynamic_states: dynamic.as_ptr(), ..Default::default() };
    let ri = vk::PipelineRenderingCreateInfo {
        color_attachment_count: !map as u32,
        p_color_attachment_formats: &raw const vkc.swap_format,
        depth_attachment_format: if map { ATLAS_FORMAT } else { vk::Format::UNDEFINED },
        ..Default::default()
    };
    let pi = vk::GraphicsPipelineCreateInfo {
        p_next: &ri as *const _ as *const c_void,
        stage_count: if map { 1 } else { 2 },
        p_stages: stages.as_ptr(),
        p_vertex_input_state: &vi,
        p_input_assembly_state: &ia,
        p_viewport_state: &vp,
        p_rasterization_state: &rs,
        p_multisample_state: &ms,
        p_depth_stencil_state: &ds,
        p_color_blend_state: &cb,
        p_dynamic_state: &dy,
        layout: M.layout,
        ..Default::default()
    };
    let mut p = vk::Pipeline::null();
    if vm != vk::ShaderModule::null()
        && (map || fm != vk::ShaderModule::null())
        && vkf!(vkCreateGraphicsPipelines)(vkc.device, vk::PipelineCache::null(), 1, &pi, null(), &mut p) != vk::Result::SUCCESS
    {
        p = vk::Pipeline::null();
    }
    for m in [vm, fm] {
        if m != vk::ShaderModule::null() {
            vkf!(vkDestroyShaderModule)(vkc.device, m, null());
        }
    }
    p
}

/// A buffer with room for `need` bytes; the frame it belongs to is not in use by the GPU.
unsafe fn room(b: *mut VkBufferRec, need: u64, usage: vk::BufferUsageFlags) -> bool {
    if (*b).size >= need && (*b).buffer != vk::Buffer::null() {
        return true;
    }
    vk_destroy_buffer(b);
    vk_create_buffer((need + need / 2).max(256 << 10), usage, true, b)
}

pub unsafe fn camera() -> math::Camera {
    let v = |v: game::V3| [v.x, v.y, v.z];
    let m = game::gr_view_matrix;
    let st = crate::host_vk_draw::state();
    let gs = &*(&raw const game::gr_screen);
    math::Camera {
        eye: v(game::gr_view_pos),
        m: [v(m.r), v(m.u), v(m.f)],
        mul: [game::gr_projection_xmul, game::gr_projection_ymul],
        offset: [gs.offset_x as f32, gs.offset_y as f32],
        k: game::gr_depth_scale * game::Gr_3d_zmult,
        clip: [st.clip_x, st.clip_y, st.clip_w, st.clip_h],
        view: [st.view_x, st.view_y, st.view_w, st.view_h],
    }
}

/// A frame's end (vk_end_frame): the buffers of the next one are free.
pub unsafe fn frame_done() {
    SERIAL += 1;
}

/// Draws the casters' tiles, then their shadows over what the frame shows so far.
pub unsafe fn render(casters: &[Caster], now: &Meshes, before: &Meshes) {
    let mut cmd = vk_cmd(); // begins the frame if nothing has
    if cmd == vk::CommandBuffer::null() {
        return; // minimised
    }
    let cam = camera();
    let Some(rays) = cam.rays() else { return };
    let i = vk_frame_index as usize;
    if LAST_CMD == (i as i32, SERIAL) {
        // A second scene in one frame: what the first one wrote must have been drawn.
        vk_wait_idle();
        cmd = vk_cmd();
    }
    LAST_CMD = (i as i32, SERIAL);
    let f = &raw mut M.frames[i];
    let get = |d: &(bool, usize)| -> (&Meshes, &Draw) { if d.0 { (now, &now.draws[d.1]) } else { (before, &before.draws[d.1]) } };
    let (mut nv, mut ni) = (0u64, 0u64);
    for d in casters.iter().flat_map(|c| c.draws.iter()) {
        let (_, d) = get(d);
        nv += d.vertices.1 as u64;
        ni += d.indices.1 as u64;
    }
    if !room(&raw mut (*f).vertices, nv * 12, vk::BufferUsageFlags::VERTEX_BUFFER) || !room(&raw mut (*f).indices, ni * 2, vk::BufferUsageFlags::INDEX_BUFFER) {
        return;
    }

    // the scene's numbers
    let st = crate::host_vk_draw::state();
    let v4 = |v: V, w: f32| [v[0], v[1], v[2], w];
    let sc = (*f).scene.mapped as *mut GpuScene;
    (*sc).eye = v4(cam.eye, cam.k);
    (*sc).ray = rays.map(|r| v4(r, 0.0));
    (*sc).clip = cam.clip_rows();
    (*sc).fog = v4(st.fog_color, st.fog as u32 as f32);
    (*sc).fog_range = [st.fog_start, st.fog_end, 0.0, 0.0];
    let (tw, th) = (1.0 / ACROSS as f32, 1.0 / DOWN as f32);
    for (k, c) in casters.iter().enumerate() {
        let others = casters.iter().enumerate().filter(|(j, o)| *j != k && o.fit.touches(&c.fit)).fold(0u32, |m, (j, _)| m | 1 << j);
        (*sc).casters[k] = GpuCaster {
            row: c.fit.row,
            tile: [(k as u32 % ACROSS) as f32 * tw, (k as u32 / ACROSS) as f32 * th, tw, th],
            centre: v4(c.fit.centre, c.dark),
            half: [v4(c.fit.half[0], c.fit.depth0), v4(c.fit.half[1], c.fit.depth_range), v4(c.fit.half[2], c.fit.width)],
            to_light: v4(c.to_light, c.low),
            fade: [c.fit.fade[0], c.fit.fade[1], 0.0, 0.0],
            others: [others, 0, 0, 0],
        };
    }
    let img = |view, layout| vk::DescriptorImageInfo { sampler: vk::Sampler::null(), image_view: view, image_layout: layout };
    let images = [img(M.atlas_view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL), img(vkc.depth_view, vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL)];
    let buffer = vk::DescriptorBufferInfo { buffer: (*f).scene.buffer, offset: 0, range: vk::WHOLE_SIZE };
    let write = |binding, ty| vk::WriteDescriptorSet { dst_set: (*f).set, dst_binding: binding, descriptor_count: 1, descriptor_type: ty, ..Default::default() };
    let writes = [
        vk::WriteDescriptorSet { p_image_info: &images[0], ..write(0, vk::DescriptorType::SAMPLED_IMAGE) },
        vk::WriteDescriptorSet { p_image_info: &images[1], ..write(1, vk::DescriptorType::SAMPLED_IMAGE) },
        vk::WriteDescriptorSet { p_buffer_info: &buffer, ..write(3, vk::DescriptorType::STORAGE_BUFFER) },
    ];
    vkf!(vkUpdateDescriptorSets)(vkc.device, 3, writes.as_ptr(), 0, null());

    vk_suspend_rendering();
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    use vk::PipelineStageFlags2 as P;
    let depth = vk::ImageAspectFlags::DEPTH;
    let tests = P::EARLY_FRAGMENT_TESTS | P::LATE_FRAGMENT_TESTS;
    let depth_rw = A::DEPTH_STENCIL_ATTACHMENT_READ | A::DEPTH_STENCIL_ATTACHMENT_WRITE;

    // ---- the tiles ----
    vk_image_barrier(cmd, M.atlas, depth, L::UNDEFINED, L::DEPTH_ATTACHMENT_OPTIMAL, P::FRAGMENT_SHADER, A::empty(), tests, depth_rw);
    let rows = (casters.len() as u32).div_ceil(ACROSS);
    let area = vk::Rect2D { offset: vk::Offset2D::default(), extent: vk::Extent2D { width: ACROSS * TILE, height: rows * TILE } };
    let da = vk::RenderingAttachmentInfo {
        image_view: M.atlas_view,
        image_layout: L::DEPTH_ATTACHMENT_OPTIMAL,
        load_op: vk::AttachmentLoadOp::CLEAR, // 0: no surface
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    let ri = vk::RenderingInfo { render_area: area, layer_count: 1, p_depth_attachment: &da, ..Default::default() };
    vkf!(vkCmdBeginRendering)(cmd, &ri);
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, M.map);
    vkf!(vkCmdBindVertexBuffers)(cmd, 0, 1, &raw const (*f).vertices.buffer, &0);
    vkf!(vkCmdBindIndexBuffer)(cmd, (*f).indices.buffer, 0, vk::IndexType::UINT16);
    let (mut v0, mut i0) = (0usize, 0usize);
    for (k, c) in casters.iter().enumerate() {
        let (x, y) = ((k as u32 % ACROSS * TILE) as f32, (k as u32 / ACROSS * TILE) as f32);
        let vp = vk::Viewport { x, y, width: TILE as f32, height: TILE as f32, min_depth: 0.0, max_depth: 1.0 };
        let sr = vk::Rect2D { offset: vk::Offset2D { x: x as i32, y: y as i32 }, extent: vk::Extent2D { width: TILE, height: TILE } };
        vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
        vkf!(vkCmdSetScissor)(cmd, 0, 1, &sr);
        for d in c.draws.iter() {
            let (m, d) = get(d);
            let (v, ix) = (&m.vertices[d.vertices.0..][..d.vertices.1], &m.indices[d.indices.0..][..d.indices.1]);
            core::ptr::copy_nonoverlapping(v.as_ptr(), ((*f).vertices.mapped as *mut V).add(v0), v.len());
            core::ptr::copy_nonoverlapping(ix.as_ptr(), ((*f).indices.mapped as *mut u16).add(i0), ix.len());
            let push = c.fit.model_rows(&d.orient, d.pos);
            vkf!(vkCmdPushConstants)(cmd, M.layout, vk::ShaderStageFlags::VERTEX, 0, 48, &push as *const _ as *const c_void);
            vkf!(vkCmdDrawIndexed)(cmd, ix.len() as u32, 1, i0 as u32, v0 as i32, 0);
            v0 += v.len();
            i0 += ix.len();
        }
    }
    vkf!(vkCmdEndRendering)(cmd);
    vk_image_barrier(cmd, M.atlas, depth, L::DEPTH_ATTACHMENT_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, tests, depth_rw, P::FRAGMENT_SHADER, A::SHADER_SAMPLED_READ);

    // ---- the picture ----
    vk_image_barrier(cmd, vkc.depth_image, depth, L::DEPTH_ATTACHMENT_OPTIMAL, L::DEPTH_READ_ONLY_OPTIMAL, tests, depth_rw, P::FRAGMENT_SHADER, A::SHADER_SAMPLED_READ);
    let many = vkc.msaa_view != vk::ImageView::null();
    let (picture, view) = if many { (vkc.msaa_image, vkc.msaa_view) } else { (vk_target_image(), vk_target_view()) };
    let again = |cmd| {
        let rw = A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE;
        let (c, l, out) = (vk::ImageAspectFlags::COLOR, L::COLOR_ATTACHMENT_OPTIMAL, P::COLOR_ATTACHMENT_OUTPUT);
        vk_image_barrier(cmd, picture, c, l, l, out, rw, out, rw);
    };
    again(cmd);
    let ca = vk::RenderingAttachmentInfo {
        image_view: view,
        image_layout: L::COLOR_ATTACHMENT_OPTIMAL,
        load_op: vk::AttachmentLoadOp::LOAD,
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    let ri = vk::RenderingInfo {
        render_area: vk::Rect2D { offset: vk::Offset2D::default(), extent: vkc.target_extent },
        layer_count: 1,
        color_attachment_count: 1,
        p_color_attachments: &ca,
        ..Default::default()
    };
    vkf!(vkCmdBeginRendering)(cmd, &ri);
    let vp = vk::Viewport { x: cam.view[0], y: cam.view[1], width: cam.view[2], height: cam.view[3], min_depth: 0.0, max_depth: 1.0 };
    let (sx, sy, sw, sh) = game_scissor(cam.view);
    let sr = vk::Rect2D { offset: vk::Offset2D { x: sx, y: sy }, extent: vk::Extent2D { width: sw, height: sh } };
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, M.receive);
    vkf!(vkCmdBindDescriptorSets)(cmd, vk::PipelineBindPoint::GRAPHICS, M.layout, 0, 1, &raw const (*f).set, 0, null());
    vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
    vkf!(vkCmdSetScissor)(cmd, 0, 1, &sr);
    vkf!(vkCmdDraw)(cmd, 36, casters.len() as u32, 0, 0);
    vkf!(vkCmdEndRendering)(cmd);
    again(cmd);
    vk_image_barrier(cmd, vkc.depth_image, depth, L::DEPTH_READ_ONLY_OPTIMAL, L::DEPTH_ATTACHMENT_OPTIMAL, P::FRAGMENT_SHADER, A::empty(), tests, depth_rw);
    // the game's next draw resumes its own pass and binds its state again (vk_draw_frame_start)
}
unsafe fn game_scissor(view: [f32; 4]) -> (i32, i32, u32, u32) {
    crate::host_vk_draw::pure::scissor(view, vkc.target_extent.width, vkc.target_extent.height)
}
