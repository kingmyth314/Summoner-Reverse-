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

## The fixes, and what the runs showed (2026-12-25)

Every scenario is `tools/repro/r18-*.txt`, run on the base (6d01b427) and on the fixed exe in the same test folder, paced, with StateTrace, SoundTrace and
DsTrace. All lines here are Observed unless marked.

| Bug | Fix | Scenario | Before | After |
|---|---|---|---|---|
| G7 | `cutscene_play`: a failed load undoes what was changed before it (`undo_failed_play`) | `r18-g7-cutscene-file`: the Undead Rider's intro with a **broken camera file laid in the folder** | `ui_input_locked` stays 1, no HUD, wide borders, during the fight | 0, the HUD is there, the stopped music starts again |
| G70 | the summon's own `move_start_time` goes back (`start_with_triggers_fired`), the shared move record is not written | `r18-g70-emerge-after-cutscene`: Red Minotaur, Pijian's intro one second later, dismissed, summoned again | the second one leaves its emerge (mode 6) at once | it takes 420 frames, as a first one does |
| K171 | not locked: string 246 and nothing else | `r18-k171-pick-twice`: the player's own clicks | the second and third pick play the unlock sound and Flece's comment again (and call the level script's use hook again, Inferred from the code) | "This door already unlocked.", no sound; the door then opens as before |
| K190 | `cutscene_load_data` resets the handle | `r18-k190-stale-soundtrack`: Pijian's intro, then the Forest Dragon | the dragon's cutscene streams `boss_LuminarLoop.wav` once more and frees it: no music for the rest of the fight | nothing is streamed; the boss music comes back and goes on |
| K293 | the full ring's branch passes the speaker; the first visible line is turned into a ring index | `r18-k293-long-conversation`: Zhimin of Wolong, the longest topic tree of the tables (118 lines and spacers) | the talk moves stop near frame 3,700 with answers still to come | they go on to the last answer |
| K294 | a sound that ended during its fade: flag cleared, channel released (`end_fade`) | `r18-k294-fade-after-end` (the fade is asked for by the harness); `r18-g70-*` and `r18-k190-*` for the soundtrack | the door's unlock sound is stopped 5 frames after its start; the channel of Pijian's soundtrack is never used again | it plays to its end; the channel is used again, and the music that took the stream slot plays on |

Notes:
- **G7**: only a missing or damaged file gets there; the retail files all load. The rest of the level script goes on as after a cutscene that ended.
- **G70**: a player can meet it. `spells.tbl` gives an emerge wait to ten party summons (Jade Golem 1.0 s, Samurai 0.7 s, the others 3.4 to 8.3 s); the Golem
  and three dragons have none, the Forest Dragon 20 ms. Mist Elemental has no emerge move (C317), and that test is unchanged.
- **K171**: the action points are still taken, as by every use of the skill (they go before the target is looked at). Doors with lock value 0 stay silent as in
  the original. A failed pick, a key and a script's relock do not reach the new line: it needs the two-stage flag to be clear. The relock was not run (Inferred:
  it gives the state of the first pick, flag set and value kept). In single player only the level's door set-up (`level_scripts_common.cpp`, from
  `+Locked`) sets the flag again; no level file locks a door by itself.
  Using the multiplayer client's message in single player is a choice; the entry in game-bugs.md names that message as the missing one.
- **K293**: besides the speaker, the comparison in `conversation_update_talk_anims` had to change, or the wrong line would have chosen who talks.
- **K294**: `end_fade` drops the stream number when the slot no longer plays into the channel, under the stream lock, because the timer thread frees slots.
  A paused sound keeps its fade. In the game's own calls the cut-off of an ordinary sound was not met in the runs made here; the kept channel was.

Unit tests: `object_life::maths::all_triggers_fired`, `conversation::maths::ring_index_turns`. K171, K190, G7 and K294 have no logic apart from game calls.

## Golden traces (2026-12-25)

28 scenarios of golden-2026-12-23 (cutscenes, summons and dragons, doors, skills, conversations, sound) replayed on the fixed exe and judged with
`tools/golden-diff.mjs`: 27 OK. `undead-rider` had one picture cell different at frame 3840 with the same OpenGL calls; a second run of the fixed exe
and a run of the base exe in the same folder were both OK, so that is run to run. The differences foreseen above did not appear in these 28: none of
them has a dragon after a story cutscene, a cutscene in a summon's wait, a pick of an unlocked door, or more than 64 lines. The rest of the golden set was
not replayed here.

Not checked: a lost camera file in any other cutscene; the console path of a failed load; K294 with a paused sound; K293 beyond one conversation; the
32-bit builds and SummonerFix (untouched). The sound was judged by the traces, not by ear.
