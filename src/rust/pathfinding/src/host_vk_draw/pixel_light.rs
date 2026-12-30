//! `[Display] PixelLight` (round 21, src/rust/notes/r21-light.md): the game's own lights worked out per pixel, on characters, items and
//! level faces. scene_mesh and scene_level give their vertices with place and normal (`Vertex`) and the lights of the object (`light_pure::Block`)
//! instead of a colour per vertex; shaders/pixel_light.vert and .frag do what lights.rs and levelrender.rs do per vertex. Off (the default), nothing
//! here is made or called, but for the test of `on`.
//!
//! A draw's block lies in the frame's vertex ring, right behind its vertices; the shaders see the ring as set 1 and find the block by the
//! draw's firstInstance. So there is no buffer more to fill or to run out of, and the push constants and set 0 are those of every other draw.
use super::draw::{self, PRIM_TRIANGLES};
use super::ffi::{modern_ini_int, V3};
pub use super::light_pure::{blend, weights, Block, Kind, Light};
use super::pure::BLEND_PAIRS;
use super::shared::*;
use ash::vk;
use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut, null};

/// One vertex as shaders/pixel_light.vert takes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: u32,
    /// u / z, v / z, 1 / z.
    pub uv0: [f32; 3],
    /// In the object's space; for a draw with two textures the second one's u / z, v / z, 1 / z.
    pub place: V3,
    pub normal: V3,
}
const ZERO: V3 = V3 { x: 0.0, y: 0.0, z: 0.0 };
impl Vertex {
    pub const NONE: Vertex = Vertex { x: 0.0, y: 0.0, z: 0.0, color: 0, uv0: [0.0; 3], place: ZERO, normal: ZERO };
}

struct Pixel {
    on: bool,
    at_vertex: bool,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    sets: [vk::DescriptorSet; VK_FRAMES],
    layout: vk::PipelineLayout,
    pipelines: [[vk::Pipeline; 2]; BLEND_PAIRS],
}
const NOTHING: Pixel = Pixel {
    on: false,
    at_vertex: false,
    set_layout: vk::DescriptorSetLayout::null(),
    pool: vk::DescriptorPool::null(),
    sets: [vk::DescriptorSet::null(); VK_FRAMES],
    layout: vk::PipelineLayout::null(),
    pipelines: [[vk::Pipeline::null(); 2]; BLEND_PAIRS],
};
static mut P: Pixel = NOTHING;
static mut BLOCK: Block = Block::new();
static mut WANTED: Option<bool> = None;
/// What the frames' vertex rings were made for.
static mut RINGS: vk::BufferUsageFlags = vk::BufferUsageFlags::empty();

/// Everything is made, and the player does not compare with the original look.
#[inline(always)]
pub fn on() -> bool {
    unsafe { (*addr_of!(P)).on && !crate::look::original() }
}

/// The ini's choice, or what the settings pages changed it to.
pub unsafe fn wanted() -> bool {
    if let Some(on) = WANTED {
        return on;
    }
    let on = modern_ini_int(c"Display".as_ptr(), c"PixelLight".as_ptr(), 0) == 1;
    WANTED = Some(on);
    on
}
/// While the game runs; under Vulkan `live_look` has to follow.
pub unsafe fn set_live(on: bool) {
    WANTED = Some(on);
}

/// The GPU is idle and no frame is begun: from here on as if the game had been started with the setting. False: something could not be made.
pub unsafe fn live_look() -> bool {
    if !wanted() {
        close();
    }
    let usage = usage();
    if RINGS != usage {
        let mut new: [VkBuffer; VK_FRAMES] = core::mem::zeroed();
        let size = (*addr_of!(vk_frames))[0].vertices.size;
        if !new.iter_mut().fold(true, |ok, b| ok && vk_create_buffer(size, usage, true, b)) {
            new.iter_mut().for_each(|b| vk_destroy_buffer(b));
            return false;
        }
        for (f, b) in (*addr_of_mut!(vk_frames)).iter_mut().zip(new) {
            vk_destroy_buffer(&mut f.vertices);
            f.vertices = b;
        }
        RINGS = usage;
    }
    if wanted() && !(*addr_of!(P)).on {
        init();
        create_pipelines();
    }
    (*addr_of!(P)).on == wanted()
}

/// Asked when the frames' rings are made: with the setting they are a storage buffer too.
pub unsafe fn ring_usage() -> vk::BufferUsageFlags {
    RINGS = usage();
    RINGS
}
unsafe fn usage() -> vk::BufferUsageFlags {
    if wanted() {
        vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::STORAGE_BUFFER
    } else {
        vk::BufferUsageFlags::VERTEX_BUFFER
    }
}

/// After the frames' rings and draw's set layout, before the pipelines.
pub unsafe fn init() {
    if !wanted() {
        return;
    }
    let p = &mut *addr_of_mut!(P);
    p.on = make(p);
    // [Debug] PixelLight=1: the same light, but at the vertices as the original, to compare the pictures.
    p.at_vertex = modern_ini_int(c"Debug".as_ptr(), c"PixelLight".as_ptr(), 0) == 1;
    if p.on {
        vk_log(c"light per pixel: on%s".as_ptr(), if p.at_vertex { c" (check mode: at the vertices)".as_ptr() } else { c"".as_ptr() });
    } else {
        failed();
    }
}
unsafe fn failed() {
    vk_log(c"light per pixel could not be set up; the original's light per vertex is used".as_ptr());
    close();
}

unsafe fn make(p: &mut Pixel) -> bool {
    let dev = (*addr_of!(vkc)).device;
    let b = vk::DescriptorSetLayoutBinding {
        binding: 0,
        descriptor_type: vk::DescriptorType::STORAGE_BUFFER,
        descriptor_count: 1,
        stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
        ..Default::default()
    };
    let li = vk::DescriptorSetLayoutCreateInfo { binding_count: 1, p_bindings: &b, ..Default::default() };
    if vkf!(vkCreateDescriptorSetLayout)(dev, &li, null(), &mut p.set_layout) != vk::Result::SUCCESS {
        return false;
    }
    let size = vk::DescriptorPoolSize { ty: vk::DescriptorType::STORAGE_BUFFER, descriptor_count: VK_FRAMES as u32 };
    let pi = vk::DescriptorPoolCreateInfo { max_sets: VK_FRAMES as u32, pool_size_count: 1, p_pool_sizes: &size, ..Default::default() };
    if vkf!(vkCreateDescriptorPool)(dev, &pi, null(), &mut p.pool) != vk::Result::SUCCESS {
        return false;
    }
    let layouts = [p.set_layout; VK_FRAMES];
    let ai = vk::DescriptorSetAllocateInfo {
        descriptor_pool: p.pool,
        descriptor_set_count: VK_FRAMES as u32,
        p_set_layouts: layouts.as_ptr(),
        ..Default::default()
    };
    if vkf!(vkAllocateDescriptorSets)(dev, &ai, p.sets.as_mut_ptr()) != vk::Result::SUCCESS {
        return false;
    }
    for (i, set) in p.sets.iter().enumerate() {
        let info = vk::DescriptorBufferInfo { buffer: (*addr_of!(vk_frames))[i].vertices.buffer, offset: 0, range: vk::WHOLE_SIZE };
        let w = vk::WriteDescriptorSet {
            dst_set: *set,
            descriptor_count: 1,
            descriptor_type: vk::DescriptorType::STORAGE_BUFFER,
            p_buffer_info: &info,
            ..Default::default()
        };
        vkf!(vkUpdateDescriptorSets)(dev, 1, &w, 0, null());
    }
    // Set 0 and the push constants as in draw's layout: what draw has bound stays valid when the pipeline changes.
    let sets = [*addr_of!(draw::vk_texture_layout), p.set_layout];
    let pr = vk::PushConstantRange {
        stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
        offset: 0,
        size: size_of::<super::pure::Push>() as u32,
    };
    let pli = vk::PipelineLayoutCreateInfo {
        set_layout_count: 2,
        p_set_layouts: sets.as_ptr(),
        push_constant_range_count: 1,
        p_push_constant_ranges: &pr,
        ..Default::default()
    };
    vkf!(vkCreatePipelineLayout)(dev, &pli, null(), &mut p.layout) == vk::Result::SUCCESS
}

/// With draw's own pipelines (the start, another number of samples). A failure turns the light per pixel off, nothing else.
pub unsafe fn create_pipelines() -> bool {
    use crate::host_ffi::shaders::{pixel_light_frag::vk_spv_pixel_light_frag, pixel_light_vert::vk_spv_pixel_light_vert};
    if !(*addr_of!(P)).on {
        return true;
    }
    let at = |location: u32, format: vk::Format, offset: usize| vk::VertexInputAttributeDescription { location, binding: 0, format, offset: offset as u32 };
    let xyz = vk::Format::R32G32B32_SFLOAT;
    let attrs = [
        at(0, xyz, 0),
        at(1, vk::Format::R8G8B8A8_UNORM, offset_of!(Vertex, color)),
        at(2, xyz, offset_of!(Vertex, uv0)),
        at(3, xyz, offset_of!(Vertex, place)),
        at(4, xyz, offset_of!(Vertex, normal)),
    ];
    let p = &mut *addr_of_mut!(P);
    if !draw::make_pipelines(&vk_spv_pixel_light_vert, &vk_spv_pixel_light_frag, size_of::<Vertex>() as u32, &attrs, p.layout, 1, &mut p.pipelines) {
        failed();
    }
    true
}
pub unsafe fn destroy_pipelines() {
    draw::free_pipelines(&mut (*addr_of_mut!(P)).pipelines);
}
pub unsafe fn close() {
    let dev = (*addr_of!(vkc)).device;
    let p = &mut *addr_of_mut!(P);
    destroy_pipelines();
    if p.layout != vk::PipelineLayout::null() {
        vkf!(vkDestroyPipelineLayout)(dev, p.layout, null());
    }
    if p.pool != vk::DescriptorPool::null() {
        vkf!(vkDestroyDescriptorPool)(dev, p.pool, null());
    }
    if p.set_layout != vk::DescriptorSetLayout::null() {
        vkf!(vkDestroyDescriptorSetLayout)(dev, p.set_layout, null());
    }
    *p = NOTHING;
}

/// The pipeline and the frame's lights, for the draws until draw binds another pipeline.
pub unsafe fn bind(cmd: vk::CommandBuffer, blend_pair: usize) {
    let p = &*addr_of!(P);
    vkf!(vkCmdBindPipeline)(cmd, vk::PipelineBindPoint::GRAPHICS, p.pipelines[blend_pair][0]);
    vkf!(vkCmdBindDescriptorSets)(cmd, vk::PipelineBindPoint::GRAPHICS, p.layout, 1, 1, &p.sets[vk_frame_index as usize], 0, null());
}

/// The block of the object being drawn, emptied.
pub unsafe fn start(kind: Kind, ambient: [f32; 3]) -> &'static mut Block {
    let b = &mut *addr_of_mut!(BLOCK);
    b.start(kind, ambient, (*addr_of!(P)).at_vertex);
    b
}

/// Whether a light of the block may reach the triangle.
pub unsafe fn reaches(a: V3, b: V3, c: V3) -> bool {
    (*addr_of!(BLOCK)).reaches(a, b, c)
}

/// Triangles, in the state and with the textures draw has.
pub unsafe fn triangles(v: *const Vertex, nv: i32, idx: *const u16, nidx: i32, kind: Kind) {
    let b = &mut *addr_of_mut!(BLOCK);
    b.kind(kind);
    draw::draw_with(PRIM_TRIANGLES, v as *const u8, size_of::<Vertex>() as u64, nv, idx, nidx, b.words());
}
