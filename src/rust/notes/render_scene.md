# render_scene: round 10 notes (2026-12-18)

Module `render_scene` of round 10 ([plan](round10-plan.md), lane 1): the scene, the level frame's order of drawing
(`game/unnamed_render_scene_0x481680.cpp`, Sum.exe 0x481680-0x48743f) in Rust. Claims are tagged **Observed** (read or
run), **Inferred** or **Unknown**.

Files: `src/rust/pathfinding/src/render_scene.rs` (the Rust), `src/decomp/modern/rust_render_scene.cpp` (the glue),
`src/decomp/include/engine/rust/render_scene_rust.h` (declarations, layout asserts), the rename windows and settle sites in
the unit, `tools/rust-render_scene-difftest.mjs` with `src/rust/pathfinding/src/render_scene/difftest.cpp` and
`difftest_root.rs`.

## Times (Observed, from the clock, 2026-12-18)

| Step | Time |
|---|---|
| Start (base e13592e0) | 16:51 |
| End of the pre-port check | 16:56 |
| The Rust and the glue written, all compiling | 17:08 |
| First `--rust` link (unresolved 0; multiply defined 0) | 17:19 |
| Difftest 77,000 cases, 0 differences | 17:30 |
| The lead's request: the entry pool; fix committed | 17:36 / 17:38 |
| Waiting in the build queue | 17:38-18:13 |
| Sweep, difftests, mutants | 18:13-18:43, about 20 minutes of it queued |

Code lines (not blank, not a `//` comment): the unit 2,325, the Rust 3,136 (with the offset tables and the unit tests).

## Pre-port check (rust-port.md, "Before porting a module")

**Step 1 (Observed).** The strict sweep of the unit: 77 functions compiled, 66 match, 11 differ, 0 lost, before and after
the port's windows. The 11: `levelrender_render_scene` 0x482200, `levelrender_push_attachment` 0x483430,
`levelrender_add_items` 0x483570, `levelrender_add_containers` 0x4836f0, `levelrender_add_effects` 0x483ba0,
`levelrender_add_effect_entry` 0x4841e0, `overhead_label_place` 0x484e30, `levelrender_draw_name_labels` 0x4850a0,
`levelrender_draw_list` 0x4858f0, `level_vis_parse` 0x486d40, `level_vis_reset` 0x487030. All are marked `likely`; none is
`unsure`.

**Step 2 (Observed).** Each was read against the disassembly (`tools/asm.mjs fn`): branches, constants, offsets, call
targets and their order, compare kinds and the order of the float operations. **No behavioural difference; no C++ fix.**
- The sums `y² + z²` then `+ x²` of the 20 m tests and the depth `(z + x) + y` of `levelrender_add_items` and
  `_add_containers` are the source's.
- `levelrender_push_attachment` sums the depth as `(z + y) + x` and `levelrender_add_effect_entry` as `(x + z) + y` in
  x87, with the differences never rounded to float; that is how VC6 compiles `dot()`. The 64-bit build rounds each
  difference and sums `x + y + z` in double. The same holds for `len_sq()` against a constant
  (`levelrender_build_draw_lists`, `levelrender_draw_speaker_icons`, the lamp glows) and for the character fog's distance
  in `levelrender_draw_list`. These are more places of the 64-bit rounding spots the owner decided to leave: last-bit
  differences in a sort key or at the edge of a range. The Rust follows the 64-bit C++.

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- **Never-written reads: five settle sites** (`#if defined(RUST_RENDER_SCENE) || defined(SETTLE_UNINIT)`).
  `gr_project_vertex` writes no screen position for a point behind the viewer (it only sets flag 2), and five functions
  read `sx` / `sy` of their stack `gr_vertex` without testing the flag: `character_draw_overhead_bitmap`,
  `levelrender_draw_health_bars`, `levelrender_draw_speech_text`, `levelrender_draw_float_text` and the party members'
  case of `levelrender_draw_list` (it stores them in the Player record). Party members and Ulsadana are drawn without a
  visibility test, so it can happen in play (Inferred; not seen in a run). Both sides start the position at 0, 0.
- `set_name` in `level_vis_parse` is read from its fifth character: past the end for a name shorter than four characters.
  Every set name in use starts with `$vis` (Inferred from the format). Not settled.
- `gr_light_desc`'s constructor leaves `+0x0c` and the tint unset; the mesh renderer reads the tint only in the effect
  pass, which `character_instance::render` fills first. The Rust starts them at 0. Not settled (nothing reads them unset).
- Indexes with no bound, kept as raw pointer arithmetic: the per-layer tables with `level_current_layer` -1 (the first
  level load), `lobjs[c->ground_lobj]` with -1, the draw lists.
- `levelrender_draw_float_text` prints into 8 bytes; the Rust's buffer has 16, so a number of 8 or more characters, which
  overruns the C++'s, does not overrun here. Not reachable with the game's hit points (Inferred).

**Step 4 (dual calls):** requested for `overhead_label_place`, `level_vis_reset` and `levelrender_push_attachment`
(`R10\dual\requests.md`). Struck for the other eight: they draw, create or delete lights, move particles or read an open
TextFile, which the checker cannot copy; and for the 66 that byte-match.

**The scope ledger:** all 77 functions are ported. Every never-reached one of `reach-r6.md` has a caller in the source:
- the eight `cmd_*` through the console's command list (the round's `writer-console-scene` reaches them);
- `char_fog_set`, `fog_set_level_default` and `fog_restore_level_default` from `level_parse_table` (`+CharFog:`,
  `+Fog Near:` / `+Fog Far:`), when a level's table has the tags;
- `levelrender_fade_out_start` from `summon_create` for the four dragons (`spells.cpp`);
- `levelrender_get_flag_22fb6f7` from `gameplay.cpp`, while a timer nothing starts runs.

## What sees each function (Observed in `gr_trace.cpp` and `repro.cpp`)

The state trace hashes every object's `obj_flags`, every level object's `flags`, the characters' AI and the camera.
`GrTrace` hashes the calls into the back end with the fog, tint, colour and clip state.

| Seen by | Functions |
|---|---|
| both | `levelrender_render_scene`, `levelrender_fade_occluders`, `levelrender_build_draw_lists`, `levelrender_add_items`, `levelrender_add_containers`, `levelrender_add_lobjs`, `levelrender_apply_lobj_detail_flag`, `level_set_current_layer`, `levelrender_draw_list` (the character fog clears an object flag) |
| `GrTrace`: fog and view state | `levelrender_fog_enable`, `levelrender_fog_disable`, the `fog_set_*` setters, `fog_restore_level_default`, `fog_get_far_current` (shadows and snow), `detail_apply_level_settings`, `options_apply_detail` |
| `GrTrace`: what is drawn, in which order, with which alpha, lights and tint | `levelrender_add_character`, `_add_bone_attachment`, `_push_attachment`, `_add_lobj`, `_add_effects`, `_effect_apply_vis`, `_add_effect_entry`, `_sort_back_to_front`, `_rank_light`, `_setup_level_lights`, `_lobj_collect_projections`, `levelrender_level_load`, `_level_unload`, `levelrender_fade_out_start`, `levelrender_fade_reset`, `char_fog_*` (also which characters are culled: state), `hover_tint_*`, `fx_draw_flagged_particles`, `fog_layer_set_snow`, `fog_layer_snow_allowed`, the `level_vis_*` functions, `detail_levels_parse_table` |
| `GrTrace`: 2D drawing | `character_draw_overhead_bitmap`, the health bars, the overhead texts and labels (`overhead_label_place`, `overhead_label_slots_expire`), the speaker icons, the three lamp-glow functions |
| only when used | the eight console commands |
| neither | `levelrender_get_flag_22fb6f7`, `fog_get_near_current` (a debug text that no run shows; the cutscene saves the second), `overhead_label_slots_clear` (the slots expire by themselves), `levelrender_clear_draw_lists` (the next frame clears the lists before reading them): check mode and the difftest |

Two values are seen by no trace although their functions are: an entry's `depth` outside characters, and the sort key of
an entry of the attach and opaque lists (they are not sorted; only `dist < 20` is read). Check mode compares the whole
entry pool.

## The port

- **Data** stays C++'s, reached by its plain names; other units' records through byte offsets asserted in the header. The
  vfx records' pointer fields are 4 bytes, zero-extended.
- **Calls out** go through 115 shims `render_scene_cb_*`; trivial callees were written in Rust instead (`vector3::rotate`,
  `unrotate`, `distance_squared`, `lobj_from_index`, `lobj_index_out_of_range`, `lobj_get_bounding_sphere`,
  `Character::get_name`).
- **Calls inside the unit** are plain Rust calls (`levelrender_add_lobj` 465 million and `levelrender_rank_light` 52
  million calls over the scenarios of round 6).
- **C++ callers outside the unit** now cross into Rust for `char_fog_get_far` (`Character::is_in_view`, 22 million calls
  over the scenarios, about 32 a frame) and `fog_get_far_current` (2 million); the other exports run a few times a frame.
- **Build branches:** `FIXED_BUILD` K30 `BossHeight` (`Character::shown_height`, five sites) is ported; the sixth, the
  larger draw lists for `[Display] FieldOfView`, is the C++'s data. No `EXPERIMENTAL_BUILD` site.
- **TextFile locals** (`detail_levels_parse_table`, `level_vis_load`): the brief leaves functions with destructor locals in
  C++. These two are ported, with the constructor and destructor called through shims: the 64-bit build has no exceptions,
  so there is no unwinding to reproduce. `render_scope`'s destructor is empty.
- **The back end by `gr_screen.mode`:** the 64-bit build runs 0x68 (the OpenGL slot). The Glide and Direct3D cases are
  in the shim, in C++, unreachable in this build.

### Function ledger

Check mode runs the Rust first, writes the snapshot back, runs the C++ and compares.

| Form | Functions |
|---|---|
| compared (47) | the setters and getters of the fog, character fog, fade, hover tint, snow and vis-set state (26); `level_vis_reset`, `levelrender_apply_lobj_detail_flag`, `levelrender_fade_occluders`, `levelrender_add_lobjs`, `levelrender_add_lobj`, `levelrender_build_draw_lists`, `levelrender_add_character`, `levelrender_add_bone_attachment`, `levelrender_push_attachment`, `levelrender_add_items`, `levelrender_add_containers`, `levelrender_add_effect_entry`, `levelrender_effect_apply_vis`, `levelrender_sort_back_to_front`, `levelrender_rank_light`, `overhead_label_slots_expire`, `overhead_label_slots_clear`, `overhead_label_place`, `levelrender_draw_speech_text`; and `level_set_current_layer` and `detail_apply_level_settings` when the call does not change the camera mode |
| trace-only (30) | `levelrender_render_scene`, `levelrender_draw_list`, `levelrender_lobj_collect_projections`, the five other overhead drawing functions, the three lamp-glow functions, `fx_draw_flagged_particles`, `levelrender_fog_enable` and `_disable` (they draw or set the back end's state); `levelrender_add_effects` (it moves particles); `levelrender_setup_level_lights` (it creates lights); `levelrender_level_load`, `_level_unload`, `detail_levels_parse_table`, `level_vis_load`, `level_vis_parse`, `options_apply_detail` (files, memory); the eight console commands |
| left in C++ | the dynamic initialisers of the eight `console_command` objects and the three empty initialisers |
| not ported | none |

A trace-only function runs the C++ in the check build, and its calls to the unit's other functions are compared as
outermost calls. The snapshot of the list builders covers the counts, the cursor, the pool after it, the lists' tails, the
lamp glows, and every active object's `obj_flags` and `ai.flags`; the level objects' flags and render records have a side
buffer (`lobj_side`), because a level has thousands. The callees of the compared paths that write outside it are
idempotent within a frame: `Character::get_move_fade_alpha` frees a finished fade, and the bone functions fill a cache.
No sampling was needed: the most frequent comparisons are about 75 light rankings and 32 fog queries a frame.

### Coverage classes

Class (a) needs the game agent's comparison (settled against `--rust`), not run yet on 2026-12-18 at 18:25.

| Class | Functions |
|---|---|
| (a), reached by the scenarios of `reach-r6.md` | 64 |
| (a), reached by the round's new scenarios | the eight `cmd_*` (`writer-console-scene`, which ran and repeated on the plain build) |
| (a) if the dragon scenarios run (`writer-scene-dragon-forest`, `-jade`), and (b) | `levelrender_fade_out_start` |
| (b), difftest with a caught mutant | `char_fog_set`, `fog_set_level_default`, `fog_restore_level_default`, `levelrender_get_flag_22fb6f7` |
| (c) | none |

Every function also has a mutant in the difftest.

## Check results (Observed, 2026-12-18)

| Check | Result |
|---|---|
| `cargo test --release` | 226 passed, 5 of them new |
| Strict sweep of the unit, after the pool fix | 66 match, 11 differ, 0 lost |
| `tools/rust-render_scene-difftest.mjs`, 770,000 cases, seeds 1, 2 and 3 | 0 differences |
| the same with `--check-glue`, 154,000 cases (the check build's own wrappers and snapshots) | 0 differences, no `differs` line |
| `--mutate all`, 77,000 cases each | 75 of 77 caught. The two missed (`levelrender_add_items`, `levelrender_add_lobj`) changed an edge the random world seldom meets; replaced by stronger ones, both caught (39 and 2 differences in 1,000 calls each) |
| Link builds | by the game agent / the lead (the lead's decision, 18:13). An earlier `--rust` link of this module, before the pool fix and the helper's merge, gave unresolved 0; multiply defined 0 |

Not done here: no game run, no `--rust-check` link, no speed measurement.

## Traps (Observed)

- **`rotate` and `unrotate` are both used:** the overhead bitmap turns the head's offset with `rotate` (the rows), every
  effect with `unrotate` (the columns). The original does that too.
- **The glow loops keep a slip of the original:** `lamp_glow_update_effects` skips the attach entry whose index equals the
  index in the sorted list. Kept.
- **`vector3` by value** is a pointer to a copy in the Win64 ABI (its copy constructor is user-written), so
  `rs_render_scene_levelrender_add_effect_entry` takes `const vector3 *`.

## The draw-entry pool in the 64-bit build (D27750, to renumber at merge)

**The fault (Observed in the code).** `levelrender_entry_pool` had 0xc800 bytes in every build, but its entries hold
pointers, so they grew. Past the limit the allocation fails and the object is not drawn that frame.

| Entry | Sum.exe, bytes / capacity | 64-bit before | 64-bit now |
|---|---|---|---|
| plain (object, level object, item, container) | 16 / 3,200 | 24 / 2,133 | 24 / 4,266 |
| attachment | 76 / 673 | 96 / 533 | 96 / 1,066 |
| effect | 28 / 1,828 | 40 / 1,280 | 40 / 2,560 |

**The fix**, its own commit, at the lead's request: `LEVELRENDER_POOL_SIZE` is `POOL64(0xc800)`. The only test for a full pool
(`LEVELRENDER_ALLOC`) compares bytes with the same constant, and the three lists' caps in `FIXED_BUILD` derive from it, so
both follow. Shipped and 32-bit builds keep 0xc800. The Rust's constant is asserted against the C++'s in the glue header,
with the capacity of each kind.

**The difftest** fills the pool through the three builders on both sides: the entry at Sum.exe's capacity is kept, and both
sides stop at the same entry with the same pool. Observed: entries 3,200, 673 and 1,828 kept; both sides stop at 4,266, 1,066 and 2,560.

**How near the old limit any run came:** not near it. The game logs of rounds 3 to 10 hold 16,053
five-second "draw lists peak" reports from 3,138 runs (Observed, read on 2026-12-18): at most 364 sorted, 142 opaque and 633 attach
entries, and at most 767 for the three peaks of one report together, against 2,133 plain entries before the fix. The
reports count entries, not bytes: 767 entries pass the old 51,200 bytes only if well over half of them were attachments
(props in hands), which no scene has (Inferred). So no run so far dropped an object, and the fix should change no baseline. The check build also reports its exact high-water mark, in this build's
bytes and in Sum.exe's, at the end of the `rust render_scene:` total line.

**The other raw buffers of the 24 rendering units (Observed):** none has the fault. `s3d`'s level pool already uses `POOL64`;
`gr_poly_buffer` holds modes, ints, floats and vectors; `bm_name_pool` text; `s3d_lightmap_buffer` texels. This unit's other
arrays are typed, so their capacity does not depend on the pointer size.

What the lead must run: `R10\game\requests.md`.
