// The C++ side of tools/rust-host_vk_draw-difftest.mjs (round 14 stage 2, 2026-12-22, vk_b; src/rust/notes/vk_host.md): the real
// C++ units vk_draw.cpp, vk_tcache.cpp and vk_scene_level.cpp, compiled into this file (so their statics are visible), with
// stand-ins for the device (vk_device.cpp), the Vulkan calls (recorders behind the PFN pointers) and the game, against the Rust
// pure parts (host_vk_draw/pure.rs through difftest_root.rs) on random inputs. Not original source; no Vulkan device.
//
//   vk_draw-difftest.exe SEED N MUTANT   -> prints one line per check, exit 0 when every check agrees
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>

#include "../../../../decomp/modern/vk_draw.cpp"
#include "../../../../decomp/modern/vk_tcache.cpp"
#include "../../../../decomp/modern/vk_scene_level.cpp"

// ---- the Rust side (difftest_root.rs) ----
struct RsState {
    int texture_source, blend_pair;
    bool depth_test, depth_write;
    int depth_op;
    bool fog;
    float fog_start, fog_end, fog_color[3];
    float view_x, view_y, view_w, view_h, clip_x, clip_y, clip_w, clip_h;
};
struct RsPush {
    float scale[2], offset[2];
    uint32_t flags, tex0, tex1, samplers;
    float fog_color[4], fog_start, fog_end;
};
struct RsRange { uint64_t offset, size; };
extern "C" {
void rs_vkb_mutant(int n);
uint32_t rs_vkb_pack(const ubyte *c);
int rs_vkb_mode(RsState *s, uint32_t mode, int add_one_one, int fog, bool *vc, bool *va);
void rs_vkb_viewport(RsState *s, int x, int y, int w, int h, int max_h, float sc, float ox, float oy, uint32_t th);
void rs_vkb_draw_state(const RsState *s, int lines, const int *t, const bool *c, uint32_t tw, uint32_t th, int *sc, RsPush *pc);
void rs_vkb_tmapper(ubyte has, const ubyte *rgba, const ubyte *color, int vc, int va, const float *lut, float sw, float u, float v,
                    float us, float vs, float z, float ds, float zm, float zmax, ubyte *out_c, float *out_uv, float *out_z);
void rs_vkb_bitmap_uv(int sx, int sy, int sw, int sh, int bw, int bh, float us, float vs, float *out);
int rs_vkb_readback(int x, int y, int w, int h, float sc, float ox, float oy, int *r, const ubyte *src, ubyte *out);
void rs_vkb_tex(int w, int h, int levels, int minw, int minh, int maxw, int maxh, int *out);
int64_t rs_vkb_free_op(RsRange *list, int *count, int cap, int op, uint64_t a, uint64_t b);
int rs_vkb_renumber(const uint16_t *idx, int n, uint32_t *stamp, uint16_t *slot, uint32_t gen, uint16_t *out, uint16_t *first);
}

// ---- random ----
static uint64_t rng = 1;
static uint32_t rnd() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return (uint32_t)rng; }
static int rr(int lo, int hi) { return lo + (int)(rnd() % (uint32_t)(hi - lo + 1)); }
static float rf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 1000003) / 1000003.0f; }
static float rf_any() {   // a float of any exponent near the game's ranges, sometimes an integer, a half, or a power of two
    switch (rnd() % 6) {
    case 0: return (float)rr(-2000, 2000);
    case 1: return rr(-4000, 4000) * 0.5f;
    case 2: return ldexpf(1.0f, rr(-8, 8));
    default: return rf(-3000.0f, 3000.0f);
    }
}

// ---- the device stand-ins (vk_device.cpp's) ----
#define VK_DEFINE_FUNC(name) PFN_##name name;
VK_INSTANCE_FUNCS(VK_DEFINE_FUNC)
VK_DEVICE_FUNCS(VK_DEFINE_FUNC)
#undef VK_DEFINE_FUNC
vk_context vkc;
vk_frame vk_frames[VK_FRAMES];
int vk_frame_index;
uint32_t vk_image_index;
bool vk_recording;
VkSemaphore vk_render_done[8];
vk_frame_stats vk_stats;
bool vk_timing;
static float g2w_s = 1, g2w_ox = 0, g2w_oy = 0;
static ubyte *readback_src;
void vk_game_to_window(float *scale, float *off_x, float *off_y) { *scale = g2w_s; *off_x = g2w_ox; *off_y = g2w_oy; }
VkCommandBuffer vk_cmd() { return (VkCommandBuffer)(uintptr_t)0x1000; }
void vk_wait_idle() {}
uint32_t vk_memory_type(uint32_t, VkMemoryPropertyFlags) { return 0; }
bool vk_create_buffer(VkDeviceSize size, VkBufferUsageFlags, bool, vk_buffer *out)
{
    out->buffer = (VkBuffer)(uintptr_t)0x2000;
    out->memory = (VkDeviceMemory)(uintptr_t)0x2001;
    out->mapped = calloc(1, (size_t)size);
    out->size = size;
    return true;
}
void vk_destroy_buffer(vk_buffer *b) { free(b->mapped); memset(b, 0, sizeof *b); }
VkCommandBuffer vk_begin_transfer() { return (VkCommandBuffer)(uintptr_t)0x1000; }
void vk_end_transfer() {}
void vk_read_window(int, int, int w, int h, ubyte *bgra) { memcpy(bgra, readback_src, (size_t)w * h * 4); }
double vk_now_ms() { return 0; }
void vk_log(const char *, ...) {}

// ---- the game stand-ins ----
gr__Screen gr_screen;
gr::Mode gr_opengl_current_mode;
bool gr_opengl_vertex_color, gr_opengl_vertex_alpha;
float gr_opengl_texture_u_scale = 1, gr_opengl_texture_v_scale = 1;
int gl_blend_add_one_one;
float gr_color_gamma_lut[256];
float gr_depth_scale = 0.0001f, Gr_3d_zmult = 0.2f, Gr_3d_zmax = 0.99f;
int gl_min_texture_w = 1, gl_min_texture_h = 1, gr_opengl_packed_pixels;
bool gl_packed_pixels_supported;
void gr_opengl_apply_tint_gl(ubyte *) {}
static int bm_w = 1, bm_h = 1, bm_levels = 1, bm_format = 7;
static ubyte *bm_data;
void bm_get_dimensions(int, int *w, int *h) { *w = bm_w; *h = bm_h; }
int bm_lock(int, ubyte **data, ubyte **palette) { *data = bm_data; *palette = NULL; return bm_format; }
void bm_unlock(int) {}
void bm_get_mipmap_info(int, int *w, int *h, int *num_pixels, int *levels) { *w = bm_w; *h = bm_h; *num_pixels = bm_w * bm_h; *levels = bm_levels; }
int bm_bytes_per_pixel(int format) { return format == BM_FORMAT_8888 ? 4 : format == BM_FORMAT_888 ? 3 : format == BM_FORMAT_8_ALPHA ? 1 : 2; }
int bm_get_current_frame(int bm) { return bm; }
Mempool *get_current_mempool() { return NULL; }
void set_current_mempool(Mempool *) {}
int os_registry_read_dword(const char *, const char *, DWORD *out, DWORD d) { *out = d; return 0; }
ubyte *gl_build_mipmaps(int, int, int, int, ubyte *, ubyte *dst) { return dst + 16; }
void gl_convert_a8_to_rgba8888(int, int, int, int, ubyte *, ubyte *) {}
void gl_convert_888_to_rgb888(int, int, int, int, ubyte *, ubyte *) {}
void gl_convert_4444_to_rgba8888(int, int, int, int, ubyte *, ubyte *) {}
void gl_convert_1555_to_rgba8888(int, int, int, int, ubyte *, ubyte *) {}
void gl_convert_565_to_rgb888(int, int, int, int, ubyte *, ubyte *) {}
void gl_convert_8888_to_rgba8888(int, int, int, int, ubyte *, ubyte *) {}
float gr_scale_by_far_clip(float f) { return f * 1.5f; }
// vk_scene_level.cpp's (the renumbering test calls vk_level_draw_elements only)
int *levelrender_fan_tables[9];
float Small_mesh_threshold;
vector3 levelrender_view_verts[LEVELRENDER_MAX_VERTS];
ubyte levelrender_gl_vert_lit[LEVELRENDER_MAX_VERTS];
ubyte levelrender_gl_vert_point_light[LEVELRENDER_MAX_VERTS];
float levelrender_gl_texcoords0[LEVELRENDER_MAX_POLY_VERTS][4];
float levelrender_gl_texcoords1[LEVELRENDER_MAX_POLY_VERTS][4];
ubyte levelrender_gl_color_array[LEVELRENDER_MAX_POLY_VERTS][4];
vector3 levelrender_gl_vertex_array[LEVELRENDER_MAX_POLY_VERTS];
ushort levelrender_gl_indices[LEVELRENDER_MAX_INDICES];
vector3 levelrender_wave_vertices[1];
StringPool::StringPool() {}   // s3d_level's member (out of line in the game)
StringPool::~StringPool() {}
s3d_level level_s3d;
vector3 gr_view_pos;
matrix gr_view_matrix;
float gr_projection_xmul, gr_projection_ymul, gr_far_clip_z;
bool gr_far_clip_enabled;
gr::Mode gr_mode_lightmap_multitexture, gr_mode_level_alpha_add, gr_mode_mesh_alpha, gr_mode_flat_alpha;
void levelrender_wave_lobj(lobj *, vector3 *) {}
int levelrender_sum_point_lights(vector3 *, const vector3 *, const vector3 *, int, gr_light **) { return 0; }
gr_vertex **levelrender_face_vertex_colors(lobj *, s3d_face *, int, float *, ubyte *, vector3 *, int *, vector3 *, int) { return NULL; }
bool gr_check_normal_facing(const vector3 *, const vector3 *) { return true; }
void vector3::rotate(const matrix &) {}

// ---- the recorders ----
static VkViewport rec_vp;
static VkRect2D rec_sc;
static ubyte rec_push[64];
static VkDeviceSize rec_voff, rec_ioff;
static uint32_t rec_count, rec_idx_count;
static VkImageCreateInfo rec_image;
static VkResult rec_alloc_result = VK_ERROR_OUT_OF_DEVICE_MEMORY;
static void VKAPI_CALL r_viewport(VkCommandBuffer, uint32_t, uint32_t, const VkViewport *v) { rec_vp = *v; }
static void VKAPI_CALL r_scissor(VkCommandBuffer, uint32_t, uint32_t, const VkRect2D *r) { rec_sc = *r; }
static void VKAPI_CALL r_push(VkCommandBuffer, VkPipelineLayout, VkShaderStageFlags, uint32_t, uint32_t size, const void *p) { memcpy(rec_push, p, size); }
static void VKAPI_CALL r_bindv(VkCommandBuffer, uint32_t, uint32_t, const VkBuffer *, const VkDeviceSize *o) { rec_voff = *o; }
static void VKAPI_CALL r_bindi(VkCommandBuffer, VkBuffer, VkDeviceSize o, VkIndexType) { rec_ioff = o; }
static void VKAPI_CALL r_draw(VkCommandBuffer, uint32_t n, uint32_t, uint32_t, uint32_t) { rec_count = n; rec_idx_count = 0; }
static void VKAPI_CALL r_drawi(VkCommandBuffer, uint32_t n, uint32_t, uint32_t, int32_t, uint32_t) { rec_idx_count = n; }
static void VKAPI_CALL r_nop_pipe(VkCommandBuffer, VkPipelineBindPoint, VkPipeline) {}
static void VKAPI_CALL r_nop_topo(VkCommandBuffer, VkPrimitiveTopology) {}
static void VKAPI_CALL r_nop_b32(VkCommandBuffer, VkBool32) {}
static void VKAPI_CALL r_nop_cmp(VkCommandBuffer, VkCompareOp) {}
static VkResult VKAPI_CALL r_create_image(VkDevice, const VkImageCreateInfo *ci, const VkAllocationCallbacks *, VkImage *img)
{
    rec_image = *ci;
    *img = (VkImage)(uintptr_t)0x3000;
    return VK_SUCCESS;
}
static void VKAPI_CALL r_image_req(VkDevice, VkImage, VkMemoryRequirements *req)
{
    req->size = (VkDeviceSize)rec_image.extent.width * rec_image.extent.height * 8;
    req->alignment = 256;
    req->memoryTypeBits = 1;
}
static VkResult VKAPI_CALL r_alloc(VkDevice, const VkMemoryAllocateInfo *, const VkAllocationCallbacks *, VkDeviceMemory *m)
{
    *m = (VkDeviceMemory)(uintptr_t)0x4000;
    return rec_alloc_result;
}
static VkResult VKAPI_CALL r_bind_image(VkDevice, VkImage, VkDeviceMemory, VkDeviceSize) { return VK_SUCCESS; }
static VkResult VKAPI_CALL r_create_view(VkDevice, const VkImageViewCreateInfo *, const VkAllocationCallbacks *, VkImageView *v)
{
    *v = (VkImageView)(uintptr_t)0x5000;
    return VK_SUCCESS;
}
static void VKAPI_CALL r_update(VkDevice, uint32_t, const VkWriteDescriptorSet *, uint32_t, const VkCopyDescriptorSet *) {}
static void VKAPI_CALL r_barrier(VkCommandBuffer, const VkDependencyInfo *) {}
static void VKAPI_CALL r_copy(VkCommandBuffer, VkBuffer, VkImage, VkImageLayout, uint32_t, const VkBufferImageCopy *) {}
static void VKAPI_CALL r_destroy_image(VkDevice, VkImage, const VkAllocationCallbacks *) {}
static void VKAPI_CALL r_destroy_view(VkDevice, VkImageView, const VkAllocationCallbacks *) {}

static gr::Mode mk(uint32_t v) { gr::Mode m; m.value = (gr_mode)v; return m; }   // Mode(gr_mode) is out of line (gr.cpp)

static int fails;
static VkPipelineColorBlendAttachmentState rec_blend[64];
static VkPrimitiveTopology rec_topo[64];
static int rec_pipes;
static VkResult VKAPI_CALL r_shader(VkDevice, const VkShaderModuleCreateInfo *, const VkAllocationCallbacks *, VkShaderModule *m)
{
    *m = (VkShaderModule)(uintptr_t)0x6000;
    return VK_SUCCESS;
}
static void VKAPI_CALL r_destroy_shader(VkDevice, VkShaderModule, const VkAllocationCallbacks *) {}
static VkResult VKAPI_CALL r_pipes(VkDevice, VkPipelineCache, uint32_t, const VkGraphicsPipelineCreateInfo *ci, const VkAllocationCallbacks *,
                                   VkPipeline *p)
{
    rec_blend[rec_pipes] = ci->pColorBlendState->pAttachments[0];
    rec_topo[rec_pipes++] = ci->pInputAssemblyState->topology;
    *p = (VkPipeline)(uintptr_t)0x7000;
    return VK_SUCCESS;
}
extern "C" void rs_vkb_blend(int p, int fault, int *out);
static int blend_fault;
#define CHECK(cond, ...) do { if (!(cond)) { if (fails++ < 12) { printf("  differs: "); printf(__VA_ARGS__); printf("\n"); } } } while (0)
static bool feq(float a, float b) { return memcmp(&a, &b, 4) == 0; }

static void to_rs(RsState *r)
{
    r->texture_source = vs.texture_source; r->blend_pair = vs.blend_pair;
    r->depth_test = vs.depth_test; r->depth_write = vs.depth_write; r->depth_op = vs.depth_op; r->fog = vs.fog;
    r->fog_start = vs.fog_start; r->fog_end = vs.fog_end; memcpy(r->fog_color, vs.fog_color, 12);
    r->view_x = vs.view_x; r->view_y = vs.view_y; r->view_w = vs.view_w; r->view_h = vs.view_h;
    r->clip_x = vs.clip_x; r->clip_y = vs.clip_y; r->clip_w = vs.clip_w; r->clip_h = vs.clip_h;
}

// stage actions of vk_gr_opengl_set_mode, seen through the texture cache's own state
static int n_checks;

static void test_mode(int n)
{
    for (int i = 0; i < n; i++) {
        uint32_t mode = rnd() & 0x3fffffff;
        if (rnd() % 2) mode = (rr(0, 6)) | (rr(0, 3) << 5) | (rr(0, 4) << 10) | (rr(0, 6) << 15) | (rr(0, 5) << 20) | (rr(0, 4) << 25);
        gl_blend_add_one_one = rnd() % 2;
        gr_screen.fog_enabled = rnd() % 2;
        gr_opengl_vertex_color = rnd() % 2;
        gr_opengl_vertex_alpha = rnd() % 2;
        vs.blend_pair = rr(0, 5); vs.depth_test = rnd() % 2; vs.depth_write = rnd() % 2;
        vs.depth_op = rnd() % 2 ? VK_COMPARE_OP_EQUAL : VK_COMPARE_OP_LESS_OR_EQUAL; vs.fog = rnd() % 2;
        RsState r; to_rs(&r);
        bool vc = gr_opengl_vertex_color, va = gr_opengl_vertex_alpha;
        gr_opengl_current_mode.invalidate();
        vk_gr_opengl_set_mode(mk(mode));
        rs_vkb_mode(&r, mode, gl_blend_add_one_one, gr_screen.fog_enabled, &vc, &va);
        n_checks++;
        CHECK(r.texture_source == vs.texture_source && r.blend_pair == vs.blend_pair && r.depth_test == vs.depth_test &&
              r.depth_write == vs.depth_write && r.depth_op == vs.depth_op && r.fog == vs.fog && vc == gr_opengl_vertex_color &&
              va == gr_opengl_vertex_alpha, "mode %08x: C++ pair %d depth %d/%d/%d fog %d vc %d va %d; Rust pair %d depth %d/%d/%d fog %d vc %d va %d",
              mode, vs.blend_pair, vs.depth_test, vs.depth_write, vs.depth_op, vs.fog, gr_opengl_vertex_color, gr_opengl_vertex_alpha,
              r.blend_pair, r.depth_test, r.depth_write, r.depth_op, r.fog, vc, va);
    }
}

static void random_screen()
{
    gr_screen.max_w = rr(320, 2560);
    gr_screen.max_h = rr(200, 1600);
    gr_screen.offset_x = rr(-50, 200);
    gr_screen.offset_y = rr(-50, 200);
    gr_screen.clip_left = rr(-20, 300);
    gr_screen.clip_top = rr(-20, 300);
    gr_screen.clip_width = rr(-2, 1700);
    gr_screen.clip_height = rr(-2, 1300);
    switch (rnd() % 4) {
    case 0: g2w_s = 1; g2w_ox = 0; g2w_oy = 0; break;
    case 1: g2w_s = rf(0.5f, 4.0f); g2w_ox = 0; g2w_oy = 0; break;
    default: g2w_s = rf(0.3f, 4.0f); g2w_ox = rf(-100, 400); g2w_oy = rf(-100, 400); break;
    }
    if (rnd() % 3 == 0) g2w_s = (float)rr(1, 4) / (float)rr(1, 3);
    vkc.target_extent.width = rnd() % 8 ? rr(320, 3840) : 0;
    vkc.target_extent.height = rnd() % 8 ? rr(200, 2160) : 0;
}

static void test_viewport(int n)
{
    for (int i = 0; i < n; i++) {
        random_screen();
        // Half the cases: a scale that puts an edge (x * s + 0.5) within a few float steps of an integer, where the C++'s double
        // arithmetic and a float one round differently.
        int ex = rnd() % 2 ? gr_screen.offset_x + gr_screen.clip_left : gr_screen.max_h - gr_screen.clip_height - (gr_screen.offset_y + gr_screen.clip_top);
        if (rnd() % 2 && ex > 0) {
            int k = rr(0, 4 * ex);
            g2w_s = (float)((k + 0.5) / ex);
            for (int u = rr(-3, 3); u != 0; u += u > 0 ? -1 : 1) g2w_s = nextafterf(g2w_s, u > 0 ? 1e9f : 0.0f);
            if (!(g2w_s > 0)) g2w_s = 1;
        }
        RsState r; to_rs(&r);
        vk_gr_opengl_set_viewport();
        rs_vkb_viewport(&r, gr_screen.offset_x + gr_screen.clip_left, gr_screen.offset_y + gr_screen.clip_top, gr_screen.clip_width,
                        gr_screen.clip_height, gr_screen.max_h, g2w_s, g2w_ox, g2w_oy, vkc.target_extent.height);
        n_checks++;
        CHECK(feq(r.view_x, vs.view_x) && feq(r.view_y, vs.view_y) && feq(r.view_w, vs.view_w) && feq(r.view_h, vs.view_h) &&
              feq(r.clip_x, vs.clip_x) && feq(r.clip_y, vs.clip_y) && feq(r.clip_w, vs.clip_w) && feq(r.clip_h, vs.clip_h),
              "viewport s %.9g o %.9g %.9g: C++ %.9g %.9g %.9g %.9g, Rust %.9g %.9g %.9g %.9g", g2w_s, g2w_ox, g2w_oy, vs.view_x, vs.view_y,
              vs.view_w, vs.view_h, r.view_x, r.view_y, r.view_w, r.view_h);
    }
}

// The texture cache's bound state for vk_draw: entries with images in the slots the test picks.
static void bind_random(int *t, bool *c)
{
    for (int s = 0; s < 2; s++) {
        int choice = rr(0, 3);
        if (choice == 0) { vk_gl_binding[s] = -1; t[s] = -1; c[s] = false; continue; }
        int e = 10 + s;
        vk_gl_binding[s] = e;
        vk_entries[e].clamp = rnd() % 2;
        vk_entries[e].tex.image = choice == 1 ? VK_NULL_HANDLE : (VkImage)(uintptr_t)0x3000;
        vk_entries[e].tex.slot = rr(0, 4095);
        t[s] = vk_entries[e].tex.image ? vk_entries[e].tex.slot : -1;
        c[s] = vk_entries[e].clamp;
    }
}

static void test_draw(int n)
{
    for (int i = 0; i < n; i++) {
        random_screen();
        vk_gr_opengl_set_viewport();
        if (rnd() % 4 == 0) { vs.view_x = rf_any(); vs.view_y = rf_any(); vs.view_w = rf(-10, 3000); vs.view_h = rf(-10, 3000); }
        vs.texture_source = rr(0, 6);
        vs.fog = rnd() % 2; vs.fog_start = rf(0, 1); vs.fog_end = rf(0, 1);
        vs.fog_color[0] = rf(0, 1); vs.fog_color[1] = rf(0, 1); vs.fog_color[2] = rf(0, 1);
        vs.blend_pair = rr(0, 5);
        int t[2]; bool c[2];
        bind_random(t, c);
        int prim = rr(0, 2);
        vk_vertex v[3] = {};
        unsigned short idx[3] = { 0, 1, 2 };
        bound_view[2] = -2.0f;   // force the viewport and scissor
        vk_frames[0].vertex_used = vk_frames[0].index_used = 0;
        vk_draw((vk_primitive)prim, v, 3, prim == VK_PRIM_TRIANGLES ? idx : NULL, prim == VK_PRIM_TRIANGLES ? 3 : 0);
        RsState r; to_rs(&r);
        int sc[4]; RsPush pc;
        rs_vkb_draw_state(&r, prim == VK_PRIM_LINES, t, c, vkc.target_extent.width, vkc.target_extent.height, sc, &pc);
        n_checks++;
        CHECK(sc[0] == rec_sc.offset.x && sc[1] == rec_sc.offset.y && (uint32_t)sc[2] == rec_sc.extent.width &&
              (uint32_t)sc[3] == rec_sc.extent.height, "scissor of %.9g %.9g %.9g %.9g in %u x %u: C++ %d %d %u %u Rust %d %d %d %d",
              vs.view_x, vs.view_y, vs.view_w, vs.view_h, vkc.target_extent.width, vkc.target_extent.height, rec_sc.offset.x,
              rec_sc.offset.y, rec_sc.extent.width, rec_sc.extent.height, sc[0], sc[1], sc[2], sc[3]);
        CHECK(memcmp(&pc, rec_push, sizeof pc) == 0, "push constants (clip %.9g %.9g %.9g %.9g, texture source %d)", vs.clip_x, vs.clip_y,
              vs.clip_w, vs.clip_h, vs.texture_source);
    }
}

static const vk_vertex *ring_vertex(int i) { return (const vk_vertex *)((ubyte *)vk_frames[0].vertices.mapped + rec_voff) + i; }

static void test_tmapper(int n)
{
    for (int k = 0; k < 256; k++) gr_color_gamma_lut[k] = k % 7 == 0 ? (float)k : rf(0, 255.99f);
    for (int i = 0; i < n; i++) {
        gr_opengl_vertex_color = rnd() % 2; gr_opengl_vertex_alpha = rnd() % 2;
        gr_screen.current_color.r = rnd(); gr_screen.current_color.g = rnd(); gr_screen.current_color.b = rnd(); gr_screen.current_color.a = rnd();
        gr_screen.tint_enabled = false;
        gr_opengl_texture_u_scale = rf(0, 2); gr_opengl_texture_v_scale = rf(0, 2);
        gr_depth_scale = rf(0.00001f, 0.01f); Gr_3d_zmult = rf(0.1f, 1.0f); Gr_3d_zmax = rf(0.5f, 1.0f);
        int nv = rr(1, 30);
        gr_vertex gv[30]; gr_vertex *pv[30];
        for (int j = 0; j < nv; j++) {
            memset(&gv[j], 0, sizeof gv[j]);
            gv[j].x = rf_any(); gv[j].y = rf_any(); gv[j].z = rnd() % 5 ? rf(0.01f, 5000) : rf_any();
            gv[j].sx = rf_any(); gv[j].sy = rf_any(); gv[j].sw = rf(0, 2);
            gv[j]._unk1a = rnd() & 0xf; gv[j].u = rf(-4, 4); gv[j].v = rf(-4, 4);
            gv[j].r = rnd(); gv[j].g = rnd(); gv[j].b = rnd(); gv[j].a = rnd();
            pv[j] = &gv[j];
        }
        gr_screen.current_bitmap = -1;
        gr_opengl_current_mode.invalidate();
        vk_frames[0].vertex_used = 0;
        gr::Mode mode = mk(rr(0, 3) | (rr(0, 2) << 5) | (rr(0, 3) << 10));
        vk_gr_opengl_tmapper(nv, pv, mode);   // the mode's colour / alpha sources set the two flags
        n_checks++;
        for (int j = 0; j < nv; j++) {
            ubyte col[4] = { gr_screen.current_color.r, gr_screen.current_color.g, gr_screen.current_color.b, gr_screen.current_color.a };
            ubyte rgba[4] = { gv[j].r, gv[j].g, gv[j].b, gv[j].a }, oc[4];
            float uv[4], z;
            rs_vkb_tmapper(gv[j]._unk1a, rgba, col, gr_opengl_vertex_color, gr_opengl_vertex_alpha, gr_color_gamma_lut, gv[j].sw, gv[j].u,
                           gv[j].v, gr_opengl_texture_u_scale, gr_opengl_texture_v_scale, gv[j].z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax,
                           oc, uv, &z);
            const vk_vertex *o = ring_vertex(j);
            CHECK(o->color == rs_vkb_pack(oc) && memcmp(o->uv0, uv, 16) == 0 && feq(o->z, z) && feq(o->x, gv[j].sx) && feq(o->y, gv[j].sy),
                  "tmapper vertex %d (flags %x): C++ colour %08x z %.9g uv %.9g %.9g; Rust %08x z %.9g uv %.9g %.9g", j, gv[j]._unk1a,
                  o->color, o->z, o->uv0[0], o->uv0[1], rs_vkb_pack(oc), z, uv[0], uv[1]);
        }
    }
}

static void test_bitmap(int n)
{
    for (int i = 0; i < n; i++) {
        bm_w = rr(1, 2048); bm_h = rr(1, 2048);
        int sx = rr(-10, bm_w), sy = rr(-10, bm_h), sw = rr(0, bm_w), sh = rr(0, bm_h);
        gr_opengl_texture_u_scale = rf(0, 1); gr_opengl_texture_v_scale = rf(0, 1);
        gr_screen.tint_enabled = false;
        vk_frames[0].vertex_used = 0;
        gr_opengl_current_mode.invalidate();
        vk_gr_opengl_bitmap(-1, rr(-5, 600), rr(-5, 400), rr(1, 300), rr(1, 300), sx, sy, sw, sh, mk(0));
        float u[4];
        rs_vkb_bitmap_uv(sx, sy, sw, sh, bm_w, bm_h, gr_opengl_texture_u_scale, gr_opengl_texture_v_scale, u);
        n_checks++;
        CHECK(feq(ring_vertex(0)->uv0[0], u[0]) && feq(ring_vertex(0)->uv0[1], u[1]) && feq(ring_vertex(2)->uv0[0], u[2]) &&
              feq(ring_vertex(2)->uv0[1], u[3]), "bitmap uv of %d %d %d %d in %d x %d", sx, sy, sw, sh, bm_w, bm_h);
    }
}

static void test_readback(int n)
{
    static ubyte src[1 << 22], a[1 << 20], b[1 << 20];
    for (int i = 0; i < n; i++) {
        random_screen();
        int w = rr(1, 160), h = rr(1, 120), x = rr(-10, 200), y = rr(-10, 200);
        for (size_t k = 0; k < sizeof src; k += 4) *(uint32_t *)&src[k] = rnd();
        readback_src = src;
        int r[4];
        memset(a, 0x55, (size_t)w * h * 4); memset(b, 0x55, (size_t)w * h * 4);
        // the mapped rectangle must fit the source buffer
        int fw = (int)((g2w_s * (x + w)) - (g2w_s * x)) + 2, fh = (int)((g2w_s * (y + h)) - (g2w_s * y)) + 2;
        if ((size_t)fw * fh * 4 > sizeof src) continue;
        vk_gr_opengl_read_backbuffer(x, y, w, h, a);
        int got = rs_vkb_readback(x, y, w, h, g2w_s, g2w_ox, g2w_oy, r, src, b);
        if (!got) memset(b, 0, (size_t)w * h * 4);
        n_checks++;
        CHECK(memcmp(a, b, (size_t)w * h * 4) == 0, "read-back %d %d %d %d at scale %.9g (%.9g, %.9g): rectangle %d %d %d %d", x, y, w, h,
              g2w_s, g2w_ox, g2w_oy, r[0], r[1], r[2], r[3]);
    }
}

static void test_textures(int n)
{
    static ubyte data[2048 * 2048 * 4];
    bm_data = data;
    for (int i = 0; i < n; i++) {
        bm_w = rnd() % 3 ? rr(1, 2100) : 1 << rr(0, 11);
        bm_h = rnd() % 3 ? rr(1, 2100) : 1 << rr(0, 11);
        bm_levels = rnd() % 2 ? 1 : rr(2, 12);
        bm_format = rr(2, 8);
        gl_min_texture_w = rr(1, 4); gl_min_texture_h = rr(1, 4);
        gr_screen.max_bitmap_w = rnd() % 2 ? 2048 : rr(16, 2048);
        gr_screen.max_bitmap_h = rnd() % 2 ? 2048 : rr(16, 2048);
        rec_alloc_result = VK_SUCCESS;
        memset(&rec_image, 0, sizeof rec_image);
        int bm = 100 + i % 50;
        vk_entries[bm].bitmap = -1;
        vk_entries[bm].used = 0;
        vk_entries[bm].tex = vk_texture();
        vk_entries[bm].tex.slot = -1;
        vk_entries[bm].tex.mem.block = -1;
        vk_bound_bitmap[0] = -1;
        float us = 0, vsc = 0;
        vk_gr_opengl_tcache_set(bm, &us, &vsc, 0);
        int o[5];
        rs_vkb_tex(bm_w, bm_h, bm_levels, gl_min_texture_w, gl_min_texture_h, gr_screen.max_bitmap_w, gr_screen.max_bitmap_h, o);
        float ru = (float)bm_w / (float)o[0], rv = (float)bm_h / (float)o[1];
        n_checks++;
        CHECK(rec_image.extent.width == (uint32_t)o[0] && rec_image.extent.height == (uint32_t)o[1] && rec_image.mipLevels == (uint32_t)o[3] &&
              feq(us, ru) && feq(vsc, rv), "texture %d x %d, %d levels (min %d %d, max %d %d): C++ %u x %u %u levels, Rust %d x %d %d levels",
              bm_w, bm_h, bm_levels, gl_min_texture_w, gl_min_texture_h, gr_screen.max_bitmap_w, gr_screen.max_bitmap_h,
              rec_image.extent.width, rec_image.extent.height, rec_image.mipLevels, o[0], o[1], o[3]);
        // free it at once (the slot and the memory come back through the garbage list)
        vk_entries[bm].used = 0;
        vk_gr_opengl_tcache_free(bm);
        vk_tcache_frame_done(-1);
    }
}

static void test_free_list(int n)
{
    // One block of 1 MB: the C++ vk_block_free_insert / vk_mem_alloc (a new block refused) against free_insert / block_take.
    static RsRange rl[4096];
    for (int round = 0; round < n; round++) {
        for (int b = 0; b < vk_block_count; b++) free(vk_blocks[b].free_list);
        memset(vk_blocks, 0, sizeof vk_blocks);
        vk_block_count = 1;
        vk_block_free_insert(&vk_blocks[0], 0, 1 << 20);
        int rc = 0;
        rs_vkb_free_op(rl, &rc, 4096, 0, 0, 1 << 20);
        rec_alloc_result = VK_ERROR_OUT_OF_DEVICE_MEMORY;
        vk_alloc live[256]; int nlive = 0;
        for (int step = 0; step < 300; step++) {
            if (nlive < 256 && (nlive == 0 || rnd() % 3)) {
                VkMemoryRequirements req = {};
                req.size = (VkDeviceSize)rr(1, 64) * (rnd() % 2 ? 256 : 100);
                req.alignment = (VkDeviceSize)1 << rr(0, 10);
                req.memoryTypeBits = 1;
                vk_alloc a = { -1, 0, 0 };
                bool ok = vk_mem_alloc(&req, &a);
                int64_t r = rs_vkb_free_op(rl, &rc, 4096, 1, req.size, req.alignment);
                n_checks++;
                CHECK(ok == (r >= 0) && (!ok || (int64_t)a.offset == r), "alloc %llu align %llu: C++ %d at %llu, Rust %lld",
                      (unsigned long long)req.size, (unsigned long long)req.alignment, ok, (unsigned long long)a.offset, (long long)r);
                if (ok) live[nlive++] = a;
            } else {
                int k = rr(0, nlive - 1);
                vk_mem_free(&live[k]);
                rs_vkb_free_op(rl, &rc, 4096, 0, live[k].offset, live[k].size);
                live[k] = live[--nlive];
            }
            bool same = rc == vk_blocks[0].free_count;
            for (int q = 0; same && q < rc; q++)
                same = rl[q].offset == vk_blocks[0].free_list[q].offset && rl[q].size == vk_blocks[0].free_list[q].size;
            CHECK(same, "free list after step %d: C++ %d ranges, Rust %d", step, vk_blocks[0].free_count, rc);
            if (!same) break;
        }
    }
}

static void test_pipelines(int)
{
    rec_pipes = 0;
    vk_create_pipelines();
    n_checks++;
    CHECK(rec_pipes == VK_BLEND_PAIRS * 2, "%d pipelines", rec_pipes);
    for (int i = 0; i < rec_pipes; i++) {
        int f[4];
        rs_vkb_blend(i / 2, blend_fault, f);
        const VkPipelineColorBlendAttachmentState &a = rec_blend[i];
        CHECK(a.srcColorBlendFactor == f[0] && a.dstColorBlendFactor == f[1] && a.srcAlphaBlendFactor == f[2] && a.dstAlphaBlendFactor == f[3] &&
              a.blendEnable && rec_topo[i] == (i % 2 ? VK_PRIMITIVE_TOPOLOGY_LINE_LIST : VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST),
              "pipeline %d: C++ %d %d %d %d, Rust %d %d %d %d", i, a.srcColorBlendFactor, a.dstColorBlendFactor, a.srcAlphaBlendFactor,
              a.dstAlphaBlendFactor, f[0], f[1], f[2], f[3]);
    }
}

static void test_renumber(int n)
{
    static uint32_t stamp[65536];
    static uint16_t slot[65536], out[LEVELRENDER_MAX_INDICES], first[LEVELRENDER_MAX_INDICES];
    uint32_t gen = 0;
    for (int i = 0; i < LEVELRENDER_MAX_POLY_VERTS; i++) {
        levelrender_gl_vertex_array[i].x = rf_any(); levelrender_gl_vertex_array[i].y = rf_any(); levelrender_gl_vertex_array[i].z = rf(0, 1);
        for (int c = 0; c < 4; c++) { levelrender_gl_color_array[i][c] = rnd(); levelrender_gl_texcoords0[i][c] = rf_any(); }
    }
    for (int i = 0; i < n; i++) {
        int cnt = rr(1, 3000) * 3, range = rr(3, LEVELRENDER_MAX_POLY_VERTS);
        for (int k = 0; k < cnt; k++) levelrender_gl_indices[k] = (ushort)rr(0, range - 1);
        vk_frames[0].vertex_used = vk_frames[0].index_used = 0;
        vk_level_draw_elements(levelrender_gl_indices, cnt, false);
        if (++gen == 0) gen = 1;
        int nv = rs_vkb_renumber(levelrender_gl_indices, cnt, stamp, slot, gen, out, first);
        const ushort *ci = (const ushort *)((ubyte *)vk_frames[0].indices.mapped + rec_ioff);
        bool same = rec_idx_count == (uint32_t)cnt && memcmp(ci, out, (size_t)cnt * 2) == 0;
        for (int s = 0; same && s < nv; s++) {
            const vk_vertex *o = ring_vertex(s);
            int e = first[s];
            same = feq(o->x, levelrender_gl_vertex_array[e].x) && o->color == rs_vkb_pack(levelrender_gl_color_array[e]) &&
                   memcmp(o->uv0, levelrender_gl_texcoords0[e], 16) == 0;
        }
        n_checks++;
        CHECK(same, "draw elements of %d indices over %d vertices: %d distinct", cnt, range, nv);
    }
}

int main(int argc, char **argv)
{
    rng = argc > 1 ? strtoull(argv[1], NULL, 10) * 0x9E3779B97F4A7C15ull + 1 : 1;
    int n = argc > 2 ? atoi(argv[2]) : 2000;
    int mutant = argc > 3 ? atoi(argv[3]) : 0;
    blend_fault = argc > 4 ? atoi(argv[4]) : 0;
    rs_vkb_mutant(mutant);
    vkCmdSetViewport = r_viewport; vkCmdSetScissor = r_scissor; vkCmdPushConstants = r_push; vkCmdBindVertexBuffers = r_bindv;
    vkCmdBindIndexBuffer = r_bindi; vkCmdDraw = r_draw; vkCmdDrawIndexed = r_drawi; vkCmdBindPipeline = r_nop_pipe;
    vkCmdSetPrimitiveTopology = r_nop_topo; vkCmdSetDepthTestEnable = r_nop_b32; vkCmdSetDepthWriteEnable = r_nop_b32;
    vkCmdSetDepthCompareOp = r_nop_cmp; vkCreateImage = r_create_image; vkGetImageMemoryRequirements = r_image_req;
    vkAllocateMemory = r_alloc; vkBindImageMemory = r_bind_image; vkCreateImageView = r_create_view; vkUpdateDescriptorSets = r_update;
    vkCreateShaderModule = r_shader; vkDestroyShaderModule = r_destroy_shader; vkCreateGraphicsPipelines = r_pipes;
    vkCmdPipelineBarrier2 = r_barrier; vkCmdCopyBufferToImage = r_copy; vkDestroyImage = r_destroy_image; vkDestroyImageView = r_destroy_view;
    vk_create_buffer(8 << 20, 0, true, &vk_frames[0].vertices);
    vk_create_buffer(1 << 20, 0, true, &vk_frames[0].indices);
    vkc.gpu_props.limits.maxImageDimension2D = 16384;
    vk_gr_opengl_texture_init();
    vk_tcache_init();
    memset(&vs, 0, sizeof vs);
    vs.depth_op = VK_COMPARE_OP_LESS_OR_EQUAL;
    struct { const char *name; void (*f)(int); int n; } tests[] = {
        { "pipelines", test_pipelines, 1 }, { "mode", test_mode, n * 5 }, { "viewport", test_viewport, n * 5 }, { "draw", test_draw, n * 2 },
        { "tmapper", test_tmapper, n / 2 }, { "bitmap", test_bitmap, n }, { "readback", test_readback, n / 20 + 1 },
        { "textures", test_textures, n / 4 + 1 }, { "free list", test_free_list, n / 50 + 1 }, { "renumber", test_renumber, n / 20 + 1 },
    };
    int total_fails = 0;
    for (auto &t : tests) {
        fails = 0; n_checks = 0;
        t.f(t.n);
        printf("%s: %d checks, %s\n", t.name, n_checks, fails ? "DIFFERENT" : "same");
        total_fails += fails;
    }
    printf(total_fails ? "differences: %d\n" : "all the same\n", total_fails);
    return total_fails ? 1 : 0;
}
