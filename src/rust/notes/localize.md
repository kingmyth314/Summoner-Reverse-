# localize: round 2 notes (2026-12-13)

Module `localize`: the unit `src/decomp/vsdk/unnamed_localize_0x503f60.cpp` (Sum.exe 0x503f60-0x505547): strings.tbl
(`localize_strings`, every XSTR), the item / quest / topic / script name tables, the language switch and the charset
remap. About 535 code lines, 28 compiled functions (plus 8 static-initialiser thunks and 2 header COMDATs).

**The round's special module: Rust owns the data.** The text buffer, the string pool, both node pools, the four hash
tables, the language table, the "Farewell." pair and every flag are Rust statics; the `--rust` exe has no C++
definition of any of them (proof below). The two globals other units read directly are exported by the Rust under
their C names: `localize_strings` (XSTR / XSTR_SLOT in about 40 files) and `localize_french_punct` (gr_font).

Files: `src/rust/pathfinding/src/localize.rs` (the Rust, with its data), `src/decomp/modern/rust_localize.cpp` (the
glue: the file shims, the forwarding, the two-instance check mode, the dump, the report),
`src/decomp/include/engine/rust/localize_rust.h` (declarations, the state record, the check build's renames), the rename
window in the unit, `tools/rust-localize-difftest.mjs` with `src/rust/pathfinding/src/localize/difftest.cpp` and
`difftest_root.rs`, and the scenario `tools/repro/localize-levels.txt`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base baa4bf8 fast-forwarded) | 22:00 |
| End of the pre-port check | 22:08 |
| First build of the Rust (cargo, the game library) | 22:12 |
| First game build (`--rust`, unresolved 0) | 22:18 (3 min 30 s, a full recompile) |
| Difftest at 0 differences, 28 of 28 mutants caught | 22:33 |
| End (builds, checks, notes, commit) | about 22:50 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed).** Of the 28 compiled functions, 27 byte-match (`vc6-matches.txt`) and one
differs: `localize_load_names` 0x504520, the only one tagged `likely`. No function is tagged `unsure` (the brief's "1
unsure" counted the word in the file header's legend).

**Step 2 (Observed).** `localize_load_names` read against `node tools/asm.mjs fn 0x504520` and `tools/vc6-compare.mjs`:
the same switch (1 item_names.tbl / item table, 2 quest_names.tbl / quest table, else return before the TextFile),
`memset(hashes, 0xff, 4000)`, Open with PATH_ANY (0x98967f), Rewind, Expect "#english", the loop to Accept "#End" with
ParseInt, Accept ",", ParseString(0x200, '"', '"'), unescape, remap(1), `hashes[id] = hash` (unchecked index), the
"#<language>" section lowered with a pointer loop, Rewind / SkipTo / Expect, the loop to Accept "#end" with
`table_add(text, hashes[id], table)`, Close, the destructor. vc6-compare: 702 of 709 bytes, first difference at +0x2a
(the block order of the switch: the original jumps to the item case's tail block, VC6's output from the C++ places it
differently). Layout only, no behavioural difference. **No C++ fix** (no D number taken).

**Step 3, the original's undefined behaviour, and what the Rust does (Observed in the code; the C++ side Inferred
where noted).** Everywhere the C++ is defined, the Rust does the same; these are only the out-of-bounds cases:
- `localize_unescape`: after a trailing `\` or a `\x` with fewer than two characters left, the C++ reads past the
  terminator. The Rust stops there. The visible string is the same except for "...\xH" / "...\x" at the very end with
  a non-zero value, where the C++ appends the stale bytes after the terminator. The dump would show any real case.
- `hashes[id]` (load_names, 1000 entries) and `hashes[i++]` (load_level_table, 500): the C++ does not check the index.
  The Rust drops writes outside and reads -1 there; its level table has a 501st entry fixed at -1, so
  `add_if_missing` stops after 500 where the C++ would walk on into its stack.
- `localize_strings[id]` for an id outside 0..999 (set_string, set_string_raw, load_strings' `max + 1`): not stored /
  not read by the Rust.
- `localize_set_string`'s room test lets an empty string's terminator land on the byte after the 0xa000 text buffer,
  after which every later slot points one byte further (the buffer is full). In Sum.exe that byte is the low byte of
  `localize_item_table[0]` (0x25d847c follows 0x25ce47c + 0xa000; Observed in the addresses); in the 64-bit C++ build
  whatever the compiler placed after it. The Rust's buffer has 16 spare bytes, so nothing else is written and those
  slots read "". Reached only if strings.tbl fills 40 KB; the dump prints `text_used`'s effect (the offsets) for the
  real file. The check glue compares such slots by offset only.
- `localize_strdup` on a full level pool (no NULL check: the C++ writes through NULL) and `strlen` of a NULL string
  (a missing XSTR id 114-136 at a level change): the Rust calls `abort()`, so the game ends at the same point.
- `localize_load_level_table`: a level name longer than the 64-byte section buffer overflows the C++ stack; the Rust
  cuts it. The section's lowering loop keeps the original's `i < section[i]` defect (it stops at a byte >= 0x80).
- A language outside 0..2 (never set: only `localize_init` calls `set_language`, with 0): the Rust reads entry 0.
- The C++'s uninitialised stack text buffers (parse_string_line, load_names, load_level_table): the Rust's are zeroed.

**Step 4, dual calls: struck.** The one open function, `localize_load_names`, loads a file, and docs/tools.md says file
loaders must not be listed for `[Hybrid] Dual=` (heap memory is not copied; a loader hung the heap in tests). Every
other function byte-matches Sum.exe, so a dual call would compare identical code. No request to the game agent.

## Design: who owns what

| Build | The unit | The data | `localize_strings`, `localize_french_punct` | Public functions |
|---|---|---|---|---|
| plain | the C++ | C++ | C++ | the C++ |
| `--rust` | compiles to nothing (`#if !defined(RUST_LOCALIZE) \|\| defined(RUST_LOCALIZE_CHECK)` around it) | Rust statics | Rust (`#[no_mangle]`, 16-byte aligned) | glue forwards to `rs_localize_*` |
| `--rust-check` | the C++ instance: every function and global renamed `cpp_*` (`LOCALIZE_RUST_RENAMES`) | each instance its own | Rust's storage, written by the C++ instance | glue runs both, returns the C++'s |

- **One library for both Rust builds.** `link-build.mjs` links the same `libpathfinding.a` into `--rust` and
  `--rust-check`, so the Rust always exports `localize_strings` / `localize_french_punct`. In the check build the C++
  unit therefore does not define them (two `#ifndef RUST_LOCALIZE_CHECK` lines) and writes into the Rust's storage,
  so **every caller, XSTR readers included, sees the C++ instance's text** in the check build, as the brief asks. The
  Rust instance then works on a private shadow table and flag (`rs_localize_set_shadow(1)`, set by the check glue
  before its first call) and prints nothing (the C++ instance prints "Setting language to ..."). (The advisor
  expected XSTR readers to see the Rust's array in the check build; the shadow avoids that.)
- **Pointers handed out.** Every pointer the Rust hands out (slots, table texts, the string pool, "INVALID", the
  language names) is inside a Rust static, so it never moves. Nothing is freed: the level pool is emptied only by
  `clear_level` (from `localize_level_init` at a level change), exactly when the C++'s is, and the text buffer, the
  string pool and the non-level pool are never reset (a second `localize_init` appends, as in the C++). So a caller's
  pointer (dialogue_box keeps `localize_topic_name`'s result; living_entity `strcpy`s `localize_script_name(buf)` onto
  itself) lives as long as in the C++. In the check build the callers get the C++ instance's pointers, which live in
  the C++'s statics and its string pool's heap block, unchanged from the plain build.
- **Capacities as the 64-bit C++:** text 0xa000, string pool 0xa800, node pools 0x5000 / 0x7000 (POOL64), the node 24
  bytes rounded to 32, strings rounded to 16, the same unsigned arithmetic. The leaks and quirks are kept: a duplicate
  table_add leaks its node and copy; set_string advances by the length before unescaping; a full buffer leaves the id
  pointing at unwritten text. So the pools fill at the same call as in the C++ (the state comparison checks the
  offsets).
- **File loading** goes through extern "C" shims to the C++ TextFile (a TextFile constructed and opened, then closed
  and destroyed, in a static slot of the glue: no heap, so the game's `operator new` and its current Mempool are not
  touched). The C runtime's `tolower`, `strtol` and `_stricmp` are called as the C++ calls them. In the check build
  each instance's loads run open-to-close one after the other (the common block has two nesting levels).

**Proof that the `--rust` exe has no C++ definition of the data (Observed, llvm-nm and the link map, 22:20):**
- `llvm-nm --defined-only build/link-exp-clang-x64-rust/obj/vsdk_unnamed_localize_0x503f60.obj`: only `@feat.00`;
  the object's `.text`, `.data` and `.bss` are all of size 0 in `Sum-exp-clang-x64-rust.map`.
- The glue object defines only its own file statics (`tf_used`, `tf_store`, the report's counters and ticker, the
  dump's line buffer); no unit data.
- The map: `localize_strings` (0x1f40 bytes, 16-aligned) and `localize_french_punct` are in
  `pathfinding-*.rcgu.o:(.bss$localize_strings)` / `(.bss$localize_french_punct)`; the Rust's `TEXT` (0xa010),
  `STRING_POOL` (0xa800), `NON_LEVEL_POOL` (0x7000), `LEVEL_POOL` (0x5000), `TABLES`, `S`, `LANGUAGE_NAMES`,
  `INVALID` are in the same object; no symbol `localize_topic_table`, `localize_language`, `localize_pool_*`,
  `localize_string_pool`, `localize_current_pool` or `localize_max_string_id` is defined anywhere (0 lines).
- The check build's unit object defines the `cpp_localize_*` globals and its static buffers, and has
  `U localize_strings` / `U localize_french_punct` (resolved to the Rust's).

## Check mode (`--rust-check`)

Every public call runs the Rust instance, then the C++ one, compares, and returns the C++ result:
- the lookups (`topic / item / quest / script_name`, `table_lookup` with the matching Rust table): the result's
  class (the argument itself = not found, a table entry, "INVALID" for NULL) and its bytes: in English a translation
  usually equals its key, so bytes alone would miss a found / not-found difference;
- `string_or_invalid(p)`: a slot of the public table maps to the same slot of the Rust instance's table; class and
  bytes; `get_string_ptr`: the slot index and its text; `hash`, `stub_ret0`, `get_language_name(_buf / _code_buf)`;
- in-place arguments (`unescape`, `remap_charset`, `set_string`) are copied for the Rust instance (8 KB; a longer
  text runs the C++ alone, counted);
- the loads and state changes (`init`, `set_language`, `load_strings`, `load_names`, `load_non_level`,
  `load_level_table`, `clear_level`, `level_init`, `set_string(_raw)`, `strdup`, `table_add`, `add_if_missing`)
  compare the **whole state** afterwards: the flags, the current pool, the text buffer's use, the string pool's
  length and count, both node pools' size and offset, all 1000 slots (text, and the offset in the text buffer when in
  it) and the four tables bucket by bucket in chain order (hash and text);
- `parse_string_line` is trace-only (both instances would read the same TextFile); the Rust's copy runs inside its
  own loads and is compared through their state.
The functions that nest are none (the module calls no other module); a round-2 module that calls a lookup inside its
own snapshot sees no write except the counters (lookups change no instance state; `remap_charset` writes the caller's
text once, from the C++).

`localize_init` runs from LoadSettings, before the first frame; its comparison is logged when it differs (exp_log
reads its ini switch itself), and the first-frame banner repeats the result ("init compared, identical" / "DIFFERS").

**The dump (both Rust builds).** With the environment variable `SUMMONER_LOCALIZE_DUMP=<file>` (an environment
variable, not an ini key, so no settings name changes), `localize_init` and every `localize_level_init` append the
public instance (C++ in the check build, Rust in `--rust`) to `<file>`: `== localize <when> (language, french_punct)`,
then `s <id> @<offset in the text buffer> <text>` for the 1000 slots and `t <table> <bucket> <hash> <text>` for every
node. The check build also writes the Rust instance to `<file>.rust`. Text is printable ASCII with `\xHH` for the
rest. Slots past a full buffer are printed by offset only.

## Function ledger

All 28 compiled functions are ported. Left in C++: none of the 28. Not ported (replaced): the 8 static-initialiser
thunks 0x503f60-0x503fd0 (the two Mempool initialisers, StringPool(0xa800), its atexit and destructor) become Rust
statics initialised at compile time; the COMDATs 0x505530 (empty Mempool constructor) and 0x505540
(Mempool::ResetOffset) are header inlines.

Coverage classes (coverage.md): (a) reached in a repeatable scenario, where for this module the evidence is the check
build's comparison of every call and the dump, **not** the state trace (which does not see text); (b) the difftest,
with that function's mutant caught; (c) unverified. Reach: `scratchpad/round2/reach.md` (the game agent, C++ build,
19 scenarios incl. its new `inventory-shop` and `screens-journal`; "load" = reached only by the start-up load).

| # | Function | Check build | Reach (scenario calls) | Class |
|---|---|---|---|---|
| 0 | localize_unescape | compared (copy) | 43,031 (load and levels) | a + b |
| 1 | localize_strdup | compared, whole state | 12,505 | a + b |
| 2 | localize_table_add | compared, whole state | 12,505 | a + b |
| 3 | localize_set_string_raw | compared, whole state | 0 (no caller) | b |
| 4 | localize_table_lookup | compared (class + bytes) | 12,353 | a + b |
| 5 | localize_hash | compared | 24,870 | a + b |
| 6 | localize_load_strings | compared, whole state | load | a + b |
| 7 | localize_set_string | compared (copy), whole state | load (983 per start) | a + b |
| 8 | localize_parse_string_line | trace-only (C++); Rust copy compared through its loads | load | a + b |
| 9 | localize_load_names | compared, whole state | load | a + b |
| 10 | localize_load_non_level | compared, whole state | load | a + b |
| 11 | localize_add_if_missing | compared, whole state | 340 | a + b |
| 12 | localize_load_level_table | compared, whole state | 40 | a + b |
| 13 | localize_clear_level | compared, whole state | 20 | a + b |
| 14 | localize_level_init | compared, whole state | 20 | a + b |
| 15 | localize_init | compared, whole state | load | a + b |
| 16 | localize_topic_name | compared (class + bytes) | 36 (inventory-shop) | a + b |
| 17 | localize_item_name | compared | 9,799 | a + b |
| 18 | localize_stub_ret0 | compared | 0 (no reference) | b |
| 19 | localize_quest_name | compared | 505 (screens-journal) | a + b |
| 20 | localize_script_name | compared | 2,013 | a + b |
| 21 | localize_set_language | compared, whole state | load (English only) | a (English) + b |
| 22 | localize_get_language_name_buf | compared | 0 (no caller) | b |
| 23 | localize_get_language_code_buf | compared | 0 (no caller) | b |
| 24 | localize_remap_charset | compared (copy) | 56,628 (English: no change) | a (English) + b (German, French) |
| 25 | localize_get_string_ptr | compared | 0 (no caller) | b |
| 26 | localize_string_or_invalid | compared (class + bytes) | 1,284 (screens-journal) | a + b |
| 27 | localize_get_language_name | compared | load | a + b |

Counts: 28 ported, 27 compared in check mode (two instances), 1 trace-only, 0 left in C++. Class: 23 (a) pending the
lead's runs (and also (b)), 5 (b) only, 0 (c). **The game runs in English only** (nothing calls `set_language` with
another language), so the German and French remaps, `localize_french_punct = 1` and the translated sections are
class (b) only; the 48-level dump proves nothing about them.

## The difftest (Observed, 22:33)

`node tools/rust-localize-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all] [--cpp-unit FILE]`. Two live
instances as in the check build (the unit with RUST_LOCALIZE_CHECK, the Rust module compiled alone in shadow mode, the
glue for the file shims and the whole-state comparison, the real `vsdk/stringpool.cpp`, a stand-in TextFile over
synthetic tables, case-insensitive Accept as `vsdk/parse.cpp`'s). Each case: random strings.tbl / item / quest / topic
/ script tables (escapes incl. malformed `\x` digits and a trailing backslash, the remap bytes, '#' in topics, the
remap exceptions 935 / 936 / 942 / 944, the keys `add_if_missing` looks for, levels missing from a translation,
translations with fewer or more lines than the English, 1 case in 20 with tables large enough to fill the text buffer
and the non-level node pool), then init, a language (0-2), the non-level load, two level changes (names with capitals,
an unknown level, a byte >= 0x80 for the lowering defect), the lookups, the pure functions, the slots, every language
with its remap both ways, and `clear_level`.
- **2,000 cases: 439,846 compared calls, 0 differences** (2.6 s); 107 cases with large tables.
- **Negative controls: 28 of 28 mutants caught** (`--mutate all`, 300 cases each; one one-line change per function in
  a copy of the unit, each seen in its own row: e.g. unescape 801, hash 5,369 (the sign extension), set_string's
  `case 942` 46, add_if_missing 3,407, clear_level 498, remap's `\xdf` 367 differences). An extra control moving the
  room test 3,000 bytes was seen in every large-table case (107 of 107): the full-buffer path is exercised.
- The generator keeps the text buffer from filling to its last byte (it simulates the room test over the sections in
  load order and makes a string that would fill it one the test refuses), because the C++ instance would then act out
  the original's overflow (step 3) and corrupt its own pool pointer; a check counts such cases ("cut at a full text
  buffer": 0).

## Results of the required checks (Observed, 2026-12-13)

- `cargo test --release`: 43 passed (two new: the hash's rol-6 / sign extension, the German and French remap).
- Builds, all `unresolved 0; multiply defined 0`: x64 clang plain, `--rust`, `--rust-check` (rebuilt after the last
  glue change, 22:33), and `--config fixed` (VC6).
- `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt`: 5,618 matched, **0 lost**.
- `node tools/check.mjs`: 0 errors, 0 warnings (its sweep: 5,618, 0 lost).

## What the lead must run

1. The scenarios on `--rust-check` with `[Debug] ExperimentalLog=1`: `grep "rust localize" experimental.log` must show
   no `differs` line, and the counters (compared calls per function) show what ran. The state trace is not the test
   here (it does not see text); the plain-vs-`--rust` frame comparison still checks that nothing else changed.
   Especially the game agent's `inventory-shop` and `screens-journal` (lookups) and the new `localize-levels.txt`
   (three level changes in one run).
2. The 48-level soak on `--rust-check` with `SUMMONER_LOCALIZE_DUMP=<file>`: no `differs` line, and
   `cmp <file> <file>.rust` (the C++ and Rust instances, byte for byte). Then the same soak on `--rust` with another
   dump file, and `cmp` of the two C++/Rust dumps: the Rust build's own text over every level.
3. Optional: `node tools/rust-localize-difftest.mjs --cases 20000` and `--mutate all`.

## Open risks and notes for the merge

- **Unknown:** whether the real strings.tbl fills the text buffer (then the C++ build overwrites the byte after it;
  the Rust does not). The dump's offsets answer it.
- In the check build, the C++ instance writes into Rust-owned storage for the two public globals; that is by design
  (callers must see the C++'s text), but it means the check build is not "C++ data only" for those two arrays.
- `rs_localize_reset_for_test` is in the game library but only the difftest calls it.
- No shared file was changed. A shared change that would help: none needed.
