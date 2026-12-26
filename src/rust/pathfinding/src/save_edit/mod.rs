//! The save editor's engine: `src/saveeditor/` (saveedit.c, saveeditor_model.c) in Rust, for a screen inside the game
//! (round 20, 2026-12-26, notes/r20-savecore.md). No game call and no Windows call in here except in `files`.
//!
//! What a screen does:
//! ```text
//! let tables = Rc::new(Tables::load(source, language));     // or from the game's memory: the note says which tables
//! let mut doc = Document::open(bytes, tables)?;             // checks the save; the bytes are never written back
//! for group in doc.groups() { for f in doc.fields(group) { /* f.label, f.value, f.kind, f.warning ... */ } }
//! doc.set(Field::Gold, b"5000")?;                           // checked now; a refusal changes nothing
//! doc.add_item(hash, 3)?;                                   // hash from doc.addable_items()
//! let new = doc.build()?;                                   // new.save.bytes(), new.log
//! files::write_next_slot(folder, new.save.bytes())?;        // always a new file
//! ```
//!
//! Rules every part keeps:
//! - All text is Latin-1 bytes, as in the saves and tables (`Text`); what is shown needs no conversion for the game's fonts.
//! - No input makes it panic or loop for ever: every access to a save goes through the checked readers of `layout`.
//!   `tools/saveedit-compare.mjs` tries damaged saves with overflow checks on, and that no panic is left in the machine code.
//! - The same edits give the same bytes as the C engine; where the C is wrong the Rust differs on purpose, listed in the note.

mod document;
mod edit;
pub mod files;
mod layout;
mod tables;
mod text;

pub use document::{Document, Field, FieldInfo, Group, ItemChoice, Kind, MemberInfo, GOLD_LABEL};
pub use edit::{apply, Edited, Op, OpKind};
pub use layout::{
    Block, Entry, Header, Inventory, Member, Save, Stat, INVT_MAX_ENTRIES, MAX_MEMBERS, SAVE_SIZE, SECTION_COUNT, SECTION_NAMES, SKILL_COUNT,
    THUMB_HEIGHT, THUMB_WIDTH,
};
pub use tables::{find_level, FlagDef, ItemDef, LevelDef, Quest, Tables, LEVEL_COUNT, LEVEL_NAMES, MAX_QUESTS};
pub use text::{name_hash, Refused, Text};

#[cfg(test)]
pub(crate) mod tests;
