# ls_wolong: the Wolong, Liangshan and Jade Temple level scripts (round 6, 2026-12-16)

**Summary (2026-12-16):** five level-script units are in Rust behind `--rust` / `--rust-check` (`RUST_LS_WOLONG`):
`game/level_script_wolong.cpp`, `level_script_wolong2.cpp`, `level_script_wolong_caverns.cpp`,
`level_script_liangshan.cpp` and `level_script_jadetemple.cpp` (1,172 code lines of C++). 63 of their 76 address
comments are ported (`src/rust/pathfinding/src/ls_wolong.rs` and one file per level under `ls_wolong/`). The 13 left
are static initialisers and an empty atexit handler. Results (Observed unless tagged):
- **Pre-port check.** All 63 ported functions byte-match in VC6. There is no `likely` / `unsure` among them, so there
  is no C++ fix commit.
- **One 64-bit float trap,** found by the trace test against my first reading of the object. The traps' distance test
  `d.len_sq() < r*r` rounds the double sum to float. LLVM folds the rounding into the constant `r*r - half ulp`, so the
  object shows no `cvtsd2ss`. Details under "Traps".
- **Check mode: none.** Every function is trace-only. The scripts set save flags, move NPCs, start conversations and
  cutscenes, change triggers, damage characters and change the party. None of that can run twice.
- **Out of the game,** the trace test (`tools/rust-ls_wolong-difftest.mjs`) compares C++ and Rust on logging mocks:
  - **0 differences in 100,000 cases** (1.04 million logged world calls), and every one of the 63 Rust functions ran;
  - the negative control (`--naive`) gave 34 differences in 20,000 cases;
  - 64 of 64 per-function mutants were caught.
- **Not run in the game** (the brief forbids it). The scenario writer's nine scenarios for these levels are in the
  queue (see "Coverage").

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (step 0: fast-forward to e26a2fb, Sum.exe and hybrid-addrs.txt copied) | 06:44:22 |
| End of the pre-port check (sweep list, the five units read, the FIXED_BUILD branches, the x64 object of the caverns) | 06:48:15 |
| Rust of all 63 functions written, `cargo build` clean | 06:57:08 |
| Glue, header, rename windows; all units and the glue compile in both modes | about 07:02 |
| Trace test first run (crashes of the test itself: PTR32 action names; then 34 differences, the float trap) | 07:03 to 07:20 |
| Trace test 0 differences in 100,000 cases | about 07:22 |
| First commit 59bfb43 | about 07:25 |
| First link build of the Rust (`--rust`): queued 07:25, ran 07:33 | unresolved 0 on the first try |
| `--rust-check` | ran 07:38, done 07:46 |
| Mutants (first run stopped on the CRLF units; rerun) | 64 of 64 caught at 07:55 |
| Plain x64, `--config fixed` (VC6), strict sweep of the five units | 07:58 to 08:10 |
| End | about 08:12 |

Most of the wall time after 07:25 was the build queue (4 slots, 15 agents).

## Pre-port check (rust-port.md "Before porting a module", steps 1-3)

**Open functions (Observed, 2026-12-16, `src/decomp/vc6-matches.txt` and the units' confidence tags):**
- Byte-matching: all 63 ported functions (wolong 4, wolong2 15, wolong_caverns 13, liangshan 20, jadetemple 11). Four
  carry the note "VC6 byte match, match14; was likely" or "was exact".
- Not in vc6-matches.txt: 13 functions, all left in C++:
  - the caverns' static initialiser pairs 0x4f6620-0x4f66b0 (ten functions: three GameTimer constructors and two
    empty vector3 initialisers, the latter two tagged `unsure` for which object is which);
  - the caverns' atexit handler 0x4f6de0;
  - jadetemple's initialiser pair 0x4effb0 / 0x4effc0 (`likely`: one initialiser constructs both timers).
- `likely` / `unsure` among the ported functions: none.

**The FIXED_BUILD branches** (the 64-bit build compiles them; compile-time only, no runtime `[Fixes]` check in the
in-source build; SummonerFix has the runtime keys `BossMusic` and `LiangshanWave4` in `bugfix.c`):
- liangshan's K130 (BossMusic): `phoenix_dead_done = phoenix_dead && serpent_dead` in place of `true`;
- G132 (LiangshanWave4): Samurai#w3a must be dead too, or absent (`script_object_find(...) < 0`).

Both are ported as the 64-bit build compiles them. There is no EXPERIMENTAL_BUILD code in these units.

**Undefined behaviour and never-written reads (Observed in the code):**
- No never-written read was found, so nothing new needs settling for `SETTLE_UNINIT`. The two stack buffers of the
  dragon-scale block are written before they are read: `item_name` by item_get_display_name, `line` by sprintf. Each
  `matrix orient` is written by navpoint_get_position and never read.
- Unchecked results stay unchecked on both sides:
  - `party_add_member(...)->handle` (Rosalind in wolong, Jekhar in wolong2);
  - `script_object_find_character("Pijian")->resurrect()`;
  - `cur_character->get_hit_by_spell(1, cur_character->handle, ...)` (caverns' Plant01-).

  The shims dereference them as the C++ does, so a NULL crashes the same way. Inferred: none is NULL in the game.
- jt_lose_item (D13203) forms `&item_types[type]` before it tests `type >= 0`, and passes it to
  party_inventory_find_type. The glue forms the same address (`rs_ls_wolong_cb_item_type_ptr`, no read). No index check
  stops anything where the C++ goes on.

**Float order:** the units have one float expression, the traps' distance test. Its 64-bit form is under "Traps". The
rest are constant float arguments (5.0, 4.0, 13.0 ...), passed through unchanged.

**Step 4 (dual calls against the original): struck.**
- All 63 functions byte-match the original in VC6, so a dual call on the 32-bit side would compare identical code.
- The one place the 64-bit build can differ, the traps' float test, is a 64-bit question. The trace test answers it
  (C++ x64 against Rust, with the near-radius cases it generates).
- Every function changes the world, so the dual-call checker could not copy their state anyway.

So there is no request to the lead.

## How the units are registered, saved and dispatched (Observed in the code)

- `level_script_table` (`game/level_scripts.cpp`, ls_core's unit) names the hooks:
  - Wolong: `{ ls_wolong_init, ls_wolong_frame, empty_function (leave), ls_wolong_use, 0, ls_wolong_action }`;
  - WolongCaverns, Liangshan, Wolong2: the same shape, with their own init, frame, use and action;
  - jadetemple: `{ ls_jadetemple_init, ls_jadetemple_frame, empty_function, ls_test_use, 0, ls_jadetemple_action }`.
    Its use hook is ls_test_use, which is not this module's.

  `modern/rust_ls_wolong.cpp` defines those 19 public names, so the table points at the glue. In the check build the
  glue runs the C++ (`cpp_<name>`, the units' rename windows). The cutscene ends the Rust passes to
  `script_play_cutscene` are its own `extern "C"` functions; the C++ passes its `cpp_` ones.
- **Save format: unchanged.** The scripts keep their story state only in the save's per-level flags. The Rust calls
  `savegame_state.get_flag` / `set_flag` (through `rs_ls_wolong_cb_get_flag` / `_set_flag`) with the same level
  indexes and the same flag names, in the same order:
  - most flags are of `cur_level_index`;
  - three are of other levels: `got_ring_of_wind` of 0x1c, `die_haidi_die` of 0, `wc_piaobo_human` of 0x10.

  The units' own globals (the `_done` / `_pending` bools, the caverns' timers, positions, effect and sound handles,
  the demilich step and state, jadetemple's two timers) are not saved. Each init recomputes them (Observed: no
  write of them in the save code; the units have no save hook).
- Nothing outside the units calls their functions. modern/repro.cpp reads their globals for `StateTraceScripts`; they
  stay C++'s, so the trace still sees them.
- **The demilich timer:** ls_wolongcaverns_demilich_sequence's function-local `static GameTimer timer` (0x257ea7c) is
  the glue's global `rs_ls_wolong_wc_demilich_timer` in the Rust builds. It is constructed to -1 at start; the
  original constructs it at its first pass, and nothing reads it before. Neither is visible to the state trace
  (scripts-check.md, "Not reachable").

## The function ledger (76 address comments: 63 ported, 13 left in C++)

**Ported, trace-only (63; class (b) by the trace test, mutant per function; class (a) where a scenario plays the level):**
- wolong.cpp (4): 0x4fe8f0 init, 0x4fe9a0 frame, 0x4fea40 use, 0x4fea80 action.
- wolong2.cpp (15):
  - the fights: 0x4f1950 fight1_won, 0x4f1a00 fight2_won, 0x4f1ab0 fight3_won, 0x4f1b60 fight4_won, 0x4f1bf0
    reinforcements;
  - the talks and Pijian: 0x4f1c80 force_recruit, 0x4f1d00 pijian_intro, 0x4f1dd0 pijian_death_cs_end, 0x4f1e20
    pijian_intro_cs_end, 0x4f1e40 force_alert, 0x4f1eb0 force_alert_action;
  - the hooks: 0x4f2060 init, 0x4f2140 frame, 0x4f21e0 action, 0x4f21f0 use.
- wolong_caverns.cpp (13):
  - the hooks and triggers: 0x4f66c0 init, 0x4f6850 update_triggers, 0x4f68f0 frame, 0x4f6f80 action, 0x4f6ff0 use;
  - the traps: 0x4f6910 trap1_frame, 0x4f6990 trap1_fire, 0x4f6aa0 ptrap_frame, 0x4f6b20 ptrap_fire, 0x4f7110
    trap2_fire;
  - the rest: 0x4f6c30 demilich_sequence, 0x4f6df0 lsf_wc_nali_used, 0x4f6f10 plants_remark.
- liangshan.cpp (20):
  - the hooks: 0x4f4930 init, 0x4f4a20 frame, 0x4f54f0 action, 0x4f5630 use;
  - the eight remarks: 0x4f4df0 pit, 0x4f4e60 stone, 0x4f4ed0 village, 0x4f4f40 lair, 0x4f4f90 shrine, 0x4f5010
    grave, 0x4f5080 noise, 0x4f50f0 bones;
  - the defence: 0x4f5160 wave2, 0x4f51e0 wave3, 0x4f5280 wave4, 0x4f5320 finished_quest, 0x4f55f0 start_wave1;
  - the rest: 0x4f53e0 poison_check, 0x4f5490 serp_phnx_intro_cs_end, 0x4f54b0 lsf_li_intro.
- jadetemple.cpp (11):
  - the hooks: 0x4effe0 init, 0x4f0110 frame, 0x4f0a40 action (with the inline jt_lose_item);
  - the bosses: 0x4f0160 lsf_tg_intro, 0x4f0320 tiger_ghost_intro_cs_end, 0x4f0360 lsf_tiger2_dead, 0x4f0680
    lsf_murod_intro, 0x4f0840 / 0x4f0860 / 0x4f0880 the three Murod cutscene ends;
  - 0x4f0990 finish.

**Why none is compared in check mode:** each calls into the world on every path: flags, NPC labels and talks,
cutscenes, triggers, sounds, effects, add_hp and status effects, the party and the inventory, the level change. The
snapshot cannot cover those effects, and a second run would repeat them. A pure part exists only in the traps' distance
test (`maths::within`). Its `cargo test` and the trace test's near-radius cases cover it.

**Left in C++ (13):** 0x4f6620 / 0x4f6630, 0x4f6640 / 0x4f6650, 0x4f6660 / 0x4f6670 (the caverns' three timers),
0x4f6680 / 0x4f6690, 0x4f66a0 / 0x4f66b0 (two empty vector3 initialisers), 0x4f6de0 (the static timer's atexit), 0x4effb0 /
0x4effc0 (jadetemple's two timers). These are static initialisers, constructors and an atexit handler, all run before
the game or at exit (brief: constructors stay C++).

## Traps found (Observed)

- **The traps' distance test rounds to float.**
  - **What clang does.** `vector3 d = c->pos - p; if (d.len_sq() < 9.0f)`: clang x64 subtracts in float (subss) and
    squares and sums in double. The IR shows `fptrunc` at len_sq's return (`-O0 -emit-llvm`, 2026-12-16), then
    `fpext` and `fcmp olt 9.0`. At -O2 LLVM folds the rounding away: the object compares the double sum with
    0x4021fffff0000000 = 9 - 2^-21, the midpoint below 9.0f, which rounds to the even 9.0f, with a strict `<`. The
    same holds for 4 (0x400ffffff0000000) and 16.
  - **How it was found.** The first version of the Rust read the object without seeing the fold and compared the
    double sum with 9.0. The trace test found 34 differences in 20,000 cases, all in caverns frames. One example: a
    character whose sum was 8.9999995967. The C++ said "not within", because the sum rounds to 9.0f.
  - **The Rust now** rounds the sum to f32 and compares (`maths::within`). `--naive` (`--cfg lsw_naive`) keeps the
    unrounded compare as the negative control.
  - **The lesson:** a constant just below r*r in a float compare is a folded rounding, not a different radius.
- **PTR32 action names.** `dialogue_action::name` is a `__ptr32` field in the 64-bit build. The glue reads it in C++
  (`rs_ls_wolong_cb_action_name`), so the Rust never sees the 32-bit field. The trace test's actions are real
  `dialogue_action`s with their names in memory below 4 GiB. A `?:` between a `__ptr32` and a normal pointer truncates
  the normal one: that crashed the test's own print at first.
- **The C runtime directly:** `_stricmp`, `_strnicmp`, `strlen` and `strcpy` (the level change's three copies into
  level_info) are the CRT's, as cutscene.rs does. sprintf with the localized format (string 475, "<lost item: %s>")
  goes through a shim, because the format comes from strings.tbl, not from the code.
- **Bools:** the units' bool globals are read as `u8 != 0` and written as 0 or 1.

## Check results

| Run | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding, all modules) | 155 passed, 1 of them new (`within_rounds_the_sum`) |
| `node tools/rust-ls_wolong-difftest.mjs --cases 100000` | **0 differences**, 1,041,771 world calls logged; about 9,000 frames and 3,000 of each other hook per level; 1,115-1,217 calls of each cutscene end; every Rust function ran; 720 scale losses and 4,517 trap firings |
| the same, seeds 2 and 3 (100,000 cases each) | **0 differences** each (1,040,964 and 1,027,626 logged calls) |
| the same with `--naive` (the double compare without rounding), 20,000 cases | **34 differences**, all in caverns frames (the trap firing on a character whose double sum is just below r*r) |
| `--mutate all` (64 mutants: one per function, plus one in the inline jt_lose_item), 20,000 cases each | **64 of 64 caught**; the fewest differences 8 (the weakest mutant), most in the hundreds |

**The trace test** (`src/rust/pathfinding/src/ls_wolong/tracetest.cpp`):
- Every game function the units call is a mock that logs the call with its arguments and answers from a seeded
  generator. Floats are logged in hex, characters, players, timers and navpoints by the test's own names, and cutscene
  ends by name, so a wrong continuation shows.
- Per case: a random start state, then one hook or cutscene end on the C++, the state put back, the same on the Rust
  with the same seed. The start state covers:
  - the units' globals and level_info (with the script names wolong2 / wolong2_v2 / jadetemple_v2 in mixed case);
  - game_flags (cutscene and conversation bits) and the flag bias;
  - four characters near the trap points, a few float steps either side of the radius;
  - three party members and the inventory counts.
- Compared: the call logs, use's return value, and the end states: the units' globals (timers by value), level_music,
  level_entry_point, the three level names, level_script_event_active, the first 8 inventory counts.
- It tests the port against the C++ on an invented world, not the game. A world the mocks cannot produce, such as a
  flag that stays set once set, is not covered (Inferred).

## Coverage (the exit rule)

- **Class (b):** all 63 functions. Each ran in Rust in the trace test, and each has a mutant in its C++ (see "Check
  results").
- **Class (a)** needs a scenario that plays the level with `StateTraceScripts=1`, run plain against `--rust` by the
  lead. The scenario writer queued nine for these levels (2026-12-16, `R6\scen-queue\`):
  - writer-ls-wolong (pt-20) and writer-ls-wolong-sizhe (pt-21);
  - writer-ls-wolong2 (pt-24);
  - writer-ls-wolongcaverns and writer-ls-wolongcaverns-balis (pt-22);
  - writer-ls-liangshan (pt-26);
  - writer-ls-jadetemple (pt-28), writer-ls-jadetemple-qifeng (pt-30) and writer-ls-jadetemple-v2 (pt-33).

  Together they aim at every function (their headers). Whether each one is reached is for reach.md and the game
  agent's `.result` files. The action hooks are reached only through conversations; no harness command builds a
  `dialogue_action`.
- **This porter's own scenario:** `tools/repro/ls_wolong-liangshan-after.txt` (pt-27), queued on 2026-12-16. It
  targets liangshan's init with the riders and the guardian done (the K130 branch), the poison renewal loop, the poison
  check and the use hook.
- **reach.md** (the game agent's survey, PRELIMINARY at 07:24, 2026-12-16; Observed there): from the 48-level run
  only, functions called / functions in the unit:
  - jadetemple 4 / 12;
  - liangshan 16 / 20;
  - wolong_caverns 8 / 13;
  - wolong 2 / 4;
  - wolong2 10 / 15.

  The 48-level run reaches the init and frame paths. The cutscene ends, the use and action hooks and the triggered
  branches need the writer's scenarios.

## What the lead must run

1. Builds: `--rust` and `--rust-check` (Observed here: both `unresolved 0; multiply defined 0`, each with its `.addr`).
2. The nine writer scenarios above, plain, settled (`--define SETTLE_UNINIT`) and `--rust`, with `trace-diff`. Expected:
   identical. This module adds no never-written read, so plain and settled should agree with `--rust` here. The other
   round-6 modules may still move the stack.
3. `[Debug] ExperimentalLog=1`: the `rust ls_wolong:` lines.
   - `--rust`: Rust calls per function, and the events "scales lost" and "traps fired".
   - `--rust-check`: C++ hook calls; the Rust does not run there.
4. `node tools/rust-ls_wolong-difftest.mjs` and `--mutate all` (through the build lock; a few seconds per mutant).

## Code lines (non-blank, not a `//` comment; Observed)

| Item | Code / total lines |
|---|---|
| The five C++ units (before the windows) | 1,172 / 1,467 |
| The Rust (`ls_wolong.rs`, `ffi.rs`, five level files) | 1,476 / 1,735 |
| Glue `modern/rust_ls_wolong.cpp` | 229 / 268 |
| `engine/rust/ls_wolong_rust.h` | 61 / 82 |
| The rename windows (five units, under `RUST_LS_WOLONG` only) | 98 added lines |
| The trace test (`tracetest.cpp`, `difftest_root.rs`, `tools/rust-ls_wolong-difftest.mjs`) | 777 / 865 |

## Builds and the sweep (Observed, 2026-12-16)

All four configurations gave `unresolved 0; multiply defined 0`:
- `--config experimental --compiler clang --arch x64 --rust`;
- the same with `--rust-check`;
- plain x64;
- `--config fixed` (VC6).

`VC6_STRICT=1 node tools/vc6-sweep.mjs --only "level_script_(wolong|wolong2|wolong_caverns|liangshan|jadetemple)\.cpp"
--check src/decomp/vc6-matches.txt` gave 63 match, 0 lost. The windows are under `RUST_LS_WOLONG` only, so the shipped
bytes are unchanged.

## Open risks

- **Not run in the game** (the brief). Every claim about the game is Inferred until the lead's scenario runs.
- The action hooks are reached in the game only through conversations, so only the writer's conversation scenarios
  can bring them to class (a).
- **Shared changes requested** (not this agent's files):
  - a docs/tools.md row for `tools/rust-ls_wolong-difftest.mjs`;
  - the lesson about folded float compares, for rust-port.md's traps section.
