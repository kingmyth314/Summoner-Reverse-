# inventory: round 8 notes (2026-12-17)

Module `inventory` of round 8 (`round8-plan.md`, lane 5): the inventory screen (screen 1, `game/new_inventory.cpp`,
70 functions) and the item info popup (`game/unnamed_item_info_popup_0x418580.cpp`, 23 functions), in Rust for the
64-bit player build.

Files: `src/rust/pathfinding/src/inventory.rs` (the Rust), `src/decomp/modern/rust_inventory.cpp` (the glue),
`src/decomp/include/engine/rust/inventory_rust.h` (layout asserts, declarations), the rename windows and two settle
sites in the two units, `tools/rust-inventory-difftest.mjs` with `src/rust/pathfinding/src/inventory/difftest.cpp`,
`difftest_root.rs`, `public.inc`, `names.inc`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76 fast-forwarded, Sum.exe and the address list copied) | 06:51 |
| End of the pre-port check (the two non-matching functions read; key index bytes dumped; no C++ fix) | 06:59 |
| Rename windows committed (strict sweep of the two units: 90 match, 0 lost) | 07:00 |
| Rust, glue and header written; cargo check and the glue's syntax check (both modes) clean; committed | 07:15 |
| First `--rust` link (unresolved 0, multiply defined 0, `.addr` written) | 07:15-07:22 |
| Difftest first run: the only differences were the light record's tint (a never-written read, settled) | 07:31 |
| Difftest 465,000 cases, 0 differences (after test-world fixes); mutants 88, then 93 of 93 | 07:58 / 08:12 |
| Acceptance 1 (five scenarios) passed; planted faults caught | 08:31 / 08:45 |
| plain x64 and VC6 `--config fixed` linked; final `--rust` relink; notes; end | 08:40-08:50 |

About 2 h, of which roughly 50 minutes went to waiting for the build lock (waits of 4 to 8 minutes per build).

Code lines of the two units (non-blank, not a `//` comment or preprocessor line, data tables included, before the
windows): 1,507 + 343 (Inferred from a line count of the source; not an exact tool count).

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** Of the 93 compiled functions, 91 are tagged `Confidence: exact`;
two are `likely`: `inventory_handle_click` (0x4159a0) and `inventory_drag_to_equip` (0x417220). These are also the
only two that do not byte-match (`vc6-matches.txt`: `differs`); the other 90 match (67 of new_inventory.cpp, all 23 of
the popup). The static initialisers (0x414d30-0x414db0, 0x418580 / 0x418590; `init_strptrs_5c1458` likely,
`init_empty_414d40` unsure in its pairing) are not functions the port takes: they stay C++.

**Step 2, read against the disassembly (Observed, `tools/asm.mjs fn`, 2026-12-17).**
- `inventory_handle_click`: the button loop (def flags `& 0xf`, the hover tooltip under flag 8 and
  `interface_input_ready`, the disabled / open-mode tests, then the flag 1 / 2 / 4 branches and their fall-through to
  the scroll bar test at 0x415a32), the thumb press, the list rows (font height times rows, the row loop with
  `ebp += fh`) and the key switch agree with the C++ in branch structure, call order, constants and argument order.
  The key table (0x415fd4: 0x415d5c, 0x415f3d, 0x415f5b, 0x415f1f, default 0x415f92) and its index bytes at 0x415fe8
  (dumped from Sum.exe) map Esc and I to the close, Q (0x10) to the journal with the `game_flags & 1` test, R (0x13)
  to the status screen, B (0x30) to the shop with `ui_has_owner_character`. The difference is register allocation.
- `inventory_drag_to_equip`: the requirements and the two-handed shield test (equipment[5] at +0x768, slot 9), the
  slot jump table (0x417478: cases 6 / 8 share 0x417360, 4 / 9 share 0x417333) and the heavy-armour tests (+0x770,
  slot 8), the hot-spot loop and the release (mouse mode 0, page out slot 0x12, `inventory_equip_item(slots[i],
  entry)`, sound 0x28) agree. With `ok` false, `i` and `n` are both 0 (esi and ebp cleared), as in the C++.
- Float order (the x64 objects of the main checkout's plain build, read with llvm-objdump): `update_scrollbar` casts
  each int to f32, then divides, multiplies and adds 0.5 in double (`cvtsi2ss`, `cvtss2sd`, `divpd`, `mulpd`,
  `addpd`, `cvttsd2si`); `drag_scrollbar` takes only `offset` through f32 and converts the track height and the count
  straight to double (`cvtsi2sdl`). The Rust's `thumb` and `drag_pos` do the same.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- **A never-written read, settled (2 sites).** `gr_light_desc`'s constructor (`reset`, 0x50f400) leaves `_unk0c` and
  the tint alone. `ui_render_item_mesh` and `inventory_draw_character` (weapon and shield) hand their local record to
  `ca_render_mesh`, which reads the tint in its vfx pass (`vfx_render_bitmap >= 0`; vsdk/unnamed_ca_mesh_0x50af80.cpp,
  the Glide, Direct3D and OpenGL back ends). Whether the vfx bitmap is ever set while the inventory draws is Unknown
  (it is set by `vfx_instance__setup_render_state` and cleared by `vfx_render_state_reset`). The Rust's record is
  zero-filled before the constructor, so it reads 0; the C++ now writes 0 too under
  `#if defined(RUST_INVENTORY) || defined(SETTLE_UNINIT)`. Found by the difftest (Observed: 527 differences in 9,300
  cases before, all in the logged tint, values 0x7ff6, 0x5a, 0x400000 against 0). `inventory_render_character` is not
  a site: `character_instance::render` writes the tint before it reads it (vsdk/unnamed_ca_render_0x520420.cpp).
  `_unk0c` has no reader of the light record in src/decomp or src/rust (Observed by grep of `_unk0c` in both trees, 2026-12-17: the other hits are other structures, e.g. a vfx instance's; the Rust ca_mesh reads the record at +0x08, +0x10, +0x1c, +0x20 only).
- No other uninitialised read: every out-parameter local is written by its callee first (`item_paging_find_player_slot`
  writes both slots on every path, `character_equip_item` sets both outputs to NULL first, `mouse_get_delta` writes
  all three; read 2026-12-17).
- Unbounded indexes kept as raw pointer arithmetic: `resolution_index`, `ui_hires`, the hot-spot button of
  `inventory_drag_from_equip` (written without a range test), `inventory_item_actions[choice]`, the action string
  table, the equipment slot, the spell number, the model offset slot.
- NULL dereferences of the original kept (both crash): `status_character` in the functions that do not test it,
  `get_list_item`'s NULL in `drag_to_equip` and `set_row_color`, a charge effect of NULL in `use_selected_item` (the
  popup offers Use only with one). A zero scroll-bar tile height divides by zero in both (Rust: panic -> abort).
- `ui_choice_popup_show`'s last argument is the enabled array's address cast to int (D103); the 64-bit C++ passes its
  low 32 bits (Observed in the x64 object: `movl %eax, 0x38(%rsp)` after `leaq`), and so does the Rust
  (`as usize as i32`).

**Step 4 (dual calls against the original):** requested for the two non-matching functions (`R8\dual\requests.md`).
The game agent's results (`R8\dual\results.md`, 07:31-07:35): `inventory_handle_click` **120 of 120 calls the same**
(pt-03, screen 1, mouse mode 0); `inventory_drag_to_equip` struck by the game agent (the harness's `drag` presses,
moves and releases in one command, and the release frame equips, which allocates; the checker must not run it twice).
Struck for the other 90: they byte-match Sum.exe, so a dual call can only show what the byte match proves.

**The scope ledger (name scan of src/decomp and src/rust, 2026-12-17):** every function of the two units has a
caller in the source: the 58 never reached in reach-r6.md are called from the units themselves, from the screen
table and the HUD (`interface_set_screen(1, ...)` in new_hud.cpp, new_buysell.cpp, new_automap.cpp), from
`gametarget.cpp` (the three `world_use_*`) and from `new_buysell.cpp` (`item_info_popup_open_type`). None is
multiplayer-only or script-editor-only: **all 93 are ported**.

## The port

As the 64-bit experimental build compiles the units. Build branches: one `FIXED_BUILD` site,
`inventory_category_first_index` (K4 `InventoryCategoryButtons`: the identify list's row instead of the inventory
index; ported as the 64-bit build has it, the `[Fixes]` key is compiled in, not a runtime check: the C++ has no
runtime test either). The widescreen wrappers (`experimental/ui_shift.h`, included last by both units): `gr_string`,
`gr_rect`, `gr_get_clip`, `gr::set_clip`, `gr_screen_width` / `_height` become `ui_gr_*`; the glue includes the same
header last, so its shims call the same wrappers (and the screen trace's draw hook sees the Rust's draws). No
`EXPERIMENTAL_BUILD` or `MODERN_BUILD` branch in the units.

The data stays C++'s (the two units' tables and .bss, read by name; the const tables got `extern` declarations under
`RUST_INVENTORY`, because a namespace-scope const has internal linkage). The game's records are read at the 64-bit
offsets asserted in `inventory_rust.h`: Character (type, pos, handle, instance, live_next, flags, info, prop tags,
equipment), char_info (name, species, `_unk168`, flags), ItemType (name, kind, mesh, slot, charge effect; 0x148
bytes), item_info, party_inventory_entry, item_charge_effect, Player (next, handle, skill cooldowns), spell_info
(flags, target radius), gr__Screen (the clip origin), gr_light_desc (0x28 bytes; constructed through a shim).
Calls out: 95 `inventory_cb_*` shims (member functions included: the two timers, `GameTimer::elapsed`, `get_skill`,
`hero_model_prefix`, `add_cast_spell`, `make_identity`, the character instance's `process`, `render` and
`get_bone_world_transform`, the light's constructor through placement new). No widget is used (the screens draw
their own button tables). The Rust functions call each other directly; the popup's functions are called directly by
the inventory's Rust, and by the shop (C++) through the public names.

## The function ledger (93 ported: 45 compared, of them 10 only for the calls that cannot act; 48 trace-only; 0 left in C++; 0 not ported)

Check mode (`--rust-check`): Rust first on a snapshot of the two units' .bss without the two repeat timers (clock
readings), plus `gr_screen.offset_x` / `offset_y`; the snapshot written back; the C++; results and bytes compared;
the game keeps the C++'s; outermost call only. No function of the units draws a random number. The "cannot act"
predictions use only pure queries the functions call themselves (`point_in_rect`, `mouse_was_pressed`,
`mouse_was_double_clicked`, `mouse_is_down`, `mouse_get_delta`, `ui_message_box_is_active`, `RealtimeTimer::valid`;
read 2026-12-17: none writes). Compared functions call only reads outside the units (`item_is_identified`,
`party_inventory_find_first_in_category`, `party_count_active`, `skill_is_available` (game-time cooldowns, stable in a
frame), `living_from_handle`, `item_has_magic_info`, `item_can_destroy`, `character_meets_item_requirements`).

Coverage: (a) reached in a scenario (reach-r6.md, or the writer's `writer-inv-basic` / `writer-inv-more`, which ran
and repeat on plain: game agent, 07:09-07:10; and this module's `tools/repro/inventory-more.txt` (pt-35), which ran and repeats on plain, game agent 07:51); (b) the difftest with its mutant caught. Class (a) holds once the lead's
plain / settled against `--rust` comparison of those scenarios is identical (requested; see "What the lead must run").

| Function | Mode | Class |
|---|---|---|
| inv_cameras_parse_table, inventory_load_bitmaps, inventory_init, inventory_page_in_equipped | t | (a) |
| inventory_update_species_tab, update_category_buttons, category_first_index, update_scrollbar, update_trade_buttons, update_equip_slots, count_rows | c | (a) |
| inventory_leave | c unless a pause / anim / shop bit is set | (a) |
| inventory_mouse_in_panel, get_list_item | c | (a) |
| inventory_frame | c unless it could act (message box off and: the popup's prediction; mode 0 the click prediction; mode 1 a release or repeat; modes 3-5) | (a) |
| inventory_handle_click | c unless a screen key, a press or double click, wheel movement, or the cursor over a tooltip button | (a) |
| inventory_equip_index_for_button, update_item_buttons | c | (a) (writer-inv-basic, -more) |
| inventory_can_identify | c | (b) (offered only for an unidentified item) |
| inventory_hover_tooltips | t (tooltip) | (a) |
| inventory_show_item_info | t (opens the popup) | (a) (writer-inv-basic) |
| inventory_page_up, page_down, scroll_up, scroll_down | c | (a) (writer-inv-more) |
| inventory_button_action, prev_member, next_member, interface_close_screen | t | (a) |
| inventory_goto_other_screen, goto_status | t | (a) (inventory-more; writer-inv-more's Use step closed the screen first) |
| inventory_goto_category0, 1, 2, 3, 4 | c | (a) (3: inventory-more) |
| inventory_update_buttons | c unless a release or repeat could act | (a) |
| inventory_drag_scrollbar | c | (a) (writer-inv-more) |
| inventory_popup_result, use_selected_item, confirm_destroy, destroy_selected_item | t | (a) (writer-inv-more) |
| inventory_confirm_destroy_cb | c with a button other than 0 | (a) (writer-inv-more) |
| inventory_use_list_item_begin, use_equipped_item_begin, identify_item | t | (b) (a targeted item / an unidentified item with an identifier in the party) |
| inventory_unequip_item | t | (a) (inventory-more) |
| inventory_drag_to_equip, drag_from_equip | c while the button is held | (a) (writer-inv-basic) |
| inventory_equip_item, swap_rings | t | (a) (writer-inv-basic) |
| inventory_draw, draw_list_rows, set_row_color, draw_scrollbar, draw_item_model, ui_render_item_mesh, draw_character, render_character | t (draw) | (a) |
| inventory_item_view_offset, model_view_begin, model_view_end | c | (a) |
| inventory_draw_drag_item, draw_item_preview, draw_equipped_hover | t (draw) | (a) (writer-inv-basic) |
| inventory_preview_view_begin | c | (a) (writer-inv-basic) |
| inventory_refresh_for_character | t (pages items in) | (a) |
| world_use_item_on_object, world_use_equipped_item_on_object, world_use_item_at_point | t | (b) (a targeted item used through the world mouse) |
| item_info_popup_load_bitmaps, open_item, setup | t | (a) |
| item_info_popup_update_scrollbar | c | (a) |
| item_info_popup_open_type | t | (b) (the shop's info on a type: a shop scenario with Info would reach it) |
| item_info_popup_frame, handle_click | c unless they could act | (a) (writer-inv-basic) |
| item_info_popup_page_up, page_down | c | (a) (inventory-more: the wheel) |
| item_info_popup_scroll_up, scroll_down, drag_scrollbar | c | (b) (no item text longer than a page in the scenarios: the arrows stay disabled; Inferred) |
| item_info_popup_close, button_action | t | (a) |
| item_info_popup_update_buttons | c unless a release or repeat could act | (a) |
| item_info_popup_render, draw_title, draw_text, draw_scrollbar, draw_model | t (draw) | (a) |
| item_info_popup_view_begin, view_end, is_active | c | (a) |

Counts: class (a) 82 (63 of the screen, 19 of the popup), class (b) only 11, class (c) 0 (pending the acceptance
runs for class (a)). Every function, class (a) included, has a mutant in the difftest.

## Traps

- **The CMP macros' Rust names.** The exports drop the `inventory_` prefix (`rs_inventory_update_scrollbar`), the
  public names keep it; a macro pasting `rs_inventory_##name` would have named `rs_inventory_inventory_...`.
- **The light record's tint** (step 3): a stand-in that logs a record field by field shows a never-written read that
  a byte compare of the game's frames cannot.
- **The const tables** need `extern` declarations (mainmenu.md, ui_screens.md).
- `inventory_str_ref` holds a reference: in memory one pointer (the slot's address) per entry; the Rust reads the table
  as `[*mut *mut c_char; 5]` and passes the slot to `localize_string_or_invalid`, as the asm does (0x415bbf).

## The screen state hash (request to the lead)

`modern/screen_trace.cpp` is not this module's file. The exact change (screen 1's case and the popup whenever it is
visible, since it also opens over the shop, screen 7) is in `R8\inventory\screen_trace-request.patch.txt` and
`R8\lead\requests.md` (07:05): screen 1's mouse mode, pressed button, selected row, scroll position, row count, open
mode, pause bits, the list-row flag, the scroll bar, the five actions and their enabled bytes, the 45 records; the
popup's mouse mode, pressed button, scroll position, line count, source, scroll bar, the item's type name and its 7
records (`B101`). The repeat timers and raw pointers are left out. The planted state fault below changes the thumb,
which the extension hashes (`S1 ... sb`), and is also seen by the draw hash without it.

## Planted faults (scratch builds; never committed as enabled)

The glue defines `inventory_plant_flags` (0 in every normal build); the Rust reads it:
- `--define INVENTORY_PLANT_STATE` (bit 1): `inventory_update_scrollbar` puts the thumb one pixel low (state: the
  thumb's y; draw: the scroll bar tiles). Seen on a list longer than a page: `writer-inv-more` (36 rows).
- `--define INVENTORY_PLANT_DRAW` (bit 2): `inventory_draw_list_rows` draws each count one pixel to the right (draw
  only; the state hash unchanged). Seen whenever the list has rows: both writer scenarios.

Build: `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --define
INVENTORY_PLANT_STATE --out build/inv-plant-state` (and the same with `INVENTORY_PLANT_DRAW`, `--out
build/inv-plant-draw`).

## Checks (Observed, 2026-12-17)

| Check | Result |
|---|---|
| `cargo test --release` | 184 passed (two tests of this module: the float forms, the hot-spot map) |
| Strict sweep of the two units (windows and the two settle sites in) | 90 match, 2 differ (the two non-matching functions, as before), **0 lost** (07:00, again 08:18) |
| `--rust` link | 259 units, unresolved 0, multiply defined 0, `.addr` written (07:22, 07:53) |
| `--rust-check` link | unresolved 0, multiply defined 0 (08:02) |
| settled reference (`--define SETTLE_UNINIT`, with this module's settle sites) | unresolved 0, multiply defined 0 (08:14) |
| planted-fault exes (`INVENTORY_PLANT_STATE`, `INVENTORY_PLANT_DRAW`) | each unresolved 0, multiply defined 0 (08:32, 08:36) |
| plain x64 experimental; VC6 `--config fixed` | each unresolved 0, multiply defined 0 (08:40, 08:41) |
| final `--rust` relink on the last sources | unresolved 0, multiply defined 0 (08:42) |
| Difftest `node tools/rust-inventory-difftest.mjs` | 465,000 cases (3,719 to 5,000 per function), **0 differences** |
| `--mutate all` | **93 of 93 caught** (46,500 cases each). First pass 88: five mutants were too weak for the test's world (the thumb-press paths of the two handle_click, the `<= 0` clamp of the two page_up, and draw_item_preview's view slot, invisible because the stand-ins did not log the clip origin); replaced by mutants on always-run lines, and the 3D stand-ins now log `gr_screen.offset_x / y`; all five caught (40 to 466 differences in 500 calls) |

**Class (a) from the Rust side (Observed):** the union of the `--rust` exe's Rust call counters over the five acceptance runs is non-zero for exactly the 82 class (a) functions and zero for the 11 class (b) ones.

**Acceptance runs (game agent, 2026-12-17 08:20-08:31, `R8\game\results\inventory-*.txt`):** `writer-inv-basic`,
`writer-inv-more`, `inventory-more`, `ui_screens-menus`, `inventory-shop` (harness: class (a) only), with
`ScreenTrace` + `ScreenTraceDraws`, `GrTrace` and the state trace:
- `--rust` against this module's settled build and against the round's settled build at 35732b76 (without the two
  tint settles): **identical in every frame** (state trace, screen trace with draws, GrTrace) on all five. The two
  settles make no traced difference here (the vfx pass never ran during the inventory's draws: Inferred).
- `--rust-check`: no `differs` line; **256,117 compared calls, 0 differences**, 40 of the 45 compared functions
  compared (never in these runs: inventory_leave (always unpauses here), inventory_can_identify,
  item_info_popup_scroll_up / _down / drag_scrollbar). Every trace identical except GrTrace's frame 1 (the save's
  load: the check exe loads slower and draws a different number of loading-screen frames; the game agent sees the same
  for every check exe).
- Planted faults (game agent 08:39-08:45, each against this module's settled build): `INVENTORY_PLANT_STATE` on `writer-inv-more`: **caught at frame 120** (the first frame of the screen) by the draw hash (1,749 of 3,001 frames differ) and GrTrace (kind bitmap: the scroll bar tiles); the state hash unchanged, as expected without the screen-1 extension; the state trace identical (the module's state is not in it). `INVENTORY_PLANT_DRAW` on `writer-inv-basic`: **caught at frame 180** by the draw hash (1,629 of 2,101 frames) and GrTrace; the state hash and the state trace identical in every frame, as a draw-only fault should be.
- The `--rust` exe of these runs was linked at 07:53, possibly from the Rust before the change that made the two
  resolution-indexed reads raw (no behavioural change for indexes 0-2); the `--rust-check` and fault exes include it,
  and the final relink (08:42) does.

## What the lead must run

- `node tools/rust-inventory-difftest.mjs` and `--mutate all` (build lock).
- The five scenarios above, plain / settled against `--rust` and `--rust-check` (ScreenTrace + draws, GrTrace,
  state trace), with the screen-trace extension applied (`R8\inventory\screen_trace-request.patch.txt`).
- At the merge: apply the screen-trace extension (screen 1 and the popup; `R8\inventory\stpatch.mjs` applies the hash part and was syntax-checked on a copy); then a planted state fault (build with
  `--define INVENTORY_PLANT_STATE`) should also change the state hash (`S1 ... sb`).
- `tools/repro/inventory-more.txt` is new (ran twice on plain, identical; game agent 07:51).

## Open risks

- The state-hash extension is not applied or shown yet (the state fault was caught by the draw hash and GrTrace only).
- The two settle sites change the settled reference at the merge (no traced difference on the five scenarios).
- Never compared in the game (difftest only): inventory_leave, inventory_can_identify, the popup's scroll_up / scroll_down / drag_scrollbar.
- The shop (new_buysell, round 8 shops lane) calls the popup's public names: a shops check-mode comparison that reaches item_info_popup_frame runs this module's nested check inside it (independent depth guards); watch the first shops + inventory `--rust-check` run with the popup open over the shop.
