//! modern/vk_draw.cpp in Rust: the OpenGL back end's state, the pipelines, and the drawing entry points. Statement by
//! statement as the C++ (which follows vsdk/gr_opengl.cpp), with the C++'s float semantics (pure.rs).
use super::ffi::*;
use super::pixel_light;
use super::pure::{self, State, TexAction};
use super::tcache;
use super::shared::*;
use ash::vk;
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

/// vk_texture_layout, vk_texture_set: vk_internal.h's, read by vk_tcache (and declared for vk_post).
#[no_mangle]
pub static mut vk_texture_layout: vk::DescriptorSetLayout = vk::DescriptorSetLayout::null();
#[no_mangle]
pub static mut vk_texture_set: vk::DescriptorSet = vk::DescriptorSet::null();

pub const PRIM_FAN: i32 = 0;
pub const PRIM_TRIANGLES: i32 = 1;
pub const PRIM_LINES: i32 = 2;

struct Draw {
    pool: vk::DescriptorPool,
    samplers: [vk::Sampler; 3],
    /// The anisotropic filter of the first sampler, 0 without.
    filter: i32,
    layout: vk::PipelineLayout,
    pipelines: [[vk::Pipeline; 2]; pure::BLEND_PAIRS],
    vs: State,
    bound_pipeline_pair: i32,
    bound_pipeline_class: i32,
    bound_depth_test: i32,
    bound_depth_write: i32,
    bound_depth_op: i32,
    bound_topology: i32,
    bound_view: [f32; 4],
}
static mut D: Draw = Draw {
    pool: vk::DescriptorPool::null(),
    samplers: [vk::Sampler::null(); 3],
    filter: 0,
    layout: vk::PipelineLayout::null(),
    pipelines: [[vk::Pipeline::null(); 2]; pure::BLEND_PAIRS],
    vs: State {
        texture_source: 0,
        blend_pair: 0,
        depth_test: false,
        depth_write: false,
        depth_op: 0,
        fog: false,
        fog_start: 0.0,
        fog_end: 0.0,
        fog_color: [0.0; 3],
        view_x: 0.0,
        view_y: 0.0,
        view_w: 0.0,
        view_h: 0.0,
        clip_x: 0.0,
        clip_y: 0.0,
        clip_w: 0.0,
        clip_h: 0.0,
    },
    bound_pipeline_pair: -1,
    bound_pipeline_class: -1,
    bound_depth_test: -1,
    bound_depth_write: -1,
    bound_depth_op: -1,
    bound_topology: -1,
    bound_view: [0.0; 4],
};
#[inline(always)]
fn d() -> *mut Draw {
    unsafe { addr_of_mut!(D) }
}

#[inline(always)]
unsafe fn dev() -> vk::Device {
    (*addr_of!(vkc)).device
}

unsafe fn shader(code: &[u32]) -> vk::ShaderModule {
    let ci = vk::ShaderModuleCreateInfo { code_size: code.len() * 4, p_code: code.as_ptr(), ..Default::default() };
    let mut m = vk::ShaderModule::null();
    vkf!(vkCreateShaderModule)(dev(), &ci, null(), &mut m);
    m
}

unsafe fn create_pipelines() -> bool {
    use crate::host_ffi::vk_shaders::{vk_spv_gr_frag, vk_spv_gr_vert};
    let attrs = [
        vk::VertexInputAttributeDescription { location: 0, binding: 0, format: vk::Format::R32G32B32_SFLOAT, offset: 0 },
        vk::VertexInputAttributeDescription { location: 1, binding: 0, format: vk::Format::R8G8B8A8_UNORM, offset: 12 },
        vk::VertexInputAttributeDescription { location: 2, binding: 0, format: vk::Format::R32G32B32A32_SFLOAT, offset: 16 },
        vk::VertexInputAttributeDescription { location: 3, binding: 0, format: vk::Format::R32G32B32A32_SFLOAT, offset: 32 },
    ];
    let dd = d();
    make_pipelines(&vk_spv_gr_vert, &vk_spv_gr_frag, 48, &attrs, (*dd).layout, 2, &mut (*dd).pipelines) && pixel_light::create_pipelines()
}

/// The pipelines of one pair of shaders: each blend pair for triangles and, with `classes` 2, for lines.
pub unsafe fn make_pipelines(
    vert: &[u32], frag: &[u32], stride: u32, attrs: &[vk::VertexInputAttributeDescription], layout: vk::PipelineLayout, classes: usize,
    out: &mut [[vk::Pipeline; 2]; pure::BLEND_PAIRS],
) -> bool {
    let vert = shader(vert);
    let frag = shader(frag);
    if vert == vk::ShaderModule::null() || frag == vk::ShaderModule::null() {
        return false;
    }
    let stages = [
        vk::PipelineShaderStageCreateInfo { stage: vk::ShaderStageFlags::VERTEX, module: vert, p_name: c"main".as_ptr(), ..Default::default() },
        vk::PipelineShaderStageCreateInfo { stage: vk::ShaderStageFlags::FRAGMENT, module: frag, p_name: c"main".as_ptr(), ..Default::default() },
    ];
    let binding = vk::VertexInputBindingDescription { binding: 0, stride, input_rate: vk::VertexInputRate::VERTEX };
    let vi = vk::PipelineVertexInputStateCreateInfo {
        vertex_binding_description_count: 1,
        p_vertex_binding_descriptions: &binding,
        vertex_attribute_description_count: attrs.len() as u32,
        p_vertex_attribute_descriptions: attrs.as_ptr(),
        ..Default::default()
    };
    let mut ia = vk::PipelineInputAssemblyStateCreateInfo::default();
    let vp = vk::PipelineViewportStateCreateInfo { viewport_count: 1, scissor_count: 1, ..Default::default() };
    let rs = vk::PipelineRasterizationStateCreateInfo {
        polygon_mode: vk::PolygonMode::FILL,
        cull_mode: vk::CullModeFlags::NONE, // the OpenGL back end sets glCullFace but never enables culling
        front_face: vk::FrontFace::COUNTER_CLOCKWISE,
        line_width: 1.0,
        ..Default::default()
    };
    let samples = (*addr_of!(vkc)).samples;
    let ms = vk::PipelineMultisampleStateCreateInfo {
        rasterization_samples: if samples.as_raw() != 0 { samples } else { vk::SampleCountFlags::TYPE_1 },
        ..Default::default()
    };
    let ds = vk::PipelineDepthStencilStateCreateInfo::default();
    let dyn_states = [
        vk::DynamicState::VIEWPORT,
        vk::DynamicState::SCISSOR,
        vk::DynamicState::DEPTH_TEST_ENABLE,
        vk::DynamicState::DEPTH_WRITE_ENABLE,
        vk::DynamicState::DEPTH_COMPARE_OP,
        vk::DynamicState::PRIMITIVE_TOPOLOGY,
    ];
    let dy = vk::PipelineDynamicStateCreateInfo {
        dynamic_state_count: dyn_states.len() as u32,
        p_dynamic_states: dyn_states.as_ptr(),
        ..Default::default()
    };
    let swap_format = addr_of!(vkc.swap_format);
    let rinfo = vk::PipelineRenderingCreateInfo {
        color_attachment_count: 1,
        p_color_attachment_formats: swap_format,
        depth_attachment_format: (*addr_of!(vkc)).depth_format,
        ..Default::default()
    };
    let mut ok = true;
    let mut p = 0;
    while p < pure::BLEND_PAIRS && ok {
        let f = pure::blend_factors(p);
        let att = vk::PipelineColorBlendAttachmentState {
            blend_enable: vk::TRUE,
            src_color_blend_factor: vk::BlendFactor::from_raw(f[0]),
            dst_color_blend_factor: vk::BlendFactor::from_raw(f[1]),
            color_blend_op: vk::BlendOp::ADD,
            src_alpha_blend_factor: vk::BlendFactor::from_raw(f[2]),
            dst_alpha_blend_factor: vk::BlendFactor::from_raw(f[3]),
            alpha_blend_op: vk::BlendOp::ADD,
            color_write_mask: vk::ColorComponentFlags::R
                | vk::ColorComponentFlags::G
                | vk::ColorComponentFlags::B
                | vk::ColorComponentFlags::A,
        };
        let cb = vk::PipelineColorBlendStateCreateInfo { attachment_count: 1, p_attachments: &att, ..Default::default() };
        let mut cls = 0;
        while cls < classes && ok {
            ia.topology = if cls != 0 { vk::PrimitiveTopology::LINE_LIST } else { vk::PrimitiveTopology::TRIANGLE_LIST };
            let pi = vk::GraphicsPipelineCreateInfo {
                p_next: &rinfo as *const _ as *const core::ffi::c_void,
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
                layout,
                ..Default::default()
            };
            ok = vkf!(vkCreateGraphicsPipelines)(dev(), vk::PipelineCache::null(), 1, &pi, null(), &mut out[p][cls])
                == vk::Result::SUCCESS;
            cls += 1;
        }
        p += 1;
    }
    vkf!(vkDestroyShaderModule)(dev(), vert, null());
    vkf!(vkDestroyShaderModule)(dev(), frag, null());
    ok
}

pub unsafe fn state() -> State {
    (*d()).vs
}

pub unsafe fn pipeline_layout() -> vk::PipelineLayout {
    (*d()).layout
}

/// The sampler of a texture that repeats. [Display] AnisotropicFilter: this one alone (texture_filter.rs); 0 is without.
fn repeating(filter: i32) -> vk::SamplerCreateInfo<'static> {
    vk::SamplerCreateInfo {
        // GL_LINEAR, or GL_LINEAR_MIPMAP_LINEAR for a texture with mipmaps: the same sampler (an image without mipmaps
        // has only level 0).
        mag_filter: vk::Filter::LINEAR,
        min_filter: vk::Filter::LINEAR,
        mipmap_mode: vk::SamplerMipmapMode::LINEAR,
        max_lod: vk::LOD_CLAMP_NONE,
        address_mode_u: vk::SamplerAddressMode::REPEAT,
        address_mode_v: vk::SamplerAddressMode::REPEAT,
        address_mode_w: vk::SamplerAddressMode::REPEAT,
        anisotropy_enable: (filter > 0) as vk::Bool32,
        max_anisotropy: filter as f32,
        ..Default::default()
    }
}
/// Writes the set's samplers from `first` on. Nothing of the GPU uses the set.
unsafe fn write_samplers(first: usize, n: usize) {
    let info = (*d()).samplers.map(|sampler| vk::DescriptorImageInfo { sampler, ..Default::default() });
    let w = vk::WriteDescriptorSet {
        dst_set: *addr_of!(vk_texture_set),
        dst_binding: 1,
        dst_array_element: first as u32,
        descriptor_count: n as u32,
        descriptor_type: vk::DescriptorType::SAMPLER,
        p_image_info: info[first..].as_ptr(),
        ..Default::default()
    };
    vkf!(vkUpdateDescriptorSets)(dev(), 1, &w, 0, null());
}
/// Does the texture filter in use differ from the sampler's?
pub unsafe fn filter_due() -> bool {
    (*d()).filter != crate::host_vk_device::device::anisotropy()
}
/// The sampler for the texture filter in use. The GPU is idle and no frame is begun.
pub unsafe fn follow_filter() -> bool {
    let dd = d();
    let n = crate::host_vk_device::device::anisotropy();
    if (*dd).filter == n || (*dd).samplers[0] == vk::Sampler::null() {
        return true;
    }
    let mut s = vk::Sampler::null();
    if vkf!(vkCreateSampler)(dev(), &repeating(n), null(), &mut s) != vk::Result::SUCCESS {
        return false;
    }
    let old = core::mem::replace(&mut (*dd).samplers[0], s);
    write_samplers(0, 1);
    vkf!(vkDestroySampler)(dev(), old, null());
    (*dd).filter = n;
    true
}

pub unsafe fn init() -> bool {
    let dd = d();
    (*dd).filter = crate::host_vk_device::device::anisotropy();
    let mut si = repeating((*dd).filter);
    if vkf!(vkCreateSampler)(dev(), &si, null(), &mut (*dd).samplers[0]) != vk::Result::SUCCESS {
        return false;
    }
    si.anisotropy_enable = vk::FALSE;
    si.max_anisotropy = 0.0;
    // GL_CLAMP: coordinates clamped to [0, 1], linear filtering at the edge takes in the border colour (0, 0, 0, 0).
    si.address_mode_u = vk::SamplerAddressMode::CLAMP_TO_BORDER;
    si.address_mode_v = vk::SamplerAddressMode::CLAMP_TO_BORDER;
    si.address_mode_w = vk::SamplerAddressMode::CLAMP_TO_BORDER;
    si.border_color = vk::BorderColor::FLOAT_TRANSPARENT_BLACK;
    if vkf!(vkCreateSampler)(dev(), &si, null(), &mut (*dd).samplers[1]) != vk::Result::SUCCESS {
        return false;
    }
    si.address_mode_u = vk::SamplerAddressMode::CLAMP_TO_EDGE;
    si.address_mode_v = vk::SamplerAddressMode::CLAMP_TO_EDGE;
    si.address_mode_w = vk::SamplerAddressMode::CLAMP_TO_EDGE;
    if vkf!(vkCreateSampler)(dev(), &si, null(), &mut (*dd).samplers[2]) != vk::Result::SUCCESS {
        return false;
    }

    let b = [
        vk::DescriptorSetLayoutBinding {
            binding: 0,
            descriptor_type: vk::DescriptorType::SAMPLED_IMAGE,
            descriptor_count: VK_MAX_TEXTURES,
            stage_flags: vk::ShaderStageFlags::FRAGMENT,
            ..Default::default()
        },
        vk::DescriptorSetLayoutBinding {
            binding: 1,
            descriptor_type: vk::DescriptorType::SAMPLER,
            descriptor_count: 3,
            stage_flags: vk::ShaderStageFlags::FRAGMENT, // not immutable: the texture filter can change (follow_filter)
            ..Default::default()
        },
    ];
    let bf = [
        vk::DescriptorBindingFlags::PARTIALLY_BOUND
            | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND
            | vk::DescriptorBindingFlags::UPDATE_UNUSED_WHILE_PENDING,
        vk::DescriptorBindingFlags::empty(),
    ];
    let bfi = vk::DescriptorSetLayoutBindingFlagsCreateInfo { binding_count: 2, p_binding_flags: bf.as_ptr(), ..Default::default() };
    let li = vk::DescriptorSetLayoutCreateInfo {
        p_next: &bfi as *const _ as *const core::ffi::c_void,
        flags: vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL,
        binding_count: 2,
        p_bindings: b.as_ptr(),
        ..Default::default()
    };
    if vkf!(vkCreateDescriptorSetLayout)(dev(), &li, null(), addr_of_mut!(vk_texture_layout)) != vk::Result::SUCCESS {
        return false;
    }
    let sizes = [
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLED_IMAGE, descriptor_count: VK_MAX_TEXTURES },
        vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLER, descriptor_count: 3 },
    ];
    let pi = vk::DescriptorPoolCreateInfo {
        flags: vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND,
        max_sets: 1,
        pool_size_count: 2,
        p_pool_sizes: sizes.as_ptr(),
        ..Default::default()
    };
    if vkf!(vkCreateDescriptorPool)(dev(), &pi, null(), &mut (*dd).pool) != vk::Result::SUCCESS {
        return false;
    }
    let ai = vk::DescriptorSetAllocateInfo {
        descriptor_pool: (*dd).pool,
        descriptor_set_count: 1,
        p_set_layouts: addr_of!(vk_texture_layout),
        ..Default::default()
    };
    if vkf!(vkAllocateDescriptorSets)(dev(), &ai, addr_of_mut!(vk_texture_set)) != vk::Result::SUCCESS {
        return false;
    }
    write_samplers(0, 3);
    let pr = vk::PushConstantRange {
        stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
        offset: 0,
        size: core::mem::size_of::<pure::Push>() as u32,
    };
    let pli = vk::PipelineLayoutCreateInfo {
        set_layout_count: 1,
        p_set_layouts: addr_of!(vk_texture_layout),
        push_constant_range_count: 1,
        p_push_constant_ranges: &pr,
        ..Default::default()
    };
    if vkf!(vkCreatePipelineLayout)(dev(), &pli, null(), &mut (*dd).layout) != vk::Result::SUCCESS {
        return false;
    }
    pixel_light::init();
    if !create_pipelines() {
        return false;
    }
    // gr_opengl_init_context's state; the projection of the clip rectangle follows from gr_opengl_set_viewport.
    (*dd).vs = State::default();
    (*dd).vs.depth_op = pure::CMP_LESS_OR_EQUAL;
    true
}

pub unsafe fn free_pipelines(list: &mut [[vk::Pipeline; 2]; pure::BLEND_PAIRS]) {
    for p in list.iter_mut().flatten() {
        if *p != vk::Pipeline::null() {
            vkf!(vkDestroyPipeline)(dev(), *p, null());
        }
        *p = vk::Pipeline::null();
    }
}
unsafe fn destroy_pipelines() {
    let dd = d();
    free_pipelines(&mut (*dd).pipelines);
    pixel_light::destroy_pipelines();
    (*dd).bound_pipeline_pair = -1;
    (*dd).bound_pipeline_class = -1;
}

/// [Display] Antialiasing: the sample count changed. The GPU is idle.
pub unsafe fn set_samples() -> bool {
    destroy_pipelines();
    create_pipelines()
}

pub unsafe fn close() {
    let dd = d();
    destroy_pipelines();
    pixel_light::close();
    if (*dd).layout != vk::PipelineLayout::null() {
        vkf!(vkDestroyPipelineLayout)(dev(), (*dd).layout, null());
    }
    if (*dd).pool != vk::DescriptorPool::null() {
        vkf!(vkDestroyDescriptorPool)(dev(), (*dd).pool, null());
    }
    if *addr_of!(vk_texture_layout) != vk::DescriptorSetLayout::null() {
        vkf!(vkDestroyDescriptorSetLayout)(dev(), *addr_of!(vk_texture_layout), null());
    }
    for i in 0..3 {
        if (*dd).samplers[i] != vk::Sampler::null() {
            vkf!(vkDestroySampler)(dev(), (*dd).samplers[i], null());
        }
    }
    (*dd).layout = vk::PipelineLayout::null();
    (*dd).pool = vk::DescriptorPool::null();
    *addr_of_mut!(vk_texture_layout) = vk::DescriptorSetLayout::null();
    *addr_of_mut!(vk_texture_set) = vk::DescriptorSet::null();
    (*dd).samplers = [vk::Sampler::null(); 3];
}

pub unsafe fn frame_start() {
    let dd = d();
    (*dd).bound_pipeline_pair = -1;
    (*dd).bound_pipeline_class = -1;
    (*dd).bound_depth_test = -1;
    (*dd).bound_depth_write = -1;
    (*dd).bound_depth_op = -1;
    (*dd).bound_topology = -1;
    (*dd).bound_view[2] = -1.0;
    let f = &*addr_of!(vk_frames[vk_frame_index as usize]);
    vkf!(vkCmdBindDescriptorSets)(f.cmd, vk::PipelineBindPoint::GRAPHICS, (*dd).layout, 0, 1, addr_of!(vk_texture_set), 0, null());
}

/// Copies `size` bytes into the frame's ring; false when it is full.
unsafe fn ring_alloc(b: *mut VkBuffer, used: *mut u64, data: *const u8, size: u64, at: &mut u64) -> bool {
    let start = match pure::ring_start(*used, size, (*b).size) {
        Some(s) => s,
        None => return false,
    };
    core::ptr::copy_nonoverlapping(data, ((*b).mapped as *mut u8).add(start as usize), size as usize);
    *used = start + size;
    *at = start;
    true
}

pub unsafe fn draw(prim: i32, v: *const VkVertex, nv: i32, idx: *const u16, nidx: i32) {
    draw_with(prim, v as *const u8, 48, nv, idx, nidx, &[])
}

/// `draw` with vertices of `stride` bytes. `block` not empty: a draw of `pixel_light`, by its pipelines, with these words for its shaders.
pub unsafe fn draw_with(prim: i32, v: *const u8, stride: u64, nv: i32, idx: *const u16, nidx: i32, block: &[[f32; 4]]) {
    if nv <= 0 || (prim == PRIM_TRIANGLES && nidx <= 0) {
        return;
    }
    let mut cmd = vk_cmd();
    if cmd == vk::CommandBuffer::null() {
        return;
    }
    let dd = d();
    let f = addr_of_mut!(vk_frames[vk_frame_index as usize]);
    let (mut vat, mut iat, mut bat) = (0u64, 0u64, 0u64);
    let vbytes = nv as u64 * stride;
    let ibytes = nidx as u64 * 2;
    let (vring, vused) = (addr_of_mut!((*f).vertices), addr_of_mut!((*f).vertex_used));
    let (iring, iused) = (addr_of_mut!((*f).indices), addr_of_mut!((*f).index_used));
    let mut fill = || {
        ring_alloc(vring, vused, v, vbytes, &mut vat)
            && (idx.is_null() || ring_alloc(iring, iused, idx as *const u8, ibytes, &mut iat))
            && (block.is_empty() || ring_alloc(vring, vused, block.as_ptr() as *const u8, block.len() as u64 * 16, &mut bat))
    };
    if !fill() {
        vk_wait_idle(); // the frame's rings are free again
        cmd = vk_cmd();
        (*f).vertex_used = 0;
        (*f).index_used = 0;
        if !fill() {
            return; // larger than a ring: never from the game
        }
    }
    let vs = &(*dd).vs;
    let cls = if !block.is_empty() {
        2
    } else if prim == PRIM_LINES {
        1
    } else {
        0
    };
    if (*dd).bound_pipeline_pair != vs.blend_pair || (*dd).bound_pipeline_class != cls {
        if cls == 2 {
            pixel_light::bind(cmd, vs.blend_pair as usize);
        } else {
            vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, (*dd).pipelines[vs.blend_pair as usize][cls as usize]);
        }
        (*dd).bound_pipeline_pair = vs.blend_pair;
        (*dd).bound_pipeline_class = cls;
    }
    let topology = if prim == PRIM_LINES {
        vk::PrimitiveTopology::LINE_LIST.as_raw()
    } else if prim == PRIM_FAN {
        vk::PrimitiveTopology::TRIANGLE_FAN.as_raw()
    } else {
        vk::PrimitiveTopology::TRIANGLE_LIST.as_raw()
    };
    if (*dd).bound_topology != topology {
        vkf!(vkCmdSetPrimitiveTopology)(cmd, vk::PrimitiveTopology::from_raw(topology));
        (*dd).bound_topology = topology;
    }
    if (*dd).bound_depth_test != vs.depth_test as i32 {
        vkf!(vkCmdSetDepthTestEnable)(cmd, vs.depth_test as vk::Bool32);
        (*dd).bound_depth_test = vs.depth_test as i32;
    }
    if (*dd).bound_depth_write != vs.depth_write as i32 {
        vkf!(vkCmdSetDepthWriteEnable)(cmd, vs.depth_write as vk::Bool32);
        (*dd).bound_depth_write = vs.depth_write as i32;
    }
    if (*dd).bound_depth_op != vs.depth_op {
        vkf!(vkCmdSetDepthCompareOp)(cmd, vk::CompareOp::from_raw(vs.depth_op));
        (*dd).bound_depth_op = vs.depth_op;
    }
    let bv = &mut (*dd).bound_view;
    if bv[0] != vs.view_x || bv[1] != vs.view_y || bv[2] != vs.view_w || bv[3] != vs.view_h {
        let vp = vk::Viewport { x: vs.view_x, y: vs.view_y, width: vs.view_w, height: vs.view_h, min_depth: 0.0, max_depth: 1.0 };
        vkf!(vkCmdSetViewport)(cmd, 0, 1, &vp);
        // OpenGL clips to the viewport; the scissor does that for lines and points outside it.
        let te = (*addr_of!(vkc)).target_extent;
        let (sx, sy, sw, sh) = pure::scissor([vs.view_x, vs.view_y, vs.view_w, vs.view_h], te.width, te.height);
        let sc = vk::Rect2D { offset: vk::Offset2D { x: sx, y: sy }, extent: vk::Extent2D { width: sw, height: sh } };
        vkf!(vkCmdSetScissor)(cmd, 0, 1, &sc);
        *bv = [vs.view_x, vs.view_y, vs.view_w, vs.view_h];
    }
    // Texturing: stage 0 when the mode has a texture source and a texture is bound, stage 1 for two.
    let pc = pure::push(vs, prim == PRIM_LINES, |stage| (tcache::bound(stage), tcache::clamps(stage)));
    vkf!(vkCmdPushConstants)(
        cmd,
        (*dd).layout,
        vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
        0,
        core::mem::size_of::<pure::Push>() as u32,
        &pc as *const _ as *const core::ffi::c_void,
    );
    vkf!(vkCmdBindVertexBuffers)(cmd, 0, 1, addr_of!((*f).vertices.buffer), &vat);
    if !idx.is_null() {
        vkf!(vkCmdBindIndexBuffer)(cmd, (*f).indices.buffer, iat, vk::IndexType::UINT16);
        vkf!(vkCmdDrawIndexed)(cmd, nidx as u32, 1, 0, 0, (bat / 16) as u32); // the block's place, for pixel_light's shaders; else 0
    } else {
        vkf!(vkCmdDraw)(cmd, nv as u32, 1, 0, 0);
    }
}

// ---- state ----

pub unsafe fn get_current_mode() -> *mut u32 {
    addr_of_mut!(gr_opengl_current_mode)
}

/// gr_opengl_set_mode: the same switches, each value it does not list keeping the previous state.
pub unsafe fn set_mode(mode: u32) {
    let cur = get_current_mode();
    if mode == *cur {
        return;
    }
    *cur = mode;
    let dd = d();
    let fog_enabled = (*addr_of!(gr_screen)).fog_enabled != 0;
    let mut vc = *addr_of!(gr_opengl_vertex_color);
    let mut va = *addr_of!(gr_opengl_vertex_alpha);
    // The stage action comes first in the C++ (before the state is written), and it reads no state: the same order here.
    let mut st = (*dd).vs;
    let act = pure::apply_mode(&mut st, mode, gl_blend_add_one_one != 0, fog_enabled, &mut vc, &mut va);
    (*dd).vs.texture_source = st.texture_source;
    match act {
        TexAction::Unbind => {
            tcache::tcache_set(-1, null_mut(), null_mut(), 0);
        }
        TexAction::Clamp(c) => tcache::set_clamp(0, c),
        TexAction::None => {}
    }
    (*dd).vs = st;
    *addr_of_mut!(gr_opengl_vertex_color) = vc;
    *addr_of_mut!(gr_opengl_vertex_alpha) = va;
}

pub unsafe fn page_in(bm: i32, stage: i32) {
    if bm > -1 {
        tcache::tcache_set(bm, addr_of_mut!(gr_opengl_texture_u_scale), addr_of_mut!(gr_opengl_texture_v_scale), stage);
    }
}

pub unsafe fn set_bitmap(mode: u32, bm: i32, stage: i32) {
    page_in(bm, stage);
    set_mode(mode);
}

/// gr_opengl_set_viewport: glOrtho over the clip rectangle and the viewport on it, mapped into the window.
pub unsafe fn set_viewport() {
    let gs = &*addr_of!(gr_screen);
    let x = gs.offset_x.wrapping_add(gs.clip_left);
    let y = gs.offset_y.wrapping_add(gs.clip_top);
    let (mut s, mut ox, mut oy) = (0.0f32, 0.0f32, 0.0f32);
    vk_game_to_window(&mut s, &mut ox, &mut oy);
    let th = (*addr_of!(vkc)).target_extent.height;
    pure::set_viewport(&mut (*d()).vs, x, y, gs.clip_width, gs.clip_height, gs.max_h, s, ox, oy, th);
}

pub unsafe fn set_fog(set_range: i32) {
    *get_current_mode() = 0xffff_ffff; // ->invalidate()
    let dd = d();
    let gs = &*addr_of!(gr_screen);
    if gs.fog_enabled == 0 {
        (*dd).vs.fog = false;
        return;
    }
    (*dd).vs.fog = true;
    if set_range != 0 {
        let z = gr_scale_by_far_clip(gs.fog_near);
        (*dd).vs.fog_start = pure::vertex_depth(z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax);
        let z = (gr_scale_by_far_clip(gs.fog_far) as f64 * 1.01f32 as f64) as f32;
        (*dd).vs.fog_end = pure::vertex_depth(z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax);
    }
    // gr_fog_color.r * (1.0f / 255.0f): the constant in double (-ffp-eval-method=double), rounded at the store.
    let k = 1.0f64 / 255.0;
    (*dd).vs.fog_color = [
        (gs.fog_color.r as f64 * k) as f32,
        (gs.fog_color.g as f64 * k) as f32,
        (gs.fog_color.b as f64 * k) as f32,
    ];
}

pub unsafe fn apply_tint(rgb: *mut u8) {
    gr_opengl_apply_tint_gl(rgb);
}

// ---- drawing ----

#[inline(always)]
fn vertex(x: f32, y: f32, z: f32, c: [u8; 4], uv: [f32; 4]) -> VkVertex {
    VkVertex { x, y, z, color: pure::pack_color(c), uv0: uv, uv1: [0.0; 4] }
}

/// gr_opengl_clear: a black rectangle over the clip rectangle, blending off.
pub unsafe fn clear() {
    set_mode(0);
    let dd = d();
    let pair = (*dd).vs.blend_pair;
    (*dd).vs.blend_pair = 0;
    let gs = &*addr_of!(gr_screen);
    let x0 = gs.clip_left.wrapping_add(gs.offset_x) as f32;
    let y0 = gs.clip_top.wrapping_add(gs.offset_y) as f32;
    let x1 = gs.clip_right.wrapping_add(gs.offset_x).wrapping_add(1) as f32;
    let y1 = gs.clip_bottom.wrapping_add(gs.offset_y).wrapping_add(1) as f32;
    let black = [0, 0, 0, 255];
    let uv = [0.0, 0.0, 0.0, 1.0];
    let q = [
        vertex(x0, y0, 0.0, black, uv),
        vertex(x1, y0, 0.0, black, uv),
        vertex(x1, y1, 0.0, black, uv),
        vertex(x0, y1, 0.0, black, uv),
    ];
    let ts = (*dd).vs.texture_source;
    (*dd).vs.texture_source = 0;
    draw(PRIM_FAN, q.as_ptr(), 4, null(), 0);
    (*dd).vs.texture_source = ts;
    (*dd).vs.blend_pair = pair;
}

/// gr_opengl_zbuffer_clear: glClear(GL_DEPTH_BUFFER_BIT), the whole buffer.
pub unsafe fn zbuffer_clear() {
    set_mode(4 << 20);
    let cmd = vk_cmd();
    if cmd == vk::CommandBuffer::null() {
        return;
    }
    let ca = vk::ClearAttachment {
        aspect_mask: vk::ImageAspectFlags::DEPTH,
        color_attachment: 0,
        clear_value: vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 } },
    };
    let r = vk::ClearRect {
        rect: vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: (*addr_of!(vkc)).target_extent },
        base_array_layer: 0,
        layer_count: 1,
    };
    vkf!(vkCmdClearAttachments)(cmd, 1, &ca, 1, &r);
}

#[allow(clippy::too_many_arguments)]
pub unsafe fn bitmap(bm: i32, x: i32, y: i32, wd: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32) {
    if wd < 1 || h < 1 {
        return;
    }
    set_bitmap(mode, bm, 0);
    let gs = &*addr_of!(gr_screen);
    let (r, g, b) = if *addr_of!(gr_opengl_vertex_color) {
        (255, 255, 255)
    } else {
        (gs.current_color.r, gs.current_color.g, gs.current_color.b)
    };
    let a = if *addr_of!(gr_opengl_vertex_alpha) { 255 } else { gs.current_color.a };
    let (mut bw, mut bh) = (0i32, 0i32);
    bm_get_dimensions(bm, &mut bw, &mut bh);
    let [u0, v0, u1, v1] =
        pure::bitmap_uv(sx, sy, sw, sh, bw, bh, *addr_of!(gr_opengl_texture_u_scale), *addr_of!(gr_opengl_texture_v_scale));
    let gs = &*addr_of!(gr_screen);
    let x0 = gs.offset_x.wrapping_add(x) as f32;
    let y0 = y.wrapping_add(gs.offset_y) as f32;
    let x1 = gs.offset_x.wrapping_add(x).wrapping_add(wd) as f32;
    let y1 = y.wrapping_add(gs.offset_y).wrapping_add(h) as f32;
    let mut c = [[r, g, b, a]; 4];
    for ci in c.iter_mut() {
        if (*addr_of!(gr_screen)).tint_enabled != 0 {
            apply_tint(ci.as_mut_ptr());
        }
    }
    let tc = [[u0, v0, 0.0, 1.0], [u1, v0, 0.0, 1.0], [u1, v1, 0.0, 1.0], [u0, v1, 0.0, 1.0]];
    let q = [
        vertex(x0, y0, -1.0, c[0], tc[0]),
        vertex(x1, y0, -1.0, c[1], tc[1]),
        vertex(x1, y1, -1.0, c[2], tc[2]),
        vertex(x0, y1, -1.0, c[3], tc[3]),
    ];
    set_bitmap(mode, bm, 0);
    draw(PRIM_FAN, q.as_ptr(), 4, null(), 0);
}

unsafe fn line(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) {
    let gs = &*addr_of!(gr_screen);
    let mut c = [gs.current_color.r, gs.current_color.g, gs.current_color.b, gs.current_color.a];
    if gs.tint_enabled != 0 {
        apply_tint(c.as_mut_ptr());
    }
    let uv = [0.0, 0.0, 0.0, 1.0];
    let l = [vertex(x1, y1, z1, c, uv), vertex(x2, y2, z2, c, uv)];
    draw(PRIM_LINES, l.as_ptr(), 2, null(), 0);
}

pub unsafe fn line_2d(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32) {
    set_bitmap(mode, -1, 0);
    // glVertex2i: integer pixels, z 0. (float)(int)(offset + x): the sum in double, truncated.
    let gs = &*addr_of!(gr_screen);
    let t = |o: i32, v: f32| crate::glue::cvtt(o as f64 + v as f64) as f32;
    line(t(gs.offset_x, x1), t(gs.offset_y, y1), 0.0, t(gs.offset_x, x2), t(gs.offset_y, y2), 0.0);
}

#[inline(always)]
unsafe fn depth_of(v: *const GrVertex) -> f32 {
    pure::vertex_depth((*v).p.z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax)
}

pub unsafe fn line_3d(v1: *mut GrVertex, v2: *mut GrVertex, mode: u32) {
    set_bitmap(mode, -1, 0);
    line((*v1).sx, (*v1).sy, depth_of(v1), (*v2).sx, (*v2).sy, depth_of(v2));
}

/// gr_opengl_tmapper: one polygon of up to 30 projected vertices, a triangle fan.
pub unsafe fn tmapper(nv: i32, verts: *mut *mut GrVertex, mode: u32) {
    let mut out = [VkVertex::default(); 30];
    let nv = if nv > 30 { 30 } else { nv };
    let tex = (*addr_of!(gr_screen)).current_bitmap;
    set_bitmap(mode, tex, 0);
    for i in 0..nv.max(0) as usize {
        let v = *verts.add(i);
        let gs = &*addr_of!(gr_screen);
        let col = [gs.current_color.r, gs.current_color.g, gs.current_color.b, gs.current_color.a];
        let mut c = pure::tmapper_color(
            (*v).has,
            (*v).rgba,
            col,
            *addr_of!(gr_opengl_vertex_color),
            *addr_of!(gr_opengl_vertex_alpha),
            &*addr_of!(gr_color_gamma_lut),
        );
        if gs.tint_enabled != 0 {
            apply_tint(c.as_mut_ptr());
        }
        let t = pure::tmapper_uv(
            (*v).has,
            (*v).sw,
            (*v).u,
            (*v).v,
            *addr_of!(gr_opengl_texture_u_scale),
            *addr_of!(gr_opengl_texture_v_scale),
        );
        out[i] = vertex((*v).sx, (*v).sy, depth_of(v), c, t);
    }
    let tex = (*addr_of!(gr_screen)).current_bitmap;
    set_bitmap(mode, tex, 0);
    draw(PRIM_FAN, out.as_ptr(), nv, null(), 0);
    if crate::glow::taking() {
        crate::glow::polygon(&out[..nv.max(0) as usize]); // [Display] Glow
    }
}

/// gr_opengl_read_backbuffer: the rectangle as R, G, B, A bytes, top row first, alpha 255.
pub unsafe fn read_backbuffer(x: i32, y: i32, wd: i32, h: i32, buf: *mut u8) -> i32 {
    if wd <= 0 || h <= 0 {
        return BM_FORMAT_8888;
    }
    let (mut s, mut ox, mut oy) = (0.0f32, 0.0f32, 0.0f32);
    vk_game_to_window(&mut s, &mut ox, &mut oy);
    let (x0, y0, x1, y1) = pure::read_rect(x, y, wd, h, s, ox, oy);
    let (fw, fh) = (x1 - x0, y1 - y0);
    let n = wd as usize * h as usize * 4;
    if fw <= 0 || fh <= 0 {
        core::ptr::write_bytes(buf, 0, n);
        return BM_FORMAT_8888;
    }
    // new ubyte[fw * fh * 4], as the C++: the game's operator new[] (the current memory pool), so the pools see the same blocks
    let sz = fw as usize * fh as usize * 4;
    let src = operator_new_array(sz as u64) as *mut u8;
    vk_read_window(x0, y0, fw, fh, src); // B, G, R, A
    pure::box_filter(core::slice::from_raw_parts(src, sz), fw, fh, wd, h, core::slice::from_raw_parts_mut(buf, n));
    operator_delete_array(src as *mut core::ffi::c_void);
    BM_FORMAT_8888
}
