# ls_core: the level-script machinery, part 1 (round 6, 2026-12-16)

**Summary (2026-12-16):** `game/level_scripts.cpp` (Sum.exe 0x4ceec0-0x4d6651: the savegame object, events.tbl and
the automap tables, the game stage command, the savegame / loadgame commands, the level table, the level-script
selection and helpers, the quests and the door commands) is in Rust as `src/rust/pathfinding/src/ls_core.rs`, behind
`--rust` / `--rust-check` (`RUST_LS_CORE`). The unit has 161 address comments: 124 functions with code (the sweep's
entries) and 37 for the compiler-generated initialiser and atexit helpers and the level script table (data definitions, not ported). Of the 124, 113 are
ported and 11 stay C++ (a constructor and ten functions with `File` / `TextFile` locals, i.e. EH frames). The reach
survey's count of 127 for the unit includes three inline helpers. The pre-port check found no
behavioural error in the C++, so there is no C++ fix commit. Check mode compares 73 functions; 40 are trace-only.

Results (Observed, 2026-12-16): `--rust` and `--rust-check` link with unresolved 0; the strict sweep of the unit shows 0
lost; the difftest found 0 differences in 300,000 cases over 76 functions and caught 76 of 76 mutants; the new
scenario `ls_core-save-load` repeats on plain and reaches 83 of the unit's 127 functions. Nothing was run in the game
by this agent (the brief); check mode in the game and plain against `--rust` are the lead's runs.

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (brief read) | 06:44 |
| End of the pre-port check (15 non-matching functions read against the disassembly) | about 07:00 |
| Rust written; first `cargo build` clean | 07:07 |
| First link build (`--rust`, through the lock) | queued 07:13; failed on one shim's argument type (`game_change_level`'s `void *`) |
| `--rust` links (unresolved 0, multiply defined 0, `.addr` written) | 07:35 |
| `--rust-check`, `--config fixed` (VC6), plain x64: unresolved 0, multiply defined 0; strict sweep of the unit 0 lost | 07:50 to 08:05 |
| The scenario `ls_core-save-load` run by the game agent (repeats; 83 of the unit's 127 functions reached) | 07:47 |
| Difftest: the fake world's own faults found and fixed (below); final runs | 07:35 to about 08:35 |

Most of the wall time after 07:15 was the build lock's queue (6 to 13 minutes per job, Observed in the lock log).

## Pre-port check (rust-port.md "Before porting a module")

**Open functions (Observed, 2026-12-16):** 15 do not byte-match (`vc6-matches.txt` `differs`), all tagged `likely`:
0x4d0030 get_int, 0x4d02d0 init_conversation_slot, 0x4d05f0 get_speaker_bit, 0x4d06e0 set_speaker_bit,
0x4d0870 get_topic_bit, 0x4d09e0 set_topic_bit, 0x4d0e20 two_stage_set, 0x4d1110 two_stage_get, 0x4d16a0
hot_button_set, 0x4d2370 write_item_objects, 0x4d2b70 read_items, 0x4d34e0 read_two_stage, 0x4d5720
level_add_navpoint, 0x4d5990 conversation_execute_action, 0x4d63b0 level_format_display_name. Also `likely`:
0x4d5140 init_level_table (a static initialiser: data, not ported). `unsure`: 0x4d5030, an empty dynamic initialiser
with no code written for it. The other 109 byte-match.

**Read against the disassembly (`tools/asm.mjs fn`, Observed):** each of the 15, for constants, compare kinds,
branch structure, offsets, call targets and argument order, and the x87 order where there is float code:
- **init_conversation_slot:** the argument slots of all four bit calls mapped from the stack: get_speaker_bit(level,
  i, name, kind), set_speaker_bit(level, slot, name, kind, bit != 0, 0), get_topic_bit(level, i, ...) and
  set_topic_bit(level, **i**, ...) (the dead `speakers` slot holds i: D17002, as the C++ has it). The topic flag bits
  of the jump table 0x4d0574 are 1, 8, 0x20 and the greeting store at speaker +0x18: as the C++.
- **get / set_speaker_bit, get / set_topic_bit:** the offsets (`(nt + 2 ns) * 4 + 4`; `and al, -8` masks only the low
  byte of `ns + 7`, which is the same as `& ~7`), the propagation loops' argument orders, the `_m1` test: as the C++.
- **two_stage_set:** the container path with an existing entry stores `open ? 1 : locked` with `locked` zeroed first
  through the argument slot during the `printf` (the stack offsets read with the pushed argument counted), so the
  C++'s `(open ? true : locked)` is right. The door path, the new entries and the 0x79 bound: as the C++. Signed
  `/ 8` and `% 8` (cdq / `and 0x80000007`) on the bit number: the Rust uses i32 `/` and `%`, which truncate the same.
- **two_stage_get, read_two_stage:** the same search; the door loop compares `lobjs[door->lobj_index].name`; the
  length test is unsigned (`jae`) and made twice.
- **hot_button_set:** the other buttons are compared with the raw `kind` (zero-extended byte against the int), the
  set path stores `kind != 0`: as the C++.
- **read_items:** the rename hashes are computed after the saved hash is read; flags bit 0 set or cleared.
- **conversation_execute_action:** the jump table 0x4d5dec read from Sum.exe: kinds 0-12 go where the C++'s cases go
  (0 hook, 1 xp, 2 skill points, 3 gold, 4 / 5 items, 6 set flag, 7-12 topic availability); get_flag(value, flag).
- **write_item_objects:** `fld lock; fmul 100.0f; _ftol`, one operation, truncated; the 64-bit C++ computes it in
  double and truncates (cvttsd2si), and so does the Rust.
- **level_add_navpoint:** the hit point: the binary keeps `dir.x * t` on the x87 stack and stores `dir.y * t` and
  `dir.z * t` as floats; the 64-bit C++ rounds all three products (the inline vector3 operators). `dir` is
  (0, -1000, 0), so `dir.x * t` and `dir.z * t` are 0 and the difference cannot show (Inferred). The Rust follows
  the 64-bit C++.
- get_int, level_format_display_name: register allocation and block order only.

**No behavioural difference, so no C++ fix.**

**Undefined behaviour of the original (Observed in the code), and what the Rust builds do:**
1. `cmd_door_open` / `cmd_door_close` / `cmd_door_toggle`: `door_find_by_name`'s result is not tested, so an unknown
   name passes an unwritten `lobj *`. **Settled:** under `RUST_LS_CORE || SETTLE_UNINIT` the C++ starts it at NULL,
   and the Rust passes NULL (counted: event `unknown doors`). The game then fails in `door_set_open` / `door_set_closed`
   / `door_toggle_state` on both sides (Inferred). This is one of the unit's two new never-written reads (item 8 is the other), for step 0.3's
   reference build (`SETTLE_UNINIT`). Console commands only.
2. `name_hash_nocase`: a name of 128 characters or more overruns the C++'s 0x80-byte copy. The Rust hashes up to
   1,023 characters without a copy of that size (counted: event `long names`). No such name is known (Unknown).
3. `two_stage_set` / `two_stage_get`: `strncpy(name, level_script_name, 0x40); strncat(name, obj->name, 0x40)` into
   0x41 / 0x40 bytes can overrun (and leaves no NUL after a script name of 0x40 characters). The Rust builds the name
   in 0x82 bytes (counted: event `long two-stage names`). The game's names are short (Inferred).
4. `read_automap_labels`: `strcpy` of a record's text into 0x20 bytes reads past the field when a label of 0x20
   characters or more was saved (the add copies without a NUL). The Rust copies at most 0x20 characters. Not counted.
5. `cmd_loadgame`: `read_info` copies the header's 0x80-byte level name into a 0x40-byte local. The Rust's local is
   0x80. Only a hand-made save could have such a name.
6. `get_bit` / `set_bit` bound the index with `num_bits * 8` (eight times the bits the block has, NOTES); kept, the
   same addresses are read and written on both sides.
8. `write_party_state` (found at review, 2026-12-16): the party state is a local of which only `summon_name[0]`
   (and the summon's name, when there is one) is written, but all 0x24 bytes go into LENT, so up to 31 bytes of the
   save are the stack's. **Settled:** under `RUST_LS_CORE || SETTLE_UNINIT` the C++ zeroes the name first; the Rust
   writes zeros. So plain's saves can differ from `--rust`'s in those bytes, and the settled build's cannot
   (Inferred; for the save-byte pilot). It is compared in check mode, where an unsettled read would have shown.
7. `get_quest_bit` / `set_quest_bit`: a negative quest gives a negative byte index and a negative shift, undefined in
   C++. The original's `shl` masks the count with 31; the Rust does the same (`wrapping_shl`). **The 64-bit C++ does
   not:** the difftest found clang's code giving other bits for a negative quest (Observed, seeds 2 and 3, 3 of
   200,000 cases, 2026-12-16). No caller passes one (quest_journal_set_entry and quest_get_current_step bound the
   index at 0, the journal loops from 0; Inferred from the callers), so the difftest no longer draws negative quests
   for these two. Not settled in the C++ (it would be a behaviour change of an unreachable path).

## Step 4 (dual calls against the original): request to the lead

The dual-call checker can copy the state of the savegame accessors, all of which read and write only the savegame
object, its buffer and this unit's tables. Requested, on `testsaves/playthrough/pt-03-lenele-arrival.sav` (a town:
many flag reads per frame) and on the scenario `ls_core-save-load` (writes and reads a save):
- 0x4d06e0 set_speaker_bit, 0x4d09e0 set_topic_bit, 0x4d02d0 init_conversation_slot (non-matching, conversation
  start; save pt-03 and a talk, e.g. `conversation-merden`);
- 0x4d0e20 two_stage_set, 0x4d1110 two_stage_get (non-matching; a door opened: `goals_doors-doors-v2`);
- 0x4d16a0 hot_button_set (non-matching; the HUD's hot buttons);
- 0x4d0030 get_int (non-matching; any level with int variables).
Struck: write_item_objects, read_items, read_two_stage, level_add_navpoint, conversation_execute_action,
level_format_display_name: they create objects, change the world or run only on loading, which the checker cannot
copy or undo (as round 4's `spell_cast_execute`).

## How the port is wired (Observed in the code)

- The rename windows (113, inserted by a script; each `#ifdef` stands above the `// 0xADDR` line): the savegame
  members become members of `savegame_lsc_cpp` (engine/rust/ls_core_rust.h), the free functions `cpp_<name>`. The
  calls inside the bodies keep the public names, which modern/rust_ls_core.cpp defines.
- The glue's public names forward to `rs_ls_core_<name>`; in `--rust-check` the compared ones go through one generic
  comparison (`cmp_call` / `cmp_void`: depth guard, snapshot of the savegame object plus the ranges each function
  writes, Rust first, then the C++, result compared with `memcmp`). The snapshot is sized for the whole buffer
  (`RG_SNAP_BYTES` = 0x4f000), because init_buffer and clear_buffer write all of it.
- `name_hash_nocase` (called on every flag read) compares its first 2,000 calls, then one in 64; the others run the
  C++ alone.
- `RUST_LS_CORE_CPPONLY` (only the difftest) binds the public names to the C++ bodies, so the test links the glue's
  shims without renaming anything.
- Data stays C++'s. The Rust reads the savegame object, the level script table, the conversation save table, the quest
  table and the level table through `#[repr(C)]` mirrors (x64 offsets asserted on both sides); everything else goes
  through ~150 shims `rs_ls_core_cb_*` (characters, players, AI groups, objects, containers, items, the inventory, the
  camera, script objects, doors, labels, navpoints, the console, printf / sprintf, `_stricmp`, `tolower`, the CRC).
- printf output: the unit prints to stdout (the size table, "saving %s", "Evaluating quests!" ...). The shims print the
  same text through the CRT's printf with the same format, so `--rust` writes the same stdout.

## Save format

The save is the C++'s byte for byte except the never-written bytes of the party state's summon name (pre-port check,
item 8: zeros in the Rust and in the settled C++, stack bytes in plain). Every field is written by the same offsets and
sizes as the C++, through
`write_unaligned` of the same 4-byte values:
- the header: tag, version, the level file name (0x80, zeroed, copied without its NUL), the script name (0x20, the
  same), a zero, level_time's bits, the description (0x100), the size table (13 sizes and the script table checksum),
  the header length;
- the thumbnail: the 0xed1e bytes of `saveload_thumbnail_pixels`;
- the level blocks and the conversation blocks: the bits and values the accessors set, in place;
- ITEM: tag, count, the hashes, then a flag byte per eight types;
- INVT: tag, gold, the clamped count, three ints per slot, the end offset;
- LENT: tag, `obj_handle_next`, `ai_goal_next_id`, the 0x24-byte party state (the bit fields packed by hand:
  members 0-3, combat 4, solo 5, summon controlled 6, selected 7-9, summon 10-31; the summon's name in 0x20 bytes),
  the count, per character the name hash, `Character::save_state`'s record (a shim) at the fixed record size, a
  party member's `lent_max_hp` bits and skill points; the groups (the count written last at its place); the end offset;
- CMRA: tag and the camera's nine state words;
- CONT: tag, count, per container x / y / z bits, the item count, the lock byte (`(int)(lock * 100)` truncated), the
  type index and count of each item; then the gold piles (FIXED_BUILD G41: as many as fit) with their counts;
- the quest bits, the level item list, the two-stage section, the labels (0x34-byte records), the hot buttons
  (6-byte records): in place, by the accessors.
The save-byte pilot of round 6 (save_check) is the in-game test of this.

## The function ledger (124 address-comment entries)

Ported + check mode (73): the accessors and the writers that neither print nor change the world:
write_party_state, read_party_state, write_groups, init_buffer, data_offset, get_visit_count, set_visit_count,
inc_visit_count, get_flag, get_bit, set_bit, get_int, set_int, get_float, set_float, find_flag_level,
init_conversation_slot, has_conversation_data, get_speaker_bit, set_speaker_bit, get_topic_bit, set_topic_bit,
get_quest_bit, set_quest_bit, level_item_add, level_item_remove, level_item_has, two_stage_get, automap_label_add,
automap_label_remove, automap_labels_reset_level, automap_label_count, hot_buttons_clear_member, hot_button_clear,
hot_button_set, hot_button_get, clear_buffer, the 13 layout functions other than layout_quest_flags,
write_thumbnail, write_items, write_inventory, write_camera, write_item_objects, chunk_stub, set_pending_load,
pending_load_length, level_script_event_flag_clear, game_stage_get, savegame_location_allowed,
level_script_load_steps, navpoints_reset, level_script_flag_hash_known, level_script_int_hash_known,
name_hash_nocase (sampled), quest_find_by_name, quest_get_current_step, level_script_find, level_script_find_index,
level_table_find_id, level_format_display_name (the Rust writes a scratch copy; the strings compare),
level_table_display_name.

Ported, trace-only (40): cmd_Preparse_scripts, report_sizes, report_read_sizes (they print), write_character,
read_character, read_groups (Character::save_state / load_state, player slots, AI groups), set_flag (quest_evaluate
prints; the refreshes switch AI and item flags), savegame_refresh_object_flags, savegame_refresh_character_flags,
quest_evaluate, two_stage_set (prints), layout_quest_flags (the 200 "Quest Journal Updated" messages), write_header
(prints the sizes), write_living, read_header (the caller's buffers), read_items, read_inventory, read_living,
read_camera, read_item_objects, read_level_items, read_two_stage, read_automap_labels (they create, delete and move
objects, characters, items and labels, and the camera), load_pending (the C++ File read), game_stage_set,
cmd_gamestage, cmd_savegame, cmd_loadgame, level_script_select, level_add_navpoint, script_object_suspend,
script_object_resume_index, conversation_execute_action, level_script_use, quest_journal_set_entry,
level_ambient_pause_all, level_ambient_unpause_all, cmd_door_open, cmd_door_close, cmd_door_toggle.

Left in C++ (11 functions, and the static initialisers): 0x4cfb80 the constructor (a constructor); 0x4d1c40 write,
0x4d25b0 read, 0x4d2800 read_info, 0x4d2910 read_thumbnail_file (a `File` local: EH frame); 0x4d3920 savegame_alloc,
0x4d39c0 events_parse_table, 0x4d4020 level_parse_automap_table, 0x4d4160 savegame_build_layout, 0x4d6100
script_filenames_parse_table (a `TextFile` local: EH frame); 0x4d54e0 level_create_world_effects (an unused `File`
local: EH frame). The compiler-generated pairs (static_init / init / register_atexit / atexit_dtor of savegame_state,
the six console commands, script_objects, the three string pools, the level table; 0x4d5030 the empty initialiser)
are data definitions, not ported. They call the ported functions by their public names.

## Coverage classes

Evidence (Observed, 2026-12-16): the game agent's reach survey (`R6\reach.md`, preliminary 07:24, the C++ coverage
build) and the result of `ls_core-save-load` (`scen-queue\ls_core-save-load.result`, 07:47: two plain runs identical,
5,400 frames, 54 script event lines; 83 of the unit's 127 functions called beyond its load-and-exit baseline, among them
every writer, every reader, the layout, the console commands and set_pending_load); the difftest (below).

- **(a) reached by a repeatable scenario** (the lead's plain against `--rust` run decides the class; until then
  "reached"): every function the survey lists as reached (92 of 127 in the survey's count, which includes the 11
  left in C++), the load path (read_header ... read_automap_labels, load_pending, set_pending_load, init_buffer,
  read_party_state, read_character, read_groups: called on every save load) and, through `ls_core-save-load`, the
  writers (write_header, report_sizes, write_items, write_inventory, write_living, write_party_state,
  write_character, write_groups, write_camera, write_item_objects, write_thumbnail), cmd_Preparse_scripts,
  cmd_gamestage, game_stage_set, cmd_savegame, savegame_location_allowed, cmd_loadgame (these six Inferred: the result
  file lists 60 of the 83 names and then "(+23)"; the scenario binds and sends their keys).
- **(b) covered by the difftest with a caught mutant:** 76 functions (the difftest's list in
  `tools/rust-ls_core-difftest.mjs`), among them the ones no scenario reaches: the four automap label functions,
  get_bit, get_float / set_float, hot_button_clear / hot_button_set, level_item_remove, level_format_display_name,
  level_table_display_name, level_table_find_id, level_script_use. Each has a mutant (76 mutants; results below).
- **(c) unverified:** cmd_door_open, cmd_door_close, cmd_door_toggle (console only; no scenario uses them, and an
  unknown door name crashes both sides). No other.

The functions in (a) that the difftest does not run (the ones walking characters, objects, containers, doors, the
camera: write_party_state, write_character, write_groups, write_living, write_camera, write_item_objects, the readers
from read_items on, load_pending, level_add_navpoint, script_object_suspend / resume_index) have no mutant: a mutant
needs a fake world of characters and objects that this difftest does not build (stated as the brief asks).

## Traps found (Observed)

- The savegame object has eight-byte pointers in the 64-bit build: every section is 16 bytes, the level record 0x20,
  the object 0x1e18; the conversation save table's records are 32 bytes apart (`void *` entries). Asserted on both sides.
- `dialogue_action`'s name and flag are `PTR32` (4 bytes) in the 64-bit build: read through a shim.
- The level hooks are function pointers copied as integers (`usize`); calling one goes through a shim.
- `printf` in the unit is variadic: one shim per format shape, each calling the CRT with the same format string.
- `game_change_level`'s second parameter is `void *`; the shim casts.
- The difftest prints its report to stderr: the unit's own printf output (stdout) is thrown away.

## Check results

All Observed, 2026-12-16, in this worktree:

| Run | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 154 passed (ls_core adds none: the module needs the C++ globals, so the host tests leave it out) |
| `--rust`, `--rust-check` (experimental clang x64) | unresolved 0, multiply defined 0, `.addr` written |
| plain x64, `--config fixed` (VC6) | unresolved 0, multiply defined 0 |
| `VC6_STRICT=1 vc6-sweep --only game/level_scripts\.cpp --check` | 109 match, 15 differ (as before), **0 lost** |
| `node tools/rust-ls_core-difftest.mjs`, seeds 1, 2, 3, 100,000 cases each | **0 differences** in 300,000 cases (76 functions, about 1,300 calls each per seed) |
| `--mutate all` (76 mutants, 3,000 cases of the mutated function each; run before the review's summon-name settle, which touches only write_party_state, not in the difftest) | **76 of 76 caught** (has_conversation_data's first mutant, `v == 1`, was equivalent on a world that only writes 0 and 1; replaced by `v == 0`, caught: 1,448 differences) |
| `ls_core-save-load` on plain (game agent) | two runs identical over 5,400 frames, 54 script event lines; plain against `--rust`: the lead's run |

What the difftest found was its own world, not the port (Observed): an `_m1` slot shares the next block's pointer (its
counts led the C++ past the buffer); the slots after the first unnamed one keep the previous layout's pointers (the
first fill wrote through them into other levels' blocks); `dialogue_action`'s PTR32 names need an exe below 4 GB
(linked at 0x10000000 without ASLR); a negative index into the fake records; a level index outside the table for
`level_script_find_index` and `level_format_display_name`, and an item type outside the table for the actions, which
the game never passes. And one real difference of the 64-bit C++, not of the port: a negative quest in
get_quest_bit / set_quest_bit (pre-port check, item 7). Every crash was on the C++ side first.

## What the lead must run

- Builds: `--rust` and `--rust-check` (x64 experimental); the strict sweep of `game/level_scripts.cpp` (the unit's
  C++ changed only under `RUST_LS_CORE` / `SETTLE_UNINIT`).
- `node tools/rust-ls_core-difftest.mjs --cases 100000` and `--mutate all`.
- In the game: `[Debug] ExperimentalLog=1`, the `rust ls_core:` lines (`differs`: expected none; NOT CALLED). Every
  scenario that loads a save runs the read path and the accessors; `tools/repro/ls_core-save-load.txt` (queued) runs
  the console commands, both save writers and a load. Compare plain against `--rust` with `StateTraceScripts=1`.

## Open risks

- Not run in the game (the brief). Every claim about the game here is Inferred.
- The trace-only functions that touch characters, objects, containers, doors and the camera are compared only by the
  scenarios' traces and the save-byte pilot, not by the difftest (its world has no characters).

## Code lines (non-blank, not a `//` comment; Observed)

| Item | Code lines |
|---|---|
| The C++ unit before the round | 3,132 |
| The rename windows and the door settle added to the unit | about 850, all under `RUST_LS_CORE` (or `SETTLE_UNINIT`) |
| `ls_core.rs` | 3,348 |
| Glue `modern/rust_ls_core.cpp` | 1,118 |
| `engine/rust/ls_core_rust.h` | 175 |
| The difftest (`difftest.cpp`, `tools/rust-ls_core-difftest.mjs`) | 895 |

## Shared changes requested (not made: not this porter's files)

- A docs/tools.md row for `tools/rust-ls_core-difftest.mjs` (new tools go there).
- The two settle sites (pre-port check, items 1 and 8: the door commands' lobj, write_party_state's summon name) for
  the list of `SETTLE_UNINIT` sites.
