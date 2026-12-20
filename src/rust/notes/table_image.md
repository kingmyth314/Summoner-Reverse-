# The table image, the start-up order and the globals image (round 12, step 0 devices 5 and 6, 2026-12-20)

helper_b's devices for round 12 ([round12-plan.md](round12-plan.md), "Step 0"). The check mode cannot cover a parser, because a
parser cannot run twice. These three checks look at what the parsers, the loaders and the static initialisers leave in memory,
and compare it between builds. All three are off by default and live only in the 64-bit clang builds (`MODERN_BUILD`, fixed and
experimental: plain, settled, `--rust`, `--rust-check`). Not original code.

| Device | Code | Keys | Compare |
|---|---|---|---|
| table image | `src/decomp/modern/table_image.cpp` | `[Debug] TableImage`, `TableImageFile`, `TableImageDump`, `TableImageEvery`, `TableImageVerbose` | `tools/table-image-diff.mjs` |
| start-up order | (reads the exe) | none | `tools/init-order.mjs EXE [EXE2]` |
| globals image | `src/decomp/modern/globals_image.cpp`, `tools/globals-list.mjs` | `[Debug] GlobalsImage`, `GlobalsImageFile`, `GlobalsImageDump` | `tools/globals-image-diff.mjs` |

`tools/repro-run.mjs --tableimage [--tableimage-dump NAMES|all] [--tableimage-every N] --globalsimage` turns them on for one
scenario and copies the files to `TRACE.tables.txt` and `TRACE.globals.txt`.

Hooks:
- `experimental/exp_hooks.cpp`: `exp_frame_end` calls both images, `exp_level_loaded` calls the table image (two lines each,
  outside the `RUST_*` blocks).
- `modern/host.cpp`: `modern_host_init` (the first thing `WinMain` does) calls the globals image.

The table image does not use `modern/repro.cpp`'s hooks. With `RustHarness=1` (the `--rust` default) the C++ repro init never
runs (`modern/rust_harness.cpp`), so a device hung on it would be silent in the build it exists to check.

## The table image

**Points:**
- `init`: the first `exp_frame_end`, after `GameInit`, before the main menu's first frame.
- `level <name>`: every `exp_level_loaded(true)`.
- `frame <n>`: with `TableImageEvery=N`, every N frames of a repeatable run (`exp_repro_frame`). This is for the loaders that run
  at neither of the other points: cutscenes and their scripts, the credits, the item cameras of the inventory, status and shop
  screens.

**File** (`agent\tableimage.txt`):
- `P <n> <kind> [<label>]` starts a point.
- `T <table> <records> <hash>` for every table at every point, with `fallbacks N` added when pointers did not resolve.
- `R <table> <index> <hash>` for every record of a table whose hash changed since its last point (all of them at point 0).
- `D <table> <index> <field.path> <value>` for the same records, with `TableImageDump`. An unresolved pointer's address follows
  as ` @addr`, which is not hashed.

**How a record is hashed.** Field by field, from clang's `__builtin_dump_struct` of the record's C++ type, as FNV-1a 64 over the
lines `path=value`. Field names come free and padding is never read.
- Whole numbers are in decimal. `float` and `double` are exact (`%.9g` / `%.17g`).
- A `char[N]` runs to its NUL.
- Arrays are taken element by element. Every element type is in the registry `ti_types`. An unregistered type gives an
  `?unreg` value and a log line `table image: ERROR: unregistered element type`, so it is never skipped silently.
- **Observed 2026-12-20:** clang passes a field whose type has its own copy constructor (`vector3`) as `*%p`, like an array but
  with no `[N]`. The code treats it as a single record of the registry.
- A `char *` is its text when it points into a registered range or into the exe image. Otherwise it is `str?`, and it is never
  followed.
- Any other pointer is written as what it points to, not as an address:
  - `&table[i]+off`: a registered table, sub-table, pool or memory pool (rebuilt at every point);
  - `&S:0xADDR+off`: the exe image, by the address table, i.e. the Sum.exe address, which is the same in every build;
  - `fn`: a function pointer (C++ and Rust functions differ by design);
  - `ptr?`: anything else, counted.
- Members named `_pad*` are skipped.
- Inside a union, members named `_unk*` are skipped, and an unresolved pointer is `alias`, not counted: another member of the
  union reads the same bytes. Example: `ItemType`'s armour texture names lie over the weapon block.
- **Anonymous unions are not seen.** Clang's dump lists an anonymous union's members as the record's own (Observed 2026-12-20),
  so unions are hashed by hand by the field that says which member is live:
  - `ItemType`'s weapon block / `armour_textures[2][4][4]` (32-bit `PTR32`) is skipped in `item_types` and hashed in
    `item_union` by `kind`: 0 the weapon block, 1 the 32 texture names, otherwise neither.
  - `dialogue_action`'s `name` / `flag` are read only for the kinds that set them (`conversation`).

  **Corrected finding (2026-12-20):** a first version reported 9 item types whose `weapon_triggered_effect` read as two
  32-bit pointers (`requests.md`, 17:00). They are armour items (records 341 to 374). The 8 bytes are two consecutive
  texture-name pointers of the union, read as the weapon block. It was not a fault; withdrawn the same day (lead,
  tables_game).
- Per-table skip lists drop the run-time fields a later frame changes (sound handles, mesh pointers, the path search's open
  list). Each table names its own in `ti_tables`.

**Tables (70):**
- the game's tables: materials, item types (and the item allocation pool's bytes), spells, spell groups, the spell string pool,
  the experience table, the credits, surfaces, the surface sound table, music, feedback and its pool, sounds, the nine boss
  attack tables, the conversation (speakers, topics with their reference lists, lines, actions, walked in list order);
- the levels' tables: the fields events and automaps write in `level_script_table` (and the hash lists), the events int pool,
  quests, the events string pool, `conversation_save_table`, the script-file string pool, level effects, ambients, triggers,
  shopkeepers, shop items, `level_info` and fog, the level script string pool, navpoints, script objects, `lc_entries`, doors,
  level items, the cutscene table (each entry and its blocks), automap labels;
- the path graph: nodes, edges, walls, layer lists and their items, graphs, vis nodes, links, cells, BSP, grid, bounds;
- the assets: fonts (record, characters, kerning, pixels, palette), the three item-camera tables, effect bases, effect base
  names, the effects string pool, the character preload index and data, the animation characters and their skeletons' headers,
  `ca_string_pool`, the cutscene script's objects, navpoints and string pool, `charinfo_script_anim_pool`.

The file-static tables of `game/gamesound.cpp` (`surface_types`, `num_surface_types`, the feedback tables) are read through the
address table (`modern_sum_va` with the Sum.exe addresses in that unit's comments), so that file needs no change.

**Use:**
1. Run one scenario on the settled build and on your build with `--tableimage`, then `table-image-diff`.
2. Run settled twice first: the two runs must be identical.
3. For the field that differs, rerun both with `--tableimage-dump <table>`. Runs repeat.

A table you fill that is not in the list: write its global, type and count to `R12\helper_b\requests.md`.

### Results (2026-12-20)

All results below are **Observed**, on the 64-bit experimental clang builds of the worktree.

**The plain build, twice:**
- The short Undead Rider scenario (load and 120 frames: points `init` and `level rand-forestnite1`) gave identical images.
- The 48-level scenario (`tools/repro/tableimage-levels48.txt`, 11,700 frames, 50 points) ran without a fault, but showed two
  problems in the first version:
  - The BSP walk visited shared subtrees again and again: 15 million records in one level and a 554 MB file. It now walks the
    BSP pool in order.
  - A `vector3` field faulted the walk: it arrives as `*%p`, see above. The fault handler (`TableImageVerbose`, the vectored
    handler) named the table, record and field.

**Settled twice** (`--define SETTLE_UNINIT`), four scenarios:
- Identical at once: short and `conversation-merden`.
- `characters-levels` and the 48-level run differed between the two runs, in `conversation` only. The cause was
  `dialogue_action`'s int aliases of its anonymous unions (`_unk00` and others, which hold pointer bits) and its `flag` read
  for kinds that do not set it.
- After the fix, `characters-levels` was identical over 8 points and 568 table images.
- The 48-level run is repeated in the final batch (below).

**The planted fault:** `xp_level_table[7].groups[2].ap++` at the end of `experience_parse_table`, in a build of its own, never
committed. Against plain, `table-image-diff` printed `xp_levels: records that differ: 1 (first: 7)` and
`[7] groups[2].ap: 3 | 4`.

**Fixed after the first runs** (each one seen in a dump):
- `door_info::key` is a `PTR32`. Clang's dump passes such a pointer with its upper half undefined (`0x3fc99999_01069288`), so
  only the low 32 bits are used.
- Fields that the 64-bit build reads wider than the file wrote are written as numbers (`~name` in a table's list, `raw:<hex>`,
  not counted):
  - a BSP leaf's `data`, which holds numbers;
  - the skeleton list links `next` and `prev`, which come from the file and are never relocated.
- Some grid rows' `cells` read as two floats (`0x3dfc0000_3dc40000`): `pf_grid ~cells`. **Unknown** whether this is the walk or
  the loader. Left for the path_assets lane to read.

**Cost:**
- Off: one test per frame.
- On, **Observed** in the log's times (not measured, the machine is shared): a level point takes about 0.3 to 1.7 s; `init`
  about 0.1 s.
- The 48-level file is about 30 MB with the BSP fix.

## The start-up order

`tools/init-order.mjs EXE [EXE2]` reads the exe and its map.
- **Observed 2026-12-20:** clang and lld for mingw put every unit's `_GLOBAL__sub_I_<unit>` into a `.ctors` input section. The
  mingw CRT's `.CRT$XCA`/`XCZ` are only the sentinels.
- **Inferred**, from mingw-w64's `gccmain.c`: `__do_global_ctors` calls `__CTOR_LIST__` from its last entry to its first, so the
  units' initialisers run in reverse link order. Not observed by running.

The plain experimental x64 exe of 2026-12-20 has 120 initialisers. The tool lists them in that order and compares two exes by
function name: the order of the initialisers both exes have, then the ones only one of them has, each with the initialiser
that runs before it.

**Observed, 2026-12-20: settled (120 initialisers) against `--rust` (125), the worktree's builds after merging main
3f8141d0.** The 118 initialisers both have run in the same order.

| Only in | Initialisers | Reason |
|---|---|---|
| settled | `_GLOBAL__sub_I_unnamed_localize_0x503f60.cpp`, `_GLOBAL__sub_I_objects.cpp` | **Inferred:** Rust owns these units' data (localize since round 2, the object slots since round 3), so the C++ initialisers of those objects are not linked. |
| `--rust` | the glue units `rust_parse_strings`, `rust_objects`, `rust_ls_wolong`, `rust_level_load`, `rust_ai_think` | They run first, right after libc++'s `chrono` initialiser. |
| `--rust` | `level_script_ionaext`, `level_script_eleh` | **Unknown:** the C++ initialisers these two units have only in the Rust build. Left for round 13. |

## The globals image

`tools/globals-list.mjs EXE` writes `EXE.globals` from the map. It lists every symbol of the `.data` and `.bss` input sections
of `obj/game_*.obj` and `obj/vsdk_*.obj`, and the Rust library's unmangled statics (unit `rust`). Sizes are the distance to the
next symbol. The plain exe of 2026-12-20 has 3,266 objects; the `--rust` exe of the same day has 3,347, 135 of them Rust's.

**Points:** `winmain` (end of `modern_host_init`: after the static initialisers, before any game code) and `init` (the first
`exp_frame_end`).

**Per object:** an FNV-1a hash over its 8-byte words, as text. Addresses inside the exe become `name+off` (the object that holds
them) or `S:<Sum.exe address>`, a half-word that holds one (`PTR32`) the same, and committed memory outside the exe becomes
`heap`.

**Limit (Inferred):** a number equal to such an address is read as one.

`tools/globals-image-diff.mjs` matches objects by name. A Rust-owned object (unit `rust`) is therefore compared with its C++
original.

(Results below.)
