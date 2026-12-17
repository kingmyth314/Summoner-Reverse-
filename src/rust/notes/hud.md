# hud: round 8 notes (2026-12-17)

Module `hud` of round 8 (`round8-plan.md`, lane 3; the brief `R8\brief.md`): screen 0, the in-game HUD
(`game/new_hud.cpp`, Sum.exe 0x40cb60-0x41075a) in Rust. The HUD runs in every frame of every scenario, so its
acceptance runs go last (with ui_core), after the other lanes passed.

Files: `src/rust/pathfinding/src/hud.rs` (the Rust), `src/decomp/modern/rust_hud.cpp` (the glue),
`src/decomp/include/engine/rust/hud_rust.h` (declarations, layout asserts), the rename windows and the `RUST_HUD`
block in `game/new_hud.cpp`, `tools/rust-hud-difftest.mjs` with `src/rust/pathfinding/src/hud/difftest.cpp` and
`difftest_root.rs`, the scenario `tools/repro/hud-hotbutton.txt`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76, briefs read) | 06:51 |
| End of the pre-port check (3 non-matching functions read against the disassembly; no C++ error) | 07:05 |
| Rust, glue, header, rename windows written and compiling | 07:10 |
| First build of the Rust (`--rust` link build started; full recompile of the fresh worktree) | 07:20 |
| Difftest written; WIP commit 90b5bf49 | 07:30 |
| `--rust` linked (unresolved 0; multiply defined 0; `.addr` written) | 07:29 |
| Difftest first runs: two crashes in the test's own world (a NULL `mp_local_player` in mouse mode 6, which the C++ reads without a test, multiplayer only), fixed in the test | 07:31-07:47 |
| Difftest 610,000 cases, 0 differences | 07:49 |
| Strict sweep of new_hud: 57 match, 3 differ, 0 lost | 07:43 |
| `--rust-check` linked (unresolved 0; multiply defined 0) | 07:55 |
| `--mutate all`: 60 of 61 caught; the 61st (`hud_confirm_level_exit`, level 50 against 51) needed the table edge more often in the test world: caught after (58 differences in 10,000 calls) | 07:57 / 08:06 |
| Plant builds, VC6 `--config fixed`, `--mutate all` 61 of 61 | 08:17-08:34 |
| End (report) | 08:37 |

Code lines (non-blank, not a `//` comment or preprocessor line): the unit 1,843 (data tables and the comments' code
included), the Rust 2,258.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** 61 compiled functions (60 with an address, `hud_leave` folded into
`empty_function`). 57 of the 60 are `Confidence: exact` and byte-match (`src/decomp/vc6-matches.txt`). Three are `likely` and do
not byte-match: `hud_handle_keys` 0x40d930, `hud_interact_nearest` 0x40e480, `hud_portrait_get_color` 0x40f880. The five
dynamic initialisers of the GameTimer globals are exact; they stay C++ (static initialisers).

**Step 2, the three read against the disassembly** (`tools/asm.mjs fn`, `tools/vc6-compare.mjs --score`):
- `hud_handle_keys` (same size, 1,956 bytes; distance 198: the case bodies' order). Both jump tables decoded
  (`R8\hud\jt.mjs`): the byte table 0x40e064 over key - 1 maps Esc, 1-6, Tab, Q, R, I, Enter, S, H, X, C, M, Space to the
  same bodies as the source's cases; the table 0x40e0a0 maps F2-F9 and NumLock; compares for F1 (0x3b), F12 (0x58),
  Shift+Tab (0x100f), Ctrl+S (0x401f), Ctrl+L (0x4026). Sounds, the `cur_level_index == 4` and `game_flags & 1` tests,
  the X case's fall to `return key`, the hover loop (break after the first hit), the hot-button loop and the tooltip
  loop are the source's. No difference.
- `hud_portrait_get_color` (distance 38: register and slot choice). Case 1 (128, 128, 255), case 2 (the `_ftol` byte,
  `jbe` to 0, clamp at 255), case 3 (red and green both from the green channel: `fld [n's slot]` twice), case 4 (the
  purple branch `255 - r * 128 + 0.5`, green `g * 128`), case 5 (0x60); the default returns the constructed white. No
  difference.
- `hud_interact_nearest` (distance 135: frame layout). Offsets (obj +0x84 flags, +0xc type, +0x10 pos; lobj +0x8
  flags, +0x44 centre, +0x50 / +0x5c bbox, +0x14 pos; lc_entry +0x104 flags, +0x108 gold, stride 0x10c), the tests
  (d <= 3, d <= best, |dy| <= 3; doors: cull, in use range, dist <= best; containers: 5.0 and best), the final
  `best_obj_dist < best_door_dist` (`test ah, 1`) and the kinds (`setne`+1; `neg / sbb / add 4`) are the source's.
  **The float order:** the binary sums the squares as (z² + y²) + x² in x87 extended precision, with the differences
  never rounded to float; VC6 SP5 compiles the source `dx * dx + dy * dy + dz * dz` to exactly that sequence (the
  `/FAsc` listing of `vc6-compare --keep`, Observed), so the source is right and the order is VC6's. The 64-bit build
  (clang, `-ffp-eval-method=double`) rounds each difference to float (`vector3`'s constructor) and sums (x² + y²) + z²
  in double. The Rust follows the 64-bit C++. **For the lead:** one more 64-bit rounding spot of the kind already open
  from round 7 (the distance can differ from the original's in the last bit; it decides only "nearest" ties and the
  3.0 / 5.0 range edges). No fix (not a source error).

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- `hud_member()` reads `hud_portrait_slots[hud_selected_portrait].species` also when the selection is -1 (after
  `hud_load_bitmaps`, until a party member is `cur_character`): the dword 8 bytes before the array in the 64-bit build
  (0x5bd034, `hud_hover_button`, in the original). `savegame::hot_button_get` range-checks the member (0..4) before
  using it. The Rust reads the same address (raw pointer arithmetic on the C++'s array). The unit's .bss layout does
  not depend on the rename windows (they rename functions only), so plain, settled and `--rust` exes read the same
  neighbour (Inferred from the build, not Observed). Reachable only when `cur_character` is not in the party list.
  Not settled.
- `hud_key_inventory`, `hud_use_hot_button` (Appraise), `hud_key_save` pass a `bool[4]` with only `[0]` written;
  `interface_set_screen` reads only `[0]`. The Rust zero-fills the other three bytes (as ui_screens did).
- `hud_key_pause`'s `ai_service_req` has only `type` written (multiplayer client only); the glue's shim builds the
  record the same way.
- Unbounded indexes kept as in the C++ (raw pointer arithmetic, no checked index, no panic): `pos[resolution_index]`
  and the layout tables, `ui_bitmap_suffix_tga[ui_hires]`, `hud_flash_paused_names[ui_hires]`,
  `skills_icon_bms[id]` / `spells_icon_bms[id]` (the drag's 27-bit id), `skill_table[id]` / `spell_display_names[id]`
  (through the shims), `hud_portrait_slots[hud_portrait_count]` past 5 members, `hud_buttons[n]` in the tooltips.
- String copies (`strcpy`, the `sprintf` shims) have the C's own bounds (none): the Rust's buffers have the C++'s
  sizes.
- Never-written reads: none found. **No settle site** (no `SETTLE_UNINIT` change).

**Step 4 (dual calls against the original):** requested for the three non-matching functions in `R8\dual\requests.md`
(2026-12-17 07:25): `hud_portrait_get_color` (pure), `hud_interact_nearest` (writes only the three world pick
globals) and `hud_handle_keys` (frames with key 0 and no click only). Struck for the other 57 (and the folded empty `hud_leave`): they byte-match, so a
dual call can only show what the byte match proves.

**The scope ledger:** every function of the unit is ported; none is left out for scope. reach-r6.md's reasons for the
never-reached ones were read: `hud_party_dead` (called from `party_check_all_dead`'s multiplayer branch only),
`hud_confirm_quit` / `hud_confirm_quit_cb` / `death_popup` (mouse mode 6, set only by `hud_party_dead`) and
`mp_draw_loading_status` (returns at once in single player) are multiplayer paths, but their callers (`hud_frame`,
`hud_draw`, gameplay) run every frame, so they were ported (small) rather than left as C++ called from Rust.

## The port

### Build branches (the 64-bit player build)

| Site | Function | Key |
|---|---|---|
| `FIXED_BUILD` K1 | `hud_frame` | `[Fixes]`-less compile-time fix K1 HotButtonHighlight: cleared when the timer has elapsed |
| `FIXED_BUILD` InteractRange | `hud_interact_nearest` | `[Game] InteractRange` (`exp_interact_range`, read by name) |
| `FIXED_BUILD` widescreen | the drawing functions | `experimental/ui_shift.h` (the glue includes it last too, so the shims reach `ui_gr_rect`, `ui_gr_string`, `ui_gr_bitmap_stretched`, `gr::ui_set_clip`, `ui_gr_get_clip`, `ui_gr_screen_width / _height`, and with them the screen trace's draw hook) |
| `MODERN_BUILD` x10 | `hud_confirm_level_exit` 3, `hud_key_save` 1, `quicksave` 2, `hud_draw_camera_mode` 3, `draw_game_over` 1 | a translated text used as a `sprintf` format goes through `"%s"` |

No `EXPERIMENTAL_BUILD` site in the unit.

### Function ledger

Check mode (`--rust-check`): the outermost call; compared calls run the Rust on a snapshot (the unit's .bss: the 62
records, the portrait records, the four timers, the drag state, the mouse modes, the anim times; `hud_target_mode`;
`world_hover_portrait_character`, `world_pick_portrait_clicked`, `world_hover_object`, `world_interact_kind`,
`world_interact_object`; `level_exit_trigger`, `game_frozen`; the tooltip's globals `ui_tooltip_*`), write the
snapshot back, run the C++, compare. No function of the unit draws a random number. The callees of the compared paths
were read (2026-12-17) and write nothing outside the snapshot, with one idempotent exception: `Character::get_current_move` calls `move_playing`, which sets `cur_anim = -1` when the move has finished; the second run (the C++) then returns NULL by the shorter path and leaves the same state, so `hud_death_timer_frame` stays compared. Read: `point_in_rect`, `mouse_was_pressed` / `mouse_is_down`
(read the press counts, no consume), `interface_input_ready`, `game_is_paused`, `living_from_handle`,
`player_from_handle`, `ai_state::is_mode / get_mode / is_combat_e_or_sneak_attack`, `character_is_locally_controlled`,
`Character::get_max_stat` (with `equip_bonus`) / `get_current_move` (with `move_playing`) / `get_display_name` (the name into the caller's buffer),
`savegame::hot_button_get`, `item_obj::is_in_view` (with `gr_cull_sphere`), `lobj_get_bbox`, `gr_cull_bounding_box`, `door_in_use_range`
(`floor_point()` is a plain accessor), `color_pulse_scale`, `ui_apply_pulse_rgb`, `gr_get_string_size`,
`ui_gr_screen_width / _height`, `ui_choice_popup_is_active`; `ui_tooltip_set` writes only the tooltip globals (in the
snapshot); the GameTimer members write their own dword (in the snapshot) and read the game-time ticker, which is fixed
within a frame.

Widgets: the HUD has no VSDK widgets (its buttons are plain records); none called.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| hud_load_bitmaps | 0x40cc10 | trace-only (bm_load, progress) | (a); (b) |
| hud_init | 0x40cef0 | trace-only (statscreen_refresh_anim) | (a); (b) |
| hud_leave | folded | compared | (a); (b) |
| hud_frame | 0x40cf40 | trace-only (mixed: tutorial, level exit, keys; its callees are compared as outermost calls) | (a); (b) |
| hud_update_portraits | 0x40d160 | compared unless a portrait bitmap would load | (a); (b) |
| hud_portrait_set_state | 0x40d4d0 | compared | (a); (b) |
| hud_update_anim_time | 0x40d540 | compared | (a); (b) |
| hud_update_combat_buttons | 0x40d5d0 | compared | (a); (b) |
| hud_confirm_level_exit | 0x40d640 | compared when it returns before a message box | (a); (b) |
| hud_level_exit_step_back_thunk | 0x40d840 | trace-only | (b) |
| hud_level_exit_step_back | 0x40d850 | trace-only (moves the leader) | (b) |
| hud_confirm_level_exit_cb | 0x40d910 | trace-only | (b) |
| hud_handle_keys | 0x40d930 | compared with a key it does not handle and no middle click | (a); (b) |
| hud_key_save | 0x40e0d0 | trace-only (screen 8 or a message box) | (b) |
| hud_select_party_member | 0x40e1f0 | compared when it would return early | (a); (b) |
| hud_key_playmenu | 0x40e250 | trace-only | (a); (b) |
| hud_key_help | 0x40e260 | trace-only | (a) ui_screens-menus; (b) |
| hud_key_pause | 0x40e270 | trace-only | (a); (b) |
| hud_toggle_solo_mode | 0x40e300 | trace-only | (a); (b) |
| hud_key_h_cb | 0x40e380 | compared with a button other than 0 | (b) |
| hud_key_automap | 0x40e390 | trace-only | (a); (b) |
| hud_toggle_combat_mode | 0x40e3c0 | trace-only | (a); (b) |
| hud_key_status | 0x40e3e0 | trace-only | (a); (b) |
| hud_key_spells | 0x40e3f0 | trace-only | (a); (b) |
| hud_key_journal | 0x40e420 | trace-only | (a); (b) |
| hud_key_inventory | 0x40e430 | trace-only | (a); (b) |
| hud_key_skills | 0x40e450 | trace-only | (a); (b) |
| hud_interact_nearest | 0x40e480 | compared | (a); (b) |
| quickload | 0x40e740 | trace-only (loads) | (a) writer-hud-keys; (b) |
| quicksave | 0x40e7c0 | trace-only (writes a save) | (a) writer-hud-keys; (b) |
| hud_key_camera | 0x40e980 | trace-only (camera) | (a); (b) |
| hud_use_hot_button | 0x40e9d0 | trace-only | (a) hud-hotbutton; (b) |
| hud_draw_tooltips | 0x40eb30 | compared | (a); (b) |
| hud_update_buttons | 0x40ee20 | compared unless a release would act | (a); (b) |
| hud_button_action | 0x40eeb0 | compared with a button that is no case | (a); (b) |
| hud_portraits_handle_click | 0x40f120 | compared unless a release would act | (a) writer-hud-buttons; (b) |
| hud_portrait_action | 0x40f1b0 | compared with a button that is no case | (a) writer-hud-buttons; (b) |
| hud_hot_buttons_handle_click | 0x40f230 | compared unless a release would use the button | (a) hud-hotbutton; (b) |
| hud_hot_buttons_drag | 0x40f340 | compared while the button is held | (a) writer-skill-rollout; (b) |
| hud_death_timer_frame | 0x40f570 | compared unless it would change the game state | (a); (b) |
| hud_confirm_quit | 0x40f5d0 | compared with no choice popup | (b) (multiplayer) |
| hud_confirm_quit_cb | 0x40f650 | trace-only | (b) (multiplayer) |
| death_popup | 0x40f690 | trace-only | (b) (multiplayer) |
| hud_draw | 0x40f6e0 | trace-only (draws) | (a); (b) |
| hud_portrait_get_color | 0x40f880 | compared | (a); (b) |
| hud_draw_camera_mode | 0x40fa90 | trace-only (draws; also its timer: mixed) | (a); (b) |
| hud_draw_camera_forced_icon | 0x40fc20 | trace-only (draws; also its timer: mixed) | (a); (b) |
| hud_draw_health_bars | 0x40fd40 | trace-only (draws) | (a); (b) |
| hud_draw_animated_icons | 0x40fed0 | trace-only (draws) | (a); (b) |
| hud_draw_hot_buttons | 0x410020 | trace-only (draws) | (a); (b) |
| draw_game_over | 0x4101e0 | trace-only (draws) | (a); (b) |
| mp_draw_loading_status | 0x4102a0 | trace-only (draws) | (a) (the single-player return); (b) |
| hud_get_panel_height | 0x410510 | compared | (a); (b) |
| hud_mouse_in_panel | 0x410520 | compared | (a); (b) |
| hud_drag_icon_begin | 0x410570 | compared | (a) writer-skill-rollout; (b) |
| hud_drag_icon_end | 0x4105d0 | compared | (a); (b) |
| hud_drag_icon_draw | 0x4105e0 | trace-only (draws) | (a); (b) |
| hud_mode_set_5 | 0x4106d0 | compared | (a); (b) |
| hud_party_dead | 0x4106e0 | trace-only | (b) (multiplayer) |
| hud_dead_clear_popups | 0x410730 | compared outside mouse mode 6 | (b) |
| hud_mode_reset | 0x410750 | compared | (b) |

61 ported, 0 left in C++, 0 not ported. 27 compared (16 of them only for the calls that cannot act), 34 trace-only.
Class (a) per reach-r6.md, `R8\reach-update.md` and the round's writer scenarios (writer-hud-buttons,
writer-hud-keys, writer-skill-rollout; Observed by the game agent's coverage build, 2026-12-17); class (b) the rest,
each with a caught mutant; class (c): none.

### Traps

- **Callbacks.** The message boxes get the public names (`hud_level_exit_step_back_thunk`,
  `hud_confirm_level_exit_cb`, `hud_key_h_cb`, `hud_confirm_quit_cb`) through `hud_cb_ptr_*` pointers the glue
  defines `extern "C"` (a namespace-scope const would have internal linkage), so the Rust passes the same pointers as
  the C++.
- **The constant tables** (`hud_camera_mode_pos`, `hud_hp_bar_pos`, ...) are namespace-scope `const`: internal
  linkage. Under `RUST_HUD` the unit declares them `extern` first, so the Rust reads the C++'s data.
- **The portrait record** holds a `Character *` (0x18 bytes in the 64-bit build, not the original's 0x10); the unit
  asserts the layout under `RUST_HUD` and hud.rs mirrors it. The glue and the difftest name it through an asm-labelled
  mirror (the record type is the unit's own).
- **hud_portrait_get_color returns a Color** by value: the Rust returns its four bytes as one dword; the glue copies it
  into a Color. The C++ constructs it with the out-of-line `Color::Color(int, int, int, int)`; the Rust calls the same
  constructor through `hud_cb_color_ctor`, so the difftest's call logs agree.
- **The widescreen wrappers**: the unit's `gr_rect` / `gr_string` / clip / screen size are `experimental/ui_shift.h`
  macros; a shim calling plain `gr_rect` would have drawn unshifted and been invisible to the draw hash. The glue
  includes `ui_shift.h` last.

### The screen state hash (request to the lead)

`modern/screen_trace.cpp` is not this module's: the exact change (the HUD's state in every frame: mouse mode, hover,
hot hover / used, selection, portrait count, camera mode shown, the drag word and rectangle, `hud_target_mode`, the two
anim times' bits, the four timers' validity, the five portrait records' state, species and "has a character", the 62
records) is in `R8\lead\requests.md` (2026-12-17 07:25, "hud"). Without it the HUD's state shows only through its
draws.

### Planted faults (acceptance)

Built with `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --define <D> --out
build/link-exp-clang-x64-<d>` (the glue sets `rs_hud_plant`; the Rust reads it):
- `HUD_PLANT_STATE`: `hud_pause_anim_time` drifts by 0.001 per frame in `rs_hud_update_anim_time` (state). Seen only by
  the H0 line of the requested hash: the draw record of the pause animation names the bitmap by file (`bm pause.vbm`
  in every frame of the plain traces the game agent took, Observed 2026-12-17), so the draw hash cannot see the frame.
  **Depends on the lead applying the H0 request.**
- `HUD_PLANT_DRAW`: button 0 (the bar, `Main-HUD-MPH1024.tga`, drawn in single player: `W 1 kind stretched args
  0,664,...` in the plain traces, Observed) drawn one pixel to the right in `rs_hud_draw` only (the draw hash; the state
  hash unchanged).

## Results (Observed, 2026-12-17)

- `cargo test --release` (src/rust/pathfinding): 188 passed (6 of them hud.rs's).
- Difftest `node tools/rust-hud-difftest.mjs`: 610,000 cases (10,000 per function), **0 differences**. Two crashes on
  the way were the test's own world (a NULL `mp_local_player` in mouse mode 6 / `hud_confirm_quit`, which the C++
  dereferences without a test; multiplayer only): the test now keeps the pointer set there.
- `--mutate all` (08:33, after the last change to the test world and the mutant table): **61 of 61 caught**, exit 0; the
  weakest: `hud_hot_buttons_handle_click` 1, `hud_button_action` 4, `hud_handle_keys` 8 differences in 1,000 calls; most
  100 to 1,000.
- Strict sweep `VC6_STRICT=1 node tools/vc6-sweep.mjs --only new_hud --check src/decomp/vc6-matches.txt`: 57 match,
  3 differ, 0 lost.
- Builds (x64 experimental clang): `--rust`, `--rust-check`, plain, `--rust --define HUD_PLANT_STATE`
  (build/link-exp-clang-x64-hudps), `--rust --define HUD_PLANT_DRAW` (build/link-exp-clang-x64-hudpd): unresolved 0;
  multiply defined 0; a `.addr` beside each exe. VC6 `--config fixed`: unresolved 0; multiply defined 0 (08:34). No `SETTLE_UNINIT` build: no settle site was added.
- Scenario `tools/repro/hud-hotbutton.txt`: ran twice on plain identically (game agent, 07:20); reaches
  `hud_use_hot_button`, `hud_hot_buttons_handle_click`, `hud_hot_buttons_drag`, `hud_drag_icon_begin`.
- Acceptance runs and dual calls: requested (`R8\game\requests.md`, `R8\dual\requests.md`); the HUD's acceptance
  runs go last by design. Their results are not in these notes.

## For the lead

- Run `node tools/rust-hud-difftest.mjs` and `--mutate all` (build lock); the acceptance as requested in
  `R8\game\requests.md` (writer-hud-buttons, writer-hud-keys, ui_screens-menus, hud-hotbutton; plain / settled
  against `--rust`, `--rust-check` with no `differs` line, the two planted faults).
- Apply the screen-trace request (`R8\lead\requests.md`, hud, H0 / P0 / B0) before the acceptance; without it the
  state fault cannot be caught and the HUD's state is seen only through its draws.
- `docs/tools.md` (not edited): the difftest `tools/rust-hud-difftest.mjs` (with `HUD_DT_TRACE=1` and a third
  argument, the first case, for debugging), the scenario `tools/repro/hud-hotbutton.txt`, the defines
  `HUD_PLANT_STATE` / `HUD_PLANT_DRAW`.
- The 64-bit float order of `hud_interact_nearest`'s distances (pre-port check, step 2): one more 64-bit rounding spot,
  no fix.
- `hud` cannot be `--retire`d: its data (the button tables, records, timers) stays in the C++ unit.
- Shared edits made by this module: none outside its slot, apart from the unit's rename windows and the `RUST_HUD`
  block (extern declarations of the constant tables, layout asserts) in `game/new_hud.cpp`.
