# options: round 9 notes (2026-12-17)

Module `options` of round 9 (`round9-plan.md`, lane 2): the options screen (screen 12: `game/new_options.cpp`, Sum.exe
0x41ee90-0x4205ae) in Rust.

Files: `src/rust/pathfinding/src/options.rs` (the Rust), `src/decomp/modern/rust_options.cpp` (the glue),
`src/decomp/include/engine/rust/options_rust.h` (layout asserts, declarations, the recorders), and in
`game/new_options.cpp` the rename windows, the extern declarations of the nine `.rdata` tables (all under
`RUST_OPTIONS`) and the check build's recorder defines (under `RUST_OPTIONS_CHECK`); `tools/rust-options-difftest.mjs`
with `src/rust/pathfinding/src/options/difftest.cpp` and `difftest_root.rs`. No scenario of this module: the writer's
`writer-options-playmenu` and `writer-options-mainmenu` (round 9) and `writer-ui-options` (round 7) already open the
screen through the player's keys and clicks and touch every control (see "Coverage").

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (step 0: base 25d67f0c, fast-forward from d565e2ba; Sum.exe and hybrid-addrs.txt copied) | 22:11 |
| End of the pre-port check | 22:17 |
| Rust, glue, header, windows written; first build of the Rust (cargo test; the difftest's rustc build) | 22:25 / 22:26 |
| First difftest run: 24,982 differences, all at +0x3d of SummonerOptions (the trap below); fixed; 0 in 360,000 | 22:26 / 22:27 |
| 35 of 36 mutants caught; the gamma slider's needed a better world (below); 36 of 36 | 22:28 / 22:33 |
| Port committed (9fab93ee); strict sweep (34 match, 1 differ, 0 lost); link builds started | 22:29 / 22:30 |
| `--rust` / `--rust-check` / plain x64 / VC6 fixed linked, each `unresolved 0; multiply defined 0` | 22:37 / 22:42 / 22:47 / 22:52 |
| `--mutate all` rerun after the world change: 36 of 36 caught | 22:34 |
| Acceptance request to the game agent (`R9\game\requests.md`) | 22:45 |

Code lines of the unit (non-blank, not a `//` comment or preprocessor line, data tables included): 816. Of the Rust
(the same count): 854.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** The unit has 35 addressed functions (0x41ef30-0x420550), the folded
`options_mouse_in_panel` (`ui_return_true`, 0x4063a0) and the dynamic initialiser pair of `options_edit` (0x41ee90 /
0x41eea0, the inline `SummonerOptions` constructor: no source of their own). In `src/decomp/vc6-matches.txt` 34 match
and one differs: `options_init` (0x41f0f0, `Confidence: likely`). `tools/vc6-compare.mjs` (strict): same size (339
bytes, 89 instructions), first difference at +0x52: the rebuilt code loads `Summoner_options` where the original sets
up `mov ecx, 0x10` / `mov esi` / `mov edi` for the `rep movsd` (the order of the copy's register set-up against the
`options_mouse_mode` store, as the source comment says).

**Step 2, reading against the disassembly (Observed).** `options_init` read instruction by instruction against `node
tools/asm.mjs fn 0x41f0f0`: `options_flags = 0`; with `in_game`, `game_is_paused` first, then `game_flags & 1`, then the
flag and `game_pause(0, 0)`; else `options_flags = 2`; `options_mouse_mode = 0`; the 16-dword copy of
`Summoner_options` (0x60acc8) into `options_edit` (0x5c32e0); the 19 setter calls in the source's order (sfx, music,
eax, solo confirm, invert, camera speed, dialogue camera, cfg_3c, combat, detail_14, detail_18, texture, lightmaps,
cfg_21, detail_24, fog, antialias, cfg_34, gamma) with the fields the source passes. No behavioural difference; no
float operation. Every other function byte-matches, so its constants, branches, call targets and x87 order are the
original's by construction. The float expressions of the 64-bit build (in double, `-ffp-eval-method=double`) are
reproduced in the Rust and checked by the difftest against clang's own compile of the C++: the knob positions
(`size * volume + 0.5f`, `size * (speed - 1.0f) + 0.5f` with the subtraction in double, `float t = (gamma - 0.7f) /
1.5f` rounded at the store), the clamps (`<=` low first, NaN passes), the drag values (`(float)(mouse - pos)`, the
clamp to `(float)size`, `(int)((x / (float)size + 0.05f) * 10.0f) * 0.1f`, camera `+ 1.0f`, gamma in two statements),
the scaled bitmap sizes.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- No never-written read: every local is written before use, `options_edit` is constructed. **No settle site.**
- `options_update_buttons` reads `options_button_defs[options_pressed_button].flags` before the range test: with
  pressed -1 it reads the record before the table (the original too). Kept as raw pointer arithmetic; mode 1 is set
  only after a hit, so pressed is 0..74 in the game (Inferred from `options_handle_click`).
- Unbounded indexes kept as raw pointer arithmetic: every layout table and button position `[resolution_index]`, the
  bitmap suffix `[ui_hires]`, `options_buttons[pressed + 1]` (record 75 only if record 74's table flags had bit 0,
  which they do not: the difftest leaves entry 74's flags alone).
- Signed overflow of the knob arithmetic (`pos + (int)(...) - w / 2`): wrapping in the Rust, as the x86 code does.

**Step 4 (dual calls against the original):** requested for `options_init` (the only non-matching function) in
`R9\dual\requests.md` (22:17; the options screen opened from the play menu and from the main menu, test save
01-barbarian-fighter). Struck for the other 35: they byte-match, so a dual call can only show what the byte match
proves. **Result:** owed by the game agent (not known when these notes were written).

**The scope ledger:** every function of the unit is ported. reach-r6.md's "never reached" reasons for the unit are all
"callers never reached" / "a caller runs, the call is not made"; none is multiplayer-only or script-editor-only. The
callers, read in the source (2026-12-17): `interface_set_screen` (init, leave), `interface_frame` (frame),
`interface_draw` (draw), `interface_mouse_over_panel` (mouse_in_panel), the interface's bitmap loader
(load_bitmaps; `game/unnamed_interface_0x411270.cpp` and the round-8 glue `modern/rust_ui_core.cpp`), and the unit's
own functions for the rest. `options_mouse_mode == 3` (the popup draw) is never set by this unit or any other (grep,
2026-12-17); the branch is ported as written.

**Build branches:** none in this unit's code. new_options.cpp has no `FIXED_BUILD`, `EXPERIMENTAL_BUILD` or
`MODERN_BUILD` site; its only experimental dependency is `experimental/ui_shift.h` (the widescreen wrappers: `gr_rect`
becomes `ui_gr_rect` under `FIXED_BUILD`). The glue includes the same header last, so its `gr_rect` shim calls the same
wrapper (and the screen trace's draw hook sees the Rust's draws). `ui_bitmap_scaled`, the colour calls and
`options_draw_version` are plain in both.

## The port

All 36 functions in Rust. The data stays C++'s: the nine `.rdata` tables (extern declarations under `RUST_OPTIONS`),
`options_button_defs` (.data), the .bss and the other units' `Summoner_options`, `gr_antialias_enabled`,
`resolution_index` ... by their plain names; `pxo_cfg_flags` (a field of `pxo_cfg`, a macro) through a shim that
returns its address. Mirrored records, with size and offset asserts in options.rs and options_rust.h: `ui_button_def`
(0x40), `ui_button_state` (0x18), `SummonerOptions` (0x40, every field's offset; no pointer, so the same in both
builds; the bools are read as bytes). Every call out of the unit goes through the glue's shims `options_cb_*`.

### Check mode (`--rust-check`)

**Compared (30 functions):** every function but the six below. The registry module's device (registry.md) fits this
screen, whose outside state is the sound volumes, EAX, gamma, the pause, summoner.cfg and the screen change: the Rust
runs first in **dry mode** on a snapshot of the unit's .bss (`options_mouse_mode`, `options_flags`, `options_edit`,
`options_pressed_button`, `options_buttons`) and of what the unit writes outside it (`Summoner_options`,
`pxo_cfg_flags`); its world shims (`snd_set_group_volume`, `music_set_volume`, `eax_restore_reverb`,
`eax_mute_reverb`, `gr_set_gamma`, `game_pause`, `game_unpause`, `summoner_cfg_save`, `options_apply_detail`,
`game_play_sound`, `interface_set_screen`) record the call and do not make it. The snapshot is written back; the C++
runs, and its own calls of the same eleven functions are `#define`d (new_options.cpp, `RUST_OPTIONS_CHECK` only) to the
recorders `options_rec_*`, which record and then make the call. The states, the results and the two call lists
(function, arguments, float bits) are compared; the game keeps the C++'s. Nothing is applied, saved or played twice.
The queries both sides make (`game_is_paused`, `snd_is_eax_enabled`, `gr_is_mode_supported`, `point_in_rect`,
`mouse_was_pressed`, `mouse_is_down`, `ui_choice_popup_is_active`) change nothing (read in the source, 2026-12-17:
`mouse_was_pressed` reads `mouse_buttons[b].presses`, `game_is_paused` reads `game_flags`, `ui_choice_popup_is_active`
reads `ui_choice_popup_flags`).
- **The screen change.** `interface_set_screen` (from `options_close`) runs `options_leave` on the C++ side only
  (nested: the C++ body), which may write `Summoner_options` and `pxo_cfg_flags` (Accept) and calls
  `game_unpause` / `summoner_cfg_save` / `options_apply_detail` itself. So the recorder records nothing while the
  screen change runs, and when either list holds a screen change, `Summoner_options` and `pxo_cfg_flags` are not
  compared (the unit's .bss, the result and the lists still are); the report counts these calls ("compared calls with
  a screen change").
- Consequence: `options_leave`, `options_apply_and_save` and `options_restore_volumes` are reached in the game only
  inside a screen change, so in the check build they run as the nested C++ (counted as C++ calls); their Rust runs in
  the `--rust` build, which the lead's trace comparison checks (Inferred from the call paths; the check log's
  per-function lines show it).
- `interface_set_screen` is trace-only in round 8's ui_core glue (`modern/rust_ui_core.cpp`), so the screen change
  itself never runs twice.

- **What is compared in the game, and how to tell that the check checks.** In play the outermost entries are
  `options_frame` (the interface, every frame), `options_init` (the screen change into 12) and
  `options_mouse_in_panel` (the world's input); `options_draw` and `options_load_bitmaps` are trace-only. Every
  setter, the click handlers, the drag and the button action are compared only through the outer call (the Rust's
  `rs_options_frame` calls the Rust children; the C++ side's calls of the public names run the C++ bodies, counted as
  C++ calls). Expected in the check build's report (Inferred, not yet run; check mode has run only as a link, the
  difftest compiles the glue without `RUST_OPTIONS_CHECK`): compared calls about frame + init + mouse_in_panel; Rust
  and C++ counts alike for every function nested under them; "world calls recorded in dry mode" above 0; the Rust
  side's NOT CALLED line naming exactly `options_leave`, `options_apply_and_save` and `options_restore_volumes` (plus
  any function the scenario does not reach). Anything else means the check is not checking.
- **One thing is made twice in the check build: a logged query.** SoundTrace logs `snd_is_eax_enabled` as a query
  (`?snd_is_eax_enabled`, `modern/sound_trace.cpp`), and both sides ask it (`options_set_eax`, from `options_init`
  and the EAX clicks), so the check build's SoundTrace has it twice there. Only the check build: `--rust` and plain
  ask once. Nothing that changes the world is made twice.

**Trace-only (6):** `options_load_bitmaps` (bitmap loads: the handles cannot be predicted in dry mode), `options_draw`
and the four slider draws (draws: the screen trace's draw hash and `GrTrace` check them).

No function of the unit draws a random number; no other thread calls the unit (the interface runs on the main thread).

### Function ledger

Coverage: (a) = reached by a scenario: the game agent's coverage runs of `writer-options-playmenu` (22:31: 35 of 36
functions beyond load) and `writer-options-mainmenu` (22:30: 34 of 36; both `R9\scen-queue\*.result`, 2026-12-17);
every function also has a caught mutant in the difftest, so every function is (b) as well.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| options_load_bitmaps | 0x41ef30 | trace-only (bitmap loads) | (a) every run's load (reach-r6: 108 calls); (b) |
| options_init | 0x41f0f0 | compared | (a) writer-options-mainmenu; (b) |
| options_set_sfx_volume | 0x41f250 | compared (dry: snd_set_group_volume) | (a); (b) |
| options_set_music_volume | 0x41f2b0 | compared (dry: music_set_volume) | (a); (b) |
| options_set_camera_speed | 0x41f300 | compared | (a); (b) |
| options_apply_gamma | 0x41f380 | compared (dry: gr_set_gamma) | (a); (b) |
| options_set_eax | 0x41f410 | compared (dry: the reverb calls) | (a) (no EAX device: the disabled branch); (b) |
| options_set_solo_confirm | 0x41f490 | compared | (a); (b) |
| options_set_invert_camera | 0x41f4d0 | compared | (a); (b) |
| options_set_dialogue_camera | 0x41f510 | compared | (a); (b) |
| options_set_cfg_3c | 0x41f5c0 | compared | (a); (b) |
| options_set_combat_flag | 0x41f600 | compared | (a); (b) |
| options_set_party_model_detail | 0x41f640 | compared | (a); (b) |
| options_set_model_detail | 0x41f6f0 | compared | (a); (b) |
| options_set_texture_quality | 0x41f7a0 | compared | (a); (b) |
| options_set_lightmaps_off | 0x41f7f0 | compared | (a); (b) |
| options_set_cfg_21 | 0x41f840 | compared | (a); (b) |
| options_set_detail_24 | 0x41f870 | compared | (a); (b) |
| options_set_fog_quality | 0x41f920 | compared | (a); (b) |
| options_set_antialias | 0x41f9d0 | compared | (a); (b) |
| options_set_cfg_34 | 0x41fa20 | compared | (a); (b) |
| options_leave | 0x41fa60 | compared (dry: unpause); in the game nested in a screen change (above) | (a); (b) |
| options_mouse_in_panel | folded (0x4063a0) | compared | (a) writer-options-playmenu (7,102 calls); (b) |
| options_apply_and_save | 0x41fa90 | compared (dry: cfg save, apply detail); in the game nested | (a) writer-options-mainmenu (Accept); (b) |
| options_restore_volumes | 0x41fae0 | compared (dry); in the game nested | (a); (b) |
| options_frame | 0x41fb00 | compared | (a) (3,551 calls in writer-options-playmenu); (b) |
| options_handle_click | 0x41fb50 | compared (nested in frame in the game) | (a); (b) |
| options_close | 0x41fc50 | compared (dry: the screen change) | (a); (b) |
| options_update_buttons | 0x41fc80 | compared | (a); (b) |
| options_button_action | 0x41fd20 | compared (dry: sounds) | (a); (b) |
| options_drag_sliders | 0x41fff0 | compared | (a) (360 calls in writer-options-playmenu); (b) |
| options_draw | 0x420320 | trace-only (draws) | (a); (b) |
| options_draw_sfx_slider | 0x420430 | trace-only | (a); (b) |
| options_draw_music_slider | 0x420490 | trace-only | (a); (b) |
| options_draw_camera_speed_slider | 0x4204f0 | trace-only | (a); (b) |
| options_draw_gamma_slider | 0x420550 | trace-only | (a); (b) |

36 ported functions: 30 compared, 6 trace-only; 0 left in C++ (the dynamic initialiser pair 0x41ee90 / 0x41eea0 is a
static initialiser, not a function the port takes); 0 not ported. Coverage: 36 in (a): `writer-options-playmenu`'s
coverage run (`R9\scen-queue\writer-options-playmenu.result`, 22:31) reaches 35 of 36 beyond load, and
`options_load_bitmaps` runs at every load (reach-r6). `options_mouse_in_panel` is reached from the play menu (7,102
calls: the world's input asks `interface_mouse_over_panel` while screen 12 is up in play) and not from the main menu
(`writer-options-mainmenu` reached 34, without it). 36 in (b) (every function has a caught mutant); 0 in (c).

### Traps

- **clang's struct copy leaves the tail padding alone.** `options_edit = Summoner_options` (and back, on Accept)
  copies 0x3d bytes in the 64-bit build: through `cfg_3c`, the inner padding included, not the three bytes of tail
  padding (clang's trivial copy assignment copies the data size). The original's `rep movsd` copies all 0x40. The
  first difftest run (22:26) showed every difference at +0x3d; the Rust copies 0x3d bytes. Only the padding differs
  from the original, and nothing reads it (summoner.cfg is written from `Summoner_options` whole, so the cfg's tail
  bytes keep what `summoner_cfg_load` read: the same in plain and `--rust`, Inferred).
- **The draws must go through the widescreen wrappers** (as status.md): the glue includes `experimental/ui_shift.h`
  last.
- **The gamma slider's mutant was not caught at first** (`w > 0` to `w >= 0`): the random knob positions almost never
  made the fill width exactly 0. The difftest now puts a knob at its slider's start now and then (width -1, 0, 1).

### Difftest (Observed, 2026-12-17)

`node tools/rust-options-difftest.mjs` (build lock): 360,000 cases (10,000 per function), **0 differences**. The
random state: every record of the unit (buttons' flags, bitmaps and rectangles; now and then a table entry with other
flags; a knob at its slider's start), modes -1..4, pressed -2..75 (and the knobs and the Accept / Cancel records
often), the flags, both option blocks field by field over random bytes (the padding too), with values in range, at
the clamps, on the 0.1 steps, outside and NaN; `pxo_cfg_flags`; the three resolutions, both suffixes; the cursor on a
button, on a slider (and 20 pixels around) or anywhere; every key the screen takes and others; the stand-ins'
answers (eax present or not, lightmap multitexturing or not, paused or not, the popup up or not, presses and holds,
the bitmap sizes, the scale). **36 of 36 mutants caught** (`--mutate all`, 36,000 cases each; the gamma slider's after
the world change, run alone: 223 differences in 10,000 calls).

## The screen check

**The screen state hash (request to the lead, not applied by this module):** `modern/screen_trace.cpp` is not this
module's file. The fields for screen 12's format-4 part (mouse mode, flags, pressed button, `options_edit` and
`Summoner_options` field by field, each button's flags and x, `pxo_cfg_flags`, `gr_gamma`) are in
`R9\lead\requests.md` (22:16).

**Planted faults** (`[Debug] RustOptionsFault=N` in the normal `--rust` exe, read by the glue at the first frame and
logged as `rust options: PLANTED FAULT N`; 0 or absent in every normal run; set it only through a scenario's `#ini`
line, never by hand; status' device, chosen over a `--define` so that no extra full build is needed):
- `1`, a **state** fault: `options_set_sfx_volume` puts the effects knob (record 1) one pixel right. The screen
  trace's state part (format 4's screen-12 part, merged 22:55: the buttons' x) and the knob's draw see it.
- `2`, a **draw** fault: `options_draw_sfx_slider` draws the filled part one pixel wider; no state changes: only the
  draw hash and `GrTrace` can see it.

## Settings left as found

The screen writes no registry key and no ini key: `summoner_cfg_save` writes `summoner.cfg` in the game folder only
(`game/summoner.cpp`, read 2026-12-17). The writer's options scenarios put every value back before Cancel or Accept
and release the knobs where they quantize back, so Accept writes the same values; the game agent compares
summoner.cfg's bytes before and after each run (`writer-options-mainmenu`: "unchanged in every run", Observed by the
game agent, 22:30). Gamma (live through `gr_set_gamma`) is back at 1.0 before the screen closes (the writer's note).
The ini is restored by `repro-run.mjs` as for every scenario.

## Base merges

- 2026-12-17 22:55: helper_trace 3f7b748f (screen trace format 4, the fixed clock), as `R9\lead\base.txt` lists. Its
  screen-12 part hashes `options_flags`, mode, pressed, `options_edit` and `Summoner_options`, `pxo_cfg_flags`,
  `gr_gamma` and every button's flags, bitmap and rectangle (Observed in `modern/screen_trace.cpp`): planted fault 1
  (record 1's x) is in the state part. `--rust` and `--rust-check` rebuilt on the merge for the acceptance runs.
  `rust_glue.h` was not changed by it (helper_sound's thread-safe check state is not merged yet).

## For the lead

- Difftest: `node tools/rust-options-difftest.mjs` and `--mutate all` (build lock).
- Builds: `--config experimental --compiler clang --arch x64` with `--rust`, `--rust-check` and plain; VC6
  `--config fixed`; `VC6_STRICT=1 node tools/vc6-sweep.mjs --only new_options --check src/decomp/vc6-matches.txt`
  (Observed 22:29: 34 match, 1 differ, 0 lost). No settle site, so no separate settled build is needed for this module
  (the round's settled build is the reference all the same).
- Acceptance: `writer-options-playmenu`, `writer-options-mainmenu`, `writer-ui-options` and `ui_core-options` on the
  settled build against `--rust` (screen trace with draws, `GrTrace`, state trace) and `--rust-check` (no `rust
  options: ... differs` line); the planted faults on the `--rust` exe with `#ini Debug RustOptionsFault=1` / `=2`
  (`writer-options-playmenu` drags the effects knob).
- Shared-file request: screen 12's state part (above).
