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
| (filled in below as the work goes) | |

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
