//! Fights easier to read (round 22, 2026-12-30, src/rust/notes/r22-fight.md): `[Game] HealthBars` = Original, Hurt or All, and `[Game] EnemyInfo` = 0 or 1.
//! Not in the original, which draws one health bar: over the character under the mouse. Both only read the game: no random number, no timer, no state.
//!
//! * The bars stand where the original's one stands, in its size. Nobody gets one whom the player may not notice (`noticed`) or who is behind a wall.
//! * The box names the enemy under the mouse, else the one the leader attacks: name, level, health as a bar, and the effects that run on it. Hit points as
//!   numbers, damage, protection and resistances are what the Assess skill is for: they are not shown.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Bars {
    #[default]
    Original,
    Hurt,
    All,
}

impl Bars {
    /// What stands in the file; anything unknown is the original.
    pub fn parse(s: &[u8]) -> Bars {
        [(&b"Hurt"[..], Bars::Hurt), (b"All", Bars::All)].into_iter().find(|w| s.trim_ascii().eq_ignore_ascii_case(w.0)).map_or(Bars::Original, |w| w.1)
    }
}

/// What the rules ask about a character.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who {
    /// 5 a creature, 7 the party and its summons, 9 a boss.
    pub kind: i32,
    pub team: i32,
    pub hp: f32,
    pub max: i32,
    /// Dead, dying or hidden by the game (a member while a summon has the stage, a boss in a leap).
    pub gone: bool,
    /// The invisibility effect runs.
    pub invisible: bool,
    /// How solid it is drawn, 0 to 255.
    pub alpha: u8,
    /// It hides or sneaks, or is still on its way into the world.
    pub sneaks: bool,
    /// Somebody rides on it: the cursor does not pick it either.
    pub mount: bool,
}

/// The situation the rules ask about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    /// The party is in combat.
    pub combat: bool,
    /// The battle mode runs: its computer friends are part of the player's army.
    pub battle: bool,
}

/// An enemy as the cursor knows one (it turns red over teams 2 and 3).
pub fn foe(w: &Who) -> bool {
    matches!(w.kind, 5 | 9) && matches!(w.team, 2 | 3)
}

/// The party, and in a battle the friends. In the story the game leaves the bar off a team 0 creature even under the mouse, so it has none here.
pub fn ours(w: &Who, now: Now) -> bool {
    w.kind == 7 || (now.battle && w.kind == 5 && w.team == 0)
}

/// May a bar or the box point at it? An enemy that hides, is invisible or fades, and a boss before its fight, are the game's secret.
pub fn noticed(w: &Who, now: Now) -> bool {
    if w.gone || w.mount || !(w.hp > 0.0) {
        return false;
    }
    if w.kind == 7 {
        return true;
    }
    !w.invisible && !w.sneaks && w.alpha >= 128 && (w.kind != 9 || now.combat || wounded(w))
}

pub fn wounded(w: &Who) -> bool {
    w.hp < w.max as f32
}

/// Has this character a bar, when it is in the picture and in sight?
pub fn has_bar(bars: Bars, w: &Who, now: Now) -> bool {
    (foe(w) || ours(w, now)) && noticed(w, now) && match bars {
        Bars::Original => false,
        Bars::Hurt => wounded(w),
        Bars::All => true,
    }
}

/// The filled part of a bar: nothing only when dead, everything only when unhurt.
pub fn filled(hp: f32, max: i32, width: i32) -> i32 {
    if !(hp > 0.0) || max <= 0 {
        return 0;
    }
    if hp >= max as f32 {
        return width;
    }
    ((hp as f64 / max as f64 * width as f64) as i32).clamp(1, (width - 1).max(1))
}

/// The time an effect still runs: "8 s", "2:05". An effect without an end has none.
pub fn time_left(ms: Option<i32>) -> String {
    match ms.map(|ms| (ms.max(0) + 999) / 1000) {
        None => String::new(),
        Some(s) if s < 60 => format!(" {s} s"),
        Some(s) => format!(" {}:{:02}", s / 60, s % 60),
    }
}

/// The game's word for an effect ("+Poison", as it flies up) without its sign.
pub fn plain(word: &[u8]) -> &[u8] {
    word.strip_prefix(b"+").unwrap_or(word)
}

/// A line cut to `room`, "..." at its end when something is missing.
pub fn cut(text: &[u8], room: i32, width: &dyn Fn(&[u8]) -> i32) -> Vec<u8> {
    if width(text) <= room {
        return text.to_vec();
    }
    let mut n = text.len();
    loop {
        let t = [text[..n].trim_ascii_end(), b"..."].concat();
        if n == 0 || width(&t) <= room {
            return t;
        }
        n -= 1;
    }
}

/// The effects in lines of `room`, none broken in its middle, at most `most` lines; what has no room is told by "...".
pub fn flow(parts: &[Vec<u8>], room: i32, most: usize, width: &dyn Fn(&[u8]) -> i32) -> Vec<Vec<u8>> {
    let mut lines: Vec<Vec<u8>> = vec![];
    for p in parts {
        let p = cut(p, room, width);
        if let Some(last) = lines.last_mut() {
            let joined = [&last[..], b", ", &p].concat();
            if width(&joined) <= room {
                *last = joined;
                continue;
            }
        }
        if lines.len() == most {
            if let Some(last) = lines.last_mut() {
                // whole effects make room for the dots: "Slow 1..." for "Slow 12 s" would tell a wrong time
                let mut keep = last.len();
                while width(&[&last[..keep], b", ..."].concat()) > room {
                    match last[..keep].windows(2).rposition(|c| c == b", ") {
                        Some(comma) => keep = comma,
                        None => break,
                    }
                }
                let more = [&last[..keep], b", ..."].concat();
                let name = last.split(|&c| c == b' ').next().unwrap_or_default();
                *last = if width(&more) <= room { more } else { cut(&[name, b"..."].concat(), room, width) };
            }
            break;
        }
        lines.push(p);
    }
    lines
}

/// The numbers of the box, all in screen units.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub w: i32,
    pub pad: i32,
    pub line: i32,
    pub bar: i32,
}

/// The box's look on a screen `screen_w` wide with a font `font_h` high: always as wide, so it does not jump with its text.
pub fn look(screen_w: i32, font_h: i32) -> Look {
    let pad = (font_h / 4).max(3);
    Look { w: (font_h * 13).min(screen_w / 2 - 4 * pad), pad, line: font_h, bar: (font_h / 3).max(5) }
}

impl Look {
    pub fn height(&self, lines: i32) -> i32 {
        self.pad * 3 + self.bar + self.line * lines
    }
    /// How many lines of text fit between y and `end`.
    pub fn lines(&self, y: i32, end: i32) -> i32 {
        ((end - y - self.height(0)) / self.line).max(0)
    }
}

/// The box's upper edge: below the message line (`message_y`, `message_h` high) and the fast mode's sign in the window's corner (42 of 768 lines).
pub fn top(message_y: i32, message_h: i32, screen_h: i32) -> i32 {
    (message_y + message_h).max(screen_h * 42 / 768) + 4
}

/// The box's left edge: the left corner, or the right one while somebody speaks over the left one (`speech`: a text stands in that half and third of the screen, which
/// are `third` high). None: both are taken, and what is said comes first.
pub fn side(screen_w: i32, look: &Look, y: i32, h: i32, third: i32, speech: &[[bool; 3]; 2]) -> Option<i32> {
    let taken = |s: usize| (0..3).any(|r| speech[s][r] && y < third * (r as i32 + 1) && y + h > third * r as i32);
    if !taken(0) {
        Some(2 * look.pad)
    } else if !taken(1) {
        Some(screen_w - 2 * look.pad - look.w)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "fight_info_tests.rs"]
mod tests;

#[cfg(not(test))]
pub use game::{draw_bars, draw_box, replaces};

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::char_harm::status::rs_char_harm_has_status as has_status;
    use crate::char_records::layout::Character;
    use crate::features::{config, sys};
    use crate::gr3d::{Vertex, V3};
    use core::ffi::{c_char, CStr};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    type P = *mut u8;
    type Ch = *mut Character;
    const CF_HELD: u32 = 0x2;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    /// Drawn in this frame.
    const OF_DRAWN: u32 = 0x2;
    const GF_COMBAT: i32 = 0x8;
    /// A cutscene, the script editor.
    const GF_NO_PLAY: i32 = 0x20 | 0x80;
    const WORLD_MAP: i32 = 4;
    const ST_INVISIBLE: i32 = 8;
    const INSTANCE_ALPHA: usize = 0xcc;
    const CAM_VIEW_POS: usize = 0x288;
    const AI_SUMMONING: i32 = 6;
    const AI_HIDING: i32 = 9;
    const AI_SNEAKING: i32 = 10;
    /// The original's bar.
    const BAR: (i32, i32) = (32, 5);
    /// Between the head and its bar, on the screen.
    const ABOVE: i32 = 6;
    /// The game's own words for the effects (strings.tbl: "+Blind" ...), by status; 0: it has none.
    const WORDS: [usize; 18] = [327, 326, 328, 329, 330, 331, 332, 0, 0, 333, 334, 335, 336, 337, 0, 0, 0, 0];

    extern "C" {
        static mut living_list: Character;
        static cur_character: P;
        static world_hover_object: P;
        static game_camera: u8;
        static game_flags: i32;
        static cur_level_index: i32;
        static ui_input_locked: bool;
        static interface_cur_screen: i32;
        static resolution_index: i32;
        static ui_color_text: [u8; 4];
        static gr_string_mode: u32;
        static gr_rect_mode: u32;
        static hud_message_y: [i32; 3];
        static hud_chain_message_pos: [[i32; 2]; 3];
        static hud_chain_message_timer: i32;
        static overhead_label_slot_used: [[u8; 3]; 2];
        #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
        #[link_name = "rs_gr2d_rect"] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
        #[link_name = "rs_gr2d_string"] fn gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
        #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
        #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
        #[link_name = "rs_gr2d_get_clip"] fn gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
        #[link_name = "rs_gr2d_screen_width"] fn gr_screen_width() -> i32;
        #[link_name = "rs_gr2d_screen_height"] fn gr_screen_height() -> i32;
        #[link_name = "render_scene_cb_conversation_idle"] fn conversation_idle() -> bool;
        #[link_name = "rs_side_screens_tutorial_is_active"] fn tutorial_is_active() -> bool;
    }

    /// The two settings, read again once a second, so a change in the settings acts at once.
    unsafe fn settings() -> (Bars, bool) {
        static mut KNOWN: (Bars, bool, u32, bool) = (Bars::Original, false, 0, false);
        let now = sys::GetTickCount();
        let (bars, info, at, known) = addr_of!(KNOWN).read();
        if known && now.wrapping_sub(at) < 1000 {
            return (bars, info);
        }
        let mut b = [0 as c_char; 32];
        config::ini_string(c"Game".as_ptr(), c"HealthBars".as_ptr(), c"Original".as_ptr(), b.as_mut_ptr(), b.len() as i32);
        let bars = Bars::parse(CStr::from_ptr(b.as_ptr()).to_bytes());
        let info = config::ini_int(c"Game".as_ptr(), c"EnemyInfo".as_ptr(), 0) != 0;
        KNOWN = (bars, info, now, true);
        (bars, info)
    }

    unsafe fn who(c: Ch) -> Who {
        let instance = (*c).instance;
        Who {
            kind: (*c).type_,
            team: (*c).team,
            hp: (*c).hp,
            max: crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), 0),
            gone: (*c).flags & (CF_HIDDEN | CF_DEAD) != 0 || crate::objects::rs_obj_is_dead_type(c.cast()),
            invisible: has_status(c.cast(), ST_INVISIBLE),
            alpha: if instance.is_null() { 0 } else { instance.add(INSTANCE_ALPHA).read() },
            sneaks: matches!((*c).ai.mode, AI_HIDING | AI_SNEAKING) || ((*c).ai.mode == AI_SUMMONING && (*c).flags & CF_HELD != 0),
            mount: crate::char_motion::rs_char_motion_is_mount(c.cast()),
        }
    }
    unsafe fn now() -> Now {
        Now { combat: game_flags & GF_COMBAT != 0, battle: crate::skirmish::running() }
    }
    unsafe fn living() -> impl Iterator<Item = Ch> {
        let end = addr_of_mut!(living_list);
        let mut c = (*end).live_next;
        core::iter::from_fn(move || {
            if c.is_null() || c == end {
                return None;
            }
            let this = c;
            c = unsafe { (*c).live_next };
            Some(this)
        })
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    fn len_sq(a: [f32; 3]) -> f32 {
        a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
    }
    unsafe fn pos(c: *const Character) -> [f32; 3] {
        [(*c).pos.x, (*c).pos.y, (*c).pos.z]
    }

    /// No wall between the camera and `p`, by the cursor's own test: walls that fade before the camera do not count.
    unsafe fn clear_to(p: [f32; 3]) -> bool {
        extern "C" { fn sqrtf(x: f32) -> f32; }
        let mut from: [f32; 3] = (addr_of!(game_camera).add(CAM_VIEW_POS) as *const [f32; 3]).read_unaligned();
        let d = sub(p, from);
        let l = sqrtf(len_sq(d));
        if !(l > 0.01) {
            return true;
        }
        let eye = from;
        let (mut dir, mut hit, mut face) = ([d[0] / l, d[1] / l, d[2] / l], [0f32; 3], 0i32);
        crate::gametarget::rs_world_pick_lobj(from.as_mut_ptr().cast(), dir.as_mut_ptr().cast(), hit.as_mut_ptr().cast(), &mut face) < 0
            || sqrtf(len_sq(sub(hit, eye))) > l - 0.3
    }

    /// Who was in sight, looked at again every eighth frame, a part of them in each.
    static mut SEEN: Vec<(i32, bool)> = Vec::new();
    static mut FRAME: i32 = 0;

    unsafe fn in_sight(c: Ch) -> bool {
        let known = &mut *addr_of_mut!(SEEN);
        let handle = (*c).handle;
        let at = known.iter().position(|k| k.0 == handle);
        if let Some(i) = at {
            if (handle & 7) != (FRAME & 7) {
                return known[i].1;
            }
        }
        let (p, h) = (pos(c), crate::char_motion::rs_char_motion_shown_height(c.cast()));
        let seen = clear_to([p[0], p[1] + h * 0.6, p[2]]) || clear_to([p[0], p[1] + h * 0.95, p[2]]);
        match at {
            Some(i) => known[i].1 = seen,
            None => known.push((handle, seen)),
        }
        seen
    }

    unsafe fn bars_on() -> Option<Bars> {
        let bars = settings().0;
        let play = game_flags & GF_NO_PLAY == 0 && cur_level_index != WORLD_MAP && !cur_character.is_null();
        (bars != Bars::Original && play && conversation_idle()).then_some(bars)
    }

    /// Just over the head as it is drawn: many stand, stoop or lunge well beside their position. The head's bone as the game's own marker over a head finds it
    /// (character_draw_overhead_bitmap); without one, the shown height.
    unsafe fn above_head(c: Ch) -> [f32; 3] {
        extern "C" { fn render_scene_cb_inst_mesh_tag(inst: P, name: *const c_char) -> i32; }
        let (p, inst) = (pos(c), (*c).instance as P);
        let mut tag = render_scene_cb_inst_mesh_tag(inst, c"BDBN-Head".as_ptr());
        if tag < 0 {
            tag = render_scene_cb_inst_mesh_tag(inst, c"Head".as_ptr());
        }
        if tag < 0 {
            return [p[0], p[1] + crate::char_motion::rs_char_motion_shown_height(c.cast()), p[2]];
        }
        let (mut b, mut turn) = ([0f32; 3], [0f32; 9]);
        crate::character_instance::rs_ci_get_bone_transform(inst.cast(), b.as_mut_ptr().cast(), turn.as_mut_ptr().cast(), tag);
        let m = (addr_of!((*c).orient) as *const [f32; 9]).read_unaligned();
        // out into the world: along the three axes, as rs_ci_get_bone_world_transform does (the game's marker turns the other way)
        let axis = |i: usize| b[0] * m[i] + b[1] * m[i + 3] + b[2] * m[i + 6];
        [p[0] + axis(0), p[1] + axis(1) + 0.3, p[2] + axis(2)]
    }

    /// Whose bar is drawn: drawn itself, and as near as the original asks for. The one under the mouse has its bar also when unhurt, as in the original.
    unsafe fn shown(c: Ch, bars: Bars, now: Now) -> Option<Who> {
        let hero = pos(cur_character as Ch);
        if (*c).obj_flags & OF_DRAWN == 0 || !matches!((*c).type_, 5 | 7 | 9) || (hero[1] - (*c).pos.y).abs() > 4.0 || len_sq(sub(hero, pos(c))) > 2500.0 {
            return None;
        }
        let (w, bars) = (who(c), if c == world_hover_object as Ch { Bars::All } else { bars });
        (has_bar(bars, &w, now) && in_sight(c)).then_some(w)
    }

    /// Does `draw_bars` draw the bar of the character under the mouse? Then the original's is left out: it stands 0.75 above the head in the world, which the
    /// slanting camera shows well beside its owner, and with twenty bars nobody could tell whose it is.
    pub unsafe fn replaces(c: P) -> bool {
        bars_on().is_some_and(|bars| !c.is_null() && shown(c as Ch, bars, now()).is_some())
    }

    /// levelrender_render_scene, after the original's one bar: the bars of HealthBars=Hurt and All, the farthest first, just above the heads.
    pub unsafe fn draw_bars() {
        let Some(bars) = bars_on() else { return };
        FRAME = FRAME.wrapping_add(1);
        if (*addr_of!(SEEN)).len() > 400 {
            (*addr_of_mut!(SEEN)).clear(); // handles of the dead
        }
        let now = now();
        let mut all: Vec<(f32, Ch, Who)> = Vec::new();
        for c in living() {
            if let Some(w) = shown(c, bars, now) {
                let eye = (addr_of!(game_camera).add(CAM_VIEW_POS) as *const [f32; 3]).read_unaligned();
                all.push((len_sq(sub(eye, pos(c))), c, w));
            }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
        gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
        for (_, c, w) in &all {
            let p = above_head(*c);
            let mut v: Vertex = core::mem::zeroed();
            crate::gr3d::rs_gr3d_rotate_vertex(&mut v, &V3 { x: p[0], y: p[1], z: p[2] });
            v.flags = 0;
            crate::gr3d::rs_gr3d_project_vertex(&mut v);
            if v.flags & 1 == 0 {
                continue; // behind the camera
            }
            let (x, y) = ((v.sx - 16.0 - cx as f32) as i32, v.sy as i32 - ABOVE - BAR.1);
            gr_set_color(0, 0, 0, 255);
            gr_rect(x - 1, y - 1, BAR.0 + 2, BAR.1 + 2, gr_rect_mode, 1.0);
            bar(x, y, BAR.0, BAR.1, w, now);
        }
    }

    /// The original's red for an enemy, green for the own side: also apart by their brightness.
    unsafe fn bar(x: i32, y: i32, width: i32, h: i32, w: &Who, now: Now) {
        let (dark, light) = if ours(w, now) { ([0, 0x38, 0], [0x50, 0xe0, 0x50]) } else { ([0x40, 0, 0], [0xff, 0, 0]) };
        gr_set_color(dark[0], dark[1], dark[2], 255);
        gr_rect(x, y, width, h, gr_rect_mode, 1.0);
        let n = filled(w.hp, w.max, width);
        if n > 0 {
            gr_set_color(light[0], light[1], light[2], 255);
            gr_rect(x, y, n, h, gr_rect_mode, 1.0);
        }
    }

    unsafe fn width(s: &[u8]) -> i32 {
        let (mut w, mut h) = (0, 0);
        if !s.is_empty() {
            gr_get_string_size(&mut w, &mut h, crate::settings::ini::z(s).as_ptr().cast(), -1, -1);
        }
        w
    }

    unsafe fn effects(c: Ch) -> Vec<Vec<u8>> {
        let mut v = Vec::new();
        for id in 0..18usize {
            if !has_status(c.cast(), id as i32) {
                continue;
            }
            let text = WORDS[id];
            let word = if text != 0 { crate::localize::rs_localize_get_string_ptr(text as i32) } else { null_mut() };
            let word: &[u8] = match id {
                7 => b"Light",
                8 => b"Invisible",
                14 => b"In fire",
                15 => b"In a blizzard",
                16 => b"In ice",
                17 => b"In darkness",
                _ if word.is_null() || (*word).is_null() => continue,
                _ => plain(CStr::from_ptr((*word) as *const c_char).to_bytes()),
            };
            // held by an item (1) or until a script ends it (2): no end; a wall's effect lasts as long as one stands in it, its clock says nothing
            let s = &(*c).status[id];
            let ends = s.kind == 0 && !matches!(id, 14 | 15 | 17);
            let left = ends.then(|| crate::mem_time::rs_mem_time_gt_GetRemainingTime(addr_of!(s.timer).cast()));
            if left.is_some_and(|ms| ms <= 0) {
                continue;
            }
            v.push([word, time_left(left).as_bytes()].concat());
        }
        v
    }

    /// The enemy under the mouse, else the one the leader attacks.
    unsafe fn enemy() -> Option<(Ch, Who)> {
        let now = now();
        let ok = |c: Ch| {
            let w = who(c);
            (foe(&w) && noticed(&w, now)).then_some((c, w))
        };
        // the pointer is of an earlier moment of the frame: only one that is still in the list is looked at
        let hover = world_hover_object as Ch;
        if !hover.is_null() {
            if let Some(found) = living().find(|&c| c == hover && (*c).obj_flags & OF_DRAWN != 0).and_then(ok) {
                return Some(found);
            }
        }
        let target = (*(cur_character as Ch)).ai.target;
        if target == -1 {
            return None;
        }
        let c = crate::objects::rs_living_from_handle(target) as Ch;
        if c.is_null() { None } else { ok(c) }
    }

    /// Called where the interface is drawn, under the hero panel and the messages.
    pub unsafe fn draw_box() {
        if !settings().1 {
            return;
        }
        if ui_input_locked || interface_cur_screen != 0 || game_flags & GF_NO_PLAY != 0 || cur_level_index == WORLD_MAP || cur_character.is_null()
            || crate::settings::page_host::is_open() || tutorial_is_active() || crate::ui_core::rs_ui_core_ui_message_box_is_active() || crate::skirmish::shows_result()
        {
            return;
        }
        let Some((c, w)) = enemy() else { return };
        let _size = crate::text_size::Scope::enter();
        let (sw, sh, font_h) = (gr_screen_width(), gr_screen_height(), gr_get_font_height(-1));
        let r = resolution_index.clamp(0, 2) as usize;
        let l = look(sw, font_h);
        // larger text can break the message into two lines
        let y = top(hud_message_y[r], font_h * if crate::text_size::on() { 2 } else { 1 }, sh);
        // the chain's word stands under the box for four seconds; without it large text has room for three lines of effects
        let chain = crate::mem_time::rs_mem_time_gt_GetRemainingTime(addr_of!(hud_chain_message_timer).cast()) > 0;
        let most = l.lines(y, hud_chain_message_pos[r][1] - 4).max(if chain { 2 } else { 5 });
        let room = l.w - 2 * l.pad;
        let wide = |s: &[u8]| unsafe { width(s) };

        let mut b = [0 as c_char; 0x100];
        crate::char_records::game::rs_char_records_display_name(c.cast(), b.as_mut_ptr().cast());
        let level = format!("Level {}", (*c).level);
        let level_w = width(level.as_bytes());
        let name = CStr::from_ptr(b.as_ptr()).to_bytes();
        let two = wide(name) + 2 * font_h / 3 + level_w > room;
        let name = cut(name, room, &wide);
        let head = 1 + two as i32;
        let effects = flow(&effects(c), room, (most - head).max(0) as usize, &wide);
        let h = l.height(head + effects.len() as i32);
        // render_scene.rs: speech stands in halves and thirds of the screen less 120 lines
        let speech = addr_of!(overhead_label_slot_used).read().map(|s| s.map(|u| u != 0));
        let Some(x) = side(sw, &l, y, h, (sh - 120) / 3, &speech) else { return };

        gr_set_color(0, 0, 0, 170);
        gr_rect(x, y, l.w, h, gr_rect_mode, 1.0);
        let ink = |bright: bool| unsafe {
            let c = addr_of!(ui_color_text).read();
            if bright { gr_set_color(235, 225, 200, 255) } else { gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, 255) }
        };
        let put = |x: i32, y: i32, s: &[u8]| unsafe { gr_string(x, y, crate::settings::ini::z(s).as_ptr().cast(), -1, gr_string_mode) };
        let mut line = y + l.pad;
        ink(true);
        put(x + l.pad, line, &name);
        ink(false);
        if two {
            line += l.line;
            put(x + l.pad, line, level.as_bytes());
        } else {
            put(x + l.w - l.pad - level_w, line, level.as_bytes());
        }
        line += l.line + l.pad / 2;
        bar(x + l.pad, line, room, l.bar, &w, Now { combat: true, battle: false });
        line += l.bar + l.pad / 2;
        ink(false);
        for e in &effects {
            put(x + l.pad, line, e);
            line += l.line;
        }
    }
}
