//! modern/vk_device.cpp in Rust: the loader, the instance and its validation messenger, the device, the swapchain (with
//! full-screen exclusive), the frames, transfers, read-backs and the frame's end. Function for function as the C++, in
//! its order; the bodies (rs_*) are called by the public wrappers in host_vk_device.rs, which pick [Debug] RustHost.
//! No `&mut` to the shared statics lives across a Vulkan or Win32 call: every access is a place expression on the
//! static (the window procedure can re-enter through vk_window_active).
#![allow(non_upper_case_globals, static_mut_refs, unused_must_use, clippy::missing_safety_doc)]


use super::sys::*;
use crate::host_vk_shared::*;
use ash::vk;
use core::ffi::{c_char, c_void, CStr};
use core::ptr::{null, null_mut};

// vk_device.cpp's file statics
static mut vk_lib: *mut c_void = null_mut();
static mut vk_get_instance_proc: Option<vk::PFN_vkGetInstanceProcAddr> = None;
static mut vk_rendering: bool = false;
static mut vk_frame_cleared: bool = false;
static mut vk_acquire_waited: bool = false;
static mut vk_skip_frame: bool = false;
static mut vk_context_initialized: bool = false;
static mut vk_fse_losses: i32 = 0;
static mut vk_instance_caps2: bool = false;
static mut vk_transfer_pool: vk::CommandPool = vk::CommandPool::null();
static mut vk_transfer_cmd: vk::CommandBuffer = vk::CommandBuffer::null();
static mut vk_transfer_fence: vk::Fence = vk::Fence::null();
static mut vk_transfer_own: bool = false;


const VK_VERTEX_RING: u64 = 8 << 20;
const VK_INDEX_RING: u64 = 2 << 20;
const UINT32_MAX: u32 = u32::MAX;

extern "system" {
    fn LoadLibraryA(name: *const c_char) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, name: *const c_char) -> *mut c_void;
    fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
    fn MonitorFromWindow(hwnd: *mut c_void, flags: u32) -> *mut c_void;
    fn GetClientRect(hwnd: *mut c_void, rc: *mut [i32; 4]) -> i32;
    fn QueryPerformanceCounter(t: *mut i64) -> i32;
    fn QueryPerformanceFrequency(f: *mut i64) -> i32;
}
const MONITOR_DEFAULTTOPRIMARY: u32 = 1;

/// The client rectangle's width and height.
unsafe fn client_size(hwnd: *mut c_void) -> (i32, i32) {
    let mut rc = [0i32; 4];
    GetClientRect(hwnd, &mut rc);
    (rc[2] - rc[0], rc[3] - rc[1])
}

unsafe fn gip(instance: vk::Instance, name: &CStr) -> vk::PFN_vkVoidFunction {
    (vk_get_instance_proc.unwrap())(instance, name.as_ptr())
}

// VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT: the next swapchain acquires again; after three losses without an
// activation in between it stays borderless until the next activation.
unsafe fn vk_fse_lost(where_: &CStr) {
    vkc.fse_acquired = false;
    vk_fse_losses += 1;
    if vk_fse_losses >= 3 && vkc.fse_use {
        vkc.fse_use = false;
        vlog!("full-screen exclusive: lost at %s for the third time; borderless until the window is activated again", where_.as_ptr());
    } else if vk_fse_losses < 3 {
        vlog!("full-screen exclusive: lost at %s", where_.as_ptr());
    }
}

static mut now_freq: i64 = 0;
pub unsafe fn rs_vk_now_ms() -> f64 {
    let mut t = 0i64;
    if now_freq == 0 {
        QueryPerformanceFrequency(&raw mut now_freq);
    }
    QueryPerformanceCounter(&mut t);
    t as f64 * 1000.0 / now_freq as f64
}

static mut dbg_logged: i32 = 0;
unsafe extern "system" fn vk_debug_callback(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT, _types: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>, _user: *mut c_void,
) -> vk::Bool32 {
    let error = severity.contains(vk::DebugUtilsMessageSeverityFlagsEXT::ERROR);
    if error {
        vkc.validation_errors += 1;
    }
    // The first 200 messages; a broken frame repeats its errors every frame.
    let l = dbg_logged;
    dbg_logged += 1;
    if l < 200 {
        let kind: &CStr = if error { c"ERROR" } else { c"warning" };
        vlog!("%s %s", kind.as_ptr(), (*data).p_message);
    }
    vk::FALSE
}

// ---- memory ----
pub unsafe fn rs_vk_memory_type(type_bits: u32, flags: vk::MemoryPropertyFlags) -> u32 {
    for i in 0..vkc.mem_props.memory_type_count {
        if (type_bits & (1u32 << i)) != 0 && (vkc.mem_props.memory_types[i as usize].property_flags & flags) == flags {
            return i;
        }
    }
    UINT32_MAX
}

pub unsafe fn rs_vk_create_buffer(size: vk::DeviceSize, usage: vk::BufferUsageFlags, host_visible: bool, out: *mut VkBufferRec) -> bool {
    *out = VkBufferRec::ZERO;
    let bi = vk::BufferCreateInfo { size, usage, sharing_mode: vk::SharingMode::EXCLUSIVE, ..Default::default() };
    if vkf!(vkCreateBuffer)(vkc.device, &bi, null(), &raw mut (*out).buffer) != vk::Result::SUCCESS {
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetBufferMemoryRequirements)(vkc.device, (*out).buffer, &mut req);
    let mut ai = vk::MemoryAllocateInfo { allocation_size: req.size, memory_type_index: UINT32_MAX, ..Default::default() };
    // A buffer the CPU reads back (a copy's destination) wants cached memory: reading uncached memory is slow.
    if host_visible && usage.contains(vk::BufferUsageFlags::TRANSFER_DST) {
        ai.memory_type_index = rs_vk_memory_type(
            req.memory_type_bits,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_CACHED,
        );
    }
    if ai.memory_type_index == UINT32_MAX {
        ai.memory_type_index = rs_vk_memory_type(
            req.memory_type_bits,
            if host_visible {
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT
            } else {
                vk::MemoryPropertyFlags::DEVICE_LOCAL
            },
        );
    }
    if ai.memory_type_index == UINT32_MAX || vkf!(vkAllocateMemory)(vkc.device, &ai, null(), &raw mut (*out).memory) != vk::Result::SUCCESS {
        vkf!(vkDestroyBuffer)(vkc.device, (*out).buffer, null());
        (*out).buffer = vk::Buffer::null();
        return false;
    }
    vkf!(vkBindBufferMemory)(vkc.device, (*out).buffer, (*out).memory, 0);
    if host_visible {
        vkf!(vkMapMemory)(vkc.device, (*out).memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty(), &raw mut (*out).mapped);
    }
    (*out).size = size;
    true
}

pub unsafe fn rs_vk_destroy_buffer(b: *mut VkBufferRec) {
    if (*b).buffer != vk::Buffer::null() {
        vkf!(vkDestroyBuffer)(vkc.device, (*b).buffer, null());
    }
    if (*b).memory != vk::DeviceMemory::null() {
        vkf!(vkFreeMemory)(vkc.device, (*b).memory, null());
    }
    *b = VkBufferRec::ZERO;
}

// ---- loader, instance, device ----
unsafe fn vk_load_loader() -> bool {
    if vk_lib.is_null() {
        vk_lib = LoadLibraryA(c"vulkan-1.dll".as_ptr());
    }
    if vk_lib.is_null() {
        vlog!("no vulkan-1.dll (the graphics driver has no Vulkan)");
        return false;
    }
    let p = GetProcAddress(vk_lib, c"vkGetInstanceProcAddr".as_ptr());
    vk_get_instance_proc = core::mem::transmute::<*mut c_void, Option<vk::PFN_vkGetInstanceProcAddr>>(p);
    vk_get_instance_proc.is_some()
}

/// The name fields of Vulkan's property structs: equal to `name`?
unsafe fn name_is(field: &[c_char], name: &CStr) -> bool {
    strcmp(field.as_ptr(), name.as_ptr()) == 0
}

unsafe fn vk_has_layer(name: &CStr) -> bool {
    let f = gip(vk::Instance::null(), c"vkEnumerateInstanceLayerProperties");
    let enum_layers: Option<vk::PFN_vkEnumerateInstanceLayerProperties> = core::mem::transmute(f);
    let mut n = 0u32;
    let Some(enum_layers) = enum_layers else { return false };
    if enum_layers(&mut n, null_mut()) != vk::Result::SUCCESS || n == 0 {
        return false;
    }
    let props = malloc(n as usize * core::mem::size_of::<vk::LayerProperties>()) as *mut vk::LayerProperties;
    if props.is_null() {
        return false;
    }
    let mut found = false;
    if enum_layers(&mut n, props) == vk::Result::SUCCESS {
        let mut i = 0;
        while i < n && !found {
            found = name_is(&(*props.add(i as usize)).layer_name, name);
            i += 1;
        }
    }
    free(props as *mut c_void);
    found
}

unsafe fn vk_has_instance_extension(name: &CStr) -> bool {
    let f = gip(vk::Instance::null(), c"vkEnumerateInstanceExtensionProperties");
    let enum_ext: Option<vk::PFN_vkEnumerateInstanceExtensionProperties> = core::mem::transmute(f);
    let mut n = 0u32;
    let Some(enum_ext) = enum_ext else { return false };
    if enum_ext(null(), &mut n, null_mut()) != vk::Result::SUCCESS || n == 0 {
        return false;
    }
    let props = malloc(n as usize * core::mem::size_of::<vk::ExtensionProperties>()) as *mut vk::ExtensionProperties;
    if props.is_null() {
        return false;
    }
    let mut found = false;
    if enum_ext(null(), &mut n, props) == vk::Result::SUCCESS {
        let mut i = 0;
        while i < n && !found {
            found = name_is(&(*props.add(i as usize)).extension_name, name);
            i += 1;
        }
    }
    free(props as *mut c_void);
    found
}

unsafe fn vk_has_device_extension(name: &CStr) -> bool {
    let mut n = 0u32;
    if vkf!(vkEnumerateDeviceExtensionProperties)(vkc.gpu, null(), &mut n, null_mut()) != vk::Result::SUCCESS || n == 0 {
        return false;
    }
    let props = malloc(n as usize * core::mem::size_of::<vk::ExtensionProperties>()) as *mut vk::ExtensionProperties;
    if props.is_null() {
        return false;
    }
    let mut found = false;
    if vkf!(vkEnumerateDeviceExtensionProperties)(vkc.gpu, null(), &mut n, props) == vk::Result::SUCCESS {
        let mut i = 0;
        while i < n && !found {
            found = name_is(&(*props.add(i as usize)).extension_name, name);
            i += 1;
        }
    }
    free(props as *mut c_void);
    found
}

/// The surface description VK_EXT_full_screen_exclusive takes: application controlled, on the window's monitor. The
/// same chain goes into the swapchain and into the surface queries made for it. Filled in place (it points into itself).
#[repr(C)]
struct FseChain {
    info: vk::SurfaceFullScreenExclusiveInfoEXT<'static>,
    win32: vk::SurfaceFullScreenExclusiveWin32InfoEXT<'static>,
}

unsafe fn vk_fse_chain_init(c: *mut FseChain) {
    core::ptr::write_bytes(c, 0, 1);
    (*c).info.s_type = vk::StructureType::SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT;
    (*c).info.full_screen_exclusive = vk::FullScreenExclusiveEXT::APPLICATION_CONTROLLED;
    (*c).info.p_next = &raw mut (*c).win32 as *mut c_void;
    (*c).win32.s_type = vk::StructureType::SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO_EXT;
    (*c).win32.hmonitor = MonitorFromWindow(vkc.hwnd, MONITOR_DEFAULTTOPRIMARY) as vk::HMONITOR;
}

unsafe fn vk_create_instance() -> bool {
    let f = gip(vk::Instance::null(), c"vkCreateInstance");
    let create_instance: Option<vk::PFN_vkCreateInstance> = core::mem::transmute(f);
    let Some(create_instance) = create_instance else { return false };
    let validation: *const c_char = c"VK_LAYER_KHRONOS_validation".as_ptr();
    let want_validation = ini_int(c"Debug", c"VulkanValidation", 0) != 0;
    let use_validation = want_validation && vk_has_layer(c"VK_LAYER_KHRONOS_validation");
    if want_validation && !use_validation {
        vlog!("VulkanValidation=1 but %s is not installed (the Vulkan SDK)", validation);
    }

    let mut extensions: [*const c_char; 4] = [c"VK_KHR_surface".as_ptr(), c"VK_KHR_win32_surface".as_ptr(), null(), null()];
    let mut n_ext = 2usize;
    // [Display] Mode=Exclusive: VK_EXT_full_screen_exclusive (a device extension) needs this instance extension.
    vkc.fse_wanted = vkh_display_exclusive() != 0;
    vk_instance_caps2 = vkc.fse_wanted && vk_has_instance_extension(c"VK_KHR_get_surface_capabilities2");
    if vk_instance_caps2 {
        extensions[n_ext] = c"VK_KHR_get_surface_capabilities2".as_ptr();
        n_ext += 1;
    } else if vkc.fse_wanted {
        vlog!(
            "full-screen exclusive: the instance has no %s; staying borderless (the display mode is still set)",
            c"VK_KHR_get_surface_capabilities2".as_ptr()
        );
    }
    if use_validation {
        extensions[n_ext] = c"VK_EXT_debug_utils".as_ptr();
        n_ext += 1;
    }
    let app = vk::ApplicationInfo {
        p_application_name: c"Summoner".as_ptr(),
        p_engine_name: c"VSDK".as_ptr(),
        api_version: vk::API_VERSION_1_3,
        ..Default::default()
    };
    let ci = vk::InstanceCreateInfo {
        p_application_info: &app,
        enabled_extension_count: n_ext as u32,
        pp_enabled_extension_names: extensions.as_ptr(),
        enabled_layer_count: if use_validation { 1 } else { 0 },
        pp_enabled_layer_names: &validation,
        ..Default::default()
    };
    let r = create_instance(&ci, null(), &raw mut vkc.instance);
    if r != vk::Result::SUCCESS {
        vlog!("vkCreateInstance failed (%d)", r.as_raw());
        return false;
    }
    load_instance_funcs();
    if use_validation && vkCreateDebugUtilsMessengerEXT.is_some() {
        let mi = vk::DebugUtilsMessengerCreateInfoEXT {
            message_severity: vk::DebugUtilsMessageSeverityFlagsEXT::WARNING | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
            message_type: vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
                | vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
            pfn_user_callback: Some(vk_debug_callback),
            ..Default::default()
        };
        vkf!(vkCreateDebugUtilsMessengerEXT)(vkc.instance, &mi, null(), &raw mut vkc.messenger);
        vlog!("validation layer on");
    }
    true
}

/// VK_LOAD_INSTANCE: every instance function through vkGetInstanceProcAddr (a missing one stays null, as in the C++).
unsafe fn load_instance_funcs() {
    macro_rules! l {
        (i, $n:ident, $t:ident) => {
            $n = core::mem::transmute::<vk::PFN_vkVoidFunction, Option<vk::$t>>(gip(
                vkc.instance,
                CStr::from_bytes_with_nul_unchecked(concat!(stringify!($n), "\0").as_bytes()),
            ));
        };
        (d, $n:ident, $t:ident) => {};
    }
    for_each_vk_func!(l);
}

/// VK_LOAD_DEVICE: every device function through vkGetDeviceProcAddr.
unsafe fn load_device_funcs() {
    let gdp = vkf!(vkGetDeviceProcAddr);
    macro_rules! l {
        (i, $n:ident, $t:ident) => {};
        (d, $n:ident, $t:ident) => {
            $n = core::mem::transmute::<vk::PFN_vkVoidFunction, Option<vk::$t>>(gdp(
                vkc.device,
                concat!(stringify!($n), "\0").as_ptr() as *const c_char,
            ));
        };
    }
    for_each_vk_func!(l);
}

// [Display] GraphicsCard, else the first GPU with Vulkan 1.3 and a queue that draws and presents to the window; a discrete GPU before others.
unsafe fn vk_pick_gpu() -> bool {
    let mut n = 0u32;
    vkf!(vkEnumeratePhysicalDevices)(vkc.instance, &mut n, null_mut());
    let mut gpus = [vk::PhysicalDevice::null(); 8];
    if n > 8 {
        n = 8;
    }
    vkf!(vkEnumeratePhysicalDevices)(vkc.instance, &mut n, gpus.as_mut_ptr());
    let mut cards = alloc::vec::Vec::new();
    let mut queues = [0u32; 8];
    for i in 0..n {
        let mut p: vk::PhysicalDeviceProperties = core::mem::zeroed();
        vkf!(vkGetPhysicalDeviceProperties)(gpus[i as usize], &mut p);
        vlog!(
            "GPU %u: %s, Vulkan %u.%u.%u",
            i,
            p.device_name.as_ptr(),
            vk::api_version_major(p.api_version),
            vk::api_version_minor(p.api_version),
            vk::api_version_patch(p.api_version)
        );
        cards.push(crate::graphics_cards::Candidate {
            name: CStr::from_ptr(p.device_name.as_ptr()).to_string_lossy().into_owned(),
            usable: false,
            separate: p.device_type == vk::PhysicalDeviceType::DISCRETE_GPU,
        });
        if p.api_version < vk::API_VERSION_1_3 {
            continue;
        }
        let mut nf = 0u32;
        vkf!(vkGetPhysicalDeviceQueueFamilyProperties)(gpus[i as usize], &mut nf, null_mut());
        let mut families: [vk::QueueFamilyProperties; 16] = core::mem::zeroed();
        if nf > 16 {
            nf = 16;
        }
        vkf!(vkGetPhysicalDeviceQueueFamilyProperties)(gpus[i as usize], &mut nf, families.as_mut_ptr());
        for f in 0..nf {
            let mut present: vk::Bool32 = vk::FALSE;
            vkf!(vkGetPhysicalDeviceSurfaceSupportKHR)(gpus[i as usize], f, vkc.surface, &mut present);
            if !families[f as usize].queue_flags.contains(vk::QueueFlags::GRAPHICS) || present == 0 {
                continue;
            }
            cards[i as usize].usable = true;
            queues[i as usize] = f;
            break;
        }
    }
    let mut wanted = [0 as c_char; 256];
    vkh_ini_str(c"Display".as_ptr(), c"GraphicsCard".as_ptr(), c"".as_ptr(), wanted.as_mut_ptr(), 256);
    let (best, wish) = crate::graphics_cards::choose(&cards, &CStr::from_ptr(wanted.as_ptr()).to_string_lossy());
    match wish {
        crate::graphics_cards::Wish::Unknown => vlog!("[Display] GraphicsCard=%s: there is no such card here; Automatic is used", wanted.as_ptr()),
        crate::graphics_cards::Wish::Unusable => vlog!("[Display] GraphicsCard=%s: this card cannot run the game with Vulkan; Automatic is used", wanted.as_ptr()),
        _ => {}
    }
    let Some(best) = best else {
        vlog!("no GPU with Vulkan 1.3 that can draw into the window");
        return false;
    };
    vkc.gpu = gpus[best];
    vkc.queue_family = queues[best];
    vkf!(vkGetPhysicalDeviceProperties)(vkc.gpu, &raw mut vkc.gpu_props);
    vkf!(vkGetPhysicalDeviceMemoryProperties)(vkc.gpu, &raw mut vkc.mem_props);
    vlog!("using %s", vkc.gpu_props.device_name.as_ptr());
    true
}

/// `-report` (report/probe.rs): the way to a working device as the game goes it, without a swapchain, and what the driver calls itself.
pub unsafe fn probe(hwnd: *mut c_void) -> bool {
    if !vk_load_loader() || !vk_create_instance() {
        return false;
    }
    let si = vk::Win32SurfaceCreateInfoKHR { hinstance: GetModuleHandleA(null()) as vk::HINSTANCE, hwnd: hwnd as vk::HWND, ..Default::default() };
    if vkf!(vkCreateWin32SurfaceKHR)(vkc.instance, &si, null(), &raw mut vkc.surface) != vk::Result::SUCCESS {
        vlog!("vkCreateWin32SurfaceKHR failed");
        return false;
    }
    if !vk_pick_gpu() {
        return false;
    }
    let mut driver = vk::PhysicalDeviceDriverProperties::default();
    let mut p = vk::PhysicalDeviceProperties2 { p_next: &mut driver as *mut _ as *mut c_void, ..Default::default() };
    let f = gip(vkc.instance, c"vkGetPhysicalDeviceProperties2");
    if let Some(f) = core::mem::transmute::<vk::PFN_vkVoidFunction, Option<vk::PFN_vkGetPhysicalDeviceProperties2>>(f) {
        f(vkc.gpu, &mut p);
        vlog!("driver %s %s", driver.driver_name.as_ptr(), driver.driver_info.as_ptr());
    }
    vk_create_device()
}

static mut vk_max_anisotropy: i32 = 0; // the card's largest anisotropic filter; 0: it has none
/// [Display] AnisotropicFilter as used now.
pub unsafe fn anisotropy() -> i32 {
    crate::texture_filter::capped(crate::texture_filter::in_use(), vk_max_anisotropy)
}

unsafe fn vk_create_device() -> bool {
    let mut f13 = vk::PhysicalDeviceVulkan13Features::default();
    let mut f12 = vk::PhysicalDeviceVulkan12Features::default();
    f12.p_next = &mut f13 as *mut _ as *mut c_void;
    let mut f = vk::PhysicalDeviceFeatures2::default();
    f.p_next = &mut f12 as *mut _ as *mut c_void;
    vkf!(vkGetPhysicalDeviceFeatures2)(vkc.gpu, &mut f);
    if f13.dynamic_rendering == 0
        || f13.synchronization2 == 0
        || f12.runtime_descriptor_array == 0
        || f12.descriptor_binding_partially_bound == 0
        || f12.descriptor_binding_sampled_image_update_after_bind == 0
        || f12.descriptor_binding_update_unused_while_pending == 0
    {
        vlog!("the GPU lacks a required feature (dynamic rendering, synchronization2, descriptor indexing)");
        return false;
    }
    let mut e13 = vk::PhysicalDeviceVulkan13Features { dynamic_rendering: vk::TRUE, synchronization2: vk::TRUE, ..Default::default() };
    let mut e12 = vk::PhysicalDeviceVulkan12Features {
        runtime_descriptor_array: vk::TRUE,
        descriptor_binding_partially_bound: vk::TRUE,
        descriptor_binding_sampled_image_update_after_bind: vk::TRUE,
        descriptor_binding_update_unused_while_pending: vk::TRUE,
        ..Default::default()
    };
    e12.p_next = &mut e13 as *mut _ as *mut c_void;
    let mut enable = vk::PhysicalDeviceFeatures2::default();
    enable.p_next = &mut e12 as *mut _ as *mut c_void;
    enable.features.wide_lines = f.features.wide_lines;
    // [Display] AnisotropicFilter, and Shadows=Real with Antialiasing: asked for even when they are off, for they can be switched on in play (round 22).
    enable.features.sampler_anisotropy = f.features.sampler_anisotropy;
    enable.features.sample_rate_shading = f.features.sample_rate_shading;
    vk_max_anisotropy = if f.features.sampler_anisotropy != 0 { vkc.gpu_props.limits.max_sampler_anisotropy as i32 } else { 0 };
    let want = crate::texture_filter::wanted();
    if want > 0 {
        crate::texture_filter::report("vulkan", want, vk_max_anisotropy);
    }

    let priority = 1.0f32;
    let qi = vk::DeviceQueueCreateInfo { queue_family_index: vkc.queue_family, queue_count: 1, p_queue_priorities: &priority, ..Default::default() };
    let mut extensions: [*const c_char; 2] = [c"VK_KHR_swapchain".as_ptr(), null()];
    let mut n_ext = 1usize;
    // [Display] Mode=Exclusive: the extension when the driver has it and the surface supports it on this monitor.
    if vk_instance_caps2 && vkGetPhysicalDeviceSurfaceCapabilities2KHR.is_some() {
        if !vk_has_device_extension(c"VK_EXT_full_screen_exclusive") {
            vlog!(
                "full-screen exclusive: %s not offered by this driver; staying borderless (the display mode is still set)",
                c"VK_EXT_full_screen_exclusive".as_ptr()
            );
        } else {
            let mut chain: FseChain = core::mem::zeroed();
            vk_fse_chain_init(&mut chain);
            let si = vk::PhysicalDeviceSurfaceInfo2KHR {
                p_next: &chain.info as *const _ as *const c_void,
                surface: vkc.surface,
                ..Default::default()
            };
            let mut fse = vk::SurfaceCapabilitiesFullScreenExclusiveEXT::default();
            let mut caps = vk::SurfaceCapabilities2KHR::default();
            caps.p_next = &mut fse as *mut _ as *mut c_void;
            if vkf!(vkGetPhysicalDeviceSurfaceCapabilities2KHR)(vkc.gpu, &si, &mut caps) == vk::Result::SUCCESS
                && fse.full_screen_exclusive_supported != 0
            {
                extensions[n_ext] = c"VK_EXT_full_screen_exclusive".as_ptr();
                n_ext += 1;
                vkc.fse_available = true;
            } else {
                vlog!("full-screen exclusive: the surface does not support it on this monitor; staying borderless");
            }
        }
    }
    let di = vk::DeviceCreateInfo {
        p_next: &enable as *const _ as *const c_void,
        queue_create_info_count: 1,
        p_queue_create_infos: &qi,
        enabled_extension_count: n_ext as u32,
        pp_enabled_extension_names: extensions.as_ptr(),
        ..Default::default()
    };
    let r = vkf!(vkCreateDevice)(vkc.gpu, &di, null(), &raw mut vkc.device);
    if r != vk::Result::SUCCESS {
        vlog!("vkCreateDevice failed (%d)", r.as_raw());
        return false;
    }
    load_device_funcs();
    vkf!(vkGetDeviceQueue)(vkc.device, vkc.queue_family, 0, &raw mut vkc.queue);
    if vkc.fse_available && (vkAcquireFullScreenExclusiveModeEXT.is_none() || vkReleaseFullScreenExclusiveModeEXT.is_none()) {
        vkc.fse_available = false;
    }
    vkc.fse_use = vkc.fse_available;
    true
}

// [Display] Antialiasing: 0 or 1 off, else 2, 4 or 8 samples (more is taken as 8), lowered to what the GPU offers for
// both colour and depth attachments.
unsafe fn vk_choose_samples() {
    vkc.samples = vk::SampleCountFlags::TYPE_1;
    let want = ini_int(c"Display", c"Antialiasing", 0);
    if want <= 1 {
        return;
    }
    let offered = vkc.gpu_props.limits.framebuffer_color_sample_counts & vkc.gpu_props.limits.framebuffer_depth_sample_counts;
    let mut n: i32 = if want >= 8 { 8 } else if want >= 4 { 4 } else { 2 };
    while n > 1 && (offered.as_raw() & n as u32) == 0 {
        n /= 2;
    }
    vkc.samples = vk::SampleCountFlags::from_raw(n as u32);
    vlog!("antialiasing: %d samples asked for, %d used (the GPU offers mask 0x%x)", want, n, offered.as_raw());
}

unsafe fn image_info(format: vk::Format, w: u32, h: u32, samples: vk::SampleCountFlags, usage: vk::ImageUsageFlags) -> vk::ImageCreateInfo<'static> {
    vk::ImageCreateInfo {
        image_type: vk::ImageType::TYPE_2D,
        format,
        extent: vk::Extent3D { width: w, height: h, depth: 1 },
        mip_levels: 1,
        array_layers: 1,
        samples,
        tiling: vk::ImageTiling::OPTIMAL,
        usage,
        ..Default::default()
    }
}

pub(super) fn color_range(aspect: vk::ImageAspectFlags) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange { aspect_mask: aspect, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 }
}

// The multisampled image the game draws into (target_extent, vkc.samples); every rendering pass resolves it into the
// target. False when it cannot be made (the caller turns antialiasing off).
unsafe fn vk_create_msaa_image() -> bool {
    let ii = image_info(vkc.swap_format, vkc.target_extent.width, vkc.target_extent.height, vkc.samples, vk::ImageUsageFlags::COLOR_ATTACHMENT);
    if vkf!(vkCreateImage)(vkc.device, &ii, null(), &raw mut vkc.msaa_image) != vk::Result::SUCCESS {
        vkc.msaa_image = vk::Image::null();
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetImageMemoryRequirements)(vkc.device, vkc.msaa_image, &mut req);
    let ai = vk::MemoryAllocateInfo {
        allocation_size: req.size,
        memory_type_index: rs_vk_memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL),
        ..Default::default()
    };
    if ai.memory_type_index == UINT32_MAX || vkf!(vkAllocateMemory)(vkc.device, &ai, null(), &raw mut vkc.msaa_memory) != vk::Result::SUCCESS {
        vkf!(vkDestroyImage)(vkc.device, vkc.msaa_image, null());
        vkc.msaa_image = vk::Image::null();
        vkc.msaa_memory = vk::DeviceMemory::null();
        return false;
    }
    vkf!(vkBindImageMemory)(vkc.device, vkc.msaa_image, vkc.msaa_memory, 0);
    let vi = vk::ImageViewCreateInfo {
        image: vkc.msaa_image,
        view_type: vk::ImageViewType::TYPE_2D,
        format: vkc.swap_format,
        subresource_range: color_range(vk::ImageAspectFlags::COLOR),
        ..Default::default()
    };
    if vkf!(vkCreateImageView)(vkc.device, &vi, null(), &raw mut vkc.msaa_view) != vk::Result::SUCCESS {
        vkc.msaa_view = vk::ImageView::null();
        return false; // the image and memory go with vk_destroy_swapchain_images
    }
    true
}

static mut DEPTH_READABLE: bool = false;
/// For the glow: a shader may read the depth buffer as it was made.
pub unsafe fn depth_readable() -> bool {
    DEPTH_READABLE
}

/// The depth buffer at the target's size; false when the driver has no room for it.
unsafe fn vk_create_depth_image() -> bool {
    let mut usage = vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
    if crate::real_shadows::wants_depth() || crate::ambient_shade::wanted() || crate::glow::on() {
        usage |= vk::ImageUsageFlags::SAMPLED; // [Display] Shadows=Real, AmbientShade and Glow read it
    }
    DEPTH_READABLE = usage.contains(vk::ImageUsageFlags::SAMPLED);
    let ii = image_info(vkc.depth_format, vkc.target_extent.width, vkc.target_extent.height, vkc.samples, usage);
    if vkf!(vkCreateImage)(vkc.device, &ii, null(), &raw mut vkc.depth_image) != vk::Result::SUCCESS {
        vkc.depth_image = vk::Image::null();
        return false;
    }
    let mut req = vk::MemoryRequirements::default();
    vkf!(vkGetImageMemoryRequirements)(vkc.device, vkc.depth_image, &mut req);
    let ai = vk::MemoryAllocateInfo {
        allocation_size: req.size,
        memory_type_index: rs_vk_memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL),
        ..Default::default()
    };
    if vkf!(vkAllocateMemory)(vkc.device, &ai, null(), &raw mut vkc.depth_memory) != vk::Result::SUCCESS {
        vkc.depth_memory = vk::DeviceMemory::null();
        return false; // the image goes with vk_destroy_swapchain_images
    }
    vkf!(vkBindImageMemory)(vkc.device, vkc.depth_image, vkc.depth_memory, 0);
    vkc.depth_view = vk_make_view(vkc.depth_image, vkc.depth_format, vk::ImageAspectFlags::DEPTH);
    vkc.depth_view != vk::ImageView::null()
}

// ---- swapchain ----
unsafe fn vk_destroy_msaa_image() {
    if vkc.msaa_view != vk::ImageView::null() {
        vkf!(vkDestroyImageView)(vkc.device, vkc.msaa_view, null());
    }
    if vkc.msaa_image != vk::Image::null() {
        vkf!(vkDestroyImage)(vkc.device, vkc.msaa_image, null());
    }
    if vkc.msaa_memory != vk::DeviceMemory::null() {
        vkf!(vkFreeMemory)(vkc.device, vkc.msaa_memory, null());
    }
    vkc.msaa_view = vk::ImageView::null();
    vkc.msaa_image = vk::Image::null();
    vkc.msaa_memory = vk::DeviceMemory::null();
}

unsafe fn vk_destroy_swapchain_images() {
    crate::ambient_shade::depth_gone();
    crate::glow::depth_gone();
    for i in 0..vkc.image_count as usize {
        if vkc.views[i] != vk::ImageView::null() {
            vkf!(vkDestroyImageView)(vkc.device, vkc.views[i], null());
        }
        vkc.views[i] = vk::ImageView::null();
    }
    if vkc.depth_view != vk::ImageView::null() {
        vkf!(vkDestroyImageView)(vkc.device, vkc.depth_view, null());
    }
    if vkc.depth_image != vk::Image::null() {
        vkf!(vkDestroyImage)(vkc.device, vkc.depth_image, null());
    }
    if vkc.depth_memory != vk::DeviceMemory::null() {
        vkf!(vkFreeMemory)(vkc.device, vkc.depth_memory, null());
    }
    vkc.depth_view = vk::ImageView::null();
    vkc.depth_image = vk::Image::null();
    vkc.depth_memory = vk::DeviceMemory::null();
    vk_destroy_msaa_image();
}

unsafe fn vk_make_view(image: vk::Image, format: vk::Format, aspect: vk::ImageAspectFlags) -> vk::ImageView {
    let vi = vk::ImageViewCreateInfo { image, view_type: vk::ImageViewType::TYPE_2D, format, subresource_range: color_range(aspect), ..Default::default() };
    let mut view = vk::ImageView::null();
    vkf!(vkCreateImageView)(vkc.device, &vi, null(), &mut view);
    view
}

// [Display] VulkanPresent: Auto (the default) follows the game's vsync setting as the OpenGL build does: Fifo with
// [Experimental] VSync=1, else Mailbox or, without it, Immediate. Fifo, Mailbox or Immediate pick one; a mode the
// display does not offer falls back to Fifo, which every display has.
unsafe fn vk_choose_present_mode() -> vk::PresentModeKHR {
    let want = ini_str32(c"Display", c"VulkanPresent", c"Auto");
    let mut n = 0u32;
    let mut modes = [vk::PresentModeKHR::from_raw(0); 16];
    if vkc.fse_use && vkGetPhysicalDeviceSurfacePresentModes2EXT.is_some() {
        // Full-screen exclusive: the modes offered for a swapchain with that surface description.
        let mut chain: FseChain = core::mem::zeroed();
        vk_fse_chain_init(&mut chain);
        let si = vk::PhysicalDeviceSurfaceInfo2KHR { p_next: &chain.info as *const _ as *const c_void, surface: vkc.surface, ..Default::default() };
        vkf!(vkGetPhysicalDeviceSurfacePresentModes2EXT)(vkc.gpu, &si, &mut n, null_mut());
        if n > 16 {
            n = 16;
        }
        vkf!(vkGetPhysicalDeviceSurfacePresentModes2EXT)(vkc.gpu, &si, &mut n, modes.as_mut_ptr());
    } else {
        vkf!(vkGetPhysicalDeviceSurfacePresentModesKHR)(vkc.gpu, vkc.surface, &mut n, null_mut());
        if n > 16 {
            n = 16;
        }
        vkf!(vkGetPhysicalDeviceSurfacePresentModesKHR)(vkc.gpu, vkc.surface, &mut n, modes.as_mut_ptr());
    }
    let mut has = [false; 4]; // immediate, mailbox, fifo, fifo relaxed
    for i in 0..n as usize {
        let m = modes[i].as_raw();
        if (0..4).contains(&m) {
            has[m as usize] = true;
        }
    }
    let imm = vk::PresentModeKHR::IMMEDIATE;
    let mbx = vk::PresentModeKHR::MAILBOX;
    let fifo = vk::PresentModeKHR::FIFO;
    if _stricmp(want.as_ptr(), c"Auto".as_ptr()) == 0 {
        if live_vsync_now() {
            return fifo;
        }
        return if has[mbx.as_raw() as usize] {
            mbx
        } else if has[imm.as_raw() as usize] {
            imm
        } else {
            fifo
        };
    }
    let wanted = if _stricmp(want.as_ptr(), c"Immediate".as_ptr()) == 0 {
        imm
    } else if _stricmp(want.as_ptr(), c"Mailbox".as_ptr()) == 0 {
        mbx
    } else {
        fifo
    };
    if has[wanted.as_raw() as usize] {
        return wanted;
    }
    vlog!("present mode %s is not available; using Fifo (vsync)", want.as_ptr());
    fifo
}

// The swapchain's format (the pipelines are made for it) and present mode, once.
unsafe fn vk_choose_surface_format() {
    let mut n = 0u32;
    vkf!(vkGetPhysicalDeviceSurfaceFormatsKHR)(vkc.gpu, vkc.surface, &mut n, null_mut());
    let mut formats = [vk::SurfaceFormatKHR::default(); 32];
    if n > 32 {
        n = 32;
    }
    vkf!(vkGetPhysicalDeviceSurfaceFormatsKHR)(vkc.gpu, vkc.surface, &mut n, formats.as_mut_ptr());
    vkc.swap_format = if n != 0 { formats[0].format } else { vk::Format::B8G8R8A8_UNORM };
    // UNORM, as OpenGL's default framebuffer: the game's colours are written as they are, without sRGB encoding.
    for i in 0..n as usize {
        if formats[i].format == vk::Format::B8G8R8A8_UNORM && formats[i].color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR {
            vkc.swap_format = vk::Format::B8G8R8A8_UNORM;
        }
    }
    vkc.present_mode = vk_choose_present_mode();
}

// (Re)creates the swapchain for the window's current client size; false while it is minimised.
unsafe fn vk_create_swapchain() -> bool {
    let mut caps = vk::SurfaceCapabilitiesKHR::default();
    vkf!(vkGetPhysicalDeviceSurfaceCapabilitiesKHR)(vkc.gpu, vkc.surface, &mut caps);
    let mut extent = caps.current_extent;
    if extent.width == UINT32_MAX {
        let (w, h) = client_size(vkc.hwnd);
        extent.width = w as u32;
        extent.height = h as u32;
    }
    if extent.width == 0 || extent.height == 0 {
        return false;
    }

    // The present modes offered can differ with and without full-screen exclusive's description: chosen for each
    // swapchain (a mode offered only with it would be invalid for the borderless one made after a failed acquire).
    vkc.present_mode = vk_choose_present_mode();
    let old = vkc.swapchain;
    let mut si = vk::SwapchainCreateInfoKHR {
        surface: vkc.surface,
        min_image_count: caps.min_image_count + 1,
        image_format: vkc.swap_format,
        image_color_space: vk::ColorSpaceKHR::SRGB_NONLINEAR,
        image_extent: extent,
        image_array_layers: 1,
        // Transfer source: read-backs (save thumbnails, screenshots, agent captures).
        image_usage: vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC,
        image_sharing_mode: vk::SharingMode::EXCLUSIVE,
        pre_transform: caps.current_transform,
        composite_alpha: vk::CompositeAlphaFlagsKHR::OPAQUE,
        present_mode: vkc.present_mode,
        clipped: vk::TRUE,
        old_swapchain: old,
        ..Default::default()
    };
    if caps.max_image_count != 0 && si.min_image_count > caps.max_image_count {
        si.min_image_count = caps.max_image_count;
    }
    if si.min_image_count > 8 {
        si.min_image_count = 8;
    }
    let mut chain: FseChain = core::mem::zeroed();
    let fse = vkc.fse_available && vkc.fse_use;
    if fse {
        vk_fse_chain_init(&mut chain);
        si.p_next = &chain.info as *const _ as *const c_void;
    }
    if old != vk::SwapchainKHR::null() && vkc.fse_acquired {
        let rel = vkf!(vkReleaseFullScreenExclusiveModeEXT)(vkc.device, old);
        htrace!("vkReleaseFullScreenExclusiveModeEXT swapchain-remake -> %d", rel.as_raw());
    }
    vkc.fse_acquired = false;
    let r = if live_fail > 0 {
        live_fail -= 1;
        vk::Result::ERROR_OUT_OF_DEVICE_MEMORY
    } else {
        vkf!(vkCreateSwapchainKHR)(vkc.device, &si, null(), &raw mut vkc.swapchain)
    };
    if old != vk::SwapchainKHR::null() {
        vk_destroy_swapchain_images();
        vkf!(vkDestroySwapchainKHR)(vkc.device, old, null());
    }
    if r != vk::Result::SUCCESS {
        vlog!("vkCreateSwapchainKHR failed (%d)", r.as_raw());
        vkc.swapchain = vk::SwapchainKHR::null();
        if fse {
            vlog!("full-screen exclusive: retrying the swapchain without it");
            vkc.fse_use = false;
            return vk_create_swapchain();
        }
        return false;
    }
    if fse {
        // Application controlled: exclusive only once acquired. It fails when the window is not in front or does
        // not cover the monitor; the swapchain is then made again without it (the desktop presents it, borderless).
        let a = vkf!(vkAcquireFullScreenExclusiveModeEXT)(vkc.device, vkc.swapchain);
        htrace!("vkAcquireFullScreenExclusiveModeEXT %ux%u -> %d", extent.width, extent.height, a.as_raw());
        if a == vk::Result::SUCCESS {
            vkc.fse_acquired = true;
            vlog!("full-screen exclusive: acquired (%ux%u)", extent.width, extent.height);
        } else {
            vlog!("full-screen exclusive: not acquired (%d); presenting borderless until the window is activated again", a.as_raw());
            vkc.fse_use = false;
            return vk_create_swapchain();
        }
    }
    vkc.extent = extent;
    vkc.image_count = 0;
    vkf!(vkGetSwapchainImagesKHR)(vkc.device, vkc.swapchain, &raw mut vkc.image_count, null_mut());
    if vkc.image_count > 8 {
        vkc.image_count = 8;
    }
    vkf!(vkGetSwapchainImagesKHR)(vkc.device, vkc.swapchain, &raw mut vkc.image_count, (&raw mut vkc.images) as *mut vk::Image);
    for i in 0..vkc.image_count as usize {
        vkc.views[i] = vk_make_view(vkc.images[i], vkc.swap_format, vk::ImageAspectFlags::COLOR);
        if vk_render_done.0[i] == vk::Semaphore::null() {
            let sci = vk::SemaphoreCreateInfo::default();
            vkf!(vkCreateSemaphore)(vkc.device, &sci, null(), &raw mut vk_render_done.0[i]);
        }
    }

    // The scene image at a render scale, then the depth buffer at the size of what the game draws into, like the
    // colour (OpenGL's default framebuffer has both).
    if !vk_post_resize() {
        vlog!("the scene image for RenderScale %.2f could not be made; drawing at the window's size", vkc.render_scale as f64);
        vkc.render_scale = 1.0;
        vk_post_resize();
    }
    // [Display] Antialiasing: the multisampled image at the target's size. If it cannot be made, antialiasing is
    // turned off for the session and the pipelines made again for one sample.
    if vkc.samples.as_raw() > vk::SampleCountFlags::TYPE_1.as_raw() && !vk_create_msaa_image() {
        vlog!(
            "antialiasing: the %d-sample image (%ux%u) could not be made; antialiasing off",
            vkc.samples.as_raw() as i32,
            vkc.target_extent.width,
            vkc.target_extent.height
        );
        vk_destroy_msaa_image();
        vkc.samples = vk::SampleCountFlags::TYPE_1;
        if !vk_draw_set_samples() || !vk_post_set_samples() {
            vlog!("remaking the pipelines for one sample failed");
        }
    }
    if !vk_create_depth_image() {
        vlog!("the depth buffer (%ux%u, %d sample(s)) could not be made", vkc.target_extent.width, vkc.target_extent.height, vkc.samples.as_raw() as i32);
        if vkc.render_scale != 1.0 {
            vkc.render_scale = 1.0;
            return vk_create_swapchain();
        }
        vkc.extent.width = 0; // tried again at the next frame
        return false;
    }
    let fse_note: &CStr = if vkc.fse_acquired { c", full-screen exclusive" } else { c"" };
    vlog!(
        "swapchain %ux%u, %u images, present mode %d, %d sample(s)%s",
        extent.width,
        extent.height,
        vkc.image_count,
        vkc.present_mode.as_raw(),
        vkc.samples.as_raw() as i32,
        fse_note.as_ptr()
    );
    if vkc.scene_image != vk::Image::null() {
        vlog!("scene image %ux%u (RenderScale %.2f)", vkc.target_extent.width, vkc.target_extent.height, vkc.render_scale as f64);
    }
    true
}

unsafe fn vk_create_frames() -> bool {
    for i in 0..VK_FRAMES {
        let f: *mut VkFrame = &raw mut vk_frames.0[i];
        let pi = vk::CommandPoolCreateInfo { queue_family_index: vkc.queue_family, ..Default::default() };
        if vkf!(vkCreateCommandPool)(vkc.device, &pi, null(), &raw mut (*f).pool) != vk::Result::SUCCESS {
            return false;
        }
        let ci = vk::CommandBufferAllocateInfo {
            command_pool: (*f).pool,
            level: vk::CommandBufferLevel::PRIMARY,
            command_buffer_count: 1,
            ..Default::default()
        };
        vkf!(vkAllocateCommandBuffers)(vkc.device, &ci, &raw mut (*f).cmd);
        let si = vk::SemaphoreCreateInfo::default();
        vkf!(vkCreateSemaphore)(vkc.device, &si, null(), &raw mut (*f).acquired);
        let fi = vk::FenceCreateInfo { flags: vk::FenceCreateFlags::SIGNALED, ..Default::default() };
        vkf!(vkCreateFence)(vkc.device, &fi, null(), &raw mut (*f).done);
        if !rs_vk_create_buffer(VK_VERTEX_RING, vk_draw_ring_usage(), true, &raw mut (*f).vertices)
            || !rs_vk_create_buffer(VK_INDEX_RING, vk::BufferUsageFlags::INDEX_BUFFER, true, &raw mut (*f).indices)
        {
            return false;
        }
    }
    true
}

unsafe fn vk_choose_depth_format() -> vk::Format {
    // 24-bit depth without stencil (OpenGL's usual default framebuffer depth) where it exists, else 32-bit float,
    // which every GPU supports.
    let candidates = [vk::Format::X8_D24_UNORM_PACK32, vk::Format::D32_SFLOAT];
    let mut need = vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT;
    if crate::real_shadows::wants_depth() || crate::ambient_shade::wanted() || crate::glow::on() {
        need |= vk::FormatFeatureFlags::SAMPLED_IMAGE; // every GPU has it for the second
    }
    for c in candidates {
        let mut p = vk::FormatProperties::default();
        vkf!(vkGetPhysicalDeviceFormatProperties)(vkc.gpu, c, &mut p);
        if p.optimal_tiling_features.contains(need) {
            return c;
        }
    }
    vk::Format::D32_SFLOAT
}

unsafe fn vk_shutdown() {
    if vkc.device != vk::Device::null() {
        vkf!(vkDeviceWaitIdle)(vkc.device);
        // A frame being recorded is abandoned: its command buffer is reset before the textures it names go.
        for i in 0..VK_FRAMES {
            if vk_frames.0[i].pool != vk::CommandPool::null() {
                vkf!(vkResetCommandPool)(vkc.device, vk_frames.0[i].pool, vk::CommandPoolResetFlags::empty());
            }
        }
        crate::real_shadows::close();
        crate::ambient_shade::close();
        crate::glow::close();
        vk_post_close();
        vk_tcache_close_all();
        vk_draw_close();
        vk_destroy_transfer();
        for i in 0..VK_FRAMES {
            let f: *mut VkFrame = &raw mut vk_frames.0[i];
            rs_vk_destroy_buffer(&raw mut (*f).vertices);
            rs_vk_destroy_buffer(&raw mut (*f).indices);
            if (*f).done != vk::Fence::null() {
                vkf!(vkDestroyFence)(vkc.device, (*f).done, null());
            }
            if (*f).acquired != vk::Semaphore::null() {
                vkf!(vkDestroySemaphore)(vkc.device, (*f).acquired, null());
            }
            if (*f).pool != vk::CommandPool::null() {
                vkf!(vkDestroyCommandPool)(vkc.device, (*f).pool, null());
            }
        }
        vk_frames.0 = [VkFrame::ZERO; VK_FRAMES];
        for i in 0..8 {
            if vk_render_done.0[i] != vk::Semaphore::null() {
                vkf!(vkDestroySemaphore)(vkc.device, vk_render_done.0[i], null());
            }
        }
        vk_render_done.0 = [vk::Semaphore::null(); 8];
        vk_destroy_swapchain_images();
        if vkc.swapchain != vk::SwapchainKHR::null() && vkc.fse_acquired {
            let rel = vkf!(vkReleaseFullScreenExclusiveModeEXT)(vkc.device, vkc.swapchain);
            htrace!("vkReleaseFullScreenExclusiveModeEXT shutdown -> %d", rel.as_raw());
        }
        if vkc.swapchain != vk::SwapchainKHR::null() {
            vkf!(vkDestroySwapchainKHR)(vkc.device, vkc.swapchain, null());
        }
        vkf!(vkDestroyDevice)(vkc.device, null());
    }
    if vkc.instance != vk::Instance::null() {
        if vkc.surface != vk::SurfaceKHR::null() {
            vkf!(vkDestroySurfaceKHR)(vkc.instance, vkc.surface, null());
        }
        if vkc.messenger != vk::DebugUtilsMessengerEXT::null() {
            vkf!(vkDestroyDebugUtilsMessengerEXT)(vkc.instance, vkc.messenger, null());
        }
        vkf!(vkDestroyInstance)(vkc.instance, null());
    }
    core::ptr::write_bytes(&raw mut vkc, 0, 1);
    vk_context_initialized = false;
    vk_recording = false;
    vk_rendering = false;
}

/// [Display] RenderScale as used.
pub fn render_scale(v: f64) -> f32 {
    let v = v as f32;
    let d = (v - 1.0f32) as f64;
    let v = if !(v > 0.0) || (if d < 0.0 { -d } else { d }) < 0.01 { 1.0 } else { v };
    if v < 0.5 { 0.5 } else if v > 2.0 { 2.0 } else { v }
}

pub unsafe fn rs_vk_init(hwnd: *mut c_void) -> bool {
    if !vk_load_loader() || !vk_create_instance() {
        return false;
    }
    vk_timing = ini_int(c"Debug", c"VulkanTiming", 0) != 0;
    vkc.hwnd = hwnd;
    // [Display] RenderScale: 0.5 to 2; 1, an unreadable value or one within 1% of 1 draws into the swapchain image.
    let rs = ini_str32(c"Display", c"RenderScale", c"1");
    vkc.render_scale = render_scale(atof(rs.as_ptr()));
    let si = vk::Win32SurfaceCreateInfoKHR { hinstance: GetModuleHandleA(null()) as vk::HINSTANCE, hwnd: hwnd as vk::HWND, ..Default::default() };
    if vkf!(vkCreateWin32SurfaceKHR)(vkc.instance, &si, null(), &raw mut vkc.surface) != vk::Result::SUCCESS {
        vlog!("vkCreateWin32SurfaceKHR failed");
        vk_shutdown();
        return false;
    }
    if !vk_pick_gpu() || !vk_create_device() {
        vk_shutdown();
        return false;
    }
    vkc.depth_format = vk_choose_depth_format();
    vk_choose_samples(); // before the pipelines, which are made for the sample count
    vk_choose_surface_format();
    if !vk_create_frames() || !vk_draw_init() || !vk_tcache_init() || !vk_post_init() {
        vlog!("setting up the frames, textures or pipelines failed");
        vk_shutdown();
        return false;
    }
    vk_create_swapchain(); // may fail while the window is minimised; vk_begin_frame retries
    true
}

// ---- the frame ----
pub unsafe fn rs_vk_image_barrier(
    cmd: vk::CommandBuffer, image: vk::Image, aspect: vk::ImageAspectFlags, from: vk::ImageLayout, to: vk::ImageLayout,
    src_stage: vk::PipelineStageFlags2, src_access: vk::AccessFlags2, dst_stage: vk::PipelineStageFlags2, dst_access: vk::AccessFlags2,
) {
    let b = vk::ImageMemoryBarrier2 {
        src_stage_mask: src_stage,
        src_access_mask: src_access,
        dst_stage_mask: dst_stage,
        dst_access_mask: dst_access,
        old_layout: from,
        new_layout: to,
        src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
        dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
        image,
        subresource_range: color_range(aspect),
        ..Default::default()
    };
    let di = vk::DependencyInfo { image_memory_barrier_count: 1, p_image_memory_barriers: &b, ..Default::default() };
    vkf!(vkCmdPipelineBarrier2)(cmd, &di);
}

pub unsafe fn rs_vk_resume_rendering() {
    if !vk_recording || vk_rendering {
        return;
    }
    let cmd = vk_frames.0[vk_frame_index as usize].cmd;
    let load = if vk_frame_cleared { vk::AttachmentLoadOp::LOAD } else { vk::AttachmentLoadOp::CLEAR };
    let mut color = vk::RenderingAttachmentInfo {
        image_view: rs_vk_target_view(),
        image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        load_op: load,
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    color.clear_value.color.float32[3] = 1.0;
    if vkc.msaa_view != vk::ImageView::null() {
        // [Display] Antialiasing: the game draws into the multisampled image, kept across passes (load, store), and
        // each pass resolves it into the target as it ends.
        color.image_view = vkc.msaa_view;
        color.resolve_mode = vk::ResolveModeFlags::AVERAGE;
        color.resolve_image_view = rs_vk_target_view();
        color.resolve_image_layout = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
    }
    let mut depth = vk::RenderingAttachmentInfo {
        image_view: vkc.depth_view,
        image_layout: vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL,
        load_op: load,
        store_op: vk::AttachmentStoreOp::STORE,
        ..Default::default()
    };
    depth.clear_value.depth_stencil.depth = 1.0;
    let ri = vk::RenderingInfo {
        render_area: vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: vkc.target_extent },
        layer_count: 1,
        color_attachment_count: 1,
        p_color_attachments: &color,
        p_depth_attachment: &depth,
        ..Default::default()
    };
    vkf!(vkCmdBeginRendering)(cmd, &ri);
    vk_frame_cleared = true;
    vk_rendering = true;
    vk_draw_frame_start();
}

pub unsafe fn rs_vk_target_image() -> vk::Image {
    if vkc.scene_image != vk::Image::null() {
        vkc.scene_image
    } else {
        vkc.images[vk_image_index as usize]
    }
}

pub unsafe fn rs_vk_target_view() -> vk::ImageView {
    if vkc.scene_view != vk::ImageView::null() {
        vkc.scene_view
    } else {
        vkc.views[vk_image_index as usize]
    }
}

pub unsafe fn rs_vk_suspend_rendering() {
    if !vk_rendering {
        return;
    }
    vkf!(vkCmdEndRendering)(vk_frames.0[vk_frame_index as usize].cmd);
    vk_rendering = false;
}

unsafe fn vk_begin_cmd(f: *mut VkFrame) {
    let bi = vk::CommandBufferBeginInfo { flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT, ..Default::default() };
    vkf!(vkBeginCommandBuffer)((*f).cmd, &bi);
}

pub unsafe fn rs_vk_begin_frame() {
    if vk_recording || vkc.device == vk::Device::null() {
        return;
    }
    vk_skip_frame = true;
    let (w, h) = client_size(vkc.hwnd);
    if w <= 0 || h <= 0 {
        return; // minimised
    }
    if vkc.fse_reacquire {
        // The window is in front again (vk_window_active): a new swapchain tries full-screen exclusive again.
        vkc.fse_reacquire = false;
        vkc.fse_use = true;
        vk_fse_losses = 0;
        vkc.extent.width = 0;
    }
    if vkc.swapchain == vk::SwapchainKHR::null() || w as u32 != vkc.extent.width || h as u32 != vkc.extent.height {
        vkf!(vkDeviceWaitIdle)(vkc.device);
        if !vk_create_swapchain() {
            return;
        }
        if live_view_due {
            live_view_due = false;
            vkh_set_viewport();
        }
    }
    let f: *mut VkFrame = &raw mut vk_frames.0[vk_frame_index as usize];
    let t0 = if vk_timing { rs_vk_now_ms() } else { 0.0 };
    vkf!(vkWaitForFences)(vkc.device, 1, &raw const (*f).done, vk::TRUE, u64::MAX);
    let t1 = if vk_timing { rs_vk_now_ms() } else { 0.0 };
    vk_tcache_frame_done(vk_frame_index);
    let mut r = vkf!(vkAcquireNextImageKHR)(vkc.device, vkc.swapchain, u64::MAX, (*f).acquired, vk::Fence::null(), &raw mut vk_image_index);
    if vk_timing {
        vk_stats.fence_ms += t1 - t0;
        vk_stats.acquire_ms += rs_vk_now_ms() - t1;
    }
    if r == vk::Result::ERROR_OUT_OF_DATE_KHR || r == vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT {
        // Full-screen exclusive lost (another program took the display): a new swapchain tries to acquire it again
        // and goes borderless if it cannot.
        if r == vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT {
            vk_fse_lost(c"acquire");
        }
        vkf!(vkDeviceWaitIdle)(vkc.device);
        if !vk_create_swapchain() {
            return;
        }
        r = vkf!(vkAcquireNextImageKHR)(vkc.device, vkc.swapchain, u64::MAX, (*f).acquired, vk::Fence::null(), &raw mut vk_image_index);
    }
    if r != vk::Result::SUCCESS && r != vk::Result::SUBOPTIMAL_KHR {
        vlog!("vkAcquireNextImageKHR failed (%d)", r.as_raw());
        return;
    }
    vkf!(vkResetFences)(vkc.device, 1, &raw const (*f).done);
    vkf!(vkResetCommandPool)(vkc.device, (*f).pool, vk::CommandPoolResetFlags::empty());
    (*f).vertex_used = 0;
    (*f).index_used = 0;
    vk_begin_cmd(f);
    let cmd = (*f).cmd;
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    use vk::PipelineStageFlags2 as P;
    let color = vk::ImageAspectFlags::COLOR;
    rs_vk_image_barrier(
        cmd, vkc.images[vk_image_index as usize], color, L::UNDEFINED, L::COLOR_ATTACHMENT_OPTIMAL,
        P::COLOR_ATTACHMENT_OUTPUT, A::empty(), P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_WRITE,
    );
    // The scene image was read by the last frame's scale pass.
    if vkc.scene_image != vk::Image::null() {
        rs_vk_image_barrier(
            cmd, vkc.scene_image, color, L::UNDEFINED, L::COLOR_ATTACHMENT_OPTIMAL,
            P::FRAGMENT_SHADER, A::empty(), P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_WRITE,
        );
    }
    // The multisampled image was drawn into and resolved by the last frame.
    if vkc.msaa_image != vk::Image::null() {
        rs_vk_image_barrier(
            cmd, vkc.msaa_image, color, L::UNDEFINED, L::COLOR_ATTACHMENT_OPTIMAL,
            P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_WRITE, P::COLOR_ATTACHMENT_OUTPUT,
            A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE,
        );
    }
    rs_vk_image_barrier(
            cmd, vkc.depth_image, vk::ImageAspectFlags::DEPTH, L::UNDEFINED, L::DEPTH_ATTACHMENT_OPTIMAL,
            P::LATE_FRAGMENT_TESTS, A::DEPTH_STENCIL_ATTACHMENT_WRITE, P::EARLY_FRAGMENT_TESTS,
            A::DEPTH_STENCIL_ATTACHMENT_READ | A::DEPTH_STENCIL_ATTACHMENT_WRITE,
        );
    vk_skip_frame = false;
    vk_recording = true;
    vk_frame_cleared = false;
    vk_acquire_waited = false;
    rs_vk_resume_rendering();
}

pub unsafe fn rs_vk_cmd() -> vk::CommandBuffer {
    if !vk_recording {
        rs_vk_begin_frame();
    }
    if !vk_recording {
        return vk::CommandBuffer::null(); // nothing is drawn this frame (minimised)
    }
    rs_vk_resume_rendering();
    vk_frames.0[vk_frame_index as usize].cmd
}

// Submits what is recorded. last: the frame's end (signals the image's render_done for the present).
unsafe fn vk_submit(last: bool) {
    let f: *mut VkFrame = &raw mut vk_frames.0[vk_frame_index as usize];
    vkf!(vkEndCommandBuffer)((*f).cmd);
    let cb = vk::CommandBufferSubmitInfo { command_buffer: (*f).cmd, ..Default::default() };
    let wait = vk::SemaphoreSubmitInfo { semaphore: (*f).acquired, stage_mask: vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT, ..Default::default() };
    let signal = vk::SemaphoreSubmitInfo {
        semaphore: vk_render_done.0[vk_image_index as usize],
        stage_mask: vk::PipelineStageFlags2::ALL_COMMANDS,
        ..Default::default()
    };
    let si = vk::SubmitInfo2 {
        wait_semaphore_info_count: if vk_acquire_waited { 0 } else { 1 },
        p_wait_semaphore_infos: &wait,
        command_buffer_info_count: 1,
        p_command_buffer_infos: &cb,
        signal_semaphore_info_count: if last { 1 } else { 0 },
        p_signal_semaphore_infos: &signal,
        ..Default::default()
    };
    vkf!(vkQueueSubmit2)(vkc.queue, 1, &si, (*f).done);
    vk_acquire_waited = true;
}

// Inside a frame: submits what is recorded, waits for it, and starts recording again.
pub unsafe fn rs_vk_wait_idle() {
    if !vk_recording {
        if vkc.device != vk::Device::null() {
            vkf!(vkDeviceWaitIdle)(vkc.device);
        }
        return;
    }
    let t0 = rs_vk_now_ms();
    rs_vk_suspend_rendering();
    let f: *mut VkFrame = &raw mut vk_frames.0[vk_frame_index as usize];
    vk_submit(false);
    vkf!(vkWaitForFences)(vkc.device, 1, &raw const (*f).done, vk::TRUE, u64::MAX);
    vk_stats.stalls += 1;
    vk_stats.stall_ms += rs_vk_now_ms() - t0;
    vk_tcache_frame_done(-1); // everything submitted has finished
    vkf!(vkResetFences)(vkc.device, 1, &raw const (*f).done);
    vkf!(vkResetCommandPool)(vkc.device, (*f).pool, vk::CommandPoolResetFlags::empty());
    (*f).vertex_used = 0;
    (*f).index_used = 0;
    vk_begin_cmd(f);
}

// ---- transfers outside the rendering pass ----
pub unsafe fn rs_vk_begin_transfer() -> vk::CommandBuffer {
    if !vk_recording && !vk_skip_frame {
        rs_vk_begin_frame(); // a frame would start with the next draw anyway
    }
    if vk_recording {
        rs_vk_suspend_rendering();
        vk_transfer_own = false;
        return vk_frames.0[vk_frame_index as usize].cmd;
    }
    if vk_transfer_pool == vk::CommandPool::null() {
        let pi = vk::CommandPoolCreateInfo { queue_family_index: vkc.queue_family, ..Default::default() };
        vkf!(vkCreateCommandPool)(vkc.device, &pi, null(), &raw mut vk_transfer_pool);
        let ci = vk::CommandBufferAllocateInfo {
            command_pool: vk_transfer_pool,
            level: vk::CommandBufferLevel::PRIMARY,
            command_buffer_count: 1,
            ..Default::default()
        };
        vkf!(vkAllocateCommandBuffers)(vkc.device, &ci, &raw mut vk_transfer_cmd);
        let fi = vk::FenceCreateInfo::default();
        vkf!(vkCreateFence)(vkc.device, &fi, null(), &raw mut vk_transfer_fence);
    }
    vkf!(vkResetCommandPool)(vkc.device, vk_transfer_pool, vk::CommandPoolResetFlags::empty());
    let bi = vk::CommandBufferBeginInfo { flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT, ..Default::default() };
    vkf!(vkBeginCommandBuffer)(vk_transfer_cmd, &bi);
    vk_transfer_own = true;
    vk_transfer_cmd
}

pub unsafe fn rs_vk_end_transfer() {
    if !vk_transfer_own {
        return; // the frame's command buffer: the next draw resumes the rendering pass
    }
    vkf!(vkEndCommandBuffer)(vk_transfer_cmd);
    let cb = vk::CommandBufferSubmitInfo { command_buffer: vk_transfer_cmd, ..Default::default() };
    let si = vk::SubmitInfo2 { command_buffer_info_count: 1, p_command_buffer_infos: &cb, ..Default::default() };
    vkf!(vkQueueSubmit2)(vkc.queue, 1, &si, vk_transfer_fence);
    vkf!(vkWaitForFences)(vkc.device, 1, &raw const vk_transfer_fence, vk::TRUE, u64::MAX);
    vkf!(vkResetFences)(vkc.device, 1, &raw const vk_transfer_fence);
    vk_transfer_own = false;
}

unsafe fn vk_destroy_transfer() {
    if vk_transfer_fence != vk::Fence::null() {
        vkf!(vkDestroyFence)(vkc.device, vk_transfer_fence, null());
    }
    if vk_transfer_pool != vk::CommandPool::null() {
        vkf!(vkDestroyCommandPool)(vkc.device, vk_transfer_pool, null());
    }
    vk_transfer_fence = vk::Fence::null();
    vk_transfer_pool = vk::CommandPool::null();
    vk_transfer_cmd = vk::CommandBuffer::null();
}

// A rectangle of the image (in the colour attachment layout, extent w_max x h_max) read back.
#[allow(clippy::too_many_arguments)]
unsafe fn vk_read_image(image: vk::Image, w_max: u32, h_max: u32, x: i32, y: i32, w: i32, h: i32, bgra: *mut u8) {
    core::ptr::write_bytes(bgra, 0, (w as isize * h as isize * 4) as usize);
    if !vk_recording || w <= 0 || h <= 0 {
        return;
    }
    // Inside the image only; the rest stays black.
    let x0 = if x < 0 { 0 } else { x };
    let y0 = if y < 0 { 0 } else { y };
    let x1 = if x + w > w_max as i32 { w_max as i32 } else { x + w };
    let y1 = if y + h > h_max as i32 { h_max as i32 } else { y + h };
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let mut buf = VkBufferRec::ZERO;
    if !rs_vk_create_buffer(((x1 - x0) as u64) * ((y1 - y0) as u64) * 4, vk::BufferUsageFlags::TRANSFER_DST, true, &mut buf) {
        return;
    }
    rs_vk_suspend_rendering();
    let cmd = vk_frames.0[vk_frame_index as usize].cmd;
    use vk::AccessFlags2 as A;
    use vk::ImageLayout as L;
    use vk::PipelineStageFlags2 as P;
    let color = vk::ImageAspectFlags::COLOR;
    rs_vk_image_barrier(cmd, image, color, L::COLOR_ATTACHMENT_OPTIMAL, L::TRANSFER_SRC_OPTIMAL, P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_WRITE, P::COPY, A::TRANSFER_READ);
    let region = vk::BufferImageCopy {
        buffer_offset: 0,
        buffer_row_length: 0,
        buffer_image_height: 0,
        image_subresource: vk::ImageSubresourceLayers { aspect_mask: color, mip_level: 0, base_array_layer: 0, layer_count: 1 },
        image_offset: vk::Offset3D { x: x0, y: y0, z: 0 },
        image_extent: vk::Extent3D { width: (x1 - x0) as u32, height: (y1 - y0) as u32, depth: 1 },
    };
    vkf!(vkCmdCopyImageToBuffer)(cmd, image, L::TRANSFER_SRC_OPTIMAL, buf.buffer, 1, &region);
    rs_vk_image_barrier(
        cmd, image, color, L::TRANSFER_SRC_OPTIMAL, L::COLOR_ATTACHMENT_OPTIMAL, P::COPY, A::TRANSFER_READ,
        P::COLOR_ATTACHMENT_OUTPUT, A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE,
    );
    rs_vk_wait_idle();
    // The swapchain's B, G, R, A (VK_FORMAT_B8G8R8A8_UNORM); an R, G, B, A swapchain is swapped to that order.
    let rgba = vkc.swap_format == vk::Format::R8G8B8A8_UNORM;
    let src = buf.mapped as *const u8;
    for row in y0..y1 {
        for col in x0..x1 {
            let s = src.add((((row - y0) as usize) * ((x1 - x0) as usize) + (col - x0) as usize) * 4);
            let d = bgra.add((((row - y) as usize) * (w as usize) + (col - x) as usize) * 4);
            *d = if rgba { *s.add(2) } else { *s };
            *d.add(1) = *s.add(1);
            *d.add(2) = if rgba { *s } else { *s.add(2) };
            *d.add(3) = *s.add(3);
        }
    }
    rs_vk_destroy_buffer(&mut buf);
}

pub unsafe fn rs_vk_read_window(x: i32, y: i32, w: i32, h: i32, bgra: *mut u8) {
    vk_read_image(rs_vk_target_image(), vkc.target_extent.width, vkc.target_extent.height, x, y, w, h, bgra);
}

pub unsafe fn rs_vk_read_swapchain(x: i32, y: i32, w: i32, h: i32, bgra: *mut u8) {
    vk_read_image(vkc.images[vk_image_index as usize], vkc.extent.width, vkc.extent.height, x, y, w, h, bgra);
}

/// photo.rs: the picture as `read` gives it.
unsafe fn photo_picture(w: i32, h: i32, read: unsafe fn(i32, i32, i32, i32, *mut u8)) {
    let pixels = malloc(w as usize * h as usize * 4) as *mut u8;
    if !pixels.is_null() {
        read(0, 0, w, h, pixels);
        crate::photo::picture_bgra(pixels, w, h);
        free(pixels as *mut c_void);
    }
}

static mut slow_last: f64 = 0.0;
static mut slow_logged: i32 = 0;

pub unsafe fn rs_vk_end_frame() {
    if !vk_recording {
        return;
    }
    if crate::photo::wants_picture(true) {
        let (w, h) = (vkc.target_extent.width as i32, vkc.target_extent.height as i32);
        photo_picture(w, h, rs_vk_read_window);
    }
    if crate::photo::is_on() {
        // The passes below read their image through the draws' descriptor set, and this frame may have no draw after a pass with its own set, or
        // (after the read above) none at all in this command buffer.
        vk_draw_frame_start();
    }
    vk_post_frame(vk_frames.0[vk_frame_index as usize].cmd); // brightness, the badge (as modern_swap_buffers before a capture)
    if crate::photo::wants_picture(false) {
        photo_picture(vkc.extent.width as i32, vkc.extent.height as i32, rs_vk_read_swapchain);
    }
    if vkh_capture_wanted() != 0 {
        // Agent mode's capture (modern/display.cpp) of the finished picture.
        let w = vkc.extent.width as i32;
        let h = vkc.extent.height as i32;
        // malloc, not the game's operator new (it allocates from the current mempool).
        let pixels = malloc(w as usize * h as usize * 4) as *mut u8;
        if !pixels.is_null() {
            rs_vk_read_swapchain(0, 0, w, h, pixels);
            vkh_capture_bgra(pixels, w, h);
            free(pixels as *mut c_void);
        }
    }
    if vkh_pix_trace_wanted() != 0 {
        let w = vkc.extent.width as i32;
        let h = vkc.extent.height as i32;
        let pixels = vkh_pix_trace_buffer(w, h);
        if !pixels.is_null() {
            rs_vk_read_swapchain(0, 0, w, h, pixels);
            vkh_pix_trace_picture(pixels, w, h, 0, c"vk".as_ptr());
        }
    }
    rs_vk_suspend_rendering();
    let f: *mut VkFrame = &raw mut vk_frames.0[vk_frame_index as usize];
    rs_vk_image_barrier(
        (*f).cmd,
        vkc.images[vk_image_index as usize],
        vk::ImageAspectFlags::COLOR,
        vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        vk::ImageLayout::PRESENT_SRC_KHR,
        vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
        vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
        vk::PipelineStageFlags2::NONE,
        vk::AccessFlags2::empty(),
    );
    vk_submit(true);
    let pi = vk::PresentInfoKHR {
        wait_semaphore_count: 1,
        p_wait_semaphores: (&raw const vk_render_done.0 as *const vk::Semaphore).add(vk_image_index as usize),
        swapchain_count: 1,
        p_swapchains: &raw const vkc.swapchain,
        p_image_indices: &raw const vk_image_index,
        ..Default::default()
    };
    let t0 = if vk_timing { rs_vk_now_ms() } else { 0.0 };
    let r = vkf!(vkQueuePresentKHR)(vkc.queue, &pi);
    if vk_timing {
        vk_stats.present_ms += rs_vk_now_ms() - t0;
    }
    if r == vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT {
        vk_fse_lost(c"present");
    }
    if r == vk::Result::ERROR_OUT_OF_DATE_KHR || r == vk::Result::SUBOPTIMAL_KHR || r == vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT {
        vkc.extent.width = 0; // recreated at the next frame
    }
    vk_recording = false;
    vk_frame_index = (vk_frame_index + 1) % VK_FRAMES as i32;
    crate::real_shadows::frame_done();
    if vk_timing {
        let now = rs_vk_now_ms();
        if slow_last != 0.0 && now - slow_last > 25.0 {
            let l = slow_logged;
            slow_logged += 1;
            if l < 500 {
                vlog!(
                    "slow frame %.1f ms: %d textures (%u KB) in %.1f ms, %d stalls in %.1f ms; waits: fence %.1f, acquire %.1f, present %.1f ms",
                    now - slow_last,
                    vk_stats.textures,
                    (vk_stats.upload_bytes >> 10) as u32,
                    vk_stats.texture_ms,
                    vk_stats.stalls,
                    vk_stats.stall_ms,
                    vk_stats.fence_ms,
                    vk_stats.acquire_ms,
                    vk_stats.present_ms
                );
            }
        }
        slow_last = now;
        vk_stats = VkFrameStats::ZERO;
        rs_vk_present_intervals(now);
    }
}

const PI_N: usize = 240;
static mut pi_last: f64 = 0.0;
static mut pi_ms: [f64; PI_N] = [0.0; PI_N];
static mut pi_n: usize = 0;
static mut pi_logged: i32 = 0;

// Under [Debug] VulkanTiming, the time from one present to the next, summed up every 240 frames.
pub unsafe fn rs_vk_present_intervals(now: f64) {
    if pi_last != 0.0 {
        pi_ms[pi_n] = now - pi_last;
        pi_n += 1;
    }
    pi_last = now;
    if pi_n < PI_N {
        return;
    }
    pi_n = 0;
    let (mut sum, mut sq, mut lo, mut hi) = (0.0f64, 0.0f64, pi_ms[0], pi_ms[0]);
    for i in 0..PI_N {
        sum += pi_ms[i];
        sq += pi_ms[i] * pi_ms[i];
        lo = if pi_ms[i] < lo { pi_ms[i] } else { lo };
        hi = if pi_ms[i] > hi { pi_ms[i] } else { hi };
    }
    let mean = sum / PI_N as f64;
    let var = sq / PI_N as f64 - mean * mean;
    let mut over = 0i32; // frames more than half again as long as the mean (a missed refresh or a hitch)
    for i in 0..PI_N {
        over += (pi_ms[i] > mean * 1.5) as i32;
    }
    let l = pi_logged;
    pi_logged += 1;
    if l < 200 {
        vlog!(
            "present: %d frames, mode %d, %.2f ms mean (%.1f fps), sd %.2f, min %.2f, max %.2f, %d over 1.5x mean",
            PI_N as i32,
            vkc.present_mode.as_raw(),
            mean,
            1000.0 / mean,
            if var > 0.0 { sqrt(var) } else { 0.0 },
            lo,
            hi,
            over
        );
    }
}

pub unsafe fn rs_vk_game_to_window(scale: *mut f32, off_x: *mut f32, off_y: *mut f32) {
    let (mut cw, mut ch, mut ox, mut oy) = (0, 0, 0, 0);
    let mut s = 0.0f64;
    if display_map(&mut cw, &mut ch, &mut s, &mut ox, &mut oy) {
        let r = vkc.render_scale;
        *scale = s as f32 * r;
        *off_x = ox as f32 * r;
        *off_y = oy as f32 * r;
    } else {
        *scale = 1.0;
        *off_x = 0.0;
        *off_y = 0.0;
    }
}

// ---- vk.h's entries (the glue's public names call these through host_vk_device.rs) ----
// gr_opengl_init_context: the mode reset, both stages unbound after the first time, the clip rectangle's projection,
// and the first time the texture cache. The surface stays: the game keeps its window.
pub unsafe fn rs_vk_init_context_body() {
    vkh_mode_invalidate();
    if vk_context_initialized {
        vkh_tcache_unbind(0);
        vkh_tcache_unbind(1);
    }
    vkh_set_viewport();
    if !vk_context_initialized {
        vk_context_initialized = true;
        vkh_texture_init();
    }
}

pub unsafe fn rs_vk_close_body() {
    vk_shutdown();
}

pub unsafe fn rs_vk_flip_body() {
    rs_vk_end_frame();
    vkh_tcache_frame();
}

// modern/display.cpp's focus handling under [Display] Mode=Exclusive: losing the focus gives the display back at
// once; gaining it only marks the swapchain to be made again at the next frame (the window may be inside a frame's
// recording here: WM_ACTIVATE from the game's message pump).
pub unsafe fn rs_vk_window_active_body(active: bool) {
    if vkc.device == vk::Device::null() || !vkc.fse_available {
        return;
    }
    if !active {
        if vkc.swapchain != vk::SwapchainKHR::null() && vkc.fse_acquired {
            let rel = vkf!(vkReleaseFullScreenExclusiveModeEXT)(vkc.device, vkc.swapchain);
            htrace!("vkReleaseFullScreenExclusiveModeEXT focus-lost -> %d", rel.as_raw());
            vlog!("full-screen exclusive: released (focus lost)");
        }
        vkc.fse_acquired = false;
        vkc.fse_reacquire = false;
    } else {
        vkc.fse_reacquire = true;
    }
}

// ---- VSync, RenderScale, the window's size (settings/live.rs, round 19) and the look (round 22) while the game runs ----
static mut live_vsync: Option<bool> = None; // None: the ini's
static mut live_view_due: bool = false; // changed while minimised: the viewport at the first frame with a picture
static mut live_fail: i32 = 0; // the agent's "applysetting fail N": the next N new swapchains count as refused

pub unsafe fn live_vsync_now() -> bool {
    live_vsync.unwrap_or_else(|| ini_int(c"Experimental", c"VSync", 0) != 0)
}
pub unsafe fn live_scale_now() -> f32 {
    vkc.render_scale
}
pub unsafe fn live_fail_next(n: i32) {
    live_fail = n;
}
/// For the agent: the swapchain's size, what the game draws into, the present mode, validation messages.
pub unsafe fn live_measured() -> (u32, u32, u32, u32, i32, i32) {
    (vkc.extent.width, vkc.extent.height, vkc.target_extent.width, vkc.target_extent.height, vkc.present_mode.as_raw(), vkc.validation_errors)
}

/// What a frame has recorded so far is sent and waited for, and its picture is not shown: the swapchain it belongs to goes.
unsafe fn live_drop_frame() {
    if !vk_recording {
        return;
    }
    rs_vk_suspend_rendering();
    let f: *mut VkFrame = &raw mut vk_frames.0[vk_frame_index as usize];
    vk_submit(false);
    vkf!(vkWaitForFences)(vkc.device, 1, &raw const (*f).done, vk::TRUE, u64::MAX);
    vk_recording = false;
    vk_frame_index = (vk_frame_index + 1) % VK_FRAMES as i32;
}

/// PixelLight, Shadows, AmbientShade, Glow or AnisotropicFilter changed (their modules know the new values). The GPU is idle, the depth picture is made anew after this.
unsafe fn live_look() -> bool {
    crate::real_shadows::live_look();
    crate::ambient_shade::live_look();
    crate::glow::live_look();
    let format = vk_choose_depth_format();
    if format != vkc.depth_format {
        // a card that cannot read the depth format it had
        vkc.depth_format = format;
        if !vk_draw_set_samples() || !vk_post_set_samples() {
            return false;
        }
    }
    crate::host_vk_draw::live_look()
}

/// A new swapchain with this VSync and render scale, for the window as it is now; `look`: for `live_look` too. False: something of it could not be made;
/// the caller calls again with the old values. (Vulkan retires the old swapchain with the attempt, so it cannot simply be kept: it is made again.)
pub unsafe fn live_remake(vsync: bool, scale: f32, look: bool) -> bool {
    if vkc.device == vk::Device::null() {
        return false;
    }
    let samples = vkc.samples;
    live_drop_frame();
    vkf!(vkDeviceWaitIdle)(vkc.device);
    live_vsync = Some(vsync);
    vkc.render_scale = scale;
    let looks = !look || live_look();
    let (w, h) = client_size(vkc.hwnd);
    if w <= 0 || h <= 0 {
        vkc.extent.width = 0; // minimised: at the next frame with a picture
        live_view_due = true;
        return looks;
    }
    let made = vk_create_swapchain();
    let ok = made && vkc.render_scale == scale && vkc.samples == samples && looks && (!look || (crate::real_shadows::live_ready() && crate::ambient_shade::live_ready() && crate::glow::live_ready()));
    if vkc.samples != samples {
        vkc.samples = samples; // vk_create_swapchain gave up antialiasing for this size
        if !vk_draw_set_samples() || !vk_post_set_samples() {
            vlog!("remaking the pipelines for %d samples failed", samples.as_raw() as i32);
        }
        vkc.extent.width = 0;
    }
    if ok {
        vkh_set_viewport();
    }
    ok
}
