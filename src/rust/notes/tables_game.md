# tables_game: round 12 notes (2026-12-20)

Module `tables_game` (slot `RUST_TABLES_GAME`): the table parsers of the game's records, ten functions in eight units
(`R12\lanes12.md`, section "tables_game"). All ten are ported whole.

| Function | Address | Unit | Instructions | VC6 |
|---|---|---|---|---|
| `boss_ai_parse_table` | 0x4a1790 | game/boss_ai.cpp | 209 | match |
| `music_feedback_parse_tables` | 0x4691e0 | game/gamesound.cpp | 287 | match |
| `surfaces_parse_table` | 0x468e30 | game/gamesound.cpp | 99 | match |
| `items_parse_table` | 0x44a090 | game/items.cpp | 1172 | differs (likely) |
| `materials_parse_table` | 0x449f60 | game/items.cpp | 79 | match |
| `credits_parse_table` | 0x408620 | game/new_credits.cpp | 224 | match |
| `spells_parse_table` | 0x47a190 | game/spells.cpp | 357 | differs (likely) |
| `conversation::parse_table` | 0x4fee50 | game/unnamed_dialogue_table_0x4feb50.cpp | 1250 | differs (unsure) |
| `experience_parse_table` | 0x489930 | game/unnamed_experience_0x489930.cpp | 122 | match |
| `sounds_parse_table` | 0x521a60 | vsdk/unnamed_snd_0x5204c0.cpp | 44 | match |

Files:
- `src/rust/pathfinding/src/tables_game.rs`: the Rust (the ten bodies, `rs_tables_game_<name>`).
- `src/decomp/modern/rust_tables_game.cpp`: the glue (the public names with their frames, the shims `rs_tables_game_cb_*`,
  the counters and the report).
- `src/decomp/include/engine/rust/tables_game_rust.h`: the reference names, the data tables, the exports, and the x64
  layout asserts of every offset the Rust writes.
- The rename windows in the eight units (`#ifdef RUST_TABLES_GAME` above each `// 0xADDR` line; the bodies inside
  `#ifndef RUST_TABLES_GAME_RETIRED`), the data tables `tables_game_gs_d` (gamesound.cpp's file statics),
  `tables_game_credits_text_width` (new_credits.cpp) and `tables_game_dlg_names` (the dialogue unit's five stored literals).
- The difftest: `tools/rust-tables_game-difftest.mjs`, `src/rust/pathfinding/src/tables_game/difftest.cpp` and
  `difftest_root.rs`.
- The `RETIRE` row `tables_game` in `tools/link-build.mjs` (bodies only).

## Times (Observed, from the clock, 2026-12-20)

| Step | Time |
|---|---|
| Start (step 0: fast-forward to 7f28d2f8; Sum.exe and hybrid-addrs.txt copied) | 15:22 |
| End of the pre-port check (the three non-matching functions read; no C++ fix) | 15:58 |
| Rename windows, header, data table, settle site (all units compiled under `RUST_TABLES_GAME` alone and with every module define) | 16:00 |
| First build of the Rust (`cargo check` of the crate, the module's first compile) | 16:03 |
| Strict sweep of the eight units: 228 matched, 0 lost | 16:08 |
| Difftest first run (harness faults found and fixed: see "Difftest") | 16:12 |
| Difftest 30,126 cases, 0 differences | 16:22-16:25 |
| Mutants 11 of 12; the weak one replaced and caught (12 of 12) | 16:32-16:37 |
| `--rust` link (pre-merge tree): unresolved 0, multiply defined 0 | 16:38 |
| `--retire tables_game` link (pre-merge): unresolved 0, multiply defined 0; llvm-nm: none of the module's cpp_* | 16:56 |
| Merged main 3f8141d0 (helper_a's devices 1-4); frames moved into Rust | 17:00 |
| Difftest again over the Rust frames: 30,126 cases, 0 differences; mutants 12 of 12 | 17:10, 17:30 |
| Final `--retire tables_game` link on the merged tree (implies `--rust`; the Rust frames linked: 10 `rs_tables_game_frame_*`, none of the module's cpp_*): unresolved 0, multiply defined 0; strict sweep 228 matched, 0 lost | 17:50 |
| End | 17:55 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed).** Seven of the ten byte-match (`vc6-matches.txt`). The three that do not: `items_parse_table`
(likely, D11104), `spells_parse_table` (likely, D14404), `conversation::parse_table` (unsure, D5311). The strict sweep of the
eight units: 228 matched, 0 lost (after the windows; before them the same list).

**Step 2: the three read against the disassembly (`node tools/asm.mjs fn`, Observed 2026-12-20).**
- `spells_parse_table` 0x47a190, all 357 instructions: the stores and their order match the C++ (index first, the default
  stores before each Accept, the effect loop's `jmp` back for `+Variation:`, the sound record offsets +0x18/+0x28/+0x34 of
  the 32-bit record, the flag loop, the class grouping with the previous class at `[esp+0x10]` starting at 8, the effect
  slots' `and ~1; or 0x7e`). The shipped listing stores the record index for the three times (`mov word ptr [esi-0x12], bp`);
  the 64-bit build compiles the `FIXED_BUILD` branch of G12 (SpellRecoveryTimes, a build-time fix with no runtime switch:
  `grep SpellRecoveryTimes` finds only the comment), so the Rust stores the parsed values.
- `items_parse_table` 0x44a090, all 1,172 instructions, block by block: the language section (`tolower` on the sign-extended
  char), the stack record past 0x209 types (`[esp+0x310]`), the 7-byte render mask clear, the three type names, the slot
  default, the `+Flags:` loop (`do ... while (!Peek("$Value:"))`), the mods with their count not bounded and the rest cleared
  with `rep stosd` from the count on, the status index from `damage_type_to_status` not checked (`mov [eax+ebp+0x48], bl`),
  the charge record (fields in the order max charges, second int, line int, self-only, disposable), the restriction bits,
  both jump tables (read from Sum.exe: slots 2/3 -> `ok && !heavy`, 4/5 -> false, 6/7/8 -> `ok && (!heavy || hero != 3)`;
  the part table -1/0/2/3/5 -> columns 0/2/1/3/1), the copy of the light body and cape names to the heavy row for slots 2/3,
  the weapon flags loop (`while (!Peek("$Skill:") && !(flags & 4))`), the "prop only" `continue` to the loop test (no
  description, no render masks), the render mask bits computed in 8 bits (`shl al, cl`). No behavioural difference.
- `conversation::parse_table` 0x4fee50, all 2,008 listing lines: every call and branch in order, and the stores of the speaker
  (move times +6/+8, flags +4), the topic (label with the '#', `+Shop` 0x40, `+Hidden` 0x20), the line kinds (jump table
  0x500924: Joseph/Rosalind/Flece/Jekhar = species_table entries 0/3/2/1), the fourteen actions (the "+Unhide by item:" tail
  merged into "+Hide by item:"'s at 0x4ff8f4 with kind 7 pushed first), the reference kinds (jump tables 0x500938 and
  0x500964: To:/From:/For:/":" and the eleven push members), which pool each allocation uses (the conversation's pool for the
  records, `[esp+0x88]` ext, `[esp+0xa4]` pending, `[esp+0xc0]` speaker), the pending records' fields, the quest name trim
  (`strlen - 1` moved, `[strlen - 2]` cleared after the move), `savegame_state.used` (+8, an int, `jle`), the farewell test
  (bit 2: `shr ecx, 2; test cl, 1`, D9202), the "Farewell." topic (flags | 0xc), the initial topics and the greeting, and the
  two exits (0x5008c3 closes the file, 0x5008cc after the `$End` Close does not). The C++ matches.

**Float order (the D27200 lesson, Observed).** The float sites are `ParseFloat() * 0.01f` (spells `+Skill:`, items armour
`$Weight:` / `$Protection:` and weapon `$Weight:`), `int * 0.01f` (hit chance, mods, AP regen, disposable, chances) and
`cos(ParseFloat() * 0.017453292f)` (boss_ai). The original multiplies `ParseFloat`'s unrounded st(0) by the constant
(`call ParseFloat; fmul dword [0x5818f0]; fstp`); the 64-bit build rounds `ParseFloat`'s result to float at its return first
(parse_strings.md, D27231), then multiplies in double. So a value whose float rounding changes the product's last bit parses
one unit in the last place off the original in the 64-bit build. That is the 64-bit build's last-bit difference the owner
keeps; the Rust does what the 64-bit build does (the shim returns the rounded float; the product is in f64, rounded at the
store). The `int * 0.01f` sites are exact in both (`fild; fmul` at 53 bits = double).

**Undefined behaviour and never-written reads.**
- `items_parse_table`: past MAX_ITEM_TYPES (0x209) records the parser fills a stack record; its `kind` is read before it is
  written when `$Type:` names no kind. Settled: the Rust's record starts zeroed, and the C++ zeroes it under
  `#if defined(RUST_TABLES_GAME) || defined(SETTLE_UNINIT)` (one settle site; no real table has 0x209 items).
- `surfaces_parse_table`: an unknown bitmap re-parses with size 0x100 into the 64-byte name buffer. The Rust's buffer is
  256 bytes; the C++'s overrun lands in its own frame (Inferred: only a quoted token longer than 63 characters after an
  unknown bitmap reaches past 64 bytes; no real table has one).
- Unbounded writes kept as the C++ writes them (raw pointers, the same offsets): more than four skill or resist mods or two
  stat mods (into the next fields of the record), the status index (`-1` writes the byte before the array), the boss stage
  (`table[stage - 1]`, neither argument bounds it), more than 64 music tracks or surface pairs and the sounds index (past the
  tables: the C++ writes past them too; the difftest does not run those, see below).
- `1 << n` (item flags, weapon flags, render masks) is `wrapping_shl` (x86 masks the count to 5 bits, as the 64-bit build).

**Step 3: confirmed C++ errors.** None.

**Step 4 (dual calls): struck for all ten** (`R12\dual\requests.md`, 16:12): each opens a file through TextFile::Open
(File::open, allocate_in_commonblock), which the dual-call checker must not run (docs/tools.md); items and conversation
also allocate from pools, spells adds a path on every call, credits allocates from level_mempool, music creates sound handles.
The three non-matching functions were read against the disassembly instead (above).

**The scope ledger.** All ten are in scope and ported; none is left in C++ and none is out of scope. Callers (Observed,
name scan): items/materials from `items_init` (GameInit); spells, experience, music/feedback, sounds from GameInit
(summoner.cpp); surfaces from `gameplay_level_init` (each level); conversation from `conversation::load` (each level with a
`_dlg.tbl`); boss_ai from nine boss inits; credits from `credits_init` (screen 21).

## How it is built

- **The Rust** writes the records by offset (x64 layout; `tables_game_rust.h` asserts every offset with `offsetof`) and calls
  out through the shims; the C library (strlen, strcpy, strncpy, strcat, strchr, memset, memmove, _stricmp, tolower, atoi,
  cos, sprintf, printf) directly. Strings into the pools are allocated with the same sizes in the same order as the C++
  (strlen + 1, the records' x64 sizes), so the pools' bytes and the pointers into them are the same.
- **The frames are Rust's** (helper_a's device 1, merged from main 3f8141d0 at 17:00): `rs_tables_game_frame_<name>` owns the
  C++'s locals in `MaybeUninit` slots (`File`, `TextFile`, `TextFilePosition`, the three pending `NoRlsAllocPool`s with their
  0x4000-byte buffers), constructs them in the C++'s order through `file_objects_*_ctor` / `allocators_NoRlsAllocPool_ctor`,
  calls the body, and destroys them in the reverse order (the bodies have one return path to the frame). The glue's public
  names call the frames when `RUST_FILE_OBJECTS` and `RUST_ALLOCATORS` are on (every `--rust` build); without them (a build
  of this module alone) the glue keeps the C++ frames. The difftest compiles the glue with both defines and the C names over
  the public constructors (as helper_a's glue defines them), so the Rust frames are what it tests.
- **Literals the records keep.** `conversation::parse_table` stores five literal pointers ("AdjustXP", "AdjustSP",
  "AdjustGP", "Gain Item", "Lose Item", as 32-bit pointers in `dialogue_action::name`). The Rust takes them from the
  dialogue unit (`tables_game_dlg_names`, the unit's own literals), so the records hold the addresses the C++ stores; the
  difftest found this (a Rust literal has another address).
- **const data.** `credits_text_width` has internal linkage unless `RUST_SIDE_SCREENS` declares it extern; the Rust reads it
  through `tables_game_credits_text_width`, so the module does not depend on another module's define (found by the difftest).

## Check mode

All ten are **trace-only** (`--rust-check` runs the C++; no `differs` line can come from this module): a parser runs once per
start or per level and writes pools, sound handles, bitmaps and paths, so it cannot run twice. Their checks: helper_b's table
image (`[Debug] TableImage`) between settled and `--rust`, FileTrace, and the difftest. The counters report the calls on the
`rust tables_game:` lines.

## Function ledger

| Function | Ported | Check mode | Coverage class |
|---|---|---|---|
| boss_ai_parse_table | yes | trace-only | (a) boss scenarios (phoenix-stages, lateboss-titus); (b) 9 real tables + edits, mutant caught |
| music_feedback_parse_tables | yes | trace-only | (a) every load ("load/exit only", reach-r6); (b) mutant caught |
| surfaces_parse_table | yes | trace-only | (a) levels48, characters-levels; (b) 50 real tables, mutant caught |
| items_parse_table | yes | trace-only | (a) every load; (b) two mutants caught (early, late) |
| materials_parse_table | yes | trace-only | (a) every load; (b) mutant caught |
| credits_parse_table | yes | trace-only | (a) writer-credits-mainmenu (player path; never reached in reach-r6, the scenario came later); (b) mutant caught |
| spells_parse_table | yes | trace-only | (a) every load; (b) mutant caught |
| conversation::parse_table | yes | trace-only | (a) levels48, characters-levels; (b) 60 real tables + a generated table with every kind, two mutants caught |
| experience_parse_table | yes | trace-only | (a) every load; (b) mutant caught |
| sounds_parse_table | yes | trace-only | (a) every load; (b) mutant caught |

Counts: 10 ported (0 compared, 10 trace-only), 0 left in C++, 0 not ported. Class (c): none.

## Difftest

`node tools/rust-tables_game-difftest.mjs [--cases N] [--seed S] [--game DIR] [--mutate NAME|all]` (through the build lock:
it links an exe). The C++ reference against the glue's public names (frame + Rust), with the real TextFile / StringPool /
NoRlsAllocPool / plain strings / conversation records / character tables linked in, every other function a logging mock or a
generated stub. Cases:
- every real table the parsers read, once each (128 files from the test folder's `tables.vpp`, read-only, into
  `build/tables_game-difftest/tables.bin`): each must end without DebugError, without a stub and with records;
- random edits of the real tables: a line deleted, doubled or cut off (a missing `#End`), a token replaced (a number where
  text is expected and the reverse), a quoted name of 300 to 1,500 characters (too long), a full table (items past 0x209,
  feedback past 255 sounds: the two bounded ones); a missing file for the five parsers that test for it (boss_ai: the
  VSDK_ERROR text and line; surfaces, credits, conversation, sounds);
- a generated conversation table with every line kind, action kind and reference kind (the real tables never use
  `+Clear important`), plain and edited.
Compared: the result, the log of every mocked call (strings by content, floats as `%a`) including DebugError's file, line and
text, every table, pool and buffer the parsers write (the pools' memory included), and the heap blocks of operator new.

Not cases (Inferred from the code, the C++ faults or writes past the table there, so there is nothing to compare): a missing
`items.tbl` / `materials.tbl` / `spells.tbl` / `experience.tbl` / `music.tbl` / `feedback.tbl` (TextFile::Open leaves a NULL
buffer and the first Expect reads it); more than 64 music tracks or surface pairs and more sounds than the table holds.

**Harness faults found while bringing it up (none in the Rust or the C++):** an edit buffer read past its end by `strstr`; the
base world's items left in place for the items cases (the pool filled up); the sound trace's wrapper hides the unit's
`snd_get_handle` (mocked); `Miniquests_dlg.tbl` (246 KB, a table the game does not load) needs more than the game's 128 KB
conversation pool (the test's pool is 8 MB). Two differences were real, both fixed in the port: the stored literal pointers and
the `credits_text_width` linkage (above).

Mutants (`--mutate all`, 3,000 cases each, only the mutated function's cases): 12 of 12 caught after one replacement:
the first experience_parse_table mutant (`ParseInt` -> `ParseFloat` on the dropped level number) was not caught, because
both consume the token alike (Observed, a weak mutant, not a gap of the test); its replacement (one level fewer) is caught
(215 differences in 300 calls).

## The table image's item_types report (lead, 17:00)

helper_b's image showed 9 item records whose `weapon_triggered_effect` held two 32-bit addresses. Observed (items.tbl, parse
order): the 9 are the armours with both a Rosalind body and a Rosalind cape / one-hand texture (records 341, 342, 368-374);
+0xd8 / +0xdc of the union are `armour_textures[0][3][0..1]`, two consecutive pool strings. Not a fault; every reader of
`weapon_triggered_effect` in the popup is under `kind == 0`. Answered in `R12\lead\requests.md` (the image should hash the
union by kind).

## What the lead must run

- Builds from this branch: settled (`--define SETTLE_UNINIT`), `--rust`, `--rust-check`; the acceptance in `R12\game\requests.md`
  ("tables_game"): any load (characters-levels), levels48, phoenix-stages, lateboss-titus, writer-credits-mainmenu, with
  `--tableimage` once helper_b's image hashes ItemType's union by kind (above), FileTrace and the usual traces.
- `node tools/rust-tables_game-difftest.mjs` and `--mutate all` (needs the test folder's tables.vpp; through the build lock).
- Code lines ported: 1,972 lines of Rust (tables_game.rs), from about 1,110 lines of C++ in the ten bodies.
