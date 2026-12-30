//! Display settings that change while the game runs, without a restart (round 19, 2026-12-25, notes/r19-live.md). Two functions for the settings
//! pages: `can_apply` (is this setting one of them, now?) and `apply` (use these values). Nothing here writes summonerfix.ini.
//!
//! `apply` is all or nothing: when a part fails (a swapchain the driver refuses), everything goes back to what it was and the reason is returned.
//! Called with the old values it puts everything back. It runs on the game's thread, between two frames or in the window's messages; a frame that
//! was begun under Vulkan is dropped. The work is done where the start does it: features/display.rs (frame cap, field of view, VSync under
//! OpenGL), host_display/display.rs (the window), host_vk_device (the swapchain). Since round 22 (notes/r22-look.md) also what look.rs has: the
//! filter, the smaller copies, the shadows, the light per pixel, the shading in corners and the glow; their own modules keep the values.
use super::ini::{atof, atoi};
use crate::real_shadows::{mode_of, Mode as Shadows};
use alloc::format;
use alloc::string::String;

/// What is in use. Text from the ini becomes one of these the way the start reads it, so equal text gives equal bits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub borderless: bool,
    pub w: i32,
    pub h: i32,
    pub vsync: bool,
    /// 0: no cap of ours.
    pub cap: i32,
    /// 0: the game's own.
    pub fov: f32,
    pub scale: f32,
    pub sharpness: f32,
    pub look: Look,
}

/// The settings of look.rs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub filter: i32,
    pub mipmaps: bool,
    pub shadows: Shadows,
    pub pixel_light: bool,
    pub ambient_shade: bool,
    pub glow: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Mode,
    Width,
    Height,
    VSync,
    Cap,
    Fov,
    Scale,
    Sharpness,
    Filter,
    Mipmaps,
    Shadows,
    PixelLight,
    AmbientShade,
    Glow,
}

const KEYS: [(&str, What); 14] = [
    ("Display.Mode", What::Mode),
    ("Display.WindowWidth", What::Width),
    ("Display.WindowHeight", What::Height),
    ("Experimental.VSync", What::VSync),
    ("Experimental.FrameRateCap", What::Cap),
    ("Display.FieldOfView", What::Fov),
    ("Display.RenderScale", What::Scale),
    ("Display.FsrSharpness", What::Sharpness),
    ("Display.AnisotropicFilter", What::Filter),
    ("Display.Mipmaps", What::Mipmaps),
    ("Display.Shadows", What::Shadows),
    ("Display.PixelLight", What::PixelLight),
    ("Display.AmbientShade", What::AmbientShade),
    ("Display.Glow", What::Glow),
];

fn what(key: &str) -> Option<What> {
    KEYS.iter().find(|k| k.0.eq_ignore_ascii_case(key)).map(|k| k.1)
}

/// The state after the changes. An empty value is the default, as in the ini.
fn plan(old: &State, changes: &[(&str, &str)]) -> Result<State, String> {
    let mut s = *old;
    for &(key, v) in changes {
        let b = v.trim().as_bytes();
        let size = |def| if b.is_empty() { def } else { atoi(b) };
        match what(key).ok_or_else(|| format!("{key} cannot change while the game runs"))? {
            What::Mode if v.trim().eq_ignore_ascii_case("Exclusive") => return Err("exclusive full screen needs a restart".into()),
            What::Mode => s.borderless = !v.trim().eq_ignore_ascii_case("Window"),
            What::Width => s.w = size(1600),
            What::Height => s.h = size(1200),
            What::VSync => s.vsync = atoi(b) != 0,
            What::Cap => s.cap = atoi(b),
            What::Fov => s.fov = atof(b) as f32,
            What::Scale => s.scale = crate::host_vk_device::device::render_scale(if b.is_empty() { 1.0 } else { atof(b) }),
            What::Sharpness => s.sharpness = crate::host_vk_device::post::fsr_sharpness(if b.is_empty() { 0.2 } else { atof(b) }),
            What::Filter => s.look.filter = crate::texture_filter::level(atoi(b)),
            What::Mipmaps => s.look.mipmaps = atoi(b) == 1,
            What::Shadows => s.look.shadows = mode_of(b),
            What::PixelLight => s.look.pixel_light = atoi(b) == 1,
            What::AmbientShade => s.look.ambient_shade = atoi(b) != 0,
            What::Glow => s.look.glow = atoi(b) != 0,
        }
    }
    if s.w <= 0 || s.h <= 0 {
        return Err(format!("a window of {} x {} is not possible", s.w, s.h));
    }
    Ok(s)
}

/// The game, or the tests' stand-in for it.
trait Game {
    fn now(&self) -> State;
    fn vulkan(&self) -> bool;
    fn window_ok(&self) -> bool;
    fn window(&mut self, s: &State) -> bool;
    /// OpenGL's swap interval; under Vulkan only noted.
    fn vsync(&mut self, on: bool) -> bool;
    /// The new look, for the modules that draw it. OpenGL's follows by itself, Vulkan's with `remake`.
    fn look(&mut self, l: &Look);
    /// Vulkan: a new swapchain for the window as it is; `look`: and what a new look needs.
    fn remake(&mut self, s: &State, look: bool) -> bool;
    /// What cannot fail: the cap, the field of view, the sharpness.
    fn rest(&mut self, s: &State);
}

/// From one state to another. `all`: goes on after a failure (the way back).
fn go(g: &mut dyn Game, from: &State, to: &State, all: bool) -> Result<(), &'static str> {
    let mut r = Ok(());
    let mut check = |ok: bool, what: &'static str| {
        if !ok && r.is_ok() {
            r = Err(what);
        }
        r.is_ok() || all
    };
    let window = (from.borderless, from.w, from.h) != (to.borderless, to.w, to.h);
    if window && !check(g.window(to), "Windows did not change the window") {
        return r;
    }
    if from.vsync != to.vsync && !check(g.vsync(to.vsync), "the graphics driver did not take the VSync setting") {
        return r;
    }
    let look = from.look != to.look;
    if look {
        g.look(&to.look);
    }
    if g.vulkan() && (window || look || from.vsync != to.vsync || from.scale != to.scale) && !check(g.remake(to, look), "Vulkan could not make the picture for these settings") {
        return r;
    }
    g.rest(to);
    r
}

fn run(g: &mut dyn Game, changes: &[(&str, &str)]) -> Result<(), String> {
    let old = g.now();
    let mut new = plan(&old, changes)?;
    if !g.vulkan() {
        // nothing to do under OpenGL, now or after a restart
        (new.scale, new.sharpness) = (old.scale, old.sharpness);
        (new.look.pixel_light, new.look.ambient_shade, new.look.glow) = (old.look.pixel_light, old.look.ambient_shade, old.look.glow);
    }
    if new == old {
        return Ok(());
    }
    if (old.borderless, old.w, old.h) != (new.borderless, new.w, new.h) && !g.window_ok() {
        return Err("the window cannot change now".into());
    }
    go(g, &old, &new, false).map_err(|e| match go(g, &new, &old, true) {
        Ok(()) => format!("{e}; the old settings are back"),
        Err(b) => format!("{e}; going back failed too: {b}"),
    })
}

#[cfg(not(test))]
struct Real;

#[cfg(not(test))]
mod real {
    use super::*;
    use crate::features::display as feat;
    use crate::host_display::display;
    use crate::host_vk_device::{device, post};
    use crate::{ambient_shade, glow, host_vk_draw, mipmaps, real_shadows, texture_filter};

    impl Game for Real {
        fn now(&self) -> State {
            unsafe {
                let (borderless, w, h) = display::live_window();
                let (cap, fov, vsync) = feat::live_now();
                let look = Look { filter: texture_filter::wanted(), mipmaps: mipmaps::chosen(), shadows: real_shadows::chosen(), pixel_light: host_vk_draw::pixel_light(), ambient_shade: ambient_shade::wanted(), glow: glow::on() };
                State { borderless, w, h, vsync, cap, fov, scale: device::live_scale_now(), sharpness: post::live_sharpness(None), look }
            }
        }
        fn vulkan(&self) -> bool {
            display::live_vulkan()
        }
        fn window_ok(&self) -> bool {
            display::live_window_ok()
        }
        fn window(&mut self, s: &State) -> bool {
            unsafe { display::live_set_window(s.borderless, s.w, s.h) }
        }
        fn vsync(&mut self, on: bool) -> bool {
            unsafe { feat::live_vsync(on) }
        }
        fn look(&mut self, l: &Look) {
            unsafe {
                if l.filter != texture_filter::wanted() {
                    texture_filter::set_live(l.filter);
                }
                mipmaps::set_live(l.mipmaps);
                real_shadows::set_live(l.shadows);
                host_vk_draw::set_pixel_light(l.pixel_light);
                ambient_shade::set_live(l.ambient_shade);
                glow::set_live(l.glow);
            }
        }
        fn remake(&mut self, s: &State, look: bool) -> bool {
            unsafe { device::live_remake(s.vsync, s.scale, look) }
        }
        fn rest(&mut self, s: &State) {
            unsafe {
                feat::live_cap_and_fov(s.cap, s.fov);
                post::live_sharpness(Some(s.sharpness));
            }
        }
    }

    /// Can this setting ("Section.Key", as in summonerfix.ini) change now, without a restart? The window's three only while it is not exclusive full
    /// screen. True for what only Vulkan has under OpenGL too: it does nothing there, and a restart would not change that. `Mode` can be
    /// live, but its value Exclusive is not (see `can_apply_value`).
    pub unsafe fn can_apply(key: &str) -> bool {
        match what(key) {
            Some(What::Mode | What::Width | What::Height) => display::live_window_ok(),
            w => w.is_some(),
        }
    }

    /// Uses these values from now on: ("Section.Key", the text as in summonerfix.ini). All or nothing; Err says why, for the player to read.
    pub unsafe fn apply(changes: &[(&str, &str)]) -> Result<(), String> {
        run(&mut Real, changes)
    }

    /// For the agent's applysetting.
    pub unsafe fn fail_next(n: i32) {
        device::live_fail_next(n);
    }
    pub unsafe fn describe() -> String {
        let s = Real.now();
        let (cw, ch) = display::live_client();
        let (interval, dt, vfov) = feat::live_measured();
        let l = s.look;
        let mut t = format!("{} {}x{} client {cw}x{ch} vsync {} interval {interval} cap {} dt {dt:.6} fov {} vfov {vfov:.4} filter {} mipmaps {} shadows {:?} light {} corners {} glow {}{}",
                            if s.borderless { "borderless" } else { "window" }, s.w, s.h, s.vsync as i32, s.cap, s.fov, l.filter, l.mipmaps as i32, l.shadows, l.pixel_light as i32,
                            l.ambient_shade as i32, l.glow as i32, if crate::look::original() { " comparing" } else { "" });
        if Real.vulkan() {
            let (w, h, tw, th, mode, errors) = device::live_measured();
            t += &format!(" | swapchain {w}x{h} target {tw}x{th} scale {} sharpness {} mode {mode} validation {errors}", s.scale, s.sharpness);
        }
        t
    }
}
#[cfg(not(test))]
pub use real::{apply, can_apply, describe, fail_next};

/// `can_apply` with the new value: false for Mode=Exclusive.
pub unsafe fn can_apply_value(key: &str, value: &str) -> bool {
    can_apply(key) && !(what(key) == Some(What::Mode) && value.trim().eq_ignore_ascii_case("Exclusive"))
}

// The unit tests have no game.
#[cfg(test)]
pub unsafe fn can_apply(key: &str) -> bool {
    what(key).is_some()
}
#[cfg(test)]
pub unsafe fn apply(_: &[(&str, &str)]) -> Result<(), String> {
    Err("no game".into())
}
#[cfg(test)]
pub unsafe fn fail_next(_: i32) {}
#[cfg(test)]
pub unsafe fn describe() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: Look = Look { filter: 0, mipmaps: false, shadows: Shadows::Original, pixel_light: false, ambient_shade: false, glow: false };
    const START: State = State { borderless: false, w: 1280, h: 960, vsync: false, cap: 0, fov: 0.0, scale: 1.0, sharpness: 0.2, look: LOOK };

    struct Fake {
        s: State,
        vulkan: bool,
        window_ok: bool,
        fail_remakes: i32,
        fail_vsync: bool,
        remakes: i32,
        windows: i32,
    }
    impl Game for Fake {
        fn now(&self) -> State {
            self.s
        }
        fn vulkan(&self) -> bool {
            self.vulkan
        }
        fn window_ok(&self) -> bool {
            self.window_ok
        }
        fn window(&mut self, s: &State) -> bool {
            (self.s.borderless, self.s.w, self.s.h) = (s.borderless, s.w, s.h);
            self.windows += 1;
            true
        }
        fn vsync(&mut self, on: bool) -> bool {
            if self.fail_vsync {
                return false;
            }
            self.s.vsync = on;
            true
        }
        fn look(&mut self, l: &Look) {
            self.s.look = *l;
        }
        fn remake(&mut self, s: &State, _: bool) -> bool {
            self.remakes += 1;
            self.s.scale = s.scale;
            self.fail_remakes -= 1;
            self.fail_remakes < 0
        }
        fn rest(&mut self, s: &State) {
            (self.s.cap, self.s.fov, self.s.sharpness) = (s.cap, s.fov, s.sharpness);
        }
    }
    fn fake(vulkan: bool) -> Fake {
        Fake { s: START, vulkan, window_ok: true, fail_remakes: 0, fail_vsync: false, remakes: 0, windows: 0 }
    }
    const NEW: [(&str, &str); 8] = [("Display.Mode", "Fullscreen"), ("Display.WindowWidth", "800"), ("Display.WindowHeight", "600"), ("Experimental.VSync", "1"),
                                    ("Experimental.FrameRateCap", "60"), ("Display.FieldOfView", "90.5"), ("Display.RenderScale", "0.5"), ("Display.FsrSharpness", "9")];
    const OLD: [(&str, &str); 8] = [("Display.Mode", "Window"), ("Display.WindowWidth", "1280"), ("Display.WindowHeight", "960"), ("Experimental.VSync", "0"),
                                    ("Experimental.FrameRateCap", "0"), ("Display.FieldOfView", ""), ("Display.RenderScale", "1"), ("Display.FsrSharpness", "0.2")];

    #[test]
    fn there_and_back() {
        for vulkan in [false, true] {
            let mut g = fake(vulkan);
            run(&mut g, &NEW).unwrap();
            let (scale, sharpness) = if vulkan { (0.5, 2.0) } else { (1.0, 0.2) };
            assert_eq!(g.s, State { borderless: true, w: 800, h: 600, vsync: true, cap: 60, fov: 90.5, scale, sharpness, look: LOOK });
            run(&mut g, &OLD).unwrap();
            assert_eq!(g.s, START);
            assert_eq!((g.windows, g.remakes), (2, if vulkan { 2 } else { 0 }));
            run(&mut g, &OLD).unwrap(); // nothing to change: nothing is touched
            assert_eq!(g.windows, 2);
        }
    }

    #[test]
    fn a_failure_puts_everything_back() {
        let mut g = fake(true);
        g.fail_remakes = 1;
        assert!(run(&mut g, &NEW).unwrap_err().ends_with("the old settings are back"));
        assert_eq!(g.s, START);
        g.fail_remakes = 2;
        assert!(run(&mut g, &NEW).unwrap_err().contains("going back failed too"));
        assert_eq!(g.s, START);
        let mut g = fake(false);
        g.fail_vsync = true;
        assert!(run(&mut g, &NEW).is_err());
        assert_eq!(State { vsync: false, ..g.s }, START);
    }

    #[test]
    fn refused_before_anything_changes() {
        let mut g = fake(true);
        for bad in [("Display.Renderer", "Vulkan"), ("Display.Mode", "Exclusive"), ("Display.WindowWidth", "0")] {
            assert!(run(&mut g, &[("Experimental.FrameRateCap", "60"), bad]).is_err());
        }
        g.window_ok = false;
        assert!(run(&mut g, &NEW).is_err());
        assert_eq!((g.s, g.windows, g.remakes), (START, 0, 0));
        run(&mut g, &[("Experimental.FrameRateCap", "60")]).unwrap(); // the rest works in exclusive full screen
    }

    #[test]
    fn the_look() {
        // OpenGL: the filter, the smaller copies and the shadows; no new swapchain
        let mut g = fake(false);
        for (text, on) in [("1", true), ("0", false), ("1", true), ("", false)] {
            run(&mut g, &[("Display.Mipmaps", text)]).unwrap();
            assert_eq!((g.s, g.remakes), (State { look: Look { mipmaps: on, ..LOOK }, ..START }, 0));
        }
        for (text, n) in [("16", 16), ("5", 4), ("", 0)] {
            run(&mut g, &[("Display.AnisotropicFilter", text), ("Display.PixelLight", "1"), ("Display.AmbientShade", "1"), ("Display.Glow", "1")]).unwrap();
            assert_eq!((g.s, g.remakes), (State { look: Look { filter: n, ..LOOK }, ..START }, 0));
        }
        // Vulkan: one swapchain for all of them, and everything back when it is refused
        let all = [("Display.AnisotropicFilter", "4"), ("Display.PixelLight", "1"), ("Display.AmbientShade", "1"), ("Display.Shadows", "real"), ("Display.Glow", "1"), ("Display.Mipmaps", "1")];
        let mut g = fake(true);
        run(&mut g, &all).unwrap();
        let on = Look { filter: 4, mipmaps: true, shadows: Shadows::Real, pixel_light: true, ambient_shade: true, glow: true };
        assert_eq!((g.s, g.remakes), (State { look: on, ..START }, 1));
        g.fail_remakes = 1;
        assert!(run(&mut g, &[("Display.Shadows", "Off")]).is_err());
        assert_eq!((g.s, g.remakes), (State { look: on, ..START }, 3));
    }

    #[test]
    fn keys() {
        unsafe {
            assert!(can_apply("display.windowwidth") && can_apply("Experimental.VSync"));
            for no in ["Display.VSync", "Display.Antialiasing", "Display.Renderer", "Display.GameWidth", "VSync", ""] {
                assert!(!can_apply(no), "{no}");
            }
            assert!(can_apply_value("Display.Mode", "Window") && !can_apply_value("Display.Mode", "exclusive"));
        }
        // the names are the ini's: each is in the settings table
        for (k, _) in KEYS {
            let (section, name) = k.split_once('.').unwrap();
            assert!(super::super::table::all().any(|s| match s.store {
                super::super::table::Store::Ini(ref key) => key.section.to_str() == Ok(section) && key.name.to_str() == Ok(name),
                _ => false,
            }), "{k}");
        }
    }
}
