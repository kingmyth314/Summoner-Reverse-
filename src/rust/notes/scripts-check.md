# scripts-check: the level scripts' state in the trace (round 5 pilot, 2026-12-15)

**Summary (2026-12-15):** `[Debug] StateTraceScripts=1` (off by default) adds the level scripts' own state to the
state trace of repeatable runs (`src/decomp/modern/repro.cpp`, [repeatable runs](../../../docs/future/repeatable-runs.md)):
three more hashes on each frame line (`w` script variables, `q` cutscene queue, `e` triggers and events), an event line
per frame that says what changed (`T`), the name hashes of every level's save variables (`N`), and readable dumps
(`D W Q E Y J Z`). `tools/trace-diff.mjs` compares them and names the field, the unit global or the save flag that
differs. Results (all **Observed**, 2026-12-15, plain 64-bit experimental build of 3dfb832 plus this change):
- **Key off, byte-identical:** on walk-masad (4,800 frames) and cutscene-console (6,000 frames) the trace of the new exe
  is byte for byte the trace of an exe built from 3dfb832 without the change, apart from the `# cost` lines (wall time,
  different in every run).
- **Key on, no side effect:** with the new columns, the `T` / `N` lines and the new dumps removed, the key-on trace is
  byte for byte the key-off trace, on both scenarios.
- **Acceptance 1, a deliberate fault in one level script** (a scratch build, not committed): in `lsf_masad_barb`
  (`game/level_script_masad.cpp`) `ls_masad_barb_music_done = true` changed to `false`. On walk-masad `trace-diff` reports
  the first divergent frame **2903** (the first frame after the Barbarian-Intro cutscene, frames 1249-2902), part
  "script variables" only, event `var:ls_masad_barb_music_done:0>1` in the good run and none in the faulty one, and in
  the next dump `script variables of masad: ls_masad_barb_music_done: 1 | 0`. **The trace without the key never sees
  this fault:** all of its columns and lines are identical in the two runs over the 4,800 frames (the fault only
  restarts the boss music every frame).
- **Acceptance 2, the 48-level run twice:** 48 levels (`tools/link-soak.mjs`'s list: all but test, worldmap1 and
  endgame) by `level NAME NAME` in one run, 300 frames each, 14,700 frames, key on: two plain runs **identical**
  (`identical: 14700 frames; script events identical (545 event lines)`; the files byte-identical apart from the cost
  lines). 84 and 88 s of wall time.
- **Plain against `--rust`** (all of rounds 1-4 ported, key on): identical on walk-masad (4,800 frames, 41 event lines),
  gametarget-lab-interact (2,400, 5), khosani-rooms (4,200, 73) and khosani-rooms with its 46 `callstr 4f95a0` (the lab's
  use hook, directly) changed to `callstr 4d5e20` (`level_script_use`, through the hook pointer: 46 `use:` events,
  81 event lines). That last pair also shows the hook wrapper has no side effect: the old columns are identical between
  the direct call and the call through the wrapped pointer.
- **Not observed in any run (2026-12-15):** the `trip`, `in`, `out`, `cross`, `exit`, `tflags` and `action:` events;
  `use:` only through the harness `callstr 4d5e20`, not through a click, a door or a trigger. So "which triggers
  fired" is built and its wrapper proven, but not yet on the game's own path. The 48-level run suppresses cutscenes,
  so its repeat says nothing about `q`; `q`'s evidence is walk-masad (Barbarian-Intro) and cutscene-console (Ghost-Intro,
  Ghost-Dismount, the escape cutscene) in plain and `--rust`.
- **Cost:** about +10 to +15 us per frame (walk-masad mean 107 to 120 us per traced frame, cutscene-console 58 to 68 us;
  run-to-run noise is of the same size: the 3dfb832 exe gave 129 and 51 us).

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (rules, plan, repro.cpp, trace-diff, the level script units read) | 21:25:59 |
| Baseline exe of 3dfb832 built (before any edit) | 21:34:24 to 21:38:21 |
| The change written; first build, 0 warnings in repro.cpp, unresolved 0 | 21:39:28 to 21:42:37 |
| Session A: key-off identity, first fault run | 21:44:05 to 21:45:49 |
| Fix: script object events without the one-action loop noise; rebuild, fault rebuild | 21:47:31 to 21:47:38 |
| Session D (key-off identity, side-effect check, fault, 48-level run 1) | 21:48:22 to 21:51:01 |
| 48-level run 2 | 21:52:15 to 21:53:44 |
| First commit (061df12) | about 21:54 |
| `--rust` build | 21:50:17 to 21:55:14 |
| Plain against `--rust`, key on | 21:56:50 to 21:57:53, and 22:02:36 to 22:03:05 |

`check.mjs` (21:43 and again 22:13, after the last change): 0 errors, 0 warnings; the sweep was skipped ("no game, engine or header change against
origin/main"): this change touches only `modern/repro.cpp`, which no VC6 build compiles. Builds (Observed): x64 plain
and `--rust`, and the 32-bit clang build (`--config experimental --compiler clang`, 22:08 to 22:13, which compiles
repro.cpp against VC6's headers): `unresolved 0; multiply defined 0`, no warning in repro.cpp. Test folder restored at
22:12 (ini identical to the state before the round's runs by `cmp`, the eight exe and `.addr` files removed).

`trace-diff` with one trace from each side of the key (a key-on run against a reference without it) leaves out the
script columns, events and dumps and says so in a `note:` line: walk-masad and cutscene-console key on against key off
give `identical` (Observed). Its output on four pairs of older traces is the same as before the change.

## What the key adds (Observed in the code, 2026-12-15)

The frame line ends `... v <hash> w <hash> q <hash> e <hash>`. The three are not part of `h`, so a key-on trace with
them, the `T` / `N` lines and the new dumps removed is the key-off trace (that is how the side-effect check above works).

**w, script variables: the level script units' own globals.** Every file-scope global of the 39 `game/level_script_*.cpp` units (25 of them have
any): their .bss 0x257e998-0x257ed7c (symbols/sum.symbols) and worldmap's two .data values, 107 variables in a table
in repro.cpp, declared `extern` there with their exact types. Timers are hashed as the time left (as the rest of the
trace), the two catacombs level object pointers as set / not set (heap addresses differ between runs), the two Wolong
caverns sound handles as valid / not (Inferred: the sound system's handle numbers could depend on the audio thread);
the khosani lab's avoid spline and worldmap's start navpoint as bytes (no pointers in them). The save's own script
variables (the per-level flag / int / float blocks) were already in `g`; with the key they are also dumped per level
(`D Y`) and their changes are events.

**q, the cutscene "queue".** There is no queue: one pending escape cutscene (`cutscene_pending_name`), the playing
cutscene (`the_cutscene`: its cutscene.tbl entry, shots, current shot, fade, vis set, time offsets, last time, effect
handles), the saved actors, the cutscene script (its name, clock `cutscene_time`, its 32 script objects with their
actions), and the continuation chain of `script_play_cutscene` (the level's frame hook parked as
`cutscene_saved_frame_fn`, `script_cutscene_done` installed, `cutscene_done_callback` waiting). Function pointers are
never printed or hashed as addresses (they differ between builds): the frame hook is a code (0 none, 1 the level's own,
2 parked, 3 other), the callback and saved hook set / not set. Not seen: *which* continuation waits (Unknown in this
check; a wrong `cs_end` would show only when it runs).

**e, triggers and events.**
- The level triggers' flags (the TRIPPED bit of radius triggers; the script-use bit the scripts toggle) and a status of
  the trace's own: cur_character within a radius trigger, or its step of the frame across a line trigger (x / z; the
  game's own test calls pathfinding geometry, which is ported to Rust and counts its calls, so the trace does not call
  it). Inferred to agree with `level_check_triggers` away from exact touches; no run reached a trigger, so the status
  events (`in`, `out`, `cross`) are **not observed** yet.
- The level exit: the trigger (as an index), its `+Index:`, the pending script name (hash), the return point, the block
  flags; `game_frozen`, the restart flag, `No_cutscenes`, `Do_frame_callback`, the level music and its restart timer,
  the containers' used bits, the scripts' avoid splines, the conversation's state and speaker.
- Every script object's action list (types and arguments: the "go" flags of `script_object_receive_go`, the labels).
- **Which triggers fired:** the game keeps no record of a script-use trigger or a used door or object: it calls the
  level's use hook. With the key on, repro.cpp wraps the two hook pointers `level_script_use_fn` and
  `level_script_action_fn` (they are only assigned in `level_script_select`, tested for NULL and called; grep of
  src/ on 2026-12-15) and logs the names they are called with in the frame (`use:NAME`, `action:NAME`). The wrapper is
  installed again each frame (a level change puts the level's own pointers back). Observed: 46 of 46 calls logged in
  the khosani-rooms variant, the same in `--rust`.

**T lines** (only when something changed): `use:` / `action:`, `trip:I`, `tflags:I:OLD>NEW`, `in:I`, `out:I`, `cross:I`,
`exit:I:NAME`, `var:NAME:OLD>NEW`, `flag:L.I:0>1`, `int:L.I:OLD>NEW`, `float:L.I:OLD>NEW`, `automap:L:N` (changed map
bits), `lvlsize:..`, `so:K:OLD>NEW` / `cso:K:..` (the action a script object started; `->N` its first, `N>-` its end;
the -1 between actions is skipped, because a looping one-action object goes 0, -1, 0 ... every frame: the first
version reported 129,581 such events on walk-masad), `cs:NAME`, `shot:N`, `cscript:NAME`, `pending:NAME`, `hook:A>B`,
`conv:A>B`, `level:A>B`.

**N lines**: once per epoch, each level's flag, int and float name hashes (`level_script_table[l].flag_hashes` ...).
`trace-diff` hashes the string literals of `src/decomp/game/*.cpp` the game's way (CRC-32 of the lower case,
`name_hash_nocase`) and so prints `flag:3.9(masad_barb):0>1` or `flag 12 masad_barb set in B only`.

**Not reachable (Unknown in this check):** the four function-local static timers
`ls_eleh_cutscene_timer` (0x257e9e8), `ls_lpalaceint_sneak_frame_timer` (0x257ea08), `ls_wolongcaverns_demilich_timer`
(0x257ea7c) and `ls_ionaext_elevator_timer` (0x257eb00): they have no name outside their function, and their units are
not this pilot's files. Their effects reach the other hashes. To see them, a later round can make them file-scope
globals under `MODERN_BUILD` (a layout change only in that build) or give the units an accessor.

## How the acceptance runs were made (Observed)

- Baseline: an exe of 3dfb832 built before the first edit, so commit drift could not be mistaken for the change. The
  round-4 game agent's traces (`round4/game/traces/*-p1.txt`) **differ** from today's 3dfb832 exe: walk-masad from
  frame 1253, cutscene-console from 1680, the camera's `vieworient` in the 7th digit, nothing else first. The round-5
  game agent's own plain walk-masad trace equals the 3dfb832 baseline byte for byte, so this is code drift since round 4,
  not build variance. So round 5
  should compare against traces of a 3dfb832 exe, not round 4's files.
- Scenarios: the key is set per run with a `#ini Debug StateTraceScripts=1` line in a scratch copy of the scenario
  (repro-run.mjs unchanged). The copy must keep the scenario's own `#ini` lines: the first copy of cutscene-console
  dropped its `ConsoleKeys` lines, the run then differed from frame 2 (the cutscene was not stopped), which looked like a
  side effect until found.
- The 48-level scenario (scratch; Inferred useful for the soak and later rounds, so given here in full form): save
  `testsaves/playthrough/pt-03-lenele-arrival.sav`; `atframe 60`, `poke 2493a16 1` (`No_cutscenes`: no script cutscene
  starts when a level loads, as `level` during a cutscene crashes even the original); then `atframe 300*k`,
  `level NAME NAME` for the 48 names of link-soak's list in its order; `atframe 14700`, `party`. All 48 loaded (the `T`
  lines show 49 level changes, the first being the load), no cutscene played, nothing crashed.
- The fault: one line edited, built into a separate exe, the edit reverted with `git checkout` at once; it was never
  committed (`git status` clean after).

## What the later phases should take from this

1. **Port a level script only with `StateTraceScripts=1` runs against plain.** walk-masad shows the old trace misses a
   script-only fault for its whole length. The khosani lab's Rust port (round 1) passes the new check on three lab
   scenarios.
2. **Scenarios for the script check need a key-on copy that keeps their `#ini` lines;** better, repro-run.mjs could take
   `--scripts` (not done: not this pilot's file).
3. **The trace sees the hooks being called, not the level triggers firing by themselves:** no run so far walks into a
   level trigger. A scenario that walks the party through one script-use trigger and one exit (for example Masad's
   worldmap exit, trigger 0, flags 3) would test the `in` / `cross` / `exit` events.
4. **The four function-local timers** need a source change in their units before they can be traced (see above).
5. **Cost** is small (about +10 to 15 us per frame); the dumps add about 20 % to the trace file at `StateTraceEvery=60`
   (walk-masad 6.4 MB against 5.4 MB).
