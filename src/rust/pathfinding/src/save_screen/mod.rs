//! The save editor as a screen of the game (round 20, 2026-12-26, src/rust/notes/r20-saveedit.md): `[Game] SaveEditor=1` puts "Edit a copy" on the
//! Load screen. Not in the original; without the setting the Load screen is as it was. What a save holds and how it is changed is in save_edit.

pub mod edit;
#[cfg(not(test))]
pub mod load_button;
#[cfg(not(test))]
pub mod screen;
