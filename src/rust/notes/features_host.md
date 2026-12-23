# Round 14 stage 2, the features lane: `experimental/` in Rust (2026-12-22)

Plan: [round14-plan.md](round14-plan.md), "Stage 2" (the features row). Define `RUST_HOST_FEATURES` (C++), cargo feature `host_features`,
`--retire host_features` (define `RUST_HOST_FEATURES_RETIRED`, no cargo feature). Rust: `src/rust/pathfinding/src/features.rs` and
`features/`; glue `src/decomp/modern/rust_features.cpp`.

## Summary

- **What moved (Observed, the code):** the nine files of `src/decomp/experimental/` except `controller.cpp` (the keys lane) and `repro.cpp`
  (traces_b, stage 1): `exp_config.cpp` (summonerfix.ini, experimental.log), `gameopts.cpp`, `levelreverb.cpp`, `cheats.cpp`,
  `widescreen.cpp` (the ui_* wrappers), `hires.cpp`, `autosave.cpp`, `display.cpp` (frame cap, vsync, field of view, the speed line),
  `exp_hooks.cpp`. 43 public functions and 6 shared data objects. Every ini key stays as it was; the `FIXED_BUILD` / `EXPERIMENTAL_BUILD`
  markings (`// FIXED_BUILD: Widescreen CenterHud` ...) stay on the C++, which link-build reads for the `.fixes` file.
- **The switch (host-cnames.md):** the Rust defines the public names by their C++ (Itanium) names (`#[export_name = "_Z12ui_gr_bitmapiiiN2gr4ModeE"]`)
  and the shared data unmangled (`exp_ws_clip_shifted`, `exp_mouse_raw_x`, `exp_mouse_raw_y`, `exp_interact_range`, `exp_container_range_sq`,
  `exp_display_exact_ms`); the C++ definitions become `cpp_<name>` through `EXP_CPP(name)` (experimental.h) and keep their bodies. Each Rust
  entry point asks `host_cpp()`: `[Debug] RustHost=0` calls the C++ through the glue's table `ft_cpp` (43 function pointers, in
  `features/sys.rs`'s `FtCpp` order, its count checked at the first call), 1 runs the Rust. Retired, the table is all NULL and `ft_host()` is 1,
  so no cargo feature is needed.
- **exp_log** is variadic, which stable Rust cannot define: the public `exp_log` is the glue's; it formats with `_vsnprintf` (as the C++) and
  hands the line to the C++ writer (`cpp_exp_vlog`, the old body with a `va_list`) or the Rust one (`rs_ft_log_line`). The Rust calls
  `exp_log` as any C++ caller does (Rust may call C variadics), so every line of experimental.log is formatted by the same C runtime in both
  hosts. That makes **experimental.log a witness**: every feature logs its decisions (the shift, the slot, the fov, the cap), and the file
  must be identical between `RustHost=0` and 1 except the first column (`GetTickCount`).
- **exp_hooks:** the two lists of `exp_frame_end` / `exp_level_loaded` (the 100-odd `rust_<module>_frame()` and the instruments' frame hooks)
  moved unchanged into `include/experimental/exp_module_hooks.h` as four inline functions, which `exp_hooks.cpp` and the glue call, so both
  hosts make the same calls in the same order from one list.
- **What stays C++ (glue):** `exp_log`'s formatting, the game values that need C++ types (the File class for the level reverb, `savegame_state`,
  `conversation_db`, `hud_message_timer`, `file_find_files`'s list, `Font`, `bm_bitmaps`, `gr_screen`'s fields, the packfile calls), and
  `KeyParse` (SummonerFix's shared C header `summonerfix/keynames.h`, through `ft_key_parse`). The game functions with simple arguments are
  called straight by their C++ names (`gr_bitmap`, `gr::set_clip`, `mouse_get_pos` ...; `gr::Mode` is its 32 bits, passed as a `u32`).
- **One change to the C++ reference (Observed, the code):** autosave's description read `time()`, so two runs a minute apart wrote different
  save files. Under `MODERN_BUILD` it now reads `modern_repro_time` (the repeatable runs' fixed clock, `modern/repro_time.h`, as the Save
  screen's new row since round 9); outside repeatable runs that is `time()` itself. Both hosts read it.

## Floats

The 64-bit C++ is compiled with `-ffp-eval-method=double` (tools/link-build.mjs): float expressions are evaluated in double and rounded where
stored, cast or passed. `features/pure.rs` does the same (`(x as f64 + (d as f32) as f64) as f32` for `x + (float)dx`, the experience
multiplier `(int)(v + 0.5f)` with `v` stored as a float and the sum in double, `1.0f / cap`, the fov in double with the float constant
73.74f). The C++'s `(int)` of a double is `cvttsd2si` (NaN and out of range give INT_MIN); Rust's `as` saturates, so `pure::cvt_i32` copies
the C++ (**Observed 2026-12-22:** the first difftest run found 335 differences, all an XpMultiplier of NaN; none after the fix).

## Planted faults (`[Debug] RustFeaturesFault`, test only)

| Value | Fault | Where it must show |
|---|---|---|
| 1 | `gr::ui_set_clip` passes x + shift + 1 to gr::set_clip when the shift is not 0 (the forwarding only: the screen trace's clip record keeps the right arguments and shift; the interface draws inside the clip, which is their origin) | PixTrace / GrTrace of `features-widescreen-keys` (a 1600x900 game) |
| 2 | the autosave's description says slot + 1 (the file name stays right) | FileTrace (the save file's bytes) of `features-autosave-levels` |
| 3 | the experience multiplier truncates instead of rounding | the state trace's experience in `features-cheats-fight` (XpMultiplier=1.25) |

The fault is read once through the Rust's own ini reader and not logged into experimental.log (a witness).

**Corrected 2026-12-23 (Observed, game2's first fault runs on a5324e25):** fault 1 was first in `ui_gr_bitmap` and fault 3 ran with
XpMultiplier=1.5; neither showed (PixTrace, GrTrace and the state trace identical to RustHost=0). In the 1600x900 game the HUD draws inside a
clip that carries the shift, so the draws' own shift is 0, and the one `ui_gr_bitmap` call (the map's You-R-Here.tga) is in a side panel
(no x shift): the fault's condition never held. The awards in the fight were 250, and 250 x 1.5 = 375 has nothing to round. Fault 1 moved
to the clip, the scenario to 1.3; that was wrong too (Observed, the second fault runs on d01b610b: the state trace's experience 102325 both
ways): 250 x 1.3f is 324.99998808 in double, which rounds to 325.0 when it is stored as the float `v`, so there is nothing to round. Now 1.25
(312.5: 313 rounded, 312 truncated). The same runs caught fault 1 (PixTrace, GrTrace, GlTrace and the screen trace differ); fault 2's pair ran
in a test folder that held 32 savegames, where the game's own limit skips every autosave in both hosts ("skipped ... 32 savegames").

## The difftest

`node tools/rust-features-difftest.mjs [--mutate all]` (docs/tools.md): `features/pure.rs` alone (rustc) against the C++'s formulas copied into
`features/difftest.cpp` (each block names its file), compiled with the game build's clang flags. Cases: every widescreen state over a grid
(shift, y shift, CenterMenus, the side-panel nesting, the clip flag, the game state, screens -1 to 21, four heights: 56,304 states, ten
results each), random sizes and float shifts; the cheats' clamp, XpMultiplier and the rounding (1,000,000); the game options, autosave's and
the display's numbers (1,000,000); autosave's file names (25 fixed odd names, generated ones), slot choice and hour (250,000); the level
reverb's flags and the 14-value parse of generated texts through the C runtime's sscanf, both sides (125,000); the hi-res headers, upscale
tests and scaling (500,000).

## Results

**Builds (Observed 2026-12-22, commit a5324e25 = e2e56b0c + helper 9e96e175 + this lane):** `--rust`, `--rust-check`, `--retire host_features`
("retired host_features: .text kept" 0 for all nine units), settled (`--define SETTLE_UNINIT`), plain x64, the VC6 experimental build and the
32-bit clang experimental build: each `unresolved 0; multiply defined 0`. In the `--rust` exe's map the public names (`_Z12ui_gr_bitmapiiiN2gr4ModeE` ...)
are in the Rust object and the `cpp_*` in the C++ objects. `tools/docs-check.mjs`: 0 problems. The strict sweep (`VC6_STRICT=1`): 5,618 matched, 0 lost
(experimental.h changed only inside `FIXED_BUILD`).

**Difftest (Observed 2026-12-22):** 0 differences over the cases above (2.5 s), and with `--seed 7 --cases 2000000` (twice the cases, 6.7 s).
Mutants: `--mutate all` 29 of 29 caught in one run. Three first candidates were equivalent
and replaced or dropped (Observed: 0 differences each, and the reason holds on reading): `h >= 768` for the y shift (768 - 768 = 0), `w < nw` in
the upscale test (w = nw with h > nh fails the ratio test anyway), and a more exact pi in the fov (it cancels to float precision).

**Acceptance (Observed 2026-12-23, game2, `R14/game2/results/features-SUMMARY.txt`):**
- a5324e25, 12 scenarios (the four `features-*` and eight that use the wrappers, a 1280x960 game, saves, experience, fonts) x settled,
  `RustHost=0`, `--rust`: every judged trace and capture identical, 36 of 36 pairs (state, PixTrace, screen trace with the draw records,
  GrTrace, GlTrace, FileTrace, sound, DsTrace, tables, globals, start-up lists, captures).
- **experimental.log** identical in the three on all 12, once the lines that come from the wall clock or from other modules are left out:
  `cut -d' ' -f2- experimental.log | grep -vE '^rust |^display: speed:|^repro: epoch'` (the tick column, the modules' 5-second and at-exit
  counters, the speed line, the real tickers at the epoch). What remains are the features' own lines (12 to 23 per run: the widescreen shift
  "1600x900, interface shift 288, 132", the cheats, FieldOfView 52.41 -> 66.55, FrameRateCap 90, VSync, LevelReverb, the autosaves).
- **Autosave** (d01b610b, with tools/repro-run.mjs keeping the scenario's `Autosave=1`, e73bfeec; it had forced 0 for every run): set = h0 =
  rust, four files written (autosave1 and 2 new, autosave1 replacing the oldest, autosave2 by the timer), identical FileTrace. In a test folder
  that already holds 32 savegames every autosave is skipped by the game's own limit, in both hosts.
- **Faults (d01b610b):** 1 caught (PixTrace 38 of 45 pictures, GlTrace, GrTrace, and the screen trace's draw hashes in 441 frames; Inferred: the
  interface reads the clip back through `ui_gr_get_clip` and draws relative to it); 2 caught (FileTrace: autosave1.sav's header byte; the log's "wrote" line); 3 caught with XpMultiplier=1.25 (0f9445fd's scenario: the state
  trace's experience 102313 / 127313 under RustHost=0, 102312 / 127312 with the fault; GrTrace, GlTrace and FileTrace identical).
- **--retire host_features** = `--rust` on features-cheats-fight; features-widescreen-keys differed once at frames 0 and 1 (a main-menu state
  hash, one GL call) and was identical on a second pair (start-up noise seen in several lanes that day).

