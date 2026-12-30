//! `[Display] Shadows` (round 21, 2026-12-29, notes/r21-shadows.md): `Original` the round shadow under a character, `Off` none, `Real` its own
//! moving shape, thrown on what the picture shows (Vulkan; under OpenGL `Real` is `Original`).
//!
//! The order of a frame: `frame_start` (shadow_list_clear); `character` for each character near enough (shadows_draw_characters); `mesh` for
//! each mesh a character or its weapon draws (the hook in scene_mesh.rs, between `drawing(c)` and `drawing(null)` of render_scene.rs);
//! `render` in the place of the round shadows, after the level and most characters and before what is transparent. A character that fades is
//! drawn after that, so its triangles of the frame before are used.
//!
//! All state is this module's own; the game's data is only read (no random number, no light selection), so what the game computes is the same.

pub mod math;

/// Pixels of a tile's side, tiles across and down the atlas.
pub const TILE: u32 = 512;
pub const ACROSS: u32 = 6;
pub const DOWN: u32 = 4;
/// Characters with a shadow at once: the nearest.
pub const MOST: usize = (ACROSS * DOWN) as usize;
/// From this distance on a character casts none.
pub const REACH: f32 = 32.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Original,
    Off,
    Real,
}
/// The ini's word, in any case; anything else is the original.
pub fn mode_of(word: &[u8]) -> Mode {
    if word.eq_ignore_ascii_case(b"Off") {
        Mode::Off
    } else if word.eq_ignore_ascii_case(b"Real") {
        Mode::Real
    } else {
        Mode::Original
    }
}

#[cfg(not(test))]
mod light;
#[cfg(not(test))]
mod vk;
#[cfg(not(test))]
pub use game::*;
/// The scene's camera, for ambient_shade too.
#[cfg(not(test))]
pub use vk::camera;
/// For host_vk_device, which the tests compile too.
#[cfg(test)]
mod no_game {
    pub unsafe fn wants_depth() -> bool {
        false
    }
    pub unsafe fn live_look() {}
    pub unsafe fn live_ready() -> bool {
        true
    }
    pub unsafe fn close() {}
    pub unsafe fn frame_done() {}
}
#[cfg(test)]
pub use no_game::*;

#[cfg(not(test))]
mod game {
    use super::math::{self, V};
    use super::{light, mode_of, vk, Mode, MOST, REACH};
    use crate::host_vk_device::sys::ini_str32;
    use alloc::vec::Vec;
    use core::ptr::{addr_of, addr_of_mut, null};

    /// One mesh as it was skinned: its points in the model's space, its triangles, and the model's place.
    #[derive(Clone, Copy)]
    pub struct Draw {
        pub owner: *const u8,
        /// The character's body, not a thing it holds.
        pub body: bool,
        pub alpha: u8,
        pub vertices: (usize, usize),
        pub indices: (usize, usize),
        pub pos: V,
        pub orient: [V; 3],
    }
    #[derive(Clone)]
    pub struct Meshes {
        pub draws: Vec<Draw>,
        pub vertices: Vec<V>,
        pub indices: Vec<u16>,
    }
    impl Meshes {
        const fn new() -> Self {
            Self { draws: Vec::new(), vertices: Vec::new(), indices: Vec::new() }
        }
    }
    #[derive(Clone, Copy)]
    struct Character {
        c: *const u8,
        pos: V,
        dist: f32,
    }
    /// A character ready for the pass.
    pub struct Caster {
        pub fit: math::Fit,
        pub to_light: V,
        pub dark: f32,
        pub low: f32,
        /// Its meshes: (of this frame, index into the draws).
        pub draws: Vec<(bool, usize)>,
    }

    struct State {
        mode: Option<Mode>,
        /// This frame's meshes and the frame's before.
        now: Meshes,
        before: Meshes,
        characters: Vec<Character>,
        owner: *const u8,
    }
    static mut S: State = State { mode: None, now: Meshes::new(), before: Meshes::new(), characters: Vec::new(), owner: null() };
    fn s() -> *mut State {
        addr_of_mut!(S)
    }

    /// The shadows drawn now: the choice, or the original's while the player compares.
    pub unsafe fn mode() -> Mode {
        if crate::look::original() { Mode::Original } else { chosen() }
    }
    /// While the game runs; under Vulkan the depth picture has to follow (host_vk_device's `live_remake`).
    pub unsafe fn set_live(m: Mode) {
        (*s()).mode = Some(m);
    }
    /// The GPU is idle: what is not needed any more goes; a failure gets another try.
    pub unsafe fn live_look() {
        if chosen() != Mode::Real || vk::failed() {
            vk::close();
        }
    }
    /// They are not real ones, or all of it could be made.
    pub unsafe fn live_ready() -> bool {
        chosen() != Mode::Real || vk::ready()
    }
    /// The ini's choice, read once, or what the settings pages changed it to. The depth picture is made for it.
    pub unsafe fn chosen() -> Mode {
        if let Some(m) = (*s()).mode {
            return m;
        }
        let b = ini_str32(c"Display", c"Shadows", c"Real");
        let b = b.map(|c| c as u8);
        let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        let m = mode_of(&b[..n]);
        (*s()).mode = Some(m);
        m
    }
    /// The depth picture must be readable: asked while the Vulkan device is made.
    pub unsafe fn wants_depth() -> bool {
        chosen() == Mode::Real
    }
    /// Real shadows are drawn: chosen, Vulkan in use, and all of it could be made.
    pub unsafe fn real() -> bool {
        mode() == Mode::Real && crate::host_vk_draw::active() && vk::ready()
    }
    pub unsafe fn close() {
        vk::close();
    }
    /// What the next frame reads of the last one, for the photo mode (photo/keep.rs).
    pub struct Memory(Meshes, light::Memory);
    pub unsafe fn memory() -> Memory {
        Memory((*s()).now.clone(), light::memory())
    }
    pub unsafe fn remember(m: &Memory) {
        (*s()).now = m.0.clone();
        light::remember(&m.1);
    }

    /// A frame was presented.
    pub unsafe fn frame_done() {
        vk::frame_done();
    }

    pub unsafe fn frame_start() {
        let st = &mut *s();
        if mode() != Mode::Real {
            if !(st.now.draws.is_empty() && st.before.draws.is_empty()) {
                // switched off: these shapes would be old when they are switched on again
                (st.now, st.before) = (Meshes::new(), Meshes::new());
                st.characters.clear();
                st.owner = null();
            }
            return;
        }
        core::mem::swap(&mut st.now, &mut st.before);
        st.now.draws.clear();
        st.now.vertices.clear();
        st.now.indices.clear();
        st.characters.clear();
        st.owner = null();
    }
    /// A character of the scene that may cast a shadow; `dist` as the round shadows measure it.
    pub unsafe fn character(c: *const u8, pos: V, dist: f32) {
        if dist < REACH {
            (*s()).characters.push(Character { c, pos, dist });
        }
    }
    /// The meshes drawn from here on are this character's (null: nobody's, as in the inventory).
    pub unsafe fn drawing(c: *const u8) {
        (*s()).owner = if mode() == Mode::Real { c } else { null() };
    }
    /// The hook of scene_mesh.rs: one skinned sub-mesh. `dup[j]` >= 0: point j is point j - dup[j].
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn mesh(model: *const V, dup: *const i16, n: usize, tris: *const crate::host_vk_draw::ffi::Tri, n_tris: usize, hide_mask: i32, pos: *const V, orient: *const [V; 3], alpha: i32, body: bool) {
        let st = &mut *s();
        if st.owner.is_null() || n == 0 {
            return;
        }
        if !st.characters.iter().any(|c| c.c == st.owner) {
            return;
        }
        let m = &mut st.now;
        let (v0, i0) = (m.vertices.len(), m.indices.len());
        for j in 0..n {
            let d = *dup.add(j);
            let p = if d >= 0 && d as usize <= j { if d == 0 { *model.add(j) } else { m.vertices[v0 + j - d as usize] } } else { *model.add(j) };
            m.vertices.push(p);
        }
        for t in 0..n_tris {
            let tri = &*tris.add(t);
            if hide_mask & tri.flags as i32 != 0 || tri.v.iter().any(|v| *v < 0 || *v as usize >= n) {
                continue;
            }
            m.indices.extend(tri.v.iter().map(|v| *v as u16));
        }
        let (nv, ni) = (m.vertices.len() - v0, m.indices.len() - i0);
        m.draws.push(Draw { owner: st.owner, body, alpha: alpha.clamp(0, 255) as u8, vertices: (v0, nv), indices: (i0, ni), pos: *pos, orient: *orient });
    }

    /// In the place of the round shadows.
    pub unsafe fn render() {
        let st = &mut *s();
        st.characters.sort_unstable_by(|a, b| a.dist.total_cmp(&b.dist));
        let mut casters: Vec<Caster> = Vec::new();
        for c in st.characters.iter() {
            if casters.len() == MOST {
                break;
            }
            // The body: this frame's when it is drawn already, else the frame's before. What it holds is always drawn before.
            let of = |m: &Meshes, now: bool, body: bool| -> Vec<(bool, usize)> {
                // Not from where it stood before a level change or a jump: a character is not that fast.
                let here = |p: V| math::dot(math::sub(p, c.pos), math::sub(p, c.pos)) < 9.0;
                m.draws.iter().enumerate().filter(|(_, d)| d.owner == c.c && d.body == body && (now || here(d.pos))).map(|(i, _)| (now, i)).collect()
            };
            let mut draws = of(&st.now, true, true);
            if draws.is_empty() {
                draws = of(&st.before, false, true);
            }
            if draws.is_empty() {
                continue;
            }
            draws.extend(of(&st.now, true, false));
            let get = |(now, i): (bool, usize)| if now { (&st.now, st.now.draws[i]) } else { (&st.before, st.before.draws[i]) };
            let alpha = get(draws[0]).1.alpha;
            let lit = light::at(c.c, math::add(c.pos, [0.0, 1.0, 0.0]));
            let axes = math::axes(lit.to_light);
            let mut b = math::Bounds::NONE;
            for d in draws.iter() {
                let (m, d) = get(*d);
                for v in &m.vertices[d.vertices.0..d.vertices.0 + d.vertices.1] {
                    b.point(&axes, math::add(d.pos, math::add(math::add(math::mul(d.orient[0], v[0]), math::mul(d.orient[1], v[1])), math::mul(d.orient[2], v[2]))));
                }
            }
            let dark = lit.darkness * math::far_fade(c.dist) * alpha as f32 / 255.0;
            if !b.usable() || dark < 0.004 {
                continue;
            }
            casters.push(Caster { fit: math::fit(&axes, &b), to_light: lit.to_light, dark, low: b.low, draws });
        }
        light::frame_end();
        if !casters.is_empty() {
            vk::render(&casters, &*addr_of!(st.now), &*addr_of!(st.before));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_word_in_the_ini() {
        assert_eq!([&b"real"[..], b"OFF", b"Original", b"", b"yes"].map(mode_of), [Mode::Real, Mode::Off, Mode::Original, Mode::Original, Mode::Original]);
    }
}
