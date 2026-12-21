# tables_levels: round 12 notes (2026-12-20)

Module `tables_levels` (slot `RUST_TABLES_LEVELS`): the nine table parsers of the levels, in five units. All nine are
ported; none is left in C++.

| Unit | Function | Address | VC6 byte match |
|---|---|---|---|
| game/gameplay.cpp | `level_script_read_town_characters` | 0x437a40 | yes |
| game/level_scripts.cpp | `events_parse_table` | 0x4d39c0 | yes |
| game/level_scripts.cpp | `level_parse_automap_table` | 0x4d4020 | yes |
| game/level_scripts.cpp | `script_filenames_parse_table` | 0x4d6100 | yes |
| game/level_scripts_common.cpp | `level_items_parse_table` | 0x4cb430 | yes |
| game/level_scripts_common.cpp | `level_parse_table` | 0x4cb7b0 | no (`likely`) |
| game/level_scripts_common.cpp | `level_script_parse_table` | 0x4cd5f0 | no (`likely`) |
| game/unnamed_cutscene_0x434900.cpp | `cutscene_parse_table` | 0x4355e0 | no (`likely`) |
| game/unnamed_worldmap_automap_0x42f1e0.cpp | `automap_labels_parse_table` | 0x42fd40 | yes |

Files:
- `src/rust/pathfinding/src/tables_levels.rs`: the Rust (one export `rs_tables_levels_<name>` per function).
- `src/decomp/modern/rust_tables_levels.cpp`: the glue (the public names, the shims `tables_levels_cb_*`, the report).
- `src/decomp/include/engine/rust/tables_levels_rust.h`: the `cpp_*` declarations, the exports and the 64-bit layout asserts.
- The rename windows in the five units (`#ifndef RUST_TABLES_LEVELS_RETIRED` / `#define <name> cpp_<name>`), and one settle site.
- The difftest: `tools/rust-tables_levels-difftest.mjs`, `src/rust/pathfinding/src/tables_levels/difftest.cpp`, `world_data.cpp`,
  `difftest_root.rs`.
- `tools/link-build.mjs`: the module's `RETIRE` row (`--retire tables_levels`).

## Times (Observed, from the clock, 2026-12-20)

| Step | Time |
|---|---|
| Start (step 0: base 7f28d2f8 fast-forwarded; Sum.exe and hybrid-addrs.txt copied) | 15:23 |
| End of the pre-port check (three non-matching functions read against the disassembly; no error) | 15:35 |
| Rename windows committed (strict sweep of the five units: 280 matched, 0 lost) | 15:37 |
| First build of the Rust (`cargo check`, no warning from the module) | 15:41 |
| Glue and header committed | 15:46 |
| Difftest first run (builds and runs in 2 s): one difference class, the C++'s `StringPool::GetLength()` call the Rust skipped | 15:53 |
| Difftest: 0 differences in 1089 cases; mutants 11 of 12 (the stale item type had no case) | 16:01 |
| Mutants 12 of 12 (a previous level's item types in the world, an unknown-item case) | 16:04 |
| The cutscene pool through NoRlsAllocPool's members; the unused `File` built; difftest 0 / 1091, mutants 12 of 12 | 16:15 |
| helper_a's 3ac66223 merged (the lead's go; devices 1, 3, 4); RETIRE rows of both kept | 16:30 |
| After the merge: difftest 0 / 1091, mutants 12 of 12, strict sweep of the five units 0 lost, `--rust` link and `--retire tables_levels` link: unresolved 0, multiply defined 0, both `.addr` written; `llvm-nm`: none of the nine `cpp_*` in the retire exe | 16:57 |
| End | 17:00 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed).** Six of the nine byte-match (`vc6-matches.txt`); three differ and are tagged `likely`:
`level_parse_table` 0x4cb7b0, `level_script_parse_table` 0x4cd5f0, `cutscene_parse_table` 0x4355e0. None is `unsure`.

**Step 2, read against the disassembly (`node tools/asm.mjs fn`, Observed).**
- **0x4cd5f0 `level_script_parse_table`**, the whole function: the same calls in the same order as the C++, the same
  stores. Details checked:
  - The door lookup keeps `l` at the last lobj tested when no name matches (`mov ebp, edi` inside the loop) and NULL when
    `num_lobjs <= 0` (`xor ebp, ebp` before the loop): the C++ and the Rust do the same.
  - The constants: 0x580214 = 0.1f, 0x57eb80 = 255.0f (bytes read from Sum.exe). The original compares the x87 result of
    ParseFloat (stored with `fst dword` first, so as a float) with 0.1f; the 64-bit build compares the float return with 0.1f.
    The same test.
  - `(ubyte)open_a` and `(ubyte)(open_b * 255.0f)` are `_ftol` of the x87 value: truncation. The product of two floats is
    exact in double, so the 64-bit build's `mulsd` then `cvttsd2si` gives the same integer; the Rust uses `cvtt` then the
    low byte (Rust's `as u8` would saturate: 300 gives 44 in C, 255 in Rust).
  - The lock bit: D24401's `(state & ~8) | ((locked & 1) << 3)`, as the binary's `and edx, 1; shl edx, 3; and al, 0xf7; or`.
  - `item_type_find` of the +Key: name is not checked for -1 (`shl eax, 8; add eax, item_types`): `&item_types[-1]`.
  - The `File` local is constructed and destroyed and never used (0x4cd614, 0x4cdd9d).
- **0x4cb7b0 `level_parse_table`**, the whole function: the same. The seven `VSDK_ERROR`s are `DebugError` then a jump back
  to the same push (an endless loop around DebugError), at lines 882, 886, 917, 921, 972, 1013, 1019 (0x372 ... 0x3fb), the
  file string `D:\projects\Summoner\pccode\levelscripts\Scripts\level_scripts_common.cpp`. `level_layer_maps[map - 1]` is
  written at `0x60a340 + 4 * map` (no bound). The `+Distance:` loop's first statements are repeated at its end (the
  do-while of the C++). The `+Fog Far:` accept sets `set` whether or not `+Fog Near:` was there.
- **0x4355e0 `cutscene_parse_table`**, the whole function (/Od): the same. Checked: every count is a `short` (`movsx`
  reads, `word` stores); `num_cameras`, `num_fogs`, `num_vissets`, `num_fades` are zeroed per entry, `num_effects`,
  `num_shot_effects` and `num_minitracks` are not (the constructor zeroes them once), and `soundtrack` is written only when
  `$Soundtrack:` is there; no list but `$VisSet` is bounded; `sscanf("%d %d")` writes four bytes into the `short length`'s
  four-byte slot (the 64-bit build reads it with `"%hd"`: the same low 16 bits); the shot effect's length is
  `count > 1 ? (length > 1 ? length : 1) : 0`.
- **The x87 order (D27200's lesson):** none of the nine does float arithmetic except the two `* 255.0f` products above (exact
  in double). Every other float is a ParseFloat result stored or passed on.

**Step 3, undefined behaviour (Observed in the code; settled where it can be reached).**
- `cutscene_parse_table`: `ln` is never written when ReadLine fails (the end of the file right after an effect name, or a
  line of 0x100 characters or more), and sscanf then reads the never-written buffer (the first time) or the previous line.
  **Settled** (the one settle site of this module): `ln[0] = '\0'` at the top of the C++ under
  `#if defined(RUST_TABLES_LEVELS) || defined(SETTLE_UNINIT)`; the Rust's `ln` starts zeroed and is kept across entries as the
  C++'s. Counted: `C_EV_READLINE_FAIL`. No retail table reaches it (Observed: 0 in the difftest's real cases).
- `events_parse_table`: with `quest_table` full (200) the C++ stores through `q == NULL` (a crash). The Rust makes the same
  store (volatile) and counts `C_EV_QUEST_FULL`. The retail table has far fewer quests (Observed: the difftest's real runs).
- `level_items_parse_table`: an unknown `$Item:` leaves `li->type` as it was (the previous parse's or a zero record), and
  `li->navpoint` is written only for the current script's records. Kept; counted (`C_EV_ITEM_UNKNOWN`).
- `level_script_read_town_characters`: `seen[index]` with `index >= 256` would write past the 256-byte table; the character
  table has 256 records, so `charinfo_find_by_name` cannot return more (Inferred from its loop). Counted (`C_EV_TABLE_OVER`).
- `savegame::two_stage_get` writes `*open` on every path (read, 2026-12-20): no settle needed for `open`.
- No C++ error was found, so there is no C++ fix commit.

**Step 4, dual calls: struck for all nine** (`R12\dual\requests.md`, 2026-12-20). Each reads a table through the file layer and
fills tables, string pools and the cutscene pool that other code then points into; the cutscene parser's per-entry counts
accumulate (not idempotent); level_items spawns objects and level_script_parse_table loads door sounds. The dual-call checker
cannot rewind those to call the original a second time. Their checks are the table image, FileTrace and the difftest.

**Step 5, the scope ledger:** nothing to confirm: all nine run in scenarios (reach-r6.md: the level parsers 172 calls, the
GameInit parsers 108, automap labels 135) and all nine are ported.

## How the port works

- **Frame objects (helper_a's device 1).** Each parser is an inner body taking the `TextFile` (and `level_parse_table` its
  `File`), and a thin wrapper constructs the object (`file_objects_TextFile_ctor`, `file_objects_File_ctor`) in a
  `MaybeUninit` slot of its own frame, calls the body, and destroys it (`_dtor`, TextFile before File, as the C++ frame does).
  Every early return of a body therefore destroys in the original's order. `Open` and `Checksum` go through
  `file_objects_TextFile_Open` / `_Checksum`; the parse members (Accept, Peek, Expect, ParseString, ParseInt, ParseFloat,
  ParseTypeString, SkipTo, SkipPast, Rewind, Close, Get/SetPosition, ReadLine) and `File::find` through this module's shims.
  The cutscene pool goes through NoRlsAllocPool's members (`tables_levels_cb_pool_init` / `_alloc`: C++ or helper_a's Rust,
  whichever the build has), with the C++'s sizes in the C++'s order.
- **What the Rust does not make:** the three `sprintf`s into a local whose text is never shown (the two messages of
  `level_items_parse_table`, the pool-usage line of `level_script_parse_table`; that one's `GetLength()` call is made, so
  the calls into other code are the same). The `File` that `level_script_parse_table` constructs and never uses is
  constructed and destroyed through device 1 as in the C++.
- **Data stays C++'s.** The Rust reaches it by the plain names and writes the records through the 64-bit offsets asserted in
  the header (`static_assert`). Two layout traps: `door_info::key` is an `ItemType *PTR32` (4 bytes at +0x5c; a pointer-sized
  store would overwrite `open_sound.name`), and `CONVERSATION_SAVE_INFO` steps four pointers (32 bytes) per record while the
  record is 0x18 bytes.
- **Tables the original does not bound** are overrun the same way (raw-pointer writes with the C++ address arithmetic) and
  counted (`C_EV_TABLE_OVER`): level_effects (10), level_items (32), lc_entries (50), a cutscene's lists, cutscene_entries (85),
  events_int_pool (0x4000 bytes), level_layer_maps / level_layer_automap_index.
- **The C runtime** (sprintf, sscanf, atoi, _stricmp, _strnicmp, strcmp, tolower, strlen, strcpy, strcat, strncpy, memset) is
  called, not rewritten: the same `"%hd"` parse, the same case folding, the same overruns.
- **FIXED_BUILD K261 LevelReverb** in `level_parse_table`: `eax_load_props` is always called; `exp_level_reverb` only when it
  failed and the build is FIXED_BUILD (`tables_levels_cb_fixed_build`).

## Check mode

All nine are **trace-only** (`--rust-check` runs the C++ alone; the report tags them `(t)`). A parser cannot run twice: it reads
a file and fills tables and pools that other code then holds pointers into, allocates from the cutscene pool or a level pool,
loads bitmaps and sounds, spawns level items and sets the fog, and nested modules (ls_common's section parsers, the cutscene
module's $VisSet parser) write further state. Their checks: helper_b's table image (settled against `--rust` after GameInit and
each level load), FileTrace, GlTrace/PixTrace for the fog, and the difftest.

## The difftest

`node tools/rust-tables_levels-difftest.mjs [--vpp PATH] [--mutate NAME|all]` (through the build lock: it links an exe).

- **The reference** is the text of the nine rename windows, extracted into the build folder with the units' includes, so the
  C++ side calls exactly the public names the Rust side reaches through the glue's shims (the units' other functions are not
  linked: every callee is a mock here or a generated stub).
- **The world** (`world_data.cpp`): every datum of the nine parsers, as raw bytes of the 64-bit size, with 64 KB of slack after
  each table the original does not bound, plus the mocks' own state (fake navpoints, lobjs, doors, objects, the three string
  pools' text). Restored to the same bytes before each side; afterwards every byte must be the same, the ordered call logs too.
- **The tables:** every `.tbl` of `tables.vpp` (read-only from a test folder; 589 tables, served NUL-terminated through
  `file_blast_buffer`, the path `TextFile::Open` takes for a blasted packfile). Real cases: events.tbl in six languages (two
  missing on purpose), the automap table, script_filenames.tbl, cutscene.tbl, and per level script (51): level items, the
  level table (restarting, `Dont_load_fx`, effect counts varied), the script table (lobjs and doors named after its own
  `$Door:` and `#Clicks` records), the town reader, the automap labels; every `*_script.tbl` that is not a level script's;
  each with three mock salts.
- **Broken cases** (made up, two salts each): a missing `#End`, a name or sound too long, full tables (40 level items, 14
  effects, 55 clicks, 40 labels), a number where text is expected and text where a number is expected, missing files, every
  `VSDK_ERROR` of `level_parse_table` (882, 886, 917, 921, 972, 1013, 1019), an unknown level, a missing language, a PSX
  layer, 8 script slots, 14 quest stages, a door name no lobj has, an unknown +Key item, a ReadLine at the end of the file.
  `DebugError` ends the case on both sides through the CRT `longjmp`; its file, line and text are in the log.
- **Not covered:** `events_parse_table`'s endless loop on a line that is none of `+Flag:` / `+Int:` / `+Float:` (both sides
  hang; the loop calls only TextFile members, so the watchdog cannot see it): no case has such a line.

**Results (Observed, 2026-12-20 16:15, commit 3bf05634):** 0 differences in 1091 cases (the 589 tables of the test folder's
tables.vpp and 51 made-up ones, the broken ones with two mock salts); 61 cases end in DebugError on both sides with the same
file, line and text, 0 in the watchdog. Mutants (`--mutate all`): 12 of 12
caught, one per function and three more in the functions with the most that a trace would not see (the PTR32 door key, a fog
layer's default colour, the stale level item type). `--show` lists the cases that caught each: the fog-colour mutant is caught by
8 retail levels (lenele1c ... Rand-Desert), the default-count mutant by most levels' items, the door-key mutant by 6 retail
script tables; the red clamp only by a made-up table (no retail colour is above 255).

**Coverage of the real data:** the retail `automap_labels.tbl` holds no label (`#Automap Labels` / `#End`, Observed), so in the
game `automap_labels_parse_table` stops at `SkipPast`; its label loop is covered by the difftest's made-up tables only.
Italian and Spanish are not in the retail events.tbl (those two real cases end in DebugError on both sides, as the game would).
The difftest's reference is the window text with the units' includes; no unit-level `#define` touches a name the nine bodies
use (grep, 2026-12-20), and `experimental/ui_shift.h` (the widescreen macros, automap unit) is left out on purpose.

## Ledger

| Function | Form | Coverage class |
|---|---|---|
| `level_script_read_town_characters` | ported, trace-only | (a) levels48 and the level scenarios; (b) difftest + mutant |
| `events_parse_table` | ported, trace-only | (a) every scenario (GameInit); (b) difftest + mutant |
| `level_parse_automap_table` | ported, trace-only | (a) every scenario (GameInit); (b) difftest + mutant |
| `script_filenames_parse_table` | ported, trace-only | (a) every scenario (GameInit); (b) difftest + mutant |
| `level_items_parse_table` | ported, trace-only | (a) levels48; (b) difftest + 2 mutants |
| `level_parse_table` | ported, trace-only | (a) levels48; (b) difftest + 2 mutants |
| `level_script_parse_table` | ported, trace-only | (a) levels48; (b) difftest + 2 mutants |
| `cutscene_parse_table` | ported, trace-only | (a) every scenario (GameInit); (b) difftest + mutant |
| `automap_labels_parse_table` | ported, trace-only | (a) levels48 up to `SkipPast` (the retail table is empty); the label loop (b) only: difftest + mutant |

Counts: 9 ported, 0 compared in check mode, 9 trace-only, 0 left in C++, 0 not ported.

## Open (2026-12-20)

- `cargo test --release` passed before the merge of helper_a's 3ac66223 (268 tests, 2 of them this module's); after it the test
  binary does not link (`undefined symbol: modern_alloc_note`, helper_a's allocators module): reported in `R12\lead\requests.md`.
- The acceptance (`R12\game\requests.md`) waits for helper_a's devices on main (base.txt) and helper_b's `TableImage`; then merge
  the newest main commit into this branch first.

- **`events_parse_table`'s endless loop on an unknown line (the original's behaviour, Observed 2026-12-20).** In a `$Level:`
  section, a line that is none of `+Flag:` / `+Int:` / `+Float:` (and not `$Level:` / `#End`) never advances the file. The
  original does the same: in the counting loop (0x4d3b63-0x4d3c14), when the third Accept fails, `je 0x4d3c04` goes straight back
  to `Peek("$Level:")` and `Peek("#End")` with the cursor unchanged. The hashing loop after `SetPosition` has the same shape. The
  C++ and the Rust keep it, and the retail events.tbl has no such line (the difftest's real cases end normally). It stays out of the
  difftest because both sides would hang, and the loop calls only TextFile members, so the watchdog cannot see it. (The quest loop
  is different: an unknown line there fails `Expect("+Stage:")` and reaches DebugError.)

## What the lead must run

- The difftest (through the build lock) and its mutants: `node tools/rust-tables_levels-difftest.mjs`, `--mutate all`.
- The acceptance in `R12\game\requests.md` (levels48 and four more, with the table image).
- `--retire tables_levels` links (the module's row in `RETIRE`).

## Traps and notes for later rounds

- `door_info::key` is `ItemType *PTR32`: 4 bytes. `CONVERSATION_SAVE_INFO` steps 32 bytes. `level_info` holds the level names,
  `level_s3d` the lobjs and doors (macros in the headers: the Rust gets them through getters).
- `(ubyte)float` is cvtt then the low byte (300.0 gives 44); Rust's `as u8` saturates.
- Stale comments outside this module's files (not edited, round rule): `engine/rust/gameplay_rust.h` and `engine/rust/ls_core_rust.h`
  still say `level_script_read_town_characters`, `events_parse_table`, `level_parse_automap_table` and
  `script_filenames_parse_table` stay in C++.

## Code (Observed, 2026-12-20)

`tables_levels.rs` 1,464 lines (about 930 in the nine bodies and wrappers), the glue 228, the header 133; the difftest 991 +
76 + 23 lines and the .mjs 181.
