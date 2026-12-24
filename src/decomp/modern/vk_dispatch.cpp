// vk_dispatch.cpp - the OpenGL back end's entry points, sent to the Vulkan back end when it is active (rung L4,
// docs/future/vulkan-renderer.md). Not original source. 64-bit MODERN_BUILD only.
//
// vsdk/gr_opengl.cpp defines these entry points as <name>_gl (include/modern/gl_redirect.h); this unit defines the
// original names, which the game calls. Vulkan runs in GR_OPENGL's slot, so the game's dispatch is unchanged.
// The choice is made once, at the first call into the back end (gr_init's gr_opengl_init_context or
// gr_opengl_init): [Display] Renderer=Vulkan and a Vulkan device that starts, else OpenGL as before.

#if defined(_WIN64)
#include "vsdk/vsdk.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "vsdk/ca/unnamed_ca_mesh_0x50af80.h"
#include "engine/rendering/levelrender.h"
#include "modern/modern.h"
#include "modern/vk.h"

#define DECLARE_GL(ret, name, params, args) ret name##_gl params;
GL_REDIRECT_ENTRIES(DECLARE_GL)
#undef DECLARE_GL
void gr_opengl_init_context_gl(HWND hwnd);
void gr_opengl_init_gl(HWND hwnd);
void levelrender_draw_list_opengl_gl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);
void gr_opengl_render_character_mesh_gl(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                        int has_instance, int a7, int a8);

// Without the Vulkan SDK (no MODERN_VULKAN) vk_init only says so and returns false, so modern_vk_active stays false;
// the Vulkan entry points are not built then, and VK_CALL drops the calls to them (2026-11-03: a 64-bit build
// without VULKAN_SDK, as in CI, failed to link).
#ifdef MODERN_VULKAN
#define VK_CALL(call) call
#else
#define VK_CALL(call) ((void)0)
#endif

bool modern_vk_active;
static bool vk_decided;

// [Debug] GrTrace (modern/gr_trace.cpp, round 6 pilot gr_hash): each entry point below first gives its arguments to
// grt_<name>, at the outermost call only (grt_depth), so calls the back ends make into these entry points themselves
// (the OpenGL level and mesh paths call gr_opengl_set_mode / tcache_set) are not counted and both back ends hash the
// same. Off (grt_on 0), the cost is one compare a call.
#ifdef FIXED_BUILD
#define DECLARE_GRT(ret, name, params, args) void grt_##name params;
GL_REDIRECT_ENTRIES(DECLARE_GRT)
#undef DECLARE_GRT
void grt_gr_opengl_init_context(HWND hwnd);
void grt_gr_opengl_init(HWND hwnd);
void grt_levelrender_draw_list(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);
void grt_gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                         int has_instance, int a7, int a8);
extern int grt_on, grt_depth;
struct grt_scope {
    grt_scope() { grt_depth++; }
    ~grt_scope() { grt_depth--; }
};
#define GRT(call) \
    if (grt_on != 0 && grt_depth == 0) \
        call; \
    grt_scope grt_scope_;
#else
#define GRT(call)
#endif

// The first call into the back end, with the game's window: Vulkan if it is asked for and starts.
static void vk_decide(HWND hwnd)
{
    if (vk_decided)
        return;
    vk_decided = true;
    char r[32];
    modern_ini_str("Display", "Renderer", "OpenGL", r, sizeof r);
    if (_stricmp(r, "Vulkan"))
        return;
    modern_vk_active = vk_init(hwnd);
    modern_log("renderer: Vulkan %s", modern_vk_active ? "started" : "did not start; using OpenGL");
}

void gr_opengl_init_context(HWND hwnd)
{
    GRT(grt_gr_opengl_init_context(hwnd))
    vk_decide(hwnd);
    if (modern_vk_active)
        VK_CALL(vk_init_context(hwnd));
    else
        gr_opengl_init_context_gl(hwnd);
}

void gr_opengl_init(HWND hwnd)
{
    GRT(grt_gr_opengl_init(hwnd))
    vk_decide(hwnd);
    if (modern_vk_active)
        VK_CALL(vk_gr_init(hwnd));
    else
        gr_opengl_init_gl(hwnd);
}

#ifdef MODERN_VULKAN
#define DISPATCH(ret, name, params, args) \
    ret name params \
    { \
        GRT(grt_##name args) \
        if (modern_vk_active) \
            return vk_##name args; \
        return name##_gl args; \
    }
#else
#define DISPATCH(ret, name, params, args) \
    ret name params \
    { \
        GRT(grt_##name args) \
        return name##_gl args; \
    }
#endif
GL_REDIRECT_ENTRIES(DISPATCH)

void levelrender_draw_list_opengl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights)
{
    GRT(grt_levelrender_draw_list(l, alpha, num_lights, lights))
    if (modern_vk_active)
        VK_CALL(vk_levelrender_draw_list(l, alpha, num_lights, lights));
    else
        levelrender_draw_list_opengl_gl(l, alpha, num_lights, lights);
}

void gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                     int has_instance, int a7, int a8)
{
    GRT(grt_gr_opengl_render_character_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8))
    if (modern_vk_active)
        VK_CALL(vk_render_character_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8));
    else
        gr_opengl_render_character_mesh_gl(mesh, pos, orient, light, a5, has_instance, a7, a8);
}
#endif
