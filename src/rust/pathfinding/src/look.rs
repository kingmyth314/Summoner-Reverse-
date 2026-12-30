//! The look of the picture as a whole (round 22, 2026-12-30, notes/r22-look.md): the graphics styles of the Display page, which set several settings at
//! once, and `[Display] CompareKey`, which shows the original look while it is held.
//!
//! PARTS is the one list. A new setting of the picture gets a line there; it must also change while the game runs (settings/live.rs) and stay out of the
//! picture while `original()` is true.
use crate::settings::ini::atoi;
use crate::settings::table::{self as t, Kind, Setting};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// A setting the styles set, its value for the original look, and the one for everything. The style Recommended is each one's default.
pub struct Part {
    pub set: &'static Setting,
    original: &'static str,
    everything: &'static str,
}
pub static PARTS: [Part; 6] = [
    Part { set: &t::ANISOTROPIC_FILTER, original: "0", everything: "16" },
    Part { set: &t::MIPMAPS, original: "0", everything: "1" },
    Part { set: &t::SHADOWS, original: "Original", everything: "Real" },
    Part { set: &t::PIXEL_LIGHT, original: "0", everything: "1" },
    Part { set: &t::AMBIENT_SHADE, original: "0", everything: "1" },
    Part { set: &t::GLOW, original: "0", everything: "1" },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Original,
    Recommended,
    Everything,
    /// The single settings fit none of the others.
    Own,
}
const STYLES: [Style; 3] = [Style::Original, Style::Recommended, Style::Everything];

impl Style {
    pub fn text(self) -> &'static str {
        match self {
            Style::Original => "Original",
            Style::Recommended => "Recommended",
            Style::Everything => "Everything",
            Style::Own => "Own",
        }
    }
}

impl Part {
    /// The value in a style; None: the player's own.
    pub fn value(&self, s: Style) -> Option<&'static str> {
        match s {
            Style::Original => Some(self.original),
            Style::Recommended => Some(self.set.def),
            Style::Everything => Some(self.everything),
            Style::Own => None,
        }
    }
    fn same(&self, a: &[u8], b: &[u8]) -> bool {
        match self.set.kind {
            Kind::Switch => (atoi(a) != 0) == (atoi(b) != 0),
            // a word no row has is the first one for the game and the page
            Kind::Words(_) => self.set.row_of(a).unwrap_or(0) == self.set.row_of(b).unwrap_or(0),
            _ => self.set.row_of(a).is_some() && self.set.row_of(a) == self.set.row_of(b),
        }
    }
}

fn is(s: Style, values: &[Vec<u8>]) -> bool {
    PARTS.iter().zip(values).all(|(p, v)| p.value(s).is_some_and(|w| p.same(v, w.as_bytes())))
}

/// The style these values (in the order of PARTS) make. Where two styles are the same, it is Recommended.
pub fn style_of(values: &[Vec<u8>]) -> Style {
    [Style::Recommended, Style::Original, Style::Everything].into_iter().find(|s| is(*s, values)).unwrap_or(Style::Own)
}

/// The values one style on (`by` 1) or back (-1). `own`: the player's own mixture, which has a place after the last style as long as the page is open.
pub fn step(values: &[Vec<u8>], own: Option<&[Vec<u8>]>, by: i32) -> Vec<Vec<u8>> {
    let of = |s: Style| PARTS.iter().map(|p| p.value(s).unwrap_or("").as_bytes().to_vec()).collect::<Vec<_>>();
    let mut all: Vec<(Style, Vec<Vec<u8>>)> = STYLES.iter().map(|s| (*s, of(*s))).filter(|s| style_of(&s.1) == s.0).collect();
    let now = style_of(values);
    if now == Style::Own {
        all.push((now, values.to_vec()));
    } else if let Some(o) = own {
        all.push((Style::Own, o.to_vec()));
    }
    let at = all.iter().position(|s| s.0 == now).unwrap_or(0) as i32;
    all.swap_remove((at + by).rem_euclid(all.len() as i32) as usize).1
}

// ---- The key -----------------------------------------------------------------------------------------------------------------------------------

static ORIGINAL: AtomicBool = AtomicBool::new(false);

/// The player holds the key: the picture is drawn as the original, with everything kept ready for the way back. Changes only between two frames.
#[inline(always)]
pub fn original() -> bool {
    ORIGINAL.load(Relaxed)
}

#[cfg(not(test))]
pub use game::frame_done;

#[cfg(not(test))]
mod game {
    use super::{original, ORIGINAL};
    use crate::features::{config, sys};
    use core::ffi::{c_char, CStr};
    use core::ptr::addr_of;
    use core::sync::atomic::Ordering::Relaxed;

    /// The key's code, 0 for none; read again once a second, so a change in the settings acts at once.
    unsafe fn key() -> i32 {
        static mut KEY: (i32, u32, bool) = (0, 0, false);
        let now = sys::GetTickCount();
        let (code, at, known) = addr_of!(KEY).read();
        if known && now.wrapping_sub(at) < 1000 {
            return code;
        }
        let mut b = [0 as c_char; 32];
        config::ini_string(c"Display".as_ptr(), c"CompareKey".as_ptr(), c"".as_ptr(), b.as_mut_ptr(), b.len() as i32);
        let s = CStr::from_ptr(b.as_ptr()).to_bytes();
        let code = if crate::settings::keys::is_none(s) { 0 } else { crate::settings::keys::key_code(s) };
        let code = if (1..0x100).contains(&code) { code } else { 0 };
        KEY = (code, now, true);
        code
    }

    /// A picture was finished (rs_gr2d_flip).
    pub unsafe fn frame_done() {
        let code = key();
        let held = code != 0 && crate::input_os::rs_input_os_key_is_down(code) && !crate::settings::page_host::is_open();
        if held != original() {
            ORIGINAL.store(held, Relaxed);
            crate::texture_filter::compare_changed();
            crate::mipmaps::compare_changed();
            crate::host_vk_draw::compare_changed();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: [&str; 6]) -> Vec<Vec<u8>> {
        s.iter().map(|s| s.as_bytes().to_vec()).collect()
    }

    #[test]
    fn the_values_make_the_style() {
        // the order of PARTS: filter, smaller copies, shadows, light, corners, glow
        assert_eq!(style_of(&v(["0", "0", "Original", "0", "0", "0"])), Style::Original);
        assert_eq!(style_of(&v(["16", "1", "real", "1", "1", "1"])), Style::Everything);
        assert_eq!(style_of(&v(["0", "0", "", "0", "0", "0"])), Style::Original); // a word the game does not know is its first
        for bad in [["8", "1", "Real", "1", "1", "1"], ["5", "0", "Original", "0", "0", "0"], ["0", "0", "Off", "0", "0", "0"], ["16", "1", "Original", "1", "1", "1"], ["16", "1", "Real", "1", "1", "0"], ["16", "0", "Real", "1", "1", "1"]] {
            assert_eq!(style_of(&v(bad)), Style::Own, "{bad:?}");
        }
        let defaults: Vec<_> = PARTS.iter().map(|p| p.set.def.as_bytes().to_vec()).collect();
        assert_eq!(style_of(&defaults), Style::Recommended);
    }

    #[test]
    fn every_value_is_allowed() {
        for p in &PARTS {
            for s in STYLES {
                assert!(p.set.valid(p.value(s).unwrap().as_bytes()) && p.set.is_ini(), "{} {s:?}", p.set.name);
            }
        }
    }

    #[test]
    fn stepping() {
        let walk = |from: Vec<Vec<u8>>, own: Option<&[Vec<u8>]>, by: i32| {
            let mut now = from;
            let mut seen = Vec::new();
            for _ in 0..4 {
                now = step(&now, own, by);
                seen.push(style_of(&now));
            }
            (seen, now)
        };
        use Style::*;
        let original = v(["0", "0", "Original", "0", "0", "0"]);
        assert_eq!(walk(original.clone(), None, 1).0, [Recommended, Everything, Original, Recommended]);
        assert_eq!(walk(original, None, -1).0, [Everything, Recommended, Original, Everything]);
        // the player's own mixture comes round again, as it was
        let own = v(["8", "0", "Off", "1", "0", "1"]);
        for (by, first) in [(1, Original), (-1, Everything)] {
            let (seen, now) = walk(own.clone(), Some(&own), by);
            assert_eq!((seen[0], seen[3], now), (first, Own, own.clone()));
        }
    }
}
