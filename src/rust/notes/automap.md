# automap: round 9 notes (2026-12-17)

Module `automap` of round 9 (`round9-plan.md`, lane 3): the map screen (screen 3, `game/new_automap.cpp`, Sum.exe
0x401e80-0x404871) and the unit 0x42f1e0-0x430baf (`game/unnamed_worldmap_automap_0x42f1e0.cpp`: the world map's
location markers, the map labels, corners and reveal grid, the console commands `map_mask`, `map_grid`,
`show_coordinates`, `reset_map_labels`, `save_map_labels`, and game states 7 and 9) in Rust.

Files: `src/rust/pathfinding/src/automap.rs` (the Rust), `src/decomp/modern/rust_automap.cpp` (the glue),
`src/decomp/include/engine/rust/automap_rust.h` (layout asserts, declarations), the rename windows and the `.rdata`
extern declarations in both units (all under `RUST_AUTOMAP`), `tools/rust-automap-difftest.mjs` with
`src/rust/pathfinding/src/automap/difftest.cpp` and `difftest_root.rs`, the scenario `tools/repro/automap-rdrag.txt`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (step 0: base 25d67f0c fast-forwarded; Sum.exe and hybrid-addrs.txt copied) | 22:11 |
| End of the pre-port check (draw_map read against the disassembly) | 22:17 |
| Requests written (lead: screen-trace fields; writer: scenarios) | 22:20 / 22:24 |
| Rust, glue, header, windows written; first rustc build of the Rust (no warning) | 22:33 |
| Difftest first built; two crashes of the test's world fixed (below); 0 differences in 64,000 cases, then 640,000 (seed 7) | 22:45 / 23:08 |
| Port committed (95cc8469); helper_trace 3f7b748f merged (3deb697c) | 23:09 |
| Strict sweep of both units: 66 match, 1 differ, 0 lost | 23:19 |
| First `--mutate all` (stale exes: the tool trap below), found and fixed | 23:05-23:28 |
| Plain x64 / `--rust` / VC6 fixed / `--rust-check` linked, each `unresolved 0; multiply defined 0` | 23:28 / 23:38 / 23:35 / 23:46 |
| Second `--mutate all`: 62 of 64; two cases strengthened, both caught; third run: 64 of 64 | 23:41 / 23:44 / 23:46-23:53 |
| Acceptance runs by the game agent (writer-automap-level-v3, writer-automap-worldmap, 4 planted faults) | 23:51-23:52 |
| `cargo test --release`: needed the game side behind `cfg(not(test))` (below); 210 passed | 23:53 |
| `--rust` / `--rust-check` relinked from ab24a26e (the moved Rust), each `unresolved 0; multiply defined 0` | 23:59 |

Code lines of the two units (non-blank, not a `//` comment or preprocessor line, data tables included; base 25d67f0c):
1,639, of which 145 are the four functions not ported here: 1,494 ported. The Rust: 1,989 such lines.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** 67 addressed functions (32 + 35), the folded `automap_leave`
(`empty_function`, 0x4f13e0) and the inline `automap_get_zoom`. In `src/decomp/vc6-matches.txt` 66 match and one
differs (the strict sweep says the same: 66 match, 1 differ): `automap_draw_map` (0x403750, `Confidence: likely`: the two map draws end in one shared call that VC6
cross-jumps; the i / j counters share stack slots with the map origin).

**Step 2, reading against the disassembly (Observed).** `automap_draw_map` read instruction by instruction against
`node tools/asm.mjs fn 0x403750`: the zoom switch; `gr_get_clip`; the player's map pixel (`fild layer_w; fmul map_x;
fmul zoom; fadd 0.5; _ftol`); the mask branch (left / top as max(view, origin), right / bottom as min(view end,
`(int)(layer * zoom + origin + 0.5)`), `gr__set_clip(left, top, right - left, bottom - top)`, the reveal-cell loop
`(int)((i + 0.5) * scale + 0.5) + view + scroll` and the stretched mask at `x - tile / 2 - left`, the view clip and
the masked map draw); the plain branch (`gr_mode_ui_bitmap`); the grid (`rows = (int)(layer_h / scale_y) + 1`, the
horizontal lines `gr_line((float)scroll_x, y, (float)(scroll_x + layer_w), y)` with `y = i * scale_y + scroll_y`
stored as a float, the vertical lines likewise, `gr_set_color(0, 0x80, 0, 0xff)` then `(0, 0x80, 0x80, 0x80)`, the
revealed-cell rectangles); the camera icon (`size = (int)(cam_h * mask_scale * zoom + 0.5)`, x = `(int)(sin(h) * size
* 0.5 + 0.5) + view_x + sx`, y = `view_y - (int)(cos(h) * size * 0.5 + 0.5) + sy`, scale `mask_scale * zoom`, the
heading); the you-are-here marker (the multiplayer party loop without the view offset, as the source); the label loop
(`point_in_rect(pos, 0, 0, map_w, map_h)`, then `automap_map_point_revealed(.., true)`, then `automap_draw_label`); the
clip restored. No behavioural difference. The other 66 byte-match, so its constants, branches, call targets
and x87 order are the original's by construction. The 64-bit build's float expressions (in double,
`-ffp-eval-method=double`) are reproduced in the Rust and checked by the difftest against clang's own compile of the
C++.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do (Observed in the source, 2026-12-17):**
- **No settle site.** Read for every local the code reads: `worldmap_frame`'s two `gr_vertex` locals have `flags`
  written by `gr_rotate_vertex` (`out->flags = 0`) and `gr_project_vertex` before the test
  (`vsdk/unnamed_gr_3d_0x50d9b0.cpp`); `bm_get_dimensions` writes both outputs also for a bad handle (0, 0:
  `vsdk/bmpman.cpp`), so `automap_load_bitmaps`' `w, h` are always written; `automap_select_label` reads only the
  `gr_split_str` lines it returned; `level_marker_find`'s orientation output is never read.
- The C++'s divisions by values that can be 0: `automap_load_bitmaps` (`tile_h / mask_h`, a float division: inf or
  NaN, no trap), `automap_map_point_revealed` and the world-map conversions (the map corners equal: inf / NaN, then
  `cvttsd2si` gives 0x80000000; the Rust's `glue::cvtt` gives the same). No integer division by a variable.
- Unbounded indexes kept as raw pointer arithmetic (no checked index, no panic): every layout table
  `[resolution_index]`, the bitmap names `[ui_hires]`, `automap_labels[i]` / `automap_label_screen_pos[i]` by the
  selected / hovered label, `automap_buttons[pressed + 1]`, `automap_label_type_colors[type]` (a type above 1 reads
  past the two colours, in both), `level_layer_maps[layer]`, `level_layer_automap_index[layer]` and
  `level_script_table[level]` (`automap_draw_title` and `automap_clear_all` index it without a test).
- `automap_label_delete(index)` with `index` at or past `automap_num_labels` makes the `memmove` size (a pointer
  difference) negative, a crash in both; its callers pass the selected label, which is always one of the labels. The
  Rust computes the same size (`isize` difference cast to `usize`); the difftest keeps the index below the count.
- `worldmap_frame` reads `loc->nav->pos` without a NULL test (`navpoint_find` may return NULL for a level without the
  tag; the world map has all eight): the Rust reads it through the same shim, also without a test.
- `automap_labels_parse_table` keeps the original's latent loop (label 0 overwritten when full); in the 64-bit build
  `FIXED_BUILD: K6 MapLabelLimit` makes `automap_label_alloc` return -1 when full (ported as the fixed build's branch).

**Step 4 (dual calls against the original):** struck for all 67, with the reason. `automap_draw_map`, the only
non-matching function, only draws: the dual-call checker compares memory and the return value, and `automap_draw_map`
writes no game memory (the clip it sets it puts back; its other effects are draw calls, which GrTrace and the screen
trace's draw hash compare between the builds, and which a dual call would issue twice). The other 66 byte-match, so a
dual call can only show what the byte match proves. Nothing was written to `R9\dual\requests.md`.

**The scope ledger (callers read in the source, 2026-12-17):**
- `pxo_read_login` (0x42f1e0) and `pxo_login_step` (0x42f290): **not ported, multiplayer only.** `pxo_login_step`'s one
  caller is `game/new_pxochat.cpp` 0x4236c0 (the PXO chat screen's frame, screen 11 of the multiplayer lobby);
  `pxo_read_login`'s only caller is `pxo_login_step`.
- `pxo_login_reset` (0x42f280): **ported**, though in the PXO block: its caller is `pxochat_load_bitmaps`, which
  `interface_load_all` runs at every level load (reach: 108 calls, load only), so it is not multiplayer only.
- `state_debug_help_enter`, `state7_leave`, `state7_frame`: ported. Their only reference is the game-state table
  (`game/unnamed_gameseq_0x401000.cpp`, state 7; no code sets state 7 in v1.40), which is a caller in the running
  source, so the "no caller" reason does not hold.
- `state_credits_enter`, `state_credits_frame`: ported (state 9, the credits; the side_screens lane's credits screen 21
  runs through them).
- `cmd_save_map_labels`: ported (the console command object `ccmd_save_map_labels` registers it).
- `automap_labels_parse_table`, `automap_labels_save`: **left in C++** (a `TextFile` local, and `TextFile` + two `File`
  locals, with destructors). The Rust calls them through the shims `automap_cb_labels_parse_table` /
  `automap_cb_labels_save`.

**Build branches:** one in the two units: `automap_label_alloc`'s `FIXED_BUILD: K6 MapLabelLimit` (full: -1, not 0);
the Rust has the fixed branch only (the 64-bit player build is a fixed build). Both units include
`experimental/ui_shift.h` last (the widescreen wrappers `ui_gr_bitmap`, `ui_gr_bitmap_stretched`, `ui_gr_bitmap_float`,
`ui_gr_string`, `ui_gr_rect`, `ui_gr_line`, `gr::ui_set_clip`, `ui_gr_get_clip`, `ui_gr_screen_width` / `_height`); the
glue includes it last too, so its shims call the same wrappers. No `EXPERIMENTAL_BUILD` or `MODERN_BUILD` site.

## The port

All 64 functions in Rust; the Rust calls its own functions directly (the C++ bodies call the public names), and every
call out of the module goes through a glue shim `automap_cb_*` (the savegame members, which are ls_core's Rust in
`--rust` builds, are reached through C++ shims, never Rust to Rust). The data stays C++'s. Exports `rs_automap_<name>`
(the `automap_` prefix of a name not repeated: `rs_automap_init`, `rs_automap_worldmap_frame`, `rs_automap_cmd_map_mask`).

**Float details (Observed: `llvm-nm -u` and `llvm-objdump -d` on the units' 64-bit objects, 2026-12-17):** `sin(heading)`
and `(float)cos(angle)` of a float call `sinf` / `cosf` (the C++ float overloads), so the Rust calls the CRT's `sinf` /
`cosf`; `vector3::len()` is `sqrtsd` of the double sum of squares rounded to float (no `sqrt` call: no errno);
`(float)fabs(a - b)` is the float overload of the difference rounded to float. An implicit int-to-float conversion is
exact (to double), an explicit `(float)` rounds to f32 (`automap_load_bitmaps`' `(float)tile_h / mask_h`).

### Check mode (`--rust-check`)

Rust first on a snapshot, the snapshot written back, the C++, results, out-parameters and bytes compared, the game keeps
the C++'s; outermost only (the depth guard). The snapshot: every `.bss` / `.data` variable of both units (the labels,
the locations, the corners, the reveal grid size, state 7's message, the three console bools), the savegame's map
label section (`savegame_state.map_labels`: the label add / remove / reset paths write it), and for the reveal
functions the savegame blocks of the levels they can write (`automap_reveal_cell`: its level and the twin;
`automap_reveal_around_party`: the current level and its twin; `automap_clear_all`: all 51). `RG_SNAP_BYTES` is 512 KB
and `RG_SNAP_RANGES` 160 in this glue (`rust_glue.h` makes both overridable). No function of the units draws a random
number. The "cannot act" predictions use only `point_in_rect` and `mouse_is_down` (pure queries).

`automap_is_cell_revealed` is **sampled**: the map draws are trace-only, so their per-cell calls are outermost (about
1,800 a frame with the map open: Observed, writer-automap-layers-catacombs' coverage, 997,920 calls in 560 frames); one
outermost call in 16 is compared, the others run the C++ alone (counted as C++ calls).

### Function ledger

Coverage: (a) = reached by a scenario (Observed: the game agent's coverage-build results, `R9\scen-queue\*.result`,
2026-12-17 22:29-23:00, "NEW" lines and the per-unit lists; round 6's reach for the load-time ones); (b) = a caught
mutant in the difftest (every function has one: the mutant list in `tools/rust-automap-difftest.mjs`).

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| automap_load_bitmaps | 0x401ef0 | trace-only (bm_load, progress) | (a) load; (b) |
| automap_init | 0x402250 | compared | (a) writer-automap-*; (b) |
| automap_leave | folded | compared | (a); (b) |
| automap_select_label | 0x402280 | compared | (a); (b) |
| automap_center_on_player | 0x4023b0 | compared | (a); (b) |
| automap_labels_update_positions | 0x402490 | compared | (a); (b) |
| automap_show_player_layer | 0x402560 | compared | (a); (b) |
| automap_set_layer | 0x4025a0 | compared | (a); (b) |
| automap_update_layer_buttons | 0x4025f0 | compared | (a); (b) |
| automap_frame | 0x402680 | compared unless the dispatch could act (Esc / M / C / I / R / S in mode 0; a release over a lit button in mode 1) | (a); (b) |
| automap_handle_click | 0x402760 | compared unless key Esc / M / C / I / R / S (screens, sounds) | (a); (b) |
| automap_map_point_revealed | 0x402d80 | compared | (a); (b) |
| automap_update_buttons | 0x402e90 | compared unless the release acts | (a); (b) |
| automap_button_action | 0x402f10 | trace-only (sounds, screens) | (a); (b) |
| automap_layer_down | 0x402fb0 | compared | (a) writer-automap-layers-*; (b) |
| automap_layer_up | 0x402fd0 | compared | (a) writer-automap-layers-*; (b) |
| automap_drag_scroll | 0x403000 | compared | (a) automap-rdrag, writer-automap-level; (b) |
| automap_add_label_at_mouse | 0x403100 | compared (the savegame label section in the snapshot) | (a) writer-automap-level-v2; (b) |
| automap_mouse_to_map_cell | 0x403240 | compared (out-parameters) | (a); (b) |
| automap_map_to_world | 0x403300 | compared (out-parameters) | (a); (b) |
| automap_label_text_input | 0x403350 | compared (the savegame label section in the snapshot) | (a); (b) |
| automap_label_box_hover | 0x403510 | compared | (a) writer-automap-label-click; (b) |
| automap_labels_hover | 0x4035c0 | compared | (a); (b) |
| automap_draw | 0x403690 | trace-only (draws) | (a); (b) |
| automap_draw_map | 0x403750 | trace-only | (a); (b) |
| automap_draw_label | 0x403ff0 | trace-only | (a); (b) |
| automap_draw_title | 0x404310 | trace-only | (a); (b) |
| automap_get_panel_width | 0x404460 | compared | (a); (b) |
| automap_mouse_in_panel | 0x404470 | compared | (a); (b) |
| cmd_map_mask | 0x4044d0 | trace-only (console) | (a) writer-console-r9; (b) |
| cmd_map_grid | 0x4045c0 | trace-only | (a) writer-console-r9; (b) |
| cmd_show_coordinates | 0x4046b0 | trace-only | (a) writer-console-r9; (b) |
| cmd_reset_map_labels | 0x4047a0 | trace-only | (a) writer-console-r9; (b) |
| pxo_login_reset | 0x42f280 | compared | (a) load; (b) |
| worldmap_load_overlay | 0x42f320 | trace-only (bm_load) | (a) load; (b) |
| worldmap_init_locations | 0x42f3b0 | compared | (a) vecquat-worldmap; (b) |
| worldmap_frame | 0x42f500 | compared unless key L (sound) | (a) writer-automap-worldmap; (b) |
| worldmap_marker_scale_for_distance | 0x42f6f0 | compared | (a); (b) |
| worldmap_marker_screen_angle | 0x42f750 | compared | (a); (b) |
| worldmap_marker_place_on_edge | 0x42f7d0 | compared | (a); (b) |
| worldmap_marker_clamp_to_edge | 0x42f870 | compared | (a); (b) |
| worldmap_center_label | 0x42fa50 | compared | (a) writer-automap-worldmap (newly reached); (b) |
| worldmap_draw_locations | 0x42fa80 | trace-only | (a); (b) |
| worldmap_draw_location | 0x42fac0 | trace-only | (a); (b) |
| automap_clear_all | 0x42fc00 | compared (all 51 level blocks in the snapshot) | (a) load; (b) |
| automap_find_map_corners | 0x42fc60 | trace-only (stdout, the table file) | (a) load; (b) |
| automap_reveal_around_party | 0x42ff50 | compared (the level's and the twin's blocks) | (a) every scenario; (b) |
| automap_world_to_map | 0x42ffe0 | compared (out-parameters) | (a); (b) |
| automap_get_world_scale | 0x430030 | compared (out-parameters) | (a); (b) |
| automap_world_to_reveal_cell | 0x430070 | compared (out-parameters) | (a); (b) |
| automap_has_map_corners | 0x4300b0 | compared | (a); (b) |
| automap_is_cell_revealed | 0x4300c0 | compared, sampled 1 in 16 (above) | (a); (b) |
| automap_reveal_cell | 0x430110 | compared (its level's and the twin's blocks) | (a); (b) |
| automap_layer_map_index | 0x430220 | compared | (a); (b) |
| automap_label_alloc | 0x430230 | compared | (a) writer-automap-level-v2; (b) |
| automap_label_delete | 0x430250 | compared | (a) writer-automap-level-v2; (b) |
| automap_labels_clear | 0x4302a0 | compared | (a) load; (b) |
| automap_labels_reset_default | 0x4302b0 | compared | (a) writer-console-r9; (b) |
| cmd_save_map_labels | 0x430430 | trace-only (console, files) | (b) only: kept out of every game scenario on purpose (it rewrites automap_labels.tbl in the test folder) |
| state_debug_help_enter | 0x430ad0 | compared | (a) writer-states-credits-debughelp, through the harness only (`calli 401020 7`: no code sets state 7); (b) |
| state7_leave | 0x430b10 | compared | (a) as above (harness); (b) |
| state7_frame | 0x430b20 | trace-only (input, state, draws) | (a) as above (harness, 480 calls); (b) |
| state_credits_enter | 0x430b80 | trace-only (screen) | (a) writer-credits-mainmenu (player path: the main menu's credits button, goto_credits, state 9); (b) |
| state_credits_frame | 0x430b90 | trace-only | (a) writer-credits-mainmenu; (b) |
| automap_labels_parse_table | 0x42fd40 | left in C++ (TextFile local with a destructor) | - |
| automap_labels_save | 0x430580 | left in C++ (TextFile and File locals) | - |
| pxo_read_login | 0x42f1e0 | not ported (multiplayer only) | - |
| pxo_login_step | 0x42f290 | not ported (multiplayer only) | - |

64 ported: 46 compared (4 of them only for the calls that cannot act, 1 sampled), 18 trace-only; 2 left in C++; 2 not
ported. The three static initialisers of the colours / timer and the five console_command objects, and the corners'
empty initialisers, stay C++ (static initialisers).

### Traps

- **A tool trap (mine, found and fixed 23:28-23:35):** the tool was made from the status difftest's by replacing "status"
  with "automap", which also turned every `spawnSync(...).status` into `.automap` (undefined): no compile or link
  failure stopped the tool. A failed first compile printed "built" with no exe, and the first `--mutate all` run
  (23:05-23:27) ran stale mutant exes: 21 mutants reported "NOT CAUGHT" with totals that belonged to other mutants
  (Observed: `automap_layer_down` alone, rerun at 23:33, was caught with 525 differences in 1,000 calls). Fixed:
  `status !== 0` everywhere (a spawn without an exit status is a failure too), a 256 MB output buffer, and one exe per
  mutant (`-mutant<N>`), since Windows can still hold a just-run exe when the next link overwrites it. Lesson for the
  next module made by copying: rename the module's names, not a common word.
- **The difftest's world, not the code (two crashes before the first full run):** a `rndi(0)` (a modulo by zero) in
  the cursor placement, and a selected label past the label count (`automap_label_delete`'s negative memmove size,
  in the C++). The test now keeps the selected label one of the labels. Found with the test's trace arguments
  (`automap-difftest.exe N SEED t` names each case on stderr, a fourth argument also each stand-in call).
- **Exports with the unit's prefix:** names that already start with `automap_` export as `rs_automap_<rest>`, the
  others as `rs_automap_<name>`; the difftest's switch names both forms.
- **`cargo test` links the crate's test binary, which has none of the C++ shims:** the game side of `automap.rs` (the
  externs, the functions, the exports) sits in `#[cfg(not(test))] mod game` with `pub use game::*`, as status.rs and
  the other screen modules do; the pure helpers (`map_px`, `fabs_f`, `bit_index`, the C string helpers) are outside it
  and have four unit tests. The first `cargo test` (23:48) failed to link (`automap_cb_point_in_rect` undefined).
  This moved code only; the exes the game agent ran (from 3deb697c) predate it, and the difftest was rerun on the moved
  code (23:53: 0 differences in 640,000 cases).

### Difftest (Observed, 2026-12-17)

`node tools/rust-automap-difftest.mjs` (build lock): 640,000 cases (10,000 per function), **0 differences** (seed 1,
23:53; also seed 7 at 23:08). The random state: every `.bss` / `.data` variable of both units (buttons, modes -1..7,
the 32 labels with types 0..3, layers -1..3, texts up to 31 bytes with newlines, screen positions with -1, the selected
label one of the labels, the label text up to 120 bytes, scales 0 or up to 60, the corners with 0, -0, NaN, inf and
1e20 and equal corners, the reveal grid -1..39, the locations with flags 0..7 and navpoints, state 7's message), the
level info (0..10 layers, layer maps with -1, the automap index table), the 51 levels' map layer counts (-1..3, tiny
for automap_clear_all), the camera heading with NaN / inf, three characters, two players and four navpoints in
living / party lists of 0..2 members, the console flags and argument bits, the gr modes, both string formats of
localized string 639, the three resolutions and both suffixes, the cursor on a button / in the view / on the selected
label's box / on the hovered marker / anywhere, every key the screen takes and others. The stand-ins answer from a
hash (bitmaps -1 or a handle, sizes 0..2048, split lines up to 2 bytes past the text, vertices projected or behind,
cull results, the savegame bits and the label count around 0x80, the label table file never opening).
**64 of 64 mutants caught** (`--mutate all`, 64,000 cases each, 23:46-23:53; before that the two weakest,
`automap_mouse_to_map_cell` (`>= 0` to `> 0`) and `automap_labels_hover` (the in-box mode), were caught only after
their cases were strengthened: 900 and 713 differences in 10,000 calls).

## The screen check

**Screen trace (format 4, helper_trace's bc1f2d14, merged):** `S3` / `L3` / `B3` (the map screen: every field this
module asked for at 22:20, `R9\lead\requests.md`) and `WM` / `WL` (the world map markers). No request left open.

**Planted faults** (`[Debug] RustAutomapFault=N` in the normal `--rust` exe, read by the glue at the first frame and
logged as `rust automap: PLANTED FAULT N`; 0 or absent in every normal run; set it only through a scenario's `#ini`
line): `1` state (automap_center_on_player's centred scroll x + 1), `2` draw (the level name 1 px lower), `3` state
(each world map location's label width + 1), `4` draw (the location name 1 px right).

### Acceptance (Observed, 2026-12-17, the game agent's runs 23:51-23:52; `R9\game\results\automap-*.txt`)

Exes built from 3deb697c: `--rust`, `--rust-check`; the game agent's settled reference and plain.

| Scenario | Frames | `--rust` vs settled | `--rust-check` vs settled | check log |
|---|---|---|---|---|
| writer-automap-level-v3 | 3,190 | state trace and ScreenTrace (state and draw hash) identical; GrTrace first differs at frame 120, kind tmapper (count equal, sub-hash differs) | state, ScreenTrace identical; GrTrace frame 1 (the loading screen, as every lane's check exe) | 0 `differs` in 41,495 compared calls (automap_frame 2,064 compared of 2,072, handle_click 1,664 of 1,670, label_text_input 302, drag_scroll 70, is_cell_revealed 11,208 sampled of 168,398) |
| writer-automap-worldmap | 1,580 | state trace and ScreenTrace identical; GrTrace first differs at frame 1340, kind tmapper | state, ScreenTrace identical; GrTrace frame 1 | 0 `differs` in 6,323 compared calls (worldmap_frame 1,798 of 1,802; each marker function 1,801; reveal_cell 198,505) |

The GrTrace tmapper differences. Observed in the source (2026-12-17 23:58): `gr_bitmap_float` (vsdk/gr.cpp, 0x507100)
fills its four stack vertices' sx, sy, u, v, sw and `_unk1a = 1` but never `z`, and `modern/gr_trace.cpp`'s
`grt_vertex` hashes `v->z` of every tmapper vertex: each gr_bitmap_float call hashes stale stack bytes. Both scenarios'
first difference is the first frame with a gr_bitmap_float call (the map's camera icon at frame 120; the world map's
off-screen markers at frame 1340), the call counts are equal, and the screen trace's draw hash, which takes
ui_gr_bitmap_float's arguments, is identical: the Rust passes the same values. Reported to the lead
(`R9\lead\requests.md`, 23:59, with a proposed settle site or a narrower hash) and the C-line dump requested of the
game agent to make the z difference itself Observed. Also, the same frames differ between the coverage build and plain
(both C++ only) in the writer's own runs of these scenarios (`R9\scen-queue\writer-automap-level.result`, `-worldmap.result`: "coverage vs
plain ... first difference: epoch 1 frame 120 / 1340, kind tmapper"), while two plain runs are identical; so the
tmapper sub-hash depends on the exe, not on this port (Inferred from those runs and the source read above).

**Planted faults (against settled):** fault 1 on writer-automap-level-v3: caught at frame 120 by the screen trace's
state hash (1,732 frames) and the draw hash, and by the state trace from frame 660; fault 2: draw hash only (2,070
frames), state trace and state hash unchanged; fault 3 on writer-automap-worldmap: state hash from frame 1 (1,580
frames) and the draw hash; fault 4: draw hash only (1,079 frames). All four "PLANTED FAULT" lines logged.

**The other seven scenarios (Observed, the game agent's runs 23:53-00:00, the same exes):** automap-rdrag,
writer-automap-label-click, -layers-catacombs, -layers-palace, writer-console-r9, writer-r9-journal-automap: `--rust` vs
settled state trace and ScreenTrace identical, GrTrace first different only at the first gr_bitmap_float frame (kind
tmapper, as above); `--rust-check` state and ScreenTrace identical, 0 `differs` (16,963 / 16,752 / 70,648 / 9,220 /
12,351 / 18,271 compared calls). writer-states-credits-debughelp (states 7 and 9, no map): `--rust` vs settled
identical in all three traces, GrTrace included; **its `--rust-check` run left no state trace** (the result file: "state
trace: node:fs ... open", "rc: CHANGED by the run: summoner.cfg, summonerfix.ini": the run did not finish; why is
Unknown: a crash of the check exe in state 7 or 9, or the run stopped from outside). Open: rerun it on the check exe.
The player-path scenarios of this lane all passed state and screen traces; GrTrace is identical only where no
gr_bitmap_float call is drawn.

## For the lead

- Difftest: `node tools/rust-automap-difftest.mjs` and `--mutate all` (build lock; about 25 minutes for the 64
  mutants). The test binary takes `CASES SEED [t [t]]`: a third argument names each case on stderr, a fourth each
  stand-in call (to find a crash).
- Builds: `--config experimental --compiler clang --arch x64` with `--rust`, `--rust-check` and plain; VC6
  `--config fixed`; `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "new_automap|unnamed_worldmap_automap" --check
  src/decomp/vc6-matches.txt` (66 match, 1 differ, 0 lost). No settle site, so no settled build of this lane's own.
- `cargo test --release` in src/rust/pathfinding (210 passed, 2026-12-17 23:53).
- Acceptance: the scenarios above, settled against `--rust` (state trace, ScreenTrace with draws, GrTrace) and
  `--rust-check` (no `rust automap: ... differs` line); the planted faults with `#ini Debug RustAutomapFault=1..4`.
  Never run `save_map_labels` in a scenario (it rewrites automap_labels.tbl in the test folder).
- Shared-file requests: none open (the screen-trace fields landed in format 4).
- Open: the GrTrace tmapper difference (above: gr_bitmap_float's unwritten z hashed by gr_trace; GrTrace is not
  identical between settled and `--rust` until the lead settles or narrows it); `cmd_save_map_labels` is class (b) only
  on purpose; state 7 is reached only through the harness (writer-states-credits-debughelp, `calli`).
- The `--rust` / `--rust-check` exes of the acceptance runs above are from 3deb697c; rebuilt from ab24a26e (the
  cfg(not(test)) move, no code change) for the remaining runs (`R9\automap\builds4.log`).
