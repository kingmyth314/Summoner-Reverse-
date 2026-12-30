//! `[Display] AnisotropicFilter` = 0 (off, the original look), 2, 4, 8 or 16: floors and walls seen at a slant stay sharp (round 21, 2026-12-29,
//! src/rust/notes/r21-filter.md). Off, no call reaches OpenGL or Vulkan that was not there before.
//!
//! Which draws: those whose texture repeats, which is the world and the characters. What is clamped (sprites of fire and smoke, movies, the
//! Vulkan picture passes) keeps the plain filter. The interface and the fonts repeat too, but they are never squeezed more one way than the
//! other, and the filter then has nothing to do.
//! OpenGL: a value of the texture object, set when a texture is first bound and where the back end sets whether it repeats (gl_backend.rs), so a
//! change applies while the game runs. (The level's faces bind a texture without setting its mode again, so the second place alone misses them.)
//! Vulkan: the repeating sampler (host_vk_draw/draw.rs), made again when the filter changes.

/// The setting as used: 0, 2, 4, 8 or 16. Another number is lowered to the next of these.
pub fn level(v: i32) -> i32 {
    match v {
        i32::MIN..=1 => 0,
        2..=3 => 2,
        4..=7 => 4,
        8..=15 => 8,
        _ => 16,
    }
}

/// What the renderer gets: the setting, no more than the driver's largest. 0: leave it alone.
pub fn capped(level: i32, max: i32) -> i32 {
    if max < 2 { 0 } else { level.min(max) }
}

pub const TEXTURES: usize = 0xaf0; // gl_backend.rs MAX_BITMAPS

/// The filter of each OpenGL texture, to make a call only when it changes. Each function returns the value to set for the texture that is bound
/// now, or None. While the filter was never on in this run it keeps nothing and returns None.
pub struct GlTextures {
    level: i32,
    used: bool,
    change: u8,              // counts the changes of the level
    seen: [u8; TEXTURES],    // the change each texture has followed
    value: [u8; TEXTURES],   // 0 or 1: the filter is off, OpenGL's own value
    bound: usize,            // on the first texture unit; TEXTURES: none that we know
}
impl GlTextures {
    pub const fn new() -> Self {
        GlTextures { level: 0, used: false, change: 0, seen: [0; TEXTURES], value: [0; TEXTURES], bound: TEXTURES }
    }
    pub fn set_level(&mut self, level: i32) {
        if level != self.level {
            self.level = level;
            self.used = true;
            self.change = self.change.wrapping_add(1);
            self.bound = TEXTURES;
        }
    }
    fn set(&mut self, i: usize, on: bool) -> Option<i32> {
        let v = if on { self.level.max(1) as u8 } else { 1 };
        let old = core::mem::replace(&mut self.value[i], v);
        (old.max(1) != v).then_some(v as i32)
    }
    /// Texture `i` was bound. `fresh`: it is a new object, which repeats and has no filter.
    pub fn bind(&mut self, i: usize, first_unit: bool, fresh: bool) -> Option<i32> {
        if !self.used {
            return None;
        }
        if first_unit {
            self.bound = i;
        }
        if fresh {
            self.value[i] = 1;
        }
        if fresh || self.seen[i] != self.change {
            self.seen[i] = self.change;
            return self.set(i, true);
        }
        None
    }
    /// The texture on the first unit was set to repeat, or to clamp.
    pub fn wrap(&mut self, repeats: bool) -> Option<i32> {
        if !self.used || self.bound == TEXTURES { None } else { self.set(self.bound, repeats) }
    }
    pub fn deleted(&mut self, i: usize) {
        if self.bound == i {
            self.bound = TEXTURES;
        }
    }
}

/// Whether the space-separated list has this name (not only as the start of a longer one).
pub fn has_name(list: &[u8], name: &[u8]) -> bool {
    list.split(|&c| c == b' ').any(|w| w == name)
}

#[cfg(not(test))]
pub use game::*;

// The unit tests have no ini and no log.
#[cfg(test)]
pub unsafe fn wanted() -> i32 {
    0
}
#[cfg(test)]
pub unsafe fn in_use() -> i32 {
    0
}
#[cfg(test)]
pub unsafe fn report(_: &str, want: i32, max: i32) -> i32 {
    capped(want, max)
}

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::host_display::host::{ini_int, log_msg};
    use alloc::format;

    static mut WANTED: i32 = -1; // -1: not read yet
    static mut GL: GlTextures = GlTextures::new();
    static mut GL_DUE: bool = true; // GL's level has to be worked out
    fn gl() -> &'static mut GlTextures {
        unsafe { &mut *(&raw mut GL) }
    }

    /// The setting: the ini's, or what the settings pages changed it to.
    pub unsafe fn wanted() -> i32 {
        if WANTED < 0 {
            WANTED = level(ini_int(c"Display".as_ptr(), c"AnisotropicFilter".as_ptr(), 16));
        }
        WANTED
    }

    /// `wanted`, but 0 while the player compares with the original look.
    pub unsafe fn in_use() -> i32 {
        if crate::look::original() { 0 } else { wanted() }
    }

    /// While the game runs. OpenGL: each texture follows when it is drawn next. Vulkan: host_vk_draw's `live_look` has to follow.
    pub unsafe fn set_live(v: i32) {
        WANTED = v;
        GL_DUE = true;
    }
    /// The player began or ended comparing.
    pub unsafe fn compare_changed() {
        GL_DUE = true;
    }

    /// OpenGL: `GlTextures::bind`. `max` asks the driver for its largest value (0 without the extension): only when the filter is on, once per change.
    pub unsafe fn gl_bind(i: usize, first_unit: bool, fresh: bool, max: unsafe fn() -> i32) -> Option<i32> {
        if GL_DUE {
            GL_DUE = false;
            let want = in_use();
            gl().set_level(if want == 0 { 0 } else { report("opengl", want, max()) });
        }
        gl().bind(i, first_unit, fresh)
    }
    pub fn gl_wrap(repeats: bool) -> Option<i32> {
        gl().wrap(repeats)
    }
    pub fn gl_deleted(i: usize) {
        gl().deleted(i)
    }

    /// `capped`, with a line in the log.
    pub unsafe fn report(who: &str, want: i32, max: i32) -> i32 {
        let n = capped(want, max);
        log_msg(if n == 0 {
            format!("{who}: anisotropic filter {want} asked for, but this graphics card or driver has none: off")
        } else {
            format!("{who}: anisotropic filter {want} asked for, {n} used (at most {max})")
        }.as_bytes());
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!([-5, 0, 1, 2, 3, 4, 7, 8, 15, 16, 99].map(level), [0, 0, 0, 2, 2, 4, 4, 8, 8, 16, 16]);
        assert_eq!([(16, 16), (16, 8), (4, 16), (16, 2), (16, 1), (16, 0), (0, 16)].map(|(l, m)| capped(l, m)), [16, 8, 4, 2, 0, 0, 0]);
    }

    #[test]
    fn off_makes_no_call() {
        let mut g = GlTextures::new();
        g.set_level(0);
        assert_eq!([g.bind(3, true, true), g.wrap(true), g.wrap(false), g.bind(3, true, false), g.bind(4, false, true)], [None; 5]);
    }

    #[test]
    fn a_call_only_when_it_changes() {
        let mut g = GlTextures::new();
        g.set_level(8);
        assert_eq!([g.wrap(true), g.bind(3, true, true), g.wrap(true), g.bind(3, true, false)], [None, Some(8), None, None]);
        assert_eq!([g.wrap(false), g.wrap(false), g.bind(3, true, false), g.wrap(true)], [Some(1), None, None, Some(8)]);
        // the second unit: its own texture gets the filter, the first one's stays the bound one
        assert_eq!([g.bind(5, false, true), g.wrap(false)], [Some(8), Some(1)]);
        // deleted: nothing is bound; a new object starts without a filter
        g.deleted(3);
        assert_eq!([g.wrap(true), g.bind(3, true, true)], [None, Some(8)]);
    }

    #[test]
    fn changed_while_running() {
        let mut g = GlTextures::new();
        assert_eq!(g.bind(3, true, true), None); // before it was ever on
        for (level, v) in [(16, 16), (2, 2), (0, 1), (4, 4)] {
            g.set_level(level);
            assert_eq!([g.wrap(true), g.bind(3, true, false), g.bind(3, true, false), g.wrap(true)], [None, Some(v), None, None]);
        }
    }

    #[test]
    fn extension_names() {
        let l = b"GL_ARB_multitexture GL_EXT_texture_filter_anisotropic_x GL_EXT_abc";
        assert!(has_name(l, b"GL_EXT_abc") && has_name(l, b"GL_ARB_multitexture"));
        assert!(!has_name(l, b"GL_EXT_texture_filter_anisotropic") && !has_name(b"", b"GL_EXT_abc"));
    }
}
