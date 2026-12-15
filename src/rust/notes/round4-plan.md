# Round 4 of the Rust port: plan (draft, 2026-12-15)

Drafted with the advisor on 2026-12-15, at the owner's request. **Not launched:** the owner has not yet said go, and the
unit list below is provisional until the reach survey (step 0.4) has run. The wider plan this round sits in:
[docs/future/rust-full-port.md](../../../docs/future/rust-full-port.md).

## What round 3 taught (Observed, 2026-12-14; details in README.md, "For the next round")

- **The build lock was the main wait.** It allowed two link builds or sweeps at a time. Agents queued 20 to 70
  minutes, about 8.4 agent-hours in all (78 grants). That halved the porting rate against round 2. The lock picks
  waiters at random, polls every 15 s, and runs commands through cmd.exe (a `|` in an argument breaks it). The machine
  was not saturated by two builds.
- Exported Rust names clashed between modules (ai_combat with round 1's combat).
- Two scenarios written by porters crashed every build, plain included, and were only found at the merge.
- A worktree build writes no `.addr` without `build/hybrid-all/hybrid-addrs.txt`, and without the `.addr` every agent
  command with a Sum.exe address waits 10 s and fails. That cost the first coverage survey.
- Three trace differences seen only on source-coverage builds are still unexplained: the Phoenix Rider save from frame
  3, the Serpent Rider save at frame 464, the Tiger Rider's intro at frame 848 (one frame each on the 16-unit coverage
  build, lasting on the 29-unit one). Cause Unknown. Inferred: memory layout. Every move of data into Rust makes that
  kind of difference more likely, so it should be explained before more data moves.

## Step 0: before launch (lead)

1. **Build lock v2** (scratch, not committed): a first-in, first-out queue; four slots while porters build, two while
   the sweep and coverage builds run; the command started with an argument list, not through cmd.exe. A second
   resource, **game** (one slot), for every job that starts an exe in the test folder, so the game agent, the trace
   investigator and the dual calls cannot collide (the game is single-instance).
2. **Prep commit** with every slot (RUST_MODULES, `experimental.h`, `exp_hooks.cpp`, `lib.rs`, empty glue and `.rs`
   files), made like round 3's, pushed before launch with the owner's yes. Every exported Rust name of a module starts
   with the module's name (rule, in the brief).
3. **Worktree setup step** in the brief: copy `Summoner/Sum.exe` and `build/hybrid-all/hybrid-addrs.txt` in, check
   that the first build wrote its `.addr`.
4. **Reach survey of the candidate units** that have no reach numbers yet: avoidance, pathfinding_visibility,
   goals_doors, spells, gameplay, experience, characterinfo, skeleton, character, tentacle_beast, evil_joseph,
   cutscene, cutscene_camera. One `--profile-units` build, the 56 round-3 scenarios plus the 48-level text run, with a
   trace check against plain as round 3 did. A unit with little reach moves to a later round or gets a scenario first.
   The late bosses already have numbers (round 3's game agent): Pyrul 20 of 25 functions, Machival 23 of 27, Evil
   Urath 19 of 20, Luminar and Titus 6 each (their fights never started).

## The modules (provisional, about 19,700 lines before the survey trims it)

| # | Unit(s) | Lines (whole files) | Reach known? | Note |
|---|---|---|---|---|
| 1 | `unnamed_avoidance_0x4a6710.cpp`, `pathfinding_visibility.cpp` | 2,536 | no | the leaf candidates of the 2026-12-12 assessment; every walk goes through them (Inferred) |
| 2 | `unnamed_goals_doors_0x475180.cpp` | 1,505 | no | doors have harness commands (`doors`, `dooropen`) and the door test of 2026-11-10 |
| 3 | `spells.cpp` | 2,378 | no | float-heavy; dual calls planned for its timing functions (D27201 was one) |
| 4 | `gameplay.cpp`, `unnamed_experience_0x489930.cpp` | 1,595 | no | |
| 5 | `unnamed_pyrul_0x4b87c0.cpp`, `unnamed_machival_0x4c0c40.cpp` | 1,454 | yes (20/25, 23/27) | uses round 3's boss_ai |
| 6 | `unnamed_evil_urath_0x4c4170.cpp`, `unnamed_luminar_0x4c8d10.cpp`, `unnamed_titus_0x4c20e0.cpp` | 2,149 | yes (19/20, 6, 6) | Luminar and Titus stay class (b) unless the game agent starts their fights |
| 7 | `unnamed_tentacle_beast_0x4c6480.cpp` | 1,558 | no | the experimental grab (`EXPERIMENTAL_BUILD`) lives here: both forms must be ported |
| 8 | `unnamed_evil_joseph_0x4c3470.cpp`, `unnamed_cutscene_camera_0x493e50.cpp` | 802 | no | |
| 9 | `vsdk/skeleton.cpp`, `vsdk/character.cpp` | 1,419 | no | follow character_instance in the same chain (left out of round 3 for that reason) |
| 10 | `characterinfo.cpp` | 3,210 | no | character data with many writers: a design note first, as objects had in round 3 |
| 11 | `unnamed_cutscene_0x434900.cpp` | 1,080 | no | cutscene state is partly outside the trace; reach decides |

Line counts are whole files (`wc -l`), not code lines; round 3's 13,600 was code lines. If the survey leaves more than
about 15,000 code lines, drop module 10 first (the riskiest), then 11.

## The 15 agents

| Agents | Job | Game? |
|---|---|---|
| 11 porters | port, difftest, one mutant per function, names prefixed; any scenario they write goes to the game agent | no |
| 1 game agent | reach check of the final list against plain; fight scenarios for Luminar and Titus (saves 20, 21) and the tentacle beast; runs every porter's and the writer's scenarios on plain **before the merge**; hands the game to the lead as soon as the reach table exists | yes (game lock) |
| 1 scenario writer | console and `callt` scenarios for the gaps of round 3's 97 class-(b)-only functions and for the new units | through the game agent |
| 1 trace investigator | the three coverage-build differences (Phoenix 3, Serpent 464, Tiger 848): find the cause or prove it a measuring artefact (the coverage counters move code and data); report before the merge | yes (game lock) |
| 1 decisions agent | dual calls against Sum-orig.exe: (a) `cquat::multiply` 0x522a40, where the 64-bit build keeps `w1 * w2` in double and VC6 rounds it to float (vecquat.md), decided as D27201 was, before more modules build on vecquat; (b) a scenario that reaches D27202's changed line (path following), which round 3's 563 calls never did; (c) the dual calls of the new modules' float functions | yes (game lock) |

## Rules carried over (round 3) and new

- Carried: no `rm -rf` / `Remove-Item -Recurse` on variable, glob or computed paths; test saves only; one prep
  commit; difftest plus a caught mutant per function; Rust statics read as arrays from C++ are
  `#[repr(C, align(16))]`; a module that changes C++ behaviour under its own define says so in its notes.
- New: names prefixed per module; scenarios run on plain before the merge; game work only through the game lock;
  the `.addr` check in the worktree setup.

## Expected time (Inferred)

Round 3: about 2.5 hours from launch to verified for 13,600 code lines, half of the porting time lost to the build
lock. With the lock fixed, round 4's size (about 20 % larger before the survey trims it) should take about the same
2.5 to 3 hours. The game is the likely bottleneck again: four jobs share it.

## Questions for the owner

1. Go for round 4 with 15 agents as above, after step 0?
2. Push the prep commit before launch (as for round 3)?
3. If the trace investigator finds the differences are real layout effects in the Rust build, pause data moves
   (modules 10, and the next rounds' shared data) until they are fixed? Recommended: yes.
