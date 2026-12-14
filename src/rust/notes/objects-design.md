# objects + ai_groups: design note (round 3, shared data, 2026-12-14)

Two modules where Rust owns data that C++ outside the unit keeps pointers into, or writes. Module `objects`:
`game/objects.cpp` (`RUST_OBJECTS`). Module `ai_groups`: `game/unnamed_ai_groups_0x492b00.cpp` (`RUST_AI_GROUPS`).
Written before the port, as the brief asks; the results go in `objects.md` / `ai_groups.md`.

## 1. Check mode (the first question): one instance, each call run twice over a snapshot

**Choice: one instance; check mode compares the functions' results and everything they write, by snapshot and
restore (rust_glue.h's `rg_snapshot`), as rounds 1-2 did for C++-owned data. World-changing functions are
trace-only.** Localize's two instances do not work here (Observed by grep, section 2):
- C++ outside the unit writes the data through pointers and names: `obj_handle_next` is written by the save loader
  (`level_scripts.cpp:2165`); every Character holds `ai.group`, a pointer into `ai_groups`, and C++ writes through it
  (`player.cpp:508` the leader, `level_scripts.cpp:428` the flags and timer after a load); item objects and the
  slot list are reached through `obj_active_list` and `obj_from_handle` by about 20 files. A second instance would
  never see those writes, so it would drift at the first one.
- A handle is an index into `obj_slots`: the handle numbers held all over the game state name one array.
So there is only one copy: the Rust statics, exported under the C names. In `--rust-check` the C++ bodies (renamed
`cpp_*` by the window device) work on that same memory. Per compared call: snapshot what the call can write (slots,
list heads, counters, the touched object fields, the group, the think arrays, the rand state where it draws), run
the Rust, keep its end state, restore, run the C++, compare results and state, keep the C++'s. Only the outermost
call compares (depth guard). Getters write nothing, so the hot ones (`obj_from_handle` 36 M calls, `is_living`
38 M, `living_from_handle` 26 M over the 49 runs of reach.md) compare only their result: no snapshot, no sampling
needed (two calls and a compare).
- **Rejected: no check mode at all.** The getters and the slot functions are where a layout error would show first,
  and they are safe to run twice; dropping them would leave only the trace, which hashes neither the slots nor the
  groups (Observed: `modern/repro.cpp` reads only `obj_active_list`).

## 2. Who reads and writes the data (grep over src/, tools/, 2026-12-14, Observed)

| Data | Rust owns | Writers outside the unit's own functions | Readers / pointer holders outside |
|---|---|---|---|
| `obj_slots[1000]`, `obj_used_list`, `obj_free_list`, `obj_slots_unk_9438a8`, `num_objects`, `obj_handle_max`, `objects_initialized` | yes | none (the unit's C++ virtual `obj::deinit`, which stays C++, writes the slots, the lists and `num_objects`) | none by name; handles everywhere (index = handle % 1000) |
| `obj_handle_next` | yes | `level_scripts.cpp:2165` (save load) | `level_scripts.cpp:1799` (save write) |
| `item_obj_pool[1000]` | yes (storage) | none by name; the items' `next/prev` links are written by the list code of every file that unlinks from `obj_active_list` (`gameplay.cpp:348`, `level_scripts*.cpp`), `in_container` by containers | containers' `items[]`, `obj_active_list` walkers (13 files), `level_item_spawn`'s callers |
| `obj_active_list` | **no, stays C++** | `player.cpp:620`, `characterinfo.cpp:2443` (relink), every `list_append/remove` | 13 files, `modern/agent.cpp`, `modern/repro.cpp` (the trace), the gametarget Rust |
| `ai_groups[10]` | yes | through `c->ai.group`: `player.cpp:508` (leader); `level_scripts.cpp:428-429` (flags, timer after `ai_group_create`) | `level_scripts.cpp:373` (save write, by name; it **reads**: the brief's "writes" is the read in `write_groups`), spells.cpp, boss_ai.cpp, gameplay.cpp, ai_combat, ai_think (C++ and round-2 Rust), ghost_rider, machival via `ai.group` |
| `ai_think_enemies[10]`, `ai_think_members[6]`, `ai_think_num_members` | yes | none | none (`summonerfix/trace.c` hooks the 32-bit original, not this build) |
| `Party_controller_check`, the console object | no, stay C++ | | |

`obj_active_list` is not in the brief's list and stays C++: it is a whole `obj` with a vtable and a dynamic
initialiser, the list head that other units relink by hand; it keeps its definition in objects.cpp.

## 3. How the addresses stay stable

Every Rust-owned object is a `#[no_mangle] pub static mut` under the C name (Itanium/MinGW: namespace-scope variables
are not mangled), in the exe's `.data` / `.bss`, so its address is fixed for the run, as the C++ globals' were; nothing
is allocated, moved or freed. Arrays are wrapped in `#[repr(C, align(16))]` structs (clang reads C++ arrays with
`movdqa`). The C++ side keeps its `extern` declarations unchanged (objects.h, ai.h).
- **item_obj_pool holds C++ objects with a vtable.** The original builds it with the eh vector constructor (static
  initialiser 203). Under `RUST_OBJECTS` the glue does the same over the Rust storage before `main`: placement
  `new (&item_obj_pool[i]) item_obj()` for the 1000 records, so the vtable pointers are the C++ compiler's own; the
  atexit destructors are empty (`~item_obj`, `~obj` write nothing), so none is registered. Nothing reads the pool
  during static initialisation (grep: no other unit names it).
- `ai_groups` starts as the C++ array constructor leaves it: zero, `timer.value = -1` (GameTimer::GameTimer), as a
  Rust initialiser; `obj_handle_next = 1`, `obj_handle_max = 0x7fffffff / 1000` likewise.

## 4. The layout proof

- Rust: `const _: () = assert!(size_of / offset ...)` for `obj_slot` (24), `item_obj` (200, align 8), `ai_group`
  (0x54, `members` +4, `num_enemies` +0x1c, `enemies` +0x20, `leader` +0x48, `flags` +0x4c, `timer` +0x50), and every
  field offset the Rust reads (64-bit numbers, from a clang probe of the headers, 2026-12-14).
- C++: the same numbers as `static_assert`s in `engine/rust/objects_rust.h` / `ai_groups_rust.h`, and the types of the
  C++ declarations checked against the Rust sizes at run time: the Rust exports `rs_objects_layout[]` /
  `rs_ai_groups_layout[]` (its `size_of`s), the glue compares them with `sizeof(obj_slots)` etc. at the first frame
  and logs `rust objects: layout ...` (a mismatch says `differs`).
- The link: `llvm-nm --defined-only` of the `--rust` objects shows no C++ definition of the Rust-owned names (the
  unit's object keeps only `obj_active_list` and code; the glue none), and the link map places them in
  `pathfinding-*.rcgu.o`. Recorded in the module notes.

## 5. What stays C++, and the second writers it makes

Constructors and destructors (obj x3, item_obj x2, container x2), the virtual `deinit`s (obj, item_obj, container),
`Character::process_anim` (a `profile_label` local with a destructor), the static initialisers. `obj::deinit` is
therefore a C++ writer of the Rust-owned slot lists and `num_objects`, inside the unit; it uses the same symbols, so
both languages see one state. In check mode a compared function's snapshot includes everything such a C++ callee can
write, or the function is trace-only (`objects_delete_marked`, `objects_free_all`, `item_obj_spawn` and the other
world-changing ones).

## Corrections after the port (2026-12-14, 17:20)

- Section 1's trace claim was from a name grep; read since (Observed): `modern/repro.cpp` hashes each object in
  `obj_active_list` (handle, type, position, orientation, flags) and each character's AI record (modes, targets,
  goals), not the slots and not the groups. The claim stands; it is now Observed by reading.
- Section 5: `Character::anim_lod_skip` and `fill_locomotion_anims` stay C++ as well: `Character` is `final` in the
  modern build (`MODERN_FINAL`), so the window device's reference class cannot derive from it. 13 functions stay C++,
  27 are ported (objects.md).
- Section 4: the Rust arrays are padded to their 16-byte alignment (`ai_groups` 848 bytes for 840, the item pool
  200,208 for 200,200); the layout record holds the bytes in use, which the glue compares with the C++'s `sizeof`.
- The re-grep for writes through `group->` and `->timer.` (advisor) found no writer beyond section 2's two.
