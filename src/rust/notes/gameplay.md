# gameplay: round 4 notes (2026-12-15)

Module `gameplay`: the units `src/decomp/game/gameplay.cpp` (Sum.exe 0x437660-0x43a32f: the cheat console commands,
the level load and unload, game state 4's enter and leave, party control, the loading screen, the help screen of state
5) and `src/decomp/game/unnamed_experience_0x489930.cpp` (0x489930-0x489c3f: experience.tbl and the level-up queries).
39 + 8 compiled functions after the static initialisers; 42 ported, 5 left in C++. About 900 code lines ported
(non-blank, not a `//` comment, inside the rename windows: 824 + 76).

Files: `src/rust/pathfinding/src/gameplay.rs` (the Rust), `src/decomp/modern/rust_gameplay.cpp` (the glue),
`src/decomp/include/engine/rust/gameplay_rust.h` (layout asserts, declarations), the rename windows in both units,
the difftest (`tools/rust-gameplay-difftest.mjs`, `src/rust/pathfinding/src/gameplay/{difftest.cpp,difftest_root.rs}`).
No scenario of this module's own: the round-4 scenario writer's `writer-gameplay-console`, `writer-gameplay-join` and
`writer-help-state` reach the functions nothing else reaches (below), and ran on plain (game agent, 2026-12-15 07:02).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; fast-forward to f1be97c) | 06:34 |
| End of the pre-port check (not read from a clock; before the next `date`) | before 06:47 |
| Rename windows committed; strict sweep of both units: 44 match, 0 lost | 06:47 |
| `--config fixed` (VC6) and plain x64 links: unresolved 0, multiply defined 0 | 06:48, 06:51 |
| First build of the Rust (cargo, the game library) | 06:56 |
| Difftest: 0 differences in 100,000 and 300,000 cases | 07:10 |
| `--mutate all`: 41 of 42 caught (the xp_level_up_gains mutant was equivalent: `3.0f > gain` to `4.0f > gain` still sets 3.0) | 07:13 |
| `--rust` link (unresolved 0; multiply defined 0) | 07:16 |
| `--rust-check` link (unresolved 0; multiply defined 0) | 07:22 |
| New xp_level_up_gains mutant (`gain = 3.0f` to `4.0f`): caught (47 differences in 2,381 calls); difftest again 0 in 100,000 | 07:19 |
| `--rust` relinked with the final glue (2 units compiled; unresolved 0; multiply defined 0) | 07:23 |
| End | 07:25 |

## Pre-port check (rust-port.md "Before porting a module", steps 1-5)

1. **Open functions (Observed, 2026-12-15).** Strict sweep of the two units before any change: 44 match, 3 differ, 0
   lost. The three that do not byte-match are the three `likely` ones (the fourth `likely`, `init_screen_rects_609fc0`,
   is a static initialiser, not ported):
   - `state_game_enter` 0x438130 (distance 29);
   - `state_game_frame` 0x438f30 (distance 92, the EH frame of its profile_label scopes);
   - `xp_level_up_gains` 0x489ac0 (distance 2).
   No `unsure` tag in either unit.
2. **Read against the disassembly** (`node tools/asm.mjs fn`, `tools/vc6-compare.mjs --score`; Observed):
   - `state_game_enter`: the switch's index table 0x438560 sends previous states 2 and 14 to the new-game case
     (`new_game = 1`, ai_groups_reset, party_inventory_clear, level_time = 0), 5 and 6 to the return, the rest to
     `new_game = 0` (bytes `00 02 02 01 01 02 ... 02 00` read from Sum.exe). The call order, the constants (0x98961c,
     0x64, 0x13880, 0x18, 4), `party_inventory_count <= 0` (`jg`), `and word [esi+0x5c], 0xfffe` and the game_flags
     update `& ~0x40000 | 0x200` all as the source. The difference is the layout of the two failure tails.
   - `state_game_frame`: the screens that skip world_mouse_frame (4, 9, 13, 20), the fx_frame arguments, the shake
     `shake * camera_view_orient` (matrix3::multiply with the shake matrix as `this`) and `game_flags & 0xa0` as the
     source. Not ported (below).
   - `xp_level_up_gains`: the only float expression is `frand() * value + 1.0` (`fimul`, `fadd`), floor, `_ftol`, the
     clamp to 3.0 (`fcomp`, `test ah, 0x41`); the HP sum `fadd`/`fstp` into the float, the AP sum `fild` + `fadd`,
     `_ftol` to the short. The distance 2 is load scheduling. Nothing behavioural.
   - The x87 order: no expression of more than one float operation besides these. The clang x64 assembly of
     `xp_level_up_gains`, `LoadingScreenDraw` and `party_teleport_to` was read for the port (Traps).
3. **Undefined behaviour of the original (Inferred from the code; none fixed):**
   - `cmd_character` without an argument: `name[strlen(name) - 1] = 0` writes the byte before the buffer. The Rust's
     stack frame is not the C++'s, so the Rust skips that write and counts it (`C_EV_NAME_UNDERRUN`, slot 42 of the
     counters, not in the report's function lines). The writer's `writer-gameplay-character` (2026-12-15) also found
     that `character Joseph` crashes every build: `party_leader->create(&pos, &orient, NULL, true)` reaches
     Character::set_name's strcpy from NULL (game agent, Observed in the 64-bit build; Inferred for the original).
   - Unbounded indexes, kept (wrapping pointer arithmetic in the Rust, same addresses): `xp_level_table[level]` for a
     negative level (xp_for_level, xp_level_up_gains after a 16-bit wrap of `++*level`), `groups[species]`,
     `loading_bar_pos/size[resolution_index]`, `help_page_draw_funcs[state_help_page]`, `c->skill[progression[i].skill]`,
     `lobjs[set->indices[j]]`.
   - Unchecked pointers, dereferenced the same way: `living_from_handle`'s result in party_level_reset's town loop
     and for an object of type 7, `mp->object->handle` in state_game_enter, `p->handle` before the NULL test in
     level_spawn_party, `mp_local_player->object`, `party_leader`, `cur_character`.
   - `xp_for_level(level)` with `level` near INT_MAX: the C++ loop `for (i = 20; i <= level; i++)` does not end (a
     signed overflow); the Rust stops at INT_MAX. Not reachable (levels are at most 75).
   - `level_script_read_town_characters` leaves `num_models` unwritten when the file does not open; party_level_reset
     never reads it (the Rust's local is 0).
4. **Step 4 (dual calls against the original): a request to the lead, one function.** `xp_level_up_gains` 0x489ac0
   (kind `v`), the only open function that is ported and dual-callable: it reads `xp_level_table` (.bss) and writes
   through its five pointers into the Character record (the character pool, Sum.exe .bss) and draws two `frand`
   (the rand state is copied). It runs on a level-up only: 8 calls over the round-3 scenarios, in
   `gametarget-lab-interact` and `khosani-rooms` (save `testsaves/playthrough/pt-11-khosani-lab-arrival.sav`), or
   `writer-gameplay-console` (pt-08, `add_xp 20000`). Struck for the other two open functions: `state_game_enter`
   loads the level (files, heap: the checker must not run it, docs/tools.md) and `state_game_frame` is the whole frame
   and stays C++. The byte-matching functions need no dual call (their bytes are the original's).
5. **No C++ fix, so no `D` number.** The strict sweep of both units after the windows: 44 match, 0 lost (Observed,
   06:47).

## What stays C++ (and why)

The module brief: functions that own the frame, load levels or touch the host stay C++ if porting them would change
the order of calls. A port through shims keeps the order: every external call is made by the Rust in the C++'s order
with the C++'s arguments, which the difftest's ordered call log checks function by function. So the frame-near
functions were ported where nothing else stood in the way:
- `state_game_enter`, `state_game_leave`, `level_load_files`, `level_unload`, `LoadingScreenDraw` (a whole frame: the
  flip, FrameDone, sound, the network), `loading_screen_load_bitmap`, `level_load_report` and the help state's
  enter / frame / leave: ported, trace-only. The callbacks they hand out stay the public C++ names
  (`LoadingScreenDraw` to progress_set_callback, `state_help_key_handler` to ui_poll_and_process,
  `help_page_draw_funcs`), so the game calls them through the glue as before.

Left in C++, each for a reason the brief names:
- `experience_parse_table` 0x489930 and `level_script_read_town_characters` 0x437a40: a `TextFile` local, whose
  destructor closes the file (destructor local).
- `level_load` 0x438570: a `File` local (destructor local); it also holds the fixed build's `exp_level_loaded` hook.
- `state_game_frame` 0x438f30: owns the frame; the original's EH frame for its profile_label scopes (destructor
  locals) and a guarded function-local static (`listener_velocity`).
- `game_render_frame` 0x438dc0: renders the frame; a guarded function-local static `GameTimer` whose destructor is
  registered with atexit (a constructor / destructor).
- The static initialisers (the console_command constructors, `game_camera`, `gameplay_help_window`,
  `loading_bar_corners`) and the units' data.

## How it is ported

- Each `rs_gameplay_<name>` export behaves as the 64-bit clang build's `<name>`; calls between the ported functions
  are plain Rust calls, counted (a nested call counts as the C++'s public call would).
- Calls out of the units go through the shims `rs_gameplay_cb_*` of the glue (about 145 of them, one per call the C++
  bodies make, with the same arguments; a `gr::Mode` argument, a struct passed by value, is read from its global
  inside the shim). sprintf, strcat, strlen and _stricmp are called in the C runtime directly; the units' one
  printf ("Releasing from mark!") is a shim.
- The data stays C++'s, reached by name: the units' globals, `game_flags`, the console globals, the party lists,
  `level_info` (`level_filename` and `level_script_name` are macros into it: offsets 0 and 0x20, `session_time` 0x60),
  `level_s3d` (num_lobjs / lobjs / the vis sets are macros into it), `level_layer_ground`, `game_camera`,
  `xp_level_table`, `localize_strings` (Rust-owned since round 2 under the C name). Records through byte offsets,
  asserted in `gameplay_rust.h` (Character, obj, Player, skill_progression, mp_player, lobj, s3d_vis_set, s3d_level,
  camera, item_info / ItemType, level_script_info, level_info_block, xp_level).
- The `FIXED_BUILD` / `EXPERIMENTAL_BUILD` branches: the only one in the ported code is none (the units' one
  `FIXED_BUILD` line, `exp_level_loaded`, is in level_load, which stays C++). No runtime `[Fixes]` switch.

## Traps (Observed in the clang x64 assembly, 2026-12-15)

- `xp_level_up_gains`: `++*level` is a 16-bit `incw`-like add stored back, the index the sign-extended short capped at
  20. The random gain: `cvtss2sd` of frand, `cvtsi2sd` of the byte, `mulsd`, `addsd 1.0`, `floor`, `cvttsd2si`; the
  clamp is the integer compare `cmpl $2` (`3.0f > (float)i` is `i <= 2`), the HP add a single `addss`. The AP: the
  gain's `cvtsi2ss`, then `(double)*max_ap + (double)gain`, `cvttsd2si`, a 16-bit store; the fixed gain a 16-bit add.
  The Rust: `maths::random_gain`, `cvtt(...) as i16`, `wrapping_add`.
- `LoadingScreenDraw`: `done = (float)((double)(float)step / steps)`, and `if (done >= 1.0f) done = 1.0f` became a
  compare of the unrounded double quotient with 0x3feffffff0000000 (1 - 2^-25, the rounding midpoint below 1):
  equivalent, NaN (0 / 0 steps) included, which goes on to `cvttsd2si` = INT_MIN. The Rust rounds first and compares
  (`maths::bar_fraction`, host-tested).
- `party_teleport_to`'s `p.x += 0.75f` is one `addss` (a float add; double-then-round gives the same).
- Character is `MODERN_FINAL`: `cur_character->deinit()` is a direct call of Character::deinit, `o->deinit()` on an
  `obj *` a virtual one (two shims).
- The bools are bytes 0 / 1; `X ^= 1` the xor of the byte; `combat_mode == on` a byte compare.

## Check mode

`RUST_GAMEPLAY` changes no C++ behaviour: the windows only rename the definitions, and the C++ bodies are unchanged.
The one Rust-side difference from the C++ is the skipped `name[-1]` write of cmd_character with an empty argument,
counted (`C_EV_NAME_UNDERRUN`) and reported on the module's total line ("cmd_character name[-1] writes skipped").


6 functions are compared (Rust first, outermost call only), 36 are trace-only:
- **compared:** `xp_for_level`, `xp_level_reached`, `xp_level_skill_cap`, `xp_max_level` (pure: by result);
  `xp_level_up_gains` (snapshot: its five out-values, and the rand state for the two frand draws);
  `gameplay_update_cursor` (snapshot: `cursor_type`, the only thing it writes; its callees interface_mouse_over_panel,
  interface_get_screen and hover_tint_active are hit tests and reads: Observed in their source, 2026-12-15, every
  `*_mouse_in_panel` of interface_mouse_over_panel's switch (screens 1-22: `return true` or point_in_rect on a button),
  tutorial_is_active / tutorial_mouse_in_panel (`tutorial_current != 0`) and hud_mouse_in_panel (a loop of tests over
  hud_buttons); hover_tint_active reads two pointers, interface_get_screen one int). The hottest:
  `gameplay_update_cursor` once per frame (343,922 calls over the reach runs), with a 4-byte snapshot: no sampling.
- **trace-only:** the 9 console commands (process_command consumes the console's arguments; the joins add members),
  the level and state functions (the level load and unload, the object and party lists, the AI, the camera, the
  interface, sound), party control (AI goals, sounds, the leader change), the loading screen and the help screen (the
  screen, a whole frame), the two experience parsers (the TextFile's parse position).
- **Nesting:** the compared functions call no other module's code that writes (frand only, whose state is in the
  snapshot). Callers in other modules: `xp_level_skill_cap` and `xp_level_reached` / `xp_for_level` are called from
  player.cpp (round 3, `player`: its compared `skill_unlocked` does not call them; `Player::create` /
  `init_from_character` are trace-only) and living_entity.cpp (not ported). A pure function nested in another
  module's snapshot writes nothing.

## The function ledger and coverage

Coverage classes as in `coverage.md`: (a) reached in a repeatable scenario (reach.md of round 4, 56 runs on the C++
coverage build, or a writer scenario the game agent ran), the lead to run it plain against `--rust`; (b) the difftest
with a per-function mutant caught; (c) unverified. Every function is (b) (Observed, below); "(a) pending" means a
scenario reaches it and the lead's `--rust` run is still to come.

| # | Function | Port | Reach (round-4 reach.md; writer scenarios) | Class |
|---|---|---|---|---|
| 0 | cmd_full_party | trace-only | writer-gameplay-console | (b); (a) pending |
| 1 | cmd_dump_sound_usage | trace-only | writer-gameplay-console | (b); (a) pending |
| 2 | cmd_add_xp | trace-only | writer-gameplay-console | (b); (a) pending |
| 3 | loading_screen_load_bitmap | trace-only | 4 scenarios (66) | (b); (a) pending |
| 4 | LoadingScreenDraw | trace-only | 4 scenarios (2,296) | (b); (a) pending |
| 5 | level_load_report | trace-only | 4 scenarios (66) | (b); (a) pending |
| 6 | level_unload | trace-only | 4 scenarios (66) | (b); (a) pending |
| 7 | party_level_reset | trace-only | 4 scenarios (66) | (b); (a) pending |
| 8 | cmd_Give_all_items | trace-only | writer-gameplay-console | (b); (a) pending |
| 9 | state_game_enter | trace-only | 4 scenarios (66) | (b); (a) pending |
| 10 | level_load_files | trace-only | 4 scenarios (66) | (b); (a) pending |
| 11 | level_load_layers | trace-only | 4 scenarios (66) | (b); (a) pending |
| 12 | level_restore_doors | trace-only | 4 scenarios (66) | (b); (a) pending |
| 13 | level_spawn_party | trace-only | 4 scenarios (66) | (b); (a) pending |
| 14 | state_game_leave | trace-only | 4 scenarios (66) | (b); (a) pending |
| 15 | gameplay_update_cursor | check | 55 scenarios (343,922) | (b); (a) pending |
| 16 | party_check_all_dead | trace-only | 55 scenarios (343,922) | (b); (a) pending |
| 17 | camera_reset_to_player | trace-only | 12 scenarios (43) | (b); (a) pending |
| 18 | combat_mode_set | trace-only | 38 scenarios (906) | (b); (a) pending |
| 19 | party_toggle_hold | trace-only | stealth-skills (2) | (b); (a) pending |
| 20 | party_select_member | trace-only | 7 scenarios (9) | (b); (a) pending |
| 21 | party_teleport_to | trace-only | 9 scenarios (32) | (b); (a) pending |
| 22 | items_reset_for_new_game | trace-only | load / exit only (55) | (b); (a) pending (at load) |
| 23 | cmd_render_3d_obstacles | trace-only | writer-gameplay-console | (b); (a) pending |
| 24 | cmd_character | trace-only | **none**: writer-gameplay-character crashes every build (above) | (b) |
| 25 | party_member_join | trace-only | writer-gameplay-join, writer-gameplay-console | (b); (a) pending |
| 26 | cmd_flece | trace-only | writer-gameplay-join, writer-gameplay-console | (b); (a) pending |
| 27 | cmd_jekhar | trace-only | writer-gameplay-join | (b); (a) pending |
| 28 | cmd_rosalind | trace-only | writer-gameplay-console | (b); (a) pending |
| 29 | help_controls_window_draw | trace-only | writer-help-state (a harness `calli` into state 5; nothing in the game enters it) | (b); (a) pending |
| 30 | help_draw_page | trace-only | writer-help-state | (b); (a) pending |
| 31 | state_help_key_handler | trace-only | writer-help-state | (b); (a) pending |
| 32 | state_help_enter | trace-only | writer-help-state | (b); (a) pending |
| 33 | state_help_frame | trace-only | writer-help-state | (b); (a) pending |
| 34 | state_help_leave | trace-only | writer-help-state | (b); (a) pending |
| 35 | experience_parse_level | trace-only | load / exit only (1,155) | (b); (a) pending (at load) |
| 36 | experience_parse_stat_gain | trace-only | load / exit only (9,240) | (b); (a) pending (at load) |
| 37 | xp_for_level | check | 3 scenarios beyond load (5,027) | (b); (a) pending |
| 38 | xp_level_reached | check | 16 scenarios (84) | (b); (a) pending |
| 39 | xp_level_up_gains | check | gametarget-lab-interact, khosani-rooms (8); writer-gameplay-console | (b); (a) pending |
| 40 | xp_level_skill_cap | check | 26 scenarios (332) | (b); (a) pending |
| 41 | xp_max_level | check | 16 scenarios (76) | (b); (a) pending |

Counts: 42 ported (6 check mode, 36 trace-only); 5 left in C++ (experience_parse_table,
level_script_read_town_characters, level_load, state_game_frame, game_render_frame) plus the static initialisers;
class (c): none. The writer's three scenarios are on the game agent's branch (`worktree-agent-af620eb41cc058bf0`), not
on this one. "(at load)": the function runs only while a save loads, before the state trace has anything to compare
in most scenarios (Inferred); its `--rust` test is the load reaching the same first traced frame.

## The difftest

`node tools/rust-gameplay-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME|all]` (built like the player
difftest; the report is on stderr, the units' printf goes to NUL; `GP_DIFFTEST_TRACE=1` names each case,
`GP_DIFFTEST_ONLY=<name>` runs one function). One function per case, round robin over the 42. Random worlds in one
arena (copied whole for the restore): eight fake characters (a fake vtable for obj::deinit, which unlinks the object
so the leaving-game loop ends), two plain objects, the active object list in random order, five Player records spread
over the party and the other list (handles that map to no character for the functions that test for NULL), skill
progressions, multiplayer records, up to 12 level objects with door flags and layer bytes, up to 6 vis sets named
`$layer01`, `$LAYER02`, ..., `other`, level names `masad` / `MASAD` / `worldmap1` / ..., random game_flags (single,
multi, both, none; solo mode, conversation, escape cutscene, party dead), console globals, loading-bar indexes, the
xp table, the camera. About 160 mocks log every call into other code with its arguments (strings by content, out-pointers
to locals not at all) and return the next value of a per-case stream; the C++ that stays in the units
(level_load, level_script_read_town_characters) runs for real on both sides over the mocks (TextFile, File, the
level loaders). Compared per case: the return value, the ordered call log, the arena and 74 globals.
Functions nothing defines are generated stubs that log `STUB <name>`; none was reached (Observed).

Results (Observed 2026-12-15): 0 differences in 100,000 cases (seed 1) and 300,000 (seed 7, 11 s; 7,142 calls of each
function). `--mutate all` (20,000 cases each, about 476 calls of each function): 42 of 42 caught (the first xp_level_up_gains
mutant was equivalent and was replaced; the new one: 47 differences in 2,381 calls at 100,000 cases). The thinnest:
cmd_Give_all_items 28 differences in 476 calls, state_help_key_handler 34, cmd_full_party 37, cmd_dump_sound_usage 56,
gameplay_update_cursor 62.

Not covered by the difftest: `cmd_character` with an empty name (the C++ reference would write its own stack:
`name[-1]`); the 16-bit wrap of `++*level` at 32767 (the index -32768 would read far before the table and fault in the
test; the Rust's `wrapping_add` and sign extension are as the assembly); `xp_for_level` near INT_MAX.

## What the lead must run

- Out of game (done here, Observed): `node tools/rust-gameplay-difftest.mjs` (0 differences), `--mutate all`.
- In the game: the reach scenarios plain against `--rust` and `--rust-check` (all 55 reach this module: the state
  enter at load, gameplay_update_cursor and party_check_all_dead every frame), and the writer's
  `writer-gameplay-console`, `writer-gameplay-join`, `writer-help-state` (on the game agent's branch). Look for
  `rust gameplay: ... differs` lines in the `--rust-check` logs; expected NOT CALLED (Rust side, `--rust`): the
  functions no scenario reaches beyond the list above, `cmd_character`.
- The dual call of step 4 (`xp_level_up_gains` 0x489ac0 `v`, save pt-08 with `writer-gameplay-console`'s add_xp, or
  pt-11).
- Shared files this agent may not edit: `tools/rust-gameplay-difftest.mjs` belongs in `docs/tools.md`; the module's
  section in docs/future/rust-port.md.

## Open

- The six check-mode wrappers (and the trace-only ones) have never run: there is no `--check-glue` mode in this
  difftest and no game run here. Their first run is the lead's `--rust-check` scenarios (Unknown until then).

- `cmd_character` crashes every build on any argument that names a character (Player::create with a NULL name,
  found by the writer's scenario); Unknown whether the original does (Inferred: the same strcpy). Not a port issue;
  not in game-bugs.md (not confirmed in the original).
- The `name[-1]` write (empty argument) is skipped in the Rust and counted (`C_EV_NAME_UNDERRUN`, printed on the
  report's total line when nonzero).
