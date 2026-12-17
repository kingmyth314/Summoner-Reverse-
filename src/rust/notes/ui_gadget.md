# ui_gadget: round 7 notes (2026-12-16)

Module `ui_gadget` of round 7 (`round7-plan.md`, lane 7, "the widgets, part 1"): the vsdk widget base class, the push
button, the static label and the loading progress callback, in Rust for the 64-bit player build. This lane also wrote
**the widget glue design** for both widget lanes (below), before either ported.

Files: `src/rust/pathfinding/src/ui_gadget.rs` (the Rust), `src/decomp/modern/rust_ui_gadget.cpp` (the glue),
`src/decomp/include/engine/rust/ui_gadget_rust.h` (reference classes, layout asserts, declarations), the rename windows
in `vsdk/unnamed_gadget_0x52bfe0.cpp`, `vsdk/unnamed_ui_button_0x526940.cpp`, `vsdk/unnamed_ui_static_0x527e20.cpp`,
`vsdk/unnamed_progress_0x503dd0.cpp`; `tools/rust-ui_gadget-difftest.mjs` with `src/rust/pathfinding/src/ui_gadget/
difftest.cpp` and `difftest_root.rs`; the scenario `tools/repro/ui_gadget-loadgame.txt`.

## Times (Observed, from the clock, 2026-12-16)

| Step | Time |
|---|---|
| Start (base fast-forwarded to 20682d9, Sum.exe and the address list copied) | 19:45 |
| Glue design written and sent (`R7\ui_widgets\design.md`), reviewed with the advisor | about 19:55-20:00 |
| Rename windows in the four units, syntax-checked both ways; strict sweep 0 lost; design corrections appended | 20:00 |
| End of the pre-port check (all 84 functions byte-match) | 20:01 (the scope-ledger name scan ran later, about 20:29) |
| Rust and glue written; first Rust build (cargo) | 20:05 |
| `--rust` link build: unresolved 0, multiply defined 0, `.addr` written | 20:15 |
| Difftest 0 differences (one fix in the test's world); 66 of 66 mutants (two replaced) | 20:20 / 20:27 |
| Port committed (769cd2c); `--rust-check`, plain x64 and `--config fixed` builds started | 20:28 |
| Lead message: clear_focus defect confirmed in the disassembly and fixed (c5ac435) | 20:35 |
| plain, fixed, check, final `--rust` / `--rust-check` builds; notes; end | 20:48-21:12 |

Code lines ported (non-blank, not a comment or preprocessor line, of the four units before the windows): 419 + 500 +
183 + 57 = 1,159 (data and the 18 functions not ported included).

## The widget glue design (the lane's first task)

Sent to ui_widgets as `R7\ui_widgets\design.md` (with a "Corrections" section after a review, and the measured count).
Summary:

- **Forwarders in the slots; C++ owns every widget object.** Widgets are allocated and constructed by C++ (screen
  statics, the table parsers' `new`, the window's embedded `gadgets` sentinel); their vtables are clang's. The Rust owns
  no widget data; the UI manager's globals stay C++ definitions (the screens, `ScreenTrace` and `peek` read them).
- **The forwarders are the public member definitions.** Each ported member's body is renamed into a reference class
  (`ui_gadget_ug_cpp::cpp_process`), and the glue defines `ui_gadget::process` again. clang builds the vtables from the
  unchanged class declarations, so the slots point at the glue's definitions: no vtable patching, no header change.
- **A signature-only rename window.** The README's window (`#define m cpp_m` over the whole definition) breaks here:
  the bodies call the same name on other objects of the base type (`g->process(key)`, `parent->get_screen_x(0)`), which
  would become `g->cpp_process`. So the `#define`s cover the signature line only and the `#undef`s are the first lines
  of the body. Inside a reference body every callee is the public member (the forwarder; nested in a comparison it runs
  its C++ body by the depth guard).
  - Members that return the renamed class (`hit_test`, `get_first_child`, `get_next_sibling` return `ui_gadget *`)
    keep the return type on its own line above the window; the sweep's signature reader joins the lines up to the `{`.
  - A parameter of the renamed class becomes the reference class (`set_parent`, `ui_state_bitmap::link`).
  - Proved (Observed): the four units compile with and without `RUST_UI_GADGET`; strict sweep of the four units with
    all windows: 83 match, 1 differ (a data comment the sweep reads as a function, not in vc6-matches.txt), **0 lost**.
    The insertion script was `R7\ui_gadget\windows.mjs` (spec: address, class, name, split).
- **Final classes.** `ui_button` and `ui_static` are `MODERN_FINAL`, so `ui_button_ug_cpp : ui_button` does not compile.
  The module header, included first by the button and static units and the glue, makes `MODERN_FINAL` empty under
  `RUST_UI_GADGET`. The layout and the vtables are the same in every unit (no LTO in link-build), but it is an ODR
  mismatch in name: **shared change for the merge** (the lead): drop `MODERN_FINAL` from `ui_button` / `ui_static` in
  `vsdk/ui/ui_gadgets.h` (or make it empty under `RUST_UI_GADGET` there), then delete the device from the header.
- **Virtual calls from the Rust go through C++ shims, also on `this`** (a base-class body's `this` may be a derived
  widget: `is_selectable()`, `is_disabled()`, `get_mask_pixel()`, `send_event()`, `draw()`, `process()`). Direct Rust
  calls only for qualified calls (`ui_gadget::get_mask_pixel` in `hit_test`, `ui_gadget::draw` in `ui_static::draw`,
  `ui_gadget::dtor` in the derived `dtor`s) and the self-calls of the two final classes (clang devirtualises them).
  ui_element's members (ui_widgets' unit), the window, the slider unit's `fill_inset` / `draw_raised` /
  `draw_sunken`, the 2D calls, timers, mouse, sound, keys: shims (`ui_gadget_cb_*`).
- **The 2D calls** go through the same widescreen wrappers as the units: the glue includes `experimental/ui_shift.h`
  last, so its shims' `gr_string`, `gr_rect`, `gr_line`, `gr_bitmap`, `gr::set_clip` are `ui_gr_*` / `gr::ui_set_clip`.
- **The STOP gate (Observed, 20:08):** the glue is 392 lines in all: member forwarders 149 (the 16 vtable-slot
  forwarders among them), check-mode machinery 114, shims 49 (6 of them virtual-call shims); the final-class device is 3
  lines. Far under 600: no STOP. ui_widgets adopted the design (its scratch folder has its own windows specs).

## Pre-port check (rust-port.md "Before porting a module")

**Step 1 (Observed).** All 84 functions of the four units carry `Confidence: exact` except `ui_button::draw_arrow`
(`likely`), and all 84 are in `vc6-matches.txt` (draw_arrow included): byte-identical to Sum.exe under VC6 SP5.
**Step 2:** byte-identical code has the same constants, branches and order by construction. The only floats are
draw_arrow's int-to-float line ends (`(float)(x + aw - d)`): exact for screen coordinates, `as f32` in the Rust.
The 64-bit build's own forms: `send_event` is `PLAIN_SOURCE` (a handled event returns true, D21001); `clear_focus`'s
`this` test is the `MODERN_BUILD` form. No `FIXED_BUILD` / `EXPERIMENTAL_BUILD` branches in the units apart from the
ui_shift wrappers.
**C++ fix: D27234** (first numbered D-R7-UG1; round 7, ui_gadget; 64-bit only, under `MODERN_BUILD`; the shipped and
VC6 bytes are unchanged: strict sweep of the four units 83 match, 0 lost after it). `ui_gadget::clear_focus`'s
`MODERN_BUILD` form `ui_current_gadget == this && ui_current_gadget != NULL` still lost its NULL test under clang -O2
(Observed in the x64 disassembly, 2026-12-16 ~20:35: `cmpq %rcx, (ui_current_gadget); je` and then the store and the
virtual call, no test): `this` is assumed non-NULL, so anything equal to it is too. `ui_window::process` calls
`ui_current_gadget->clear_focus()` on a left press over empty window space; with no focus, `this` is NULL and the 64-bit
build crashed in the virtual `send_event` (the scenario writer's `writer-ui-state8-widgets` v1 crashed there; found by
the writer, relayed by the lead). The original tests `this` and does nothing. Fix: the pointer passes an empty asm
statement (`__asm__("" : "+r"(self))`), which hides that it is `this`; the test is back in the disassembly (`testq
%rax, %rax; je`). The Rust always had the original's behaviour (a raw pointer compared with NULL; no non-NULL
assumption); the difftest now calls clear_focus with a NULL `this` and no focus in one case of five. Found by a
scenario, not by step 1: the pre-port check read the source form as safe.
**Step 3, undefined behaviour kept:** draw_arrow divides by the inner width / height (0 for some sizes: both builds
end with a divide fault / Rust panic -> abort); `set_hotkey`'s slot is not checked (raw pointer write in the Rust too);
`strcpy` without a bound in `set_text` / `set_tooltip` (byte loop in the Rust); `ui_button::process` loops for ever on a
state above 9 (the Rust's `loop` has no default exit either); state 5 with no drag reads NULL `ui_drag_gadget` (both);
`progress_set_callback(NULL)` with no callback calls NULL (both); `ui_state_bitmap::draw` F6204 kept. No never-written
read found: **no settle site added.**
**Step 4 (dual calls): struck** for all 84: byte matches, no float arithmetic (line in `R7\dual\requests.md`).

**The scope ledger (confirmed by a name scan of src/decomp, 2026-12-16):** 12 not ported:
- no caller in the source (9): `ui_gadget::clear_hotspot`, `get_hotspot`, `get_parent`, `ui_state_bitmap::get_bitmap`
  (named only in NOTES-unnamed-ui.md), `ui_button::set_repeats`, `was_double_clicked`, `was_left_clicked`,
  `ui_static::set_justification`, `set_text_offset` (no other mention);
- script editor only (3): `ui_button::is_latched`, `set_latched`, `toggle_latched` (only
  `game/unnamed_script_editor_0x4de0b0.cpp`): wave B.
- `ui_gadget::identity` (the survey: "callers only in code not measured") is a different `identity` in those units (a
  matrix / quaternion name): it has no caller, but it was ported (trivial) and is difftested.

## The function ledger (66 ported; 6 left in C++; 12 not ported)

Left in C++ (constructors / destructors): `ui_gadget::ui_gadget`, `~ui_gadget`, `ui_state_bitmap::ui_state_bitmap`,
`~ui_state_bitmap` (calls the forwarded `clear`), `ui_button::ui_button` (calls the forwarded `link`),
`ui_static::ui_static`.

Ported, **check mode** (45; compared against a snapshot; c) or **trace-only** (21; t). Coverage: (a) reached in a survey
scenario (reach-r6.md: `writer-states-loadgame` for the widgets, `levels48` and others for progress), (b) difftest only
(with its mutant). Every function also has a caught mutant in the difftest.

| Function | Mode | Class |
|---|---|---|
| ui_gadget::unlink, init, get_screen_x, get_screen_y, is_owned, is_hidden, is_disabled, set_parent, get_window, is_selected, is_mouse_over, get_type, clear_hotkeys, has_hotkey, hit_test | c | (a) |
| ui_gadget::send_event, process, dtor, set_focus, draw | t | (a) |
| ui_gadget::find_nearest_left, is_shown, get_mask_pixel, is_selectable | c | (a) (new: ui_gadget-loadgame, writer-ui-state8-widgets-v2) |
| ui_gadget::clear_focus | t | (a) (new: ui_gadget-loadgame) |
| ui_gadget::identity, find_nearest_up / down / right, get_first_child, get_next_sibling, set_hotkey, set_hotspot, clear_window_refs | c | (b) |
| ui_gadget::set_disabled, set_enabled | t | (b) |
| ui_state_bitmap::link, clear | c | (a) |
| ui_state_bitmap::set | c | (b) |
| ui_state_bitmap::draw | t | (a) |
| ui_button::create, set_text, was_clicked, is_pressed | c | (a) |
| ui_button::process, dtor, draw, draw_arrow | t | (a) |
| ui_button::can_accept_drop, is_selectable | c | (a) (new: both scenarios) |
| ui_button::fire_click | t | (a) (new: both scenarios) |
| ui_button::create_in_parent, get_flags, get_text, get_drag_origin, press | c | (b) |
| ui_button::set_tooltip | t | (b) |
| ui_static::create | c | (a) |
| ui_static::dtor, process, draw | t | (a) |
| ui_static::set_text, get_text | c | (b) |
| ui_static::set_tooltip | t | (b) |
| progress_set_callback, progress_update | t | (a) |

Counts: (a) 42, (b) 24, (c) 0 (34 from the survey; 8 more reached by `ui_gadget-loadgame` and the writer's
`writer-ui-state8-widgets-v2`, game agent's results 2026-12-16 20:29: both ran, two plain runs identical, screen trace and
GrTrace identical). Trace-only reasons: `send_event` and everything that can reach it (the window callback
is game code), draws (accepted on GrTrace and the screen trace's draw hash), sounds, `dtor` (frees tooltips),
`set_tooltip` (news one), the progress pair (the loading callback, the key queue; `progress_update` is hot: 935,510
calls in the survey). `ui_gadget-loadgame.txt` ran (game agent, 20:29: repeatable, screen trace identical on two plain runs) and reached
clear_focus, fire_click, find_nearest_left, is_shown, get_mask_pixel and both is_selectable.

**Virtual callees of compared functions (read, 2026-12-16):** `hit_test` / `get_mask_pixel` reach `ui_container::get_mask_pixel`
(reads its mask; under `FIXED_BUILD` `exp_bm_real_point`, which reads the bitmap table) and `ui_window::get_mask_pixel` (reads);
`find_nearest_*` reach the `is_selectable` of checkbox, input box and button (`is_shown() && !is_disabled()`), all reads.
So they stay compared.

**Check-mode snapshots:** the object (gadget part, or the whole button / static), the window object whole, the link
fields of every gadget in the window's list (a block of its own in the glue, compared per gadget: the shared snapshot
has 64 ranges), the old and new parent, `ui_next_auto_id` (written by ui_element::init), `ui_nav_best_gadget` /
`_distance`. `create` and `press` leave the `press_timer` word out (a clock reading). Nested calls into ui_widgets'
members run that lane's own check (independent depth guard); only `ui_element::init` writes, and the snapshot covers it.

## Checks (Observed, 2026-12-16)

| Check | Result |
|---|---|
| `cargo test --release` | 169 passed (no test of its own: the module's code is behind `cfg(not(test))`; layouts are compile-time asserts in both builds) |
| `--rust` link (`--config experimental --compiler clang --arch x64 --rust`) | 259 units, unresolved 0, multiply defined 0, `.addr` written (20:15) |
| `--rust-check`, plain x64, `--config fixed` (VC6), all with D-R7-UG1 | each unresolved 0, multiply defined 0 (20:29-21:00) |
| `--rust` and `--rust-check` relinked on the final sources (c5ac435 and later) | each unresolved 0, multiply defined 0, `.addr` beside every exe (21:11) |
| Difftest after D-R7-UG1 (clear_focus with NULL `this` in one case of five) | 198,000 cases, 0 differences; the clear_focus mutant caught |
| Strict sweep of the four units, windows in | 83 match, 0 lost |
| `node tools/rust-ui_gadget-difftest.mjs` | 198,000 cases (3,000 per function), **0 differences** |
| `--mutate all` | **66 of 66 caught** (first run 64: `set_hotspot`'s `size < 1` -> `< 0` is equivalent, `progress_update`'s `0x9b` -> `0x9a` almost never differs in the test's ranges; both replaced by mutants that change a stored value) |

The difftest: two identical random worlds per case (a window, up to eight gadgets of four kinds: plain `ui_gadget`, a
test class overriding every virtual method, `ui_button`, `ui_static`; a random parent tree and list, tooltips, state
bitmaps, the UI and progress globals), built in two arenas (`operator new` too, so tooltips land there); the Rust export
on one, the public C++ name (the reference body: the glue compiled with `UI_GADGET_DIFFTEST`) on the other; results,
the logs of every call out (2D, window, timers, mouse, sound, keys, callbacks, the test class's virtuals) and both
arenas compared with pointers by arena offset. The real ui_element unit is linked (plain). One fix of the test's world:
a button in state 5 with no drag reads NULL in both (not a game state).

## What the lead must run

- Scenarios, plain against `--rust` (and the settled build): `writer-states-loadgame`, `writer-ui-state8-widgets-v2`
  (compare up to frame 1200 only), `ui_screens-menus` (the lead's acceptance set, 2026-12-16 ~20:30), plus
  `ui_gadget-loadgame` and `levels48` (progress); with `[Debug] ScreenTrace` / `ScreenTraceDraws` and `GrTrace`:
  identical state and draw hashes. `writer-ui-options` reaches no widget unit (Observed by the game agent: the options
  screen draws its own button table). Requested in `R7\game\requests.md`.
- Planted faults (scratch builds, never committed): `R7\ui_gadget\fault-draw.patch` (a button's label one pixel to
  the right: draw hash, GrTrace) and `R7\ui_gadget\fault-state.patch` (a left click never fires: Cancel no longer
  leaves state 8: state trace); `git apply`, link `--rust`, run `writer-ui-state8-widgets-v2` or `ui_gadget-loadgame`
  against plain: both must differ.
- **Check mode in the game**: the acceptance scenarios once on `--rust-check`; expected no `rust ui_gadget: ... differs`
  line. The difftest compiles the glue with `UI_GADGET_DIFFTEST`, which bypasses the check frames, so check mode has
  not run anywhere yet (Unknown until then).
- At the merge: the `MODERN_FINAL` shared change above.

## Open risks

- Most of the widget code is reached only by the debug load screen (state 8, harness entry): class (a) rests on
  `writer-states-loadgame` and the new scenario.
- The final-class device until the header changes.
- Check mode has not run (above).
- D-R7-UG1's asm barrier is under `MODERN_BUILD`, which the 32-bit clang build also defines; only the x64 build was
  built with it (GCC-style `__asm__` is accepted by clang in both targets; Inferred, not built).
