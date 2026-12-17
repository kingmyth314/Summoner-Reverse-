# game_misc: eight small game units of "the rest" (round 7, 2026-12-16)

**Summary (2026-12-16):** eight game units are in Rust as module `game_misc`, behind `--rust` / `--rust-check`
(`RUST_GAME_MISC`, `RUST_GAME_MISC_CHECK`): `game/unnamed_gameseq_0x401000.cpp` (the state sequencer and `GameTick`,
the main loop's one frame), `_level_complete_0x4b0960`, `_rand_levels_0x4ee840`, `_containers_0x489730`,
`_handleslots_0x4a3640`, `_cutscene_script_0x4ed050`, `_effectstream_0x440400` and `_lobj_raycast_0x4ae890`. The Rust is
`src/rust/pathfinding/src/game_misc.rs` plus `game_misc/*.rs` (about 1,750 code lines, for 1,408 C++ code lines in the eight units); the glue is
`src/decomp/modern/rust_game_misc.cpp`, the header `src/decomp/include/engine/rust/game_misc_rust.h`.
- **Of the 60 functions** (the survey's count): 55 ported, 2 left in C++ (destructor locals, a constructor), 3 not
  ported (the scope ledger, reasons confirmed below).
- **Check mode:** 29 compared, 26 trace-only.
- **Pre-port check:** no behavioural C++ error. Three open rounding differences of the 64-bit build in the ray unit
  are listed (not fixed: below). One dual-call request (`lobj_raycast_bsp`).
- **Outside the game (Observed):** the trace test found **0 differences** in 100,000 cases (seed 1), and the check
  wrapper's 5,496 comparisons on the way found 0. **55 of 55 per-function mutants caught.**
- No `SETTLE_UNINIT` site: no never-written read was found.

Nothing was run in the game (the brief). No new scenario: 46 of the 55 ported functions are reached by existing
scenarios (class a); the other 9 have no single-player path or a writer request is open.

## Times (Observed, from `date`)

| Step | Clock |
|---|---|
| Start (step 0: fast-forward to 20682d9, Sum.exe and hybrid-addrs.txt copied) | 19:45:37 |
| End of the pre-port check (three non-matching functions read; requests to the writer and the dual-call agent) | about 19:57 |
| Rust, glue and rename windows written; cargo check clean; all units compile with both defines | about 20:11 |
| First commit (abdb9fa); strict sweep of the eight units: 0 lost | 20:12 to 20:14 |
| Trace test: first 0-difference run (100,000 cases) | about 20:22 |
| Mutants, first run (48 of 55 caught); the ray cases aimed at faces, three mutants replaced | 20:23 to 20:27 |
| Link builds `--rust` (first build of the Rust, 20:24 to about 20:45), `--rust-check`, plain x64, `--config fixed` (lock queue) | 20:24 to about 21:15 |
| All 55 mutants caught; notes; end | 21:20 |

## The function ledger

Class: (a) reached by a scenario (reach-r6.md, `R7\reach-update.md`), so the lead's plain against `--rust` runs cover
it; (b) covered by the trace test with a per-function mutant; (c) unverified. Every ported function also has a mutant
in the trace test (class (a) functions included). "c" = compared in check mode, "t" = trace-only.

| Unit | Function | Status | Check | Class |
|---|---|---|---|---|
| gameseq | `gameseq_init` | ported | c | a (load) |
| gameseq | `gameseq_set_state` | ported | c | a |
| gameseq | `gameseq_get_state` | ported | c | a |
| gameseq | `gameseq_get_prev_state` | ported | c | a |
| gameseq | `gameseq_get_next_state` | ported | c | a |
| gameseq | `GameTick` | ported | t (runs the state handlers) | a (every frame) |
| gameseq | `GameStateSwap` | ported | c | a |
| level_complete | `mp_send_level_complete`, `mp_handle_level_complete`, `mp_mark_level_complete`, `mp_send_difficulty_complete`, `mp_handle_difficulty_complete`, `mp_mark_difficulty_complete`, `mp_send_living_combat`, `mp_handle_combat_sequence` | ported (8) | t (packets) | b |
| level_complete | `mp_level_find_boss`, `mp_level_complete_check` | not ported: multiplayer only | - | - |
| rand_levels | `ls_rand_iceland01_init`, `_grasslandnite01_init`, `_desertnite01_init`, `_hillsnite01_init` | ported | c (level_music) | a (levels48) |
| rand_levels | `ls_rand_orenianite01_init`, `_orenia01_init` | ported | t (NPCs) | a (levels48) |
| rand_levels | `ls_rand_grassland01_init` | ported | t (party, NPCs) | a (levels48) |
| rand_levels | `ls_rand_grassland01_action` | ported | t | a (writer-ls-grassland-zane, reach-update) |
| containers | `containers_reset` | ported | c | a |
| containers | `containers_free_all` | ported | t (deinit) | a |
| containers | `container_obj_create` | ported | t (obj_link_new) | a |
| containers | `obj_mark_for_delete` | ported | c | b (writer request open) |
| handleslots | `handle_slot::handle_slot()` | left in C++: a constructor | - | - |
| handleslots | `handle_slot_release` | ported | c | a |
| handleslots | `handle_slots_reset_thunk` | ported | t | a (load) |
| handleslots | `handle_slots_reset` | ported | t (flushes the effect stream) | a |
| cutscene_script | `cutscene_script_load` | left in C++: `File` and `TextFile` locals with destructors (EH frame) | - | - |
| cutscene_script | `cutscene_script_unload` | ported | t | a |
| cutscene_script | `cutscene_script_entries_frame` | ported | t | a |
| cutscene_script | `cutscene_script_table` | ported | c | a |
| cutscene_script | `cutscene_script_is_active` | ported | c | a |
| cutscene_script | `cutscene_script_rewind_actors` | not ported: the script editor only | - | - |
| effectstream | `effects_read_all_bases`, `effect_stream_init` | ported | t | a (load) |
| effectstream | `effect_stream_queue_add`, `_queue_contains`, `_next`, `file_type_from_ext`, `_push_mempool`, `_pop_mempool`, `_reset` | ported | c | a |
| effectstream | `effect_stream_start`, `_open_current`, `_update`, `_finish_entry`, `_flush` | ported | t (files) | a |
| lobj_raycast | `lobj_raycast`, `lobj_ray_test_geometry`, `lobj_ray_test_faces`, `lobj_sphere_test_faces`, `lobj_raycast_bsp`, `lobj_raycast_all`, `lighting_sample_stub` | ported | c | a |

Counts: 55 ported (29 c, 26 t); 2 left in C++; 3 not ported. Classes: 46 (a), 9 (b), 0 (c).

**The scope ledger's reasons, confirmed by reading the callers (Observed, 2026-12-16):**
- `mp_level_find_boss`: its one caller is `mp_level_start` (game/unnamed_netsession_0x440b40.cpp:463) under
  `MP_IS_HOST()`.
- `mp_level_complete_check`: its one caller is `mp_game_frame` (same unit, line 368) under `MP_IS_HOST()`.
- `cutscene_script_rewind_actors`: its one caller is `script_editor_on_time_back` (the script editor, line 3433).
- The eight ported level_complete functions have no single-player path either: the handlers are reached only through
  `mp_packet_table` (network packets), and `mp_send_living_combat` only from `living_combat::send_net`, whose three
  call sites in combat.cpp (and rust_combat.cpp's forwarder) are all inside `if (game_flags & 2)` (multiplayer). They are
  ported as the ledger says, class (b).

## Pre-port check (rust-port.md "Before porting a module")

**Open functions (Observed, 2026-12-16):** three do not byte-match (vc6-matches.txt):
- `cutscene_script_load` 0x4ed0f0 (`likely`): read against `tools/asm.mjs fn`. The same calls in the same order, the same
  branches and EH states; the unchecked navpoint index (no test against the 0x200 slots) is the original's. It stays
  C++ (destructor locals).
- `mp_handle_combat_sequence` 0x4b1280 (`likely`): read. The same reads of the packet bytes, the same three-way choice
  (backstab 0x12 / special / plain attack), the host test, `is_mode(3, -1)`, the target compare at ai +0x60 against the
  attacker's handle, the printf and `ai_go_idle`, and the sign-extended defence byte. No difference.
- `lobj_raycast_bsp` 0x4aeef0 (`unsure`): read. The control flow matches the C++: the normal decode, the near / far
  choice (`d0 < 0 || isnan(d0)`), the crossing test against 0.03 / -0.03, the 128-entry stacks (full stack: the node
  and its near child dropped), the two leaf kinds, the merge of a nearer or farther hit. **The float form does not**
  (below).
- `handle_slot`'s initialiser 0x4a3650 (`likely`, not in the byte-match list): a constructor, not ported.

**Rounding differences of the 64-bit build in the ray unit (Observed in Sum.exe's code and in clang's x64 code of the
unit, 2026-12-16; not fixed, open):**
1. `lobj_raycast_bsp`: the original keeps the node normal `n` on the x87 stack unrounded (fild of the 10-bit value,
   times the float constant, minus 1), and sums each dot product z term first (`nz*sz + ny*sy + nx*sx`). The segment's
   end point is unrounded too (`fld dir.x; fadd start.x`, only z stored with `fst`, which keeps the register). The
   64-bit C++ rounds `n` and `end` to float through `vector3` and sums x first (vector3::dot).
2. Clang folds `2.0f / 1023.0f` and `1.0f / 3.0f` (the face centroid in both face tests) as doubles under
   `-ffp-eval-method=double` (0x3f60040100401004, 0x3fd5555555555555); the original multiplies by the float constants
   0x581ba4 and 0x581b9c. The same kind as round 5's D27230.
3. NaN: `min` / `max` of `d0`, `d1` and the crossing test take the other branch on a NaN than the original's x87
   compares do (fcomp sets all three flags). Only for a NaN in the ray or the tree.

These are the 64-bit build's behaviour, so the Rust copies them (the C++ is its oracle; `lobjmath.rs` uses the
doubles). Fixing them would change plain in the game's hottest function (59.7 million calls in the survey) in the
middle of a parallel round, against the owner's rule that the C++ project is not changed for the port (2026-12-15);
the dual call requested below would show whether the hits differ. **For the lead:** a `MODERN_BUILD` form that keeps
`n` and `end` in double, sums z first and uses the float constants would match the original (Inferred; it is the same
kind as the existing L3b block in `lobj_raycast`).

**Undefined behaviour (Observed in the code):**
- No never-written read: `character_equip_item` writes both outputs first on every path (game/unnamed_party_inventory_0x46b460.cpp),
  the ix tests write their outputs whenever they return true, `lobj_raycast_bsp`'s local hit is cleared, and the
  packet buffers are sent only up to their size. No `SETTLE_UNINIT` site.
- `effect_stream_queue_contains(NULL)` faults in `_stricmp` on both sides; no caller passes NULL (the trace test
  avoids it).
- An `.peg` queue entry makes `effect_stream_open_current` read 0 bytes into NULL on the stream file without opening it
  (the C++ and the original; never queued in v1.40).
- No index check differs: every loop is bounded as in the C++ (the 40 containers, 8 slots, 100 queue entries, the
  128-entry BSP stacks, `cutscene_script_object_count`).

**A finding for the 64-bit build (Observed, 2026-12-16):** clang calls `containers[i].deinit()` in
`containers_free_all` through the vtable (`call *(%rax)`), where VC6 calls `container_deinit` 0x46a920 directly. The
dynamic type is always `container` (the array's `eh vector constructor`), so the result is the same; the Rust's shim
calls `deinit()` virtually too, as the 64-bit C++ does.

**Step 4 (dual calls against the original):** requested for `lobj_raycast_bsp` 0x4aeef0 on
testsaves/playthrough/pt-03-lenele-arrival.sav (`R7\dual\requests.md`): it writes only `*hit` on the caller's stack and
two .bss words, and reads the level geometry. Struck for the rest: every other ported function byte-matches Sum.exe
(a dual call would compare VC6 code with itself); `cutscene_script_load` stays C++ (and reads files through an EH frame);
`mp_handle_combat_sequence` is multiplayer only.

## The design

- **Rename windows** (C++ edits, all under `#ifdef RUST_GAME_MISC`, so the shipped bytes do not change): each unit
  defines its ported functions as `cpp_<name>`; a C++ body calls its own unit's siblings as `cpp_<name>` (so a nested
  call never looks outermost to the check mode). Calls across units (GameTick to `effect_stream_update`,
  `handle_slots_reset` to `effect_stream_flush`) use the public names. The window is closed around the two C++-only
  callers that call ported siblings: `cutscene_script_load` calls the public `cutscene_script_unload`, and
  `mp_level_find_boss` / `mp_level_complete_check` the public `mp_mark_*_complete`.
- **Data stays C++'s.** The Rust reads the units' globals and the plain C++ globals by name (`ffi.rs`), with `#[repr(C)]`
  mirrors of the 64-bit layouts (`lobj`, `s3d_geometry` up to its node block, `lobj_ray` and `lobj_hit` with their
  `__ptr32` face fields as `u32`, `script_object`, `effect_stream_entry`, `handle_slot`, `navpoint`, ...), asserted with
  `offset_of!` in the Rust and with `offsetof` in the glue against the same numbers. The containers are raw bytes with
  `GM_CONTAINER_*` offsets (the objects have a vtable). Macros over other structures (`lobjs`, `num_lobjs`,
  `level_script_name`, `cutscene_sequence_started`) and every C++ function or member go through the shims
  `game_misc_cb_*`.
- **Other modules' code** is reached only through the C names: `vector3::rotated` (vecquat), the ix tests
  (engine_misc this round), `GameTimer` (mem_time), the `File` methods (vfile), `effect_mem`, the memory unit's
  `get/set_current_mempool`.
- **GameTick** calls FIXED_BUILD's hooks (`exp_repro_tick`, `exp_ws_mouse_tick`, `exp_frame_begin`, `exp_frame_end`) through
  shims at the C++'s places, and the state handlers through `gameseq_state_table`'s pointers.
- **Float semantics:** only the ray unit computes; `lobjmath.rs` evaluates in f64 and rounds at the C++'s stores,
  parameters and returns, with the folded double constants.

## Check mode

- **Compared** (Rust first, outermost only; the snapshot): the gameseq getters and setters (the four state
  variables); the four music-only random-level inits (`level_music`; `music_find_by_name` only reads);
  `containers_reset` (the pool); `obj_mark_for_delete` (the flags word); `handle_slot_release` (the slots;
  `GameTimer::invalidate` writes only the timer); `cutscene_script_table` / `_is_active` (results); the effect queue's
  `queue_add`, `queue_contains`, `next`, `file_type_from_ext`, `reset` (the queue, its count, the state, the cursor;
  `effects_base_is_resident` and `file_get_ext` only read) and `push_mempool` / `pop_mempool` (the current pool saved
  and put back by hand through `get/set_current_mempool`, as registry.md's recorder form; the saved pointer in the
  snapshot); all seven ray functions (`*ray`, `*hit` and the two last-hit globals; the ix tests and `rotated` write
  only their outputs and their own function-local temporaries, which each call writes before it reads).
- **Trace-only:** `GameTick` (state handlers), the eight multiplayer functions (packets), the level hooks that disable
  NPCs or build the party, `containers_free_all` / `container_obj_create` (object deinit and linking),
  `handle_slots_reset` and its thunk (the effect stream flush), `cutscene_script_unload` / `_entries_frame` (actors,
  items, script entries, the camera), and the effect streamer's file functions (`init`, `read_all_bases`, `start`,
  `open_current`, `update`, `finish_entry`, `flush`).
- **Hot functions:** the rays are compared on every outermost call (no sampling). In the survey `lobj_raycast` ran
  about 183 million times over all runs and `lobj_raycast_bsp` 60 million, most of those nested inside `lobj_raycast`,
  where the C++ side calls `cpp_*` siblings directly; so the check build runs each outermost ray twice. Inferred: the
  cost is a few percent of a frame (the C++ side alone ran these in the survey at full speed). If the lead sees the
  check build slow down, sampling one outermost call in N is a one-line change in `GM_COMPARE_V`.

## Check results (Observed, 2026-12-16)

- `cargo test --release`: the module's 3 tests pass (string helpers, the double-folded BSP normal, dot / centroid /
  ray end).
- Trace test (`node tools/rust-game_misc-difftest.mjs`): **0 differences in 100,000 cases** (seed 1; 182,582 logged
  world calls; 5,496 cases through the check wrapper, 0 differences). Each function ran in about 1,400 to 1,800 cases
  (`lobj_raycast` and `lobj_raycast_bsp` about 5,200 each, with the chain cases). A first version (random rays, 184,327
  calls, 0 differences) left the hit paths of the ray tests nearly unexercised: 7 of 55 mutants were not caught. Since
  then three ray cases in four aim at a point of a face.
- Mutants (`--mutate all`, 20,000 cases each, plus reruns of the replaced ones): **55 of 55 caught**. Replaced as too
  weak (equal results by construction): `effect_stream_queue_add` (a strncpy length past every test name),
  `lobj_raycast_bsp` (a crossing band of 0.03), `lobj_raycast_all` (t == stop_t), `lobj_sphere_test_faces`
  (`_unk20 = 2` on the edge path). **Weak spot:** the sphere test's edge / vertex hit path (`ix_sphere_polygon` after a
  missed plane hit) is rarely or never taken in the trace test; it runs in the game (878,416 calls of the function in
  the survey) and is covered there by the lead's traces.
- `cargo test --release` (the whole crate): 172 passed.
- Strict sweep of the eight units (`VC6_STRICT=1 ... --only "unnamed_(gameseq|...)_"`): 56 match, 3 differ (as before),
  **0 lost**.
- Builds (through the lock): `--rust`, `--rust-check`, plain x64 and `--config fixed` (VC6): each
  "unresolved 0; multiply defined 0"; the `--rust` build wrote its `.addr`.

## Events (counters after the functions)

`rust game_misc: ... events:` BSP stack full (a node dropped, D5216), .mvf / .vim entries (never in v1.40), container
create NULL (pool full or mesh type missing), GameTick's multiplayer branch, cutscene object freed (its character gone).

## Traps found

- **clang's virtual call in `containers_free_all`** (above): a shim that calls `container::deinit` directly would be a
  different call in the 64-bit build. The trace test caught it at once: its fake containers have no vtable.
- `level_script_name`, `lobjs`, `num_lobjs` and `cutscene_sequence_started` are macros over structure members, not
  globals: shims.
- `Character` is `final` in the 64-bit build (`MODERN_FINAL`), so `c->deinit()` is a direct call; the mock in the
  trace test is the member function.

## What the lead must run

- The scenarios that reach the module (all of them: `GameTick` runs every frame), plain / settled against `--rust`
  and `--rust-check`. In particular `levels48` (the random-level inits, the rays, the effect stream, the containers),
  `writer-ls-grassland-zane` (`ls_rand_grassland01_action`), the cutscene scenarios (`cutscene-console`,
  `writer-cutscene-load`: the unload and the driver), and any fight scenario (`handle_slot_release`).
- The check build's report: `rust game_misc:` lines, 0 differences expected; `NOT CALLED` should list only the 9
  class (b) functions (and `obj_mark_for_delete` unless a scenario loots a container empty).
- The dual call of `lobj_raycast_bsp` (requested).
- At the merge: the full strict sweep (only the eight units were swept here).

## Open

- The ray unit's three 64-bit rounding differences against the original (above); a decision for the lead / owner.
- `obj_mark_for_delete` has no scenario (writer request: loot a bag until it is empty).
- The 8 multiplayer functions stay class (b) until multiplayer can be run.
