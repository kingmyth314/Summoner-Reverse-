//! `[Display] Glow=1` (round 22, 2026-12-30, notes/r22-glow.md): a soft glow round fire, spells and lamps. Vulkan only.
//!
//! What is a source of light is told by how the game draws it: the polygons of an effect that only
//! add to the picture, and the level's objects marked as lamps. They are kept while the
//! scene is drawn (`polygon`, from draw.rs) and drawn once more into a small picture of their own, which is spread and laid over the scene.
//! So bright walls, snow, the sky, cloth, text and the interface cannot glow. Only the picture changes, no data of the game.

pub mod math;
#[cfg(not(test))]
mod vk;

#[cfg(not(test))]
mod game {
    use super::vk;
    use crate::host_vk_device::device;
    use crate::host_vk_device::sys::ini_int;
    use crate::host_vk_draw::shared::VkVertex;

    static mut ON: Option<bool> = None;
    /// The scene's effects are being drawn.
    static mut TAKING: bool = false;

    pub unsafe fn on() -> bool {
        if let Some(on) = ON {
            return on;
        }
        let on = ini_int(c"Display", c"Glow", 0) != 0;
        ON = Some(on);
        on
    }
    /// On or off from the next frame on; between two frames. The ini's value counts until the first call. False: it cannot be on in this run (OpenGL,
    /// or the GPU refused something; the reason is in the log).
    pub unsafe fn set(want: bool) -> bool {
        ON = Some(want);
        TAKING = false;
        if !want {
            return true;
        }
        if !crate::host_vk_draw::active() {
            return false;
        }
        // A depth picture made while nothing read it is made again.
        if !device::depth_readable() && !(device::depth_can_be_read() && device::live_remake(device::live_vsync_now(), device::live_scale_now())) {
            return false;
        }
        vk::try_again();
        true
    }
    /// The sky and the depth are done, the scene comes.
    pub unsafe fn begin() {
        if on() && crate::host_vk_draw::active() {
            vk::forget();
            TAKING = true;
        }
    }
    #[inline(always)]
    pub unsafe fn taking() -> bool {
        TAKING
    }
    /// A polygon of an effect, as it was just drawn.
    pub unsafe fn polygon(corners: &[VkVertex]) {
        vk::polygon(corners);
    }
    /// Triangles of a level object that the game marks as a lamp (it draws its halo too), as they are drawn.
    pub unsafe fn lamp(corners: impl Iterator<Item = VkVertex>) {
        vk::lamp(corners);
    }
    /// After the scene's effects, before the snow, the texts and the interface.
    pub unsafe fn render() {
        if TAKING {
            TAKING = false;
            vk::render();
        }
    }
    /// The depth picture goes (a new window size, render scale or antialiasing, or the end); the GPU is idle.
    pub unsafe fn depth_gone() {
        vk::depth_gone();
    }
    pub unsafe fn close() {
        TAKING = false;
        vk::close();
    }
}
/// For host_vk_device, which the tests compile too.
#[cfg(test)]
mod game {
    pub unsafe fn on() -> bool {
        false
    }
    pub unsafe fn depth_gone() {}
    pub unsafe fn close() {}
}
pub use game::*;
