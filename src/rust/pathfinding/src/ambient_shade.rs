//! `[Display] AmbientShade=1` (round 21, 2026-12-29, notes/r21-shadows.md): soft shading where surfaces meet, worked out from the depth
//! picture. Vulkan only. A pass over the finished level and characters, before the shadows and all that is transparent:
//! it changes only the picture, and no data of the game.

pub mod math;
#[cfg(not(test))]
mod vk;

#[cfg(not(test))]
mod game {
    use super::vk;
    use crate::host_vk_device::sys::ini_int;

    static mut ON: Option<bool> = None;

    /// The ini's choice, or what the settings pages changed it to; the depth picture is made for it.
    pub unsafe fn wanted() -> bool {
        if let Some(on) = ON {
            return on;
        }
        let on = ini_int(c"Display", c"AmbientShade", 0) != 0;
        ON = Some(on);
        on
    }
    /// While the game runs; under Vulkan the depth picture has to follow (host_vk_device's `live_remake`).
    pub unsafe fn set_live(on: bool) {
        ON = Some(on);
    }
    /// The GPU is idle: what is not needed any more goes; a failure gets another try.
    pub unsafe fn live_look() {
        if !wanted() || vk::failed() {
            vk::close();
        }
    }
    /// It is off, or all of it could be made (there is a depth picture).
    pub unsafe fn live_ready() -> bool {
        !wanted() || vk::ready()
    }
    /// The setting is on, the renderer is Vulkan and the player is not comparing.
    pub unsafe fn shades() -> bool {
        wanted() && !crate::look::original() && crate::host_vk_draw::active()
    }
    /// After the opaque things of the scene, before the shadows. Only when `shades`.
    pub unsafe fn render() {
        vk::render();
    }
    /// The depth picture goes (a new window size, render scale or antialiasing, or the end); the GPU is idle.
    pub unsafe fn depth_gone() {
        vk::depth_gone();
    }
    pub unsafe fn close() {
        vk::close();
    }
}
/// For host_vk_device, which the tests compile too.
#[cfg(test)]
mod game {
    pub unsafe fn wanted() -> bool {
        false
    }
    pub unsafe fn live_look() {}
    pub unsafe fn live_ready() -> bool {
        true
    }
    pub unsafe fn depth_gone() {}
    pub unsafe fn close() {}
}
pub use game::*;
