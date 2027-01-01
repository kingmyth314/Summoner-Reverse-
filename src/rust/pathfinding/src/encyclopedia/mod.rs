//! A book that fills itself with what the party hears, sees and is given to do (round 23, 2026-12-31, src/rust/notes/round23-plan.md;
//! `[Game] Encyclopedia`, 0 = off, the original). Not in the original.
//!
//! record.rs and tables.rs make a `Book` from the running game, guide.rs makes the entries from it, page.rs shows them.
pub mod model;
pub mod guide;
pub mod hints;
pub mod subjects;
pub mod page;
pub mod record;
pub mod tables;
