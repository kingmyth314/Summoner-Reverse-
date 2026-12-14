# characters: round 3 notes (2026-12-14)

Module `characters` (`RUST_CHARACTERS`, `RUST_CHARACTERS_CHECK`): **Rust owns the storage of the character pool**
`living_entity_pool` (game/living_entity.cpp; 0x8ed980 in Sum.exe), the data most of the game writes, and its
allocator `living_entity_create` (0x461b80); every C++ unit keeps reading and writing the records through
`Character *`. Design (written and committed first): [characters-design.md](characters-design.md).

Files: `src/rust/pathfinding/src/characters.rs` (the storage, the allocator, the layout and the audit),
`src/decomp/modern/rust_characters.cpp` (shims, layout proof, audit, check wrapper, report),
`src/decomp/include/engine/rust/characters_rust.h`, the edits in `game/living_entity.cpp` (the definition under the
define, the placement-new lifetime object, the rename window of `living_entity_create`),
`tools/rust-characters-difftest.mjs` with `src/rust/pathfinding/src/characters/difftest.cpp` and
`difftest_lists.c`, and the scenario `tools/repro/characters-levels.txt`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base c1d8f89 already an ancestor) | 16:39 |
| End of the pre-port check | 16:44 |
| Design note committed (80f3587) | 16:47 |
| First build of the Rust (cargo) | 16:48 |
| Difftest at 0 differences | 16:57 |
| Builds: `--rust` 17:07, `--rust-check` 17:15, sweep 17:16, plain x64 and VC6 fixed 17:47 (waits for the build lock) | |
| End | 17:49 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed).** What the module touches: `living_entity_create` 0x461b80 (`exact`, byte-matches,
`vc6-matches.txt`), `Character::Character` 0x44e060 and `~Character` 0x44e150 (`exact`, match; they stay C++), the
four static-initialiser thunks of the pool 0x44db50-0x44dbb0 (`exact`; not in the sweep's list, compiler-generated:
the pool object replaces them only under the define). No `likely` / `unsure` function, none that does not match.

**Step 2 (Observed).** Nothing to read: every function the module ports or replaces byte-matches. **No C++ fix**, no
D number. No float operation beyond `pos.y += 1.0f` (one add: the same in f64 then rounded as in f32).

**Step 3, undefined behaviour (Observed in the code), and what the Rust does:**
- A full pool: `VSDK_ERROR` is `for (;;) DebugError(...)`, so the C++ never reaches `&living_entity_pool[175]`. The
  Rust loops on the same call (counted: event "pool full").
- `sprintf(name, "%s#%d", info->name, count)` into `char name[64]`: a char_info name over 52 characters overflows the
  C++'s stack. `info->name` comes from the tables (`const char *`, no length limit). The Rust formats into 256 bytes
  and counts names over 63 (event "name over 63"); the name is then passed to the C++ `set_name`, whose `strcpy` into
  `name[0x20]` overflows the record for names over 31 characters in both builds (kept: it is the C++'s behaviour).
- The `where` text of a failed floor search is formatted and never read (both sides).

**Step 4, dual calls: struck.** Every function involved byte-matches Sum.exe, so a dual call would compare identical
code; `living_entity_create` also allocates world state (an object link, the AI, a name) that the dual-call checker
does not copy. No request to the game agent.

## The design in one table

| Build | Pool storage | Construction / destruction | `living_entity_create` |
|---|---|---|---|
| plain | C++ array (eh vector iterators) | C++ | C++ |
| `--rust` | Rust static `living_entity_pool` (`.bss`, 365,408 bytes, 16-aligned) | C++ placement new / `~Character` in it, at the array's place | Rust (callees through shims) |
| `--rust-check` | the same Rust static (one library for both builds) | the same | C++, with the Rust's slot scan and name search compared |

Not moved (design note): `living_list`, `living_list_inactive` (sentinels, not pool records) and the unit's other
globals.

## Function ledger

| # | Function | Ported | Check build | Class |
|---|---|---|---|---|
| 0 | `living_entity_create` 0x461b80 | yes (orchestration in Rust; `init`, `ai.reset`, `set_name`, `find_ground`, `pf_find_nearest_navigable_point`, `vector3_to_string_buf`, `DebugError` through shims) | trace-only (C++ alone: it changes the world) | a (Inferred until the lead's run: called at every level load and summon; the unit was not in reach.md) + b |
| 1 | `rs_characters_first_free` (the free-slot scan of 0x461b80) | yes | compared at every create (Rust before, against the slot the C++ took) | a + b |
| 2 | `rs_characters_pick_name` / `format_name` (the name loop of 0x461b80) | yes | compared at every create (after, the new record skipped) | a + b |
| 3 | `rs_characters_audit` (new: the runtime layout check) | yes | compared at every level load and every 5 s, both builds | a + b |
| - | `rs_characters_layout` (new) | yes | compared at the first frame, both builds | b |
| - | the pool storage | Rust static | - | a (every scenario) |

Left in C++, with the reason:
- `Character::Character` / `~Character` and the pool's construction and destruction (constructors / destructors;
  run by the lifetime object over the Rust memory);
- `Character::deinit` 0x44edf0, the pool's "free" (virtual, vtable slot 0; it sets `type = 0`);
- `Character::init` 0x44e1c0 (the record's initialisation; 500 lines of the unit, not a pool function);
- no lookup function exists: records are reached by pointer, list walks and `obj` handles (objects.cpp).

Counts: 1 original function ported (`living_entity_create`, 53 code lines of C++), 0 check-mode comparisons of the
whole function (trace-only), its two pure parts compared; 4 C++ functions left (above). Rust: 256 code lines.

## Check mode, and why (design note)

One instance: C++ writes the records through pointers everywhere, so a second copy (localize's device) cannot exist.
`--rust-check` runs the C++ create and compares its pure parts with the Rust on the same memory; the audit (pool
records in use, both lists' length, pool members and slot sum) runs in both Rust builds with the Rust's offsets
against the C++'s struct. The end-to-end test is the trace of the lead's runs.

## The difftest (Observed)

`node tools/rust-characters-difftest.mjs [--cases N] [--seed S] [--mutate NAME|all]`. The C++ side is
`living_entity_create`'s own source text, cut out of living_entity.cpp at run time (so it cannot drift); the Rust side
is the glue's public `living_entity_create` (RUST_CHARACTERS) and so the real shims. Both run on the same memory (the
Rust's pool static, the two sentinels, four records outside the pool) with logging mocks of every callee; each side
runs on a worker thread, which the `DebugError` mock ends with `ExitThread` after three calls (the endless error loop
of a full pool). Per case also `first_free`, `pick_name` (with a random record skipped) and `audit` against C++ written
from the same lines. The glue's runtime layout check must print "same on both sides".

Results (17:04, seed 1): **100,000 cases, 0 differences** (6,857 with a full pool, 25,195 placed, 20,556 position
texts of a failed floor search, 16,669 names over 63 characters in the direct pick_name test); the glue's runtime
layout check "same on both sides"; 53 s (each side on its own thread).

Mutants (one-line changes of characters.rs, 20,000 cases each): **16 of 16 caught** (first_free 1,
format_name 1, pick_name 2, living_entity_create 10: layer, the type 5 and type 4 flags, the type-7 / placed exit,
the +1.0, the ground-face test, the position text's vector, the error loop, the AI reset, the size argument; audit 1;
layout 1, caught by the glue's runtime layout check). The first mutant run showed a weak spot of the test itself: a
mutant that reached the error loop where the C++ did not ended the main thread (exit 0, no summary); since then
every side runs on a worker thread and a missing summary line fails the test.

A test bug found on the way (not a port error): the test first built its lists with `live_list_append(rnd() % 3 ?
&living_list : &living_list_inactive, c)`; the macro names its head four times, so the lists were cross-linked and the
name walk never ended.

## Builds and proofs (Observed)

- `cargo test --release`: 57 passed (the module is `#![cfg(not(test))]`, as combat: it calls C++ shims).
- `--config experimental --compiler clang --arch x64 --rust` (17:07) and `--rust-check` (17:15): 259 units,
  0 failed, **unresolved 0; multiply defined 0**; the glue compiles with no warning.
- **No C++ definition of the pool in the `--rust` exe:** `llvm-nm` of `obj/game_living_entity.obj` has
  `U living_entity_pool` (and only a `.refptr`), while it still defines `living_list` / `living_list_inactive` (B)
  and the lifetime object's destructor; the map puts `living_entity_pool` at 0x0493dc40, size 0x59360 (365,408),
  alignment 16, in `pathfinding-*.rcgu.o:(.bss$living_entity_pool)`.
- Strict sweep of the unit (`VC6_STRICT=1 vc6-sweep --only living_entity`, 17:16): 130 match, **0 lost**.
- Plain x64 clang (experimental) and VC6 `--config fixed` (17:47): unresolved 0; multiply defined 0.
- **The address table:** my worktree has no `build/hybrid-all/hybrid-addrs.txt`, so link-build wrote no `.addr`
  (Observed). The table maps by public symbol name from the map, and the map has `living_entity_pool` (from the Rust
  object), so the lead's build should still map 0x8ed980 (Inferred): **check `grep "^8ed980 " *.addr`** before
  running scenarios that `peek` the pool.

## What the lead must run

- The repeatable scenarios plain against `--rust` (and `--rust-check` once): the ones that create and destroy many
  characters: `localize-levels`, `combat-golems`, `khosani-lab`, `undead-rider`, and the new
  `characters-levels` (testsaves/playthrough/pt-03-lenele-arrival.sav; six level changes and three summons; not run by
  me). In the log: `rust characters: layout same on both sides`, the audit's "0 differ", and in `--rust-check` the
  `first_free` / `pick_name` comparisons with 0 differences; in `--rust` the `living_entity_create` count (> 0 shows
  class (a)).
- A 48-level soak on `--rust` (every level loads and frees a full set of characters).
- Triage rule: moving 365 KB of `.bss` shifts the exe's data layout. A trace difference with the audit, the check
  comparisons and the difftest clean is a layout suspect first (the Phoenix-save scenarios already differ on layout
  changes, round3-plan.md).

## Shared changes I would need but did not make

None.
