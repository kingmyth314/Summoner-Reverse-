# objects: round 3 notes (2026-12-14)

Module `objects`: the unit `src/decomp/game/objects.cpp` (Sum.exe 0x4697e0-0x46b45b): the object handle slots, the
base object's list and handle functions, the item objects and their pool, containers, the per-frame object update.
40 compiled functions (all byte-match, `vc6-matches.txt`) and 8 static-initialiser thunks. About 440 code lines.
One of the two shared-data modules of round 3: **Rust owns the unit's data**; the design (who reads and writes it,
check mode, layout proof) is `objects-design.md`, written and committed first (b26893e). The second module, ai_groups,
has its own notes (`ai_groups.md`).

Files: `src/rust/pathfinding/src/objects.rs` (the Rust and its data), `src/decomp/modern/rust_objects.cpp` (glue:
shims, the pool's construction, forwarding, check mode, report), `src/decomp/include/engine/rust/objects_rust.h`
(asserts, reference classes, declarations), the rename windows and data guards in the unit,
`tools/rust-objects-difftest.mjs` with `src/rust/pathfinding/src/objects/difftest.cpp` and `difftest_root.rs`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base c1d8f89 already an ancestor, Sum.exe copied) | 16:39 |
| Design note committed (b26893e) | 16:44 |
| End of the pre-port check (both modules) | 16:49 |
| First build of the Rust (cargo, the game library) | 16:56 |
| objects difftest at 0 differences | 17:03 |
| objects mutants all caught (after three test fixes) | 17:08 |
| End | see the end of ai_groups.md |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed).** All 40 compiled functions byte-match Sum.exe (`vc6-matches.txt`, 40 entries for the unit). The
only tag other than `exact` is `Character::process_anim` 0x46adf0 ("exact for the profile label, likely for the rest"),
which byte-matches and stays C++ (below).

**Step 2 (Observed).** Nothing to read against the disassembly beyond the byte match: a byte-identical VC6 compile of
the C++ has the original's operations and order, x87 included. **No C++ fix** (no D number taken).

**Step 3, the original's undefined behaviour, and what the Rust builds do (Observed in the code):**
- `item_obj_spawn` on a full pool: the free-record search has no bound check, so `i = 1000` indexes past the pool. In
  Sum.exe that record is `obj_active_list` (0x946790 + 1000 x 0xac = 0x970770, Observed in the addresses): the
  original would turn the list head into an item. In the 64-bit C++ build it is whatever the compiler placed after
  the array. **Both Rust builds** give the pool a spare 1001st record (constructed like the others), so the C++ body
  (check build) and the Rust use the same spare; the event counter `item pool full` reports it.
- `obj_create` with an empty free list: the original's endless error loop (`VSDK_ERROR`); kept (the Rust calls a shim
  that runs the same macro with the same file and line), counted as `no free slot` first.
- `objects_free_all`'s first loop never ends unless every object was deinit-ed (unlinked) before; kept literal.
- `item_obj_spawn`'s `lobj_ray`: the C++ leaves `_unk28` (stop_t) and `_unk2c` (face) uninitialised; with flags 0
  neither ray cast reads them (levelrender.h's comments: flag 2 / flag 4). The Rust zeroes them.
- `container::add_item`'s gold merge (literal): the merged object is deinit-ed and still stored in slot 0 and counted,
  so `items[num_items - 1]` keeps a stale pointer (or NULL). A later `clear` dereferences it. Kept; not reached by the
  game's own `level_item_spawn` (one item per container). A game-bug candidate (Inferred, not checked in the game; not
  in game-bugs.md).
- `container::remove_item` of an item not in the container still decrements `num_items`; an out-of-range
  `num_items` (17+) makes `remove_item` shift the fields after `items[]` into the array. Kept literal (raw offsets).

**Step 4, dual calls: struck.** Every function of the unit byte-matches Sum.exe, so a dual call would compare identical
code. No request to the game agent.

## Design: Rust owns the data (summary of objects-design.md)

- Rust statics under the C names: `obj_slots` (24,000 bytes), `obj_used_list`, `obj_free_list`,
  `obj_slots_unk_9438a8`, `num_objects`, `obj_handle_next` (= 1), `obj_handle_max` (= 0x7fffffff / 1000),
  `objects_initialized`, `item_obj_pool` (1001 records of 200 bytes, padded to 200,208), all 16-byte aligned arrays.
  The unit's definitions are under `#ifndef RUST_OBJECTS` (both Rust builds); `obj_active_list` stays C++ (an object
  with a vtable, the list head other units relink by hand: player.cpp, characterinfo.cpp).
- The pool's records are C++ objects with a vtable: the glue constructs all 1001 with placement new before main (the
  original's eh vector constructor); their destructors are empty, so none runs at exit.
- **One instance in the check build** (the design's first question): the C++ bodies, renamed `cpp_*`, use the same
  symbols; compared functions run over a snapshot (below).
- Writers outside the ported code: the unit's own C++ virtual `obj::deinit` (slots, lists, `num_objects`), the save
  loader (`level_scripts.cpp:2165`, `obj_handle_next`). Pointer holders: containers (`items[]`), the active list, the
  callers of `item_obj_spawn` / `level_item_spawn`.
- The layout record: `rs_objects_layout` (the Rust's sizes) is compared by the glue at the first frame against the
  C++'s `sizeof`s and the arrays' alignment; the log line is `rust objects: layout same: ...` (or `differs`).

## Function ledger

| Address | Function | Status | Check build | Reach (reach.md, calls) | Class |
|---|---|---|---|---|---|
| 0x4698c0 | living_entities_update_footsteps | ported | trace-only (sounds) | 220,532 | a + b |
| 0x469900 | objects_init | ported | trace-only (resets the lists) | load | a (load) + b |
| 0x469a70 | obj::obj() | left in C++ (constructor) | | | |
| 0x469b10 | obj::obj(int) | left in C++ (constructor) | | | |
| 0x469b40 | obj::~obj | left in C++ (destructor) | | | |
| 0x469b60 | obj::link_new | ported | compared (slots, lists, counters, the object, the head, the old tail's link) | 4,241 | a + b |
| 0x469c40 | obj_create | ported | compared (slots, lists, counters, the object's handle fields) | 4,241 | a + b |
| 0x469dd0 | obj_handle_base_next | ported | compared (the counter) | 4,241 | a + b |
| 0x469e10 | obj::deinit | left in C++ (virtual) | | | |
| 0x469fb0 | objects_free_all_thunk | ported | trace-only (deletes) | load/exit | a (load) + b |
| 0x469fc0 | objects_free_all | ported | trace-only (deletes) | load/exit | a (load) + b |
| 0x46a0b0 | obj::is_living | ported | compared (result) | 37.6 M | a + b |
| 0x46a100 | obj::is_dead_type | ported | compared (result) | 11.5 M | a + b |
| 0x46a130 | item_obj::~item_obj | left in C++ (destructor) | | | |
| 0x46a150 | item_obj::item_obj | left in C++ (constructor; the glue's placement new runs it) | | | |
| 0x46a1b0 | item_obj_spawn | ported | trace-only (the pool, the active list) | 171 | a + b |
| 0x46a640 | level_item_spawn | ported | trace-only (the container pool) | 154 | a + b |
| 0x46a710 | item_obj::deinit | left in C++ (virtual) | | | |
| 0x46a790 | item_obj::is_gold | ported | compared (result) | 172 | a + b |
| 0x46a7e0 | item_obj::is_in_view | ported | compared (result; unrotate on a local, gr_cull_sphere reads only) | 6,647 | a + b |
| 0x46a890 | container::container | left in C++ (constructor) | | | |
| 0x46a8e0 | container::~container | left in C++ (destructor) | | | |
| 0x46a920 | container::deinit | left in C++ (virtual; printf) | | | |
| 0x46a960 | container::is_in_view | ported | compared (result) | 46,265 | a + b |
| 0x46aa30 | container::add_item | ported | trace-only (the gold merge deinit-s an item: item_free) | 163 | a + b |
| 0x46ab60 | container::remove_item | ported | compared (the container, the item's in_container) | 1 (sv-pt-22) | a + b |
| 0x46ac20 | container::clear | ported | compared (the container, its items' in_container) | 162 | a + b |
| 0x46acd0 | container::get_item | ported | compared (result) | 175 | a + b |
| 0x46ad10 | Character::anim_lod_skip | **left in C++** (Character is `final` in the modern build: no reference class) | | | |
| 0x46adf0 | Character::process_anim | left in C++ (a `profile_label` local with a destructor, EH states) | | | |
| 0x46af70 | Character::fill_locomotion_anims | **left in C++** (Character is `final`, as above) | | | |
| 0x46b130 | obj_from_handle | ported | compared (result) | 35.8 M | a + b |
| 0x46b1a0 | living_from_handle | ported | compared (result) | 25.6 M | a + b |
| 0x46b1e0 | handle_to_index | ported | compared (result) | 0 (multiplayer only: goals_doors' net handle map) | b |
| 0x46b200 | objects_reset | ported | trace-only | load | a (load) + b |
| 0x46b210 | living_entity_level_start | ported | trace-only | 51 | a + b |
| 0x46b220 | objects_do_frame | ported | trace-only (the whole frame) | 220,532 | a + b |
| 0x46b330 | objects_delete_marked | ported | trace-only (deinit) | 220,532 | a + b |
| 0x46b390 | living_entities_move_all | ported | trace-only (movement) | 220,532 | a + b |
| 0x46b3d0 | objects_update_frame | ported | trace-only (animation, doors) | 220,532 | a + b |

Static initialisers: obj_active_list's four (0x4697e0-0x469830) stay C++; item_obj_pool's four (0x469840-0x4698a0)
are replaced by the glue's placement-new construction (the array's definition is Rust's).

**Counts: 27 ported (14 compared in check mode, 13 trace-only), 13 left in C++** (7 constructors / destructors, 3
virtual deinit, process_anim, the two Character members). Classes: 26 (a) + (b) (4 of them reached only at load and
exit), 1 (b) only (`handle_to_index`), 0 (c). Class (a) is pending the lead's runs (plain against `--rust`).

**The two Character members (a trap, Observed):** `Character` is declared `class Character MODERN_FINAL` (vsdk.h:
`final` under MODERN_BUILD), so the window device's reference class `struct Character_ob_cpp : Character` does not
compile. Renaming the member in the unit would need a declaration in living_entity.h (not this module's file). They
stay C++ and keep calling the ported functions by their public names. **A shared change that would help:** an opt-out
of `MODERN_FINAL` for the Rust builds, or `cpp_anim_lod_skip` / `cpp_fill_locomotion_anims` declarations in
`Character` under `RUST_OBJECTS`.

## Floats (Observed in the code and clang's x64 output)

- `item_obj_spawn`: `cast.dir.y * h.t > top` compares the unrounded double product; `top = cast.dir.y * h.t` rounds
  it; `cast.dir.y * h.t + cast.start.y` rounds once (no float product first); `cast.start.y += 3.0f` is a float add.
- `level_item_spawn`: `c->pos.y += 0.2f` (the float constant widened, one rounding).
- `is_in_view`: `centre += pos` per component (float adds); `objects_do_frame`'s `time_left -= reported_frametime`.

## Check mode (`--rust-check`)

One instance (objects-design.md). Every compared call: `RG_NESTED` (the depth guard), the snapshot (`rg_snapshot`,
`RG_SNAP_BYTES` raised to 65,536 for the 24,000-byte slots), the Rust, `rg_snap_mid`, the C++, the result and the
state compared, the C++'s state kept. The getters (`obj_from_handle` 36 M calls, `is_living` 38 M, `living_from_handle`
26 M over reach.md's 49 runs) take no snapshot: two calls and a compare each, no sampling. Nested calls of other
modules: a compared function here calls nothing of another Rust module (its callees: `_stricmp`, `unrotate`,
`gr_cull_sphere`, `mp_local_player`'s flag); the trace-only ones run the C++ alone, which then calls other modules'
public names as the plain build does.

## The difftest (Observed)

`node tools/rust-objects-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]`. One instance as in the check build:
the Rust module alone (it defines the data), the unit (its C++ bodies and the C++ that stays: constructors, the three
virtual deinit run for real), the glue (shims, the pool's construction). Each case: `objects_init`, a population made
through `link_new` (handles, slot lists, fragmented by deinit), the handle counter near the wrap in one case in four,
the item pool partly used or full (the spare record), containers with gold and other items (and out-of-range counts),
fake characters on both living lists (type 1 in the active list, so `process_anim` runs), players holding handles,
speech and cooldown records, level objects with door flags; then one function, the C++ body first, the Rust from the
same saved state. Compared: the result, every byte of the Rust-owned data, the object arena, `obj_active_list`, both
living heads, the player list, speech and cooldowns, and the ordered log of every call out (ray contents and floats by
bits).
- **270,000 cases (10,000 per function), 0 differences** (37 s); **27 of 27 mutants caught** (`--mutate all`, 20,000
  cases each; one one-line change per function in a copy of the unit, each seen in its own row, e.g. link_new 741 of
  741 calls, is_living 41, add_item 81, item_obj_spawn's ray start 338, the handle wrap 56).
- Test fixes on the way (Observed): the first `--mutate all` missed three: `obj_handle_base_next`'s wrap (the
  population moved the counter past the wrap before the call: the counter is now set after it), `objects_delete_marked`
  (fake characters had no vtable: they now carry obj's), and `obj_from_handle` (the mutant was equivalent: replaced).
  Two generator cases were the C++'s own crashes on garbage containers (count 16 with NULL slots; items hooked to an
  out-of-range container), removed from the generator and described in the step 3 list.

## Results of the required checks

Shared with ai_groups (one branch, the same builds): see "Results of the required checks" in ai_groups.md.

## What the lead must run

1. The scenarios plain against `--rust` and against `--rust-check` (the state trace hashes the active list's handles,
   types, positions and flags: the slots' effects; not the slots themselves). `--rust-check` with
   `[Debug] ExperimentalLog=1`: `grep "rust objects" experimental.log` must show `layout same` and no `differs` line.
2. Optional: `node tools/rust-objects-difftest.mjs --cases 1000000` and `--mutate all`.

## Open risks

- **The check wrappers have not run yet.** The difftest calls the `cpp_*` bodies and the `rs_*` exports directly, not
  the glue's public names; the lead's `--rust-check` run is the first test of the snapshots and the comparisons.

- The pool's construction is a static initialiser of the glue: if another unit's static initialiser touched
  `item_obj_pool` before it, it would see zero bytes. None does (grep, 2026-12-14: no other unit names the pool).
- Other modules' difftests that link the whole library with stand-ins named `obj_slots`, `item_obj_pool`,
  `num_objects`, `obj_handle_next` etc. would now fail to link (duplicate symbol), as the combat difftest did with
  `localize_strings` in round 2. None does today (grep of `tools/*.mjs` for the two unit files and of the difftest
  sources for the data names, 2026-12-14: only this module's and ai_groups' own; `tools/tu-split2.mjs` is a decomp
  tool).
