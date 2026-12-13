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
| `StateTraceRand=1` | an `R` line per frame with the callers of each `rand` call (three levels, image offsets for the exe's `.map`) |

**The epoch** is the start of a scenario: a save load, by the agent's `loadsave` or by the Load screen
(`saveload_load_selected`). There the frame counter becomes 0, the virtual clock 1 s, the seed `FixedSeed` again, the
tickers' millisecond carry 0, and the key states are flushed (`key_flush`). So what the main menu did before (how many
frames it ran and how many random numbers it drew, which depend on how long it was shown) no longer matters
(**Observed**: 2,400 extra menu frames, the same trace). The game's tickers are not reset, because live timers hold
absolute ticker values; the trace prints them relative to their values at the epoch. Without any of `FixedSeed`,
`FixedFrameTime` and `StateTrace` a load is not an epoch.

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

## What is left

- **Other scenarios.** Two scenarios were run. Other levels, spells, summons, conversations, shops and the world map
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
- **The trace covers characters, objects and the camera.** Not spells as such (a spell in flight that is an object is
  hashed as one; spell state held in characters, such as durations, is not), the AI's goal lists, the boss AI records, spells in
  flight that are not objects, the inventory, story flags or the interface. A divergence that starts there shows
  up in the trace only when it reaches a character (**Inferred**); widen `trace_frame` if a case needs it.
- **Clicks are window pixels.** A scenario's clicks are capture pixels of the window it was planned in (2560x1440 for
  `walk-masad.txt`); another window size or field of view puts them elsewhere.
- **Uninitialised reads** (the pathfinding goal fields) and heap-address order were not seen to matter, but nothing
  rules them out (**Unknown**).

## Files

- `src/decomp/experimental/repro.cpp`: `FixedSeed`, `FixedFrameTime`, `FixedFramePace`, the virtual clock, the epoch.
- `src/decomp/modern/repro.cpp`: `rand` / `srand`, the trace, the frame hook.
- `src/decomp/modern/agent.cpp`: frame mode, `loadsave`, `frame`, `postkeydown` / `postkeyup`.
- Hooks under `FIXED_BUILD`: `FrameDone` (`vsdk/frametime.cpp`), `timer_get` (`vsdk/timer.cpp`), `key_msg_handler`
  (`vsdk/unnamed_key_0x5093a0.cpp`), `GameTick` (`game/unnamed_gameseq_0x401000.cpp`), GameInit's seed
  (`game/summoner.cpp`), `saveload_load_selected` (`game/new_saveload.cpp`), the cutscene clock (the two cutscene
  files), `Character::play_footstep` (`game/living_entity.cpp`).
- `tools/repro-run.mjs`, `tools/trace-diff.mjs`, `tools/repro/undead-rider.txt`, `tools/repro/walk-masad.txt`.
