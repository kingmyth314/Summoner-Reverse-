# Round 18, lane world: G7, G70, K171, K190, K293, K294 (2026-12-25)

The Rust only (`src/rust/pathfinding/src`), always on, marked `// RUST_FIX: <id>`. The C++ keeps every bug. The first section was written before any
code was changed; what the runs showed is under it.

## What the code does, and what may differ from the golden traces (Observed in the code, 2026-12-25)

**G7** (`cutscene.rs`, `cutscene_play` `0x4361d0`). Holds. Before `cutscene_load_data` the function has stashed the summon, destroyed the spell
effects, paused the other effects, run the start special case (Nar-LeneleAct4 switches the snow off), locked the input, set the fog multiplier to 1,
paused the ambient sounds and stopped the music. When the load fails it returns; `cutscene_cleanup` refuses (flag `0x20` clear), so all of it stays, not
only the lock and the music. The load fails when a camera file (`.csc`) is missing, is not a `CSCR` file, is older than version 2.0 or has no shot; that
is before the effects and sounds of the cutscene are loaded, so `cutscene_active_count` and the effect memory need no undoing. The level script goes on
by itself: `script_cutscene_done` sees the flag clear and calls the continuation on the next frame.
Golden scenarios that may differ: none (no retail camera file is missing; the two entries without a file belong to the levels "test" and "Test").

**G70** (`object_life/objs.rs`, `summon_stash_for_cutscene` `0x448000`). Holds. For a summon that has not begun to emerge it starts the emerge and then
writes the three trigger times of `cur_move`, a record of the shared move table, so that all count as fired. The same result needs only the summon's own
start time of the move moved back.
May differ: the table image (move records) and what later summons of the type do, in scenarios where a cutscene starts between a summon's cast and its emerge.

**K171** (`skill_spell.rs`, `character_use_skill` `0x429410`). Holds in single player, reachable: the skill's click takes any door in range
(`world_mouse_hover_target`, target mode 2, no locked test). "Locked" is the two-stage flag, the lock value is only the difficulty, and a script or the
`+Locked` entry sets the flag again without touching the value, so the value must stay. The message (string 246) is shown by the multiplayer client
only; single player returns silently for lock value 0, which also covers doors that are locked and cannot be picked.
May differ: a scenario that uses the skill on a door that is not locked and has a lock value.

**K190** (`cutscene.rs`). Holds: `cutscene_unload` `0x4351e0` leaves the freed handle, `cutscene_load_sounds` `0x435000` writes it only for an entry with
`$Soundtrack`.
May differ: the SoundTrace (the streamed handle) and the globals image (`the_cutscene`) of scenarios with a dragon summon or another entry without a
soundtrack.

**K293** (`dialogue.rs`, `dialogue_box__add_text` `0x4d7190`). Holds. A second half shows only once the ring has turned:
`conversation_update_talk_anims` `0x4d8a90` compares a ring index with the result of `first_visible_line`, which is a position counted from the ring's
first line. Both are the same number until the 65th line.
May differ: only a conversation with more than 64 lines and spacers (the game's random draws too, then: each talk move is drawn).

**K294** (`ds_layer.rs`). Holds, with a second effect: a streamed sound (a cutscene's soundtrack) that has ended when its fade starts, or ends in it, keeps
its channel for good. `ds_find_free_channel` never takes a streamed channel, and `ds_channel_release` refuses a fading one, `ds_stop_all` included.
Trap: such a channel still holds the number of a stream slot that has been freed and may already belong to the next stream (the music that
`cutscene_cleanup` starts right after the fade); releasing it as it is would stop that music.
May differ: the DsTrace (not golden: it is unpaced) and nothing else.
