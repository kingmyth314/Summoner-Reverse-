# Round 7 of the Rust port: plan (2026-12-16) and results (2026-12-17)

Drafted on 2026-12-16 at the owner's request, after round 6
([Parallel round 6](../../../docs/future/rust-port.md#parallel-round-6-2026-12-16)), and revised the same day after a
review with the advisor. It is the first round of wave A in
[round6-plan.md](round6-plan.md#the-rounds-after-round-6-inferred-no-dates). Launched 2026-12-16 19:44 with 12 agents after the owner's go;
the results are at the end ([Results](#results-observed-2026-12-17)).

Sources of the counts:
- Function counts, reach and the never-reached reasons are from round 6's reach survey ([reach-r6.md](reach-r6.md)),
  Observed on the C++ build at e26a2fb.
  - It counts the functions clang emits in each unit, so a function not compiled into the x64 exe is not in it.
  - Its reasons for never-reached functions come from a name scan of the source (Inferred, as the survey says).
- "Beyond load" means called more often than in a bare load-and-exit run.

Everything else is **Inferred**.

**Owner's answers (2026-12-16):**
- go for round 7;
- the allocators: the recommendation is accepted (they stay in C++ unless lane 5's measurement is clean);
- retirement: the lane only measures and builds; removing a module's C++ from the normal build stays the owner's
  decision, module by module.

**Launch order, changed by the lead at launch.** The agents start right after the prep commit, not after all of step
0. Steps 0.3 to 0.5 run alongside them:
- the lead does the spike rebase (0.3) in its own worktree; the porters' builds do not depend on it;
- the scenario writer takes the two broken scenarios (0.2) and the two new ones (0.4) as its first targets;
- the game agent does the reach update (0.5) first, as in round 6.

This saves about three hours. The cost: the widget and file lanes wait for the options and save scenarios before their
scenario acceptance.

## What round 6 left (Observed, 2026-12-16)

- **Not done:**
  - the spike rebase (step 0.6), so Rust still does not build the exe as the entry point on `main`;
  - the dual calls the porters asked for: ls_core's six getters and setters on pt-03, and ls_common's 0x4ddc60.
- **Scenarios:**
  - `writer-ls-console` crashes on every build but plain. The Inferred cause is a door name that does not exist in that
    level, so the original reads a NULL `lobj`.
  - `writer-ls-lpalaceint-sneak` crashes on every build, plain included.
  - `save_check-load` needs a save made by another run, so the batch cannot run it.
- **Speed:** the agents' work took 2 h 50 min (06:44-09:33). The 176 scenarios on three builds took 2 h 35 min on two
  game slots, after the agents, not alongside them (09:33-12:09). The game is still the bottleneck.
- **What is left today:** 3,195 functions carry no Rust define. That is the survey's 3,754, less round 6's level
  scripts (531) and its two screens (`new_playmenu` 16, `new_help` 12).

| Area | Functions | Reached in the survey | Never | Planned for |
|---|---|---|---|---|
| The rest | 215 | 119 | 96 | **round 7** |
| Files, OS, input | 421 | 248 | 173 | **round 7** |
| Interface | 1,085 | 489 | 596 | the widgets in **round 7**, the screens in rounds 8-9 |
| Rendering | 634 | 447 | 187 | wave C |
| Sound | 203 | 144 | 59 | wave D |
| Script editor | 125 | 4 | 121 | wave B |
| Multiplayer | 512 | 10 | 502 | stubbed |

On top of these come `modern/` (16 host units with no Rust define, the Vulkan renderer among them),
`src/decomp/experimental` and SummonerFix.

**A correction to round 6's outlook.** Round 6's plan estimated "about eleven more porting rounds (7 to 17)". That came
from counting the `// 0x...` address comments, about 5,070. The comments include static-initialiser and `atexit`
registrations, and mentions inside functions:
- the script editor has 633 address comments, but about 122 functions (Observed: about 200 of the comments are
  `static init` / `atexit` lines), and the survey counts 125;
- the survey's count is the one to plan by.

Without multiplayer, about 2,680 functions are left before round 7, and about 1,900 after it. At round 7's pace that
is three or four more porting rounds for the game and engine, then the host and the Vulkan renderer. The wave table in
round6-plan.md is kept as written and gets this correction at round 7's results.

## Round 7: the scope

**52 units, 782 functions:**
- **"The rest":** 199 functions (215, less `summoner.cpp`).
- **Files, OS and input:** 409 functions (421, less the exception handler and the movie unit).
- **The widget layer of the interface:** 174 functions. These are gadget, button, element, manager, static, slider,
  progress, checkbox, input box and container, all in `vsdk/`. Every screen is built on them.
  - The listbox and window units (110 functions) and the screens follow in rounds 8 and 9.

**Of these, 645 are ported.** 345 of the 782 never ran in a survey scenario. The survey's reasons for them, counted for
the 52 units:
- **Not ported (137), each with its reason written in the notes:**
  - no caller in the source: 125;
  - callers only in multiplayer: 5;
  - callers only in the script editor: 7. These go with the editor in wave B.
- **Ported (208), and each gets a written class (`coverage.md`):**
  - **88: a caller runs, but the call is not made.** These are the scenario writer's targets. Each one either reaches
    class (a) or gets class (b), difftest only.
  - **120 for other reasons:** callers never reached, callers only through a table or a callback that was never
    invoked, callers only in code not measured, constructors and destructors, console commands. They are class (b)
    unless a new scenario reaches them.

| Lane | Units | Functions | Not ported | Ported | Of those, never reached |
|---|---|---|---|---|---|
| 1, gameplay | 8 | 60 | 3 | 57 | 10 |
| 2, engine | 10 | 139 | 33 | 106 | 43 |
| 3, virtual files | 3 | 142 | 26 | 116 | 30 |
| 4, files and strings | 9 | 94 | 15 | 79 | 23 |
| 5, memory and time | 7 | 84 | 18 | 66 | 15 |
| 6, input and OS | 5 | 89 | 22 | 67 | 12 |
| 7, widgets (1) | 4 | 84 | 12 | 72 | 29 |
| 8, widgets (2) | 6 | 90 | 8 | 82 | 46 |
| **All** | 52 | 782 | 137 | 645 | 208 |

Several units are almost entirely unreached:
- not reached at all: `linefile` (0 of 14), `level_complete` (0 of 10), `lfsr` (0 of 3);
- one function reached: `checkbox`, `inputbox`, `ui_container`, `bitarray`;
- three reached: `floatmath`, `bezier`;
- reached only at load: `cmdline`, `vsdk/registry.cpp`, `build_stamp`.

Their porters start from the ledger above. A unit whose ported functions are all class (b) is ported, but it is not a
retirement candidate until a scenario reaches it.

**Kept out of round 7:**
- **`game/summoner.cpp`** (16 functions): `WinMain`, the main loop and start-up. This is phase 4, Rust owning the
  frame. It comes after the spike is on `main` (step 0.3).
- **`vsdk/unnamed_exceptionhandler_0x5419a0.cpp`** (8 functions): compiled into the x64 exe, but never reached. It
  runs only when the game crashes, and the host's crash handling sits beside it. It goes with the host.
- **`vsdk/unnamed_movie_0x5172f0.cpp`** (4 functions): compiled, never reached; the 64-bit build plays movies through
  `modern/bink.cpp`. It goes with the movies in wave D.

## How lanes 3 to 6 are checked

**The problem.** Check mode runs the C++ and the Rust on the same call and compares. A file read advances a handle,
the OS unit pumps window messages, the allocator returns a block, and a timer reads the clock. Running such a call
twice is wrong, or changes the world twice.

**The template is round 5's registry port** (`registry.md`, "Check mode"). It handled exactly this:
1. the state is snapshot;
2. the Rust runs in **dry mode**: every call that would change the world goes to a recorder instead;
3. the snapshot is written back, and the C++ runs, with its own world calls recorded and then made;
4. the results and the two lists of calls are compared.

Each lane names its form of this before it ports:

| Lane | What has outside state | Check mode | Cross-exe check |
|---|---|---|---|
| 3, virtual files | file handles, positions, the pack files' memory, write buffers | snapshot of the `File` object (position, buffer) and the caller's buffer; reads in dry mode return the C++'s bytes; the Win32 file calls recorded | `FileTrace`: written files byte for byte, and the table dumps for what was read |
| 4, files and strings | the pack index, the string pool's blocks, the command line, the registry | as lane 3; the string pool by snapshot and compare of its block table | `FileTrace`; the state trace |
| 5, memory and time | the heap and pools; `QueryPerformanceCounter` and `timeGetTime` | timers: the clock read once, and both sides given the same value. Allocators: see the question below | the state trace under `FixedFrameTime` |
| 6, input and OS | the key and mouse state, window messages | snapshot of the key and mouse tables; the Win32 calls recorded, as the registry did | every harness command that sends input |

**`FileTrace`'s hooks sit inside lane 3's functions** (Observed): `modern_ft_file_open` is called in
`File::open_found` (`vsdk/unnamed_vfile_0x5128b0.cpp:1085`), `modern_ft_file_close` in `File::close` (line 1158), and
the write hook in `File::write` (`vsdk/unnamed_vfile_rw_0x525720.cpp`). The Rust ports of these functions must call
the same hooks through the glue, or `FileTrace` goes blind in the `--rust` exe. The lane is accepted only when:
- `FileTrace` gives identical logs on plain and `--rust`; and
- a planted fault in the Rust's **read** path (one wrong byte in a table read) is caught by `FileTrace`'s table dumps.

**The harness depends on lanes 5 and 6**, Observed while drafting:
- its key commands call `modern_key_mark_raw` (`modern/keys.cpp:59`), which calls `key_mark` in
  `vsdk/unnamed_key_0x5093a0.cpp`;
- its click commands call `mouse_mark_button` (`vsdk/unnamed_mouse_0x500a30.cpp:336`);
- `postkey` posts `WM_KEYDOWN`, which the same key unit handles;
- the repeatable mode's virtual clock (`FixedFrameTime`) is read in `vsdk/frametime.cpp:136` and in the key unit
  (line 343).

So a fault in these ports changes what every scenario does. They pass difftest and check mode before any scenario runs
on a build that contains them. At the merge they go in last, after the other lanes' scenarios have passed.

## Step 0: the lead, serially, before launch

1. **Round 6's reach survey goes into the repo.** Done in the drafting commit (`reach-r6.md`, `reach-r6-game.md`).
   It had stayed in the scratch folder, although round 6's page pointed to `src/rust/notes/reach.md` (round 2's
   survey).
2. **Fix the two broken scenarios, or drop them.**
   - `writer-ls-console`: a door name that exists in its level.
   - `writer-ls-lpalaceint-sneak`: find where plain crashes.
     - If a harness command reaches what a player cannot, rewrite the scenario.
     - If it is a game bug, write it up as a candidate. It goes into game-bugs.md only once confirmed in the game,
       through the real input path.
3. **The spike rebase** (round 6's step 0.6, unchanged).
   - The spike branch dates from 3dfb832, so this is a rebase and a re-proof, not a merge.
   - The re-proof: `walk-masad` on the spike exe against `--rust`, identical in every frame.
   - Then `tools/spike-build.mjs`, `src/rust/game` and `tools/addr-table.mjs` go in as a second build path beside
     `link-build`. The porters' builds do not depend on it.
   - At the merge the lead builds the round's exes both ways and compares their traces.
   - The spike worktree (`worktree-agent-a5fc515b51d9ebecb`) is removed after the rebase lands.
4. **Two scenarios the acceptance needs:**
   - the options screen, opened through the player's own keys (`new_options`: 1 of 36 reached). The widget lanes are
     accepted on it.
   - one level change with a save and a reload. Lanes 3 and 4 are accepted with `FileTrace` on it.
5. **A reach update for the round's 52 units**, on round 6's 64 queue scenarios, only if they reach any of the 345
   never-reached functions. `reach-r6-game.md` counted those scenarios for the level scripts only. This is one
   `--profile-units` build and about an hour on two game slots.

### Questions the porters settle first (each writes the answer into its notes)

- **The allocators** (`memory.cpp`, `norlsallocpool.cpp`). Every module allocates through them. Before porting, lane 5
  measures two things:
  - Does the state trace hash any pointer or block address?
  - Does a fresh block's content differ between the C++ and a Rust allocator? A new allocator probably changes what a
    never-written read finds, which adds drift against the settled build.

  **Recommendation (owner's question 2):** port the timers and `stringpool` in round 7, but keep `memory.cpp` and
  `norlsallocpool.cpp` in C++ unless both measurements are clean. If they stay, lane 5 shrinks by 33 functions.
- **The widget glue.** The widgets are a C++ class hierarchy with vtables, and no game unit derives from them
  (Observed):
  - `ui_element` → `ui_gadget` → checkbox, radio button, input box, listbox, slider and container;
  - 50 `virtual` declarations in `include/vsdk/ui/*.h`;
  - 610 references to the widget classes in 25 game units.

  The C++ screens call the widgets through their vtables, so either the vtable slots point at forwarders or the Rust
  owns the objects. This would be the largest glue yet: retire.md ranked the camera last for its glue alone. Lane 7
  writes the glue design first, before porting. If the forwarders alone come to more than about 600 lines, the lane
  stops and reports. Then "widgets first" becomes "widgets together with their first screens" in round 8.

## The agents (15 at most)

| Lane | Agents | Work | Accepted when |
|---|---|---|---|
| The rest | 2 | (1) gameplay: `gameseq`, `level_complete`, `rand_levels`, `containers`, `handleslots`, `cutscene_script`, `effectstream`, `lobj_raycast`; (2) engine: `console`, `anim_track`, `bezier`, `bitarray`, `floatmath`, `ix`, `lfsr`, `movement`, `perlin`, `vif` | difftest and mutants, check mode, scenario traces identical against the settled reference build |
| Files | 2 | (3) virtual files: `vfile`, `vfile_rw`, `vfile_array`, with `FileTrace`'s hooks; (4) `file_packfile`, `linefile`, `crc32`, `stringpool`, `cmdline`, `registry`, `summoner_cd`, `build_stamp`, `time_format` | the same; `FileTrace` identical on step 0.4's save scenario, the `save_check` scenarios and the 48-level run; a planted read fault caught by `FileTrace` |
| Memory and time | 1 | (5) `timer`, `timestamp`, `frametime`, `debug`, `debug_stubs`; `memory` and `norlsallocpool` only if the allocator question is answered clean | the same, under the rule for lanes 5 and 6 above |
| Input and OS | 1 | (6) `unnamed_input`, `key`, `mouse`, the two `os` units. Round 6's multi-instance key stays as it is | the same; every harness command that sends input gives the same result on both sides |
| Widgets | 2 | (7) `gadget`, `ui_button`, `ui_static`, `progress`, and the glue design first; (8) `ui_element`, `ui_manager`, `ui_slider`, `checkbox`, `inputbox`, `ui_container` | screen traces identical (state and draw hashes) on `ui_screens-menus` and step 0.4's options scenario; `GrTrace` identical; planted faults caught |
| Retirement | 1 | Generalises `--retire` from `khosani_lab` to a table. Measures the bar for phoenix (37 of 38 class (a)), ghost_rider (38 of 39; the one left has an empty body), combat (55 of 58; the 3 left are multiplayer only or the backstab) and camera (41 of 41, but 14 functions stay in C++ and `camera-modes` has an unexplained replay mismatch). Builds and runs the retired exes of the **first two only**, on their scenarios against the settled build | the two retired exes identical to the settled build, and a planted fault caught; a written report of the bar for all four. The normal builds stay unchanged |
| Dual calls | 1 | Round 6's requests (ls_core, ls_common), then the float functions of lanes 2 and 5 (`floatmath`, `bezier`, `perlin`, `anim_track`, `timestamp`) against Sum-orig.exe | each function's results equal to the original's, or every difference explained |
| Game agent | 1 | Step 0.5's reach update if needed, the porters' scenarios twice before the merge, and the game slots | |
| Scenario writer | 1 | Scenarios for the 88 functions whose callers run but do not make the call. The save and load screen through the player's keys (it also serves round 8). The console. The level-complete path (`level_complete`: 0 of 10 reached). The write paths of `file_packfile` and `vfile_rw` | each repeats twice on plain |

That is 12 agents (first written as 13: the harness lane became a lead step at the merge, below). The three free places go to:
- a second dual-call agent; or
- a porter whose unit turns out larger than counted.

**The harness stays C++ during the round**, as in round 6. Lanes 3, 5 and 6 port what the harness stands on: files,
the frame time, keys and clicks. If the default harness also changed in the same round, a scenario difference would
have two possible causes. So the Rust harness becomes the default under `--rust` only at the merge, after the porters'
scenarios have passed. The lead does that step, not an agent:
- run the full set under both harnesses on the merged build;
- flip the default only if every trace and agent result is byte-identical.

## Rules carried over and new

- **Carried over:**
  - round 6's common rules: the lock, worktrees, `rs_<module>_*` exports, the notes format;
  - no `rm -rf` or `Remove-Item -Recurse` on variable, glob or computed paths;
  - no push; game files are never committed;
  - no lingering watchers;
  - name every never-written read, with the define that settles it;
  - trace comparisons check lengths;
  - the `len_sq() < 9.0f` trap (ls_wolong.md, "Traps found").
- **New: the settle sites go into `SETTLE_UNINIT` in the same change.** In round 6 three sites from rounds 1-2 were
  found missing only after a scenario differed. At the merge the lead checks that every `#ifdef RUST_<module>` that
  settles a read also names `SETTLE_UNINIT`.
- **New: Rust-owned memory keeps the C++ layout.** A port that moves data or allocation into Rust keeps the C++ layout
  of every structure the C++, the harness or `peek` still reads: `#[repr(C)]`, and layout asserts in the glue header,
  as in round 3.
- **New: not-ported functions get their reason in the notes**, from the ledger above, checked by the porter (the
  survey's reasons are a name scan).
- **New: lanes 5 and 6 go to scenarios last** (see "How lanes 3 to 6 are checked").

## Expected time (Inferred)

About 8 hours from launch to verified, plus step 0:
- **Step 0:** about 3 hours before launch: the spike rebase, the two broken scenarios, the two new scenarios, the
  reach update.
- **The agents:** about 3 hours. Each porter has about 80 functions to port, as in round 6, but lanes 3, 5, 6 and 7
  each design their check or glue first.
- **The scenarios:** about 4.5 hours on two game slots, after the agents, as in round 6:
  - about 190 scenarios on three builds: about 2.75 hours;
  - the full set again under the Rust harness, on one build: about 1 hour;
  - the two retired exes and the dual calls: about 45 minutes.

The game slots stay the bottleneck. A third slot gained only about 10% in round 6's test, so it is not added.

## Questions for the owner

1. **The go for round 7**, with up to 15 agents as above (12 planned; first written as 13).
2. **The allocators:** recommended to keep `memory.cpp` and `norlsallocpool.cpp` in C++ unless lane 5's measurement
   is clean (see above). Agreed?
3. **Retirement:** the lane measures and builds the retired exes, but the normal `--rust` build keeps every module's
   C++. Removing a module's C++ from the normal build stays your decision, module by module, after the lane's report.
   Agreed?
4. **No new crates.** The OS and input lanes may need more features of `windows-sys`, the crate already in use. A
   feature needs no download.

## Results (Observed, 2026-12-17)

The full account is on [Parallel round 7](../../../docs/future/rust-port.md#parallel-round-7-2026-12-16). Against
this plan:
- **Ported: 551 functions, not 645.** The porters corrected the ledger: engine_misc 70, not 106 (21 more have no
  caller, by a full grep; the survey's name scan had counted callers that are not calls); mem_time 36, not 66 (the
  allocators stay C++, as agreed: the measurement was not clean); the others lost 2 to 7 each to ledger corrections
  written in their notes. game_misc 55, vfile 113, files 71, input_os 65, ui_gadget 66, ui_widgets 75.
- **Class (a): 376 of 551** ran in Rust in at least one scenario (coverage.md, "Round 7"); every one has a caught
  mutant (581 in all).
- **The scenario writer** reached 9 of the 88 "caller runs, call not made" functions. Its two broken round-6
  scenarios run now: `writer-ls-console` with a real door name, and the palace sneak as `writer-ls-lpalaceint-sneak-v2` and `-v3` (7,800 and 9,600 frames), identical on every
  build of the merged tree, which has D27235.
  `writer-ui-options` reaches no widget unit (the options screen draws its own button table), so the widget lanes'
  acceptance used the debug widget window (state 8) instead. That is code exercised through the harness, not a
  player's path.
- **The game agent's reach update:** the queue's 15 scenarios repeat on plain and newly reach 28 of the 345
  functions no survey scenario ran; 316 are still reached by nothing.
- **Dual calls against the original** (19:48-20:45): 18 functions compared on test saves; all the same except one
  call of `smooth_approach_exp` in 138, which differs only in the key-queue bytes of the agent's own keypress. Not
  reached: `hot_button_set`, `script_build_avoid_spline` (0x4ddc60), `vif_compact_particles`, `vif_emitter_update`,
  `seg2d_intersect`, `ix_sphere_polygon_edge`, `spline::eval`. `summon 47` on save 04 crashed the original twice
  (outside the hybrid; a candidate only, not a confirmed bug). files' two requests (`StringPool::Add`,
  `Crc32::update`) came after the agent had finished and were not run.
- **The harness switch:** all 185 scenarios trace-identical under the C++ and the Rust harness, so `RustHarness`
  defaults to 1 under `--rust` since 2026-12-17.
- **Time:** about 5 h 40 min from launch to verified, not 8: step 0 ran alongside the agents.

**Questions for the owner after the round:**
1. Retirement, module by module: the lane's bar says the Undead Rider (`ghost_rider`) is closest and the Phoenix
   Rider next (`set_dive_point` unreached); combat is not ready and the camera needs work. A soak and test saves are
   owed for each before any yes.
2. The 64-bit rounding class: three functions where the original keeps values on the x87 stack and the 64-bit build
   rounds them to float (`lobj_raycast_bsp`, `seg2d_intersect`, `ix_sphere_polygon_edge`). D27230-D27233 made
   other such functions round as the original under `MODERN_BUILD`.
3. The frame limiter's 35.8-minute flaw (mem_time.md): a candidate `FIXED_BUILD` fix, not applied.
