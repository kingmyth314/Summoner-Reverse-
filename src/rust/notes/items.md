# items (Rust port round 3, 2026-12-14)

Unit: `src/decomp/game/items.cpp` (Sum.exe 0x449d90-0x44d9ee): the item types (lookups, the identified flags, freeing
the meshes), the item record pool (`items_init_pool`, `item_alloc`, `item_free`, the `item_create*` functions), the
equip requirements, the item info popup text (`ring_format_info`), the item paging at level load / unload, the display
name and `hero_model_index`. 1,217 code lines (non-blank, not a `//` comment); 741 of them in the 29 ported functions,
408 in the two table parsers that stay C++.

Files: `src/rust/pathfinding/src/items.rs` (942 code lines), `src/decomp/modern/rust_items.cpp` (glue),
`src/decomp/include/engine/rust/items_rust.h` (layout asserts, cpp_ / rs_ declarations), the rename windows in the
unit, `tools/rust-items-difftest.mjs` with `src/rust/pathfinding/src/items/{difftest.cpp,difftest_root.rs}`,
`tools/repro/items-popup.txt`.

## Times (from `date`)

| Step | Time |
|---|---|
| Start (step 0: c1d8f89 already an ancestor; Sum.exe copied) | 16:39 |
| Pre-port check done (steps 1-3, the initialisers read last) | 16:54 |
| First build of the Rust (`cargo build`, the crate with items.rs) | 16:50 |
| Difftest 0 differences in 100,000 cases | 17:03 |
| Every mutant caught (29 of 29; 25 of 25 through the check wrappers) | 17:09 |
| First link build (`--rust`, through the lock) started | 17:10 |
| Builds and the sweep done (all through the lock) | 17:28 |
| End | 17:30 |

## Pre-port check (rust-port.md, "Before porting a module")

1. **Open functions (Observed, 2026-12-14).** Of the 31 functions in `vc6-matches.txt`, one does not byte-match:
   `items_parse_table` (0x44a090, `Confidence: likely`). The other 30 match and are tagged `exact`. Also tagged
   `likely`: the three localize slot initialisers `init_strptrs_8ec9c4` / `_8ec9e0` / `_8ec9e8` (0x449da0, 0x449e00,
   0x449e30; static initialisers, not in the match list, not ported). The unit has no `FIXED_BUILD`,
   `EXPERIMENTAL_BUILD` or `_WIN64` branch; `MODERN_BUILD` only changes `RING_TEXT` (a translated line printed through
   `"%s"`, so a `%` in a translation is not a format) and `POOL64` the pool buffer's size.
2. **Read against the disassembly (Observed).**
   - `items_parse_table`: a byte diff of our VC6 listing against Sum.exe (relocations masked; scratch script, the
     cached `sum.asm` is out of step after the jump tables there) leaves 16 rows. Two (`+4ac`, `+dc2`) are `cmp esi,
     imm32` against `skill_names + 0x90` (the end of the 36-name loop: 0x595b64 + 0x90 = 0x595bf4, the original's
     immediate), a relocation with an addend. Four (`+0`-`+10` of the second listing) are the EH funclet. The nine
     real rows, `+add`-`+b06`, are register swaps (edx / ecx / eax) in the armour-texture address computation
     (`[hero + part*4 + k]`) with the same displacements and the same operations. Same size (4,464 bytes), same
     instructions elsewhere, no x87 difference: **no behavioural difference**.
   - The three initialisers (`tools/asm.mjs fn`): every stored slot address is `localize_strings` (0x25cd4dc) + 4 x
     the id in the source (106, 108, 102, 250-253; 254, 255; 256-273). They match.
   - The rest byte-match. What was read instead is the clang x64 assembly of the unit, for the port (below, "Traps").
3. **Undefined behaviour of the original, kept as it is in both languages (Inferred from the code; none fixed):**
   - `item_alloc` does not test for an empty free list (a NULL head is dereferenced). 1,224 records.
   - `ring_format_info` writes into `ring_info_text[0x200]` and into a 0x100 stack line with `strcat` / `sprintf` and no
     bound; a long description or many modifiers would run past them. The difftest keeps its texts under the limit
     and checks that (0 times at the end).
   - `gr_split_str` can write `offset_array[max_lines]`, one past the caller's 16-entry array, when a text has 16
     lines or more (gr_font.cpp, the `'\n'` case). Where that lands in the C++ frame is clang's choice; the Rust's
     arrays have a 17th slot. Counted as an event (`ring_format_info split a text into 16 lines`, expected 0 in the
     game; the difftest makes it happen on purpose: 52 in 100,000 cases).
   - `int_to_string_with_commas` returns NULL without writing when the text does not fit; `ring_format_info` then
     appends its uninitialised `num`. Unreachable (an int has at most 14 characters with commas, the size is 0x7f);
     the Rust's `num` is zeroed.
   - `items_level_load` pages `equipment[5]`'s type for a slot-9 item of a hired or scripted character (a literal of
     the original, noted in the unit) and dereferences it even when `equipment[5]` is NULL. Copied.
   - Unbounded indexes: `skill_table[skill]`, `damage_type_loc_names[id]`, `ring_stat_names[stat]`,
     `spell_display_names[spell]`, `widths[resolution_index]`, `item_page_in(item_type_find("TigerAxe"))` with -1.
     All copied as raw reads (no index check in the Rust, so nothing to count).
   - `1 << weapon_class` for a class of 32 or more is undefined in C; clang emits `bt` (count modulo 32), the Rust
     `wrapping_shl` (the same).
   - `item_paging_find_player_slot` always writes both slots (or loops in DebugError): read, no uninitialised read.
4. **Step 4 (dual calls against the original): struck.** The only open function, `items_parse_table`, reads
   `items.tbl` through a TextFile and allocates into `items_alloc_pool`: the dual-call checker cannot copy a file
   read, and the function stays C++ (below). The reading in step 2 found only register choice. Every ported function
   byte-matches in the shipped configuration, which says more about the 32-bit build than a dual call would; the
   64-bit build has no branch of its own here. No request to the lead.

No C++ fix, so no `D` number.

## How it is ported

- Each `rs_<name>` export behaves as the 64-bit clang build's `<name>`. Calls out of the unit go through the shims
  `rs_cb_it_*` of the glue: the pool's `Init` / `Reset`, the two parsers, `vim_free`, `name_hash_nocase`,
  `Character::skill_allowed` / `get_skill`, `savegame::get_int` / `get_flag`, `int_to_string_with_commas`,
  `localize_string_or_invalid`, `localize_item_name` (the localize module is Rust since round 2: called by its C
  name), `gr_split_str`, `DebugError`, and the item paging functions. The C runtime's `_stricmp`, `strcat`, `strcpy`,
  `strncat`, `strncpy`, `strchr`, `sprintf` and `printf` are called directly: the same CRT symbols the C++ calls (the
  x64 assembly calls `sprintf` by that name).
- The data stays C++'s: `item_types`, `num_item_types`, `item_records`, `item_free_list`, `items_num_allocated`,
  `items_table_checksum`, `items_alloc_buffer`, `ring_info_text` and the three slot tables, reached by name; also
  `game_flags`, `resolution_index`, `localize_strings`, `skill_table`, `spell_display_names` and the two living list
  sentinels. ItemType (0x148 bytes), Character, char_info and skill_info are read through byte offsets (asserted in
  the header); item_info, item_charge_effect, item_mod and item_stat_mod are `#[repr(C)]` mirrors.
- The unit has no member functions: only the free-function window (`#define foo cpp_foo`).
- `items.cpp` owns `item_records`, the item *record* pool (16 / 24-byte records that equipment, inventory entries
  and item objects point at). The item *object* pool that this round's objects agent moves to Rust is objects.cpp's;
  this module does not touch it.

**Left in C++, with the reason:** `materials_parse_table` and `items_parse_table` (a `TextFile` local, whose
destructor closes the file: a destructor local, per the brief); the pool's static initialiser / atexit destructor pair
(0x449ef0-0x449f20) and the three slot initialisers (static initialisers). `items_init`, which calls both parsers, is
ported (it has no local of its own).

## Traps (Observed in the clang x64 assembly, 2026-12-14)

- **The speed line passes the unrounded double.** `sprintf(text, XSTR("Speed: %3.2f\n"), 1.0f / speed)` is `cvtss2sd`,
  `divsd`, and the double goes to `sprintf` without a `cvtsd2ss`: the Rust passes `1.0 / (speed as f64)`. Rounding
  to f32 first would print differently for some speeds.
- **RING_ROUND10** `(int)(float)(int)(x * 10.0f + 0.5f)`: `cvtss2sd`, `mulsd`, `addsd`, `cvttpd2dq` (out of range or
  NaN: `0x80000000`), `cvtdq2ps`, `cvttss2si` (a float of 2^31 gives `0x80000000` again). The negative form is
  emitted as `(-x) * 10 + 0.5` (an `xorps` with -0.0), the same double as `0.5 - x * 10`. Host tests in items.rs.
- **Protection and the Heavy Arms requirement** `(int)(v * k + 0.5f)`: `cvttsd2si` of the double (glue's `cvtt`).
- `1 << weapon_class`: `bt` (see above). The skill tests are single `ucomiss` comparisons (NaN: the C++'s IEEE result,
  the same in Rust).
- `equipment->type - item_types` (stride 0x148 = 8 x 41): exact division (`sar 3`, `imul` by the inverse of 41),
  truncated to the int argument (the same as party_inventory's).
- `stat_mod->value >= 0.0f` compares an int with a float: the same as `>= 0` for every int; `-value` wraps for
  INT_MIN (`wrapping_neg`).
- In the plain build clang inlines `item_type_is_identified` and `character_species_can_use_type` into
  `character_meets_item_requirements` and `item_type_find` into `items_level_load`; with the windows the C++ bodies
  call the public names, so the Rust's order of counted calls is the reference's.
- **The difftest's own trap (Observed):** `__builtin_longjmp` (used to leave `DebugError`'s `for (;;)`) does not
  restore the callee-saved XMM registers on Win64; after a jump the test's vectorised table loop in `main` wrote
  garbage pointers (found with an lldb watchpoint). The C runtime's `setjmp` / `longjmp` restore them.

## Check mode

25 functions are compared (Rust first, outermost call only), 4 are trace-only:
- **trace-only:** `items_init` (reads materials.tbl and items.tbl, allocates into the pool, loads bitmaps),
  `item_types_free` (`vim_free` of every mesh), `items_level_load` and `items_level_unload` (item paging: meshes and
  pools).
- **compared, the snapshot:** the pool functions (`items_init_pool`, `item_free`, `item_alloc`, `item_create`,
  `item_create_by_name`, `item_create_weapon` / `_armor` / `_misc`, `item_create_misc_by_name`): `item_records`
  (29,376 bytes), `item_free_list`, `items_num_allocated`; `item_types_reset_identified`: the whole `item_types`
  (170,888 bytes; the glue raises `RG_SNAP_BYTES` to 196,608 before including `rust_glue.h`, the header's own hook);
  `ring_format_info`: `ring_info_text`; `item_get_display_name`: the caller's buffer as far as the C++ writes it
  (`strlen(localize_item_name(name)) + 1`; that one extra lookup is a pure call of the localize module). The other 14
  only read.
- **Nesting (who runs inside this module's snapshot):** the compared functions call only reads outside the unit:
  `localize_item_name` / `localize_string_or_invalid` (localize, compared lookups), `Character::skill_allowed` /
  `get_skill` with `skill_equip_mod`, `player_from_handle`, `Player::skill_unlocked` (reads; the player and
  characters modules of this round may port them: if one of them writes, this snapshot must grow),
  `savegame::get_int` / `get_flag`, `name_hash_nocase`, `int_to_string_with_commas` and `gr_split_str` (into the
  function's own stack buffers). None draws a random number.
- **The other way round:** party_inventory (round 2) calls `item_free`, `item_create`, `item_type_find` and
  `item_type_is_stackable` from inside its compared pool functions, whose snapshot already covers the item pool;
  this module's depth guard is its own, so those calls are compared here too. `item_create_by_name` and
  `item_type_find` are called from many units (level scripts, AI loot); every caller's snapshot that contains an
  `item_create*` call must cover the item pool (party_inventory's does).
- No sampling: the hottest functions (`hero_model_index` 666,122 calls, `item_type_find` 122,328, `weapon_is_ranged`
  79,135 over the 49 survey runs, reach.md) have an empty snapshot.

## The function ledger and coverage

Coverage classes as in `coverage.md`: (a) ran in Rust in a repeatable scenario with an identical trace, (b) covered by
the difftest with a per-function mutant caught, (c) unverified. **Every function is (b)** (Observed 2026-12-14: 0
differences in 100,000 cases with seed 1 and 300,000 with seed 7; each of the 29 one-line mutants caught;
`--check-glue`: 0 differences, and all 25 compared functions' mutants counted by the wrappers). For (a), reach on the
C++ build is from `scratchpad/round3/reach.md` (49 runs, 2026-12-14); the `--rust` runs are the lead's to do.

| # | Function | Port | Reach in scenarios (C++ build) | Class |
|---|---|---|---|---|
| 0 | items_init | trace-only | load / exit only | (b) |
| 1 | item_types_free | trace-only | load / exit only | (b) |
| 2 | item_types_reset_identified | check | load / exit only | (b) |
| 3 | items_init_pool | check | load / exit only | (b) |
| 4 | item_free | check | 41 runs (2,555) | (b); (a) pending |
| 5 | item_create | check | 36 runs (2,853) | (b); (a) pending |
| 6 | item_create_by_name | check | 28 runs (158) | (b); (a) pending |
| 7 | item_create_weapon | check | 18 runs (1,516) | (b); (a) pending |
| 8 | item_alloc | check | 37 runs (2,910) | (b); (a) pending |
| 9 | item_create_armor | check | 33 runs (678) | (b); (a) pending |
| 10 | item_create_misc | check | 30 runs (716) | (b); (a) pending |
| 11 | item_create_misc_by_name | check | khosani-rooms, combat-golems, combat-skills | (b); (a) pending |
| 12 | item_type_find | check | 17 runs (122,328) | (b); (a) pending |
| 13 | item_type_find_by_hash | check | 20 runs (24,841) | (b); (a) pending |
| 14 | weapon_is_ranged | check | 19 runs (79,135) | (b); (a) pending |
| 15 | item_type_is_stackable | check | 9 runs | (b); (a) pending |
| 16 | character_can_equip_item | check | none; items-popup (new) | (b); (a) pending |
| 17 | character_meets_item_requirements | check | none; items-popup (new) | (b); (a) pending |
| 18 | item_can_destroy | check | none | (b) |
| 19 | item_is_identified | check | 30 runs (19,770) | (b); (a) pending |
| 20 | item_type_is_identified | check | inventory-shop | (b); (a) pending |
| 21 | item_has_magic_info | check | none | (b) |
| 22 | character_species_can_use_item | check | inventory-shop, party_inventory-calls | (b); (a) pending |
| 23 | character_species_can_use_type | check | inventory-shop, party_inventory-calls | (b); (a) pending |
| 24 | ring_format_info | check | none; items-popup (new) | (b); (a) pending |
| 25 | items_level_load | trace-only | localize-levels, camera-modes | (b); (a) pending |
| 26 | items_level_unload | trace-only | localize-levels, camera-modes | (b); (a) pending |
| 27 | item_get_display_name | check | inventory-shop | (b); (a) pending |
| 28 | hero_model_index | check | 47 runs (666,122) | (b); (a) pending |

Counts: 29 ported (25 check mode, 4 trace-only); left in C++: the 2 parsers (destructor local) and 5 static
initialisers. Class (c): none. "Load / exit only" functions run in every scenario at load, so a scenario's identical
trace covers their effect on the world (item types, pool) from frame 0, but no scenario calls them later.

The mutants caught by few cases (20,000 cases each): `hero_model_index` 13, `ring_format_info` 13 (a protection
rounding change: only armour rows whose protection lands near .5 differ), `item_type_is_stackable` 17,
`item_create` 25. Caught, but the evidence for those branches is thinner than for the rest.

## The difftest

`node tools/rust-items-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all] [--check-glue]` (built like the
party_inventory difftest; `IT_DIFFTEST_TRACE=1` names each case on stderr, for a crash). Random worlds: an item type
table of 4-63 types or all 521 (every kind and an invalid one; names: the eight rings, Backpack / Leather Bag / Gold /
TigerAxe in mixed case, `Unknown#Known` and `#...` names, duplicates; slots -1-9; flags; charge effects with maxima
-1-4 and disposable 0 / 0.3 / 1 / 2 / -0.5 / NaN; skill, resist and stat mods with 0, -0, NaN, +-1e6, 3e9, INT_MIN;
status effects; restricted masks; speeds 0, NaN, negative, 0.001, 1000; weights and protection; weapon classes 32-39;
triggered effects; descriptions up to 150 characters, 16 split lines on purpose); the item pool with some records in
use; four characters (types 7 / 9 / 1, flags 0x100 / 0x2000000, species 0-3, -1, 5, 0x57, 0xce, anim class masks,
skill answers incl. NaN and -999999, equipment, attachment 0) in the two living lists; game_flags with and without the
multiplayer bit; resolution_index 0-2; short localize strings with the right format specifiers (and a `%` in a
RING_TEXT line). The mocks log every external call (TextFile, the pool, vim_free, the hash, the skills, the savegame
getters, the splitter, DebugError, the paging). Compared per case: the return value, item_types, the pool, materials,
the checksum, ring_info_text, the characters, the living lists, the name buffer, and the call log. `DebugError` leaves
the `for (;;)` of `items_level_load` with the CRT's `longjmp` (both sides; 628 jumps in 100,000 cases).

Results (Observed 2026-12-14): 0 differences in 100,000 cases (seed 1) and 300,000 (seed 7, 37 s); `--mutate all`: 29
of 29 caught; `--check-glue`: 0 differences, the wrappers counted 0; `--check-glue --mutate all`: the wrappers
counted differences for each of the 25 compared functions (8 to 6,296) and, as designed, none for the 4 trace-only
ones (so that run exits 1).

## What the lead must run

- Out of game (done here): the difftest, `--mutate all`, `--check-glue`, `--check-glue --mutate all` (expected: 4
  NOT CAUGHT, the trace-only ones).
- The builds (done here, Observed 2026-12-14, through the lock): x64 experimental `--rust`, `--rust-check` and plain,
  VC6 `fixed`: unresolved 0, multiply defined 0; strict sweep `--only game/items\.cpp`: 30 matched, 0 lost;
  `cargo test --release` 59 passed.
- In the game: the reach.md scenarios plain against `--rust` and `--rust-check`, and the new
  `tools/repro/items-popup.txt` (pt-08; written, not run: `--frames 2100`). Acceptance: the `--rust` exit report shows
  Rust calls of `ring_format_info`, `character_can_equip_item` and `character_meets_item_requirements`; no
  `rust items: ... differs` line in the `--rust-check` log; the event line `split a text into 16 lines 0 times`.
- A request (shared file): `tools/rust-items-difftest.mjs` belongs in `docs/tools.md` (AGENTS.md), which this agent
  may not edit.

## Open

- `item_can_destroy` and `item_has_magic_info` are reached only by a selected inventory row's buttons (a click on a
  row, `inventory_update_item_buttons`); no scenario does that, so they stay class (b).
- items-popup's calls are developer calls (the shop's info popup path opened by type, not by a click), and which
  types are rings, weapons or armour is Unknown here (the table is not in the repository); if no type in 0-359 is a
  weapon or armour, the inventory rows call nothing new.
- **Merge risks** (Inferred): if the characters or player module makes `Character::get_skill` /
  `skill_equip_mod` / `Player::skill_unlocked` write anything, `character_meets_item_requirements` and
  `character_can_equip_item` must become trace-only or snapshot it. Any compared function of another module that
  calls an `item_create*` or `item_free` must cover the item pool.
