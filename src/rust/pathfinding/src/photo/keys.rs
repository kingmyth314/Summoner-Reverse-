//! Whose key is it? In photo mode the keys and buttons pressed are the mode's; one that was held when it began is still the game's, which must hear that
//! it was let go. And the other way round: what the mode saw pressed, the game never hears of, not even after the mode has ended.

const KEYDOWN: u32 = 0x100;
const KEYUP: u32 = 0x101;
const SYSKEYDOWN: u32 = 0x104;
const SYSKEYUP: u32 = 0x105;
const KILLFOCUS: u32 = 0x8;
const REPEAT: isize = 0x4000_0000;
/// The buttons' numbers follow the 256 keys'.
const BUTTONS: usize = 256;

pub fn scan(lp: isize) -> i32 {
    (lp >> 16) as i32 & 0xff | if lp & 0x0100_0000 != 0 { 0x80 } else { 0 }
}
pub fn repeats(lp: isize) -> bool {
    lp & REPEAT != 0
}

pub struct Keys {
    ours: [bool; BUTTONS + 5],
    any: bool,
}

/// Left, right, middle, and the two at the side; pressed or let go (a double click is a press).
fn button(msg: u32, wp: usize) -> Option<(usize, bool)> {
    Some(match msg {
        0x201 | 0x203 => (0, true),
        0x202 => (0, false),
        0x204 | 0x206 => (1, true),
        0x205 => (1, false),
        0x207 | 0x209 => (2, true),
        0x208 => (2, false),
        0x20b..=0x20d => (if wp >> 16 & 0xffff == 1 { 3 } else { 4 }, msg != 0x20c),
        _ => return None,
    })
}

impl Keys {
    pub const fn new() -> Keys {
        Keys { ours: [false; BUTTONS + 5], any: false }
    }
    /// Is anything still held that the game must not hear of?
    #[inline(always)]
    pub fn any(&self) -> bool {
        self.any
    }
    pub fn held(&self, scan: usize) -> bool {
        self.ours[scan]
    }
    /// The key that begins the mode.
    pub fn take(&mut self, scan: usize) {
        self.ours[scan] = true;
        self.any = true;
    }
    /// True: the game must not see this message. `on`: the mode is on.
    pub fn message(&mut self, on: bool, msg: u32, wp: usize, lp: isize) -> bool {
        let (i, down, again) = match msg {
            KEYDOWN | SYSKEYDOWN => (scan(lp) as usize, true, repeats(lp)),
            KEYUP | SYSKEYUP => (scan(lp) as usize, false, false),
            KILLFOCUS => {
                *self = Keys::new(); // the window will not hear that they are let go
                return false;
            }
            // characters and the wheel
            0x102 | 0x103 | 0x106 | 0x107 | 0x109 | 0x20a | 0x20e => return on,
            _ => match button(msg, wp) {
                Some((b, down)) => (BUTTONS + b, down, false),
                None => return false,
            },
        };
        if !down {
            let was = core::mem::replace(&mut self.ours[i], false);
            self.any = self.ours.contains(&true);
            return was;
        }
        if on && !again {
            self.take(i);
        }
        on || again && self.ours[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: isize = 0x11 << 16;
    const A: isize = 0x1e << 16;

    #[test]
    fn the_modes_keys_never_reach_the_game() {
        let mut k = Keys::new();
        assert!(k.message(true, KEYDOWN, 0, W) && k.held(0x11));
        assert!(k.message(true, KEYDOWN, 0, W | REPEAT));
        // the mode ends with the key still down: its repeats and its end are still hidden, then the key is the game's again
        assert!(k.message(false, KEYDOWN, 0, W | REPEAT));
        assert!(k.any() && k.message(false, KEYUP, 0, W) && !k.any());
        assert!(!k.message(false, KEYDOWN, 0, W) && !k.held(0x11));
        assert!(!k.message(false, KEYUP, 0, W));
    }
    #[test]
    fn the_game_hears_that_its_own_key_is_let_go() {
        let mut k = Keys::new();
        assert!(!k.message(false, KEYDOWN, 0, A));
        assert!(k.message(true, KEYDOWN, 0, A | REPEAT) && !k.held(0x1e)); // the repeats do not move the camera
        assert!(!k.message(true, KEYUP, 0, A));
        assert!(k.message(true, KEYDOWN, 0, A) && k.held(0x1e));
    }
    #[test]
    fn the_buttons_too() {
        let mut k = Keys::new();
        assert!(!k.message(false, 0x201, 0, 0));
        assert!(!k.message(true, 0x202, 0, 0));
        for (down, up, wp) in [(0x201, 0x202, 0), (0x204, 0x205, 0), (0x207, 0x208, 0), (0x20b, 0x20c, 1 << 16), (0x20b, 0x20c, 2 << 16)] {
            assert!(k.message(true, down, wp, 0));
            assert!(k.message(false, up, wp, 0));
            assert!(!k.message(false, up, wp, 0));
        }
        assert!(k.message(true, 0x20a, 0, 0) && !k.message(false, 0x20a, 0, 0));
    }
    #[test]
    fn nothing_else_is_touched() {
        let mut k = Keys::new();
        for m in [0x2, 0x5, 0x6, 0x10, 0x1c, 0x112, 0x200, 0x400, 0x8001] {
            assert!(!k.message(true, m, 0, 0), "{m:#x}");
        }
        k.message(true, KEYDOWN, 0, W);
        assert!(!k.message(true, KILLFOCUS, 0, 0) && !k.any() && !k.held(0x11));
    }
}
