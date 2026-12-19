# Module `bitmaps`: the bitmap table, the picture files and the JPEG writer (round 11, 2026-12-19)

Round 11, lane 2 ([round11-plan.md](round11-plan.md)). Units: `vsdk/bmpman.cpp`, `vsdk/targautils.cpp`,
`vsdk/unnamed_jpeg_write_0x5565e0.cpp`.

Files: `src/rust/pathfinding/src/bitmaps.rs` (ids, strings, the pure helpers and codecs, unit tests), `bitmaps/port.rs` (the
functions, behind `cfg(not(test))`), `src/decomp/modern/rust_bitmaps.cpp` (the glue),
`src/decomp/include/engine/rust/bitmaps_rust.h`, the three units (rename windows only),
`tools/rust-bitmaps-difftest.mjs` with `bitmaps/difftest.cpp` and `difftest_root.rs`, `tools/repro/bitmaps-console.txt` and
`bitmaps-console-vulkan.txt`. Claims are tagged **Observed**, **Inferred** or **Unknown**.

The data stays the C++'s. Code lines: 1,689 of C++ in the three units, about 180 of them in functions not ported.

## Pre-port check

- **Steps 1 and 2 (Observed).** Seven compiled functions do not byte-match, the same seven that are marked `likely`:
  `bm_set_reduced` (0x502240), `bm_load_internal` (0x502720), `bm_read_header` (0x502a00), `bm_lock_tga` (0x503710),
  `m2v_skip_extension_and_user_data` (0x5549c0), `tga_rle_encode_row` (0x554ea0), `pcx_read_bitmap` (0x555f60). Each was read
  against the disassembly, line by line: the calls and their order, the compares and their signs, the widths of the stores, the
  order of the fields. No difference in behaviour. `bm_name_pool_get_length` (0x503db0, `unsure`) has no source: a jump stub.
- **Floats (Observed).** Two kinds only: `fps * 0.001f` and `num_frames / frames_per_ms * 0.001f`. The constant is the float
  0x57ef24 in Sum.exe, and a lone literal is not folded: the Rust uses `0.001f32 as f64`. No const-fold case in these units.
- **Step 3, never-written reads.** None found in the units (**Inferred**, from reading). New memory that stays unwritten is data,
  not a read: a grey .tga (types 3 and 11) leaves its pixels as the pool had them, in both languages. No settle site.
- **No C++ fix.** The strict sweep of the three units: 71 matched, 0 lost (Observed).
- **Step 4, dual calls against the original (the game agent, 2026-12-19, Observed):** `bm_read_header` 1,200 calls, `bm_set_reduced`
  1,500, `tga_rle_encode_row` 1,500: no difference in any of them. 35 calls of `bm_read_header` were flagged for other data only,
  the loading bar's redraw timer (`progress_next_time`, `progress_last_draw`), which the checker's second clock moves.
  Struck: `bm_load_internal`, `bm_lock_tga` (they allocate from the heap and the name pool), `pcx_read_bitmap` (the game has no
  .pcx), `m2v_skip_extension_and_user_data` (no caller).

## Function ledger

60 ported, 18 not ported, 1 helper merged (`bm_round_texture_size`, inline in `bm_is_valid_size`); nothing left in C++ but the
frames. **Frames:** eight functions have a `File` (a destructor) on the stack: `bm_read_vbm_header`, `bm_lock_vbm`,
`tga_read_header`, `tga_read_bitmap`, `pcx_read_header`, `pcx_read_bitmap`, `m2v_read_header`, `m2v_read_bitmap`. The glue's
`bitmaps_fr_*` owns the File and calls the Rust body with it. `bm_prefer_vbm`'s File lives in a shim (`bitmaps_f_exists`).

**Not ported, no caller** (Observed: a whole-word search of `src/decomp`, `src/link` and the Rust, 2026-12-19, finds only
the definitions, the headers and, in the last line, each other):
- bmpman (9): `bm_get_total_bytes`, `bm_get_type`, `bm_is_reduced`, `bm_is_missing_placeholder`, `bm_load_animation_path`,
  `bm_load_animation`, `bm_get_total_size`, `bm_read_pcx_header_of`, `bm_malloc`.
- targautils (9): `m2v_skip_extension_and_user_data`, `m2v_skip_extra_bit_information`, `m2v_read_slice_quantizer_scale`,
  `m2v_skip_macroblock_stuffing`, `tga_write`, `tga_write_rle`, `pcx_write`, `pcx_encode_line`, `pcx_encode_byte`.

The constructors of the two console commands and of the name pool stay C++ (static initialisers).

`bm_bits_per_pixel` is ported although only Glide and Direct3D call it.

**Check mode** (`--rust-check`; which form, and the coverage class expected from [reach-r6.md](reach-r6.md)):

| Functions | Check | Class |
|---|---|---|
| `bm_load`, `bm_load_internal`, `bm_lock`, `bm_unlock`, `bm_free_data`, `bm_release`, `bm_create`, `bm_create_missing`, `bm_replace_file`, `bm_set_mark`, `bm_release_from_mark`, `bm_init`, `bm_close`, `bm_free_entry`, `bm_alloc_entry`, `bm_alloc_entries`, `bm_hash_insert`, `bm_prefer_vbm`, `bm_read_header`, `bm_read_vbm_header`, `bm_lock_tga`, `bm_lock_vbm`, `bm_set_reduce_textures`, `bm_set_preload_on_load`, `tga_read_header` | C++ first, recorded; the Rust replays; whole state and every allocated block | a |
| `bm_set_reduced`, `cmd_load_mipmaps`, `cmd_change_texture_res` | the same | a (`writer-tex-formats`, `bitmaps-console`) |
| `bm_reload`, `bm_lock_pcx`, `bm_lock_m2v`, `m2v_read_header`, `m2v_read_bitmap` | the same | b |
| `bm_handle_to_index`, `bm_get_current_frame`, `bm_get_num_frames`, `bm_get_dimensions`, `bm_get_format`, `bm_has_alpha`, `imin` | results, one outermost call in 61 | a |
| `bm_find`, `bm_hash_name`, `bm_calc_num_pixels`, `bm_bytes_per_pixel`, `bm_get_type_from_ext`, `bm_is_valid_size`, `bm_get_mipmap_info`, `bm_get_filename`, `bm_image_error_string` | results, every call | a |
| `bm_bits_per_pixel`, `bm_get_data` | results, every call | b |
| `bytes_equal` | results, every call | a (`writer-shot-jpeg`) |
| `tga_read_bitmap`, `tga_rle_decode`, `copy_pixels_advance` | inside `bm_lock` (the pixels are its blocks); a call from outside would be trace-only, there is none | a |
| `pcx_read_header`, `pcx_read_bitmap` | inside `bm_load` and `bm_lock`, likewise | b |
| `tga_convert_pixels` | inside `tga_rle_encode_row`, likewise | a (`writer-shot-jpeg`) |
| `tga_rle_encode_row` | the Rust into memory of its own, the row restored between | a (`writer-shot-jpeg`) |
| `jpeg_write_file` | the Rust writes `<name>.rust-check`; the files are compared, the second removed | a (`writer-shot-jpeg`) |

The reach is Observed on the C++ build (reach-r6.md and the game agent's runs of 2026-12-19). Class a also needs the identical
traces of the acceptance: see Results. Every one of the 60 has a mutant in the difftest, so none is
class (c).

## How the check mode works

- The C++ units' File calls, allocations, deletes and calls into the renderer go through the glue's shims, by macros of
  `bitmaps_rust.h` that the rename windows switch on (`File`, `new`, `delete`, and `ubyte` in `bm_free_data`).
- The recorder keeps the arguments' hash, the answer, the bytes of each read, and each new block's content when it was new. So no
  file is opened twice, no texture is freed or made twice, and the pools see the C++'s allocations alone.
- The Rust gets the C++'s own blocks, with their first content put back. A block the C++ has freed again (`tga_read_bitmap`'s
  file buffer) is replaced by a `malloc`.
- `gr_page_in`, called by `bm_load` under `bm_set_preload_on_load`, locks and unlocks bitmaps itself. The Rust's state is
  compared with the C++'s just before that call, and then takes the C++'s state after it.
- The snapshot is about 400 KB a call (Inferred cost: a few tenths of a millisecond).

## Traps

- **`bm_hash_insert` of an entry with checksum -1** first looks at the slot before the table (`-1 % 2801` is -1) and can write
  there. In the original too. Only a forced copy (`bm_reload`) or a frame has that checksum, and no path in the source hashes
  one (Inferred). The difftest does, so it compares that slot as well.
- **`bm_create`'s name is each side's own literal** `"USERBMAP"`: compared as text.
- **A name outside the pool must lie below it** in memory (`bm_release_from_mark` tests `name - bm_name_pool`). Literals are in
  `.rdata`, the pool in `.data`. Observed in the linked `--rust` exe (2026-12-19): `.rdata` starts at 0x830000, the pool is at
  0x42abac0.
- **`tga_convert_pixels` can leave bytes of a packet unwritten** (16-bit to 16-bit, or a smaller source pixel): the original's. Not
  asked for by `gr_screenshot`.
- **An animation header with `num_frames` 0 divides by zero** in `bm_get_current_frame`, in both. A .vbm with 256 frames would do it.

Where the Rust differs on purpose (both counted in the report line):
- A JPEG taller than 1,024 rows overruns the C++'s stack table (C290 in `game-bugs.md`). The Rust writes it 1,024 rows at a time.
- A name that does not fit its 256-byte buffer is cut; the C++ writes past the buffer.

## Planted faults for the acceptance runs

`[Debug] RustBitmapsFault`, read at `bm_init`, in the `--rust` and `--rust-check` exes:
- **1** (easy): the first byte of every decoded .tga image is off by 0x40. `PixTrace`, `GlTrace` (the upload's bytes) and the
  captures should differ; `--rust-check` says `bm_lock differs ... block`.
- **2** (hardest to see): `total_bytes` is one too large. Only functions without a caller read it, so no trace should differ;
  only `--rust-check` can see it (`bm_load differs ... bm_bitmaps[`).

## Results

Observed, 2026-12-19:

| Check | Result |
|---|---|
| `cargo test --release` | 248 passed (4 new) |
| strict sweep of the three units | 71 matched, 0 lost |
| the one link build, `--rust` (commit 70ddae89) | unresolved 0; multiply defined 0 |
| difftest | seeds 1, 2 and 3: each the 8,461 pictures of the 11 archives and 200,000 random calls, about 6 GB of pixels and buffers: 0 differences |
| mutants | 60 of 60 caught |
| check build in the difftest | 0 differences in 86,120 compared calls; faults 1 and 2 both reported |
| acceptance (the game agent, exes of b6359c61) | **accepted**: `writer-load-hops`, `writer-tex-formats`, `writer-shot-jpeg`, `bitmaps-console` and, under Vulkan, `bitmaps-console-vulkan`, `writer-lights-fire-vulkan`: settled against `--rust` identical in state, GrTrace, GlTrace, captures and every picture that counts; 4 JPEGs and 2 Targas byte-identical |
| `--rust-check` in the game, 4 scenarios | 0 differences in 3.6 million compared calls; names cut 0, JPEGs above 1,024 rows 0 |
| planted faults | 1 caught by GlTrace (2,393 of 2,401 frames), 33 pictures and all 14 captures, not by GrTrace or the state; 2 caught by `--rust-check` alone (`bm_load differs`) |
| not counted | PixTrace pictures taken on a frame that loads a level differ with identical OpenGL calls; the settled build does the same against itself. The check exe draws the loading bar another number of times (level_load.md) |

Found while the tests were written, all in the tests, none in the port: made-up .tga files whose packets ran past the file's end;
a mutant that changed nothing; an index range too small to show the `bm_handle_to_index` mutant; and a case of `bm_replace_file`
(a half-size bitmap replaced by a file without levels) that came up only by luck and is now set up on purpose.

## What the lead must run

1. (Done: the acceptance, by the game agent, 2026-12-19 17:48.)
2. The merged tree's builds, the full sweep and `check.mjs`.
3. `tools/rust-bitmaps-difftest.mjs` to `docs/tools.md`, and C290's note: the Rust build writes the tall picture.

Hot getters: in `--rust`, `bm_handle_to_index`, `bm_get_current_frame`, `bm_get_num_frames` and `bm_get_dimensions` have no
counter, and the report line says so. Their cost was not measured (the round's rule: no timing).

## Times (from `date`, 2026-12-19)

Start 15:47; pre-port check done about 15:55; first build of the Rust 16:01; first full difftest about 16:08; end 18:07.
