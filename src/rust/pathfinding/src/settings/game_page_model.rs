//! The settings pages in the game, without the game: the values, the rows of each page, what a key or a click does to a value, the keys and their
//! conflicts, and what Save has to do with every change (src/rust/notes/r19-pages.md). game_page.rs is the screen, game_page_draw.rs its picture.
use super::display::{exclusive_modes, exclusive_text, row_of, rows_too_large, size_for_shape, window_sizes, SHAPES};
use super::ini::{atof, atoi, Value};
use super::mods_page::ModList;
use super::keys::{self, action_of, bindings_text, console_text, extra_keys, key_code, key_name, target, ConsoleKey, ACTIONS, COMMAND_ROOM, MAX_CONSOLE_KEYS};
use super::table::{self as t, Kind, Page, Setting, When};
use crate::host_keys::keynames::{bindings_reset, bindings_set, ieq, Bindings, KEY_MOUSE_BASE};
use crate::look::{self, Style};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ptr::eq;

pub static PAGES: [(Page, &str, &str); 7] = [
    (Page::Game, "Game", "Game"),
    (Page::Display, "Display", "Display and graphics"),
    (Page::Sound, "Sound", "Sound"),
    (Page::Controls, "Controls", "Controls"),
    (Page::Controller, "Controller", "Controller"),
    (Page::Extras, "Extras", "Extras"),
    // only while the player uses mods (Model::pages)
    (Page::Mods, "Mods", "Mods"),
];

/// The boxes of the old Options screen that do nothing in this game: summoner.cfg keeps their bytes.
static DEAD: [&Setting; 3] = [&t::OLD_ANTIALIAS, &t::OLD_VSYNC, &t::MULTIPLAYER];
/// The fixes that also want [Fixes] Enabled (pages.rs).
static GATED: [&Setting; 2] = [&t::DAMAGE_DICE, &t::SHADOW_SIZES];

/// A heading before a setting.
static HEADS: [(&Setting, &str); 17] = [
    (&t::QUICKSAVE_SLOTS, "Quicksave"),
    (&t::AUTOSAVE, "Autosave"),
    (&t::COMBAT_CHAINING, "Play"),
    (&t::RENDERER, "Screen"),
    (&t::GAME_WIDTH, "Interface"),
    (&t::FIELD_OF_VIEW, "Picture"),
    (&t::TEXTURE_DETAIL, "Detail"),
    (&t::HIRES_INTERFACE, "Other"),
    (&t::SPEED_KEY, "Fast mode"),
    (&t::CONFIG_KEY, "Settings and camera"),
    (&t::BOSS_HEIGHT, "Optional fixes"),
    (&t::TENTACLE_GRAB, "Experimental"),
    (&t::EDITOR_ENABLED, "Script editor"),
    (&t::MODS_ENABLED, "Mods"),
    (&t::SAVE_EDITOR, "Saves"),
    (&t::XP_MULTIPLIER, "Cheats"),
    (&t::PAD_INPUTS[0], "Buttons and sticks"),
];

#[derive(Clone, Copy)]
pub enum Row {
    Head(&'static str),
    Set(&'static Setting),
    /// The graphics style: several settings at once (look.rs).
    Style,
    /// A game action and its keys (keys.rs ACTIONS).
    Action(usize),
    ResetKeys,
    /// A console command and its key.
    Console(usize),
    NewConsole,
    /// A mod (mods_page.rs).
    Mod(usize),
    /// There is no mod.
    NoMods,
    /// A file that more than one active mod has.
    Shared(usize),
}

impl Row {
    pub fn can_select(&self) -> bool {
        !matches!(self, Row::Head(_))
    }
}

/// What a row waits for when Enter or a click starts it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    /// Nothing: the value was changed.
    Done,
    /// The next key press.
    Key,
    /// Text typed into a field.
    Text,
    ResetKeys,
}

/// A size chosen from a list that fills several keys.
#[derive(Clone, Copy, PartialEq)]
enum Sizes {
    Window,
    Game,
    Exclusive,
}

fn sizes(s: &Setting) -> Option<Sizes> {
    match s {
        s if eq(s, &t::WINDOW_WIDTH) => Some(Sizes::Window),
        s if eq(s, &t::GAME_WIDTH) => Some(Sizes::Game),
        s if eq(s, &t::EXCLUSIVE_WIDTH) => Some(Sizes::Exclusive),
        _ => None,
    }
}

/// The settings a row of the page sets.
fn members(s: &'static Setting) -> Vec<&'static Setting> {
    match sizes(s) {
        Some(Sizes::Window) => vec![&t::WINDOW_WIDTH, &t::WINDOW_HEIGHT],
        Some(Sizes::Game) => vec![&t::GAME_WIDTH, &t::GAME_HEIGHT],
        Some(Sizes::Exclusive) => vec![&t::EXCLUSIVE_WIDTH, &t::EXCLUSIVE_HEIGHT, &t::EXCLUSIVE_REFRESH],
        None => vec![s],
    }
}

/// Keys that are written together (save_changed).
fn group(s: &Setting) -> u8 {
    [&t::WINDOW_WIDTH, &t::GAME_WIDTH, &t::EXCLUSIVE_WIDTH].iter().position(|w| members(w).iter().any(|m| eq(*m, s))).map_or(0, |i| i as u8 + 1)
}

/// Could leave the player without a picture: asked about after the change.
pub fn risky(s: &Setting) -> bool {
    group(s) != 0 || [&t::RENDERER, &t::MODE, &t::INTERFACE_SCALE, &t::ANTIALIASING, &t::VSYNC, &t::VULKAN_PRESENT, &t::GRAPHICS_CARD].iter().any(|r| eq(*r, s))
}

/// Stands with the graphics style, above the page's "Picture".
fn in_style(s: &Setting) -> bool {
    look::PARTS.iter().any(|p| eq(p.set, s)) || eq(s, &t::COMPARE_KEY)
}

/// Not saved yet, but already seen or heard: Cancel puts it back.
pub fn tried_at_once(s: &Setting) -> bool {
    [&t::SFX_VOLUME, &t::MUSIC_VOLUME, &t::GAMMA].iter().any(|r| eq(*r, s))
}

fn percent(s: &Setting) -> bool {
    eq(s, &t::SFX_VOLUME) || eq(s, &t::MUSIC_VOLUME)
}

/// A slider's lower and upper end and its step.
pub fn range(s: &Setting) -> Option<(f64, f64, f64)> {
    match s.kind {
        Kind::Int { lo, hi, step, .. } => Some((lo as f64, hi as f64, step as f64)),
        Kind::Real { lo, hi, step, .. } | Kind::Positive { lo, hi, step } => Some((lo, hi, step)),
        _ => None,
    }
}

fn may_be_zero(s: &Setting) -> bool {
    matches!(s.kind, Kind::Int { zero: true, .. })
}

/// What an empty value stands for: the game's own number.
fn own(s: &Setting) -> f64 {
    match s {
        s if eq(s, &t::FIELD_OF_VIEW) => 73.74,
        s if eq(s, &t::CAMERA_ZOOM) => 1.0,
        s if eq(s, &t::INTERACT_RANGE) || eq(s, &t::CONTAINER_RANGE) => 5.0,
        _ => 0.0,
    }
}

fn amount(s: &Setting, v: &[u8]) -> f64 {
    if v.is_empty() { own(s) } else { atof(v) }
}

/// Two places are enough for every step of the table.
fn two_places(v: f64) -> f64 {
    (v * 100.0 + if v < 0.0 { -0.5 } else { 0.5 }) as i64 as f64 / 100.0
}

/// A slider's value nearest to `v`.
fn number(s: &Setting, v: f64) -> Vec<u8> {
    let Some((lo, hi, step)) = range(s) else { return Vec::new() };
    let nearest = |x: f64| (x + 0.5) as i64 as f64; // x is 0 or more
    let v = (lo + nearest((v.clamp(lo, hi) - lo) / step) * step).min(hi);
    two_places(v).to_string().into_bytes()
}

/// Where a slider's value is, 0 to 1.
pub fn position(s: &Setting, v: &[u8]) -> f64 {
    range(s).map_or(0.0, |(lo, hi, _)| ((amount(s, v) - lo) / (hi - lo)).clamp(0.0, 1.0))
}

/// A slider's value at a place of its bar, 0 to 1. The left end is 0 where 0 has a meaning of its own.
pub fn at(s: &Setting, place: f64) -> Vec<u8> {
    match range(s) {
        Some((lo, _, _)) if place <= 0.0 && lo > 0.0 && may_be_zero(s) => b"0".to_vec(),
        Some((lo, hi, _)) => number(s, lo + (hi - lo) * place),
        None => Vec::new(),
    }
}

/// One step on (`by` 1) or back (-1): the next row of a list (round the end), the other side of a switch, a slider's next step.
pub fn step(s: &Setting, v: &[u8], by: i32) -> Vec<u8> {
    match s.kind {
        Kind::Switch => if atoi(v) != 0 { b"0".to_vec() } else { b"1".to_vec() },
        Kind::Words(r) | Kind::Numbers(r) => {
            // a value no row has: a word shows as the first row, a number stands before the first
            let i = match s.row_of(v) {
                Some(i) => i as i32 + by,
                None if matches!(s.kind, Kind::Words(_)) => by,
                None => if by > 0 { 0 } else { -1 },
            };
            r[i.rem_euclid(r.len() as i32) as usize].0.as_bytes().to_vec()
        }
        Kind::Card => crate::graphics_cards::step(&lossy(v), by).into_bytes(),
        _ => {
            let Some((lo, hi, st)) = range(s) else { return v.to_vec() };
            let a = amount(s, v);
            // a typed number may be outside the slider: a step there goes to its end
            if by < 0 && a <= lo {
                return if may_be_zero(s) { b"0".to_vec() } else { v.to_vec() };
            }
            if by > 0 && a >= hi {
                return v.to_vec();
            }
            let on_step = atof(&number(s, a));
            // from between two steps to the next one, not over it
            let next = match by {
                1 if on_step > a + 1e-6 => on_step,
                -1 if on_step < a - 1e-6 => on_step,
                _ => on_step + by as f64 * st,
            };
            number(s, next)
        }
    }
}

/// What a click or a typed character may start: numbers a player types.
pub fn typed(s: &Setting) -> bool {
    s.is_ini() && range(s).is_some()
}

/// Why a typed value is not taken.
pub fn refusal(s: &Setting) -> String {
    let empty = "or nothing for the game's own";
    match s.kind {
        Kind::Int { lo, hi, zero, .. } if zero && lo > 0 => format!("A whole number from {lo} to {hi}, or 0."),
        Kind::Int { lo, hi, .. } => format!("A whole number from {lo} to {hi}."),
        Kind::Real { lo, hi, empty: true, .. } => format!("A number from {lo} to {hi}, {empty}."),
        Kind::Real { lo, hi, .. } => format!("A number from {lo} to {hi}."),
        _ => format!("A number above 0, {empty}."),
    }
}

/// Is every character of a typed number one? (atof takes "1x" as 1.)
fn is_number(s: &Setting, v: &[u8]) -> bool {
    let dots = v.iter().filter(|&&c| c == b'.').count();
    v.iter().all(|c| c.is_ascii_digit() || *c == b'.') && dots <= if matches!(s.kind, Kind::Int { .. }) { 0 } else { 1 } && v != b"."
}

/// What is left of a list row that is too wide: the text without its remark in brackets.
pub fn short(s: &str) -> &str {
    s.find(" (").map_or(s, |i| &s[..i])
}

pub fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Lines of at most `w`, cut at blanks, and inside a word that is wider (`width` measures a text).
pub fn wrap(s: &str, w: i32, width: &dyn Fn(&str) -> i32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in s.split(' ').filter(|w| !w.is_empty()) {
        let joined = out.last().map(|l| format!("{l} {word}"));
        match joined {
            Some(j) if width(&j) <= w => *out.last_mut().unwrap() = j,
            _ => {
                let mut word = word;
                while width(word) > w {
                    let fits = word.char_indices().map(|c| c.0).skip(1).take_while(|&n| width(&word[..n]) <= w).last();
                    let Some(n) = fits else { break };
                    out.push(word[..n].into());
                    word = &word[n..];
                }
                out.push(word.into());
            }
        }
    }
    out
}

/// The first row shown, so that row `selected` of `n` is among the `fits` rows shown (with a row to spare where there is one).
pub fn scrolled(first: usize, selected: usize, n: usize, fits: usize) -> usize {
    let last = n.saturating_sub(fits);
    let lo = (selected + 2).saturating_sub(fits); // the row after it shows
    let hi = selected.saturating_sub(1); // the row before it shows
    if fits < 3 { selected.min(last) } else { first.clamp(lo.min(hi), hi.max(lo)).min(last) }
}

/// One setting whose value changed.
pub struct Change {
    pub set: &'static Setting,
    pub old: Vec<u8>,
    pub new: Vec<u8>,
}

/// "Section.Key", as live.rs and [Pending] name a setting of the ini.
pub fn dotted(s: &Setting) -> String {
    format!("{}.{}", s.key().section.to_str().unwrap_or(""), s.key().name.to_str().unwrap_or(""))
}

pub struct Model {
    list: Vec<&'static Setting>,
    /// Per setting of `list`: the value the files and the game had, and the page's.
    shown: Vec<Vec<u8>>,
    now: Vec<Vec<u8>>,
    pub bindings: Bindings,
    shown_bindings: Vec<u8>,
    pub console: Vec<ConsoleKey>,
    shown_console: Vec<u8>,
    /// [Fixes] Enabled as the file has it.
    fixes_enabled: bool,
    windows: Vec<(i32, i32)>,
    games: Vec<(i32, i32)>,
    exclusives: Vec<(i32, i32, i32)>,
    desktop: (i32, i32),
    /// The player's own mixture of the settings a graphics style sets, kept while they step through the styles.
    own_look: Option<Vec<Vec<u8>>>,
    /// Read when the page is seen first.
    pub mods: Option<ModList>,
}

impl Model {
    /// `read`: a setting's text; `modes`: the display's modes; `keys`, `console`: the two sections of the ini.
    pub fn new(read: &dyn Fn(&'static Setting) -> Vec<u8>, modes: &[(i32, i32, i32)], desktop: (i32, i32), keys: &[u8], console: &[u8]) -> Model {
        let list: Vec<_> = t::all().filter(|s| !DEAD.iter().any(|d| eq(*d, *s))).collect();
        let shown: Vec<_> = list.iter().map(|s| read(s)).collect();
        let mut bindings = Bindings::ZERO;
        keys::parse_bindings(keys, &mut bindings);
        let console = keys::parse_console(console);
        let mut m = Model {
            now: shown.clone(), list, shown, bindings, shown_bindings: bindings_text(&bindings), shown_console: console_text(&console), console, fixes_enabled: true,
            windows: window_sizes(modes.iter().map(|m| (m.0, m.1)), desktop), games: vec![(0, 0)], exclusives: exclusive_modes(modes.iter().copied()), desktop, own_look: None, mods: None,
        };
        m.games.extend(SHAPES.iter().map(|s| size_for_shape(s.0, s.1)));
        m.fixes_enabled = m.on(&t::FIXES_ENABLED);
        if !m.fixes_enabled {
            for g in GATED {
                m.set(g, b"0"); // what the game does
            }
        }
        m.accept();
        for s in [&t::WINDOW_WIDTH, &t::GAME_WIDTH, &t::EXCLUSIVE_WIDTH] {
            m.size_row(s); // the file's own size gets a row before anybody steps through them
        }
        m
    }

    fn index(&self, s: &Setting) -> usize {
        self.list.iter().position(|l| eq(*l, s)).unwrap_or(0)
    }
    pub fn get(&self, s: &Setting) -> &[u8] {
        &self.now[self.index(s)]
    }
    pub fn was(&self, s: &Setting) -> &[u8] {
        &self.shown[self.index(s)]
    }
    pub fn set(&mut self, s: &Setting, v: &[u8]) {
        let i = self.index(s);
        self.now[i] = v.to_vec();
    }
    fn on(&self, s: &Setting) -> bool {
        atoi(self.get(s)) != 0
    }

    /// How many of PAGES there are: the last one, Mods, only when mods are on, were on, or the page was seen.
    pub fn pages(&self) -> usize {
        let mods = self.on(&t::MODS_ENABLED) || atoi(self.was(&t::MODS_ENABLED)) != 0 || self.mods.is_some();
        PAGES.len() - !mods as usize
    }

    // ---- the rows of a page ----

    pub fn rows(&self, page: usize) -> Vec<Row> {
        let mut v = Vec::new();
        for s in self.list.iter().filter(|s| s.page == PAGES[page].0 && !s.name.is_empty() && !in_style(s)) {
            if eq(*s, &t::FIELD_OF_VIEW) {
                v.extend([Row::Head("Graphics style"), Row::Style]);
                v.extend(look::PARTS.iter().map(|p| Row::Set(p.set)));
                v.push(Row::Set(&t::COMPARE_KEY));
            }
            v.extend(HEADS.iter().filter(|h| eq(h.0, *s)).map(|h| Row::Head(h.1)));
            v.push(Row::Set(s));
        }
        if PAGES[page].0 == Page::Mods {
            v.push(Row::Set(&t::MODS_ENABLED));
            v.extend(self.mods.iter().flat_map(ModList::rows));
        }
        if PAGES[page].0 == Page::Controls {
            v.push(Row::Head("Keys"));
            v.extend((0..ACTIONS.len()).map(Row::Action));
            v.push(Row::ResetKeys);
            v.push(Row::Head("Console commands on keys"));
            v.extend((0..self.console.len()).map(Row::Console));
            v.push(Row::NewConsole);
        }
        v
    }

    pub fn name(&self, r: Row) -> String {
        match r {
            Row::Head(t) => t.into(),
            Row::Set(s) => s.name.into(),
            Row::Style => "Graphics style".into(),
            Row::Action(i) => short(ACTIONS[i].1).into(),
            Row::ResetKeys => "All keys".into(),
            Row::Console(i) => lossy(&self.console[i].command),
            Row::NewConsole => "New command".into(),
            Row::Mod(_) | Row::NoMods | Row::Shared(_) => self.mods.as_ref().map_or(String::new(), |m| m.name(r)),
        }
    }

    /// The value as the page shows it.
    pub fn text(&self, r: Row) -> String {
        match r {
            Row::Head(_) => String::new(),
            Row::Set(s) => self.setting_text(s),
            Row::Style => look::style_of(&self.look()).text().into(),
            Row::Action(i) => {
                let code = ACTIONS[i].0;
                let mut v: Vec<String> = extra_keys(&self.bindings, code).into_iter().map(|k| lossy(&key_name(k))).collect();
                if target(&self.bindings, code) == code {
                    v.insert(0, lossy(&key_name(code)));
                }
                if v.is_empty() { "None".into() } else { v.join(", ") }
            }
            Row::ResetKeys => "Reset".into(),
            Row::Console(i) => lossy(&self.console[i].key),
            Row::NewConsole => "Add".into(),
            Row::Mod(_) | Row::NoMods | Row::Shared(_) => self.mods.as_ref().map_or(String::new(), |m| m.text(r)),
        }
    }

    fn setting_text(&self, s: &'static Setting) -> String {
        let v = self.get(s);
        match s.kind {
            _ if sizes(s).is_some() => self.size_text(s),
            Kind::Switch => if atoi(v) != 0 { "On" } else { "Off" }.into(),
            Kind::Words(r) => r[s.row_of(v).unwrap_or(0)].1.into(),
            Kind::Numbers(r) => s.row_of(v).map_or_else(|| lossy(v), |i| r[i].1.into()),
            Kind::KeyName | Kind::Input if keys::is_none(v) => "None".into(),
            Kind::Card => crate::graphics_cards::shown(&lossy(v)),
            Kind::Real { .. } | Kind::Positive { .. } if v.is_empty() => own(s).to_string(),
            Kind::Real { .. } if percent(s) => format!("{}%", (atof(v) * 100.0 + 0.5) as i32),
            Kind::Real { .. } | Kind::Positive { .. } => two_places(atof(v)).to_string(),
            _ => lossy(v),
        }
    }

    pub fn help(&self, r: Row) -> String {
        match r {
            Row::Head(_) => String::new(),
            Row::Set(s) if matches!(s.kind, Kind::Input) => format!("What the controller's {} does. Standard: {} ({}).", s.name, s.def, s.label),
            Row::Set(s) => s.help.into(),
            Row::Style => "Sets the rows below together. Original: as in the year 2000. Recommended: the standard values. Everything: all improvements.".into(),
            Row::Action(i) => match ACTIONS[i].1.split_once(" (") {
                Some((_, more)) => format!("{}{}.", more[..1].to_uppercase(), more[1..].trim_end_matches(')')),
                None => "Enter adds a key or mouse button. Delete takes the added ones away.".into(),
            },
            Row::ResetKeys => "Takes all added keys away and sets the fast mode and settings keys to F11 and F10.".into(),
            Row::Console(_) => "Enter: another key. Delete: takes the command away.".into(),
            Row::NewConsole => "Type a command, then press its key. For example add_gold 1000. It runs when the key is pressed in play.".into(),
            Row::Mod(_) | Row::NoMods | Row::Shared(_) => self.mods.as_ref().map_or(String::new(), |m| m.help(r, self.on(&t::MODS_ENABLED))),
        }
    }

    pub fn is_default(&self, s: &'static Setting) -> bool {
        members(s).iter().all(|m| self.get(m).eq_ignore_ascii_case(m.def.as_bytes()))
    }

    // ---- the graphics style ----

    fn look(&self) -> Vec<Vec<u8>> {
        look::PARTS.iter().map(|p| self.get(p.set).to_vec()).collect()
    }
    fn style_step(&mut self, by: i32) {
        let now = self.look();
        if look::style_of(&now) == Style::Own {
            self.own_look = Some(now.clone());
        }
        for (p, v) in look::PARTS.iter().zip(look::step(&now, self.own_look.as_deref(), by)) {
            self.set(p.set, &v);
        }
    }

    // ---- the lists of sizes ----

    fn size_value(&self, s: &'static Setting) -> (i32, i32, i32) {
        let n = |s: &Setting| atoi(self.get(s));
        match sizes(s) {
            Some(Sizes::Window) => (n(&t::WINDOW_WIDTH), n(&t::WINDOW_HEIGHT), 0),
            Some(Sizes::Game) => {
                let (w, h) = (n(&t::GAME_WIDTH), n(&t::GAME_HEIGHT));
                if w > 0 && h > 0 { (w, h, 0) } else { (0, 0, 0) }
            }
            _ => {
                let (w, h, hz) = (n(&t::EXCLUSIVE_WIDTH), n(&t::EXCLUSIVE_HEIGHT), n(&t::EXCLUSIVE_REFRESH).max(0));
                if w > 0 && h > 0 { (w, h, hz) } else { (0, 0, hz) }
            }
        }
    }

    /// The size the game has with these settings.
    fn game_size(&self) -> (i32, i32) {
        match self.size_value(&t::GAME_WIDTH) {
            (0, ..) => size_for_shape(self.desktop.0, self.desktop.1),
            (w, h, _) => (w, h),
        }
    }

    /// The row of the value in its list, and how many rows there are.
    fn size_row(&mut self, s: &'static Setting) -> (usize, usize) {
        let v = self.size_value(s);
        match sizes(s) {
            Some(Sizes::Window) => (row_of(&mut self.windows, (v.0, v.1)), self.windows.len()),
            Some(Sizes::Game) => (row_of(&mut self.games, (v.0, v.1)), self.games.len()),
            _ => (row_of(&mut self.exclusives, v), self.exclusives.len()),
        }
    }

    fn size_step(&mut self, s: &'static Setting, by: i32) {
        let (i, n) = self.size_row(s);
        let i = (i as i32 + by).rem_euclid(n as i32) as usize;
        let v = match sizes(s) {
            Some(Sizes::Window) => (self.windows[i].0, self.windows[i].1, 0),
            Some(Sizes::Game) => (self.games[i].0, self.games[i].1, 0),
            _ => self.exclusives[i],
        };
        let auto = sizes(s) == Some(Sizes::Game) && v.0 == 0;
        let texts = if auto { ["Auto".to_string(), "768".into(), String::new()] } else { [v.0.to_string(), v.1.to_string(), v.2.to_string()] };
        for (m, t) in members(s).into_iter().zip(&texts) {
            self.set(m, t.as_bytes());
        }
    }

    fn size_text(&self, s: &'static Setting) -> String {
        let v = self.size_value(s);
        match sizes(s) {
            Some(Sizes::Game) if v.0 == 0 => {
                let a = size_for_shape(self.desktop.0, self.desktop.1);
                format!("Match my screen ({} x {})", a.0, a.1)
            }
            Some(Sizes::Exclusive) if v == (0, 0, 0) => "The desktop's".into(),
            Some(Sizes::Exclusive) => exclusive_text(v),
            _ => format!("{} x {}", v.0, v.1),
        }
    }

    /// Does the row differ from what is saved?
    pub fn row_changed(&self, r: Row) -> bool {
        match r {
            Row::Set(s) => members(s).into_iter().any(|m| self.get(m) != self.was(m)),
            Row::Style => look::PARTS.iter().any(|p| self.get(p.set) != self.was(p.set)),
            Row::Mod(i) => self.mods.as_ref().is_some_and(|m| m.row_changed(i)),
            _ => false,
        }
    }

    // ---- changing values ----

    pub fn change(&mut self, r: Row, by: i32) {
        if let Row::Style = r {
            return self.style_step(by);
        }
        let Row::Set(s) = r else { return };
        if sizes(s).is_some() {
            self.size_step(s, by);
        } else if !matches!(s.kind, Kind::KeyName | Kind::Input) {
            let mut v = step(s, self.get(s), by);
            // past the interface sizes this shape has no room for
            let skip = rows_too_large(s, self.game_size(), self.on(&t::CENTER_HUD));
            while s.row_of(&v).is_some_and(|r| r < skip) {
                v = step(s, &v, by);
            }
            self.set(s, &v);
        }
    }

    /// Enter, or a click on the value.
    pub fn start(&mut self, r: Row) -> Start {
        match r {
            Row::Head(_) => Start::Done,
            Row::Set(s) if matches!(s.kind, Kind::KeyName | Kind::Input) => Start::Key,
            Row::Set(s) if typed(s) => Start::Text,
            Row::Set(_) | Row::Style => {
                self.change(r, 1);
                Start::Done
            }
            Row::Action(_) | Row::Console(_) => Start::Key,
            Row::NewConsole => Start::Text,
            Row::ResetKeys => Start::ResetKeys,
            Row::Mod(_) | Row::NoMods | Row::Shared(_) => Start::Done, // game_page.rs asks the list
        }
    }

    /// Takes a typed text; Err says why not.
    pub fn type_in(&mut self, s: &'static Setting, v: &[u8]) -> Result<(), String> {
        if !is_number(s, v) || !s.valid(v) {
            return Err(refusal(s));
        }
        self.set(s, v);
        Ok(())
    }

    /// Delete: a setting's default; a key's row without its key.
    pub fn clear(&mut self, r: Row) -> String {
        match r {
            Row::Set(s) if matches!(s.kind, Kind::KeyName | Kind::Input) => {
                let v: &[u8] = if s.def.is_empty() { b"" } else { b"none" };
                self.set(s, v);
                format!("{} has no key now.", s.name)
            }
            Row::Set(s) => {
                self.default(s);
                format!("{} is back to the standard value.", s.name)
            }
            Row::Style => {
                look::PARTS.iter().for_each(|p| self.default(p.set));
                "The graphics style is Recommended again.".into()
            }
            Row::Action(i) => {
                let extra = extra_keys(&self.bindings, ACTIONS[i].0);
                if extra.is_empty() {
                    return format!("{} has no added keys.", self.name(r));
                }
                extra.iter().for_each(|&k| keys::unbind(&mut self.bindings, k));
                format!("{}: the added keys are gone.", self.name(r))
            }
            Row::Console(i) => format!("\"{}\" has no key now.", lossy(&self.console.remove(i).command)),
            _ => String::new(),
        }
    }

    fn default(&mut self, s: &'static Setting) {
        for m in members(s) {
            self.set(m, m.def.as_bytes());
        }
    }

    /// The Defaults button: every setting of the page. The key list has its own row.
    pub fn defaults(&mut self, page: usize) {
        for r in self.rows(page) {
            if let Row::Set(s) = r {
                self.default(s);
            }
        }
    }

    pub fn reset_keys(&mut self) {
        bindings_reset(&mut self.bindings);
        self.default(&t::SPEED_KEY);
        self.default(&t::CONFIG_KEY);
    }

    // ---- keys ----

    /// The key `code` for a row. Ok: what the page says; Err: why not.
    pub fn assign(&mut self, r: Row, code: i32) -> Result<String, String> {
        let name = lossy(&key_name(code));
        match r {
            Row::Action(i) => {
                let (game_key, action) = (ACTIONS[i].0, self.name(r));
                let before = target(&self.bindings, code);
                if before == game_key {
                    return Ok(format!("{name} already does \"{action}\"."));
                }
                if code == game_key {
                    keys::unbind(&mut self.bindings, code); // its own key, which did something else
                } else if !bindings_set(&mut self.bindings, code, game_key) {
                    return Err(format!("{name} cannot do \"{action}\"."));
                }
                Ok(match action_of(before) {
                    Some(o) => format!("{name} now does \"{action}\" and no longer \"{}\".", short(o)),
                    None => format!("{name} now does \"{action}\"."),
                })
            }
            Row::Set(s) => {
                // the controller's inputs press the game's keys and its three mouse buttons; hotkeys are keys only
                let v = key_name(code);
                if !s.valid(&v) || (code >= KEY_MOUSE_BASE && !matches!(s.kind, Kind::Input)) {
                    return Err(format!("{name} cannot be used here."));
                }
                self.set(s, &v);
                Ok(self.conflict(r).unwrap_or_else(|| format!("{}: {name}.", s.name)))
            }
            Row::Console(i) => {
                if code >= KEY_MOUSE_BASE {
                    return Err("A console command needs a key of the keyboard.".into());
                }
                let command = self.console[i].command.clone();
                keys::console_rekey(&mut self.console, i, &key_name(code));
                Ok(self.console_conflict(code).unwrap_or_else(|| format!("{name} now runs \"{}\".", lossy(&command))))
            }
            _ => Ok(String::new()),
        }
    }

    /// A new console command on a key.
    pub fn add_console(&mut self, command: &[u8], code: i32) -> Result<String, String> {
        if code >= KEY_MOUSE_BASE {
            return Err("A console command needs a key of the keyboard.".into());
        }
        let name = key_name(code);
        let old = self.console.iter().find(|c| ieq(&c.key, &name)).map(|c| lossy(&c.command));
        if !keys::console_add(&mut self.console, &name, &command[..command.len().min(COMMAND_ROOM - 1)]) {
            return Err(format!("There are {MAX_CONSOLE_KEYS} console keys already."));
        }
        Ok(match old {
            Some(o) => format!("{} now runs this command, no longer \"{o}\".", lossy(&name)),
            None => self.console_conflict(code).unwrap_or_else(|| format!("{} now runs \"{}\".", lossy(&name), lossy(command))),
        })
    }

    /// The hotkeys that work now: a key of a feature that is off is no conflict.
    fn hotkeys(&self) -> impl Iterator<Item = &'static Setting> + '_ {
        self.list.iter().copied().filter(|s| matches!(s.kind, Kind::KeyName) && (!eq(*s, &t::EDITOR_KEY) || self.on(&t::EDITOR_ENABLED)))
    }

    /// Everything a physical key does, apart from the row that asks.
    fn uses(&self, code: i32, but: Row) -> Vec<String> {
        let mut v = Vec::new();
        if code < 0 {
            return v;
        }
        if let Some(a) = action_of(target(&self.bindings, code)).filter(|_| !matches!(but, Row::Action(_))) {
            v.push(format!("\"{}\"", short(a)));
        }
        for s in self.hotkeys().filter(|s| !matches!(but, Row::Set(b) if eq(b, *s))) {
            if key_code(self.get(s)) == code {
                v.push(format!("\"{}\"", s.name));
            }
        }
        for (i, c) in self.console.iter().enumerate() {
            if !matches!(but, Row::Console(b) if b == i) && key_code(&c.key) == code {
                v.push(format!("\"{}\"", lossy(&c.command)));
            }
        }
        v
    }

    fn console_conflict(&self, code: i32) -> Option<String> {
        let i = self.console.iter().position(|c| key_code(&c.key) == code)?;
        self.conflict(Row::Console(i))
    }

    /// One key, two things: what the row's key also does.
    pub fn conflict(&self, r: Row) -> Option<String> {
        let codes: Vec<i32> = match r {
            Row::Set(s) if matches!(s.kind, Kind::KeyName) && self.hotkeys().any(|h| eq(h, s)) => vec![key_code(self.get(s))],
            Row::Console(i) => vec![key_code(&self.console[i].key)],
            Row::Action(i) => {
                let own = ACTIONS[i].0;
                let mut v = extra_keys(&self.bindings, own);
                if target(&self.bindings, own) == own {
                    v.push(own);
                }
                v
            }
            _ => return None,
        };
        codes.into_iter().find_map(|c| {
            let u = self.uses(c, r);
            (!u.is_empty()).then(|| format!("{} also does {}.", lossy(&key_name(c)), u.join(" and ")))
        })
    }

    // ---- saving ----

    /// The changed settings of the ini, whole groups together; ticking a fix that needs [Fixes] Enabled turns that on.
    pub fn ini_changes(&self) -> Vec<Change> {
        let turn_on = !self.fixes_enabled && GATED.iter().any(|g| self.on(g));
        let differs = |i: usize| self.now[i] != self.shown[i];
        let mut v = Vec::new();
        for (i, &s) in self.list.iter().enumerate().filter(|(_, s)| s.is_ini()) {
            let g = group(s);
            let with_group = g != 0 && (0..self.list.len()).any(|o| self.list[o].is_ini() && group(self.list[o]) == g && differs(o));
            let gate = eq(s, &t::FIXES_ENABLED);
            let gated = turn_on && (gate || GATED.iter().any(|o| eq(*o, s)));
            if differs(i) || with_group || gated {
                v.push(Change { set: s, old: self.shown[i].clone(), new: if gate && turn_on { b"1".to_vec() } else { self.now[i].clone() } });
            }
        }
        v
    }

    /// The changed options of summoner.cfg.
    pub fn cfg_changes(&self) -> Vec<Change> {
        let changed = |i: &usize| !self.list[*i].is_ini() && self.now[*i] != self.shown[*i];
        (0..self.list.len()).filter(changed).map(|i| Change { set: self.list[i], old: self.shown[i].clone(), new: self.now[i].clone() }).collect()
    }

    pub fn bindings_changed(&self) -> Option<Vec<u8>> {
        Some(bindings_text(&self.bindings)).filter(|t| *t != self.shown_bindings)
    }
    pub fn console_changed(&self) -> Option<Vec<u8>> {
        Some(console_text(&self.console)).filter(|t| *t != self.shown_console)
    }

    pub fn changed(&self) -> bool {
        self.now != self.shown || self.bindings_changed().is_some() || self.console_changed().is_some() || self.mods.as_ref().is_some_and(ModList::changed)
    }

    /// The page's values are the saved ones from now on.
    pub fn accept(&mut self) {
        if !self.fixes_enabled && GATED.iter().any(|g| self.on(g)) {
            self.fixes_enabled = true;
            self.set(&t::FIXES_ENABLED, b"1");
        }
        self.shown = self.now.clone();
        self.shown_bindings = bindings_text(&self.bindings);
        self.shown_console = console_text(&self.console);
        if let Some(m) = &mut self.mods {
            m.accept();
        }
    }

    /// These settings go back to what they were (the answer was no).
    pub fn put_back(&mut self, c: &[Change]) {
        for c in c {
            let i = self.index(c.set);
            self.now[i] = c.old.clone();
            self.shown[i] = c.old.clone();
        }
    }
}

/// What Save has to do with the changes of the ini.
pub struct Plan {
    /// Written now. True: the running game takes it at once through live.rs.
    pub quiet: Vec<(Change, bool)>,
    /// Used at once, then asked about; written only after Yes.
    pub live: Vec<Change>,
    /// Written with the old values in [Pending]; asked about after the restart.
    pub pending: Vec<Change>,
    /// Something waits for the next start.
    pub restart: bool,
}

/// `can_apply`: live.rs's answer for a setting and its new value. `runs`: the game runs with this value already (it was saved for
/// the next start and is taken back now), so that nothing has to be applied, asked or restarted for it.
pub fn plan(changes: Vec<Change>, can_apply: &dyn Fn(&Setting, &[u8]) -> bool, runs: &dyn Fn(&Change) -> bool) -> Plan {
    let mut p = Plan { quiet: Vec::new(), live: Vec::new(), pending: Vec::new(), restart: false };
    // the window's mode and size go together: when one needs the restart, the others wait for it too
    let window = |s: &Setting| eq(s, &t::MODE) || group(s) == 1;
    let window_waits = changes.iter().any(|c| window(c.set) && !runs(c) && !can_apply(c.set, &c.new));
    for c in changes {
        let there = runs(&c);
        let live = !there && can_apply(c.set, &c.new) && !(window(c.set) && window_waits);
        p.restart |= !live && !there && (c.set.when == When::Restart || risky(c.set));
        match (risky(c.set) && !there, live) {
            (false, l) => p.quiet.push((c, l)),
            (true, true) => p.live.push(c),
            (true, false) => p.pending.push(c),
        }
    }
    p
}

pub fn values(c: &[Change], old: bool) -> Vec<Value> {
    c.iter().map(|c| Value { key: c.set.key(), text: if old { c.old.clone() } else { c.new.clone() }, group: group(c.set) }).collect()
}

#[cfg(test)]
#[path = "game_page_model_tests.rs"]
mod tests;
