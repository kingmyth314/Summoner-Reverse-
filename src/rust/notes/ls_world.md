# ls_world: the world map, random-level and Khosani level scripts (round 6, 2026-12-16)

**Summary (2026-12-16):** seven level-script units are in Rust as module `ls_world`, behind `--rust` / `--rust-check`
(`RUST_LS_WORLD`, `RUST_LS_WORLD_CHECK`). The units are `game/level_script_worldmap.cpp`, `_rand_forest01`, `_rand_hills01`,
`_rand_forestnite1`, `_rand_desert`, `_khosanistrng` and `_khosanilab2`: 1,310 C++ code lines, Sum.exe 0x4f2250-0x4fd6e1 in
seven pieces. The Rust is `src/rust/pathfinding/src/ls_world.rs` plus `ls_world/*.rs`.
- **Ported:** 51 of 59 address entries. The 8 left are the world map unit's four static-initialiser pairs (constructors).
- **Pre-port check:** every one of the 51 byte-matches the original (vc6-matches.txt), so there is no C++ fix and no
  dual-call request.
- **Check mode:** the world map's nine encounter entries are compared: the roll, the early / stage 4 / stage 9
  pickers and the five navpoint searches. The other 42 are trace-only.
- **Outside the game (Observed):** the trace test found **0 differences in 300,000 cases** (3 seeds x 100,000; about
  1.22 million logged world calls). The check wrapper made 85,909 comparisons on the way, with 0 differences. **51 of 51
  per-function mutants were caught.**

Nothing was run in the game (the brief). Five scenarios are queued for the game agent.

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (step 0: fast-forward to e26a2fb, Sum.exe and hybrid-addrs.txt copied) | 06:44:22 |
| End of the pre-port check (all 51 byte-match; the static initialisers read) | about 06:49 |
| Scenarios written and queued | about 06:55 |
| Rust, glue and windows written; cargo build clean | about 07:04 |
| First link build `--rust` (lock queue included) | 07:04:32 to 07:11:44, unresolved 0 on the first try |
| Trace test: first 0-difference run (20,000 cases) | about 07:12 |
| 51 of 51 mutants caught | 07:17 |
| First commit (adb84b1) | about 07:18 |
| `--rust-check`, sweep, plain x64 and fixed builds (lock queue) | 07:17 to 08:00 |
| End (notes, v2 scenarios, report) | about 08:12 |

## Pre-port check (rust-port.md "Before porting a module")

**Open functions (Observed, 2026-12-16):**
- **Not byte-matching:** none. All 51 compiled functions of the seven units are in `src/decomp/vc6-matches.txt` as
  `match`. That includes the functions once tagged `likely`: 0x4fb510, 0x4fbed0, 0x4fbfd0, 0x4fc2a0-0x4fc400, 0x4fc4b0,
  0x4fcaf0, 0x4fcce0, 0x4fcd90, 0x4f5910, 0x4fa6f0 and 0x4f3a80.
- **Still tagged `likely`:** only 0x4fb4d0 / 0x4fb4e0, the navpoint's static-initialiser pair. Read with
  `tools/asm.mjs fn` (Observed): `jmp 0x4fb4e0`, then a bare `ret`. These are the implicit constructor of
  `ls_worldmap1_start`, which does nothing. They are not ported.
- `unsure`: none.

**Step 2 (reading against the disassembly):** a byte match proves the VC6 code, so there is nothing to read for
behaviour. One thing matters for the 64-bit port, though: the clang x64 build of the same source is not the original
at one point.
- **The navpoint distance** (0x4fc2a0 and the four other searches). Read in the asm (Observed): the original keeps
  the difference vector on the x87 stack, never rounded to float, and sums z^2 + x^2 + y^2 there before `fsqrt`.
- The 64-bit build's `vector3::operator-` rounds each component to float. `vector3::len` then sums x^2 + y^2 + z^2 in
  double (`vsdk/math/vector.h`).
- So plain x64 and the original can differ in the last bit of a distance. Then a different navpoint wins when two
  are within an ulp (Inferred, rare).
- This is the shared header's behaviour in every 64-bit unit, not this module's. The Rust copies the 64-bit C++
  (float differences, x-y-z order in f64), because the C++ is its oracle. **Not fixed:** the header is not this
  porter's, and the owner's rule (2026-12-15) is that the C++ project is not changed for the port.

**Step 3, the original's undefined behaviour (Observed in the code):** the Rust keeps the C++ behaviour everywhere.
1. **A NULL nearest navpoint in the stage 4 picker.** `_stricmp(nearest->name, "$hills001")` reads through NULL when
   the level has no `$hills`, `$forest` or `$grass` navpoint: all three distances are 10000, so the terrain is 0 and
   `nearest` is NULL. The original faults there.
   - The Rust counts the event (`C_EV_NEAREST_NULL`), then reads the name with volatile reads from the same NULL
     address, so it faults the same way.
   - The world map has `$hills` navpoints (Inferred: the encounters work in the game), so this cannot happen there.
2. **The riders read through NULL.** `ghost_find_rider()->hp` (forestnite1) and `phoenix_find_rider()->hp` (hills01)
   are not checked. The Rust counts `C_EV_RIDER_NULL`, then reads `hp` in the C++ shim `ls_world_cb_char_hp`, which
   faults as the original does.
   - forest01's serpent rider is checked (twice, `serpent_get_rider()` called twice): `C_EV_SERPENT_RIDER_NULL` counts
     the NULL case.
3. `cur_character` is not checked in `ls_worldmap1_init` (also reached by the console command `iw`) or in the frame.
   The leave hook checks it. The Rust passes it to the shims unchecked, as the C++ does.
4. **No never-written read** was found: every local is written before it is read on every path, so there is no new
   `SETTLE_UNINIT` site.
5. **No unchecked index.** The navpoint loop is bounded by `navpoint_count`. The `level_player_starts` slots are 0-3.
   The longest level name written is 21 characters (`rand-grasslandnite013`, `rand-icelandnite01_v2`), inside the
   32-byte names of `level_info`.

**Step 4 (dual calls against the original): struck.** Every function of the module byte-matches Sum.exe, so a dual
call would compare the VC6 build of the same bytes with itself. The only known difference from the original is the
64-bit build's navpoint distance above, which belongs to `vsdk/math/vector.h`, and dual calls do not test the 64-bit code.

## How the units are registered and called (Observed in the code, 2026-12-16)

- **`level_script_table`** (`game/level_scripts.cpp`, lines 3099-3122) holds 16 hooks of this module:
  - worldmap1: init, frame, leave;
  - rand-hills01 and rand-forest01: init, frame, action;
  - rand-forestnite1: init, frame;
  - Rand-Desert: init;
  - KhosaniStrng: init, frame, action (its use hook is `ls_test_use`, not this module's);
  - KhosaniLab2: init, frame (use `ls_test_use`).

  The glue defines all 16 by their public names, so the table, which stays C++ (ls_core's), points at the glue.
- **The console commands `iw` and `random_encounters`** are `console_command` objects constructed in the world map unit
  with the public function names. The window `#undef`s the names around the two objects, so the objects point at the
  glue.
- **The cutscene ends:**
  - in `--rust`, the Rust passes its own `extern "C"` functions to `script_play_cutscene`;
  - in the check build, the C++ passes the `cpp_*` ones;
  - khosanistrng passes NULL twice (`Option<extern "C" fn()>` in the Rust).
- **No other unit calls into these units** apart from the table and the trace (grep of `src/`, 2026-12-16):
  - `repro.cpp` reads 14 of their globals for the `w` column;
  - phoenix.cpp and serpent.cpp mention the frames only in comments;
  - `summonerfix/bugfix.c` patches 0x4fc4b0 in the 32-bit original only.
- **The rename windows:**
  - Each unit has one block after its includes, `#define name cpp_name` for every function.
  - The world map's nine compared entries are renamed only around their own definitions (the `#ifdef` stands above the
    `// 0xADDR` line). Their C++ callers (the frame, the pickers, the stage 15 picker) therefore reach them through
    the glue.
  - The windows are under `RUST_LS_WORLD` only, so the VC6 bytes cannot change. The strict sweep of the seven units is
    in the check results below.

## The function ledger (59 address entries: 51 ported, 8 left in C++)

**Ported + check mode (9; compared at their own entries):**
- 0x4fbed0 roll_encounter;
- the pickers: 0x4fbfd0 pick_encounter_early, 0x4fc4b0 pick_encounter_stage4, 0x4fcaf0 pick_encounter_stage9;
- the five navpoint searches: 0x4fc2a0 nearest_hills_nav, 0x4fc350 nearest_forest_nav, 0x4fc400 nearest_grass_nav,
  0x4fcce0 nearest_desert_nav, 0x4fcd90 nearest_orenian_nav.

What the comparison covers:
- the snapshot holds the CRT rand state, the encounter timer and the three level names of `level_info`;
- the searches write only their out parameter, which is compared with the returned navpoint;
- everything else these functions reach is a read: `savegame::get_flag`, `game_stage_get`,
  `party_count_item_by_name`, `Character::get_698` (`ai_suspended`: Ai_paused, the AI flags and modes,
  `conversation_active.is_idle()`; read in the code, Observed; that `is_idle` writes nothing is Inferred), `Ai_paused`,
  `GameTimer::elapsed` (compares `value` with the ticker, Observed), the navpoint table and the leader's position;
- **nesting after the merge:** `savegame::get_flag`, `game_stage_get` and `party_count_item_by_name` belong to
  ls_core / ls_common, which may run in Rust inside this snapshot; they only read, so the snapshot still covers what
  the compared call writes (Inferred from their C++);
- the early picker's `printf` lines are dropped on the Rust side of a comparison and not compared.

**Ported, trace-only (42):**
- **The world map:** 0x4fb510 init; the eight location setups 0x4fb6d0 lenele, 0x4fb830 masad, 0x4fb860 iona,
  0x4fb940 ikaemos, 0x4fb9c0 khosani, 0x4fbcb0 jadetemple, 0x4fbd00 wolong, 0x4fbd50 liangshan; 0x4fbd80 frame;
  0x4fce40 pick_encounter_stage15; 0x4fd560 leave; 0x4fd5f0 cmd_iw; 0x4fd630 cmd_random_encounters.
  - The stage 15 picker is trace-only because it sets save flags: `set_flag(true)` runs `quest_evaluate` and the object
    and character refreshes.
- **rand-forest01:** 0x4f5910 init, 0x4f5b90 frame, 0x4f5df0 / 0x4f5e00 / 0x4f5e10 the three cutscene ends,
  0x4f5e70 action.
- **rand-hills01:** 0x4fa420 init, 0x4fa4a0 frame, 0x4fa670 / 0x4fa680 / 0x4fa690 the cutscene ends,
  0x4fa6f0 goto_khosanistrng, 0x4fa780 action.
- **rand-forestnite1:** 0x4f5670 init, 0x4f56e0 frame, 0x4f5890 / 0x4f58a0 / 0x4f58b0 the cutscene ends.
- **Rand-Desert:** 0x4f4910 init.
- **KhosaniStrng:** 0x4f3a80 init, 0x4f3ee0 frame, 0x4f41c0 talked_to_portal, 0x4f4210 action.
- **KhosaniLab2:** 0x4f2250 init, 0x4f22a0 frame, 0x4f22b0 flag_pyrulstart, 0x4f2420 / 0x4f2430 the cutscene ends.

These functions set triggers, doors, NPCs, cutscenes, music, topics, save flags and boss fields, and change the level,
so none can run twice.

**Left in C++ (8):** the four static-initialiser pairs of the world map unit:
- 0x4fb4d0 / 0x4fb4e0, `ls_worldmap1_start` (a navpoint);
- 0x4fb4f0 / 0x4fb500, the GameTimer;
- 0x4fd5c0 / 0x4fd5d0, `ccmd_iw`;
- 0x4fd600 / 0x4fd610, `ccmd_random_encounters`.

They are constructors, run before anything else. All data stays C++'s. The Rust reaches the units' 14 globals by
their plain names; every other global, every member call (savegame, GameTimer, Character, matrix, conversation) and
every function goes through the `extern "C"` shims `ls_world_cb_*` (`modern/rust_ls_world.cpp`). Exports are
`rs_ls_world_*`.

## The save format

No global of these units is serialised. Their only reader outside the units is `modern/repro.cpp`'s trace (grep,
Observed 2026-12-16). Everything the scripts keep across saves goes through the C++ `savegame::set_flag`, `set_int`
and `set_float`, which are called through shims with the same arguments in the same order, so the save bytes are the
C++'s:
- the world map's `worldmap_last_pos_x/y/z/plane/heading` floats and int;
- the story flags (`serpent_intro_played`, `found_khosani`, `extra_1` / `extra_5` ...).

The world map's timer is a `GameTimer` object of the unit (not saved), set through its own methods.

## Traps found (Observed)

- **The units' files are CRLF.** The first window script assumed LF and wrote its `#undef`s at the top of the file.
  It was reverted with `git checkout` of my own change, and the windows are now written by a script that converts.
- **`dialogue_action::name` is a `PTR32` pointer in the 64-bit build** (a 32-bit pointer). The Rust reads it through
  the shim `ls_world_cb_action_name`. The trace test allocates its action names below 4 GiB (`VirtualAlloc` at
  0x20000000).
- **Mock consistency:** forest01's frame calls `serpent_get_rider()` twice and dereferences the second result. A mock
  that answered at random per call made the C++ fault (case 13,395 of seed 1). The mock now answers the same within a
  case. The game's function is stable within a frame (Inferred).
- **The check wrapper inside the trace test.** The C++ bodies call the compared entries through the glue's wrapper,
  which runs the Rust side first. The trace test's mocks must neither log nor draw while that Rust side runs, and
  their generator is put back before its C++ side, so the C++ log equals a single run. The glue therefore tells an
  optional hook `ls_world_check_phase_hook` (NULL in the game) when each side starts.
- **Floats:**
  - The navpoint distance is written in f64 (`sqrt_f64` of the double sum of the float differences).
  - The leader's map speed is `(walk + run) * 0.5`, one double expression rounded at the parameter.
  - Everything else is a single operation or a compare of a float with a constant: `frand() < 0.5`, `chance += 2.0`,
    `hp <= 0.0`.
- **The `FIXED_BUILD` branch (G6 ZaneEncounter) in the stage 4 picker** is a compile-time `#ifdef` with no `[Fixes]`
  key check. The Rust asks the shim `ls_world_cb_fixed_build()`, so it follows the build it is linked into.
- **`printf`** (the debug lines `enabled kl1/kl2`, `Korel active.`, `loading %s`) goes through the shim
  `ls_world_cb_print` (`printf("%s", ...)`). The trace test does not compare stdout.

## Check results

| Run | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 157 passed (3 new: the C string helpers) |
| `node tools/rust-ls_world-difftest.mjs --cases 100000 --seed 1/2/3` | **0 differences** in 100,000 cases each (408,599 / 406,203 / 408,321 logged world calls). About 9,900 cases per seed called a compared entry through the check wrapper. Comparisons in the wrapper, nested ones included: 28,355 / 28,770 / 28,784, **0 differences** |
| `--mutate all` (51 mutants, 20,000 cases each) | **51 of 51 caught**. The weakest rows: fn1_frame 4 differences in 358 cases, the location setups 11-20 in about 350 (a stage threshold moved by one) |
| the check wrapper against the nine compared functions' mutants (the mutant exes, 20,000 cases, seed 1) | the wrapper reports differences for every one: roll 234 of 592 compared calls, early 43 / 216, stage 4 36 / 233, stage 9 85 / 273, hills 220 / 1,072, forest 340 / 1,050, grass 404 / 1,053, desert 256 / 566, orenian 278 / 572 |
| `--rust` link build | unresolved 0; multiply defined 0 (07:11) |
| `--rust-check` link build | unresolved 0; multiply defined 0 (07:33) |
| plain x64 and `--config fixed` (VC6) link builds | unresolved 0; multiply defined 0 each (finished 08:00) |
| `VC6_STRICT=1 vc6-sweep --only` the seven units | 51 match, **0 lost** |
| clang warnings in the glue and the seven units (`--rust`, `--rust-check` warnings.txt) | none |

**The trace test** (`src/rust/pathfinding/src/ls_world/tracetest.cpp`):
- **Mocks:** every game function the units and the glue call is a mock that logs the call with its arguments (floats
  in hex) and answers from a seeded generator. That covers the flags, ints and floats, `game_stage_get` (0-22), music,
  the timer, `get_698`, `extract_angles`, the item counts, the NPC and navpoint tests, the conversation, the riders and
  `frand` through the CRT rand stand-in.
- **Start state:** the units' globals, the three level names (from 20 names, case variants and every script version
  the code tests), `cur_level_index`, `game_flags`, the boss fields, three fake party members, a navpoint table of 1-14
  entries (16 names, near-miss prefixes included), the console flags and `arg_type`, a dialogue action (14 names) and
  the rand state.
- **Per case:** one of the 51 functions runs on the C++ (`cpp_*`), the state is put back, and the same function runs
  on the Rust from the same seed. A tenth of the cases instead call a compared entry by its public name, through the
  wrapper.
- **Compared:** the call logs, the return value (and the searches' distance by bits), and the end state. The end state
  is the units' 11 bools, the start navpoint, the timer, the level names, the player starts, the entry point, the
  music, the event flag, the boss fields, the party's flags, the console's `string_buffer` and the rand state.
- **Limit:** it tests the port against the C++ on an invented world, not the game (Inferred: a world the mocks cannot
  make, such as a flag that stays set once set within one call, is not covered).

**Scenario results (the game agent, 2026-12-16 07:59-08:00, Observed in its `.result` files; plain twice and the
coverage build):**
- `ls_world-khosanistrng-act4`: ran, two plain runs identical over 3,600 frames (11 script event lines). It reached
  `ls_khosanistrng_frame` and `lsf_khosani_strng_talked_to_portal` (init runs on the load, in the baseline too).
- `ls_world-worldmap-early`: ran, two plain runs identical over 4,800 frames. It reached 13 of the world map's 23:
  init, the eight setups, frame, roll_encounter, cmd_iw, cmd_random_encounters. **No encounter fired** under the fixed
  seed (no picker, no search reached): the roll never passed (leader not moving at the timer, or frand > 0.5;
  Unknown which). A longer walk or another seed would be needed for the pickers.
- `ls_world-worldmap-stage4` (08:03): ran, identical twice over 4,800 frames (14 event lines). **An encounter fired:**
  roll_encounter, pick_encounter_stage4, the hills / forest / grass searches, then rand-hills01's init and frame.
- `ls_world-worldmap-stage9` (08:04) and `-stage15` (08:01): ran, identical twice. Init, the eight setups, frame, roll
  and **leave** ran, so a click entered a location before any encounter; stage15's then reached KhosaniStrng's frame and
  talked_to_portal. No stage 9 / 15 picker ran.
- Second versions queued at about 08:10 (new files, so the game agent's copies of the first ones do not conflict):
  `ls_world-worldmap-early-v2`, `-stage9-v2`, `-stage15-v2`: a click every 60 frames close to the leader, so the
  leader is moving at every roll and no label is hit (Inferred). No result yet.
- Harness limit (Observed in the `.addr` files): in the `--rust` and `--rust-check` exes, only the public names
  (the glue's) have Sum.exe addresses: 0x4fbfd0, 0x4fc4b0, 0x4fcaf0 are there; 0x4fce40, the setups and the cutscene
  ends (only `cpp_*` in those builds) are not, so `callt` cannot reach them there.

## Coverage classes (rust-port.md step 5)

- **Class (b), all 51:** each is called directly by the trace test, and its own mutant was caught.
- **Reached in a run (Observed, the game agent's coverage build, 2026-12-16):** 21 functions:
  - the world map: init, the eight setups, frame, roll_encounter, leave, cmd_iw, cmd_random_encounters,
    pick_encounter_stage4, nearest_hills / forest / grass;
  - rand-hills01: init, frame;
  - KhosaniStrng: frame, talked_to_portal.

  Class (a) needs the lead's plain-against-`--rust` run of these scenarios (the game agent compared plain with the
  coverage build only). Not yet reached in any run: the early, stage 9 and stage 15 pickers, the desert and orenian
  searches.
- **Should reach (Inferred, from the saves):**

| Functions | Scenarios that should reach them |
|---|---|
| world map: init, the location setups, frame, roll, leave, the searches and the pickers by stage band | `ls_world-worldmap-early` (pt-02, stage < 4, with `iw` and `random_encounters` by console keys), `-stage4` (pt-15), `-stage9` (pt-26, then `exitto worldmap1`), `-stage15` (pt-38, then `exitto`); the writer's `writer-ls-worldmap-*` (ghost, phoenix, serpent, khosani). Which picker branch runs depends on the fixed seed (Unknown until run) |
| rand-forestnite1 _v2 (init, frame, intro / dismount / escape ends) | `undead-rider`, `cutscene-console` (04-undead-rider.sav) |
| rand-hills01 _v2 | `phoenix-stages`, `phoenix-dive` (09-phoenix-rider.sav) |
| rand-forest01 _v2, _v6 (and its action, EnterTome) | `serpent-stages` (11-serpent-rider.sav); `writer-ls-forest-tome` |
| rand-hills01 action GotoKhosani, goto_khosanistrng | `writer-ls-worldmap-khosani` (if it takes the hills route; Unknown) |
| KhosaniStrng (init, frame, talked_to_portal, action) | `ls_world-khosanistrng-act4` (pt-31), `writer-ls-khosanistrng-act1` |
| KhosaniLab2 (init, frame, flag_pyrulstart, both ends) | `lateboss-pyrul` (19-pyrul.sav) |
| Rand-Desert init | an encounter roll in the stage 9 band that picks `rand-desert` (seed-dependent; Unknown) |

- **Class (b) only today:** among the compared nine, the early and stage 9 pickers and the desert / orenian searches;
  also the stage 15 picker and Rand-Desert's init.
- **Class (c):** none so far. Every function is in (b). Those with no scenario yet: the stage 15 picker's Tome and
  Haenul branches, `cmd_random_encounters` with an argument (the scenario sends none), and the escape ends' second call
  (`*_killed2` already set).

## What the lead must run

1. **Builds:** `--rust` and `--rust-check` from the merged checkout.
2. **The check build:** `[Debug] ExperimentalLog=1`, then the `rust ls_world:` lines:
   - `differs`: expected none;
   - the per-function counters (Rust calls / C++ calls / differences; `(c)` the nine compared, `(t)` trace-only);
   - `NOT CALLED`;
   - the event line (NULL nearest, rider NULL, serpent rider NULL): expected 0, 0, any.
3. **Plain against `--rust`** with `StateTraceScripts=1`, and against the settled reference build:
   - the five `ls_world-*` scenarios (queued in `scen-queue`);
   - the four rider / Pyrul scenarios above, with `#ini Debug StateTraceScripts=1` added to a scratch copy (they
     predate the key; keep their own `#ini` lines).

   Expected: identical, frame for frame, including the `w` column (the units' globals are among repro.cpp's 107
   variables) and the save's `worldmap_last_pos_*` floats.

## Code lines (non-blank, not a `//` comment; Observed)

| Item | Code lines |
|---|---|
| The seven C++ units (at e26a2fb) | 1,310 |
| The Rust (`ls_world.rs`, `ls_world/{ffi,strs,worldmap,rand_levels,khosani}.rs`) | 1,592 |
| Glue `modern/rust_ls_world.cpp` | 386 |
| `engine/rust/ls_world_rust.h` | 123 |
| The rename windows in the units | 153 lines added, all under `RUST_LS_WORLD` |
| The tests (`tracetest.cpp`, `tests.rs`, `tools/rust-ls_world-difftest.mjs`, `difftest_root.rs`) | 698 |

## Open risks

- **Not run in the game** (the brief). Every claim about the game above is Inferred.
- The scenarios' walks on the world map are blind clicks. Whether an encounter fires in 80 s, which level it picks,
  and whether a click hits a location label are Unknown until the game agent runs them.
- **The navpoint distance's 64-bit deviation from the original** (pre-port check) is shared by plain and the Rust. It is
  not a port difference, but it is an x64-against-original difference that no test of this round sees.
- **Shared changes requested** (files this porter may not edit): a `docs/tools.md` row for
  `tools/rust-ls_world-difftest.mjs`.
