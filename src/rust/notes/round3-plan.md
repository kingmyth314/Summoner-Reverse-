# Round 3 of the Rust port: plan (2026-12-14)

A 15-agent round (owner's request, 2026-12-14), drafted with the advisor. The lead is extra to the 15.

**The owner's decisions (2026-12-14), which change the draft below:**
- Launch round 3 directly, without first looking for the Phoenix frame-3 difference. The triage rule (below) applies.
- The prep commit is pushed before launch.
- One agent tries characters: Rust owns `living_entity_pool` (game/living_entity.cpp, the data most units write)
  under `RUST_CHARACTERS`, with the C++ code left running on it. To keep 15 agents, the two scenario writers become
  one, with both lists.

The slots in the prep commit: `ai`, `ai_combat`, `ai_move`, `boss_ai`, `serpent`, `tiger`, `small_bosses`, `player`,
`items`, `vecquat`, `character_instance`, `objects`, `ai_groups`, `characters` (defines `RUST_<NAME>`).

## How the modules were chosen (Observed, 2026-12-14)

29 candidate units were filtered on four things:
- **Reach:** a source-coverage build of all 29 (`link-build --profile-units`) ran every `tools/repro/` scenario except
  the stealth one, plus no-input runs of 17 fight saves and 6 play-through saves (49 runs, 10 minutes).
- **Match status:** a VC6 sweep of the 29 units counted the functions that do not match the original bytes. Those
  need the disassembly reading and dual calls, which cost game time.
- **Trace visibility:** checked against the hash list in `modern/repro.cpp`.
- **Exclusions:** multiplayer and net units, and platform units (Direct3D, sound, OS, input).

**A correction from the same session.** The first coverage run was invalid:
- What happened: I had not copied the build's `.addr` file (the Sum.exe address table) into the test folder. Every
  agent command with a Sum.exe address (`callt`, `callstr` and others) then failed after its 10-second wait. Each run
  took about 95 s instead of about 10 s, and 15 of 25 scenarios played differently from plain.
- The rerun with the address table took normal time.
- **Rule for the brief:** copy `<exe>.addr` with every exe into the test folder.

**What is still unexplained (Observed, cause Unknown).** With the address table, 19 of the 25 scenarios give the
identical trace on the 29-unit coverage build and on plain. Six differ:
- the five scenarios on the Phoenix Rider save (`09-phoenix-rider.sav`) differ from frame 3;
- combat-serpent differs from frame 464.

For combat-phoenix only, and run before the fix, smaller coverage builds all played identically to plain: the 5 vsdk
units, the 24 game units, and subsets of 13, 5, 2 and 4 units. Only all 29 together differed. (combat-phoenix uses no
address command, so those runs stand.)

Candidate causes (Inferred, none tested):
- game code that depends on where data sits in memory, such as a read of uninitialised or out-of-range memory;
- the exe's size or its address range.

So the reach counts are good for ranking but are tagged Inferred for the plain game in those six scenarios.

## The modules

Code lines are non-blank, non-comment lines (my count). Round 2's count was lower for the same file: ai_think is 959
there and 1,203 here, so multiply by about 0.8 to compare with round 2's 4,117.

| # | Unit(s) | Code lines | Functions | Not matching | Reached | Trace sees it |
|---|---|---|---|---|---|---|
| 1 | `game/ai.cpp` | 1,437 | 90 | 2 | 62 | yes: AI records, positions |
| 2 | `game/unnamed_ai_combat_0x4bce60.cpp` | 1,447 | 29 | 4 | 22 | yes: AI, combat records |
| 3 | `game/unnamed_ai_move_0x4b1410.cpp` | 1,298 | 19 | 6 | 17 | yes: AI path state, positions |
| 4 | `game/boss_ai.cpp` | 1,324 | 58 | 2 | 57 | partly: boss records are not hashed; their effects (AI, positions, HP) are |
| 5 | `game/unnamed_serpent_0x495290.cpp` | 1,102 | 45 | 3 | 31 | partly, as 4 |
| 6 | `game/unnamed_tiger_0x499e50.cpp` | 1,305 | 50 | 3 | 18 | partly, as 4; needs a fight scenario |
| 7 | `game/unnamed_giant_salamanka_0x4c8030.cpp`, `unnamed_murod_0x4c5140.cpp`, `unnamed_murod_oni_0x4c5c20.cpp` | 1,043 | 51 | 0 | 24 | partly, as 4; Murod needs a fight scenario |
| 8 | `game/player.cpp` | 542 | 23 | 0 | 19 | yes: party |
| 9 | `game/items.cpp` | 1,217 | 31 | 1 | 20 | yes: inventory, equipment, level items |
| 10 | `vsdk/unnamed_vector_0x523f30.cpp`, `vsdk/unnamed_quaternion_0x5225b0.cpp` | 1,010 | 83 | 7 | 44 | through every position and orientation |
| 11 | `vsdk/character_instance.cpp` | 797 | 53 | 2 | 35 | partly: the current animation and root-motion positions; bone poses are not hashed |
| 12 | **shared data:** `game/objects.cpp`, `game/unnamed_ai_groups_0x492b00.cpp` | 1,123 | 57 | 0 | 46 | objects yes; ai_groups only through the AI records |

Totals: 16 units, about 13,600 code lines (about 11,000 by round 2's count, 2.7 times round 2), 30 non-matching
functions. After round 3, 28 units would be in Rust (12 now).

**Left out, and why:**
- the late bosses (Pyrul, Titus, Luminar, Machival, Evil Urath): the no-input survey runs never start their fights,
  so only 4 to 8 functions each were reached. That does not mean a player can't reach them; they need scenarios
  first, and are candidates for round 4;
- new_spell, new_skill, new_pickup: screens, reached only by `screens-journal` (new_pickup 1 of 21), and the trace
  barely sees them;
- conversationctl (4 of 28 not matching) and the dialogue units: their state is mostly outside the trace;
- skeleton, character: they come after character_instance in the same chain.

## Shared data (agent 12)

Round 2 showed Rust owning data that only its own unit writes (the text tables). Round 3 takes a small step past that:
- **objects.cpp:** Rust owns the object slots and the item-object pool. About 23 other files call into objects.cpp
  and keep pointers into that memory while an object lives. Only objects.cpp writes the slots directly, so this is
  still single-owner; what is new is C++ holding pointers into Rust memory.
- **ai_groups:** Rust owns `ai_groups[10]`. One other unit also writes it directly (`level_scripts.cpp:373`, a
  group's members). This is the first case of more than one writer, and a small one.

**Check mode is unsolved here.** Localize's check build kept two copies of its data and compared them. That breaks
when C++ writes through pointers into one copy, or writes `ai_groups` directly. The design note's first question:
- either one instance, with only the functions' results compared;
- or no check mode for this module, relying on difftests and the trace.

The agent writes a design note first, which the lead reads before the port starts. It is the slowest job, and nothing
waits on it. Characters, the data many units write, stay in C++ this round.

## The 15 agents

| Agents | Job | Uses the game? |
|---|---|---|
| 11 porters (modules 1-11) | port, difftest, one mutant per function; finish on cargo test + difftest + all mutants caught | no |
| 1 shared-data agent (module 12) | design note (check mode first), then the port, as the porters | no |
| 1 game agent | the only one that runs the game: (1) reach of the final list with a trace check against plain (about 15 minutes); (2) the click-started fight scenarios (Tiger Rider, saves 12 and 17; Murod, save 18), planned with captures; (3) runs the scenario writers' scripts; (4) hands the game to the lead | yes |
| 2 scenario writers | console, `callt` and no-input scenarios only, no clicks: (A) gaps the reach shows in modules 1-5 and 7-9; (B) round 2's 22 functions that never ran in Rust (the AI's spell, backstab and pickup actions, inventory containers) | the game agent runs their scripts |

## Rules (from rounds 1-2 and this survey)

- **One prep commit** with all twelve slots (RUST_MODULES, `experimental.h`, `exp_hooks.cpp`, `lib.rs`, stub glue and
  `.rs` files), made like round 2's prep script. Either it is pushed before launch (owner's yes needed) or the brief
  has a fast-forward step.
- **Machine capacity:** 8 threads, 16 GB of memory (6 GB free when measured). Porters run cargo and their difftests
  only; link builds and sweeps go through a lock (one at a time) or through the lead. Agents start in two waves 10
  minutes apart.
- **Every exe goes into the test folder with its `.addr` file.**
- **Triage rule:** a merged build whose trace differs from plain while check mode shows 0 differences and every difftest
  passes is a memory-layout suspect first, not a porting error.
- **After every merge batch, rerun every difftest**, not only the new ones (ghost_rider and combat broke on other
  modules' merges in round 2).
- **Scenario files carry the module name** (`tiger-fight.txt`, not `fight.txt`).
- **Index checks:** every place where the Rust stops but the C++ would read out of range gets a counter and a line in
  the module's notes.
- **Unchanged:** no recursive deletes on variable paths; test saves only; `#[repr(C, align(16))]` statics; the shared
  helpers (`rust_glue.h`, `glue.rs`, `repro_rand.h`); copy `Sum.exe` into each worktree for the sweep.
- **Game order:** the game agent's reach and fight scenarios first, while the porters work; the lead's merged-tree runs
  (plain, `--rust`, `--rust-check` once over all scenarios) next; dual calls last, with a fixed budget of 45 minutes for
  the 30 non-matching functions.

## Expected time (Inferred)

- **Porting:** at most about 1,450 code lines per agent (about 1,150 by round 2's count). At round 2's rate (about
  1,100 lines per agent-hour) with three times as many agents sharing the machine: 1.5 to 2 hours.
- **The lead's game tests:** about 35 scenarios on three builds (about 20 minutes at about 10 s a run), two 48-level
  soaks (30 minutes), dual calls (45 minutes).
- **From launch to verified:** about 4 hours, with about 1.5 hours of game after the porting.

## Before launch, and questions for the owner

1. **Recommended: a time-boxed job (up to about an hour) before launch to find the Phoenix frame-3 difference.**
   Sixteen units, including math called everywhere, shift the exe's layout far more than rounds 1-2 did. If the game
   depends on layout, one merge in round 3 could show a difference that is not a porting error, and tracking that
   down across twelve merges costs more than looking now. The triage rule above is the fallback.
2. Push the prep commit before launch, or have the brief fast-forward?
3. Characters stay in C++ this round. Is that right, or should one agent try them?
