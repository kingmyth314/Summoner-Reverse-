# parse_strings: round 5 notes (2026-12-15)

*Renumbered at the merge (2026-12-15): D27551-D27552 are now D27231-D27232, in DECISIONS.md; this page uses the new numbers.*

Module `parse_strings` (slot `RUST_PARSE_STRINGS`): three leaf units.
- `src/decomp/vsdk/parse.cpp` (Sum.exe 0x515960-0x5172eb): the table parser, class `TextFile`, and its to-text helpers.
- `src/decomp/vsdk/unnamed_string_0x5566e0.cpp` (0x5566e0-0x558337): the vsdk `String` class and `TextBuffer`.
- `src/decomp/vsdk/plainstring.cpp` (0x514ec0-0x515955): the plain C string helpers.

The units have 140 functions in all (51 + 69 + 20). 103 are ported.

Files:
- `src/rust/pathfinding/src/parse_strings.rs`: the Rust.
- `src/decomp/modern/rust_parse_strings.cpp`: the glue.
- `src/decomp/include/engine/rust/parse_strings_rust.h`: the reference classes, the exports and the function table.
- The rename windows in the three units.
- The difftest: `tools/rust-parse_strings-difftest.mjs`, `src/rust/pathfinding/src/parse_strings/difftest.cpp` and
  `difftest_root.rs`.

## Times (Observed, from the clock, 2026-12-15)

| Step | Time |
|---|---|
| Start (step 0: base 3dfb832 checked; Sum.exe and hybrid-addrs.txt copied) | 21:25 |
| End of the pre-port check (D27231 / D27232 committed, strict sweep 0 lost) | 21:33 |
| Rename windows in the three units (strict sweep 0 lost) | 21:41 |
| First build of the Rust (`cargo check` of the crate, the module's first compile) | 21:46 |
| Glue and difftest written | 22:01 |
| Difftest: 0 differences (after three harness faults, none in the Rust or the C++) | 22:12 |
| `--rust` link build: unresolved 0, multiply defined 0 | 22:28 |
| `--rust-check` link build | 22:36 |
| Plain x64 and VC6 fixed builds | 22:48 |
| Mutants: 103 of 103 caught (with the real tables) | 22:51 |
| Mutants: 103 of 103 caught (synthetic only, the default command) | 23:01 |
| End | 23:03 |

The build lock was the slow part: most grants waited 3 to 5 minutes (173 to 283 s), because up to ten agents queued at
once.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed).**
- 139 of the 140 byte-match (`vc6-matches.txt`).
- The one that does not is `TextFile::ParseUInt` 0x516380, the only `likely` tag of the three units.

**Step 2, read against the disassembly (`node tools/asm.mjs fn`, Observed).**
- **0x516380 `ParseUInt`.** The same semantics as the C++:
  - `0x` / `0X` then the `strchr` loop over "0123456789abcdefABCDEF" (0x5a7a94);
  - the three digit forms (`(v - 3) << 4 + c`, `v << 4 + c - 0x57`, `v << 4 + c - 0x37`);
  - the decimal loop `c + 2 * (5 * v) - 0x30`;
  - `Error("a uint")` (0x5a7aac) when no digit was read.
  The difference is layout only (the first-char test is shared between the two paths).
- **The x87 order (the D27200 lesson).** The units hold three float sites; each was read in the original and in the
  64-bit build's clang output (`clang -S` of the unit with the player build's flags):
  - **`ParseFloat` 0x516460 (D27231, a decompilation error of the 64-bit build).**
    - The original keeps `frac` and `scale` on the x87 stack through the digit loop: `fld 0.0f; fld 0.1f`, then per
      digit `fild; fmul st, st(1); faddp st(2); fmul dword [0.1f]` (0x51648a-0x5164c9), at the game's 53-bit
      precision (DECISIONS.md, the `fimul` notes: "53 bits in the game").
    - It returns `frac + whole` (`fiadd`) unrounded in st(0).
    - The 64-bit build rounded both locals to float at every digit (`cvtsd2ss` after `addsd`, `mulss` for the scale;
      Observed in the clang output).
    - Fixed under `MODERN_BUILD`: the locals are doubles; VC6 bytes unchanged.
    - `MODERN_BUILD` is every clang build, the 32-bit one (x87, `-mfpmath=387`) included. There the double locals
      give the original's code again (Inferred). The 32-bit clang exe was not built in this round.
    - **This changes the plain x64 build.** Every fractional value of every table that differed in the last place now
      parses as the original. The lead's traces of plain before the round against plain after it will differ in many
      scenarios. The check: revert 73c5239 alone, and they should be identical again (Inferred; not run).
    - Every fractional number of every table reaches this function. Inferred: the 64-bit build parsed some of them one
      unit in the last place off the original.
  - **`byte_count_to_string` 0x515760 (D27232, 64-bit build).**
    - The original passes the unrounded `bytes * (1/1024)` to `sprintf` (`fild; fmul; ... fstp qword`).
    - The 64-bit build rounded `kb` to float first, which changes "%.2f" for some counts of 16 MB and more (Inferred
      from the formats).
    - Fixed the same way.
  - **`String::format_bytes` 0x557c90** (not ported: it returns a String). The original stores `kb` with `fst dword`
    and compares the unrounded value; the 64-bit build does the same (`ucomisd` on the unrounded double, the rounded
    float for the MB branch). No difference.
  - **`String::to_float` 0x556df0.** The original returns `atof`'s double in st(0) without rounding; the 64-bit build
    rounds it to float at the return. The same for `ParseFloat`'s return.
    - This is a difference only for a caller that uses the value in an expression before storing it to a float.
    - Callers are outside this module; not checked (Unknown).
- Both fixes are one commit (73c5239), before the port. The strict sweep of the three units: 139 matched, 0 lost.
  The two D numbers are "round 5, parse_strings, to renumber at merge".

**Step 3, undefined behaviour, and what the Rust builds do.**

All of these are kept as the C++ does them: raw reads and writes, no index check. The Rust counts each case in an
event slot after the 103 functions, shown in the report's `events:` line. None is changed in any build.
- `TextFile::Error` copies 40 bytes from the cursor, past the terminator near the end of the text (an out-of-range read
  of up to 39 bytes). Event "error past end". Error never returns in the game (a message box, then exit).
- `ParseInt` / `ParseUInt`: `strchr` also finds the terminator, so a hex number at the very end of the text takes the
  NUL as a digit and reads on past it while the bytes are hex digits (event "hex NUL").
- `ParseMultiline`: the trailing-whitespace trim has no lower bound; with the terminator right after the skipped
  whitespace it walks before the start and the length goes to 0 or below (event "multiline before start";
  `assign_n` with a negative length then takes the whole rest).
- The list parsers do not check `max_count` (event "list over max"). The Rust writes past the end as the C++ does.
- `stristr` overflows its two 512-byte stack copies for strings of 512 chars or more (event "stristr long").
- `wide_charmap_to_string` leaves the byte of an unknown wide char unwritten (event "wide unwritten").
- `String::empty` reads through a NULL `buf` when `max_len > 0` (after `trim_left` / `trim_right` freed an all-blank
  string). It is a crash in both; the Rust keeps the read (`read_volatile`) and counts it first (event "empty NULL buf").
- Signed overflow in `ParseInt` (`value * 10 + c` for more than 9 digits): clang emits wrapping `imul` / `lea`; the Rust
  wraps (Inferred from the clang output; `-fwrapv` is not set, so the C++ is formally UB).
- `ParseFlags`' `1 << i` for `i >= 32` (more than 32 names): the Rust uses x86's masked shift (`wrapping_shl`), as clang emits.
- `gr_string_truncate_ellipsis` writes before its buffer when the width limit is narrower than "..." (the index
  `strlen - 4` wraps). The Rust uses the same wrapping index.
- `int_to_string`, `float_to_string` and friends `sprintf` into 32 / 64-byte stack buffers; a huge float overflows
  them in both.

**Step 4 (dual calls against the original).**

**Struck, with the reasons (Inferred from the sources and the reach).**
- 139 of the 140 functions byte-match, so their VC6 build is the original's code; a dual call adds nothing for them.
- The one that does not match, `ParseUInt` 0x516380, has no caller: no call of it outside parse.cpp in the decomp
  tree (grep), and 0 calls in reach.md. A dual call would never trigger.
- The two fixes (D27231, D27232) are in the clang builds only. Dual calls run the VC6 code, so they cannot see them.
- **A request to the lead instead.** The repeatable runs of the table-loading scenarios (below), plain before and
  after the fix commit 73c5239. They show what D27231 changes in the 64-bit build: a parsed float one unit in the last
  place, now as the original.

## The function ledger

The reach is from the game agent's `scratchpad\round5\reach.md` (final, 86 scenarios; the call counts below are
over all of them).

Coverage classes:
- **(a)**: reached by scenarios.
- **(b)**: covered by the difftest, with that function's mutant caught.
- Every function also has a mutant (`--mutate`), class (a) ones included.
- No function is class (c).

Check mode:
- **c** = compared in `--rust-check`;
- **t** = trace-only.

**plainstring.cpp: 18 ported, 2 left in C++.**

| Function | Check | Class | Notes |
|---|---|---|---|
| is_blank 0x514ec0 | c | a (14,195 calls) | |
| trim_leading_whitespace 0x514f00, trim_trailing_whitespace 0x514f60 | c | b | aliasing (dest == src) mirrored on the scratch |
| trim_whitespace 0x514fb0 | c | a (339) | |
| int_to_string_with_commas 0x5152a0 | c | a (1,200; writer-statscreen) | |
| gr_string_truncate_ellipsis 0x5153b0 | c | a (300; screens-journal) | gr_get_string_size runs on both sides; its only write is gr_current_font, which ends the same |
| strcat_char 0x5154d0, strlwr 0x5155e0, strupr 0x515620 | c | strlwr a (33,520); others b | in place: the Rust works on a copy |
| stristr 0x515500 | c | a (53.3 million) | the hottest function of the module; pure, compared every call |
| int_to_string, int_to_hex_string, float_to_string, byte_count_to_string, vector3_to_string_buf, ptr_to_hex_string (0x515660-0x515880) | c | b | byte_count_to_string holds D27232 |
| string_to_wide_charmap 0x5158d0, wide_charmap_to_string 0x515910 | c | b | the scratch starts as dest (unwritten bytes) |
| format_indented_column 0x515030, format_indented_column_b 0x515170 | left | | variadic |

**unnamed_string_0x5566e0.cpp: 42 ported, 27 left in C++.**

None of the unit's 69 functions is called in the 86 scenarios (reach.md). So every ported one is class (b).

| Function | Check | Class |
|---|---|---|
| assign_n, assign_char, alloc, free (0x5566e0-0x5567d0) | c (heap only) | b |
| c_str, size, empty, is_blank (0x5568c0-0x556910) | c | b |
| to_lower, to_upper (0x556950, 0x556990) | c (heap only) | b |
| find_nocase 0x556cb0, to_float 0x556df0, clear_thunk 0x556e30 | c | b |
| trim_left, trim_right, trim (0x556d50, 0x556db0, 0x556e10) | c (heap only) | b |
| operator= (String, const char *, char) 0x556e40 / 0x556ea0 / 0x556f30 | c (heap only) | b |
| the 18 comparisons 0x557570-0x557a60 | c | b |
| operator[] 0x557ab0 | c | b |
| TextBuffer clear, get_text, get_length, append (0x5581a0-0x5581e0) | c | b |

"Heap only" means compared when no mempool is current, and the C++ alone otherwise (the glue's header comment;
counted as "pool-skipped").

Left in C++:
- the five constructors and the destructor (0x5567f0-0x5568b0);
- substr, left, right, mid (0x5569d0-0x556c00): they construct the String they return;
- the five operator+ (0x556f70-0x557360) and operator+=, append_char (0x557420-0x557500): temporaries with destructors;
- from_int, from_hex, from_float, format_bytes, String_from_vector3, from_hex_b (0x557ae0-0x558080): String by value;
- TextBuffer's constructor and destructor (0x558110, 0x558180);
- TextBuffer_printf 0x558300: variadic.

**parse.cpp: 43 ported, 8 left in C++.**

| Function | Check | Class |
|---|---|---|
| SkipBlockComment, SkipWhitespace, SkipToNextLine, SkipTo, SkipPast | c | a |
| GetPosition, SetPosition, Rewind | c | a |
| Accept, Expect, Peek, AtEnd, ReadLine | c | a |
| ParseInt, ParseFloat, ParseVector, ParseMatrix, ParseString, ParseTypeString, ParseIntList | c | a |
| SkipSpaces, SkipToWrap, SkipPastWrap, CopyUntil | c | b |
| SkipLine, SkipWhitespaceAndLine, ReadNextLine, AcceptQuoted, ParseBool, ParseUInt | c | b |
| ParseDelimitedString, ParseMultiline, ParseMultilineJoined, ParseStringList, ParseFloatList, ParseFlags | c | b |
| bool_to_cstr, vector3_to_cstr, matrix3_to_cstr | c | b |
| Close | t | a (37,105) |
| Error | t | b |
| file_write_text_block | t | b |
| file_blast_into_buffer | t | b |

Notes on the parse.cpp rows:
- SkipWhitespace has 18.2 million calls; Accept 8.7 million.
- ParseIntList is compared only without a lookup callback: with one it runs the C++ alone.
- The String out-parameter functions (SkipLine, SkipWhitespaceAndLine, ParseDelimitedString, ParseMultiline,
  ParseMultilineJoined, ParseStringList) are compared on the heap only.

Why the trace-only ones:
- Close frees the common block.
- Error never returns: a message box, then exit, so it cannot run twice.
- file_write_text_block writes a file.
- file_blast_into_buffer reads the packfile into the buffer.
- The difftest compares all four directly, through their logged calls.

Left in C++:
- the two constructors and the destructor (0x515960, 0x515970, 0x5159d0);
- Open 0x515d20: a File local with a destructor;
- Checksum 0x516c70: a Crc32 object; the body is the Crc32 unit's two calls;
- bool_to_String, vector3_to_string, matrix3_to_string (0x516ca0-0x516e80): String by value.

**Counts:**
- 103 ported: 99 compared, 4 trace-only.
- 37 left in C++.
- Coverage: 27 class (a), 76 class (b), 0 class (c).

## Why copies and not rg_snapshot

The objects these functions write belong to their callers: a TextFile on the caller's stack, Strings and their heap
buffers, destination buffers of unknown size. A snapshot saves and restores byte ranges. That would restore a String's
`buf` pointer after the Rust side had freed and replaced it (a double free), and it cannot save a buffer whose size it
does not know. So the Rust gets its own copies (the TextFile's 0x58 bytes, deep copies of Strings, scratch buffers) and
the C++ runs on the real objects; nothing has to be written back.

## Traps (Observed while porting)

- **A macro cannot rename an operator, and the sweep needs the address comment right above the definition** (a `#`
  line between them hides the function: `tools/lib/vc6obj.mjs` `sourceFunctions`). So:
  - String's operator= and operator[] keep their names as members of `String_ps_cpp`; the class-name macro
    (`#define String String_ps_cpp`) gives the derived class its own copy assignment;
  - the 18 comparisons are wrapped in `namespace ps_cpp { ... }` (the `#ifdef` lines are outside the comment blocks).
- **The windows cover runs of functions**, so a C++ reference body calls the reference of a sibling in the same window
  (cpp_SkipToWrap calls cpp_SkipTo). Calls to functions outside the window go through the public name.
- **String objects in the glue and the difftest are raw bytes, never `String` locals.** A `String` local runs the
  constructor (`assign_n`, a ported function) and the destructor (`free`) through the check wrappers.
- **`__builtin_longjmp` (the difftest's DebugError stand-in) restores only the frame and stack pointers.** Whatever
  the code after the jump reads must be in statics (`run_s`).
- **Through the check glue, an Error in a nested call is the Rust's, on a copy.** The C++ reference of SkipPast calls
  Expect; in check mode the Rust errors first, on its copy, and the real TextFile keeps the C++'s state from before
  Expect. That is no difference in the game (Error exits). The difftest therefore runs the reference with the glue's
  depth guard set, so its nested calls are C++ alone (`rust_parse_strings_test_depth`, test only).
- **`alloc` leaves the buffer past the terminator uninitialised.** The glue compares a String's text and terminator
  only. The difftest also compares the defined tail up to max_len, except after alloc.
- **TextBuffer: an append with more newlines than the buffer holds drops "past the end".**
  - What happens: the drop loop runs to `i == length` and copies from past the terminator.
  - The length becomes -1.
  - The strcat after it can then write past `size`.
  - This is the original's behaviour; with external buffers smaller than the overrun text, the overrun message also
    overflows.
  - The event slot counts it: 2,180 to 2,252 times per 3,000-round difftest run, on purpose.
  - Not seen in the game: the unit is never called in the 86 scenarios (Inferred).
  - The glue's copy is twice the size and zeroed past it, so a check cannot corrupt the heap.
- **The cargo test build links no C++.** The module is `#![cfg(not(test))]`; the difftest builds it alone.

## Check results (Observed, 2026-12-15)

**Difftest** (`tools/rust-parse_strings-difftest.mjs`).
- The texts:
  - synthetic tables of the token kinds the game's tables use;
  - the seven tables round 4's writer dumped from the game (items, spells, cutscene, four level scripts), read as bytes;
  - random truncations of each.
- What is compared:
  - every ported function directly (the Rust export and the C++ reference body, each on its own copy, under a
    DebugError stand-in that records the message and jumps out, so the error paths are compared too);
  - then through the check-mode glue.
- Runs:
  - seeds 1, 2, 3 with 300 rounds: 0 differences;
  - seeds 11 and 12 with 3,000 rounds (10 s each): 0 differences.
- Seed 11's cases per function: at least 6,190 for every TextFile function, about 105,000 to 270,000 for the String
  functions, about 30,000 for TextBuffer, 120,000 for plainstring, and 3,000 each for the two trace-only free
  functions.
- The events in a 3,000-round run: Error's copy past the end about 46,000; hex NUL 6 to 24; multiline before the start
  390 to 444; lists over max_count about 350; wide chars outside the table about 156,000; TextBuffer drop past the end
  about 2,200. These are the inputs built to reach them, the same on both sides.

**Mutants.** There is one deliberate one-line change per function in its C++ reference body. **103 of 103 caught**, in
two runs on the final tree:
- `node tools/rust-parse_strings-difftest.mjs --mutate all` (synthetic texts only, the default 100 rounds, no game
  files): 103 of 103, the weakest with 16 differences (Peek), then Accept and gr_string_truncate_ellipsis (18),
  ParseIntList (19), ParseFlags (20);
- `--mutate all --rounds 30 --tables <the writer's folder>`: 102 of 103, the last (String_assign_String) after the
  correction below.
The way there:
- The first pass ran on synthetic texts only, 40 rounds: 95 of 103 caught.
- The eight it missed needed inputs the generator did not build: an exact line length for ReadLine, quoted names for
  AcceptQuoted and ParseTypeString, valid matrices and lists, and String pairs of the same length.
- The walk now tests every token of a text, and gives those hints.
- The String_assign_String mutant first crashed instead of differing: it was put outside a brace-less `if`. Corrected,
  it was caught (320 differences in 952 cases).

**Builds** (through the lock).
- `--config experimental --compiler clang --arch x64 --rust`: 259 units, unresolved 0, multiply defined 0, `.addr`
  written. `llvm-nm`: 105 `rs_parse_strings_*` symbols, and the public names (`TextFile::SkipWhitespace`, `stristr`,
  `String::assign_n` ...) are the glue's.
- The same with `--rust-check`: unresolved 0, multiply defined 0.
- Plain x64 (`--config experimental --compiler clang --arch x64`): unresolved 0, multiply defined 0.
- `--config fixed` (VC6): unresolved 0, multiply defined 0.
- Strict sweep of the three units (`VC6_STRICT=1 vc6-sweep --only vsdk/(parse|plainstring|unnamed_string_0x5566e0)\.cpp
  --check`): 139 matched, 0 lost, after the fix and again after the rename windows.
- `cargo test --release`: 130 passed.

## Code lines

- Rust: 1,784 non-blank, non-comment lines (`parse_strings.rs`). The glue is 1,054 lines and the difftest 1,255.
- Ported C++: about 1,400 of the units' 2,121 lines (the 103 functions).

## What the lead must run

1. **The localize text dump, byte for byte** (round 2's check of the text tables): `SUMMONER_LOCALIZE_DUMP=<file>` on
   the `localize-levels` scenario, plain against `--rust`. Every XSTR text goes through this parser.
2. **The scenarios that reach the parser beyond load**, plain against `--rust` and `--rust-check`:
   - `characters-levels`, `localize-levels` (48 levels of tables each);
   - `cutscene-console`, `evil_joseph-fight`, `khosani-lab` (level loads mid-run).
   In the check build, the `rust parse_strings:` lines must show 0 differences.
3. **Check-mode cost.** `stristr` (53.3 million calls over the 86 scenarios) and `SkipWhitespace` (18.2 million) are
   compared on every call, without sampling. Each comparison is a second run of a short function and a 0x58-byte copy.
   Inferred: cheap next to a level load; not measured in the game.
4. **The difftest with more tables** (optional). `--tables DIR` takes any folder of `.tbl` files, for example the
   other tables of the packfile (the writer's `dumptbl.mjs`).

## Open risks

- **The String unit is never called in the 86 scenarios.**
  - Its 42 ported functions are proven by the difftest alone.
  - Its callers are the multiplayer and debug paths (Inferred from the reach).
- **`ParseFloat`'s and `String::to_float`'s return values.** The original leaves them unrounded in st(0); the 64-bit
  build rounds them at the return. A caller that computes with the value before storing it can differ from the
  original in the last place (Inferred).
  - `ParseFloat` has 84 call sites outside parse.cpp (grep, Observed). 69 store the value straight into a float or
    discard it: no difference.
  - 15 use it in an expression first (found with a pattern grep; that it finds all is Inferred). These are the
    candidates, for the lead (not this module's files):
    - boss_ai.cpp:723 (`cos(x * 0.017453292f)`);
    - characterinfo.cpp:1205, 1267, 1269, 1462, 1574, 1575, 1576 (products, casts to ubyte);
    - items.cpp:466, 468, 530;
    - spells.cpp:229, 327, 328, 329.
  - `String::to_float` has no caller in the game units (grep).
- **Mempool-time calls are not compared.** A String-writing function called while a mempool is current runs the C++
  alone in the check build, so those calls are covered by the difftest only. The report counts them as
  "pool-skipped".
- **The check copies of CopyUntil and the lists are bounded.** CopyUntil copies to its match without a size check, and
  the glue's scratch is 64 KB. The list copies hold max_count + 64 elements. A table beyond those bounds would
  overflow the check build's copies; the C++ would overflow the caller's buffer the same way.
  - The only list caller in the game is items.cpp:565, `tf.ParseIntList(list, 8, 0)` into `int list[8]` (Observed):
    the true size, and no lookup.
  - CopyUntil has no caller in the 86 scenarios (reach.md).
