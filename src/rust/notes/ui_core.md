# ui_core: round 8 notes (2026-12-17)

Module `ui_core` of round 8 (`round8-plan.md`, lane 2, "interface core"; the brief `R8\brief.md`): the interface core
in Rust, for the 64-bit player build.

Files: `src/rust/pathfinding/src/ui_core.rs` (the Rust), `src/decomp/modern/rust_ui_core.cpp` (the glue),
`src/decomp/include/engine/rust/ui_core_rust.h` (declarations, slots), the rename windows in
`game/unnamed_interface_0x411270.cpp` and `game/unnamed_icam_0x410760.cpp`, `tools/rust-ui_core-difftest.mjs` with
`src/rust/pathfinding/src/ui_core/difftest.cpp` and `difftest_root.rs`, the scenario `tools/repro/ui_core-options.txt`.

## The units

| Unit | Sum.exe | Functions (clang) | What |
|---|---|---|---|
| `game/unnamed_interface_0x411270.cpp` | 0x411270-0x414d20 | 69 (+ 25 static initialisers) | the screen switch (`interface_set_screen`, every screen's init / leave / frame / draw / panel dispatch), the 3D view clip, the status screen's model copy, party cycling, the panel frame and text box, the choice popup, the message box, the tooltip, the HUD message lines, the UI model lights, the cutscene loading bar, the pulse colours, `show_ui` |
| `game/unnamed_icam_0x410760.cpp` | 0x410760-0x410ce6 | 3 | the UI model camera tables (`bs_cameras.tbl`, `inv_cameras.tbl`, `status_cameras.tbl`) |

Code lines (non-blank, not a `//` comment or preprocessor line, data tables included): 1,578 + 106 = 1,684 in the C++
units (Observed, 2026-12-17); 1,854 in `ui_core.rs`, 916 in the glue.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76 merged, Sum.exe and hybrid-addrs.txt copied) | 06:51 |
| End of the pre-port check (4 non-matching functions read against the disassembly; no C++ fix) | 06:58 |
| Rust written (71 functions), `cargo check` of the game library clean | 07:05 |
| Header, rename windows, glue (shims, --rust forwarders, check mode) compiled | 07:12 |
| Difftest written; first run (the test world hung: a player outside the party circle) | 07:17 / 07:43 |
| Difftest 710,000 cases, 0 differences; mutants 67 of 71 caught at once | 07:57 / 08:05 |
| --rust and --rust-check linked; the four weak mutants caught after stronger inputs | 08:04, 08:09 / 08:10 |
| Exes in both test folders; acceptance requested (last, as every-frame units) | 08:14 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** 72 compiled functions; 68 byte-match Sum.exe
(`src/decomp/vc6-matches.txt`). The four that do not, all tagged `likely`:

| Function | Address | Why it differs (the C++ comment) | Read against the disassembly |
|---|---|---|---|
| interface_init_global | 0x4116c0 | the resolution switch lowered as range tests, block placement | same values: `ui_scale = screen_w / base_w` (x87, fdiv by the float in memory), `ui_scale_640 = screen_w * 0.0015625f`, the clip height `(int)(h * 0.875f + 0.5f)` through `_ftol`; the store order of status_character / interface_cur_screen; the 11 set-up calls and 7 bm_loads in the same order. No difference. |
| ui_choice_popup_show | 0x4136a0 | the clamps' block layout | the count re-read after each choice store (0x41370c), `values` stored only with flag 4, `enabled` after the w / h zeros, the max of the widths (`jle` keeps the larger), the title gap added when `title` is non-NULL (not on its length), the clamps `x < lim ? x : lim` and `(sw - w) / 2` (cdq / sub / sar). No difference. |
| ui_choice_popup_draw | 0x413c70 | the choice pointer's set-up and popup_x's load order | the title x from flag 1, rows from flag 2, the hover test before the enabled test, `y += gap + h` after the title. No difference. |
| ui_message_box_show | 0x413e40 | register allocation, clamp layout | strncpy 0x20 / 0xff / 0x1f with the terminators, the count re-read after each label, the pause on `flags & 1 && game_flags & 1`, the side-panel switch: jump table 0x413ffc with byte table 0x414004 (screens 3, 5, 6, 19 close, the rest fall through), sound 0x27 on `game_flags & 0x200`. No difference. |

**Step 2.** The byte-matching functions have the same constants, compares, branches, call targets and x87 order by
construction. The float expressions of the unit and their 64-bit forms (the Rust follows the clang build, not the
x87): the message fade `remaining * 0.00025f` stored to a float alpha, then `(ubyte)(a * alpha + 0.5f)`; the message
box button x `(int)((float)(i + 1) / (count + 1) * size + 0.5f)` (the cast rounds to float, the rest in double); the
pulse `(sinf(t * pi) + 1) * 0.5` with sinf the CRT's; the loading bar `(float)progress / total` stored to a float;
`ui_3d_begin`'s light values `range * (1.0f / 256.0f)` and `r * (1.0f / 255.0f)` (the constant quotient is folded in
double under `-ffp-eval-method=double`, rust-port.md "Traps found"); the icam angles `(z + 180) * 0.017453f`; the
leader marker `phase - frametime * 90`. All checked by the difftest against the clang-compiled C++.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- `ui_message_box_draw` copies each wrapped line into a 64-byte stack buffer (`strncpy(line, text + off, len)`,
  `line[len] = 0`) without a limit: a line of more than 63 bytes overflows it (the wrap width is 280 to 448 pixels of
  a 255-byte text). The Rust draws from a 272-byte buffer and counts such a line (event `message box line > 63
  bytes`, in the report). Never written: the C++'s overflow cannot be reproduced; the difftest keeps lines at 63
  bytes at most.
- `ui_3d_begin` stores one light handle per light of `inv-lights1.vfx` into `ui_3d_lights[10]` with no limit. The
  Rust writes through the same raw pointer (so it writes where the 64-bit C++ writes) and counts a store past 10
  (event `model lights > 10`).
- `interface_refresh_cur_screen` and `interface_set_screen`'s character pick read `screen_refresh_table[screen]` and
  the screen switches with no range test beyond the switch's own; the Rust's switches have the same cases and
  `screen_refresh_table` is read through a raw pointer at the same index.
- `ui_choice_popup_show` takes the values and enabled arrays as `int` (the signature as declared, D103): the callers
  cast pointers to int. The 64-bit exe is linked at 0x400000 and not large-address aware (tools/link-build.mjs), so the
  int to pointer conversion (sign extension) gives the pointer back; the Rust does the same conversion.
- `statscreen_set_reduced_textures` reads `status_character` without a test (its callers test it); the Rust reads it
  through the same shims, also without a test.
- No never-written read was found: every local is written before it is read on every path (the gr_get_string_size
  and gr_get_clip outputs, the clamp temporaries). **No settle site** (no `SETTLE_UNINIT` change).

**Step 4 (dual calls against the original): requested for two, struck for the rest** (`R8\dual\requests.md`):
`ui_choice_popup_show` (writes only the popup object; safe twice; saves of writer-inv-more / writer-status-more) and
`ui_message_box_show` (frames with no side panel open; the pause and sound run twice). Struck: `interface_init_global`
(runs once at GameInit and loads bitmaps and tables) and `ui_choice_popup_draw` (a draw: checked by the draw hash and
GrTrace); the 68 byte-matching functions (a dual call can only show what the byte match proves).

**The scope ledger.** reach-r6.md lists no function of the two units as "no caller in the source", "multiplayer only"
or "script editor only"; `cmd_show_ui` is called only through its console command object (`ccmd_show_ui`), a real
caller: ported. So every function is ported except `new_icam_load` (left in C++, below). Multiplayer branches inside
ported functions (interface_frame's chat and elevator, party_cycle's owner loop, interface_set_screen's local player,
ui_message_box_show's player stop) are ported with their functions.

## The port

### How the Rust reaches the rest of the game

- **Data stays C++'s.** Every global of the units (the colours, the timers, the popup and message box objects, the
  tooltip, the tables) is read and written by its plain name; `ChoicePopup` and `MessageBox` mirror the unit's two
  state structs (`#[repr(C)]`, size and offset asserts on both sides), `IcamData` the icam table. `camera_fov` is a
  field of `game_camera` (a macro in camera.h), so it goes through a shim. `ui_message_box_paused` (FIXED_BUILD G170)
  is `static` in the unit; under `RUST_UI_CORE` only it is a plain global.
- **The shims** (`ui_core_cb_*`, about 130): characters, players and lights by field-reading shims (the 64-bit
  layouts with PTR32 fields stay the C++'s business), the timers' methods, the renderer. The glue includes
  `experimental/ui_shift.h` last, as the unit does, so `gr_string`, `gr_rect`, `gr_line`, `gr_get_clip`, `set_clip`,
  `gr_screen_width / height` and `gr_bitmap_stretched` are the widescreen wrappers in exactly the places the unit's
  are; `interface_set_view_clip`'s raw clip and 3D-view sizes (`exp_ws_view_width / height`, `exp_ws_panel_width`)
  are shims written above that include.
- **The screens.** The switches over the 23 screens (frame, draw, mouse-in-panel, leave, init) and the two set-up
  lists are the Rust's; the glue turns a screen number (or a list index) into its one call
  (`ui_core_cb_screen_frame` etc.). The init arguments are read by the Rust (`*(bool *)arg` as a byte,
  `*(container **)arg` as a pointer) and passed on.
- **Widgets:** none in these units (the screens own theirs).
- **The empty set-up functions** (`empty_function`, folded) that the C++ calls in `interface_init_global` and
  `interface_load_all` are not called by the Rust (they do nothing).

### Build branches (the 64-bit player build's)

| Site | Function | Key |
|---|---|---|
| clip height from the real screen | interface_init_global | FIXED_BUILD widescreen (InterfaceScale) |
| side panels' raw cursor around the screen frame | interface_frame | FIXED_BUILD widescreen (`exp_ws_side_panel_begin(true)`) |
| side panels stay left around the screen draw | interface_draw | FIXED_BUILD widescreen (`exp_ws_side_panel_begin(false)`) |
| the 3D view's real size and side-panel widths, unshifted clip | interface_set_view_clip | FIXED_BUILD widescreen / InterfaceScale |
| rows below the title gap | ui_choice_popup_hit_test | FIXED_BUILD K170 PopupRowOffset |
| the box notes whether its pause took effect | ui_message_box_show | FIXED_BUILD G170 MessageBoxPause |
| unpause only when the box's own pause took effect | ClearFrameFlag5bd504 | part of G170 |
| every 2D draw, clip and screen size through the widescreen wrappers | (ui_shift.h, the whole unit) | FIXED_BUILD widescreen |

The plan's count of 17 is a grep of `FIXED_BUILD` lines (Inferred). By `#ifdef` (Observed, 2026-12-17): 11 blocks in
the interface unit (init_global 1, interface_frame 2, interface_draw 2, the two macro blocks around
interface_set_view_clip, K170 1, G170 3: the static flag, show, clear) and the two FIXED_BUILD-only includes
(`experimental.h`, `ui_shift.h`); the icam unit has none. All are in the table above.
None has a runtime `[Fixes]` switch in the unit (unconditional under FIXED_BUILD). No `MODERN_BUILD` or
`EXPERIMENTAL_BUILD` site in the two units.

### Function ledger

Check mode (`--rust-check`): compared = the Rust first on a snapshot of the units' state (the popup and message box
objects, flags, mouse modes, callback, the G170 flag, the tooltip, the three timers, the HUD texts, the pulse, the
pick overrides, the input lock, the model lights pointer, the screen, status_character, hud_target_mode, and the
caller's out-arguments), the snapshot written back, the C++, results and bytes compared, the C++'s kept; outermost
call only. During the Rust side `game_play_sound`, `game_pause`, `game_unpause` and `hud_drag_icon_begin` are dry
(recorded, not made: registry.md's device); the C++ side makes them. "pure": results only (nothing written). The
timers are compared too: both GameTimer and RealtimeTimer read a per-frame ticker (`Timestamp_ticker`,
`Timestamp_realtime_ticker`, vsdk/timestamp.cpp), not the clock. No function draws a random number.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| new_icam_load | 0x410760 | left in C++ (a TextFile local with a destructor) | - |
| new_icam_find | 0x410af0 | compared (pure) | (a); (b) |
| new_icam_get | 0x410b70 | compared (+ orient, pos) | (a); (b) |
| interface_init_global | 0x4116c0 | trace-only (bitmaps, tables, the 3D setup) | (a) load; (b) |
| interface_reset_state | 0x4118c0 | trace-only (party inventory, unpause) | (a) load; (b) |
| interface_load_all | 0x4118e0 | trace-only (every screen's bitmaps) | (a); (b) |
| interface_frame | 0x4119a0 | trace-only (the screens) | (a); (b) |
| ui_tooltip_hide_on_mouse_activity | 0x411be0 | compared | (a); (b) |
| interface_draw | 0x411cd0 | trace-only (draws) | (a); (b) |
| ui_tooltip_draw | 0x411ea0 | trace-only (draws) | (a); (b) |
| hud_draw_message | 0x411f80 | trace-only (draws) | (a); (b) |
| hud_draw_chain_message | 0x4120d0 | trace-only (draws) | (a); (b) |
| interface_pulse_update | 0x4121d0 | compared | (a); (b) |
| interface_set_view_clip | 0x412220 | trace-only (the renderer's clip, camera_fov) | (a); (b) |
| ui_load_model_lights | 0x4123c0 | trace-only (vfx load / free) | (a); (b) |
| ui_model_lights_reset | 0x4123f0 | compared | (a); (b) |
| ui_3d_begin | 0x412400 | trace-only (lights) | (a); (b) |
| ui_3d_end | 0x4125a0 | trace-only (lights) | (a); (b) |
| interface_get_screen | 0x412610 | compared (pure) | (a); (b) |
| interface_set_screen | 0x412620 | trace-only (the screens) | (a); (b) |
| interface_screen_is_fullscreen | 0x412ab0 | compared (pure) | (a); (b) |
| interface_mouse_over_panel | 0x412af0 | compared (pure: the panel tests are point tests) | (a); (b) |
| interface_refresh_cur_screen | 0x412db0 | trace-only (the screens' refresh) | (a); (b) |
| statscreen_set_reduced_textures | 0x412dd0 | trace-only (bmpman) | (b) only: needs texture quality 0 (summoner.cfg) |
| statscreen_refresh_anim | 0x412e50 | trace-only (instances, animations) | (a); (b) |
| statscreen_clone_instance | 0x412f20 | trace-only (the instance copy) | (a); (b) |
| statscreen_restore_instance | 0x4131c0 | trace-only | (a); (b) |
| party_find_next_member | 0x413200 | compared (pure) | (a) writer-inv-basic, writer-status-pages; (b) |
| party_find_prev_member | 0x413290 | compared (pure) | (a) writer-inv-basic, writer-status-pages, -points; (b) |
| statscreen_show_next_member | 0x413320 | trace-only | (a) writer-inv-basic, writer-status-pages; (b) |
| statscreen_show_prev_member | 0x413340 | trace-only | (a) writer-inv-basic, writer-status-pages, -points; (b) |
| party_cycle | 0x413360 | trace-only (party_select_member) | (a) writer-hud-keys, writer-skill-rollout, writer-spell-assign; (b) |
| point_in_rect | 0x413460 | compared (pure; 45 million calls in reach-r6's runs, no snapshot) | (a); (b) |
| ui_get_scale | 0x4134a0 | compared (pure) | (a); (b) |
| ui_draw_panel_frame | 0x4134b0 | trace-only (draws) | (a) writer-inv-more, writer-status-more; (b) |
| ui_draw_text_box | 0x4135a0 | trace-only (draws) | (a); (b) |
| ui_choice_popup_show | 0x4136a0 | compared | (a) writer-inv-more, writer-status-more; (b) |
| ClearFrameFlag5bd77c | 0x4138a0 | compared | (a); (b) |
| ui_choice_popup_frame | 0x4138b0 | compared (dry sounds, drag icon) | (a) writer-inv-more, writer-status-more; (b) |
| ui_choice_popup_handle_click | 0x413900 | compared (dry sound) | (a) writer-inv-more, writer-status-more; (b) |
| ui_choice_popup_hit_test | 0x413970 | compared (pure) | (a) writer-inv-more, writer-status-more; (b) |
| ui_choice_popup_update_buttons | 0x413a90 | compared (dry sounds, drag icon) | (a) writer-inv-more; (b) |
| ui_choice_popup_wait_release | 0x413c50 | compared | (b) only: after a popup entry dragged to the hot buttons (flag 4: the skills / spells popups); no scenario does it yet |
| ui_choice_popup_draw | 0x413c70 | trace-only (draws) | (a) writer-inv-more, writer-status-more; (b) |
| ui_choice_popup_is_active | 0x413e20 | compared (pure) | (b) only (callers hud_confirm_quit and options_update_buttons; ui_core-options may reach the second) |
| ui_message_box_show | 0x413e40 | compared (dry pause, sound) unless a side panel (3, 5, 6, 19) is open or a multiplayer game runs | (a); (b) |
| ClearFrameFlag5bd504 | 0x414020 | compared (dry unpause) | (a); (b) |
| ui_message_box_frame | 0x414050 | compared unless the callback would run | (a); (b) |
| ui_message_box_handle_click | 0x4140a0 | compared (dry sound) | (a); (b) |
| ui_message_box_hit_test | 0x414110 | compared (pure) | (a); (b) |
| ui_message_box_update_buttons | 0x414200 | compared (dry sound) | (a); (b) |
| ui_message_box_draw | 0x414270 | trace-only (draws) | (a); (b) |
| ui_message_box_is_active | 0x4144d0 | compared (pure) | (a); (b) |
| ui_bitmap_scaled | 0x4144f0 | trace-only (draws) | (a); (b) |
| ui_clear_pick_overrides | 0x414560 | compared | (a); (b) |
| ui_get_pick_screen_override | 0x414580 | compared (+ x, y) | (a); (b) |
| ui_get_pick_world_override | 0x4145b0 | compared (+ pos) | (a); (b) |
| game_draw_leader_marker | 0x4145e0 | trace-only (mixed: the phase and the ground decal; a draw) | (a); (b) |
| ui_input_lock | 0x4146a0 | compared | (a); (b) |
| ui_input_unlock | 0x4146b0 | compared | (a); (b) |
| options_draw_version | 0x4146c0 | trace-only (draws) | (a) ui_core-options (RAN twice identical, 07:27); (b) |
| ui_tooltip_set | 0x414750 | compared | (a); (b) |
| interface_start_input_delay | 0x4148c0 | compared | (a); (b) |
| interface_input_ready | 0x4148e0 | compared (pure; 31 million calls in reach-r6's runs, no snapshot) | (a); (b) |
| cutscene_draw_loading | 0x414900 | trace-only (mixed: the progress and the bar; a draw and gr_flip) | (a); (b) |
| cutscene_begin_loading | 0x4149d0 | trace-only (gr_clear, gr_flip) | (a); (b) |
| cutscene_loading_finish | 0x414a10 | trace-only | (a); (b) |
| hud_show_message | 0x414a20 | compared | (a); (b) |
| hud_show_chain_message | 0x414a80 | compared | (a); (b) |
| color_pulse_scale | 0x414ae0 | compared (+ r, g, b) | (a); (b) |
| ui_apply_pulse_rgb | 0x414bb0 | compared (+ r, g, b) | (a); (b) |
| cmd_show_ui | 0x414cb0 | trace-only (the console) | (b) only: the `show_ui` console command; no scenario types it |

Counts: 72 functions; **71 ported** (39 compared, some only for the calls that cannot act; 32 trace-only); **1 left
in C++** (`new_icam_load`); 0 not ported. The 25 static initialisers of the interface unit (17 colours, 3 timers,
`ui_character_instance`'s constructor and destructor registration, the empty vector3 initialiser, `ccmd_show_ui`) stay
C++ (constructors). Coverage (Observed in reach-r6.md and the round-8 queue results `R8\scen-queue\*.result`, 2026-12-17):
class (a) **67** of 71 (reach-r6.md's 54 reached, the 12 the writer scenarios reach, options_draw_version by
ui_core-options: 321 calls on the coverage build), each also with a caught mutant; class (b) only, 4:
statscreen_set_reduced_textures, ui_choice_popup_wait_release, ui_choice_popup_is_active, cmd_show_ui. Class (c):
none. Class (a) still needs the lead's plain vs --rust runs (the acceptance request).

### Traps

- **camera_fov is a macro** (`game_camera.fov`): a Rust `extern static camera_fov` would not link; it is a shim pair.
- **ui_shift.h in the glue.** The unit includes it last, so its 2D calls are the widescreen wrappers; the glue
  includes it after the three raw shims of `interface_set_view_clip` (whose FIXED_BUILD block maps the same names to
  `exp_ws_view_*` and the raw `gr::set_clip`). A shim calling `gr_string` before that include would draw unshifted
  and be invisible to the draw hash (ui_screens.md's trap).
- **The int-cast pointers** of `ui_choice_popup_show` need the exe below 2 GB: the difftest is linked like the game
  (0x400000, not large-address aware) and refuses to run otherwise.
- **The empty set-up calls**: the difftest's `empty_function` stand-in does not log (the Rust skips the calls).
- **Argument order.** clang evaluates call arguments left to right: `gr::set_clip(0, 0, gr_screen_width(),
  (int)(exp_ws_real_screen_height() * 0.875f + 0.5f))` asks for the width first. The first Rust version computed the
  height first; the difftest's call log caught it (interface_init_global).
- **A const in an `extern "C" { }` block is still internal**: `ui_core_sizeof_character_instance` needed an
  `extern` declaration, or the Rust's memset of `ui_character_instance` (interface_reset_state) linked to nothing
  (the difftest's stub list showed it).

## Results (Observed, 2026-12-17)

| Check | Result |
|---|---|
| `cargo test --release` | 186 passed (4 ui_core) |
| `node tools/rust-ui_core-difftest.mjs` (710,000 cases, 10,000 per function) | **0 differences**; 21 stubs (constructors, destructors, new_icam_load's TextFile, data the test writes); events 0 |
| `--mutate all` (21,300 cases each) | 67 of 71 caught at once; the four not caught (interface_frame, point_in_rect, ui_message_box_frame, ui_message_box_hit_test) were inputs too random to reach the mutated case: the test now puts the mouse on button and rectangle edges with fixed font metrics and the world map level often; caught at 71,000 cases. Final run on the committed tree (08:22, the tool's default now 71,000 cases a mutant): **71 of 71 caught** |
| x64 experimental `--rust`, `--rust-check` | unresolved 0, multiply defined 0 (link.txt: no undefined or duplicate symbol; 08:04, 08:09) |
| Planted-fault exes (`--rust --define UI_CORE_PLANT_STATE` / `_DRAW`) | 259 units, unresolved 0; multiply defined 0 (08:17, 08:23) |
| Strict sweep of the two units (`VC6_STRICT=1 ... --only ...`) | 68 match, 4 differ (the same four), **0 lost** (08:29) |
| VC6 `--config fixed`; plain x64 experimental | unresolved 0; multiply defined 0 (08:29, 08:30) |
| Exes for the acceptance | `R8\ui_core\exes\` (Sum-uicore-rust, -check, -pstate, -pdraw, each with .addr); removed from the test folders |
| Acceptance (screen trace, GrTrace, state trace; check mode in the game) | requested from the game agent, last (R8\game\requests.md) |

Difftest design: the test world has 6 fake characters, 5 players in a party circle, the living list, 3 character
instances with their mesh chain, 6 lights in a circular or open list, the icam table; every stand-in logs its call and
answers from a hash, so the order of calls is compared, including every renderer call and its arguments (strings by
content, colours by identity and bytes). The world (the units' state, the fake objects, the light and camera globals,
the out-arguments) is compared after each side.

## Planted faults

`rs_ui_core_plant` (a Rust static, 0 normally) is set by the glue at the first frame only in builds made with
`--define UI_CORE_PLANT_STATE` (bit 0: every tooltip placed one pixel right in `rs_ui_core_ui_tooltip_set`)
or `--define UI_CORE_PLANT_DRAW` (bit 1: the message box title drawn one pixel right in `rs_ui_core_ui_message_box_draw`).
Build: `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --define UI_CORE_PLANT_STATE --out build/ui_core-plant-state`
(and `..._DRAW --out build/ui_core-plant-draw`). The state fault is seen by the screen trace's U0 part (the lead's
extension, below); the draw fault by the draw hash only (ui_screens-menus: the New and Quit boxes); the state fault on writer-status-pages (the skill tooltips).

## For the lead

- **Shared change requested:** the interface core's state in `modern/screen_trace.cpp` (every frame: the choice popup's
  contents, the tooltip, the HUD message lines by validity and text, the loading
  bar (not the pulse or the leader marker phase: they accumulate from process start, main-menu frames included), the UI light count, status_character by handle): the exact code is `R8\ui_core\screen_trace-request.txt`.
- Run `node tools/rust-ui_core-difftest.mjs` and `--mutate all` (build lock); the acceptance runs of
  R8\game\requests.md (ui_core line) after the other lanes; with the planted-fault exes.
- C++ edits: only the rename windows in the two units and `ui_message_box_paused` not static, all under
  `RUST_UI_CORE`; no settle site; no D number.
- Not ported: `new_icam_load` (TextFile local with a destructor) and the 25 static initialisers.
