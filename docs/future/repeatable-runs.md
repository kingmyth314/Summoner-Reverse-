---
title: Repeatable runs
parent: Projects
nav_order: 7
---

# Repeatable runs (2026-12-12)

**Summary:** a test mode of the 64-bit build in which two runs of the same exe, save and scripted commands play out
the same frame for frame, and a per-frame record of the game state, so two different builds can be compared by the
first frame where their state differs. The mode is a few `[Debug]` keys in `summonerfix.ini`
(`FixedSeed`, `FixedFrameTime`, `StateTrace`), frame-numbered agent commands, `tools/repro-run.mjs` (runs one
scenario) and `tools/trace-diff.mjs` (compares two traces). **Observed** on 2026-12-12:
- the same exe on the same scenario gave identical traces, over 6,000 frames (100 s of game time) of the Undead Rider
  fight in 6 runs, 12,000 frames (200 s) in 2 more, and 4,800 frames (80 s) of a walk with clicks that leads into
  the Barbarian Fighter's fight in 2;
- a run paced to real time matched the runs at full speed, and so did one that waited 2,400 more frames in the main
  menu before loading;
- a different seed was caught at frame 1 (the random state) and frame 2 (the characters); a click one frame later
  was caught at that frame;
- the Rust build (`--rust`) and the C++ build gave identical traces on both scenarios.

**Update 2026-12-13** ([the widened trace](#the-widened-trace-2026-12-13)): the trace now also holds each character's
AI record and goals, its combat record, status effects, spells in flight and spell timers, the inventory and gold, the
story flags of the save and what the level script drives (script objects, triggers, doors, level objects), and the
camera's own state, at about 0.06 to 0.1 ms per frame. Three new scenarios (the Khosani laboratory, the camera, a
melee fight with a summon and spells) each repeated over 13,800, 3,600 and 5,400 frames, and a one-line change in each
of the five units being ported to Rust was caught by `trace-diff` (**Observed**).

**Update 2026-12-21** (a pointer, not a new run): from the Rust port's round 5 (2026-12-15) on, the runs gained checks beside
the state trace: the screen trace (`[Debug] ScreenTrace`, the interface state and its 2D draws), the save and table bytes
(`FileTrace`), the renderer, OpenGL and sound call hashes (`GrTrace`, `GlTrace`, `SoundTrace`), the picture hash
(`PixTrace`) and the table image; the harness itself has a Rust side (`RUST_HARNESS`, round 6), and the settled reference
build (`SETTLE_UNINIT`, 2026-12-16) sets the original's never-written reads as the Rust builds do. `tools/repro/` holds 427
scenarios (counted 2026-12-21). The keys and tools are in [Analysis tools](../tools.md); each round's runs are in
[Rust port](rust-port.md). The sections below are as they were written on 2026-12-12 and 2026-12-13.

Why it was needed: on 2026-12-12 the same build, loading the Undead Rider save twice, gave two different fights
(in one Flece fell after 13 s, in the other all three stood after a minute; [Rust port](rust-port.md#second-module-in-the-game-observed-2026-12-12)).
Whole-run comparisons of builds meant nothing while that was so.

All of it is in the fixed and experimental configurations (`FIXED_BUILD`; the trace and the frame commands in the
in-source host of the clang builds, `MODERN_BUILD`). Every key is off by default; with all of them off the game runs
as before. The shipped configuration does not change (the sweep: 0 lost).

## How to use it

```
set SUMMONER_GAME=C:\path\to\64-bit test folder
set SUMMONER_EXE=Sum-exp-clang-x64.exe
node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt --out a.txt
node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt --out b.txt
node tools/trace-diff.mjs a.txt b.txt
```

`repro-run` backs up `summonerfix.ini` (to `summonerfix.ini.before-repro`), sets the keys in the first `[Debug]`
section (and `[Game] SkipIntroMovies=1`, `[Experimental] Autosave=0`), copies the save to `savetest\repro.sav`, starts
the exe in agent mode, sends `loadsave repro.sav` and the scenario as one script, stops the game at the scenario's
last frame, restores the ini and copies the trace. Options: [`docs/tools.md`](../tools.md#toolsrepro-runmjs-and-toolstrace-diffmjs-repeatable-runs).
A scenario is a text file of agent commands with `atframe N` between them (`tools/repro/*.txt`).

### Comparing two builds

Run the same scenario with each exe (the same test folder, another `SUMMONER_EXE`), then diff:

```
set SUMMONER_EXE=Sum-exp-clang-x64.exe
node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt --out cpp.txt
set SUMMONER_EXE=Sum-exp-clang-x64-rust.exe
node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt --out rust.txt
node tools/trace-diff.mjs cpp.txt rust.txt
```

`trace-diff` prints `identical: N frames`, or the first divergent frame, which parts of the frame line differ there,
the first frame where the game state itself differs (a different random state alone can come first), and from the
nearest full dump at or after it each character or object and field that differs (with the last dump before it, which
should match). Runs repeat, so to look closer rerun both with `--dump-from F --dump-to F+10` (a dump every frame of the
window) and `--rand` (the callers of every `rand` call, see below): they diverge at the same frame again.

Both builds need this code (any 64-bit experimental build from 2026-12-12 on). Builds that differ in what the trace
reads (the structure layouts it hashes are read by member, so layout changes are fine) or in the number of `rand`
calls the code makes for the same state will diverge, which is the point.

## The keys

All in the **first** `[Debug]` section of `summonerfix.ini` (a second one is ignored).

*Added 2026-12-21:* this table holds the keys of 2026-12-12 and 2026-12-13 (and `PixTrace`). The later ones (`ScreenTrace`,
`FileTrace`, `GrTrace`, `GlTrace`, `SoundTrace`, `TableImage`, `RustHarness`, `StateTraceScripts` and others) are described in
[Analysis tools](../tools.md), in the Rust port's round sections and under `tools/repro-run.mjs`.

| Key | Meaning |
|---|---|
| `FixedSeed=N` | the random seed: GameInit's `os_seed_random(-1)` (`srand(time(NULL))`) becomes `os_seed_random(N)`, and each epoch (below) seeds again with N. Empty or -1: the clock, as the game does |
| `FixedFrameTime=T` | every game frame advances the game by exactly T: `1/60` (a fraction of a second) or milliseconds (`16.667`); 0.5 ms to 250 ms. Also turns on the virtual clock and the agent's frame mode |
| `FixedFramePace=1` | with `FixedFrameTime`, wait each frame until T of real time has passed (default 0: as fast as the renderer goes, about 5 to 9 times real time here). The state does not depend on it |
| `StateTrace=1` | the per-frame record, from the first epoch on (64-bit host) |
| `StateTraceFile=PATH` | the trace's file, relative to the game folder (default `agent\statetrace.txt`) |
| `StateTraceEvery=N` | a full dump every N frames (default 60; 0 never) |
| `StateTraceDumpFrom=A`, `StateTraceDumpTo=B` | a full dump every frame from A to B as well |
| `StateTraceLast=N` | no trace lines after frame N (0: no limit) |
| `PixTrace=N` | a hash of the finished picture every N frames and at the last one (2026-12-19; [tools](../tools.md#the-picture-hash-round-11-2026-12-19)) |
| `StateTraceRand=1` | an `R` line per frame with the callers of each `rand` call (three levels, image offsets for the exe's `.map`) |

**The epoch** is the start of a scenario: a save load, by the agent's `loadsave` or by the Load screen
(`saveload_load_selected`). There the frame counter becomes 0, the virtual clock 1 s, the seed `FixedSeed` again, the
tickers' millisecond carry 0, and the key states are flushed (`key_flush`). So what the main menu did before (how many
frames it ran and how many random numbers it drew, which depend on how long it was shown) no longer matters
(**Observed**: 2,400 extra menu frames, the same trace). The game's tickers are not reset, because live timers hold
absolute ticker values; the trace prints them relative to their values at the epoch. The interface pulse goes back to 1.0
(2026-12-16) and the animated textures' clock to 0 (2026-12-18), their start values. Without any of `FixedSeed`,
`FixedFrameTime` and `StateTrace` a load is not an epoch.

**File dates (2026-12-19).** Under `FixedFrameTime`, the 64-bit build gives every file the game writes through `File` (the
saves) the fixed clock's date (`modern/repro_time.h`: 2026-12-31 12:00 UTC plus the seconds since the epoch), because the save
screen draws a save's date. The base was 2026-01-01 until then. It moved so that a save just written keeps its place in the list,
which is sorted by date: after `repro.sav` (2027-01-01) and before the older ones. In normal play the files keep the real date.

## Frame-numbered agent commands

With `FixedFrameTime` set, the 64-bit host's agent mode runs in **frame mode** (`src/decomp/modern/agent.cpp`). A
script is handed to the game thread, which runs it at the frame boundary, the first thing in `GameTick` (before the
state switches, the frame time and the mouse): commands run at the boundary where they are reached, `atframe N` holds
the rest until frame N, `waitframes N` for N frames. The commands that waited on the wall clock become frame steps
first:

| Command | In frame mode |
|---|---|
| `click [BUTTON] X Y [H]` | `move X Y`, 4 frames, button down, H frames (default 5), up |
| `key K [H]`, `postkey K [H]` | down, H frames (default 5), up; `postkey`'s window messages are *sent* on the game thread, so the window procedure runs at that boundary, not at the next message pump |
| `drag X1 Y1 X2 Y2` | move, 4 frames, down, 5 frames, 10 moves 2 frames apart, 4 frames, up |
| `wait MS` | `waitframes` (MS / T, rounded up) |
| `capture NAME` | requested, not waited for (the picture is taken when the frame is shown); `tools/agent.mjs` does not convert it to PNG then |
| `pad ...` | refused (the synthetic pad is timed by the wall clock) |
| `run_sync` commands (`level`, `summon`, `savenow`, `talkto`, ...) | called directly on the game thread |

New commands (both modes unless noted): `frame` (frame counter, epoch, state), `loadsave FILE` (a save of the save
folder loaded as the Load screen does; the epoch), `atframe N` and `waitframes N` (frame mode only),
`postkeydown K` / `postkeyup K` (the halves of `postkey`); `info` prints the frame too. A script of read-only commands
only (`info`, `frame`, `peek`, `party`, `count`, `dlg`, `items`, `npcdead`, `quit`) runs at once on the agent thread as
before, so `agent.mjs start` and `stop` keep working while no frame runs (a load, a movie). `atframe N` when frame N
has passed prints `atframe N: LATE`, which `repro-run` reports as a problem: a scenario sent in several pieces can
miss its frames, so `repro-run` sends one script. After `loadsave` in frame mode the agent's cursor replaces the real
mouse (before, only after the first `move`).

## The trace

One line per game frame (`src/decomp/modern/repro.cpp`):

```
F 3946 r d087225b 34917 t 65750 65766 65766 s 4 0 201 h 0155247e06150c14 c 35fd... p ba49... l 8f01... 10 o 05a9... 8
```

The frame; the game thread's `rand` state and call count; the game ticker, the real-time ticker and the unpaused
milliseconds since the epoch; the game state, the interface screen and `game_flags`; then FNV-1a hashes (64 bits):
`h` of everything, `c` the camera (eye position, orientation) and `level_time`, `p` the party, `l` the living
characters (and their count), `o` the other objects (and their count). The hashes read fields by member, never
pointers (heap addresses differ between runs): for characters the handle, type, name, position, orientation, HP, AP,
flags, layer, move serial, AI mode, sub-mode, target and travel point, velocity, speed and object flags; for the other
objects (effects, items, projectiles) the handle, type, position, orientation and flags. A line is written at each
frame boundary, so frame N's line is the state after frame N-1 ran. A full dump (`D` lines, floats as `%.9g`, which
round-trips a float exactly) follows every `StateTraceEvery`-th line.

Since 2026-12-13 the line ends with six more hashes and the camera hash covers more: see
[the widened trace](#the-widened-trace-2026-12-13).

Size and cost (**Observed**): 1.3 MB for 6,000 frames with dumps every 60 frames, 3.2 MB with `StateTraceRand`. The
6,000-frame runs took about 13 s of wall time including the load, with the trace on; 12,000 frames took 22 s, under
2 ms per frame for everything (game, rendering, trace). So the trace costs at most about 2 ms of a 16.7 ms frame;
its share alone was not measured (**Unknown**).

## The sources of nondeterminism, and what was done

| Source | Where | Handled |
|---|---|---|
| The seed from the clock | `os_seed_random(-1)` in GameInit (`game/summoner.cpp`) | `FixedSeed`, and the epoch seeds again |
| Random numbers drawn before the load | the main menu runs for a wall-time number of frames | the epoch reseeds at the load |
| The frame time | `FrameDone` measured `timer_get(1000000)` (`vsdk/frametime.cpp`); every system moves by `reported_frametime` and the tickers by its milliseconds | `FixedFrameTime`: the frame takes exactly T, no measurement, no limiter, no clamps; the tickers get T's milliseconds with the fraction carried |
| The loading screen's frames | `LoadingScreenDraw` calls `FrameDone` from the progress callback, which fires every 100 ms of `timer_get` | they advance nothing in this mode |
| `timer_get` in game code | key event times and `key_down_time` (the camera keys), the progress callback; profiling elsewhere (AI, pathfinding, avoidance: results discarded or only summed into `ai_prof_*`) | the virtual clock: `timer_get` returns it (`vsdk/timer.cpp`); it moves T per game frame |
| The cutscene clock | `timeGetTime() - sequence_start_time` in `game/unnamed_cutscene_0x434900.cpp` and the camera sampler (`unnamed_cutscene_camera_0x493e50.cpp`) | `timeGetTime` there is the virtual clock in this mode (a macro under `FIXED_BUILD`) |
| The animated textures' clock (2026-12-18) | `bm_get_current_frame` (`vsdk/bmpman.cpp`) picks a frame from the absolute value of `milliseconds_unpaused`, which counts from the program's start, menu included: water and effect glows showed another frame in each run, 12% of the pixels on `walk-masad`, under identical state and renderer traces | the epoch sets it to 0; the trace prints it relative to the epoch, so state traces read as before |
| Key message latency | `key_msg_handler`: `timeGetTime() - GetMessageTime()` subtracted from the key's time | 0 in this mode |
| Agent commands timed by `Sleep` | `wait`, `click`, `key`, `postkey`, `drag` on the agent thread, landing on whatever frame was running | frame mode (above) |
| Posted window messages | `postkey` landed at the next message pump, wherever that was | sent on the game thread at the frame boundary |
| A footstep's pitch | `Character::play_footstep` draws `frand_range` only if the sound got a voice, which depends on which sounds have ended in real time | found with `StateTraceRand` (an extra `rand` from `play_footstep` at frame 3,946 in one run of four); in this mode the `rand` is drawn either way (`game/living_entity.cpp`) |
| Losing the focus | `PollInputEvents` waits and pumps messages mid-frame while the window is in the background | the window counts as in front in this mode |
| The speed key | `poll_hotkeys` (a host thread) sets `frametime_divisor` at any moment | not applied in this mode |
| `rand` on other threads | the C runtime keeps one `rand` state per thread | kept so: the 64-bit build's own `rand` (`modern/repro.cpp`, the C runtime's algorithm, one state per thread starting at 1) also lets the trace read the game thread's state; the trace counts the game thread's calls only. No other thread of the game calls `rand` (**Inferred** from the sources: the sound timer callback and the host's threads do not) |
| Real mouse and keyboard | the real cursor until the agent's first `move`; a real key or click; `key_flush` on focus changes | after `loadsave` the agent's cursor stands in. Real input during a run is not blocked: do not touch the machine (**Inferred**) |
| Autosave | `[Experimental] Autosave` saves on game time | `repro-run` turns it off (a save writes no game state, **Inferred**, but it renders a thumbnail frame) |
| Intro movies | frame mode waits for a frame boundary, and a movie runs inside one | `repro-run` sets `[Game] SkipIntroMovies=1` |
| `time(NULL)` | `characterinfo.cpp` (a console command's report), the build stamp expiry | not game state |
| Other clock reads | the CPU speed test and system report (`vsdk/unnamed_os_0x530b90.cpp`), the crash handler's time stamp | not game state |
| Music | `music_is_playing` asks the sound system (real time) | it only decides whether to start a track; no random number, no game state (**Inferred** from `gamesound.cpp`) |
| Pointer-ordered iteration, uninitialised reads | the pathfinding goal fields (219 uninitialised reads in the Rust check run) | not seen to matter: no divergence was left to explain (**Unknown** whether they can) |

## The proof runs (Observed, 2026-12-12)

The 64-bit experimental clang build of this work, copied into the 64-bit test folder as
`Sum-exp-clang-x64-repro.exe`, `FixedSeed=12345`, `FixedFrameTime=1/60`, dumps every 60 frames.

| Run | Result |
|---|---|
| Undead Rider (`04-undead-rider.sav`, `tools/repro/undead-rider.txt`: no input, 6,000 frames; the intro cutscene is frames 2-723, then the fight), before the footstep fix | the first pair diverged at frame 4,215, a pair with a paced run at 3,946: one `rand` call more in one run, then the characters about 10 frames later (Bone Servant 2 0.02 units apart) |
| the same, with `StateTraceRand` | the extra call: `frand_range` < `Character::play_footstep` < `Character::update_footsteps` (the sound got a voice in one run only) |
| after the fix: four runs at full speed | **identical, 6,000 frames** (each pair with the first run). Flece falls between frames 4,200 and 4,800, Rosalind between 4,800 and 5,400, Joseph before 6,000 |
| a paced run (`FixedFramePace=1`, 102 s of wall time against 13 s) | identical to the full-speed runs, 6,000 frames |
| `--before "wait 40000"` (2,400 more menu frames before the load) | identical, 6,000 frames |
| two runs of 12,000 frames | identical, 12,000 frames (the party is dead before frame 6,000; the rest is the level without it) |
| Walk (`01-barbarian-fighter.sav`, `tools/repro/walk-masad.txt`): two clicks walk Joseph along the grass toward the bridge (frames 800, 1,200), which reaches the trigger of the Barbarian Fighter's intro (frames 1,248-2,900), then the fight with a camera turn (`postkey Right 60` at 3,000); 4,800 frames | **identical, 4,800 frames** (two runs); Joseph's HP 128 to 94 |
| Negative control: `FixedSeed=54321` against 12345, Undead Rider | first divergent frame **1** (the `rand` state only), first state difference at frame **2** (the living characters); at the dump of frame 60 five characters' positions differ |
| Negative control: the walk's first click at frame 801 instead of 800 | first divergent frame **801** (the camera; the cursor moved a frame later), then Joseph's position, orientation, travel point and velocity at the dump of frame 840 |
| The `--rust` build against the C++ build, both scenarios | **identical**: 6,000 and 4,800 frames |

Each run of 6,000 frames took about 13 s of wall time at full speed, of which the load is about 2 s (**Observed**,
`repro-run`'s timing).

Rerun by the lead after the merge into main, the same evening (**Observed**): the player build twice on the Undead
Rider scenario, identical over 6,000 frames (14.0 s and 13.4 s of wall time); the player build against the `--rust`
build on the walk, identical over 4,800 frames.

## The widened trace (2026-12-13)

Done for the parallel Rust ports of 2026-12-13 (`game/combat.cpp`, the Undead Rider AI
`game/unnamed_ghost_rider_0x4b9e70.cpp`, `game/unnamed_camera_0x4778b0.cpp`, `vsdk/matrix.cpp`,
`game/level_script_khosani_lab.cpp`): before, a divergence in those systems showed up only once it moved a character
or the camera. Code: `src/decomp/modern/repro.cpp` (`hash_ai`, `hash_combat`, `hash_status`, `hash_spells`,
`hash_inventory`, `hash_story`, `hash_level`, `hash_camera_ext`, `dump_ai`, `dump_world`).

The frame line gains six hashes, all also in `h`:

```
F ... o <objects> <count> a <ai> k <combat> x <effects> i <inventory> g <story> v <level>
```

| Part | What it hashes (every living character unless noted) |
|---|---|
| `a` AI | the AI record: mode, sub-mode, previous and pending modes, combat style, priority, flags, target, previous target, mode target, attack point, approach point, attack range, cast point, wander radius, current goal, emerge move, disable time, path state (started, step, flags, start point), the eleven AI timers, the five goal slots (type, flags, id, time, priority, point, layer, spell, target, argument) and the eight attack slots |
| `k` combat | the `living_combat` record (target, timer, state, move, chain fields, attack turn, anim, skills, hits, flinch anim, position modifier, cooldown, backstab), and level, XP, team, base HP and AP |
| `x` effects | the 18 status slots (kind, time left, effect, source, spell or item type, tick timer, value) and the AP timer; once per frame the spell missiles, the used spell effect records, the cast-effect tracks, the spell cooldowns and the 108 global spell timers |
| `i` inventory | gold, the party inventory (count, item type, charges per entry) and each party member's ten equipment slots |
| `g` story | the save's per-level blocks (flag bits, automap bits, ints, floats) and visit counts of all 51 levels, the conversation bits, the quest flags, the door bits, the level item list, the map labels; `cur_level_index`, the joined flags, `level_script_event_active`, the exit block flags, `game_frozen` |
| `v` level | the level's script objects (end mode, action, actions, handle, suspended, hidden, trigger level, timer), the triggers' flags, every door (state, timer, lock, orientation and centre of its level object) and every level object's flags (shown / hidden) |
| `c` camera (widened) | besides the eye and `level_time`: mode, previous mode, flags, state stack depth, whether a sequence runs, look-at point, orient mode, yaw, zoom, elevation, fov, distance, look height, eye offsets, saved zooms, follow eye and orientation, view position and orientation, heights, eye velocity, history index and count, auto-view timer, enemy-near flag, input rates |

A `GameTimer` holds the ticker value at which it expires; the trace takes the time left (value minus the ticker), so a
timer set before the epoch hashes the same in every run. Pointers are never hashed: items as their type index,
characters as handles.

The full dump (`D` lines, every `StateTraceEvery` frames) adds: `A <handle>` per character (the AI and combat record,
stats, active status slots, equipment), `M` (spells), `I` (inventory), `S` (story: the current level's flag bytes, ints
and floats, a hash per level, the quest flag bytes), `P <index>` per script object, `V` (triggers, doors, a hash of the
level objects' flags) and `C` (the camera). `trace-diff` names the part, the record and the field, for example
`AI and combat of character 122011: combat: ... | ...`.

**Not read** (**Inferred** to show up through the hashes above, one frame or more later): the per-boss records in the
boss units (the Undead Rider's `ghost` state with its think and target timers, Pyrul's), the level scripts' own
variables (the Khosani lab's puzzle grid, flippers and timer), the music, the interface, the AI groups.

**Cost** (**Observed**, `# cost` comment lines that the trace now writes every 600 frames, wall time of the trace
code alone): mean 57 to 76 µs per frame with a dump every 60 frames on the new scenarios, up to 102 µs while five
other agents were building on the same machine; the largest single frame (a dump) 0.9 to 4 ms. Under 1 % of a
16.7 ms frame. A trace with dumps every 60 frames is 1.7 MB for 3,600 frames of the Undead Rider, 2.7 MB for 5,400
frames of the golem fight and 12.1 MB for 13,800 frames of the Khosani lab (about 30 characters and 200 script
objects); without dumps (`--every 0`) the lab's is 3.7 MB.

`repro-run` has `--log FILE` (the agent's whole answer to the scenario) since the same day.

### The new scenarios (2026-12-13)

Planned in frame mode with captures of the 2560x1440 test window (clicks are capture pixels). Each is one fresh process
per run, as `repro-run` does.

| Scenario | Save | What happens (frames at 1/60 s) | Units reached |
|---|---|---|---|
| `tools/repro/khosani-lab.txt`, 13,800 frames | `08-giant-salamanka.sav` | three clicks (600, 800, 1,000) walk Joseph down the ledge into `$salstart`, which starts the Giant Salamanka intro (about 1,050-2,800); the fight; `summon 38` (a golem) at 3,300; `npchp 0.6` at 4,800 (the stage 2 cutscene), `npchp 0.3` at 8,400 (stage 3), `npckill` at 11,400 (the death cutscene, then the Ring of Fire reward, `got_ring_of_fire` = 1); at 13,200 `callstr 4f95a0 puzzle-flippers31`, the level's use hook with a beam puzzle flipper (the story hash changes at frame 13,201) | the Khosani lab script every frame (`ls_khosanilab_frame`, the room intros, the salamanka fight, the cutscene ends, the use hook and puzzle), combat, matrix, the camera |
| `tools/repro/camera-rider.txt`, 3,600 frames | `04-undead-rider.sav` | the intro cutscene (2-723: the cutscene camera), then `postkey` Left 90 frames at 900, Right 180 at 1,200, Up 60 at 1,500, Down 150 at 1,800, Up 120 at 2,100, Right 120 at 2,400, Down 60 at 2,700; a camera sequence runs again around frame 2,520 | the camera (turn, zoom, its clamps, sequences), the Undead Rider AI, combat, matrix |
| `tools/repro/combat-golems.txt`, 5,400 frames | `02-iron-golem.sav` | a click on the Iron Golem (300) walks Joseph and Flece into the intro trigger; a click attacks a Broken Brass Golem (1,800); `summon 38` (2,400); `firewall 2 4` by Joseph (3,000) and `firewall 1 3 summon` (3,600). The Iron Golem falls between 3,000 and 3,600, Joseph and Flece before 4,800 | combat (hits, misses, damage, deaths), spells (walls of fire), a summon, matrix, the camera |

The camera keys act (**Observed**): the same save with no keys diverges from the scenario at frame 901, the first
frame after the first `postkey`. `npchp` and `npckill` are harness shortcuts (they set HP through
`character_add_hp`); they make the stage cutscenes come at fixed frames, which is what a repeatable run needs, and
prove nothing about the game.

### The proof runs (Observed, 2026-12-13)

The 64-bit experimental clang build of this work, copied into the test folder as `Sum-exp-clang-x64-r1test.exe`,
`FixedSeed=12345`, `FixedFrameTime=1/60`, dumps every 60 frames.

| Run | Result |
|---|---|
| `khosani-lab.txt`, two runs | **identical, 13,800 frames** (18.1 s and 22.9 s of wall time) |
| `camera-rider.txt`, two runs | **identical, 3,600 frames** (7.4 s, 9.5 s) |
| `combat-golems.txt`, two runs | **identical, 5,400 frames** (10.5 s, 13.2 s) |
| `khosani-lab.txt` with `--every 0` against a run with dumps | identical, 13,800 frames (the dumps change nothing) |
| the `--rust` build of the same source (the two Rust modules then in `main`: the pathfinding geometry and search) against the first plain run, each scenario | **identical**: 13,800, 3,600 and 5,400 frames |
| `undead-rider.txt` (the old scenario) with the widened trace, two runs over the first 1,800 frames | identical, 1,800 frames |

### Negative controls per module (Observed, 2026-12-13)

For each unit, a one-line change in a scratch build (built, copied as `Sum-exp-clang-x64-r1neg-<unit>.exe`, the source
reverted at once; never committed), run on a scenario that reaches it and compared with the first plain run:

| Unit | The change | Scenario | First divergent frame | What `trace-diff` showed |
|---|---|---|---|---|
| `game/combat.cpp` | `get_protection`, the armoured branch: `c->level * 0.01f` to `0.02f` | `combat-golems` | **2,228** | party and living characters; at the dump of 2,280 Flece's HP 197 against 198 |
| `game/unnamed_ghost_rider_0x4b9e70.cpp` | `ghost_choose_attack`, stage 1: `ghost_timer2_set_random(20000, 30000)` to `(10000, 30000)` | `camera-rider` | **2,265** | the rand state and the AI part first (the rider re-picked its target sooner); at 2,280 Joseph's position and velocity, combat state and AI timers of four characters |
| `game/unnamed_camera_0x4778b0.cpp` | `apply_input_deltas`: the turn time at elevation 4 and above, `7.5f` to `8.0f` | `camera-rider` | **2** | the camera part: yaw -1.1430819 against -1.14133668 at frame 60 (the camera turns from the start of the intro) |
| `vsdk/matrix.cpp` | `matrix::set_from_forward`: `rvec.y = 0.0f` to `0.001f` | `combat-golems` | **2** | the camera part: the camera's orientation (`eyeorient`) |
| `game/level_script_khosani_lab.cpp` | `ls_khosanilab_salamanka_fight`: the `$salstart` radius `4.0f` to `5.0f` | `khosani-lab` | **834** | everything at once: the intro starts earlier (game flags, camera, the Salamanka and the party, AI, the story flags, the level's doors and script objects); 42 entries at the dump of 840 |

A first camera control, the turn time below elevation 4 (`6.0f` to `6.5f`), gave **identical** traces: the Undead
Rider's camera sits at elevation 7, so that branch never ran. It is the reason the table's change is the other branch;
a change in code a scenario does not run cannot be seen. The five scenarios were not checked for function coverage;
parts of the units are **Inferred** not to run in them (the camera's glide mode and the world map clamps, the lab's
other rooms, which the party never enters, most of the beam puzzle; **Unknown** whether the Undead Rider reaches its
stages 2 and 3 within 3,600 or 6,000 frames).

*Added later on 2026-12-13:* function coverage was then measured with the `--rust` build's counters
([the coverage scenarios](#the-coverage-scenarios-2026-12-13)). In `undead-rider` the rider does reach stage 2 (the
Ghost-Dismount cutscene ran: `ghost_dismount` and `ghost_set_foot_anims` called once, **Observed**), but not stage 3.

### The coverage scenarios (2026-12-13)

Seven more scenarios, written to reach the Rust round-1 functions the first five never ran (the ledger and the
results: `src/rust/notes/coverage.md`). Each was run twice on the plain 64-bit player build, once on `--rust` and once
on `--rust-check`: **identical** in every pair (**Observed**). They use harness and developer commands where the game
would need long play, so they prove the Rust port equal to the C++, not how the game gets there.

| Scenario | Save | Frames | What it does |
|---|---|---|---|
| `rider-stages.txt` | `04-undead-rider.sav` | 4,800 | `npchp 0.6 Ghost Rider` (the Ghost-Dismount cutscene), `npchp 0.25`, `npckill` (Ghost-Escape) |
| `rider-console.txt` | `04-undead-rider.sav` | 3,600 | the rider's four console commands through `[ConsoleKeys]` (`#ini` lines): combat, unlink, stages 2, 1, 3, solo |
| `combat-skills.txt` | `02-iron-golem.sav` | 4,200 | combat-golems' start, then kick, trip, double attack (refused), push through `character_use_skill` (`callt 429410 SKILL 0 0`, the x64 call with the skill as the first argument) with `max_skills` on, a summon and walls of fire |
| `combat-phoenix.txt` | `09-phoenix-rider.sav` | 6,000 | no input: the Phoenix Rider's fire arrows (the ranged combat path) |
| `combat-serpent.txt` | `11-serpent-rider.sav` | 6,000 | no input: the Serpent Rider's whip moves |
| `camera-modes.txt` | `playthrough/pt-03-lenele-arrival.sav` | 3,000 | F12 twice, `slew` on and off with Ctrl and mouse moves, `exitto lenele1aa lenele1aa 1` (a level change inside a run), `navgoto $apc073` |
| `khosani-rooms.txt` | `playthrough/pt-11-khosani-lab-arrival.sav` | 4,200 | every room trigger of the lab by `navgoto` and `npckill` (flags read after each), the pylons, two runes out of order, the 32 flippers through the use hook |

Two things learned for writing scenarios (**Observed**): a level change by `exitto` inside a run repeats like the rest
(`camera-modes`); and `#` inside a word used to start a comment in `repro-run` (fixed: `npckill Iron Golem#1` reached
the game as `npckill Iron Golem`).


### The round-2 reach scenarios (2026-12-13, night)

For round 2 of the Rust port the reach of the five units being ported was measured with clang's source-based coverage
on the plain C++ build (`link-build.mjs --profile-units`, [Tools](../tools.md)), per function and per branch, over the
12 scenarios above and seven new ones written for the functions they never ran (results per function:
`src/rust/notes/reach.md`). Each new scenario was run on the profiled build and on the plain build of the same
source: **identical** in all seven pairs (**Observed**), so each repeats and the instrumentation changes nothing the
trace sees.

| Scenario | Save | Frames | What it does |
|---|---|---|---|
| `phoenix-console.txt` | `09-phoenix-rider.sav` | 14,400 | the Phoenix Rider's four console commands through `[ConsoleKeys]`: combat, unlink, forced stages 2, 1, 3, solo, stage 1 again; after each stage change `npcgoto` puts the party next to the rider (the end moves and the reposition) |
| `phoenix-stages.txt` | `09-phoenix-rider.sav` | 9,000 | `npchp 0.6`, `npchp 0.25`, `npckill` twice: the dismount request and the rebirth |
| `inventory-shop.txt` | `playthrough/pt-03-lenele-arrival.sav` | 3,600 | `add_gold` through `[ConsoleKeys]`, `npcgoto` and `talkto` the Apothecary, his topic "Buy Potions" opens the shop: sell, three buys, the category buttons; `useitem` twice; the inventory screen and its categories; `goldpile`; a cursor move and two clicks in the street (planned as a hover and a walk-and-talk; neither showed in the counts) |
| `screens-journal.txt` | `playthrough/pt-03-lenele-arrival.sav` | 1,800 | the Quest Journal and a quest, the Character screen, the Skills screen with two tabs and a skill's tooltip |
| `stealth-skills.txt` | `playthrough/pt-04-sewer-flece-joined.sav` | 1,600 | Flece selected by her portrait, `max_skills`, Hide and Sneak through `character_use_skill` (`callt 429410`) |
| `palace-disguise.txt` | `playthrough/pt-05-palace-ring-of-darkness.sav` | 3,600 | no input (the servant disguise test every frame) |
| `ikaemos-hover.txt` | `10-ikaemos-priest-king.sav` | 3,600 | no input (the hover tint runs, Observed; Inferred: the agent's cursor rests over a character at times) |

Found on the way (**Observed**): the frame mode's clicks work in the shop, inventory and dialogue screens; the
`dlg` command's topic positions are in 1024x768 interface coordinates, not capture pixels (capture x = 160 + x * 960 /
1024, y = y * 720 / 768 in the 2560x1440 window: Inferred from the layout, checked with one click); a survey of 16 boss saves and 8 playthrough saves with no
input reached only the last two scenarios' functions. `inventory-shop` and `screens-journal` press `I` and click
interface buttons, so they assume the test folder's key bindings and window size (2560x1440).


## What is left

- **Other scenarios.** Two scenarios were run (five since 2026-12-13). *Updated 2026-12-21: `tools/repro/` holds 427 scenario
  files (counted), written in the Rust port's rounds; levels, spells, summons, conversations, shops, the menu screens and the
  world map are among them (the round sections of [Rust port](rust-port.md)).* Other levels, spells, summons, conversations, shops and the world map
  were not; each may hold another source like the footstep's (sound results feeding `rand` or game state). The tool
  to find one is there: `StateTraceRand` and a dump window at the divergent frame (**Unknown** how many are left).
- **A second load in the same process is not a fresh start.** A `loadsave` in a running level went another way than
  the same scenario from a fresh start (**Observed** once, Joseph at another point by frame 1,980). `repro-run` starts
  a fresh process for every run; scenarios should too.
- **The 32-bit builds.** The VC6 fixed build has the keys (seed, frame time, virtual clock, the epoch through the Load
  screen), but no trace, no frame mode and no readable `rand` state; the 32-bit clang build has frame mode and the
  trace, but the C runtime's `rand` (the trace shows 0). Not built or run with this work (**Inferred** to work as far as they go).
- **Movies during a run.** The scenarios skip the intro movies; no scenario played a movie (a Bink cutscene) mid-run.
  The loading screen does not advance the game in this mode, a movie's frames were not checked (**Unknown**).
- **The trace covers characters, objects and the camera.** *Corrected 2026-12-13: widened, see [the widened
  trace](#the-widened-trace-2026-12-13); what it still leaves out is listed there.* Before that: not spells as such (a spell in flight that is an object is
  hashed as one; spell state held in characters, such as durations, is not), the AI's goal lists, the boss AI records, spells in
  flight that are not objects, the inventory, story flags or the interface. A divergence that starts there shows
  up in the trace only when it reaches a character (**Inferred**); widen `trace_frame` if a case needs it.
  *Updated 2026-12-21: "the interface" no longer holds: the screen trace (`[Debug] ScreenTrace=1`,
  `modern/screen_trace.cpp`, round 5, 2026-12-15; format 4 since round 9) hashes the interface state and its 2D draws each
  frame, in its own file beside the trace ([tools](../tools.md); **Observed** in the source tree).*
- **Clicks are window pixels.** A scenario's clicks are capture pixels of the window it was planned in (2560x1440 for
  `walk-masad.txt`); another window size or field of view puts them elsewhere.
- **Uninitialised reads** (the pathfinding goal fields) and heap-address order were not seen to matter, but nothing
  rules them out (**Unknown**).
  *Corrected 2026-12-21: later rounds found never-written reads that do matter. Round 5's seven differing scenarios (of 109)
  came from two of them (Inferred from the round notes: the never-written quaternion of `blend_bone_keys` and conversation's
  `side.y`, the two that `SETTLE_UNINIT` lists first), and round 6's one real difference
  from one in round 2's pathfinding; the Rust builds settle such reads, and the settled reference build
  (`--define SETTLE_UNINIT`) does the same in C++, so compare against that build, not plain ([Rust port](rust-port.md),
  rounds 5 and 6; [tools](../tools.md)). Heap-address order: still **Unknown**.*

## Files

- `src/decomp/experimental/repro.cpp`: `FixedSeed`, `FixedFrameTime`, `FixedFramePace`, the virtual clock, the epoch.
- `src/decomp/modern/repro.cpp`: `rand` / `srand`, the trace, the frame hook.
- `src/decomp/modern/agent.cpp`: frame mode, `loadsave`, `frame`, `postkeydown` / `postkeyup`.
- *Added 2026-12-21:* the harness in Rust (`RUST_HARNESS`, round 6, 2026-12-16): `src/rust/pathfinding/src/harness.rs` and
  `src/rust/pathfinding/src/harness/`, glue `src/decomp/modern/rust_harness.cpp`; `[Debug] RustHarness=0|1|2` picks the
  side (1, the Rust, is the default under `--rust` since 2026-12-17; [tools](../tools.md)).
- Hooks under `FIXED_BUILD`: `FrameDone` (`vsdk/frametime.cpp`), `timer_get` (`vsdk/timer.cpp`), `key_msg_handler`
  (`vsdk/unnamed_key_0x5093a0.cpp`), `GameTick` (`game/unnamed_gameseq_0x401000.cpp`), GameInit's seed
  (`game/summoner.cpp`), `saveload_load_selected` (`game/new_saveload.cpp`), the cutscene clock (the two cutscene
  files), `Character::play_footstep` (`game/living_entity.cpp`).
- `tools/repro-run.mjs`, `tools/trace-diff.mjs`, `tools/repro/undead-rider.txt`, `tools/repro/walk-masad.txt`, and since
  2026-12-13 `tools/repro/khosani-lab.txt`, `tools/repro/camera-rider.txt`, `tools/repro/combat-golems.txt`, the seven
  coverage scenarios of round 1 and the seven reach scenarios of round 2 (above).
