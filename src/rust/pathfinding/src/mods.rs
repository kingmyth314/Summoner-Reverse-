//! Mods (round 20, 2026-12-26; src/rust/notes/r20-mods.md): folders in `mods\` beside the exe with data files, as they are or in .vpp archives. All off until
//! the player turns them on (`[Mods] Enabled` and `Active` in summonerfix.ini); `-nomods` on the command line starts without any.
//!
//! A mod hooks in below the search paths: `File::find` (vfile.rs) asks `game::find` for the bare name before it looks anywhere else, so the later mod
//! wins over the earlier one and every mod over the game's files, loose or packed. The two readers that go past File::find, movies and a level's loose
//! .eax, ask `game::loose`. Files opened for writing, deleted or renamed never touch a mod.
//!
//! For a page or the script editor:
//! - `Shelf::of_game()`: `list`, `set_on`, `move_by`, `conflicts`, `enabled`, `enable`; `create` and `place` to save into a mod;
//! - `game::` (only while the game runs): `running`, `why_none`, `restart_needed`, `owner_of` a file, `reread` after a mod's file was written.
pub mod archive;
pub mod disk;
#[cfg(not(test))]
pub mod game;
pub mod info;
pub mod names;
pub mod order;
pub mod saves;
#[cfg(test)]
mod tests;

pub use disk::{Conflict, Entry, Shelf};
pub use info::Info;
