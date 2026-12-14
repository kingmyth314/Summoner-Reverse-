# party_inventory (Rust port round 2, 2026-12-13)

Unit: `src/decomp/game/unnamed_party_inventory_0x46b460.cpp` (Sum.exe 0x46b460-0x46c5cd): the party inventory list
(add, merge, remove, sort, clear), the shop list helpers, equipping, unequipping and using items, the servant disguise
test and the `add_gold` console command. 623 code lines (non-blank, not a `//` comment; data and includes counted).

Files: `src/rust/pathfinding/src/party_inventory.rs` (976 code lines), `src/decomp/modern/rust_party_inventory.cpp`
(glue), `src/decomp/include/engine/rust/party_inventory_rust.h` (layout asserts, cpp_/rs_ declarations), the rename
windows in the unit, `tools/rust-party_inventory-difftest.mjs` with
`src/rust/pathfinding/src/party_inventory/{difftest.cpp,difftest_root.rs}`, `tools/repro/party_inventory-calls.txt`.

## Times (from `date`)

| Step | Time |
|---|---|
| Start (step 0: fast-forward to baa4bf8) | 22:00:15 |
| Pre-port check done | 22:07:08 |
| First build of the Rust (`--rust`, unresolved 0) | 22:19:08 (started 22:16:45) |
| Difftest 0 differences, 30 of 30 mutants caught | 22:31 |
| Check wrappers run out of game (`--check-glue`) | 22:45 |
| End | 22:50 |

## Pre-port check (rust-port.md, "Before porting a module")

1. **Open functions: none (Observed).** All 30 functions are tagged `Confidence: exact`, and all 30 are `match` rows of
   `src/decomp/vc6-matches.txt` (0x46b460 ... 0x46c570, lines 3224-3253 on 2026-12-13). The README's count "1 unsure /
   0 likely" comes from the unit's header legend (line 7: "unsure (the shape itself is a guess)"), not from a
   function. The unit has no `FIXED_BUILD`, `EXPERIMENTAL_BUILD`, `MODERN_BUILD` or `_WIN64` branch, so the 64-bit
   experimental build compiles the shipped code.
2. **Read against the disassembly:** nothing to read for byte-matched functions (the bytes are the original's). What
   was read instead is the clang x64 assembly of the unit, for the port (below, "Traps").
3. **Undefined behaviour of the original, copied literally by the Rust (Inferred from the code; none fixed):**
   - the comparators never return 0 (`ta < tb ? -1 : 1`), so two entries of the same type compare "greater" both
     ways; the order qsort then makes is the C runtime's. The Rust calls the same CRT `qsort` with its comparator, so
     the order is the same; a Rust sort would differ;
   - `spell_cast_execute`'s sixth argument is `(int)item->type`: a pointer truncated to 32 bits in the 64-bit build
     (harmless only as long as the callee ignores it or compares it with the same truncation; Unknown which);
   - `slot` is not bounded in `party_inventory_remove`, `character_equip_item`, `character_unequip_slot` and
     `character_use_equipped_item`; `party_inventory_find_next_in_category` reads `list[start + 1]` with no lower
     bound (start -2 reads before the list; the callers pass -1 or an entry);
   - `item_create` (items.cpp) allocates from the free list without testing it for empty;
   - in `character_equip_item` `tex` stays NULL for an armour piece of another slot, but the second switch only reads
     it for the slots the first one set, so it is never dereferenced NULL; an entry of `armour_textures` can be NULL
     and is passed on as it is.
4. **Step 4 (dual calls against the original): struck.** There is no open function to check: every function of the
   unit byte-matches in the shipped configuration, which is a stronger statement about the 32-bit build than a dual
   call, and the 64-bit build has no branch of its own here. (Had there been one: the pure lookups and the pool
   functions write only `.data` / `.bss`, which the checker copies, and would qualify; the equip / use functions
   load textures and start effects and would not.)

No C++ fix, so no `D` number.

## How it is ported

- Each `rs_<name>` export behaves as the 64-bit clang build's `<name>`. Calls out of the unit go through the shims
  `rs_cb_pi_*` of the glue (item pool, item type lookups, the item object's `is_gold` and virtual `deinit`, the save's
  level item list, spells, frand, the Character members, status effects, animation sets, effects, console); `qsort` is
  called in the C runtime directly. Calls between the unit's functions are plain Rust calls, counted.
- The data stays C++'s (`party_inventory`, `party_gold`, `party_inventory_count`, `servant_disguise_items`), reached by
  name, as are `item_types`, `num_item_types`, `cur_level_index` and the console globals.
- ItemType (0x148 bytes), Character, char_info and item_obj are read through byte offsets, asserted in the header;
  item_info, party_inventory_entry, item_charge_effect, item_stat_mod and shop_item are `#[repr(C)]` mirrors.
- The unit has no member functions, so only the free-function window (`#define foo cpp_foo`) is used.

## Traps (Observed in the clang x64 assembly, 2026-12-13)

- `p - item_types` is an exact division by 0x148 = 8 x 41: `sar 3`, then `imul` by 0x8F9C18F9C18F9C19 (the inverse of
  41 modulo 2^64). The Rust computes the same, so a pointer that is not a record start (the difftest's random worlds
  never make one, the game neither) would still give the C++'s value. Truncated to i32 where the C++ passes or stores an
  int; compared in 64 bits where the C++ compares a `ptrdiff_t` with an int (`party_inventory_find_type_index`,
  `character_wearing_servant_disguise`). `entry - party_inventory` is `sar 4`.
- `character_unequip_slot`'s HP clamp `max < c->hp` is evaluated in double: `cvtsi2sd` of the int, `cvtss2sd` of the
  HP, `ucomisd`; the store is `cvtsi2ss`. An f32 comparison differs from 2^24 + 3 on (16777219 rounds to 16777220.0f);
  the Rust's host test and the difftest have that case.
- The disposable tests are single `ucomiss` comparisons, IEEE in both languages; NaN fails each (`>= 1`, `> 0`,
  `frand() < d`), so a NaN disposable value uses a charge and never breaks (the difftest has NaN values).
- The armour texture names are `char *__ptr32 __uptr`: 4-byte, zero-extended.
- `party_inventory_entry` is 16 bytes in the 64-bit build, item_info 0x18, item_obj's item / count / level_item at
  0xa8 / 0xb0 / 0xb4.
- Every external call of the C++ is made in the same order, duplicates included: the two `item_is_identified` calls of
  `character_equip_item` (D5205) and its three `is_main_hero` calls. The difftest's call log checks the order.
- A Rust parameter named `count` shadows the counters' `count()` function: the calls are written `self::count(C_..)`.

## Check mode

24 functions are compared (Rust first, outermost call only), 6 are trace-only:
- **trace-only:** `item_obj_pickup` (the item object's virtual `deinit`, the save's level item list),
  `character_use_inventory_item` and `character_use_equipped_item` (spell_cast_execute, frand), `character_equip_item`
  and `character_unequip_slot` (the hero model, underwear textures, animation sets, status effects, item effects),
  `cmd_add_gold` (process_command consumes the console arguments).
- **compared, the snapshot:** the pool functions (`party_inventory_add_item`, `_add_type`, `_add_by_name`, `_remove`,
  `_clear`, `equipment_free`): `party_inventory` (8,336 bytes), its count, the gold, `item_records` (29,376 bytes),
  `item_free_list`, `items_num_allocated` (item_free and item_create write nothing else: items.cpp read); the sorts:
  the caller's list; reset / zero_count: the gold and the count; `equipment_clear` / `equipment_free`: the ten slots;
  the other 13 only read. The glue raises `RG_SNAP_BYTES` to 49,152 before including `rust_glue.h` (the header's own
  `#ifndef` hook; no shared file changed), since the pool snapshot is about 37,750 bytes.
- **Nesting:** the compared functions call only items.cpp (`item_free`, `item_create`, `item_type_find`,
  `item_type_is_stackable`) and the CRT's `qsort`; no other round-2 module runs inside this module's snapshot. The
  other way round: gametarget calls `item_obj_pickup` (trace-only here), `party_inventory_find_type`,
  `character_find_equipped_type` (pure) and `party_inventory_add_by_name` (compared; it writes the inventory and the
  item pool, which a gametarget snapshot around it must cover); ai_think calls `item_obj_pickup`; phoenix calls
  `character_equip_item` (trace-only).
- In the game the comparators are hardly ever compared: they run from the sorts' qsort, and inside a compared sort the
  C++ side's calls are nested (counted as C++ calls) while the Rust side calls its own comparator directly.

## The function ledger and coverage

Coverage classes as in `coverage.md`: (a) ran in Rust in a repeatable scenario with an identical trace, (b) covered by
the difftest with a per-function mutant caught, (c) unverified. **Every function is (b)** (Observed 2026-12-13:
0 differences in 100,000 cases with seed 1 and 300,000 with seed 7; each of the 30 one-line mutants caught). For (a),
reach on the C++ build is from the game agent's `scratchpad/round2/reach.md` (19 scenarios, 2026-12-13 22:36); the
`--rust` runs are the lead's to do.

| # | Function | Port | Reach in scenarios (C++ build, reach.md) | Class |
|---|---|---|---|---|
| 0 | party_inventory_find_next_in_category | check | inventory-shop | (b); (a) pending |
| 1 | shop_inventory_find_next_in_category | check | inventory-shop | (b); (a) pending |
| 2 | party_inventory_compare | check | 17 scenarios (546 calls) | (b); (a) pending |
| 3 | shop_inventory_compare | check | 4 scenarios (9,414) | (b); (a) pending |
| 4 | party_inventory_find_first_in_category | check | inventory-shop | (b); (a) pending |
| 5 | shop_inventory_find_first_in_category | check | inventory-shop | (b); (a) pending |
| 6 | item_type_shop_category | check | all 19 (20,884) | (b); (a) pending |
| 7 | party_inventory_sort | check | all 19 | (b); (a) pending |
| 8 | shop_inventory_sort | check | 4 scenarios | (b); (a) pending |
| 9 | party_inventory_reset | check | load / exit only | (b) |
| 10 | party_inventory_zero_count | check | load / exit only | (b) |
| 11 | item_obj_pickup | trace-only | none | (b) |
| 12 | party_inventory_add_item | check | none | (b) |
| 13 | party_inventory_add_type | check | all 19; party_inventory-calls (new) | (b); (a) pending |
| 14 | party_inventory_add_by_name | check | khosani-lab | (b); (a) pending |
| 15 | party_inventory_remove | check | inventory-shop; party_inventory-calls (new) | (b); (a) pending |
| 16 | party_inventory_clear | check | load / exit only | (b) |
| 17 | character_use_inventory_item | trace-only | inventory-shop; party_inventory-calls (new) | (b); (a) pending |
| 18 | party_inventory_find_type | check | 3 scenarios (9,776) | (b); (a) pending |
| 19 | character_has_equipped_type | check | none | (b) |
| 20 | party_inventory_find_type_index | check | party_inventory-calls (new; otherwise multiplayer trade only) | (b); (a) pending |
| 21 | equipment_clear | check | all 19 | (b); (a) pending |
| 22 | equipment_free | check | all 19 | (b); (a) pending |
| 23 | character_equip_item | trace-only | all 19 (696) | (b); (a) pending |
| 24 | character_unequip_slot | trace-only | all 19 (1,040) | (b); (a) pending |
| 25 | character_find_equipped_type | check | none | (b) |
| 26 | items_same_type | check | none | (b) |
| 27 | character_use_equipped_item | trace-only | none | (b) |
| 28 | character_wearing_servant_disguise | check | palace-disguise (24,836) | (b); (a) pending |
| 29 | cmd_add_gold | trace-only | inventory-shop; party_inventory-calls (new) | (b); (a) pending |

Left in C++: the static initialiser pair of `ccmd_add_gold` (0x46c540 / 0x46c550, a constructor) and the unit's data.
Counts: 30 ported (24 check mode, 6 trace-only), 1 object's initialiser left in C++; class (c): none.

The difftest's mutants that were caught by few cases (20,000 cases each): `character_use_inventory_item` 2,
`character_use_equipped_item` 5, `party_inventory_find_next_in_category` 14 (most random calls end early: no charges,
no charge effect, the species test). Caught, but the evidence for those branches is thinner than for the rest.

## The difftest

`node tools/rust-party_inventory-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]` (built like the ghost_rider
difftest; `PI_DIFFTEST_TRACE=1` names each case on stderr, for a crash). Random worlds: an item type table with every
kind, slot, charge effects (maxima 0-5, disposable 0 / 0.3 / 0.75 / 1 / 2 / -0.5 / NaN), stat mods, status effects,
PTR32 texture names and the four disguise names; the item pool; inventories of 0, up to 30, or 500-521 entries
(duplicate types, so ties and the full list happen); four characters (HP up to 16777220.0f against a maximum of
16777219, NaN HP, every species 0-4, the alternative-texture flag, types 7 / 9 / 1); four item objects with a planted
vtable (Itanium: the vptr points at slot 0, obj's one virtual function `deinit`) whose `deinit` is a logging mock; a
shop list; the console globals. Compared per case: return value, inventory, count, gold, item pool, characters,
char_info, item objects, shop list, console buffer and argument, out-parameters, and the ordered call log of every
mock. Results (Observed 2026-12-13): 0 differences in 100,000 cases (seed 1, 2.4 s) and 300,000 (seed 7); `--mutate
all`: 30 of 30 caught.

`--check-glue` (added 2026-12-13): the glue compiled with `RUST_PARTY_INVENTORY_CHECK` keeps its public names and the
test's "Rust side" calls them, so each case runs the real check wrapper (snapshot, Rust, restore, C++, compare) against
the C++ body alone: the result and the state must be the C++'s, and the wrappers must count no difference. Observed:
0 differences in 100,000 cases and 0 counted by the wrappers; with `--mutate all` the wrappers counted differences for
each of the 24 compared functions (22 to 1,037,763) and, as designed, none for the 6 trace-only ones. So the snapshots
restore what the Rust side wrote, and a Rust / C++ divergence shows in the check build's counters.

## What the lead must run

- Out of game (done here, Observed): `node tools/rust-party_inventory-difftest.mjs` (0 differences), `--mutate all`
  (30 of 30), `--check-glue` (0 differences counted by the wrappers) and `--check-glue --mutate all` (24 of 24
  compared functions caught; the 6 trace-only ones are expected NOT CAUGHT there, so that run exits 1).
- The builds (done here, Observed): `cargo test --release` 45 passed; x64 experimental plain, `--rust`, `--rust-check`
  and VC6 `fixed`: unresolved 0, multiply defined 0.
- In the game: the 19 scenarios (reach.md) plain against `--rust` and `--rust-check`; for this module especially
  `inventory-shop` and `palace-disguise` (the game agent's), and the new `tools/repro/party_inventory-calls.txt`
  (pt-08; written, not run: check that `useitem Healing Draught` / `Health Tonic` find the items and the `callt`
  lines report a call, and that the `add_gold 25` binding with an argument works, as `ghost_stage 3` does).
  Acceptance: the `--rust` exit report shows Rust calls of `party_inventory_add_type`, `party_inventory_find_type_index`
  and `party_inventory_remove`; otherwise the `.addr` table did not resolve 0x46b980 / 0x46bd60 / 0x46bb30 (not seen
  here: this worktree's build folder had no `.addr` file).
- A request (shared file): the new tool `tools/rust-party_inventory-difftest.mjs` belongs in `docs/tools.md` (AGENTS.md),
  which this agent may not edit.
- Look for `rust party_inventory: ... differs` lines in the `--rust-check` logs, and the NOT CALLED lines.

## Open

- The brief named an agent command `equip`; none was found (Observed, 2026-12-13: no `"equip"` command in
  `src/decomp/modern/*.cpp` and none in `docs/tools.md`, which sets equipment with `savedit.mjs --equip`; other folders
  were not searched). Equipping and unequipping are reached by the scenarios' own play (character_equip_item 696 calls,
  character_unequip_slot 1,040); the use of an equipped item (character_use_equipped_item) by none.
- **Merge risks** (Inferred): `item_obj_pickup` (called by gametarget and ai_think) and `character_equip_item` (called by
  phoenix) are trace-only here; if one of those modules makes its calling function compared, the pickup or the equip
  runs twice unless their snapshot covers the item object, the save's level item list, the hero's model and effects.
  `party_inventory_add_by_name` inside a gametarget snapshot needs the inventory, its count and the item pool covered.
- Before the out-of-game `--check-glue` run the 24 check wrappers had only been compiled; the game's check run is
  still their first run on real data.
- Not reached by any scenario: `item_obj_pickup`, `party_inventory_add_item`, `character_has_equipped_type`,
  `character_find_equipped_type`, `items_same_type`, `character_use_equipped_item` (class (b) only). A scenario for
  `item_obj_pickup` needs the item object's address (`items` prints it at run time), which a static script cannot know.
