# ls_common: the level-script machinery, part 2 (round 6, 2026-12-16)

**Summary (2026-12-16):** `game/level_scripts_common.cpp` (92 address comments, Sum.exe 0x4ca700-0x4ceebf) and
`game/script_internal.cpp` (28, 0x4db250-0x4de0a3) are in Rust as `src/rust/pathfinding/src/ls_common.rs` with
`ls_common/defs.rs`, `common.rs` and `internal.rs`, behind `--rust` / `--rust-check` (`RUST_LS_COMMON`,
`RUST_LS_COMMON_CHECK`). 103 of the 120 address comments are ported; the 17 left are the 14 static-initialiser
entries (seven objects) and the three table parsers with a `TextFile` / `File` local. 37 functions are compared in
check mode, 66 are trace-only. The pre-port check found one 64-bit rounding error, fixed first as its own commit
(D27233, `MODERN_BUILD` only), and two never-written reads, settled under `RUST_LS_COMMON || SETTLE_UNINIT`. Outside
the game the difftest found **0 differences in 206,000 cases** (two seeds, 2,000 per function), and **all 103
per-function mutants were caught**.

Nothing was run in the game (the brief forbids it). Every claim about the game below is Inferred unless it cites the
round's reach survey (`scratchpad/round6/reach.md`, Observed by the game agent on the C++ build).

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (rules, brief, plan read; fast-forward to e26a2fb; Sum.exe and hybrid-addrs.txt copied) | 06:44 |
| End of the pre-port check (7 functions read; D27233 written and committed as 60892d7; strict sweep 0 lost) | about 06:58 |
| First compile of the Rust (`cargo build --release`, no error) | about 07:12 |
| Glue, header and rename windows compile with clang x64 | about 07:20 |
| `--rust` link (waited about 7 min for the lock): unresolved 0, multiply defined 0 | 07:24-07:35 |
| First commit of the port (dade075) | about 07:37 |
| Difftest: first 0-difference run (103,000 cases), after four rounds of fixes to the test itself (lock waits of 1-15 min each) | 08:07 |
| `--mutate all` (one mutant hung until the lead noticed at 08:46; the 60 s limit added then) | 08:07-08:49 |
| The 20 weak mutants and mocks fixed, rerun; the last two at | 08:51-08:57 |
| Final `--rust`, `--rust-check`, strict sweep; plain x64, `--config fixed` | 08:10-08:11; 07:56-08:03 |
| End | about 09:00 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-16).** By `vc6-matches.txt` the two units have 106 compiled functions; 99 match and
7 differ. The `likely` / `unsure` tags fall on the same 7, plus the two empty static initialisers (`unsure`, not
ported):

| Function | Tag | Ported | Read against the disassembly (`tools/asm.mjs fn`, `tools/vc6-compare.mjs --keep`) |
|---|---|---|---|
| `level_parse_table` 0x4cb7b0 | likely, differs | no (TextFile and File locals) | first difference at the EH funclet; the function's own note says only the buffers' stack slots differ. Not re-read in full: it stays C++, so the port inherits nothing from it |
| `level_parse_shopkeeper` 0x4cc4d0 | likely, differs | yes, trace-only | the item loop read instruction by instruction: the name test, the sell / buy scans, `goto next`, the price kept in EAX from `item_types[type].value` into the sell path, the multiplayer `price * 0.1f` with the at-least-1 clamp, `0.7f` (0x58020c) otherwise, the count increments. No behavioural difference |
| `level_script_parse_table` 0x4cd5f0 | likely, differs | no (TextFile and File locals) | as level_parse_table: not re-read in full, stays C++ |
| `party_set_level` 0x4cec00 | likely, differs | yes, trace-only | the skill copy loop is the binary's rotated form (`inc eax` first, `[eax + ecx + 0x93]` into `[esi + eax + 0x613]`: skill[0..0x53]); `add_xp(xp, 1, 0)`; the round-robin `(j + 1) % num_progression` through `idiv`; +20 for species 0, +10 otherwise; the `jae` byte compare with 100. No behavioural difference |
| `script_action_walk_to` 0x4dc6e0 | likely, differs | yes, trace-only | the previous-action test, the path walk, both `ai_path_find` calls with their six arguments, the move-through flag 2, the walk flag, `add_move_to`, the goal's flag 0x20 (13 * g * 4 + 0x3b4), the path hand-over and the perception timer by end mode 2. No behavioural difference |
| `script_action_replace_armor` 0x4dce60 | likely, differs | yes, trace-only | the early outs (slot 8 / 6 tests on `item_types[arg0c]`, the `arg0c < 0` exit only when slot 7 is empty), had7 / had8 taken first, the save scan of slots 7 / 8. No behavioural difference |
| `script_build_avoid_spline` 0x4ddc60 | unsure, differs | yes, trace-only | **x87 order: a 64-bit difference, fixed (D27233).** See below |

**D27233 (round 6, ls_common, first numbered D27661 and renumbered at the merge; `MODERN_BUILD` only; commit 60892d7).** In
`script_build_avoid_spline` the binary keeps `m.rvec.x * 20` on the x87 stack (0x4dddab `fmul`, `fld st(0)`, then
0x4dde04 `fadd` and 0x4dde45 `fsub st, st(1)`) for `right_end.x` and `left_end.x`, and stores and reloads
`rz = m.rvec.z * 20`. The same for `ox = m.rvec.x * 0.1f` (0x4ddf52 `fsub st, st(1)` and 0x4ddf82 `fadd`, 0x4ddfb3 and
0x4ddfdc), while `oz` is stored (0x4ddf6f, 0x4ddfc9). VC6 on this source gives the same order (its `/FAsc` listing,
Observed). The 64-bit build rounded `rx` and `ox` to float first. Both products are exact in double (27 and 48
significant bits), and the x87's 53-bit sum rounded to float equals the double sum rounded to float, so the fix
computes the four x sums in double from the unrounded product. The VC6 code is unchanged (the strict sweep of both
units: 99 matched, 0 lost, Observed). It changes the plain 64-bit game only in the last bit of a guard spline's x
coordinates, and only when the rounding of the sum differs (Inferred). The function is called by action 30 (guard
spline); reach.md shows `script_build_avoid_spline` and `script_alloc_avoid_spline` never called in the round's runs
(the condition never held), so no scenario shows it yet.

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code):**
1. **`script_parse_objects`, `+No create` path: `trigger` is never written** and the first `+Action:` copies it with
   `strcpy` into the object's 32 bytes. That is a read of the stack (and a possible overrun of `so->trigger`). Settled
   to `""` in the Rust and in the C++ under `#if defined(RUST_LS_COMMON) || defined(SETTLE_UNINIT)`; counted
   (`+No create trigger settled`). The string is read only when `trigger_level != -1`, and the +No create path keeps
   -1, so the settle changes the saved object's bytes, not its behaviour (Inferred). **New never-written read for the
   settled reference build: one site, `script_internal.cpp` `script_parse_objects`.**
1b. **`script_object_spawn_at_navpoint` with a missing start navpoint** (np NULL or its name not found):
   `navpoint_get_position` fails and leaves `pos` and `orient` unwritten; the loop then copies them into every
   character whose start navpoint is the same (NULL) pointer, or `living_entity_create` reads `np->layer` (a crash for
   NULL). Found by the difftest (a random world with a missing navpoint name). Settled to zeros in the Rust and in the
   C++ under `RUST_LS_COMMON || SETTLE_UNINIT`; counted (`spawn navpoint missing (settled)`). **Second new site for
   the settled reference build.** Inferred: the retail tables name only navpoints that exist.
2. `level_find_player_starts` reads `level_player_starts[4]` after the plain-marker loop. In the 64-bit layout that is
   the 8 bytes at `level_info + 0x88`: `entry_point` and `num_layers`, read as a pointer (Observed in the clang x64
   assembly). Never NULL once entry_point >= 1, so the error never fires. The Rust makes the same 8-byte read
   (counted).
3. `party_set_level`: the round-robin never ends when points remain and no entry can take them (NOTES), and divides
   by zero when `num_progression` is 0. The Rust keeps both (its `%` by zero aborts, as the C++'s `idiv` faults;
   counted before).
4. Unbounded writes kept as raw address arithmetic on the C++'s arrays, counted when out of range:
   `cutscene_saved_equipment` (16), `lc_entries` (50; `lc_entry_add`), `level_triggers` (32), `level_shopkeepers` (15),
   `level_shop_items` (1000), `navpoints` (750), a script object's `actions` (54), `script_objects` (200).
5. Reads before an array, kept and counted: `item_types[-1]` (`replace_armor` with "(none)" while armour is worn;
   `script_party_remove_item` of an unknown name passes `&item_types[-1]`), `actions[-1]` (`script_object_receive_go`
   and `script_entry_jump_to_sequence` with `cur_action` -1).
6. `lc_find_by_hash`: strncpy(0x40) then strncat(0x40) into a 0x44-byte buffer can overrun. The names are short
   (script names and level object names under 32 characters), so it cannot (Inferred). The Rust formats into 0x84
   bytes and counts a name of 0x44 or more.
7. `script_alloc_avoid_spline` tests `target` (the handle), not `t` (the character): a missing target passes NULL
   to `script_build_avoid_spline` and crashes, in both (NOTES).
8. `script_guard_sees_player`'s `lobj_hit` is not cleared, but `lobj_raycast_all` writes `num_hits` first
   (`game/unnamed_lobj_raycast_0x4ae890.cpp`, Observed), and nothing else of it is read: not a never-written read.

**Step 4 (dual calls against the original): request to the lead.** Of the 7 non-matching functions, the 4 ported
ones change the world through callees the dual-call checker cannot undo (AI goals, item creation, avoid splines, the
TextFile position), so their state cannot be copied: struck for `level_parse_shopkeeper`, `party_set_level`,
`script_action_walk_to`, `script_action_replace_armor`. **Requested:** `script_build_avoid_spline` 0x4ddc60 (unsure,
float) if the checker can treat `avoid_spline_create` as the output (compare the `avoid_spline_def` it receives).
Save: one where action 30 runs, `ls_lpalaceint_sneak_frame` is a caller (reach.md): the palace sneak
(`writer-ls-lpalaceint-sneak` / `ls_temples-palace-sneak`). The VC6 dual call tests the VC6 code; D27233 is 64-bit
only and is not seen by it.

## How the units are reached, and identity of the hooks (Observed in the code, 2026-12-16)

- The public names stay: every ported function's C++ definition sits in a rename window (`#define name cpp_name`
  above its `// 0xADDR` comment, `#undef` after its body), so the calls inside the bodies, the `console_command`
  objects' `cmd_*` pointers, `level_scripts.cpp`, the level scripts and the rest of the game reach the glue.
- `script_play_cutscene` parks the level's frame hook and installs `script_cutscene_done`. `modern/repro.cpp`
  classifies the hook by comparing it with `script_cutscene_done` (`script_hook_code`), so the Rust stores the public
  C++ symbol (`rs_ls_common_cb_script_cutscene_done_ptr`), not a Rust function: the trace's `q` hash is unchanged.
- Calls into the three parsers left in C++ and into `level_scripts.cpp` (ls_core's) go by their C names.

## Save format

The units write no saved data directly: the lc entries' used bits, the doors' two-stage state, the level items and
the flags go through `savegame_state` (`two_stage_set` / `two_stage_get`, `level_item_has` / `level_item_add`,
`get_flag`, `get_visit_count`), which stays C++ (or ls_core's) and is called through shims with the same arguments.
`script_objects`, `level_triggers`, `lc_entries` and the other tables are rebuilt from the tables on every level load.

## The function ledger (120 address comments: 103 ported, 17 left in C++)

Classes: (a) reached beyond load in the round's reach survey (reach.md, Observed on the C++ build; the lead's runs of
those scenarios plain against `--rust` make them class (a) proper); (b) covered by the difftest with its mutant
caught; (c) unverified. Every ported function has a mutant in the difftest. `c` = compared in check mode, `t` =
trace-only.

| Function | Mode | Coverage | Function | Mode | Coverage |
|---|---|---|---|---|---|
| cmd_dont_load_fx | t | (b); (a) by `writer-ls-console` if it runs | script_npc_set_disabled | t | (a) |
| cmd_do_frame_callback | t | (b); (a) by `writer-ls-console` | script_object_is_type5 | c | (a) |
| cmd_eax_save_props | t | (b) (writes a file: no scenario) | script_object_receive_go | t | (a) |
| level_check_triggers | t | (a) | script_npc_send_go | t | (a) |
| level_trigger_point_left_of_line | c | (a) | script_object_goto_label | t | (a) levels48 |
| level_find_player_starts | c | (a) | script_npc_goto_label | t | (a) levels48 |
| script_place_party_at_starts | t | (b) (callers run, condition never held) | script_check_navpoint | c | (a) |
| level_script_restart | t | (b) (script editor only) | script_object_near_player | c | (a) |
| level_script_reload | t | (b) (script editor only) | script_player_near_navpoint | c | (a) |
| level_script_reparse | t | (a) | script_npc_near_player | c | (a) |
| level_parse_ambient | t | (a) | script_object_is_dead | c | (a) |
| level_parse_trigger | t | (a) | script_object_drop_loot | t | (b) |
| level_parse_shopkeeper | t | (a) | script_npc_is_dead | c | (a) |
| level_script_init | t | (a) | script_npc_drop_loot | t | (b) |
| level_script_frame | t | (a) | script_object_talk | t | (a) levels48 |
| level_ambient_sounds_frame | t | (a) | script_npc_talk | t | (a) levels48 |
| level_script_entries_frame | t | (a) | script_guard_sees_player | c | (a) levels48 |
| script_character_has_pending_goal | c | (a) | level_shopkeeper_find | c | (a) |
| level_script_leave | t | (a) | party_count_item_by_name | c | (a) |
| level_apply_pending_change | t | (a) | script_player_has_equipped | c | (b) (only ls_test calls it) |
| script_cutscene_done | t | (a) walk-masad | script_party_acquire_item | t | (a) |
| cmd_No_cutscenes | t | (b); (a) by `writer-ls-console` | script_party_gain_xp | t | (a) |
| script_play_cutscene | t | (a) | script_topic_toggle_by_item | t | (b) (caller never reached) |
| level_trigger_set_exit | c | (a) | script_topic_toggle_by_item_inv | t | (b) (caller never reached) |
| level_trigger_set_script_use | c | (a) | party_set_level | t | (a) levels48 |
| level_trigger_set_exit_by_refname | c | (a) | script_avoid_spline_find_free | c | (b) |
| level_trigger_set_script_use_by_refname | c | (a) | script_avoid_splines_reset | c | (a) |
| level_trigger_trip | c | (a) levels48 | script_avoid_spline_in_use | c | (b) |
| level_ambient_add | t | (a) | script_alloc_avoid_spline | t | (b) |
| level_ambient_remove | t | (a) | script_free_avoid_spline | t | (a) levels48 |
| level_ambient_find_at | c | (b) (script editor only) | str_copy_append_32 | c | (a) |
| lc_entry_add | c | (b) (script editor only) | filename_has_cscript_suffix | c | (b) (never called) |
| lc_entry_clear | c | (b) (script editor only) | script_object_spawn_at_navpoint | t | (a) |
| lc_entry_exists | c | (b) (script editor only) | script_parse_navpoint | t | (a) ai-machival-cast-point |
| lc_entry_mark_used | t | (b) (gametarget's Rust calls the C name; not measured) | script_parse_navpoints | t | (a) |
| lc_find_by_name | c | (b) (as above) | script_parse_objects | t | (a) |
| lc_find_by_hash | c | (b) (load only) | script_object_copy_from_template | t | (a) levels48 |
| script_object_resume | t | (a) | navpoint_find | c | (a) |
| script_object_find | c | (a) | navpoint_get_position | c | (a) |
| script_object_find_character | c | (a) | script_action_walk_to | t | (a) |
| script_object_say | t | (a) | script_action_wait_at | t | (a) |
| script_party_member_say | t | (b) (condition never held) | script_action_do_state | t | (b) (never called) |
| script_party_remove_item | t | (a) levels48 | script_action_play_action | t | (a) |
| script_eleh_strip_party_gear | t | (a) levels48 | script_action_die | t | (a) levels48 |
| script_object_set_disabled | t | (a) | script_action_goto | t | (a) |
| script_action_wander | t | (a) | script_action_follow | t | (a) |
| script_action_combat_mode | t | (a) | script_action_replace_weapon | t | (b) (load only) |
| script_action_replace_armor | t | (a) ai-machival-cast-point | script_entry_start | t | (a) |
| script_entry_advance | t | (a) | script_entry_check_done | t | (a) |
| script_object_near_player_dist | c | (a) | script_navpoint_near_player_dist | c | (a) |
| script_check_visit_count | c | (b) (never called) | script_entry_jump_to_sequence | t | (b) (load only) |
| script_build_avoid_spline | t | (b) (never called in the round's runs) | | | |

Counts (from reach.md, Observed on the C++ build): **74 class (a)** (reached beyond load in some scenario), **29 class
(b)** (never called, load only, script editor only, or a condition that never held: covered by the difftest only),
**none class (c)**: every ported function has a difftest test and a caught mutant (results below).

Left in C++ (17), with the reason:
- the static initialisers 0x4ca700 / 0x4ca710 (empty), 0x4ca720 / 0x4ca730 (`level_music_stop_timer`, a GameTimer
  constructor), 0x4ca740 / 0x4ca750 (empty), 0x4ca760 / 0x4ca770, 0x4ca850 / 0x4ca860, 0x4ca940 / 0x4ca950,
  0x4cce10 / 0x4cce20 (the four `console_command` objects): constructors, run before anything else;
- `level_items_parse_table` 0x4cb430 (a `TextFile` local), `level_parse_table` 0x4cb7b0 (`File` and `TextFile`),
  `level_script_parse_table` 0x4cd5f0 (`File` and `TextFile`): their destructors close the file (an EH frame). They
  call the ported `level_parse_ambient`, `level_parse_trigger`, `level_parse_shopkeeper`, `script_parse_navpoints`,
  `script_parse_objects` through the public names, so those run in Rust at every level load.

**Why only 37 compared.** The compared ones are the lookups and distance tests, and the setters whose writes are
listed in their snapshot (`level_triggers`, `lc_entries`, `level_info`, `script_avoid_splines`, the out-parameters,
the first 256 bytes of `string_buffer`). Everything that reaches the script state machine, AI goals, animations,
spawns, items, sound, effects, music, cutscenes, the savegame state, the TextFile position, the level change or the
level's own hooks is trace-only. `lc_entry_add` falls back to the C++ alone when it would append past 50 (outside the
snapshot). `navpoint_find`, `navpoint_get_position`, `script_object_find` and the two `*_near_player_dist` are hot
(reach.md: up to 3.5 million calls in the survey for `script_entry_check_done`, which is trace-only; 659,000 for
`script_navpoint_near_player_dist`); each compared call is two short loops, so they are not sampled (Inferred
affordable; the lead's check-mode run will show the cost).

## Traps found (Observed)

- **Float compares with a constant.** clang compiles `(c->pos - x).len_sq() > 100.0f` as the unrounded double sum
  against 100.00000381469727, and `dot < 0.71f` against 0.70999994874..., the rounding boundaries (LLVM folds
  `fcmp (fpext (fptrunc x)), C`). That is the same as rounding to float and comparing, so the Rust rounds and compares.
- **int times float:** `(int)(price * 0.1f)` is `cvtsi2sd` then `mulsd` with `(double)0.1f`: no float step for the int.
- **`len_sq() <= dist * dist`** keeps `dist * dist` in double; the rounded `len_sq` is compared as double.
- **PTR32:** `script_action::text` is `const char *__ptr32 __uptr` (4 bytes at +0x10 in the 64-bit layout). The Rust
  reads it zero-extended and stores the string pool's pointer truncated to 32 bits, as the C++ does. The difftest
  links at image base 0x400000, as link-build does, so its static strings fit.
- **Raw pointers into Rust locals.** A first version wrote the avoid-spline segment's ends through the locals while
  the segment held pointers to them; rustc warned the writes were dead (the optimiser may drop them). The ends are now
  written only through the pointers.
- **`conversation_save_info::level_cap`** is at +0x10 in the 64-bit layout, while the table's stride stays four
  pointers (32 bytes).
- **`script_play_cutscene`** must store the public `script_cutscene_done` (above).

## Check results

| Run | Result |
|---|---|
| `cargo build --release` (the crate) | no error, no warning in ls_common |
| `cargo test --release` | **158 passed** (5 new: len_sq, len, the buy prices, the D27233 x sum) |
| `--rust` link build (final, 08:10) | **unresolved 0; multiply defined 0** |
| `--rust-check` link build (final, 08:10) | **unresolved 0; multiply defined 0** |
| plain x64 (08:03), `--config fixed` (VC6, 07:58) | unresolved 0; multiply defined 0 |
| strict sweep of both units (after D27233, after the windows and the settles) | 99 matched there, 99 now, **0 lost** |
| difftest `node tools/rust-ls_common-difftest.mjs --cases 103000 --seed 1 / 2` | **0 differences** in 103,000 cases each (1,000 per function per seed) |
| mutants | **103 of 103 caught**: 83 in the first `--mutate all`; one of them (`level_ambient_remove`: removing the count decrement makes `level_script_leave`'s remove-until-empty loop endless) hung until stopped, and a hang counts as caught (the driver now stops a mutant run after 60 s and says "timed out ... caught"); `script_object_find`'s `return -2` crashes the test (callers index `script_objects[-2]`), counted as caught; 18 were not caught at first, because six mocks had the wrong signature and fell to argument-less stubs (`print_to_console`, `camera_reset_to_player`, `party_inventory_remove`, `walk_to_point`, `play_move`, `set_ai_active` and others), the string output of `str_copy_append_32` was not compared, the NPC-name arguments rarely named a script object, and five mutants changed only an equality edge; after those fixes all 20 rerun ones were caught (Observed 08:51-08:57) |

**What the difftest does** (`src/rust/pathfinding/src/ls_common/difftest.cpp`, `tests.inc`, `pub.inc`; driver
`tools/rust-ls_common-difftest.mjs`): a random fake world per case (8 characters, a party, 14 navpoints and 4 cutscene
ones, 6 script objects with 8 random actions each, triggers, lc entries, ambients, effects, shopkeepers, item types,
avoid splines, doors, the hooks set to logging functions), then one ported function with random arguments on the C++
body, the world restored, the same on the Rust export. Compared: the ordered log of every mocked call with its
arguments (floats by bits), the result and out-values, and the world and 50 globals byte for byte. Two artefacts of the
test are normalised before the compare, both documented as not behaviour: an empty name or script may be the C++'s
`""` literal or the Rust's (another address, the same string), and the parked frame hook is the glue's own
`script_cutscene_done` (renamed in the test; in the game both are the one public symbol). The test keeps its worlds
inside the original's preconditions where the original would crash too: actions always have a navpoint, jumps go
forward (no goto loop), party handles are valid, `cur_character` is set (except in the tests of the functions that test
it), the three parsers left in C++ fail to open their file. Limits: mocks answer from a stream, so a world the mocks
cannot produce is not covered (Inferred); 3,100 of 103,000 cases still reach a stub (`character_instance::process` and
the fog / EAX calls of the C++ parsers: named, not argument-checked).

## Code lines (non-blank, not a `//` comment; Observed)

| Item | Code / total lines |
|---|---|
| The C++ units (before the windows) | 1,805 + 1,363 |
| `ls_common.rs` (root, maths, tests) | 80 / 128 |
| `ls_common/defs.rs` (counters, offsets, globals, shim declarations) | 818 / 886 |
| `ls_common/common.rs` | 1,721 / 1,822 |
| `ls_common/internal.rs` | 1,258 / 1,319 |
| Glue `modern/rust_ls_common.cpp` (170 shims, forwarders, check wrappers, report) | 1,180 / 1,332 |
| `engine/rust/ls_common_rust.h` | 318 / 343 |
| The difftest (`difftest.cpp`, `pub.inc`, `tests.inc`, `difftest_root.rs`, the .mjs) | about 1,450 |

## What the lead must run

- Builds: `--rust` and `--rust-check` (both done here), plain x64 and `--config fixed` (D27233 touches
  script_internal.cpp; the windows are under `RUST_LS_COMMON` only).
- **Scenarios with `#ini Debug StateTraceScripts=1`, plain against `--rust` and the settled reference build:** every
  level scenario reaches the machinery (reach.md: levels48, characters-levels, camera-modes, vecquat-worldmap,
  walk-masad, khosani-rooms, the writer's `writer-ls-*`). `writer-ls-console` reaches the three bool commands.
  `ai-machival-cast-point` reaches `script_parse_navpoint` and `replace_armor`; levels48 reaches the triggers'
  `level_trigger_trip`, `party_set_level`, the guard view test.
- Check mode: `[Debug] ExperimentalLog=1`, the `rust ls_common:` lines; expected 0 `differs`. The events line names
  the counted out-of-range cases (expected: `player_starts[4] read` on levels with plain markers; no others).
- **Settled reference build:** two new sites, both already under `SETTLE_UNINIT` in `script_internal.cpp`:
  script_parse_objects' `trigger` and script_object_spawn_at_navpoint's `pos` / `orient`.
- Shared change requested (docs are the lead's): a docs/tools.md row for `tools/rust-ls_common-difftest.mjs` (with its
  60 s mutant limit: a timeout counts as caught).

## Open risks

- Not run in the game (Observed: the brief forbids it).
- The trace-only functions are compared only on the difftest's mocks and, in the game, by the state trace; the trace
  hashes script objects' action lists, triggers and exits, not every field the functions write (scripts-check.md).
- D27233 changes plain 64-bit behaviour in a function no scenario reaches yet.
- ls_core ports `level_scripts.cpp` at the same time; the two modules call each other only by C names.
