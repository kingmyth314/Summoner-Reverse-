# editor_world: round 13 notes (2026-12-21)

Lane `editor_world` of round 13, stage 2 (`round13-plan.md`, "The functions half"; the function list:
`round13-lanes.md`, section "editor_world"): the script editor's frame, input, picking and the ray tests, drawing the
navpoints and markers, placing (creatures, navpoints, camera navpoints), deleting, selecting, the buttons' state, the
selection panel and the status line, and the helpers only the editor uses, in Rust.

Files: `src/rust/pathfinding/src/editor_world.rs` (the Rust), `src/decomp/modern/rust_editor_world.cpp` (the glue),
`src/decomp/include/engine/rust/editor_world_rust.h` (declarations), the rename windows in the eight units (all under
`RUST_EDITOR_WORLD`, and since this round each inside `#ifndef RUST_EDITOR_WORLD_RETIRED`), `tools/rust-editor_world-difftest.mjs`
with `src/rust/pathfinding/src/editor_world/difftest.cpp` and `difftest_root.rs`, the RETIRE row `editor_world` in
`tools/link-build.mjs`.

## Times (Observed, from the clock, 2026-12-21)

| Step | Time |
|---|---|
| Start (base 9c0bf91c, briefs read) | 20:41 |
| Layouts measured, callee lists read from the --rust build's objects | 21:05 |
| The 43 functions written in Rust, `cargo check` clean; glue and difftest written | 21:30 |
| First difftest run: 113 differences, all in `pick_hover` (the mesh radius offset); fixed | 21:55 |
| The `_unk1a` settle (the lead's request), commit 112ef94e; the editor agent asked to confirm GrTrace | 21:58 |
| Difftest 43,000 cases: 0 differences; mutants 42 of 43 (on_delete's branch not reached) | 22:00 |
| Strict sweep of the eight units: 259 matched, 0 lost | 22:00 |
| `--rust`, `--rust-check`, `--retire editor_world`: unresolved 0, multiply defined 0, `.addr` written (the retired map has no `cpp_*` of the lane) | 22:09 / 22:15 / 22:19 |
| Difftest 430,000 cases: 0 differences; mutants 43 of 43 (the callbacks' ids made likelier) | 22:21 |

## How it was read (Observed, 2026-12-21)

- **The callees.** Every call a 64-bit C++ body makes was read from the clang objects of main's `--rust` build
  (`llvm-objdump -d -r` of `game_unnamed_script_editor_0x4de0b0.obj` and the seven other units): the Rust calls exactly
  those symbols. Two calls are virtual in the C++ and stay virtual in the Rust: `ui_listbox_entry::set_text` (slot 0, in
  `handle_input`'s Change) and `ui_window::is_disabled` (slot 4, in `ui_window::is_shown` and
  `ui_get_top_modal_window`). Clang turns `(float)sin(x)` / `cos` / `sqrt` of a float into `sinf` / `cosf` / `sqrtf`
  (`gr_draw_sphere`, `ix_ray_sphere`); the Rust calls the same C runtime functions.
- **The layouts.** The x64 offsets of every field the Rust touches were measured with clang's `offsetof` (a small program
  compiled with the --rust defines) and are asserted by the glue (`EW_OFF` / `EW_SIZE`, compile time). `lobj::name` and
  `char_info::name` are pointers; `navpoint::name` and `level_trigger::name` are arrays.
- **Two struct returns.** `matrix::operator*` and `vector3::rotated` return through a hidden pointer that comes first,
  before `this` (Observed in the call sites: `rcx` = the result, `rdx` = `this`); the Rust passes them so.
- **Floats** (the 64-bit build's `-ffp-eval-method=double`): one operation computed in double and rounded is the f32
  operation, so only the chained expressions are f64 in the Rust: `pick_hover`'s box radius, the Pos + Y drag's height and
  plane, the Ori drag's heading (`heading + dx * 0.008f` is one double expression), `ix_ray_boundingbox`'s parameters and
  hit components, `ix_ray_sphere`'s discriminant, and the inline `vector3::dot`. `dy * 0.008f` (an int times a float) is
  computed in double and rounded once (Observed: `cvtsi2sd`, `mulsd`, `cvtsd2ss` in `handle_input`).

## Devices and differences of form

- `ix_ray_box_oriented`'s three function statics (`lorigin`, `lo`, `hi`) are locals in the Rust: nothing else reads them.
- `script_editor_place_creature`'s empty walk to the end of the live list before `set_name` has no effect and is left out.
- `script_editor_pick::operator=` (the implicit copy, out of line in the C++) is a struct copy in the Rust (0x48 bytes, no
  padding on x64).
- `ui_button::is_latched` computes `~hidden & latched_bit` on the byte, as clang's code does, so a hidden byte other than
  0 / 1 gives the same answer.
- `editor_world_rust.h` now empties `MODERN_FINAL` itself under `RUST_EDITOR_WORLD`, so its reference classes compile
  without `RUST_UI_GADGET` / `RUST_UI_WINDOW` (the difftest); the `--rust` builds define those anyway.
- **Settled (one never-written read, 2026-12-21, at the lead's request):** `gr_vertex::_unk1a` (+0x1a) of the local vertices of
  `script_editor_draw_marker`, `gr_draw_sphere` (`first`, `cur`; `prev` and `tmp` are copies) and `gr_draw_arrow_3d`. `gr_rotate_vertex`
  writes x, y, z, the codes and `flags`, not `_unk1a`; the original writes nothing there either (no store in the C++, which byte-matches);
  `gr_opengl_line_3d` reads only sx, sy and the depth, but GrTrace logs `_unk1a` (and the fields it selects), so two runs of the settled
  build differed from the first marker on (the editor agent, editor-actions-1 and editor-door-1). Settled to 0 under
  `#if defined(RUST_EDITOR_WORLD) || defined(SETTLE_UNINIT)`, the value `gr_line_3d_world` stores (vfx_lines' unit, original code). The
  Rust starts every vertex at zero. Not a game bug: no back end that runs reads the byte (Inferred from `gr_opengl_line_3d`; the
  Direct3D and Glide back ends were not read).

## What the difftest found (Observed, 2026-12-21)

- **`lobj::name` is a pointer** (the first run crashed in the test's own world): the Rust's `show_selection_panel` passed the object's
  address instead of the name for doors and objects. Fixed before any comparison.
- **`s3d_geometry::_unk30` is at +0x4c on x64** (+0x30 in the 32-bit layout; the pointers before it grew): `pick_hover`'s door and
  object radius read the wrong float in the Rust (113 of 1,000 calls differed, only in the radius passed to `ray_hit_object`). Fixed;
  the glue asserts the offset now.
- **Two tests on the double:** clang compares `ix_ray_sphere`'s `tca` and discriminant, and the height of the Pos + Y drag, before
  they are rounded to float (`ucomisd`, Observed in the objects). The Rust does the same (they differ only for a value that rounds to
  -0.0, so no case showed it).

## The difftest

`node tools/rust-editor_world-difftest.mjs [--cases N] [--mutate NAME|all]` (through the build lock). The eight units are compiled with
`RUST_EDITOR_WORLD` and with the define of each unit's other ported functions, so every callee is a stand-in that logs its call
(vectors, matrices and vertices by content, world objects by address, never a local's address) and answers from a hash of the case and
the call's position; the lane's own public names are stand-ins too, so each function is compared alone. The world (the editor's globals
and 34 gadgets and windows, ten characters in the two live lists, both navpoint tables with counts up to the limits 750 / 512, script
objects, triggers, ambients, click objects, the cutscene tables, string_buffer, the arguments) is made at random for each case,
written back before the second side and compared byte for byte after both. A crash in one side is caught (a vectored handler) and
counted as a difference. Inputs are made up; none is recorded from a game (the scenarios cover the game's inputs).
What it cannot see: what the stand-ins hide (the stand-in of `gr_rotate_vertex` writes the whole vertex, so the `_unk1a` settle is
checked by the editor agent's GrTrace runs, not here).

## Check build (--rust-check)

- **Compared** (the Rust first on a snapshot, written back, then the C++; the game keeps the C++'s), 19: the three ray tests (the hit,
  `t`), the two emitter getters, `ui_button::set_latched / toggle_latched` (the flags) and `is_latched`, `ui_window::is_shown /
  find_gadget_by_id`, `ui_get_top_modal_window`, `script_editor_no_window_open` (results), `script_editor_ray_hit_object` and
  `script_editor_pick_hover` (the hover record, the pick distance), `script_editor_set_status` and `script_editor_navpoint_in_use`
  (the status text, string_buffer; the status timer is not compared: both sides set it from the clock),
  `script_editor_focus_selection` and `select_prev / next / first` (the selection record, the New and Change buttons' flags).
- **Trace-only**, 24: the frame, the input, the drawing (markers, spheres, boxes, navpoints), the callbacks and everything that creates,
  deletes or moves characters and navpoints or changes the UI.

## The function ledger (43)

Coverage: (a) run by an editor scenario (`editor-trial.md`, section 5, the table "Function group"; the settled build and Sum.exe), (b) the
difftest (43,000 cases, 0 differences) with a per-function mutant caught. All 43 are ported; none is left in C++.

| Unit | Function | Check build | Coverage |
|---|---|---|---|
| cutscene_script | `cutscene_script_rewind_actors` | trace-only | a (editor-objects, < Time), b |
| script_editor | `script_editor_frame`, `handle_input`, `draw_navpoints`, `draw_marker`, `update_buttons` | trace-only | a (all), b |
| script_editor | `script_editor_pick_hover`, `ray_hit_object`, `no_window_open` | compared | a (all), b |
| script_editor | `script_editor_clear_selection`, `show_selection_panel`, `navpoint_set_name` | trace-only | a, b |
| script_editor | `script_editor_set_status`, `navpoint_in_use` | compared | a, b |
| script_editor | `script_editor_on_pos_ori`, `on_new`, `on_delete`, `on_prev_next`, `name_inputbox_cb`, `on_pause`, `on_time_back` | trace-only | a (editor-objects, editor-c222), b |
| script_editor | `script_editor_add_navpoint`, `add_camera_navpoint`, `place_creature`, `script_replace_navpoint_references` | trace-only | a (editor-objects, editor-c222, editor-masad), b |
| script_editor | `script_editor_select_prev`, `select_next`, `select_first`, `focus_selection` | compared | a (editor-objects), b |
| script_editor | `cmd_render_s3d_navpoints` | trace-only | b only: no scenario ran it (editor-trial.md's 20 unrun bodies; the editor agent's item 2) |
| gr_line | `gr_draw_sphere` (the selected ambient's ranges), `gr_draw_arrow_3d` (hover / selection boxes) | trace-only | a, b |
| ix | `ix_ray_sphere`, `ix_ray_box_oriented`, `ix_ray_boundingbox` | compared | a (every pick), b |
| sound_emitter | `sound_emitter_get_sound`, `get_repeat_delay` | compared | a (editor-masad, the ambient window), b |
| ui_button | `ui_button::set_latched`, `toggle_latched`, `is_latched` | compared | a (all), b |
| ui_manager | `ui_get_top_modal_window` | compared | a (all), b |
| window | `ui_window::is_shown`, `find_gadget_by_id` | compared | a (all), b |

The (a) column is the settled build's coverage of stage 1; the same scenarios on `--rust` are the acceptance (requested from the editor
agent, `R13\editor\requests.md`).
