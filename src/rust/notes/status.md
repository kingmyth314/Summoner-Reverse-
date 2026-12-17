# status: round 8 notes (2026-12-17)

Module `status` of round 8 (`round8-plan.md`, lane 7): the status screen (screen 2, the Character screen:
`game/new_status.cpp`, Sum.exe 0x42b1c0-0x42e62e) in Rust.

Files: `src/rust/pathfinding/src/status.rs` (the Rust), `src/decomp/modern/rust_status.cpp` (the glue),
`src/decomp/include/engine/rust/status_rust.h` (layout asserts, declarations), the rename windows, extern declarations
and the settle site in `game/new_status.cpp` (all under `RUST_STATUS`, the settle site also under `SETTLE_UNINIT`),
`tools/rust-status-difftest.mjs` with `src/rust/pathfinding/src/status/difftest.cpp` and `difftest_root.rs`, the
scenarios `tools/repro/status-scroll.txt`, `status-scroll-v2.txt` and `status-next-yes.txt`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76, briefs read) | 06:51 |
| End of the pre-port check | 06:55 |
| Rust, glue, header written; first cargo build of the Rust | 07:16 |
| First difftest run; 0 differences in 520,000 cases (after two fixes in the test's world) | 07:18 / 07:20 |
| 52 of 52 mutants caught (one equivalent mutant replaced); port committed (8d2ddb9f) | 07:23 / 07:25 |
| Link builds started (`--rust`, `--rust-check`, settled, plain, VC6 fixed, the strict sweep) | 07:26 |
| `--rust` / `--rust-check` / settled / plain x64 / VC6 fixed linked, each `unresolved 0; multiply defined 0` | 07:33 / 07:49 / 07:56 / 08:09 / 08:16 |
| Acceptance runs by the game agent (7 scenarios, 2 planted faults) | 07:57-08:20 |
| Strict sweep: first run 50 lost (the window trap below); windows moved; rerun 50 match, 1 differ, 0 lost | 08:22 / 08:34 |

The link builds and the acceptance exes predate the window move of 08:30, which moves preprocessor lines only (no
change in any compiled code; the difftest was rerun after it).

Code lines of the unit (non-blank, not a `//` comment or preprocessor line, data tables included): 1,267.

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** The unit has 51 addressed functions, the folded
`status_mouse_in_panel` (`ui_return_true`, 0x4063a0) and the static inline `status_set_bonus_color`. In
`src/decomp/vc6-matches.txt` 50 match and one differs: `status_handle_click` (0x42bb00, `Confidence: likely`).
`tools/vc6-compare.mjs --score` (strict): same size (1,220 bytes), distance 191, first difference at +0x188, `mov edi,
status_num_skills` against the original's `mov ebp, ...`: the register permutation of the skill-row loop the source
comment names (D26902).

**Step 2, reading against the disassembly (Observed).** `status_handle_click` read instruction by instruction against
`node tools/asm.mjs fn 0x42bb00`: the button loop (`test [edi+0x3c], 3`; the pressed index and flag 2 stored before
the flag-1 / flag-2 tests; flag 1 with a press invalidates the timer, flag 2 acts and sets the 500 ms timeout; a lit
button without a press falls through to the thumb test), the thumb test, the row clamp, the second
`gr_get_font_height` (the first result dead), the row loop (`e` taken before `mouse_was_pressed(0)`;
`status_get_skill_points` only after a press; the half width `(w + 1.0f) * 0.5f` through `_ftol`), the right-click
chain popup (`is_chain` byte), the tooltip, the key table (byte table 0x42bf90 over key - 1: Esc and R close, Q needs
`game_flags & 1`, I, B needs the owner character) and the wheel tail. No behavioural difference. Every other function
byte-matches, so its constants, branches, call targets and x87 order are the original's by construction. The float
expressions of the 64-bit build (in double, `-ffp-eval-method=double`) are reproduced in the Rust and checked by the
difftest against clang's own compile of the C++: the scaled sizes (`+ 0.5f`; the thumb tile without it), `base *
0.1f + 0.5f`, `value * 10.0f + 0.5f`, the thumb position and height, the drag position, `(w + 1.0f) * 0.5f`, the skill
cap, the XP / HP / AP fractions (`(float)` casts round to f32 first; 0/0 and x/0 give NaN / inf, and `cvtt` gives
0x80000000 as cvttsd2si does), speed, protection, the resistances and the magic bonus (`0.02f` widened), the pulse
colour lerp.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- **Settle site (new, counted: 1 site, two locals):** `status_draw_model` passes `cam_orient` and `cam_pos` to
  `ui_3d_begin` and the render after `new_icam_get`, which returns without storing when the character's name is not in
  `status_cameras.tbl` (`game/unnamed_icam_0x410760.cpp`). The original then renders with the stack's old contents.
  Zeroed in the C++ under `#if defined(RUST_STATUS) || defined(SETTLE_UNINIT)` and in the Rust. Whether any status
  character is missing from the table is Unknown (the table is a game file).
- `gr_light_desc`'s constructor leaves `+0x0c` and the tint alone; `character_instance::render` writes the tint before
  any read (`vsdk/unnamed_ca_render_0x520420.cpp`), and nothing reads `+0x0c` (grep, 2026-12-17). Not a settle site;
  the Rust constructs the record through the glue (the C++ constructor) on zeroed memory.
- `status_draw_scrollbar` divides by `status_thumb_bm_h` (a loaded bitmap's height times the scale): 0 would crash the
  C++. The Rust draws no tiles and counts the event (`RS_STATUS_EV_SCROLL_DIV0`, reported as "scrollbar tile height 0");
  never expected.
- No NULL test of `status_character` in `status_apply_skill_points`, `status_get_skill_points` (past the latch), the
  increment / decrement, the popup frames, the draws and `status_model_view_begin` (multiplayer): the Rust reads it
  through the same shims, also without a test (the difftest keeps it set for those).
- Unbounded indexes kept as raw pointer arithmetic: every layout table `[resolution_index]`, the bitmap names
  `[ui_hires]`, `status_skill_entries[scroll + row]` (rows clamped by the page, not by `status_num_skills`: stale rows
  are read as the C++ reads them), `Character.skill[skill]`, `skill_table[skill]`, `ai_combat_style_names[style]`, and
  `status_buttons[pressed + 1]` in `status_update_buttons` (pressed 20 touches record 21, past the array, in both; the
  difftest leaves pressed 20 out).
- Chain rows write only `is_chain` and `skill`; `status_cancel_skill_points` returns every row's `pending`, the stale
  ones of chain rows included: kept.
- The ten `.rdata` tables (`status_button_defs` ... `status_ai_popup_dy`) are namespace-scope `const` (internal
  linkage): `extern` declarations before them under `RUST_STATUS`. `status_modifier_key_names` (`status_str_ref`, one
  reference) is read by the Rust as four slot pointers; static_asserts in the unit under `RUST_STATUS`.

**Step 4 (dual calls against the original):** requested for `status_handle_click` (the only non-matching function) in
`R8\dual\requests.md` (the status screen open, key 0, no press: the calls that cannot act). Struck for the other 51:
they byte-match, so a dual call can only show what the byte match proves.
**Result (Observed, the game agent's `R8\dual\results.md`, run s5, 07:31):** `status_handle_click` against the original,
pt-08, screen 2 open, key 0, no press: **120 of 120 calls the same**.

**The scope ledger:** every function of the unit is ported. The "never reached" functions of reach-r6.md all have
callers in the running source (status_frame, status_handle_click, status_button_action and the message box
callbacks); none is multiplayer-only or script-editor-only (read in the source, 2026-12-17). The multiplayer branches
inside them (`mp_send_character_skills`, the multiplayer skill filter, the Jekhar offset) are ported as branches.

**Build branches:** none in this unit. new_status.cpp has no `FIXED_BUILD`, `EXPERIMENTAL_BUILD` or `MODERN_BUILD`
site; its only experimental dependency is `experimental/ui_shift.h` (the widescreen wrappers: `gr_string`, `gr_rect`,
`gr_bitmap`, `gr_get_clip`, `gr__set_clip` become `ui_gr_*` under `FIXED_BUILD`). The glue includes the same header
last, so its shims call the same wrappers (and the screen trace's draw hook sees the Rust's draws). `ui_bitmap_scaled`,
`gr_get_string_size`, the colour calls and `gr_setup_3d` are plain in both.

## The port

Check mode (`--rust-check`): Rust first on a snapshot of the unit's .bss (every variable but the 0x3628-byte camera
table, which no compared function writes) plus, when they exist, the status character's skill bytes and its player's
skill points; the snapshot written back, the C++, results and bytes compared; the game keeps the C++'s; outermost call
only (the depth guard). No function of the unit draws a random number. The "cannot act" predictions use only the pure
queries the functions call themselves (`point_in_rect`, `mouse_was_pressed`, `mouse_is_down`, the timer's `valid` /
`elapsed` (they read the frame's ticker, not the clock), `interface_input_ready`, `gr_get_font_height`,
`ui_message_box_is_active`; read in the source: none writes).

Widgets: the unit uses no VSDK widget; the popups (message box, choice popup, tooltip) are the interface core's C++,
called through shims.

### Function ledger

Coverage: (a) = reached by a scenario (writer-statscreen of round 6; this round's writer-status-more, -pages, -points:
their game-agent results, `R8\scen-queue\*.result`, 2026-12-17 07:10-07:11, list the functions newly reached); every
function also has a caught mutant in the difftest, so every function is (b) as well.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| status_cameras_parse_table | 0x42b240 | trace-only (file) | (a); (b) |
| status_load_bitmaps | 0x42b260 | trace-only (bm_load, progress) | (a); (b) |
| status_init | 0x42b480 | trace-only (pauses, loads the status animation) | (a); (b) |
| status_update_species_tab | 0x42b570 | compared | (a); (b) |
| status_update_member_buttons | 0x42b610 | compared | (a); (b) |
| status_build_skill_list | 0x42b680 | compared | (a); (b) |
| status_update_scrollbar | 0x42b800 | compared | (a); (b) |
| status_leave | 0x42b910 | trace-only (unpauses, unloads the animation, the shopkeeper) | (a); (b) |
| status_mouse_in_panel | folded (0x4063a0) | compared | (a); (b) |
| status_apply_skill_points | 0x42b970 | compared outside multiplayer with a status character (snapshot: the skill bytes) | (a) writer-status-points; (b) |
| status_cancel_skill_points | 0x42b9f0 | compared (snapshot: the player's points) | (a); (b) |
| status_frame | 0x42ba50 | compared when it cannot act (above) | (a); (b) |
| status_handle_click | 0x42bb00 | compared when it cannot act | (a); (b) |
| status_get_skill_points | 0x42bfc0 | compared | (a); (b) |
| status_confirm_skills | 0x42c020 | trace-only (message box or screen) | (a); (b) |
| status_goto_pending_screen | 0x42c080 | trace-only (screen) | (a); (b) |
| status_confirm_skills_cb | 0x42c0c0 | trace-only (screen) | (a) writer-status-points; (b) |
| status_page_up | 0x42c0e0 | compared | (b) only: the wheel; the agent has no wheel command (docs/tools.md, 2026-12-17) |
| status_page_down | 0x42c110 | compared | (b) only: the wheel, as page_up |
| status_button_action | 0x42c140 | trace-only (sounds) | (a) writer-status-more / -pages / -points; (b) |
| status_confirm_inventory | 0x42c260 | trace-only | (a) writer-status-more; (b) |
| status_goto_shop_or_inventory | 0x42c270 | trace-only | (a) writer-status-more; (b) |
| status_confirm_skills_switch_member | 0x42c2d0 | trace-only (message box, member change) | (a) writer-status-pages / -points; (b) |
| status_show_prev_member | 0x42c380 | trace-only (member change) | (a) writer-status-pages; (b) |
| status_confirm_skills_b_cb | 0x42c3a0 | trace-only | (a) writer-status-points; (b) |
| status_show_next_member | 0x42c3c0 | trace-only | (a) writer-status-pages; (b) |
| status_confirm_skills_b_cb2 | 0x42c3e0 | trace-only | (a) status-next-yes; (b) |
| status_scroll_up | 0x42c400 | compared | (a) status-scroll-v2; (b) |
| status_scroll_down | 0x42c420 | compared | (a) status-scroll-v2; (b) |
| status_ai_popup_show | 0x42c450 | trace-only (popup) | (a) writer-status-more; (b) |
| status_confirm_close | 0x42c4c0 | trace-only | (a) writer-status-more / -pages; (b) |
| status_show_skill_tooltip | 0x42c4d0 | trace-only (tooltip) | (a) writer-status-more / -pages / -points; (b) |
| status_update_buttons | 0x42c540 | compared when no release or auto-repeat would act | (a) writer-status-*; (b) |
| status_drag_scrollbar | 0x42c630 | compared | (a) status-scroll (140 calls); (b) |
| status_ai_popup_frame | 0x42c6c0 | trace-only (popup, AI style) | (a) writer-status-more; (b) |
| status_handle_skill_buttons | 0x42c710 | compared unless the release over the pressed half acts | (a) writer-status-points; (b) |
| status_skill_increment | 0x42c820 | compared (snapshot: the player's points) | (a) writer-status-points; (b) |
| status_skill_decrement | 0x42c8d0 | compared | (a) writer-status-points; (b) |
| status_chain_popup_frame | 0x42c940 | trace-only (popup, chain key) | (a) writer-status-more; (b) |
| status_draw | 0x42c9c0 | trace-only (draws) | (a); (b) |
| status_draw_model | 0x42ca50 | trace-only | (a); (b) |
| status_model_view_begin | 0x42cce0 | trace-only (the screen offset, part of the model draw) | (a); (b) |
| status_model_view_end | 0x42cd60 | trace-only | (a); (b) |
| status_draw_level | 0x42cd80 | trace-only | (a); (b) |
| status_draw_stats | 0x42cff0 | trace-only | (a); (b) |
| status_draw_skills | 0x42d640 | trace-only (its status_get_skill_points calls are compared, outermost) | (a); (b) |
| status_draw_scrollbar | 0x42da10 | trace-only | (a) (the early return; the tiles only with a scrollbar: status-scroll); (b) |
| status_draw_skill_points | 0x42dac0 | trace-only | (a); (b) |
| status_draw_resistances | 0x42dcd0 | trace-only | (a); (b) |
| status_draw_status_effects | 0x42e410 | trace-only | (a); (b) |
| status_draw_combat_style | 0x42e5c0 | trace-only | (a); (b) |
| status_refresh_for_character | 0x42e620 | compared | (a); (b) |
| status_set_bonus_color | inline | (inside the draws) | (a); (b) through its callers |

52 ported functions: 20 compared (5 of them only for the calls that cannot act), 32 trace-only; 0 left in C++ (the
three dynamic initialisers, 0x42b1c0-0x42b230, are static initialisers, not functions the port takes); 0 not ported.
Coverage: 50 in (a) (45 from the writer's scenarios, 5 more from status-scroll, -scroll-v2 and -next-yes); 52 in (b) (every function has a caught mutant); 0 in (c). The two (b)-only functions, status_page_up and status_page_down, need the mouse wheel, which the agent cannot send.

### Traps

- **The draws must go through the widescreen wrappers.** The glue includes `experimental/ui_shift.h` last, as the unit
  does; a shim calling the plain `gr_string` would draw unshifted and be invisible to the draw hash (ui_screens.md).
- **The message box callbacks** are passed as the public names' addresses (`status_cb_ptr_*`, `extern const`), the same
  pointers the C++ passes, so the box calls the glue's forwarders.
- **Float literals**: `0.1f` and `0.02f` are the f32 values widened (not the decimal doubles); `(float)` casts of an int
  round to f32 before the double division (the XP fraction's numerator can pass 2^24).
- **The rename window goes above the address comment.** The first windows sat between the `// 0xADDR Confidence`
  comment and the definition; `tools/vc6-compare.mjs` then finds no function (it pairs the comment with the next
  line), and the strict sweep reported all 50 matches lost with an empty ERROR (08:22). The windows now open above the
  comment block, as in new_playmenu.cpp (08:30): 50 match, 1 differ, 0 lost.
- **Sed and backslash-free does not mean safe**: a `sed '/pattern/d'` on the glue removed a whole declaration line of
  four variables (caught by the next compile). Edit declarations with the Edit tool.

### Difftest (Observed, 2026-12-17)

`node tools/rust-status-difftest.mjs` (build lock): 520,000 cases (10,000 per function), **0 differences**. Two crashes
before that were the test's world, not the code: a NULL `localize_strings` slot read directly by `XSTR` (never NULL
in the game: now only the slots read through `localize_string_or_invalid` may be NULL), and `status_leave` with the
dirty flag and no status character (the original would crash too: now always with a character). The random state:
every record of the unit (buttons, rows, thumb, modes -1..6, pressed -1..21 without 20, hover -2..11, the latch, the
side, the timer valid or not), the status character's fields (level, XP up to 39 million, HP 0 or not, AP, skill
bytes, type, flags, species -1..5, multiplayer appearance flag, weapon or none), the living list (empty, one, two
members), the player (points -2..5, 0..24 progression entries with pick lock / appraise), the summon, the three
resolutions, both suffixes, the cursor on a button / the thumb / a row and its +/- pair / anywhere, every key the screen
takes and others, the stand-ins' answers (skill values -999999 / 0 / negative / positive, max HP 0, XP for level 0 /
negative / large, chain slots -1..4, popup answers -3..5, text split into 0..8 lines up to 2 bytes past the end, a
missing camera entry), "INVALID" names, an empty chain key name, format 747 with and without `%d`, the gr modes and
colours. **52 of 52 mutants caught**: 51 in the `--mutate all` run (52,000 cases each), the replaced `status_draw_level`
mutant run alone (10,000 calls); `status_frame`'s rerun after the window move: caught (727 differences). The first draw_level mutant (`xp_next <= 0` to
`< 0`) was equivalent (both store 0) and was replaced by `xp_next = 1` (2,027 differences in 10,000 calls).

## The screen check

**The screen state hash (request to the lead, not applied by this module):** `modern/screen_trace.cpp` is not this
module's file. The exact change (screen 2: mouse mode, pressed button, flags, scroll position, row count, hovered row,
dirty flag, pending screen, the latch, the +/- side and pressed flag, the scrollbar's visibility and thumb rectangle,
the 21 records, and the skill rows by member as one `R2` name / value line) is in `R8\status\screen_trace_case2.txt`
and listed in `R8\lead\requests.md` (06:59; corrected 08:40: the row mirror carries the unit's struct name
`status_skill_entry`, which the 32-bit clang build's type-mangled variable names need; the patched copy passes clang
`-fsyntax-only`). The lead's trace helper branch (bf8399e0, screen trace format 3) has the case with that name
(Observed by `git show`, 2026-12-17). Until it is merged, the state hash sees the status screen only through
the popups (message box, choice popup, tooltip) and the draws.

**Planted faults** (`[Debug] RustStatusFault=N` in the normal `--rust` exe, read by the glue at the first frame and
logged as `rust status: PLANTED FAULT N`; 0 or absent in every normal run; set it only through a scenario's `#ini`
line, never by hand; the same device as ui_widgets' `RustUiWidgetsFault`, chosen over a `--define` so that no extra
full build is needed on the shared machine):
- `1`, a **state** fault: `status_build_skill_list` stores row 0's level one higher. The screen trace's `R2` part (once
  the case above is in) and the drawn number see it.
- `2`, a **draw** fault: `status_draw_level` draws the "Level:" value one pixel right; no state changes: only the draw
  hash and `GrTrace` can see it.

### Acceptance (Observed, 2026-12-17, the game agent's runs 07:57-08:20; `R8\game\results\status-*.txt`)

Exes built from 8d2ddb9f + the fault key (d85f0d97): settled (`--define SETTLE_UNINIT`), plain, `--rust`,
`--rust-check`. Each scenario compared `--rust` against settled and plain: state trace, screen trace (state and draw
hash), `GrTrace`.

| Scenario | Frames | `--rust` vs settled / plain | `--rust-check` vs settled | check log |
|---|---|---|---|---|
| writer-status-pages | 1,500 | identical (all three traces) | state, screen identical; GrTrace frame 1 only | 0 `differs` |
| writer-status-points | 1,800 | identical | the same | 0 `differs` (increment 3/3, decrement 1/1, handle_skill_buttons 16 compared of 20) |
| writer-status-more | 2,000 | identical | the same | 0 `differs` |
| status-scroll | 1,500 | identical | the same | 0 `differs` (drag_scrollbar 140/140) |
| status-scroll-v2 | 1,500 | identical | the same | 0 `differs` (scroll_down 3, scroll_up 1) |
| status-next-yes | 1,400 | identical | the same | 0 `differs` |
| ui_screens-menus | 1,800 | identical | the same | 0 `differs` |

Settled and plain are identical on every scenario (Inferred: the settle site's miss path was not taken, every status
character's name being in the table). The check build's one `GrTrace` difference is frame 1, the save's load (the slower check exe draws a
different number of loading-screen frames; the game agent's note, Inferred; seen in every lane's check runs).

**Planted faults** (`--rust` with `#ini Debug RustStatusFault=N` on writer-status-pages, against settled):
- fault 1 (state, row 0's level + 1): **caught at frame 180** (the screen opens) by the draw hash (809 of 1,501 frames)
  and `GrTrace`; the state hash unchanged, as expected without the lead's case 2;
- fault 2 (draw, the Level value 1 px right): **caught at frame 180** by the draw hash (809 frames) and `GrTrace`; the
  state hash and the state trace unchanged.

**Owed:** the state-hash extension's planted-fault proof. These runs predate the trace helper's format 3; at the merge,
rerun fault 1 (`R8\status\status-fault1.txt`) on the merged `--rust` exe: it must then also differ in the state hash
(the `R2` line). Also open: `status_page_up` / `status_page_down` are class (b) only and had no compared call in the
game (the agent has no wheel command).

## For the lead

- Difftest: `node tools/rust-status-difftest.mjs` and `--mutate all` (build lock).
- Builds: `--config experimental --compiler clang --arch x64` with `--rust`, `--rust-check`, `--define SETTLE_UNINIT`
  (the settle site) and plain; VC6 `--config fixed`; `VC6_STRICT=1 node tools/vc6-sweep.mjs --only new_status --check
  src/decomp/vc6-matches.txt`.
- Acceptance: the writer's `writer-status-pages`, `writer-status-points`, `writer-status-more`, this module's
  `status-scroll`, `status-scroll-v2` and `status-next-yes`, and `ui_screens-menus`, on the settled build against `--rust` (screen trace
  with draws, `GrTrace`, state trace) and `--rust-check` (no `rust status: ... differs` line); the planted faults on
  the `--rust` exe with `#ini Debug RustStatusFault=1` / `=2`.
- Shared-file request: the screen trace's case 2 (above).
