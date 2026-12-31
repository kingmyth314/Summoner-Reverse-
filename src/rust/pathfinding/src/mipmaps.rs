//! `[Display] Mipmaps` = 0 (the original look), 1 (the default since 2026-12-31): smaller copies for the textures of the world and the characters that come without any (round 22,
//! 2026-12-30, src/rust/notes/r22-picture.md), so fine lines and patterns in the distance do not flicker. Both renderers, live. Off, no call reaches
//! OpenGL or Vulkan that was not there before.
//!
//! Which textures: those the level loader and the model loader ask for (`mesh`). The interface, the fonts, the movies, the lightmaps and the
//! pictures of effects are loaded elsewhere and are never marked. A texture that brings a smaller copy of its own keeps the original's way.
//! The copies are made from the picture as the renderer converted it (RGBA), so both renderers show the same.

use alloc::vec::Vec;

/// The number of pictures from w x h down to 1 x 1, the first included.
pub fn levels(w: usize, h: usize) -> usize {
    w.max(h).max(1).ilog2() as usize + 1
}
/// The bytes of all of them (RGBA).
pub fn bytes(w: usize, h: usize) -> usize {
    (0..levels(w, h)).map(|l| (w >> l).max(1) * (h >> l).max(1) * 4).sum()
}

/// What the alpha channel is for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Alpha {
    /// 255 everywhere.
    None,
    /// Smooth: glass, soft edges.
    Smooth,
    /// Holes: leaves, fences, hair. The mean of the alpha.
    Holes(f32),
}
fn alpha_of(p: &[u8]) -> Alpha {
    let (mut sum, mut between, mut clear, n) = (0u64, 0usize, 0usize, p.len() / 4);
    for a in p.chunks_exact(4).map(|t| t[3]) {
        sum += a as u64;
        clear += (a < 32) as usize;
        between += (32..224).contains(&a) as usize;
    }
    if sum == n as u64 * 255 {
        Alpha::None
    } else if clear > 0 && between * 4 < n {
        Alpha::Holes(sum as f32 / n as f32)
    } else {
        Alpha::Smooth
    }
}

/// One picture from the one before it, twice as large: the mean of 2 x 2 texels (1 x 2 or 2 x 1 at a side of 1). A clear texel's colour does not count:
/// it is not to be seen, and would give leaves a dark rim.
fn halve(src: &[u8], w: usize, h: usize, dst: &mut [u8], opaque: bool) {
    let (nw, dx, dy) = ((w / 2).max(1), if w > 1 { 4 } else { 0 }, if h > 1 { w * 4 } else { 0 });
    for (i, d) in dst.chunks_exact_mut(4).enumerate() {
        let at = (i / nw) * (if h > 1 { 2 } else { 1 }) * w * 4 + (i % nw) * 2 * 4;
        let t = [at, at + dx, at + dy, at + dx + dy].map(|k| &src[k..k + 4]);
        let sum = |c: usize| t.iter().map(|t| t[c] as u32).sum::<u32>();
        let a = if opaque { 1020 } else { sum(3) };
        for c in 0..3 {
            d[c] = if a == 1020 || a == 0 {
                (sum(c) + 2) / 4
            } else {
                (t.iter().map(|t| t[c] as u32 * t[3] as u32).sum::<u32>() + a / 2) / a
            } as u8;
        }
        d[3] = ((a + 2) / 4) as u8;
    }
}

/// How much more contrast the alpha of the smaller copies gets.
const CONTRAST: f32 = 2.0;
/// The alpha of a smaller copy with holes: more contrast, so that holes stay holes and bars stay bars, around the point where the mean stays what it is in
/// the full picture: from afar the leaves cover as much as they do close up.
fn hold_cover(p: &mut [u8], mean: f32) {
    let mut count = [0u32; 256];
    p.chunks_exact(4).for_each(|t| count[t[3] as usize] += 1);
    let n = (p.len() / 4) as f32;
    let to = |a: usize, t: f32| ((a as f32 - t) * CONTRAST + 127.5).clamp(0.0, 255.0);
    let (mut lo, mut hi) = (-128.0f32, 383.0f32);
    for _ in 0..20 {
        let t = (lo + hi) / 2.0;
        let m = count.iter().enumerate().map(|(a, &c)| to(a, t) * c as f32).sum::<f32>() / n;
        if m > mean { lo = t } else { hi = t }
    }
    p.chunks_exact_mut(4).for_each(|t| t[3] = (to(t[3] as usize, hi) + 0.5) as u8);
}

/// `p`: the full picture (RGBA, w x h, powers of two). Out: all the pictures one after another, the full one first, as `levels` and `bytes` count them.
pub fn chain(p: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = alloc::vec![0u8; bytes(w, h)];
    let full = w * h * 4;
    out[..full].copy_from_slice(&p[..full]);
    let alpha = alpha_of(&p[..full]);
    // Each from the plain mean of the one before; then the contrast, on each by itself.
    let sizes = (1..levels(w, h)).map(|l| ((w >> l).max(1), (h >> l).max(1)));
    let (mut at, mut pw, mut ph) = (0, w, h);
    for (nw, nh) in sizes {
        let (from, to) = out[at..].split_at_mut(pw * ph * 4);
        halve(from, pw, ph, &mut to[..nw * nh * 4], alpha == Alpha::None);
        if let (Alpha::Holes(mean), true) = (alpha, at > 0) {
            hold_cover(from, mean);
        }
        at += pw * ph * 4;
        (pw, ph) = (nw, nh);
    }
    out // the last one, a single texel, is the mean itself
}

/// One bit for each entry of the bitmap manager.
pub struct Marks([u32; WORDS]);
const WORDS: usize = 0xaf0 / 32 + 1; // bitmaps/port.rs MAX_BITMAPS
impl Marks {
    pub const fn new() -> Self {
        Marks([0; WORDS])
    }
    pub fn has(&self, i: usize) -> bool {
        self.0.get(i / 32).is_some_and(|w| w >> (i % 32) & 1 != 0)
    }
    /// True when it was not marked before.
    pub fn set(&mut self, i: usize) -> bool {
        let new = !self.has(i);
        if let Some(w) = self.0.get_mut(i / 32) {
            *w |= 1 << (i % 32);
        }
        new
    }
    pub fn clear(&mut self, i: usize) {
        if let Some(w) = self.0.get_mut(i / 32) {
            *w &= !(1 << (i % 32));
        }
    }
    pub fn each(&self, mut f: impl FnMut(usize)) {
        (0..WORDS * 32).filter(|&i| self.has(i)).for_each(&mut f);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::host_display::host::{ini_int, log_msg};
    use alloc::format;

    static mut MARKS: Marks = Marks::new();
    static mut WANTED: i32 = -1; // -1: not read yet
    /// Since the last line in the log: textures, bytes more, milliseconds.
    static mut MADE: (u32, usize, f64) = (0, 0, 0.0);

    extern "C" {
        fn vk_now_ms() -> f64;
    }
    fn marks() -> &'static mut Marks {
        unsafe { &mut *(&raw mut MARKS) }
    }

    /// The setting: the ini's, or what the settings pages changed it to.
    pub unsafe fn chosen() -> bool {
        if WANTED < 0 {
            WANTED = (ini_int(c"Display".as_ptr(), c"Mipmaps".as_ptr(), 1) == 1) as i32;
        }
        WANTED == 1
    }
    /// It is on and the player is not comparing (look.rs).
    unsafe fn on() -> bool {
        chosen() && !crate::look::original()
    }

    /// The level loader or the model loader got this texture (`bm` as rs_bitmaps_load returned it).
    pub unsafe fn mesh(bm: i32) {
        if bm < 0 {
            return;
        }
        let n = crate::bitmaps::rs_bitmaps_get_num_frames(bm, core::ptr::null_mut());
        for i in bm..=if n > 1 { bm + n } else { bm } {
            // One that the renderer has already (something else loaded it before) is made again when it is drawn next.
            if marks().set(i as usize) && on() {
                crate::gr2d::rs_gr2d_tcache_free(i);
            }
        }
    }
    /// A copy of a texture under another handle.
    pub unsafe fn same(from: i32, to: i32) {
        if from >= 0 && marks().has(from as usize) {
            mesh(to);
        }
    }
    /// The bitmap manager's entry is free: the next texture there is another one.
    pub unsafe fn forget(i: i32) {
        marks().clear(i as usize);
    }

    /// While the game runs: each texture follows when it is drawn next.
    pub unsafe fn set_live(want: bool) {
        if chosen() != want {
            WANTED = want as i32;
            again();
        }
    }
    /// The player pressed or released the key that shows the original look.
    pub unsafe fn compare_changed() {
        if chosen() {
            again();
        }
    }
    unsafe fn again() {
        marks().each(|i| crate::gr2d::rs_gr2d_tcache_free(i as i32));
    }

    /// The renderer makes texture `i` of w x h texels in a picture of tex_w x tex_h with `levels` pictures of its own: whether it gets smaller copies.
    /// `format`: one with colours. A texture that does not fill its picture (no power of two) is left alone.
    pub unsafe fn wanted(i: usize, format: i32, levels: i32, size: (i32, i32), tex: (i32, i32)) -> bool {
        levels == 1 && size == tex && (size.0 > 1 || size.1 > 1) && (3..=7).contains(&format) && marks().has(i) && on()
    }
    /// `super::chain`, counted for the log.
    pub unsafe fn make(p: &[u8], w: i32, h: i32) -> Vec<u8> {
        let t = vk_now_ms();
        let v = chain(p, w as usize, h as usize);
        let m = &mut *(&raw mut MADE);
        *m = (m.0 + 1, m.1 + v.len() - (w * h * 4) as usize, m.2 + vk_now_ms() - t);
        v
    }
    /// After a level's textures were made.
    pub unsafe fn report() {
        let (n, bytes, ms) = core::mem::replace(&mut *(&raw mut MADE), (0, 0, 0.0));
        if n > 0 {
            log_msg(format!("Mipmaps=1: smaller copies for {n} textures, {} KB, {ms:.0} ms", bytes / 1024).as_bytes());
        }
    }
}
/// For the settings page (settings/live.rs) and the renderers, which the tests compile without the game.
#[cfg(test)]
pub unsafe fn on() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
        (0..w * h).flat_map(|i| f(i % w, i / w)).collect()
    }
    fn level(c: &[u8], w: usize, h: usize, l: usize) -> Vec<[u8; 4]> {
        let at: usize = (0..l).map(|l| (w >> l).max(1) * (h >> l).max(1) * 4).sum();
        c[at..at + (w >> l).max(1) * (h >> l).max(1) * 4].chunks_exact(4).map(|t| [t[0], t[1], t[2], t[3]]).collect()
    }
    fn cover(l: &[[u8; 4]]) -> f32 {
        l.iter().map(|t| t[3] as f32 / 255.0).sum::<f32>() / l.len() as f32
    }

    #[test]
    fn sizes() {
        assert_eq!([(256, 256), (1, 1), (64, 16), (1, 8)].map(|(w, h)| levels(w, h)), [9, 1, 7, 4]);
        assert_eq!((bytes(4, 2), bytes(1, 1), bytes(1, 4)), ((8 + 2 + 1) * 4, 4, 7 * 4));
        assert_eq!(chain(&[1, 2, 3, 4], 1, 1), [1, 2, 3, 4]);
    }
    #[test]
    fn the_mean_of_every_texel() {
        let p = picture(8, 4, |x, y| [(x * 30) as u8, (y * 60) as u8, 7, 255]);
        let c = chain(&p, 8, 4);
        assert_eq!(c[..p.len()], p[..]);
        assert_eq!(level(&c, 8, 4, 1)[..5], [[15, 30, 7, 255], [75, 30, 7, 255], [135, 30, 7, 255], [195, 30, 7, 255], [15, 150, 7, 255]]);
        assert_eq!(level(&c, 8, 4, 3), [[105, 90, 7, 255]]);
        // one side at 1: a column and a row
        assert_eq!(level(&chain(&picture(1, 4, |_, y| [y as u8 * 10, 0, 0, 255]), 1, 4), 1, 4, 1), [[5, 0, 0, 255], [25, 0, 0, 255]]);
        assert_eq!(level(&chain(&picture(4, 1, |x, _| [x as u8 * 10, 0, 0, 255]), 4, 1), 4, 1, 1), [[5, 0, 0, 255], [25, 0, 0, 255]]);
    }
    #[test]
    fn a_fence_covers_as_much_from_afar() {
        // bars of 3 texels in 16, and leaves in a scattered pattern
        let bars = picture(64, 64, |x, _| if x % 16 < 3 { [200, 100, 50, 255] } else { [0, 255, 0, 0] });
        let leaves = picture(64, 64, |x, y| if (x * 7 + y * 13 + x * y / 5) % 11 < 4 { [40, 90, 20, 255] } else { [0, 0, 0, 0] });
        for p in [&bars, &leaves] {
            let c = chain(p, 64, 64);
            let full = cover(&level(&c, 64, 64, 0));
            for l in 1..7 {
                let now = cover(&level(&c, 64, 64, l));
                assert!((now - full).abs() < 0.012, "level {l}: {now} of {full}");
            }
        }
        // the colour of what is clear never shows, and at 1/8 the bars are still apart
        let c = chain(&bars, 64, 64);
        assert!((0..7).all(|l| level(&c, 64, 64, l).iter().all(|t| t[3] == 0 || t[..3] == [200, 100, 50])));
        let l3: Vec<u8> = level(&c, 64, 64, 3)[..4].iter().map(|t| t[3]).collect();
        assert!(l3[0] > 90 && l3[1] == 0, "{l3:?}"); // 3 of 8 texels: 96, and nothing between
    }
    #[test]
    fn glass_keeps_its_alpha() {
        let c = chain(&picture(8, 8, |x, _| [9, 9, 9, 100 + x as u8 * 8]), 8, 8);
        assert_eq!(level(&c, 8, 8, 1)[..4].iter().map(|t| t[3]).collect::<Vec<_>>(), [104, 120, 136, 152]);
    }
    #[test]
    fn marks() {
        let mut m = Marks::new();
        assert!(m.set(5) && !m.set(5) && m.set(0xaef) && m.has(0xaef) && !m.has(6));
        let mut v = Vec::new();
        m.each(|i| v.push(i));
        m.clear(5);
        assert_eq!((v, m.has(5), m.has(100_000)), (alloc::vec![5, 0xaef], false, false));
    }
}
