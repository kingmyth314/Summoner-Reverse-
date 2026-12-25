//! Round 17 (2026-12-25): what a script file says of a creature's type, team and level. The game changes all three in the living creature (the
//! level load gives everyone at or below the leader's level 0.8 to 1.2 times that level, "turn hostile" changes team and type), and the
//! original's Save wrote the changed values. The parser and the creature window record them here, Save writes them (`EDITOR_FIX: G226`;
//! notes/r17-edbug2.md). By handle, which is not used twice. Main thread only, like the parser and the editor.
#![allow(static_mut_refs)]
#[cfg(not(test))]
use alloc::vec::Vec;

#[cfg(not(test))]
extern "C" {
    #[link_name = "rs_obj_from_handle"]
    fn obj_from_handle(handle: i32) -> *mut u8;
}
#[cfg(test)]
unsafe fn obj_from_handle(_: i32) -> *mut u8 {
    core::ptr::dangling_mut()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Author {
    /// 4 villager, 5 monster, 9 boss; as the file says it: the loader makes a boss species a boss without the line.
    pub ty: i32,
    pub team: i32,
    /// `+Level:`; None: the leader's.
    pub level: Option<i32>,
}

struct Table(Vec<(i32, Author)>);
impl Table {
    /// The entry replaced or added; those of creatures that are gone go (not the dead ones': Save writes them too).
    fn set(&mut self, handle: i32, a: Author, exists: &dyn Fn(i32) -> bool) {
        self.0.retain(|&(h, _)| h != handle && exists(h));
        self.0.push((handle, a));
    }
    fn find(&self, handle: i32) -> Option<Author> {
        self.0.iter().find(|e| e.0 == handle).map(|e| e.1)
    }
}
static mut TABLE: Table = Table(Vec::new());

/// # Safety
/// Main thread only.
pub unsafe fn set(handle: i32, a: Author) {
    TABLE.set(handle, a, &|h| !obj_from_handle(h).is_null());
}
/// # Safety
/// Main thread only.
pub unsafe fn find(handle: i32) -> Option<Author> {
    TABLE.find(handle)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_author_values_follow_the_creature() {
        let mut t = Table(Vec::new());
        let (a, b) = (Author { ty: 5, team: 2, level: Some(4) }, Author { ty: 4, team: 0, level: None });
        t.set(7, a, &|_| true);
        t.set(8, b, &|_| true);
        assert_eq!((t.find(7), t.find(8), t.find(9)), (Some(a), Some(b), None));
        t.set(8, a, &|_| true);
        assert_eq!((t.find(8), t.0.len()), (Some(a), 2));
        t.set(9, b, &|h| h != 7); // 7 is gone
        assert_eq!((t.find(7), t.find(9), t.0.len()), (None, Some(b), 2));
    }
}
