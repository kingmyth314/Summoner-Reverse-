# Module `level_load`: level loading and the frame unit (round 10, 2026-12-18)

Round 10, lane 3 ([round10-plan.md](round10-plan.md)). Units: `game/s3d.cpp` (the level file reader),
`game/unnamed_alt_textures_0x4aac10.cpp` (the alternate texture sets), `game/unnamed_frame_0x4323e0.cpp` (the end of every
frame, pause, the input poll, screenshots, the cursor).

Files: `src/rust/pathfinding/src/level_load.rs` (the pure helpers, with unit tests), `level_load/port.rs` (the functions,
behind `cfg(not(test))`: the crate's test binary has none of the C++'s shims) and `level_load/decl.rs`, `src/decomp/modern/rust_level_load.cpp`
(the glue), `src/decomp/include/engine/rust/level_load_rust.h`, the three units (rename windows, one settle site),
`tools/rust-level_load-difftest.mjs` with `level_load/difftest.cpp` and `difftest_root.rs`,
`tools/repro/level_load-console.txt`. Claims are tagged **Observed**, **Inferred** or **Unknown**.

## Classification: what sees each function's result (Observed, read in `gr_trace.cpp` and `repro.cpp`, 2026-12-18)

GrTrace's `level` record holds, for each **drawn** object only: its name and flags; its geometry's vertices, normals, uvs,
vertex duplicates, `_unk30` and render groups; `vertex_rgb`; of each face reference the texture, the lightmap and `_unk7`;
the whole `s3d_face` array. The state trace holds every object's flags, and of every door its state, timer, lock and
object's place.

| Functions | GrTrace | State trace | What checks the rest |
|---|---|---|---|
| `s3d_read_geometry`, `_faces`, `_face` | `level` records (drawn objects) | no | check mode (every byte) |
| `s3d_read_meshes`, `_mesh_refs`, `_mesh_ref` | `level` records | object flags | check mode (lightmap boxes, bounds, layers) |
| `s3d_mark_alpha_meshes` | `level` (face flags, object flag 0x10) | object flags | check mode |
| `s3d_load_textures`, `s3d_load_lightmap`, `level_page_in_textures`, `s3d_read_texture_names` | bitmap names in `page_in` and the drawing records | no | check mode (the calls in order, the lightmap pixels); GlTrace for the uploads |
| `s3d_read_light` | the `lights` part of a `level` record, after `level_lights_setup` | no | check mode |
| `s3d_read_door` | no | door state, timer, lock | check mode (the sounds) |
| `s3d_read_header`, `s3d_alloc_level_arrays`, `s3d_level_clear`, `level_load_s3d` | everything above depends on them | same | check mode (every field and pointer) |
| `s3d_read_vis_set`, `level_vis_base` | which objects are drawn, where a script switches sets | no | check mode |
| `s3d_read_navpoint` | no | indirectly (`$npc` / `$player` places) | check mode |
| `s3d_read_vertex_set`, `s3d_read_named_path`, door name index | no | indirectly (triggers, door names) | check mode |
| `s3d_read_box(es)` (lightmap boxes) | no | no | check mode |
| `s3d_read_textured_record(s)` | no (the waving is computed inside the level call) | no | check mode, with the weights |
| `s3d_read_color_record` | no reader in the game, no level has one | no | the difftest |
| `level_free_s3d` | no | no | check mode |
| `lmap_*`, `ccmd_lmap_*` | object flag 0x80000 | object flags | check mode |
| `alt_textures_*` | the character meshes' texture names (which set) | no | check mode (the whole table) |
| `FrameEnd`, `cursor_draw`, `draw_loading_icon` | `bitmap`, `tmapper` records, `flip` | flags | check mode (each call, its arguments) |
| `cursor_set_type`, `gameplay_load_cursors` | the cursor's bitmap name | no | check mode |
| `game_pause*`, `game_unpause`, `game_is_paused`, `script_*_player_input` | no | `game_flags`, the timers | check mode |
| `PollInputEvents`, `ui_poll_and_process`, `input_flush` | no | what the keys did | check mode |
| `screenshot_save` | no (reads the back buffer: `read_back` after) | no | check mode (the file name) |
| the eight bool commands | the FPS text of `show_framerate` | no | check mode (the text, the switch) |

Nothing was proposed for round 11.

## Pre-port check

- **Steps 1 and 2 (Observed).** Of the units' compiled functions only `s3d_read_meshes` (0x46ebe0) does not byte-match, and
  it is the only one marked `likely`. Read against the disassembly line by line: the calls and their order, the order of the
  x87 sums (z, y, x: the warning only), the compares (a NaN does not warn), the name tests and their lengths, the flag bits,
  the untextured scan and the lightmap clearing are the source's. No difference. `screenshot_debug_hook` is marked `unsure`
  (whether the source had it); its address is a shared bare `ret`.
- **A C++ fix, 64-bit only (commit 75a432cd, D27238, round 10, level_load, to renumber at merge).** `s3d_read_door` cleared the door's two
  `sound_ref`s through the 32-bit field names `_unk60` .. `_unk74`. In the 64-bit build a `sound_ref` is 16 bytes, so the
  handles' -1 went into the upper half of `open_sound.name` and the lower half of `close_sound.name`, and the handles at
  +0x68 and +0x78 kept what the pool held: 0 on a first load (Observed: the offsets, printed by a test program, and the
  code). `sound_ref_load` loads only a handle below 0, and `sound_play_3d_at` plays only one above 0, so a door whose level
  script gives it sounds was silent in the 64-bit build until some earlier load had left a -1 there; and a door without a
  script entry had a name pointer of garbage, read only if its stale handle was negative (Inferred: the effects; not heard
  in the game). **Confirmed in the game (Observed, the game agent,
  2026-12-18, KhosaniLab, `pt-11`, doors 23, 24, 38):** the original holds sound handle 138 for all three; the 64-bit build before the
  fix plays no `Open_Stone.wav` in 2,400 frames of `writer-doors-console`. The shipped code is unchanged. **Plain, settled and `--rust` builds all change together:** sounds at doors can
  differ from traces made before the merge.
- **Step 3, the never-written reads:**
  - *Settled (1 site, `RUST_LEVEL_LOAD || SETTLE_UNINIT`):* `s3d_read_door` does `state &= ~0xb` on a word nothing has written:
    bits 2 and 4..31 (`close_wait`, `close_delay`) stay from the last level that used that part of the pool. 0 is what a first
    load finds (the pool is .bss). Inferred effect in the original: a door that was waiting to close by itself when the same
    level was left can move at once after the level is loaded again (`door_update` tests `close_wait`). A candidate for
    `game-bugs.md`, **not confirmed in the game**.
  - *Never written and never read, so left as they are:* `s3d_geometry::_unk34`, `lobj_face::_pad2`, `door_info::_unk78`,
    `alt_texture_set::_unk28` and the bytes after each name's end. The check compares the first three all the same: both
    sides start from the same stale pool.
  - The readers' locals (`lightmap`, `hi`, `count`, the name buffers) are always written before they are read in read mode. In write
    mode, which nothing reaches, `s3d_read_mesh_ref` writes its two corners unset for a file version below 0x10012 (Observed by the
    difftest: the bytes differed); the Rust writes zeros. Not settled in the C++: no build can get there.
- **Other things the port keeps (Observed in the code):** the green-into-blue clamp of the colour record;
  `level_load_s3d` leaves `level_vis_base.indices` dangling when every object is in a `$vis` set, and the next load deletes it again
  (a double free; Unknown whether any level is like that); the first face reference is read for its lightmap also when an
  object has no face; a base name of more than 0x20 characters runs into the next one (D5207).
- **Step 4 (dual calls): struck.** The only open function reads from an open File in the middle of a load; the checker cannot
  copy the file slot, the level pool and the string pool, or run the call twice. Written to `dual/requests.md`.

## Scope

All 61 functions are ported; none is left out. The survey's "only through a table or pointer" (the console commands) holds: the
console calls them, and `level_load-console.txt` does. The write half of the readers has no caller in the game (nothing opens
a level for writing) but is part of the same functions, so it is ported and compared by the difftest.
Left in C++, not counted as functions of the survey: the dynamic initialisers, and the two frames that hold a local with a destructor
(`File f` of `level_load_s3d`, `TextFile tf` of `alt_textures_parse_table`), which are in the glue; the bodies are the Rust's.

## How the check mode works

Every function is compared; none is trace-only. The C++ runs first, for real; its calls to the outside (51 kinds, through
macros in the units that only the check build sees) are recorded with a hash of their arguments, their results, and the
module's flags after them. The state is put back, and the Rust runs in replay: each of its calls must be the C++'s next
one with the same arguments, returns the recorded results, and is not made. So `FrameEnd` is compared without drawing, flipping or
sounding twice. A call made inside a recorded call (a callback into this module) is not recorded.

- **`level_load_s3d`: the whole level.** The level pool (51 MB) is saved before the C++ runs, so the Rust starts from the same
  stale bytes; the Rust opens the same file again and reads it all; then every byte of the used pool, the level object, the eleven
  cursors, the string pool, the textured records' weights and the `$vis_base` list are compared. The readers have no comparison
  of their own: a difference names the array, the element and the offset (`face_pool[12] +0x8`). Two text pointers are compared by text
  (`$vis_base`, and `""` of a door without a path: each side's own literal).
- **The cost:** each level load reads its file twice and copies the pool; nothing is sampled (N = 1). `game_is_paused` (3.9 million calls in the
  survey) is compared without the snapshot.
- In `--rust-check` a level file is opened twice, so `FileTrace` of that build has each level's open twice.
- `alt_textures_parse_table`: the Rust parses the table again into its own arrays, which are compared field by field and deleted.

## Ledger and coverage

Class (a): reached by a scenario that ran twice identical on plain (the game agent's results, 2026-12-18). Every function also has a
mutant in the difftest, except `screenshot_debug_hook` (empty).

| Functions | Form | Class |
|---|---|---|
| the 26 loader functions (`level_load_s3d`, `level_free_s3d`, `level_page_in_textures`, the readers, `s3d_door_clear3`) except the two lines below | ported, compared | (a): `writer-load-hops`, every load; (b) |
| `s3d_read_textured_record`, `s3d_read_textured_records` | ported, compared | (a): `levels48` (6 calls); (b) |
| `s3d_read_color_record` | ported, compared | (b) only: no level file has a colour record |
| `cmd_test_meshes_on_load`, `cmd_load_lightmaps`, `cmd_p3d_files`, `ccmd_lmap_*_handler`, `lmap_*_all` | ported, compared | (a): `level_load-console`; (b) |
| `alt_textures_*` (4) | ported, compared | (a): every start of the game and load; (b) |
| `FrameEnd`, `PollInputEvents`, `cursor_*`, `draw_loading_icon`, `game_*`, `input_flush`, `gameplay_load_cursors` | ported, compared | (a): every scenario; (b) |
| `ui_poll_and_process` | ported, compared | (a): `writer-help-state`; (b) |
| `screenshot_save`, `screenshot_debug_hook` | ported, compared | (a): `writer-frame-printscreen`; (b) |
| `cmd_show_framerate`, `cmd_show_hud_info`, `cmd_targa`, `cmd_net_stats`, `cmd_gr_info` | ported, compared | (a): `level_load-console`, `writer-console-frame`; (b) |
| `script_disable_player_input`, `script_enable_player_input` | ported, compared | (a): `writer-scene-eleh-lift-fade`, `writer-scene-iona-lift-fade` (one call each); (b) |

Counts: 61 ported, 61 compared, 0 trace-only, 0 left in C++ (two frames in the glue), 0 not ported. Class (a) 60, class (b) only 1, class (c) 0.

## The difftest

`tools/rust-level_load-difftest.mjs`: the three units, the glue in check mode, the real allocator and string pool, and stand-ins
(a File and a TextFile over memory). The level files are made up by the test. It runs whole levels through the glue's own
comparison one after another on the same pool (so on stale bytes), cut-off files among them; the same loads with the Rust's calls made
for real, as `--rust` makes them; the write half; the readers one by one; the table; the frame unit over random states, with world calls
that change the flags or call back into the module.

What it cannot show (Inferred): that the stand-ins behave as the game's File, bitmaps and screens do. The acceptance runs show that.

Damage the C++ reference itself does not survive, found while writing it (Observed in the test; only a damaged level file gets there):
a door whose named path is read past the end in a level without named paths, a release after a header cut short (lightmaps counted, no list),
and an object whose face references were not all read (stale texture numbers). The test cuts its files only where the C++ goes on.

## Traps

- **Two names of one field, one layout each.** `door_info` has 32-bit word names over two structures that hold pointers; in the
  64-bit build the names no longer match (D27238). A search of the headers' unions (2026-12-18, read only) found no other whose arms set a pointer against plain words.
- **The check mode needs the stale pool.** The pool is never cleared between levels; without the copy taken before the C++ side, every
  never-written field would be a false difference.
- **`new s3d_geometry[n]` has a count of 8 bytes before the array** (the type has a destructor, so the 64-bit ABI keeps it); `lobj` and `door_info`
  have none.
- **`qsort` stays the CRT's:** doors without a path all have the name `""`, and their order is the algorithm's.
- **The crate's tests cannot link the port** (no C++ shims): it is in `level_load/port.rs` behind `cfg(not(test))`.

## Planted faults for the acceptance runs

- `--define LEVEL_LOAD_PLANT_NORMAL`: every face normal 0.001 off. GrTrace must differ (kind `level`).
- `--define LEVEL_LOAD_PLANT_VERTEX_SET`: one byte of each vertex set. Nothing in the source reads the vertex sets, so it is the hardest to
  see: only `--rust-check` can (`level_load_s3d differs`, `vertex_sets[`).
Both sit in shims that only the Rust calls, so the C++ side stays right.

## Results (Observed, 2026-12-18)

| Check | Result |
|---|---|
| `cargo test --release` | 226 passed (5 new) |
| strict sweep of the three units, with the door fix and the settle site | 64 matched, 0 lost |
| link builds made here: `--rust-check`, settled, plain x64, `--config fixed` | unresolved 0; multiply defined 0 |
| link build `--rust` | not made here: by the game agent / the lead (the lead's request, 18:15) |
| difftest, seeds 1, 2, 3, 3,000 rounds each | 9,000 whole levels, 2,250 live loads, 673,936 compared calls: 0 differences; every function ran in Rust |
| mutants | 60 of 60 caught, over three runs: 57 in the first; `screenshot_save` after the test was made to number screenshots one after another (a real gap in it); two whose mutated C++ was detected but then crashed were replaced by others and caught |
| the door fix against the original | confirmed (Pre-port check, above) |
| acceptance (the game agent, exes of commit e77a043e) | settled against `--rust`: state trace, GrTrace and captures identical in writer-load-hops, level_load-console, walk-masad, writer-help-state, writer-load-wolong2, writer-scene-eleh-lift-fade; SoundTrace of writer-doors-console identical (13,690 calls). `--rust-check`: 0 `differs` (writer-load-hops: 8 whole levels, 25 MB). Both planted faults caught. `levels48` still running |
| GrTrace of `--rust-check` against settled | differs only in the frames that load a level, in the number of progress bar draws. Inferred: the bar is drawn by the clock, and the check build loads more slowly. Not used for the acceptance |

## Times (from `date`, 2026-12-18)

Start 16:51; pre-port check done and the C++ fix committed about 17:10; first build of the Rust about 17:20; end 18:57. About 70 minutes of it
were waits for a build slot (Inferred from the lock's log).

## What the lead must run

1. The one open acceptance run, `levels48`: the only one that reads waving objects (`s3d_read_textured_record`).
2. At the merge: renumber D27238 in `s3d.cpp` and here, and add it to DECISIONS.md; `level_load-console.txt` and the tool to the docs.
3. Decide whether the two candidates go to `game-bugs.md`: a door's leftover state after a reload, and the second delete of the `$vis_base`
   list. Neither is confirmed in the game.
