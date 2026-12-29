//! Item comparison (round 20, 2026-12-26, src/rust/notes/r20-items.md; `[Game] ItemComparison`, on by default). Not in the original.
//!
//! The item window (inventory and shops) shows an item's text. With the setting on, a second panel under it shows the same values beside those of
//! what the chosen party member would take off to wear the item, each with its difference. The item window moves up to make room. The original's
//! text and its buffer are not touched: everything here is text of its own, in vectors.
//!
//! What comes off follows `rs_character_equip_item`: a two-handed weapon replaces weapon and shield, a shield replaces a two-handed weapon too,
//! full armour replaces body armour and leggings, leggings replace full armour. A ring goes on either finger, so both are shown.

use alloc::format;
use alloc::vec::Vec;

/// Text in the game's own code page.
pub type Text = Vec<u8>;

/// The places of the worn gear (Character::equipment) a type goes to or empties, by its slot (item_slot_names).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Taken {
    /// Not something to wear.
    Nothing,
    /// All of these come off together.
    Together(&'static [usize]),
    /// One of two fingers.
    Either(usize, usize),
}

/// `two_handed`: a two-handed weapon is in the hand (5); `heavy`: full armour is on the body (7).
pub fn taken(slot: i32, two_handed: bool, heavy: bool) -> Taken {
    match slot {
        0 => Taken::Together(&[0]),
        1 => Taken::Either(1, 2),
        2 => Taken::Together(&[3]),
        3 => Taken::Together(&[4]),
        4 => Taken::Together(&[5]),
        5 if two_handed => Taken::Together(&[5, 6]),
        5 => Taken::Together(&[6]),
        6 => Taken::Together(&[7]),
        7 if heavy => Taken::Together(&[7, 8]),
        7 => Taken::Together(&[8]),
        8 => Taken::Together(&[7, 8]),
        9 => Taken::Together(&[5, 6]),
        _ => Taken::Nothing,
    }
}

/// What an item (or several worn together) gives. The numbers are the ones the item window prints.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gives {
    pub damage: Option<i32>,
    pub protection: Option<i32>,
    /// As printed: 1 / the table's number, higher is faster.
    pub speed: Option<f64>,
    /// Skills, resistances, hit and action points: the label and the number.
    pub mods: Vec<(Text, i32)>,
    /// Lasting effects, a spell in it, an effect on a hit.
    pub extras: Vec<Text>,
    pub value: i32,
}

impl Gives {
    fn add_mod(&mut self, name: &[u8], n: i32) {
        match self.mods.iter_mut().find(|m| m.0 == name) {
            Some(m) => m.1 = m.1.saturating_add(n),
            None => self.mods.push((name.to_vec(), n)),
        }
    }
    fn add_extra(&mut self, name: &[u8]) {
        if !self.extras.iter().any(|e| e == name) {
            self.extras.push(name.to_vec());
        }
    }
    /// Several items at once, as the game adds them up (Character::skill_equip_mod multiplies the speeds).
    pub fn sum(all: &[Gives]) -> Gives {
        let mut s = Gives::default();
        for g in all {
            let add = |a: Option<i32>, b: Option<i32>| if a.is_none() { b } else { a.map(|a| a.saturating_add(b.unwrap_or(0))) };
            s.damage = add(s.damage, g.damage);
            s.protection = add(s.protection, g.protection);
            s.speed = if s.speed.is_none() { g.speed } else { s.speed.map(|v| v * g.speed.unwrap_or(1.0)) };
            g.mods.iter().for_each(|m| s.add_mod(&m.0, m.1));
            g.extras.iter().for_each(|e| s.add_extra(e));
            s.value = s.value.saturating_add(g.value);
        }
        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Better,
    Worse,
    /// No difference, or one that is neither good nor bad (the price).
    Neutral,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: Text,
    /// Both are empty for an effect, which has no number: it is there or not, and `change` says so.
    pub this: Text,
    pub worn: Text,
    pub change: Text,
    pub verdict: Verdict,
}

/// The labels that come from the game's text table.
#[derive(Clone, Debug, Default)]
pub struct Labels {
    pub damage: Text,
    pub protection: Text,
    pub speed: Text,
    pub value: Text,
}

fn verdict(d: i64) -> Verdict {
    match d {
        0 => Verdict::Neutral,
        d if d > 0 => Verdict::Better,
        _ => Verdict::Worse,
    }
}

fn number_row(name: &[u8], this: i32, worn: i32, signed: bool) -> Row {
    let d = this as i64 - worn as i64;
    let show = |n: i32| if signed && n != 0 { format!("{n:+}") } else { format!("{n}") }.into_bytes();
    Row { name: name.to_vec(), this: show(this), worn: show(worn), change: if d == 0 { b"=".to_vec() } else { format!("{d:+}").into_bytes() }, verdict: verdict(d) }
}

/// Every value that one side has, new item first. The most important rows come first: a panel that is too small leaves out the last ones.
pub fn rows(this: &Gives, worn: &Gives, l: &Labels) -> Vec<Row> {
    let mut v = Vec::new();
    let mut number = |name: &[u8], a: Option<i32>, b: Option<i32>| {
        if a.is_some() || b.is_some() {
            v.push(number_row(name, a.unwrap_or(0), b.unwrap_or(0), false));
        }
    };
    number(&l.damage, this.damage, worn.damage);
    number(&l.protection, this.protection, worn.protection);
    if this.speed.is_some() || worn.speed.is_some() {
        // the difference of what is printed, so that the numbers add up
        let cents = |s: Option<f64>| (s.unwrap_or(1.0) * 100.0 + 0.5) as i64;
        let (a, b) = (cents(this.speed), cents(worn.speed));
        let d = a - b;
        let show = |c: i64| format!("{}.{:02}", c / 100, c % 100);
        let change = if d == 0 { "=".into() } else { format!("{}{}", if d > 0 { '+' } else { '-' }, show(d.abs())) };
        v.push(Row { name: l.speed.clone(), this: show(a).into_bytes(), worn: show(b).into_bytes(), change: change.into_bytes(), verdict: verdict(d) });
    }
    let of = |g: &Gives, name: &[u8]| g.mods.iter().find(|m| m.0 == name).map_or(0, |m| m.1);
    let new_mods = this.mods.iter().map(|m| &m.0);
    for name in new_mods.chain(worn.mods.iter().map(|m| &m.0).filter(|n| !this.mods.iter().any(|m| m.0 == **n))) {
        v.push(number_row(name, of(this, name), of(worn, name), true));
    }
    let lost = worn.extras.iter().filter(|e| !this.extras.contains(e));
    for name in this.extras.iter().chain(lost) {
        let (a, b) = (this.extras.contains(name), worn.extras.contains(name));
        let (change, verdict): (&[u8], _) = match (a, b) {
            (true, false) => (b"+ new", Verdict::Better),
            (false, true) => (b"- lost", Verdict::Worse),
            _ => (b"=", Verdict::Neutral),
        };
        v.push(Row { name: name.clone(), this: Text::new(), worn: Text::new(), change: change.to_vec(), verdict });
    }
    v.push(Row { verdict: Verdict::Neutral, ..number_row(&l.value, this.value, worn.value, false) });
    v
}

/// The label in one of the game's formats: "Damage: %d\n" gives "Damage", "Resist %s: +%d\n" with "Cold" gives "Resist Cold".
pub fn label(format: &[u8], name: &[u8]) -> Text {
    let mut out = Text::new();
    let mut rest = format;
    while let Some((&c, after)) = rest.split_first() {
        match c {
            b':' | b'\n' => break,
            b'%' if after.first() == Some(&b's') => {
                out.extend_from_slice(name);
                rest = &after[1..];
            }
            b'%' => break,
            _ => {
                out.push(c);
                rest = after;
            }
        }
    }
    let (from, to) = (out.iter().position(|c| *c != b' ').unwrap_or(0), out.iter().rposition(|c| *c != b' ').map_or(0, |p| p + 1));
    out[from.min(to)..to].to_vec()
}

/// One comparison: against what comes off, or against one finger's ring.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub head: Text,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Comparison {
    /// In a warning colour: the member cannot use the item.
    pub note: Text,
    pub blocks: Vec<Block>,
}

/// One worn place: what is there, if anything, and whether it is the very item looked at.
#[derive(Clone, Debug)]
pub struct Worn {
    pub name: Text,
    pub gives: Gives,
    pub same: bool,
}

/// `worn(place)`: what the member `who` has there.
pub fn compare(who: &[u8], this: &Gives, slot: i32, two_handed: bool, heavy: bool, worn: &dyn Fn(usize) -> Option<Worn>, note: Text, l: &Labels) -> Option<Comparison> {
    let mut blocks = Vec::new();
    let mut block = |title: &[u8], places: &[usize]| {
        let on: Vec<Worn> = places.iter().filter_map(|&p| worn(p)).collect();
        let mut head = title.to_vec();
        if on.iter().any(|w| w.same) {
            head.extend_from_slice(b"this item");
            blocks.push(Block { head, rows: Vec::new() });
            return;
        }
        if on.is_empty() {
            head.extend_from_slice(b"nothing");
        }
        for (i, w) in on.iter().enumerate() {
            if i > 0 {
                head.extend_from_slice(b" + ");
            }
            head.extend_from_slice(&w.name);
        }
        let all: Vec<Gives> = on.into_iter().map(|w| w.gives).collect();
        blocks.push(Block { head, rows: rows(this, &Gives::sum(&all), l) });
    };
    match taken(slot, two_handed, heavy) {
        Taken::Nothing => return None,
        Taken::Together(places) => block(&[who, b" wears: "].concat(), places),
        Taken::Either(a, b) => {
            block(&[who, b", ring 1: "].concat(), &[a]);
            block(b"Ring 2: ", &[b]);
        }
    }
    Some(Comparison { note, blocks })
}

// ---- The picture ---------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Text,
    Head,
    Better,
    Worse,
    Note,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Put {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub text: Text,
    pub ink: Ink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// The panel (only as high as its lines need) and its texts. `cut` texts end in dots, `dropped` rows found no place.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub panel: Rect,
    pub scale: f32,
    pub puts: Vec<Put>,
    pub cut: usize,
    pub dropped: usize,
}

/// The text of the panel at most this much smaller than the game's.
const SCALES: [f32; 4] = [1.0, 0.92, 0.84, 0.76];
const COLUMN_HEADS: [&[u8]; 3] = [b"This", b"Worn", b"Change"];

/// `largest`: the size to try first (text_size.rs), smaller by eighths down to 1.0 and then as `SCALES`.
/// `measure`: the width of a text at the game's size; `fh`: the height of a line at that size.
pub fn picture(c: &Comparison, area: Rect, fh: i32, measure: &dyn Fn(&[u8]) -> i32, largest: f32) -> Picture {
    let mut last = None;
    let larger = (0..8).map(|i| largest - i as f32 * 0.125).take_while(|&s| s > 1.0);
    for scale in larger.chain(SCALES) {
        let p = at_scale(c, area, fh, measure, scale);
        if p.cut == 0 && p.dropped == 0 {
            return p;
        }
        last = Some(p);
    }
    last.unwrap()
}

fn at_scale(c: &Comparison, area: Rect, fh: i32, measure: &dyn Fn(&[u8]) -> i32, scale: f32) -> Picture {
    let width = |s: &[u8]| (measure(s) as f32 * scale + 0.9) as i32;
    let line = ((fh as f32 * scale + 0.5) as i32).max(1);
    let pad = (fh / 2).max(4);
    let inner = Rect { x: area.x + pad, y: area.y + pad / 2, w: area.w - 2 * pad, h: area.h - pad };
    let (mut puts, mut cut, mut dropped) = (Vec::new(), 0, 0);
    let mut put = |x: i32, y: i32, w: i32, right: bool, text: &[u8], ink: Ink| {
        let mut t = text.to_vec();
        if width(&t) > w {
            cut += 1;
            while !t.is_empty() && width(&[&t[..], b"..."].concat()) > w {
                t.pop();
            }
            t.extend_from_slice(b"...");
            if width(&t) > w {
                t.clear();
            }
        }
        let tw = width(&t);
        puts.push(Put { x: if right { x + w - tw } else { x }, y, w: tw, text: t, ink });
    };
    let mut y = inner.y;
    if !c.note.is_empty() {
        put(inner.x, y, inner.w, false, &c.note, Ink::Note);
        y += line;
    }
    let gap = pad * 3;
    let half = (inner.w - gap) / 2;
    let two = c.blocks.len() > 1;
    let mut bottom = y;
    for (i, b) in c.blocks.iter().enumerate() {
        // two rings stand side by side; one comparison has its rows in two columns
        let x = inner.x + if two { i as i32 * (half + gap) } else { 0 };
        put(x, y, if two { half } else { inner.w }, false, &b.head, Ink::Head);
        let mut top = y + line;
        bottom = bottom.max(top);
        if b.rows.is_empty() {
            continue;
        }
        let columns = if two || b.rows.len() < 2 { 1 } else { 2 };
        let room = ((inner.y + inner.h - top) / line - 1).max(0) as usize;
        let each = b.rows.len().div_ceil(columns).min(room);
        dropped += b.rows.len().saturating_sub(each * columns);
        if each == 0 {
            continue;
        }
        for (k, part) in b.rows.chunks(each).take(columns).enumerate() {
            let x = x + k as i32 * (half + gap);
            let cells = |r: &Row| [width(&r.this), width(&r.worn), width(&r.change)];
            let mut w = COLUMN_HEADS.map(width);
            for r in part {
                w = core::array::from_fn(|j| w[j].max(cells(r)[j]));
            }
            let space = (line * 3 / 4).max(6);
            let mut at = [half - w[0] - w[1] - w[2] - 2 * space, half - w[1] - w[2] - space, half - w[2]];
            // beside each other two rings have no room for the ring's own numbers, which the item window shows above
            let first = two as usize;
            if two {
                at[0] = at[1];
            }
            for j in first..3 {
                put(x + at[j], top, w[j], true, COLUMN_HEADS[j], Ink::Head);
            }
            for (n, r) in part.iter().enumerate() {
                let y = top + (n as i32 + 1) * line;
                let end = if r.worn.is_empty() { half - width(&r.change) } else { at[0] };
                put(x, y, end - space, false, &r.name, Ink::Text);
                if !two {
                    put(x + at[0], y, w[0], true, &r.this, Ink::Text);
                }
                put(x + at[1], y, w[1], true, &r.worn, Ink::Text);
                let ink = match r.verdict {
                    Verdict::Better => Ink::Better,
                    Verdict::Worse => Ink::Worse,
                    Verdict::Neutral => Ink::Text,
                };
                put(x + at[2], y, w[2], true, &r.change, ink);
            }
        }
        top += (each as i32 + 1) * line;
        bottom = bottom.max(top);
    }
    Picture { panel: Rect { h: (bottom - area.y + pad / 2).min(area.h), ..area }, scale, puts, cut, dropped }
}

/// How far the item window moves up, and the area below it: `win` is the window as the original places it, `h` the height of the layout.
pub fn make_room(win: Rect, h: i32) -> (i32, Rect) {
    let edge = (h / 128).max(3);
    let up = edge - win.y;
    let y = edge + win.h + edge;
    (up.min(0), Rect { x: win.x, y, w: win.w, h: h - edge - y })
}

#[cfg(test)]
#[path = "item_compare_tests.rs"]
mod tests;

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::items::{maths, rs_character_meets_item_requirements, rs_item_get_display_name, rs_item_type_is_identified};
    use core::ffi::{c_char, c_void, CStr};
    use core::ptr::{addr_of, addr_of_mut};

    type P = *mut u8;
    // item_info, ItemType, Character (items.rs has the same)
    const II_TYPE: usize = 0x8;
    const IT_KIND: usize = 0x8;
    const IT_VALUE: usize = 0x28;
    const IT_SLOT: usize = 0x2c;
    const IT_SKILL_MODS: usize = 0x30;
    const IT_RESIST_MODS: usize = 0x50;
    const IT_STAT_MODS: usize = 0x70;
    const IT_STATUS_EFFECTS: usize = 0x80;
    const IT_CHARGE_EFFECT: usize = 0x90;
    const IT_FLAGS: usize = 0x98;
    const IT_DAMAGE: usize = 0xa8;
    const IT_SPEED: usize = 0xb0;
    const IT_WEAPON_TRIGGERED: usize = 0xd8;
    const IT_ARMOUR_SPEED: usize = 0x128;
    const IT_PROTECTION: usize = 0x130;
    const IT_ARMOUR_TRIGGERED: usize = 0x138;
    const ITF_STEALTH: u16 = 0x10;
    const CH_EQUIPMENT: usize = 0x7c8;
    const SKILL_INFO_SIZE: usize = 0x48;

    extern "C" {
        static mut damage_type_loc_names: [*mut *mut c_char; 7];
        static mut ring_stat_names: [*mut *mut c_char; 2];
        static mut status_effect_names: [*mut *mut c_char; 18];
        static mut spell_display_names: [*mut *mut c_char; 108];
        static mut localize_strings: [*mut c_char; 1000];
        static mut skill_table: u8;
        static mut resolution_index: i32;
        static message_popup_bkgrnd_bm: i32;
        static ui_color_text: [u8; 4];
        static gr_string_mode: u32;
        static gr_rect_mode: u32;
        static gr_bitmap_wrap_mode: u32;
        #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
        #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn ui_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
        #[link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"]
        fn ui_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
        #[link_name = "rs_gr2d_string_scaled"] fn gr_string_scaled(x: f32, y: f32, s: *const c_char, scale: f32, mode: u32);
        #[link_name = "rs_bitmaps_get_dimensions"] fn bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
        #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
        #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
    }

    static mut PICTURE: Option<Picture> = None;

    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read_unaligned()
    }
    unsafe fn bytes(s: *const c_char) -> Text {
        if s.is_null() { Text::new() } else { CStr::from_ptr(s).to_bytes().to_vec() }
    }
    unsafe fn loc(slot: *mut *mut c_char) -> Text {
        bytes(crate::localize::rs_localize_string_or_invalid(slot.cast()).cast())
    }
    unsafe fn string(id: usize) -> Text {
        bytes((addr_of!(localize_strings) as *const *const c_char).add(id).read())
    }
    unsafe fn at(table: *const *mut *mut c_char, i: i32) -> Text {
        loc(*table.offset(i as isize))
    }

    /// The numbers of `rs_ring_format_info`, rounded as it rounds them.
    unsafe fn gives(t: P) -> Gives {
        let mut g = Gives { value: rd(t, IT_VALUE), ..Default::default() };
        let speed = |s: f32| if s != 0.0 { 1.0 / s as f64 } else { 1.0 };
        let kind: i32 = rd(t, IT_KIND);
        match kind {
            0 => {
                g.damage = Some(rd::<u16>(t, IT_DAMAGE) as i32);
                g.speed = Some(speed(rd(t, IT_SPEED)));
            }
            1 => {
                g.protection = Some(maths::round_scaled(rd(t, IT_PROTECTION), 100.0));
                g.speed = Some(speed(rd(t, IT_ARMOUR_SPEED)));
            }
            _ => {}
        }
        let shown = |bits: i32| {
            let v = f32::from_bits(bits as u32);
            if v >= 0.0 { maths::round10(v) } else { -maths::round10_neg(v) }
        };
        for i in 0..4 {
            let m: *const [i32; 2] = rd(t, IT_SKILL_MODS + 8 * i);
            if !m.is_null() {
                let slot = rd::<*mut *mut c_char>(addr_of!(skill_table), (*m)[0] as usize * SKILL_INFO_SIZE);
                g.add_mod(&loc(slot), shown((*m)[1]));
            }
        }
        for i in 0..4 {
            let m: *const [i32; 2] = rd(t, IT_RESIST_MODS + 8 * i);
            if !m.is_null() {
                g.add_mod(&label(&string(299), &at(addr_of!(damage_type_loc_names).cast(), (*m)[0])), shown((*m)[1]));
            }
        }
        for i in 0..2 {
            let m: *const [i32; 2] = rd(t, IT_STAT_MODS + 8 * i);
            if !m.is_null() {
                g.add_mod(&at(addr_of!(ring_stat_names).cast(), (*m)[0]), (*m)[1]);
            }
        }
        if rd::<u16>(t, IT_FLAGS) & ITF_STEALTH != 0 {
            g.add_extra(&string(302));
        }
        for i in 0..9 {
            if rd::<i8>(t, IT_STATUS_EFFECTS + i) >= 0 {
                g.add_extra(&at(addr_of!(status_effect_names).cast(), i as i32));
            }
        }
        let spell = |i: i32| at(addr_of!(spell_display_names).cast(), i);
        let charge: *const i32 = rd(t, IT_CHARGE_EFFECT);
        if !charge.is_null() {
            g.add_extra(&spell(*charge));
        }
        let triggered: *const i32 = match kind {
            0 => rd(t, IT_WEAPON_TRIGGERED),
            1 => rd(t, IT_ARMOUR_TRIGGERED),
            _ => core::ptr::null(),
        };
        if !triggered.is_null() {
            g.add_extra(&[&label(&string(304), b"")[..], b" ", &spell(*triggered)].concat());
        }
        g
    }

    unsafe fn name(t: P) -> Text {
        let mut b = [0 as c_char; 256];
        rs_item_get_display_name(b.as_mut_ptr(), t);
        bytes(b.as_ptr())
    }

    unsafe fn measure(s: &[u8]) -> i32 {
        let (mut w, mut h) = (0, 0);
        gr_get_string_size(&mut w, &mut h, crate::settings::ini::z(s).as_ptr().cast(), -1, -1);
        w
    }

    pub unsafe fn enabled() -> bool {
        crate::features::config::ini_int(c"Game".as_ptr(), c"ItemComparison".as_ptr(), 1) != 0
    }

    unsafe fn build(who: P, item: P) -> Option<Comparison> {
        let t: P = rd(item, II_TYPE);
        let on = |i: usize| rd::<P>(who, CH_EQUIPMENT + 8 * i);
        let slot_at = |i: usize| if on(i).is_null() { -1 } else { rd::<i32>(rd::<P>(on(i), II_TYPE), IT_SLOT) };
        let slot: i32 = rd(t, IT_SLOT);
        let mut n = [0 as c_char; 256];
        crate::char_records::game::rs_char_records_display_name(who.cast(), n.as_mut_ptr());
        let who_name = bytes(n.as_ptr());
        let worn = |i: usize| {
            let w = on(i);
            (!w.is_null()).then(|| {
                let t: P = rd(w, II_TYPE);
                Worn { name: name(t), gives: gives(t), same: w == item }
            })
        };
        let note = if !rs_item_type_is_identified(t) {
            b"Nobody can use this item before it is identified.".to_vec()
        } else if !rs_character_meets_item_requirements(who, t) {
            [&who_name[..], b" cannot use this item."].concat()
        } else {
            Text::new()
        };
        let labels = Labels { damage: label(&string(277), b""), protection: label(&string(280), b""), speed: label(&string(278), b""), value: label(&string(274), b"") };
        compare(&who_name, &gives(t), slot, slot_at(5) == 9, slot_at(7) == 8, &worn, note, &labels)
    }

    /// The item window opens for `item`, which stands at `win`: how far it has to move (0: it stays, and there is no comparison).
    pub unsafe fn open(item: *mut c_void, who: *mut c_void, win: Rect) -> i32 {
        *addr_of_mut!(PICTURE) = None;
        if item.is_null() || who.is_null() || !enabled() {
            return 0;
        }
        let Some(c) = build(who.cast(), item.cast()) else { return 0 };
        let h = [480, 600, 768][(resolution_index as usize).min(2)];
        let (up, area) = make_room(win, h);
        let p = picture(&c, area, gr_get_font_height(-1), &|s| measure(s), crate::text_size::factor());
        if p.cut + p.dropped > 0 {
            let s = format!("item comparison: {} texts cut, {} rows left out\0", p.cut, p.dropped);
            crate::features::sys::exp_log_text(c"%s".as_ptr(), s.as_ptr());
        }
        *addr_of_mut!(PICTURE) = Some(p);
        up
    }

    pub unsafe fn close() {
        *addr_of_mut!(PICTURE) = None;
    }

    unsafe fn color(c: [u8; 4]) {
        gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32);
    }
    unsafe fn fill(r: Rect, c: [u8; 4]) {
        color(c);
        ui_rect(r.x, r.y, r.w, r.h, gr_rect_mode, 1.0);
    }

    pub unsafe fn draw() {
        let Some(p) = &*addr_of!(PICTURE) else { return };
        let r = p.panel;
        // the marble of the game's message box (always loaded; 474 x 267 with its frame and title line), as in the settings pages
        let (mut w, mut h) = (0, 0);
        if message_popup_bkgrnd_bm >= 0 {
            bm_get_dimensions(message_popup_bkgrnd_bm, &mut w, &mut h);
        }
        if w < 100 || h < 100 {
            fill(r, [2, 22, 2, 255]);
        } else {
            color([255; 4]);
            let (sx, sy) = (w * 14 / 474, h * 52 / 267);
            ui_bitmap_stretched(message_popup_bkgrnd_bm, r.x, r.y, r.w, r.h, sx, sy, w * 460 / 474 - sx, h * 254 / 267 - sy, gr_bitmap_wrap_mode);
        }
        // the thin green line around the item window
        let edge = [58, 120, 66, 255];
        fill(Rect { h: 1, ..r }, edge);
        fill(Rect { y: r.y + r.h - 1, h: 1, ..r }, edge);
        fill(Rect { w: 1, ..r }, edge);
        fill(Rect { x: r.x + r.w - 1, w: 1, ..r }, edge);
        let (dx, dy) = crate::features::widescreen::draw_shift();
        for t in &p.puts {
            color(match t.ink {
                Ink::Text => *addr_of!(ui_color_text),
                Ink::Head => [150, 190, 150, 255],
                Ink::Better => [90, 255, 120, 255],
                Ink::Worse => [255, 120, 80, 255],
                Ink::Note => [255, 190, 70, 255],
            });
            gr_string_scaled((t.x + dx) as f32, (t.y + dy) as f32, crate::settings::ini::z(&t.text).as_ptr().cast(), p.scale, gr_string_mode);
        }
    }
}
