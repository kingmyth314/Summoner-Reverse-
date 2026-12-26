//! Round 20 (2026-12-26, notes/r20-editor.md): the script editor's undo and redo, the part without the game: what a Save can write as plain values
//! (`Doc`), the difference one action made (`Delta`), its text, and the list of steps. editor_undo.rs reads a `Doc` from the game and puts a
//! `Delta` back into it.
//!
//! Nothing here holds an address that an undo could leave dangling: navpoints and characters are ids of the history's own (`editor_undo.rs`
//! knows which record or handle has which id at the moment). Texts keep the string pool's address they stood at: the pools never give memory
//! back while a script is loaded, and a script that is read anew ends the history.

use crate::editor_keep::Kept;
use alloc::{format, string::String, vec::Vec};

/// 0: none.
pub type Id = u32;
/// In the ids of the cutscene script's navpoints.
pub const OF_CUTSCENE: Id = 1 << 31;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Nav {
    pub id: Id,
    pub name: Vec<u8>,
    pub heading: f32,
    pub pos: [f32; 3],
    pub layer: i32,
    pub ground: f32,
    pub ty: i32,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Action {
    pub ty: i32,
    pub nav: Id,
    pub arg0c: i32,
    pub arg10: i32,
    pub flag14: u8,
    pub text: Option<(u32, Vec<u8>)>,
}
/// A script's record of one character; one without actions is none.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Script {
    pub trigger_level: i32,
    pub trigger: Vec<u8>,
    pub hidden: bool,
    pub actions: Vec<Action>,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Chara {
    pub name: Vec<u8>,
    pub info: i32,
    pub ty: i32,
    pub level: i16,
    pub xp: i32,
    pub flags: u32,
    pub team: i32,
    pub nav: Id,
    /// editor_values.rs' note: type and level of the script file.
    pub said: Option<(Option<i32>, Option<i16>)>,
    /// editor_keep.rs' notes: of the level script, of the cutscene script.
    pub kept: [Kept; 2],
    pub scripts: [Option<Script>; 2],
}
/// Where a character stands at the moment; no part of a comparison (they walk about).
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub pos: [f32; 3],
    pub orient: [f32; 9],
    pub layer: i32,
    pub inactive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub id: Id,
    pub c: Chara,
    pub place: Place,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Click {
    pub object: usize,
    pub object_name: Vec<u8>,
    pub text: Vec<u8>,
    pub gold: i32,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Door {
    pub object: usize,
    pub object_name: Vec<u8>,
    pub locked: bool,
    pub lock: f32,
    pub key: u32,
    /// The sounds' names (texts of the pool that are never changed) and parameters.
    pub sounds: [(usize, [u8; 4]); 2],
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Ambient {
    pub pos: [f32; 3],
    pub sound: Vec<u8>,
    pub numbers: [f32; 3],
    pub delay_ms: i32,
}
/// What has to go from `now` and what has to come from `to` (their numbers). Two equal ones are two: shipped tables list some sounds twice (IonaExt02.tbl).
pub fn exchange<T: PartialEq>(now: &[T], to: &[T]) -> (Vec<usize>, Vec<usize>) {
    let mut left: Vec<usize> = (0..now.len()).collect();
    let mut come = Vec::new();
    for (i, t) in to.iter().enumerate() {
        match left.iter().position(|&j| now[j] == *t) {
            Some(k) => { left.remove(k); }
            None => come.push(i),
        }
    }
    (left, come)
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Item {
    pub name: Vec<u8>,
    pub script: Vec<u8>,
    pub ty: usize,
    pub type_name: Vec<u8>,
    pub count: i32,
    pub nav: Id,
    pub flag_level: i32,
    pub flag: Vec<u8>,
    /// In the saved game's list, and its object lies in the world.
    pub has: bool,
    pub lies: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Doc {
    /// The level script's navpoints, the cutscene script's.
    pub navs: [Vec<Nav>; 2],
    pub chars: Vec<Entry>,
    pub clicks: Vec<Click>,
    pub doors: Vec<Door>,
    pub ambients: Vec<Ambient>,
    pub items: Vec<Item>,
    /// editor_keep.rs: foreign, silent, gone.
    pub lists: [Vec<Vec<u8>>; 3],
    pub ambients_dirty: bool,
    pub items_dirty: bool,
}

/// One record of a list: added at an index (`before` None), taken away (`after` None), changed.
#[derive(Clone, PartialEq, Debug)]
pub struct Change<T> {
    pub at: usize,
    pub before: Option<T>,
    pub after: Option<T>,
}
#[derive(Clone, Debug)]
pub struct CharChange {
    pub id: Id,
    /// The character before it in the game's list: where a deleted one comes back.
    pub prev: Id,
    pub before: Option<Chara>,
    pub after: Option<Chara>,
    pub place: Place,
}
#[derive(Clone, Debug, Default)]
pub struct Delta {
    pub navs: [Vec<Change<Nav>>; 2],
    pub chars: Vec<CharChange>,
    pub clicks: Vec<Change<Click>>,
    pub doors: Vec<Change<Door>>,
    pub ambients: Option<(Vec<Ambient>, Vec<Ambient>)>,
    pub items: Vec<Change<Item>>,
    pub lists: Option<([Vec<Vec<u8>>; 3], [Vec<Vec<u8>>; 3])>,
    /// The "table changed" flags rose.
    pub rose: [bool; 2],
}

/// The ids of a navpoint table after an action: the actions add at the end, take one away, or change records where they stand. None: something
/// else happened (nothing in the editor does).
pub fn align(old: &[Nav], new: &[Nav], fresh: &mut dyn FnMut() -> Id) -> Option<Vec<Id>> {
    let same = |a: &Nav, b: &Nav| Nav { id: 0, ..a.clone() } == Nav { id: 0, ..b.clone() };
    let mut ids: Vec<Id> = old.iter().map(|n| n.id).collect();
    if new.len() == old.len() {
        return Some(ids);
    }
    if new.len() == old.len() + 1 {
        ids.push(fresh());
        return Some(ids);
    }
    if new.len() + 1 == old.len() {
        let i = (0..new.len()).find(|&i| !same(&old[i], &new[i])).unwrap_or(new.len());
        if (i..new.len()).all(|k| same(&old[k + 1], &new[k])) {
            ids.remove(i);
            return Some(ids);
        }
    }
    None
}

/// The difference of two lists: records with a key (their own identity) or, without one, with a place.
fn changes<T: Clone + PartialEq>(a: &[T], b: &[T], same: &dyn Fn(&T, &T) -> bool) -> Vec<Change<T>> {
    let mut v = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        match (a.get(i), b.get(j)) {
            (Some(x), Some(y)) if same(x, y) => {
                if x != y {
                    v.push(Change { at: j, before: Some(x.clone()), after: Some(y.clone()) });
                }
                i += 1;
                j += 1;
            }
            (Some(x), y) if y.is_none() || !b[j..].iter().any(|y| same(x, y)) => {
                v.push(Change { at: j, before: Some(x.clone()), after: None });
                i += 1;
            }
            (_, Some(y)) => {
                v.push(Change { at: j, before: None, after: Some(y.clone()) });
                j += 1;
            }
            _ => break,
        }
    }
    v
}

pub fn diff(a: &Doc, b: &Doc) -> Delta {
    let mut d = Delta::default();
    for k in 0..2 {
        d.navs[k] = changes(&a.navs[k], &b.navs[k], &|x, y| x.id == y.id);
    }
    let prev = |v: &[Entry], id: Id| v.iter().position(|e| e.id == id).filter(|&i| i > 0).map_or(0, |i| v[i - 1].id);
    for e in &a.chars {
        match b.chars.iter().find(|x| x.id == e.id) {
            Some(x) if x.c == e.c => {}
            x => d.chars.push(CharChange { id: e.id, prev: prev(&a.chars, e.id), before: Some(e.c.clone()), after: x.map(|x| x.c.clone()), place: e.place }),
        }
    }
    for e in b.chars.iter().filter(|e| !a.chars.iter().any(|x| x.id == e.id)) {
        d.chars.push(CharChange { id: e.id, prev: prev(&b.chars, e.id), before: None, after: Some(e.c.clone()), place: e.place });
    }
    // a click object's record keeps its slot: an emptied one is a record without an object
    for i in 0..a.clicks.len().max(b.clicks.len()) {
        let (x, y) = (a.clicks.get(i), b.clicks.get(i));
        if x != y {
            d.clicks.push(Change { at: i, before: x.cloned(), after: y.cloned() });
        }
    }
    d.doors = changes(&a.doors, &b.doors, &|x, y| x.object == y.object);
    d.items = changes(&a.items, &b.items, &|x, y| x.name == y.name && x.script == y.script);
    if a.ambients != b.ambients {
        d.ambients = Some((a.ambients.clone(), b.ambients.clone()));
    }
    if a.lists != b.lists {
        d.lists = Some((a.lists.clone(), b.lists.clone()));
    }
    d.rose = [!a.ambients_dirty && b.ambients_dirty, !a.items_dirty && b.items_dirty];
    d
}

fn turn<T: Clone>(v: &[Change<T>]) -> Vec<Change<T>> {
    // the places count in the list as it was when the change was made: backwards
    v.iter().rev().map(|c| Change { at: c.at, before: c.after.clone(), after: c.before.clone() }).collect()
}
impl Delta {
    pub fn is_empty(&self) -> bool {
        self.navs.iter().all(|n| n.is_empty()) && self.chars.is_empty() && self.clicks.is_empty() && self.doors.is_empty()
            && self.ambients.is_none() && self.items.is_empty() && self.lists.is_none()
    }
    /// What takes the change back.
    pub fn reversed(&self) -> Delta {
        Delta {
            navs: [turn(&self.navs[0]), turn(&self.navs[1])],
            chars: self.chars.iter().rev().map(|c| CharChange { before: c.after.clone(), after: c.before.clone(), ..c.clone() }).collect(),
            clicks: turn(&self.clicks),
            doors: turn(&self.doors),
            ambients: self.ambients.as_ref().map(|(a, b)| (b.clone(), a.clone())),
            items: turn(&self.items),
            lists: self.lists.as_ref().map(|(a, b)| (b.clone(), a.clone())),
            rose: [false; 2],
        }
    }
    /// The parts a Save writes that this change touches: level script, ambient sounds, level items, cutscene script.
    pub fn touches(&self) -> [bool; PARTS] {
        let mut t = [false; PARTS];
        t[LEVEL] = !self.navs[0].is_empty() || !self.clicks.is_empty() || !self.doors.is_empty();
        t[CUTSCENE] = !self.navs[1].is_empty();
        for c in &self.chars {
            let both = [&c.before, &c.after];
            // an actor of the cutscene script: nothing of it stands in the level script
            if both.iter().any(|c| c.as_ref().is_some_and(|c| c.nav & OF_CUTSCENE != 0)) {
                t[CUTSCENE] = true;
                continue;
            }
            let part = |k: usize| [&c.before, &c.after].map(|c| c.as_ref().map(|c| (c.scripts[k].clone(), c.kept[k].clone())));
            let cut = part(1);
            t[CUTSCENE] |= cut[0] != cut[1] && (cut[0].is_some() && cut[1].is_some() || both.iter().any(|c| c.as_ref().is_some_and(|c| c.scripts[1].is_some())));
            let rest = |c: &Option<Chara>| c.as_ref().map(|c| { let mut c = c.clone(); c.scripts[1] = None; c.kept[1] = Kept::default(); c });
            t[LEVEL] |= rest(&c.before) != rest(&c.after);
        }
        let sounds = |v: &[Ambient]| v.iter().map(|a| Ambient { pos: [0.0; 3], ..a.clone() }).collect::<Vec<_>>();
        t[AMBIENTS] = self.rose[0] || self.lists.is_some() || self.ambients.as_ref().is_some_and(|(a, b)| sounds(a) != sounds(b));
        t[ITEMS] = self.rose[1] || !self.items.is_empty();
        t
    }
    /// About the bytes the step holds.
    pub fn size(&self) -> usize {
        let script = |s: &Script| 64 + s.trigger.len() + s.actions.iter().map(|a| 48 + a.text.as_ref().map_or(0, |t| t.1.len())).sum::<usize>();
        let chara = |c: &Option<Chara>| c.as_ref().map_or(0, |c| 400 + c.scripts.iter().flatten().map(script).sum::<usize>());
        let list = |l: &[Vec<Vec<u8>>; 3]| l.iter().flatten().map(|n| 24 + n.len()).sum::<usize>();
        300 + self.navs.iter().map(|n| n.len() * 160).sum::<usize>() + self.chars.iter().map(|c| 80 + chara(&c.before) + chara(&c.after)).sum::<usize>()
            + self.clicks.iter().map(|c| 100 + c.before.iter().chain(&c.after).map(|c| 100 + c.text.len()).sum::<usize>()).sum::<usize>()
            + self.doors.len() * 300 + self.items.len() * 500
            + self.ambients.as_ref().map_or(0, |(a, b)| (a.len() + b.len()) * 90) + self.lists.as_ref().map_or(0, |(a, b)| list(a) + list(b))
    }
    /// The single thing a rename or a drag changes, for steps that belong together.
    fn subject(&self) -> Option<Subject> {
        if !self.clicks.is_empty() || !self.doors.is_empty() || !self.items.is_empty() {
            return None;
        }
        match (&self.navs[0][..], &self.navs[1][..], &self.chars[..]) {
            ([n], [], []) | ([], [n], []) => {
                let (a, b) = (n.before.as_ref()?, n.after.as_ref()?);
                Some(Subject { what: if a.name != b.name { 1 } else { 2 }, id: a.id })
            }
            ([], [], [c]) => {
                let (a, b) = (c.before.as_ref()?, c.after.as_ref()?);
                (Chara { name: b.name.clone(), ..a.clone() } == *b).then_some(Subject { what: 3, id: c.id })
            }
            _ => None,
        }
    }
    /// This change and then `b`, of the same subject, as one.
    fn then(&mut self, b: Delta) {
        for (a, b) in self.navs.iter_mut().zip(b.navs) {
            for (a, b) in a.iter_mut().zip(b) {
                a.after = b.after;
            }
            a.retain(|c| c.before != c.after);
        }
        for (a, b) in self.chars.iter_mut().zip(b.chars) {
            a.after = b.after;
        }
        self.chars.retain(|c| c.before != c.after);
        fn join<T: PartialEq>(a: Option<(T, T)>, b: Option<(T, T)>) -> Option<(T, T)> {
            match (a, b) {
                (Some(a), Some(b)) => Some((a.0, b.1)),
                (a, b) => a.or(b),
            }.filter(|(a, b)| a != b)
        }
        self.ambients = join(self.ambients.take(), b.ambients);
        self.lists = join(self.lists.take(), b.lists);
        self.rose = [self.rose[0] || b.rose[0], self.rose[1] || b.rose[1]];
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
struct Subject {
    what: u8,
    id: Id,
}

// ---- The text of a step ----

fn quoted(name: &[u8]) -> String {
    if name.is_empty() { "without a name".into() } else { format!("\"{}\"", String::from_utf8_lossy(name)) }
}
/// What the action did, short enough for the bar. `action` names an action type.
pub fn describe(d: &Delta, action: &dyn Fn(i32) -> String) -> String {
    let nav = |c: &Change<Nav>| match (&c.before, &c.after) {
        (None, Some(n)) => format!("add navpoint {}", quoted(&n.name)),
        (Some(n), None) => format!("delete navpoint {}", quoted(&n.name)),
        (Some(a), Some(b)) if a.name != b.name => format!("rename {} to {}", quoted(&a.name), quoted(&b.name)),
        (Some(a), Some(b)) if a.pos != b.pos || a.ground != b.ground || a.layer != b.layer => format!("move navpoint {}", quoted(&b.name)),
        (_, Some(b)) => format!("turn navpoint {}", quoted(&b.name)),
        _ => String::new(),
    };
    if let Some(c) = d.chars.iter().find(|c| c.before.is_none() || c.after.is_none()).or(d.chars.first()) {
        return match (&c.before, &c.after) {
            (None, Some(c)) => format!("add creature {}", quoted(&c.name)),
            (Some(c), None) => format!("delete creature {}", quoted(&c.name)),
            (Some(a), Some(b)) => {
                if let Some(k) = (0..2).find(|&k| a.scripts[k] != b.scripts[k]) {
                    let list = |s: &Option<Script>| s.as_ref().map(|s| s.actions.clone()).unwrap_or_default();
                    let (x, y) = (list(&a.scripts[k]), list(&b.scripts[k]));
                    let first = (0..x.len().min(y.len())).find(|&i| x[i] != y[i]).unwrap_or(x.len().min(y.len()));
                    let (verb, ty) = match x.len().cmp(&y.len()) {
                        core::cmp::Ordering::Less => ("add", y.get(first).map(|a| a.ty)),
                        core::cmp::Ordering::Greater => ("delete", x.get(first).map(|a| a.ty)),
                        _ if (0..x.len()).filter(|&i| x[i] != y[i]).count() > 1 => ("move", y.get(first).map(|a| a.ty)),
                        _ => ("change", y.get(first).map(|a| a.ty)),
                    };
                    return format!("{verb} action \"{}\" of {}", ty.map(action).unwrap_or_default(), quoted(&b.name));
                }
                if a.name != b.name {
                    format!("rename {} to {}", quoted(&a.name), quoted(&b.name))
                } else {
                    format!("change creature {}", quoted(&b.name))
                }
            }
            _ => String::new(),
        };
    }
    let navs: Vec<_> = d.navs.iter().flatten().collect();
    if navs.len() > 1 {
        return format!("remove {} unused navpoints", navs.len());
    }
    if let Some(c) = d.items.first() {
        let count = |i: &Item| if i.count > 1 { format!("{} x {}", i.count, quoted(&i.type_name)) } else { quoted(&i.type_name) };
        return match (&c.before, &c.after) {
            (None, Some(i)) => format!("add item {}", count(i)),
            (Some(i), None) => format!("remove item {}", count(i)),
            (_, Some(i)) => format!("change item to {}", count(i)),
            _ => String::new(),
        };
    }
    if let Some(c) = navs.first() {
        return nav(c);
    }
    if let Some(c) = d.doors.first() {
        return format!("change door {}", quoted(c.after.as_ref().or(c.before.as_ref()).map_or(b"", |d| &d.object_name)));
    }
    if let Some(c) = d.clicks.first() {
        let has = |c: &Option<Click>| c.as_ref().filter(|c| c.object != 0).map(|c| c.object_name.clone());
        return match (has(&c.before), has(&c.after)) {
            (None, Some(n)) => format!("make {} clickable", quoted(&n)),
            (Some(n), None) => format!("make {} not clickable", quoted(&n)),
            (_, n) => format!("change object {}", quoted(&n.unwrap_or_default())),
        };
    }
    if d.ambients.is_some() || d.lists.is_some() { "change ambient sound".into() } else { "change".into() }
}

// ---- The steps ----

pub const PARTS: usize = 4;
pub const LEVEL: usize = 0;
pub const AMBIENTS: usize = 1;
pub const ITEMS: usize = 2;
pub const CUTSCENE: usize = 3;
pub const MAX_STEPS: usize = 200;
pub const MAX_BYTES: usize = 4 << 20;

#[derive(Clone, Debug)]
pub struct Step {
    pub delta: Delta,
    pub label: String,
    touches: [bool; PARTS],
    /// Which state of each part came before and after (`History::now`).
    before: [u64; PARTS],
    after: [u64; PARTS],
}
pub struct History {
    steps: Vec<Step>,
    /// Steps before this one are done, the others undone.
    at: usize,
    /// The number of the state each part is in, and the one the files hold. 0: as loaded.
    pub now: [u64; PARTS],
    saved: [u64; PARTS],
    last: u64,
    /// The next step does not join the one before it.
    sealed: bool,
    max: (usize, usize),
}
impl Default for History {
    fn default() -> Self {
        History::new()
    }
}
impl History {
    pub const fn new() -> History {
        History { steps: Vec::new(), at: 0, now: [0; PARTS], saved: [0; PARTS], last: 0, sealed: true, max: (MAX_STEPS, MAX_BYTES) }
    }
    /// The script was read anew: nothing to undo, nothing unsaved.
    pub fn clear(&mut self) {
        *self = History { last: self.last, max: self.max, ..History::new() };
    }
    /// The cutscene script was loaded or taken away: the steps up to the last one that touched it go.
    pub fn cutscene_gone(&mut self) {
        // (closing the editor comes here too: the steps of the level stay, undone ones as well)
        let touch = |s: &Step| s.touches[CUTSCENE];
        let first = self.steps[..self.at].iter().rposition(touch).map_or(0, |i| i + 1);
        let last = self.steps[self.at..].iter().position(touch).map_or(self.steps.len(), |i| self.at + i);
        self.steps.truncate(last);
        self.steps.drain(..first);
        self.at -= first;
        self.now[CUTSCENE] = 0;
        self.saved[CUTSCENE] = 0;
        self.sealed = true;
    }
    /// One action. `dragging`: the mouse button is still down, so that all its moves are one step.
    pub fn push(&mut self, delta: Delta, dragging: bool, action: &dyn Fn(i32) -> String) {
        if delta.is_empty() {
            return;
        }
        let touches = delta.touches();
        let before = self.now;
        for k in (0..PARTS).filter(|&k| touches[k]) {
            self.last += 1;
            self.now[k] = self.last;
        }
        self.steps.truncate(self.at);
        let subject = delta.subject();
        let joins = !self.sealed && subject.is_some_and(|s| (s.what != 2 || dragging) && self.steps.last().is_some_and(|l| l.delta.subject() == Some(s)));
        if joins {
            let s = self.steps.last_mut().unwrap();
            s.delta.then(delta);
            s.after = self.now;
            (0..PARTS).for_each(|k| s.touches[k] |= touches[k]);
            s.label = describe(&s.delta, action);
            if s.delta.is_empty() {
                self.now = s.before;
                self.steps.pop();
                self.sealed = true;
            }
        } else {
            let label = describe(&delta, action);
            self.steps.push(Step { delta, label, touches, before, after: self.now });
            self.sealed = false;
        }
        let mut bytes = self.bytes();
        while self.steps.len() > 1 && (self.steps.len() > self.max.0 || bytes > self.max.1) {
            bytes -= self.steps.remove(0).delta.size();
        }
        self.at = self.steps.len();
    }
    /// The next action starts a step of its own (the mouse button came up, another window ...).
    pub fn seal(&mut self) {
        self.sealed = true;
    }
    pub fn undo_step(&self) -> Option<&Step> {
        self.at.checked_sub(1).map(|i| &self.steps[i])
    }
    pub fn redo_step(&self) -> Option<&Step> {
        self.steps.get(self.at)
    }
    /// The change to make for an undo (`redo` false) or a redo; `moved` then says that it was made.
    pub fn next(&self, redo: bool) -> Option<Delta> {
        if redo { self.redo_step().map(|s| s.delta.clone()) } else { self.undo_step().map(|s| s.delta.reversed()) }
    }
    pub fn moved(&mut self, redo: bool) {
        let i = if redo { self.at } else { self.at - 1 };
        let s = &self.steps[i];
        for k in (0..PARTS).filter(|&k| s.touches[k]) {
            self.now[k] = if redo { s.after[k] } else { s.before[k] };
        }
        self.at = if redo { i + 1 } else { i };
        self.sealed = true;
    }
    /// A Save wrote these parts.
    pub fn saved(&mut self, parts: &[usize]) {
        for &k in parts {
            self.saved[k] = self.now[k];
        }
        self.sealed = true;
    }
    pub fn unsaved(&self, part: usize) -> bool {
        self.now[part] != self.saved[part]
    }
    pub fn any_unsaved(&self) -> bool {
        (0..PARTS).any(|k| self.unsaved(k))
    }
    /// The texts of the steps that are done.
    pub fn labels(&self) -> Vec<String> {
        self.steps[..self.at].iter().map(|s| s.label.clone()).collect()
    }
    pub fn bytes(&self) -> usize {
        self.steps.iter().map(|s| s.delta.size()).sum()
    }
    pub fn len(&self) -> (usize, usize) {
        (self.at, self.steps.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_equal_ones_are_two() {
        // one of two equal sounds was changed (b to x): undo brings it back although the other is still there
        assert_eq!(exchange(&["a", "b", "x"], &["a", "b", "b"]), (vec![2], vec![2]));
        assert_eq!(exchange(&["b", "b"], &["b"]), (vec![1], vec![]));
        assert_eq!(exchange(&["a", "b"], &["b", "a"]), (vec![], vec![]));
    }

    fn nav(id: Id, name: &str) -> Nav {
        Nav { id, name: name.into(), ..Default::default() }
    }
    fn chara(name: &str) -> Chara {
        Chara { name: name.into(), ..Default::default() }
    }
    fn act(ty: i32) -> Action {
        Action { ty, ..Default::default() }
    }
    fn names(ty: i32) -> String {
        format!("a{ty}")
    }
    /// A `Doc` with a change made in it, as editor_undo.rs makes it in the game.
    fn apply(d: &mut Doc, c: &Delta) {
        fn list<T: Clone>(v: &mut Vec<T>, c: &[Change<T>]) {
            for c in c {
                match (&c.before, &c.after) {
                    (None, Some(x)) => v.insert(c.at, x.clone()),
                    (Some(_), None) => { v.remove(c.at); }
                    (_, Some(x)) => v[c.at] = x.clone(),
                    _ => {}
                }
            }
        }
        list(&mut d.navs[0], &c.navs[0]);
        list(&mut d.navs[1], &c.navs[1]);
        list(&mut d.items, &c.items);
        for c in &c.chars {
            match &c.after {
                None => d.chars.retain(|e| e.id != c.id),
                Some(x) => match d.chars.iter_mut().find(|e| e.id == c.id) {
                    Some(e) => e.c = x.clone(),
                    None => {
                        let i = d.chars.iter().position(|e| e.id == c.prev).map_or(0, |i| i + 1);
                        d.chars.insert(i, Entry { id: c.id, c: x.clone(), place: c.place });
                    }
                },
            }
        }
    }
    fn view(d: &Doc) -> (Vec<Nav>, Vec<(Id, Chara)>, Vec<Item>) {
        (d.navs[0].clone(), d.chars.iter().map(|e| (e.id, e.c.clone())).collect(), d.items.clone())
    }

    #[test]
    fn a_table_keeps_its_ids() {
        let old = vec![nav(1, "a"), nav(2, "b"), nav(3, "c")];
        let mut n = 9;
        let mut fresh = || { n += 1; n };
        let z = |v: &[&str]| v.iter().map(|n| nav(0, n)).collect::<Vec<_>>();
        assert_eq!(align(&old, &z(&["a", "c"]), &mut fresh), Some(vec![1, 3]));
        assert_eq!(align(&old, &z(&["a", "b"]), &mut fresh), Some(vec![1, 2]));
        assert_eq!(align(&old, &z(&["a", "x", "c"]), &mut fresh), Some(vec![1, 2, 3]));
        assert_eq!(align(&old, &z(&["a", "b", "c", "d"]), &mut fresh), Some(vec![1, 2, 3, 10]));
        assert_eq!(align(&old, &z(&["b"]), &mut fresh), None);
        assert_eq!(align(&old, &z(&["x", "y"]), &mut fresh), None);
    }

    #[test]
    fn random_actions_undone_and_redone() {
        let mut seed = 12345u32;
        let mut r = move |n: usize| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 8) as usize % n.max(1) };
        for _ in 0..200 {
            let mut d = Doc::default();
            let mut id = 0;
            let mut h = History::new();
            let mut states = vec![view(&d)];
            for _ in 0..60 {
                if r(3) == 0 && h.len().0 > 0 || r(9) == 0 {
                    let redo = r(3) == 0;
                    if let Some(c) = h.next(redo) {
                        apply(&mut d, &c);
                        h.moved(redo);
                        assert_eq!(view(&d), states[h.len().0]);
                    }
                    continue;
                }
                let old = d.clone();
                id += 1;
                match r(7) {
                    0 => d.navs[0].push(nav(id, "n")),
                    1 if !d.navs[0].is_empty() => { let i = r(d.navs[0].len()); d.navs[0].remove(i); }
                    2 => d.chars.push(Entry { id, c: chara("c"), ..Default::default() }),
                    3 if !d.chars.is_empty() => { let i = r(d.chars.len()); d.chars.remove(i); }
                    4 if !d.chars.is_empty() => { let i = r(d.chars.len()); d.chars[i].c.scripts[0] = Some(Script { actions: vec![act(r(5) as i32); 1 + r(3)], ..Default::default() }); }
                    5 => d.items.push(Item { name: format!("i{id}").into(), ..Default::default() }),
                    _ if !d.items.is_empty() => { let i = r(d.items.len()); d.items.remove(i); }
                    _ => {}
                }
                let c = diff(&old, &d);
                if !c.is_empty() {
                    let at = h.len().0;
                    h.push(c, false, &names);
                    states.truncate(at + 1);
                    states.push(view(&d));
                    h.seal();
                }
            }
        }
    }

    #[test]
    fn typing_and_dragging_are_one_step() {
        let doc = |name: &str, x: f32| Doc { navs: [vec![Nav { pos: [x, 0.0, 0.0], ..nav(1, name) }], vec![]], ..Default::default() };
        let mut h = History::new();
        h.push(diff(&doc("a", 0.0), &doc("ab", 0.0)), false, &names);
        h.push(diff(&doc("ab", 0.0), &doc("abc", 0.0)), false, &names);
        assert_eq!((h.len(), &h.undo_step().unwrap().label[..]), ((1, 1), "rename \"a\" to \"abc\""));
        h.push(diff(&doc("abc", 0.0), &doc("abc", 1.0)), true, &names);
        h.push(diff(&doc("abc", 1.0), &doc("abc", 2.0)), true, &names);
        assert_eq!((h.len(), &h.undo_step().unwrap().label[..]), ((2, 2), "move navpoint \"abc\""));
        h.seal();
        h.push(diff(&doc("abc", 2.0), &doc("abc", 3.0)), true, &names);
        assert_eq!(h.len(), (3, 3));
        // back to where it was: no step
        h.push(diff(&doc("abc", 3.0), &doc("abc", 2.0)), true, &names);
        assert_eq!(h.len(), (2, 2));
    }

    #[test]
    fn a_save_does_not_empty_the_history() {
        let doc = |n: usize| Doc { navs: [(0..n as u32).map(|i| nav(i + 1, "n")).collect(), vec![]], ..Default::default() };
        let mut h = History::new();
        assert!(!h.any_unsaved());
        h.push(diff(&doc(0), &doc(1)), false, &names);
        h.push(diff(&doc(1), &doc(2)), false, &names);
        assert!(h.unsaved(LEVEL) && !h.unsaved(CUTSCENE) && !h.unsaved(ITEMS));
        h.saved(&[LEVEL, AMBIENTS, ITEMS]);
        assert!(!h.any_unsaved() && h.undo_step().is_some());
        h.moved(false);
        assert!(h.unsaved(LEVEL));
        h.moved(true);
        assert!(!h.any_unsaved());
        h.moved(false);
        h.push(diff(&doc(1), &doc(2)), false, &names); // the same edit again: not known to be the saved state
        assert!(h.unsaved(LEVEL) && h.redo_step().is_none());
        h.clear();
        assert!(!h.any_unsaved() && h.undo_step().is_none());
    }

    #[test]
    fn the_history_has_limits() {
        let doc = |n: usize| Doc { navs: [(0..n as u32).map(|i| nav(i + 1, "n")).collect(), vec![]], ..Default::default() };
        let mut h = History::new();
        for i in 0..MAX_STEPS + 50 {
            h.push(diff(&doc(i), &doc(i + 1)), false, &names);
        }
        assert_eq!(h.len(), (MAX_STEPS, MAX_STEPS));
        let mut h = History { max: (200, 2000), ..History::new() };
        for i in 0..20 {
            h.push(diff(&doc(i), &doc(i + 1)), false, &names);
        }
        assert!(h.bytes() <= 2000 && h.len().0 > 1);
        for _ in 0..h.len().0 {
            h.moved(false);
        }
        assert!(h.any_unsaved() && h.undo_step().is_none(), "the oldest steps are gone: not the loaded state");
    }

    #[test]
    fn a_cutscene_script_takes_its_steps_with_it() {
        let doc = |l: usize, c: usize| Doc { navs: [l, c].map(|n| (0..n as u32).map(|i| nav(i + 1, "n")).collect()), ..Default::default() };
        let mut h = History::new();
        h.push(diff(&doc(0, 0), &doc(1, 0)), false, &names);
        h.push(diff(&doc(1, 0), &doc(1, 1)), false, &names);
        h.push(diff(&doc(1, 1), &doc(2, 1)), false, &names);
        assert!(h.unsaved(CUTSCENE));
        h.cutscene_gone();
        assert!(h.len() == (1, 1) && !h.unsaved(CUTSCENE) && h.unsaved(LEVEL));
        h.moved(false);
        h.cutscene_gone();
        assert_eq!(h.len(), (0, 1), "an undone step of the level stays");
        h.moved(true);
        h.push(diff(&doc(1, 0), &doc(1, 1)), false, &names);
        h.moved(false);
        h.cutscene_gone();
        assert_eq!(h.len(), (1, 1), "an undone step of the cutscene goes");
    }

    #[test]
    fn texts_of_the_steps() {
        let of = |a: &Doc, b: &Doc| describe(&diff(a, b), &names);
        let with = |c: Chara| Doc { chars: vec![Entry { id: 1, c, ..Default::default() }], ..Default::default() };
        let script = |t: &[i32]| Chara { scripts: [Some(Script { actions: t.iter().map(|&t| act(t)).collect(), ..Default::default() }), None], ..chara("Rat") };
        assert_eq!(of(&Doc::default(), &with(chara("Rat"))), "add creature \"Rat\"");
        assert_eq!(of(&with(chara("Rat")), &Doc::default()), "delete creature \"Rat\"");
        assert_eq!(of(&with(chara("Rat")), &with(chara("Rats"))), "rename \"Rat\" to \"Rats\"");
        assert_eq!(of(&with(chara("Rat")), &with(script(&[4]))), "add action \"a4\" of \"Rat\"");
        assert_eq!(of(&with(script(&[1, 2, 3])), &with(script(&[1, 3]))), "delete action \"a2\" of \"Rat\"");
        assert_eq!(of(&with(script(&[1, 2, 3])), &with(script(&[2, 1, 3]))), "move action \"a2\" of \"Rat\"");
        assert_eq!(of(&with(script(&[1, 2, 3])), &with(script(&[1, 2, 5]))), "change action \"a5\" of \"Rat\"");
    }
}
