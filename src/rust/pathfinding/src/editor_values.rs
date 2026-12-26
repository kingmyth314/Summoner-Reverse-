//! Round 17 (2026-12-25, notes/r17-edsave.md, "Save writes the running game's values"): what the script file says of a character's type and
//! level, for the script editor's Save. EDITOR_FIX: G314 the original writes the values the character has at that moment. On entering a level
//! the game sets every weaker creature to 0.8 to 1.2 times the leader's level (`level_script_init`), and the script action "turn hostile" and a
//! death change the type, so a Save without any edit changed `+Level:` and added or dropped `+Monster` / `+Boss`.
//!
//! The parser notes both values (`parsed`), the creature window's OK forgets the ones the player changed (`edited`), and Save puts the
//! noted ones into the character only while its lines are written (`for_writing`). A character the editor made has no note: its own values.

use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Said {
    handle: i32,
    ty: Option<i32>,
    level: Option<i16>,
}

pub struct Values(Vec<Said>);

impl Values {
    pub const fn new() -> Values {
        Values(Vec::new())
    }
    /// The level's script is read from the start: the characters before it are gone.
    pub fn level_start(&mut self) {
        self.0.clear();
    }
    /// The type (4, 5 `+Monster`, 9 `+Boss`) and `+Level:` of a `$Name:` record that made a character.
    pub fn parsed(&mut self, handle: i32, ty: i32, level: Option<i32>) {
        self.0.retain(|s| s.handle != handle);
        self.0.push(Said { handle, ty: Some(ty), level: level.map(|l| l as i16) });
    }
    /// After the creature window's OK: a value the player changed is the character's own from now on.
    /// The levels are the box's, before and after: the living one can already be the number the player typed.
    pub fn edited(&mut self, handle: i32, before: (i32, i16), now: (i32, i16)) {
        if let Some(s) = self.0.iter_mut().find(|s| s.handle == handle) {
            if before.0 != now.0 {
                s.ty = None;
            }
            if before.1 != now.1 {
                s.level = None;
            }
        }
    }
    /// The note itself, for the editor's undo (editor_undo.rs).
    pub fn said(&self, handle: i32) -> Option<(Option<i32>, Option<i16>)> {
        self.0.iter().find(|s| s.handle == handle).map(|s| (s.ty, s.level))
    }
    pub fn put(&mut self, handle: i32, said: Option<(Option<i32>, Option<i16>)>) {
        self.0.retain(|s| s.handle != handle);
        self.0.extend(said.map(|(ty, level)| Said { handle, ty, level }));
    }
    /// Type and level to write for a character that has `now`. A party member (7) stays one.
    pub fn for_writing(&self, handle: i32, now: (i32, i16)) -> (i32, i16) {
        match self.0.iter().find(|s| s.handle == handle) {
            Some(s) if now.0 != 7 => (s.ty.unwrap_or(now.0), s.level.unwrap_or(now.1)),
            _ => now,
        }
    }
}

static mut VALUES: Values = Values::new();

/// # Safety
/// Main thread only, and not held across a call that can parse a script.
pub unsafe fn values() -> &'static mut Values {
    &mut *core::ptr::addr_of_mut!(VALUES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_s_values_are_written() {
        let mut v = Values::new();
        v.parsed(10, 4, Some(3));
        v.parsed(11, 5, None);
        // scaled to the party and turned hostile
        assert_eq!(v.for_writing(10, (5, 4)), (4, 3));
        // no +Level: in the file: the writer looks at the flag, the number does not matter
        assert_eq!(v.for_writing(11, (6, 20)), (5, 20));
        // made in the editor
        assert_eq!(v.for_writing(12, (5, 7)), (5, 7));
        // joined the party
        assert_eq!(v.for_writing(10, (7, 9)), (7, 9));
        v.parsed(10, 9, Some(8));
        assert_eq!(v.for_writing(10, (5, 4)), (9, 8));
        v.level_start();
        assert_eq!(v.for_writing(10, (5, 4)), (5, 4));
    }

    #[test]
    fn the_player_s_changes_are_written() {
        let mut v = Values::new();
        v.parsed(10, 4, Some(3));
        v.edited(10, (5, 4), (5, 4)); // OK without a change
        assert_eq!(v.for_writing(10, (5, 4)), (4, 3));
        // the file's 3 in the box, the living 4 typed
        let mut same = Values::new();
        same.parsed(10, 4, Some(3));
        same.edited(10, (5, 3), (5, 4));
        assert_eq!(same.for_writing(10, (5, 4)), (4, 4));
        v.edited(10, (5, 4), (5, 12));
        assert_eq!(v.for_writing(10, (5, 12)), (4, 12));
        v.edited(10, (5, 12), (4, 12));
        v.edited(10, (4, 12), (5, 12));
        assert_eq!(v.for_writing(10, (5, 12)), (5, 12));
    }
}
