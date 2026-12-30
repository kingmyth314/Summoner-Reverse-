//! A map that remembers (round 22, 2026-12-30, src/rust/notes/r22-map.md; `[Game] MapNotes`, 0 = off, the original). Not in the original.
//!
//! The original's map already takes the player's own notes (Ctrl + click; they are in its save), but shows the text of one at a time and tells nobody. With the setting
//! on, the map also shows the text of every note, the names of the exits that lead to places the party has been to, the names of the traders it has been
//! near, and one line that says how notes work. All of it is read from what the game and its save know: nothing is stored, no random number, no timer.

use alloc::vec::Vec;

/// The side of a cell of the map that is uncovered at once (automap.rs), in the game's units.
const CELL: f32 = 16.0;
/// From how far away the party counts as having been there: a little more than the distance people talk at.
const REACH: f32 = 6.0;
/// Two exits to the same place, this close to each other, are one.
const SAME_EXIT: f32 = 16.0;

/// The cells of the map within REACH of a point that lies (dx, dz) units from the map's upper left corner. The game writes one bit per cell, 64 x 64 of them.
pub fn cells_near(dx: f32, dz: f32) -> impl Iterator<Item = (i32, i32)> {
    let range = |d: f32| {
        let cell = |v: f32| if v.is_finite() { (v / CELL).floor_() as i32 } else { -2 };
        cell(d - REACH).max(0)..=cell(d + REACH).min(63)
    };
    let (xs, zs) = (range(dx), range(dz));
    xs.flat_map(move |x| zs.clone().map(move |z| (x, z)))
}

/// `f32::floor` is not in core.
trait Floor {
    fn floor_(self) -> f32;
}
impl Floor for f32 {
    fn floor_(self) -> f32 {
        let t = self as i32 as f32;
        if t > self { t - 1.0 } else { t }
    }
}

/// A place's name as the player reads it: "Lenele Outskirts#Act2" is "Lenele Outskirts".
pub fn plain(name: &[u8]) -> &[u8] {
    let end = name.iter().position(|&c| c == b'#').unwrap_or(name.len());
    name[..end].trim_ascii()
}

/// Whether an exit at `at` is already in the list under the same name.
pub fn known_exit(list: &[([f32; 2], Vec<u8>)], at: [f32; 2], name: &[u8]) -> bool {
    list.iter().any(|(p, n)| n == name && (p[0] - at[0]) * (p[0] - at[0]) + (p[1] - at[1]) * (p[1] - at[1]) <= SAME_EXIT * SAME_EXIT)
}

/// How much the game's font (h pixels high) is scaled for the names: three quarters, but never fewer than 15 pixels, the height of the smallest font; then TextSize.
pub fn scale(h: i32, text_size: f32) -> f32 {
    (0.75f32).max(15.0 / h.max(1) as f32).min(1.0) * text_size
}

pub type Rect = [i32; 4];

pub fn overlap(a: Rect, b: Rect) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

pub fn inside(r: Rect, x: i32, y: i32) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

/// What wants its text beside its marker: the marker's middle, half its size, the text's box.
#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub x: i32,
    pub y: i32,
    pub half: i32,
    pub w: i32,
    pub h: i32,
}

/// Where a text goes around its marker, the best first; each is moved in from the sides of the view.
fn spots(t: Want, view: Rect) -> [Rect; 10] {
    let gap = t.half + 2;
    let across = |x: i32| x.min(view[0] + view[2] - t.w).max(view[0]);
    let x = across(t.x - t.w / 2);
    let y = (t.y - t.h / 2).min(view[1] + view[3] - t.h).max(view[1]);
    let (above, below) = (t.y - gap - t.h, t.y + gap);
    // to one side of above and below, then a line further off: past the marker of something at the same place
    let (l, r, off) = (across(t.x + gap - t.w), across(t.x - gap), 26);
    [[x, above], [x, below], [t.x + gap, y], [t.x - gap - t.w, y], [r, above], [l, above], [r, below], [l, below], [x, below + off], [x, above - off]].map(|p| [p[0], p[1], t.w, t.h])
}

/// The boxes of the texts, the first the most important: beside its marker, in the view, on no other text and on no marker (`marks`: the others' too). None: no room;
/// its marker says that something is there, and the mouse on it shows the text.
pub fn place(wants: &[Want], marks: &[Rect], view: Rect) -> Vec<Option<Rect>> {
    let mut taken: Vec<Rect> = marks.to_vec();
    wants
        .iter()
        .map(|t| {
            if !inside(view, t.x, t.y) {
                return None;
            }
            let fits = |r: &Rect| r[0] >= view[0] && r[1] >= view[1] && r[0] + r[2] <= view[0] + view[2] && r[1] + r[3] <= view[1] + view[3];
            let r = spots(*t, view).into_iter().find(|r| fits(r) && !taken.iter().any(|o| overlap(*o, *r)))?;
            taken.push(r);
            Some(r)
        })
        .collect()
}

/// The box of the text under the mouse, whatever it covers: beside its marker, else as far in the view as it goes.
pub fn over(t: Want, view: Rect) -> Rect {
    let r = spots(t, view)[(t.y - t.half - 2 - t.h < view[1]) as usize];
    let y = r[1].min(view[1] + view[3] - r[3]).max(view[1]);
    [r[0], y, r[2], r[3]]
}

/// What the player could do now, for the line at the map's lower edge.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Now {
    Typing,
    /// One of the player's own notes is open.
    Open,
    /// Ctrl is held.
    Adding { room: bool, uncovered: bool },
    Looking,
}

pub fn hint(now: Now) -> &'static str {
    match now {
        Now::Typing => "Type your note, then Enter",
        Now::Open => "Click the text to edit, Delete: remove",
        Now::Adding { room: false, .. } => "No room for more notes",
        Now::Adding { uncovered: false, .. } => "Notes go on places you have seen",
        Now::Adding { .. } => "Click to put a note here",
        Now::Looking => "Ctrl + click: a note of your own",
    }
}

#[cfg(test)]
#[path = "map_notes_tests.rs"]
mod tests;

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::automap::{Label, V3 as MapPos, AUTOMAP_LABEL_CUSTOM, AUTOMAP_MAX_LABELS};
    use crate::ls_common::defs::*;
    use crate::lsg;
    use crate::text_size::Scope;
    use core::ffi::{c_char, CStr};
    use core::ptr::{addr_of, addr_of_mut};

    const EXIT: [i32; 3] = [170, 210, 255];
    const TRADER: [i32; 3] = [255, 190, 110];
    const NOTE: [i32; 3] = [120, 255, 120];
    /// The most labels a save holds (automap.rs asks the same).
    const SAVED: i32 = 0x80;

    extern "C" {
        static gr_rect_mode: u32;
        static gr_string_mode: u32;
        static mut savegame_state: u8;
        #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
        #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
        #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
        #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
        #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
        #[link_name = "rs_ls_core_get_visit_count"] fn visit_count(s: *mut u8, level: i32) -> i32;
        #[link_name = "rs_ls_core_automap_label_count"] fn saved_labels(s: *mut u8) -> i32;
        #[link_name = "rs_ls_core_level_script_find"] fn level_find(name: *const c_char) -> i32;
        #[link_name = "rs_ls_core_level_format_display_name"] fn level_name(out: *mut c_char, level: i32);
    }

    /// What automap.rs hands over: the map as it is drawn now. Places on the map are in pixels of the zoomed picture; the view's own start at `scroll`.
    pub struct Map<'a> {
        pub level: i32,
        pub layer: i32,
        /// The view on the screen: x, y, w, h.
        pub view: Rect,
        pub scroll: [i32; 2],
        pub upper_left: MapPos,
        pub labels: &'a [Label],
        /// Where each label is on the map.
        pub spots: &'a [[i32; 2]],
        /// Half the size of a label's marker.
        pub mark: [i32; 2],
        pub selected: i32,
        pub typing: bool,
        pub ctrl: bool,
        /// The width at which the original breaks a label's text.
        pub wrap: i32,
        pub on_map: &'a dyn Fn(f32, f32) -> [i32; 2],
        pub layer_index: &'a dyn Fn(i32) -> i32,
        pub cell_seen: &'a dyn Fn(i32, i32) -> bool,
        /// A label's place, or the mouse's, is uncovered.
        pub spot_seen: &'a dyn Fn([i32; 2]) -> bool,
        pub mouse_seen: &'a dyn Fn() -> bool,
    }

    static mut ON: bool = false;
    /// The level whose map is open.
    static mut LEVEL: i32 = -1;
    /// Where the notes' texts were drawn last, in the view: the label's index and the box.
    static mut TEXTS: Vec<(i32, Rect)> = Vec::new();
    /// The layer of each exit, looked up once: its place and the level.
    static mut LAYERS: (i32, Vec<([u32; 3], i32)>) = (-1, Vec::new());

    /// The mouse as the map's input had it: in a wide window the game shifts it for the panel then, and not while it draws.
    static mut MOUSE: [i32; 2] = [-1; 2];
    /// What goes over the markers and the open label: the box, its margin, the text, its colour, how dark, the text's scale.
    static mut OVER: Vec<(Rect, i32, Vec<u8>, [i32; 3], i32, f32)> = Vec::new();

    pub unsafe fn mouse_at(x: i32, y: i32) {
        MOUSE = [x, y];
    }
    pub unsafe fn mouse() -> [i32; 2] {
        MOUSE
    }

    /// The setting, as it was when the map was opened.
    pub fn on() -> bool {
        // SAFETY: read and written on the game's thread only.
        unsafe { ON }
    }
    pub unsafe fn opened(level: i32) {
        LEVEL = level;
        ON = crate::features::config::ini_int(c"Game".as_ptr(), c"MapNotes".as_ptr(), 0) != 0;
        (*addr_of_mut!(TEXTS)).clear();
        MOUSE = [-1; 2];
    }

    pub unsafe fn on_in(level: i32) -> bool {
        ON && LEVEL == level
    }

    /// The own note whose text is under the mouse, of those drawn last.
    pub unsafe fn text_at(x: i32, y: i32, num_labels: i32) -> Option<i32> {
        (*addr_of!(TEXTS)).iter().find(|t| inside(t.1, x, y) && t.0 < num_labels).map(|t| t.0)
    }

    struct Thing {
        /// In the view.
        x: i32,
        y: i32,
        colour: [i32; 3],
        text: Vec<u8>,
        /// The label's index; -1: ours, with a marker of our own.
        label: i32,
    }

    /// The floor under a point, as a navpoint of the scripts finds it. -1: none.
    unsafe fn layer_at(p: V3) -> i32 {
        let mut ray: LobjRay = core::mem::zeroed();
        ray.start = p;
        ray.start.y += 2.0;
        ray.dir = V3::new(0.0, -1000.0, 0.0);
        ray.require_flags = 0x40;
        let mut hit: LobjHit = core::mem::zeroed();
        rs_ls_common_cb_lobj_raycast_all(&mut ray, &mut hit);
        if hit.num_hits == 0 {
            return -1;
        }
        let at = ray.start.add(ray.dir.scale(hit.t));
        rs_ls_common_cb_lobj_pick_layer(rs_ls_common_cb_lobj_from_index(hit.face), &at, 1)
    }
    unsafe fn known_layer(level: i32, p: V3) -> i32 {
        let known = &mut *addr_of_mut!(LAYERS);
        if known.0 != level {
            *known = (level, Vec::new());
        }
        let key = [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
        if let Some(k) = known.1.iter().find(|k| k.0 == key) {
            return k.1;
        }
        let l = layer_at(p);
        known.1.push((key, l));
        l
    }

    unsafe fn been_near(m: &Map, x: f32, z: f32) -> bool {
        cells_near(m.upper_left.x - x, z - m.upper_left.z).any(|(cx, cz)| (m.cell_seen)(cx, cz))
    }

    /// The exits on this layer that lead somewhere the party has been, and that it has been near.
    unsafe fn exits(m: &Map, out: &mut Vec<Thing>) {
        let mut found: Vec<([f32; 2], Vec<u8>)> = Vec::new();
        for i in 0..level_trigger_count.clamp(0, 32) {
            let t = trigger_at(i);
            // a level change; in play, not the multiplayer game's; not switched to a script's use
            if rd::<i32>(t, LT_ID) != 0 || rd::<u32>(t, LT_FLAGS) & (LEVEL_TRIGGER_MULTI | LEVEL_TRIGGER_SCRIPT_USE) != 0 {
                continue;
            }
            let to = level_find(at(t, LT_NAME).cast());
            let path = rp(t, LT_PATH);
            if to < 0 || to == m.level || path.is_null() || visit_count(addr_of_mut!(savegame_state), to) <= 0 {
                continue;
            }
            let (a, b) = if rd::<i32>(t, LT_TYPE) == 0 {
                let pts = rp(path, NPATH_POINTS) as *const V3;
                if pts.is_null() {
                    continue;
                }
                (pts.read_unaligned(), pts.add(1).read_unaligned())
            } else {
                (rv3(path, NP_POS), rv3(path, NP_POS))
            };
            let part = |k: f32| V3::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k, a.z + (b.z - a.z) * k);
            let mid = part(0.5);
            let plane = rd::<i32>(t, LT_PLANE);
            let layer = if plane != -1 { plane } else { known_layer(m.level, mid) };
            if (m.layer_index)(layer) != m.layer || !(0..=4).any(|k| { let p = part(k as f32 / 4.0); been_near(m, p.x, p.z) }) {
                continue;
            }
            let mut name = [0u8; 256];
            level_name(name.as_mut_ptr().cast(), to);
            let name = plain(CStr::from_ptr(name.as_ptr().cast()).to_bytes()).to_vec();
            if name.is_empty() || known_exit(&found, [mid.x, mid.z], &name) {
                continue;
            }
            let p = (m.on_map)(mid.x, mid.z);
            out.push(Thing { x: p[0] + m.scroll[0], y: p[1] + m.scroll[1], colour: EXIT, text: name.clone(), label: -1 });
            found.push(([mid.x, mid.z], name));
        }
    }

    /// The traders on this layer that the party has been near, where they stand now.
    unsafe fn traders(m: &Map, out: &mut Vec<Thing>) {
        for i in 0..level_shopkeeper_count.clamp(0, 15) {
            let name = rp(elem(lsg!(level_shopkeepers), i as i64, SK_SIZE), SK_NAME);
            if name.is_null() || *name == 0 {
                continue;
            }
            let head = lsg!(living_list);
            let mut c = rp(head, CH_LIVE_NEXT);
            while c != head && c.wrapping_add(CH_NAME) != name {
                c = rp(c, CH_LIVE_NEXT);
            }
            if c == head || ch_flags(c) & (CF_HIDDEN | CF_DEAD) != 0 {
                continue;
            }
            let p = ch_pos(c);
            if (m.layer_index)(rd::<i32>(c, CH_LAYER)) != m.layer || !been_near(m, p.x, p.z) {
                continue;
            }
            let mut text = [0 as c_char; 256];
            crate::char_records::game::rs_char_records_display_name(c.cast(), text.as_mut_ptr());
            let text = CStr::from_ptr(text.as_ptr()).to_bytes().to_vec();
            let q = (m.on_map)(p.x, p.z);
            out.push(Thing { x: q[0] + m.scroll[0], y: q[1] + m.scroll[1], colour: TRADER, text, label: -1 });
        }
    }

    unsafe fn size(text: &[u8]) -> (i32, i32) {
        let s = crate::settings::ini::z(text);
        let (mut w, mut h) = (0, 0);
        gr_get_string_size(&mut w, &mut h, s.as_ptr().cast(), -1, -1);
        (w, h)
    }

    unsafe fn text_box(r: Rect, pad: i32, text: &[u8], c: [i32; 3], dark: i32) {
        gr_set_color(0, 0, 0, dark);
        gr_rect(r[0], r[1], r[2], r[3], gr_rect_mode, 1.0);
        gr_set_color(c[0], c[1], c[2], 255);
        let s = crate::settings::ini::z(text);
        gr_string(r[0] + pad, r[1], s.as_ptr().cast(), -1, gr_string_mode);
        gr_set_color(255, 255, 255, 255);
    }

    /// Everything beside the original's labels, over the map and under the labels' markers and the open label. The clip is the view, so its upper left is (0, 0).
    pub unsafe fn draw(m: &Map) {
        let mut things = Vec::new();
        for (i, (l, p)) in m.labels.iter().zip(m.spots).enumerate() {
            if l.layer == m.layer && l.ty == AUTOMAP_LABEL_CUSTOM && (m.spot_seen)(*p) {
                let text = CStr::from_ptr(l.text.as_ptr()).to_bytes().to_vec();
                things.push(Thing { x: p[0] + m.scroll[0], y: p[1] + m.scroll[1], colour: NOTE, text, label: i as i32 });
            }
        }
        exits(m, &mut things);
        traders(m, &mut things);

        let k = scale({ let _own = Scope::at(1.0); gr_get_font_height(-1) }, crate::text_size::factor());
        let _scope = Scope::at(k);
        let line = gr_get_font_height(-1);
        let (pad, dot) = (line / 5, (line / 5).max(3));
        let view = [0, 0, m.view[2], m.view[3]];
        let mouse = [MOUSE[0] - m.view[0], MOUSE[1] - m.view[1]];
        let over_view = inside(view, mouse[0], mouse[1]);
        let mut marks = Vec::new();
        let mut wants = Vec::new();
        for t in &mut things {
            crate::text_size::wrap(&mut t.text, m.wrap.min(view[2] / 2), |s| size(s).0);
            let half = if t.label >= 0 { m.mark } else { [dot, dot] };
            marks.push([t.x - half[0], t.y - half[1], 2 * half[0] + 1, 2 * half[1] + 1]);
            let (w, h) = size(&t.text);
            wants.push(Want { x: t.x, y: t.y, half: half[1], w: w + 2 * pad, h });
        }
        // the open note is the original's to show; an empty one has no text
        let shows = |t: &Thing| !t.text.is_empty() && (t.label < 0 || t.label != m.selected);
        // the hint has the last line of the view while the mouse is over it
        let room = if over_view { [0, 0, view[2], view[3] - line] } else { view };
        let which: Vec<usize> = (0..things.len()).filter(|&i| shows(&things[i])).collect();
        let boxes = place(&which.iter().map(|&i| wants[i]).collect::<Vec<_>>(), &marks, room);

        for (t, r) in things.iter().zip(&marks) {
            if t.label < 0 {
                gr_set_color(0, 0, 0, 220);
                gr_rect(r[0], r[1], r[2], r[3], gr_rect_mode, 1.0);
                gr_set_color(t.colour[0], t.colour[1], t.colour[2], 255);
                gr_rect(r[0] + 1, r[1] + 1, r[2] - 2, r[3] - 2, gr_rect_mode, 1.0);
            }
        }
        let texts = &mut *addr_of_mut!(TEXTS);
        texts.clear();
        for (&i, b) in which.iter().zip(&boxes) {
            let Some(r) = *b else { continue };
            text_box(r, pad, &things[i].text, things[i].colour, 170);
            if things[i].label >= 0 {
                texts.push((things[i].label, [r[0] + m.view[0], r[1] + m.view[1], r[2], r[3]]));
            }
        }
        if !over_view {
            return;
        }
        if !m.typing {
            if let Some((&i, _)) = which.iter().zip(&boxes).rev().find(|(&i, b)| b.is_none() && inside(marks[i], mouse[0], mouse[1])) {
                (*addr_of_mut!(OVER)).push((over(wants[i], room), pad, things[i].text.clone(), things[i].colour, 235, k));
            }
        }
        let own_open = m.selected >= 0 && m.labels.get(m.selected as usize).is_some_and(|l| l.ty == AUTOMAP_LABEL_CUSTOM);
        let now = if m.typing {
            Now::Typing
        } else if m.ctrl {
            Now::Adding { room: (m.labels.len() as i32) < AUTOMAP_MAX_LABELS && saved_labels(addr_of_mut!(savegame_state)) < SAVED, uncovered: (m.mouse_seen)() }
        } else if own_open {
            Now::Open
        } else {
            Now::Looking
        };
        let text = hint(now).as_bytes();
        // the longest hint is a little wider than a small view at a large size: then this line is smaller
        let k = k * ((view[2] - 2 * pad) as f32 / size(text).0.max(1) as f32).min(1.0);
        let _smaller = Scope::at(k);
        let (w, h) = size(text);
        (*addr_of_mut!(OVER)).push(([(view[2] - w) / 2 - pad, view[3] - h, w + 2 * pad, h], pad, text.to_vec(), [225, 225, 225], 170, k));
    }

    /// After the labels: the text of a marker that has no room for it, while the mouse is on it, and the hint.
    pub unsafe fn draw_over() {
        for (r, pad, text, colour, dark, k) in core::mem::take(&mut *addr_of_mut!(OVER)) {
            let _scope = Scope::at(k);
            text_box(r, pad, &text, colour, dark);
        }
    }

}
