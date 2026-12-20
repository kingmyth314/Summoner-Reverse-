# Module `path_assets` (round 12, 2026-12-20)

Round 12's lane 3 of the full rewrite ([round12-plan.md](round12-plan.md)): the path graph loader of `game/pathfinding.cpp` and the
asset readers that stayed C++ because of a `File` / `TextFile` / `FileReader` in their frame (the reason of the round). 23 functions,
3,006 instructions (lanes12.md), all ported; the frame objects come from helper_a's device 1 (`file_objects_*`).

| Unit | Functions |
|---|---|
| game/pathfinding.cpp | `pathfinding_load_graph`, `pf_read_region`, `pf_read_typed_refs`, `pathfinding_free_graph`, `pf_compute_graph_bounds`, `pf_read_edges`, `pf_read_edge_list`, `pathfinding_init`, `ai_path_pool_init`, `pf_skip_node_floats`, `pathfinding_atexit_free` |
| game/characterinfo.cpp | `charinfo_load_script_anim` |
| game/unnamed_cutscene_0x434900.cpp | `cutscene::load_files` |
| game/unnamed_cutscene_script_0x4ed050.cpp | `cutscene_script_load` |
| game/unnamed_icam_0x410760.cpp | `new_icam_load` |
| vsdk/character.cpp | `ca_character::add_skeleton`, `ca_load_preload_index` |
| vsdk/effect_mem.cpp | `effects_load_bases`, `effect_base_read` |
| vsdk/gr_font.cpp | `gr_font_read_file` |
| vsdk/skeleton.cpp | `vim_load`, `vim_reload_bitmaps` |
| vsdk/geom/vfx.h (inline) | `vfx_face_uv_anim::relocate` |

Files: `src/rust/pathfinding/src/path_assets.rs` (the Rust, about 1,560 lines), `src/decomp/modern/rust_path_assets.cpp` (glue: shims,
public names, check mode, report, the planted faults), `src/decomp/include/engine/rust/path_assets_rust.h` (reference classes, exports,
x64 layout asserts), the units (rename windows with `RUST_PATH_ASSETS_RETIRED` guards, one settle site, two accessors in effect_mem.cpp),
`tools/rust-path_assets-difftest.mjs` with `src/rust/pathfinding/src/path_assets/difftest.cpp` and `difftest_root.rs`. One line of
`modern/rust_vfx.cpp` (the relocate shim calls this module under `RUST_PATH_ASSETS`; the lead's permission, 2026-12-20) and the
`RETIRE` row `path_assets` (bodies only) in `tools/link-build.mjs`.

## Times (from `date`, 2026-12-20, EST)

| Step | Time |
|---|---|
| start (step 0) | 15:22 |
| end of the pre-port check | about 15:42 (the advisor's gaps closed after it) |
| first build of the Rust (`cargo check`, no warning of the module) | about 15:50 |
| strict sweep of the nine units, 0 lost | 15:52 |
| difftest first 0 differences (4,952 calls) | about 16:10 |
| difftest 0 differences, 22 of 22 mutants | 16:40 |
| `--rust` and `--retire path_assets` link builds, unresolved 0 | 16:52, 16:58 |
| end | about 17:05 |

## Pre-port check (rust-port.md "Before porting a module")

**Steps 1-2 (Observed, 2026-12-20, `tools/asm.mjs fn` against the C++):** five functions do not byte-match (vc6-matches.txt
"differs"); all are `likely`. The other 17 match byte for byte (`vfx_face_uv_anim::relocate` is an inline of `vfx.h` with no row: no
unit compiles it at its address; its code at 0x564810 is six calls of `vfx_track__relocate` 0x5202b0 in the order u0, v0, u1, v1, u2, v2,
which the C++ loop and the Rust keep).

| Function | Read against the disassembly |
|---|---|
| `pf_read_edges` 0x49c970 | same: the count stored first, the down-counter without entry test, the second uint16 stored as a byte, `_pad0b` and `search_id` zeroed |
| `pathfinding_load_graph` 0x49cdd0 (920) | same statement order of every read and pool carve; `version` must be 0x6d (`jg`/`jl` to the close + DebugError loop, so the `< 0x6c` branches are dead); `layer_links` ORs both directions with the layers re-read from the record; the mem size taken after `set_current_mempool(NULL)`; `sprintf` into `string_buffer` (a global: the Rust writes it too) |
| `cutscene_script_load` 0x4ed0f0 | same: File then TextFile constructed, `strstr` / `strcat` of the suffix, unload before the open, the two exits destroy TextFile then File |
| `ca_character::add_skeleton` 0x540970 | same: `ca_current_character` stored first, the full test (100) before the duplicate search, `new skeleton` before FileReader and File, the preload branch only when `size < 0x100000` |
| `effects_load_bases` 0x51cf60 | same: the five memsets (8, 6, 0x30, 0x1b8, 0x1b8 dwords), `effects_name_order` 0..439, `effects_num_names` never reset, `category` not reset per line (D24701), the bit-field stores (`& 0x47ffffff` category and resident, data 0, `& 0xfe7fffff`) |

**The one float site** (`charinfo_load_script_anim`, `(int)(f.size(name, path_id) * 1.2f)`): Observed in the x64 object (clang, the
build's flags): `cvtsi2sd`, `mulsd` with the double of 1.2f, `cvttsd2si`; Sum.exe's x87 product is exact at 53 bits, so both agree. The
Rust does the same (`cvtt(size as f64 * 1.2f32 as f64)`). Not a constant fold (`const-fold.md`): 1.2f is a float literal.

**No behavioural C++ error was found; no C++ fix.**

**Step 3, the original's undefined behaviour** (Observed by reading):
- **Never-written read, settled under `#if defined(RUST_PATH_ASSETS) || defined(SETTLE_UNINIT)` (1 site):** `vim_reload_bitmaps`'s
  `vim_header hdr` (its constructor is empty): a short header leaves fields unwritten that `vim_read` copies into the mesh. Both sides
  zero it (the same fix round 4 made in `vim_load_file`). The difftest's `vim_read_header` stand-in logs the header's bytes before the
  read, so the settle is compared.
- **Fixed buffers the C++ overruns** (stack smashing in the original; the Rust uses larger buffers and counts the event
  `buffers the C++ overruns` in the report): `cutscene_script_load`'s `filename[0x24]` (a name of 24+ characters) and the copy into
  `cutscene_script_name[0x24]` (the Rust stops at 0x23 characters); `new_icam_load`'s dropped `msg[64]` (a missing character name of 20+
  characters); `vim_load` / `vim_reload_bitmaps`' 41-byte names; `add_skeleton`'s 0x80-byte error text; `effects_load_bases`' 33rd
  name of a line. Unknown whether the game's own files reach any of them: the at-exit report of the acceptance runs shows the count.
- **Kept as the C++ does it, through raw pointers:** the loader indexes `pf_layer_links[20]` with the file's layers and every pool with
  the file's indices (no check); `ca_load_preload_index` checks neither the 70 slots nor the 1 MB; `new_icam_load`'s `strcpy` into the
  0x21-byte name field; `gr_font_read_file`'s `strcpy` into `filename[32]`; `cutscene::load_files` with more than 50 sequences.
- **No `new` / `std` in our own code:** the check glue's buffers are `malloc`'d (the pool rule of AGENTS.md).

**Step 4 (dual calls): struck for all 23** (`R12\dual\requests.md`, 2026-12-20 15:58): every function opens and reads a file through
the file layer and allocates from the current pool or changes the world (the script unload, a character's skeleton list); the
readers run only inside the loader on its open File. The non-matching five were read against the disassembly instead.

**The scope ledger:** every function of the lane is reached (lanes12.md "runs", round 11's coverage) except `vim_reload_bitmaps`
("never reached in a scenario"); its only caller is `character_load` (vsdk/character.cpp) when a loaded character's mesh has lost
its bitmaps. Asked of the writer (`R12\writer\requests.md`); covered by the difftest. Nothing is left unported.

## How each function is checked

| # | Function | Ported | Check mode (`--rust-check`) | Coverage |
|---|---|---|---|---|
| 0 | charinfo_load_script_anim | yes | trace-only (a move in the character tables, skeletons, living characters' anims) | (a) |
| 1 | pathfinding_load_graph | yes | **twice-load compare** (below) | (a) + (b) |
| 2 | pf_read_region | yes | inside the loader's compare (trace-only when outermost: never) | (a) + (b) through the loader |
| 3 | pf_read_typed_refs | yes | as 2 | (a) + (b) through the loader |
| 4 | pathfinding_free_graph | yes | compared (snapshot of the graph globals; `avoid_seglists_clear_refs` is idempotent and runs on both sides) | (a) + (b) |
| 5 | pf_compute_graph_bounds | yes | compared (`pf_bounds`, `pf_cur_*`) | (a) + (b) |
| 6 | pf_read_edges | yes | as 2 | (a) + (b) through the loader |
| 7 | pf_read_edge_list | yes | as 2 | (a) + (b) through the loader |
| 8 | pathfinding_init | yes | trace-only (`atexit`) | (a) + (b) |
| 9 | ai_path_pool_init | yes | compared (the pool by a malloc copy, the three globals) | (a) + (b) |
| 10 | pf_skip_node_floats | yes | as 2 | (a) + (b) through the loader |
| 11 | pathfinding_atexit_free | yes | trace-only (frees the debug path) | (b); (a) at exit |
| 12 | cutscene::load_files | yes | trace-only (the camera tracks) | (a) + (b) |
| 13 | cutscene_script_load | yes | trace-only (it unloads the old script: actors deleted, objects created) | (a) + (b) |
| 14 | new_icam_load | yes | compared (the 0x3628-byte table) | (a) + (b) |
| 15 | ca_character::add_skeleton | yes | trace-only (skeletons in the pools) | (a) + (b) |
| 16 | ca_load_preload_index | yes | compared (counts, the table, the 1 MB buffer by malloc copies) | (a) + (b) |
| 17 | effects_load_bases | yes | trace-only (string pool, effect pools) | (a) + (b) |
| 18 | effect_base_read | yes | compared (the base record, the four outputs) | (a) + (b) |
| 19 | gr_font_read_file | yes | compared: the arrays are allocated twice; from a pool the offset is reset between the sides (same addresses), from the heap the Rust's blocks are freed after a copy (contents compared) | (a) + (b) |
| 20 | vim_load | yes | trace-only (the mesh in the pools) | (a) + (b) |
| 21 | vim_reload_bitmaps | yes | trace-only | (b) only: never reached (above) |
| 22 | vfx_face_uv_anim::relocate | yes | compared (the 72-byte record) | (b); (a) once the rust_vfx.cpp line is on main (it is on this branch) |

Totals: 23 ported, 9 compared (1 by the twice-load), 14 trace-only (5 of them only ever nested in the loader's compare), 0 left in
C++, 0 not ported. Coverage: 21 in class (a) (round 11's coverage "runs"; relocate through this branch's `rust_vfx.cpp` line), 23 in
class (b), 1 (vim_reload_bitmaps) in (b) only.

**The loader's twice-load compare** (`RUST_PATH_ASSETS_CHECK`): before the Rust, the globals the loader writes (40 ranges incl.
`pf_graphs`, `pf_layer_lists`, `pf_layer_links`, `string_buffer`, `level_mempool`), the level pool's offset, the current pool and the
pool bytes from that offset (up to 16 MB, malloc) are saved; `progress_update` is muted for the Rust pass and its calls counted. After
the Rust: its region and `ai_path_nodes` are copied out; the globals and the pool bytes are written back (so a field one side leaves
unwritten does not compare equal by accident), the offset reset; the C++ then loads into the same addresses, so the graph's pointers
compare as bytes. Compared: result, end offset, the region byte by byte, the globals, `ai_path_nodes`, the count of `progress_update`
calls (the C++'s from `progress_update_count`). **File layer:** each side opens, reads and closes its own `File` (helper_a's device);
the slot is freed by `close`, and no other state of the file layer persists between the two loads (Inferred from `File::open` /
`read` / `close`: slots and the packfile handles only). `FileTrace` sees two opens per load in the check build only.

## The difftest (`tools/rust-path_assets-difftest.mjs`, Observed 2026-12-20)

Units compiled with `RUST_PATH_ASSETS` (skeleton.cpp also with `RUST_SKELETON`, the cutscene script unit with `RUST_GAME_MISC`, so
`vim_read`, `skeleton::read` and `cutscene_script_unload` are the test's stand-ins), `vsdk/parse.cpp` and `stringpool.cpp` real, the
glue for the shims, the Rust module alone (rustc). Linked at image base 0x400000 and patched not large-address aware (the PTR32 fields:
the effect pools crashed above 4 GB). Stand-ins log every call: File over the 11 archives of the test folder (2,077 files of the
module's types: 60 graphs, 7 fonts, 94 camera files, 671 skeleton files, 825 meshes, 156 preload indices, 193 effect files, the
three icam tables, the cutscene scripts), FileReader, the pools and `new` (arenas both sides get back), DebugError (a longjmp with
round 10's xmm6-15 wrapper), `read_track`, the script parsers, the lookups. Made-up files: graphs of version 0x6c and 0x6e and six
truncated graphs, fonts of version 0 / 2 / PAL8 / truncated, camera files with a bad magic / old version / no shot, two icam tables
(600 items, found and missing names, long names), scripts of another level and a good one, preload indices, a short mesh header.

Result (Observed 2026-12-20, about 16:40, before the merge of main 3f8141d0): **0 differences in 4,986 calls** (137 graph loads, 427
skeleton adds, 828 vim loads and 828 reloads, 108 camera entries, 73 script loads, 160 preload indices, 190 effect headers, 12 font
reads, 2,000 relocates ...). The cases that end in DebugError are only the made-up ones (4 graphs, 2 scripts, 2 skeletons, 1 font).
**22 of 22 mutants caught**: one per function except `charinfo_load_script_anim` (below); the five readers of the graph through the
loader; the relocate's in the test's reference (an inline of vfx.h: no unit to change).

What the mutants found in the test itself (fixed before the result above): a mutant's run must still play the other cases on the C++
side (else the free, the bounds and the base reads saw empty state); `skeleton_count_limit` is 0 until `ca_init_globals` sets -1, so
every new skeleton was fatal on both sides; the stand-in script parsers read one line where a record has several (66 of 73 script
loads ended in DebugError); an arena reset between skeleton cases left dangling skeleton pointers into memory the other side had just
reused (201 false differences, `rs 0 cpp 3`).

`charinfo_load_script_anim` is not in the difftest: it needs a living Character with an instance, a ca_character and a char_info with
move lists, and calls into the character tables. Class (a) only (round 11's coverage: "runs").

## Planted faults (`[Debug] RustPathAssetsFault`, read before the first graph or icam load; logged as PLANTED FAULT)

1. **Easy:** the loader never sets `PFN_NO_EDGES` on a visibility node. Must be caught by the table image (the path graph's nodes),
   by `--rust-check`'s twice-load compare (`graph pool region`), and by the state trace (paths) on any walking scenario.
2. **Hard:** `new_icam_load` stores the heading as the bank of the item entries. Nothing changes until an item is shown in its
   camera: must be caught by the table image (`new_icam` tables) and by `PixTrace` / captures on an inventory or shop scenario
   (`inventory-shop`, `items-shop-weapons`).

## What the lead must run

- The branch contains main 3f8141d0 (helper_a's devices 1-4, merged 16:40): it calls `file_objects_File_ctor/_dtor`,
  `file_objects_TextFile_ctor/_dtor/_Open`, `file_objects_FileReader_ctor`.
- Acceptance (`R12\game\requests.md`): the 48-level run (graph per level), `characters-levels`, `writer-cutscene-play`,
  `inventory-shop`, settled vs `--rust` with `--pixtrace 60 --gltrace --tableimage`; `--rust-check` with no `differs` line.
- `node tools/rust-path_assets-difftest.mjs --game <test folder>` and `--mutate all` (through the build lock).

## Traps found

- `vim_read` returns `int`, not `bool` (skeleton.h); the shim and the Rust use `c_int`.
- Our difftest must link low (as the game: `--image-base 0x400000`, not large-address aware): PTR32 fields truncate pointers above
  4 GB.
- A constructor logged on one side only: the device's constructors are not calls of the original; the difftest logs `File::File` /
  `FileReader::FileReader` themselves, so both sides log them.

## Results (Observed, 2026-12-20)

| Check | Result |
|---|---|
| strict sweep of the nine units (`VC6_STRICT=1 ... --only <the nine> --check`), 15:52 | 241 matched there, 241 now, **0 lost** |
| `cargo test --release` (the module is out of test builds, as effect_mem.rs), 16:24 | **266 passed** |
| difftest, 16:40 (and again after the merge, below) | **0 differences in 4,986 calls**; 22 of 22 mutants caught |
| `--rust` link build (main 3f8141d0 merged), 16:52 | 259 units, **unresolved 0; multiply defined 0**; `.addr` 8,726 symbols |
| `--rust --retire path_assets`, 16:58 | **unresolved 0; multiply defined 0**; `llvm-nm`: none of the module's 22 `cpp_*` (the `--rust` exe has them); the 23 `rs_path_assets_*` exports in both |
| settle sites added | 1 (`vim_reload_bitmaps`' header) |

Code: about 1,560 lines of Rust, 690 of glue, 170 of header; difftest 1,000 lines of C++ and 190 of driver.
