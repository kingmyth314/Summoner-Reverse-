# ls_temples: the palace and temple interior level scripts (round 6, 2026-12-16)

**Summary (2026-12-16):** four level-script units are in Rust as `src/rust/pathfinding/src/ls_temples.rs`, behind
`--rust` / `--rust-check` (`RUST_LS_TEMPLES`, `RUST_LS_TEMPLES_CHECK`):

| Unit | Level (table row) | Sum.exe | Code lines (C++, before the window) |
|---|---|---|---|
| `game/level_script_templeint2.cpp` | TempleInt2 (act 4: Machival, both endings) | 0x4ef190-0x4ef849 | 222 |
| `game/level_script_lpalaceint02.cpp` | LPalaceInt02 (Sornehan and Galienne) | 0x4f2450-0x4f2821 | 89 |
| `game/level_script_lpalaceint.cpp` | LPalaceInt (Flece's sneak; act 2 audience) | 0x4f29d0-0x4f3a71 | 446 |
| `game/level_script_temple_inside.cpp` | TempleInt (Urath stories, the Tiger Rider) | 0x4f5e90-0x4f6611 | 210 |

43 of the 52 address-commented functions are ported; the 9 left are the palace unit's static initialisers and the
compiler's atexit stub. All 43 already byte-matched the original, so the pre-port check found nothing to fix (no C++
fix commit). Two functions are compared in check mode (`ls_lpalaceint_guard_in_group`, `ls_templeint_action`); the
other 41 are trace-only. Outside the game (Observed, 2026-12-16):
- the trace test (`tools/rust-ls_temples-difftest.mjs`) found **0 differences in 500,000 cases** (seeds 1-3, about 3
  million logged world calls), every one of the 43 Rust functions ran, and the check wrappers compared on the way
  (about 50,000 calls) found 0 differences;
- **43 of 43 per-function mutants caught**; the f32 negative control (`--naive`) gave 67 differences in 20,000 cases.

Nothing was run in the game (the brief). Five scenarios were written and queued (below).

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (step 0 done: base e26a2fb, Sum.exe and hybrid-addrs.txt copied) | 06:44:29 |
| End of the pre-port check | 06:51:53 |
| Scenarios written and queued | 06:53:30 |
| Port, glue and header written; first compile of the Rust (`cargo check`) and of the C++ (clang, both defines) | about 07:00 |
| First difftest run: 0 differences, every function called | about 07:04 |
| `--naive` caught after the frame-time fix; 43 of 43 mutants caught | 07:12:31 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-16):** none.
- `vc6-matches.txt` lists all 43 functions of the four units as `match` (lines 630-646, 708-733).
- `likely`: only the palace's three string-slot initialisers 0x4f29f0/0x4f2a00, 0x4f2a50/0x4f2a60, 0x4f2aa0/0x4f2ab0
  (static initialisers, not in the sweep). Read with `tools/asm.mjs fn`: they store `&localize_strings[518..524]`,
  `[525..529]` and `[530]` in order (0x25cdcf4 = 0x25cd4dc + 518 * 4, the table base). They agree with the
  `XSTR_SLOT` ids of the C++.
- `unsure`: none. Not byte-matching: none.
- **Float order:** the only float expression beyond compares is the Black Knights' revive roll
  `frand() < reported_frametime * 0.1f` (`ls_templeint2_black_knight_revive`). The 64-bit build evaluates it in double
  (clang `-S` of the unit: `cvtss2sd` of frand's result, `cvtss2sd` of the frame time, `mulsd` by 0.1f widened,
  `ucomisd`; Observed). The Rust does the same (`maths::revive_roll`), and frand is called before the frame time is
  read, as there. `(float)get_max_stat(0)` (int to float) rounds once either way.

**Undefined behaviour of the original (Observed in the code), and what the Rust builds do:**
1. `navpoint_find("$Teleport001")` (sneak frame) and `navpoint_find("$npc109")` (Meeting-With-Yago's end) are read
   without a NULL test, and so is each guard's `start_navpoint`. `tiger_find_rider()->hp` (TempleInt's frame) is read
   without a test, though `tiger_find_rider` returns NULL when no rider lives (boss_ai.h). In the Rust builds the
   dereference happens inside the shims (`ls_temples_cb_navpoint_get`, `ls_temples_cb_tiger_rider_hp`), so a missing
   navpoint or rider faults where the C++ does. Not counted (a fault cannot be counted).
2. `ls_lpalaceint_action` `sprintf`s two localized lines into `char line[80]`; a translation of 80 characters or
   more overflows it. The Rust uses the same 80-byte buffer and the CRT `sprintf`, and counts such a line first
   (event `C_LINE_LONG`, "localized lines of 80 characters or more"). Inferred never with the game's strings.tbl.
   The second line's format is the localized string itself (`"<Flece gained xp %d>"`), so the CRT does the formatting
   on both sides.
3. **New never-written reads: 0.** No local is read before it is written in the four units.

**The function-local timer.** `ls_lpalaceint_sneak_frame`'s `static GameTimer timer` (0x257ea08) has no name outside
the function. Under `RUST_LS_TEMPLES` only, it is a file-scope global `ls_lpalaceint_sneak_frame_timer` in the unit,
which the C++ body uses by reference and the Rust by name. `GameTimer::GameTimer` only stores -1
(`vsdk/timestamp.cpp`), and every path invalidates or sets the timer before reading it, so constructing it at
start-up rather than at the first call changes nothing (Inferred from the code). Plain and shipped builds are
unchanged. (scripts-check.md lists this timer among the four the script trace cannot reach; it still cannot: repro.cpp
is not this module's file.)

**Step 4 (dual calls against the original): struck.** Every function of the four units byte-matches the original
(`vc6-matches.txt`), so a dual call could only confirm the C++ against itself; the units have no float arithmetic but
the one compare read above. No request to the lead.

## How the units are registered and dispatched (Observed in the code, 2026-12-16)

- `level_script_table` (`game/level_scripts.cpp`) rows: `TempleInt` (init, frame, `empty_function` leave, use,
  action), `LPalaceInt` (init, frame, `empty_function`, use, action), `LPalaceInt02` (init, frame, leave, use,
  `LS_EMPTY_ACTION`), `TempleInt2` (init, frame, `empty_function`, use, `LS_EMPTY_ACTION`). Dispatch as in
  khosani_lab.md: init on every level start (a loaded save included), frame while no cutscene plays, use with a
  trigger's, door's or object's name, action with a conversation action.
- `goto_credits` (templeint2, 0x4ef6a0) is public: both montages end in it and `new_mainmenu.cpp` calls it (the
  credits button). The glue defines it.
- Nothing else outside the units calls their functions. `modern/repro.cpp` reads the units' globals by name (the
  script trace), which the port leaves C++'s.
- The rename window (each unit, under `RUST_LS_TEMPLES` only, right after the includes): every function is
  `#define`d to `cpp_<name>`, except `ls_lpalaceint_guard_in_group`, renamed only just above its own definition, so
  the C++ sneak frame calls the glue's public name (compared in the check build). Every `#ifdef` stands above the
  `// 0xADDR` comment lines.
- **Cutscene continuations.** The Rust passes its own `extern "C"` functions to `script_play_cutscene`; the C++
  passes `cpp_*`. The script trace records only whether a continuation is set (scripts-check.md), and the
  continuation pointer is only called (`script_cutscene_done`), so this changes nothing observable (Inferred).

## The save game

The units keep no state of their own in the save: their globals are cleared or re-derived by each init hook
(`ls_*_init`, e.g. `ls_lpalaceint02_sgintro_done` from the `bothdead` flag). Everything they save goes through
`savegame_state.get_flag` / `set_flag` / `get_int` / `set_int` (the shims `ls_temples_cb_get_flag` ...), which the
savegame unit writes; the Rust makes the same calls with the same level index (`cur_level_index`, or the fixed levels
5, 0xc, 0xe, 0x18), names and values, in the same order (the double `mach_killed` test, the two `get_int` calls of the
XP sum, the read-then-write of the attempt counter). The trace test logs every one of these calls and found them
identical. The save format is untouched.

## The function ledger (52 address comments: 43 ported, 9 left in C++)

Ported + check mode (2): 0x4f34a0 `ls_lpalaceint_guard_in_group` (reads the character's type, species and name; the
check wrapper calls the Rust, then the C++, compares the result, returns the C++'s), 0x4f64f0 `ls_templeint_action`
(writes only the eight `ls_templeint_play_urathmyth*` bools: snapshotted, Rust first, then the C++ from the same
state; the C++'s state is kept). Both coverage class (b) (mutant caught) until a scenario reaches them.

Ported, trace-only (41): they start cutscenes and conversations, move and resurrect characters, change the party,
the music, the doors, the triggers and the story flags, or call `rand` / `frand`, so none can run twice.
- templeint2 (16): 0x4ef190 init, 0x4ef1e0 frame, 0x4ef220 act4_cs_end, 0x4ef290 machival_intro_cs_end,
  0x4ef2d0 lsf_urath_killed, 0x4ef330 machival_trans1_cs_end, 0x4ef360 lsf_joseph_killed,
  0x4ef3c0 machival_trans2_cs_end, 0x4ef3f0 lsf_mach_killed, 0x4ef4d0 machival_death_cs_end, 0x4ef5d0 enter_forge,
  0x4ef680 enter_forge_cs_end, 0x4ef6a0 goto_credits, 0x4ef6b0 black_knight_revive, 0x4ef770 use,
  0x4ef830 leave_temple_cs_end.
- lpalaceint02 (5): 0x4f2450 init, 0x4f2550 frame, 0x4f27a0 sg_intro_cs_end, 0x4f27c0 leave, 0x4f27f0 use.
- lpalaceint (11): 0x4f2ac0 init, 0x4f2ce0 frame, 0x4f2f00 sneak_frame, 0x4f3520 sneak_remark,
  0x4f36c0 lsf_lpalaceint_talked_to_joe, 0x4f3710 king_meeting_aoqi_cs_end, 0x4f3730 meeting_with_yago_cs_end,
  0x4f3820 king_audience_b_cs_end, 0x4f3880 talk_to_king, 0x4f3890 action, 0x4f3a40 use.
- temple_inside (9): 0x4f5e90 init, 0x4f5f80 frame, 0x4f6290 urathmyth_cs_end, 0x4f62b0 tiger_intro_cs_end,
  0x4f62c0 tiger_dismount_cs_end, 0x4f62d0 tiger_escape_cs_end, 0x4f6340 act2_outro_cs_end,
  0x4f64b0 eavesdropping_cs_end, 0x4f65e0 use.

Left in C++ (9, all in lpalaceint): 0x4f29d0 / 0x4f29e0 the sneak timer's static initialiser and constructor call;
0x4f29f0 / 0x4f2a00, 0x4f2a50 / 0x4f2a60, 0x4f2aa0 / 0x4f2ab0 the three string-slot tables' initialisers (static
initialisers: they run before anything else, and the tables are C++ data the Rust reads); 0x4f3510 the compiler's
empty atexit handler of the function-local timer.

**Coverage classes (2026-12-16):** all 43 in class (b) now: covered by the trace test, each with its own mutant caught
(the table in `tools/rust-ls_temples-difftest.mjs`). Class (a) waits for the lead's plain against `--rust` runs of the
scenarios below. Class (c): none.

## Traps found (Observed)

- **A float negative control needs products that round down.** `frand() < ft * 0.1f` in double and in float agree
  for every float `frand` whenever the float product rounds up (no float lies between the double product and the
  float above it). The game's usual frame times (1/30, 1/60, 0.1, 1/120, 0.07) all round up with 0.1f (node check),
  so the first `--naive` run found 0 differences. Frame times 0.016 and 0.011 round down; with them, and `frand`
  sometimes returning the float product itself, the naive port differs (67 cases in 20,000). The game itself can
  meet either (Inferred: reported_frametime is a measured time).
- **`bool` globals** are bytes in Rust (`u8`), written 0/1, read `!= 0`.
- **`dialogue_action::name` is a 4-byte `PTR32` field** in the 64-bit build: the trace test links at image base
  0x400000 and clears the large-address-aware flag, as link-build does.
- **`r % 1`**: the palace's one-entry line table draws `rand()` and drops it; the Rust draws it too (the rand state is
  compared in the trace test).

## Check results

| Run | Result |
|---|---|
| Builds through the lock, 2026-12-16 07:16-07:56: x64 `--rust`, x64 `--rust-check`, x64 plain, `--config fixed` (VC6) | all `unresolved 0; multiply defined 0`; one new clang warning (`struct Character` vs `class`) in the header, fixed after the builds (checked with `-fsyntax-only -Wall`) |
| `VC6_STRICT=1 vc6-sweep.mjs --only` the four units | 43 match, **0 lost** |
| `cargo test --release` (src/rust/pathfinding) | 155 passed (1 new: `ls_temples::maths::tests::roll_is_double`) |
| `node tools/rust-ls_temples-difftest.mjs --cases 100000` (seed 1), and the exe with 200,000 cases on seeds 2 and 3 | **0 differences** in 500,000 cases; 0 Rust functions not called; check wrappers on the way 0 differences |
| the same with `--naive` (revive roll in f32), 20,000 cases | **67 differences** (all in ti2_frame: `resurrect` in C++, none in Rust) |
| `--mutate all` (20,000 cases each) | **43 of 43 caught** (fewest: sneak_frame 10 and sneak_remark 13 differing cases after lp_frame was weighted to a quarter of the cases; guard_in_group 48 differing cases and 52 check-wrapper differences) |

**The trace test** (`src/rust/pathfinding/src/ls_temples/tracetest.cpp`):
- Every game function the four units and the glue call is a mock that logs the call with its arguments and answers
  from a seeded generator (flags, ints -1..5, the stage 0..6 or 16..22, "near", "dead", "idle", "sees", the fade
  level, timers, the party, navpoints, `frand` near the frame-time product). The first link must leave no function
  stub (0 of 21 stubs are functions: every call is mocked).
- The world: 6 characters on the living list (palace guards by every name in the two lists, case variants, near
  misses, Black Knights, others; random type, species, flags with and without `CF_SUMMON`), 4 on the inactive list,
  a tiger rider, 3 players, 3 navpoints; the units' globals, the two timers, the bosses' flags, the level names and
  the frame time at random; `cur_character` NULL in some action cases.
- Per case one of the 16 public hooks (init / frame / use / action / leave of the four rows, goto_credits), then every
  continuation it passed to `script_play_cutscene`, in order (they may pass more): so the cutscene ends run on both
  sides through the pointer each side passed. `ls_templeint_action` goes through the glue's check wrapper in half
  the cases.
- Compared: the call logs, the return values, the end states (the units' globals, the timers, the boss flags,
  `level_info` whole, the fake characters and players byte for byte, the rand state).

It tests the port against the C++ on an invented world, not the game (Inferred: a world the mocks cannot produce,
such as a flag that stays set once set, is not covered).

## Code lines (non-blank, not a `//` comment; Observed)

| Item | Code / total lines |
|---|---|
| The C++ units (before the windows) | 967 |
| `ls_temples.rs` | 1,186 / 1,367 |
| Glue `modern/rust_ls_temples.cpp` | 344 / 398 |
| `engine/rust/ls_temples_rust.h` | 45 / 72 |
| The rename windows in the units | 64 lines, all under `RUST_LS_TEMPLES` |
| The trace test (`tracetest.cpp`, `difftest_root.rs`, `tools/rust-ls_temples-difftest.mjs`) | about 720 |

## What the lead must run in the game

**Builds:** `--rust-check` and `--rust`, plus the settled reference build, from the merged checkout. **Log:**
`[Debug] ExperimentalLog=1`, `rust ls_temples:` lines: `differs` expected none (only guard_in_group and
ls_templeint_action compare); the per-function counts; `NOT CALLED`.

**Scenarios** (all `#ini Debug StateTraceScripts=1`, queued in `R6\scen-queue\` at 06:53, WRITTEN WITHOUT A RUN;
harness paths: `callstr` on the use hooks, `navgoto`, `npcgoto`, `npchp`, `npckill`, `level`):

| Scenario | Save | Reaches |
|---|---|---|
| `ls_temples-temple-tiger` | pt-18 | TempleInt v2: use, Tiger-Intro / -Dismount / -Escape and their ends, Act2-Outro's end (level change to eleh) |
| `ls_temples-templeint2-ending1` | pt-42b | TempleInt2: Nar-TempleAct4, use before Machival dies, lsf_mach_killed, Machival-Death's end, enter_forge, End1, goto_credits |
| `ls_temples-templeint2-ending2` | pt-43 | TempleInt2: the mach_killed music branch, the revive roll, use after Machival's death, End2, goto_credits |
| `ls_temples-palace-sneak` | pt-05 | LPalaceInt act 1: use, the sneak capture sequence (guard_in_group, sneak_frame states 0-2, remarks), King-Meeting-Aoqi |
| `ls_temples-palace02` | pt-35 | LPalaceInt02: use, SG-Intro and its end, the deaths; leave, then LPalaceInt's v2 init and frame |

The scenario writer's `writer-ls-lpalaceint-sneak`, `writer-ls-lpalaceint-v2` and `writer-ls-templeint-myth` (Urath
stories: ls_templeint_action through a conversation, urathmyth_cs_end) cover the same levels by other paths.

**The game agent's results (Observed in `scen-queue\*.result`, 07:17-07:23):** the three palace and temple-tiger
scenarios RAN; two plain runs identical and the coverage build identical to plain, every frame (7,200 / 9,000 /
12,000). Reach on the plain coverage build, functions called more often than in the load-and-exit baselines (init
hooks are in the baselines; clang inlines static helpers such as the sneak frame into their callers, so the counts
undercount):
- palace-sneak: `ls_lpalaceint_frame`, `ls_lpalaceint_use` (38 script event lines);
- palace02: `ls_lpalaceint02_frame`, `_use`, then `ls_lpalaceint_init` / `_frame` after the level change (11 lines);
  SG-Intro's end is not listed (Unknown whether the cutscene started);
- temple-tiger: `ls_templeint_frame`, `ls_templeint_tiger_intro_cs_end`, `ls_templeint_use` (12 lines); the dismount
  and escape were not reached (Unknown why: npchp / npckill on the mounted rider).
The two templeint2 endings had no result yet at the time of this note. Those scenarios also have to be run on
`--rust` by the lead to put these functions in class (a).

## Open risks

- **Not run in the game** (the brief). Every claim about the game above is Inferred.
- The scenarios reach only part of the units (above): the sneak capture sequence, the tiger's later cutscenes and
  the palace's act-2 paths have no scenario evidence yet; they rest on the trace test.
- Shared changes requested: a docs/tools.md row for `tools/rust-ls_temples-difftest.mjs` (docs/* is the lead's).
