# skeleton: round 4 notes (2026-12-15)

Module `skeleton` (slot `RUST_SKELETON`): the units `src/decomp/vsdk/skeleton.cpp` (Sum.exe 0x543030-0x544a8d: the
.vim meshes and the .mvf skeletons) and `src/decomp/vsdk/character.cpp` (0x540810-0x541952: the base characters, their
skeletons and meshes, the mesh slot table, the preload index). They come before character_instance (round 3, Rust) in
the animation chain: character_instance reads the skeletons, meshes and bones these units load. 62 functions in all
(28 + 34, as reach.md counts them); 48 ported.

Files: `src/rust/pathfinding/src/skeleton.rs` (the Rust), `src/decomp/modern/rust_skeleton.cpp` (the glue),
`src/decomp/include/engine/rust/skeleton_rust.h` (layout asserts, the reference classes, the exports), the rename windows
and four UB settlements in the two units, the difftest (`tools/rust-skeleton-difftest.mjs`,
`src/rust/pathfinding/src/skeleton/difftest.cpp`, `difftest_root.rs`).

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read; fast-forward to f1be97c; Sum.exe and hybrid-addrs.txt copied) | 06:34 |
| End of the pre-port check | 06:42 |
| First build of the Rust (cargo build of the crate) | 06:55 |
| Port, glue and windows compile (first commit) | 06:58 |
| Difftest: 0 differences, 3 seeds x 300 rounds | 07:36 |
| Mutants: 48 of 48 caught | 07:39 |
| Link builds (--rust, --rust-check, plain x64, VC6 fixed) and the strict sweep of both units | 07:40-07:46 |
| End | 07:48 |

Most of the time between 06:58 and 07:36 went into the difftest's generators: the original crashes on several inputs
(listed below), and each one had to be kept out of the random files. The build lock waited 0 to 149 s per grant.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed).** Two of the 62 do not byte-match (`vc6-matches.txt`, `tools/vc6-compare.mjs`):
`skeleton::read` 0x544090 (`likely`, D14004: distance 50, register and SIB order, the trigger loop's pointer) and
`ca_character::add_skeleton` 0x540970 (`likely`, D21201 / D25800: distance 6, the result register). The other `likely`
tags of character.cpp are the compiler-generated initialisers (not ported, no code of their own).

**Step 2, read against the disassembly (`node tools/asm.mjs fn`, Observed).**
- 0x544090 `skeleton::read`: the signature test and version read, the five root epsilon tests (`fabs` and `fcomp`
  against 0x581930 = 0.0001f) with `root_disp.y` forced to 0; the bone arrays (`num_bones + num_bones * 0x2c` into
  `skeleton_mem_used`); the old-version count pass (seek `nrot * 0x24` for version 2 to 4, `* 0x28` below; the last
  bone's position keys not skipped; `push 1` before the branch, one call); the key arrays and `20 * rot + 40 * pos`;
  the per-track counts stored as u16 (`test ax, ax; mov word; jbe`) and the key pointers; the three rotation key
  formats (version 5+: 4 + 8 int16 and two int8; version 2 to 4: two floats `* 2.54f` 0x581afc; below: a normalised
  quaternion `* 16383.0f` 0x581b00 and five floats `* 127.0f` 0x581aa8 / `* 2.54f`, each through `_ftol`); the
  position keys through skeleton_read_tag_records (return false on its error, before the memory total); init_tangents
  below version 2; the eof branch (`(end - start) / 5`, the triggers at `start`); the fades `* 160`; the five
  255-byte names and times; the morphs (version 4+: id int or int16 by version 8, key count from the frames below 8,
  `_unk08 = 1`, 16 bytes per key, a short loop counter); the `+ 0xd0`, peak and limit. Same as the C++. Constants
  checked in Sum.exe (Observed with a PE reader): 0x581930 0.0001f, 0x581b00 16383, 0x581aa8 127, 0x581afc 2.54f.
- 0x540970 `add_skeleton`: the count test and error loop, the dup loop (`cmp cl, 1`, `_stricmp(skeletons[i] + 8,
  filename)`), new(0xd0) and the 5-argument constructor, the preload test (`size < 0x100000`, `ca_preload_data +
  offset`), the file branch, the store and the result. Same as the C++.
- **x87 order (the D27200 lesson):** every float expression of both functions is a single product (`fld; fmul; _ftol`)
  or a single compare; there is no order to get wrong. The 64-bit build evaluates each product in double and truncates
  with cvttsd2si; a product of two floats is exact in double, so it equals the x87 result (Inferred from the formats).

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour, and what the Rust builds do.** Under `RUST_SKELETON` only (the shipped, fixed and plain
x64 builds are unchanged; the sweep below), both sides get the same defined value, and the Rust counts each case in an
event slot (reported on the `rust skeleton:` total line). These are the uninitialised reads the round asked for
(the trace investigator's `blend_bone_keys` kind):
1. **`skeleton::get_root_rotation`** slerps from `quaternion()`, an empty constructor: stack garbage (Observed in the
   clang x64 assembly: the temporary at `[rsp+32]` is never written). Both sides: the identity. Event "get_root_rotation
   from the never-written quaternion" (every call). No caller in the game (reach: 0 calls).
2. **`skeleton::read`'s trigger names:** `char buf[256]; r->read(buf, 0xff); strlen(buf)`. A memory-mode read that would
   reach the end returns 0 without writing `buf` (the vfile unit's FileReader::read), and `buf[255]` is never written,
   so `strlen` reads stack garbage when the 255 bytes hold no NUL. Both sides: `buf` zeroed first. Event "trigger name
   read short or without NUL".
3. **`skeleton::read`, version 0/1 keys:** `quaternion q; r->read_quaternion(&q)`: a short read leaves `q` unwritten
   (FileReader::read_quaternion returns without writing). Both sides: zeros. Event "old-version rotation key read short"
   (the Rust compares `tell()` before and after).
4. **`vim_load_file`'s header** (found by the difftest, Observed): a short .vim header makes `read_vector` stop without
   writing `hdr.center`, while the later `radius` and `data_size` reads still succeed; `vim_read` copies the unwritten
   center into the mesh. Both sides: `hdr` zeroed. Event "short .vim header" (counted in vim_read_header).

Not settled (the C++ alone runs them, or both sides read the same bytes):
5. `~skeleton` unlinks through `next` / `prev`, which no code writes (grep: no writer; the constructor sets neither):
   heap garbage. And with `num_bones <= 0`, `bone_weights` / `tracks` are never written either, and the destructor
   frees them. reach.md: `~skeleton` 0 calls (the characters are in mempools, so nothing is deleted). C++ only.
6. `add_skeleton` ignores a false `read`, which leaves the fades and triggers unwritten for character_instance to read.
   C++ only (`add_skeleton` stays C++); event "skeleton read failed" counts the false results.
7. `vim_reload_bitmaps` passes a header that `vim_read_header` leaves unwritten below version 6, and `vim_read` seeks
   by its `data_size`. C++ only.
8. `report_memory` walks all 100 slots, and `free_skeletons` leaves the freed pointers in them. Both sides read the same.
9. `vim::vim` is empty: `skin.bones` / `skin.ext` stay unset when their counts are 0 or less; nothing reads them then.

**Step 4, dual calls against the original: struck.** The two open functions read whole files into the heap
(`skeleton::read`: new key arrays; `add_skeleton`: a File, the preload buffer and a new skeleton), and
`src/summonerfix/dualcall.c` copies and compares only Sum.exe's .data / .bss ("Not covered: heap memory"), so the second
call would see the first call's allocations and file position. Every other function of the two units byte-matches, so a
dual call would compare identical code. No request to the lead.

## Port

As the 64-bit experimental build compiles the units (clang x64, `-ffp-eval-method=double`, read in its assembly on
2026-12-15; the details are in the head comment of skeleton.rs):
- `1.0f / 160.0f` and `1.0f / 30.0f` are folded in double (0.00625, 1/30); `2.54f`, `16383.0f`, `127.0f` are the floats
  widened (a host test shows `100 * 2.54f` is 253.99999..., so 253, not 254).
- The file-format records (vim, skeleton, anim_track, the keys) have `__ptr32` pointers, and clang does their address
  arithmetic in 32 bits (`lea ecx, [rcx + r13 + 4]`): the Rust keeps them as u32 with wrapping adds. `ca_character` and
  `ca_mesh` have 8-byte pointers (`skeletons` at +0x58, `mesh` at +0x378, `lods` +0x380, `pool` +0x398; size 0x3a0).
- `report_memory` counts `sizeof(skeleton) + sizeof(skeleton *)` = 0xd8 per anim in the 64-bit build (0xd4 in Sum.exe).
- `find_state_skeleton` compares the bool byte with 1, `find_action_skeleton` with 0 (Observed: `cmp byte [rcx+92], 1`
  / `, 0`); the Rust does the same byte compares.

Calls out of the units go through `skeleton_cb_*` shims (names per rule 5b): the FileReader and File methods, the string
pool, bm_load / bm_get_filename / bm_replace_file, the mempools, the units' own new / delete expressions (so the
constructors of `new anim_rot_key[n]` etc. and the scalar deletes stay C++'s), printf and the three fatal errors,
quaternion normalize / to_matrix_b / slerp, anim_track::init_tangents, charinfo_find_by_name and `char_infos[i].flags`
(a shim, so characterinfo can move into Rust), file_strip_ext, the memory report, and the two functions left in C++
that ported ones call (vim_load, vim_reload_bitmaps). A ported function calls another ported one in Rust directly.

The window device (README, "Shared helpers"): `skeleton_sk_cpp`, `ca_character_sk_cpp`, `ca_vertex_weights_sk_cpp` in
the module header. One exception: `skeleton::read`'s window renames only the class (`#define read` would rename the
`r->read(buf, 0xff)` calls in its body), and `skeleton_sk_cpp` declares a member `read` that hides the public one.

Index checks: none added. Where the C++ indexes past an array the Rust does the same raw access and counts an event:
`textures[]` past 6 (vim_read, copy, save, restore, write_header) and `vim_saved_bitmaps[]` past 20; `lods[]` outside
0..1 (more than two names in character_create_base; `lods[-1]` in reload_mesh with no current LOD, which is the `mesh`
field); preload entries past 70 (the offsets table runs into the sizes); the mesh slot table full (NULL slot written
through, as the C++). No index made the Rust stop where the C++ goes on.

The units have no `FIXED_BUILD` or `EXPERIMENTAL_BUILD` branch and no `[Fixes]` / `[Game]` / `[Cheats]` key.

## Check mode

Rust first, the C++ second on the real state (rust_glue.h's snapshot). Compared (28): the finders (vim_find_tag,
find_state / find_action / find_mesh_tag, get_lod_index, ca_find_character, ca_preload_find with its out-parameters),
vim_bitmaps_loaded, the bitmap copies (copy / save / restore: the mesh or vim_saved_bitmaps, past the arrays when the
count says so), vim_get_tag_transform (pos, orient), get_root_velocity, get_root_rotation, the skeleton globals'
init / close and the empty stub, the vertex weights, lock_skeleton_count and character_clear (the character), the
trigger setters (the skeleton; the name goes into ca_string_pool on the Rust side and is found there by the C++ side,
so the pool ends as after the C++ alone), ca_preload_alloc_slot (the 13 KB slot table), and the three reader functions
(vim_read_header, skeleton_read_tag_record(s): the FileReader and the output) **only when the reader is in memory mode**
(the preload index: a skeleton read from the preload buffer); a file-mode reader moves the file, so those calls run the
C++ alone. read_tag_records of more than about 800 keys (over the 32 KB snapshot) also runs the C++ alone.

Trace-only (20): vim_alloc / vim_free, vim_write_header, vim_read, vim_load_file, skeleton::read (allocate, read files,
load bitmaps), free_skeletons / free_skeleton / unlock_skeleton_count (delete), load_shadow, reload_mesh,
replace_texture, character_load / character_create_base (load meshes), report_memory (the report file), ca_init /
ca_close (the string pool), character_unload / character_release / character_release_all (delete). The difftest compares
all 20 directly (below).

**Nesting (Inferred from the code).** character_instance (round 3) calls `skeleton::get_root_velocity` inside its own
comparisons, on both its sides; that call is pure (reads the skeleton, writes nothing), so this module's comparison
there changes nothing. characterinfo (`charinfo_load_move_anim`, `characterinfo_load_party_anims`, ...) calls
add_skeleton (C++), add_skeleton_trigger, lock / unlock and character_load; if characterinfo is ported in this round
with a check mode, its snapshot must cover what those write (the character, the skeleton, the string pool, the arena of
the loaded files) or its functions stay trace-only. This module's compared functions call no other ported module.

**Hot code and sampling.** reach.md counts 62.7 million `skeleton::get_root_velocity` calls over the 56 survey runs.
The glue compares its first 2,000 outermost calls, then one in `[Debug] RustSkeletonRootVelocityEvery` (default 64; the
others run the C++ alone, counted as C++ calls). Every other compared function compares every call
(`[Debug] RustSkeletonCheckEvery`, default 1): the next busiest are skeleton_read_tag_record (1.1 million, a 60-byte
snapshot), the tag records (376,000) and character_clear. Not measured in the game (I cannot run it).

## The function ledger

Classes: (a) reached by a scenario on the C++ build (reach.md, beyond load or at load), to be confirmed by the lead's
`--rust` runs; (b) covered by the difftest, with that function's mutant caught; (c) unverified. Every ported function
has a caught mutant.

| # | Function | Port | Class |
|---|---|---|---|
| 0 | ui_stub_ret_543030 | check | b (never called) |
| 1 | vim_alloc | trace-only | a + b |
| 2 | vim_free | trace-only | b (never called) |
| 3 | vim_write_header | trace-only | b (never called) |
| 4 | vim_read_header | check (memory reader) | a + b |
| 5 | vim_read | trace-only | a + b |
| 6 | vim_load_file | trace-only | a + b |
| 7 | vim_copy_bitmaps | check | b (never called) |
| 8 | vim_save_bitmaps | check | a + b |
| 9 | vim_restore_bitmaps | check | a + b |
| 10 | vim_find_tag | check | a + b |
| 11 | vim_get_tag_transform | check | a + b |
| 12 | vim_bitmaps_loaded | check | a + b |
| 13 | skeleton::get_root_velocity | check (sampled) | a + b |
| 14 | skeleton::get_root_rotation | check | b (no caller) |
| 15 | skeleton::read | trace-only | a + b |
| 16 | ca_init_globals_2ee4598 | check | a (load) + b |
| 17 | ca_close_globals_544a40 | check | a (load) + b |
| 18 | skeleton_read_tag_record | check (memory reader) | a + b |
| 19 | skeleton_read_tag_records | check (memory reader) | a + b |
| 20 | ca_vertex_weights::add | check | b (no caller) |
| 21 | ca_vertex_weights::clear_b | check | b (no caller) |
| 22 | free_skeletons | trace-only | a + b |
| 23 | free_skeleton | trace-only | b (never called) |
| 24 | lock_skeleton_count | check | a + b |
| 25 | unlock_skeleton_count | trace-only | a + b |
| 26 | add_skeleton_trigger | check | a + b |
| 27 | ensure_skeleton_trigger | check | b (never called) |
| 28 | set_skeleton_trigger_time | check | b (never called) |
| 29 | load_shadow | trace-only | a + b |
| 30 | find_state_skeleton | check | b (never called) |
| 31 | find_action_skeleton | check | b (never called) |
| 32 | find_mesh_tag | check | a + b |
| 33 | report_memory | trace-only | b (never called) |
| 34 | reload_mesh | trace-only | a + b |
| 35 | replace_texture | trace-only | a + b |
| 36 | get_lod_index | check | a + b |
| 37 | ca_init | trace-only | a (load) + b |
| 38 | character_clear | check | a + b |
| 39 | ca_close | trace-only | a (exit) + b |
| 40 | character_unload | trace-only | a + b |
| 41 | ca_find_character | check | a + b |
| 42 | character_load | trace-only | a + b |
| 43 | character_create_base | trace-only | a + b |
| 44 | ca_preload_alloc_slot | check | a + b |
| 45 | character_release | trace-only | a + b |
| 46 | character_release_all | trace-only | a + b |
| 47 | ca_preload_find | check | a + b |

Left in C++ (14), by the brief's rule: the constructors and destructors (`vim::vim`, `vim_header::vim_header`,
`skeleton::skeleton()`, `skeleton::skeleton(5 args)`, `skeleton::~skeleton`, `ca_vertex_weights` x2, `ca_character`
x2), and the five functions with a File / FileReader local (`vim_write_cache`, `vim_load`, `vim_reload_bitmaps`,
`ca_character::add_skeleton`, `ca_load_preload_index`). Not functions of their own: the static initialisers of
`ca_characters`, the holder and `ca_string_pool`.

Counts: 48 ported, 28 compared in check mode, 20 trace-only, 14 left in C++. Classes: 36 (a) + (b), 12 (b) only, 0 (c).

## Difftest (Observed, 2026-12-15)

`node tools/rust-skeleton-difftest.mjs [--rounds N] [--seed S]`, `--mutate all|NAME`. Each round builds in-memory
files: seven .vim meshes (version 6, some 5, some header-truncated; sub-meshes, bones and tags with names in the data
block, extra bones, texture names, some failing, some counts past the array) with shadows, and twelve .mvf skeletons of
every version 0 to 9 (keys of the three formats, triggers with and without a NUL, morphs, truncated at the end of the
tracks or inside the morph data), some of them in a preload index (also with a count past 70). Then ca_init, up to
eight characters through character_load / character_create_base (one to three names, mempools), skeletons through the
C++ add_skeleton, and 60 to 200 random calls of every public function.
- The 28 compared functions run through the check-mode glue (the game build's own snapshot and comparison).
- The 20 trace-only ones are compared directly: the whole world (a bump arena below 4 GB from which every `new` of
  both sides allocates, the units' globals, the string pool, the mempools, the stand-ins' log) is saved, the Rust
  export runs, its world is kept and the saved one written back, the C++ reference body runs, and the worlds and
  results are compared byte for byte. The arena puts both sides' allocations at the same addresses.
- The real matrix, vector, quaternion and floatmath units are linked; FileReader (its memory-mode bodies), File,
  StringPool, the bitmaps, charinfo and the memory report are stand-ins. The string pool's buffer is below 4 GB, because
  its names go into PTR32 fields.

Results: 300 rounds per seed, seeds 1, 2 and 3: **0 differences** each (per function 380 to 8,000 cases, character_clear
64,000; events per seed: root rotation about 400, trigger short about 1,150, textures past the array 44 to 67, LOD
outside 0..1 about 130, preload past 70 about 120, short .vim header about 220; old quaternion short 0, slot full 0,
read failed 0). Mutants (`--mutate all`, 60 rounds): **48 of 48 caught** (seven first choices crashed the C++ side or
were equivalent and were replaced: e.g. `character_release`'s flag clear is redundant after character_unload's
character_clear).

**What the original does on inputs the game never gives it (Observed in the difftest, the same on both sides; kept out
of the random inputs):**
- A .vim cut inside its data block: the block read fails without moving the reader, so the counts after it come from
  the block's bytes and the layout writes far past the block. A .mvf cut inside its tracks: the same with the key
  counts (allocations of gigabytes).
- `quaternion_slerp`'s `while (t < 0) t += 1` never ends when get_root_rotation's anim has `end == start` (an infinite
  parameter). get_root_rotation has no caller.
- `free_skeleton` of a slot that is not the last leaves a NULL inside `0..num_anims`, and the finders and trigger
  functions read through it (never called in the game).
- `unlock_skeleton_count` after `free_skeletons` sets `num_anims` back to the saved count, so the freed pointers count
  again.
- **`character_load`'s RE-LOADING path** reads `names[0]`'s file (LOD 0) into `c->mesh->vim`, the *current* LOD's mesh.
  After `reload_mesh` switched to LOD 1, that is another file's layout in reload mode, and the texture loop wrote past
  the textures over the skin (Observed in the test). Inferred: in the game a LOD switch followed by a level change whose
  bitmaps were released could hit it; whether that sequence happens is Unknown. Not checked in the game, not in
  game-bugs.md.

## Checks before the hand-off

- `cargo test --release` (src/rust/pathfinding): 100 passed (3 new: the root-velocity constants, trigger ticks and
  align16, the key conversions).
- `--config experimental --compiler clang --arch x64` with `--rust` (07:42), `--rust-check` (07:44) and plain
  (07:46): unresolved 0; multiply defined 0; each wrote its `.addr`. VC6 `--config fixed`: unresolved 0; multiply
  defined 0 (07:46). No warning from the module's files except one `-Wnontrivial-memcall` on the vim_load_file
  settlement's memset in the check build, silenced afterwards with a `(void *)` cast (under `RUST_SKELETON` only).
- `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "vsdk/(skeleton|character)\.cpp" --check src/decomp/vc6-matches.txt`:
  60 match, 2 differ (the two open functions, as before), **0 lost** (Observed, 07:46).
- Difftest 0 differences (3 seeds x 300 rounds); 48 of 48 mutants caught.

## For the lead

1. Run the scenarios plain against `--rust` and `--rust-check`. The `rust skeleton:` lines report nine events; a
   nonzero "short .vim header", "trigger name read short" or "old-version rotation key read short" means the C++ under
   `RUST_SKELETON` differs from plain there (the settled reads); expected 0 in the game's files.
2. Check mode compares get_root_velocity's first 2,000 calls, then 1 in 64; `[Debug] RustSkeletonRootVelocityEvery=1`
   compares all (62.7 million in the survey runs), `RustSkeletonCheckEvery=N` samples the others.
3. Merge: no shared file changed. The character_instance difftest has its own copy of `skeleton::get_root_velocity` and
   links neither unit, so it is unaffected. If characterinfo is ported in this round, see "Nesting".
4. No new scenario.
