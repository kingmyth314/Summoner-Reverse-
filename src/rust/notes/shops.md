# shops: round 8 notes (2026-12-17)

Module `shops` of round 8 (`round8-plan.md`, lane 6; the brief `R8\brief.md`): the shop screen and item mesh paging in
Rust.

Files: `src/rust/pathfinding/src/shops.rs` (the Rust), `src/decomp/modern/rust_shops.cpp` (the glue),
`src/decomp/include/engine/rust/shops_rust.h` (layout asserts, declarations), the rename windows in
`game/new_buysell.cpp` and `game/item_paging.cpp`, `tools/rust-shops-difftest.mjs` with
`src/rust/pathfinding/src/shops/difftest.cpp` and `difftest_root.rs`.

| Unit | Sum.exe | Functions | Never reached (reach-r6.md) |
|---|---|---|---|
| `game/new_buysell.cpp` (screen 7) | 0x4048d0-0x4063a2 | 42 | 13 |
| `game/item_paging.cpp` | 0x46c7c0-0x46cc5f | 8 | 0 |

`cmd_show_coordinates`, listed under item_paging.cpp in reach-r6.md's table, is not in this unit: it is the automap's
console command (`game/new_automap.cpp`, `ccmd_show_coordinates`; Observed by grep, 2026-12-17). Not part of this
module.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76, rules, brief, plan read) | 06:51 |
| End of the pre-port check (48 of 50 byte-match; the two others read against the disassembly) | 07:00 |
| Requests written (screen trace case 7 to the lead, two dual calls, the writer's list) | 07:05 |
| Rust, header, glue, rename windows written; strict sweep of the two units 48 match, 0 lost; port committed | 07:12 |
| First link build of the Rust (`--rust`: unresolved 0, multiply defined 0) | 07:16 |
| Difftest 0 differences on the first run; 47 of 50 mutants caught, three weak mutants replaced | 07:20 / 07:25 |
| Five builds (--rust, --rust-check, settled, two planted faults) | 07:30-08:18 |
| Acceptance runs by the game agent (five scenarios, faults) | 07:35-08:32 |
| Difftest 500,000 cases; plain x64 and VC6 `--config fixed` built | 08:18-08:34 |
| Results read, notes, end | 08:40 |

About 1 h 50 min, of which about 1 h went to builds and waiting for the build lock. Code lines of the two units
(non-blank, not a `//` comment or preprocessor line, data tables included, at 35732b76): 862 + 210 = 1,072.
**Settle sites added: 1** (buysell_draw_item_model).

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** 48 of the 50 compiled functions byte-match (`vc6-matches.txt`;
the strict sweep after the rename windows: `2 units: 48 match, 0 wrong target, 2 differ ... 0 lost`). The two that
do not:
- `buysell_handle_click` (0x405260, `likely`, D24803): read against `node tools/asm.mjs fn 0x405260`. Same calls in
  the same order (point_in_rect per record with flags & 7, the tooltip only with flag 4 and interface_input_ready,
  the press tests, the thumb, the list rect of `fh * min(rows, page)`, the per-row test, double click before press,
  the key jump table for ESC / B, I, Q (only with game_flags & 1, else on to the wheel), R, then mouse_get_delta).
  The differences are register allocation and shared tails. One detail of the binary: case I writes the zero byte
  of `page` into the low byte of the key's own argument slot and passes its address; interface_set_screen(1, ..)
  reads one byte (`inventory_init(*(bool *)arg)`), so only that byte matters.
- `item_page_out_all` (0x46ca50, `likely`, the order of the two loads in the pool swap): read against the
  disassembly. Same branches and stores: the search over the 17 general slots (to 0x59a860), the popup case (clear
  the other slot and the type's mesh, return), "FULL PAGEOUT!", the swap or the mesh clear and pool rewind, the slot
  cleared. The mesh cleared is `item_types[s->type]` re-read from the slot, as in the C++.

**Float order (Observed in clang's x64 code of the unit, `llvm-objdump` of new_buysell.cpp compiled with the build's
flags, 2026-12-17):** `buysell_update_scrollbar`'s two fractions are `(float)a`, `(float)b`, `(float)h` each widened to
double, then divpd, mulpd, addpd 0.5, cvttsd2si; `buysell_drag_scrollbar` is offset to float to double, track_h and
rows straight to double, divsd, mulsd, addsd, cvttsd2si; `buysell_load_bitmaps`' sizes are cvtdq2pd, mulpd by the
scale as double, addpd 0.5, cvttpd2dq, and the scrollbar bitmap's are cvtsi2sd, mulsd, cvttsd2si (no + 0.5). The Rust
does the same (`bar_frac`, `drag_pos`, `scaled_size`, `scaled_trunc`).

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- **New never-written read, settled (1 site):** `buysell_draw_item_model` renders from `vector3 pos; matrix3 orient;`
  that `new_icam_get` leaves unwritten when the item's name is not in bs_cameras.tbl (`if (idx < 0) return;`,
  game/unnamed_icam_0x410760.cpp). Settled at zero in the Rust and, under `#if defined(RUST_SHOPS) ||
  defined(SETTLE_UNINIT)`, in the C++ (same commit). Whether any shop item misses the table is Unknown (the table is
  game data); with a hit both are overwritten and the settle changes nothing.
- `buysell_goto_inventory` passes `char page[4]` with only `page[0]` written (D8300); interface_set_screen reads one
  byte. The Rust zero-fills all four. Not a read of an unwritten byte.
- `buysell_update_buttons` reads and writes record `pressed + 1` with pressed tested 0..39, so pressed 39 would reach
  one past the 40 records. In the game pressed is only ever a record with table flags & 7, and the last such record
  is 38 (`Icon-GrnClseHilite`, whose Press record is 39), so it stays in range (Inferred from the table). Kept as raw
  pointer arithmetic; the difftest keeps pressed off 39.
- Three NULL results of `buysell_get_list_item` are dereferenced unguarded by the C++ (`update_button_states`,
  `draw_item_list`, the row click of `handle_click`); the Rust does the same (no test added). In the game the selected
  row and the visible rows exist.
- `item_page_out_all` never range-tests its slot (callers pass constants); kept.
- `item_paging_find_player_slot` loops on `DebugError` forever past the fourth player in multiplayer; the Rust loops
  the same way through the shim.
- `item_page_in_mesh`'s `type - item_types` is clang's exact division (sar 3, imul by the inverse of 41); the Rust
  computes it the same way (`item_type_index`).
- Unbounded indexes kept as in the C++: `ui_bitmap_suffix_tga[ui_hires]`, `buysell_scrollbar_names[ui_hires]`, every
  layout table `[resolution_index]`, `item_types[entry->item_type]`, `localize_strings[n]`.

**Step 4 (dual calls against the original):** requested for the two non-matching functions in `R8\dual\requests.md`
(07:05): `0x46ca50 v` item_page_out_all (its state is .data / .bss only, it calls only printf) on a run that opens the
shop or changes level; `0x405260 i` buysell_handle_click only on frames with key 0 and no press (frames 600-715 of
inventory-shop: the shop open, the cursor still). Struck for its click frames: a row click reaches item_page_in ->
vim_load (a file read and a pool allocation, which the checker must not run), and buttons play sounds and change
screens. Struck for the other 48 functions: they byte-match Sum.exe, so a dual call can only show what the byte match
proves.

**The scope ledger:** every function of both units is ported. reach-r6.md lists no not-ported reason for these units
(all 13 never-reached functions are "a caller runs, the call is not made"; confirmed by reading their callers:
buysell_button_action, buysell_handle_click, buysell_frame, and the inventory / journal / status click handlers for
ui_has_owner_character).

## The port

Data stays C++'s (the button table and records, the layout tables, the list state, the repeat timer, the camera table,
item_page_slots, ip_general_mempool, item_types, the party inventory and gold), read by plain names. The seven
`const int buysell_*` layout tables have internal linkage in C++; under `RUST_SHOPS` the unit declares them `extern`
first (no change without the define). Character, Player, vim and gr_screen fields are read through shims; ItemType,
item_info, shop_item, shopkeeper, party_inventory_entry, item_page_slot and Mempool through `#[repr(C)]` mirrors or byte
offsets whose numbers are static_asserts in shops_rust.h (64-bit layouts: shopkeeper 0x28, item_page_slot 0x18,
Mempool 0x20 with offset at +0xc, party_inventory_entry 0x10, item_info 0x18, ItemType 0x148 with mesh +0x18, charge
effect +0x90, drop tags +0xbc / +0xc0, gr_light_desc 0x28 with f14 at +0x18). The RealtimeTimer's methods, the
gr_light_desc constructor and matrix::make_identity run in C++ through shims. Widgets: the shop has no widget objects
(its buttons are the ui_button_state records); nothing goes through a vtable.

**Build branches (the 64-bit player build, `--config experimental`):** one `FIXED_BUILD` site,
`buysell_category_first_index`, K3 `ShopCategoryButtons` (the sell list's first row of a category), ported as the
64-bit build compiles it (no runtime check: the branch is compiled in). The widescreen wrapper: new_buysell.cpp
includes `experimental/ui_shift.h` last, so its `gr_string` is `ui_gr_string` (the shift and the screen trace's draw
hook); the glue includes the same header last, so its string shim calls the same wrapper. No `MODERN_BUILD` or
`EXPERIMENTAL_BUILD` site in either unit. item_paging.cpp has no build branch.

### Function ledger

Check mode (`--rust-check`, the outermost call only): compared = Rust on a snapshot of the shop's .bss (without the
camera table, written only by the trace-only parser), party_gold, item_page_slots, ip_general_mempool and the
item_types mesh fields the call can write; the snapshot written back; the C++; result, out parameters and bytes
compared; the game keeps the C++'s. The "cannot act" predictions use only pure queries (point_in_rect,
mouse_was_pressed / _double_clicked / _is_down, RealtimeTimer::valid, interface_input_ready, item_info_popup_is_active,
item_type_is_paged_in). No function draws a random number.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| buysell_update_button_states | 0x4048d0 | compared | (a); (b) |
| buysell_get_list_item | 0x404960 | compared (pointer result) | (a); (b) |
| shop_find_item_type | 0x4049c0 | compared | (a); (b) |
| bs_cameras_parse_table | 0x404a00 | trace-only (file) | (a) load; (b) |
| buysell_load_bitmaps | 0x404a20 | trace-only (bm_load) | (a); (b) |
| buysell_init | 0x404bd0 | trace-only (pause, screen) | (a); (b) |
| buysell_set_category | 0x404cc0 | compared | (a); (b) |
| buysell_update_category_buttons | 0x404dc0 | compared | (a); (b) |
| buysell_category_first_index | 0x404f70 | compared (K3) | (a); (b) |
| buysell_update_scrollbar | 0x404fe0 | compared | (a); (b) |
| buysell_count_party_items | 0x4050f0 | compared | (a); (b) |
| buysell_leave | 0x4051a0 | trace-only (unpause, paging) | (a); (b) |
| buysell_frame | 0x4051e0 | compared unless its branch would act or the item popup is open | (a); (b) |
| buysell_handle_click | 0x405260 | compared unless a handled key, a press / double click, or a tooltip hover | (a); (b) |
| buysell_category_tooltip | 0x4056b0 | trace-only | (a); (b) |
| buysell_page_up | 0x405790 | compared | (a) writer-shop-more; (b) |
| buysell_page_down | 0x4057c0 | compared | (a) writer-shop-more; (b) |
| buysell_buy_item | 0x4057f0 | trace-only (gold, inventory, sound) | (a); (b) |
| buysell_sell_item | 0x405900 | trace-only | (a); (b) |
| buysell_button_action | 0x4059a0 | trace-only | (a); (b) |
| buysell_goto_status | 0x405ba0 | trace-only (screen) | (a) writer-shop-more; (b) |
| buysell_goto_inventory | 0x405bc0 | trace-only (screen) | (a) writer-shop-more; (b) |
| buysell_scroll_up | 0x405c00 | compared | (b) only: no scenario (needs a list of more than 16 rows) |
| buysell_scroll_down | 0x405c20 | compared | (b) only: as scroll_up |
| buysell_goto_weapons | 0x405c50 | compared | (a) writer-shop-more; (b) |
| buysell_goto_armor | 0x405c90 | compared | (b) only: no scenario (the icon is off without an armour row) |
| buysell_goto_magic_items | 0x405cd0 | compared | (a); (b) |
| buysell_goto_jewelry | 0x405d10 | compared | (b) only: as goto_armor |
| buysell_goto_misc | 0x405d50 | compared | (b) only: as goto_armor |
| buysell_show_item_info | 0x405d90 | trace-only (popup) | (a) writer-shop-more; (b) |
| buysell_update_buttons | 0x405db0 | compared unless a release would act or the timer runs with the button held | (a); (b) |
| buysell_drag_scrollbar | 0x405e80 | compared | (b) only: no scenario (needs the thumb: more than 16 rows) |
| buysell_draw | 0x405f10 | trace-only (draws) | (a); (b) |
| buysell_draw_item_list | 0x405fd0 | trace-only | (a); (b) |
| buysell_draw_scrollbar | 0x406150 | trace-only | (a); (b) |
| buysell_draw_item_model | 0x406200 | trace-only (settle site) | (a); (b) |
| buysell_model_view_begin | 0x406280 | trace-only (clip origin) | (a); (b) |
| buysell_model_view_end | 0x4062c0 | trace-only | (a); (b) |
| buysell_render_item_mesh | 0x4062e0 | trace-only | (a); (b) |
| shop_set_shopkeeper_from_char | 0x406360 | compared | (a); (b) |
| ui_has_owner_character | 0x406390 | compared | (a) writer-shop-more; (b) |
| ui_return_true | 0x4063a0 | compared | (a); (b) |
| item_page_in_stub | 0x46c7c0 | compared | (a); (b) |
| item_page_in_mesh | 0x46c7d0 | trace-only (vim_load) | (a); (b) |
| item_type_page_in | 0x46c880 | compared unless it would load | (a); (b) |
| items_reset_paging | 0x46c8f0 | compared (own save of every mesh pointer) | (a); (b) |
| item_page_in | 0x46c940 | compared unless it would load | (a); (b) |
| item_page_out_all | 0x46ca50 | compared ("FULL PAGEOUT!" printed twice) | (a); (b) |
| item_type_is_paged_in | 0x46cb30 | compared | (a); (b) |
| item_paging_find_player_slot | 0x46cb50 | compared (out parameters) | (a); (b) |

**Counts:** 50 ported, 0 left in C++, 0 not ported. 31 compared (5 of them only for the calls that cannot act), 19
trace-only. The static initialisers (ip_general_mempool's 19 Mempool constructors, the repeat timer's) stay C++: they
are not functions the port takes. Coverage: class (a) 44 (reach-r6.md and writer-shop-more, game agent 07:18; the lead
runs them plain against `--rust`), class (b) only 6 (scroll_up, scroll_down, drag_scrollbar, goto_armor, goto_jewelry,
goto_misc), class (c) none. Every function has a caught mutant.

### Traps

- **Internal linkage of the layout tables** (as help_origin in round 6): without the `extern` declarations the Rust's
  references to `buysell_list_pos` & co. do not link.
- **load_bitmaps is not the play menu's shape:** position and size are set only inside the name test, with no bitmap
  test, and the scrollbar bitmap's size has no + 0.5.
- **The widescreen wrapper:** the glue includes `experimental/ui_shift.h` last, as the unit does; a shim calling the
  plain gr_string would draw unshifted and be invisible to the draw hash.
- **Nested check runs:** item paging is called from inside other modules' compared calls (items, spells, ai_move,
  ls_iona: their own depth guards). A path that reaches item_page_in_mesh loads a file, so those calls are trace-only
  here; the rest compare on their own snapshot.
- **items_reset_paging and the snapshot:** item_types is 171 KB (0x209 x 0x148), above rg_snapshot's 32 KB; the glue
  saves the 0x209 mesh pointers itself.

## Difftest (Observed, 2026-12-17)

`node tools/rust-shops-difftest.mjs`: 100,000 cases (2,000 per function) on the first run, **0 differences**. The
random world: the button table (names, flags, positions), records, the three resolutions and both suffixes, 8 to 60
item types with and without meshes and charge effects, three shops with up to 40 sell and buy rows, up to 24 inventory
entries, gold, both modes, consistent row counts (and smaller ones), selected rows, scroll positions, mouse modes
-1..3, pressed -1..38 and 41, the repeat timer, the cursor on records, the list, the thumb or anywhere, every key the
screen handles and others, the paging slots (types, vim args, swapped pools, paged flags) and pool offsets, a living
list of up to 6 characters (types, flags 0x108, names, species, handles), a party list of up to 5 players, status
character, clip origin, colours by identity. The stand-ins answer the message box, the item popup, the mouse and timer
queries, vim_load (NULL 15%), new_icam_get (a miss 20%) from the case hash. Kept off: a NULL shop for functions the game
calls only with one, rows that the C++ would dereference as NULL, pressed 39, more than four players without the asked
character among the first four (DebugError forever).

`--mutate all` (50,000 cases each): 47 of 50 caught on the first run; three mutants were too weak or crashed the test
(a `<=` that needs gold equal to the price, a row change in get_list_item that made the C++ dereference NULL, a range
test at exactly num_item_types) and were replaced by stronger ones.

## Requests

- **To the lead (`R8\lead\requests.md`, 07:05):** screen 7 in the screen trace (`st_screen_hash` / `st_screen_dump`):
  the list state, the mouse mode and pressed button, the pause flags, the scrollbar rectangle and visibility, the
  shop by name, and the 40 records. The exact code is the request line.
- **To the writer (`R8\writer\requests.md`):** the never-reached functions; writer-shop-more (harness opening, 07:18)
  reached 7 of 13; the 6 above need a longer list and a shop stocking armour, jewelry and misc.
- **To the game agent:** the acceptance runs (`R8\game\requests.md`).

## Planted faults

Built with `--rust --define SHOPS_PLANT_STATE` or `--define SHOPS_PLANT_DRAW` (the glue defines `shops_plant_state` /
`shops_plant_draw`, read by the Rust; 0 otherwise):
- `SHOPS_PLANT_STATE` (state functions): `buysell_handle_click` leaves the hover row at -2 instead of -1 (draws the
  same: only the screen state hash's S7 part sees it, from the first shop frame with the cursor off the list), and
  `buysell_sell_item` pays one gold more per sale (the state trace's gold and the drawn gold see it at the first sale).
- `SHOPS_PLANT_DRAW` (a draw function): `buysell_draw_item_list` draws each price 2 pixels right (the draw hash only).

## Checks and acceptance (Observed, 2026-12-17)

- `cargo test --release`: 185 passed. Difftest 500,000 cases (10,000 per function): 0 differences (08:18); `--mutate
  all` with the three replaced mutants: 50 of 50 caught.
- Builds through the lock, all `unresolved 0; multiply defined 0`: x64 experimental `--rust` (07:16, 07:30),
  `--rust-check` (07:42), `--define SETTLE_UNINIT` (07:53), the two planted-fault exes (08:05, 08:18), plain x64
  (08:33), VC6 `--config fixed` (08:34). Strict sweep of the two units: 48 match, 0 lost (07:12).
- **Acceptance (game agent, 07:35-08:32, `R8\game\results\shops-*.txt`)**, `--rust` and `--rust-check` against this
  branch's settled build, with `ScreenTrace` + `ScreenTraceDraws`, `GrTrace` and the state trace:
  | Scenario | `--rust` vs settled | `--rust-check` vs settled |
  |---|---|---|
  | writer-shop-npcclick-v2 (the player path: a click on the merchant), 2,220 frames | all identical | no `differs` line; identical except GrTrace frame 1 |
  | writer-shop-more (harness opening), 2,600 | all identical | the same |
  | inventory-shop (harness), 3,600 | all identical | the same |
  | ui_screens-menus, 1,800 | all identical | the same |
  | characters-levels (item paging across 6 level changes), 7,800 | all identical | no `differs` line; GrTrace differs in 7 loading frames, ScreenTrace draw hash in 3 of them |

  The check exe's extra loading-screen frames are the load's wall-clock pacing (the game agent's note, Inferred),
  not the module: an open risk until shown.
- **Check mode, the `rc` exes' exit reports:** writer-shop-npcclick-v2 0 differences in 15,048 compared calls
  (19,072 Rust calls, 25,136 C++ calls); writer-shop-more 0 in 32,855; inventory-shop 0 in 13,671; characters-levels
  0 in 1,531; ui_screens-menus 0 in 167.
- **Rust side reached** (the `rs` exes' NOT CALLED lines, all five runs together): every function except the six
  class-(b) ones (scroll_up, scroll_down, drag_scrollbar, goto_armor, goto_jewelry, goto_misc), which no run called on
  either side; they are covered by the difftest and its mutants only.
- **Step 4 results** (`R8\dual\results.md`, game agent): item_page_out_all 20 compared, 20 same (07:32);
  buysell_handle_click 80 compared, 80 same (07:33, screen-7 frames without a press).
- **Planted faults, on writer-shop-npcclick-v2 against `--rust`:** `SHOPS_PLANT_STATE` caught: the state trace
  diverges at frame 1630 (the first sale's gold) and the draw hash at frame 1629 (the gold drawn). Its hover part is
  not seen yet: the screen state hash has no screen-7 case until the lead applies the request. `SHOPS_PLANT_DRAW`
  caught by the draw hash alone from frame 766 (983 of 2,221 frames; state trace identical).

## For the lead

- Apply the screen-7 case of `modern/screen_trace.cpp` (`R8\lead\requests.md`), then rerun plantS against `--rust` on
  writer-shop-npcclick-v2: the S7 part should differ from the first shop frame (the hover row -2).
- Run `node tools/rust-shops-difftest.mjs` and `--mutate all` (build lock).
- Shared edits by this module: none outside its slot. The two units have the rename windows, the `extern` table
  declarations (both under `RUST_SHOPS`) and the settle site (`RUST_SHOPS || SETTLE_UNINIT`).
- `docs/tools.md` (not edited): the difftest and the `SHOPS_PLANT_*` defines.
