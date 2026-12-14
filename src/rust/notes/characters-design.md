# characters: design note (round 3, 2026-12-14)

Module `characters` (`RUST_CHARACTERS`, `RUST_CHARACTERS_CHECK`): Rust owns the storage of the character pool
`living_entity_pool` (game/living_entity.cpp), the data most of the game writes, while every C++ unit keeps reading
and writing the records through `Character *` as before. Written before the port, as the brief asks.

## Who reads and writes Characters (Observed, grep, 2026-12-14)

- **The pool by name:** only `living_entity_create` (0x461b80, living_entity.cpp:5145-5151, the free-slot scan) and
  the pool's static constructor / destructor. No other file, tool, harness or SummonerFix source names
  `living_entity_pool` or 0x8ed980. Nothing indexes the pool or does pointer arithmetic on it.
- **The records through pointers:** 94 of the game / engine / modern `.cpp` files mention `Character`; about 77 of
  them assign members of some object (`->hp =`, `->pos`, `->flags`, `->ai.`, ...), so: practically the whole game.
  living_entity.cpp alone defines 116 `Character::` members. Records reach other units through `living_list` /
  `living_list_inactive` walks (15 files), `obj` handles (objects.cpp), the party, the AI targets and the save code.
- **Free:** there is no free function: a record is free when `type == 0`, set by `Character::deinit` (virtual, vtable
  slot 0, from `objects_delete_marked`) and by the constructor / destructor.

## What "Rust owns" means here

- **Storage only, and its allocator.** In both Rust builds the 175 records are one Rust static exported as
  `living_entity_pool` (`#[no_mangle] static mut`, `#[repr(C, align(16))]`, zero-initialised, so in `.bss` like the
  C++ array). living_entity.cpp's definition is compiled only `#ifndef RUST_CHARACTERS`. The header's
  `extern Character living_entity_pool[175]` is unchanged, so every C++ access compiles exactly as before.
- **The C++ still constructs and destroys the records in that memory:** under `RUST_CHARACTERS` a file-static object
  sits at the array's place in living_entity.cpp (line 145); its constructor placement-news records 0..174, its
  destructor runs `~Character` on 174..0 (the eh vector constructor / destructor order).
- **Rust allocates:** `living_entity_create` (the pool's only allocation and lookup function) is ported: the free
  slot scan, the error loop, the unique "<name>#<n>" search over `living_list`, and the calls (`init`, `ai.reset`,
  `set_name`, the navmesh and floor search) through `extern "C"` shims. Rust reads and writes the record fields it
  needs (type, layer, ai.flags, pos.y, ground_face, info, name, live_next) by offset, on raw pointers only (no Rust
  reference into memory C++ writes).
- **One library for both Rust builds** (link-build links the same `libpathfinding.a` into `--rust` and `--rust-check`,
  localize.md), so the Rust exports the pool in both. The C++ definition is guarded by `RUST_CHARACTERS` alone.
- **Not moved:** the sentinels `living_list` / `living_list_inactive` (Characters, but not pool records: two
  objects walked by 15 files; the same device would move them, but it adds nothing to the experiment and two more
  constructor positions to get right; a later step once the pool is proven), and the unit's other globals
  (`spell_cooldowns`, `character_speech`, `spell_global_timers`, `move_fades`, ...: not Character data).

## Layout proof

- x64 (Observed, clang `offsetof` on the build's flags): `sizeof(Character)` 2088 (0x828), `alignof` 8; type +24,
  pos.y +32, name +776 (32 bytes), live_next +816, ai.flags +928, ground_face +1774 (short), layer +1776, info +1928;
  `char_info::name` +0, `char_info::size` +228.
- 175 x 2088 = 365,400 bytes, which is 8 mod 16, so the align(16) Rust type is **365,408** bytes: 8 bytes of tail
  padding that nothing reads. Both numbers are asserted on both sides.
- Rust: `const` asserts on `size_of` / `align_of` of the static's type; the offsets are Rust constants.
- C++ (`characters_rust.h` + the glue): `static_assert` of `sizeof` / `alignof(Character)` and every offset the Rust
  uses against the same constants, and at the first frame a runtime comparison with the Rust's own values
  (`rs_characters_layout`), so a layout change fails the build or logs at once.
- **Link proof** (to run after the build): `llvm-nm --defined-only` of living_entity's object shows no
  `living_entity_pool`; the map puts it in `pathfinding-*.rcgu.o(.bss...)`; the `.addr` table still maps 0x8ed980.

## Static initialisation and exit

- The Rust static is constant data the loader zero-fills (`.bss`): it exists before any code runs, so before the C++
  dynamic initialisers. The C++ array was the same (zeroed `.bss`, then the dynamic initialiser), so the constructor
  sees the same zeroed memory in both builds.
- Within living_entity.cpp clang runs the dynamic initialisers in declaration order: `living_list`,
  `living_list_inactive`, the pool, then the GameTimer arrays. The pool object sits at the array's declaration, so
  the order inside the unit, and the unit's place among the others, is unchanged.
- Exit: static destructors run in reverse construction order, so the pool object's destructor runs at the same point
  as the array's did, before `living_list_inactive`'s and `living_list`'s. The Rust static is never freed (it is the
  image), so `~Character` runs on live memory to the end.
- The constructors write only their own record (Observed by reading: `obj::obj()`, `GameTimer`, `ai_state()`
  empty, combat's constructor calls `reset()` on itself; `Character()` sets type 0). No exceptions (the build has
  `-fno-exceptions`), so the eh iterator's unwind path has no counterpart to keep.

## Check mode: one instance, no two-instance check

Localize's two instances cannot work: C++ writes the records through pointers held everywhere, so a second copy would
diverge at the first frame. **Choice: one instance, the functions' results compared where they are pure, the rest
trace-only:**
- `--rust-check` runs the C++ `living_entity_create` (it changes the world: links, AI, names, navmesh; it cannot run
  twice). Before the call the Rust free-slot scan runs on the same pool and its slot is compared with the C++ result;
  after the call the Rust name search runs over `living_list` with the new record skipped (`init` sets
  `name[0] = 0`, so skipping it is equivalent) and its name is compared with the record's.
- **Layout cross-audit** (both Rust builds, at every level load and every 5 s): Rust walks the pool and `living_list`
  with its offset mirrors (records in use, list length, membership), C++ the same through the struct; differences are
  logged. A runtime proof on top of the static asserts.
- **The trace** (repro.cpp hashes the characters' positions, AI, HP) of the lead's repeatable runs, plain vs `--rust`,
  is the end-to-end test of the storage move and of the ported allocator.
- **The difftest** runs C++ `living_entity_create` (its source text cut from living_entity.cpp) and the Rust on
  random pools and lists with logging mocks of every callee; call logs and end states must be equal; one mutant per
  branch.

## Risks (Inferred)

- Moving 365 KB of `.bss` shifts the exe's layout. By the triage rule, a trace difference with check mode and the
  difftest clean is a layout suspect first (the Phoenix-save scenarios already differ on layout changes).
- `living_entity_create` is not in reach.md (the unit was not profiled); its reach comes from the lead's counters.
