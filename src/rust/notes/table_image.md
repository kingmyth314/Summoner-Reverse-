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
- The 48-level run: see "The 48-level run and the stale records" below.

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
- Some grid rows' `cells` point outside the grid cell pool: a heap address (0x597f260 in one run, 0x16f340 in the other) or two
  floats (`0x3ec30000_0b14f17a`). They are `ptr?`, counted. **Unknown** whether this is the walk or the loader; left for the
  path_assets lane.
- `pf_bsp`'s `data` is written only for types 1 (a node) and 2 (an edge), by `pf_read_typed_refs`. For type 3 it is never
  written and holds what `level_mempool` held before, which differed between runs. The table now hashes `data` by type.
- `pf_cell._unk08` is never written by the loader and read nowhere (name scan): stale `level_mempool` bytes. Skipped.
- `door_info._unk78` holds run-time heap pointers. Skipped.
- Clang passes `unsigned char *` (`bone_weights`) with `%s`, like text, and reading it to a NUL ran into heap bytes. It is
  now a pointer.
- `_unk` whole numbers that hold an address of the exe or of a registered table or string pool are hashed as that pointer:
  `script_action._unk08` and `door_info._unk5c/_unk60/_unk70`. They are the int members of anonymous unions. Before this,
  settled against `--rust` differed in every level (game agent, `requests.md` 18:55). An address inside a memory pool is not
  taken: a number there would name another offset in another build (`pf_cell._unk08`).

### The 48-level run and the stale records (2026-12-20, Observed)

- The animation characters (`ca_characters`) that stay `CA_LOADED` over a level change keep pointers into the emptied
  `level_mempool`. Their skeletons then read what the next level put there: garbage `rot_keys`, `morphs` and trigger names,
  different in each build and each run. At `masad`, 56 of 229 records differed between settled and `--rust`.
- The table therefore hashes the character records only. Their skeleton pointers are hashed as `level_mempool` offsets, which
  are the same in both builds; the skeletons themselves are not followed.
- In one case even the record's own `name` differs between two settled runs: 3 records at IkaemosTopInt. The `name` pointer
  led into the heap in one run and into the exe's code in the other.
- A candidate stale pointer for the path_assets lane (`ca_character::add_skeleton` and the level change). **Unknown** whether
  the game reads it.

After the fixes, settled twice was identical on:
- short;
- `conversation-merden`;
- `characters-levels` (8 points);
- a 3-level run (Wolong, Catacombs, masad; 5 points);
- a 4-level run (sewer, rand-hills01, IkaemosBottomInt, IkaemosTopInt; 6 points), with the skeletons no longer followed.

Settled against `--rust`, after the same fixes:
- identical on `characters-levels` (8 points) and the 3-level run;
- the 4-level run differs in 1 `pf_grid` record at IkaemosTopInt, a row whose `cells` points outside the pool (see above).

The whole 48-level run was not repeated after the last three fixes (time). Before them it differed between two settled runs at
about 10 of 50 points, all in `pf_bsp` (type 3 `data`), `pf_grid` (`~cells`) and `ca_characters` (skeletons), the
three cases fixed above.

**Cost:**
- Off: one test per frame.
- On, **Observed** in the log's times (not measured, the machine is shared): a level point takes about 0.3 to 1.7 s; `init`
  about 0.1 s.
- The 48-level file was 554 MB before the BSP fix. It is much smaller after it (the R lines of the path graph's tables per
  level); the exact size was not recorded.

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

### Results (2026-12-20)

All results below are **Observed**, from the worktree's builds after merging main 3f8141d0, on four scenarios: the short Undead
Rider load, `conversation-merden`, `characters-levels`, and the 48-level run.

**Settled twice.** `winmain` was identical in every scenario. `init` differed in 16 to 20 objects, the same ones in every
scenario. None is a never-written value: each is the operating system's or the heap's, and differs from run to run by nature.

| Object | What differs |
|---|---|
| `gl_hwnd`, `gl_hdc`, `main_wnd`, `acm_dll` | handles from the operating system |
| `gl_active_texture_arb`, `gl_client_active_texture_arb` | the driver's functions, in a DLL loaded below 4 GB |
| `timer_qpc_base`, `timer_qpc_last`, `timer_tsc_ticks` | the clock |
| `ds_buffers`, `ds_stream_src_buffer`, `snd_streams`, `snd_acm_out_buf` | DirectSound's positions and sizes (e.g. `snd_streams+8` 0x0000ed30 against 0x00011ca0) |
| `joseph_model_buffer` and the other three heroes' model buffers, sometimes `char_infos` | 32-bit fields that hold heap addresses (`bf79861f_0b10f840` against `bf79861f_0bd0a2f0`): the model data's relocated pointers point into the heap, which lies below 4 GB here |
| `packfile_entries`, `localize_non_level_buffer` | words that are a heap address in one run and an unrelated number in the other: equal as text or as raw word by word (`globals-image-diff` says so with dumps), but not as one object hash |

The model buffers' 32-bit heap addresses work only while the heap lies below 4 GB (**Inferred**). This is a 64-bit risk for
round 13's data moves, not a fault.

**Settled against `--rust`** (`characters-levels`, with dumps):
- `winmain`: 2 objects differ, 20 have another size, 66 are only in settled and 148 only in `--rust`.
- `init`: about 33 objects differ.

| Kind | Objects | Reason |
|---|---|---|
| expected | the run-to-run objects above | as above |
| expected | `help_page_draw_table` | a table of draw functions: `img` against `S:0x421d70+16`, i.e. another function, by design |
| expected | `localize_strings` | Rust owns the text: the pointers lead into Rust's buffer, which is not in the list |
| expected | `install_path` | holds the exe's own file name, which differs |
| artifact | `level_mempool`, `item_types`, `quest_table`, `bm_bitmaps`, `effect_bases`, `file_slots`, `Packfiles`, `ds_buffers` | equal word by word, as text or as raw |
| artifact | the "other size" and "only in" lists | the map's sizes (the distance to the next symbol; the Rust exe has other neighbours), the `cpp_` renames of function-local statics, and Rust-owned data under its C name |

None of these points at a parser or a static initialiser that behaves differently.

## The globals image, second form (round 13, 2026-12-21, helper_b)

Round 13's plan, step 0 item 8. The first form above had four faults (**Observed** in round 12 and in the plan's review): it skipped an
object whose size differed, and sizes were the distance to the next symbol; it mixed text and raw words in one hash, so a pointer to the
wrong text could pass; it listed renamed statics as "only in"; and an address it could not name became `img`, which passes.

**The second form** (`modern/globals_image.cpp`, `tools/exe-objects.mjs`, `tools/globals-image-diff.mjs`; docs/tools.md, round 13):
- The game writes the bytes only: every non-zero 64-byte block of `.data` and `.bss`, and the committed memory outside the image.
  Everything else happens offline, with both exes.
- **Objects** come from the exe itself: its symbol table, its DWARF (every variable's address, size and type; 3,207 objects of the game's
  and engine's units in the settled exe) and, for a Rust static, its own input section in the map (its exact size).
- **Sizes** are the debug information's. A Rust array that rounds up to its 16-byte alignment is not "another size".
- **One form per word:** the type says which words are pointers (8 bytes; 4 for a `ptr32`/`PTR32` field). A pointer is compared by what
  it names: an object and offset, a function by name or Sum.exe address (either matching), a string literal by its text, `heap`, `dll`, or
  its number when it points nowhere. Every other word is compared by its bytes; when the bytes differ but the word (or each 32-bit half)
  names the same place in both exes, it counts as equal and is counted ("number words that name the same place"): addresses kept in
  ints, unions, and the 32-bit pointers of relocated file records. A union counts as numbers.
- **Names** are matched across the renames: `cpp_x`, `X_ol_cpp` and the other reference classes, helper_a's `<unit>$x`, a file static made
  extern. A file static keeps its unit in the key.
- **An address of the image that has no name** is listed and counts as a difference.
- **Not compared, and listed:** a global clang narrowed in one build only (it keeps a bool for "was set", or one field: the bytes are
  another form of the value; 6 objects in settled against `--rust`), the pieces clang splits off a global (`x.0`), virtual tables and type
  information (the compiler's; the glue's tables are round 15's).
- **Constants:** `--constants` compares the read-only objects from the exe files (no run). Settled against `--rust`: 208 in both, all
  identical (Observed 2026-12-21).

**Results, Observed 2026-12-21,** short Undead Rider load (`testsaves/04-undead-rider.sav`, `tools/repro/undead-rider.txt`, 120 frames),
one test folder, the worktree's settled build and its `--rust` build with `RUST_INIT_SUMMONER`, `_COMBAT`, `_UI_MANAGER` (startup.md):
- **Settled twice:** `winmain` 3,207 objects, all identical; `init` all identical except 9 known run-to-run objects (the handles `gl_hwnd`,
  `gl_hdc`, `main_wnd`, `acm_dll`, the OpenGL driver's two functions, the three clock values). The model buffers' 32-bit heap pointers
  now compare as heap addresses (36 halves), so they no longer differ.
- **Settled against `--rust`:** `winmain` 3,177 in both, all identical. `init`: 3 differ, each explained: `localize_strings` (Rust owns the
  text since round 2: its pointers lead into Rust's buffer), `os_msg_handlers` (the agent's handler: the Rust harness, `RustHarness=1`),
  `install_path` (the exe's own name). Another size: `item_obj_pool` (200,000 | 200,208: the Rust pool has one spare record, objects.md).
  Only in settled (30): the 24 localize objects Rust owns under other names, three function-local timers that round 6's Rust moved to
  file scope (they are in the `--rust` list under their file-scope names), three function-local statics of `levelrender` the `--rust`
  C++ no longer has. Only in `--rust` (131): the Rust modules' counters and fault switches, the three start-up slots, the moved timers, and
  C++ statics that the plain build narrows or drops.
- **The planted swap** (section 3 of startup.md): `winmain` shows 4 objects differ, the links of the swapped parameters
  (`cmdline_param_eax: +0 cmdline_param_pack | cmdline_param_glide`).
- **Speed:** the compare takes about 6 s per pair of images (not measured beyond `time`; the machine is shared).

## The table image reads gamesound.cpp's statics by their symbols (round 13, 2026-12-21, helper_b)

**Correction (Observed 2026-12-21, game agent and helper_a, `R13\lead\requests.md`):** the two tables `surface_types` and `feedback`
read `game/gamesound.cpp`'s file statics through the Sum.exe address table (`modern_sum_va(0x941bd8)` and five more). The address table
has no row for a file static (`tools/addr-table.mjs`), so those addresses landed inside a neighbouring row: settled and `--rust` read
other bytes (`feedback` showed what look like sound handles), the same in both, so they compared equal; `--rust --data first_auto`
read others again and differed at every point. The game was never wrong (its sound traces were identical), the device was.
- **Now:** `table_image.cpp` finds them by their link symbols in the exe's own symbol table: the data tool's `game_gamesound$<symbol>`
  first (Rust defines it), then the C++ `_ZL...` symbol. These two were the only tables read through the address table (6 addresses);
  every other table is read through its C++ declaration, which the linker resolves to whichever side defines it.
- **Checked (Observed):** short Undead Rider load (120 frames), one folder, settled twice, `--rust`, `--rust --data first_auto`, with
  `--tableimage-dump feedback,surface_types`: all four table images identical (2 points, 142 table images). `feedback` now reads
  `num_feedback_sounds 37`, first-sound indices that rise (`1c1c1e1e1f...`), counts 0 to 3 and chances of mostly 100 (`0x64`);
  `surface_types` 0 at `init` and 13 after the level load (the level's table).
- **The globals image on wave 1** (same runs): 3,385 objects in both settled and `first_auto`; 170 of them are C++ in one exe and Rust in
  the other (`--moved` lists them), against 23 for plain `--rust`. Of the 150 objects of group `first_auto` 147 are compared; the other 3
  have no C++ object to compare with (`feedback_event_names` has no debug information in the C++ build, `options_sfx_slider_size` and
  `char_types_initialized` are folded or dropped by clang). `winmain`: all identical; `init`: the same three explained objects as plain
  `--rust`. The images now also compare read-only objects (from the exe file, relocated to where the exe was loaded), so an object one
  build keeps read-only and the other writable is compared too.

## The table image in Rust (round 14 stage 1, 2026-12-22, table_image)

Round 14's plan ([round14-plan.md](round14-plan.md), stage 1: the instruments) moves the writer of the table image to Rust; the C++ writer
(`modern/table_image.cpp`) stays whole as the reference.

| Part | File |
|---|---|
| the writer | `src/rust/pathfinding/src/table_image.rs` (feature `table_image`, define `RUST_TABLE_IMAGE`; both set by `--rust`, `--rust-check`, `--retire`) |
| the schema (generated) | `src/rust/pathfinding/src/table_image/schema.rs`, from `schema-gen.cpp` and `schema-gen.mjs` beside it |
| the glue | `src/decomp/modern/rust_table_image.cpp`; the list of globals `include/engine/rust/table_image_rust.h` (`TI_GLOBALS`) |

**Which writer:** `[Debug] RustTraces` (helper_a, step 0): 0 the C++ (the default in stage 1), 1 the Rust, 2 both on the same points, the
C++ first. Under 2 the Rust file is the C++ one's name with `.rs` before the extension (`agent\tableimage.rs.txt`, and under repro-run
`agent\repro-tableimage.rs.txt`). The two files must be byte-identical. The Rust's log lines start `table image (rust):`.

### The schema: clang's `__builtin_dump_struct` written down

The C++ hashes a record from the calls `__builtin_dump_struct` makes to its callback: the field names, the type texts, the conversions.
Rust has nothing like it. `schema-gen.cpp` (a tools-only program, compiled with the same headers and defines as the game) asks clang for
the same calls on a probe buffer for each of the 76 record types the C++ dumps (54 table types, the 22 of the registry `ti_types`), and
`schema-gen.mjs` writes them to `schema.rs` with where each value lies:
- **Where:** pass k sets the probe's bit B when bit k of B is set, so a value read in pass k has, in its bit 0, bit k of the field's first
  bit index. Up to 14 passes (the largest record has 1,800 bytes) give every scalar's bit offset (bit-fields included). An array, or a record clang cannot print (`vector3` has a
  copy constructor), is passed as `*%p`: its address, so its offset directly.
- **How wide:** from the conversion (`%hhd` 1, `%hd` 2, `%d` 4, `%lld` 8; `bool` 1; `%c`, an enum of one byte), checked with a pass where
  every bit is set (an unsigned value then has as many bits set as it is wide; a float, converted to double, has its 29 low bits zero).
- **Checked:** every pass must make the same calls; offsets must lie inside the record. **Observed 2026-12-22:** a `bool` reads as
  (byte != 0) in the generator, so passes 0 to 2 (bytes 0x55, 0x33, 0x0f) say 1; its byte comes from the passes from 3 on.
- `schema.rs` also has, for the hand-written walkers, the offset, size and signedness of each member they read (`MEM`), the constants
  (`VAL`), and each global's size and array count (`GLOBAL`). The generator's output is the same with the experimental defines alone and
  with the `--rust` build's (Observed 2026-12-22).
- **Regenerate** after a header change of a type the image reads: `node src/rust/pathfinding/src/table_image/schema-gen.mjs`. At start the
  Rust compares each global's size with the glue's `sizeof` (`rs_ti_global_sizes[]`) and stays off with an error line if one differs.

Facts about clang's dump found on the way (Observed 2026-12-22, llvm-mingw 20260908, `-std=c++14`):
- The top-level record ends with `"}\n"` (no `%s`), so `ti_cb` never pops for it; a nested record ends with `"%s}\n"`.
- A named union member's type text is its name (`NU`), so only an unnamed union (`union (unnamed ...)`) sets the path's union flag. None
  of the 76 types has one: their unions are anonymous and listed as the record's own members.
- An enum of one byte is printed with `%c`; strings with `"%.32s"`; a `__ptr32 __uptr` pointer's text is `T * __uptr` (no `__ptr32`).

### A device the C++ has without meaning to: the upper half of a 32-bit text pointer

A `char *PTR32` member (`effect_base::name`, `script_action::text`, `ca_trigger::name`) reaches `ti_cb` as a 64-bit `%s` argument, but
clang stores only its 4 bytes into the argument's stack slot (`movl %eax, 0x20(%rsp)`, Observed in `modern_table_image.obj`). The upper
half is what the previous 64-bit argument left in the same slot: for `script_action::text`, the upper half of `nav` (the 8 bytes before
it); for `effect_base::name`, a bit-field's width (0). The C++ does not mask a `%s` value (it masks `%p`), so that is the pointer it
reads. The Rust keeps the slot's upper half per dump (`Slot` in `table_image.rs`) and builds the same value. If a 32-bit text came before
any 64-bit argument of its dump (none does in the 76 types), the Rust takes 0 and says so once in the log.

### The rest

Line by line as the C++: the walkers, the 71 tables with their skip lists, the ranges, the address table (`.addr`, sorted with the C
runtime's `qsort` so equal keys end in the same order), the gamesound statics by their COFF symbols, the file (the C runtime's `fopen` in
text mode, as the C++). Numbers are formatted in Rust, floats (`%.9g`, `%.17g`) by the C runtime's `_snprintf` (the C++'s own formatter;
since round 15, 2026-12-23, by [cfmt.rs](format.md), and only the unit tests still call the C function).
The fault handler `veh` is registered from Rust (`AddVectoredExceptionHandler`, `extern "system"`); like the C++ one it logs the table,
record, field and address and lets the game crash (`EXCEPTION_CONTINUE_SEARCH`). Under `RustTraces=2` both are registered; each logs only
while its own writer walks.

**Planted faults** (test only, `[Debug] RustTableImageFault=N`, the Rust writer only): 1 the record hash seed `FNV0 ^ 1`, 2 the field
`weight_mult` of `materials` skipped, 3 the point number one higher. Each changes the Rust file from the first point on.

**Unit tests** (`cargo test --features table_image`, the difftest of the pure parts against the C runtime): decimal and hex numbers and
`%.9g`/`%.17g` against `_snprintf` (200,000 random values), the comma lists against the C++'s `strstr` loop, the `.addr` lines against
`sscanf`, FNV-1a's test vector, and the schema's own consistency.

### Results (2026-12-22, Observed; the game agent's acceptance i1 of 838b32dc, `--rust` x64, `RustTraces=2`)

- **Byte-identical** `.tables.txt` and `.tables.rs.txt` in all 29 dual runs: 21 scenarios with `--tableimage` (among them
  `tableimage-levels48`, 38 MB, every level; characters, conversation, shops, the cutscene, the item screens, effects, bosses, spells,
  saves, journal, world map, credits), 3 with `--tableimage-dump all` (1.2 million D lines in `characters-levels`, with unresolved
  addresses, `as-ptr` and followed records; `effect_bases`' 32-bit names read as text), 5 with `--tableimage-every 60`.
- The round 12/13 known differences (the path grid and doors in `levels48`) are differences between builds; in one run both writers read
  the same memory, and the pair was identical there too.
- **Planted faults:** each of the three made both of its runs differ (1 and 2 at the first `T materials` line, 3 at `P 0 init`).
- **`RustTraces=1`** on `undead-rider`: the Rust writer alone wrote `repro-tableimage.txt`, no `.rs` file, no C++ log line.
- No `ERROR`, `FAULT` or 32-bit-text line from the Rust in any run's log.
- **`--retire table_image`** (helper_a's `RUST_TABLE_IMAGE_RETIRED`): the C++ writer is under `#ifndef RUST_TABLE_IMAGE_RETIRED`, and the
  glue then calls only the Rust (commit 301e3e28; not built here).
