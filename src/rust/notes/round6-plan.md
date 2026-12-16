# Round 6 of the Rust port, and the rounds after it: plan (draft, 2026-12-16)

Drafted on 2026-12-16 at the owner's request, with the advisor, after round 5
([Parallel round 5](../../../docs/future/rust-port.md#parallel-round-5-2026-12-15)). **Not launched:** it waits for
the owner's go and the answers at the end. Counts are Observed on 2026-12-16 unless tagged:
- function counts are the `// 0x...` address comments in the files that carry no Rust define yet;
- line counts are whole files (`wc -l`).

Everything else is **Inferred**.

## What round 5 left (Observed, 2026-12-16)

- **Lessons from round 5:**
  - **Trace comparison.** `trace-diff` compares only the frames two traces share. Three builds crashing at different
    frames therefore count as "identical". `items-popup` did this and was first counted among the identical scenarios.
  - **The oracle drifts.** Plain and `--rust` now differ in seven scenarios, through two of the original's reads of
    never-written values: `blend_bone_keys`' quaternion and conversation's `side.y`. In round 4 they differed in none.
    Each new module moves the stack, so this will grow, and it erodes the plain-against-Rust check that retirement
    depends on.
  - **Plain-changing fixes.** No run with the fixed units reverted was made, so it is not shown that the D-numbered
    fixes alone change plain.
  - **The spike** proved the build and link side of a cargo-built exe. Rust owning the frame loop is Unknown.
  - **Game runs are the bottleneck.** The game is single-instance (`CreateMutexA` / `FindWindowA` in
    `vsdk/unnamed_os_0x530b90.cpp`), so 109 scenarios on three builds took over two hours through one game slot.
  - **Leftover watchers.** About 30 `tail`/`grep` watchers and polling loops from rounds 3-5 agents were still running
    on 2026-12-16 and had to be stopped by hand.
- **What is left (approximate):** 199 game and engine files carry no Rust define, with about 5,070 functions and
  110,500 lines (the partly ported files are not counted). The table is rough, and step 0.5 replaces it:
  - files were sorted into areas by name, so `new_pxochat`, `new_gamelist` and `new_gamecreate` (multiplayer
    screens) sit under interface, and http, ftp, eax and checkbox under "the rest";
  - the address-comment count includes thunks and static initialisers, so it is higher than the number of functions
    to port.

| Area | Files | Functions | Lines | Check today |
|---|---|---|---|---|
| Interface (`new_*` screens, HUD, inventory, listbox, window, dialogs) | 41 | 1,383 | 33,824 | the screen trace (round 5 pilot, one screen) |
| Gameplay and engine, the rest (worldmap, decals, snow, anim tracks, console, memory, timers ...) | 58 | 774 | 15,882 | the state trace, mostly |
| Rendering above the back ends (scene, levelrender, s3d, gr, bitmaps, fonts, lights, shadows) | 18 | 664 | 14,903 | none |
| Level scripts and their machinery | 41 | 619 | 14,975 | `StateTraceScripts` (round 5) |
| The script editor | 1 | 509 | 6,014 | none |
| Files, OS, input | 11 | 353 | 6,102 | at load only |
| Multiplayer | 19 | 324 | 8,298 | none; 7 of 372 functions run in single-player play |
| Sound | 6 | 222 | 3,959 | none |
| Direct3D and Glide | 3 | 165 | 4,929 | not carried over (owner) |
| OpenGL | 1 | 57 | 1,597 | none |

On top of these come the host and the renderer:
- `modern/agent.cpp` and `modern/repro.cpp`, 2,903 lines;
- the rest of `modern`, the Vulkan renderer included;
- `src/decomp/experimental`;
- SummonerFix.

## Round 6

**Owner's answers (2026-12-16):** go for round 6, with the multi-instance test first. Yes to the two C++ changes
(the settle define and the multi-instance key). Yes to downloading `ash`, `gl` and `ffmpeg-sys-next` when their
rounds come. Remove the merged worktrees after a backup: done, bundle and untracked files in
`SummonerToolchain\backups\agent-worktrees-2026-12-16`.

**Step 0 as done (Observed, 2026-12-16):**
- **0.2:** `trace-diff` now reports unequal lengths as different (`--common` keeps the old verdict).
- **0.3:** `SETTLE_UNINIT` covers every known settle site. The seven round-5 scenarios that differed are identical to
  `--rust` on it, in every frame.
- **0.4:** `[Debug] MultiInstance=1`; `walk-masad` gave the same trace solo and in two runs started together. The
  gain is only about 10% on this machine (18 s for two runs together against 10 s for one), so two game slots are
  used, not three. The round lock gives each game slot its own folder (`rebuilt-test`, `rebuilt-test2`) through
  `SUMMONER_GAME`.
- **0.1:** the reverted-fix run is running at launch; its result goes into the round's page. *Done 12:47 (the first run stopped at 07:02 under build load; rerun on one folder):* 59 of 64 identical to the old plain, the other five are stack-garbage reads (rust-port.md, "Parallel round 6").
- **Not done before launch:**
  - 0.5, the reach survey: the game agent runs it first thing in the round, as in round 5.
  - 0.6, the spike rebase: the lead does it at the merge.

### Step 0: the lead, serially, before launch

1. **Close round 5's evidence gaps.**
   - Rebuild plain with everything changed by D27213-D27232 put back to the prep commit 3dfb832: the units, and also
     `include/vsdk/geom/vfx.h` (D27230) and `modern/vk_scene_mesh.cpp` (D27228). Run the 64 scenarios that differ
     from the old plain, to show that the fixes cause every difference, as in round 4.
   - Rerun the six Phoenix scenarios on a `CI_RESULT_IDENTITY` build (today one 300-frame run).
2. **`trace-diff` reports unequal lengths as a difference** (a tools change). Before that, every comparison script
   also checks each trace's frame count against its script's last frame.
3. **A settled reference build.** This is plain plus the defines that settle the original's never-written reads. Under
   a module's Rust define, the C++ already settles each such read the same way the Rust does. Only one of them can be
   settled in a plain build today:
   - `blend_bone_keys`' quaternion: `CI_RESULT_IDENTITY` (`vsdk/character_instance.cpp`), which exists.

   These have no standalone define:
   - conversation's `side.y` (`game/conversationctl.cpp`);
   - the never-initialised value under `RUST_AI_COMBAT` (`game/unnamed_ai_combat_0x4bce60.cpp`);
   - the start quaternion and the unwritten buffer under `RUST_SKELETON`, four reads in all (`vsdk/skeleton.cpp`).

   One define, for example `SETTLE_UNINIT`, would settle all of them and every later one the porters find. It needs a
   new `#ifdef` at each site, and it needs the owner's yes, for the whole class at once. The lead lists every site
   before asking.

   Scenario comparisons are made against this build. Plain stays the oracle for check mode and the dual calls, so the
   original's behaviour is still what the Rust is held to. The settled build only keeps known garbage from hiding new
   differences. If the owner declines, comparisons stay against plain, and each difference is explained by hand, as
   in round 5.
4. **More than one game slot.** This needs:
   - a `[Debug]` key, off by default, that skips the single-instance check. The check is in an original engine unit,
     `vsdk/unnamed_os_0x530b90.cpp`, so the key goes under `MODERN_BUILD`, the strict sweep must still show 0 lost,
     and it needs the owner's yes;
   - two or three test folders, each with its own `agent\`, `savetest\` and ini;
   - a fix to `tools/agent.mjs`, which finds and stops the game by exe name (`tasklist` / `taskkill /IM`). Two folders
     with the same exe name would stop each other's games. Each folder gets its own exe name, or `agent.mjs` matches by
     process id.

   Accepted when two instances running together each give the same trace as a solo run. The lock then gets one game
   slot per folder, which should roughly halve the scenario time or better (Inferred).
5. **A reach survey of what is left,** by function, with `--profile-units` over the 48-level run and the scenarios.
   It produces a scope ledger:
   - functions that run;
   - functions with no caller (they get a written reason and are not ported);
   - multiplayer, stubbed except the 7 functions that run;
   - Direct3D and Glide, not carried over.

   The first case to settle is parse_strings' 78 functions never run in Rust in round 5, most of them the String
   class: port them, or show the 64-bit game never calls them.
6. **The inversion as a second build path.** The spike branch dates from 3dfb832. `link-build.mjs`, `Cargo.toml` and
   the object list have changed since, so this is a rebase and a re-proof, not a plain merge. The re-proof reruns
   `walk-masad` on the spike exe against `--rust`. Then `tools/spike-build.mjs`, `src/rust/game` and
   `tools/addr-table.mjs` go in as an alternate build beside `link-build`, not in its place, so the porters' builds do
   not depend on it. The lead builds the round's exes both ways at the merge and compares their traces.

### The agents (15 at most)

| Lane | Agents | Work | Accepted when |
|---|---|---|---|
| Level scripts | 7 | The machinery (`level_scripts.cpp`, `level_scripts_common.cpp`, `script_internal.cpp`; 281 functions, 7,489 lines) split over 2 porters. The 38 level files (338 functions, 7,486 lines) over 5 porters by area: Masad and Lenele; the worldmap and the random levels; Iona and Ikaemosu; the Wolong and Liangshan levels; the temples, palace, sewers, catacombs and the rest. The Khosani laboratory (round 1) is the template | difftest and mutants, check mode, `StateTraceScripts` identical on the level's own scenario, the 48-level run |
| Harness | 1 | `modern/agent.cpp` and `modern/repro.cpp` in Rust under `RUST_HARNESS`; the commands and trace format unchanged | the same C++ game gives byte-identical traces and agent results under the C++ and the Rust harness: on a subset of about ten scenarios during the round (the game slots are shared), on every scenario at the merge. The C++ harness stays the round's instrument |
| New checks | 3 | One pilot each, no porting: (1) save and table bytes, every save written and every table parsed, compared byte for byte; (2) a per-frame hash of the calls into the back end (`gr_*`: function, arguments, texture ids), the same in OpenGL and Vulkan; (3) a per-frame log of sound calls (sample, volume, position, channel) | each catches a planted fault and gives identical output on two runs and on plain against `--rust` |
| Interface | 1 | 2 to 4 screens (options, save and load, journal; the porter picks by reach) with the screen trace's state and draw hashes. Also removes the main menu pilot's patch of the widescreen wrappers' code | screen traces identical, planted faults caught in both hashes |
| Retirement pilot | 1 | Removes one fully class-(a) module's C++ from the Rust exe (camera, cutscene or `khosani_lab`): its `cpp_*` copies, its glue, and its check-mode build, behind a build flag (or on its own branch), so the normal builds keep it. The module is then checked only across two exes: the Rust exe against the settled reference build, or against plain with each difference explained if the owner declines the define | the cross-exe check (state trace against the settled reference build) identical on the module's scenarios, and a planted fault in the Rust caught there |
| Game agent | 1 | Runs the porters' scenarios twice before the merge; sets up the extra game folders with the lead | |
| Scenario writer | 1 | One scenario per level from `testsaves/playthrough` (44 saves) and the boss saves, so the level-script functions can reach class (a) | each repeats twice on plain |

That is 15. As in round 5, a dual-call agent can start after the merge, in place of a finished agent, for the
porters' float functions on Sum-orig.exe.

### Rules carried over and new

- Carried over: round 5's common rules (the lock, worktrees, `rs_<module>_*` exports, the notes format, no
  `rm -rf` or `Remove-Item -Recurse` on variable, glob or computed paths, no push, game files never committed).
- **New: no lingering watchers.** An agent stops every background command, `tail -f` and polling loop it started
  before it reports. The lead checks the process list at the merge.
- **New: name every never-written read** the porter finds, with the define that settles it, for step 0.3's
  reference build.
- **New: trace comparisons check lengths** (step 0.2).

### Expected time (Inferred)

About 4 hours from launch to verified, as in rounds 4 and 5. Step 0 is about 2 hours before launch, mostly the reach
survey and the reverted-fix run. With two or three game slots the scenario part should shorten.

### Results (2026-12-16)

The round ran 06:44-09:33, and its scenarios ran until 12:09. Results, findings and times are on
docs/future/rust-port.md, "Parallel round 6"; coverage is in `coverage.md`, "Round 6"; the modules are in
`README.md`, "Round 6". Not done: step 0.6 (the spike rebase, moved to round 7) and the dual-call agent (the
porters' requests are listed on the results page).

## The rounds after round 6 (Inferred, no dates)

Rounds 3 to 5 ported 424-559 functions each. At about 450 a round, the roughly 5,070 functions left (fewer once the
reach survey removes dead code and thunks) are about eleven more porting rounds (7 to 17), counting the host. The table groups them into waves of
several rounds each. The checks decide the order: no area is ported before its check catches a planted fault.

| Wave | Porting | Checks and structure |
|---|---|---|
| A (rounds 7-9, about 1,300 functions) | The rest of gameplay and engine (774 functions); files, OS and input (353), with the save-byte check; interface wave 1 (about 10 screens) | the Rust harness becomes the default; a retirement wave for the round 1-2 modules that meet the bar |
| B (rounds 10-13, about 1,700) | Interface wave 2 (the rest of the 41 files); the script editor (509, with the screen trace) | the inversion: cargo becomes the only build of the Rust exe |
| C (rounds 14-15, about 720) | Rendering above the back ends (664, with the `gr_*` hash); OpenGL (57) | needs the `gl` crate (owner) |
| D (round 16, about 220 plus the host) | Sound (222, with the sound log); the host's display, keys, brightness and movies; the experimental and fixed features | needs `ffmpeg-sys-next` (owner) |
| E (round 17) | The Vulkan renderer and its shaders | needs `ash` (owner); checked by captures and the `gr_*` hash against OpenGL, and a clean validation layer |
| F (after) | Phase 4: Rust owns the frame loop. Phase 3: retire the C++ from the Rust exe module by module, until no C++ is compiled into it. SummonerFix's shared crates. Then phase 5, idiomatic cleanup, module by module | each retirement needs the bar of [the phases](../../../docs/future/rust-full-port.md#the-phases) and the owner's yes |

Multiplayer stays stubbed unless the reach survey shows single-player code that runs through it.

## Questions for the owner

1. **The go for round 6**, with up to 15 agents as above.
2. **Two small C++ changes**, both 64-bit only (`MODERN_BUILD`). Neither changes how the game plays by default, and
   the shipped bytes do not change (the strict sweep checks it):
   - one define, used only for the reference build, that settles every never-written read of the original: `side.y`,
     ai_combat's value, skeleton's four reads, and later ones;
   - a `[Debug]` key that skips the single-instance check in the engine's OS unit, for parallel game runs.
3. **Crates, named now and downloaded only when their round comes:** `ash` 0.38 (Vulkan), `gl` 0.14 (OpenGL),
   `ffmpeg-sys-next` 9.0 (movies). Also any new `windows-sys` features the harness needs (no download: they are in
   the crate already fetched).
4. **Cleanup:** 69 agent worktrees from rounds 1-5 are merged into `main` and take about 13.7 GB. Remove them, keeping
   only the spike's (`worktree-agent-a5fc515b51d9ebecb`, not merged)?
