# gr2d: round 10 notes (2026-12-18)

Module `gr2d` of round 10 (`round10-plan.md`, lane 6): the renderer-independent 2D drawing layer (`vsdk/gr.cpp`,
Sum.exe 0x505550-0x5081bf) and the bitmap fonts (`vsdk/gr_font.cpp`, 0x5081d0-0x50939a) in Rust.

Claims are tagged **Observed** (run or read), **Inferred** (concluded, not run) or **Unknown**.

Files: `src/rust/pathfinding/src/gr2d.rs` (the Rust), `src/decomp/modern/rust_gr2d.cpp` (the glue),
`src/decomp/include/engine/rust/gr2d_rust.h` (layout asserts, declarations), the rename windows in both units (under
`RUST_GR2D`), `tools/rust-gr2d-difftest.mjs` with `src/rust/pathfinding/src/gr2d/difftest.cpp` and `difftest_root.rs`.

## Times (Observed, from the clock, 2026-12-18)

| Step | Time |
|---|---|
| Start (base e13592e0 fast-forwarded) | 16:51 |
| End of the pre-port check (the four functions read) | 16:58 |
| The Rust written / header, windows, glue | 17:01 / 17:07 |
| The lead's message: the font atlas cleared in the Rust | 17:14 |
| Difftest first run | 17:18 |
| The constant-folding fix (D27620), found from vfx_lines' request, measured and committed; 4d8f97b4 merged | 17:22 |
| End | 18:57 |

Code lines (neither blank, nor a `//` comment, nor a preprocessor line): the two units 1,766, the Rust 1,792 with its
tests.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed).** 78 functions (61 + 17). In `src/decomp/vc6-matches.txt` 74 match and four differ: `gr_init`
(0x505e00), `gr_screenshot` (0x5061f0), `gr_bitmap_float` (0x507100), `gr_line` (0x507310).

**Step 2, read against the disassembly (Observed).** All four, instruction by instruction:
- `gr_line`: the swap, every early return, the eight cuts with their operand order (`(a - b) * (c - d) / (e - f)`, then
  the sum or `fsubr`), the dispatch. Same.
- `gr_bitmap_float`: the corner sums (`(hs - wc) + x`, `-(hw * sa) - hh * ca + y`, ...), the vertex order 3, 2, 1, 0, the
  fields written. Same. The z is never written (below).
- `gr_init`: the store list, the three window modes with their calls in order, the aspects, the tail. Same.
- `gr_screenshot`: the format switch, the TGA header, the three JPEG conversions. Same (it stays in C++).

**A C++ fix, its own commit 6d87261c (D27620, to renumber; 64-bit build only).** The binary multiplies by the float
constants 1/255 (0x57f030 = 0x3b808081) and 1/3 (0x581a70 = 0x3eaaaaab) and keeps `pow`'s result and the grey's average
unrounded. clang folded the constants in double and the C++'s float steps rounded. The byte match cannot show this: it
is VC6's code that matches. Measured (a script over both formulas, 2026-12-18):
- `gr_set_gamma`: one ramp entry came out one lower at 4 of 3,801 gammas from 0.2 to 4.0 (for example gamma 0.767, entry
  186: 169, the 64-bit build 168); none at 0.5, 0.8, 1.0, 1.2, 1.5, 1.8, 2.0 and 2.2.
- `rgb_to_lightened_grey` (the blood's colour): the last bit differed in 87% of random colours, by at most 1.2e-7.
Plain, settled and `--rust` builds change alike. The same class as D27225 and vfx_lines' D27610.

**Open, not changed (Observed in the code):** the original keeps `hw` (and the products built on it) of `gr_bitmap_float`
unrounded on the x87 stack where the 64-bit build rounds it to float. It can move a corner by the last bit. The same kind
as the rounding spots the owner left (rust-full-port.md).

**Step 3, undefined behaviour (Observed in the code):**

| Site | What the original does | The Rust builds |
|---|---|---|
| `gr_bitmap_float`, the vertices' `z` | never written; the back end reads it for the depth | **settle site**: 1e-30 (round 9's value), moved from `RUST_AUTOMAP` to `RUST_GR2D \|\| SETTLE_UNINIT` |
| `gr_font_create`, the atlas between the glyphs | `new[]` bytes, uploaded; filtering mixes them into the glyphs' edges | **settle site**: cleared (the helper's finding and C++ commit 49387543; the Rust clears the same way) |
| `gr_string`, a character outside the font | draws with `chars[-1]` and the coordinates [-1] | the same raw read |
| `gr_split_str`, a line of more than 511 characters under the width | writes past `buf[512]` | stops storing; event counter "split buffer full" |
| `gr_tmapper_multipass`, more than 32 vertices | writes past `vlist[32]` | room for 256; event counter "multipass over 32 vertices" |
| `gr_font_get_char`, the pair after the last one | reads one pair past `kern_data` | the same raw read |

Other fields of `gr_bitmap_float`'s vertices stay unset (`x`, `y`, `codes`, `flags`, `u2`, `v2`, the colour). Neither
`gr_opengl_tmapper` nor `vk_gr_opengl_tmapper` reads them for its modes (Observed in both). `gr_rect` clears its vertices
with `memset`: nothing unset.

**The lead's question, other buffers partly written before an upload (Observed, every `new` of both units read):** none.
The atlas was the only one that reaches `bm_create`. `gr_font_read_file`'s tables are read in full from the file (a short
file would leave a tail unset); the coordinate tables get one entry per glyph; `gr_screenshot`'s buffers go to a file,
not to a texture, and are filled by the read-back.

**Step 4 (dual calls):** struck. `gr_init` creates the window and the renderer; `gr_screenshot` writes a file;
`gr_bitmap_float` and `gr_line` only draw (they write no game memory but `gr_texture`), so a dual call would draw twice
and compare nothing. The other 74 byte-match.

**Scope: not ported, no caller (12; each name searched in `src/decomp`, 2026-12-18):** `gr_init_context`,
`gr_set_aspect`, `gr_circle`, `gr_finish`, `gr_flush_pipeline`, `gr_stub_ret_507fa0`, `gr_stub_ret_false_508060`,
`gr_stub_ret0_508070`, `gr_stub_ret_508080`, `gr::Mode::Mode(gr_mode)`, `gr_string_at_text_pos`, `gr_fit_string_String`.
**Left in C++ (3):** `gr_screenshot` and `gr_font_read_file` (a `File` local with a destructor), `Color::Color` (a
constructor). Also C++: the static initialisers (30 modes, `gr_screen`, four console commands).

## The port

63 functions. Where gr.cpp switches on `gr_screen.mode`, the Rust handles `GR_OPENGL` itself (the `gr_opengl_*` entry
points through `gr2d_cb_gl_*`; `vk_dispatch.cpp` behind them chooses OpenGL or Vulkan). **The Direct3D and Glide branches
stay C++**, in one shim per call (`gr2d_cb_other_*`): the 64-bit build can still select them by name in the registry or on
the command line, so they are reachable, and they go away with those renderers. The data stays C++'s.

Hot calls: 105 million `gr_tmapper_multipass`, 255 million `gr_set_color` over the survey are about 140 and 340 a frame.
The multipass loop, `gr_string` and the text measuring call their own Rust functions directly. Counters are plain adds
(not atomic); glyphs are counted once per string. Hot callers outside the units, which now cross into Rust: `gr_poly`'s
unit (multipass, `gr_set_texture`), the scene's `gr_set_tint` (44 million), `gr_noop_507d20` (32 million).

### What sees each function (read in `gr_trace.cpp`, `screen_trace.cpp`, `repro.cpp`)

| Seen by | Functions |
|---|---|
| GrTrace, by its own record (26) | `gr_clear`, `gr_zbuffer_clear`, `gr_flip`, `gr_close`, `gr_init`, `gr_page_in`, `gr_mark_texture_dirty`, `gr_tcache_free`, `gr_tcache_flush`, `gr_set_fog`, `gr_set_antialias`, `gr::set_clip`, `gr::reset_clip`, `gr_set_color`, `gr_set_color_ptr`, `gr_bitmap`, `gr_bitmap_ex`, `gr_bitmap_stretched`, `gr_bitmap_float`, `gr_line`, `gr_rect`, `gr_tmapper`, `gr_tmapper_multipass`, `gr_draw_fade`, `gr_string`, `gr_read_backbuffer` |
| GrTrace, through the state or the arguments of later records (22) | `gr_set_texture`, `gr_set_tint`, `gr_set_alpha`, `gr_fade_in`, `gr_fade_out`, `gr_get_fade_level`, `Color::set`, `gr_get_clip`, `gr_screen_width`, `gr_screen_height`, `rgb_to_lightened_grey`, `gr_font_get_char`, `gr_font_center_x`, `gr_get_string_size`, `gr_get_font_height`, `gr_get_font_height2`, `gr_font_fit_string`, `gr_split_str`, `gr_font_is_whitespace`, `gr_font_is_space`, `gr_font_french_punct`, `gr_load_font` |
| only when used (4) | the console commands (`level_fog` and `alpha_fog` then reach the fog state) |
| **below the trace (2)** | `gr_font_create`: the atlas pixels (a texture is recorded by name and size): check mode, the difftest, GlTrace, captures. `gr_set_gamma`: `gr_color_gamma_lut` and the ramp are read by the back end: the same |
| nothing in the 64-bit OpenGL build (9) | `gr_set_vsync` (its readers are Direct3D and Glide), `gr_check_dual_monitors`, `gr_deactivate`, `gr_get_aspect` (its reader has no caller), `gr_is_mode_supported`, `gr_get_video_memory_mb`, `gr_set_alpha_test`, `gr_noop_507d20`, `gr_close_fonts`: check mode and the difftest |

No function reaches the state trace directly. With `[Experimental] HiResInterface=1` and the `-hires.tga` files, the fonts
draw from those instead and no capture sees `gr_font_create`'s atlas.

### Check mode (`--rust-check`)

The outermost call, OpenGL's slot only. The C++ runs first, for real. Its calls into the back end are recorded (the unit
calls `gr2d_w_*` under `RUST_GR2D_CHECK`): the call, its arguments, the vertices' fields a back end reads, and all of
`gr_screen` at that moment. The snapshot is written back, the Rust runs with its back-end calls matched against the
records instead of made, and the results, out-parameters, state and number of calls are compared. Nothing is drawn twice.
So the drawing functions are **compared**, not trace-only as the brief allowed.
- **Compared: 52.** `gr_font_create`'s packing loop runs on scratch arrays for each font the C++ loaded.
- **Sampled, one outermost call in 61:** `gr_set_color`, `gr_set_texture`, `gr_set_tint`, `gr_tmapper_multipass`,
  `gr_noop_507d20`, `gr_font_get_char`.
- **Trace-only: 11.** The four console commands, `gr_init`, `gr_deactivate`, `gr_close`, `gr_flip` (the polygon buffer's
  flush draws and sets state through this module), `gr_read_backbuffer`, `gr_close_fonts`, `gr_load_font`.

### Function ledger

Coverage: (a) reached by a scenario (reach-r6.md, or the round 10 writer's scenario named); every function also has a
mutant in the difftest (b). Form: c compared, s compared one in 61, t trace-only.

| Functions | Form | Coverage |
|---|---|---|
| `cmd_level_fog`, `cmd_alpha_fog`, `cmd_gr_show_stats`, `cmd_antialiasing` | t | (a) writer-console-snow |
| `gr_init`, `gr_close`, `gr_flip`, `gr_close_fonts`, `gr_load_font`, `gr_read_backbuffer` | t | (a) |
| `gr_deactivate` | t | (b): Glide only, after a fatal error |
| `gr_set_color`, `gr_set_texture`, `gr_set_tint`, `gr_tmapper_multipass`, `gr_noop_507d20`, `gr_font_get_char` | s | (a) |
| `gr_get_aspect`, `gr_get_video_memory_mb`, `gr_set_alpha_test` | c | (b): the reader has no caller; only without `summoner.cfg`; its caller never reached it |
| `gr_get_fade_level` | c | (a) writer-scene-eleh-lift-fade, writer-scene-iona-lift-fade |
| `gr_set_alpha` | c | (a) writer-2d-credits-fades |
| `gr_bitmap_float` | c | (a) writer-2d-worldmap |
| `gr_font_center_x` | c | (a) writer-2d-help-fonts |
| `gr_font_fit_string`, `gr_get_font_height2` | c | (a) writer-2d-loadlist-fonts |
| `gr_font_create` | c (packing) | (a) load |
| `gr_check_dual_monitors`, `gr_set_vsync`, `gr_screen_width`, `gr_screen_height`, `gr_fade_out`, `gr_fade_in`, `gr_draw_fade`, `Color::set`, `gr::set_clip`, `gr_get_clip`, `gr::reset_clip`, `gr_clear`, `gr_page_in`, `gr_zbuffer_clear`, `gr_set_gamma`, `gr_set_color_ptr`, `gr_mark_texture_dirty`, `gr_bitmap_ex`, `gr_bitmap_stretched`, `gr_bitmap`, `gr_line`, `gr_rect`, `gr_is_mode_supported`, `gr_tmapper`, `gr_set_fog`, `gr_tcache_flush`, `gr_tcache_free`, `rgb_to_lightened_grey`, `gr_set_antialias`, `gr_font_is_whitespace`, `gr_font_is_space`, `gr_font_french_punct`, `gr_get_font_height`, `gr_get_string_size`, `gr_string`, `gr_split_str` | c | (a) reach-r6.md |

Counts: 63 ported (52 compared, 6 of them sampled; 11 trace-only), 3 left in C++, 12 not ported. Coverage: 59 (a), 4 (b)
only, 0 (c).

## Results (Observed, 2026-12-18)

| Check | Result |
|---|---|
| Difftest, seed 1 (20,000 cases per function) | 0 differences in 1,260,000 cases |
| Difftest, seed 7 | 0 differences in 1,260,000 cases |
| Mutants, one per function | 63 of 63 caught (59 before the test's float inputs were repaired and two weak mutants replaced: "Traps") |
| The check build's glue on the same random calls (`--check`) | 0 differences in 554,512 compared calls |
| Planted faults 1, 2, 3 in that test | each reported (`gr_rect` through its callers, `gr_set_gamma`, `gr_font_create`) |
| `cargo test --release` | 226 passed |
| Strict sweep of both units | 74 match, 4 differ, 0 lost |
| `--rust` link build | unresolved 0; multiply defined 0 (one line of `gr.cpp`, `Color::set`'s rename window, changed while it waited or ran) |
| `--rust-check` link build | the same, from before that change |
| Link builds of the last commit (settled, `--rust`, `--rust-check`, plain, VC6 fixed), the full sweep | by the game agent / the lead (the lead's decision, 18:10: the build queue) |
| The game | not run by this agent |

Two findings of the tests themselves. The first `--check` run reported 8,742 differences, all in `gr_bitmap_float`: the
test gave it random modes, and a multitexture mode makes the recorder hash `u2` and `v2`, which the original never
writes. Its two callers pass `gr_bitmap_wrap_mode`, a one-texture mode (Observed in the code), so the test now uses those only.
And the first sweep lost `Color::set`: an `#ifdef` between the address comment and the definition breaks their pairing,
so that window renames by macros.
In check builds the Rust counter of `gr_font_create` stays 0 ("NOT CALLED", Rust side): only its packing loop runs.

## Traps

- **A difftest can pass because its inputs are broken.** The test leaves a fatal error by `__builtin_longjmp`, which on
  Win64 does not bring back xmm6 to xmm15. After the first such case the random floats were constant or infinite, and the
  first "0 differences in 1,260,000 cases" said almost nothing about the float functions. The mutants showed it: the
  grey's mutant gave 0 differences where 7% of the calls should differ. Naming the registers as clobbered did not help;
  the test now saves and restores them, and stops on a float that is not finite. The `items` difftest had found
  this before and uses the C runtime's `longjmp`, which restores them. Two others still use the builtin (Observed):
  `parse_strings` and `visibility_states`. Whether their results are affected is Unknown; not changed here.
- **A byte match says nothing about the 64-bit build's constants.** `1.0f / 255.0f` is a float in VC6's code and a double
  quotient under `-ffp-eval-method=double` (above). Worth a search in every unit (Inferred: other lanes found it too).

## What the lead must run

The requests are in the round folder's `game/requests.md`. `[Debug] RustGr2dFault` plants: 1 `gr_rect` one pixel right
(GrTrace must differ), 2 the colour gamma table's entry 200 = 100 and 3 the font pixels one alpha step off (GrTrace must
stay identical; check mode must say `differs`; GlTrace or the captures must differ).
Not run by this agent: the game, any timing.
