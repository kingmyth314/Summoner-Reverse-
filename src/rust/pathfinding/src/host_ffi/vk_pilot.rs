//! The ash pilot (round 14 step 0, 2026-12-22): uses ash's structs, its function-pointer types and its no-loader entry
//! (`Entry::from_static_fn`), so the static library must compile and link them without std. Not called by the game.
use ash::vk;

/// Builds the instance's ApplicationInfo and InstanceCreateInfo as vk_device.cpp does and returns their sizes; with a
/// non-null `gipa` it also makes ash's function tables from it (the C++ loads vulkan-1.dll and passes the same pointer).
#[no_mangle]
pub unsafe extern "C" fn rs_host_vk_pilot(gipa: Option<vk::PFN_vkGetInstanceProcAddr>) -> u32 {
    let app = vk::ApplicationInfo { api_version: vk::make_api_version(0, 1, 3, 0), ..Default::default() };
    let ci = vk::InstanceCreateInfo { p_application_info: &app, ..Default::default() };
    let mut n = (core::mem::size_of_val(&app) + core::mem::size_of_val(&ci)) as u32;
    if let Some(f) = gipa {
        let entry = ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: f });
        if let Ok(v) = entry.try_enumerate_instance_version() {
            n ^= v.unwrap_or(0);
        }
    }
    n
}
