# fx (Rust port round 5, 2026-12-15)

*Renumbered at the merge (2026-12-15): D27540-D27547 are now D27220-D27227, in DECISIONS.md; this page uses the new numbers ("to renumber at merge" below is the text as written).*

Unit: `src/decomp/game/unnamed_fx_0x489c40.cpp` (Sum.exe 0x489c40-0x48d7bf): the game's effect objects (the pool of 48,
the active list, the 20 character links, the per-frame update `fx_frame` with its 17 kinds, the missiles, every fx_*
creator, the status holders and stone effects, the cutscene pause) and the blob shadow bitmaps. 1,537 code lines
(non-blank, not a `//` comment, not a preprocessor line); 1,431 of them in the 54 ported functions (both branches of
the `MODERN_BUILD` fixes counted).

Files: `src/rust/pathfinding/src/fx.rs` (2,176 code lines), `src/decomp/modern/rust_fx.cpp` (glue),
`src/decomp/include/engine/rust/fx_rust.h` (layout asserts, cpp_ / rs_ declarations), the rename windows in the unit,
`tools/rust-fx-difftest.mjs` with `src/rust/pathfinding/src/fx/{difftest.cpp,difftest_root.rs}`, the scenario
`tools/repro/fx-firewall-areas.txt` (queued for the game agent, not run by me).

## Times (from `date`, 2026-12-15)

| Step | Time |
|---|---|
| Start (step 0: 3dfb832 is an ancestor; Sum.exe and hybrid-addrs.txt copied) | 21:25 |
| Pre-port check done, the C++ fix commits (1ca2650 D27220-D27226, 4234c75 D27227) | 21:35 / 21:45 |
| First build of the Rust (`cargo check`, the crate with fx.rs) | 21:54 |
| Difftest built, 0 differences (100,000 cases seed 1, 300,000 seed 7) | 22:13 |
| All checks done (mutants, check-glue, sweep, four builds) | 22:50 |
| End | 22:52 |

## Pre-port check (rust-port.md, "Before porting a module")

1. **Open functions (Observed, 2026-12-15).** Five of the 57 functions in `vc6-matches.txt` do not byte-match:
   `fx_frame` 0x48a230, `fx_update_missile` 0x48b7a0, `fx_missile_hit` 0x48bac0, `fx_create_spell_effect_facing`
   0x48c8a0, `fx_find_spawn_point` 0x48d2b0. All five are tagged `likely`; so are the two empty hooks (folded into
   0x4f13e0, not ported). No `unsure`.
2. **Read against the disassembly (Observed).** For each of the five, the x87 instructions and calls of our VC6
   listing (`vc6-compare --keep`) were set beside Sum.exe's (`asm.mjs fn`; a scratch script that drops operand-less
   instructions such as `fchs` and `fsqrt` from the VC6 column, so the alignment of `fx_frame`'s kind 3 / 13 and of
   the spawn point's turn is **Inferred**, not read instruction by instruction). Then every float expression of the
   unit, the matching functions included, was read in the clang x64 assembly of the unit (`-ffp-eval-method=double
   -O2`, the player build's flags) against the original, for the D27201 / D27208 kind of error.
   - **The 64-bit build only (`MODERN_BUILD`; the VC6 code was right). Fixed, as two commits before the port; the
     numbers are "round 5, fx, to renumber at merge"; DECISIONS.md is not edited.**
     - D27220 `shadow_create_blob_bitmap`: the binary keeps the scale `32 / (32 - i)`, the `fsqrt` and `v` on the x87
       stack until `_ftol` (0x489f5a-0x489fcd); the 64-bit build rounded each to float (clang even used `sqrtps`). A
       model of both forms gives 60 of the 65,536 pixels one step apart (Inferred). Nothing reads the 16 blob
       bitmaps (shadows use Shadow01.tga), so the game does not change.
     - D27221 `fx_update_missile`: `frametime * 20` (or 12) stays on the stack and each step component is multiplied by
       it unrounded (0x48b865-0x48b8a5); the 64-bit build stored `speed` as a float (`cvtsd2ss`, then `mulss`).
     - D27222 `fx_missile_hit`, the weapon trail: the binary scales by the unrounded `frametime * 20`, stores x and y,
       and adds z's product to `start.z` without storing it (0x48bcdf-0x48bd27); `operator*=` rounded both.
     - D27223 `fx_find_spawn_point`: `distance * fvec.x` stays on the stack for the forward and back ends
       (0x48d2c9); fz, rx, rz are stored. The 64-bit build rounded all four.
     - D27224 `fx_frame` kind 11 (the spell area): `fst` stores the radius and the compare with 5.003 uses the
       unrounded sum (0x48a8ed-0x48a906); the 64-bit build compared the stored float (clang's threshold constant
       `0x4014031250000001` is exactly that).
     - D27225 `fx_frame` kind 16: the binary expands `vfx_emitter_desc::get_length_seconds` without rounding its
       result and multiplies by the float constant 1/4800 (0x581ab4) and then 1000 (0x48b17e-0x48b18f). The 64-bit
       build rounded the inline's return and folded `1.0f / 4800.0f` in double (2.0833333333333335E-4 against the
       binary's 2.0833333837799728E-4).
     - D27226 `fx_is_finished`: `1.0f / 15.0f` folded in double; the binary multiplies by the float 1/15 (0x581a08).
     - D27227 `fx_update_missile`, the trail test `distance_squared(&pos, &start) >= 9`: the binary's
       `distance_squared` returns `vector3::len_sq`'s sum unrounded in st0 (0x4d9a80: x*x + y*y + z*z, no store);
       the 64-bit one rounds at the return. Expanded in the unit (the difference rounded per component, as
       `operator-` 0x45b6b0 stores it; the sum in double).
     - Verified in the recompiled assembly (Observed): the constants are now the float values, `speed` and `fx_` stay
       double, the radius compare is on the double. The strict sweep of the unit stays 52 matched, 0 lost.
     - **These change the plain 64-bit build** (missile steps, the area's last frame, an item effect's run time, a
       fading character's alpha, the spawn side): a plain-against-round-4 trace difference in a spell scene can come
       from them.
   - **Our VC6 build (not fixed; open).** `fx_update_missile`: our listing keeps the plane's `d` on the x87 stack and
     sums its terms (x + z) + y, where the binary stores `d` to a float (`fstp [esp+0x40]`) after summing
     (z + y) + x; the dot product of the turn test is also summed in another order ((x + z) + y against (y + z) + x).
     `fx_frame` kind 16: our VC6 folds `(1/4800) * 1000` into one constant (0.2083333), the binary multiplies twice.
     The 64-bit build has the binary's order in all three (Observed in its assembly), so the Rust is unaffected. A
     source form that VC6 compiles as the binary was not looked for (the binary calls `vector3__assign` out of line
     there, which our inline operator does not reproduce).
   - **Signed zeros, not fixed (Inferred, no value difference).** `fx_create_spell_effect_facing` and `fx_frame` kind
     13 build the right vector as `dir x up`; the binary stores a literal 0 for its y (folded), the 64-bit build
     computes `dir.z * 0 - dir.x * 0`, which is -0.0 when dir.z < 0 and dir.x >= 0. The trace hashes the effect
     object's orientation bits, so plain and the original could differ there in sign only; the Rust copies the
     64-bit form (the general cross in double).
   - **Found, not fixed (outside the unit, the class round 4's spells notes list):** `distance` and the other vector
     returns are rounded in both builds here (`distance` goes through `vector3::len`, D12900), so fx_frame's
     `distance(...) <= radius` and the spell area's `< 10` agree with the binary; `frand` is exact (a power of two).
   - Read-only claims of the check mode (Observed in the callees' C++): `obj_from_handle`, `living_from_handle`,
     `effect_get_base`, `effect_is_cutscene_base`, `vfx_instance::get_time_left` (float_max), `_stricmp`,
     `seg2d_intersect` write nothing; `pf_cells_along_segment` writes `pf_grid_cell_results` and `pf_grid_cell_count`
     (in the snapshot); the two hooks are empty.
3. **Undefined behaviour of the original (Inferred from the code), and what the Rust does:**
   - `fx_frame` collects the fire / blizzard / dark wall areas in `areas[10]` on the stack with no bound check. The
     Rust keeps up to 48 (the pool size) and counts every one past the tenth (event slot "areas past 10"); the C++
     writes past its array there.
   - `fx_create_world` stores a sky effect at `fx_sky_list[fx_num_sky]` with no bound (5 entries). The Rust writes
     there through a raw pointer, as the C++ does, and counts the writes past the fifth ("sky list past 5").
   - `fx_find_spawn_point` reads `pf_grid_cell_results[j]` for every j below the returned count, unbounded (100
     entries): raw pointer reads in the Rust too.
   - NULL reads without a test, the same crash in both languages: `fx_is_finished` (the instance, and the base when
     progress is asked for), the missile spell part (the instance, and the target when it is gone), FX_FILL_HIT of
     kinds 12 and 14 (the spell effect record, network game only), kind 1 / 2 / 10 / 5 / 6 / 12 / 15 (the instance),
     the spell area's `c->is_enemy` (a caster that is gone), the area loop's `it->charge_effect`, `node_descs[i]` of a
     NULL table for i > 0. The 64-bit `desc && ...` test is on the 32-bit pointer sum (PTR32), which the Rust copies.
   - `fx_new` keeps the slot's last spell in the original (G271); the 64-bit build has FIXED_BUILD's -1, and so does
     the Rust. `fx_frame`'s area loop has FIXED_BUILD's G270 (a gone caster is skipped). `fx_disable_by_effect_name`
     has C272's guards.
   - `effect_object::target` is an int holding an ItemType pointer (`character_equip_item_fx` truncates it, the
     readers sign-extend it: `movsxd`). That needs the image below 2 GB (link-build's `--image-base 0x400000`), as
     the PTR32 fields of the vfx records do; the Rust does the same truncation and sign extension.
4. **Step 4 (dual calls against the original): request to the lead.** The checker runs our VC6 build against Sum.exe,
   so it can see the three VC6 differences above; D27220-D27227 are 64-bit only and invisible to it. It copies
   `.data` / `.bss` (the effect pool is in `.bss`) but not the heap; whether the vfx instances live in a static pool
   is Unknown, so a difference in an instance's own records would be the copy, not the code. Requested
   (`[Hybrid] Dual=`, kind in brackets):
   - `fx_update_missile` 0x48b7a0 (`b`): save 19 (Pyrul's fireballs, spell 0x4e) and 08 (the Giant Salamanka's
     missiles). The plane and turn tests of our VC6 build; a difference only near a missile's arrival (Inferred).
   - `fx_find_spawn_point` 0x48d2b0 (`v`, draws `rand`): no scenario of the preliminary reach calls it (0 calls), so
     listed for a run that does (spell_cast_execute's near effects, spells.cpp 1402 / 1687; which save casts one is
     Unknown). Its shape is `likely` and its turn was not read instruction by instruction.
   - Struck: `fx_frame` 0x48a230 (it loads and frees vfx instances, creates effects and avoidance areas: heap and
     file work the checker must not list), `fx_missile_hit` 0x48bac0 (its only caller is fx_update_missile, and calls
     inside a check run unchecked: it runs inside fx_update_missile's check above), `fx_create_spell_effect_facing` 0x48c8a0 (creates an object and loads
     its effect), and the 52 byte-matching functions (identical to the original by the sweep).

## Function ledger

Check mode: C = compared (both sides, snapshot), T = trace-only (the C++ alone in `--rust-check`). Coverage (the
rust-port coverage rule): (a) reached in a scenario, from the round's **preliminary** `reach.md` (the game agent,
2026-12-15 22:15: 40 of about 86 scenarios on the C++ coverage build; a function never reached there may be reached by
a later scenario), to be confirmed by the lead's plain / `--rust` trace runs; (b) the difftest, its per-function
mutant caught. Hot in the reach: `level_light_get` 6.2 million calls (compared: no snapshot range, a pure lookup),
`fx_update_instance` 1.3 million, `fx_stop_status_aura` and `fx_stop_status_effects` about 1.0 million each (trace-only). Every ported function has its mutant in the difftest. "What the trace sees": the state trace hashes
every non-living object's handle, type, position, orientation and flags (the effect objects among them), the
characters (flags, statuses, HP ...), the spell records and the rand state; not what is drawn (instances, glows,
alpha, bitmaps).

| Function | Address | Mode | Trace sees | Coverage |
|---|---|---|---|---|
| fx_alloc | 0x489ce0 | T (obj::link_new: the objects module's slots) | the new object | (a) beyond load in the reach, (b) |
| obj_from_handle_b | 0x489f00 | C | nothing (a lookup) | (a) beyond load in the reach, (b) |
| shadow_create_blob_bitmap | 0x489f10 | T (bm_create) | nothing (bitmaps never drawn) | (a) at load / exit (load/exit only in the reach), (b) |
| shadows_init | 0x48a060 | T | nothing | (a) at load / exit (load/exit only in the reach), (b) |
| fx_lists_init | 0x48a090 | C | indirectly (links) | (a) at load / exit (load/exit only in the reach), (b) |
| fx_shutdown | 0x48a0e0 | T | nothing (exit) | (a) at load / exit (load/exit only in the reach), (b) |
| fx_destroy_all | 0x48a0f0 | T (deinit) | objects gone | (a) beyond load in the reach, (b) |
| fx_level_enter | 0x48a190 | T (lamp glows) | nothing | (a) beyond load in the reach, (b) |
| fx_sky_list_clear | 0x48a1a0 | C | nothing | (a) beyond load in the reach, (b) |
| fx_level_leave | 0x48a1d0 | T | objects gone | (a) beyond load in the reach, (b) |
| fx_sky_list_clear_thunk | 0x48a1f0 | C | nothing | (a) beyond load in the reach, (b) |
| fx_level_restart | 0x48a200 | T | objects gone | (b) only: never in the preliminary reach |
| fx_frame | 0x48a230 | T (everything) | positions, orientations, flags, hits, statuses | (a) beyond load in the reach, (b) |
| fx_bind_character_tags | 0x48b690 | T (vfx bind) | nothing (drawn) | (a) beyond load in the reach, (b) |
| fx_update_instance | 0x48b750 | T (vfx process) | the done test's stop flag | (a) beyond load in the reach, (b) |
| fx_update_missile | 0x48b7a0 | T (vfx process, hits) | the missile's position and orientation | (a) beyond load in the reach, (b) |
| fx_missile_hit | 0x48bac0 | T (hits) | the hit, the stop | (a) beyond load in the reach, (b) |
| fx_count_spells_1a_1d_4e | 0x48bd40 | C | through the AI's choice | (a) beyond load in the reach, (b) |
| fx_add_effect | 0x48bd80 | T | the new object | (a) beyond load in the reach, (b) |
| fx_create_instance | 0x48bdc0 | T (vfx_load, glows, deinit) | the new object | (a) beyond load in the reach, (b) |
| fx_attach_to_character | 0x48c080 | T | the new object, the link flag | (a) beyond load in the reach, (b) |
| fx_create_at_camera | 0x48c140 | T | the new object | (a) at load / exit (load/exit only in the reach), (b) |
| fx_create_missile | 0x48c220 | T | the new missile | (a) beyond load in the reach, (b) |
| fx_new | 0x48c3e0 | T | the new object | (a) beyond load in the reach, (b) |
| status_effect_update_fx | 0x48c470 | T | the new object | (a) beyond load in the reach, (b) |
| fx_create_ground_effect | 0x48c540 | T (sound) | the new object | (a) beyond load in the reach, (b) |
| fx_create_status_effect | 0x48c5c0 | T | the new object | (b) only: never in the preliminary reach |
| fx_create_spell_area | 0x48c630 | T | the new object, later the hits | (b) only: never in the preliminary reach |
| fx_create_spell_effect_near | 0x48c800 | T | the new object | (b) only: never in the preliminary reach |
| fx_create_spell_effect_facing | 0x48c8a0 | T | the new object (orientation, sign of zero) | (b) only: never in the preliminary reach |
| titus_rock_erupt_fx | 0x48c9a0 | T | the new object | (b) only: never in the preliminary reach |
| character_equip_item_fx | 0x48ca40 | T | the new object | (b) only: never in the preliminary reach |
| fx_create_spell_effect_at | 0x48cab0 | T | the new object | (a) beyond load in the reach, (b) |
| summon_spawn_effect | 0x48cb40 | T (avoidance area) | the new object | (a) beyond load in the reach, (b) |
| fx_get_status_holder | 0x48cc60 | T | the new object | (a) beyond load in the reach, (b) |
| status_stone_fx | 0x48cd20 | T | the new object | (a) beyond load in the reach, (b) |
| fx_stop_status_effects | 0x48cdf0 | T (sounds) | flags | (a) beyond load in the reach, (b) |
| fx_stop_status_aura | 0x48ce50 | T | flags | (a) beyond load in the reach, (b) |
| fx_create_world | 0x48cea0 | T | the new object | (a) beyond load in the reach, (b) |
| fx_set_target | 0x48cf50 | C | through the hits | (a) beyond load in the reach, (b) |
| fx_stop | 0x48cf80 | T (sound delete) | flags | (a) beyond load in the reach, (b) |
| fx_destroy | 0x48cfc0 | T (deinit) | object gone | (a) beyond load in the reach, (b) |
| fx_is_finished | 0x48d000 | C | through kinds 5 / 6 (alpha, drawn) | (a) beyond load in the reach, (b) |
| fx_remove_missiles_from | 0x48d0a0 | T (spell missiles, vfx stop) | spell records | (a) beyond load in the reach, (b) |
| fx_end_owned | 0x48d100 | T | objects | (a) beyond load in the reach, (b) |
| level_light_get | 0x48d180 | C | nothing (lights) | (a) beyond load in the reach, (b) |
| fx_summon_hook_stub | 0x48d1b0 | C | nothing | (b) only: never in the preliminary reach |
| fx_link_character_obj | 0x48d1d0 | C | the character's link flag | (a) beyond load in the reach, (b) |
| fx_link_character | 0x48d280 | C | the character's link flag | (a) beyond load in the reach, (b) |
| fx_find_spawn_point | 0x48d2b0 | C (rand in the snapshot) | the effect's orientation, rand | (b) only: never in the preliminary reach |
| fx_disable_by_effect_name | 0x48d660 | C | flags | (a) at load / exit (load/exit only in the reach), (b) |
| fx_pause_for_cutscene | 0x48d6d0 | C | flags | (a) beyond load in the reach, (b) |
| fx_destroy_spell_effects | 0x48d720 | T (deinit) | objects gone | (a) beyond load in the reach, (b) |
| fx_resume_after_cutscene | 0x48d770 | C | flags | (a) beyond load in the reach, (b) |

Left in C++ (with the reason): `effect_object::effect_object` and `~effect_object` (constructor and destructor),
`effect_object::deinit` (a virtual method; the Rust calls it through `rs_fx_cb_deinit`, a virtual call), the four
static-initialiser functions each of `fx_active_list` and `fx_pool` (compiler-generated, with the `eh vector
constructor iterator`), and `fx_link_hook` / `fx_summon_hook` (empty; folded into the shared empty function 0x4f13e0
in the binary, so they have no address of their own; called through shims). `fx_missile_spell_part` (an inline
helper of ours, not a function of the binary) is ported inside `fx_missile_hit`.

Counts: 54 ported, 15 compared, 39 trace-only. Coverage: (b) all 54 (mutants below); (a) 45 by the preliminary reach
(39 beyond load, 6 at load or exit only), to be confirmed by the lead's plain / `--rust` runs; 9 (b) only (never in
the preliminary reach: character_equip_item_fx, fx_create_spell_area, fx_create_spell_effect_facing,
fx_create_spell_effect_near, fx_create_status_effect, fx_find_spawn_point, fx_level_restart, fx_summon_hook_stub,
titus_rock_erupt_fx; I wrote no scenario for them: the scroll or spell that would reach the curse areas, the light
status and the near effects is not known to me, and a harness `spellhit` needs a character address read in a run); (c) none as a whole function, but **the network branches**
(`game_flags & 2`: FX_FILL_HIT in kinds 11, 12, 14 and the missiles, the spell area's parameter targets) are reached
by no single-player scenario (Inferred): they are covered by the difftest only (2,557 of the 100,000 cases' frames
ran with the bit set).

## Traps (Observed in the clang x64 assembly, 2026-12-15)

- `camera_view_pos` / `camera_view_orient` are macros for `game_camera.view_pos` / `view_orient` (D2205), not
  symbols: the Rust reads them through two shims.
- `Character::get_hit_by_spell`'s last parameter is an int (`preloaded`, D25504), not a bool; the shim and the Rust
  pass 1.
- `fx_frame` kind 16's `if (!base) break;` leaves the switch (no follow, no dead test, but the area switch runs);
  `goto follow` skips only the timer test, which is false there anyway.
- `fx_lists_init` empties the active list (it is not only the links).
- The bit-field word at +0xd8: `fx_flags` (17 signed bits) is set and tested by masks on the whole word, `hit_count`
  (3 bits) wraps, `_bits20 = 0; _bits24 = -1` keep the low 20 bits.
- `fx_create_instance`'s node descriptor test `desc && ...` is on the 32-bit pointer sum (PTR32 arithmetic), so a
  NULL table is caught only for node 0.
- The spell_hit of FX_FILL_HIT: the constructor's values, then the record copy at +0x2c (D27205); the pad at +0x1c is
  never written (the consumer reads the named fields). The difftest's mock logs the named fields and the 13 words.
- `effect_object::target` is sign-extended when read as a pointer (`movsxd [rsi+220]`).
- The difftest links at image base 0x400000 (PTR32 and the int target); `fx_lists_init` had to run before the pool
  is linked in the test's world (first version: an empty active list, fx_frame tested nothing).

## Check results (Observed, 2026-12-15)

| Test | Result |
|---|---|
| `cargo test --release` (src/rust/pathfinding) | 134 passed (4 of them fx) |
| Difftest, seeds 1 and 7 | 0 differences in 100,000 + 300,000 cases; every kind 0-16 (and 17-19) of fx_frame about 9,300 times per 100,000 cases; 2,557 frames with the network bit |
| Mutants (`--mutate all`, 20,000 cases each) | 54 of 54 caught (16 to 786 differences in the function's own calls). Three first versions crashed both builds (a NULL object after the mutation: obj_from_handle_b, fx_summon_hook_stub, fx_link_character) and were rewritten; obj_from_handle_b's second version was too rare (0 of 300 calls) and its third is caught (349 of 1,542) |
| Difftest `--check-glue` | 0 differences in 100,000 cases; the wrappers counted 0 |
| Mutants through the check wrappers (`--check-glue --mutate all`) | 14 of the 15 compared functions caught; fx_summon_hook_stub NOT CAUGHT there, as expected: its mutant writes the object's kind, which the real function never writes and so the snapshot does not hold (caught by the plain difftest); the 39 trace-only NOT CAUGHT, as expected |
| Strict sweep of the unit (`VC6_STRICT=1 --only unnamed_fx_0x489c40`) | 52 match, 5 differ, 0 lost after the fixes and again on the final tree with the rename windows |
| Builds (through the lock) | `--rust` and `--rust-check` (64-bit experimental clang), plain x64, `--config fixed` (VC6): unresolved 0, multiply defined 0 each; the `.addr` written beside both Rust exes. The unit's clang warnings are the 13 it had before (the int that holds an ItemType pointer). The 32-bit clang build was not built (MODERN_BUILD there too: the fixes keep doubles on the x87, the binary's values; Inferred) |

## What the lead must run

- The full sweep and check.mjs at the merge.
- `node tools/rust-fx-difftest.mjs`, `--check-glue`, `--mutate all`.
- The scenarios that reach the unit (every spell scene; Pyrul and the Giant Salamanka for the missiles; the cutscene
  ones for the pause; Titus for the rock eruption), plain against `--rust` and `--rust-check`, and
  `fx-firewall-areas` (queued). **D27220-D27227 change the plain 64-bit build**: compare against a plain build of
  this branch, not round 4's traces.
- The `rust fx:` report lines (`NOT CALLED`, `differs`, and the two event counts at the end of the total line) in
  experimental.log.
- The dual calls of step 4.
