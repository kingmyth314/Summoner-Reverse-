//! Round 21 (2026-12-29): [Display] InterfaceScale above 100 on wide screens. Notes: src/rust/notes/r21-interface.md.
//!
//! The game resolution is only a coordinate space (the output map scales it into the window), so it can change from one screen to the next: play (the HUD,
//! the conversation, the pickup and assess boxes, the play menu) gets a smaller space of the same shape, in which the unchanged 1024x768 layout is larger;
//! everything that fills the 768 lines (the menus, the full and side panels, the settings pages, cutscenes, the script editor, loading) keeps the game's own.
//! The smaller space has fewer than 768 lines, so in play each part of the layout has a place of its own (`Place`): the HUD at the bottom, the conversation
//! at the top, boxes in the middle. At 100 % and below nothing here does anything.
use core::ffi::c_int;

const LAYOUT_W: c_int = 1024;
const LAYOUT_H: c_int = 768;
/// The first layout line of the HUD.
const HUD: c_int = 664;
/// Between a box and the HUD or the screen's edge.
pub const GAP: c_int = 4;
/// The tallest boxes of play (pickup and assess, 378 lines) and the HUD's 104 lines need 490 lines with a little room: 512 are left at this size.
const MOST: c_int = 150;

/// The largest interface for a game of w x h, in percent: the layout is 1024 wide. 100 where there is no room, or where the layout is not the 768-line one.
pub fn most_percent(w: c_int, h: c_int) -> c_int {
    if h != LAYOUT_H || w <= LAYOUT_W {
        return 100;
    }
    ((w * 100 + LAYOUT_W / 2) / LAYOUT_W).clamp(100, MOST)
}

/// How much further than the 1024x768 layout's its right and bottom border are on a screen of w x h (play's space is lower than the layout). The smaller
/// layouts (`resolution_index` 0 and 1) belong to screens of their own size.
pub fn past_layout(w: c_int, h: c_int, resolution_index: c_int) -> [c_int; 2] {
    if resolution_index == 2 { [w - LAYOUT_W, h - LAYOUT_H] } else { [0, 0] }
}

/// The coordinate space of play for a game of w x h with the interface at `percent` (no more than `most_percent`): the same shape, never narrower than the
/// layout. Of the heights next to the wanted one it takes the one whose shape is nearest the game's.
pub fn play_size(w: c_int, h: c_int, percent: c_int) -> (c_int, c_int) {
    if percent <= 100 || w <= 0 || h <= 0 {
        return (w, h);
    }
    let want = (h * 100 + percent / 2) / percent;
    let shape = |ph: c_int| (ph * w + h / 2) / h;
    let off = |ph: c_int| (shape(ph) * h - ph * w).abs();
    let mut best = (0, 0);
    for ph in [want, want + 1, want - 1, want + 2, want - 2, want + 3] {
        if shape(ph) >= LAYOUT_W && (best.1 == 0 || off(ph) < off(best.1)) {
            best = (shape(ph), ph);
        }
    }
    if best.1 == 0 { (LAYOUT_W, (LAYOUT_W * h + w / 2) / w) } else { best }
}

/// Where a part of the 1024x768 layout sits in play's space.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    /// The HUD: the layout's last line on the screen's last.
    Bottom,
    /// What the layout has at its top: the conversation, messages, the camera's mode.
    Top,
    /// The middle of the layout in the middle of the screen: message boxes.
    Middle,
    /// A box of the layout from line y, h high: as Middle, but higher where it would cover the HUD.
    Box { y: c_int, h: c_int },
    /// Positions in the 3D picture (the world map's labels): not moved at all.
    World,
    /// A box from line y, h high, that must end above the HUD's top (a layout line).
    Above { y: c_int, h: c_int, hud: c_int },
    /// As it was at another time (a tooltip keeps the place of the screen that set it).
    Shift(c_int, c_int),
}

/// The lines a box may have in a space h high: above the HUD, a little room over and under it.
pub fn free_lines(h: c_int) -> c_int {
    h - (LAYOUT_H - HUD) - 2 * GAP
}

/// How far a part moves in a w x h space.
pub fn shift(p: Place, w: c_int, h: c_int) -> (c_int, c_int) {
    let x = (w - LAYOUT_W) / 2;
    match p {
        Place::Bottom => (x, h - LAYOUT_H),
        Place::Top => (x, 0),
        Place::Middle => (x, (h - LAYOUT_H) / 2),
        Place::Box { y, h: box_h } => (x, ((h - LAYOUT_H) / 2).min(HUD + h - LAYOUT_H - GAP - (y + box_h)).max(GAP - y)),
        Place::World => (0, 0),
        Place::Above { y, h: box_h, hud } => {
            let end = hud + h - LAYOUT_H - GAP; // the HUD's top on the screen, a little room
            (x, (end - (y + box_h)).min(0).max(GAP - y))
        }
        Place::Shift(dx, dy) => (dx, dy),
    }
}

/// The part of a screen of the interface (interface_cur_screen) in play's space; None: the screen needs the 768 lines.
pub fn place_of_screen(s: c_int) -> Option<Place> {
    match s {
        0 => Some(Place::Bottom),
        13 => Some(Place::Top),
        4 => Some(Place::Box { y: 194, h: 378 }),
        9 => Some(Place::Box { y: 218, h: 332 }),
        20 => Some(Place::Box { y: 195, h: 378 }),
        _ => None,
    }
}

/// Whether play's space is the one to use.
pub fn wanted(in_play: bool, cutscene_or_editor: bool, page_covers: bool, screen: c_int) -> bool {
    in_play && !cutscene_or_editor && !page_covers && place_of_screen(screen).is_some()
}

/// A position after the space changed from `from` to `to` units: the same point of the picture (its middle), inside the new space.
pub fn moved(v: c_int, from: c_int, to: c_int) -> c_int {
    if from <= 0 {
        return v;
    }
    ((2 * v as i64 + 1) * to as i64 / (2 * from as i64)).clamp(0, (to as i64 - 1).max(0)) as c_int
}

#[cfg(not(test))]
pub use game::*;
/// The unit tests have no game.
#[cfg(test)]
pub unsafe fn leave() {}
#[cfg(not(test))]
mod game {
    use super::*;
    use crate::features::config::ini_int;
    use crate::features::sys::*;
    use crate::features::widescreen;

    #[repr(C)]
    struct ScreenHead {
        _flags: c_int,
        max_w: c_int,
        max_h: c_int,
    }
    extern "C" {
        static mut gr_screen: ScreenHead;
        static mut game_flags: u32;
        static mut mouse_x: c_int;
        static mut mouse_y: c_int;
        static mut mouse_prev_x: c_int;
        static mut mouse_prev_y: c_int;
        static mut game_mouse_x: c_int;
        static mut game_mouse_y: c_int;
        static mut player_input: [u32; 3];
        static mut resolution_index: c_int;
        static mut ui_tooltip_visible: u8;
        #[link_name = "rs_gr2d_reset_clip"]
        fn gr_reset_clip();
    }
    const GF_CUTSCENE_OR_EDITOR: u32 = 0x20 | 0x80;

    /// 0 not looked at yet, 1 off, 2 on.
    static mut STATE: u8 = 0;
    static mut IN_PLAY: bool = false;
    static mut OWN: (c_int, c_int) = (0, 0);
    static mut PLAY: (c_int, c_int) = (0, 0);
    /// The shift of the part that is drawn or asked now.
    static mut NOW: (c_int, c_int) = (0, 0);
    /// The shift the visible tooltip was set with.
    static mut TIP: (c_int, c_int) = (0, 0);
    /// Counts the changes: a `placed` that finds another number leaves the mouse alone.
    static mut CHANGES: u32 = 0;

    unsafe fn look() {
        if gr_screen.max_w <= 0 || gr_screen.max_h <= 0 {
            return; // before gr_init
        }
        STATE = 1;
        let percent = ini_int(cs!("Display"), cs!("InterfaceScale"), 100);
        if percent <= 100 {
            return;
        }
        OWN = (gr_screen.max_w, gr_screen.max_h);
        let most = if resolution_index == 2 && ini_int(cs!("Display"), cs!("CenterHud"), 1) != 0 { most_percent(OWN.0, OWN.1) } else { 100 };
        if percent > most {
            log(c"interface: InterfaceScale %d%%: a game of %d x %d has room for %d%%".as_ptr(), percent, most);
        }
        if most <= 100 {
            return;
        }
        PLAY = play_size(OWN.0, OWN.1, percent.min(most));
        if PLAY == OWN {
            return;
        }
        STATE = 2;
        log(c"interface: InterfaceScale %d%%: play is laid out in %d x %d".as_ptr(), percent.min(most), 0);
    }

    unsafe fn log(fmt: *const core::ffi::c_char, percent: c_int, most: c_int) {
        extern "C" {
            #[link_name = "rs_host_display_log"]
            fn host_log(msg: *const core::ffi::c_char);
        }
        let mut b = [0 as core::ffi::c_char; 160];
        let (w, h) = if STATE == 2 { PLAY } else { OWN };
        crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 159, fmt, percent, w, h, most);
        host_log(b.as_ptr());
    }

    /// The space play is drawn in, whatever is open now: its width, and with InterfaceScale above 100 the lines a box may have in it (`free_lines`).
    pub unsafe fn space() -> (c_int, Option<c_int>) {
        if STATE == 0 {
            look();
        }
        if STATE == 2 { (PLAY.0, Some(free_lines(PLAY.1))) } else { (gr_screen.max_w, None) }
    }
    /// The lines a box may have, while play's space is in use.
    pub unsafe fn free_now() -> Option<c_int> {
        IN_PLAY.then(|| free_lines(PLAY.1))
    }

    /// Play's space is in use: the shifts are this module's.
    #[inline(always)]
    pub fn on() -> bool {
        unsafe { IN_PLAY }
    }
    #[inline(always)]
    pub unsafe fn now() -> (c_int, c_int) {
        NOW
    }

    unsafe fn change(play: bool) {
        if play == IN_PLAY {
            return;
        }
        widescreen::settle();
        let (from, to) = if play { (OWN, PLAY) } else { (PLAY, OWN) };
        IN_PLAY = play;
        CHANGES = CHANGES.wrapping_add(1);
        gr_screen.max_w = to.0;
        gr_screen.max_h = to.1;
        gr_reset_clip();
        // The cursor stays where it is in the picture, and its next movement is measured from there.
        mouse_x = moved(mouse_x, from.0, to.0);
        mouse_y = moved(mouse_y, from.1, to.1);
        mouse_prev_x = moved(mouse_prev_x, from.0, to.0);
        mouse_prev_y = moved(mouse_prev_y, from.1, to.1);
        player_input[1] = moved(player_input[1] as c_int, from.0, to.0) as u32;
        player_input[2] = moved(player_input[2] as c_int, from.1, to.1) as u32;
        NOW = if play { shift(Place::Bottom, to.0, to.1) } else { (0, 0) };
        widescreen::cursor_moved(&raw mut game_mouse_x, &raw mut game_mouse_y);
        // These have places in the other space: the tooltip goes, what the party's surroundings say is placed again.
        ui_tooltip_visible = 0;
        crate::render_scene::rs_render_scene_overhead_label_slots_clear();
    }

    /// The space the open screen needs. Asked at the start of a frame, before the interface's input, before the 3D view is set up and before the interface is
    /// drawn (a click or a script may have opened another screen since). True: it changed.
    pub unsafe fn update() -> bool {
        if STATE != 2 {
            if STATE == 0 {
                look();
            }
            return false;
        }
        let play = wanted(gameseq_get_state() == 4, game_flags & GF_CUTSCENE_OR_EDITOR != 0, crate::settings::page_host::covers(), ft_interface_cur_screen());
        let before = IN_PLAY;
        change(play);
        play != before
    }

    /// The game's own space, for what draws frames of its own (loading, movies).
    pub unsafe fn leave() {
        change(false);
    }

    /// Runs `f` for a part of the interface: its drawing and the cursor it reads are shifted to the part's place.
    #[inline(always)]
    pub unsafe fn placed<R>(p: Place, f: impl FnOnce() -> R) -> R {
        if !IN_PLAY {
            return if matches!(p, Place::World) { widescreen::unshifted(f) } else { f() };
        }
        let (was, change, tip) = (NOW, CHANGES, ui_tooltip_visible);
        move_to(shift(p, PLAY.0, PLAY.1));
        let r = f();
        if change == CHANGES {
            if ui_tooltip_visible != 0 && tip == 0 {
                TIP = NOW;
            }
            move_to(was);
        }
        r
    }
    unsafe fn move_to(s: (c_int, c_int)) {
        game_mouse_x += NOW.0 - s.0;
        game_mouse_y += NOW.1 - s.1;
        NOW = s;
    }

    /// The place of an open screen, for its input and drawing.
    pub unsafe fn screen_place(s: c_int) -> Place {
        place_of_screen(s).unwrap_or(Place::Bottom)
    }
    /// Without a tooltip on the screen: the next one is the HUD's, unless `placed` finds that another part set it.
    pub unsafe fn tooltip_none() {
        if ui_tooltip_visible == 0 {
            TIP = NOW;
        }
    }
    pub unsafe fn tooltip_place() -> Place {
        Place::Shift(TIP.0, TIP.1)
    }

    /// The world map's label border (the layout's 1024x768) reaches this much further on this screen.
    pub unsafe fn border_more() -> [c_int; 2] {
        super::past_layout(gr_screen.max_w, gr_screen.max_h, resolution_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text_size;

    /// The 768-high game sizes of the common shapes: 4:3, 5:4 (never narrower than 1024), 16:10, 16:9, 21:9 twice, 32:9.
    const SHAPES: [(c_int, c_int); 6] = [(1024, 100), (1228, 120), (1366, 133), (1820, 150), (1834, 150), (2730, 150)];

    #[test]
    fn the_shape_decides_the_largest_size() {
        for (w, most) in SHAPES {
            assert_eq!(most_percent(w, 768), most, "{w}");
        }
        // smaller interface sizes, the smaller layouts, and a width between
        assert_eq!([most_percent(1820, 1024), most_percent(640, 480), most_percent(800, 600), most_percent(1025, 768)], [100; 4]);
    }

    #[test]
    fn the_space_of_play_has_the_games_shape_and_holds_the_layout() {
        for (w, most) in SHAPES {
            for percent in 101..=most {
                let (pw, ph) = play_size(w, 768, percent);
                assert!(pw >= 1024 && ph < 768, "{w} {percent}: {pw}x{ph}");
                // no more than half a unit off the shape
                assert!((pw * 768 - ph * w).abs() <= 768 / 2 + 1, "{w} {percent}: {pw}x{ph}");
                let got = 76800 / ph;
                assert!((got - percent).abs() <= 1, "{w} {percent}: {pw}x{ph} is {got}");
            }
            assert_eq!((play_size(w, 768, 100), play_size(w, 768, 75)), ((w, 768), (w, 768)));
        }
        assert_eq!(play_size(1366, 768, 133), (1028, 578));
    }

    #[test]
    fn every_part_is_on_the_screen() {
        for (w, most) in SHAPES {
            for percent in 101..=most {
                let (pw, ph) = play_size(w, 768, percent);
                let hud = HUD + shift(Place::Bottom, pw, ph).1;
                assert_eq!(hud, ph - 104);
                for p in [Place::Bottom, Place::Top, Place::Middle] {
                    let x = shift(p, pw, ph).0;
                    assert!(x >= 0 && x + 1024 <= pw, "{p:?} {pw}");
                }
                // the conversation, a message box, the list after a death (new_hud.cpp, a title and two rows), and the boxes that say how high they are
                let mut boxes = vec![(Place::Top, 6, 332), (Place::Middle, 252, 264), (Place::Middle, 224, 83)];
                for f in [1.25, 1.5] {
                    // the same with TextSize: dialogue.rs, ui_core.rs, hud.rs
                    let talk = text_size::scaled(332, text_size::room(332, free_lines(ph) + GAP - 6, f));
                    let message = text_size::scaled(264, f);
                    boxes.push((Place::Top, 6, talk));
                    boxes.push((Place::Box { y: (768 - message) / 2, h: message }, (768 - message) / 2, message));
                    boxes.push((Place::Middle, 224, 11 + 3 * text_size::scaled(24, f)));
                    assert!(talk >= 332);
                }
                boxes.extend([4, 9, 20].map(|s| match place_of_screen(s) {
                    Some(p @ Place::Box { y, h }) => (p, y, h),
                    p => panic!("{s}: {p:?}"),
                }));
                for (p, y, h) in boxes {
                    let y = y + shift(p, pw, ph).1;
                    assert!(y >= 0 && y + h <= hud, "{pw}x{ph}: {y}..{} above {hud}", y + h);
                }
                // the tutorial's two places, with boxes of all heights
                for y in [96, 320] {
                    for h in [60, 200, 380] {
                        let t = y + shift(Place::Above { y, h, hud: HUD }, pw, ph).1;
                        assert!(t >= 4 && t <= y && t + h <= hud, "{pw}x{ph}: {t} {h}");
                    }
                    // and with the most lines TextSize leaves it
                    let (y, h) = (y.min(768 - free_lines(ph) - 10), free_lines(ph));
                    let t = y + shift(Place::Above { y, h, hud: HUD }, pw, ph).1;
                    assert!(t >= GAP && t + h <= hud - GAP, "{pw}x{ph}: {t}");
                }
            }
        }
        assert_eq!(shift(Place::Box { y: 218, h: 332 }, 1228, 700).1, -34); // there is room: the middle
        assert_eq!(shift(Place::World, 1138, 640), (0, 0));
        assert_eq!(shift(Place::Above { y: 96, h: 100, hud: HUD }, 1024, 576), (0, 0)); // fits where it is
    }

    #[test]
    fn the_world_maps_border_is_the_screens() {
        assert_eq!(past_layout(1024, 768, 2), [0, 0]); // 4:3: as the game had it
        assert_eq!(past_layout(1366, 768, 2), [342, 0]);
        assert_eq!(past_layout(1820, 1024, 2), [796, 256]);
        assert_eq!(past_layout(1028, 578, 2), [4, -190]);
        assert_eq!((past_layout(640, 480, 0), past_layout(800, 600, 1)), ([0, 0], [0, 0]));
    }

    #[test]
    fn only_play_is_larger() {
        for s in 0..=22 {
            assert_eq!(wanted(true, false, false, s), matches!(s, 0 | 4 | 9 | 13 | 20), "{s}");
            assert!(!wanted(false, false, false, s) && !wanted(true, true, false, s) && !wanted(true, false, true, s));
        }
    }

    #[test]
    fn the_cursor_stays_on_its_point() {
        for v in 0..1024 {
            let there = moved(v, 1024, 1366);
            assert_eq!(moved(there, 1366, 1024), v);
        }
        assert_eq!((moved(0, 768, 576), moved(767, 768, 576), moved(5, 0, 576)), (0, 575, 5));
        assert_eq!((moved(-3, 768, 576), moved(9999, 768, 576)), (0, 575));
    }
}
