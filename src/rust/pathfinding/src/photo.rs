//! Photo mode (round 22, 2026-12-30, src/rust/notes/r22-photo.md; `[Game] PhotoKey`, default none = off): time stands still, the interface is gone and
//! the camera flies. Not in the original.
//!
//! While it is on, the game's own frame does not run at all: `tick` stands in its place at the top of GameTick, draws the scene with a camera of its
//! own and shows it. What drawing changes in the game's data is put back when it ends, so the game goes on from the very frame it stopped at.
//! The keys and the mouse are taken from the window's messages before the game hears of them (`message`).
//!
//! `fly`: the camera's movement; `keys`: which key messages are whose; `png`: the picture file; `game`: the mode itself.
pub mod fly;
pub mod keys;
pub mod png;
#[cfg(not(test))]
mod game;
#[cfg(not(test))]
mod keep;
#[cfg(not(test))]
pub use game::*;

/// The crate's tests build the units that ask, without the game.
#[cfg(test)]
mod stand_in {
    pub fn is_on() -> bool {
        false
    }
    pub fn tick() -> bool {
        false
    }
    pub fn message(_: u32, _: usize, _: isize) -> bool {
        false
    }
    pub fn set_key(_: i32) {}
    pub fn wants_picture(_: bool) -> bool {
        false
    }
    pub fn picture_bgra(_: *const u8, _: i32, _: i32) {}
    pub fn picture_bgr(_: *const u8, _: i32, _: i32, _: i32) {}
    pub fn state() -> alloc::string::String {
        alloc::string::String::new()
    }
}
#[cfg(test)]
pub use stand_in::*;
