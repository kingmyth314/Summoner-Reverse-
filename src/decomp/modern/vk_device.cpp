// vk_device.cpp - the Vulkan back end's device and frame (rung L4, docs/future/vulkan-renderer.md). Not original
// source. 64-bit MODERN_BUILD only. See modern/vk_internal.h for the units.
//
// Vulkan 1.3 (dynamic rendering, synchronization2, extended dynamic state) with descriptor indexing from 1.2. The
// game's frame is drawn straight into the swapchain image, mapped into the window as modern/display.cpp maps the
// OpenGL viewport. One command buffer per frame; texture uploads and read-backs inside a frame suspend the rendering
// pass, record their copy and resume it, so they are ordered with the draws as under OpenGL.
//
// Settings (summonerfix.ini): [Display] Renderer=Vulkan selects this back end; [Display] VulkanPresent = Auto (the
// default: the game's vsync setting), Fifo, Mailbox or Immediate; [Display] RenderScale (0.5-2, default 1) draws the
// game at that multiple of the window's size and scales it into the window (modern/vk_post.cpp); [Display]
// Antialiasing (2, 4, 8; 2026-11-10) draws into a multisampled image that each rendering pass resolves into the target;
// [Display] Mode=Exclusive (2026-11-10) adds VK_EXT_full_screen_exclusive where the driver offers it (the display mode
// itself is modern/display.cpp's); [Debug] VulkanValidation=1 loads the Khronos validation layer (the Vulkan SDK) and
// logs its messages to summonerfix.log.

// Round 14 stage 2 (vk_a, 2026-12-22): under RUST_HOST_VK_DEVICE this file is the C++ host behind [Debug] RustHost=0, its
// public functions renamed cpp_* (vk_device_cnames.h); the shared state and the function pointers are then defined by the
// Rust (src/rust/pathfinding/src/host_vk_device/), and vk_log by the glue (modern/rust_host_vk_device.cpp). Under
// RUST_HOST_VK_DEVICE_RETIRED (link-build --retire) the file compiles to nothing.
#include "vk_device_cnames.h"
#if defined(_WIN64) && !defined(RUST_HOST_VK_DEVICE_RETIRED)
#include <string.h>
#include <stdio.h>
#include <stdarg.h>
#include <math.h>
#include <stdlib.h>
#include "vsdk/vsdk.h"
#include "modern/modern.h"
#include "modern/vk.h"

#ifdef MODERN_VULKAN
#include "vk_internal.h"

#ifndef RUST_HOST_VK_DEVICE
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
#endif

static HMODULE vk_lib;
static PFN_vkGetInstanceProcAddr vk_get_instance_proc;
static bool vk_rendering;                      // inside vkCmdBeginRendering
static bool vk_frame_cleared;                  // the frame's first rendering pass (cleared) has begun
static bool vk_acquire_waited;                 // a submission of this frame already waited for the acquire
static bool vk_skip_frame;                     // minimised, or the swapchain could not be made: nothing is drawn
static bool vk_context_initialized;          // vk_init_context has run once (the texture cache exists)
static int vk_fse_losses;                      // full-screen exclusive lost since the window was last activated

// VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT: the next swapchain acquires again; after three losses without an
// activation in between (an overlay taking the display each time) it stays borderless until the next activation.
static void vk_fse_lost(const char *where)
{
    vkc.fse_acquired = false;
    if (++vk_fse_losses >= 3 && vkc.fse_use) {
        vkc.fse_use = false;
        vk_log("full-screen exclusive: lost at %s for the third time; borderless until the window is activated again",
               where);
    } else if (vk_fse_losses < 3) {
        vk_log("full-screen exclusive: lost at %s", where);
    }
}

static void vk_destroy_transfer();

#ifndef RUST_HOST_VK_DEVICE
vk_frame_stats vk_stats;
bool vk_timing;
#endif

double vk_now_ms()
{
    static LARGE_INTEGER freq;
    LARGE_INTEGER t;
    if (!freq.QuadPart)
        QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&t);
    return (double)t.QuadPart * 1000.0 / (double)freq.QuadPart;
}

#define VK_VERTEX_RING (8u << 20)
#define VK_INDEX_RING (2u << 20)

#ifndef RUST_HOST_VK_DEVICE   // else modern/rust_host_vk_device.cpp's, the same body (Rust cannot define a variadic)
void vk_log(const char *fmt, ...)
{
    char buf[1024];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(buf, sizeof buf - 1, fmt, ap);
    va_end(ap);
    buf[sizeof buf - 1] = 0;
    modern_log("vulkan: %s", buf);
}
#endif

static VKAPI_ATTR VkBool32 VKAPI_CALL vk_debug_callback(VkDebugUtilsMessageSeverityFlagBitsEXT severity,
                                                         VkDebugUtilsMessageTypeFlagsEXT, const
                                                         VkDebugUtilsMessengerCallbackDataEXT *data, void *)
{
    if (severity & VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT)
        vkc.validation_errors++;
    // The first 200 messages; a broken frame repeats its errors every frame.
    static int logged;
    if (logged++ < 200)
        vk_log("%s %s", severity & VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT ? "ERROR" : "warning",
               data->pMessage);
    return VK_FALSE;
}

// ---- memory ----
uint32_t vk_memory_type(uint32_t type_bits, VkMemoryPropertyFlags flags)
{
    for (uint32_t i = 0; i < vkc.mem_props.memoryTypeCount; i++)
        if ((type_bits & (1u << i)) && (vkc.mem_props.memoryTypes[i].propertyFlags & flags) == flags)
            return i;
    return UINT32_MAX;
}

bool vk_create_buffer(VkDeviceSize size, VkBufferUsageFlags usage, bool host_visible, vk_buffer *out)
{
    memset(out, 0, sizeof *out);
    VkBufferCreateInfo bi = {};
    bi.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
    bi.size = size;
    bi.usage = usage;
    bi.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    if (vkCreateBuffer(vkc.device, &bi, NULL, &out->buffer) != VK_SUCCESS)
        return false;
    VkMemoryRequirements req;
    vkGetBufferMemoryRequirements(vkc.device, out->buffer, &req);
    VkMemoryAllocateInfo ai = {};
    ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    ai.allocationSize = req.size;
    ai.memoryTypeIndex = UINT32_MAX;
    // A buffer the CPU reads back (a copy's destination) wants cached memory: reading uncached memory is slow.
    if (host_visible && (usage & VK_BUFFER_USAGE_TRANSFER_DST_BIT))
        ai.memoryTypeIndex = vk_memory_type(req.memoryTypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT |
                                            VK_MEMORY_PROPERTY_HOST_COHERENT_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT);
    if (ai.memoryTypeIndex == UINT32_MAX)
        ai.memoryTypeIndex = vk_memory_type(req.memoryTypeBits, host_visible
            ? VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
            : VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    if (ai.memoryTypeIndex == UINT32_MAX || vkAllocateMemory(vkc.device, &ai, NULL, &out->memory) != VK_SUCCESS) {
        vkDestroyBuffer(vkc.device, out->buffer, NULL);
        out->buffer = VK_NULL_HANDLE;
        return false;
    }
    vkBindBufferMemory(vkc.device, out->buffer, out->memory, 0);
    if (host_visible)
        vkMapMemory(vkc.device, out->memory, 0, VK_WHOLE_SIZE, 0, &out->mapped);
    out->size = size;
    return true;
}

void vk_destroy_buffer(vk_buffer *b)
{
    if (b->buffer)
        vkDestroyBuffer(vkc.device, b->buffer, NULL);
    if (b->memory)
        vkFreeMemory(vkc.device, b->memory, NULL);
    memset(b, 0, sizeof *b);
}

// ---- loader, instance, device ----
static bool vk_load_loader()
{
    if (!vk_lib)
        vk_lib = LoadLibraryA("vulkan-1.dll");
    if (!vk_lib) {
        vk_log("no vulkan-1.dll (the graphics driver has no Vulkan)");
        return false;
    }
    vk_get_instance_proc = (PFN_vkGetInstanceProcAddr)(void *)GetProcAddress(vk_lib, "vkGetInstanceProcAddr");
    return vk_get_instance_proc != NULL;
}

static bool vk_has_layer(const char *name)
{
    PFN_vkEnumerateInstanceLayerProperties enum_layers =
        (PFN_vkEnumerateInstanceLayerProperties)vk_get_instance_proc(NULL, "vkEnumerateInstanceLayerProperties");
    uint32_t n = 0;
    if (!enum_layers || enum_layers(&n, NULL) != VK_SUCCESS || n == 0)
        return false;
    VkLayerProperties *props = new VkLayerProperties[n];
    bool found = false;
    if (enum_layers(&n, props) == VK_SUCCESS)
        for (uint32_t i = 0; i < n && !found; i++)
            found = !strcmp(props[i].layerName, name);
    delete[] props;
    return found;
}

static bool vk_instance_caps2;                 // VK_KHR_get_surface_capabilities2 is enabled

static bool vk_has_instance_extension(const char *name)
{
    PFN_vkEnumerateInstanceExtensionProperties enum_ext = (PFN_vkEnumerateInstanceExtensionProperties)
        vk_get_instance_proc(NULL, "vkEnumerateInstanceExtensionProperties");
    uint32_t n = 0;
    if (!enum_ext || enum_ext(NULL, &n, NULL) != VK_SUCCESS || n == 0)
        return false;
    VkExtensionProperties *props = new VkExtensionProperties[n];
    bool found = false;
    if (enum_ext(NULL, &n, props) == VK_SUCCESS)
        for (uint32_t i = 0; i < n && !found; i++)
            found = !strcmp(props[i].extensionName, name);
    delete[] props;
    return found;
}

static bool vk_has_device_extension(const char *name)
{
    uint32_t n = 0;
    if (vkEnumerateDeviceExtensionProperties(vkc.gpu, NULL, &n, NULL) != VK_SUCCESS || n == 0)
        return false;
    VkExtensionProperties *props = new VkExtensionProperties[n];
    bool found = false;
    if (vkEnumerateDeviceExtensionProperties(vkc.gpu, NULL, &n, props) == VK_SUCCESS)
        for (uint32_t i = 0; i < n && !found; i++)
            found = !strcmp(props[i].extensionName, name);
    delete[] props;
    return found;
}

// The surface description VK_EXT_full_screen_exclusive takes: application controlled, on the window's monitor. The
// same chain goes into the swapchain and into the surface queries made for it.
struct vk_fse_chain {
    VkSurfaceFullScreenExclusiveInfoEXT info;
    VkSurfaceFullScreenExclusiveWin32InfoEXT win32;
};

static void vk_fse_chain_init(vk_fse_chain *c)
{
    memset(c, 0, sizeof *c);
    c->info.sType = VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT;
    c->info.fullScreenExclusive = VK_FULL_SCREEN_EXCLUSIVE_APPLICATION_CONTROLLED_EXT;
    c->info.pNext = &c->win32;
    c->win32.sType = VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO_EXT;
    c->win32.hmonitor = MonitorFromWindow(vkc.hwnd, MONITOR_DEFAULTTOPRIMARY);
}

static bool vk_create_instance()
{
    PFN_vkCreateInstance create_instance = (PFN_vkCreateInstance)vk_get_instance_proc(NULL, "vkCreateInstance");
    if (!create_instance)
        return false;
    const char *validation = "VK_LAYER_KHRONOS_validation";
    bool want_validation = modern_ini_int("Debug", "VulkanValidation", 0) != 0;
    bool use_validation = want_validation && vk_has_layer(validation);
    if (want_validation && !use_validation)
        vk_log("VulkanValidation=1 but %s is not installed (the Vulkan SDK)", validation);

    const char *extensions[4] = { VK_KHR_SURFACE_EXTENSION_NAME, VK_KHR_WIN32_SURFACE_EXTENSION_NAME };
    uint32_t n_ext = 2;
    // [Display] Mode=Exclusive: VK_EXT_full_screen_exclusive (a device extension) needs this instance extension.
    vkc.fse_wanted = modern_display_exclusive();
    vk_instance_caps2 = vkc.fse_wanted && vk_has_instance_extension(VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME);
    if (vk_instance_caps2)
        extensions[n_ext++] = VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME;
    else if (vkc.fse_wanted)
        vk_log("full-screen exclusive: the instance has no %s; staying borderless (the display mode is still set)",
               VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME);
    if (use_validation)
        extensions[n_ext++] = VK_EXT_DEBUG_UTILS_EXTENSION_NAME;
    VkApplicationInfo app = {};
    app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
    app.pApplicationName = "Summoner";
    app.pEngineName = "VSDK";
    app.apiVersion = VK_API_VERSION_1_3;
    VkInstanceCreateInfo ci = {};
    ci.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
    ci.pApplicationInfo = &app;
    ci.enabledExtensionCount = n_ext;
    ci.ppEnabledExtensionNames = extensions;
    ci.enabledLayerCount = use_validation ? 1 : 0;
    ci.ppEnabledLayerNames = &validation;
    VkResult r = create_instance(&ci, NULL, &vkc.instance);
    if (r != VK_SUCCESS) {
        vk_log("vkCreateInstance failed (%d)", (int)r);
        return false;
    }
#define VK_LOAD_INSTANCE(name) name = (PFN_##name)vk_get_instance_proc(vkc.instance, #name);
    VK_INSTANCE_FUNCS(VK_LOAD_INSTANCE)
#undef VK_LOAD_INSTANCE
    if (use_validation && vkCreateDebugUtilsMessengerEXT) {
        VkDebugUtilsMessengerCreateInfoEXT mi = {};
        mi.sType = VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT;
        mi.messageSeverity = VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
        mi.messageType = VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT | VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT |
                         VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT;
        mi.pfnUserCallback = vk_debug_callback;
        vkCreateDebugUtilsMessengerEXT(vkc.instance, &mi, NULL, &vkc.messenger);
        vk_log("validation layer on");
    }
    return true;
}

// The first GPU with Vulkan 1.3 and a queue that draws and presents to the window; a discrete GPU before others.
static bool vk_pick_gpu()
{
    uint32_t n = 0;
    vkEnumeratePhysicalDevices(vkc.instance, &n, NULL);
    VkPhysicalDevice gpus[8];
    if (n > 8)
        n = 8;
    vkEnumeratePhysicalDevices(vkc.instance, &n, gpus);
    int best = -1, best_score = -1;
    uint32_t best_family = 0;
    for (uint32_t i = 0; i < n; i++) {
        VkPhysicalDeviceProperties p;
        vkGetPhysicalDeviceProperties(gpus[i], &p);
        vk_log("GPU %u: %s, Vulkan %u.%u.%u", i, p.deviceName, VK_API_VERSION_MAJOR(p.apiVersion),
               VK_API_VERSION_MINOR(p.apiVersion), VK_API_VERSION_PATCH(p.apiVersion));
        if (p.apiVersion < VK_API_VERSION_1_3)
            continue;
        uint32_t nf = 0;
        vkGetPhysicalDeviceQueueFamilyProperties(gpus[i], &nf, NULL);
        VkQueueFamilyProperties families[16];
        if (nf > 16)
            nf = 16;
        vkGetPhysicalDeviceQueueFamilyProperties(gpus[i], &nf, families);
        for (uint32_t f = 0; f < nf; f++) {
            VkBool32 present = VK_FALSE;
            vkGetPhysicalDeviceSurfaceSupportKHR(gpus[i], f, vkc.surface, &present);
            if (!(families[f].queueFlags & VK_QUEUE_GRAPHICS_BIT) || !present)
                continue;
            int score = p.deviceType == VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU ? 2 : 1;
            if (score > best_score) {
                best = (int)i;
                best_score = score;
                best_family = f;
            }
            break;
        }
    }
    if (best < 0) {
        vk_log("no GPU with Vulkan 1.3 that can draw into the window");
        return false;
    }
    vkc.gpu = gpus[best];
    vkc.queue_family = best_family;
    vkGetPhysicalDeviceProperties(vkc.gpu, &vkc.gpu_props);
    vkGetPhysicalDeviceMemoryProperties(vkc.gpu, &vkc.mem_props);
    vk_log("using %s", vkc.gpu_props.deviceName);
    return true;
}

static bool vk_create_device()
{
    VkPhysicalDeviceVulkan12Features f12 = {};
    f12.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES;
    VkPhysicalDeviceVulkan13Features f13 = {};
    f13.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES;
    f12.pNext = &f13;
    VkPhysicalDeviceFeatures2 f = {};
    f.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2;
    f.pNext = &f12;
    vkGetPhysicalDeviceFeatures2(vkc.gpu, &f);
    if (!f13.dynamicRendering || !f13.synchronization2 || !f12.runtimeDescriptorArray ||
        !f12.descriptorBindingPartiallyBound || !f12.descriptorBindingSampledImageUpdateAfterBind ||
        !f12.descriptorBindingUpdateUnusedWhilePending) {
        vk_log("the GPU lacks a required feature (dynamic rendering, synchronization2, descriptor indexing)");
        return false;
    }
    VkPhysicalDeviceVulkan12Features e12 = {};
    e12.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES;
    e12.runtimeDescriptorArray = VK_TRUE;
    e12.descriptorBindingPartiallyBound = VK_TRUE;
    e12.descriptorBindingSampledImageUpdateAfterBind = VK_TRUE;
    e12.descriptorBindingUpdateUnusedWhilePending = VK_TRUE;
    VkPhysicalDeviceVulkan13Features e13 = {};
    e13.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES;
    e13.dynamicRendering = VK_TRUE;
    e13.synchronization2 = VK_TRUE;
    e12.pNext = &e13;
    VkPhysicalDeviceFeatures2 enable = {};
    enable.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2;
    enable.pNext = &e12;
    enable.features.wideLines = f.features.wideLines;

    float priority = 1.0f;
    VkDeviceQueueCreateInfo qi = {};
    qi.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
    qi.queueFamilyIndex = vkc.queue_family;
    qi.queueCount = 1;
    qi.pQueuePriorities = &priority;
    const char *extensions[2] = { VK_KHR_SWAPCHAIN_EXTENSION_NAME };
    uint32_t n_ext = 1;
    // [Display] Mode=Exclusive: the extension when the driver has it and the surface supports it on this monitor.
    if (vk_instance_caps2 && vkGetPhysicalDeviceSurfaceCapabilities2KHR) {
        if (!vk_has_device_extension(VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME)) {
            vk_log("full-screen exclusive: %s not offered by this driver; staying borderless (the display mode is "
                   "still set)", VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME);
        } else {
            vk_fse_chain chain;
            vk_fse_chain_init(&chain);
            VkPhysicalDeviceSurfaceInfo2KHR si = {};
            si.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SURFACE_INFO_2_KHR;
            si.pNext = &chain.info;
            si.surface = vkc.surface;
            VkSurfaceCapabilitiesFullScreenExclusiveEXT fse = {};
            fse.sType = VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_FULL_SCREEN_EXCLUSIVE_EXT;
            VkSurfaceCapabilities2KHR caps = {};
            caps.sType = VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_KHR;
            caps.pNext = &fse;
            if (vkGetPhysicalDeviceSurfaceCapabilities2KHR(vkc.gpu, &si, &caps) == VK_SUCCESS &&
                fse.fullScreenExclusiveSupported) {
                extensions[n_ext++] = VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME;
                vkc.fse_available = true;
            } else {
                vk_log("full-screen exclusive: the surface does not support it on this monitor; staying borderless");
            }
        }
    }
    VkDeviceCreateInfo di = {};
    di.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
    di.pNext = &enable;
    di.queueCreateInfoCount = 1;
    di.pQueueCreateInfos = &qi;
    di.enabledExtensionCount = n_ext;
    di.ppEnabledExtensionNames = extensions;
    VkResult r = vkCreateDevice(vkc.gpu, &di, NULL, &vkc.device);
    if (r != VK_SUCCESS) {
        vk_log("vkCreateDevice failed (%d)", (int)r);
        return false;
    }
#define VK_LOAD_DEVICE(name) name = (PFN_##name)vkGetDeviceProcAddr(vkc.device, #name);
    VK_DEVICE_FUNCS(VK_LOAD_DEVICE)
#undef VK_LOAD_DEVICE
    vkGetDeviceQueue(vkc.device, vkc.queue_family, 0, &vkc.queue);
    if (vkc.fse_available && (!vkAcquireFullScreenExclusiveModeEXT || !vkReleaseFullScreenExclusiveModeEXT))
        vkc.fse_available = false;
    vkc.fse_use = vkc.fse_available;
    return true;
}

// [Display] Antialiasing: 0 or 1 off, else 2, 4 or 8 samples (more is taken as 8), lowered to what the GPU offers for
// both colour and depth attachments.
static void vk_choose_samples()
{
    vkc.samples = VK_SAMPLE_COUNT_1_BIT;
    int want = modern_ini_int("Display", "Antialiasing", 0);
    if (want <= 1)
        return;
    VkSampleCountFlags offered = vkc.gpu_props.limits.framebufferColorSampleCounts &
                                 vkc.gpu_props.limits.framebufferDepthSampleCounts;
    int n = want >= 8 ? 8 : want >= 4 ? 4 : 2;
    while (n > 1 && !(offered & (VkSampleCountFlags)n))
        n /= 2;
    vkc.samples = (VkSampleCountFlagBits)n;
    vk_log("antialiasing: %d samples asked for, %d used (the GPU offers mask 0x%x)", want, n, (unsigned)offered);
}

// The multisampled image the game draws into (target_extent, vkc.samples); every rendering pass resolves it into the
// target. False when it cannot be made (the caller turns antialiasing off).
static bool vk_create_msaa_image()
{
    VkImageCreateInfo ii = {};
    ii.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
    ii.imageType = VK_IMAGE_TYPE_2D;
    ii.format = vkc.swap_format;
    ii.extent.width = vkc.target_extent.width;
    ii.extent.height = vkc.target_extent.height;
    ii.extent.depth = 1;
    ii.mipLevels = 1;
    ii.arrayLayers = 1;
    ii.samples = vkc.samples;
    ii.tiling = VK_IMAGE_TILING_OPTIMAL;
    ii.usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    if (vkCreateImage(vkc.device, &ii, NULL, &vkc.msaa_image) != VK_SUCCESS) {
        vkc.msaa_image = VK_NULL_HANDLE;
        return false;
    }
    VkMemoryRequirements req;
    vkGetImageMemoryRequirements(vkc.device, vkc.msaa_image, &req);
    VkMemoryAllocateInfo ai = {};
    ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    ai.allocationSize = req.size;
    ai.memoryTypeIndex = vk_memory_type(req.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    if (ai.memoryTypeIndex == UINT32_MAX || vkAllocateMemory(vkc.device, &ai, NULL, &vkc.msaa_memory) != VK_SUCCESS) {
        vkDestroyImage(vkc.device, vkc.msaa_image, NULL);
        vkc.msaa_image = VK_NULL_HANDLE;
        vkc.msaa_memory = VK_NULL_HANDLE;
        return false;
    }
    vkBindImageMemory(vkc.device, vkc.msaa_image, vkc.msaa_memory, 0);
    VkImageViewCreateInfo vi = {};
    vi.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
    vi.image = vkc.msaa_image;
    vi.viewType = VK_IMAGE_VIEW_TYPE_2D;
    vi.format = vkc.swap_format;
    vi.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    vi.subresourceRange.levelCount = 1;
    vi.subresourceRange.layerCount = 1;
    if (vkCreateImageView(vkc.device, &vi, NULL, &vkc.msaa_view) != VK_SUCCESS) {
        vkc.msaa_view = VK_NULL_HANDLE;
        return false;   // the image and memory go with vk_destroy_swapchain_images
    }
    return true;
}

// ---- swapchain ----
static void vk_destroy_msaa_image()
{
    if (vkc.msaa_view)
        vkDestroyImageView(vkc.device, vkc.msaa_view, NULL);
    if (vkc.msaa_image)
        vkDestroyImage(vkc.device, vkc.msaa_image, NULL);
    if (vkc.msaa_memory)
        vkFreeMemory(vkc.device, vkc.msaa_memory, NULL);
    vkc.msaa_view = VK_NULL_HANDLE;
    vkc.msaa_image = VK_NULL_HANDLE;
    vkc.msaa_memory = VK_NULL_HANDLE;
}

static void vk_destroy_swapchain_images()
{
    for (uint32_t i = 0; i < vkc.image_count; i++) {
        if (vkc.views[i])
            vkDestroyImageView(vkc.device, vkc.views[i], NULL);
        vkc.views[i] = VK_NULL_HANDLE;
    }
    if (vkc.depth_view)
        vkDestroyImageView(vkc.device, vkc.depth_view, NULL);
    if (vkc.depth_image)
        vkDestroyImage(vkc.device, vkc.depth_image, NULL);
    if (vkc.depth_memory)
        vkFreeMemory(vkc.device, vkc.depth_memory, NULL);
    vkc.depth_view = VK_NULL_HANDLE;
    vkc.depth_image = VK_NULL_HANDLE;
    vkc.depth_memory = VK_NULL_HANDLE;
    vk_destroy_msaa_image();
}

static VkImageView vk_make_view(VkImage image, VkFormat format, VkImageAspectFlags aspect)
{
    VkImageViewCreateInfo vi = {};
    vi.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
    vi.image = image;
    vi.viewType = VK_IMAGE_VIEW_TYPE_2D;
    vi.format = format;
    vi.subresourceRange.aspectMask = aspect;
    vi.subresourceRange.levelCount = 1;
    vi.subresourceRange.layerCount = 1;
    VkImageView view = VK_NULL_HANDLE;
    vkCreateImageView(vkc.device, &vi, NULL, &view);
    return view;
}

// [Display] VulkanPresent: Auto (the default) follows the game's vsync setting as the OpenGL build does: Fifo with
// [Experimental] VSync=1, else Mailbox (not capped by the display, no tearing) or, without it, Immediate. Fifo,
// Mailbox or Immediate pick one; a mode the display does not offer falls back to Fifo, which every display has.
static VkPresentModeKHR vk_choose_present_mode()
{
    char want[32];
    modern_ini_str("Display", "VulkanPresent", "Auto", want, sizeof want);
    uint32_t n = 0;
    VkPresentModeKHR modes[16];
    if (vkc.fse_use && vkGetPhysicalDeviceSurfacePresentModes2EXT) {
        // Full-screen exclusive: the modes offered for a swapchain with that surface description.
        vk_fse_chain chain;
        vk_fse_chain_init(&chain);
        VkPhysicalDeviceSurfaceInfo2KHR si = {};
        si.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SURFACE_INFO_2_KHR;
        si.pNext = &chain.info;
        si.surface = vkc.surface;
        vkGetPhysicalDeviceSurfacePresentModes2EXT(vkc.gpu, &si, &n, NULL);
        if (n > 16)
            n = 16;
        vkGetPhysicalDeviceSurfacePresentModes2EXT(vkc.gpu, &si, &n, modes);
    } else {
        vkGetPhysicalDeviceSurfacePresentModesKHR(vkc.gpu, vkc.surface, &n, NULL);
        if (n > 16)
            n = 16;
        vkGetPhysicalDeviceSurfacePresentModesKHR(vkc.gpu, vkc.surface, &n, modes);
    }
    bool has[4] = { false, false, false, false };   // immediate, mailbox, fifo, fifo relaxed
    for (uint32_t i = 0; i < n; i++)
        if ((int)modes[i] >= 0 && (int)modes[i] < 4)
            has[(int)modes[i]] = true;
    if (!_stricmp(want, "Auto")) {
        if (modern_ini_int("Experimental", "VSync", 0))
            return VK_PRESENT_MODE_FIFO_KHR;
        return has[VK_PRESENT_MODE_MAILBOX_KHR] ? VK_PRESENT_MODE_MAILBOX_KHR
             : has[VK_PRESENT_MODE_IMMEDIATE_KHR] ? VK_PRESENT_MODE_IMMEDIATE_KHR : VK_PRESENT_MODE_FIFO_KHR;
    }
    VkPresentModeKHR wanted = !_stricmp(want, "Immediate") ? VK_PRESENT_MODE_IMMEDIATE_KHR
                            : !_stricmp(want, "Mailbox")   ? VK_PRESENT_MODE_MAILBOX_KHR
                                                           : VK_PRESENT_MODE_FIFO_KHR;
    if (has[wanted])
        return wanted;
    vk_log("present mode %s is not available; using Fifo (vsync)", want);
    return VK_PRESENT_MODE_FIFO_KHR;
}

// The swapchain's format (the pipelines are made for it) and present mode, once.
static void vk_choose_surface_format()
{
    uint32_t n = 0;
    vkGetPhysicalDeviceSurfaceFormatsKHR(vkc.gpu, vkc.surface, &n, NULL);
    VkSurfaceFormatKHR formats[32];
    if (n > 32)
        n = 32;
    vkGetPhysicalDeviceSurfaceFormatsKHR(vkc.gpu, vkc.surface, &n, formats);
    vkc.swap_format = n ? formats[0].format : VK_FORMAT_B8G8R8A8_UNORM;
    // UNORM, as OpenGL's default framebuffer: the game's colours are written as they are, without sRGB encoding.
    for (uint32_t i = 0; i < n; i++)
        if (formats[i].format == VK_FORMAT_B8G8R8A8_UNORM && formats[i].colorSpace == VK_COLOR_SPACE_SRGB_NONLINEAR_KHR)
            vkc.swap_format = VK_FORMAT_B8G8R8A8_UNORM;
    vkc.present_mode = vk_choose_present_mode();
}

// (Re)creates the swapchain for the window's current client size; false while it is minimised.
static bool vk_create_swapchain()
{
    VkSurfaceCapabilitiesKHR caps;
    vkGetPhysicalDeviceSurfaceCapabilitiesKHR(vkc.gpu, vkc.surface, &caps);
    VkExtent2D extent = caps.currentExtent;
    if (extent.width == UINT32_MAX) {
        RECT rc;
        GetClientRect(vkc.hwnd, &rc);
        extent.width = (uint32_t)(rc.right - rc.left);
        extent.height = (uint32_t)(rc.bottom - rc.top);
    }
    if (extent.width == 0 || extent.height == 0)
        return false;

    // The present modes offered can differ with and without full-screen exclusive's description: chosen for each
    // swapchain (a mode offered only with it would be invalid for the borderless one made after a failed acquire).
    vkc.present_mode = vk_choose_present_mode();
    VkSwapchainKHR old = vkc.swapchain;
    VkSwapchainCreateInfoKHR si = {};
    si.sType = VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR;
    si.surface = vkc.surface;
    si.minImageCount = caps.minImageCount + 1;
    if (caps.maxImageCount && si.minImageCount > caps.maxImageCount)
        si.minImageCount = caps.maxImageCount;
    if (si.minImageCount > 8)
        si.minImageCount = 8;
    si.imageFormat = vkc.swap_format;
    si.imageColorSpace = VK_COLOR_SPACE_SRGB_NONLINEAR_KHR;
    si.imageExtent = extent;
    si.imageArrayLayers = 1;
    // Transfer source: read-backs (save thumbnails, screenshots, agent captures).
    si.imageUsage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    si.imageSharingMode = VK_SHARING_MODE_EXCLUSIVE;
    si.preTransform = caps.currentTransform;
    si.compositeAlpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
    si.presentMode = vkc.present_mode;
    si.clipped = VK_TRUE;
    si.oldSwapchain = old;
    vk_fse_chain chain;
    bool fse = vkc.fse_available && vkc.fse_use;
    if (fse) {
        vk_fse_chain_init(&chain);
        si.pNext = &chain.info;
    }
    if (old && vkc.fse_acquired) {
        VkResult rel = vkReleaseFullScreenExclusiveModeEXT(vkc.device, old);
        if (modern_host_trace_on())
            modern_host_trace("vkReleaseFullScreenExclusiveModeEXT swapchain-remake -> %d", (int)rel);
    }
    vkc.fse_acquired = false;
    VkResult r = vkCreateSwapchainKHR(vkc.device, &si, NULL, &vkc.swapchain);
    if (old) {
        vk_destroy_swapchain_images();
        vkDestroySwapchainKHR(vkc.device, old, NULL);
    }
    if (r != VK_SUCCESS) {
        vk_log("vkCreateSwapchainKHR failed (%d)", (int)r);
        vkc.swapchain = VK_NULL_HANDLE;
        if (fse) {
            vk_log("full-screen exclusive: retrying the swapchain without it");
            vkc.fse_use = false;
            return vk_create_swapchain();
        }
        return false;
    }
    if (fse) {
        // Application controlled: exclusive only once acquired. It fails when the window is not in front or does
        // not cover the monitor; the swapchain is then made again without it (the desktop presents it, borderless).
        VkResult a = vkAcquireFullScreenExclusiveModeEXT(vkc.device, vkc.swapchain);
        if (modern_host_trace_on())
            modern_host_trace("vkAcquireFullScreenExclusiveModeEXT %ux%u -> %d", extent.width, extent.height, (int)a);
        if (a == VK_SUCCESS) {
            vkc.fse_acquired = true;
            vk_log("full-screen exclusive: acquired (%ux%u)", extent.width, extent.height);
        } else {
            vk_log("full-screen exclusive: not acquired (%d); presenting borderless until the window is activated "
                   "again", (int)a);
            vkc.fse_use = false;
            return vk_create_swapchain();
        }
    }
    vkc.extent = extent;
    vkc.image_count = 0;
    vkGetSwapchainImagesKHR(vkc.device, vkc.swapchain, &vkc.image_count, NULL);
    if (vkc.image_count > 8)
        vkc.image_count = 8;
    vkGetSwapchainImagesKHR(vkc.device, vkc.swapchain, &vkc.image_count, vkc.images);
    for (uint32_t i = 0; i < vkc.image_count; i++) {
        vkc.views[i] = vk_make_view(vkc.images[i], vkc.swap_format, VK_IMAGE_ASPECT_COLOR_BIT);
        if (!vk_render_done[i]) {
            VkSemaphoreCreateInfo sci = {};
            sci.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO;
            vkCreateSemaphore(vkc.device, &sci, NULL, &vk_render_done[i]);
        }
    }

    // The scene image at a render scale, then the depth buffer at the size of what the game draws into, like the
    // colour (OpenGL's default framebuffer has both).
    if (!vk_post_resize()) {
        vk_log("the scene image for RenderScale %.2f could not be made; drawing at the window's size", vkc.render_scale);
        vkc.render_scale = 1.0f;
        vk_post_resize();
    }
    // [Display] Antialiasing: the multisampled image at the target's size. If it cannot be made (memory: 8 samples at
    // RenderScale 2 on a large screen is over a gigabyte with the depth), antialiasing is turned off for the session
    // and the pipelines made again for one sample.
    if (vkc.samples > VK_SAMPLE_COUNT_1_BIT && !vk_create_msaa_image()) {
        vk_log("antialiasing: the %d-sample image (%ux%u) could not be made; antialiasing off", (int)vkc.samples,
               vkc.target_extent.width, vkc.target_extent.height);
        vk_destroy_msaa_image();
        vkc.samples = VK_SAMPLE_COUNT_1_BIT;
        if (!vk_draw_set_samples() || !vk_post_set_samples())
            vk_log("remaking the pipelines for one sample failed");
    }
    VkImageCreateInfo ii = {};
    ii.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
    ii.imageType = VK_IMAGE_TYPE_2D;
    ii.format = vkc.depth_format;
    ii.extent.width = vkc.target_extent.width;
    ii.extent.height = vkc.target_extent.height;
    ii.extent.depth = 1;
    ii.mipLevels = 1;
    ii.arrayLayers = 1;
    ii.samples = vkc.samples;   // as many as the colour attachment the game draws into
    ii.tiling = VK_IMAGE_TILING_OPTIMAL;
    ii.usage = VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT;
    vkCreateImage(vkc.device, &ii, NULL, &vkc.depth_image);
    VkMemoryRequirements req;
    vkGetImageMemoryRequirements(vkc.device, vkc.depth_image, &req);
    VkMemoryAllocateInfo ai = {};
    ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    ai.allocationSize = req.size;
    ai.memoryTypeIndex = vk_memory_type(req.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    vkAllocateMemory(vkc.device, &ai, NULL, &vkc.depth_memory);
    vkBindImageMemory(vkc.device, vkc.depth_image, vkc.depth_memory, 0);
    vkc.depth_view = vk_make_view(vkc.depth_image, vkc.depth_format, VK_IMAGE_ASPECT_DEPTH_BIT);
    vk_log("swapchain %ux%u, %u images, present mode %d, %d sample(s)%s", extent.width, extent.height,
           vkc.image_count, (int)vkc.present_mode, (int)vkc.samples, vkc.fse_acquired ? ", full-screen exclusive" : "");
    if (vkc.scene_image)
        vk_log("scene image %ux%u (RenderScale %.2f)", vkc.target_extent.width, vkc.target_extent.height,
               vkc.render_scale);
    return true;
}

static bool vk_create_frames()
{
    for (int i = 0; i < VK_FRAMES; i++) {
        vk_frame *f = &vk_frames[i];
        VkCommandPoolCreateInfo pi = {};
        pi.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
        pi.queueFamilyIndex = vkc.queue_family;
        if (vkCreateCommandPool(vkc.device, &pi, NULL, &f->pool) != VK_SUCCESS)
            return false;
        VkCommandBufferAllocateInfo ci = {};
        ci.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
        ci.commandPool = f->pool;
        ci.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
        ci.commandBufferCount = 1;
        vkAllocateCommandBuffers(vkc.device, &ci, &f->cmd);
        VkSemaphoreCreateInfo si = {};
        si.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO;
        vkCreateSemaphore(vkc.device, &si, NULL, &f->acquired);
        VkFenceCreateInfo fi = {};
        fi.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
        fi.flags = VK_FENCE_CREATE_SIGNALED_BIT;
        vkCreateFence(vkc.device, &fi, NULL, &f->done);
        if (!vk_create_buffer(VK_VERTEX_RING, VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, true, &f->vertices) ||
            !vk_create_buffer(VK_INDEX_RING, VK_BUFFER_USAGE_INDEX_BUFFER_BIT, true, &f->indices))
            return false;
    }
    return true;
}

static VkFormat vk_choose_depth_format()
{
    // 24-bit depth without stencil (OpenGL's usual default framebuffer depth) where it exists, else 32-bit float,
    // which every GPU supports.
    const VkFormat candidates[] = { VK_FORMAT_X8_D24_UNORM_PACK32, VK_FORMAT_D32_SFLOAT };
    for (int i = 0; i < 2; i++) {
        VkFormatProperties p;
        vkGetPhysicalDeviceFormatProperties(vkc.gpu, candidates[i], &p);
        if (p.optimalTilingFeatures & VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT)
            return candidates[i];
    }
    return VK_FORMAT_D32_SFLOAT;
}

static void vk_shutdown()
{
    if (vkc.device) {
        vkDeviceWaitIdle(vkc.device);
        // A frame being recorded is abandoned: its command buffer is reset before the textures it names go.
        for (int i = 0; i < VK_FRAMES; i++)
            if (vk_frames[i].pool)
                vkResetCommandPool(vkc.device, vk_frames[i].pool, 0);
        vk_post_close();
        vk_tcache_close_all();
        vk_draw_close();
        vk_destroy_transfer();
        for (int i = 0; i < VK_FRAMES; i++) {
            vk_frame *f = &vk_frames[i];
            vk_destroy_buffer(&f->vertices);
            vk_destroy_buffer(&f->indices);
            if (f->done)
                vkDestroyFence(vkc.device, f->done, NULL);
            if (f->acquired)
                vkDestroySemaphore(vkc.device, f->acquired, NULL);
            if (f->pool)
                vkDestroyCommandPool(vkc.device, f->pool, NULL);
        }
        memset(vk_frames, 0, sizeof vk_frames);
        for (int i = 0; i < 8; i++)
            if (vk_render_done[i])
                vkDestroySemaphore(vkc.device, vk_render_done[i], NULL);
        memset(vk_render_done, 0, sizeof vk_render_done);
        vk_destroy_swapchain_images();
        if (vkc.swapchain && vkc.fse_acquired) {
            VkResult rel = vkReleaseFullScreenExclusiveModeEXT(vkc.device, vkc.swapchain);
            if (modern_host_trace_on())
                modern_host_trace("vkReleaseFullScreenExclusiveModeEXT shutdown -> %d", (int)rel);
        }
        if (vkc.swapchain)
            vkDestroySwapchainKHR(vkc.device, vkc.swapchain, NULL);
        vkDestroyDevice(vkc.device, NULL);
    }
    if (vkc.instance) {
        if (vkc.surface)
            vkDestroySurfaceKHR(vkc.instance, vkc.surface, NULL);
        if (vkc.messenger)
            vkDestroyDebugUtilsMessengerEXT(vkc.instance, vkc.messenger, NULL);
        vkDestroyInstance(vkc.instance, NULL);
    }
    memset(&vkc, 0, sizeof vkc);
    vk_context_initialized = false;
    vk_recording = false;
    vk_rendering = false;
}

bool vk_init(HWND hwnd)
{
    if (!vk_load_loader() || !vk_create_instance())
        return false;
    vk_timing = modern_ini_int("Debug", "VulkanTiming", 0) != 0;
    vkc.hwnd = hwnd;
    // [Display] RenderScale: 0.5 to 2; 1, an unreadable value or one within 1% of 1 draws into the swapchain image.
    char rs[32];
    modern_ini_str("Display", "RenderScale", "1", rs, sizeof rs);
    vkc.render_scale = (float)atof(rs);
    if (!(vkc.render_scale > 0.0f) || fabs(vkc.render_scale - 1.0f) < 0.01)
        vkc.render_scale = 1.0f;
    vkc.render_scale = vkc.render_scale < 0.5f ? 0.5f : vkc.render_scale > 2.0f ? 2.0f : vkc.render_scale;
    VkWin32SurfaceCreateInfoKHR si = {};
    si.sType = VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR;
    si.hinstance = GetModuleHandleA(NULL);
    si.hwnd = hwnd;
    if (vkCreateWin32SurfaceKHR(vkc.instance, &si, NULL, &vkc.surface) != VK_SUCCESS) {
        vk_log("vkCreateWin32SurfaceKHR failed");
        vk_shutdown();
        return false;
    }
    if (!vk_pick_gpu() || !vk_create_device()) {
        vk_shutdown();
        return false;
    }
    vkc.depth_format = vk_choose_depth_format();
    vk_choose_samples();   // before the pipelines, which are made for the sample count
    vk_choose_surface_format();
    if (!vk_create_frames() || !vk_draw_init() || !vk_tcache_init() || !vk_post_init()) {
        vk_log("setting up the frames, textures or pipelines failed");
        vk_shutdown();
        return false;
    }
    vk_create_swapchain();   // may fail while the window is minimised; vk_begin_frame retries
    return true;
}

// ---- the frame ----
void vk_image_barrier(VkCommandBuffer cmd, VkImage image, VkImageAspectFlags aspect, VkImageLayout from,
                             VkImageLayout to, VkPipelineStageFlags2 src_stage, VkAccessFlags2 src_access,
                             VkPipelineStageFlags2 dst_stage, VkAccessFlags2 dst_access)
{
    VkImageMemoryBarrier2 b = {};
    b.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2;
    b.srcStageMask = src_stage;
    b.srcAccessMask = src_access;
    b.dstStageMask = dst_stage;
    b.dstAccessMask = dst_access;
    b.oldLayout = from;
    b.newLayout = to;
    b.srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
    b.dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
    b.image = image;
    b.subresourceRange.aspectMask = aspect;
    b.subresourceRange.levelCount = 1;
    b.subresourceRange.layerCount = 1;
    VkDependencyInfo di = {};
    di.sType = VK_STRUCTURE_TYPE_DEPENDENCY_INFO;
    di.imageMemoryBarrierCount = 1;
    di.pImageMemoryBarriers = &b;
    vkCmdPipelineBarrier2(cmd, &di);
}

void vk_resume_rendering()
{
    if (!vk_recording || vk_rendering)
        return;
    vk_frame *f = &vk_frames[vk_frame_index];
    VkRenderingAttachmentInfo color = {};
    color.sType = VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO;
    color.imageView = vk_target_view();
    color.imageLayout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
    color.loadOp = vk_frame_cleared ? VK_ATTACHMENT_LOAD_OP_LOAD : VK_ATTACHMENT_LOAD_OP_CLEAR;
    color.storeOp = VK_ATTACHMENT_STORE_OP_STORE;
    color.clearValue.color.float32[3] = 1.0f;
    if (vkc.msaa_view) {
        // [Display] Antialiasing: the game draws into the multisampled image, kept across passes (load, store), and
        // each pass resolves it into the target as it ends, so a read-back, the brightness copy and the scale pass
        // find the resolved picture there.
        color.imageView = vkc.msaa_view;
        color.resolveMode = VK_RESOLVE_MODE_AVERAGE_BIT;
        color.resolveImageView = vk_target_view();
        color.resolveImageLayout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
    }
    VkRenderingAttachmentInfo depth = {};
    depth.sType = VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO;
    depth.imageView = vkc.depth_view;
    depth.imageLayout = VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL;
    depth.loadOp = vk_frame_cleared ? VK_ATTACHMENT_LOAD_OP_LOAD : VK_ATTACHMENT_LOAD_OP_CLEAR;
    depth.storeOp = VK_ATTACHMENT_STORE_OP_STORE;
    depth.clearValue.depthStencil.depth = 1.0f;
    VkRenderingInfo ri = {};
    ri.sType = VK_STRUCTURE_TYPE_RENDERING_INFO;
    ri.renderArea.extent = vkc.target_extent;
    ri.layerCount = 1;
    ri.colorAttachmentCount = 1;
    ri.pColorAttachments = &color;
    ri.pDepthAttachment = &depth;
    vkCmdBeginRendering(f->cmd, &ri);
    vk_frame_cleared = true;
    vk_rendering = true;
    vk_draw_frame_start();
}

VkImage vk_target_image()
{
    return vkc.scene_image ? vkc.scene_image : vkc.images[vk_image_index];
}

VkImageView vk_target_view()
{
    return vkc.scene_view ? vkc.scene_view : vkc.views[vk_image_index];
}

void vk_suspend_rendering()
{
    if (!vk_rendering)
        return;
    vkCmdEndRendering(vk_frames[vk_frame_index].cmd);
    vk_rendering = false;
}

static void vk_begin_cmd(vk_frame *f)
{
    VkCommandBufferBeginInfo bi = {};
    bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    vkBeginCommandBuffer(f->cmd, &bi);
}

void vk_begin_frame()
{
    if (vk_recording || !vkc.device)
        return;
    vk_skip_frame = true;
    RECT rc;
    GetClientRect(vkc.hwnd, &rc);
    if (rc.right - rc.left <= 0 || rc.bottom - rc.top <= 0)
        return;   // minimised
    if (vkc.fse_reacquire) {
        // The window is in front again (vk_window_active): a new swapchain tries full-screen exclusive again.
        vkc.fse_reacquire = false;
        vkc.fse_use = true;
        vk_fse_losses = 0;
        vkc.extent.width = 0;
    }
    if (!vkc.swapchain || (uint32_t)(rc.right - rc.left) != vkc.extent.width ||
        (uint32_t)(rc.bottom - rc.top) != vkc.extent.height) {
        vkDeviceWaitIdle(vkc.device);
        if (!vk_create_swapchain())
            return;
    }
    vk_frame *f = &vk_frames[vk_frame_index];
    double t0 = vk_timing ? vk_now_ms() : 0;
    vkWaitForFences(vkc.device, 1, &f->done, VK_TRUE, UINT64_MAX);
    double t1 = vk_timing ? vk_now_ms() : 0;
    vk_tcache_frame_done(vk_frame_index);
    VkResult r = vkAcquireNextImageKHR(vkc.device, vkc.swapchain, UINT64_MAX, f->acquired, VK_NULL_HANDLE,
                                       &vk_image_index);
    if (vk_timing) {
        vk_stats.fence_ms += t1 - t0;
        vk_stats.acquire_ms += vk_now_ms() - t1;
    }
    if (r == VK_ERROR_OUT_OF_DATE_KHR || r == VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT) {
        // Full-screen exclusive lost (another program took the display): a new swapchain tries to acquire it again
        // and goes borderless if it cannot.
        if (r == VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT)
            vk_fse_lost("acquire");
        vkDeviceWaitIdle(vkc.device);
        if (!vk_create_swapchain())
            return;
        r = vkAcquireNextImageKHR(vkc.device, vkc.swapchain, UINT64_MAX, f->acquired, VK_NULL_HANDLE,
                                  &vk_image_index);
    }
    if (r != VK_SUCCESS && r != VK_SUBOPTIMAL_KHR) {
        vk_log("vkAcquireNextImageKHR failed (%d)", (int)r);
        return;
    }
    vkResetFences(vkc.device, 1, &f->done);
    vkResetCommandPool(vkc.device, f->pool, 0);
    f->vertex_used = 0;
    f->index_used = 0;
    vk_begin_cmd(f);
    vk_image_barrier(f->cmd, vkc.images[vk_image_index], VK_IMAGE_ASPECT_COLOR_BIT, VK_IMAGE_LAYOUT_UNDEFINED,
                     VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT, 0,
                     VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT, VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT);
    // The scene image was read by the last frame's scale pass.
    if (vkc.scene_image)
        vk_image_barrier(f->cmd, vkc.scene_image, VK_IMAGE_ASPECT_COLOR_BIT, VK_IMAGE_LAYOUT_UNDEFINED,
                         VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VK_PIPELINE_STAGE_2_FRAGMENT_SHADER_BIT, 0,
                         VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT, VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT);
    // The multisampled image was drawn into and resolved by the last frame.
    if (vkc.msaa_image)
        vk_image_barrier(f->cmd, vkc.msaa_image, VK_IMAGE_ASPECT_COLOR_BIT, VK_IMAGE_LAYOUT_UNDEFINED,
                         VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT,
                         VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT, VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT,
                         VK_ACCESS_2_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT);
    vk_image_barrier(f->cmd, vkc.depth_image, VK_IMAGE_ASPECT_DEPTH_BIT, VK_IMAGE_LAYOUT_UNDEFINED,
                     VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL, VK_PIPELINE_STAGE_2_LATE_FRAGMENT_TESTS_BIT,
                     VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT, VK_PIPELINE_STAGE_2_EARLY_FRAGMENT_TESTS_BIT,
                     VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT);
    vk_skip_frame = false;
    vk_recording = true;
    vk_frame_cleared = false;
    vk_acquire_waited = false;
    vk_resume_rendering();
}

VkCommandBuffer vk_cmd()
{
    if (!vk_recording)
        vk_begin_frame();
    if (!vk_recording)
        return VK_NULL_HANDLE;   // nothing is drawn this frame (minimised)
    vk_resume_rendering();
    return vk_frames[vk_frame_index].cmd;
}

// Submits what is recorded. last: the frame's end (signals the image's render_done for the present).
static void vk_submit(bool last)
{
    vk_frame *f = &vk_frames[vk_frame_index];
    vkEndCommandBuffer(f->cmd);
    VkCommandBufferSubmitInfo cb = {};
    cb.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO;
    cb.commandBuffer = f->cmd;
    VkSemaphoreSubmitInfo wait = {};
    wait.sType = VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO;
    wait.semaphore = f->acquired;
    wait.stageMask = VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT;
    VkSemaphoreSubmitInfo signal = {};
    signal.sType = VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO;
    signal.semaphore = vk_render_done[vk_image_index];
    signal.stageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT;
    VkSubmitInfo2 si = {};
    si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO_2;
    si.waitSemaphoreInfoCount = vk_acquire_waited ? 0 : 1;
    si.pWaitSemaphoreInfos = &wait;
    si.commandBufferInfoCount = 1;
    si.pCommandBufferInfos = &cb;
    si.signalSemaphoreInfoCount = last ? 1 : 0;
    si.pSignalSemaphoreInfos = &signal;
    vkQueueSubmit2(vkc.queue, 1, &si, f->done);
    vk_acquire_waited = true;
}

// Inside a frame: submits what is recorded, waits for it, and starts recording again (read-backs, and a texture
// upload that does not fit the staging memory). The draws so far stay in the image.
void vk_wait_idle()
{
    if (!vk_recording) {
        if (vkc.device)
            vkDeviceWaitIdle(vkc.device);
        return;
    }
    double t0 = vk_now_ms();
    vk_suspend_rendering();
    vk_frame *f = &vk_frames[vk_frame_index];
    vk_submit(false);
    vkWaitForFences(vkc.device, 1, &f->done, VK_TRUE, UINT64_MAX);
    vk_stats.stalls++;
    vk_stats.stall_ms += vk_now_ms() - t0;
    vk_tcache_frame_done(-1);   // everything submitted has finished
    vkResetFences(vkc.device, 1, &f->done);
    vkResetCommandPool(vkc.device, f->pool, 0);
    f->vertex_used = 0;
    f->index_used = 0;
    vk_begin_cmd(f);
}

// ---- transfers outside the rendering pass ----
static VkCommandPool vk_transfer_pool;
static VkCommandBuffer vk_transfer_cmd;
static VkFence vk_transfer_fence;
static bool vk_transfer_own;                   // a one-time command buffer (no frame is being recorded)

VkCommandBuffer vk_begin_transfer()
{
    if (!vk_recording && !vk_skip_frame)
        vk_begin_frame();   // a frame would start with the next draw anyway
    if (vk_recording) {
        vk_suspend_rendering();
        vk_transfer_own = false;
        return vk_frames[vk_frame_index].cmd;
    }
    if (!vk_transfer_pool) {
        VkCommandPoolCreateInfo pi = {};
        pi.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
        pi.queueFamilyIndex = vkc.queue_family;
        vkCreateCommandPool(vkc.device, &pi, NULL, &vk_transfer_pool);
        VkCommandBufferAllocateInfo ci = {};
        ci.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
        ci.commandPool = vk_transfer_pool;
        ci.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
        ci.commandBufferCount = 1;
        vkAllocateCommandBuffers(vkc.device, &ci, &vk_transfer_cmd);
        VkFenceCreateInfo fi = {};
        fi.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
        vkCreateFence(vkc.device, &fi, NULL, &vk_transfer_fence);
    }
    vkResetCommandPool(vkc.device, vk_transfer_pool, 0);
    VkCommandBufferBeginInfo bi = {};
    bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    vkBeginCommandBuffer(vk_transfer_cmd, &bi);
    vk_transfer_own = true;
    return vk_transfer_cmd;
}

void vk_end_transfer()
{
    if (!vk_transfer_own)
        return;   // the frame's command buffer: the next draw resumes the rendering pass
    vkEndCommandBuffer(vk_transfer_cmd);
    VkCommandBufferSubmitInfo cb = {};
    cb.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO;
    cb.commandBuffer = vk_transfer_cmd;
    VkSubmitInfo2 si = {};
    si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO_2;
    si.commandBufferInfoCount = 1;
    si.pCommandBufferInfos = &cb;
    vkQueueSubmit2(vkc.queue, 1, &si, vk_transfer_fence);
    vkWaitForFences(vkc.device, 1, &vk_transfer_fence, VK_TRUE, UINT64_MAX);
    vkResetFences(vkc.device, 1, &vk_transfer_fence);
    vk_transfer_own = false;
}

static void vk_destroy_transfer()
{
    if (vk_transfer_fence)
        vkDestroyFence(vkc.device, vk_transfer_fence, NULL);
    if (vk_transfer_pool)
        vkDestroyCommandPool(vkc.device, vk_transfer_pool, NULL);
    vk_transfer_fence = VK_NULL_HANDLE;
    vk_transfer_pool = VK_NULL_HANDLE;
    vk_transfer_cmd = VK_NULL_HANDLE;
}

// A rectangle of the image (in the colour attachment layout, extent w_max x h_max) read back.
static void vk_read_image(VkImage image, uint32_t w_max, uint32_t h_max, int x, int y, int w, int h, ubyte *bgra)
{
    memset(bgra, 0, (size_t)w * h * 4);
    if (!vk_recording || w <= 0 || h <= 0)
        return;
    // Inside the image only; the rest stays black.
    int x0 = x < 0 ? 0 : x, y0 = y < 0 ? 0 : y;
    int x1 = x + w > (int)w_max ? (int)w_max : x + w;
    int y1 = y + h > (int)h_max ? (int)h_max : y + h;
    if (x1 <= x0 || y1 <= y0)
        return;
    vk_buffer buf;
    if (!vk_create_buffer((VkDeviceSize)(x1 - x0) * (y1 - y0) * 4, VK_BUFFER_USAGE_TRANSFER_DST_BIT, true, &buf))
        return;
    vk_suspend_rendering();
    VkCommandBuffer cmd = vk_frames[vk_frame_index].cmd;
    vk_image_barrier(cmd, image, VK_IMAGE_ASPECT_COLOR_BIT, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
                     VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT,
                     VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT, VK_PIPELINE_STAGE_2_COPY_BIT, VK_ACCESS_2_TRANSFER_READ_BIT);
    VkBufferImageCopy region = {};
    region.imageSubresource.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    region.imageSubresource.layerCount = 1;
    region.imageOffset.x = x0;
    region.imageOffset.y = y0;
    region.imageExtent.width = (uint32_t)(x1 - x0);
    region.imageExtent.height = (uint32_t)(y1 - y0);
    region.imageExtent.depth = 1;
    vkCmdCopyImageToBuffer(cmd, image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, buf.buffer, 1, &region);
    vk_image_barrier(cmd, image, VK_IMAGE_ASPECT_COLOR_BIT, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                     VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VK_PIPELINE_STAGE_2_COPY_BIT, VK_ACCESS_2_TRANSFER_READ_BIT,
                     VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT,
                     VK_ACCESS_2_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT);
    vk_wait_idle();
    // The swapchain's B, G, R, A (VK_FORMAT_B8G8R8A8_UNORM); an R, G, B, A swapchain is swapped to that order.
    bool rgba = vkc.swap_format == VK_FORMAT_R8G8B8A8_UNORM;
    const ubyte *src = (const ubyte *)buf.mapped;
    for (int row = y0; row < y1; row++)
        for (int col = x0; col < x1; col++) {
            const ubyte *s = src + ((size_t)(row - y0) * (x1 - x0) + (col - x0)) * 4;
            ubyte *d = bgra + ((size_t)(row - y) * w + (col - x)) * 4;
            d[0] = rgba ? s[2] : s[0];
            d[1] = s[1];
            d[2] = rgba ? s[0] : s[2];
            d[3] = s[3];
        }
    vk_destroy_buffer(&buf);
}

void vk_read_window(int x, int y, int w, int h, ubyte *bgra)
{
    vk_read_image(vk_target_image(), vkc.target_extent.width, vkc.target_extent.height, x, y, w, h, bgra);
}

void vk_read_swapchain(int x, int y, int w, int h, ubyte *bgra)
{
    vk_read_image(vkc.images[vk_image_index], vkc.extent.width, vkc.extent.height, x, y, w, h, bgra);
}

#ifdef FIXED_BUILD
bool modern_pix_trace_wanted();          // modern/pix_trace.cpp: [Debug] PixTrace
unsigned char *modern_pix_trace_buffer(int w, int h);
void modern_pix_trace_picture(const unsigned char *px, int w, int h, bool bottom_up, const char *renderer);
#endif

void vk_end_frame()
{
    if (!vk_recording)
        return;
    vk_post_frame(vk_frames[vk_frame_index].cmd);   // brightness, the badge (as modern_swap_buffers before a capture)
    if (modern_capture_wanted()) {
        // Agent mode's capture (modern/display.cpp) of the finished picture.
        int w = (int)vkc.extent.width, h = (int)vkc.extent.height;
        // malloc, not new: the game's operator new allocates from the current mempool and would move its next blocks.
        ubyte *pixels = (ubyte *)malloc((size_t)w * h * 4);
        if (pixels) {
            vk_read_swapchain(0, 0, w, h, pixels);
            modern_capture_bgra(pixels, w, h);
            free(pixels);
        }
    }
#ifdef FIXED_BUILD
    if (modern_pix_trace_wanted()) {
        int w = (int)vkc.extent.width, h = (int)vkc.extent.height;
        unsigned char *pixels = modern_pix_trace_buffer(w, h);
        if (pixels) {
            vk_read_swapchain(0, 0, w, h, pixels);
            modern_pix_trace_picture(pixels, w, h, false, "vk");
        }
    }
#endif
    vk_suspend_rendering();
    vk_frame *f = &vk_frames[vk_frame_index];
    vk_image_barrier(f->cmd, vkc.images[vk_image_index], VK_IMAGE_ASPECT_COLOR_BIT,
                     VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
                     VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT, VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT,
                     VK_PIPELINE_STAGE_2_NONE, 0);
    vk_submit(true);
    VkPresentInfoKHR pi = {};
    pi.sType = VK_STRUCTURE_TYPE_PRESENT_INFO_KHR;
    pi.waitSemaphoreCount = 1;
    pi.pWaitSemaphores = &vk_render_done[vk_image_index];
    pi.swapchainCount = 1;
    pi.pSwapchains = &vkc.swapchain;
    pi.pImageIndices = &vk_image_index;
    double t0 = vk_timing ? vk_now_ms() : 0;
    VkResult r = vkQueuePresentKHR(vkc.queue, &pi);
    if (vk_timing)
        vk_stats.present_ms += vk_now_ms() - t0;
    if (r == VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT)
        vk_fse_lost("present");
    if (r == VK_ERROR_OUT_OF_DATE_KHR || r == VK_SUBOPTIMAL_KHR || r == VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT)
        vkc.extent.width = 0;   // recreated at the next frame
    vk_recording = false;
    vk_frame_index = (vk_frame_index + 1) % VK_FRAMES;
    if (vk_timing) {
        static double last;
        static int logged;
        double now = vk_now_ms();
        if (last && now - last > 25.0 && logged++ < 500)
            vk_log("slow frame %.1f ms: %d textures (%u KB) in %.1f ms, %d stalls in %.1f ms; waits: fence %.1f, "
                   "acquire %.1f, present %.1f ms", now - last, vk_stats.textures,
                   (unsigned)(vk_stats.upload_bytes >> 10), vk_stats.texture_ms, vk_stats.stalls, vk_stats.stall_ms,
                   vk_stats.fence_ms, vk_stats.acquire_ms, vk_stats.present_ms);
        last = now;
        memset(&vk_stats, 0, sizeof vk_stats);
        vk_present_intervals(now);
    }
}

// Under [Debug] VulkanTiming, the time from one present to the next (the CPU's side: this driver offers no
// VK_KHR_present_wait or present timing to say when the display showed a frame), summed up every 240 frames.
// Fifo should follow the display's refresh, Mailbox and Immediate the frame-rate cap.
void vk_present_intervals(double now)
{
    enum { N = 240 };
    static double last, ms[N];
    static int n, logged;
    if (last)
        ms[n++] = now - last;
    last = now;
    if (n < N)
        return;
    n = 0;
    double sum = 0, sq = 0, lo = ms[0], hi = ms[0];
    for (int i = 0; i < N; i++) {
        sum += ms[i];
        sq += ms[i] * ms[i];
        lo = ms[i] < lo ? ms[i] : lo;
        hi = ms[i] > hi ? ms[i] : hi;
    }
    double mean = sum / N, var = sq / N - mean * mean;
    int over = 0;   // frames more than half again as long as the mean (a missed refresh or a hitch)
    for (int i = 0; i < N; i++)
        over += ms[i] > mean * 1.5;
    if (logged++ < 200)
        vk_log("present: %d frames, mode %d, %.2f ms mean (%.1f fps), sd %.2f, min %.2f, max %.2f, %d over 1.5x mean",
               N, (int)vkc.present_mode, mean, 1000.0 / mean, var > 0 ? sqrt(var) : 0.0, lo, hi, over);
}

void vk_game_to_window(float *scale, float *off_x, float *off_y)
{
    int cw, ch, ox, oy;
    double s;
    bool menu_shift;
    if (modern_display_map(&cw, &ch, &s, &ox, &oy, &menu_shift)) {
        float r = vkc.render_scale;
        *scale = (float)s * r;
        *off_x = (float)ox * r;
        *off_y = (float)oy * r;
    } else {
        *scale = 1.0f;
        *off_x = 0.0f;
        *off_y = 0.0f;
    }
}

// ---- the entry points of the frame ----
// gr_opengl_init_context: the mode reset, both stages unbound after the first time, the clip rectangle's projection,
// and the first time the texture cache. The surface stays: the game keeps its window.
void vk_init_context(HWND hwnd)
{
    vk_gr_opengl_get_current_mode()->invalidate();
    if (vk_context_initialized) {
        vk_gr_opengl_tcache_set(-1, NULL, NULL, 0);
        vk_gr_opengl_tcache_set(-1, NULL, NULL, 1);
    }
    vk_gr_opengl_set_viewport();
    if (!vk_context_initialized) {
        vk_context_initialized = true;
        vk_gr_opengl_texture_init();
    }
}

void vk_gr_init(HWND hwnd)
{
    vk_init_context(hwnd);
}

void vk_gr_opengl_close()
{
    vk_shutdown();
}

void vk_gr_opengl_flip()
{
    vk_end_frame();
    vk_gr_opengl_tcache_frame();
}

// modern/display.cpp's focus handling under [Display] Mode=Exclusive: losing the focus gives the display back at
// once (the window is minimised next); gaining it only marks the swapchain to be made again at the next frame, as the
// window may be inside a frame's recording here (WM_ACTIVATE from the game's message pump).
void vk_window_active(bool active)
{
    if (!vkc.device || !vkc.fse_available)
        return;
    if (!active) {
        if (vkc.swapchain && vkc.fse_acquired) {
            VkResult rel = vkReleaseFullScreenExclusiveModeEXT(vkc.device, vkc.swapchain);
            if (modern_host_trace_on())
                modern_host_trace("vkReleaseFullScreenExclusiveModeEXT focus-lost -> %d", (int)rel);
            vk_log("full-screen exclusive: released (focus lost)");
        }
        vkc.fse_acquired = false;
        vkc.fse_reacquire = false;
    } else {
        vkc.fse_reacquire = true;
    }
}

#else
bool vk_init(HWND hwnd)
{
    modern_log("vulkan: this exe was built without the Vulkan SDK (VULKAN_SDK); using OpenGL");
    return false;
}

void vk_window_active(bool)
{
}
#endif
#endif
