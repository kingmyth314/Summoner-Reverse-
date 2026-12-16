# ls_lenele: the Masad, Lenele, Eleh and test level scripts (round 6, 2026-12-16)

**Summary (2026-12-16):** 13 level-script units are in Rust as `src/rust/pathfinding/src/ls_lenele.rs`, behind
`--rust` / `--rust-check` (`RUST_LS_LENELE`):
- `game/level_script_{masad,lenele1aa,lenele1ab,lenele2aa,lenele2ab,lenele2d,lenele3a,lenele3d,tancredhouse,slums,courtyard,eleh,test}.cpp`;
- 1,680 lines in all.

72 of the 73 compiled functions are ported. Left in C++:
- `empty_function`, the whole game's folded empty body;
- the compiler-generated pieces: lenele3d's timer initialiser pair and Eleh's atexit nop.

**Pre-port check:** every compiled function byte-matches (Observed). There are no `likely` / `unsure` tags and no
C++ fix.

**Check mode:** three functions are compared in the game: `ls_eleh_action`, `ls_test_leave` and `ls_test_use`. The
other 69 change the world, so they are trace-only.

**Out of the game (Observed):** the trace test runs every one of the 72 functions, C++ against Rust, on logging mocks
of every game function. It found **0 differences in 300,000 cases** (3 seeds). **72 of 72 per-function mutants were
caught.** Nothing was run in the game (the brief).

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (brief read) | 06:44:19 |
| End of the pre-port check | about 06:58 |
| Rust, glue and rename windows written, `cargo test` green | about 07:04 |
| Trace test: first 0-difference run (3 x 100,000 cases) | about 07:12 |
| Mutants: 72 of 72 caught | about 07:17 |
| First commit (0a4e99d) | 07:18:42 |
| First link build of the Rust (`--rust`) | 07:18:57 to 07:34:05 (waits on the shared lock included), unresolved 0 on the first try |
| `--rust-check`, strict sweep of the 13 units, `--config fixed`, plain x64 | 07:34:26 to 08:14:42 (one after the other, through the lock) |
| Notes and last commit | about 08:20 |

## Pre-port check (rust-port.md "Before porting a module")

**Steps 1-2 (Observed, 2026-12-16):** `vc6-matches.txt` lists 73 addresses of these units (the 72 ported functions and `empty_function`), all `match`
(`grep -E "level_script_(masad|lenele|tancredhouse|slums|courtyard|eleh|test)" ... | grep -v " match$"`: empty).
The units' other address comments are:
- 0x4f0d80 / 0x4f0d90, lenele3d's `GameTimer` static initialiser and constructor thunk (compiler-generated);
- 0x4f1880, Eleh's empty atexit handler of the function-local static timer;
- a .bss address in test.

There are no `likely` or `unsure` tags. Nothing to read against the disassembly, and no C++ fix. The only float
operation is Eleh's `gr_get_fade_level() != 1.0f`, a single compare (x87 order does not arise).

**Step 3, the original's undefined behaviour (Observed in the code), and what the Rust builds do:**
1. `lsf_lenele_flag_cart_played` (lenele1aa): when `$camera004` is missing, `pos` / `orient` stay uninitialised and are
   passed to `camera::cut_to_view_stub`. That function is empty (`unnamed_camera_0x4778b0.cpp`: Observed), so nothing
   reads them. The Rust passes zeroed buffers. **Not a never-written read:** no `SETTLE_UNINIT` site.
2. `character_equip_item`'s `old1` / `old2` (masad, lenele1c, Eleh) are written NULL first on every path (Observed in
   `unnamed_party_inventory_0x46b460.cpp`), so they are never read unwritten.
3. masad init: `savegame::two_stage_get` writes `open` and `locked` on every path (Observed, `level_scripts.cpp`).
4. Unchecked values, kept as the C++ has them:
   - masad init's `&lobjs[lobj_find_by_name(..)]` for a missing door name: `lobjs[-1]`. The shim does the same
     arithmetic. Counted (event `masad door lobj missing`).
   - lenele1c's `party_member_join` result is used unchecked: it is passed to `character_equip_item`. Counted
     (`Flece join NULL`).
   - Eleh's `party_add_member(..)->handle` is read unchecked. Counted (`Joseph add NULL`).
   - Eleh init writes `cur_character->skill[SKILL_DARK]` under `US_open_demo`, unchecked.
   - The slums' TradeBacite: `count * 50` and `party_gold += gold` wrap in Rust (`wrapping_*`), as the C++'s two's
     complement does in practice.
5. None of the units reads a never-written value. **No new `SETTLE_UNINIT` site.**

**Step 4 (dual calls in the original): struck.** Every function byte-matches, so the C++ is the original's code.
Besides, all but the three compared functions call into the game (dialogue, cutscenes, doors, save flags), which
the dual-call checker cannot copy, and those three have no float or layout question a dual call could settle.

## How the units are registered and called (Observed in the code)

- The 13 units are 15 records of `level_script_table` (`game/level_scripts.cpp`): masad, lenele1aa, lenele1ab, lenele1b
  (slums), lenele1c / 1d / 1e (courtyard), lenele2aa, lenele2ab, lenele2d, lenele3a, lenele3d, tancredhouse, eleh,
  test.
- Each hook is called through the hook pointers that `level_script_select` copies from the record, as in
  khosani_lab.md. `use` is called for doors, level objects and script-use triggers; `action` for conversation
  actions.
- **Shared folded bodies:**
  - `ls_test_use` (0x4f29c0, in tancredhouse) is the use hook of every record whose use does nothing;
  - `ls_ionaext02_leave` (0x4f0f00, in lenele3d) is also IonaExt02's leave hook.

  Both are ported. The glue defines their public names once, so the other porters' records reach the Rust
  through them in `--rust`.
- `empty_function` (0x4f13e0, in lenele2aa) is the folded copy of every empty function of the game. That includes
  destructors, console commands and table hooks. It is not renamed and stays C++. The Rust calls it through
  `ls_lenele_empty_function` (masad's frame and leave on masad_v2).
- **The rename windows** sit in each unit, under `RUST_LS_LENELE`, right after the includes. Every ported function is
  `#define`d to `cpp_<name>`, so the C++ bodies call each other and pass their own cutscene ends as `cpp_*`. No
  `#ifdef` stands between a `// 0xADDR` comment and its function.
- **Eleh's lift timer.** In the original it is a function-local `static GameTimer`. Under `RUST_LS_LENELE` it is the
  file-scope `ls_eleh_cutscene_timer`, and the C++ function uses a reference to it. So the C++ reference and the Rust
  use one object. Plain and shipped are unchanged.
  - The difference is when the object is constructed: at start-up instead of at the first call after a conversation
    check. `GameTimer()` only sets the value to -1 (Observed, `vsdk/timestamp.cpp`) and nothing else touches the object, so this
    changes nothing (Inferred; lenele3d's file-scope timer is the same pattern in the original).
  - A side gain: the name is now reachable for the script trace in the Rust builds. repro.cpp is not changed: it is
    not this module's file.
- `level_script_table` points at the glue's public names. In `--rust` they forward to `rs_ls_lenele_<name>`.

## The function ledger (73 compiled: 72 ported, 1 left in C++)

| Unit | Ported (all trace-only unless marked) |
|---|---|
| masad (13) | reset_fire, init, frame, lsf_flag_gathering, lsf_talked_to_nath, lsf_intro, game_pre_intro_cs_end, game_intro_cs_end, lsf_barb, leave, use, leaving_cs_end, action |
| lenele1aa (6) | init, frame, lsf_lenele_flag_cart_played, lsf_jekhar_talk, use, action |
| lenele1ab (1) | init |
| lenele2aa (6 of 7) | init, frame, lsf_flag_victim_dead, lsf_flag_vengence_done, action, use. **Left:** empty_function (the game's shared empty body, used far outside this module) |
| lenele2ab (6) | init, frame, lsf_flag_escort_1, lsf_flag_ask_help, lsf_flag_escort_complete, action (FIXED_BUILD G301: 10 gold) |
| lenele2d (4) | init, frame, action, use |
| lenele3a (3) | init, leave, use |
| lenele3d (4) | init, frame, ls_ionaext02_leave, use. Not compiled functions: the timer's initialiser thunks (a constructor), C++ |
| tancredhouse (3) | init, action, **ls_test_use (compared)** |
| slums (7) | lenele1b init, frame, 3 lsf greetings, use, action |
| courtyard (11) | lenele1e init, use; lenele1d init, frame, use; lenele1c init, frame, lsf_flag_found_flece, flece_intro_cs_end, flece_intro_p2_cs_end, use |
| eleh (5) | init, frame, fade_place_party_frame, **action (compared)**, use. The atexit nop has no counterpart (the timer is at file scope in the Rust builds) |
| test (3) | init, frame, **leave (compared)** |

The three compared functions:
- `ls_eleh_action` writes only the four lift and join bytes;
- `ls_test_leave` writes only `Max_skills` and `All_summons`;
- `ls_test_use` writes nothing.

Each runs Rust first from a snapshot, then the C++, and the snapshot and result are compared (rg_* helpers, outermost
call only). They call no rand and no other module, so a nested call cannot write outside the snapshot.

## Traps

- **No struct mirrors.** `dialogue_action::name` is a `PTR32` in the 64-bit build, and lobj, door_info, Character and
  Player have 64-bit layouts. So every field goes through a shim. There are 98 shims `ls_lenele_*` in the glue, and
  the Rust defines no `#[repr(C)]` game type.
- **The C runtime.** The Rust reimplements `_stricmp` / `_strnicmp`, ASCII-folded (the C locale; Inferred: the game
  never sets another), and `strcpy` into the level names. The slums' two `sprintf` calls go through shims:
  `"%s"` (the MODERN_BUILD form) and the translated `"%d"` format. They write into the Rust's own 0x50-byte buffer.
- **`cargo test`**: the `shims!` macro turns every shim into a stand-in that returns zero. The units' globals become
  test statics.
- **Mutants that look alive but are not:**
  - masad's `"CS#"` is compared on 3 characters, so appending a character changes nothing;
  - `ls_masad_leave` only calls `empty_function`.

  The difftest gives both a manual mutant that changes behaviour.

## Saves

No unit global of these units is saved (Observed: a word grep of the ten globals over `src/decomp` outside the four
units finds only `modern/repro.cpp` (the trace), this module's glue and a NOTES file; the save code, `level_scripts.cpp`'s savegame members, writes only the
per-level flag / int / float blocks, the two-stage door bits and the automap). Every persistent write of the 72
functions goes through `savegame::set_flag` and `savegame::two_stage_set` (masad's doors), which stay C++ and are
called with the same arguments as the C++ makes. The trace test compares those calls. So the save format is untouched.

## Check results

| Run | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding, the whole crate) | 157 passed, 0 failed (3 of them new: string helpers) |
| `node tools/rust-ls_lenele-difftest.mjs`, seeds 1, 2, 3, 100,000 cases each | **0 differences**, about 382,000 logged world calls per seed; check wrappers 30,000 compared calls, 0 differences |
| `--mutate all` (20,000 cases each) | **72 of 72 caught** (the weakest: 2 differences, the rest 5 or more) |
| `link-build --config experimental --compiler clang --arch x64 --rust` | unresolved 0; multiply defined 0 (348 compiled) |
| the same with `--rust-check` | unresolved 0; multiply defined 0 |
| plain x64 (`--config experimental --compiler clang --arch x64`) | unresolved 0; multiply defined 0 |
| `--config fixed` (VC6) | unresolved 0; multiply defined 0 (270 compiled) |
| `VC6_STRICT=1 vc6-sweep --only <the 13 units> --check` | 73 match, **0 lost** |

**The trace test** (`src/rust/pathfinding/src/ls_lenele/tracetest.cpp`):
- Every game function the 13 units and the glue's shims call is a mock. It logs the call with its arguments and answers
  from a seeded generator. The stub list has 0 functions: every called function is mocked.
- Per case:
  1. a random start state: the units' globals, the three level names drawn from the scripts' own names and case
     variants, `game_flags`, `cur_level_index`, `level_music`, the gold, the cheats, `US_open_demo`,
     `level_entered_by_load`, four fake characters (names with and without "CS#", skills), the living list, five lobjs
     (one at index -1), four doors and the inventory counts;
  2. one of the 72 functions, called directly on the C++ (`cpp_*`), then the cutscene continuations it handed to
     `script_play_cutscene`, in order;
  3. the state put back;
  4. the same on the Rust with the same seed.
- Compared: the call logs, the return value and the whole end state.
- The use names and action names are drawn from every name the scripts test, plus case variants and misses.
- One limit: under `US_open_demo` the start state never has a NULL `cur_character`. Eleh init writes through it
  unchecked, and both sides would crash.
- It tests the port against the C++ on an invented world, not the game. A world the mocks cannot produce (a flag that
  stays set) is not covered (Inferred).
- The exe is linked at 0x400000 and is not large-address aware, as the game: the action name is a 32-bit pointer.

## Coverage classes

- **(b), all 72:** each is called directly by the trace test, and its per-function mutant is caught.
- **(a), pending:** the scenario writer's scenarios cover these levels. Their `.result` files were not there when this
  was written (2026-12-16 07:2x):
  - `writer-ls-masad-newgame`, `writer-ls-masad-v2`: masad;
  - `writer-ls-lenele1aa`, `writer-ls-lenele-act2`: lenele1aa, 1ab, 1d, 1e;
  - `writer-ls-lenele1b-1c`: slums use, lenele1c and the Flece cutscene ends;
  - `writer-ls-lenele2aa-2ab`, `writer-ls-lenele2aa-kothudin`, `writer-ls-lenele2d`: 2aa, 2ab, 2d;
  - `writer-ls-lenele3`: 3a and 3d, ls_ionaext02_leave;
  - `writer-ls-tancredhouse`;
  - `writer-ls-eleh`, `writer-ls-eleh-lift`.

  The lead's plain vs `--rust` runs of these, with `StateTraceScripts=1`, decide class (a) per function.
- **My gap scenario:** `tools/repro/ls_lenele-test-level.txt`, for the developers' test record. The game agent ran it
  (07:35, Observed in its `.result`): RAN, two plain runs identical over 3,000 frames (13 script event lines). The
  coverage build reached `ls_test_init`, `ls_test_frame`, `ls_test_leave` and, in masad, `ls_masad_init`, the two
  game-intro cutscene ends, `ls_masad_leave` and `ls_masad_use` beyond load. So test.lvl loads, and these 8 become
  class (a) once the lead's plain against `--rust` run of it is identical.
- **Expected to stay (b) only (Inferred):**
  - the action hooks whose topics no scenario reaches: masad, lenele1aa, slums, tancredhouse;

## Lines (whole files, `wc -l`, Observed)

| Item | Lines |
|---|---|
| `ls_lenele.rs` (with the shim list and tests) | 1,692 |
| Glue `modern/rust_ls_lenele.cpp` | 332 |
| `engine/rust/ls_lenele_rust.h` | 128 |
| The rename windows and the Eleh timer in the 13 units | about 160 lines, all under `RUST_LS_LENELE` |
| `tracetest.cpp` 535, `difftest_root.rs` 22, `tools/rust-ls_lenele-difftest.mjs` 166 | 723 |

## What the lead must run

- **Builds:** `--rust` and `--rust-check` from the merged checkout.
- **Log:** `[Debug] ExperimentalLog=1`, then the `rust ls_lenele:` lines. Expected:
  - no `differs` line;
  - C++ entry calls for the hooks of the levels played;
  - in the check build, the internal functions (lsf_*, cutscene ends, reset_fire, the lift frame) listed NOT CALLED
    by design.
- **Scenarios:** the writer's masad / lenele / eleh / tancredhouse scenarios and `ls_lenele-test-level`, plain against
  `--rust` (and the settled reference build), with `StateTraceScripts=1`.
- **Shared change requested (not made: not this module's files):** a `docs/tools.md` row for
  `tools/rust-ls_lenele-difftest.mjs`.

## Open risks

- **Merge:** this glue defines the public names `ls_test_use` and `ls_ionaext02_leave` (shared folded copies). If
  another module's glue (ls_iona's for IonaExt02) also defines one, the merge links with a multiply defined symbol.
  A `git grep` of the other `worktree-agent-*` branches' `src/decomp/modern/` at 08:2x found neither name (Observed);
  their work may not all be committed yet.

- **Not run in the game** (Observed: the brief forbade it). Every claim about the game is Inferred.
- The script trace still cannot see Eleh's lift timer in plain. In the Rust builds it has a name, but repro.cpp's
  table does not list it.
- Other porters' records use `ls_test_use` and `ls_ionaext02_leave` through this module's glue. A record of theirs
  that misbehaves in a use hook could show up here.
