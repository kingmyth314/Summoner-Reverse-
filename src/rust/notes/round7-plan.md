# Round 7 of the Rust port: plan (draft, 2026-12-16)

Drafted on 2026-12-16 at the owner's request, after round 6
([Parallel round 6](../../../docs/future/rust-port.md#parallel-round-6-2026-12-16)). It is the first round of wave A in
[round6-plan.md](round6-plan.md#the-rounds-after-round-6-inferred-no-dates). **Not launched:** it waits for the owner's
go and the answers at the end.

Sources of the counts:
- Function counts and reach are from round 6's reach survey ([reach-r6.md](reach-r6.md)), Observed on the C++ build at
  e26a2fb. It counts the functions clang emits per unit, so thunks and static initialisers are included.
- "Beyond load" means called more often than in a bare load-and-exit run.

Everything else is **Inferred**.

## What round 6 left (Observed, 2026-12-16)

- **Not done:**
  - the spike rebase (step 0.6), so Rust still does not build the exe as the entry point on `main`;
  - the dual calls the porters asked for: ls_core's six getters and setters on pt-03, and ls_common's 0x4ddc60.
- **Scenarios:**
  - `writer-ls-console` crashes on every build but plain. The Inferred cause is a door name that does not exist in that
    level, so the original reads a NULL `lobj`.
  - `writer-ls-lpalaceint-sneak` crashes on every build, plain included.
  - `save_check-load` needs a save made by another run, so the batch cannot run it.
- **Speed:** the agents' work took 2 h 50 min. The 176 scenarios on three builds took 2 h 35 min, on two game slots.
  The game is still the bottleneck.
- **What is left:** 3,754 functions in 196 units carry no Rust define. Of these, 1,861 run in the scenarios. The table
  is reach-r6.md's own:

| Area | Units | Functions | Reached | Never | Planned for |
|---|---|---|---|---|---|
| Level scripts | 41 | 531 | 398 | 133 | done in round 6 (the survey predates the port) |
| The rest | 19 | 215 | 119 | 96 | **round 7** |
| Files, OS, input | 26 | 421 | 248 | 173 | **round 7** |
| Interface | 39 | 1,113 | 491 | 622 | widgets in **round 7**; screens in rounds 8-9, then wave B |
| Rendering | 29 | 634 | 447 | 187 | wave C |
| Sound | 7 | 203 | 144 | 59 | wave D |
| Script editor | 2 | 125 | 4 | 121 | wave B |
| Multiplayer | 33 | 512 | 10 | 502 | stubbed |

On top of these come `modern/` (16 host units with no Rust define, the Vulkan renderer among them),
`src/decomp/experimental` and SummonerFix.

## Round 7: the scope

About 780 functions in 52 units (199 + 409 + 174), all under existing checks:
- **"The rest":** 215 functions, less `summoner.cpp` (see below). It is checked by the state trace.
- **Files, OS and input:** 421 functions. They are checked by `FileTrace` (round 6's byte log of every file read and
  written), the state trace, and the harness itself (input).
- **The interface's widget layer:** about 174 functions in `vsdk/`: gadget, button, element, manager, static, slider,
  progress, checkbox, input box and container. Every screen is built on these, so they go first. They are checked by
  the screen trace's state and draw hashes, and by `GrTrace`.
  - The listbox and window units (110 functions) and the screens go in rounds 8 and 9.

That is more than any round before. Round 3, the largest so far, ported 559 functions. Round 6's seven porters each
took 72-136 minutes for about 75 functions. Here the eight porters get about 100 each, many of them short (accessors,
pools, file helpers).

**Kept out of round 7:**
- **`game/summoner.cpp`** (16 functions): `WinMain`, the main loop and start-up. This is phase 4, Rust owning the
  frame, and comes after the spike is on `main` (step 0.3).
- **`vsdk/unnamed_exceptionhandler_0x5419a0.cpp`** (8 functions, none reached): the 64-bit host replaces it. The
  porter of its lane checks whether it is even compiled into the x64 exe, and writes the reason.
- **`vsdk/unnamed_movie_0x5172f0.cpp`** (4 functions, none reached): Bink, which `modern/bink.cpp` replaces in the
  64-bit build. It goes with the movies in wave D.

## Step 0: the lead, serially, before launch

1. **Round 6's reach survey goes into the repo.** Done in the drafting commit (`reach-r6.md`, `reach-r6-game.md`).
   It had stayed in the scratch folder, although round 6's page pointed to `src/rust/notes/reach.md` (round 2's
   survey).
2. **Fix the two broken scenarios, or drop them.**
   - `writer-ls-console`: a door name that exists in its level.
   - `writer-ls-lpalaceint-sneak`: find where plain crashes. If the crash comes from the scenario (a harness command
     that reaches what a player cannot), rewrite the scenario. If it is a game bug, write it up as a candidate. It goes
     into game-bugs.md only once confirmed in the game by the real input path.
3. **The spike rebase** (round 6's step 0.6, unchanged).
   - The spike branch dates from 3dfb832, so this is a rebase and a re-proof, not a merge.
   - The re-proof: `walk-masad` on the spike exe against `--rust`, identical in every frame.
   - Then `tools/spike-build.mjs`, `src/rust/game` and `tools/addr-table.mjs` go in as a second build path beside
     `link-build`. The porters' builds do not depend on it.
   - At the merge the lead builds the round's exes both ways and compares their traces.
   - The spike worktree (`worktree-agent-a5fc515b51d9ebecb`) is removed after the rebase lands.
4. **A reach update for the round's units**, only if the new scenarios of round 6 changed them. reach-r6.md counted
   the 108 survey scenarios. The writer's 64 queue scenarios are in reach-r6-game.md, but only for the level scripts.
   One `--profile-units` build over the round's 52 units, run on the queue scenarios, closes that (about 1 hour on two
   game slots).

### Questions the porters must settle early (each writes the answer into its notes)

- **Input and the harness: answered while drafting (Observed, 2026-12-16).** The harness's input goes through the
  engine's own units:
  - its key commands call `modern_key_mark_raw` (`modern/keys.cpp:59`), which calls `key_mark` in
    `vsdk/unnamed_key_0x5093a0.cpp`;
  - its click commands call `mouse_mark_button` (`vsdk/unnamed_mouse_0x500a30.cpp:336`);
  - `postkey` posts `WM_KEYDOWN`, which the same key unit handles.

  So a fault in the Rust input changes what every scenario does. That makes the scenarios a strong check, but the
  input porter must prove the port in check mode first, before any scenario run depends on it.
- **The allocators** (`memory.cpp`, `norlsallocpool.cpp`, `stringpool.cpp`). Every module allocates through them. The
  Rust takes them over only if the layout of each pool is unchanged, so `peek` and the C++ callers still see the same
  memory. A different address of an allocated block can change the state trace even when the game plays the same
  (the trace hashes some pointers: Unknown which). The porter first finds out whether it does.
- **`vsdk/registry.cpp` and `modern/registry.cpp`.** Round 5 ported the host's registry (`RUST_REGISTRY`). The porter
  finds out which of the two the 64-bit exe compiles, and ports only what is compiled.

## The agents (15 at most)

| Lane | Agents | Work | Accepted when |
|---|---|---|---|
| The rest | 2 | (1) gameplay: `gameseq`, `level_complete`, `rand_levels`, `containers`, `handleslots`, `cutscene_script`, `effectstream`, `lobj_raycast` (60 functions); (2) engine: `console`, `anim_track`, `bezier`, `bitarray`, `floatmath`, `ix`, `lfsr`, `movement`, `perlin`, `vif` (139) | difftest and mutants, check mode, scenario traces identical against the settled reference build |
| Files | 2 | (3) virtual files: `vfile`, `vfile_rw`, `vfile_array` (142); (4) `file_packfile`, `linefile`, `crc32`, `stringpool`, `cmdline`, `registry`, `summoner_cd`, `build_stamp`, `time_format` (94) | the same, and `FileTrace` identical on the scenarios that load and save (`save_check-*`, a level change, the 48-level run) |
| Memory and time | 1 | (5) `memory`, `norlsallocpool`, `timer`, `timestamp`, `frametime`, `debug`, `debug_stubs` (84). It answers the allocator question first | the same; and if the allocators move to Rust, the soak's memory use within 5% of plain |
| Input and OS | 1 | (6) `unnamed_input`, `key`, `mouse`, the two `os` units (89). It answers the input question first. The multi-instance key of round 6 stays as it is | the same, and every harness command of `docs/tools.md` that sends input gives the same result on both sides |
| Widgets | 2 | (7) `gadget`, `ui_button`, `ui_static`, `progress` (84); (8) `ui_element`, `ui_manager`, `ui_slider`, `checkbox`, `inputbox`, `ui_container` (90). The screens of rounds 5-6 (main menu, play menu, help) are the first users | screen traces identical (state and draw hashes) on `ui_screens-menus` and the options screen; `GrTrace` identical; planted faults caught |
| Harness default | 1 | The Rust harness becomes the default under `--rust` (`RustHarness=1`). Under `--rust-check` it stays C++ with the Rust trace written beside it. It runs every scenario of the round under both | traces and agent results byte-identical on the full set |
| Retirement wave | 1 | It generalises `--retire` from `khosani_lab` to a table, and prepares the modules of rounds 1-2 that are closest to the bar: camera, ghost_rider, combat, phoenix. For each it reports which items of the bar hold. It builds each retired exe and runs the module's scenarios against the settled reference build | each retired exe identical to the settled build on the module's scenarios, and a planted fault caught. The normal builds stay unchanged. Making a retirement the default needs the owner's yes, module by module |
| Dual calls | 1 | Round 6's requests (ls_core, ls_common), then the float functions of lanes 2 and 5 (`floatmath`, `bezier`, `perlin`, `anim_track`, `timestamp`) against Sum-orig.exe | each function's results equal to the original's, or every difference explained |
| Game agent | 1 | Step 0.4's reach update (if needed), the porters' scenarios twice before the merge, and the game slots | |
| Scenario writer | 1 | Scenarios for the round's units that nothing reaches yet: the options and save/load screens through the player's own keys (they also serve rounds 8-9), the console, the level-complete path (`level_complete`: 0 of 10 reached), `file_packfile`'s and `vfile_rw`'s write paths | each repeats twice on plain |

That is 14. The 15th place is kept free for a second dual-call agent, or for a porter whose unit turns out larger than
counted.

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
  found missing only after a scenario differed. The lead checks at the merge that every `#ifdef RUST_<module>` that
  settles a read also names `SETTLE_UNINIT`.
- **New: Rust-owned memory.** A port that moves data or allocation into Rust must keep the C++ layout of every
  structure the C++, the harness or `peek` still reads (`#[repr(C)]`, layout asserts in the glue header, as in round 3).
- **New: the input and allocator lanes go to scenarios last.** Their ports pass difftest and check mode before any
  scenario runs on their build. A fault there would change every other porter's results.

## Expected time (Inferred)

About 6 hours from launch to verified:
- **Step 0:** about 3 hours before launch: the spike rebase, the two scenarios, the reach update.
- **The agents:** about 3 hours, longer than round 6 because each porter has about 100 functions.
- **The scenarios:** about 3 hours on two game slots, with about 190 scenarios on three builds. Most of that overlaps
  the agents' work.

## Questions for the owner

1. **The go for round 7**, with up to 15 agents as above.
2. **The allocators** (`memory.cpp`, `norlsallocpool.cpp`): port them in this round, if the porter shows the state
   trace does not depend on block addresses, or keep them in C++ until phase 4?
3. **Retirement:** the lane only prepares and measures. Removing a module's C++ from the normal `--rust` build stays a
   decision per module, after the lane's report. Agreed?
4. **No new crates.** The OS and input lanes may need more features of `windows-sys`, the crate already in use. A
   feature needs no download.
