---
title: A Rust port?
parent: Projects
nav_order: 6
---

# A Rust port? (assessment, 2026-12-12)

*Since 2026-12-15 this page is the log of a port that is running* *(its summary below says "not a plan that has started")*: the plan and the current state are in [The full Rust port](rust-full-port.md), each round's results are below.

**Update 2026-12-24:** the port is done: the 64-bit game is built from Rust alone ([Round 16](#round-16-the-switch-2026-12-24)).

**Summary:** the owner asked what it would take to move the code to Rust and have it working. This page is an
assessment with the advisor's review, not a plan that has started. Everything on it is **Inferred** from the
measurements below and from this project's own rates. In short: a Rust port is
[L4](modern-port.md#the-ladder) in another language. It cannot byte-match, so it would rest entirely on the
behavioural checks the project already has. A full port is months of agent rounds for a faithful result, and open-ended
for the gameplay core. The sensible first step is a pilot on one self-contained module, to learn the real cost.

**Update 2026-12-12:** the pilot ran. The pathfinding geometry unit is in Rust behind `--rust` / `--rust-check`, with 0 differences from the C++ in 12 million random comparisons; see [Pilot](#pilot-2026-12-12). The same day it ran in the game: 0 differences in about 12 million calls in play, and the Rust-only build plays the 48-level soak as the C++ one does ([In the game](#in-the-game-observed-2026-12-12)).
Later the same day the second module, the runtime part of `pathfinding.cpp` (24 functions), followed, with 0
differences outside the game. In the game the same evening: 0 differences in about 1 million compared searches (13
million calls), and the Rust-only build plays the 48-level soak as the others do ([Second module in the
game](#second-module-in-the-game-observed-2026-12-12)).

**Update 2026-12-13:** a parallel round ported five more modules at once (combat, the Undead Rider's AI, the camera,
the matrix maths, the Khosani laboratory's level script; about 5,100 lines) in 64 minutes from launch to merged and
tested, 81 with the soak. The Rust build with all seven modules plays five repeatable scenarios identically to the C++
build ([Parallel round 1](#parallel-round-1-2026-12-13)). The serial estimates below are corrected in [With parallel
agents](#with-parallel-agents-2026-12-13).

**Update 2026-12-13, night:** round 2 ported five more (the text tables, where Rust now owns the data; the party
inventory; the AI's think and goal functions; the world mouse; the Phoenix Rider), about 4,100 lines, under stricter
coverage rules: 50 minutes to all merged, about 2 hours to verified, with the game now the bottleneck. Twelve modules
are in Rust; 25 scenarios are identical in every frame and the 48 levels' text is byte-identical
([Parallel round 2](#parallel-round-2-2026-12-13-night)).

**Update 2026-12-14:** round 3, with 15 agents, ported fourteen more modules, about 13,600 code lines. They are the
AI, the bosses, player, items, the vector and quaternion math and the animation instances. Rust now also owns the
object slots, the AI groups and the character pool, data that other C++ writes. Launch to verified took about 2.5
hours. 54 of 56 scenarios are identical in every frame (the other two crash every build). Check mode found 0
differences in about 586 million compared calls. The reading against the original found three decompilation errors,
D27201-D27203; two of them change the 64-bit game. 26 modules are in Rust
([Parallel round 3](#parallel-round-3-2026-12-14)).

**Update 2026-12-15:** the owner asked for the whole port to be planned. The plan is on [The full Rust port](rust-full-port.md), and round 4 is drafted in `src/rust/notes/round4-plan.md` (not launched).
*Later the same day:* round 4 ran, with 12 agents: ten modules, 451 functions (avoidance, AI goals and doors, spell
casting, gameplay, five late bosses, the Tentacle Beast, skeleton loading, the cutscene player). 84 of 86 scenarios are
identical in every frame (the other two crash every build); check mode found 0 differences in about 1,005 million
compared calls. The reading against the original found eight more decompilation errors, D27205-D27212, two of them
layout errors of the 64-bit build in spell hits. 36 modules, 1,430 functions are in Rust
([Parallel round 4](#parallel-round-4-2026-12-15)).

**Update 2026-12-16:** round 5, the first round of the full rewrite, ran with 15 agents. It ported eight modules (392
functions: the character tables, pathfinding visibility, conversations, effects, effect memory, the particle systems,
the parser and strings, the character mesh renderer). It also ran four pilots, all passed: the main menu with a screen
check, the registry through `windows-sys`, script state in the trace, and a cargo-built exe. Check mode found 0
differences in about 1,602 million compared calls. 101 of 109 scenarios are identical in every frame (one more crashes
every build, as before); the other seven differ through two known reads of never-written values in the original, not
through porting errors. 46 modules,
1,854 functions are in Rust ([Parallel round 5](#parallel-round-5-2026-12-15)).

**Update 2026-12-16, afternoon:** round 6 ran with 15 agents. All the level scripts (the machinery and the 38 level
files), the test harness and two interface screens are now in Rust, and three new checks (save bytes, the back-end
call hash, the sound calls) and the first retirement of a module's C++ passed. Check mode found 0 differences in about
3,125 million compared calls. 172 of 176 scenarios are identical to a new settled reference build. The one real
difference was a never-written read in round 2's pathfinding that the reference build lacked; with it added, that
scenario is identical too. One scenario crashes through the original's undefined behaviour, one crashes on every build, and one needs a save from
another run. 2,394 functions in 54 modules are in Rust, plus the harness ([Parallel round 6](#parallel-round-6-2026-12-16)).

**Update 2026-12-17:** round 7 ran overnight with 12 agents. It ported 551 functions in eight modules: the game's and
the engine's small units, the virtual file layer, the files, command line and line files, the timers and frame time,
input and the OS, and the widget layer every interface screen is built on. The allocators stay in C++ (not measured
clean). The cargo-built spike is on `main`. Check mode found 0 real differences in about 4,711 million compared calls;
the 18 it reported were a fault of the check itself, now fixed. All 185 runnable scenarios are identical to the
settled build on `--rust` and `--rust-check`, and identical under the Rust test harness, now the default of `--rust`. The writer found two defects of the 64-bit build, both fixed (D27234,
D27235; the second was round 6's crash on every build), and `trace-diff` now compares every part of a scenario that
reloads a save. 2,945 functions in 62 modules are in Rust, plus the harness ([Parallel round 7](#parallel-round-7-2026-12-16)).

**Owner's decision (2026-12-17): no module's C++ leaves the Rust build one at a time.** Every module's C++ stays linked
beside its Rust until the whole port is done, then all of it comes out in one step after a full test. The state before
any removal is kept as the tag `cpp-reference-2026-12-17` (on GitHub) and a full bundle outside the repo. The C++ in
`src/decomp` stays in the repository either way: it is the reference. `--retire` stays a measuring tool, and each
round's merge rehearses the final removal on an extra exe. Round 8 is drafted in `src/rust/notes/round8-plan.md` (not
launched).

**Update 2026-12-17, later:** round 8 ran the same morning with 10 agents and a trace helper. It ported 500 functions
in eight modules: the in-game interface screens (the window and pickup, the interface core, the HUD, conversations,
inventory and the item popup, shops, status, skills and spells). All 218 scenarios that run alone are identical to the
settled build on `--rust`, `--rust-check` and the first rehearsal of the final removal. Check mode logged one
difference in about 5,379 million compared calls, a race that did not repeat in three reruns (a cross-thread call into the check, Inferred). The dialogue porter found
a defect of the 64-bit build (D27237: three conversation flags always read 0). 3,445 functions in 70 modules are in
Rust, plus the harness ([Parallel round 8](#parallel-round-8-2026-12-17)).

**Update 2026-12-18:** round 9 ran overnight with 12 agents. It ported 377 functions in eight modules: the menu and side
screens (save and load, options, the automaps, journal, assess, tutorial, credits) and sound. Two helpers first built
a log of every call into DirectSound and made the check glue safe across threads; sound is checked with the C++ first
and the Rust replaying its device calls, so nothing plays twice. 251 of the 253 scenarios are identical to the settled
build on `--rust` and `--rust-check`, and the other two are not differences of the port. Check mode compared about
6,039 million calls with 0 differences. The game agent found why the renderer trace did not repeat: two values the
original never writes, now settled or left out of the hash. 3,822 functions in 78 modules are in Rust, plus the
harness ([Parallel round 9](#parallel-round-9-2026-12-17-to-18)).

**Update 2026-12-18, later:** round 10 took the first half of rendering with 10 agents: 403 functions in seven modules (the
scene, shadows and other scene effects, level loading, lights, 3D and polygons, 2D and fonts, effect materials and lines).
All 289 scenarios are identical to the settled build in the state trace, and the pictures are now compared too: repeatable
runs draw the same bytes, and the 823 captures match except where a save file's real date is drawn. `--rust` is 0.6% to 2.2%
slower than the C++ build on three scenes. The round found and fixed faults of the 64-bit build (doors without their sounds,
a draw list smaller than the original's, effect frames shown early) and built `GlTrace`, the check round 11 needs. 4,225
functions in 85 modules are in Rust, plus the harness ([Parallel round 10](#parallel-round-10-2026-12-18)).

**Update 2026-12-19:** round 11 took the rest of rendering and the characters (`game/living_entity.cpp`, which every plan had missed) with
10 agents: 245 functions in six modules. All 361 scenarios are identical to the settled build in the state trace, and every one now
compares its pictures and OpenGL calls as well. That found one value the original never writes, in round 1's combat code. 4,470
functions in 91 modules are in Rust, plus the harness; 430 of the game and engine are left. On three long scenes `--rust` is as fast as the
C++ build, within 1%
([Parallel round 11](#parallel-round-11-2026-12-19)).

**Update 2026-12-21:** round 12 took the rest of the game's and engine's functions except the script editor and the list box, with 12
agents: 234 functions in eight modules. All 405 scenarios are identical to the settled build in the state trace on the three Rust builds;
`--retire` takes 64 modules. 4,704 functions in 99 modules are in Rust by the rounds' own counts, plus the harness; on three long scenes
`--rust` is within 3.3% of the C++ build ([Parallel round 12](#parallel-round-12-2026-12-20-to-21)). Round 13's stage 1 (the data and the
start-up device, the editor tested against Sum.exe) is done; its results are in `src/rust/notes/round13-plan.md` until the round ends.
*(The round ended 2026-12-22; see below.)*

**Update 2026-12-22:** round 13 moved the game's and the engine's data to Rust, with its start-up code, and ported the script editor and
the list box, with 16 agents in two stages. 108 live game and engine data objects are still C++, none of them the game's own data. 4,899
functions in 103 modules are in Rust by the rounds' own counts. All 416 non-editor scenarios play as the settled build does on the three
Rust builds, apart from known classes, and the 14 editor scenarios write byte-identical files; `--retire` takes 68 modules
([Parallel round 13](#parallel-round-13-2026-12-21-to-22)).

**Update 2026-12-23:** round 14 put the host in Rust, with 19 agents in two stages: the trace writers first, then the sound and OpenGL shims, the display, brightness, keys, controller, movies, the Vulkan renderer, the experimental features and the JPEG writer. Each part keeps its C++ behind `[Debug] RustHost`. All 421 scenarios play as the settled build does on `--rust` and the rehearsal exe (`--retire`, 80 modules), the desktop block's 79 runs (screen modes, brightness, movie sound) are identical between the hosts, and `--rust` is as fast as the C++ build ([Parallel round 14](#parallel-round-14-2026-12-22-to-23)).

## The size (Observed, 2026-12-12)

| Part | Files | Lines |
|---|---|---|
| The game (`src/decomp/game`) | 167 | 125,456 |
| The engine (`src/decomp/vsdk`) | 92 | 51,604 |
| Headers (`src/decomp/include`) | 168 | 22,889 |
| The modern host and Vulkan renderer (`src/decomp/modern`) | 24 | 11,573 |
| The fixed and experimental features (`src/decomp/experimental`) | 10 | 1,836 |
| SummonerFix and its config app | 25 | 11,719 |

7,725 functions are written (5,618 of the 5,926 compiled ones byte-match the original); `symbols/sum.symbols` has
11,593 names.

## What a port would be

**The equivalence changes.** Today the C++ has two anchors: byte matching (VC6 only, the `shipped` configuration) and
behaviour (the save, memory and screen comparisons, the 48-level soak, the 66 test saves). A Rust build keeps only the
second, like the clang and 64-bit builds already do. That second anchor exists and works, which is the good news.

**The question for the owner** is not "Rust or not" alone but: a **faithful port**, verified against the original's
behaviour, or a **new engine** free to diverge? The second is a different project with its own design.

**Two ways to write it, both costly:**
- *Transliteration:* function by function, the same globals, pools and handles. In Rust that is `unsafe` code of the
  same size, harder to read than the C++ and no safer. There is no tool shortcut: c2rust handles C, not this C++.
- *Idiomatic:* real types for the handles, ownership instead of the game's pools, fewer globals (the L4 bullets on
  [Modern port](modern-port.md#the-ladder)). Every one of those is a redesign, verifiable only by behaviour.

**What blocks it regardless of language** (the same items L3 met):
- the 120 still-unknown (`_unk`) fields in 47 headers: a structure cannot be redesigned before it is understood;
- the save format stays the 32-bit one (hard rule), and every on-disk format needs bit-exact readers and writers;
- floating-point drift (x87 against SSE), already met and classified in the 64-bit build.

**A cost specific to a second language: the one-tree model breaks.** Today one tree serves every build: a
decompilation fix, or a `FIXED_BUILD` bug fix, reaches the shipped, fixed, experimental, clang and 64-bit builds at
once. A module rewritten in Rust is a fork of that module. Fixes to it would have to be made twice, and the 305
functions that still differ from the original (where decompilation errors still hide: the CTCP PING return found on
2026-11-10 is the latest) would need re-porting whenever they are corrected.

## The realistic path, if the owner wants it

1. **Module by module, inside the 64-bit build**, each Rust module behind a C ABI, with the C++ kept as the reference
   (and selectable, so the two can be run against each other). Each module is accepted only when the save check, the
   screen check, the soak and the test saves give what the C++ gives.
2. **Leaf modules first**, those with few globals and clear inputs: the table parsers, the vector / matrix /
   quaternion maths, pathfinding and avoidance (`pathfinding.cpp`, `unnamed_avoidance_0x4a6710.cpp`,
   `unnamed_pfgeom_0x4a4ee0.cpp`), the save reader and writer.
3. **Not the renderer first:** it was already rewritten once (the Vulkan renderer, 2026-10-26 onwards).
4. **The gameplay core last:** AI, combat and the 60 level-script files are where behaviour is subtlest and where the
   equivalence anchor matters most.

**Rate (Inferred from 2026-11-10's agent rounds):** a self-contained module of 3,000 to 5,000 lines is about one agent
task plus a day of in-game checking. The game and engine are about 177,000 lines, so roughly 45 modules of that size,
many of them not self-contained. That gives months of agent rounds for a faithful port, and no honest date for the
gameplay core.

**Correction (2026-12-13):** this rate, and the one in [In the game](#in-the-game-observed-2026-12-12), assumed one
agent and one game run at a time; neither counted agents working in parallel. See [With parallel
agents](#with-parallel-agents-2026-12-13).

## Recommendation

Do not start a full rewrite. If the owner wants to find out, run a **pilot**: one module in Rust behind a C ABI in the
64-bit build. Pathfinding is the best candidate: it is self-contained, and it has a ready harness (the agent commands
`doors` / `dooropen`, the door test of 2026-11-10, the soak's walking). Measure it with the save check and the soak,
and record the real cost per module. The owner then decides with a number in hand.

What the pilot needs that the project does not have yet: a Rust toolchain (rustup with the `x86_64-pc-windows-gnu`
target, to link with llvm-mingw's objects); that is a download, so it is the owner's call.

*2026-12-12:* the owner installed it (rustup, stable 1.100.1, default toolchain `stable-x86_64-pc-windows-gnullvm`,
which links with llvm-mingw's clang); the pilot uses that target, not `-gnu` (see [Pilot](#pilot-2026-12-12)).

*2026-12-15:* the pilot and three rounds have run (26 modules). The owner now wants the full port planned; this recommendation is kept as written, and the plan is on [The full Rust port](rust-full-port.md).

## Pilot (2026-12-12)

**Summary:** the owner approved the pilot on 2026-12-12. The pathfinding geometry unit
(`src/decomp/game/unnamed_pfgeom_0x4a4ee0.cpp`: 24 functions, 811 lines) is written in Rust in `src/rust/pfgeom` (since the second module the crate is `src/rust/pathfinding` and this unit
its module `pfgeom`; the pilot's text below keeps the old paths). The
64-bit player build links it with `tools/link-build.mjs ... --rust`, or with `--rust-check`, which runs the Rust and
the C++ side by side on every call and logs any difference. The C++ stays the reference, and nothing changes in any
other build. A differential test compares the C++ and the Rust outside the game, on synthetic navigation meshes.
Over 5 seeds of 100,000 random cases for each of the 24 functions (12 million comparisons) it found **0 differences**
(Observed). The work took about 40 minutes of agent wall time, builds included (a full x64 build takes about 1 min 40 s). Most of the effort
went into **knowing the C++'s exact floating-point semantics**, not into writing Rust (details below). In the game: see [In the game](#in-the-game-observed-2026-12-12).

### Design

- **Crate** `src/rust/pfgeom`: a `staticlib`, edition 2021, no external crates, `no_std` with `panic = "abort"`.
  It links with no extra Windows libraries: no `ws2_32`, `userenv`, `ntdll` or `bcrypt`, because there is no `std`.
  Two pieces of glue are needed on stable Rust (Observed in the link):
  - a `#[panic_handler]` that calls the C runtime's `abort`;
  - an empty `rust_eh_personality`, because the precompiled `core` refers to it. The alternative, `-Zbuild-std`,
    needs nightly.

  The target is `x86_64-pc-windows-gnullvm`, which links with llvm-mingw's clang. The unit tests (`cargo test`) build
  with `std`.
- **Exports:** `rs_<name>`, `extern "C"`, one per C++ function. `vector2::from_xz` (a member) becomes
  `rs_vector2_from_xz(this, v)`. `pf_trace_edge_crossings` takes its `vector3` by value in C++; the Rust takes a
  pointer to the caller's copy.
- **Globals and data stay C++'s.** The Rust declares them as `extern` statics under their plain names. This needs no
  alias or accessor because MinGW uses the Itanium C++ ABI, which does not mangle variables of the global namespace
  (Observed with `llvm-nm`: `seg2d_denom`, `pf_graphs`, `avoid_obstacles` ...).
  - The one C++ function the Rust calls, `avoid_segment_hits_prim` (avoidance unit, not ported), goes through the
    `extern "C"` shim `rs_cb_avoid_segment_hits_prim`. A mangled link name would tie the Rust to the spelling of the
    C++ signature.
  - The `#[repr(C)]` mirrors (`vector2`, `vector3`, `seg2d`, `pf_edge`, `pf_wall`, `rect2d`, `pf_cell`, `pf_bsp`,
    `pf_grid_cell`, `pf_grid_row`, `pf_grid`, `pf_graph`, `avoid_obstacle`) carry compile-time size and offset
    asserts. The same numbers are `static_assert`s under `_WIN64` in `include/engine/ai/pfgeom_rust.h`, so a layout
    drift fails both builds.
- **C++ side, only under `RUST_PFGEOM`:**
  - The unit `#define`s each of its function names to `cpp_<name>` after its includes. The bodies are unchanged and
    become the reference: they call each other as `cpp_*`. `from_xz`'s body becomes the free `cpp_vector2_from_xz`.
  - `src/decomp/modern/rust_pfgeom.cpp` defines the public names. They forward to the Rust (`--rust`) or run both
    (`--rust-check`).
  - Without the define the unit's preprocessed text is unchanged (strict sweep: 0 lost, Observed). One trap: the
    sweep finds a function by its `// 0xADDR` comment directly above the definition, so an `#ifdef` between the
    two made the sweep lose `0x4a4ee0`. Moving the `#ifdef` above the comment fixed it.
- **Check mode (`--rust-check`, `RUST_PFGEOM_CHECK`).** One call goes through these steps:
  1. Save the globals the unit writes: `seg2d_denom`, `seg2d_cross`, `seg2d_param`, `pf_cur_size`, `pf_cur_layer`,
     `pf_cur_graph`, `pf_grid_cell_count` and `pf_grid_cell_results[100]`.
  2. Run the Rust with copies of the out-parameters, initialised from the caller's.
  3. Keep the Rust's state, then put the saved state back.
  4. Run the C++ on the real out-parameters and leave its state in place, so the game continues exactly as the C++
     build would.
  5. Compare the return value, the out-parameters and every saved global. Floats compare by bits, except that two
     NaNs count as equal (see below).

  A difference is logged to `experimental.log` as `rust pfgeom: <function> differs (#n of m calls): <fields> inputs
  <hex>`: the first 10 per function, then every 1000th. The counters are logged every 5 s (from `exp_frame_end`) and
  at exit: one total line plus 3 lines of `name differences/calls` for all 24 functions, zeros included. It needs
  `[Debug] ExperimentalLog=1`.

  What the check rests on (Observed in the code, 2026-12-12):
  - The unit writes no other global and no navigation-mesh field. The task brief mentioned search ids, but this unit
    has none: `pf_next_search_id` and the `pf_edge` stamps belong to `pathfinding.cpp`.
  - `avoid_segment_hits_prim`, which both sides call, writes only its locals, so running it twice changes nothing.
  - A caller that passed an out-parameter which is also one of its inputs would show a false difference, because
    the Rust writes a copy. No caller in the source does that (Observed by grep).

### The floating point: the C++ is not what it looks like

The 64-bit build compiles with `-ffp-eval-method=double` (since 2026-10-26, to match the original's x87 code). Every
float expression is evaluated in double and rounded to float only where C++ stores it: an assignment, a float
parameter (the `vector2(float, float)` constructor, `float_min`), a cast, a return.

The brief for this pilot assumed "SSE f32", and that would have been wrong. Reading the clang x64 assembly of the unit
first showed it (Observed: `cvtps2pd` / `mulpd` / `subpd`, then `cvtpd2ps` at each store). So the Rust computes every
expression of more than one operation in `f64`, and rounds with `as f32` exactly where the C++ does.

Details found in the assembly (Observed):
- **Single operations need no care.** One operation on two floats, rounded once to float, equals the f32 operation,
  because f64 has more than 2 x 24 + 2 bits. Those are written in f32.
- **Overload resolution follows the double type.** `floor(ex - (float)cx)` calls the double `floor` with the
  unrounded double, while `floor(fx0)` (a float variable) calls `floorf`. The value is the same, but the argument is
  not rounded to float first.
- **`abs((int)(a - b))` in `seg2d_segment_intersect`'s collinear case is three things at once.**
  - The conversion is `cvttsd2si` of the double difference, without rounding to float first.
  - Out of range or NaN gives `INT_MIN`. Rust's `as i32` saturates instead.
  - `abs(INT_MIN)` stays `INT_MIN`, and clang compares the two `abs` values unsigned (it assumes `abs` is
    non-negative), so `INT_MIN` counts as 2^31.

  The Rust copies all three: `cvtt`, `wrapping_abs`, `as u32`.
- **clang folds some comparisons.** It compares `seg2d_denom > 0` on the unrounded double against half the smallest
  denormal. That is the same result as comparing the stored float, so it needs no copying.
- **No FMA on either side.** Rust never contracts, and the C++ build has no `-march` with FMA.
- `vector2::normalize` (the vector unit) is part of `seg2d_point_near_middle`'s result. The Rust has its own copy:
  `sqrt` of the double sum through SSE2's `sqrtsd`, because `core` has no `sqrt` without `std`.

### Results so far

**Differential test** (`node tools/pfgeom-difftest.mjs`, Observed 2026-12-12):

| Run | What | Differences |
|---|---|---|
| seeds 1-5 | the Rust as committed: 100,000 cases x 24 functions per seed, 2.9 s each | **0** |
| `--features naive_f32` | experiment: the "obvious" port, every expression in f32 | **509,195** in 16 of 24 functions (for example `pf_first_edge_crossing` 80,649, `segments_intersect_xz` 51,106, `pf_grid_cells_in_box` 131, `pf_layer_from_edges` 5) |
| `--features naive_int` | experiment: Rust's saturating `as i32` and a signed `abs` compare | **6,994**: `seg2d_segment_intersect` 6 (collinear cases with coordinates beyond 2^31), `pf_grid_cells_in_box` 4,375, `pf_cells_in_box` 2,613 (NaN or -inf coordinates) |

The two `naive_*` rows are **controlled experiments**, not bugs met while porting. The port as written had 0
differences on its first complete run, because the assembly had been read first. The experiments measure what the
test catches and where a less careful port would drift: float evaluation order in almost every multi-operation
expression, and float-to-int conversion at the edges.

The test's blind spots (Observed):
- `pf_bsp_node_find`, `pf_bsp_find_cell` and `pf_point_is_navigable` showed 0 differences even under `naive_f32`.
  Their single expression's rounding never moved a point across the 0.0001 / 0.003 bands on the random data, so the
  test proves less for them.
- In 131 of 2.4 million cases per seed, both sides gave NaN with different bits: in `seg2d_denom`, `seg2d_cross`,
  `seg2d_param`, `out` and `t` / `u` of `segments_intersect_xz`, `seg2d_segment_intersect`, `seg2d_line_intersect`
  and `seg2d_intersect_params`, on NaN inputs. An SSE operation returns its first NaN operand, and LLVM may swap the
  operands of a commutative operation. The unit only compares those values, and every comparison with a NaN is
  false whatever its bits, so they are counted but compared as equal (Inferred: no effect on the game).

**Development findings:** besides the floating-point reading above, the harness's own bugs hung the first three runs
(Observed). Two causes were found; the second hang, in `pf_trace_edge_crossings` right after the first fix, was not
traced separately, and is probably one of the two (Inferred):
- **Equal layers** (Observed). The random walls had `layer_a == layer_b`. With those, `pf_trace_edge_crossings` (and the loop
  of `pf_straight_walk_clear`) **never ends**, in the C++ and the Rust alike: the crossing point computed from the
  wall is the start point itself, still on the same side. Allowing equal layers again on 2026-12-12 gave 5,136
  endless cases in 40,000; the test now replays the loop up to 1,000 steps first and would skip and count such
  cases (0 since). Unknown: whether any level's `.pfg` has such a wall. If one did, the original would hang there
  too.
- **Wild values from the pool** (Observed). The value pool handed NaN and huge values to queries meant to be finite. For
  example, `pf_grid_cells_along_segment` with a NaN start turns its step count `n` into about -2^31, and
  `while (n--)` then runs about 4 billion times, writing past `pf_grid_cell_results[100]`. The C++ has no bound on
  that array: more than 100 cells overflow into the next globals. The Rust keeps that (raw pointer writes), and the
  test keeps its queries under 100 cells.

The C++ was not unclear anywhere else. No decompilation error was found; the known game bugs stay as written: the
`dx * dx + dx * dx` distance, and `b->b` reported for a shared end point.

**Cost** (Observed 2026-12-12, one agent):

| Item | Lines (code / total) |
|---|---|
| The C++ unit | 686 / 811 |
| The Rust port (`lib.rs`, rustfmt style, including the layout mirrors and asserts) | 970 / 1,117 |
| Rust unit tests (`tests.rs`, 13 hand-made cases) | 145 / 186 |
| Glue: `modern/rust_pfgeom.cpp` (forwarders and the check mode), `pfgeom_rust.h`, the unit's rename block, `link-build.mjs`, `rust-pfgeom.mjs` | about 690 |
| The differential test (`difftest.cpp`, `pfgeom-difftest.mjs`) | about 630 |

- **Glue against port:** for this unit the glue and test code (about 1,450 lines) are 1.5 times the Rust itself.
  Most of it is per-function boilerplate (the check wrapper, the forwarder, two declarations), about 25 lines per
  function. The rest is reusable for the next module: the cargo step in link-build, the state save and compare, the
  difftest's scaffolding.
- **Wall time:** about 40 minutes of agent time (13:04 to 13:44) for the port, the harness and the builds. About a quarter of it went
  into reading the C++'s float semantics in the assembly before writing the Rust, and about another quarter into the
  harness's three hangs. That is far below the assessment's rate of "one agent task plus a day of in-game checking
  per 3,000-5,000 lines" (Inferred: this unit is pure geometry with no handles, pools or ownership, the easy end of
  the scale; the in-game check is still to come).

### Builds (Observed 2026-12-12)

- `--config experimental --compiler clang --arch x64` (no Rust): unresolved 0; multiply defined 0, and no `rs_`
  symbol in its map. `modern/rust_pfgeom.cpp` compiles to nothing there.
- The same with `--rust` and with `--rust-check`: unresolved 0; multiply defined 0.
- `--config fixed` (VC6): unresolved 0; multiply defined 0.
- Strict sweep: 0 lost (5,618).
- `cargo test`: 13 passed, in both the debug and the release profile.
- The check mode itself, outside the game (`node tools/pfgeom-difftest.mjs --check-wrapper`: `modern/rust_pfgeom.cpp`
  with `RUST_PFGEOM_CHECK` and a printing `exp_log`, 149 calls of four functions). With the plain library it logged
  0 differences. With `--features naive_f32` it logged 111 differences in 149 calls: 31 `differs` lines (10 per
  function, then the rate limit), the 3 per-function lines at exit, and every call still returned the C++ result.

### In-game recipe

Not run by the agent that wrote this (the lead runs the game).

1. Build in the main checkout: `node tools/link-build.mjs --config experimental --compiler clang --arch x64
   --rust-check`. The main checkout is needed because it has `build/hybrid-all/hybrid-addrs.txt`: without that file
   no `.addr` is written, and agent mode needs it (the pilot's worktree had none). This gives
   `build/link-exp-clang-x64-rustcheck/Sum-exp-clang-x64-rustcheck.exe`. Copy it, with its `.addr`, `.fixes` and
   `.map`, into the 64-bit test folder (the one with the FFmpeg DLLs).
2. In that folder's `summonerfix.ini`, in the first `[Debug]` section, set `ExperimentalLog=1`. `TestSaves=1` is set by
   the soak itself.
3. Run `node tools/link-soak.mjs OUT --exe Sum-exp-clang-x64-rustcheck.exe` (48 levels, walking, summons and walls of
   fire). Then run the door test of 2026-11-10 ([Roadmap](../roadmap.md): `03-carados.sav` door 15, `pt-34` door 0,
   with `doors` / `dooropen`), with `SUMMONER_EXE=Sum-exp-clang-x64-rustcheck.exe`.
4. In `experimental.log` (beside the exe), look for:
   - `rust pfgeom: ... differs` lines: expected none;
   - the `rust pfgeom: 5 s:` counter lines: every function the game uses should show calls and 0 differences.

   The soak ends the exe with `taskkill`, so the `at exit` line does not appear. Read the last `5 s:` lines.
   `experimental.log` appends, and the counters start again at 0 at each start of the exe (the soak restarts it after
   a crash), so empty the log first, and read the last `5 s:` block before each `check mode` start line.
5. Then play the same with `--rust` (`Sum-exp-clang-x64-rust.exe`, the Rust alone) and compare with the soak of the
   normal player build. Expected: the same results. The save check (`tools/link-savecheck.mjs --exe ...`) is the
   stricter comparison.

If the check passes in game, the pilot's answer for the owner is this: a faithful port of a pure module is cheap
when the semantics of the C++ build are read first, and the differential harness catches the drift a naive port
makes. The open costs are the modules with handles, pools and ownership, and the two-tree upkeep described above.

### In the game (Observed, 2026-12-12)

Run by the lead in the test folder, with `[Debug] ExperimentalLog=1`:

| Run | Exe | Result |
|---|---|---|
| Walking (a script clicks the ground 18 times per level, the companions follow by path): Lenele, the Catacombs, the Khosani laboratory | `--rust-check` | **0 differences in 3,049,120 calls** |
| The 48-level soak (`tools/link-soak.mjs`) | `--rust-check` | 45 of 48 levels; the three that fail (IonaExt, LPalaceInt, tancredhouse) are the ones every build fails, the original included ([Modern port](modern-port.md)); **0 differences** in about 7.9 million calls |
| The door test of 2026-11-10 (Catacombs, door 15, closed while the companions walk to it) | `--rust-check` | the companions stop 4.06 and 4.13 units short, as the C++ did (4.07 / 4.10); **0 differences in 1,073,138 calls** |
| The 48-level soak | `--rust` (the Rust alone) | the same 45 of 48 and the same three failures; mean lowest frame rate 111.8 fps (112.5 with the check mode) |

On the way, two test tools turned out to compare process names in full, while `tasklist` cuts them to 25
characters: `Sum-exp-clang-x64-rustcheck.exe` counted as not running, so the first soak reported every level as
"the exe is gone". Fixed in `agent.mjs` and `link-soak.mjs`.

**The cost, measured (Observed):** one module of 686 lines of C++ code took one agent about 40 minutes and the lead
about two hours of game runs (most of it the two soaks, which run unattended). The reusable part (the build flags,
the check mode, the difference counters, the test harness) is done; the next module needs its own Rust, its
`#[repr(C)]` mirrors, about 25 lines of glue per function and its own differential test.

**What the pilot teaches (Inferred):**
- A faithful port is mostly about reproducing the C++'s exact arithmetic (here: double evaluation of float
  expressions, C's float-to-int conversion), not about Rust. The differential test and the check mode catch drift
  that no review would.
- This module was the easy case: pure geometry over data the C++ owns, no allocation, one callback. Modules that own
  memory (the pools), hold most of the game's state (AI, combat, the level scripts) or call back and forth across the
  boundary will cost more per line.
- Scaled by lines, the 177,000 lines of game and engine would be about 260 modules of this size; by the pilot's rate,
  that is months of agent and test time before counting the harder modules. The recommendation stands: port where a
  module gains something from it, not the whole game as a goal in itself. (Corrected 2026-12-13: this counted one
  agent and one game run at a time, and compared file lines with code lines; see [With parallel
  agents](#with-parallel-agents-2026-12-13).)

## Second module: pathfinding.cpp (2026-12-12)

**Summary:** the same day as the pilot, the runtime part of the pathfinding unit (`src/decomp/game/pathfinding.cpp`,
Sum.exe 0x49c840-0x4a04af) was ported the same way: 24 of its 40 functions, 1,134 lines of the C++ (1,030 of them code,
not comments or blank lines), into the module `search` of the crate, now `src/rust/pathfinding`. `--rust` and
`--rust-check` now mean both modules. Outside the game, the C++ and the Rust were compared on random calls on synthetic worlds (the largest
run: 1,953,012 calls on each side) and on a recording replayed with relocated pointers: **0 differences** (Observed). The f32
"naive" port of the same code gives 2,327 differences in 40,727 compared calls, so the test does catch drift. The
module ran in the game the same evening with 0 differences ([below](#second-module-in-the-game-observed-2026-12-12)). It took one agent about
55 minutes from the brief (started 16:35-16:42) to the docs, builds and checks included (Observed from the clock).

### What was ported, and what stays C++

Ported (Observed in the source): `seg2d_closest_point`, `pf_door_index_is_open`, the sweeps (`pf_sweep_test_wall`,
`pf_wall_normal`, `pf_sweep_record_hit`, `pf_sweep_segment`), `pf_slide_move`, `pf_check_direct_walk`,
`pf_find_nearest_navigable_point`, `pf_find_cell_crossing`, `pf_mark_nodes_visible_from_point`,
`pf_compute_endpoint_visibility`, `ai_path_smooth`, `pf_add_avoidance_nodes`, `pf_graph_search` (the A*),
`ai_path_find`, the node pool (`ai_path_alloc_node`, `ai_path_node_create_b`, `ai_path_node_create`,
`ai_path_free_node`, `ai_path_pop_node`, `ai_path_free`), `pf_next_search_id` and `pf_node_index`.

Kept in C++, on purpose:
- the loaders (the `.pth` reader and the graph builder): they run once per level, own the allocation in
  `level_mempool` and read files through `File`; porting them gains nothing and would move ownership across the
  boundary;
- the console command, the init thunks, the atexit callback, `pathfinding_init` and `ai_path_pool_init`: glue
  with no arithmetic, run once.

As in the pilot, all data stays C++'s: the graphs, the node pool `ai_path_nodes` and its free list, the search ids,
the avoidance tables. The Rust reads and writes them as `extern` statics by their plain names. Everything the Rust
calls in other C++ goes through an `extern "C"` shim `rs_cb_*`: `door_is_open`, `timer_get`,
`profile_label`, the avoidance functions, `determine_point_visibility`, `vector2::normalize` and the debug
hooks. The geometry module's functions are called directly, Rust to Rust.

### Changes to the build and the check mode

- The crate `src/rust/pfgeom` became `src/rust/pathfinding`: `lib.rs` holds the `no_std` glue, `pfgeom.rs`
  the pilot's module, `search.rs` the new one, behind the cargo feature `search` (on by default). The pilot's
  difftest builds the crate with `--no-default-features`, because `search` needs the game's globals to link.
  `tools/rust-pfgeom.mjs` became `tools/rust-build.mjs`.
- The defines `RUST_PATHFINDING` and `RUST_PATHFINDING_CHECK`, set by `--rust` / `--rust-check` together with the
  pilot's. The same rename device: each ported function sits in a window `#define name cpp_name` ... `#undef` inside
  `pathfinding.cpp`, and `src/decomp/modern/rust_pathfinding.cpp` defines the public names. Without the define the
  unit's text is unchanged: strict sweep 0 lost (5,618), Observed.
- The check mode had to grow, because this module owns state and recurses through the C++:
  - **A depth guard.** Only the outermost entry compares. Calls made while a comparison runs (the C++ reference's
    own nested calls) go straight to the C++ body and count as C++ calls.
  - **Snapshots by scope.** Before the Rust runs, the state the function can write is saved: always the unit's
    scalars and the geometry globals; for the path functions the node pool, its free list and counters; for the
    sweeps the wall stamps; for the visibility and the search every graph's visibility nodes (in the level's heap
    block) and the avoidance corner nodes. After the Rust, that state is kept for the comparison and the saved copy
    written back, so the C++ runs on exactly what it would have seen, and the game keeps the C++ state.
  - **Paths compare by content**, not by pointer value: positions, layers, steps, costs and flags of each node. Pointers
    into the known arrays compare exactly. Pointers that may point at a function's locals (the search's start and
    goal nodes, the sweep's wall on the stack) must be equal or both point outside the known arrays.
  - **A door memo.** `door_is_open` depends on the time, so each door is asked once per outermost call and both sides
    get that answer.
  - **Counters per function and per side** (Rust calls, C++ calls, differences), every 5 s and at exit. A function
    with 0 calls on either side gets its own `NOT CALLED` line. The `--rust` build logs its Rust counters too.
- Calls out of the unit that run twice in the check mode (once per side), and why that is harmless (Observed in the
  code): `timer_get` (writes the timer's last read, its result is discarded), `profile_label` (empty),
  the avoidance functions (pure, or write only their out-parameter), `pf_debug_search_step` (empty), `door_is_open`
  (memoised). One is not harmless: with `Precalc_vis_method` (off by default) `determine_point_visibility` writes its
  own `.bss`, which is not restored, and prints its timing to the console twice.
- **A recorder and a replay** (`[Debug] RustRecord=1`, `tools/pathfinding-replay.mjs`, see [Tools](../tools.md)).
  The recorder writes the level's graph block, the avoidance tables and every outermost call with its doors and the
  C++ result. The replay rebuilds the world at new addresses (every aligned 8-byte word whose value falls in a recorded
  region is moved) and runs each call again through the same check wrapper. The same harness has a random-world
  generator (`synth`) and a round trip (record, wipe, replay).

### Traps found (Observed, 2026-12-12)

- **Two reads of uninitialised memory in the original code.** `pf_sweep_test_wall` reads its `u` on a wall
  parallel to the sweep before writing it. `pf_graph_search` reads `flags` and `layer` of its stack goal entry
  and goal node, which it never sets. The C++ result then depends on stack garbage, and no port can match it. Under
  `RUST_PATHFINDING` only, both sides start from defined values (`u = NAN`; flags 0, layer -1) and the Rust counts
  the reads. In the 200,000-call random run: 7 sweep reads and 29,628 goal-field reads. The shipped and fixed builds
  are unchanged (Inferred: what the original reads there is whatever the stack held; the effect in the game is
  Unknown).
- **The C++'s float semantics again.** Expressions are evaluated in double and rounded at stores, arguments, casts
  and returns (`-ffp-eval-method=double`), as in the pilot. A few constants look float but are double: `0.025f *
  0.025f` is folded in double, and `1.01` and `1.0 + eps * 0.5` are double literals. Vector operators round each
  component; `dot` returns a rounded float.
- **`num_doors` is a macro** in the level headers, so a record field of that name broke the check build. It is
  `door_count`.
- **The node pool's state at entry matters.** The game's pool is shared: characters keep their current paths in it,
  so a search can start with fewer than 1,000 free nodes (Inferred from the pool's design; and on a full pool
  `pf_graph_search` leaks its partial path, a known trait of the original, see the comment above it). A replay that
  starts every call from a full pool can find a path where the game found none. The recorder stores the free count at
  entry and the replay shortens a fresh pool to it. The first round trip showed the problem in the harness itself:
  764 C++ results differed from the recorded ones because the record phase never initialised the pool, so every
  recorded search failed on an empty pool and the replay's succeeded. With the pool initialised and its free count
  recorded: 0 mismatches. A correction of an earlier draft of this section, which blamed a leak: run 20,000 random
  calls without re-initialising the pool, through the check wrapper, and the free count stays at 1,000 throughout
  (`PF_POOL_KEEP=1`), so neither the code nor the check mode loses nodes there (Observed). The round trip now also
  starts one call in seven from a nearly empty pool.
- **The `walls` worlds loop.** On a random world with layer-transition walls, both sides can loop for ever (the
  same loop in the C++ and the Rust: the geometry is not a real level's). A watchdog stops such a run, which is why
  the main runs use worlds without them.

### Results (Observed, 2026-12-12)

| Check | Result |
|---|---|
| `cargo test --release` | 17 passed (13 geometry, 4 search) |
| Pilot difftest, 20,000 cases | 0 differences; `--check-wrapper` 0 |
| `pathfinding-replay synth 200000 7` | 0 differences in 404,754 compared calls; 1,953,012 calls on each side |
| `synth 50000 3 walls` | 0 differences in 101,289 compared calls |
| `roundtrip 3000 5` | 2,545 calls replayed, 39,252 pointers relocated, 0 differences, 0 game-result mismatches |
| `synth 20000 1 --features naive_f32` (negative control) | 2,327 differences in 40,727 compared calls (plain: 0) |
| `link-build --config experimental --compiler clang --arch x64` (no Rust) | unresolved 0; multiply defined 0; no `rs_` symbol in the map |
| The same with `--rust` and with `--rust-check` | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 |
| Strict sweep | 5,618 matched, 0 lost |

Four functions are never called in the round trip: `pf_wall_normal` and `pf_sweep_record_hit` (no
layer-transition walls in that world) and `ai_path_pop_node` and `pf_node_index` (the harness does not call them,
and nothing in the ported code does). The `synth` runs call all 24.

One difference from the plain build is deliberate: under `RUST_PATHFINDING` the two uninitialised reads (above) get
defined values, so the Rust builds, check mode included, behave the same on every run. The plain player build still
reads stack garbage there. A soak of a Rust build can therefore differ from the plain build's where those reads
decide something (Inferred; how often that happens in the game is Unknown).

What the out-of-game tests do not show (Inferred): the random worlds are structurally valid but not real levels, and
the round trip records a synthetic world. A recording of the game (`RustRecord=1`) replayed with
`pathfinding-replay.mjs replay` is the test that uses real level data.

### In-game recipe (second module)

Not run by the agent that wrote this.

1. In the main checkout, with this work merged: `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust-check`,
   and copy `Sum-exp-clang-x64-rustcheck.exe` with its `.addr`, `.fixes` and `.map` into the 64-bit test folder,
   as for the pilot.
2. In `summonerfix.ini`, first `[Debug]` section: `ExperimentalLog=1`, and for one short run `RustRecord=1`.
3. Run the walking script, the soak and the door test as for the pilot.
4. In `experimental.log`, look for `rust pathfinding: ... differs` lines (expected none) and the `rust
   pathfinding: 5 s:` counter lines (the per-function lines and any `NOT CALLED` line). The pilot's `rust pfgeom:`
   lines continue as before. `pf_wall_normal` and `pf_sweep_record_hit` need a level with layer-transition walls.
5. With the recording: `node tools/pathfinding-replay.mjs replay <test folder>/rust_pathfinding.rec`, expected 0
   differences and 0 mismatches. Do not commit the `.rec` file: it holds level data.
6. Then `--rust` alone through the soak, compared with the player build.

### Second module in the game (Observed, 2026-12-12)

Run by the lead with the recipe above, in the 64-bit test folder, `--rust-check` and `--rust` builds of main with
this work merged.

| Run | Build | Result |
|---|---|---|
| Walking (the pilot's script: Lenele pt-34, the Catacombs, the Khosani laboratory), with `RustRecord=1` | `--rust-check` | **0 differences in 270,147 compared calls** (2,941,851 calls on each side); 22 of 24 functions called (not `pf_find_cell_crossing`, `pf_node_index`); 219 goal-field uninitialised reads |
| Replay of that recording (34 MB, 265,484 calls, 115,861 pointers relocated) | `pathfinding-replay.mjs replay` | **Rust against C++: 0 differences**; but 120 C++ results (all `pf_find_nearest_navigable_point`) differ from the result the game recorded |
| Door test (03-carados, door 15, `PRECLOSE=2500`) | `--rust-check` | the companions stop 4.06 and 4.13 units short, as in the pilot's run and the C++ (4.07 / 4.10); **0 differences in 69,157 compared calls** (1,103,659 calls) |
| 48-level soak | `--rust-check` | 45 of 48; the 3 failures (IonaExt, LPalaceInt, tancredhouse) are those of every build, the original included; **0 differences in 684,257 compared calls** (about 9.1 million calls); every function but `pf_door_index_is_open` called at least once here, and that one in the walking run |
| 48-level soak | `--rust` | the same 45 of 48 and the same 3 failures; about 11.1 million Rust calls |

So between the walking run and the soak all 24 ported functions ran in the game and agreed with the C++.

Open items:
- **The 120 replay mismatches.** The Rust and the C++ agree in the replay, so this is not a port difference: the
  recording does not capture everything `pf_find_nearest_navigable_point` reads in the game. Cause Unknown (a
  candidate, Inferred: state written between the call and its record, or memory outside the recorded regions). Until
  it is found, a replay is a test of Rust against C++, not of either against the game.
  *Update 2026-12-13 (the coverage work, repeatable mode):* recordings of six repeatable runs (`--rust-check` with
  `RustRecord=1`, traces identical to the plain build's) replayed with 0 differences Rust against C++, and 0
  mismatches against the game in five of them: walk-masad (twice, 23,805 and 23,877 calls), combat-golems
  (49,778), khosani-lab (124,423), khosani-rooms (43,063). The sixth, camera-modes (Lenele: lenele1b, then
  `exitto lenele1aa` in the same process), gave **110 mismatches in both of two recordings** (the 10 the tool lists are all
  `pf_find_nearest_navigable_point`), the first at the same call (6,988); the same scenario without the level change gave 0 (10,966 calls).
  So the mismatches are not an artefact of an unrepeatable run (Observed): the recorder misses something
  deterministically. Inferred: it comes with the second level of a process (or with lenele1aa itself; not separated:
  no test save starts there); the 2026-12-12 walking run also crossed levels. Cause still Unknown. Two recordings of
  the same repeatable run also differ in length by a few dozen calls: the game runs on between the last traced frame
  and the stop (Inferred).
- **One silent exit.** The first start of the check build closed during the load of the save, with nothing in either
  log; the same load then worked every time (about 100 loads over the two soaks). Cause Unknown; it was not seen again.
- **The frame rate says nothing here.** Mean lowest fps over the 45 levels: 110.5 (check) and 112.4 (Rust only),
  against 112.5 and 111.8 in the pilot's runs. These are single runs whose fights do not play out the same twice: the
  same build and the same save gave two different fights on 2026-12-12 (the Undead Rider save, sampled every 2.5 s for
  a minute: in one run Flece fell after about 13 s and Rosalind after about 34; in the other all three stood after a
  minute). The random seed is the clock (`os_seed_random(-1)` in `summoner.cpp`), the game advances by real frame
  time, and agent commands are timed by the wall clock. Comparing builds through whole runs needs a repeatable mode
  first (a fixed seed, a fixed time step, frame-numbered commands, a per-frame state record); not built yet.
  *Update, later on 2026-12-12:* built, see [Repeatable runs](repeatable-runs.md). With it the `--rust` build and
  the C++ build gave identical state traces over 6,000 frames of that Undead Rider fight and 4,800 frames of a walk
  with clicks into the Barbarian Fighter's fight (**Observed**).

### Cost so far

One agent took about 55 minutes for 1,030 lines of C++ code, against about 40 minutes for the pilot's 686 (Observed).
The new costs were the check mode's state handling (snapshots, the depth guard, the door memo) and the replay
harness, which the next stateful module can reuse. The Rust itself was again the smaller part (Inferred from the order
of the work).

## With parallel agents (2026-12-13)

The owner asked whether the "months" estimate counted several agents working at once. It did not: both estimates
above (the assessment's 45 modules at "one agent task plus a day of in-game checking", and the pilot's 260 modules at
40 minutes of agent time plus 2 hours of game runs each) are serial.

**Redone with the measured rates (Inferred):**
- The two modules ran at about 1,000 lines of C++ code per agent-hour (686 in about 40 minutes, 1,030 in about 55).
- The game and engine sources are 177,335 file lines and about 144,000 code lines (non-blank, not a `//` comment;
  Observed, 2026-12-13). At the measured rate that is roughly 150 agent-hours. With 15 agents at once it would be days
  of wall time, if the rate held.
- In the serial estimate the time went mostly to game runs, not agent work. Those can shrink in two ways: one
  `--rust-check` soak checks every ported module at once, so modules can be verified in batches; and several game
  instances might run side by side, if the single-instance check (Inferred: the game's own mutex) can be skipped in a
  test mode, each instance with its own test folder (not tried).

**What does not get faster with more agents (Inferred):**
- **Shared files.** Every module so far touched `tools/link-build.mjs`, the one crate, the hook files and this page.
  Fifteen branches at once would conflict unless each module gets its own files first.
- **The rate comes from the two friendliest modules.** Both are pathfinding, over data the C++ owns. AI, combat, the 60
  level-script files and the interface have not been measured.
- **Coverage.** The check mode proves only the functions that ran. The repeatable mode
  ([Repeatable runs](repeatable-runs.md)) has two scenarios so far, and its trace leaves out AI goals, inventory and
  story flags. Writing scenarios that reach the rest of the game is game time, done one run at a time.
- **Ownership.** "Ported" so far means the Rust works on data the C++ owns, loads and frees, inside the C++ host. A
  game that is Rust throughout needs that ownership moved, which nothing measured yet covers.
- **The machine.** Fifteen builds or sweeps at once on one small PC is untested.

**So:** the agent work is days to weeks rather than months. The unknowns are integration, coverage and the harder
modules, and no honest date exists for those yet. The way to find out is one measured parallel round: about five
modules from different subsystems, ported at once and verified together. Not started (owner's decision).

## Before porting a module: check it against the original (added 2026-12-13)

The Rust is checked against the C++ (check mode, the differential tests, the repeatable runs), not against Sum.exe.
Where the C++ is wrong about the original, the Rust copies the error faithfully and no Rust test can see it. The
owner asked on 2026-12-13 whether the parts of the code still not fully understood are a problem for the port. They
do not block it: those gaps are already in the 64-bit build, and a port moves them unchanged. The C++ also stays in
the tree, still byte-matched against Sum.exe, so the understanding can go on after a module is ported. But since the
Rust tests cannot catch them, each module gets this check first (owner's decision, 2026-12-13):

1. **List the unit's open functions:** those tagged `Confidence: likely` or `unsure`, and those that do not byte-match
   (the sweep's report for the unit, against `src/decomp/vc6-matches.txt`). Counts on 2026-12-13 over game and engine
   (Observed, by the tags): 7,084 exact, 440 likely, 98 unsure; 305 of 5,926 compiled functions do not byte-match.
   The unsure ones bunch up: `characterinfo.cpp` 16, the script editor 8, `levelrender.cpp` 6, `ai.cpp` 4.
2. **Read each against the disassembly** (`tools/asm.mjs fn`, `tools/vc6-compare.mjs`) for a behavioural
   difference: constants, compare kinds, branch structure, struct offsets, call targets, x87 order. Fix a confirmed
   error in the C++ first, as its own commit with a `D` number, before the port starts from it.
3. **Settle the original's undefined behaviour:** reads of uninitialised memory, unbounded indexes, loops that cannot
   end. Choose what the Rust builds do there (the pathfinding module gave both sides defined values) and write it down.
4. **Where reachable, run the unit against the original in the game:** dual calls (`[Hybrid] Dual=`, [Tools](../tools.md))
   on the 32-bit original with SummonerFix, for functions whose state the dual-call checker can copy.
5. **Record the result** in the module's section: what was open, what was read, what was fixed, what stays Unknown.

The check is small per module (most units have a handful of open functions) and is not done for modules that may
never be ported.

## Parallel round 1 (2026-12-13)

**Summary (Observed):** five modules from five parts of the game were ported at once by five agents, with a sixth
preparing the tests, on the owner's request to measure what parallel agents change. From the launch at 11:59 to all
five merged and passing the frame-by-frame comparison took **64 minutes**; with the check-mode soak and the coverage
runs, **81 minutes** (13:20). About 5,100 lines of C++ code were ported. By the one-at-a-time rates of 2026-12-12 the
same work would have been about 5 agent-hours plus about 10 hours of game runs (Inferred from those rates; corrected
the same day: the game runs were about 40 minutes per module on 2026-12-12, not 2 hours, so about 3.5 hours for five,
and about 8.5 hours in all; see [the speed](#what-the-round-says-about-the-speed-inferred)). The Rust
build, with all seven modules in Rust, plays every scenario identically to the C++ build, and the check mode found 0
differences in about 46 million compared calls.

### The modules

| Module | Unit | C++ code lines ported | Ported (check mode / trace-only) / left in C++ | Agent time |
|---|---|---|---|---|
| combat | `game/combat.cpp` | 1,910 | 58 (27 / 31) / 11 | 62 min (11:59-13:01) |
| ghost_rider | `game/unnamed_ghost_rider_0x4b9e70.cpp` (the Undead Rider's AI) | 931 | 39 (13 / 26) / 10 | 32 min |
| camera | `game/unnamed_camera_0x4778b0.cpp` | 691 | 41 (40 / 1) / 14 | 44 min |
| matrix | `vsdk/matrix.cpp` | about 560 | 38 (37 / 1) / 18 | 38 min |
| khosani_lab | `game/level_script_khosani_lab.cpp` | about 1,000 | 45 (19 / 26) / 2 | 36 min |
| (tests) | the trace, three scenarios, negative controls | - | - | 30 min |

"Trace-only": functions that draw random numbers or change the world (spawn, play sounds, start cutscenes, deal
damage) and so cannot run twice; in check mode they run the C++ only, and their test is the frame-by-frame comparison
of the `--rust` build against the plain build. "Left in C++": constructors, destructors, static initialisers,
console commands and header inlines, as listed in each module's notes (`src/rust/notes/<module>.md`, with the
pre-port check, the ledger, the traps and the times).

### How the round was run

- **Before the launch** the lead created a slot per module in one commit: a Rust file, a glue file
  `modern/rust_<module>.cpp`, a define pair `RUST_<MODULE>` / `_CHECK` in `link-build.mjs`, and the frame and level
  hooks. Each agent then edited only its own files, and **all six branches merged without a conflict** (Observed).
- **Each agent did the pre-port check first** ([Before porting a module](#before-porting-a-module-check-it-against-the-original-added-2026-12-13)):
  of the round's open functions (7 likely in combat, the unsure and likely ones elsewhere, every function that does not
  byte-match), none had a behavioural error, so no C++ fix was needed. Step 4 (dual calls) was not done this round.
- **The test agent had sole use of the game** while the others ported: the trace now covers AI state, combat records,
  effects, inventory, story flags, level objects and the camera ([Repeatable runs](repeatable-runs.md)); three new
  scenarios (`khosani-lab`, `camera-rider`, `combat-golems`); and a deliberate one-line change in each of the five
  units was caught (first divergent frames 2,228, 2,265, 2, 2 and 834).
- **The lead tested each module as it merged**, while the rest were still porting: the Khosani laboratory at 12:35,
  the Undead Rider at 12:41, the camera at 12:46, combat at 13:03.

### Results (Observed, 2026-12-13)

| Test | Result |
|---|---|
| The five scenarios, `--rust` (all seven modules) against the plain build | **identical**: undead-rider 6,000 frames, camera-rider 3,600, combat-golems 5,400, walk-masad 4,800, khosani-lab 13,800 |
| 48-level soak, `--rust-check` | 45 of 48, the same three failures as every build (IonaExt, LPalaceInt, tancredhouse); **0 differences** (the whole log); compared calls of the last game session only (the soak restarts the game after a crash, so these are lower bounds): matrix 37,113,617, pfgeom 7,695,879, pathfinding 705,785, camera 94,619, combat 58,150, ghost_rider 4, khosani_lab 2 |
| 48-level soak, `--rust` (every ported function in Rust, the trace-only ones included) | the same 45 of 48 and the same three failures (run 13:27-13:41) |
| Out-of-game tests | combat 0 differences in 600,000 cases; camera 0 in 24.5 million compared calls; matrix 0 in 19 million; khosani_lab 0 in 300,000 (puzzle) and 140,000 (trace-only functions); each negative control caught (91, 45,349, 153,405 and 5,608 differences) |
| `cargo test --release` | 37 passed |
| Builds, sweep, checks | plain, `--rust`, `--rust-check` and VC6 `fixed`: unresolved 0, multiply defined 0; strict sweep 5,618, 0 lost; `check.mjs` 0 errors |

**What ran in Rust in the scenarios** (the `--rust` build's counters, all five scenarios together): ghost_rider 29 of 39
functions, combat 48 of 58 (not the ranged, special-skill and network paths), camera 37 of 41, khosani_lab 28 of 45 (not
the flipper puzzle, which the out-of-game test covers through the real check wrapper), matrix 13 of 38 (17 have no
caller in the source; the rest are covered by the out-of-game test). The functions that never ran are listed per
module in the notes; for them "identical" proves nothing. The ghost_rider and khosani_lab modules are almost all
trace-only, so their few compared calls in the soak are expected: their real test is the scenario comparison.

*Corrected later on 2026-12-13* ([Coverage](#coverage-after-round-1-2026-12-13)): the functions that never ran were
not listed in the notes; they are now, in `src/rust/notes/coverage.md`, and seven more scenarios and new out-of-game
controls leave none of the 221 unverified: 192 ran in Rust in a scenario with an identical trace, 29 are covered by a
difftest whose per-function mutant was caught. "The rest are covered by the out-of-game test" (matrix) held: each of
those functions has its own caught mutant now.

### Found at the merge

- **A latent crash in every module's call counters** (Observed). Clang assumes an `extern` array of 16 bytes or more
  is 16-byte aligned and sums it with `movdqa`; Rust aligned the `[u64; N]` counters to 8. The matrix agent hit it in
  its own test and fixed its module. After the merge the Rust build crashed at the first 5-s report in the pathfinding
  module's counters (a flaw since 2026-12-12 that the new layout exposed), and the camera and combat modules had the
  same. All are now `#[repr(C, align(16))]`. Any Rust static that C++ reads as an array needs the same (AGENTS.md).
- **Each agent invented its own device for C++ member functions**: matrix renames members into an empty derived class
  (`cpp_matrix_ref`), camera renames the class (`cpp_camera`), ghost_rider uses a data-less derived struct, combat uses
  3-line hooks at the top of each body because a member cannot be renamed without editing a shared header. They work;
  a single device would be easier to maintain (Inferred).
- **The CRT's rand state cannot be read** with the UCRT, so each module solved check mode for random draws its own way
  (combat: the C++ runs first and records its draws, the Rust replays them). A shared accessor would help.
- **Done after the round (2026-12-13):** one shared version of each device (`engine/rust/rust_glue.h`, the Rust
  module `glue.rs`) and a rand accessor (`modern/repro_rand.h`), the round-1 modules moved onto them with the log lines
  unchanged, and six functions that draw random numbers now compared in check mode (five of ghost_rider's and
  `matrix::set_random`). Notes: `src/rust/notes/helpers.md`;
  the brief for the next round: `src/rust/notes/README.md`, "Shared helpers".

### What the round says about the speed (Inferred)

- **Per agent, the speed held:** about 5,100 lines in 212 agent-minutes of porting, about 1,450 lines per agent-hour,
  against about 1,000 one at a time, while five agents shared the machine (full x64 builds took about 2 to 3.5 minutes
  instead of 1 min 40 s). These modules were harder than pathfinding (state, random numbers, world changes), so the
  harder modules did not slow the agents down this time.
- **Wall time fell by about the number of agents:** the round took as long as its slowest module (combat, 62 minutes).
  Splitting a large unit across agents would shorten that.
- **The game runs were the bigger saving:** a check-mode soak checks every module at once (14 minutes for 48 levels,
  13:04-13:19 by the results file), and a scenario comparison of all five scenarios takes about 3 minutes per build. About 30 minutes of game
  runs covered five modules, against about 2 hours per module before. (Corrected 2026-12-13: the 2 hours was the
  pilot's day, debugging of the test tools included. The second module's game runs on 2026-12-12 took about 40
  minutes: the walk and the door test, and two 48-level soaks of 14 minutes each, 17:46-18:00 and 18:01-18:16 by the
  results files. So five modules one at a time would be about 3.5 hours of game runs, against about 45 minutes here with
  the Rust-only soak; the saving is about 4 to 5 times, not 15.)
- **What did not get faster:** the lead's merge and per-module checks (about 20 minutes in all), the fixes found at the
  merge, and writing scenarios that reach the functions that never ran.
- At this round's pace the remaining game and engine (about 144,000 code lines, less the 7,300 ported) would be about
  95 agent-hours of porting, plus integration and scenario work that this round does not measure well. The harder
  questions remain those of [With parallel agents](#with-parallel-agents-2026-12-13): ownership of data (still all
  C++'s), coverage, and modules that call back and forth.

### Coverage after round 1 (2026-12-13)

**Summary (Observed, 20:40 to 21:22):** one agent with the game to itself put every one of the round's 221 ported
functions into one of three classes, with the evidence per function in `src/rust/notes/coverage.md`:

| Module | (a) ran in Rust in a repeatable scenario, trace identical | (b) difftest, and a mutant of that function caught | (c) unverified |
|---|---|---|---|
| ghost_rider | 38 of 39 (29 before) | 1: `ghost_script_hook` (empty) | 0 |
| combat | 55 of 58 (48 before) | 3: `send_net`, `apply_net_exchange` (multiplayer, stand-ins only), `update_special` | 0 |
| camera | 41 of 41 (37 before) | 0 | 0 |
| khosani_lab | 45 of 45 (28 before) | 0 | 0 |
| matrix | 13 of 38 (13 before) | 25 (17 have no caller in the source) | 0 |

- **Seven new scenarios** (`tools/repro/`, [Repeatable runs](repeatable-runs.md#the-coverage-scenarios-2026-12-13)):
  the rider's stage changes and death, its console commands, combat skills, the Phoenix Rider's arrows, the Serpent
  Rider's whip, the camera's F12 / slew / teleport paths, and every room trigger and the flipper puzzle of the lab.
  Each identical twice on the plain build, identical on `--rust` and on `--rust-check`; the check build found 0
  differences in every module (ghost_rider compared 7,775 to 14,701 calls per rider scenario, against 4 in the
  round's soak).
- **A ghost_rider difftest** (`tools/rust-ghost_rider-difftest.mjs`): 21 of its functions on stand-ins, 0 differences
  in 300,000 cases; a one-line mutant of each of the 21 caught.
- **Per-function mutants** for the matrix and combat difftests (`tools/rust-mutants.mjs`): all 28 caught.
- **Limits:** a counter shows a call, not the branches (frame-polled functions count every frame); several functions
  ran once; the scenarios use harness and console shortcuts. Found on the way (**Inferred** from the code, Observed
  in the counters): after the Ghost-Dismount cutscene the rider stays at stage 2, because `ghost_set_foot_anims`
  forces `ghost_target_stage = 2`; not checked in the original game.
- About 12 minutes of game runs for 12 scenarios x 4 builds (48 runs of 5.6 to 21 s each, plus starting and stopping
  the game; Inferred from the run times), plus about 15 exploratory runs to find what reaches each function. Finding
  the paths, not running them, was the cost.

### Both merged, run by the lead (Observed, 2026-12-13, 21:27 to 21:52)

The shared helpers (`src/rust/notes/helpers.md`) and the coverage work were merged into one tree (one conflict, in the
notes index; the ghost_rider difftest's crate root needed the shared `glue` module, as the agent had predicted), then:

- `cargo test` 41 passed; the four x64 and 32-bit clang builds `unresolved 0; multiply defined 0`; strict sweep 5,618,
  0 lost; `check.mjs` 0 errors.
- ghost_rider difftest after the merge: 0 differences in 100,000 cases, 21 of 21 mutants caught; `rust-mutants.mjs`:
  25 of 25 (matrix) and 3 of 3 (combat) caught.
- **All 12 scenarios** (the five of round 1 and the seven coverage ones), plain build against `--rust` and against
  `--rust-check`: identical in every frame of all 24 pairs (6,000 / 3,600 / 5,400 / 4,800 / 13,800 / 4,800 / 3,600 /
  4,200 / 6,000 / 6,000 / 3,000 / 4,200 frames). The trace includes the rand state and its call count, so the check
  build's save-and-restore of rand left no mark. No `differs` line in any of the 12 check logs.
- **The five functions newly compared through the rand accessor ran in the game**, summed over the four rider
  scenarios: `ghost_choose_attack` 12,313 compared calls, `ghost_choose_move_target` 31, `ghost_timer_set_random` 15,
  `ghost_timer2_set_random` 10, `ghost_attack_test` 11; 0 differences. `matrix::set_random` was not called.
- **48-level check soak** (21:36 to 21:51): 45 of 48, the same three failures (IonaExt, LPalaceInt, tancredhouse, which
  fail in every build); 0 `differs` lines. Compared calls (this session): matrix 37,510,841; pfgeom 7,775,500;
  pathfinding 718,622; camera 94,391; combat 58,070; ghost_rider 5; khosani_lab 2. The soak does not fight the rider or
  play the lab: the scenarios are those modules' test.
- **Open** (*closed later the same night, see Round 2: it was the test's stand-in, not a read*): the camera's check-wrapper difftest reads uninitialised stack somewhere (its Rust-side counters moved with
  the glue's stack layout while every comparison stayed equal; a `static` check record restores the old output).
  Unknown where; see `src/rust/notes/helpers.md`.

## Parallel round 2 (2026-12-13, night)

**Summary (Observed):** five more modules, about 4,100 code lines, ported at once under the stricter rules the
advisor set after round 1, including the first module where **Rust owns its data** (`localize`, the text tables).
Launched 21:59; all five porters merged by 22:49 (50 minutes); the game agent's reach, scenarios and dual calls
merged 23:15; every game test done 23:58, about **2 hours** from launch to verified. Every one of 25 scenarios was
identical frame for frame between the plain build and both Rust builds, check mode found 0 differences, both 48-level
runs reached 45 of 48 (the three levels that fail in every build), and the string dumps of the 48 levels were
byte-identical. Seven agents: five porters, one game agent (the only one with the game), one side-job agent. Notes per
module: `src/rust/notes/<module>.md`; reach: `src/rust/notes/reach.md`.

### The modules

| Module | Unit | Code lines | Ported | Compared in check mode / trace-only | Porter's time |
|---|---|---|---|---|---|
| localize | vsdk/unnamed_localize_0x503f60.cpp | 535 | 28 | 27 / 1 | 22:00-22:39 |
| party_inventory | game/unnamed_party_inventory_0x46b460.cpp | 623 | 30 | 24 / 6 | 22:00-22:48 |
| ai_think | game/unnamed_ai_think_0x4b5140.cpp | 959 | 32 | 9 / 23 | 22:00-22:41 |
| gametarget | game/gametarget.cpp | 976 | 23 | 13 / 10 | 22:00-22:44 |
| phoenix | game/unnamed_phoenix_0x497ac0.cpp | 1,024 | 38 | 15 / 23 | 22:00-22:41 |

Left in C++: only static initialisers and an empty atexit destructor (no source text to port).

### What changed from round 1 (advisor, 2026-12-13)

- **Shared helpers first** (`src/rust/notes/helpers.md`): one check-mode frame, counter report, depth guard,
  member-function device and aligned-counter macro; and a **rand accessor** (`repro_rand_get` / `repro_rand_set`), so
  functions that draw random numbers can be compared. Every porter used them; none invented its own device.
- **Reach before port:** the game agent built a source-coverage exe (`link-build --profile-units`, clang
  `-fprofile-instr-generate`) and measured, on the C++ build, which functions and branches of the five units the
  scenarios reach. First table at 22:10, ten minutes after launch, while the porters were still on the pre-port check.
- **Exit rule:** every ported function ends (a) run in Rust in a scenario with an identical trace, (b) covered by a
  difftest with a one-line mutant of that function caught, or (c) listed as unverified.
- **Step 4 of the pre-port check** (dual calls against the original): done where the checker can copy the state, or
  struck in the module's notes with the reason.

### Results (Observed, 2026-12-13)

| Test | Result |
|---|---|
| Pre-port check (steps 1-3) | every open and non-matching function read against the disassembly; the reading found no C++ error (but see the dual call of `ai_choose_attack_slot` in the next row: it found one) |
| Step 4, dual calls against the original (game agent) | same: `pick_attack_target`, `goal_do_travel`, `party_spread_attackers` (310 calls), `pick_test_character`, `phoenix_reposition_update`, `phoenix_anim_remap_in`, `phoenix_choose_attack` (310 calls, only 4 past its early exit); **`ai_choose_attack_slot` differs in 4 of 36 calls** by one unit in the last place of the returned float, no memory difference (a float operation order of the C++ against the original, Inferred; Open). *Fixed 2026-12-14 (D27200):* the C++ multiplied by the sign before the constant; the original multiplies the `fpatan` result (64-bit mantissa) by the constant first, so the C++ rounded twice. With the original's order the dual call gave **36 of 36 calls the same** (Phoenix Rider 15, Undead Rider 21; at the old rate of 4 in 36, no difference in 36 has a chance of about 1.5%). The 64-bit build computes the same either way (multiplying by ±1 is exact in SSE): five fight scenarios rebuilt with the fix were identical to the earlier traces on plain, `--rust` and `--rust-check`. The VC6 builds move closer to the original; the function still does not byte-match (its frame). Not possible: `world_mouse_frame` (SummonerFix patches it), `localize_load_names` (loads a file). Struck by the porters: localize (only that one open function), party_inventory (no open function) |
| Difftests, merged tree | 0 differences in every module, rounds 1 and 2 (localize 439,846 compared calls; phoenix, ai_think, party_inventory, gametarget 100,000-300,000 cases each); per-function mutants, rerun on the merged tree on 2026-12-14 (the first figures were the porters' branches): localize 28/28, phoenix 46/46, ai_think 32/32, party_inventory 30/30, gametarget 23/23 caught |
| 25 scenarios, plain against `--rust` and against `--rust-check` (23:15-23:27) | 24 identical in every frame of both pairs (1,600 to 14,400 frames each); the five new porter scenarios repeat (two plain runs identical). `ai_think-stealth` crashes **every** build, plain C++ included. Bisected on 2026-12-14 (plain build): 150 to 200 frames after its first `callt 429410 0x16` (the sneak skill, called directly), a null read in `character_instance::get_anim_root_speed` with animation index -1, from `Character::update_locomotion_anim` / `ai_move_frame` (lldb). Whether a player can reach this through the skill interface is Unknown; not in `game-bugs.md`. Its functions stay class (b) |
| Check mode in the scenarios | 0 differences: ai_think 370,872 compared calls, gametarget 301,703, phoenix 82,095, party_inventory 41,886, localize 34,835; ai_think's event counter "spread slot out of range" (an original uninitialised read, below) 0 everywhere |
| 48-level soak, `--rust-check` (23:28-23:43) | 45 of 48, the same three failures (IonaExt, LPalaceInt, tancredhouse); 0 `differs` lines |
| 48-level soak, `--rust` (23:43-23:58) | 45 of 48, the same three |
| **localize string dumps** (`SUMMONER_LOCALIZE_DUMP`, every slot and table at init and every level change, 3.47 MB) | the check build's C++ instance and its Rust instance byte-identical; the `--rust` build's dump byte-identical to the check build's C++ one. Highest text offset 24,673 of the 40 KB buffer, so the original's one-byte overflow at a full buffer does not happen with the game's tables |
| Builds, sweep | plain, `--rust`, `--rust-check`, 32-bit clang, VC6 `fixed`: `unresolved 0; multiply defined 0`; strict sweep 5,618, 0 lost; `cargo test` 57 passed |

**Coverage of round 2** (functions that ran in Rust in the scenarios, union of the `--rust` runs; the rest are class
(b), none class (c)): phoenix 37 of 38 (not `phoenix_set_dive_point`); gametarget 19 of 23; ai_think 25 of 32 (the
goal handlers for spells, backstab, pickup and three others); party_inventory 25 of 30; localize 23 of 28 (the 5 others
have no caller in the source). Final classes per function: `src/rust/notes/coverage.md`, "Round 2".
- **What the state trace sees (2026-12-14):** it does not hash the world mouse's own globals (hover target, cursor, highlight timer) or the decal pool. gametarget's 13 compared functions are compared over all their writes by check mode, so that does not matter for them; of its trace-only functions, `world_mouse_frame`'s gameplay effects (orders, moves, pickups) reach the hashes but its display-only writes do not: for those it is class (b) only.

### Rust owns the data: what localize shows

- In the `--rust` build the C++ unit compiles to nothing: the pools, hash tables, text buffers and language flags are
  Rust statics, and the two globals other units read (`localize_strings`, every XSTR; `localize_french_punct`, read by
  the font code) are exported from Rust, 16-byte aligned (Observed with `llvm-nm` and the link map by the porter).
- Snapshot-and-restore does not fit a module that owns its state, so the check build runs **two live instances**: the
  C++ one (renamed) writes the public globals, the Rust one a private shadow; every lookup is compared by result class
  and bytes, every load by the whole state.
- The test that matters is not the state trace (it does not see text) but the dump, and it was byte-identical over
  48 levels. The game only runs in English, so the German and French paths are covered by the difftest alone.
- Inferred: ownership was cheap here because the unit's data has one owner and a narrow interface. Units whose data
  many others write (characters, the AI state, the level objects) are the hard case, and none has been tried.

### Found at the merge

- **Two agents wrote the same file names:** the phoenix porter and the game agent both wrote
  `tools/repro/phoenix-stages.txt` and `phoenix-console.txt`. The game agent's (run, repeatable) kept the names; the
  porter's became `phoenix-porter-stages.txt` / `phoenix-porter-console.txt` (both also identical in every build).
- **A shared symbol moved to Rust:** the combat difftest defined its own `localize_strings`; with localize in Rust the
  library defines it, and the link failed (duplicate symbol). The test now uses the Rust table.
- **Cross-module calls checked:** `item_obj_pickup` (from ai_think's `goal_do_pickup`) and `character_equip_item`
  (from phoenix's `phoenix_boss_load`) are trace-only in party_inventory; both callers are trace-only too, so nothing
  runs twice in check mode.
- **An original uninitialised read handled in the Rust builds only:** in ai_think's spread move a slot of 5 or more is
  never wrapped and a direction is read uninitialised; under `RUST_AI_THINK` both sides start it at zero (as the
  pathfinding module did), and a counter reports it. It was 0 in every run. A game-bug candidate, not checked in the
  game; not in `game-bugs.md`.
- **The side jobs:** the camera check-wrapper's "uninitialised read" (round 1, open) was the test's stand-in: its
  `is_enemy` answered from a bit of the character's address, which moved with the static data. Fixed in the test; the
  camera's Rust was never at fault. The Undead Rider's missing stage 3 after the dismount cutscene is the original's
  behaviour (`ghost_set_foot_anims` and `ghost_update_stage` byte-match; Sum.exe stores 2 in both stage variables) -
  not a decompilation error; whether it is a bug is Unknown and it is not in `game-bugs.md`.
- **The game agent's Rust-only soak** (before the merge, on the refitted round-1 modules) failed one level more than
  usual, lenele1b, at a null read in `character_instance::get_anim_length` from `Character::on_death`, the same place
  as the three known failures; it passed in four reruns (two `--rust`, two plain) and in both soaks above. Unknown.

### What the round says about the speed (Inferred)

- **Porting:** five agents, 39 to 48 minutes each, for 4,117 code lines: about 1,100 lines per agent-hour while
  sharing the machine, close to round 1's 1,450 for harder code with more required tests (mutants per function).
- **The game is now the bottleneck.** The porters were done at 22:48; the game agent, the only one allowed to run the
  game, finished at 23:14, and the lead's game tests could only start then. From launch to verified: about 2 hours;
  porting was 50 minutes of it, game tests about 70.
- **The game tests themselves are fast:** 25 scenarios on three builds plus repeats in 12 minutes (the repeatable
  mode runs faster than real time), two 48-level soaks in 30.
- **Next round:** split the game agent's work so the reach table comes first (it did, at 22:10) and the extra
  scenarios and dual calls do not hold the game while the lead waits; or let the lead run the merge tests in a second
  test folder if the single-instance rule allows (it does not, Observed in AGENTS.md: the game is single-instance per
  machine).

## Parallel round 3 (2026-12-14)

**Summary (Observed):** fourteen more modules in one round of 15 agents, the owner's request. About 13,600 code
lines by this round's count, which counts higher than round 2's (ai_think: 1,203 lines here, 959 there), so about
11,000 by round 2's count, 2.7 times round 2. Three of the modules move data other C++ writes into Rust ownership:
- the object slots and the item-object pool;
- the AI groups;
- the character pool, which most of the game writes.

**Times:**
- Launched 16:39.
- The last porter finished at 18:03; most of the time after 17:30 was waiting for the build lock.
- All 15 branches merged by 18:05.
- The 56 scenarios on three builds finished at 18:41; the two 48-level soaks at 19:12.

**Results:**
- 54 of the 56 scenarios are identical frame for frame on plain, `--rust` and `--rust-check`. Check mode found 0
  differences in about 586 million compared calls of the round-3 functions.
- The other two scenarios, written by porters and not run before the merge, crash every build, plain C++ included.
- The pre-port reading found three decompilation errors, now fixed: D27201, D27202 and D27203. Two of them change the
  64-bit game.

Plan: `src/rust/notes/round3-plan.md`; notes per module: `src/rust/notes/<module>.md`; coverage: `coverage.md`,
"Round 3".

### The modules

| Module | Unit(s) | Ported | Compared / trace-only | Porter's end |
|---|---|---|---|---|
| ai | game/ai.cpp | 80 | 34 / 46 | 17:55 |
| ai_combat | game/unnamed_ai_combat_0x4bce60.cpp | 28 | 12 / 16 | 17:38 |
| ai_move | game/unnamed_ai_move_0x4b1410.cpp | 17 | 7 / 10 | 17:37 |
| boss_ai | game/boss_ai.cpp | 57 | 37 / 20 | 17:58 |
| serpent | game/unnamed_serpent_0x495290.cpp | 45 | 22 / 23 | about 18:00 |
| tiger | game/unnamed_tiger_0x499e50.cpp | 50 | 27 / 23 | 17:44 |
| small_bosses | Giant Salamanka, Murod, Murod Oni | 51 | 31 / 20 | 17:52 |
| player | game/player.cpp | 23 | 14 / 9 | 17:50 |
| items | game/items.cpp | 29 | 25 / 4 | 17:30 |
| vecquat | vsdk vector and quaternion | 81 | 81 / 0 | 17:53 |
| character_instance | vsdk/character_instance.cpp | 49 | 43 / 6 | 18:03 |
| objects (Rust owns the data) | game/objects.cpp | 27 | 14 / 13 | 17:50 |
| ai_groups (Rust owns the data) | game/unnamed_ai_groups_0x492b00.cpp | 18 | 10 / 8 | 17:50 |
| characters (Rust owns the data) | `living_entity_pool` of game/living_entity.cpp | 1 + 3 helpers | creation compared | 17:49 |

Every porter started at 16:39. The other two agents:
- **The game agent (16:39-17:33)** built the reach of the 16 units and wrote the fight scenarios: the Tiger Rider
  (40 of 50 functions reached, against 18 before), Murod and Murod Oni, and longer runs for the late bosses. Luminar
  and Titus never start their fights in 12,000 frames. It also ran the scenario writer's 16 scripts twice each.
- **The scenario writer (16:39-17:01)** wrote 16 scenarios with no clicks. Two crashed every build, plain included,
  because a `summon` fell in a cutscene; the game agent moved them 1,500 frames later.

### How the round differed from round 2

- **Reach first:** the lead measured the reach of 29 candidate units before launch and chose the modules from it. A
  first measurement was invalid: the coverage exe's `.addr` file was missing, so every agent command with a Sum.exe
  address failed after its 10 s wait. Since then every exe goes into the test folder with its `.addr` (AGENTS.md).
- **The build lock:** at most two link builds or sweeps at a time across 15 agents on 8 threads.
- **Shared data:**
  - objects and ai_groups: one copy, exported from Rust under the C names. Check mode snapshots the state, runs the
    Rust, restores, runs the C++ and compares.
  - characters: there is no second copy to compare. The Rust checks its own view of the pool and both lists against
    the C++'s at every level load and every 5 s. The check build compares the Rust's slot and name choice with the C++
    create's.

### Results (Observed, 2026-12-14)

| Test | Result |
|---|---|
| Builds, merged tree | `--rust`, `--rust-check`, plain x64: unresolved 0, multiply defined 0; cargo test 97 passed |
| Difftests, merged tree | 0 differences in all 22, rounds 1-3 (vecquat alone 40.5 million comparisons on the porter's run). Per-function mutants on the merged tree: 614 of 614 for round 3 (ai 80, vecquat 81, tiger 65, boss_ai 63, small_bosses 61, serpent 57, character_instance 49, items 29, ai_combat 28, objects 27, player 23, ai_groups 18, ai_move 17, characters 16), and every round-1 and round-2 table again |
| 56 scenarios, plain against `--rust` and against `--rust-check` | 54 identical in every frame of both pairs (1,200 to 14,400 frames each). Every new scenario repeats on two plain runs. `items-popup` and `player-console` crash every build, plain included; the fault is in the scenarios (harness calls), not in the port |
| Check mode in the scenarios | 0 differences. Round 3: about 586 million compared calls. Among them: character_instance 327 million, objects 152 million, vecquat 56 million (sampled), ai 34.5 million, player 11.6 million, boss_ai 3.5 million, items 1.6 million, ai_move 474,000, ai_combat 245,000, tiger 124,000, serpent 96,000, small_bosses 69,000, ai_groups 21,000, characters 7,000. Rounds 1-2 again 0 (combat 559,860 compared calls) |
| 48-level soak, `--rust-check` and `--rust` | 45 of 48 each, the same three failures as every build (IonaExt, LPalaceInt, tancredhouse); 0 `differs` lines |
| Merged plain against round 2's plain (24 scenarios) | 12 identical and 12 different. With D27201 and D27202 reverted, all 24 are identical. So these two fixes cause every difference, and nothing else in the round changes how the plain game plays |
| Coverage | 462 of 559 ported functions class (a), the rest (b), none (c) |
| Strict sweep, VC6 and 32-bit builds | `VC6_STRICT=1 check.mjs`: 5,618 matched, 0 lost; `--config fixed` and the 32-bit clang build: unresolved 0, multiply defined 0 |

### Found in the round

- **Three decompilation errors, fixed** (src/decomp/include/DECISIONS.md):
  - **D27201** (ai, `cast_effect_track_add`): the 64-bit build rounded a spell effect's time twice; one unit in the
    last place off for about 58% of frame counts. The fix is in the 64-bit build only.
  - **D27202** (ai_move, `follow_path`): a distance summed in a different order from the binary. This also changes
    the 64-bit build.
  - **D27203** (ai_move): VC6 only.
  - All three come from reading the float operations against the disassembly, the step round 2 had missed (D27200).
- **Original behaviour the counters see in normal play** (Observed in the scenarios; not checked as player-visible
  bugs, so not in game-bugs.md):
  - `ai_group_remove_member` writes -1 past `members[]` into other fields of the group, 0 to 7 times per scenario.
  - The animation code sets bones from a quaternion that is never written, and writes `blend[-1]`, up to 5,899 times
    per scenario.
  - The animation code uses an index outside the animation table up to 3 times per scenario.
  - Under `RUST_CHARACTER_INSTANCE` both sides use the identity quaternion and skip the write. Under `RUST_AI_COMBAT`
    both sides zero a never-initialised list. So in those two builds the C++ differs from plain, and yet every trace
    was identical.
- **The stealth crash, explained from the code** (ai_move, not run): sneaking sets flag 0x400 before it looks up the
  sneak-in move, so `update_locomotion_anim` asks for the cloaked-sneak animation, which Joseph presumably lacks
  (-1). The original has the same code. Whether a player can reach it is still Unknown.
- **Never possible in the original** (Inferred from the code): the Serpent Rider's illusion (the only store to its
  sub-mode writes 0x20), three AI goal types that nothing creates, and a knock-down branch an earlier check always
  refuses.
- **Harness:** the camera difftest's missing-symbol test matched any name with "camera" in it, and failed at the
  merge on the player module's shim. It now matches the module's own names. ai_combat renamed its exports after a
  clash with round 1's combat. The two serpent scenarios with the same name became `serpent-console` (the writer's)
  and `serpent-porter-console`.
- **A one-frame difference on the coverage build:** all 29 units profiled, against plain, in the Phoenix-save
  scenarios (frame 3), combat-serpent (frame 464) and tiger-fight (frame 848). The frames before and after are
  identical. Smaller coverage builds and every normal build show no difference. Cause Unknown (memory layout is the
  candidate). Moving 365 KB of character memory into Rust changed nothing in the 56 scenarios.

### What the round says about the speed (Inferred)

- **Porting:** 13 porters, 51 to 84 minutes each, with every one done within 84 minutes of launch, for about 13,600
  code lines. That is about 650 lines per agent-hour, half of round 2's rate. The difference is the wait: 78 lock
  grants waited about 506 agent-minutes in all, up to 16 minutes for one grant and up to 70 minutes for one agent.
  Without the wait the rate would be close to round 2's.
- **The game was no longer the bottleneck:** the game agent and the scenario writer worked beside the porters, and
  the lead's 56 scenarios on three builds took 37 minutes, the two soaks 15 minutes each.
- **From launch to verified:** about 2.5 hours for 14 modules, against about 2 hours for 5 in round 2.
- **For round 4:**
  - a fair lock queue, and more slots while porting;
  - per-module prefixes on exported names;
  - porters' scenarios run before the merge;
  - a list, at launch, of the modules that change C++ behaviour under their own define.

### Dual calls against the original (Observed, 2026-12-14, 19:17-19:54)

One agent ran them on Sum-orig.exe with SummonerFix's checker. Each hybrid DLL was built from the merged main with
`--only`. The checker runs our VC6 build of a function against the original's, so these results speak for the VC6
code. The 64-bit build differs from VC6 only where the notes say so.

| Function | Save | Same / differ |
|---|---|---|
| `follow_path` 0x4b3010, with D27202 | 02 | 100 / 0 |
| `follow_path` with D27202 reverted (scratch copy) | 02 / 01 / 09 | 146 / 0, 17 / 0, 300 / 0 |
| `mode_traveling_frame` 0x4b4100 | 01 | 53 / 0 |
| 0x4b2af0, 0x4b15a0 (ai_move) | 09 | 100 / 0 each |
| `avoid_characters` 0x4b1aa0 | 09 | **98 / 2** |
| `cquat::multiply` 0x522a40 | 09 | 60 / 0 |
| `random_unit_vector` 0x524650, `random_direction` 0x5246a0 | 09 | 100 / 0, 8 / 0 |
| 0x4bda50, 0x4bdce0 (ai_combat) | 09 | 100 / 0 each |
| `approach_attack_slot` 0x4bd2a0 | 04 | 100 / 0 |
| `tiger_anim_remap_in` 0x49c130 | 12 | 100 / 0 |
| 0x495d00, 0x49c610 (serpent) | 11 | 100 / 0, 1 / 0 |
| `cast_effect_track_add` 0x4750b0 | 09 | 6 / 0 |
| `ai_state::load` 0x4747e0 | pt-01, at load | 50 / 0 |
| `boss_move_in_range_dispatch` 0x4a0ea0 | 04 | 20 / 0 |
| 0x4b3c80, 0x4bea80, 0x496330; 0x4a0ea0 on save 18 | | 0 calls (not reached in these saves) |

- **`avoid_characters`:** in 2 of 100 calls our VC6 build wrote `steer_side` (ai_state +0x20c) one unit in the last
  place off the original: 0x31 against 0x30, and 0xD0 against 0xCF. The ai_move notes had predicted this before the
  run: the original keeps `overlap` on the x87 stack. It is a VC6-only difference, not fixed. The 64-bit build and the
  Rust do not have that x87 behaviour; whether they match the original there is Unknown.
- **D27202 is not decided by the dual calls.** Fixed and reverted, `follow_path` matched the original in every call
  (563 calls). The changed line runs only when a direct walk to a path node fails, and its result is rounded to a
  float local, so these scenarios apparently never produce a difference. The fix rests on the reading of the binary
  (DECISIONS.md).
  *Correction (2026-12-15, round 4 step 0, Observed):* the line does not run "only when a direct walk fails": a probe
  build counted it in 605 of 666 calls on saves 07, 08 and 02, and the two summing orders never gave a different sum
  there (40 million random cases: 13,133 different sums, 0 different float lengths). Dual calls: 482 of 482 match the
  original with D27202, 308 of 308 with it reverted. The game cannot tell the two orders apart; D27202 stays as the
  binary's instruction order (src/rust/notes/ai_move.md).
- **`cquat::multiply`:** the VC6 path matches the original (60 calls). The 64-bit build keeps `w1*w2` in double where
  the original rounds it to float (src/rust/notes/vecquat.md). That is not tested here and not fixed. It is an open
  item of the same kind as D27201.
  *Update (2026-12-15, round 4 step 0, Observed):* tested and fixed as **D27204**. The 64-bit build was one off in a
  unit cquat in about 1 call in 2,100 (out-of-game test, 5 million pairs); three differences from the original (the
  1/16383 constant as a double, `w1*w2` kept in double, the dot product rounded). After the fix 0 in 5 million, and 0 of
  56 recorded game calls on save 09 (2 before). The other cquat functions still use the double constant, untested
  (src/rust/notes/vecquat.md).

## Parallel round 4 (2026-12-15)

**Summary (Observed):** ten more modules in one round of twelve agents: obstacle avoidance, the AI goals and doors,
spell casting, gameplay and experience, five late bosses, Evil Joseph and the cutscene camera, the Tentacle Beast,
skeleton loading and the cutscene player. 451 functions (and the experimental grab's 27 helpers), from 16 files of
15,886 whole-file lines at the prep commit (three of them partly ported); round 3 was 16,426. With rounds 1-3, 1,430
functions in 36 modules.

**Times:**
- Step 0, before launch (05:57-06:34): the FIFO lock, the trace investigator, the decisions agent (D27204) and the
  reach survey of 13 units.
- Launched 06:34. Porters ended 07:11-07:48. Nine porter branches were merged by 07:47.
- The tenth, pyrul_machival, stopped at 07:11 without committing. The lead found its work uncommitted at 09:34, ran its
  last two checks and merged it at 09:36, with the game agent's branch (its 3-hour budget ended at 09:34).
- Merged tree verified 09:37-09:39; the scenarios on three builds 09:41-10:29; the reverted-fix runs until 10:41.

**Results:**
- All 84 scenarios that complete are identical frame for frame on plain, `--rust` and `--rust-check`. Check mode
  found 0 differences in about 1,005 million compared calls of all four rounds' modules, 69.7 million of them round 4's.
- The pre-port reading found eight decompilation errors, now fixed: D27205-D27212. Two are layout errors of the 64-bit
  build in spell hits; one changes the VC6 build.
- The merged plain build differs from the plain before the round in 48 scenarios. With the four fixed units put back to the prep
  commit, all 48 are identical to round 3's plain. So the fixes (D27204-D27206, D27208-D27212) cause every difference.

Plan: `src/rust/notes/round4-plan.md`; notes per module: `src/rust/notes/<module>.md`; coverage: `coverage.md`,
"Round 4".

### The modules

| Module | Unit(s) | Ported | Compared / trace-only | Porter's end |
|---|---|---|---|---|
| avoidance | game/unnamed_avoidance_0x4a6710.cpp | 67 | 57 / 10 | 07:39 |
| goals_doors | game/unnamed_goals_doors_0x475180.cpp | 65 | 47 / 18 | 07:34 |
| spells | game/spells.cpp | 36 of 43 | 20 / 16 | 07:42 |
| gameplay | game/gameplay.cpp, the experience unit | 42 of 47 | 6 / 36 | 07:25 |
| pyrul_machival | Pyrul, Machival | 52 | 28 / 24 | stopped 07:11; finished by the lead |
| late_bosses | Evil Urath, Luminar, Titus | 72 | 29 / 43 | 07:36 |
| tentacle | the Tentacle Beast | 24 + 27 grab helpers | 7 / 17 | 07:31 |
| evil_joseph | Evil Joseph, the cutscene camera | 26 | 18 / 8 | 07:25 |
| skeleton | vsdk/skeleton.cpp, vsdk/character.cpp | 48 of 62 | 28 / 20 | 07:48 |
| cutscene | game/unnamed_cutscene_0x434900.cpp | 19 | 3 / 16 | 07:11 |

The other two agents:
- **The game agent (06:34-09:34)** checked that the coverage build plays as plain, ran every porter's and the
  writer's scenario twice on plain before the merge, and wrote fights: `tentacle-fight` (46 of the Tentacle Beast's 52
  functions with the grab, against 16) and `late_bosses-luminar-fight` (22 of Luminar's 23; the test save's script
  waits for a second "go", sent with `callstr`). Titus never starts his fight: he stays character type 4.
- **The scenario writer** wrote 17 scenarios; 15 repeat on plain. Of the round's crashes, two were the harness's
  (`out()` in modern/agent.cpp overran its buffer on long `doors` listings; fixed, and `writer-doors-console` now runs),
  the others are scenario errors (a NULL name into `cmd_character`, a missing `$npc034`, a second harness `summon`).

### How the round differed from round 3

- **Step 0 first:** the trace differences round 3 left open were explained before launch (`blend_bone_keys` reads a
  never-written quaternion: stack garbage in the plain builds, the identity in the Rust ones;
  src/rust/notes/trace-differences.md), and `cquat::multiply` was fixed (D27204).
- **The lock:** a queue in arrival order with four build slots and one game slot. During porting, 173 build grants
  waited 76 minutes in all (at most 98 s for one grant, 16 minutes for the slowest agent), against about 506
  agent-minutes in round 3.
- **Names:** every export is `rs_<module>_*`; no clash at the merge.
- **Porters' scenarios ran before the merge**, on the game agent's queue.

### Results (Observed, 2026-12-15)

| Test | Result |
|---|---|
| Builds, merged tree | `--rust`, `--rust-check`, plain x64, the 32-bit clang build, `--config fixed`: unresolved 0, multiply defined 0; cargo test 130 passed |
| Difftests | 0 differences in all ten new ones on the merged tree; each porter's mutants all caught (577) |
| 86 scenarios, plain against `--rust` and `--rust-check` | 84 identical in every frame of both pairs. `player-console` and `items-popup` crash every build, as in round 3. Not run: `ai_think-stealth`, `writer-gameplay-character`, `avoidance-console` |
| Check mode in the scenarios | 0 differences, about 1,005 million compared calls in all; round 4: avoidance 57.0 million, goals_doors 6.0 million, skeleton 3.5 million, evil_joseph 1.1 million, spells 780,000, tentacle 544,000, gameplay 512,000, late_bosses 143,000, cutscene 122,000, pyrul_machival 60,000 |
| Undefined-behaviour counters of the ten modules | 0 in every scenario. The Pyrul and Machival porter had expected its offense-point reads at index -1 to show; they did not (notes, correction) |
| Merged plain against the plain before the round (round 3's traces, or the game agent's for new scenarios) | 35 identical, 48 different, 3 without a reference (the two crashes and `writer-doors-console`, which crashed before the harness fix); with the four fixed units reverted all 48 identical |
| Coverage | 377 of 451 ported functions class (a), the rest (b), none (c) |
| Strict sweep | `VC6_STRICT=1 check.mjs`: 5,618 matched, 0 lost |

### Found in the round

- **Eight decompilation errors, fixed** (src/decomp/include/DECISIONS.md; numbered at the merge, the porters' numbers
  in the entries):
  - **D27205 and D27212** (64-bit build only): two copies into a spell hit used the 32-bit offset +0x1c, where the
    64-bit layout has its field at +0x2c, so they wrote over `item` and `power`. D27205 is in `FX_FILL_HIT`, which
    builds the hits of spell areas and missiles in every fight with spells; D27212 is in `spell_cast_launch_effects`.
  - **D27206** (clang builds): Luminar's reaches rounded twice.
  - **D27207** (VC6 build): a triggered spell's hit height rounded once where the original rounds twice.
  - **D27208-D27211** (64-bit build only): values the original keeps on the x87 stack, rounded to float first. One of
    them, D27208, gives a combat skill's spell one level less at some chain counts (13 against 12 at chain 2, level 30;
    Observed in a test).
- **Harness:** the agent's `out()` buffer overflow (fixed in both hosts); the lead's fix first used `strnlen`, which broke
  the 32-bit clang build (VC6's headers lack it) and was replaced by `memchr` at the merge.
- **Open** (in the notes, not fixed): four 64-bit rounding spots in avoidance and a VC6 difference in
  `add_primitive`; goals_doors' `matrix3_unpack_orientation` rounding (multiplayer only); evil_urath's and
  luminar_beam_start's `(float)` compares; the other cquat functions with the double constant; `titus_ai_select_action`
  has no check against the original; a possible original bug in skeleton's LOD reload path.

### Dual calls against the original (Observed, 2026-12-15, 10:42-11:23)

One agent ran the porters' requests on Sum-orig.exe with SummonerFix's checker (the current `dinput.dll`) and a hybrid
DLL built from the merged main with `--only`. As in round 3 these test the VC6 code; the 64-bit-only fixes
(D27205-D27206, D27208-D27212) are not seen by them.

| Function | Save | Same / differ |
|---|---|---|
| `spell_target_value` 0x47f2a0, `spell_roll_amount` 0x47f4d0 | 09 / 19 | 15 / 0 and 14 / 0; 35 / 0 and 25 / 0 |
| 0x4aa400, 0x4a6b90, 0x4a6f90, 0x4a6e00, 0x4a6d20 (avoidance) | 04 | 135 / 0, 300 / 0, 2 / 0, 300 / 0, 300 / 0 |
| 0x4a6bf0 (avoidance, circles) | pt-35 | 300 / 0 |
| `ai_goal_evaluate` 0x475830, `door_find_floor_point` 0x476ab0 | pt-11 / 09 | 339 / 0 and 81 / 0; 400 / 0 |
| `pyrul_choose_attack` 0x4b8da0 (does not byte-match) | 19 | 300 / 0 |
| 0x4c6d10, 0x4c7960 (tentacle) | 02 | 4 / 0, 200 / 0 |
| `xp_level_up_gains` 0x489ac0 | pt-08 | 5 / 0 |
| `spell_cast_execute` 0x47c5d0 (holds D27207) | 09 / 04 | 6 / 1; 13 / 8 |
| `avoid_add_primitive` 0x4a9eb0 | 04 / pt-35 | **0 / 2; 1 / 7** |
| the same, a scratch copy with the original's y rounding | 04 / pt-35 | 10 / 0; 10 / 0 |

- **`spell_cast_execute`:** every difference is in the bitmap manager and texture state (`bm_bitmaps`, its hash
  table and lists, the name pool, the bound OpenGL texture, texture ids copied into effect records): the lazy loading
  of a texture on the first call, which the checker cannot undo (Inferred). No difference elsewhere. It can be dual
  called only with `[Fixes] SpellHitSoundPosition=0`, since SummonerFix's K300 patch sits inside it. Whether D27207's
  branch (a weapon or armour triggered spell) ran is Unknown.
- **`avoid_add_primitive`, a VC6 decompilation difference:** our VC6 build writes floats in `avoid_seglists` 1 to about
  50 units in the last place off the original. The original rounds every y partial sum to a float (`fstp` at 0x4a9f59
  for the box; for the circle also `a.y*k` and `b.y*k`, 0x4aa058 and 0x4aa0ca); our code keeps them on the x87 stack.
  This is the difference the avoidance porter had predicted (src/rust/notes/avoidance.md). Not fixed yet: the scratch
  copy used a volatile-float helper, not a source form; the 64-bit build and the Rust round once per float operation
  already (Inferred), so they are unaffected.
- Not run: 0x47f4d0 on save 08 (the Giant Salamanka fight did not start), save 18 (needs the carpet clicks). A run on
  save 04 with two harness `summon` commands crashed at the second, also with no hybrid DLL loaded: a harness problem.

### What the round says about the speed (Inferred)

- **Porting:** ten porters, 37 to 74 minutes each, about 9.4 agent-hours for 15,886 whole-file lines: about 1,700 per
  agent-hour, about twice round 3's rate in the same measure (about 790; round 3 gave its rate as 650 code lines per agent-hour). The lock wait
  fell by more than five times.
- **From launch to verified:** about 4 hours, against 2.5 in round 3. The work was done by 07:48; the rest was waiting
  for a porter that had stopped silently and for the game agent's fixed budget. A porter that stops without a report
  has to be noticed sooner (its branch and folder had not changed since 07:11).
- **For round 5:** check every agent's folder for activity every 30 minutes; end the game agent when the porters are
  done rather than at a fixed budget.

## Parallel round 5 (2026-12-15)

**Summary (Observed):** the first round of the full rewrite ([The full Rust port](rust-full-port.md#revised-plan-2026-12-15)),
with 14 agents and a fifteenth for the dual calls. It had two parts:
- **Eight porting modules:** the character tables (Rust now owns their mutable records, about 640 KB), pathfinding
  visibility and the game states, conversations, effects, effect memory, the particle systems, the parser and
  strings, and the character mesh renderer. They come to 392 functions from 13,978 whole-file lines; the two code pilots add 32.
- **Four pilots:**
  - the main menu, the first interface screen, with a new screen-state check;
  - `modern/registry.cpp`, the first host unit, through the crate's first dependency, `windows-sys`;
  - script state in the trace;
  - the inversion spike, a cargo-built exe.

All four pilots passed. With rounds 1-4, 1,854 functions in 46 modules are in Rust.

**Times:**
- Launched 21:25 from the prep commit 3dfb832.
- The spike ended at 21:45. The porters ended 22:18-23:10. The other pilots ended 22:15-22:53.
- Nine branches were merged at 22:58. The rest were merged one at a time by 23:42.
- The dual calls ran 22:58-23:51.
- The merged tree's builds, strict sweep and difftests ran 23:16-23:21.
- The scenarios on three builds ran until 01:27 on 2026-12-16 (a first start was stopped and restarted, below).

**Results:**
- Check mode found **0 differences** in about 1,602 million compared calls over all five rounds' modules; 241 million
  of them are round 5's.
- 101 of 109 scenarios are identical frame for frame on plain, `--rust` and `--rust-check`. `items-popup` crashes on
  every build, as in rounds 3 and 4. The other seven differ the same way on `--rust` and `--rust-check`. Both causes
  are reads of values the original never writes, and they are explained below.
  *Corrected 2026-12-16:* this said 102. `trace-diff` compares the frames both traces have, so `items-popup`, which crashed
  on all three builds at frames 1,574, 1,610 and 1,551 (its script runs to 1,970), was counted as identical. Every
  other scenario's three traces have the same length.
- The round made 19 rounding fixes for the 64-bit build (D27213-D27228, D27230-D27232) and fixed one decompilation error in every
  build (D27229). Several of these change the plain 64-bit game, so the merged plain build differs from the plain
  before the round in most scenarios. That is expected, as in round 4.

Plan: `src/rust/notes/round5-plan.md`. Notes per module: `src/rust/notes/<module>.md`. Coverage: `coverage.md`,
"Round 5".

### The modules

| Module | Unit(s) | Ported | Porter's end |
|---|---|---|---|
| characterinfo | game/characterinfo.cpp and its table code | 65 of 70; Rust owns the records, moves, multiplayer copies and the cast-spell list | 23:10 |
| visibility_states | engine/ai/pathfinding_visibility.cpp, the boot, title and load-game states | 25 (12 compared, 13 trace-only) | 22:18 |
| conversation | conversation.cpp, conversationctl.cpp | 51 (28 / 23) | 22:28 |
| fx | the game's effects | 54 (15 / 39) | 22:50 |
| effect_mem | vsdk/geom/effect_mem.cpp | 37 (31 / 6) | 22:51 |
| vfx | the vfx, emitter and mesh units | 45 of 48 (30 / 15) | 22:53 |
| parse_strings | the table parser, the String unit, plainstring | 103 (99 compared) | 23:03 |
| ca_mesh | the character mesh renderer | 12 (7 / 5) | 22:37 |

| Pilot | Result (Observed) | End |
|---|---|---|
| Inversion spike | A cargo-built exe, whose Rust `main` calls the existing C++, plays `walk-masad` identically to `--rust` over 4,800 frames (also with `std`). Branch `worktree-agent-a5fc515b51d9ebecb`, not merged: a spike | 21:45 |
| Script state in the trace | `[Debug] StateTraceScripts=1`. With the key off the trace is byte-identical. A planted fault was caught at frame 2,903. The 48-level run twice gave identical traces, and plain against `--rust` with the key on was identical (src/rust/notes/scripts-check.md) | about 22:15 |
| Registry (`modern/registry.cpp`, 17 functions) | `windows-sys` links through raw-dylib with no change to the tooling. `RegistryDump` gave identical dumps in 3 builds and 2 inis. Check mode: 402 calls, 0 differences. 24 of 24 mutants caught | 22:50 |
| Main menu (15 functions) | The screen trace was identical on plain and `--rust`. The state hash alone missed a fault that only changes what is drawn; the draw hash (`ScreenTraceDraws`) caught it. Check mode: 1,372 calls, 0 differences | 22:53 |

The other two agents:
- **The game agent** checked that the coverage build plays as plain, and ran 24 of the porters' scenarios twice
  each (all repeat).
  - **Multiplayer reach: no.** Only 7 of 372 multiplayer functions run in single-player play, all of them
    initialisation or early returns. So the multiplayer code cannot be checked in the game the way the rest is
    ([One code base](rust-full-port.md#one-code-base-owner-2026-12-15): multiplayer last).
- **The scenario writer** wrote 17 scenarios, and all repeat. They reach 30 of the 74 round-4 functions that had no
  scenario. The other 44 have no path in single-player play: 22 are multiplayer only, 11 have no caller, the rest
  need states the harness cannot set up.

### Results (Observed, 2026-12-15 and 2026-12-16)

| Test | Result |
|---|---|
| Builds, merged tree | `--rust`, `--rust-check`, plain x64, the 32-bit clang build, `--config fixed`: unresolved 0, multiply defined 0 (the 32-bit clang build needed two fixes in `modern/screen_trace.cpp`, below); cargo test 154 passed |
| Strict sweep | `VC6_STRICT=1 check.mjs`: 5,618 matched, 0 lost |
| Difftests | 0 differences in all ten new ones on the merged tree; each porter's mutants were all caught (434; [tools](rust-port-tools.md#round-5-added-2026-12-15)) |
| 109 scenarios, plain against `--rust` and `--rust-check` | 101 identical in every frame of both pairs; `items-popup` crashes every build (rounds 3-4 too; *corrected 2026-12-16* from 102, which counted it); 7 differ, the same way in both pairs (below). Not run: `ai_think-stealth`, `writer-gameplay-character`, `avoidance-console`, `player-console` (they crash or stop on plain, rounds 3-4) |
| Check mode in the scenarios | 0 differences, about 1,602 million compared calls in all. Round 5: parse_strings 104.5 million, conversation 39.2 million, effect_mem 34.0 million, vfx 27.0 million, fx 16.2 million, ca_mesh 14.9 million, characterinfo 5.6 million, mainmenu 32,000, registry 4,200, visibility_states 111 |
| Merged plain against the plain before the round | 64 different, 22 identical, 23 without an old trace (counted 2026-12-16), as expected from the rounding fixes that change plain (D27216-D27227, D27228, D27231; Inferred). No run with the fixed units reverted was made this time, so it is not shown that the fixes cause every difference; that run is round 6's step 0. *Done 2026-12-16 (Observed):* with D27213-D27232 reverted (the units, vfx.h and vk_scene_mesh.cpp back at 3dfb832), 59 of the 64 are identical to the old plain in every frame; the other five are the four Phoenix scenarios (frame 4, the never-written quaternion) and gametarget-mouse (frame 1,981, the never-written side.y), whose stack garbage depends on the build (Inferred). So the rounding fixes cause every other difference |
| Coverage | 295 of 424 functions class (a) (*corrected 2026-12-16* from 297, which also counted functions only the C++ side ran) (coverage.md, "Round 5"); none class (c) |

**The seven scenarios that differ:**
- **`gametarget-mouse`:** frames 2,065-2,070 differ, in the camera, while a conversation opens. Conversation's event
  counter shows 180 reads of `side.y` in `conversation_camera_compute_shot`, a value the original never writes. Under
  `RUST_CONVERSATION` both sides read it as 0.0; plain reads whatever the stack holds. That this read causes the
  difference was first Inferred, with no define to test it. *Tested 2026-12-16 (Observed):* on the settled reference
  build (`--define SETTLE_UNINIT`, [tools](../tools.md)) this scenario is identical to `--rust` in every frame. The
  owner chose to leave the C++ as it is, so this difference stays (src/rust/notes/conversation.md).
- **The six Phoenix Rider scenarios** (save 09): only frame 4 differs, in each of the six (counted from all eighteen traces). The cause is the Phoenix Rider's position and
  orientation for that one frame; from frame 5 on the runs match again.
  - The runs repeat: plain twice and `--rust` twice each gave identical traces.
  - A plain build with `--define CI_RESULT_IDENTITY` is identical to `--rust` in every frame of a 300-frame run on
    save 09 with no input. *2026-12-16 (Observed):* all six scenarios are identical to `--rust` in every frame on the
    settled reference build (`SETTLE_UNINIT`, which includes this quaternion). That define starts the
    quaternion `blend_bone_keys` never writes at the identity, as the Rust builds do
    (src/rust/notes/trace-differences.md).
  - So this is round 4's known never-written quaternion, not a porting error. Plain reads stack garbage there, and
    round 5's changes moved what the stack holds at that point. In round 4 these six scenarios were identical.

### Found in the round

- **Decisions D27213-D27232** (src/decomp/include/DECISIONS.md; numbered at the merge, with the porters' numbers in
  the entries):
  - **D27229 (every build):** `render_mesh` passed the bits of the float sort key to `gr_poly_begin` as an int; the
    original passes the float. This was a real decompilation error.
  - **D27213-D27228, D27230-D27232 (`MODERN_BUILD`):** values the original keeps on the x87 stack or sums in another
    order, rounded differently in the 64-bit build. Several change the plain game:
    - conversations (D27216-D27219; one moves the player);
    - effects (D27220-D27227);
    - character mesh rendering, in its last bits (D27228; also applied to the Vulkan renderer's
      `modern/vk_scene_mesh.cpp`);
    - `ParseFloat` for every table (D27231).

    D27230 makes `vfx::get_length_seconds` use the float constant 1/4800, as the original does.
- **Owner's decisions applied at the merge:** the C++ project is not to be changed for the port. Plain
  `blend_bone_keys` therefore keeps its never-written quaternion. `avoid_add_primitive`'s VC6 rounding (round 4, open)
  is not fixed. Under `RUST_CONVERSATION` the C++ reads `side.y` as 0.0; plain does not.
- **Build fixes at the merge:**
  - `modern/screen_trace.cpp` used `strnlen`, which VC6's headers (used by the 32-bit clang build) lack. It now uses
    `memchr`. Its mirror struct is now named `ui_message_box_state`, because MSVC name mangling includes a variable's
    type and the link failed without it.
  - `link-build`'s PE-header step could fail with EBUSY and leave the 64-bit exe large-address aware, which crashes
    once the heap goes above 4 GB. The link now clears both flags itself, and the step retries and ends the build if a
    flag is still set ([tools](rust-port-tools.md#round-5-added-2026-12-15)).
- **A lead error, corrected:** the first scenario run had no `[Debug] ExperimentalLog=1` in the test ini, so check
  mode wrote no report lines and the "differs" column was empty. The run was stopped after 12 scenarios and restarted
  with the key set for the length of the run. The ini was restored afterwards and checked against its original.
- **Open** (not fixed):
  - the first call of `conversation_camera_compute_shot` differs from the original by 16 units in the last place in
    `dir.y` (dual calls, below);
  - `fx_update_missile`'s three differences against the original are in the bitmap manager (below);
  - never reached in any scenario: 12 functions of visibility_states, most of them the edge-tree code, 78 functions of the
    parse_strings unit (most of the String class), the multiplayer character slots, `character_learn_chain_skill`
    (coverage.md).

### Dual calls against the original (Observed, 2026-12-15, 22:58-23:51)

One agent ran the porters' requests on Sum-orig.exe with SummonerFix's checker and a hybrid DLL built from the merge
commit 925acca. As in rounds 3 and 4, these test the VC6 code; the `MODERN_BUILD` fixes are not seen by them.

| Function | Save | Same / differ |
|---|---|---|
| `vfx_emitter_instance::move_particles` 0x560a00, 0x5612b0, `vfx_mesh_instance::update_frame` 0x563a40 | 02 | 200 / 0 each |
| `vfx_instance_init_nodes` 0x536a70 | 02 / 08 | 7 / 0; 117 / 0 |
| `vfx_instance_create` 0x51d250 | 01 / 08 | 6 / 0; 112 / 0 |
| `pathvis_bsp_contains` 0x4b86e0, `pathvis_add_edge_node` 0x4b7d30, `do_single_vis_check` 0x4b8230 | 02 | 300 / 0 each |
| `determine_point_visibility` 0x4b8350 | 02 | 4 / 0 |
| `conversation_camera_blend` 0x4d9ad0 | pt-03 | 222 / 0 |
| `conversation_restore_state` 0x4d84d0 | pt-03 (twice) | 1 / 0 each (only on loading a save) |
| `fx_update_missile` 0x48b7a0 | 19 / 08 | 42 / 0; **299 / 1**, and 298 / 2 in a second run |
| `conversation_camera_compute_shot` 0x4d8f50 | pt-03 | **0 / 92** |

- **`conversation_camera_compute_shot`:** every call differs, because the original reads the never-written
  `side.y`, which is garbage on both sides and differs between them. In call 1, `dir.y` also differs by 16 units in
  the last place. That one is open.
- **`fx_update_missile` on save 08:** every difference is in the bitmap manager and texture state: a texture loaded
  lazily on the first use, which the checker cannot undo (Inferred, as for round 4's `spell_cast_execute`).
- Not reached: `fx_find_spawn_point` 0x48d2b0 (0 calls in two runs), `character_learn_chain_skill`, and a
  `conversation_restore_state` call made during play rather than on loading.

### What the round says about the speed (Inferred)

- **Porting:** the eight porters took 53 to 105 minutes each, about 10.8 agent-hours for 13,978 whole-file lines.
  That is about 1,300 lines per agent-hour, against round 4's 1,700. Characterinfo, the slowest, also moved its data
  into Rust.
- **From launch to verified:** about 4 hours, as in round 4. The porting and merging took 2 h 20 min. Most of the rest
  was the 109 scenarios on three builds, which ran twice because the first start lacked the log key. The 30-minute
  watchdog found no stopped agent.
- **The pilots, for the plan:**
  - a cargo-built exe links and runs the game, so the build and link side of the Rust-first layout works; whether
    Rust can own the frame loop was not tested (Unknown; src/rust/notes/spike.md on the spike branch);
  - one dependency crate links with no tooling change;
  - an interface screen needs the draw hash as well as the state hash;
  - the multiplayer code cannot be checked in play;
  - the level scripts now have a trace check.

## Parallel round 6 (2026-12-16)

**Summary (Observed):** the second round of the full rewrite ([The full Rust port](rust-full-port.md#revised-plan-2026-12-15)),
with 15 agents. Plan: `src/rust/notes/round6-plan.md`. Before launch the lead ran a serial step 0:
- `trace-diff` reports traces of unequal length as different (`--common` keeps the old verdict);
- a settled reference build, `--define SETTLE_UNINIT`, which sets every known never-written read of the original
  the way the Rust builds do (owner's yes, 2026-12-16). The round's scenarios are compared against it, no longer
  against plain;
- `[Debug] MultiInstance=1`, so two test folders run the game at once (two game slots in the round's lock).

The round itself:
- **Seven level-script porters:** the machinery (`level_scripts.cpp`, `level_scripts_common.cpp`,
  `script_internal.cpp`) and all 38 level files, 512 functions.
- **The test harness** (`modern/agent.cpp`, `modern/repro.cpp`) in Rust, with `[Debug] RustHarness` choosing the side.
- **Two interface screens** (the play menu and help, 28 functions).
- **Three new checks:** save and table bytes (`FileTrace`), the back-end call hash (`GrTrace`), the sound calls
  (`SoundTrace`).
- **The first retirement:** `link-build --retire khosani_lab` builds a Rust exe without that module's C++.
- **The game agent** (a reach survey of the whole game, and the porters' scenarios twice each) and **the scenario
  writer** (47 level-script scenarios).

With rounds 1-5, 2,394 functions in 54 modules are in Rust, plus the harness.

**Times:**
- Launched 06:44 from the prep commit e26a2fb.
- The first agent ended at 07:33 (the writer), the porters at 07:56-09:00, the last agent at 09:33 (the harness).
- Merged one by one 08:57-09:33; the merged tree's builds, cargo test and strict sweep at 09:34-09:35.
- The 176 scenarios on three builds ran 09:35-12:09, on two game slots.

**Results:**
- Check mode found **0 differences** in about 3,125 million compared calls over all six rounds' modules; about 91
  million of them are round 6's (ls_core 61.0 million, ls_common 29.9 million; most level-file functions are
  trace-only and have no compared calls).
- 172 of 176 scenarios are identical frame for frame against the settled build on both `--rust` and `--rust-check`
  (three of them only after a rerun: their first runs left no trace, the logs empty; Inferred: a lost job in the run
  script's queue). The other four:
  - **`writer-ls-sewerboss`** differed at frame 7,201, on entering the sewer, in one character: a standing Bacite
    Shaman that the C++ pushed 0.015 units on its first frame and the Rust did not. An agent found the cause
    (Observed, debug builds): a zero-length move makes `seg2d_intersect_params` return without writing `u`, and
    `pf_sweep_test_wall`'s corner tests read it anyway. The original's stack held 0, a corner hit; under
    `RUST_PATHFINDING` both sides start from NaN (since 2026-12-12), so check mode saw nothing. That settle, and two
    more from rounds 1-2, had never been added to `SETTLE_UNINIT`; they are now (docs/tools.md). With them the settled
    build is identical to `--rust` in all 12,000 frames. Not a porting error.
  - **`writer-ls-console`** crashes on settled, `--rust` and `--rust-check` near frame 957 and runs on plain. It sends
    `door_open SewerGrateBarHor17` at frame 900. Inferred: the name is not a door of that level, so the original
    passes an unwritten `lobj *` (ls_core's settle site); plain survives by luck, the settled and Rust builds pass NULL
    and crash. The original's undefined behaviour, made certain; the scenario needs a real door name.
  - **`writer-ls-lpalaceint-sneak`** crashes on every build, plain included (the game agent saw the same).
  - **`save_check-load`** needs a save extracted from another run (`file-trace-diff.mjs --extract`), so the batch
    could not run it; the save_check pilot ran it.
- **Round 5's reverted-fix run (step 0.1), finished 12:47:** 59 of the 64 scenarios that differed from the old plain are
  identical to it once D27213-D27232 are reverted; the other five are reads of stack garbage (round 5's table, updated).
- Not run, as in round 5: `ai_think-stealth`, `writer-gameplay-character`, `avoidance-console`, `player-console`,
  `items-popup`.

### The modules

| Module | Unit(s) | Ported | Porter's end |
|---|---|---|---|
| ls_core | level_scripts.cpp | 113 of 124 (73 compared, 40 trace-only) | 08:34 |
| ls_common | level_scripts_common.cpp, script_internal.cpp | 103 (37 / 66) | 09:00 |
| ls_lenele | the Masad and Lenele level files | 72 (3 / 69) | 08:18 |
| ls_world | the world map and the random levels | 51 (9 / 42) | 08:06 |
| ls_iona | the Iona and Ikaemosu level files | 67 (2 / 65) | 08:12 |
| ls_wolong | the Wolong and Liangshan level files | 63 (all trace-only) | 08:10 |
| ls_temples | the temples, palace, sewers, catacombs and the rest | 43 (2 / 41) | 07:56 |
| ui_screens | the play menu and help screens | 28 (13 / 15) | 08:50 |
| harness | modern/agent.cpp, modern/repro.cpp (about 2,630 C++ code lines) | both units | 09:33 |

Each porter's difftest found 0 differences, and every one-line mutant was caught: 504 over the seven level-script
modules and ui_screens, 10 for the harness. The trace-only functions are checked by each module's trace test against
the C++ and by the state trace with `[Debug] StateTraceScripts=1`.

| Pilot | Result (Observed) | End |
|---|---|---|
| save_check | `[Debug] FileTrace=1` logs every save and table read or written; `tools/file-trace-diff.mjs`. Two plain runs, and plain against `--rust`, identical (the save thumbnail excluded: it does not repeat, cause Unknown). A planted save fault and a table fault were caught; the table fault is invisible to the state trace | 08:21 |
| gr_hash | `[Debug] GrTrace=1` hashes the calls into the back end each frame; `tools/gr-trace-diff.mjs`. Identical on two plain runs, OpenGL against Vulkan, plain against `--rust`, settled against `--rust`; a colour fault caught at frame 119. Found `interface_pulse_time` not reset at a repro epoch (fixed in experimental/repro.cpp) | 08:22 |
| sound_log | `[Debug] SoundTrace=1`; `tools/sound-trace-diff.mjs`. Two plain runs identical; the Undead Rider needs `--top --no-results` (a real-time `snd_is_playing`); settled against `--rust` identical; 2 faults caught. One more never-written read: `play_footstep`'s pitch when `ds_get_frequency` fails | 08:40 |
| retire | `--retire khosani_lab` (implies `--rust`): 0 `cpp_*` copies of the module left (45 in `--rust`). Three scenarios twice each identical to the settled build; a planted fault caught at frame 2,102 | 08:03 |
| harness | `RustHarness=0/1/2`. 13 scenarios byte-identical under the C++ and the Rust harness; 10 of 10 mutants caught. Under `--rust-check` the dual trace made 8,624 checks in the 176 scenarios, 0 differences | 09:33 |

### Found in the round

- **D27233 (`MODERN_BUILD`, ls_common):** `script_build_avoid_spline`'s rounding in the 64-bit build. The porter
  first numbered it D27661.
- **New never-written reads, settled under the module's define and under `SETTLE_UNINIT`:**
  - ls_core: the door console commands pass an unwritten `lobj *`; `write_party_state` copies up to 31 bytes of stack
    garbage into every save, in the summon's name;
  - ls_common: `script_parse_objects`' trigger buffer; `script_object_spawn_at_navpoint`'s position and orientation
    when the navpoint is missing;
  - khosani_lab (found by the retirement pilot): two reads;
  - sound_log: `play_footstep`'s pitch.
- **Harness:** `npckill` and `npchp` read a freed name (C++ fix 851ee0c, harness only).
- **A trap for porters:** in `d.len_sq() < 9.0f`, LLVM folds the rounding of the double sum to float into the
  constant 9 - 2^-21. A Rust compare with 9.0 gave 34 differences in 20,000 cases (src/rust/notes/ls_wolong.md, "Traps found").
- **Dual-call requests, not run this round:** ls_core's `set_speaker_bit`, `set_topic_bit`, `init_conversation_slot`,
  `two_stage_set/get`, `hot_button_set` and `get_int` on save pt-03; ls_common's 0x4ddc60 on a palace-sneak save.
- **The game agent's reach survey** (src/rust/notes/reach-r6.md, committed 2026-12-16 after the round; the queue scenarios in reach-r6-game.md): 1,861 of 3,754 functions run in the scenarios and the
  48-level run. Multiplayer (502) and the level editor (121) never run. 53 level-script functions are reached by
  nothing.
- **Open:** the `vector.h` navpoint distance rounds differently in the 64-bit build (shared header, not changed);
  round 5's camera `dir.y` (16 units in the last place).

### What the round says about the speed (Inferred)

- **Porting:** the seven level-script porters took 72 to 136 minutes each for 512 functions, most of them short.
- **From launch to verified:** about 5.5 hours. The agents' work took 2 h 50 min. The 176 scenarios on three builds
  took 2 h 35 min, even with two game slots (two runs together finish only about 10% sooner than one after the other, step 0). The game is still
  the bottleneck.

## Parallel round 7 (2026-12-16)

**Summary (Observed):** the third round of the full rewrite, and the first of wave A, with 12 agents. Plan:
`src/rust/notes/round7-plan.md` (revised with the advisor before launch). The round took "the rest" of the game's
small units, the files, OS and input units, and the widget layer every interface screen is built on:
- **Eight porters**, one per lane: `game_misc` (eight small game units), `engine_misc` (ten small engine units:
  console tokenizer, animation tracks, splines, Bezier curves, bit arrays, the cipher, 2D segments, the particle
  records), `vfile` (the virtual file layer), `files` (packfiles, the command line, CRC, the string pool, line files),
  `mem_time` (timer, timestamps, frame time, debug output), `input_os` (input, keyboard, mouse, the OS unit),
  `ui_gadget` and `ui_widgets` (the two halves of the widget layer).
- **The retirement lane:** `link-build --retire` takes a list now; it measured and built retired exes for the Phoenix
  Rider and the Undead Rider (owner's rule, 2026-12-16: the lane only measures; removing a module's C++ from the normal
  build stays the owner's decision, module by module).
- **The scenario writer** (the 88 functions whose caller runs but whose call is not made), **the game agent** (the
  reach update and the lanes' scenarios) and **the dual-call agent** (calls against the original exe).
- **The lead** rebased the spike (round 5's cargo-built exe) onto the prep commit and merged it: `tools/spike-build.mjs`
  and `src/rust/game` are on `main`; the spike exe and `--rust` played `walk-masad` identically over 4,800 frames.

The stateful lanes (files, virtual files, time, input) could not compare a second call on live state, so their check
mode runs the C++ first and lets the Rust replay the C++'s calls into the world (the registry pilot's template).

**The allocators stay in C++** (owner's rule, 2026-12-16: unless measured clean). The `mem_time` porter measured
`memory.cpp` and `norlsallocpool.cpp`: the state trace hashes no pointer, and the contents of a fresh block cannot be
shown equal, so the measurement is not clean, and they were not ported.

With rounds 1-6, 2,945 functions in 62 modules are in Rust, plus the harness.

**Times:**
- Launched 19:44 from the prep commit 20682d9.
- The writer ended at 20:29, the dual agent at 20:47, the porters at 21:02-21:40, the game agent at 21:30.
- Merged 21:39-22:06; the merge fixes (D27234, D27235, the `trace-diff` correction) at 22:08; the merged tree's six
  builds, cargo test (182 passed) and the strict sweep (5,618 match, 0 lost) before it.
- The 185 runnable scenarios on three builds ran 22:08-00:29 (2026-12-17), on two game slots.

**Results:**
- Check mode found **0 real differences** in about 4,711 million compared calls over all seven rounds' modules; about
  1,406 million of them are round 7's (mem_time 593 million, game_misc 390 million, files 203 million, vfile 119
  million, engine_misc 81 million, input_os 17.7 million, ui_widgets 1.4 million, ui_gadget 0.35 million). It
  reported 18 differences, all in `ui_gadget::set_parent`, 6 in each of the three scenarios that open the debug
  widget window (state 8). They were a fault of the check, not of the port: the glue restored the gadgets it had
  snapshotted (the gadget and its parents) before it read back the Rust's links, so it compared the C++'s result with
  the state before the call. Fixed in `modern/rust_ui_gadget.cpp` on 2026-12-17; the three scenarios rerun in check
  mode: 0 differences, the same 6 calls compared.
- **185 of 185 scenarios are identical frame for frame** against the settled build on both `--rust` and
  `--rust-check`, three of them over two or three save reloads each (`trace-diff` now compares every part, below).
  `save_check-load` needs a save extracted from another run, as in round 6, so the batch could not run it. Not run, as
  before: `ai_think-stealth`, `writer-gameplay-character`, `avoidance-console`, `player-console`, `items-popup`.
- Each porter's difftest found 0 differences, and every one-line mutant was caught (581 over the eight modules).
- **Planted faults in the game** (the game agent): ui_gadget's two (a draw fault and a state fault, patches in its
  notes) and ui_widgets' two (`[Debug] RustUiWidgetsFault=1|2`) were caught on `writer-ui-state8-widgets-v2` by the
  screen trace and `GrTrace`; on `ui_screens-menus`, which makes one widget call, they are not seen. The virtual-file
  fault (`--define RUST_VFILE_FAULT`) was caught by `FileTrace` (`items.tbl`), not by the state trace. The time and
  input lanes planted no fault in the game (their mutants only). The files fault (`--define FILES_PLANT_FAULT`, one byte of every table file read changed) stops
  the `--rust` exe before the main menu, so it reaches the game but never shows in `FileTrace`; under `--rust-check` (built by the lead at the merge, 2026-12-17) the check caught it in `writer-files-save-reload`: 429 differences in 2.1 million compared calls, every one at byte 0x40 of a `packfile_fread` buffer, while the game, which gets the C++'s bytes in check mode, played identically to the settled build in both parts.
- **The harness switch:** the 185 scenarios ran again on `--rust` with `[Debug] RustHarness=1` (00:31-01:22): every
  trace identical to the C++ harness's run, and the Rust harness's own log lines in every run. So `RustHarness`
  defaults to 1 under `--rust` since 2026-12-17 (`modern/rust_harness.cpp`; 0 still picks the C++ harness, and
  `--rust-check` keeps 2). Checked after the change: the rebuilt `--rust` exe with no key runs the Rust harness, and
  `walk-masad` is identical over 4,800 frames. The agents' answers (`--log`) were not compared, only the traces.
- **The retired exes:** `--retire phoenix` played 6 scenarios (49,800 frames) and `--retire ghost_rider` 4 (18,000
  frames), each twice and identical to the settled build, with 0 `cpp_*` copies of the module left; planted faults
  were caught at frames 4,540 and 2. The lane's bar for retirement (src/rust/notes/retire.md): the Undead Rider is
  closest; the Phoenix Rider has `set_dive_point` unreached; combat is not ready (the backstab path); the camera needs
  work. A soak and test saves are still owed for every candidate.

### The modules

| Module | Units | Ported | Porter's end |
|---|---|---|---|
| game_misc | eight small game units (level complete, the ray unit, containers, the object list and others) | 55 (29 compared, 26 trace-only) | 21:20 |
| engine_misc | ten small engine units | 70 (63 / 7); the plan's 106 counted 21 functions with no caller (a full grep; the survey's name scan missed them) | 21:31 |
| vfile | the virtual file layer, three units | 113 (93 snapshot, 15 getters, 5 trace-only) | 21:32 |
| files | packfiles, command line, CRC, string pool, registry paths, build stamp, line files (nine units) | 71, all compared (record and replay) | 21:25 |
| mem_time | timer, timestamp, frame time, debug and its stubs (five units; the allocators stay C++) | 36, all compared (clock replay) | 21:40 |
| input_os | input, keyboard, mouse, OS (five units) | 65 (60 compared) | 21:02 |
| ui_gadget | gadget, button, static, state bitmap (four units) | 66 (45 / 21) | 21:12 |
| ui_widgets | element, manager, slider, progress, checkbox, input box, container (six units) | 75 (39 / 36) | 21:33 |

The functions of the 52 units not ported (the plan's 137, plus the counts each porter corrected) are listed with
their reasons in each module's notes. Ran in Rust in at least one scenario (class (a), src/rust/notes/coverage.md,
"Round 7"): 376 of the 551.

### Found in the round

- **D27234 (`MODERN_BUILD`, ui_gadget, found by the writer):** clang folded `ui_gadget::clear_focus`'s NULL test
  (it assumes `this` is not NULL); `vsdk/window.cpp` calls it through a NULL `ui_current_gadget` on a press inside a
  window but on no gadget, and the 64-bit exe crashed. The original's test returns. Kept with an asm barrier (first
  numbered D-R7-UG1).
- **D27235 (`MODERN_BUILD`, C++ and Rust, found by the writer):** `ai_state::follow_path` indexes
  `ai_turn_speed_factors` with `(int)(dot * 5 + 5.5)`; a character exactly on its next node gives a NaN dot and the
  index 0x80000000. The original's 32-bit addressing wraps to entry 0; the 64-bit build read 8 GB below the table
  and crashed. This was round 6's `writer-ls-lpalaceint-sneak` crash on every build. The 64-bit C++ and the Rust
  (`ai_move.rs`) now read entry 0, as the original does.
- **`trace-diff` compared only the first part of a scenario** (until its first `loadsave`), found by the game agent.
  It now compares every part (an `E` line starts one) and reports each; `--epoch N` and `--first-epoch` pick one.
  Three earlier scenarios were affected (`ikaemos-hover`, `writer-files-save-reload` and its console variant); in this
  round all three are identical in every part (docs/tools.md, the correction).
- **New never-written reads,** settled under the module's define and under `SETTLE_UNINIT`: input_os 4, files 5,
  vfile 4, ui_widgets 1 (each module's notes).
- **The 64-bit rounding class (Observed in the code, open):** the original keeps intermediates on the x87 stack where
  the 64-bit build rounds them to float: game_misc's `lobj_raycast_bsp`, engine_misc's `seg2d_intersect` and
  `ix_sphere_polygon_edge`. The Rust copies the 64-bit C++ (its oracle). Whether to make the 64-bit build round as the
  original does, as D27230-D27233 did for other functions, is a question for the owner.
- **A candidate flaw of the 64-bit frame limiter (Inferred, not fixed):** the `FIXED_BUILD` limiter compiles to a
  signed `target <= t`, so once the clock passes INT_MAX milliseconds (about 35.8 minutes) the wait is skipped
  (src/rust/notes/mem_time.md). *Correction, 2026-12-17:* the clock counts microseconds, not milliseconds (INT_MAX µs is the 35.8
  minutes). Confirmed in the 64-bit object code and fixed the same day (Parallel round 8, the owner's answers).
- **Dual calls against the original** (src/rust/notes/round7-plan.md, Results): 18 functions the same; one
  difference in `smooth_approach_exp`, the agent's own keypress. Seven requested functions were not reached. The
  original exe, like every 32-bit exe, is single-instance (`MultiInstance` is 64-bit only), so it runs in one slot.
  `summon 47` crashed the original on save 04 (a candidate only).

### What the round says about the speed (Inferred)

- **Porting:** the eight porters took 78 to 116 minutes each for 551 functions; four of them first designed a check
  for code with outside state.
- **From launch to verified:** about 5 h 40 min (the plan said 8): the agents 1 h 56 min, the merge 30 minutes, the
  185 scenarios on three builds 2 h 21 min, the harness run 51 minutes. The game is still the bottleneck.

## Parallel round 8 (2026-12-17)

**Summary (Observed):** the fourth round of the full rewrite: the in-game interface screens. Plan:
`src/rust/notes/round8-plan.md` (reviewed with the advisor before launch). Launched 06:51 from the prep commit
35732b76 with 10 agents; the lead started an eleventh, the trace helper, during the round:
- **Eight porters**, one per lane: `ui_window` (the VSDK window and the pickup screen), `ui_core` (the interface core
  and its camera), `hud`, `dialogue` (the dialogue box, its table, the conversation screen), `inventory` (with the
  item popup), `shops` (buy and sell, item paging), `status`, `skill_spell` (the skills and spells screens).
- **The scenario writer** (22 scenarios, all repeatable), **the game agent** (the reach update, the lanes' acceptance
  runs, the planted faults, the dual calls) and **the trace helper** (screen trace format 3: each screen's state, and
  the HUD, the interface core and the window list every frame; docs/tools.md, "Round 8").

**The owner's decision (2026-12-17):** no module's C++ leaves the Rust build one at a time; all of it comes out in one
step at the end of the port (backup tag `cpp-reference-2026-12-17`). Each round's merge rehearses that step on an
extra exe instead (below).

With rounds 1-7, 3,445 functions in 70 modules are in Rust, plus the harness.

**Times:**
- Launched 06:51; the porters ended 08:30-08:47.
- Merged by about 09:15 (eleven branches, no conflicts) with two fixes by the lead (below); the merged tree's four
  builds (plain, settled, `--rust`, `--rust-check`) linked with `unresolved 0; multiply defined 0`, and
  `VC6_STRICT=1 node tools/check.mjs` reported 5,618 match, 0 lost.
- The 219 runnable scenarios on three builds ran about 09:00-11:55 on two game slots.

**Results:**
- **216 of 219 scenarios were identical frame for frame in the batch** against the settled build on both `--rust` and
  `--rust-check`. The other three:
  - `ai-machival-cast-point`: the batch lost its settled run (no run file). Rerun alone afterwards (12:00): identical
    to both builds over 3,600 frames. So all 218 runnable scenarios are identical, `late_bosses-titus-console`'s
    traces included.
  - `save_check-load` needs a save extracted from another run, as in rounds 6 and 7, so the batch could not run it.
  - `late_bosses-titus-console`: the traces are identical on both builds, but check mode logged one difference,
    `game_misc::lobj_raycast`, in `gameseq_state_cur` (Rust 0x9e, C++ 4), the only one in about 2.5 million compared
    calls of that run, at the end of the run. Inferred: the harness's `quit` runs on the agent thread and sets the
    game state (`gameseq_set_state(3)` in `modern/agent.cpp`) while the main thread is inside a compared call, so the
    snapshot after the Rust side saw the write and the restore before the C++ side undid it. Not a difference of the
    port; not rerun. *Correction, 2026-12-17, later:* 0x9e is no game state, so that reading does not fit the value
    (the advisor's review). Rerun three times on the check exe: 0 differences each time (Observed), so it is a race,
    not a repeatable difference. The likelier cause (Inferred, not proven): `gameseq_set_state` is itself a compared
    call, and game_misc's checks share one static snapshot buffer (`snap` in `modern/rust_game_misc.cpp`), so the
    agent thread's `quit` wrote into the buffer of the main thread's `lobj_raycast` check. The check glue is not
    safe across threads; that matters for sound, whose stream timer runs on its own thread (round 9).
- **Check mode** compared about 5,379 million calls over all eight rounds' modules, with that one difference. Round 8's
  share is about 216 million: ui_core 193 million, hud 19.0 million, dialogue 2.4 million, ui_window 1.2 million,
  inventory 0.3 million, shops 0.2 million, status 0.1 million, skill_spell 0.1 million (the screens are drawn more
  than they are changed, and draw functions are trace-only).
- **Each porter's difftest** found 0 differences, and its one-line mutants were caught (each module's notes).
- **Planted faults in the game** (the game agent, on the merged tree): each lane's state fault was caught by the
  format-3 state hash in its own part: H0 (hud) at frame 1, U0 (ui_core) 684, X13 (dialogue) 795, S1 (inventory) 120,
  S7 (shops) 1,400, S6 (skill_spell) 209, R2 (status) 180, S4 and WN (ui_window) 240 and 760. The draw faults were
  caught by the draw hash and `GrTrace`.
- **Dual calls against the original** (the game agent): `StringPool::Add` 300 of 300 the same, `Crc32::update` 300 of
  300, `status_handle_click` and `inventory_handle_click` 120 of 120, the shops' requests the same; `dialogue_frame` one
  difference, inferred to be the harness's `quit` again (after the titus correction above this reading is Unknown). `inventory_drag_to_equip` was not run.
- **Reach:** of the 211 functions no scenario reached before the round, 8 are reached now; the 45 queued scenarios
  reach 138 more on paper; 65 are reached by nothing. Ran in Rust in at least one scenario (class (a),
  src/rust/notes/coverage.md, "Round 8"): 456 of the 500 ported.
- **The player path:** every screen is opened by a player's input in at least one scenario except the shop, which is
  opened by clicking a merchant but only after the harness puts the party beside one: no test save starts near a
  merchant. A test save beside a merchant is owed. *Done later the same day:* `testsaves/spots/shop-lenele-arms-merchant.sav` and
  `tools/repro/shop-walkup.txt` open the shop with the player's clicks only; two settled runs and the `--rust` run are
  identical in the state, screen and draw traces, and the `--rust-check` run logs 0 differences.

### The modules

| Module | Units | Ported | Ran in Rust (a) | Porter's end |
|---|---|---|---|---|
| ui_window | `vsdk/window.cpp`, the pickup screen | 38 (21 not ported, 2 left in C++; notes) | 34 | 08:30 |
| ui_core | the interface core, `new_icam` | 71 of 72 (`new_icam_load` stays C++) | 68 | 08:35 |
| hud | `new_hud` | 61 of 61 | 51 | 08:37 |
| dialogue | the dialogue box, its table, `new_dialogue` | 57 | 55 | 08:33 |
| inventory | `new_inventory`, the item popup | 93 of 93 | 83 | 08:47 |
| shops | `new_buysell`, `item_paging` | 50 of 50 | 44 | 08:40 |
| status | `new_status` | 52 | 50 | 08:40 |
| skill_spell | `new_skill`, `new_spell` | 78 of 78 | 71 | 08:42 |

The listbox moved to round 12 with the script editor, its only real user (the plan). *(Both moved on to round 13: 2026-12-20.)*

### Found in the round

- **D27236 (`MODERN_BUILD`, dialogue):** the conversation's scroll step is kept in double, as the binary does.
- **D27237 (`MODERN_BUILD`, dialogue):** in the 64-bit build the dialogue table read its flags at offset +4, which
  there is the high half of the `next` pointer, so NoAbort, Farewell and Shop always read 0. Fixed in the 64-bit C++
  and the Rust. (The porter numbered them D28440 and D28441; renumbered at the merge.)
- **The screen trace hashed the interface's pulse phases** (the trace helper's first version), which count from the
  start of the process, so frame 0 differed between two runs of the same build. The lead removed them from the hash
  and the dump at the merge (`modern/screen_trace.cpp`).
- **A candidate overflow in the original (Inferred, not a confirmed bug):** `skills_draw_list` writes a level text of 8
  characters and its terminating zero into an 8-byte buffer. The Rust uses 16 bytes and counts the cases
  (`rs_skill_spell_level_text_overflows`).
- **New settle sites** (never-written reads, settled under the module's define and under `SETTLE_UNINIT`): status's
  `status_draw_model` camera, shops' `buysell_draw_item_model`, inventory's two light-tint reads.
- **A new 64-bit rounding spot (open):** `hud_interact_nearest`, with round 7's three (`lobj_raycast_bsp`,
  `seg2d_intersect`, `ix_sphere_polygon_edge`). The Rust copies the 64-bit C++.
- **`GrTrace` is not repeatable everywhere:** on plain, two runs of `writer-hud-buttons` differ from frame 1,429,
  `writer-hud-keys` from 840 and `writer-ls-lpalaceint-v2` from 644, so those parts are not compared there.

### The rehearsal of the final removal

The rehearsal exe is the `--rust` build with every module `--retire` can take removed: `khosani_lab`, `phoenix`,
`ghost_rider` (`link-build --rust --retire khosani_lab,phoenix,ghost_rider`). It linked with `unresolved 0`. All 218
scenarios that run alone played on it identically to the settled build, frame for frame (12:00-12:52, two game slots;
`ai-machival-cast-point` was skipped by the batch's job queue a second time and run alone afterwards, identical; the
queue fault is in the lead's batch script and was not looked into). The other modules cannot be taken out yet: their
C++ is still called by C++ that is not ported (src/rust/notes/retire.md). The rehearsal grows each round as more
modules lose their last C++ caller.

### The owner's answers (2026-12-17, after the round)

- **The 64-bit rounding spots** (`lobj_raycast_bsp`, `seg2d_intersect`, `ix_sphere_polygon_edge`,
  `hud_interact_nearest`): left as they are. The owner: as long as the game works, it is fine. The differences are in
  the last bits of intermediate results; every scenario plays the same on every build. The Rust keeps copying the
  64-bit C++.
- **The frame limiter's clock wrap:** confirmed in the 64-bit object code and fixed in the C++ and the Rust
  (docs/sum-exe/timing-bugs.md, #3, the correction of 2026-12-17). The mem_time difftest: 0 differences.
- **A test save beside a merchant:** made (above).

### What the round says about the speed (Inferred)

- **Porting:** the eight porters took 99 to 116 minutes for 500 functions.
- **From launch to verified:** about 5 hours for the agents, the merge and the 219 scenarios on three builds (the plan
  said 7), plus 52 minutes for the rehearsal. The game is still the bottleneck: three quarters of the time is scenario runs.

## Parallel round 9 (2026-12-17 to 18)

**Summary (Observed):** the fifth round of the full rewrite: the menu and side screens and sound. Plan:
`src/rust/notes/round9-plan.md` (drafted with the advisor; the owner's go and answers on 2026-12-17, evening).
Launched 22:12 from the prep commit 25d67f0c with 12 agents:
- **Eight porters:** `saveload`, `options`, `automap` (the level and world map automaps), `side_screens` (journal,
  assess, tutorial, credits), `sound_lib` (the sound library and EAX), `ds_layer` (the DirectSound layer), `sndstream`
  (the music and voice streams, on the multimedia-timer thread) and `game_sound` (one-shots, surfaces, emitters).
- **helper_trace:** screen trace format 4 (the new screens' state) and a fixed clock for repeatable runs.
- **helper_sound:** the DirectSound shims, the device log `[Debug] DsTrace` with `tools/ds-trace-diff.mjs`, and check
  glue that is safe across threads (round 8's one logged difference was a cross-thread call into the check).
- **The scenario writer** and **the game agent**.

**The owner's answers (2026-12-17):** the three multiplayer screens (character select, level select, item trade, 97
functions) are left out or pushed to the end; DirectSound through C++ shims, with a note to circle back; a fixed clock
for the save screen under repeatable runs only, back to normal at the end. All three are on the list "Before the
switch" (docs/future/rust-full-port.md).

With rounds 1-8, 3,822 functions in 78 modules are in Rust, plus the harness.

**Times:**
- Launched 22:12; helper_trace's format 4 on main at 22:45, helper_sound's shims and log at 23:14, its thread-safe glue
  at 00:05.
- The porters ended 23:07 (options) to 00:35 (ds_layer); the game agent at 01:08.
- Merged about 00:30 (eleven branches, no conflicts) with two fixes by the lead (below); the merged tree's six builds
  (plain, settled, `--rust`, `--rust-check`, the rehearsal exe, VC6 fixed) linked with `unresolved 0; multiply defined
  0`; `cargo test` 221 passed; `VC6_STRICT=1 node tools/check.mjs`: 5,618 match, 0 lost; the eight difftests: 0
  differences.
- The 253 scenarios on three builds ran 01:15-04:20 on two game slots, each scenario's three runs in one folder.

**Results:**
- **251 of 253 scenarios are identical frame for frame** against the settled build on both `--rust` and
  `--rust-check`, with no `differs` line. The other two:
  - `save_check-load` needs a save from another run (rounds 6-8 too); the writer left a recipe
    (`tools/save-check-pair.sh`), not yet run.
  - `writer-files-saveload-screens` (round 7) reloaded a save in the batch's settled run only. Rerun the same night in
    one folder: three settled runs and one `--rust` run, all identical and none of them reloads. The scenario saves a
    new game into `savetest\` and loads row 0 of the list; every run adds a save, and since repro-run dates
    `repro.sav` 2027-01-01 that file is row 0. Whether the load happens depends on the folder's save list, not on the
    build (Observed: the reruns; Inferred: the cause). To be rewritten with the writer's fixed save setup.
- **Check mode** compared about 6,039 million calls over all nine rounds' modules with 0 differences. Round 9's share is
  about 54 million: game_sound 24.7 million, side_screens 14.7 million, sound_lib 8.7 million, ds_layer 4.1 million,
  automap 1.5 million, sndstream 0.29 million, saveload 0.13 million, options 0.06 million. The sound modules' check
  mode runs the C++ first and the Rust replays its device calls, so no sound plays twice; sndstream's is compared on
  the timer thread under the game's own lock.
- **Each porter's difftest** found 0 differences, and its one-line mutants were caught (each module's notes).
- **Acceptance in the game** (the game agent, on the porters' exes): options, saveload, automap and side_screens
  identical to the settled build in the state trace and the screen trace, and in `GrTrace` except automap's camera
  icon (below); every planted state and draw fault caught. The sound lanes: the state trace identical and 0 `differs`
  in every run; every planted fault caught except sndstream's converter fault (below). Some sound logs also differ at
  voice plays or device answers in unpaced runs; no settled-against-settled pair was run for those, so the cause is
  Unknown.
- **Dual calls against the original:** `inventory_drag_to_equip` (owed from round 8) 60 of 60 the same, `options_init`
  2 of 2, `journal_handle_click` 120 of 120. `assess_format_info` was not run (its clicks are timed to the frame on a
  moving enemy).
- **Reach:** of the 219 never-reached functions of the round's units, 108 are reached by scenarios added since round 6;
  with this round's, 64 are reached by nothing (mostly EAX, functions with no caller, and emitter code behind a stub).
  Ran in Rust in at least one batch scenario (class (a), src/rust/notes/coverage.md, "Round 9"): 343 of the 377
  ported.

### The modules

| Module | Units | Ported | Ran in Rust (a) | Porter's end |
|---|---|---|---|---|
| saveload | `new_saveload` | 36 (2 stay C++: `File` locals) | 36 | 23:41 |
| options | `new_options` | 36 | 36 | 23:07 |
| automap | `new_automap`, `unnamed_worldmap_automap_0x42f1e0` | 64 (2 stay C++, 2 multiplayer) | 63 | 00:00 |
| side_screens | `new_journal`, `new_assess`, `new_tutorial`, `new_credits` | 70 (1 stays C++) | 64 | 23:34 |
| sound_lib | `unnamed_snd_0x5204c0`, `unnamed_eax_0x521e40` | 54 (3 stay C++, 15 no caller) | 41 | 00:10 |
| ds_layer | `unnamed_ds_0x55bf90`, `unnamed_ds3d_0x55ddb0` | 62 (4 no caller) | 50 | 00:35 |
| sndstream | `unnamed_sndstream_0x566560` | 26 | 25 | 23:50 |
| game_sound | `gamesound`, `unnamed_sound_emitter_0x546150` | 29 (2 stay C++, 8 out of scope) | 28 | 23:56 |

Not ported: `new_charselect`, `new_levelselect`, `new_itemtrade` (multiplayer, the owner's answer). Most of the
functions never run in Rust are EAX and DirectSound3D (no EAX device in the test folders) and the journal's scroll
paths (no test save has enough quests); each has its reason in the module's notes.

### Found in the round

- **Why `GrTrace` did not repeat (the game agent; round 8's open item):** the traces repeat within one test folder and
  differed only between the two folders, at round 8's exact frames, from two values the original never writes:
  - `gr_bitmap_float` never sets its vertices' `z`, which the back end reads (`gr_vertex_depth` = depth of `1 / z`).
    The stale stack values seen were tiny positive floats, whose depth clamps to the maximum. Settled under
    `RUST_AUTOMAP || SETTLE_UNINIT` as 1e-30, which gives the same depth (the lead, at the merge).
  - the level loader never writes `lobj_face::_pad2`, which no code reads: `GrTrace` now hashes the faces field by
    field.
  Round 8's comparison batch had run its two plain runs in different folders; round 9's runs each scenario's builds
  in one folder.
- **The device log's gap:** `DsTrace` hashes what the converter produced, not the bytes a refill copies into the sound
  buffer (the refill's extra bytes depend on the play cursor). sndstream's planted converter fault changes that copy,
  so the log does not see it (Observed: the fault exe on the merged tree, 40 Rust calls of `snd_stream_fill_acm`, an
  identical log). The module's check mode and difftest compare the copy. A hash of exactly the bytes each refill
  writes is a candidate for round 10 (docs/tools.md).
- **New settle sites:** saveload's level and script names after a failed `read_info`, game_sound's
  `sound_emitter_play` info, sound_lib's EAX property saves, and the `gr_bitmap_float` z above.
- **Traps:** clang folds `1.0f / 255.0f` in double under `-ffp-eval-method=double` (game_sound); clang's copy of
  `SummonerOptions` leaves its 3 tail padding bytes (options); `time_t` is 8 bytes in the 64-bit build, so a save list
  entry is 0x138 bytes (saveload).
- **Candidate defects of the original (Inferred, difftest only, not in game-bugs.md):** `ds_create_buffer`,
  `ds_unpause_all` and `ds_get_frequency` / `ds_set_frequency` can call through NULL after failed device calls;
  `ds_set_frequency` reads `ds_channels[-1]` (src/rust/notes/ds_layer.md).
- **The lead's other fixes:** repro-run dates `repro.sav` with a fixed date (the save screen draws it); the
  parse_strings difftest links again (it had not since the FileTrace hook, c54f8593).

### The rehearsal of the final removal

The exe with every module `--retire` can take removed (`khosani_lab`, `phoenix`, `ghost_rider`) linked with
`unresolved 0` on the merged tree. All 253 scenarios ran on it (04:30-05:30): 251 identical to the settled build,
frame for frame; the same two as the main batch are not (`save_check-load` has no input save, and
`writer-files-saveload-screens` did not reload, as the other non-reference runs).

### What the round says about the speed (Inferred)

- **Porting:** the eight porters took 56 to 143 minutes for 377 functions; the sound lanes took longest (check modes
  with replay, the timer thread).
- **From launch to verified:** about 6 hours 10 minutes: the agents about 3 hours, the merge 30 minutes, the batch 3
  hours 5 minutes, plus an hour for the rehearsal. The game is still the bottleneck.

## Parallel round 10 (2026-12-18)

**Summary (Observed):** the sixth round of the full rewrite: rendering above the back end, the code that decides what is
drawn. Plan: `src/rust/notes/round10-plan.md` (drafted with the advisor; the owner's go on 2026-12-18). Launched 16:50 from
the prep commit e13592e0 with 10 agents:
- **Seven porters:** `render_scene`, `scene_effects` (shadows, decals, projectors, lamp glow, snow), `level_load` (the level
  files and the frame unit), `lights`, `gr3d` (projection, clipping, polygons), `gr2d` (the drawing layer and the fonts),
  `vfx_lines` (effect channels and materials, lines and quads).
- **The helper:** the same pixels in every repeatable run, then `[Debug] GlTrace`, a log of what reaches OpenGL.
- **The scenario writer** (34 scenes) and **the game agent**.

**Why rendering takes two rounds.** Before the round, two runs of one exe gave identical state traces and identical `GrTrace`
while up to 12.6% of the pixels differed. `GrTrace` records what the game asks of the back end, not what is drawn. So round
10 took the functions whose results reach it and built the missing checks; round 11 takes the 146 functions below it.

**The owner's answers (2026-12-18):** the go; the two-round split; OpenGL through small C++ functions until the host round
(on the list "Before the switch", docs/future/rust-full-port.md).

With rounds 1-9, 4,225 functions in 85 modules are in Rust, plus the harness.

**Times:**
- Launched 16:50; repeatable pixels on main at 17:08 and 17:22, `GlTrace` at 17:35.
- The porters reported between 18:13 (vfx_lines) and 19:00 (level_load); the game agent at 19:22. The build queue was the
  limit from about 17:40 to 18:40 (the processor at 100%, 28 jobs waiting), until each build was made only once.
- Merged by 19:05, all branches without a conflict. The merged tree: six builds with `unresolved 0; multiply defined 0`,
  `cargo test` 244 passed, `VC6_STRICT=1 node tools/check.mjs` 5,618 match and 0 lost, eleven difftests with 0 differences.
- The 289 scenarios on four builds (1,156 runs) ran 19:23-22:25 in four test folders, each scenario's four runs in one folder.
  Two folders (`rebuilt-test3`, `rebuilt-test4`) were added for it. The speed test ran last, alone on the machine.

**Results:**
- **The state trace is identical in all 289 scenarios** on `--rust`, `--rust-check` and the rehearsal exe, against the settled
  build; no run was missing. **Of 823 captures, all but two are byte-identical** between the settled build and `--rust`. Those
  two (`writer-files-saveload-screens`), and a few of three save-screen scenarios on the other exes, show the real date and
  time of a save file written in the run.
- **Check mode** compared about 9,580 million calls over all ten rounds' modules; about 2,346 million are round 10's (vfx_lines
  990, gr3d 798, render_scene 205, scene_effects 158, gr2d 124, lights 55, level_load 16; the hottest functions are
  sampled). It logged 5 differences, all in `gr_bitmap_float`: the world map's landmark arrow has NaN corners for one frame
  after a load, on both sides, and only the NaN's sign differed (Observed: `GrTrace`'s dump of frame 305). The check and
  `GrTrace` now take every NaN as the same; both scenarios rerun: 0 differences.
- **Each porter's difftest** found 0 differences, and its one-line mutants were caught (each module's notes).
- **Acceptance in the game** (the game agent, on the porters' exes): 53 scenarios over the seven modules, the settled build
  and `--rust` identical in the state trace, `GrTrace` and every capture, `--rust-check` with no `differs` line, and every
  planted fault caught by the check that should see it. In `writer-scene-lab-doors` a fault in gr3d's facing test left
  `GrTrace` identical while all 5 captures differed; a fault in the characters' lighting was seen by `GlTrace` (3,365 of 3,601
  frames) and the captures, not by `GrTrace`.
- **Vulkan** (the lead, the merged exes): 11 scenarios, one with a level change and one with a save reload. The state trace is
  identical to OpenGL's, and all 61 captures are identical between the settled build and `--rust`. `GrTrace` is identical
  too inside the scenarios (the summon scene first differed
  at frame 1,440: the log hashed the never-written header of a mesh without submeshes; fixed, then identical on OpenGL).
- **Dual calls against the original:** 11 functions, 0 differences; `level_vis_reset` and `overhead_label_place` were compared
  once each, which is thin evidence.
- **Saves:** `tools/save-check-pair.sh` ran for the first time (the input `save_check-load` had lacked since round 6): the
  settled build and `--rust` read each other's saves and play them identically. Repeated on the merged exes:
  the saves the two builds write are identical too, thumbnails included.
- **Reach:** of the 131 never-reached functions of the round's units, 42 are reached by this round's scenarios and 1 by older
  ones; 89 by nothing (most have no caller, or belong to the script editor or the Direct3D and Glide back ends). Ran in
  Rust in at least one batch scenario, by the modules' counters (class (a), src/rust/notes/coverage.md, "Round 10"): 373 of
  the 403 ported.
- **`GlTrace=1`** runs to the end in the eight scenes that had crashed it, the settled build and `--rust` identical.
- **Speed (Observed; the lead, nothing else running):** round 9's and round 10's plain and `--rust` exes in turn, 12 unpaced
  runs each on three scenes. `--rust` against plain, the median of the per-round ratios: `walk-masad` +1.3%,
  `writer-tour-wolong2` +0.6%, `combat-golems` +2.2% (the limit was 5%). Round 9's were 0.0%, 0.0% and -3.0%. One exe's
  runs differ by 10% or more, so these are at the edge of what the test can show.

### The modules

| Module | Units | Ported | Compared / trace-only | Ran in Rust (a) |
|---|---|---|---|---|
| render_scene | `unnamed_render_scene_0x481680` | 77 | 47 / 30 | 73 |
| scene_effects | `unnamed_shadows`, `unnamed_shadow_table`, `unnamed_decals`, `unnamed_projectors`, `unnamed_lamp_glow`, `unnamed_snow` | 61 (6 constructors and destructors stay C++) | 48 / 13 | 60 |
| level_load | `s3d`, `unnamed_alt_textures`, `unnamed_frame` | 61 | 61 / 0 | 60 |
| lights | `unnamed_lights`, `unnamed_attached_lights`, `unnamed_ca_render` | 33 (20 no caller) | 32 / 1 | 30 |
| gr3d | `unnamed_gr_3d`, `unnamed_clip`, `unnamed_poly_clip`, `unnamed_poly_split`, `unnamed_gr_poly` | 65 (5 stay C++, 23 not ported) | 60 / 5 | 60 |
| gr2d | `gr`, `gr_font` | 63 (3 stay C++, 12 no caller) | 52 / 11 | 59 |
| vfx_lines | `unnamed_vfx_channel`, `unnamed_vfx_dummy`, `unnamed_vfx_material`, `unnamed_gr_line` | 43 (2 stay C++, 14 no live caller) | 32 / 11 | 31 |

### Found in the round

- **Why the pixels did not repeat, two causes (the helper):**
  - Animated textures pick their frame from `milliseconds_unpaused`, which counts from the program's start, menu included. It
    is set to 0 at the load under repeatable runs. (The plan first called the water's cause unknown: the agent's `poke`
    writes one byte, so the lead's test never set the counter.)
  - `gr_font_create` never clears the font atlas between the glyphs, so old heap bytes show faintly at a glyph's right and
    bottom edge. Settled under `RUST_GR2D || SETTLE_UNINIT`.
- **D27238, door sounds (64-bit build, `level_load`):** `s3d_read_door` reset a door's sounds at the 32-bit offsets, so they were
  never loaded. **Observed** in the Khosani laboratory: the original holds sound handle 138 for doors 23, 24 and 38; the
  64-bit build played no door sound in 2,400 frames before the fix, and plays it at each of the three openings after it.
- **D27750, the draw-entry pool (64-bit build, `render_scene`):** it kept its 32-bit size while its entries grew, so it held 2,133
  plain entries against the original's 3,200, and a very full view would have lost objects sooner. Now 4,266. The most any
  logged run used is 767: not seen in play.
- **D27610, D27620, D27670, constants folded in double (64-bit build):** clang computes `1.0f / 15.0f` in double where the
  original holds a float. The cases that can be seen are fixed: animated effect textures, the length of looping effects,
  effect mesh frames, trigger times, the gamma ramp. A search of the whole tree found 94 places; the rest change a last bit
  at most and stay, after the owner's rule (`src/rust/notes/const-fold.md`, `tools/const-fold-scan.mjs`).
- **D27701 (`scene_effects`, every build):** `shadow_record_add` rounds its products as the original does (a last bit).
- **Memory from the game's pools in our own code:** the game's `operator new` allocates from the current memory pool, which is
  emptied after a level. `GlTrace`'s table lived there and crashed the game in eight scenes (fixed). The Vulkan renderer's
  texture lists could end up there too, if they grew during a load: found by reading, fixed, never seen in a run.
- **Two difftests were weaker than thought:** `__builtin_longjmp` does not restore xmm6 to xmm15 on Win64, so the random floats
  after a fatal error could be garbage. Found in gr2d's test by its mutants; `parse_strings` and `visibility_states` had the
  same harness. Repaired and rerun: 0 differences.
- **Candidate defects of the original (not in game-bugs.md: not confirmed in the game):** `gr_poly_clip_and_draw` can overflow
  its 64-vertex pool for a bitmap larger than the back end's limit (the plain C++ crashed on it in the difftest; the texture
  pack cannot reach it while the hi-res switch is on, **Inferred**); a door can keep a leftover state after a level is
  loaded again; the `$vis_base` list can be deleted twice.
- **A mistake of the round:** a scenario that writes saves ran without its prepared folder and overwrote three old test saves
  in a test folder. Two were restored; `autosave2.sav` (2026-11-03, used by nothing) is lost. The runner now stops when a
  setup fails, and the batch copies the save folders first and compares them afterwards.

### The rehearsal of the final removal

The exe with every module `--retire` can take removed (`khosani_lab`, `phoenix`, `ghost_rider`) linked with `unresolved 0`
and played all 289 scenarios identically to the settled build (the captures too, but for the save dates above).

### What the round says about the speed of the work (Inferred)

- **Porting:** the seven porters took 82 to 129 minutes for 403 functions, about an hour of it in the build queue for some.
- **From launch to verified:** about 6 hours 40 minutes: the agents 2 hours 32 minutes, the batch 3 hours 2 minutes, the last
  checks and the speed test about an hour. Building each branch once, and four test folders, saved the most time.

## Parallel round 11 (2026-12-19)

**Summary (Observed):** the seventh round of the full rewrite: the rest of rendering (the OpenGL back end, the textures and picture
files, the level's drawing) and the characters, `game/living_entity.cpp`, which every plan had missed. 10 agents, 245 functions in
six modules. With rounds 1-10, 4,470 functions in 91 modules are in Rust, plus the harness. All 361 scenarios are identical to the
settled build in the state trace on all three Rust builds, and for the first time every scenario compares its pictures and its
OpenGL calls. Plan: `src/rust/notes/round11-plan.md`.

**The owner's answers (2026-12-19):** the go, with the characters in this round.

**Times:**
- Launched 15:46. The picture hash was on main at 16:17, the OpenGL recorder at 16:18.
- The porters reported between 16:31 (char_motion) and 18:07 (bitmaps); all six were merged by 17:58. The helper, the ledger and
  the writer were done by 18:23; the game agent accepted the last lane at 18:46.
- The batch (357 scenarios on four builds) ran 18:35-22:51, sharing the test folders with the game agent through the lock.

**Results:**
- **State trace:** identical in 361 of 361 scenarios on `--rust`, `--rust-check` and the rehearsal exe, against the settled build.
  All captures are byte-identical (1,018 in the batch, between the settled build and `--rust`).
- **Pictures:** about 28,300 hashed per build. 21 scenarios had a picture that differed in the first pass. One was real (below).
  All 21 ran again on all four builds. 18 were then identical everywhere, the real one after its fix. One (`writer-ls-jadetemple-v2`)
  differs both times in `--rust-check` alone: only the black fade after a level load, whose opacity is 210 instead of 229 at frame
  6,384 (Observed); that build loads more slowly and draws the loading bar more often (Inferred as the cause). The last
  (`writer-late_bosses-titus-level`) had one odd cell in another frame and another build than before. Without the world map and
  the fade, 20 runs of 19 scenarios were odd in the first pass: 9 of the settled build, 6 of `--rust-check`, 3 of the rehearsal exe and
  2 of `--rust`, so the oddity does not follow the Rust. Cause: **Unknown**.
- **OpenGL calls:** identical in every scenario between the settled build, `--rust` and the rehearsal exe, after that one case.
- **Check mode:** about 12,098 million calls compared over all modules, 0 differences; about 826 million are round 11's (bitmaps 401,
  char_records 161, gl_backend 159, char_motion 75, char_harm 17, levelrender 14; the hottest functions are sampled).
- **Difftests** on the merged tree: 0 differences in all six; every mutant caught in the porters' runs (44, 60, 33, 56, 88, 45).
- **Vulkan:** 22 scenarios. The state trace and `GrTrace` are identical to OpenGL's; every picture and capture is identical between
  the settled build and `--rust`.
- **Saves across builds:** `tools/save-check-pair.sh` on the merged exes: the settled build and `--rust` write identical saves, read each other's and play
  them identically. `Sum-orig.exe` loads a save of `--rust` (the game agent).
- **Dual calls against the original:** 7 functions, 0 differences: `levelrender_wave_lobj` 285, `levelrender_face_vertex_colors`
  1,000, `bm_read_header` 1,200, `bm_set_reduced` 1,500, `tga_rle_encode_row` 1,500, `clip_move_to_navmesh` 2,000, `say` 400.
- **Reach:** 223 of the 245 ran in the batch (`src/rust/notes/coverage.md`, "Round 11").
- **Speed (Observed; the lead, nothing else running):** the merged plain and `--rust` exes in turn, 10 rounds each after a warm-up, on three
  long scenes (15,000 to 30,000 frames, so the level load counts little). The median of the per-round ratios, `--rust` against plain:
  `writer-pyrul_machival-machival-fight` +0.8%, `writer-ls-khosanilab-salamanka` -0.7%, `writer-ls-wolong2` +0.4% (the limit was 5%).
  Single rounds range from -21% to +10%, so the difference is too small for this test to show.

### The modules

| Module | Units | Ported | Compared / trace-only | Ran in the batch |
|---|---|---|---|---|
| gl_backend | `vsdk/gr_opengl.cpp` | 44 (9 no caller) | 38 / 6 | 33 |
| bitmaps | the bitmap manager, TGA, PCX, M2V, the JPEG writer | 60 (18 no caller) | 55 / 5 | 51 |
| levelrender | `game/levelrender.cpp` | 11 (2 stay C++: Direct3D, Glide) | 7 / 4 | 11 |
| char_harm | `game/living_entity.cpp`: damage, statuses, spells, death | 41 | 41 / 0 | 40 |
| char_motion | the same file: movement, animation | 60 | 48 / 12 | 59 |
| char_records | the same file: experience, loot, speech, loading | 29 | 25 / 4 | 29 |

### Found in the round

- **A hit effect's bone chosen from unwritten memory (the original's, settled).** `combat_get_weapon_tag_position` reads a position that
  nothing writes when the weapon's mesh lacks the tag its move names. On the early world map the blood of an arrow hit was drawn
  about 115 pixels apart in the settled build and in the Rust builds, with the same game state. The module is round 1's; no earlier
  round compared this scenario's picture. The Rust was right, the settled reference lacked the value
  (`src/rust/notes/combat.md`, a correction).
- **The lightmapped drawing had never run.** The option "lightmaps off" is on by default, so no scenario reached that half of the level's
  draw list, and the fault planted there went unseen. Two new scenarios switch lightmaps on; the fault is caught and the builds agree.
  Whether the result is what `Sum.exe` draws is **Unknown**: the builds are compared with each other, not with the original's picture.
- **The frame that orders a level load clears nothing** and shows the interface over an old buffer. The picture hash leaves it out.
- **Single pixels differ between two runs of one exe,** with identical OpenGL calls. Cause: **Unknown**. Two pairs were caught, one pixel
  each, both settled against settled (`src/rust/notes/pix_trace.md`).
- **A crash of the original that `--rust` survives:** the harness's `summon 38` during the intro of save 04 reads through a missing skeleton
  (0x51a142) in Sum.exe, the settled build and `--rust-check`; `--rust` played on, twice of twice. Both sides' code reads the same there. **Inferred:** the
  skeleton's data is already freed and survival depends on what that memory holds; which allocation differs is **Unknown**, and so is
  whether a player can reach it.
- **What is still C++** is now counted by the call graph: 430 functions, among them the path graph loader, which no plan had named
  (`src/rust/notes/cpp-left.md`).

### What the checks still cannot see

- Reach is counted by function, not by branch: the lightmap gap was inside a function that ran. Other large functions may hide the
  same (**Unknown**).
- One whole picture (frame 1800) differed in one of four `--rust-check` runs of `writer-harm-portrait-casts-v2`. Cause **Unknown**.
- `gr_opengl_apply_tint` and the level tint: no scenario shows a tint; the difftest alone covers them.
- The footstep's pitch (a planted fault in char_motion): the frequency query always fails in the 64-bit build, so no run can show it.
- Eight of the round's functions that ran nowhere read picture formats (PCX, M2V) the game does not ship (**Inferred**), or have only
  console and multiplayer callers (`update_layer`, `spell_apply_hit_effects`).

### The rehearsal of the final removal

`--retire` takes 56 modules, up from 3. The exe linked with `unresolved 0` and played all 361 scenarios identically to the settled build.

### What the round says about the speed of the work (Inferred)

- **Porting:** the six porters took 44 to 140 minutes for 245 functions, up to about an hour of it waiting for builds.
- **From launch to verified:** 8 hours 23 minutes (15:46 to 00:09): the agents about 3 hours, the batch 4 hours 16 minutes beside their last
  hour, the reruns and their causes 40 minutes, the speed test 38 minutes.
- **What saved time:** the batch shares the test folders with the agents, one scenario at a time, instead of waiting for empty folders.
  **What cost time:** four builds of each of 361 scenarios with the picture hash; the processor was at 97% with four games.

## Parallel round 12 (2026-12-20 to 21)

**Summary (Observed):** the eighth round of the full rewrite: the rest of the game's and the engine's functions except the script
editor and the listbox. They had stayed C++ for structural reasons (objects with destructors, virtual tables, variable arguments, the
allocators), so the round first made one device for each reason (step 0) and then used it in six lanes. 12 agents. The lanes report
234 of the 236 planned functions ported; with rounds 1 to 11, 4,704 functions in 99 modules are in Rust, plus the harness. All 405 scenarios of the batch are identical to the settled build in the state trace on all three
Rust builds. Plan: `src/rust/notes/round12-plan.md`.

**The owner's answers (2026-12-20):** the go; the script editor waits for round 13; SummonerFix comes after the switch and is then
incorporated directly into the game's own code.

**Times:**
- Launched 2026-12-20 15:22. Step 0 on main: helper_a's frame objects, virtual tables, variadic calls and allocators at 16:33, helper_b's
  table image at 17:22, its globals image and start-up order check at 19:44.
- The lanes were merged at 20:27, the game agent's scenarios at 20:59.
- The batch (405 scenarios on four builds) ran 21:00 to 01:05; reruns, difftests, Vulkan, saves and the speed test followed until 02:30.

**Results:**
- **State trace:** identical in 405 of 405 scenarios on `--rust`, `--rust-check` and the rehearsal exe, against the settled build.
  `GlTrace` and every capture: 0 differences.
- **Pictures:** 9 scenarios had a picture that differed in the first pass. All ran again: identical everywhere on `--rust` and the
  rehearsal exe; `--rust-check` had one odd cell in two of them (`ai_combat-luminar-grab` frame 2,700, `writer-ls-jadetemple-v2`
  frame 6,420). This is the single-pixel oddity of round 11, cause **Unknown**.
- **Table image (new, `--tableimage`):** differed in 20 scenarios, all in records that differ on main without round 12 (the path grid) or
  between two runs of the settled build (5 door records of the Khosani laboratory). **Inferred:** none comes from the round.
- **Difftests** on the merged tree: 0 differences in all seven (file objects 3 × 3,000, tables_game about 30,000, tables_levels 1,091,
  path_assets 4,986, object_life, main_loop 11 runs, console_saves 100,000).
- **Vulkan:** 26 scenarios, 0 validation warnings. The state trace and `GrTrace` are identical between OpenGL and Vulkan, and between
  the settled build and `--rust` under Vulkan; captures identical; one odd pixel cell in two scenarios.
- **Saves across builds:** `save-check-pair` on the merged exes: identical saves, each build reads the other's and plays it identically.
  `Sum-orig.exe` loads the Rust build's saves (the game agent).
- **Dual calls against the original:** `spell_cast_execute` 28 of 31 identical; the other 3 differ only in the bitmap manager's heap
  state (**Inferred**). `spell_spawn_creature` 1 of 1.
- **Reach:** 33 of the 45 functions the plan called never reached ran in the new scenarios; of the other 12, 5 run only from the
  planted crash or a frame cap, `launch_updater` never runs by design, and of the last 6 one runs only at load and exit, the others in no scenario.
- **What left C++ (`tools/cpp-census.mjs`, `--rust`):** the game's functions that are live from the game went from 430 to 225 (9,903
  instructions). The larger bodies left are the listbox (round 13), the Direct3D and Glide draw lists, the two movie functions,
  `gr_opengl_set_pixel_format` (the host, round 14), `vector3::cross` (a header inline), the start-up initialisers (round 13) and four
  small constructors and destructors. The glue grew to 9,695 functions (55,198 instructions).
- **Speed (Observed; the lead, nothing else running):** the merged plain and `--rust` exes in turn, 10 rounds each after a warm-up. The
  median of the per-round ratios, `--rust` against plain: `levels48` -3.3%, `writer-pyrul_machival-machival-fight` +1.1%,
  `writer-ls-wolong2` +0.9% (the limit was 5%). Single rounds range from -8.5% to +27% (one slow round of wolong2), so the difference is
  too small for this test to show.

### The modules

| Module | What | Ported |
|---|---|---|
| allocators, file_objects | step 0: the memory pools and the file, string and timer objects | 40 |
| tables_game | the game's table parsers (items, conversations, spells, surfaces, bosses, credits) | 10 |
| tables_levels | the level tables | 9 |
| path_assets | the path graph loader, asset files | 23 |
| object_life | spell cast, the objects' lives, small rest | 84 |
| main_loop | the main loop, the crash handler | 23 |
| console_saves | the console commands, save files | 45 |

Two pilots: `RUST_DATA_PILOT` puts the journal's data (37 objects) in Rust, and the glue pilot makes `ls_common` call Rust directly (108 of
167 callbacks gone). Both played their scenarios identically. Estimates from them (**Inferred**): the data of round 13 about 60 to 75
agent-hours; the glue of round 15 can be collapsed by a tool for about 3,100 to 3,500 of 4,061 callbacks. The script editor's trial
showed its C++ writes the same files as `Sum-orig.exe`; it fixed a `qsort` and a -0.0.

### Found in the round

- **A crash after a chain of summons** happens at the same frame in plain, settled and `--rust` (a character instance whose character is
  -1; **Inferred:** reused summon memory). Whether `Sum.exe` crashes there is **Unknown** (the harness could not cast there in the
  original), so it is not in game-bugs.md.
  **Corrected 2026-12-21: only the test's shortcut crashes, not play.** One summon can exist at a time (`skill_is_usable`), and the
  scenarios kept to that, but ended each creature with the `kill_summon` console command. **Observed** on the plain 64-bit build, two chains of
  6 and 8 creatures: with `kill_summon` both crash, also with 720 frames between summons; ended through `summon_dismiss`, the function Banish
  calls, both survive, with the cheat that skips the cooldown and with the real 30 seconds. **Observed** in the code: death ends the creature's
  effects (`fx_end_owned`), `kill_summon` removes it without that, and the next summon reuses the same memory. **Inferred:** a leftover effect
  then reads the new creature's data. `Sum.exe` was not run.
- **Animated characters kept over a level change** hold skeleton pointers into the emptied level pool (**Observed** in the table image;
  whether it matters is **Unknown**).
- **Values of the path graph that nothing writes** (`pf_bsp.data` of type 3, `pf_cell._unk08`), older than the round; path grid rows that
  point outside the cell pool (**Unknown**).
- **The allocation log** differs in two known ways: the settled build's first heap block of 43,008 bytes, and the text tables' pool blocks,
  which `--rust` does not have since round 2 (**Inferred**).
- **Weak spots of the original:** `get_token`'s 128-byte token has no bound; `events_parse_table` hangs on an unknown line.
- **The script editor never answered a click, in `Sum.exe` as in our builds:** in v1.40 nothing in the running game passes input to its
  windows. The trial adds that to the 64-bit C++ build, in agent mode only; whether players get it is the owner's decision. The `--rust`
  build does not have it yet (round 13). Details: `src/rust/notes/editor-trial.md`.

### What the checks still cannot see

- object_life's hard planted fault (the order of a `where` in K300) was caught only by its difftest, not in the game.
- Earlier difftests that rename symbols with `llvm-objcopy --redefine-sym` may have compared a function with itself in some cases
  (**Inferred**; to be spot-checked).
- The odd single pixels and the door records that differ between two runs of one exe (causes **Unknown**).
- *Found 2026-12-21 (round 13, Observed):* the table image read two of its tables, `surface_types` and the footstep feedback tables of
  `game/gamesound.cpp`, through Sum.exe addresses that landed in a neighbouring object. Both builds read the same wrong bytes, so in
  round 12 those two tables were compared in name only. Fixed in round 13 (2fe1584d); details in `src/rust/notes/table_image.md`.

### The rehearsal of the final removal

`--retire` takes 64 modules, up from 56. The exe linked with `unresolved 0` and played all 405 scenarios identically to the settled build.
Its census finds 242 live game functions and 9,351 glue functions.

### What the round says about the speed of the work (Inferred)

- **From launch to verified:** about 11 hours (15:22 to 02:30), against 10 planned: step 0 about 2, the lanes about 3, the batch 4 hours
  5 minutes, the rest 1.5.
- **What cost time:** the table image's false alarms (a union read as a pointer, pointers into the exe image) until helper_b fixed them,
  and the lock's race (two holders of one folder), fixed with an exclusive create.

## Parallel round 13 (2026-12-21 to 22)

**Summary (Observed):** the ninth round of the full rewrite, in two stages. The data half moved the game's and the engine's data objects
from C++ to Rust, with their start-up code. The functions half ported the script editor and the list box it is built on. Stage 1 (5 agents)
built the devices and the checks; stage 2 (11 agents) did the work. The four function lanes report 195 functions; with rounds 1 to 12 that
is 4,899 functions in 103 modules, by the rounds' own counts (**Inferred**, a sum). 108 live game and engine data objects are still
defined in C++, and none of them is the game's own data. All 416 scenarios of the batch that are not editor scenarios are identical to the
settled build in the state trace on all three Rust builds, apart from known classes listed below. The 14 editor scenarios write
byte-identical files. Plan and stage 1 results: `src/rust/notes/round13-plan.md`.

**The owner's answers (2026-12-21):** the go for each stage; the script editor is built for all versions, after the port works in Rust, as a
feature with its own setting (agent mode until then); the REA upgrade waits until after this round.

**Times:**
- Stage 1: 2026-12-21 16:45 to 19:13 (the gate passed).
- Stage 2: launched 20:41; all lanes merged at 23:54 (4cdb55e8); the editor's final runs until 01:22.
- The batch (416 scenarios on four builds) ran 00:44 to 07:23, the checks after it until 07:50, then the speed test.

**Results:**
- **State trace:** identical on `--rust`, `--rust-check` and the rehearsal exe, against the settled build, in every scenario but these:
  - `items-popup` differed from frame 1,401 on `--rust` and the rehearsal exe. **Withdrawn the same day:** no build reaches the scenario's
    last command (the agent's commands fall behind the frames, so each build stops at a different point). A short test of the same adds,
    twice on each build, gives identical traces (Observed). Before it is used again it needs fewer commands per frame.
  - Four scenarios crash on every build, the settled one included, as they have since rounds 5 and 6 (`avoidance-console`, `player-console`,
    `ai_think-stealth`, `writer-gameplay-character`). Cause not looked into (**Unknown**).
  - `save_check-load` needs the save that `save-check-pair` writes and is run with it (below).
- **Table image:** 23 scenarios differ in the path grid or the door records only. In 17 the settled build differs from itself between
  two runs. In 2 the path grid differs steadily on all three Rust builds (**Inferred:** the harmless path grid class of round 12).
- **Noise:** two input values (`interface_input_delay_timer`, `mouse_dx`) that come and go between runs; single picture cells with
  identical OpenGL calls. No other OpenGL, `GrTrace`, sound, file, screen or capture difference.
- **Data:** `tools/data-check.mjs` finds 2,716 of 2,716 objects the same in the all-data build (484 start-up objects by size, alignment and
  kind only). Wave 1's three planted faults were all caught. The tool moved about 2,200 objects alone; the three data lanes moved 131, 94
  and 132 by hand, the editor's lane its 161.
- **Start-up and exit:** each unit keeps its C++ initialiser slot, which calls its Rust function, so the order stays the original's
  (reverse link order, observed with `tools/init-trace.mjs`). All 180 exit destructors were read: none changes a file, the screen or a
  device. With all data in Rust, 172 are gone and the exit writes the same `summoner.cfg`.
- **The editor:** 14 scenarios on `Sum-orig.exe`, the settled build and `--rust`. Every file they write is byte-identical, every trace is
  identical, `GrTrace` included, and `--rust-check` was identical on three. All 121 editor bodies have run.
- **Difftests:** listbox 56 functions, about 112,000 cases, 61 of 61 mutants caught; editor_files 54, 3 × 108,000 cases; editor_windows
  42, 420,000 cases, 42 of 42; editor_world 43, 430,000 cases, 43 of 43. All with 0 differences. `cargo test --release`: 271 passed.
- **Planted faults in the game:** both list box faults were caught, by the screen draw hash, `GlTrace` and `GrTrace`, but not by the state
  trace or `PixTrace`.
- **Vulkan:** 26 scenarios, settled against `--rust`, identical in every trace. Validation warnings were not checked this round.
- **Saves:** `save-check-pair`: identical saves; each build loads the other's and plays it identically for 900 frames. `Sum-orig.exe` loads
  the save `--rust` wrote, with the same party, and walks.
- **The sweep:** 5,618 matched, 0 lost; `check.mjs` 0 errors.
- **Speed (Observed; the lead, nothing else running):** the merged plain and `--rust` exes in turn, 10 rounds each after a warm-up.
  The median of the per-round ratios, `--rust` against plain: `levels48` +2.2%, `writer-pyrul_machival-machival-fight` -2.3%,
  `writer-ls-wolong2` -1.6% (the limit was 5%). Single rounds range from -20.7% to +41.6%, wider than in round 12, so the difference is
  too small for this test to show.

### The modules

| Module | What | Ported |
|---|---|---|
| listbox | the list box class and its virtual tables, the small accessors and constructors round 12 left | 56 |
| editor_files | everything that reads or writes files, the dialogs that change scripts | 54 |
| editor_windows | `create_ui`, the other windows and their callbacks, the action lists | 42 |
| editor_world | input, picking, drawing, placing and deleting, the ray and sphere helpers | 43 |
| data (12 groups and the editor's) | the data guards of 177 units, AUTO by the tool, HAND by three lanes | about 2,700 objects |

### Found in the round

- **The editor deletes actions by the original's arithmetic.** `script_editor_delete_selected_action` divides a pointer difference, and in
  the 64-bit layout that gives other results. The 64-bit C++ and the Rust now code Sum.exe's outcome directly: a record inside
  `script_objects` is removed, any other moves nothing (a2eb5a69).
- **A loaded cutscene script loses its character's actions** in the editor (`editor-cutscene-del`), the same in `Sum-orig.exe`, the settled
  build and `--rust`. The saved scripts' lost `#Objects` records are the original's behaviour.
- **A value nothing writes:** `gr_vertex::_unk1a`, settled to 0 (editor_world).
- **The table image read two tables wrongly** in round 12 (fixed in stage 1, see round 12).
- **The test runner's disk:** the editor's screen traces filled C: for six minutes (2026-12-21, 23:40 to 23:46). Nothing was lost; one
  editor_windows run was invalid and was repeated. The runs now stop below 25 GB free.

### What the checks still cannot see

- The bytes of start-up objects: `data-check.mjs` compares only their size and alignment. Only the globals image at `WinMain` checks their
  values.
- A planted list box fault showed only in the drawing traces, not in the state trace or the pictures. A drawing fault needs `GlTrace` or
  `GrTrace`.
- A `--config fixed` Rust build was not searched for data differences (**Unknown**).

### The rehearsal of the final removal

`--retire` takes 68 modules, up from 64. With all data on it linked with `unresolved 0` and played the batch as the other Rust builds did.

### What the round says about the speed of the work (Inferred)

- **Stage 1** took 2.5 hours, against 3 to 5 planned. **Stage 2** took about 3 hours to merged, against 11 to 14 planned; the pilots' 60 to
  75 agent-hours for the data were far too high, because the tool moved 86% of the objects.
- **The batch** took 6 hours 40 minutes for 416 scenarios on four builds: the game, not the porting, is now the slow part.

## Parallel round 14 (2026-12-22 to 23)

**Summary (Observed):** the tenth round of the full rewrite, the host, in two stages. Stage 1 (8 agents) put the instruments in Rust: the
sound, OpenGL, screen, picture, file, globals, start-up and repeatable-run trace writers and the table image, each checked in dual mode
(`[Debug] RustTraces=2`: the C++ and the Rust write the same file, and the two must be byte-identical). Stage 2 (11 agents) put the host in
Rust: the DirectSound and OpenGL shims' forwarding, the display, brightness and host units, the keys and the controller, the movie player,
the whole Vulkan renderer, the experimental features and libjpeg's compression path. Each part's C++ is kept whole as `cpp_*` behind
`RUST_HOST_<PART>`, and `[Debug] RustHost=0|1` picks the side in one exe, so the two hosts are compared in the same build. In the merged
batch the settled build, `--rust` and the rehearsal exe (`--retire`, 80 modules) are identical in every repeatable trace of 421 scenarios,
apart from known classes. What is still C++ outside `game/` and `vsdk/`: `src/rust/notes/host-census-r14.md`. Plan and per-stage results:
`src/rust/notes/round14-plan.md`.

**The owner's answers (2026-12-22):** two stages; the `ash` crate for Vulkan; `gl` and `ffmpeg-sys-next` dropped; libjpeg ported (option A);
test hooks allowed for testing (listed on "Before the switch"); the desktop-changing runs in one block at the start of stage 2 and one at its end.
Before the round the toolchain moved to Node 26 and REA 7.2.0 with Ghidra 12.2 ([setup](../setup.md)).

**Times:**
- Stage 1: 2026-12-22 17:52 to about 21:00 (the gate passed). The first desktop block: 21:06 to 21:58.
- Stage 2: launched 21:56; the last lane merged 2026-12-23 02:45 (4095663a).
- The merged batch (421 scenarios on four builds): 02:24 to 11:50. The speed test after it. The second desktop block: 13:40 to 14:45.

**Results:**
- **The batch** (settled, `--rust`, `--rust-check`, `--retire` 80): settled = `--rust` = `--retire` in every repeatable trace, after a second
  run of each first difference.
  - The four scenarios that crash on every build since rounds 5 and 6 crash again, the settled build included (**Unknown** cause).
    **Answered 2026-12-23 (round 15 step 0):** the original's behaviour, reached only through developer console commands and harness
    shortcuts; `Sum-orig.exe` crashes the same way in all four (**Observed**): `character Joseph` (`player-console`,
    `writer-gameplay-character`) copies a NULL name; Joseph sneaking after `max_skills` (`ai_think-stealth`) plays animation -1; and in
    `avoidance-console` a harness `summon` 1.7 s after a dismissal, or `avoidance no_remove` during one, reads the dying summon's freed
    data. No console exists in v1.40, so none goes into game-bugs.md (`src/rust/notes/round15-step0-unknowns.md`, item 4).
  - Table image: the path grid and door records of 25 level scenarios differ between the settled and the Rust builds, and between Rust builds,
    with the state and the pictures identical (**Inferred:** pointer bytes, the known class).
  - `--rust-check` only: `keys-bindings-mouse` makes one extra random call from frame 423, and `writer-ls-jadetemple-v2` differs in pixels at
    frames 6,420 and 6,480, each in 3 of 3 runs. Neither shows in `--rust` or the rehearsal exe (**Unknown** cause).
    **Answered 2026-12-23 (round 15 step 0):** `keys-bindings-mouse` was the check glue: a mouse button bound to a key (`MouseMiddle=Space`)
    went through `modern_mouse_button` on the C++ side and again on the Rust side, so the pause toggled on and off; the call is now a recorded
    world call and `--rust-check` equals `--rust` (**Observed**). `writer-ls-jadetemple-v2` is the original's loading screen, whose progress
    callback runs every 100 ms of wall clock: the slower check exe drew one more loading frame after the world map's load, which moved the
    fade-in one frame ahead (pixels at most 3 levels brighter; **Observed** in the GrTrace and the code). Not a port difference
    (`src/rust/notes/round15-step0-unknowns.md`).
  - The test runner's cleanup deleted 113 scenarios' traces mid-run; 85 were run again on all four builds, the other 28 judged from its first pass.
- **Dual mode** (`RustTraces=2`, 100 scenarios): 990 of 990 C++/Rust file pairs identical; the repeatable-run check 0 differences.
- **Vulkan:** 30 scenarios with `repro-run --vkvalidate` (new): 0 errors and 0 warnings in 60 of 60 runs.
- **Editor:** 42 of 42 pairs identical. **Saves:** each build loads the other's save and plays 900 identical frames; `Sum-orig.exe` loads the
  `--rust` save and walks.
- **Each lane** passed `RustHost=0` against 1 and settled against `--rust` on its own scenarios, with its three planted faults caught in the
  game and an out-of-game difftest with 0 differences (mutants caught: movies 11/11, keys 13/13, display 18/18, vk_b 12/12, features 29/29,
  jpeg 29/29). The game's JPEG screenshots are md5-identical between the C library and the Rust.
- **The second desktop block** (79 runs, settled, `RustHost=0` and `--rust` in each case; reference: the first block): window, borderless,
  exclusive and exclusive at 1920x1080 under OpenGL and Vulkan identical in every trace, the desktop's mode back at exit; brightness Ramp 6 =
  6 = 6 `SetDeviceGammaRamp` lines on both renderers, Auto and Shader none, captures identical; the logo and credits movies with sound give
  byte-identical movie traces with 0 chunks dropped; with focus loss, minimise and resize during the credits the Rust host falls behind as the
  C++ does (154 chunks dropped, about 9.4 s late, the same frames); the volume slider's 356 read-backs equal their arguments; every planted
  fault caught. The monitor's gamma ramp equalled the saved one after every run.
- **Speed (Observed; the lead, nothing else running, 10 rounds after a warm-up):** the median of the per-round ratios, `--rust` against plain:
  `levels48` -0.8%, `writer-pyrul_machival-machival-fight` -2.4%, `writer-ls-wolong2` -0.8%.
- **The sweep:** 5,618 matched, 0 lost; every configuration touched links with `unresolved 0; multiply defined 0`.

### Found in the round

- **The first desktop block's "no gamma ramp in an OpenGL window" is withdrawn (2026-12-23):** `writer-options-playmenu` clicks at the
  borderless window's positions, so in `Mode=Window` the options screen never opened. The scenario `display-window-options` opens it, and the
  ramp moves under both hosts.
- A NaN `XpMultiplier` became `INT_MIN` in the C++ and 0 in the first Rust (the features difftest); the Rust now gives the C++'s result.
- vk_b's first Rust took two buffers from the C heap where the C++ uses the game's `operator new`; unused bytes of the model pools then differed
  in the globals image. Fixed.
- gl2's fault 1 (a wrong blend factor) also changed the game state of `walk-masad` from frame 3,022 (**Unknown** why).
  **Round 15 step 0 (2026-12-23): not reproduced.** On 60b12cbb, `RustGlFault=1` against no fault in three pairs, the last with gl2's instruments:
  every picture differs, the state trace is identical in all 4,800 frames (**Observed**). The game reads pixels back only for the save thumbnail
  and screenshots. What made gl2's one run diverge stays **Unknown**; candidates (**Inferred**): the original's wall-clock paths, the loading
  screen's 100 ms callbacks and the DirectSound play position, which a slower drawing shifts
  (`src/rust/notes/round15-step0-unknowns.md`, item 3).
- The keys watcher, in the C++ and kept: an ignored `[ConsoleKeys]` line is logged at each reload, and that log write starts the next reload.
- glslc cannot write an output path over 260 characters; `build.rs` now writes a short temporary file. Keep build folders short.
- `repro-run --vkvalidate` turns `Mode=Exclusive` into a window, so validation never sees exclusive mode.
- Under `RustHost=0` a Vulkan host trace ends without the `vkReleaseFullScreenExclusiveModeEXT shutdown` line (and at 1080 without the desktop
  mode line); the settled build and `--rust` write both, and the desktop's mode did come back (**Unknown** cause).
  **Cause found 2026-12-23 (round 15 step 0): a port bug, fixed.** Every `RustHost=0` Vulkan run, windowed too, crashed at exit (no at-exit
  report lines either): the C++ `vk_shutdown` clears `vk_render_done` with 16-byte aligned stores, and the Rust definition of that shared array
  was only 8-aligned (**Observed** with lldb). The crash came before the release and the desktop-mode lines; Windows restored the mode. Both
  shared arrays are now `#[repr(C, align(16))]`; windowed `RustHost=0` exits normally and equals `RustHost=1` (**Observed**); the exclusive
  runs wait for the desktop block (`src/rust/notes/round15-step0-unknowns.md`, item 2).
- The exclusive mode change's fields are 0x580000 (the block plan said 0x5c0000).
- `eaxlogo.bik` never plays in either host, in either block (**Unknown**).
- `Antialiasing=4` is not repeatable even between two runs of the settled build, under OpenGL and Vulkan: it is left out of byte comparisons.
- **Added 2026-12-23 (round 15 step 0):** the round's four Unknowns that needed the C++ or check mode were looked into; the answers stand under
  their entries above (two `--rust-check`-only differences, the four crashes, `walk-masad`, the Vulkan exit). Two were ours and are fixed: the
  input glue's doubled key and the Vulkan shared arrays' alignment. One more class to census: Rust-defined arrays that C++ clears or copies
  with aligned stores (`src/rust/notes/round15-step0-unknowns.md`).
- After the second desktop block's exclusive 1080 Vulkan run (14:37) every audio endpoint of the test machine read "not present"; the last seven
  runs had no DirectSound. Not a build difference (**Unknown** cause; the display mode change is suspected).

### What the checks still cannot see

- 3D sound and EAX: no scenario calls them; only the ds2 difftest covers them.
- The controller with a pad connected: the agent's `pad` command is refused in frame mode; only the keys difftest covers the mapping.
- Hi-res images and fonts: the test folders have no texture pack.
- Vulkan validation in exclusive mode (above).

### The rehearsal of the final removal

`--retire` takes 80 modules: round 13's 68, stage 1's three instruments and the nine host parts. With the whole C++ Vulkan renderer, the
shims' C++ forwarding, the display, keys, movie and feature units and libjpeg's objects left out it links with `unresolved 0` and plays the
batch as `--rust` does.

### What the round says about the speed of the work (Inferred)

- **Stage 1** took about 3 hours, against 4 to 6 planned. **Stage 2** took about 5 hours to the last merge, against 6 to 9 planned.
- **The batch** took 9 hours 30 minutes for 421 scenarios on four builds; the two desktop blocks about an hour each.

## Parallel round 15 (2026-12-23 to 24)

**State: merged and tested, the block on the owner's desktop included (2026-12-24). Open: a real controller, and the owner's word on the Rust movie decoder.**

**Summary (Observed):** the eleventh round of the full rewrite and the last before the switch. Its result is the first Summoner exe without the game's C++: `link-build --retire all` followed by
`spike-build --no-cpp` builds a cargo exe to which the linker is given none of the C++ objects. `cpp-census --rest` finds no live C++ function, data object or virtual table in it. What is left
that is not Rust: Windows' and the drivers' DLLs, llvm-mingw's start-up code, C runtime and libunwind, and FFmpeg's DLLs for the movies (a Rust decoder exists, below). That exe played the whole
golden set, 461 scenarios, and no fault was found in it. Every module's C++ stays in the source and in the normal builds until the switch (owner, 2026-12-17).
Plan and per-stage results: `src/rust/notes/round15-plan.md`.

**The owner's answers (2026-12-23):** Rust only wherever it can be, number formatting and the movie decoder included; multiplayer a placeholder, with a message on the menu later; Direct3D and Glide
out of the 64-bit game; a fresh reference tag, `cpp-reference-2026-12-23`; check mode does not outlive the C++, the golden traces take its place.

**Times:** step 0 on 2026-12-23; stage 1 launched 17:12, merged 21:00 to 22:00; stage 2 launched 22:10, merged 2026-12-24 01:00; the full run on the Rust-only exe 01:01 to 02:50; the checks after it
until 03:09; the speed test 03:12 to 03:53.

**What was made:**
- **Golden traces** (step 0): the settled build's traces of 417 OpenGL, 14 editor and 30 Vulkan scenarios, kept outside the repository; `tools/golden-diff.mjs` judges any later exe against them.
- **The rewiring:** `tools/glue-rewire.mjs` binds a Rust module's callback straight to its Rust target (5,005 of 7,637 declarations by the tool; the rest by hand, in `src/rust/pathfinding/src/rewire/`).
  It sits under the `retired_<module>` features, so `--rust` and `--rust-check` keep their glue.
- **The start-up list**, `WinMain`, the virtual tables, constructors and the remaining data in Rust; the C runtime's number formatting in Rust.
- **The parts of the multiplayer units that single player runs** are ported (`mp_shared`); the rest are stubs (`mp_stub.rs`), as are Direct3D and Glide (`gr_stub.rs`).
- **A Bink decoder in Rust** (`[Debug] MovieDecoder=rust`; the default is still FFmpeg): the picture is bit-exact on all 5,139 frames, and 0.054% of the sound samples differ from FFmpeg's by 1.
  Whether it replaces FFmpeg is the owner's decision, after a listening test.

**Results:**
- **The Rust-only exe against golden:** batch 417 played, 389 equal at the first run; editor 14 of 14; Vulkan 30 of 30 with 0 validation errors and warnings. The 28 others:
  21 in the table image only (20 in bytes nothing writes, by dumps of both exes; one equal on replay, its class **Inferred**), 2 with one stray picture cell, gone on replay, 2 with the window's focus
  lost, 2 where golden read files after the script's end, and `items-popup` (F2 below).
- **Check mode** (10 scenarios): 104 modules, 0 differences, 120 trace twins identical. Some sound calls differ from golden there (cause **Unknown**, not traced).
- **Saves** (a town, a dungeon, late in the story): the Rust-only exe, the settled exe and `Sum-orig.exe` exchange saves with equal fields; the first two write byte-identical files. Not run:
  `Sum-orig.exe` loading a save of the settled exe.
- **`summoner.cfg` and the registry dump** byte-identical; the logs differ in measured times and the instruments' start-up lines. `FillAlloc=0xCD`: 3 scenarios equal.
- **The `--rust` build** of the merged lanes: code and data byte for byte the same as before stage 2 (at c0dcf691; the harness fix F2 and two declarations of the editor came after it).
- **Speed (nothing else running, 10 rounds after a warm-up), this time the Rust-only exe against the settled C++ exe:** the median of the per-round ratios is `levels48` -0.7%,
  `writer-pyrul_machival-machival-fight` -1.4%, `writer-ls-wolong2` -0.8%; single rounds spread from -19% to +12% in the last two, so this shows no difference, not a gain.
- **The block on the owner's desktop** (2026-12-24 10:12 to 11:08, 70 runs; settled C++, `--rust` and the Rust-only exe; the owner allowed it that morning):
  - Window, borderless, exclusive and exclusive at 1920x1080, OpenGL and Vulkan: state, pictures, OpenGL and renderer calls, sound and host traces equal; the desktop's mode back at exit.
  - Brightness Ramp, Auto and Shader on both renderers: 6, 0 and 0 `SetDeviceGammaRamp` calls on both sides, pictures equal; the gamma ramp equal to the saved one after all 70 runs.
    In seven runs a sound played on another channel number; the settled exe's own runs differ so too, and `sound-trace-diff` finds the calls identical.
  - The volume slider's 356 read-backs equal their arguments.
  - Movies with sound: the intro and the credits, FFmpeg in both exes and the Rust decoder in the Rust-only one, OpenGL and Vulkan: every frame of the Rust decoder equals FFmpeg's (416 and
    4,548), the same number of audio blocks, none dropped; a planted decoder fault changed all 4,548 frames. Focus loss, minimise and resize during the credits: as the C++ (153 to 154 blocks
    dropped, about 9.4 s late in a window, as in round 14; none dropped in exclusive mode).
  - The `RustHost=0` Vulkan exit fixed in step 0 is confirmed in exclusive mode: the release and desktop-mode lines are written.
  - **Not run:** a real controller (none was connected), a sound device unplugged during play.
- **The sweep:** 5,618 matched, 0 lost; `--rust`, `--rust-check` and `--retire all` link with `unresolved 0; multiply defined 0` and pass `align-check`.

### Found in the round

- **F1, in the retired build only, fixed:** a console command without its argument ended the process. The console's error jump unwinds the stack, and our stub of `rust_eh_personality` returned nothing,
  so Windows took a leftover register for its answer.
- **F2, in the test harness only, fixed:** the Rust harness stopped running commands once its 16 KB answer was full. It had been explained on 2026-12-22 as commands falling behind the frames.
- **`items-popup` tested almost nothing of the popup:** it opened and closed it within one frame, and its script is longer than the 16 KB command buffer. Three scenarios replace it
  (`items-popup-types-a`, `-types-b`, `-inventory`); they trace the popup's state for all 360 item types.
- **`glue-rewire --abi-check` had passed without checking** when its IR lacked the retired features; it refuses such an IR now.
- **A stray picture cell** appears now and then in one frame of a run, with equal OpenGL calls: between the settled exe's own two runs in 9 of 417 scenarios, so it is not the Rust's (cause **Unknown**).
  Twice nearly a whole picture differed for one frame, once on the retired exe (`levels48`, 5,760) and once on the settled one (`late_bosses-luminar-fight`, 8,700).

### What the checks still cannot see

- The item popup's drawing over all item types.
- Round 14's list still holds: 3D sound and EAX, a connected controller, the texture pack, Vulkan validation in exclusive mode.
- Seven scenarios differ between two runs of the same settled exe, so their later frames prove nothing (cause **Unknown**).
- 101 callbacks of the characters lane never ran against their C++ side by side (the tool's check and play only), and the hand-written bodies of the rewiring have no difftest rows.

### What the round says about the speed of the work (Inferred)

- **The porting** took about 8 hours for both stages, against 10 to 16 planned.
- **The full run** took under 2 hours, against 9.5 in round 14: the golden traces mean one build plays instead of four.

## Round 16, the switch (2026-12-24)

**Summary:** the 64-bit game is now built from Rust alone, with one command (`node tools/rust-game.mjs`) and no C++ compiler step. The Rust code that existed only
to run beside the C++ is gone, and so is the Rust side of the C++ sources; every C++ build stays in the repository and still builds. The plan, with the owner's
decisions: `src/rust/notes/round16-plan.md`. The state before the clean-up is the tag `rust-beside-cpp-2026-12-24`.

### The owner's decisions (2026-12-24)

- Multiplayer is not ported. Its menu entry opens a message box that says so.
- All C++ builds are kept (shipped, fixed, experimental; Visual C++ 6 and clang; 32 and 64 bits).
- The test tools stay in the Rust game, off by default.
- The Rust movie decoder replaces FFmpeg in the Rust game.
- The check with a real controller comes last.

### What changed (Observed)

- **The build:** `tools/rust-game.mjs` runs cargo and writes the exe, its map and the address table the tests use. `--test` runs the 288 unit tests. The GitHub
  workflow has a step for both *(written, not yet run there)*.
- **Out of the Rust:** the connecting code between modules and C++, the planted-fault keys, the counters and comparisons of check mode, `RustHost`, `RustTraces`,
  `RustHarness`, the FFmpeg path: 246 files no longer used, and every module now calls the others by their own names.
- **Out of the C++:** the `RUST_*` defines and their glue. The byte match is unchanged (5,618, 0 lost), and all six 32-bit builds and the 64-bit ones link with
  nothing unresolved.
- **Out of `tools/`:** 150 files that compared the two languages side by side; [their documentation](rust-port-tools.md) is kept.
- **After each step** the exe's functions were compared with the previous exe's, instruction by instruction with addresses masked. The two last cleaning steps left the
  same instructions, except three functions where the compiler wrote the same comparison another way.

### Checks (Observed)

- **Replays against the golden traces:** 417 OpenGL scenarios (the last clean-up of three functions came after this run): 381 equal at once, 36 explained:

  | Class | Scenarios | Evidence |
  |---|---|---|
  | Memory the game never reads (`pf_grid` rows without cells, door padding) | 20 | every differing field read on both sides |
  | Sound blocks of the credits (the Rust decoder's rounding) | 4 | every picture equal; 2,591 blocks a pass differ, the number accepted in round 15 |
  | The new multiplayer message | 1 (`mainmenu-screen`) | intended |
  | One picture cell, or one whole picture for one frame, with equal OpenGL calls | 3 | the C++ reference shows both kinds between its own runs; the whole picture did not come back in three replays |
  | The test's surroundings: a save folder at the 32-save limit, the mouse on a menu button, screenshot numbers, a reference that ran on after its last frame | 4 | the full folder moves the C++ at the same frame (421); the screenshots are byte-identical |
  | A held key and the window's focus | 3 | below |
  | `items-popup`, replaced by its three parts | 1 | round 15 |

  **Held keys:** the replays run beside other games, and a window that loses the focus releases its held keys. In `writer-tour-liangshan` four of the five
  runs that differed do so two frames after such a loss (the fifth has no line for it, cause **Inferred**); run alone it is identical five times out of five. `writer-hud-keys` depends on the focus itself: run alone,
  the Rust game and the C++ both pause at the posted Ctrl+S (five of five each), while golden, recorded beside other games, saved. A posted key is not a real one, so this says
  nothing about a player's keyboard.
- **The script editor:** 14 of 14 scenarios, every trace and every file it writes identical.
- **Vulkan:** 30 scenarios with the validation layer: 28 equal at once, 0 errors and 0 warnings in all 30. The other two are the multiplayer message and the mouse on a menu button.
- **New scenarios:** `items-popup` is split in three that fit the command buffer, and `inventory-popup-scroll` reaches the item popup's scroll bar for the first time (arrows,
  held arrow, dragging): the only item text longer than a page belongs to eight of the 358 item types. All four are identical to the C++ reference.
- **Saves:** a town, a dungeon and a late save, exchanged between the Rust game, the C++ reference and the original `Sum.exe`: 33 saves with equal fields, and the first two
  write byte-identical files. In one of the 33 runs the original did not reach play and saved nothing (cause **Unknown**); the same load worked three times out of three afterwards.
- **Normal play** (no test clock): the frame counter runs on real time, a save carries the real time, and the autosave made at 14:36 is described "2:36 pm". Autosave writes nothing when
  the folder holds 32 saves or more, the game's own limit.

### Not covered (as of this round)

- A real controller (the owner put it off again on 2026-12-24).
- The minimise fault below.

**The block on the owner's desktop** (2026-12-24 22:17 to 23:02, 61 runs, and six repeats until 23:19; the settled C++ and the final Rust exe; the owner allowed it that evening). **Observed:**
- Window, borderless, exclusive and exclusive at 1920x1080, OpenGL and Vulkan: every trace equal, but for one picture cell of 144 in one frame (exclusive 1080, Vulkan; the stray cell of round 15). The desktop's
  mode, its gamma ramp and the sound devices were as before afterwards.
- Brightness Ramp, Auto and Shader on both renderers: 6, 0 and 0 `SetDeviceGammaRamp` calls on both sides, pictures equal. Where the sound traces differ it is the channel number only
  (`sound-trace-diff`: identical calls), and the C++'s own second run differs so too.
- The five options scenarios without a golden run, twice on the C++ and once on the Rust exe: equal, channel numbers aside. They stay out of the golden set (these runs made no globals image).
- Intro and credits with sound, OpenGL and Vulkan: 416 and 4,548 frames, 319 and 3,483 audio blocks, none dropped, on both sides.
- **A fault in our own full-screen code, in the C++ as in the Rust:** with `[Display] Mode=Exclusive` under OpenGL, minimising and restoring the game while a movie plays makes the window flip between
  minimised and restored 1 to 17 times, and in one run of four on each side it stayed minimised. Vulkan did it in none of its two runs, and round 15's block did not show it. The likely cause is
  `modern_window_activate` calling `ShowWindow` from inside the activation message, which sends the next one (**Inferred** from the code). Not fixed yet: round 17.
- 3D sound and EAX, the texture pack, a sound device unplugged during play (as in round 15).

## Round 17, settings and the script editor (2026-12-25)

**Summary:** `Summoner-x64.exe` is now everything a player needs in one file: it has its own settings window, and Volition's script editor as a setting that is safe to save with.
SummonerFix and its settings program stay for the original `Sum.exe`. The plan with its log: `src/rust/notes/round17-plan.md`.

### The owner's decisions (2026-12-25)

- The bug fixes are always on, without switches, and are documented for this version ([list](../rust-game-fixes.md)).
- The settings window is a normal Windows window.
- The editor's data-losing bugs get fixed. (Only in the Rust: the C++ stays the reference.)

### What changed (Observed)

- **Settings window:** `F10` in play or `Summoner-x64.exe -settings`. It writes only what was changed. Against `SummonerFixConfig.exe`, the same clicks write the same file.
- **Script editor:** `[Editor] Enabled` and `Key` in the Rust game, the C++ builds and SummonerFix. In the Rust game a Save copies the old files first, exchanges all files or none, takes packed files out of the
  archives, and can be undone from the settings window ([Script editor](../sum-exe/script-editor.md#the-editor-as-a-setting)).
- **Bugs:** all 14 known bugs of the editor fixed, and three new ones of the original found and fixed (G314 to G316, [bugs](../sum-exe/game-bugs.md)).
- **The editor's keys** no longer reach the game while it is open.
- **Exclusive full screen:** the minimise fault of round 16's desktop block is fixed in the Rust and the C++: 60 of 60 cycles ended right (before: 5 of 9 did not, at a size other than the desktop's).

### Checks (Observed)

- **Replays against the golden traces**, 421 OpenGL scenarios on the build before the last editor fix: 378 equal at once, 43 not. The last fix touched only the keys while the editor is open and the saving of a group whose leader is gone; on the final
  build 160 scenarios ran again: those 43 and every one that saves or presses such a key. There 28 differ, each with the same kind of difference as in round 16. Five others differed once: three (`writer-goals_doors-locked-gate`, `gametarget-lab-interact`, `writer-tour-wolong2`)
  were equal when run alone on the desktop (the last in the second of two runs, the first had one picture cell), `features-options-level` in its first menu frame only (the mouse on a button; equal on the build before), and `writer-shot-jpeg` by its files' numbers, with identical pictures.
- **Vulkan**, 30 scenarios on an earlier build of the day (before the save fixes and the last editor fix): 29 equal, the other is the multiplayer message.
- **The script editor**, 14 scenarios: all differ from golden, as they should. On the build before the key fix 11 played the same frame for frame; the other three differ by the fixed bugs, as written down before the fixes. The saved files differ only by those.
  The new runs are the reference from now on (outside the repository).
- **The no-edit check:** seven levels loaded, saved, loaded and saved again without one changed value; an eighth has 48 floor numbers renumbered, which the loader does not use.
- **Saves:** a town, a dungeon and a late save exchanged with the C++ reference and `Sum.exe`: 33 of 33 loaded and saved, and the Rust and C++ files are byte-identical.
- 324 unit tests; the settings window's 1,132 checks; the byte match (5,618, 0 lost); all C++ builds link with nothing unresolved.

### Not covered (as of this round)

- A real controller (last of all, by the owner's wish).
- A real keyboard in the editor: its keys were sent as window messages. Fights and cutscenes were not played through in levels the editor saved.
- Other graphics cards, two monitors, Windows 10, real monitor scaling of the settings window.
- *(Both fixed later the same day, round 18.)* Two small things found and left: `F1` to `F4` can probably still open a game screen unseen behind the editor, and a new sound navpoint without a sound can take over one of another script's by name (both **Inferred**).

## Round 18, small bugs (2026-12-25)

Four agents in one stage: the world, the fights, the look, and the declarations. Plan: `src/rust/notes/round18-plan.md`; notes `r18-*.md` beside it. All fixes are in the Rust game only, always on ([list](../rust-game-fixes.md)).

- **Fixed, 11 bugs of the original:** G7, G70, G214, K8, K50, K171, K190, K210, K271, K293, K294. Ten were seen before and after in the game, two of them (G7, K8) only with made-up data; K271's fix has never been seen running, because no retail effect has the glow it
  concerns. Also the script editor's two loose ends (F1 to F4, the silent sound point).
- **Not bugs in effect, left:** G240, K251 (no effect found) and G242 (the "fixed" answer is mostly the worse one). `game-bugs.md` is corrected.
- **Declarations:** `tools/extern-check.mjs` compares 14,300 declarations with their functions. 53 were wrong and 2 functions were defined nowhere; none could give a wrong value in the exe (read in the source and the compiler's output). Compiler warnings went from 1,164 to 127.
- **G214 makes one moment of the Phoenix fight slightly harder:** with two members down and the first side blocked, his next attack comes about 2 to 4 s sooner.

**Checks (Observed, 2026-12-25), on the merged game:**
- 421 recorded scenarios on OpenGL: 313 equal, 108 differ, of which 34 also differed in earlier rounds. 30 on Vulkan: 25 equal, 5 differ (the main menu as before).
- The 74 new ones: a trial build without K50, K210 and G214 replayed all of them. 68 were equal to the golden traces again; the other 6 differed only in the two table fields nothing writes (`pf_grid` cells, a door's filler byte). Of the four new Vulkan ones all four were equal
  again. Seven that those fixes do not explain were equal when replayed on the real build; the eighth (`writer-spells-hit04-blind-flece-v2`) depends on when the game is closed after its last command (4 of 4 further replays equal, two on each build).
- Script editor: 14 scenarios against the reference of 2026-12-25, the game's state equal in all. One frame of `editor-actions-1` has another hash of hidden interface state with the same picture: it depends on the memory layout (the build before the round gives the same hash once a
  line of logging is added). **Inferred:** a pointer to a gadget of the window that is just closing.
- Saves: 33 written and read across the Rust, the C++ and the original exe; the Rust and C++ files are byte-identical.
- 328 unit tests; `check.mjs --no-sweep` 0 errors. No C++ changed, so the sweep was not run.

## Round 19, settings in the game and battles (2026-12-25)

Five agents in two stages. Plan: `src/rust/notes/round19-plan.md`; notes `r19-settings.md`, `r19-battle.md`, `r19-live.md`, `r19-pages.md`, `r19-skirmish.md`, `r19-setup.md` beside it.

- **All settings are pages in the game** (`F10`, `F2`, Options), from one table (`settings/table.rs`). Window mode and size, view, render scale, sharpness, VSync and the frame cap change while the game runs; a display change goes back after 15 s unless it is confirmed.
  The original Options screen stays behind `[Debug] OldOptions=1`, the Windows window behind `-settings`.
- **Battles against the computer** (`skirmish/`) in the place of Multiplayer: up to 40 fighters a side with the game's own AI, a setup screen, six ready-made battles, own battles as text files. No experience, no loot, no saving.
- **Friendly fire** as a setting for the story too: `[Game] FriendlyFire=Original|Off|On` ([what each does](../rust-game-fixes.md#a-choice-friendly-fire)).
- **Fixed on the way:** a windowed game stood still after `F10` or `Alt` alone; two reads through NULL in the game's own code (an enemy caster with more than ten foes, an archer whose target is gone). A story game loaded after a battle plays as one loaded from the menu.
- **Why weapon fights were slow in the first battles:** the game loads weapon models only with a level, so archers placed later had no bow and never shot. The battle mode loads them now.
- **Balance (Observed, eight fast runs each with two test players):** won 8, 7, 7, 7, 5 and 4 of 8; most runs last one and a half to four minutes, two battles stay under two minutes in the median. At 1920x1080 on OpenGL the median is 120 fps (the cap), the lowest reading 83.
- **Not tested:** a person playing, a real mouse and keyboard, sound by ear, exclusive full screen with the pages, several monitors, boss fights with friendly fire on.
- **Checks (Observed, 2026-12-26):** 421 scenarios on OpenGL and 30 on Vulkan against the golden traces: 104 and 6 differ (round 18: 108 and 5). The new ones were played again: three equal in every replay, the others a known stray picture cell, a full save folder, or the same with round 18's exe.
  The editor's 14 scenarios give the golden state traces and files (the run's own log aside). Saves go both ways between the Rust game, the C++ build and the original. 380 crate tests pass.

## Round 20, comfort and modding (2026-12-26)

Five agents, each in its own part; the lead merged and checked. Plan: `src/rust/notes/round20-plan.md`; notes `r20-saves.md`, `r20-items.md`, `r20-mods.md`, `r20-savecore.md`, `r20-saveedit.md`, `r20-editor.md` beside it.

- **On from the start, each with a switch** ([list](../rust-game-fixes.md#new-since-round-20-on-from-the-start-with-a-switch)): three quicksaves in turn, the comparison in an item's window, and a key that shows the names of loot nearby.
- **Safer saves, always on:** every save is written beside the old one and exchanged only when it is complete; a cut-off save is not listed; a save that fails says so and leaves the old one.
- **Off until turned on:** [mods](../mods.md) (folders, never a changed game file), the [save editor in the Load screen](../save-editor.md#in-the-64-bit-game), and in the
  [script editor](../sum-exe/script-editor.md#in-the-64-bit-game) undo and redo, a list of levels and saving into a mod.
- **Found on the way:** four faults of the original in saved games (G317 to G320), faults of the C save editor ([Save editor](../save-editor.md)), and three of the original's script editor, read in the C++ and not run in `Sum.exe`, so not in the bug list
  (`r20-editor.md`).

**Checks (Observed, 2026-12-26), on the finished exe with the new features switched off** (the script editor's strip was left on):
- 421 scenarios on OpenGL and 30 on Vulkan against the golden traces: 102 and 6 differ (round 19: 104 and 6). New against round 19: a stray picture cell (one on each renderer), the editor's new strip (`keys-editor-console`; equal with `Extras=0`), and one run that left its course.
- **Runs that leave their course:** a few of the 421 do so in every full run since round 18, not the same ones, and are equal when played again. The host trace shows why in most: the game window was activated two frames before, while a key was held. A property of the
  test computer, not of the game. `writer-3d-slew-walls` did it once without that sign and was equal in four replays (cause **Unknown**). `features-autosave-levels` changes from run to run at frame 421, in rounds 18 and 19 too.
- Script editor: 14 scenarios, the same game state, and all 58 tables and copies it wrote are the same bytes; the pictures differ by the strip.
- Saves: 33 written and read across the Rust, the C++ and the original exe; the Rust and C++ files are byte-identical.
- 457 crate tests; `check.mjs --no-sweep` 0 errors. No C++ changed, so the sweep was not run.
- **Not tested:** a person playing, a full disk or a power cut while saving, languages other than English, a party of five in the save editor, the save editor and the script editor's new parts on Vulkan, a cutscene script saved into a mod.

## Round 21, graphics and text (2026-12-29)

Six agents, each in its own part; the lead merged and checked. Plan: `src/rust/notes/round21-plan.md`; notes `r21-filter.md`, `r21-interface.md`, `r21-text.md`, `r21-light.md`, `r21-shadows.md`, `r21-summon-crash.md` beside it.

- **New settings** (all on the original look at first; since 2026-12-30 the owner has `AnisotropicFilter=16` and `Shadows=Real` on by default) ([list](../rust-game-fixes.md#new-in-round-21-graphics-and-text)): sharper floors and walls in the distance, larger interface, larger text; with Vulkan also light per pixel, shadows of the characters' own shape and
  soft shading in corners ([how](vulkan-renderer.md#round-21-light-and-shadows-in-the-rust-game-2026-12-29)).
- **Always on, two fixes:** the names on the world map stand at their towns on wide screens, and no thin lines stand beside letters where the window stretches the interface ([fixes](../rust-game-fixes.md)).
- **Test tool:** the agent's `summon` command refuses during a cutscene. There it overwrote the cutscene's animations and crashed the game, in the C++ builds too; no way for a player to do it was found.

**Checks (Observed, 2026-12-29), with the new features off:**
- On the build before soft shading and the letters' fix: 421 scenarios on OpenGL and 30 on Vulkan against the golden traces: 115 and 6 differ (round 20: 102 and 6). New: 15 runs in which a button of the main menu was lit before the level was loaded (**Inferred:** the mouse pointer lay on it),
  none of them so in the replay; four runs that left their course (three equal when played again; `input_os-sysinfo` in the ninth try and 8 of 8 after, it did the same in round 20); two single marks, equal in the replay. The other differences are those of round 20.
- On the build with soft shading: 58 OpenGL scenarios and 30 on Vulkan; one more run left its course (`writer-3d-slew-walls`, known for it).
- On the finished build: the same 88. Every picture and drawing trace differs by the letters, as meant; state, sound and tables do not, but for the two Vulkan scenarios that differed before.
- Script editor: 14 scenarios, the same game state. Saves: 33 written and read across the Rust, the C++ and the original exe, as in round 20. 500 crate tests; `check.mjs --no-sweep` 0 errors. No C++ changed, so the sweep was not run.
- With the features on: the game computes the same, and Vulkan's validation layer stays silent.

**Cost (Observed):** milliseconds per frame at 2560x1440 on an Intel Arc 140V, nothing else running, medians of 3 runs (`tools/frame-time.mjs`).

| Setting, scene | Off | On |
|---|---|---|
| `AnisotropicFilter=16`, Liangshan, OpenGL | 1.00 | 1.10 |
| the same, Vulkan | 0.84 | 0.83 (not measurable) |
| `PixelLight`, seven walls of fire in the palace | 0.93 | 1.25 |
| `Shadows=Real`, palace | 0.69 | 1.35 |
| the same with `Antialiasing=4` | 1.48 | 3.24 |
| `AmbientShade`, palace | 0.70 | 1.45 |
| the same with `Antialiasing=4` | 1.55 | 3.14 |
| `InterfaceScale=133` (both renderers), `TextSize=150` | | not measurable |
| filter, light, shadows and shading together, palace, `Antialiasing=4` | 1.54 | 4.52 |

**Not tested:** other graphics chips, exclusive full screen, a real 21:9 or 4K monitor, a real mouse, the texture pack's letters with larger text.

## Round 23, the encyclopedia (2026-12-31)

The owner's idea: a guide in the game that fills with what the party hears and does, with hints for quests. Three agents built, the lead joined and checked. Plan: `src/rust/notes/round23-plan.md`; notes `r23-record.md`, `r23-guide.md`, `r23-page.md` beside it. What it does: [the settings](../rust-game-fixes.md#new-in-round-23-the-encyclopedia).

- **Record** (`encyclopedia/record*.rs`, `tables.rs`): a spoken topic sets topic bit 0, which the original stores but never uses; a quest that leaves the journal sets quest bit 100 + n ([Save files](../sum-exe/savegame.md)). The conversation tables are read from the player's files when the book opens.
- **Guide** (`guide.rs`, `subjects.rs`, `hints.rs`): turns that into entries, links and hints. No text of the game is in the source.
- **Page** (`page.rs`, `draw.rs`): the screen, its search, and the button on the journal.

**What the lead's check changed (Observed):** the first hints followed the journal's stage. Read over the 44 saves of `testsaves/playthrough/`, many were out of date: the journal stops at the first stage whose flag is missing, so a skipped talk freezes it, in the original too. The hints now go by the last sign that is met; read again, each fits its save.
Quest names were cut until three looked alike; they are whole now. Enter did nothing after going into the text with the arrow key, because no link was selected; it is now.

**Checks (Observed, 2026-12-31), all with the encyclopedia off (it was off by default then; on since 2027-01-01, the owner's choice), against the recorded reference of 2026-12-30:**

- **421 scenarios on OpenGL:** 363 without a mark. Of the 58 marked, 56 are of the kinds known from earlier rounds: door and path-grid bytes in the table image, single picture cells, the raw mouse position, Vulkan addresses, the frame at which `items-popup` stops,
  and screenshots with the same bytes under another number. The other two, `writer-fxs-snow-luminar` (the game's state differs from frame 2180) and `writer-records-loot-weapons` (95 picture cells of one frame), did not repeat: three replays each were equal to the reference but for the raw mouse position. Why they differed once is **Unknown**.
- **30 scenarios on Vulkan:** the game plays the same in all; the variables that differ are Vulkan's functions, handles and statistics, call counters, the install path and compiler tables. 0 validation errors, 0 warnings.
- **14 recordings of the script editor:** 13 equal; `editor-door-3` differed once and was equal in three replays.
- **The build:** those runs used the build before the last correction (Enter in the text). On the final one 18 varied scenarios (menus, saves, conversation, fights, journal) equal the reference, and 629 unit tests pass.
- **With the encyclopedia on:** 66 test saves opened, 1,353 links lead to the right entry, the page opens in 3 to 25 ms. A save written with it loads in the original `Sum.exe`, which keeps its bits (the record agent's build, before the join).

**Not tested:** the side quests' hints were checked against the code and tables, not played; German and French; a controller. Once the page did not open in a save loaded straight after another save's cutscene (*Inferred:* the cutscene's input lock outlives the load).

## Round 22, switches, comfort and picture (2026-12-30)

The owner asked for new ideas and for a switch for every one of them. Eight agents built, one audited the documentation; the lead merged and checked. Plan: `src/rust/notes/round22-plan.md`; notes `r22-*.md` beside it. Every new setting was off by default while the checks below ran; on 2026-12-31 the owner chose `Mipmaps`, `ContinueButton` and `MapNotes` to be on, the others stay off.

- **Switches that act at once:** `PixelLight`, `Shadows`, `AmbientShade` and (Vulkan) `AnisotropicFilter` no longer need a restart. A row "Graphics style" sets all six picture settings together, and `CompareKey` shows the original look while it is held.
- **Picture:** `Glow` around fire, spells and lamps; `Mipmaps` for distant patterns; two weaknesses of round 21 repaired, the edge on blades and the dimmed plants ([how](vulkan-renderer.md#round-22-glow-smaller-copies-and-switches-that-act-at-once-2026-12-30)).
- **Comfort:** `ContinueButton`, `HistoryKey`, `HealthBars`, `EnemyInfo`, `MapNotes`, `PhotoKey` ([what each does](../rust-game-fixes.md#new-in-round-22-switches-comfort-and-picture)).
- **Other computers:** `-report`, `-speedtest`, `GraphicsCard`, the request for the strong chip, and a window that names missing or cut game files ([Reproduce and play](../quickstart.md#moving-it-to-another-computer)).
- **Found in the original:** it has notes on the map that it never explains ([Interface](../sum-exe/interface.md#health-bars-and-notes-on-the-map)).

**Checks (Observed, 2026-12-30), all parts in one exe:**
- 570 crate tests; `check.mjs --no-sweep` 0 errors. No C++ changed, so the sweep was not run.
- **A new reference.** Since the letters' fix of round 21 every picture trace with text differs from the C++ reference and could hide a new fault. So each scenario was played on the exe of round 21 and on this one, one after the other, everything on the original value:
  - *OpenGL, 421 scenarios:* 365 equal at once, 56 marked. Most marks are the known harmless kinds: never-written bytes in the table image (`pf_grid`, `doors`), the real mouse's place, one single picture cell. In nine the game state itself differed, from the camera's angle on.
    Played three times more on both exes, the six new runs of each of the nine were equal to one another: one of the two first runs had gone astray (five times the old exe's, four times the new one's), in the cases read each time while a held key was turning the camera. That the hold ended some frames later on the busy computer is **Inferred**.
    `items-popup` stops at another frame each time, as before; every whole frame that two runs share is equal. `phoenix-dive` reads its files in one of two orders on both exes.
  - *Vulkan, 30 scenarios:* 0 validation messages; nothing differs but addresses, clocks and window handles, and once one picture, equal in six replays.
  - *Script editor, 14 scenarios:* all equal, and so are the files it wrote.
  - *Saves:* three saves through this exe, the C++ build and `Sum.exe` in every direction: all load.
  - The runs of round 21's exe are kept as the new reference `golden-2026-12-30` ([tools](../tools.md#round-15-step-0-the-golden-traces-golden-added-2026-12-23)); seven of them were replaced by a replay, because the first run was the odd one.
- The parts together: six picture settings switched on and off while playing, in both renderers, in one step, one by one (about 60 changes a run) and by the compare key, with a changed window and refused changes between: state traces equal, 0 validation messages. Against runs started with the same settings
  the pictures are equal but for three harmless leftovers: shadows switched on (5 pixels by 1 of 255), filter and small copies switched off together under OpenGL (97 pixels by at most 3, cause **Unknown**), the control bar's sundial after many changes (at most 17 of 255, not to be seen).
- The photo mode with every picture setting on: 660 pictures and the state trace as without the visit, in both renderers.
- **The new defaults (Observed, 2026-12-31, OpenGL):** 570 tests; three scenarios (main menu, area map, Load screen) with nothing set give the interface states of the reference, only the drawing differs; "Continue", the names on the map and the smaller copies are there.

**Cost** (Observed 2026-12-30, Intel Arc 140V, 2560x1440 borderless, `tools/frame-time.mjs`, three runs each way, nothing else running; Vulkan with `Antialiasing=4`, OpenGL without; each alone, the other picture settings on the original):

| Setting, scene | off, ms a frame | on |
|---|---|---|
| `Glow`, seven walls of fire in the palace, Vulkan | 2.07 | 3.26 |
| the same, the quiet palace | 1.99 | 3.05 |
| `PixelLight`, the walls of fire, Vulkan | 2.19 | 3.20 |
| `AmbientShade`, palace, Vulkan | 2.03 | 3.92 |
| `Mipmaps`, palace, both renderers | | not measurable |
| `HealthBars=All` (both renderers), `EnemyInfo` (OpenGL), the Undead Rider | | not measurable |
| `MapNotes`, palace, OpenGL, the map closed | | not measurable |
| all six picture settings together, palace, Vulkan | 1.99 | 6.64 (about 150 frames a second) |
| the same under OpenGL, where only the filter and the small copies act | 1.05 | 1.16 (within the spread) |

**Not tested:** a real mouse in the photo mode, NVIDIA and AMD, a computer with two graphics chips, Windows 10, exclusive full screen, a real 21:9 or 4K monitor.
