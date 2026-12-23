# Round 15: the rewiring of the glue (design, step 0, 2026-12-23)

**Summary.** The class D glue (5,697 functions: a Rust module calls C++ glue that leads back to Rust) can be rewired Rust to Rust by a tool
for about **86%** of its functions, in the form round 12's pilot used for `ls_common` (`tools/glue-collapse.mjs`: a `link_name` on the Rust
declaration, the C++ definition compiled out). The rewiring **must not change `--rust` or `--rust-check`**: check mode runs through those
same callbacks, and its record-and-replay breaks when the Rust calls its target directly (**Observed**, difftest below). So every rewire sits
under the calling module's `retired_<m>` cargo feature and `RUST_<M>_RETIRED` define, which only `--retire` sets. Class B (2,075 C++ to Rust
forwarders) needs no rewrite: each vanishes once no live C++ refers to it, which the census decides after the D rewiring.

## 1. Check mode runs through the callbacks (Observed)

Read on 2026-12-23 (main 60b12cbb), three kinds of glue:
- **Stateful, C++ first, replayed (round 7 on): `modern/rust_input_os.cpp`.** Every world call the Rust makes goes through a shim
  `input_os_w_<call>` (`WL_CALL`): in `--rust` it makes the call (`wl_pre` returns true when the context is not in replay); in `--rust-check`
  the C++ runs first and records each world call (arguments, result, out-bytes, the bytes its call-backs changed), then the Rust runs in
  replay and the same shim returns the C++'s record without making the call. Census class D for these shims (`input_os_w_movement_init`,
  `input_os_w_timer_get`, ...): their target in `--rust` is another module's Rust. `rust_mem_time.cpp`, `rust_registry.cpp`,
  `rust_main_loop.cpp`, `rust_options.cpp`, `rust_dialogue.cpp` use the same device or its "dry" form (below).
- **Stateful, Rust first, compared: `modern/rust_goals_doors.cpp`, `rust_ai_think.cpp`.** The callbacks (`goals_doors_cb_is_mode`,
  `goals_doors_cb_living_from_handle`, ...) call the game's public names. In `--rust` those are one-`jmp` forwarders to Rust; in `--rust-check`
  they are the check wrappers, whose depth guard (`RG_NESTED`) sends a nested call straight to the C++ body. So the same callback leads to
  Rust in `--rust` and to C++ in `--rust-check`; the header lists the callees that run twice and are therefore restricted to getters.
- **Interface, with "dry" shims: `modern/rust_ui_core.cpp`.** During a compared call's Rust side the outside effects (`game_play_sound`,
  `game_pause`, `game_unpause`, `hud_drag_icon_begin`) go through shims that count and do nothing (`dry`); the C++ side makes them.
- **Rendering: `modern/rust_render_scene.cpp`.** Rust first and compared for setters, getters and list builders; everything that draws is
  trace-only (the C++ alone). Its callbacks reach the other rendering modules' public names, as goals_doors's do.

**The experiment (Observed 2026-12-23 16:23, `tools/rust-input_os-difftest.mjs` in check mode, the fake world, 2 seeds x 20,000 cases).**
A copy of the difftest built `input_os.rs` with one callback declaration rebound to its target, as the rewiring would
(`#[link_name = "<target>"] fn input_os_w_<call>`), nothing else changed:

| Build | Differences |
|---|---|
| unchanged | 0 |
| `input_os_w_timer_get` bound to `timer_get` | **5,604** (`key_mark`, `key_on_keydown`, `key_msg_handler`, `camera_key_yaw`, ...: "world call 1: rs LeaveCriticalSection cpp timer_get", and the key times off by the fake clock's second advance) |
| `input_os_w_movement_init` bound to `movement_init` | **590** (`slew_set_enabled`, `cmd_slew`: "world calls: cpp 1, rs 0") |

The Rust replay no longer takes the C++'s record and makes the world call a second time. In the game the second call would be a real clock
read, a second `movement_init`, a second message pump. In the Rust-first modules a rewired callback would run the target's Rust where the
replay expects the C++ body, outside the depth guard, and in ui_core it would skip the dry shims, so a sound would play twice.

**The rule (for the rewiring tool and the lanes):**
1. A rewire of a callback declared in module M's Rust is compiled **only with `retired_<m>`** (Rust: `#[cfg_attr(feature = "retired_<m>",
   link_name = "<target>")]` on the declaration's own line, so no line moves and the normal builds' panic locations stay byte for byte) and
   its C++ definition only goes under **`#ifndef RUST_<M>_RETIRED`**. `--rust` and `--rust-check` keep every callback. `link-build` already
   refuses `--retire` with `--rust-check`.
2. The target is the Rust export that the callback reaches **in the `--rust` build through single `jmp`s only** (read from the machine code,
   not from names). A chain that passes a run-time switch or an instrument (the SoundTrace hooks `sl_call` in `modern/sound_trace.cpp`,
   `RustTraces` in `rust_traces_b.cpp`, `RustHost`'s `cpp_*` choice, `rc_divert` in the round 1 modules, `RustHarness`) is not collapsed to
   the Rust behind it: that would drop the trace lines or the switch. Its rewire waits until the instrument or switch is Rust (the harness
   lane), and is then keyed on both features (`all(feature = "retired_<m>", feature = "retired_<x>")`).
3. A callback that other C++ also refers to keeps its C++ definition (the Rust side may still be rewired); a forwarder whose only callers
   were rewired callbacks is left for the census to drop (rule for class B, below).
4. Each module with rewires gets its `retired_<m>` feature in `src/rust/pathfinding/Cargo.toml`, and `link-build` passes it for every module
   in `--retire` that has one (today it passes only `retired_ls_common` and the host parts': `retireFeatures`, tools/link-build.mjs).

## 2. What the callbacks are (Observed counts; the --rust build of main, 2026-12-23 12:35, and the --retire 80 census)

Input: `tools/cpp-census.mjs ... --rest --glue FILE` (new, this step): one line per live glue function with its class, instructions,
symbol, its Rust callers and what it refers to. Run on the `--retire` 80 exe it lists **9,848** functions, the census's classes exactly
(D 5,697, B 2,075, G 887, A 609, I 177, F 134, K 114, H 53, E 48, J 40, C 14). `tools/glue-collapse.mjs` was then run over the 118
modules of the `--rust` build (read only; 113 have a glue object of that name, the other five, `ds_trace` and four host parts, keep their glue
under other names): **6,425** callbacks their Rust calls, **4,054** collapse.

The class D functions by what the machine code shows:

| Pattern | D functions | Tool | What the direct call needs |
|---|---|---|---|
| a chain of single `jmp`s into a Rust export (`options_cb_mouse_is_down` > `mouse_is_down` > `rs_input_os_mouse_is_down`) | **3,849** | yes (`glue-collapse --write`) | nothing: the same declaration binds to the export (a pure `jmp` chain passes the registers untouched, so the ABI matches) |
| the Rust declares the C++ public name itself, a one-instruction forwarder (`_ZN8ai_state5resetEv` from `editor_world`, `_Z13int_to_stringPcii`, `operator new`/`delete` into `rs_allocators_*`) | **711** of 769 that glue-collapse does not see | yes, once glue-collapse also follows declarations with a `link_name` and the Rust files outside `src/<m>.rs`/`src/<m>/` (editor_*, ls_* levels, traces_a, movies, console_saves, gl_backend) | the same `link_name` change |
| adjusts the arguments, then jumps (`add rcx, 0x348; jmp` for `c->ai.reset()`; `GameTimer::SetTimeout` on a member) | **362** | yes, generated | a small Rust function: `unsafe extern "C" fn cb(c: P, ..) { rs_x(c.byte_add(OFF), ..) }`; the offset read from the code, named after the field by the reviewing lane |
| a hop is a hook or switch (rule 2: SoundTrace's `sl_call` around `snd_*`, `exp_repro_epoch` behind `RustTraces`, `living_combat::attack_rating` behind `rc_divert`) | **85** | listed, not written | waits for the harness lane, then the same as the first row (the target is the instrument's Rust entry, not the bare export) |
| own work (a field read, a conversion, a loop, a variadic log: `rs_ls_core_cb_display_name`, `host_keys_c_log`, `scene_effects_cb_poly_texture`) | **559** | no | a Rust body: an accessor on the `#[repr(C)]` mirror the module already has, or the target called with the conversion done in Rust; the variadic `modern_log`/`exp_log` callers need the non-variadic Rust log (plan, stage 2) |
| a method on a global object (`input_os_c_camera_set_input`: `lea rcx, game_camera; jmp`) | (in "own work") | could be | the export called with the Rust static's address |
| C++ also calls it (`char_harm_w_fx_stop_status_aura`, called by `living_entity.cpp`) | **73** | Rust side yes, C++ definition kept | the C++ definition stays until its C++ caller is retired |
| own work over 12 instructions, other | 58 | no | read one by one |

So a tool rewrites about **4,560 (80%) as they are and 4,920 (86%) with the generated adjusters**; about 640 (11%) are hand work and 85 (1.5%)
wait for the harness. The ratio is close to the pilot's (108 of 140 for ls_common, 77%). Instructions: class D is 13,383 in all; 4,718 of
its functions are one instruction.

**The sample (Observed, 50 class D and 30 class B drawn at random across modules, `cpp-census --glue` + glue-collapse; list in the step's
folder).** D: 34 collapse, 7 declared by the Rust under the C++ name (5 of them one `jmp`: `empty_function`, `gr_stop_instance`,
`int_to_string`, `levelrender_sum_point_lights`, `TextFile_Checksum`; `rect2d_overlap` 10 instructions, `vk_log` variadic), 2 adjust, 2 behind
an instrument (`exp_repro_epoch`, `modern_ft_table_open`), 4 own work, 1 also called by C++. B (who still refers to each forwarder): 25 only
other modules' glue and reference bodies (both gone once the D rewiring and `--retire all` are in), 4 multiplayer units (`mp_player_find_by_addr`
from `netpackets`, `party_remove_player` from `netsession`, `party_inventory_find_type_index` from `multitrade`, `File::write_uint8` from
`multisave`), 1 the SoundTrace hooks (`cpp_snd_calc_volume_3d`), 2 data only (`mainmenu_check_network_cb2` passed to Rust as a function-pointer
constant, `effect_object::deinit` in a virtual table).

## 3. Two whole modules (Observed, `glue-collapse --write`, then reverted)

| Module | Glue functions (census) | Callbacks its Rust calls | Collapse | By hand | The edit |
|---|---|---|---|---|---|
| `options` | 39: A 6, B 5, D 23, G 1, I 4 | 28 | 22 | 6: four behind SoundTrace (`snd_is_eax_enabled`, `snd_set_group_volume`, `eax_mute_reverb`, `eax_restore_reverb`), `lightmap_multitexture_supported` (adjust), `pxo_cfg_flags_ptr` (own work) | `options.rs` 22 declarations (one attribute each, no line moved), `rust_options.cpp` 30 lines under `#ifndef RUST_OPTIONS_RETIRED` |
| `ai_groups` | 44: A 5, B 5, D 30, E 1, G 1, I 1, K 1 | 32 | 26 | 6: `rand` (the harness's repro rand), `attack_rating` (`rc_divert` hook), four own work (`mp_local_flag1`, `player_flag4`, `cmd_help`, `cmd_status`) | `ai_groups.rs` 26 declarations, `rust_ai_groups.cpp` 29 lines guarded |

Each took the tool seconds. What it leaves per module is the hand list, the A reports (check mode's, compiled out with it), the B forwarders
(the census) and the build: the `retired_<m>` feature, a `--retire` build and the scenarios. Not built or run this step (Inferred: the pilot's
108 rewires linked with unresolved 0 and played four scenarios identically).

## 4. Class B: no rewrite, a census question

A forwarder C++ to Rust (`bm_set_reduce_textures` > `rs_bitmaps_set_reduce_textures`) vanishes when nothing live refers to it. Its referrers
are other glue (gone with the D rewiring), reference bodies (gone with `--retire all`), multiplayer (the stubs, `round15-stubs.md`, call the
Rust names directly), the harness (its lane), virtual tables and function-pointer constants (the 26 live vtables become `#[repr(C)]` tables,
the plan's stage 2). The lanes put B definitions under `#ifndef RUST_<M>_RETIRED` only for the functions the census of the rewired exe calls
dead; the agent's Sum.exe-address commands reach retired names through link-build's `/alternatename` aliases, as today.

## 5. The tool (proposal for the stage 1 rewire lane)

`tools/glue-rewire.mjs` (glue-collapse grown up; glue-collapse stays as the pilot's record):

```
node tools/glue-rewire.mjs BUILDDIR --glue GLUE.tsv [--modules a,b|all] --plan OUT/      # read only: one patch list per module
node tools/glue-rewire.mjs BUILDDIR --apply OUT/<m>.tsv [--kinds jmp,name,adjust]       # writes the reviewed kinds into the sources
```

- **Input:** a finished `--rust` build (never `--rust-check`, whose chains run through the check wrappers) and the census's `--glue` list of
  the current `--retire` exe (which glue is still live).
- **Per module, `OUT/<m>.tsv`:** one row per callback: kind (`jmp`, `name`, `adjust`, `hook`, `work`, `cpp-also`), the Rust file and line of
  its declaration, the C++ file and lines of its definition, the chain, the target export, for `adjust` the offset and the generated Rust, for
  `hook` the instrument it passes. A summary `OUT/summary.txt` with the counts above. The lanes review the rows, not the diff.
- **`--apply`:** for `jmp` and `name` the attribute on the declaration's line and the `#ifndef RUST_<M>_RETIRED` guard (as glue-collapse);
  for `adjust` the generated function under `#[cfg(feature = "retired_<m>")]` beside a `#[cfg(not(...))]` declaration; adds the Cargo
  feature. Never `hook`, `work` or `cpp-also`.
- **Checks it runs:** after `--apply`, the normal `--rust` library is byte-identical (cargo builds it without the feature: the pilot's check),
  and the `--retire` build links with unresolved 0; then the census on the new exe gives the class counts per module, which must fall by the
  rows applied.
- **Fixes over glue-collapse:** follow Rust declarations that already carry a `link_name` or use the C++ mangled name (the 769), read every
  Rust file of the module (not only `src/<m>.rs` and `src/<m>/`), recognise the instruments' hooks by symbol (`sl_call`, `rc_divert`,
  `modern_rust_traces`, `cpp_*` host switches) instead of calling them "not one jmp".

## Open

- The 85 behind instruments: after the harness lane, one more `--plan` pass.
- The adjusters' offsets are read from the code; a lane should name each field (the generated comment says which).
- Not measured: the D callbacks of modules the census's rule of thumb calls D but whose Rust declares them through a function-pointer table
  (`rs_mainmenu_cb_network_cb` style constants, class G/data): listed by the tool as `work`.
