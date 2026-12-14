# gametarget: round 2 notes (2026-12-13)

Module `gametarget`: the unit `src/decomp/game/gametarget.cpp` (Sum.exe 0x43a330-0x43cd6d), the world mouse: what is
under the cursor, the hover tints, the click on characters / items / containers / doors, the click move, the
held-click walk and camera turn, the chain attack selection, the interact key's action. 976 code lines (non-blank,
not a `//` comment), 22 compiled functions with an address plus the empty `world_pick_debug_hook` (no address,
folded), and the two GameTimer static initialisers.

Files: `src/rust/pathfinding/src/gametarget.rs` (the Rust), `src/decomp/modern/rust_gametarget.cpp` (the glue),
`src/decomp/include/engine/rust/gametarget_rust.h` (layout asserts, declarations), the rename windows in the unit,
`tools/rust-gametarget-difftest.mjs` with `src/rust/pathfinding/src/gametarget/difftest.cpp` and `difftest_root.rs`,
the scenario `tools/repro/gametarget-mouse.txt`.

## Times (Observed, from the clock)

| Step | Time |
|---|---|
| Start (brief read, base fast-forwarded to baa4bf8) | 22:00 |
| End of the pre-port check | 22:06 |
| First build of the Rust (cargo, the game library) | 22:26 |
| `--rust` x64 build linked (3 min 28 s, full recompile) | 22:33 |
| `--rust-check` x64 build linked (3 min 19 s) | 22:36 |
| Difftest 0 differences, 20 of 23 mutants caught at the first run, 23 of 23 after three stand-ins were sharpened | 22:38 |
| All checks passed (strict sweep, VC6 fixed, the three x64 builds, check.mjs), notes | 22:44 |

About 44 minutes for 976 code lines (about 1,330 lines per agent-hour), with seven agents sharing the machine.

## Pre-port check (rust-port.md "Before porting a module", steps 1-3 and 5)

**Open functions (Observed, 2026-12-13).** The sweep's rows for the unit: 19 match, 3 differ, and the three that
differ are the three `likely` ones. `unsure`: `world_pick_debug_hook` (D1507: an empty function written for a call
into the folded bare ret 0x40acc0; nothing to check), and the definition order of the two GameTimer statics against
their addresses (static initialisers; not ported). Each `likely` function was read against `tools/asm.mjs fn`
(`tools/vc6-compare.mjs --score` for the distance):
- `pick_test_character` 0x43c620 (distance 2): the same loop, tests, constants (0x4b189680 = 1e7, 0.5, 2.0), the
  item / container / character branches (the boss height is `size_height` in the shipped code, as the C++), the
  `r * r > d2`, `h2 < r`, `d2 < best_d` and `distance * 0.5 < best_r` compares with the same branch senses. The
  difference is the `add esp, 8` scheduling the tag names. No behavioural difference.
- `world_pick_under_mouse` 0x43b260 (788 / 795 bytes): the ground plane through cur_character (normal 0,1,0), the
  fallback plane facing the ray 10 m out, `*out -= pos`, the length only below elevation 4 (0x580e18 = 4.0), the
  cursor offsets `(x / clip * 2 - 1) * 1.1` (0x580e14), `(sqrt(mx^2 + my^2) + 0.05) * 0.952381`, `dist * 0.25`
  clamped at 1 (a NaN keeps its value both ways), `mouse_time_since_press(0)` before `ai_travel_offset`, the turn
  when `world_mouse_auto_turn` and held > 4 (`test ah, 0x41` = held <= 4 skips), `game_camera.wanted_dir` 0x60a174.
  The difference is the stack frame and the COMDAT calls the tag names. No behavioural difference.
- `world_mouse_frame` 0x43a960 (same size, 646 / 658 instructions): every branch, constant and call target read,
  including the 13-entry jump table at 0x43b194 (read from the file: 0 restores the click bit, 4 / 5 fall through,
  6 gold, 7 container, 8 door, 9 examine, 10 pick lock 0x15, 11 trade, 12 shop), CF_SUMMONLIKE | CF_HIDDEN = 0xa,
  the camera bit test (`not dl; test dl, 1`), 15.0 / 3.0 / 25.0 and the lc entry stride 0x10c. The difference is
  the register assignment (EBX / ESI swapped). No behavioural difference.
- The x87 compares of the original treat NaN in the VC6 way (`test ah, 0x41; je` makes `<=` true on NaN in the
  container range test); the 64-bit build compares in SSE. That is the project-wide VC6 / clang difference, not an
  error of this unit's C++ (Inferred: positions are never NaN).

**C++ fixes:** none needed (no D number taken).

**Undefined behaviour of the original, and what the Rust builds do (Observed in the code, Inferred for the effect):**
- `world_mouse_hover_target`, hud_target_mode 0: `spells[ui_pending_use_skill]` is indexed before the `== -1` test
  (the damage type or the flags of `spells[-1]`, read before the table). The Rust keeps the unbounded raw read.
- `container_examine`: `lc_entries[lc_find_by_name(name)]` with no test for -1. Kept raw.
- `object_open_pickup`, `object_try_unlock_or_open`, the gold pickups: the `ai_service_req` record is sent with one of
  its three fields uninitialised (stack). Only a network client sends it (`ai_service_request` does nothing else).
  The Rust zeroes that field. Single player is unaffected.
- `world_pick_lobj`: the face index is `(s3d_face *)hit._unk28 - faces`, the 32-bit field sign-extended to a pointer
  (the 64-bit build keeps 32-bit pointer fields in relocated records). The Rust copies clang's exact sequence (sign
  extension, byte difference, `shr 2`, multiply by 0xcccccccd in 32 bits).
- `world_mouse_frame`'s `valid` is uninitialised unless world_mouse_hover_target sets it; it is read only for the
  kinds that set it. The Rust starts it at false.
- `world_tint_gold_object` reads `world_tint_gold[3]` (one past the array) in the shipped build only; the 64-bit
  experimental build is FIXED_BUILD (K61), which reads index 2, and that is what the Rust does.
- `chain_attack_select`'s `text[0x50]`: `"Chain " + skill name + "!"` is not bounded. The Rust's buffer is the same
  size and its strcpy / strcat are byte loops like the CRT's.
- No loop that cannot end: the pick loop advances `iter` each cast; the other loops walk the game's circular lists.

**Step 4 (dual calls against the original in the game): a request for the game agent / lead.** The candidates whose
state the dual-call checker (`[Hybrid] Dual=`, `src/summonerfix/dualcall.c`) could copy, all read-only or writing
only their out-parameters: `pick_test_character` (reads the active object list, the camera position; the result),
`character_can_talk_to` (reads the conversation, the living list; the result), `world_pick_lobj` (the out hit point
and face, plus the two .bss words of the ray tests), `world_pick_set_skill_filter` / `world_pick_clear_filter` /
`world_pick_reset` / `hud_set_timed_highlight` (globals of the unit only). Struck for the rest, with the reason: the
tint functions and `world_pick_ground_point` / `world_mouse_hover_target` write the renderer's hover state and the
decal pool (state the checker does not copy); the trace-only functions change the world (orders, sounds, screens,
items, doors, conversations). Not run this round.

## The function ledger (23 functions; the two GameTimer initialisers left in C++)

| Function | Ported | Check mode | Coverage class |
|---|---|---|---|
| world_pick_set_skill_filter | yes | compared (world_pick_filter) | (b); (a) if gametarget-mouse runs |
| world_pick_clear_filter | yes | compared | (a) 32 calls in 12 scenarios; (b) |
| party_order_attack | yes | trace-only (orders attacks, combat mode, sound) | (a) 2 calls; (b) |
| character_can_talk_to | yes | compared (result) | (a) 177 calls; (b) |
| world_tint_gold_object | yes | compared (hover tints, ui_using_equipped_item) | (a) 46,123; (b) |
| world_hover_tint_object | yes | compared (the same) | (a) 1,732; (b) |
| object_open_pickup | yes | trace-only (pickup screen, network messages) | (b) |
| world_pick_lobj | yes | compared (result, *hit, *face, lobj_last_hit_*) | (a) 15,379; (b) |
| world_pick_reset | yes | compared (four globals) | (a) 13; (b) |
| world_pick_debug_hook | yes | compared (empty) | (a) 42,232; (b) |
| world_mouse_frame | yes | trace-only (everything; own function-local statics) | (a) 49,081; (b) |
| world_hover_tint_character | yes | compared (hover tints) | (b) |
| world_pick_under_mouse | yes | trace-only (ai_travel_offset, camera turn, a clock) | (b); (a) if gametarget-mouse runs |
| world_mouse_hover_target | yes | compared (result, hud_target_mode, hover objects, tints, *valid, the ground point's state) | (a) 469; (b) |
| world_pick_ground_point | yes | compared (result, filter, decal pool, ray words, pfgeom globals) | (b); (a) if gametarget-mouse runs |
| world_click_move | yes | trace-only (AI goal, sounds) | (a) 469; (b) |
| object_try_unlock_or_open | yes | trace-only (door state, messages) | (b) |
| container_examine | yes | trace-only (items, gold, message box) | (b) |
| player_talk_to | yes | trace-only (conversation, game flag 0x100) | (b); (a) if gametarget-mouse runs |
| pick_test_character | yes | compared (result) | (a) 42,232; (b) |
| chain_attack_select | yes | trace-only (messages, sounds, timer) | (a) 46,123 entries, the right-click body never; (b) |
| object_use_container | yes | trace-only (pickups, doors, examine) | (b); (a) if gametarget-mouse runs |
| hud_set_timed_highlight | yes | compared (handle, timer) | (a) 7; (b) |

Counts: 23 ported (13 compared / 10 trace-only), 0 left in C++ among the compiled functions; the two static
initialisers of `chain_attack_timer` / `gold_highlight_timer` stay C++ (constructors). Class (a): the counts are the
game agent's on the C++ build (`scratchpad/round2/reach.md`, 22:10), 14 functions; they become (a) for the port
when the lead's plain-vs-`--rust` runs of those scenarios are identical. Class (b): all 23 (the difftest, a
per-function mutant caught for each, below). Class (c): none.

## How the C++ side is wired (for the lead)

- **Rename windows**, as the round-1 modules: each function sits in `#ifdef RUST_GAMETARGET #define name cpp_name
  #endif ... #undef`, above its `// 0xADDR` comment (so the sweep still finds it). The unit has no member functions.
  The bodies call the public names, so in check mode a trace-only C++ parent (world_mouse_frame) reaches the
  compared functions through the glue.
- Shims are named `rs_cb_gt_*`. Localised text goes through `rs_cb_gt_xstr(id)` (`localize_strings[id]`) and the
  messages through `rs_cb_gt_sprintf_*`, so the Rust reads nothing of the localize unit (moving to Rust this round).
- **The exception to "data stays C++'s":** world_mouse_frame's three function-local statics (`hit_pos`, `pick_index`,
  `hit_face`; Sum.exe 0x60ab78, 0x60ab64, 0x60ab98) have no linkage, so the Rust has its own (`HIT_POS`, `PICK_INDEX`,
  `HIT_FACE`). world_mouse_frame is trace-only in check mode, so in any build only one side ever runs it and the two
  copies never meet. pick_test_character's `click_radius_fix` (the [Fixes] ClickRadius key, read once) has a copy in
  the glue (`rs_cb_gt_click_radius_fix`); both read the same key.
- The Rust reads `exp_container_range_sq` (experimental/gameopts.cpp, FIXED_BUILD), so a `--rust` build needs the
  fixed or experimental configuration (the only ones the Rust builds are made with).
- **Nested calls of the other round-2 modules** (ai_think, phoenix, party_inventory, localize): no compared function
  of this unit calls into them (grep of the callees, 2026-12-13). Of the trace-only functions,
  object_try_unlock_or_open calls `party_inventory_find_type`, container_examine `party_inventory_add_by_name` and
  `localize_item_name`, chain_attack_select `localize_string_or_invalid`, and several read XSTR: those run the C++
  alone in check mode, so other modules' check wrappers nest only under this unit's trace-only functions. In the other
  direction, nothing in ai_think or phoenix calls this unit.

## Traps found (Observed, 2026-12-13, in the clang x64 object of the unit)

- **acos is acosf.** `(float)acos(toward.x)` is compiled as a call to `acosf` (LLVM narrows a double libm call on a
  widened float whose result is rounded to float). A Rust port calling `acos` on the f64 could differ in the last bit;
  the shim calls `acosf`. `tan` stays the double `tan` (its argument is a double product).
- **`len()` folded into the threshold.** `vector3::len` is `(double)(float)sqrt(...)`; compared with 15 clang drops
  the rounding and compares the unrounded root with 14.999999523 (the largest double that rounds below 15.0f is the
  bound). Equivalent: the Rust rounds to f32 and compares with 15.
- **`fabs(a.y - b.y) >= 3.0f`** in world_mouse_frame is a double subtraction and a double fabs (not rounded); the
  same pattern with `fabsf` in world_pick_ground_point rounds the difference to float first (the parameter).
- **`(float)(int)input / clip_w`**: the cursor coordinate is rounded to float by its cast, the int clip size is
  widened straight to double (`cvtdq2pd`).
- `r * r > d2` (pick_test_character) is a double product compared with the widened float.
- The rest is one f32 operation per stored value, the vector operators per component, the inline `len_sq` rounded at
  its return.

## Check results (Observed, 2026-12-13)

- `cargo test --release` (src/rust/pathfinding): 45 passed (4 new in `gametarget::maths`, one of which shows that an
  f32 port of the tint formula differs from the C++'s f64 evaluation).
- Builds: `--config experimental --compiler clang --arch x64` plain, `--rust`, `--rust-check`, and `--config fixed`
  (VC6, 57 s): unresolved 0, multiply defined 0. No new clang warning in the glue; the unit's two warnings
  (int-to-pointer cast in world_pick_lobj, fabsf of a double in world_pick_ground_point) are the plain build's too.
- Strict sweep (`VC6_STRICT=1`): 5,618 matched, 0 lost (the rename windows sit above the address comments).
  `node tools/check.mjs`: 0 errors, 0 warnings.
- **Difftest** (`node tools/rust-gametarget-difftest.mjs`): all 23 functions on random fake worlds, every game
  function a stand-in that logs its arguments (float bits, vector and string contents) and answers from a hash of the
  case and the call's place in the log; the world and the unit's globals compared after each side. 0 differences in
  230,000 cases (10,000 per function, 3.1 s). `--mutate all` (20,000 cases each): one deliberate change per function
  in a copy of the unit, 23 of 23 caught. The first run caught 20 of 23: the held-click speed, the 3 m hover range and the container pick radius
  were never decided by the random worlds; the ray-plane and segment stand-ins and the object positions were
  sharpened (objects often within 3.5 m of the current character, the closest point often near the object), then all
  23 were caught.
- Not yet: a game run (the lead's; see below).

## What the lead must run

1. The 12 scenarios plain against `--rust` and against `--rust-check` (the unit runs every frame in all of them:
   world_mouse_frame 49,081 calls on the C++ build). The check log's `rust gametarget:` lines: 0 `differs`.
2. `tools/repro/gametarget-mouse.txt` (written without a run): twice on the plain build (identical?), then plain
   against `--rust` and `--rust-check`. It aims at world_pick_set_skill_filter, world_pick_under_mouse,
   world_pick_ground_point, object_use_container, player_talk_to and chain_attack_select's right-click body. If a
   step does nothing (the gold pile not nearest to the interact key, Nath's name), the counters' NOT CALLED line
   says so; those functions stay class (b).
3. `node tools/rust-gametarget-difftest.mjs` and `--mutate all` after the merge.
4. docs/tools.md needs a row for `tools/rust-gametarget-difftest.mjs` (this agent may not edit docs/).

## Open risks

- object_open_pickup, object_try_unlock_or_open, container_examine and world_hover_tint_character are reached by no
  scenario (doors and level containers need a save standing next to one); their only test is the difftest.
- The difftest's stand-ins answer from hashes, not from game logic: it proves that both sides make the same calls
  with the same values and write the same memory, not that a call sequence is one the game produces.
- The check mode of world_pick_ground_point / world_mouse_hover_target relies on the reading of decal_place's writes
  (decal_nodes, decal_records, the three ring heads; the record's timer reads the frame ticker); a write missed there
  would show as a `differs` line in the check log, not as a silent error.
