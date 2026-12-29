//! The loot key (round 20, 2026-12-26, src/rust/notes/r20-items.md; `[Game] LootKey`, default V, None = off): while it is held, the names of the
//! bags, gold and containers nearby stand over them. Not in the original.
//!
//! It shows only what the player could see and click by walking up to it: the objects the cursor picks (`rs_world_mouse_frame`), drawn in this
//! frame, on the same floor, and not behind a wall or a closed door, neither from the camera nor from the chosen hero. A name says what the thing is,
//! never what it holds. It only reads the game: no random number, no timer, no state.

use alloc::vec::Vec;

/// How far the names reach, in the game's units: the distance at which it stops drawing bags.
pub const RANGE: f32 = 20.0;
/// Another floor, as the "use the nearest thing" key counts it.
pub const FLOOR: f32 = 3.0;
/// At most so many names at once, the nearest.
pub const MOST: usize = 24;

/// What a level object that can be opened is, from its name in the level file ("Lenele-LgCrate04"). The scripts name plants, statues, doors and
/// people beside the containers; those have no word here and get no name.
pub fn word(name: &[u8]) -> Option<&'static str> {
    const WORDS: [(&[u8], &str); 11] = [
        (b"chest", "Chest"),
        (b"trunk", "Trunk"),
        (b"crate", "Crate"),
        (b"barrel", "Barrel"),
        (b"bookshelf", "Bookshelf"),
        (b"books", "Books"),
        (b"desk", "Desk"),
        (b"well-base", "Well"),
        (b"cart", "Cart"),
        (b"box", "Box"),
        (b"sack", "Sack"),
    ];
    let has = |w: &[u8]| name.windows(w.len()).any(|n| n.eq_ignore_ascii_case(w));
    WORDS.iter().find(|w| has(w.0)).map(|w| w.1)
}

pub fn near(d: [f32; 3]) -> bool {
    d[1].abs() <= FLOOR && d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= RANGE * RANGE
}

/// A name's box before it has its place: centred over the point (x, y).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub x: i32,
    pub y: i32,
    pub w: i32,
}

/// The upper left corners, the nearest name first: over its thing, else the first free line above or below. None: no room near it.
pub fn place(wants: &[Want], h: i32, view: [i32; 4]) -> Vec<Option<[i32; 2]>> {
    let [vx, vy, vw, vh] = view;
    let mut taken: Vec<[i32; 3]> = Vec::new();
    wants
        .iter()
        .map(|w| {
            if w.w > vw || h > vh || w.x < vx || w.x > vx + vw || w.y < vy || w.y > vy + vh {
                return None;
            }
            let x = (w.x - w.w / 2).clamp(vx, vx + vw - w.w);
            let first = (w.y - h).clamp(vy, vy + vh - h);
            let step = h + 1;
            let y = [0, -1, 1, -2, 2, -3, 3, -4, 4].iter().map(|k| first + k * step).find(|&y| {
                y >= vy && y + h <= vy + vh && !taken.iter().any(|t| y < t[1] + step && t[1] < y + step && x < t[0] + t[2] && t[0] < x + w.w)
            })?;
            taken.push([x, y, w.w]);
            Some([x, y])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn containers_have_a_word_and_the_rest_has_none() {
        for (n, w) in [("Lenele-LgCrate04", "Crate"), ("chest-closed03", "Chest"), ("Crate-Trunk01", "Trunk"), ("L3-Barrel212", "Barrel"), ("I-Lrgcrates53", "Crate"),
                       ("BookshelfBooks06", "Bookshelf"), ("Books02", "Books"), ("Desk,Open01-01", "Desk"), ("Well-Base01", "Well"), ("Cart-C01", "Cart"), ("I-docktrunk14", "Trunk")] {
            assert_eq!(word(n.as_bytes()), Some(w), "{n}");
        }
        for n in ["", "Plant01-72", "Soldier38", "EuroTrash68", "L3-Door01-Wooden09", "SkeletonSummoner", "RUNE01", "DeadGuy03", "LittleGirl05", "TheaterWinch02"] {
            assert_eq!(word(n.as_bytes()), None, "{n}");
        }
    }

    #[test]
    fn near_is_the_same_floor_and_the_range() {
        assert!(near([12.0, 0.0, -15.0]));
        assert!(near([0.0, 3.0, 0.0]));
        assert!(!near([0.0, 3.1, 0.0]));
        assert!(!near([15.0, 0.0, 15.0]));
        assert!(!near([f32::NAN, 0.0, 0.0]));
    }

    /// No two names touch, all are in the view, and the first stands where it belongs.
    fn check(wants: &[Want], h: i32, view: [i32; 4]) -> usize {
        let p = place(wants, h, view);
        assert_eq!(p.len(), wants.len());
        let boxes: Vec<[i32; 4]> = p.iter().zip(wants).filter_map(|(p, w)| p.map(|p| [p[0], p[1], w.w, h])).collect();
        for (i, a) in boxes.iter().enumerate() {
            assert!(a[0] >= view[0] && a[1] >= view[1] && a[0] + a[2] <= view[0] + view[2] && a[1] + h <= view[1] + view[3], "{a:?}");
            for b in &boxes[..i] {
                assert!(a[0] >= b[0] + b[2] || b[0] >= a[0] + a[2] || a[1] >= b[1] + h || b[1] >= a[1] + h, "{a:?} over {b:?}");
            }
        }
        boxes.len()
    }

    #[test]
    fn names_never_lie_on_each_other() {
        let view = [0, 0, 640, 380];
        assert_eq!(place(&[Want { x: 100, y: 100, w: 60 }], 16, view), [Some([70, 84])]);
        // a heap in one place: nine lines, then no more
        let heap = [Want { x: 320, y: 200, w: 120 }; 24];
        assert_eq!(check(&heap, 16, view), 9);
        // at every edge
        for (x, y) in [(0, 0), (640, 0), (0, 380), (640, 380), (320, 0), (-5, 100), (100, 381)] {
            check(&[Want { x, y, w: 90 }; 4], 16, view);
        }
        assert_eq!(place(&[Want { x: -5, y: 100, w: 90 }], 16, view), [None]);
        assert_eq!(place(&[Want { x: 5, y: 100, w: 700 }], 16, view), [None]);
        let mut s = 7u32;
        let mut r = |n: i32| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 8) as i32 % n
        };
        for _ in 0..500 {
            let w: Vec<Want> = (0..24).map(|_| Want { x: r(700) - 30, y: r(420) - 20, w: 20 + r(200) }).collect();
            check(&w, 10 + r(30), view);
        }
    }
}

#[cfg(not(test))]
pub use game::draw;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::features::{config, sys};
    use crate::gr3d::{Vertex, V3};
    use alloc::format;
    use core::ffi::{c_char, CStr};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    type P = *mut u8;
    // obj, item_obj, container, lobj, lc_entry, Character (gametarget.rs, render_scene.rs)
    const O_NEXT: usize = 0x8;
    const O_TYPE: usize = 0x18;
    const O_POS: usize = 0x1c;
    const O_OBJ_FLAGS: usize = 0x94;
    const IO_ITEM: usize = 0xa8;
    const IO_COUNT: usize = 0xb0;
    const II_TYPE: usize = 0x8;
    const CT_MESH_ITEM_TYPE: usize = 0x130;
    const IT_SIZE: usize = 0x148;
    const L_NAME: usize = 0;
    const L_FLAGS: usize = 0x10;
    const L_CENTRE: usize = 0x58;
    const L_BBOX_MIN: usize = 0x64;
    const L_BBOX_MAX: usize = 0x70;
    const LC_SIZE: usize = 0x110;
    const LC_FLAGS: usize = 0x108;
    const CH_FLAGS: usize = 0x340;
    const CF_SUMMONLIKE_OR_HIDDEN: u32 = 0x2 | 0x8;
    const CAM_VIEW_POS: usize = 0x288;

    extern "C" {
        static mut obj_active_list: u8;
        static mut item_types: u8;
        static mut lc_entries: u8;
        static lc_entry_count: i32;
        static cur_character: P;
        static game_camera: u8;
        static game_flags: i32;
        static cur_level_index: i32;
        static ui_input_locked: bool;
        static interface_cur_screen: i32;
        static ui_color_text: [u8; 4];
        static gr_string_mode: u32;
        static gr_rect_mode: u32;
        #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
        #[link_name = "rs_gr2d_rect"] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
        #[link_name = "rs_gr2d_string_scaled"] fn gr_string_scaled(x: f32, y: f32, s: *const c_char, scale: f32, mode: u32);
        #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
        #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
        #[link_name = "rs_gr2d_screen_width"] fn gr_screen_width() -> i32;
        #[link_name = "rs_gr2d_screen_height"] fn gr_screen_height() -> i32;
        #[link_name = "rs_goals_doors_lobj_from_index"] fn lobj_from_index(i: i32) -> P;
        #[link_name = "rs_side_screens_tutorial_is_active"] fn tutorial_is_active() -> bool;
        fn rs_hud_get_panel_height() -> i32;
        fn rs_hud_mouse_in_panel(x: i32, y: i32) -> bool;
    }

    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read_unaligned()
    }

    /// The key's code, read again once a second, so a change in the settings acts at once.
    unsafe fn key() -> i32 {
        static mut KEY: (i32, u32, bool) = (0, 0, false);
        let now = sys::GetTickCount();
        let (code, at, known) = addr_of!(KEY).read();
        if known && now.wrapping_sub(at) < 1000 {
            return code;
        }
        let mut b = [0 as c_char; 32];
        config::ini_string(c"Game".as_ptr(), c"LootKey".as_ptr(), c"V".as_ptr(), b.as_mut_ptr(), b.len() as i32);
        let s = CStr::from_ptr(b.as_ptr()).to_bytes();
        let code = if crate::settings::keys::is_none(s) { 0 } else { crate::settings::keys::key_code(s) };
        let code = if (1..0x100).contains(&code) { code } else { 0 };
        KEY = (code, now, true);
        code
    }

    unsafe fn eye() -> [f32; 3] {
        rd(addr_of!(game_camera), CAM_VIEW_POS)
    }
    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    fn len(a: [f32; 3]) -> f32 {
        libm(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
    }
    fn libm(x: f32) -> f32 {
        extern "C" { fn sqrtf(x: f32) -> f32; }
        unsafe { sqrtf(x) }
    }

    /// The first level object on the line from the camera to `p`, as the cursor finds it, and how far away it is. None: nothing there.
    unsafe fn first_on_the_way(p: [f32; 3]) -> Option<(P, f32)> {
        let e = eye();
        let d = sub(p, e);
        let l = len(d);
        if !(l > 0.01) {
            return None;
        }
        let (mut e, mut d, mut hit, mut face) = (e, [d[0] / l, d[1] / l, d[2] / l], [0f32; 3], 0i32);
        let from = e;
        let i = crate::gametarget::rs_world_pick_lobj(e.as_mut_ptr().cast(), d.as_mut_ptr().cast(), hit.as_mut_ptr().cast(), &mut face);
        (i >= 0).then(|| (lobj_from_index(i), len(sub(hit, from))))
    }
    /// No wall and no closed door between the hero's eyes and `p`. The game's own line of sight comes first, but it only knows what is drawn in
    /// this frame: a closed door the camera does not look at did not count. So the same ray goes through every object of the level too.
    unsafe fn hero_sees(mut p: [f32; 3]) -> bool {
        use crate::game_misc::ffi::{lobj_hit, lobj_ray, vector3};
        if !crate::char_motion::rs_char_motion_has_line_of_sight_to_point(cur_character.cast(), p.as_mut_ptr().cast()) {
            return false;
        }
        let mut e: [f32; 3] = rd(cur_character, O_POS);
        e[1] += crate::char_motion::rs_char_motion_size_height(cur_character.cast());
        let d = sub(p, e);
        let mut ray: lobj_ray = core::mem::zeroed();
        ray.start = vector3 { x: e[0], y: e[1], z: e[2] };
        ray.dir = vector3 { x: d[0], y: d[1], z: d[2] };
        ray._unk18 = 0.3; // the radius
        ray.flags = 1; // stop at the first hit
        ray.exclude_flags = 0x440 | 0x80; // as the game's, and the hidden ones
        let mut hit: lobj_hit = core::mem::zeroed();
        crate::game_misc::lobj::rs_game_misc_lobj_raycast_all(&mut ray, &mut hit);
        hit.num_hits == 0
    }

    struct Found {
        id: usize,
        /// Where the name stands: over the thing.
        top: [f32; 3],
        dist: f32,
        name: Vec<u8>,
        /// A level object; else something that lies there.
        lobj: P,
    }

    unsafe fn type_name(t: P) -> Vec<u8> {
        let mut b = [0 as c_char; 256];
        crate::items::rs_item_get_display_name(b.as_mut_ptr(), t);
        CStr::from_ptr(b.as_ptr()).to_bytes().to_vec()
    }

    /// Everything the cursor could pick in the range, before the lines of sight.
    unsafe fn collect() -> Vec<Found> {
        let hero: [f32; 3] = rd(cur_character, O_POS);
        let mut v = Vec::new();
        let head = addr_of_mut!(obj_active_list);
        let mut o: P = rd(head, O_NEXT);
        while o != head {
            let t: i32 = rd(o, O_TYPE);
            // 1: it is in the world; 2: it was drawn; 4: it is being removed
            if (t == 3 || t == 11) && rd::<u32>(o, O_OBJ_FLAGS) & 7 == 3 {
                let p: [f32; 3] = rd(o, O_POS);
                let d = sub(p, hero);
                let ty: P = if t == 3 {
                    rd(rd::<P>(o, IO_ITEM), II_TYPE)
                } else {
                    let i: i32 = rd(o, CT_MESH_ITEM_TYPE);
                    if i < 0 { null_mut() } else { addr_of_mut!(item_types).add(i as usize * IT_SIZE) }
                };
                if near(d) && !ty.is_null() {
                    let mut name = type_name(ty);
                    if t == 3 {
                        name.extend_from_slice(format!(" ({})", rd::<i32>(o, IO_COUNT)).as_bytes());
                    }
                    v.push(Found { id: o as usize, top: [p[0], p[1] + 0.6, p[2]], dist: len(d), name, lobj: null_mut() });
                }
            }
            o = rd(o, O_NEXT);
        }
        for i in 0..lc_entry_count.clamp(0, 50) as usize {
            let e = addr_of_mut!(lc_entries).add(i * LC_SIZE);
            let l: P = rd(e, 0);
            // hidden, or emptied (the cursor still finds an emptied one: "Nothing!")
            if l.is_null() || rd::<u32>(l, L_FLAGS) & 0x80 != 0 || rd::<u8>(e, LC_FLAGS) & 1 != 0 {
                continue;
            }
            let n: *const c_char = rd(l, L_NAME);
            if n.is_null() {
                continue;
            }
            let Some(w) = word(CStr::from_ptr(n).to_bytes()) else { continue };
            let (c, max): ([f32; 3], [f32; 3]) = (rd(l, L_CENTRE), rd(l, L_BBOX_MAX));
            let d = sub(c, hero);
            if near(d) {
                v.push(Found { id: l as usize, top: [c[0], max[1], c[2]], dist: len(d), name: w.as_bytes().to_vec(), lobj: l });
            }
        }
        v.sort_by(|a, b| a.dist.total_cmp(&b.dist));
        v.truncate(MOST);
        v
    }

    unsafe fn seen(f: &Found) -> bool {
        if f.lobj.is_null() {
            let p = [f.top[0], f.top[1] - 0.2, f.top[2]];
            let far = len(sub(p, eye()));
            return first_on_the_way(p).is_none_or(|h| h.1 > far - 0.3) && hero_sees(p);
        }
        // the cursor must be able to point at it: at its middle or near its top
        let (min, max): ([f32; 3], [f32; 3]) = (rd(f.lobj, L_BBOX_MIN), rd(f.lobj, L_BBOX_MAX));
        let c: [f32; 3] = rd(f.lobj, L_CENTRE);
        let high = [c[0], max[1] - (max[1] - min[1]) * 0.1, c[2]];
        if ![c, high].iter().any(|p| first_on_the_way(*p).is_some_and(|h| h.0 == f.lobj)) {
            return false;
        }
        // the hero's line ends before the thing itself
        let hero: [f32; 3] = rd(cur_character, O_POS);
        let d = [c[0] - hero[0], c[2] - hero[2]];
        let flat = libm(d[0] * d[0] + d[1] * d[1]);
        let half = libm((max[0] - min[0]) * (max[0] - min[0]) + (max[2] - min[2]) * (max[2] - min[2])) / 2.0 + 0.4;
        if flat <= half {
            return true;
        }
        let k = (flat - half) / flat;
        hero_sees([hero[0] + d[0] * k, high[1].max(hero[1] + 0.5), hero[2] + d[1] * k])
    }

    /// Whether each thing was in sight, looked up again every eighth frame.
    static mut SEEN: Vec<(usize, bool)> = Vec::new();
    static mut AGE: u32 = 0;

    /// The height above the hero panel. At 640x480 the panel's right half is higher than its left.
    unsafe fn free_height() -> i32 {
        let (w, h) = (gr_screen_width(), gr_screen_height());
        let mut y = h - rs_hud_get_panel_height();
        while y > h * 3 / 4 && (0..w).step_by(8).any(|x| rs_hud_mouse_in_panel(x, y - 1)) {
            y -= 1;
        }
        y
    }

    /// Called where the interface is drawn, under the hero panel. `state4`: the game is in play.
    pub unsafe fn draw() {
        let code = key();
        if code == 0 || !crate::input_os::rs_input_os_key_is_down(code) {
            AGE = 0;
            return;
        }
        let none_open = !ui_input_locked && interface_cur_screen == 0 && !crate::settings::page_host::is_open() && !tutorial_is_active();
        // 0x20 a cutscene, 0x80 the script editor; level 4 is the world map
        if !none_open || crate::ui_core::rs_ui_core_ui_message_box_is_active() || game_flags & 0xa0 != 0 || cur_level_index == 4 || cur_character.is_null()
            || rd::<u32>(cur_character, CH_FLAGS) & CF_SUMMONLIKE_OR_HIDDEN != 0
        {
            return;
        }
        let known = &mut *addr_of_mut!(SEEN);
        if AGE % 8 == 0 {
            known.clear();
        }
        AGE = AGE.wrapping_add(1);
        let mut found = collect();
        found.retain(|f| match known.iter().find(|k| k.0 == f.id) {
            Some(k) => k.1,
            None => {
                let s = seen(f);
                known.push((f.id, s));
                s
            }
        });
        let scale = (gr_screen_height() as f32 / 768.0).max(1.0) * crate::text_size::factor();
        let h = (gr_get_font_height(-1) as f32 * scale + 0.5) as i32;
        let pad = h / 4;
        let view = [0, 0, gr_screen_width(), free_height()];
        let low = gr_screen_height() - rs_hud_get_panel_height();
        let mut wants = Vec::new();
        let mut names = Vec::new();
        for f in &found {
            let mut v: Vertex = core::mem::zeroed();
            crate::gr3d::rs_gr3d_rotate_vertex(&mut v, &V3 { x: f.top[0], y: f.top[1], z: f.top[2] });
            v.flags = 0;
            crate::gr3d::rs_gr3d_project_vertex(&mut v);
            if v.flags & 1 == 0 {
                continue; // behind the camera
            }
            let s = crate::settings::ini::z(&f.name);
            let (mut w, mut fh) = (0, 0);
            gr_get_string_size(&mut w, &mut fh, s.as_ptr().cast(), -1, -1);
            // what lies beside the panel's higher half has its name above it
            let y = if v.sy as i32 <= low { (v.sy as i32).min(view[3]) } else { v.sy as i32 };
            wants.push(Want { x: v.sx as i32, y, w: (w as f32 * scale + 0.9) as i32 + 2 * pad });
            names.push(s);
        }
        for ((p, w), s) in place(&wants, h, view).iter().zip(&wants).zip(&names) {
            let Some([x, y]) = *p else { continue };
            gr_set_color(0, 0, 0, 150);
            gr_rect(x, y, w.w, h, gr_rect_mode, 1.0);
            let c = *addr_of!(ui_color_text);
            gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, 255);
            gr_string_scaled((x + pad) as f32, y as f32, s.as_ptr().cast(), scale, gr_string_mode);
        }
    }
}
