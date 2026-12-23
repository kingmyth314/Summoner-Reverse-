//! Callbacks of the C++ glue that adjust their arguments before they reach another module's Rust, as Rust functions of the same symbol
//! (round 15, 2026-12-23; src/rust/notes/round15-rewire.md). One file per glue module, compiled only with its `retired_<m>` feature: a
//! normal `--rust` build has nothing here. Written by tools/glue-rewire.mjs --apply; bodies written by hand (the plan's kind `work`) may
//! stand in the same files.
#![allow(clashing_extern_declarations)]

