# Notes of the 64-bit game in Rust

*(Until 2026-12-30 this page was titled "Notes of the parallel Rust round 1" and had no index of rounds 12 to 22.)* Results per round: `docs/future/rust-port.md`. What comes next: `rounds-19-on.md`; ideas: `ideas-2026-12-25.md`, `ideas-2026-12-30.md`.

| Round | Date | What | Plan | Notes |
|---|---|---|---|---|
| 1 to 11 | 2026-12-13 to 19 | the game's and engine's units | `round3-plan.md` to `round11-plan.md` | tables below |
| 12 | 2026-12-20/21 | allocators, file objects, tables, path graph, object lives, main loop, console and saves | `round12-plan.md` | `allocators`, `file_objects`, `tables_game`, `tables_levels`, `path_assets`, `object_life`, `main_loop`, `console_saves`, `devices`, `editor-trial` |
| 13 | 2026-12-21/22 | script editor, list box, the game's data, start-up | `round13-plan.md` | `editor_files`, `editor_windows`, `editor_world`, `listbox`, `data-move`, `data-hand-*`, `startup`, `round13-*` |
| 14 | 2026-12-22/23 | the layer around Windows, sound, movies, both renderers | `round14-plan.md` | `host-census-r14`, `host-crates`, `host-cnames`, `display_host`, `keys_host`, `ds_host`, `gl_host`, `movies_host`, `vk_host`, `vk_host_vk_b`, `features_host`, `jpeg`, `traces_a`, `traces_b` |
| 15 | 2026-12-23/24 | the first exe without C++; the movie decoder | `round15-plan.md` | `round15-*`, `bink_decoder`, `mp_shared`, `harness_r15`, `objects_r15`, `render_r15` |
| 16 | 2026-12-24 | the switch: cargo alone builds the game | `round16-plan.md` | in the plan |
| 17 | 2026-12-25 | settings window, script editor for players | `round17-plan.md` | `r17-setwin`, `r17-edsave`, `r17-edbug1`, `r17-edbug2` |
| 18 | 2026-12-25 | small bugs | `round18-plan.md` | `r18-fights`, `r18-look`, `r18-world`, `r18-sigs` |
| 19 | 2026-12-25/26 | settings in the game, battles, friendly fire | `round19-plan.md` | `r19-settings`, `r19-pages`, `r19-live`, `r19-battle`, `r19-skirmish`, `r19-setup` |
| 20 | 2026-12-26 | quicksaves, item comparison, loot key, mods, save editor, the editor's undo | `round20-plan.md` | `r20-saves`, `r20-items`, `r20-mods`, `r20-savecore`, `r20-saveedit`, `r20-editor` |
| 21 | 2026-12-29 | graphics and text | `round21-plan.md` | `r21-filter`, `r21-interface`, `r21-text`, `r21-light`, `r21-shadows`, `r21-summon-crash` |
| 22 | 2026-12-30 | switches, comfort, picture | `round22-plan.md` | `r22-*` |
| 23 | 2026-12-31 | the encyclopedia (running) | `round23-plan.md` | `r23-*` |

# The parallel port, from round 1 (2026-12-13)

**Since 2026-12-24 (round 16) the Rust is the 64-bit game and no longer runs beside the C++.** These notes are kept as the record of the port: what they say about glue, check mode,
`--rust`, `--retire`, difftests and fault keys describes the state at the tag `rust-beside-cpp-2026-12-24`. How to build and test today: `AGENTS.md`; the removed tools: `docs/future/rust-port-tools.md`.

One file per module (`<module>.md`), written by the module's agent: the pre-port check (docs/future/rust-port.md,
"Before porting a module"), the function ledger, the check results, the times. The lead folds them into
docs/future/rust-port.md after the merge.

## Baseline (from the first two modules, 2026-12-12, one agent at a time)

- Agent speed: about 1,000 lines of C++ code per agent-hour (686 in about 40 minutes, 1,030 in about 55).
- Lead's game runs: about 2 hours per module (walk, door test, two 48-level soaks). Corrected 2026-12-13: that was the
  pilot's day with tool debugging; the second module's runs took about 40 minutes (each 48-level soak 14 minutes).
- A full x64 build alone: about 1 min 40 s.

## Round 1

| Module | Unit | Code lines | unsure / likely / functions |
|---|---|---|---|
| combat | game/combat.cpp | 1,989 | 0 / 7 / 69 |
| ghost_rider | game/unnamed_ghost_rider_0x4b9e70.cpp | 979 | 0 / 3 / 49 |
| camera | game/unnamed_camera_0x4778b0.cpp | 824 | 2 / 0 / 55 |
| matrix | vsdk/matrix.cpp | 616 | 1 / 1 / 53 |
| khosani_lab | game/level_script_khosani_lab.cpp | 1,017 | 0 / 2 / 48 |

Code lines: non-blank lines that are not a `//` comment.

## For the next round (lead, 2026-12-13)

- Three agents' worktrees started at d100044, before the slot commit 59c5d37; they fast-forwarded on their own. Push
  the prep commit first, or keep a fast-forward step in the brief.
- Rust statics that C++ reads as arrays must be `#[repr(C, align(16))]`: every module's counters crashed or would have
  crashed the merged build.
- One device for C++ member functions, and a shared accessor for the CRT rand state, would save each agent inventing
  its own.

## Coverage (2026-12-13, after the round)

`coverage.md`: every ported function of the five modules by class (ran in Rust in a repeatable scenario with an
identical trace; covered by a difftest whose per-function mutant was caught; unverified), with the evidence.

## Shared helpers (2026-12-13; for the next round)

Since 2026-12-13 a module's glue needs no device of its own: use these. Details, the survey of round 1 and what moved:
[helpers.md](helpers.md). Read `src/decomp/include/engine/rust/rust_glue.h` (C++) and
`src/rust/pathfinding/src/glue.rs` (Rust) once; both are short and commented.

**Rust side** (`src/rust/pathfinding/src/<module>.rs`):
- Counters: `rs_counters!(rs_<module>_counters, <Module>Counters, C_COUNT);` (an `unsafe fn count(i)`; write
  `rs_counters!(safe ...)` for a safe one). It is 16-byte aligned, as the C++'s `movdqa` needs; never hand-write the
  static. Slots after the functions may count events.
- Rounding: `use crate::glue::{cvtt, floor_i32, ceil_i32, sqrt_f64, fabsf};` (x86 truncation with `i32::MIN` for out
  of range and NaN, floor / ceil to int, SSE2 sqrtsd, fabsf). Keep your own `fn w(x: f32) -> f64` (and a `Wide` type
  if your negative control switches it to f32).
- A module compiled alone by a difftest (a crate root of its own, like `khosani_lab/difftest_root.rs`) must include
  `glue.rs` first: `#[macro_use] #[path = "../glue.rs"] pub mod glue;`.

**C++ side** (`src/decomp/modern/rust_<module>.cpp`): include `engine/rust/rust_glue.h` after the game headers.
- `RG_COUNTERS(F_COUNT); RG_MODULE(M, "<module>", F_COUNT, fn_names, rs_<module>_counters, fn_checked);`
  (`fn_checked`: 1 = compared, 0 = trace-only; NULL if all are compared).
- The report: an `rg_report_fmt` (use `{ 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL,
  false }` for a new module: six functions per line, `(c)/(t)` tags, trace-only functions left out of the check
  build's Rust NOT CALLED line) and `rg_report` from the frame hook, timed by `rg_tick` (1 = first frame: log the
  banner; 2 = every 5 s). The lines are `rust <module>: ...`, with `NOT CALLED` and `differs` as the lead's tools
  expect.
- One comparison (Rust first): `RG_NESTED(&M, F, cpp_body(...))` (the depth guard), then `rg_begin`, the snapshot
  (`rg_snap_clear`, `rg_snap_add` / `RG_SNAP_VAR` for every byte the function can write, `rg_snap_rand` when it draws
  random numbers), `rg_snap_save`, the Rust, `rg_snap_mid` (count the C++ call), the C++, `rg_ck_i` / `rg_ck_f` /
  `rg_ck_p` on the results, `rg_snap_compare`, and `if (rg_end(&c)) rg_log_diff(&c, "compared calls):%s", c.why);`.
  A trace-only function: `RG_TRACE_ONLY(&M, F, cpp_body(...));`. C++ first (when the C++ side must touch the real
  world first, as khosani_lab's spline pool): the same calls with the sides swapped and `rg_snap_compare(..., false)`.
- Make a function compared only if the snapshot covers everything it writes, through every callee (read them); the
  rand state counts (`rg_snap_rand`: the 64-bit build's `repro_rand_get` / `repro_rand_set`, modern/repro_rand.h).
  If a callee writes something you cannot list (a pool, a sound, a spawn), leave it trace-only and say why.
- A difftest that links your glue and uses the rand accessor but not repro.cpp: `#define REPRO_RAND_STANDIN` and
  `#include "modern/repro_rand.h"` in one of its files.

**C++ member functions** (the window device): the unit's definitions of the ported members become members of a class
derived from the public one with no data of its own, so the public header is not touched. In the module header:
`struct ai_state_xx_cpp : ai_state { int cpp_foo(); };`. In the unit, around each ported member:
`#ifdef RUST_XX` / `#define foo cpp_foo` / `#define ai_state ai_state_xx_cpp` / `#endif`, the unchanged definition,
then `#undef`s (put the `#ifdef` above the `// 0xADDR` comment line, or the sweep loses the function). The glue calls
the reference as `RG_CPP_REF(ai_state_xx_cpp, this)->cpp_foo()`. Free functions: only `#define foo cpp_foo`.

**Minimal example** (one free function `int xx_pick(Character *c)` that writes `xx_state` and draws `frand()`):

```cpp
// modern/rust_xx.cpp
#ifdef RUST_XX
#include "engine/rust/xx_rust.h"          // cpp_xx_pick, rs_xx_pick, rs_xx_counters, RS_XX_COUNT
#include "engine/rust/rust_glue.h"
static const char *const fn_names[RS_XX_COUNT] = { "xx_pick" };
static const unsigned char fn_checked[RS_XX_COUNT] = { 1 };
RG_COUNTERS(RS_XX_COUNT);
RG_MODULE(M, "xx", RS_XX_COUNT, fn_names, rs_xx_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_XX_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_xx_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) exp_log("rust xx: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2) rg_report(&M, &fmt, check, "5 s", NULL);
}
#ifndef RUST_XX_CHECK
int xx_pick(Character *c) { return rs_xx_pick(c); }
#else
static rg_snapshot snap;
int xx_pick(Character *c)
{
    RG_NESTED(&M, 0, cpp_xx_pick(c));
    rg_check k;
    rg_begin(&k, &M, 0);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, xx_state);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    int r = rs_xx_pick(c);
    rg_snap_mid(&snap);
    M.cpp[0]++;
    int v = cpp_xx_pick(c);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
#endif
#endif
```

```rust
// src/rust/pathfinding/src/xx.rs
use crate::glue::cvtt;
pub const C_PICK: usize = 0;
pub const C_COUNT: usize = 1;
rs_counters!(rs_xx_counters, XxCounters, C_COUNT);
extern "C" { static mut xx_state: i32; fn rs_cb_xx_frand() -> f32; }
#[no_mangle]
pub unsafe extern "C" fn rs_xx_pick(_c: *mut u8) -> i32 {
    count(C_PICK);
    xx_state = cvtt(rs_cb_xx_frand() as f64 * 10.0);
    xx_state
}
```

## Round 2 (2026-12-13, night)

Slots created by the lead in the prep commit (link-build `RUST_MODULES`, `experimental.h`, `exp_hooks.cpp`, `lib.rs`,
empty `modern/rust_<m>.cpp` and `src/rust/pathfinding/src/<m>.rs`). Rules new in this round (advisor, 2026-12-13):
the shared helpers above; scenario reach measured on the C++ build before porting (`reach.md`, written by the game
agent); every ported function ends in class (a), (b) or (c) of `coverage.md`; step 4 of the pre-port check done or
struck in the module's notes with the reason; each agent works in its own scratch subfolder.

| Module | Unit | Code lines | unsure / likely | Note |
|---|---|---|---|---|
| localize | vsdk/unnamed_localize_0x503f60.cpp | 535 | 1 / 1 | **Rust owns the data**: pools, tables and buffers are Rust statics; no C++ definition in the `--rust` exe |
| party_inventory | game/unnamed_party_inventory_0x46b460.cpp | 623 | 1 / 0 | |
| ai_think | game/unnamed_ai_think_0x4b5140.cpp | 959 | 4 / 4 | |
| gametarget | game/gametarget.cpp | 976 | 3 / 3 | |
| phoenix | game/unnamed_phoenix_0x497ac0.cpp | 1,024 | 2 / 4 | |

Round 2 results (lead, 2026-12-13, 23:58): all five merged and verified; `reach.md` (the game agent's source-coverage
reach of the five units, measured on the C++ build); results and the speed in docs/future/rust-port.md, "Parallel
round 2". For the next round: the game agent's extra scenarios and dual calls held the game for 26 minutes after the
porters were done; give the lead the game as soon as the reach table exists, and keep later game jobs short.

## Round 3 (2026-12-14)

Plan: `round3-plan.md` (15 agents at the owner's request; the owner's decisions of 2026-12-14 at its top). Slots in
the prep commit c1d8f89 (pushed before launch). New in this round: a build lock (at most two link builds or sweeps at
a time across all agents, `scratchpad\round3\buildlock.mjs`, not committed), the reach of every candidate unit
measured by the lead before launch (`reach.md` of round 3, in the scratch folder), a game agent and a scenario writer
alongside the porters, and three modules where Rust owns data that other C++ writes.

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| ai | game/ai.cpp | 80 | C++ fix D27201 (64-bit only) |
| ai_combat | game/unnamed_ai_combat_0x4bce60.cpp | 28 | exports renamed `rs_ac_*` (clash with round 1's combat) |
| ai_move | game/unnamed_ai_move_0x4b1410.cpp | 17 | C++ fixes D27202 (also changes the 64-bit build) and D27203 (VC6) |
| boss_ai | game/boss_ai.cpp | 57 | |
| serpent | game/unnamed_serpent_0x495290.cpp | 45 | its scenario is `serpent-porter-console.txt` (name taken) |
| tiger | game/unnamed_tiger_0x499e50.cpp | 50 | |
| small_bosses | Giant Salamanka, Murod, Murod Oni | 51 | |
| player | game/player.cpp | 23 | |
| items | game/items.cpp | 29 | |
| vecquat | vsdk vector and quaternion | 81 | check mode samples (first 2,000 calls, then 1 in 64) |
| character_instance | vsdk/character_instance.cpp | 49 | under the define both sides use the identity for a never-written quaternion |
| objects | game/objects.cpp | 27 | **Rust owns** the object slots and the item-object pool |
| ai_groups | game/unnamed_ai_groups_0x492b00.cpp | 18 | **Rust owns** `ai_groups` (also written by level_scripts.cpp) |
| characters | living_entity_pool of game/living_entity.cpp | 1 (+3 helpers) | **Rust owns** the character pool; the C++ constructs, writes and destroys the records in it |

Results and the speed: docs/future/rust-port.md, "Parallel round 3"; coverage: `coverage.md`, "Round 3".

For the next round (lead, 2026-12-14):
- The build lock was the main wait: agents queued 20 to 70 minutes for a slot. It picks waiters at random and polls
  every 15 s. A queue in arrival order, and more slots in the porting phase (the machine was not saturated by two
  builds), would help. It runs commands through cmd.exe, so a `|` in an argument is taken as a pipe.
- Prefix every module's exported Rust names with the module (ai_combat clashed with round 1's combat).
- Two porter-written scenarios crashed every build: give porters' scenarios to the game agent to run before the
  merge, as the scenario writer's were.
- A module that changes C++ behaviour under its own define (ai_combat, character_instance) makes its `--rust` C++
  differ from plain; say so at launch, so a trace difference is looked for there first.

## Round 4 (2026-12-15)

Plan: `round4-plan.md` (written with the advisor on 2026-12-15; step 0 before launch). Slots in the prep commit
f1be97c. New in this round: a FIFO lock with four build slots and one game slot (`scratchpad\round4\lock.mjs`, not
committed), step 0 before launch (the trace investigator, the decisions agent, the reach survey of 13 units), and every
porter's scenario run by the game agent before the merge. Twelve agents: ten porters, the game agent, the scenario
writer.

| Module | Unit(s) | Functions ported | Compared / trace-only | Notes |
|---|---|---|---|---|
| avoidance | game/unnamed_avoidance_0x4a6710.cpp | 67 | 57 / 10 | |
| goals_doors | game/unnamed_goals_doors_0x475180.cpp | 65 | 47 / 18 | found the agent `out()` overflow |
| spells | game/spells.cpp | 36 of 43 | 20 / 16 | C++ fixes D27207 (VC6), D27208-D27212 (64-bit only) |
| gameplay | game/gameplay.cpp, game/unnamed_experience_0x489930.cpp | 42 of 47 | 6 / 36 | |
| pyrul_machival | Pyrul, Machival | 52 | 28 / 24 | the porter stopped before its last two checks; the lead ran them |
| late_bosses | Evil Urath, Luminar, Titus | 72 | 29 / 43 | C++ fix D27206 (64-bit only) |
| tentacle | the Tentacle Beast | 24 (+27 grab helpers) | 7 / 17 | |
| evil_joseph | Evil Joseph, the cutscene camera | 26 | 18 / 8 | |
| skeleton | vsdk/skeleton.cpp, vsdk/character.cpp | 48 of 62 | 28 / 20 | under the define both sides settle four uninitialised reads |
| cutscene | game/unnamed_cutscene_0x434900.cpp | 19 | 3 / 16 | |

Results and the speed: docs/future/rust-port.md, "Parallel round 4"; coverage: `coverage.md`, "Round 4".

## Round 5 (2026-12-15)

Plan: `round5-plan.md`; prep commit 3dfb832 (ten slots and the `windows-sys` dependency). This is the first round of the
full rewrite ([The full Rust port](../../../docs/future/rust-full-port.md#revised-plan-2026-12-15)). It had 14 agents
(eight porters, four pilots, the game agent, the scenario writer) and a fifteenth for the dual calls. Round 4's lock
was used, and a 30-minute watchdog checked every agent's folder.

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| characterinfo | game/characterinfo.cpp and its table code | 65 of 70 | Rust owns the mutable records (about 640 KB) |
| visibility_states | pathfinding visibility, the boot, title and load-game states | 25 | D27213-D27215 (64-bit, only with precalc_vis_method) |
| conversation | conversation.cpp, conversationctl.cpp | 51 | D27216-D27219 (64-bit; change plain); under the define the C++ reads the unwritten `side.y` as 0.0 |
| fx | the game's effects | 54 | D27220-D27227 (64-bit; change plain) |
| effect_mem | vsdk/geom/effect_mem.cpp | 37 | proposed D27230 (vfx.h, 64-bit) |
| vfx | vfx, emitter and mesh units | 45 of 48 | D27229: a decompilation error in every build |
| parse_strings | the parser, String, plainstring | 103 | D27231-D27232 (64-bit; ParseFloat changes plain) |
| ca_mesh | the character mesh renderer | 12 | D27228 (64-bit), also applied to modern/vk_scene_mesh.cpp |
| mainmenu (pilot) | the main menu screen | 15 | new `ScreenTrace` / `ScreenTraceDraws` keys, tools/screen-trace-diff.mjs |
| registry (pilot) | modern/registry.cpp | 17 | the first host unit and the first crate dependency (`windows-sys`) |

The other two pilots added no module:
- **Script state in the trace** (`scripts-check.md`).
- **The inversion spike**, a cargo-built exe. Its branch `worktree-agent-a5fc515b51d9ebecb` is not merged.

Results, the dual calls and the speed: docs/future/rust-port.md, "Parallel round 5". Coverage: `coverage.md`,
"Round 5".

## Round 6 (2026-12-16)

Plan: `round6-plan.md`; prep commit e26a2fb (nine slots). Launched 06:44 with 15 agents: seven level-script porters,
the harness, one interface porter, three new checks, the retirement pilot, the game agent and the scenario writer.
Round 4's lock, now with two game slots, each with its own test folder (`[Debug] MultiInstance=1`).

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| ls_core | level_scripts.cpp | 113 of 124 | two new settle sites: the door commands' `lobj *`, `write_party_state`'s summon name (up to 31 bytes of every save were stack garbage) |
| ls_common | level_scripts_common.cpp, script_internal.cpp | 103 | D27233 (64-bit, `script_build_avoid_spline` rounding; first numbered D27661); two new settle sites |
| ls_lenele | the Masad and Lenele level files | 72 | |
| ls_world | the world map and random levels | 51 | open: `vector.h` navpoint distance rounding (64-bit against x87) |
| ls_iona | the Iona and Ikaemosu level files | 67 | |
| ls_wolong | the Wolong and Liangshan level files | 63 | trap: LLVM folds a `len_sq` float rounding into a constant (ls_wolong.md, "Traps found") |
| ls_temples | the temples, palace, sewers, catacombs and the rest | 43 | |
| harness | modern/agent.cpp, modern/repro.cpp | both units | `[Debug] RustHarness`; C++ fix 851ee0c (`npckill`/`npchp` read a freed name) |
| ui_screens | the play menu and help screens | 28 | screen trace format 2 (`ScreenTraceDrawsSkip`) |

The other pilots added no module:
- **save_check** (`save_check.md`): `[Debug] FileTrace`, every save and table byte; `tools/file-trace-diff.mjs`.
- **gr_hash** (`gr_hash.md`): `[Debug] GrTrace`, a per-frame hash of the back-end calls; OpenGL equals Vulkan.
- **sound_log** (`sound_log.md`): `[Debug] SoundTrace`; one more settle site (`play_footstep`'s pitch).
- **retire** (`retire.md`): `link-build --retire khosani_lab`, the first module whose C++ leaves the Rust exe.

The game agent's reach survey is `reach-r6.md` (with `reach-r6-game.md`; committed after the round, `reach.md` is round 2's); the writer's targets are `round6-writer-targets.md`. Results:
docs/future/rust-port.md, "Parallel round 6". Coverage: `coverage.md`, "Round 6".

## Round 7 (2026-12-16)

Plan and results: `round7-plan.md`; prep commit 20682d9 (eight slots). Launched 19:44 with 12 agents: eight porters,
the retirement lane, the game agent, the scenario writer (`round7-writer-targets.md`) and the dual-call agent. The
spike (`spike.md`) was rebased and merged by the lead.

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| game_misc | eight small game units | 55 | the ray unit's 64-bit rounding (open); containers deinit called virtually by clang |
| engine_misc | ten small engine units | 70 | `seg2d_intersect` / `ix_sphere_polygon_edge` 64-bit rounding (open); a `#define static` window in console.cpp |
| vfile | the virtual file layer | 113 | four settle sites; `RUST_VFILE_FAULT` |
| files | packfiles, command line, CRC, string pool, line files | 71 | record and replay check; five settle sites; `FILES_PLANT_FAULT` |
| mem_time | timer, timestamp, frame time, debug | 36 | clock replay; the allocators stay C++; the limiter's 35.8-minute flaw (candidate) |
| input_os | input, keyboard, mouse, OS | 65 | four settle sites |
| ui_gadget | gadget, button, static, state bitmap | 66 | D27234 (`clear_focus`); check fault fixed at the merge |
| ui_widgets | element, manager, slider, progress, checkbox, input box, container | 75 | one settle site; `[Debug] RustUiWidgetsFault` |

The retirement lane (`retire.md`) made `--retire` a list and built retired exes for `phoenix` and `ghost_rider`.
Results: docs/future/rust-port.md, "Parallel round 7". Coverage: `coverage.md`, "Round 7".

## Round 8 (2026-12-17)

Plan and results: `round8-plan.md`; prep commit 35732b76 (eight slots). Launched 06:51 with 10 agents: eight porters,
the game agent and the scenario writer (`round8-writer-targets.md`); the lead added the trace helper (screen trace
format 3).

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| ui_window | `vsdk/window.cpp`, pickup | 38 | `[Debug] RustUiWindowFault`; pickup's 16-item limit counted |
| ui_core | the interface core, `new_icam` | 71 | `new_icam_load` stays C++ |
| hud | `new_hud` | 61 | `hud_interact_nearest` 64-bit rounding (open) |
| dialogue | dialogue box, table, `new_dialogue` | 57 | D27236, D27237 |
| inventory | `new_inventory`, item popup | 93 | two settle sites (light tint) |
| shops | `new_buysell`, `item_paging` | 50 | one settle site |
| status | `new_status` | 52 | one settle site; `[Debug] RustStatusFault` |
| skill_spell | `new_skill`, `new_spell` | 78 | the 8-byte level buffer (candidate overflow in the original) |

No module was retired (owner, 2026-12-17); the merge rehearses the final removal instead. Results:
docs/future/rust-port.md, "Parallel round 8". Coverage: `coverage.md`, "Round 8".

## Round 9 (2026-12-17 to 18)

Plan and results: `round9-plan.md`; prep commit 25d67f0c (eight slots, the `windows-sys` media features). Launched
22:12 with 12 agents: eight porters, two helpers (`screen_trace_r9.md`: format 4 and the fixed clock; `ds_trace.md`:
the DirectSound shims, `DsTrace` and thread-safe check glue), the scenario writer (`round9-writer-targets.md`) and the
game agent.

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| saveload | `new_saveload` | 36 | one settle site; `[Debug] RustSaveloadFault`; the fixed clock |
| options | `new_options` | 36 | dry-mode check (registry template); `[Debug] RustOptionsFault` |
| automap | `new_automap`, `unnamed_worldmap_automap_0x42f1e0` | 64 | `gr_bitmap_float` z settled at the merge; `[Debug] RustAutomapFault` |
| side_screens | `new_journal`, `new_assess`, `new_tutorial`, `new_credits` | 70 | `[Debug] RustSideScreensFault=1..8` |
| sound_lib | `unnamed_snd_0x5204c0`, `unnamed_eax_0x521e40` | 54 | C++ first, Rust replays; EAX mostly class (b) |
| ds_layer | `unnamed_ds_0x55bf90`, `unnamed_ds3d_0x55ddb0` | 62 | candidate NULL calls of the original after failed device calls |
| sndstream | `unnamed_sndstream_0x566560` | 26 | compared on the timer thread; the converter fault not seen by `DsTrace` |
| game_sound | `gamesound`, `unnamed_sound_emitter_0x546150` | 29 | one settle site; `1.0f / 255.0f` folded in double |

Not ported: the three multiplayer screens (the owner's answer). Results: docs/future/rust-port.md, "Parallel round 9".
Coverage: `coverage.md`, "Round 9".

## Round 10 (2026-12-18)

Plan and results: `round10-plan.md`; prep commit e13592e0 (seven slots). Launched 16:50 with 10 agents: seven porters, the
helper (`gl_trace.md`: repeatable pixels and the OpenGL log; `const-fold.md`: constants folded in double), the scenario writer
(`round10-writer-targets.md`) and the game agent.

| Module | Unit(s) | Functions ported | Notes |
|---|---|---|---|
| render_scene | `unnamed_render_scene_0x481680` | 77 | D27750 (the 64-bit draw-entry pool); five settle sites |
| scene_effects | shadows, shadow table, decals, projectors, lamp glow, snow | 61 | D27701; one settle site |
| level_load | `s3d`, alt textures, the frame unit | 61 | D27238 (door sounds in the 64-bit build); whole levels compared |
| lights | `unnamed_lights`, attached lights, `unnamed_ca_render` | 33 | characters' colours are not in `GrTrace`; sampled check |
| gr3d | `unnamed_gr_3d`, clip, polygon clip, split and buffer | 65 | facing faults are not in `GrTrace`; sampled check |
| gr2d | `gr`, `gr_font` | 63 | D27620; the font atlas and `gr_bitmap_float` settle sites |
| vfx_lines | effect channels, dummies, materials; `unnamed_gr_line` | 43 | D27610 |

Left for round 11: `gr_opengl`, `bmpman`, `targautils`, `levelrender`, the JPEG writer. Results: docs/future/rust-port.md,
"Parallel round 10". Coverage: `coverage.md`, "Round 10".

## Round 11 (2026-12-19)

The rest of rendering, and the characters (`game/living_entity.cpp`, missing from every plan until 2026-12-18). Three modules share
that one file, each with its own functions, include block and windows; `char_layout_rust.h` holds the structures' checked offsets.
245 functions ported. Each module's own checks are in its notes.

| Module | Units | Ported | Compared / trace-only | To know |
|---|---|---|---|---|
| gl_backend | `vsdk/gr_opengl.cpp` | 44 (9 no caller) | 38 / 6 | one settle site: texture coordinates the original never writes; check mode uses the recorder (`gl_trace.md`) |
| bitmaps | the bitmap manager and the picture files | 60 (18 no caller) | 55 / 5 | a JPEG taller than 1,024 rows (C290) is written correctly, on purpose |
| levelrender | `game/levelrender.cpp` | 11 (the Direct3D and Glide lists stay C++) | 7 / 3, 1 inline | `GrTrace` cannot see inside it; it holds its own copy of `gr_check_normal_facing` (gr3d): change both together |
| char_harm | `game/living_entity.cpp`: damage, statuses, spells, death | 41 | 41 / 0 | `spell_apply_hit_effects` has multiplayer callers only: the difftest alone covers it |
| char_motion | the same file: movement, animation | 60 | 48 / 12 | `ai_move_frame` and `move_frame` are checked by the traces only |
| char_records | the same file: experience, loot, speech, loading | 29 | 25 / 4 | `init`, `deinit`, `load_state` have no check mode: saves across builds cover them; `Character`'s vtable comes from its glue |

Also new: `pix_trace.md` (the picture hash), "The recorder" in `gl_trace.md`, `round11-writer-targets.md` (63 scenarios).
