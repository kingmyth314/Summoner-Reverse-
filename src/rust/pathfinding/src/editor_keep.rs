//! Round 17 (2026-12-25), the script editor's save bugs G220, G221 and G227 (src/rust/notes/r17-edbug1.md): what the parsers read from a
//! script or a level table and the game keeps nowhere, so that Save can write it back. A side table: no structure of the game changes.
//!
//! Characters are found by their handle, which is not used twice (`index + n * MAX_OBJECTS`); the level script's record and the cutscene
//! script's of one character are two entries. An entry goes when its character is gone (looked at whenever another is added) or when the
//! same character is read again; so deleting, reloading and leaving a level need no call. Main thread only, like the parsers and the editor.
#![allow(static_mut_refs)]
#[cfg(not(test))]
use alloc::{format, vec::Vec};

/// What a script file says of one character and only the file knows.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Kept {
    /// `+Prop:`'s item (G227).
    pub prop: Option<Vec<u8>>,
    /// `+Hidden` and `+Trigger:`'s level and flag: the game keeps them only with an action.
    pub hidden: bool,
    pub trigger: Option<(Vec<u8>, Vec<u8>)>,
    /// `$Start position:` of a `+No create` record.
    pub start: Vec<u8>,
}
#[derive(Default)]
pub struct Keep {
    objects: Vec<(i32, bool, Kept)>,
    /// Whole `+No create` records of the loaded cutscene script whose character was not there: the loader steps over them.
    skipped: Vec<Vec<u8>>,
    /// `$Ambient:` names of the level table that the open script did not define when the table was read, and the ones without a sound.
    foreign: Vec<Vec<u8>>,
    silent: Vec<Vec<u8>>,
    /// Names the open script gave up (an ambient navpoint deleted or renamed).
    gone: Vec<Vec<u8>>,
}
impl Keep {
    const fn new() -> Keep {
        Keep { objects: Vec::new(), skipped: Vec::new(), foreign: Vec::new(), silent: Vec::new(), gone: Vec::new() }
    }
    pub fn object(&mut self, handle: i32, level: bool, k: Kept, alive: &dyn Fn(i32) -> bool) {
        self.objects.retain(|&(h, l, _)| (h, l) != (handle, level) && alive(h));
        if k != Kept::default() {
            self.objects.push((handle, level, k));
        }
    }
    /// The level script is read from the start.
    pub fn level_start(&mut self) {
        self.objects.retain(|o| !o.1);
    }
    pub fn find(&self, handle: i32, level: bool) -> Kept {
        self.objects.iter().find(|o| (o.0, o.1) == (handle, level)).map(|o| o.2.clone()).unwrap_or_default()
    }
    pub fn cutscene_start(&mut self) {
        self.skipped.clear();
        self.objects.retain(|o| o.1);
    }
    pub fn skipped(&mut self, record: &[u8]) {
        self.skipped.push(record.trim_ascii().to_vec());
    }
    /// The record of a character who has come back since.
    pub fn skipped_record(&self, name: &[u8]) -> Option<&Vec<u8>> {
        self.skipped.iter().find(|r| record_name(r).is_some_and(|n| n.eq_ignore_ascii_case(name)))
    }
    pub fn skipped_records(&self) -> &[Vec<u8>] {
        &self.skipped
    }
    pub fn ambients_start(&mut self) {
        self.foreign.clear();
        self.silent.clear();
        self.gone.clear();
    }
    pub fn ambient(&mut self, name: &[u8], defined: bool, playing: bool) {
        if !defined {
            self.foreign.push(name.to_vec());
        } else if !playing {
            self.silent.push(name.to_vec());
        }
    }
    /// The name belongs to a line that another script (or a marker of the level file) uses.
    pub fn is_foreign(&self, name: &[u8]) -> bool {
        self.foreign.iter().any(|n| n.eq_ignore_ascii_case(name))
    }
    pub fn is_silent(&self, name: &[u8]) -> bool {
        self.silent.iter().any(|n| n.eq_ignore_ascii_case(name))
    }
    /// A line whose sound did not load, or that was another script's all along, is not given up.
    pub fn ambient_gone(&mut self, name: &[u8]) {
        if !self.is_foreign(name) && !self.is_silent(name) && !self.gone.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            self.gone.push(name.to_vec());
        }
    }
    /// foreign, silent, gone: for the editor's undo (editor_undo.rs).
    pub fn ambient_lists(&self) -> [Vec<Vec<u8>>; 3] {
        [self.foreign.clone(), self.silent.clone(), self.gone.clone()]
    }
    pub fn set_ambient_lists(&mut self, [foreign, silent, gone]: [Vec<Vec<u8>>; 3]) {
        (self.foreign, self.silent, self.gone) = (foreign, silent, gone);
    }
    pub fn gone_ambients(&self) -> &[Vec<u8>] {
        &self.gone
    }
    /// The player gave it a sound: from now on a missing sound is the player's wish.
    pub fn sounds_now(&mut self, name: &[u8]) {
        self.silent.retain(|n| !n.eq_ignore_ascii_case(name));
    }
    /// `$ambientNNN`, the first that neither the table's other scripts nor `taken` use.
    pub fn free_ambient_name(&self, taken: &dyn Fn(&[u8]) -> bool) -> Vec<u8> {
        (1..).map(|i| format!("$ambient{i:03}").into_bytes()).find(|n| !self.is_foreign(n) && !taken(n)).unwrap_or_default()
    }
}

/// The name in `$Name: "..."`, the record's first line.
fn record_name(r: &[u8]) -> Option<&[u8]> {
    let mut parts = r.split(|&c| c == b'\n').next()?.split(|&c| c == b'"');
    parts.next()?;
    parts.next()
}

static mut KEEP: Keep = Keep::new();
/// # Safety
/// Main thread only, and not held across a call that can parse a script.
pub unsafe fn keep() -> &'static mut Keep {
    &mut *core::ptr::addr_of_mut!(KEEP)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prop(s: &str) -> Kept {
        Kept { prop: Some(s.into()), ..Default::default() }
    }
    #[test]
    fn g227_records_follow_their_character() {
        let mut k = Keep::new();
        let all = |_| true;
        k.object(5, true, prop("Dagger"), &all);
        k.object(6, true, prop("Axe"), &all);
        k.object(5, false, Kept { start: b"$npc001".to_vec(), ..Default::default() }, &all);
        assert_eq!((k.find(5, true), k.find(6, true)), (prop("Dagger"), prop("Axe")));
        assert_eq!(k.find(5, false).start, b"$npc001");
        k.object(5, true, Kept::default(), &all); // read again, without the line
        assert_eq!(k.find(5, true), Kept::default());
        k.object(7, true, prop("Lance"), &|h| h != 6); // 6 is gone
        assert_eq!((k.find(6, true), k.find(7, true), k.objects.len()), (Kept::default(), prop("Lance"), 2));
    }
    #[test]
    fn a_skipped_record_is_found_by_its_name() {
        let mut k = Keep::new();
        k.skipped(b"$Name:\t\t\"Flece\"\r\n+No create\r\n$Start position: \"$player1-02\"\r\n");
        k.skipped(b"$Name: \"Jekhar\"\n+No create\n");
        assert!(k.skipped_record(b"flece").is_some_and(|r| r.ends_with(b"02\"")) && k.skipped_record(b"Rosalind").is_none());
    }
    #[test]
    fn g221_only_the_scripts_own_names_are_given_up() {
        let mut k = Keep::new();
        k.ambient(b"$ambient001", false, true);
        k.ambient(b"$ambient002", true, false);
        for n in [b"$ambient001", b"$ambient002", b"$ambient003", b"$AMBIENT003"] {
            k.ambient_gone(n);
        }
        assert_eq!(k.gone_ambients(), [b"$ambient003".to_vec()]);
    }
    #[test]
    fn g221_a_new_name_avoids_the_other_scripts() {
        let mut k = Keep::new();
        k.ambient(b"$Ambient001", false, true);
        k.ambient(b"$ambient002", true, false);
        k.ambient(b"$ambient004", false, false);
        assert!(k.is_foreign(b"$ambient001") && !k.is_foreign(b"$ambient002") && k.is_silent(b"$AMBIENT002"));
        assert_eq!(k.free_ambient_name(&|n| n == b"$ambient002"), b"$ambient003");
        assert_eq!(k.free_ambient_name(&|n| n == b"$ambient002" || n == b"$ambient003"), b"$ambient005");
        k.ambients_start();
        assert!(!k.is_foreign(b"$ambient001"));
    }
}
