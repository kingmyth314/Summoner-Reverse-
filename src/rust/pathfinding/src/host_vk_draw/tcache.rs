//! modern/vk_tcache.cpp in Rust: the texture cache (bitmaps to Vulkan images, as gr_opengl_create_texture converts them),
//! its device memory blocks and the descriptor slots. Everything outlives a level, so nothing comes from the game's
//! operator new: the arrays are on the C heap (malloc, or Vec through the crate's allocator, host_ffi/c_alloc.rs).
use super::ffi::*;
use super::pure::{self, Range};
use super::shared::*;
use alloc::vec::Vec;
use ash::vk;
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

const TEX_MAX_SIZE: i32 = 2048;
const BLOCK_SIZE: u64 = 32 << 20;
const MAX_BLOCKS: usize = 64;
const STAGING_SIZE: u64 = 32 << 20;

extern "C" {
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn abort() -> !;
}

struct Block {
    memory: vk::DeviceMemory,
    ty: u32,
    free_list: Vec<Range>, // sorted by offset; len >= count, the first `count` used
    count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Alloc {
    block: i32,
    offset: u64,
    size: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Texture {
    image: vk::Image,
    view: vk::ImageView,
    mem: Alloc,
    slot: i32,
    w: i32,
    h: i32,
    levels: i32,
}
#[allow(dead_code)]
const NO_TEXTURE: Texture = Texture {
    image: vk::Image::null(),
    view: vk::ImageView::null(),
    mem: Alloc { block: -1, offset: 0, size: 0 },
    slot: -1,
    w: 0,
    h: 0,
    levels: 0,
};
/// memset(t, 0) without the -1s: what vk_make_image starts from (the C++ zeroes the entries at init, then sets slot / block).
#[repr(C)]
#[derive(Clone, Copy)]
struct Entry {
    bitmap: i32,
    used: i32,
    dirty: bool,
    created: bool,
    u_scale: f32,
    v_scale: f32,
    clamp: bool,
    tex: Texture,
}

// vk_entry's layout (vk_tcache.cpp): the array is allocated as the C++ allocates it, through the game's operator new[], so the
// memory pools see the same blocks under both hosts (the C++ reference's dead bytes in a pool are the Rust's too).
const _: () = assert!(core::mem::size_of::<Alloc>() == 24 && core::mem::size_of::<Texture>() == 56);
const _: () = assert!(core::mem::size_of::<Entry>() == 80 && core::mem::offset_of!(Entry, tex) == 24);

/// vk_entries: MAX_BITMAPS entries from operator new[], or none (NULL) before vk_gr_opengl_texture_init and after close.
struct Entries(*mut Entry);
impl Entries {
    fn is_empty(&self) -> bool {
        self.0.is_null()
    }
    fn iter_mut(&mut self) -> core::slice::IterMut<'_, Entry> {
        if self.0.is_null() {
            [].iter_mut()
        } else {
            unsafe { core::slice::from_raw_parts_mut(self.0, MAX_BITMAPS).iter_mut() }
        }
    }
}
impl core::ops::Index<usize> for Entries {
    type Output = Entry;
    fn index(&self, i: usize) -> &Entry {
        unsafe { &*self.0.add(i) }
    }
}
impl core::ops::IndexMut<usize> for Entries {
    fn index_mut(&mut self, i: usize) -> &mut Entry {
        unsafe { &mut *self.0.add(i) }
    }
}

struct Cache {
    blocks: Vec<Block>,
    entries: Entries, // NULL until vk_gr_opengl_texture_init (vk_entries)
    bound_bitmap: [i32; 2],
    gl_binding: [i32; 2],
    garbage: [Vec<Texture>; VK_FRAMES],
    free_slots: [i32; VK_MAX_TEXTURES as usize],
    free_slot_count: usize,
    staging: [VkBuffer; VK_FRAMES],
    staging_used: [u64; VK_FRAMES],
    convert_buffer: *mut u8,
}
static mut C: Cache = Cache {
    blocks: Vec::new(),
    entries: Entries(core::ptr::null_mut()),
    bound_bitmap: [-1, -1],
    gl_binding: [-1, -1],
    garbage: [Vec::new(), Vec::new()],
    free_slots: [0; VK_MAX_TEXTURES as usize],
    free_slot_count: 0,
    staging: [VkBuffer::zero(), VkBuffer::zero()],
    staging_used: [0; VK_FRAMES],
    convert_buffer: core::ptr::null_mut(),
};
#[inline(always)]
fn c() -> *mut Cache {
    unsafe { addr_of_mut!(C) }
}
#[inline(always)]
unsafe fn dev() -> vk::Device {
    (*addr_of!(vkc)).device
}
#[inline(always)]
unsafe fn grow(n: usize) -> *mut u8 {
    let p = malloc(n) as *mut u8;
    if p.is_null() {
        abort();
    }
    p
}

// ---- device memory for images ----

unsafe fn block_free_insert(b: &mut Block, offset: u64, size: u64) {
    if b.free_list.len() < b.count + 1 {
        b.free_list.resize(b.count + 1, Range::default());
    }
    pure::free_insert(&mut b.free_list, &mut b.count, offset, size);
}

unsafe fn mem_alloc(req: &vk::MemoryRequirements, out: &mut Alloc) -> bool {
    let cc = c();
    let ty = vk_memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL);
    if ty == u32::MAX {
        return false;
    }
    for pass in 0..2 {
        for bi in 0..(*cc).blocks.len() {
            let b = &mut (*cc).blocks[bi];
            if b.ty != ty {
                continue;
            }
            if b.free_list.len() < b.count + 2 {
                b.free_list.resize(b.count + 2, Range::default());
            }
            if let Some(start) = pure::block_take(&mut b.free_list, &mut b.count, req.size, req.alignment) {
                out.block = bi as i32;
                out.offset = start;
                out.size = req.size;
                return true;
            }
        }
        if pass == 1 || (*cc).blocks.len() == MAX_BLOCKS {
            break;
        }
        // A new block (or a dedicated one for an image larger than a block).
        let size = if req.size > BLOCK_SIZE { req.size } else { BLOCK_SIZE };
        let ai = vk::MemoryAllocateInfo { allocation_size: size, memory_type_index: ty, ..Default::default() };
        let mut memory = vk::DeviceMemory::null();
        if vkf!(vkAllocateMemory)(dev(), &ai, null(), &mut memory) != vk::Result::SUCCESS {
            return false;
        }
        let mut b = Block { memory, ty, free_list: Vec::new(), count: 0 };
        block_free_insert(&mut b, 0, size);
        (*cc).blocks.push(b);
    }
    false
}

unsafe fn mem_free(a: &Alloc) {
    if a.block >= 0 && a.size != 0 {
        block_free_insert(&mut (*c()).blocks[a.block as usize], a.offset, a.size);
    }
}

// ---- texture slots ----

/// memset(t, 0, sizeof *t); t->slot = -1; t->mem.block = -1 (the padding zeroed too, as the C++'s memset leaves it).
unsafe fn clear_texture(t: &mut Texture) {
    core::ptr::write_bytes(t as *mut Texture, 0, 1);
    t.slot = -1;
    t.mem.block = -1;
}

unsafe fn destroy_texture_now(t: &mut Texture) {
    let cc = c();
    if t.view != vk::ImageView::null() {
        vkf!(vkDestroyImageView)(dev(), t.view, null());
    }
    if t.image != vk::Image::null() {
        vkf!(vkDestroyImage)(dev(), t.image, null());
    }
    mem_free(&t.mem);
    if t.slot >= 0 {
        (*cc).free_slots[(*cc).free_slot_count] = t.slot;
        (*cc).free_slot_count += 1;
    }
    clear_texture(t);
}

/// The texture may still be read by the frames in flight: freed when its frame slot comes round again.
unsafe fn retire_texture(t: &mut Texture) {
    if t.image == vk::Image::null() {
        clear_texture(t);
        return;
    }
    let fi = vk_frame_index as usize;
    let g = if vk_recording { fi } else { (fi + VK_FRAMES - 1) % VK_FRAMES };
    (*c()).garbage[g].push(*t);
    clear_texture(t);
}

pub unsafe fn frame_done(frame: i32) {
    let cc = c();
    for f in 0..VK_FRAMES {
        if frame >= 0 && f as i32 != frame {
            continue;
        }
        let mut list = core::mem::take(&mut (*cc).garbage[f]);
        for t in list.iter_mut() {
            destroy_texture_now(t);
        }
        list.clear();
        (*cc).garbage[f] = list; // keeps its capacity, as the C++'s array
        (*cc).staging_used[f] = 0;
    }
}

pub unsafe fn init() -> bool {
    let cc = c();
    for i in 0..VK_MAX_TEXTURES as usize {
        (*cc).free_slots[i] = (VK_MAX_TEXTURES as usize - 1 - i) as i32;
    }
    (*cc).free_slot_count = VK_MAX_TEXTURES as usize;
    for f in 0..VK_FRAMES {
        if !vk_create_buffer(STAGING_SIZE, vk::BufferUsageFlags::TRANSFER_SRC, true, &mut (*cc).staging[f]) {
            return false;
        }
    }
    true
}

pub unsafe fn close_all() {
    let cc = c();
    frame_done(-1);
    if !(*cc).entries.is_empty() {
        for i in 0..MAX_BITMAPS {
            destroy_texture_now(&mut (*cc).entries[i].tex);
        }
        operator_delete_array((*cc).entries.0 as *mut c_void); // delete[] vk_entries
        (*cc).entries = Entries(null_mut());
    }
    for f in 0..VK_FRAMES {
        vk_destroy_buffer(&mut (*cc).staging[f]);
        (*cc).garbage[f] = Vec::new();
    }
    for b in (*cc).blocks.iter() {
        vkf!(vkFreeMemory)(dev(), b.memory, null());
    }
    (*cc).blocks = Vec::new();
    if !(*cc).convert_buffer.is_null() {
        free((*cc).convert_buffer as *mut c_void);
    }
    (*cc).convert_buffer = null_mut();
}

pub unsafe fn bound(stage: i32) -> i32 {
    let cc = c();
    let e = (*cc).gl_binding[stage as usize];
    if e >= 0 && !(*cc).entries.is_empty() && (*cc).entries[e as usize].tex.image != vk::Image::null() {
        (*cc).entries[e as usize].tex.slot
    } else {
        -1
    }
}

pub unsafe fn clamps(stage: i32) -> bool {
    let cc = c();
    let e = (*cc).gl_binding[stage as usize];
    if e >= 0 && !(*cc).entries.is_empty() {
        (*cc).entries[e as usize].clamp
    } else {
        false
    }
}

pub unsafe fn set_clamp(stage: i32, clamp: bool) {
    let cc = c();
    let e = (*cc).gl_binding[stage as usize];
    if e >= 0 && !(*cc).entries.is_empty() {
        (*cc).entries[e as usize].clamp = clamp;
    }
}

// ---- uploads ----

unsafe fn write_slot(slot: i32, view: vk::ImageView) {
    let di = vk::DescriptorImageInfo {
        sampler: vk::Sampler::null(),
        image_view: view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    };
    let wr = vk::WriteDescriptorSet {
        dst_set: *addr_of!(super::draw::vk_texture_set),
        dst_binding: 0,
        dst_array_element: slot as u32,
        descriptor_count: 1,
        descriptor_type: vk::DescriptorType::SAMPLED_IMAGE,
        p_image_info: &di,
        ..Default::default()
    };
    vkf!(vkUpdateDescriptorSets)(dev(), 1, &wr, 0, null());
}

unsafe fn make_image(t: &mut Texture, wd: i32, h: i32, levels: i32) -> bool {
    let cc = c();
    let ii = vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format: vk::Format::R8G8B8A8_UNORM,
        extent: vk::Extent3D { width: wd as u32, height: h as u32, depth: 1 },
        mip_levels: levels as u32,
        array_layers: 1,
        samples: vk::SampleCountFlags::TYPE_1,
        tiling: vk::ImageTiling::OPTIMAL,
        usage: vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST,
        ..Default::default()
    };
    if vkf!(vkCreateImage)(dev(), &ii, null(), &mut t.image) != vk::Result::SUCCESS {
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetImageMemoryRequirements)(dev(), t.image, &mut req);
    if !mem_alloc(&req, &mut t.mem) || (*cc).free_slot_count == 0 {
        vkf!(vkDestroyImage)(dev(), t.image, null());
        t.image = vk::Image::null();
        return false;
    }
    vkf!(vkBindImageMemory)(dev(), t.image, (*cc).blocks[t.mem.block as usize].memory, t.mem.offset);
    let vi = vk::ImageViewCreateInfo {
        image: t.image,
        view_type: vk::ImageViewType::TYPE_2D,
        format: vk::Format::R8G8B8A8_UNORM,
        subresource_range: vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: levels as u32,
            base_array_layer: 0,
            layer_count: 1,
        },
        ..Default::default()
    };
    vkf!(vkCreateImageView)(dev(), &vi, null(), &mut t.view);
    (*cc).free_slot_count -= 1;
    t.slot = (*cc).free_slots[(*cc).free_slot_count];
    t.w = wd;
    t.h = h;
    t.levels = levels;
    write_slot(t.slot, t.view);
    true
}

/// The levels of one texture (RGBA8, level after level) in data, copied through staging into the image.
unsafe fn upload_levels(t: &Texture, data: *const u8, size: u64, fresh: bool) {
    let cc = c();
    let mut cmd = vk_begin_transfer();
    let mut own = VkBuffer::zero();
    let stage: *mut VkBuffer;
    let mut at = 0u64;
    let in_frame = vk_recording;
    if in_frame {
        let f = vk_frame_index as usize;
        let mut start = ((*cc).staging_used[f] + 15) & !15u64;
        if start + size > STAGING_SIZE {
            vk_wait_idle(); // the frame's staging is free again
            cmd = vk_begin_transfer();
            start = 0;
        }
        if start + size > STAGING_SIZE {
            vk_create_buffer(size, vk::BufferUsageFlags::TRANSFER_SRC, true, &mut own);
            stage = &mut own;
        } else {
            stage = &mut (*cc).staging[f];
            at = start;
            (*cc).staging_used[f] = start + size;
        }
    } else {
        vk_create_buffer(size, vk::BufferUsageFlags::TRANSFER_SRC, true, &mut own);
        stage = &mut own;
    }
    if (*stage).buffer == vk::Buffer::null() {
        vk_end_transfer();
        return;
    }
    core::ptr::copy_nonoverlapping(data, ((*stage).mapped as *mut u8).add(at as usize), size as usize);
    (*addr_of_mut!(vk_stats)).upload_bytes += size;

    let range = vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: t.levels as u32,
        base_array_layer: 0,
        layer_count: 1,
    };
    // A re-upload (a dirty bitmap) waits for the draws before it that sample the image.
    let mut b = vk::ImageMemoryBarrier2 {
        src_stage_mask: if fresh { vk::PipelineStageFlags2::NONE } else { vk::PipelineStageFlags2::FRAGMENT_SHADER },
        src_access_mask: vk::AccessFlags2::NONE,
        dst_stage_mask: vk::PipelineStageFlags2::COPY,
        dst_access_mask: vk::AccessFlags2::TRANSFER_WRITE,
        old_layout: if fresh { vk::ImageLayout::UNDEFINED } else { vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL },
        new_layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
        dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
        image: t.image,
        subresource_range: range,
        ..Default::default()
    };
    let di = vk::DependencyInfo { image_memory_barrier_count: 1, p_image_memory_barriers: &b, ..Default::default() };
    vkf!(vkCmdPipelineBarrier2)(cmd, &di);

    let mut regions = [vk::BufferImageCopy::default(); 16];
    let mut off = at;
    let (mut wd, mut h) = (t.w, t.h);
    let n = if t.levels < 16 { t.levels } else { 16 };
    for l in 0..n.max(0) as usize {
        regions[l] = vk::BufferImageCopy {
            buffer_offset: off,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: l as u32,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: vk::Extent3D { width: wd as u32, height: h as u32, depth: 1 },
        };
        off += wd as u64 * h as u64 * 4;
        wd = if wd > 1 { wd / 2 } else { 1 };
        h = if h > 1 { h / 2 } else { 1 };
    }
    vkf!(vkCmdCopyBufferToImage)(cmd, (*stage).buffer, t.image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, n as u32, regions.as_ptr());

    b.src_stage_mask = vk::PipelineStageFlags2::COPY;
    b.src_access_mask = vk::AccessFlags2::TRANSFER_WRITE;
    b.dst_stage_mask = vk::PipelineStageFlags2::FRAGMENT_SHADER;
    b.dst_access_mask = vk::AccessFlags2::SHADER_SAMPLED_READ;
    b.old_layout = vk::ImageLayout::TRANSFER_DST_OPTIMAL;
    b.new_layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
    let di = vk::DependencyInfo { image_memory_barrier_count: 1, p_image_memory_barriers: &b, ..Default::default() };
    vkf!(vkCmdPipelineBarrier2)(cmd, &di);
    vk_end_transfer();
    if own.buffer != vk::Buffer::null() {
        if in_frame {
            vk_wait_idle(); // a one-off staging buffer larger than the ring: free it once the copy is done
        }
        vk_destroy_buffer(&mut own);
    }
}

/// RGB888 to RGBA8 with alpha 255.
unsafe fn rgb_to_rgba(src: *const u8, dst: *mut u8, pixels: i32) {
    let mut i = pixels - 1;
    while i >= 0 {
        let (s, d) = (i as usize * 3, i as usize * 4);
        *dst.add(d) = *src.add(s);
        *dst.add(d + 1) = *src.add(s + 1);
        *dst.add(d + 2) = *src.add(s + 2);
        *dst.add(d + 3) = 255;
        i -= 1;
    }
}

unsafe fn create_texture(bm: i32, e: usize, update: bool) {
    let t0 = vk_now_ms();
    create_texture_timed(bm, e, update);
    let st = addr_of_mut!(vk_stats);
    (*st).textures += 1;
    (*st).texture_ms += vk_now_ms() - t0;
}

unsafe fn create_texture_timed(bm: i32, ei: usize, update: bool) {
    let cc = c();
    let old_pool = get_current_mempool();
    set_current_mempool(null_mut());
    if !update {
        delete_texture(ei);
    }
    let (mut wd, mut h, mut num_pixels, mut levels) = (0i32, 0i32, 0i32, 0i32);
    bm_get_mipmap_info(bm, &mut wd, &mut h, &mut num_pixels, &mut levels);
    let mut data: *mut u8 = null_mut();
    let mut palette: *mut u8 = null_mut();
    let format = bm_lock(bm, &mut data, &mut palette);
    let bpp = bm_bytes_per_pixel(format);
    if format == 0 {
        set_current_mempool(old_pool);
        return;
    }
    let gs = &*addr_of!(gr_screen);
    let mut tex_w = pure::tex_size(wd, gl_min_texture_w, gs.max_bitmap_w);
    let mut tex_h = pure::tex_size(h, gl_min_texture_h, gs.max_bitmap_h);
    if tex_w < 1 || tex_h < 1 {
        bm_unlock(bm);
        return; // the C++ leaves the pool unrestored here too
    }
    {
        let e = &mut (*cc).entries[ei];
        e.u_scale = (wd as f32 as f64 / tex_w as f32 as f64) as f32;
        e.v_scale = (h as f32 as f64 / tex_h as f32 as f64) as f32;
    }
    let (w0, h0) = (tex_w, tex_h);
    let (_gl_levels, mut img_levels) = pure::tex_levels(wd, h, tex_w, tex_h, levels);
    let copies = crate::mipmaps::wanted(ei, format, levels, (wd, h), (tex_w, tex_h)); // [Display] Mipmaps (round 22)
    let total = pure::levels_bytes(tex_w, tex_h, img_levels);
    if (*cc).convert_buffer.is_null() {
        (*cc).convert_buffer = grow((TEX_MAX_SIZE * TEX_MAX_SIZE * 4 * 2) as usize);
    }
    let out = grow(total as usize); // not from the level's pool
    let conv = (*cc).convert_buffer;
    let (mut src, dst) = if levels > 1 {
        (conv, gl_build_mipmaps(format, levels, wd, h, data, conv))
    } else {
        (data, conv)
    };
    let mut out_at = 0u64;
    for _level in 0..img_levels {
        let mut rgb = false;
        match format {
            BM_FORMAT_8_ALPHA => gl_convert_a8_to_rgba8888(tex_h, tex_w, h, wd, src, dst),
            BM_FORMAT_888 => {
                gl_convert_888_to_rgb888(tex_h, tex_w, h, wd, src, dst);
                rgb = true;
            }
            BM_FORMAT_4444 => gl_convert_4444_to_rgba8888(tex_h, tex_w, h, wd, src, dst),
            BM_FORMAT_1555 => gl_convert_1555_to_rgba8888(tex_h, tex_w, h, wd, src, dst),
            BM_FORMAT_565 => {
                gl_convert_565_to_rgb888(tex_h, tex_w, h, wd, src, dst);
                rgb = true;
            }
            BM_FORMAT_8888 => gl_convert_8888_to_rgba8888(tex_h, tex_w, h, wd, src, dst),
            // OpenGL uploads the convert buffer's previous contents as RGBA; here a transparent level.
            _ => core::ptr::write_bytes(dst, 0, tex_w as usize * tex_h as usize * 4),
        }
        let px = tex_w as usize * tex_h as usize;
        if rgb {
            rgb_to_rgba(dst, out.add(out_at as usize), tex_w.wrapping_mul(tex_h));
        } else {
            core::ptr::copy_nonoverlapping(dst, out.add(out_at as usize), px * 4);
        }
        out_at += px as u64 * 4;
        if levels == 1 || (wd == 1 && h == 1) {
            break;
        }
        src = src.offset(bpp as isize * wd as isize * h as isize);
        tex_w = if tex_w > 1 { tex_w / 2 } else { 1 };
        tex_h = if tex_h > 1 { tex_h / 2 } else { 1 };
        wd = if wd > 1 { wd / 2 } else { 1 };
        h = if h > 1 { h / 2 } else { 1 };
    }
    bm_unlock(bm);
    let mut pixels = out as *const u8;
    let chain; // lives until the upload
    if copies {
        chain = crate::mipmaps::make(core::slice::from_raw_parts(out, out_at as usize), w0, h0);
        img_levels = crate::mipmaps::levels(w0 as usize, h0 as usize) as i32;
        pixels = chain.as_ptr();
        out_at = chain.len() as u64;
    }

    let e = &mut (*cc).entries[ei];
    let mut fresh = true;
    if e.tex.image != vk::Image::null() && update && e.tex.w == w0 && e.tex.h == h0 && e.tex.levels == img_levels {
        fresh = false; // glTexSubImage2D / glTexImage2D into the same texture object
    } else {
        if e.tex.image != vk::Image::null() {
            retire_texture(&mut e.tex); // a texture object re-specified (or one still used this frame)
        }
        if !e.created {
            e.clamp = false; // a new texture object: GL_REPEAT, OpenGL's default
        }
        if !make_image(&mut e.tex, w0, h0, img_levels) {
            free(out as *mut c_void);
            set_current_mempool(old_pool);
            return;
        }
    }
    let tex = e.tex;
    upload_levels(&tex, pixels, out_at, fresh);
    free(out as *mut c_void);
    let e = &mut (*cc).entries[ei];
    e.bitmap = bm;
    e.created = true;
    set_current_mempool(old_pool);
}

pub unsafe fn alloc_slot(view: vk::ImageView) -> i32 {
    let cc = c();
    if (*cc).free_slot_count == 0 {
        return -1;
    }
    (*cc).free_slot_count -= 1;
    let slot = (*cc).free_slots[(*cc).free_slot_count];
    write_slot(slot, view);
    slot
}

pub unsafe fn free_slot(slot: i32) {
    let cc = c();
    if slot >= 0 {
        (*cc).free_slots[(*cc).free_slot_count] = slot;
        (*cc).free_slot_count += 1;
    }
}

// ---- the entry points ----

pub unsafe fn texture_init() {
    let cc = c();
    os_registry_read_dword(null(), cs!("PackedPixels"), addr_of_mut!(gr_opengl_packed_pixels) as *mut u32, 1);
    if (*cc).entries.is_empty() {
        // new vk_entry[MAX_BITMAPS] (no constructor: the memory as it comes, every entry set below)
        (*cc).entries = Entries(operator_new_array((core::mem::size_of::<Entry>() * MAX_BITMAPS) as u64) as *mut Entry);
    }
    for e in (*cc).entries.iter_mut() {
        // memset(&vk_entries[i], 0, ...); bitmap = -1; tex.slot = -1; tex.mem.block = -1
        core::ptr::write_bytes(e as *mut Entry, 0, 1);
        e.bitmap = -1;
        e.tex.slot = -1;
        e.tex.mem.block = -1;
    }
    (*cc).bound_bitmap = [-1, -1];
    (*cc).gl_binding = [-1, -1];
    let mut max_size = (*addr_of!(vkc)).gpu_props.limits.max_image_dimension2_d as i32;
    if max_size > TEX_MAX_SIZE {
        max_size = TEX_MAX_SIZE;
    }
    let gs = addr_of_mut!(gr_screen);
    (*gs).max_bitmap_w = max_size;
    (*gs).max_bitmap_h = max_size;
    *addr_of_mut!(gl_packed_pixels_supported) = false;
}

pub unsafe fn tcache_close() {
    tcache_flush();
}

unsafe fn delete_texture(ei: usize) {
    let cc = c();
    let e = &mut (*cc).entries[ei];
    if e.bitmap > -1 && e.used == 0 {
        retire_texture(&mut e.tex);
        e.created = false;
        let bmh = e.bitmap;
        if (*cc).bound_bitmap[0] == bmh {
            (*cc).bound_bitmap[0] = -1;
        }
        if (*cc).bound_bitmap[1] == bmh {
            (*cc).bound_bitmap[1] = -1;
        }
        // glDeleteTextures unbinds a bound texture (the stage falls back to texture 0, which has no image).
        for s in 0..2 {
            if (*cc).gl_binding[s] == ei as i32 {
                (*cc).gl_binding[s] = -1;
            }
        }
        (*cc).entries[ei].bitmap = -1;
    }
}

pub unsafe fn tcache_flush() {
    let cc = c();
    if (*cc).entries.is_empty() {
        return;
    }
    for i in 0..MAX_BITMAPS {
        delete_texture(i);
    }
    (*cc).bound_bitmap = [-1, -1];
}

pub unsafe fn tcache_frame() {
    let cc = c();
    (*cc).bound_bitmap = [-1, -1];
    for e in (*cc).entries.iter_mut() {
        e.used = 0;
    }
}

pub unsafe fn tcache_set(bm: i32, u_scale: *mut f32, v_scale: *mut f32, stage: i32) -> i32 {
    let cc = c();
    let st = stage as usize;
    if bm < 0 || (*cc).entries.is_empty() {
        (*cc).bound_bitmap[st] = -1;
        return 0;
    }
    let idx = bm_get_current_frame(bm) as usize;
    {
        let e = &mut (*cc).entries[idx];
        if (*cc).bound_bitmap[st] == bm && e.bitmap == bm {
            e.used += 1;
            *u_scale = e.u_scale;
            *v_scale = e.v_scale;
            return 1;
        }
    }
    (*cc).gl_binding[st] = idx as i32; // glBindTexture
    if (*cc).entries[idx].bitmap < 0 {
        create_texture(bm, idx, false);
        (*cc).entries[idx].dirty = false;
    }
    if (*cc).entries[idx].dirty {
        create_texture(bm, idx, true);
        (*cc).entries[idx].dirty = false;
    }
    let e = &mut (*cc).entries[idx];
    *u_scale = e.u_scale;
    *v_scale = e.v_scale;
    (*cc).bound_bitmap[st] = e.bitmap;
    e.used += 1;
    *super::draw::get_current_mode() = 0xffff_ffff; // ->invalidate()
    1
}

pub unsafe fn mark_texture_dirty(bm: i32) {
    let cc = c();
    if (*cc).entries.is_empty() {
        return;
    }
    let f = bm_get_current_frame(bm) as usize;
    (*cc).entries[f].dirty = true;
    if (*cc).bound_bitmap[0] == bm {
        (*cc).bound_bitmap[0] = -1;
    }
    if (*cc).bound_bitmap[1] == bm {
        (*cc).bound_bitmap[1] = -1;
    }
}

pub unsafe fn tcache_free(bm: i32) {
    let cc = c();
    if (*cc).entries.is_empty() {
        return;
    }
    let frame = bm_get_current_frame(bm) as usize;
    if (*cc).bound_bitmap[0] == bm {
        (*cc).bound_bitmap[0] = -1;
    }
    if (*cc).bound_bitmap[1] == bm {
        (*cc).bound_bitmap[1] = -1;
    }
    delete_texture(frame);
    (*cc).entries[frame].bitmap = -1;
}
