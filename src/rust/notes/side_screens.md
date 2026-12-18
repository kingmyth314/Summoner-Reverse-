# side_screens: round 9 notes (2026-12-17)

Module `side_screens` of round 9 (`round9-plan.md`, lane 4): the journal (screen 10, `game/new_journal.cpp`, Sum.exe
0x41a940-0x41be94), the assess window (screen 20, `game/new_assess.cpp`, 0x4011b0-0x401e7c), the tutorial hint boxes
(the HUD's overlay, `game/new_tutorial.cpp`, 0x42e630-0x42f1df) and the scrolling credits (screen 21,
`game/new_credits.cpp`, 0x408590-0x408d72) in Rust.

Files: `src/rust/pathfinding/src/side_screens.rs` (the Rust), `src/decomp/modern/rust_side_screens.cpp` (the glue),
`src/decomp/include/engine/rust/side_screens_rust.h` (layout asserts, declarations), the rename windows, extern
declarations and layout asserts in the four units (all under `RUST_SIDE_SCREENS`), `tools/rust-side_screens-difftest.mjs`
with `src/rust/pathfinding/src/side_screens/difftest.cpp` and `difftest_root.rs`, the scenario
`tools/repro/side_screens-journal-scroll.txt`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (step 0: base 25d67f0c, Sum.exe and hybrid-addrs.txt copied) | 22:11 |
| Format-4 fields requested (`R9\lead\requests.md`) | 22:16 |
| End of the pre-port check; dual-call and writer requests filed | 22:21 |
| Rename windows committed (strict sweep of the four units: 67 match, 2 differ, 0 lost) | 22:25 |
| Rust, header, glue written; first rustc build of the Rust (clean) | 22:33 |
| First difftest run: 0 differences in 70,000 cases | 22:40 |
| `--mutate all`: 69 of 70 caught; the one equivalent mutant (credits_draw) replaced and caught (6,920 differences in 10,000 calls) | 22:50 |
| Full difftest: 0 differences in 700,000 cases (10.6 s) | 22:51 |
| Link builds, each `unresolved 0; multiply defined 0`: `--rust` / `--rust-check` / plain x64 / VC6 `--config fixed` | 22:59 / 23:07 / 23:17 / 23:26 |
| Acceptance requested (`R9\game\requests.md`); strict sweep of the four units on the final tree: 67 match, 2 differ, 0 lost | 23:10 / 23:31 |
| Notes committed; report | 23:34 |

Code lines of the four units (non-blank, not a `//` comment or preprocessor line, data tables included): 1,536 (the Rust: 1,979 non-blank, non-comment lines, the extern declarations included).

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** The four units have 69 addressed functions plus the two folded
`*_mouse_in_panel` (`ui_return_true`, 0x4063a0): 71. In `src/decomp/vc6-matches.txt` 67 match and two differ:
`assess_format_info` (0x4013f0, `Confidence: likely`, D24203) and `journal_handle_click` (0x41af80, `likely`). The other
`likely` comments (`assess_update_buttons`, the tutorial's dynamic initialisers) are byte matches or not ported.

**Step 2, reading against the disassembly (Observed, `node tools/asm.mjs fn`).**
- `journal_handle_click` 0x41af80, read instruction by instruction: the button loop (`test [esi-0x10], 4`, the def flags
  `& 3`, the pressed index stored and flag 2 set before the flag-1 / flag-2 tests; flag 1 with a press invalidates the
  timer, flag 2 acts with `pressed + 1` and sets the 500 ms timeout; a lit button without a press falls to the thumb
  loop), the two list thumbs then the description thumb (index 3), the row loop (`rows = min(count, page)`,
  journal_get_quest before mouse_was_pressed, the hover kept on no press), the description test (`cmp / jge`, D13909),
  the key switch through the byte table 0x41b438 over key - 1 into the jump table 0x41b424 (decoded: Esc 0x01 and Q
  0x10 to screen 0 with sound 0x24; R 0x13 to screen 2; I 0x17 to screen 1 with the zero page byte in the dead key
  slot; B 0x30 to screen 7 after ui_has_owner_character, a failed B falling to the wheel), and the wheel tail (dz > 0
  page up, < 0 page down, the description for index 3). No behavioural difference.
- `assess_format_info` 0x4013f0: the multiplayer name (`_stricmp` with "onif" then `localize_strings[351]` read
  directly; else `strcspn` with "#01234567890", `strncpy` and the terminator, or `strcpy`), else
  `character_get_display_name`; the level `movsx` of the short, the HP `_ftol`, `get_max_stat(0)`, the damage (the
  weapon's type +0x68 unless the info flag 0x200, else the info's +0x38, both zero-extended), protection and magic
  resistance `* 100.0f + 0.5f` through `_ftol`, the 7-dword resistance copy, `sprintf(assess_text, L828, name, level,
  hp, max_hp, damage, protection, magic)` (the push order read), the loop skipping index 3 and level 2 with the four
  strcats ("\n", the damage type name, ": ", the level name, both through `localize_string_or_invalid`), and the line
  count (1, then one per '\n' of strlen). No behavioural difference.
- Every other function byte-matches, so its constants, branches, call targets and x87 order are the original's by
  construction. The float expressions of the 64-bit build (in double, `-ffp-eval-method=double`) are reproduced in the
  Rust and checked by the difftest against clang's own compile of the C++: the scaled bitmap sizes (`+ 0.5f`; the
  scrollbar tile without it), the journal's thumb and drag forms `(float)a / int * int + 0.5f`, assess's thumb form
  with every operand cast to float, protection and magic `* 100.0f + 0.5f`, the HP `(int)` of a float, the credits
  scroll `y -= speed * frametime * scale` (1.6f / 1.25f widened), the start `(float)height + 10.0f`, the fade
  `(float)((float)num / (double)den)` with vector.h's `float_max` / `float_min` (`a > b ? a : b`, `a < b ? a : b`: a NaN
  alpha gives 0) and `* 255.0f`, the tutorial's `!(level_session_time < 0.5f)` (a NaN time passes, as in the C++).

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do (Observed in the source, 2026-12-17):**
- **No settle site.** Candidates read: `flag2` of `tutorial_cond_combat_part2` (`savegame::two_stage_get` stores both
  outputs before any return: `*open = false; *locked = false;` first), `w` / `h` of `credits_draw`
  (`gr_get_string_size` stores both on every path, the NULL string included), the three `mouse_get_delta` outputs,
  `name` of `assess_format_info` (every branch writes it), the clip rectangle of `assess_draw_text`
  (`gr_get_clip` writes four).
- `journal_draw_description` reads `lengths[i - 2]` / `starts[i - 2]` for `i` up to `first_line + min(lines + 2, 10) -
  1`. The scroll, page and drag functions keep `journal_desc_first_line <= max(0, line_count - 10)` and
  `journal_select_quest` sets the count from the same text (paused, the step cannot change), so `i - 2 < lines`: no
  stale slot is read in the game (Inferred from the source). The Rust cannot read a C++ stack slot past its own 16:
  past them it draws an empty line and counts `RS_SS_EV_DESC_LINE_RANGE` ("journal description line past the 16 split
  lines"); never expected.
- The three thumb draws divide by a bitmap height (`journal_scrollbar_bm_h`, `assess_scrollbar_bm_h`): 0 would crash the
  C++. The Rust draws no whole tiles and counts `RS_SS_EV_SCROLL_DIV0`; never expected (a loaded bitmap's height).
- `credits_parse_table` (left in C++) tests `credits_lines[start]` (the output buffer indexed by the input offset, the
  original's slip): bytes of the level pool written by an earlier user. Both builds run the same C++ there.
- Unbounded indexes kept as raw pointer arithmetic: every layout table `[resolution_index]`, the bitmap names
  `[ui_hires]`, `journal_buttons[pressed + 1]` (pressed 18 would touch record 19, past the array: the pressed index is
  only ever a HiLite record, 1..17; the difftest leaves 18 out), `assess_buttons[pressed + 1]` (the same with 6 / 7),
  the journal's per-list arrays `[list]` (the drag index: 0, 1 or 3), `quest_table[i]` through `quest_count`,
  `steps[step]`, `damage_type_loc_names[i]`, `resistance_level_names[r]` (a resistance level from the table),
  `tutorial_entries[i]`, the page tables `[tutorial_page]` (the difftest keeps the page inside the entry's own table),
  `lobjs[lobj_find_by_name(...)]` (-1 not tested, as the C++).
- No NULL test of `door_from_lobj`'s result in `tutorial_cond_combat_part2` (Inferred: the masad door "invis-door01" is a
  door object), of `tutorial_current->pages` outside its own tests, of `credits_lines` in `credits_draw` (only after
  credits_init): the Rust goes through the same shims / reads, also without a test.
- The tutorial entries' `cond` pointers are the public names (the table's dynamic initialiser binds them). The Rust's
  `tutorial_frame` calls them through the table as the C++ does (`unwrap_unchecked`: the table never holds NULL), so the
  check build's nested call runs the C++ condition and the `--rust` build the glue's forwarder to the Rust.
- The `.rdata` tables (journal 10, assess 4, credits 6) are namespace-scope `const` (internal linkage): `extern`
  declarations before them under `RUST_SIDE_SCREENS`. `assess_point` moves above them under the define (the extern
  declaration of `assess_text_origin` needs the complete type). `tutorial_entry` (0x30 in the 64-bit build) and
  `tutorial_str_ref` (one pointer) are asserted in the unit under `RUST_SIDE_SCREENS`; the glue's own mirror
  `tutorial_entry_glue` asserts 0x30 too.

**Step 4 (dual calls against the original):** requested in `R9\dual\requests.md` (22:21) for the two non-matching
functions: `journal_handle_click` (the journal open on pt-08, key 0, no press: the calls that cannot act) and
`assess_format_info` (needs the Assess skill used on an enemy: screen 20; state assess_text and assess_line_count).
Struck for the other 69: they byte-match, so a dual call can only show what the byte match proves.
**Result:** none yet at 23:34 (the game agent's progress line of 23:25: "dual s2 (options_init, journal_handle_click)
waiting for slot"). Owed: the result in `R9\dual\results.md`.

**The scope ledger (read in the source, 2026-12-17):** every function of the four units is ported but
`credits_parse_table` (left in C++: below). The never-reached functions of reach-r6.md all have callers in the running
source: the assess functions through `interface_set_screen(20, &t)` in `new_spell.cpp` (the Assess skill) and the
interface's screen tables (frame, draw, leave, `assess_mouse_in_panel` in
`interface_mouse_over_panel` case 20); the credits through `goto_credits` (the main menu's Credits
button, `new_mainmenu.cpp`, and the two endings' montages, `level_script_templeint2.cpp`) -> `state_credits_enter` ->
`interface_set_screen(21, NULL)` and the interface tables (case 21); the journal's scroll, page, drag and goto functions through
`journal_handle_click`, `journal_button_action` and `journal_update_buttons`; `tutorial_close`, `tutorial_layout`,
`tutorial_ok_hit_test` through `tutorial_frame`; `cmd_Ignore_tutorial` through the console command table
(`ccmd_Ignore_tutorial`). None is multiplayer-only or script-editor-only; the multiplayer branch of
`assess_format_info` (the char_info name) is ported as a branch.

**Build branches:** none in the four units. They have no `FIXED_BUILD`, `EXPERIMENTAL_BUILD` or `MODERN_BUILD` site; their
only experimental dependency is `experimental/ui_shift.h` (the widescreen wrappers: `gr_string`, the clip calls and
`gr_screen_height` become `ui_gr_string`, `ui_gr_get_clip`, `gr::ui_set_clip`, `ui_gr_screen_height` under
`FIXED_BUILD`). The glue includes the same header last, so its shims call the same wrappers (and the screen trace's draw
hook sees the Rust's draws). `ui_bitmap_scaled`, `gr_get_string_size`, the colour, alpha and fade calls are plain in
both.

## The port

Check mode (`--rust-check`): Rust first on a snapshot of the unit's .bss (one snapshot function per unit: the compared
functions of a unit write only their own unit's variables), the snapshot written back, the C++, results, out-arguments
and bytes compared; the game keeps the C++'s; outermost call only (the depth guard, one for the module). No function of
the units draws a random number. The "cannot act" predictions use only the pure queries the functions call themselves
(`point_in_rect`, `mouse_was_pressed`, `mouse_is_down`, the repeat timers' `valid` / `elapsed`, `savegame::get_flag`,
`level_script_find_index`, `interface_get_screen`; read in the source: none writes). Inside the Rust side the units'
own calls go to the Rust exports directly (as status.rs does), so the Rust runs all the way down; the tutorial
conditions are called through the entry table.

Widgets: the units use no VSDK widget; the text box is the interface core's `ui_draw_text_box`, called through a shim.

### Function ledger

Coverage: (a) = reached by a scenario (reach-r6.md and the game agent's results of this round, `R9\scen-queue\*.result`);
every ported function also has a caught mutant in the difftest, so every one is (b) as well.

| Function | Address | Check mode | Coverage |
|---|---|---|---|
| journal_load_bitmaps | 0x41a960 | trace-only (bm_load, progress) | (a) reach-r6; (b) |
| journal_init | 0x41ab10 | trace-only (pauses) | (a) reach-r6; (b) |
| journal_update_list_scrollbar | 0x41abf0 | compared | (a) reach-r6; (b) |
| journal_select_quest | 0x41ad40 | compared | (a) reach-r6; (b) |
| journal_update_desc_scrollbar | 0x41ade0 | compared | (a) reach-r6; (b) |
| journal_leave | 0x41aef0 | trace-only (unpauses, the status model, the shopkeeper) | (a) reach-r6; (b) |
| journal_mouse_in_panel | folded (0x4063a0) | compared | (a) reach-r6; (b) |
| journal_frame | 0x41af30 | compared when it cannot act (mode 0 / 1 predicates, mode 2) | (a) reach-r6; (b) |
| journal_handle_click | 0x41af80 | compared without Esc / Q / B / I / R and a press | (a) reach-r6; (b) |
| journal_get_quest | 0x41b470 | compared | (a) reach-r6; (b) |
| journal_list_page_up | 0x41b4d0 | compared | (a) writer-journal-shop (22:30); (b) |
| journal_list_page_down | 0x41b520 | compared | (a) writer-journal-shop (22:30); (b) |
| journal_desc_page_up | 0x41b570 | compared | (a) writer-journal-shop (22:30); (b) |
| journal_desc_page_down | 0x41b5a0 | compared | (a) writer-journal-shop (22:30); (b) |
| journal_button_action | 0x41b5d0 | trace-only (screens, sounds) | (a) reach-r6; (b) |
| journal_goto_shop_or_status | 0x41b6f0 | trace-only (screen) | (a) writer-journal-shop (22:30); (b) |
| journal_goto_inventory | 0x41b720 | trace-only (screen) | (a) writer-r9-journal-automap (R9 reach-update); (b) |
| journal_list_scroll_up | 0x41b750 | compared | (b) only: no player-path run reached it yet (below) |
| journal_list_scroll_down | 0x41b780 | compared | (b) only: no player-path run reached it yet (below) |
| journal_desc_scroll_up | 0x41b7c0 | compared | (b) only: no player-path run reached it yet (below) |
| journal_desc_scroll_down | 0x41b7e0 | compared | (b) only: no player-path run reached it yet (below) |
| journal_update_buttons | 0x41b810 | compared when no release or repeat would act | (a) reach-r6; (b) |
| journal_drag_scrollbar | 0x41b8e0 | compared | (b) only: no player-path run reached it yet (below) |
| journal_draw | 0x41b9f0 | trace-only (draws) | (a) reach-r6; (b) |
| journal_draw_quest_list | 0x41ba60 | trace-only | (a) reach-r6; (b) |
| journal_draw_description | 0x41bbf0 | trace-only | (a) reach-r6; (b) |
| journal_draw_list_scrollbar | 0x41bd40 | trace-only | (a) reach-r6; (b) |
| journal_draw_desc_scrollbar | 0x41be00 | trace-only | (a) reach-r6; (b) |
| assess_load_bitmaps | 0x4011d0 | trace-only (bm_load, progress) | (a) reach-r6; (b) |
| assess_init | 0x401380 | trace-only (pauses or stops the player) | (b) only: no player-path run reached it yet (below) |
| assess_format_info | 0x4013f0 | compared (writes assess_text) | (b) only: no player-path run reached it yet (below) |
| assess_update_scrollbar | 0x4016d0 | compared | (b) only: no player-path run reached it yet (below) |
| assess_leave | 0x4017e0 | trace-only (unpauses) | (b) only: no player-path run reached it yet (below) |
| assess_frame | 0x4017f0 | compared when it cannot act | (b) only: no player-path run reached it yet (below) |
| assess_handle_click | 0x401840 | compared without Esc and a press | (b) only: no player-path run reached it yet (below) |
| assess_page_up | 0x401a20 | compared | (b) only: no player-path run reached it yet (below) |
| assess_page_down | 0x401a50 | compared | (b) only: no player-path run reached it yet (below) |
| assess_button_action | 0x401a80 | trace-only (screen, sounds) | (b) only: no player-path run reached it yet (below) |
| assess_scroll_up | 0x401ad0 | compared | (b) only: no player-path run reached it yet (below) |
| assess_scroll_down | 0x401af0 | compared | (b) only: no player-path run reached it yet (below) |
| assess_update_buttons | 0x401b20 | compared when no release or repeat would act | (b) only: no player-path run reached it yet (below) |
| assess_drag_scrollbar | 0x401bf0 | compared | (b) only: no player-path run reached it yet (below) |
| assess_draw | 0x401c80 | trace-only (draws) | (b) only: no player-path run reached it yet (below) |
| assess_draw_text | 0x401ce0 | trace-only (draws, the clip) | (b) only: no player-path run reached it yet (below) |
| assess_draw_scrollbar | 0x401da0 | trace-only | (b) only: no player-path run reached it yet (below) |
| assess_mouse_in_panel | 0x401e50 | compared | (b) only: no player-path run reached it yet (below) |
| cmd_Ignore_tutorial | 0x42e910 | trace-only (the console) | (a) writer-console-r9 (22:34); (b) |
| tutorial_cond_basic_controls | 0x42e9d0 | compared when its flag tests say false | (a) reach-r6; (b) |
| tutorial_cond_combat_part1 | 0x42ea40 | compared when its flag tests say false | (a) reach-r6; (b) |
| tutorial_cond_combat_part2 | 0x42ead0 | compared when its flag tests say false | (a) reach-r6; (b) |
| tutorial_cond_sewer_flece | 0x42ec00 | compared when its flag is set | (a) reach-r6; (b) |
| tutorial_cond_ring | 0x42ec90 | compared when its flag tests say false | (a) reach-r6; (b) |
| tutorial_reset | 0x42ecf0 | compared | (a) reach-r6; (b) |
| tutorial_show | 0x42ed00 | trace-only (pauses) | (a) reach-r6; (b) |
| tutorial_close | 0x42ed90 | trace-only (unpauses) | (a) writer-ls-masad-newgame (R9 reach-update); (b) |
| tutorial_layout | 0x42edb0 | compared (out-arguments) | (a) writer-ls-masad-newgame (R9 reach-update); (b) |
| tutorial_ok_hit_test | 0x42eea0 | compared | (a) writer-ls-masad-newgame (R9 reach-update); (b) |
| tutorial_frame | 0x42ef00 | compared when no condition can fire and no Space / Esc / press with a hint | (a) reach-r6; (b) |
| tutorial_draw | 0x42f020 | trace-only (draws; sets tutorial_drawn) | (a) reach-r6; (b) |
| tutorial_is_active | 0x42f1c0 | compared | (a) reach-r6; (b) |
| tutorial_mouse_in_panel | 0x42f1d0 | compared | (a) reach-r6; (b) |
| credits_init | 0x4085b0 | trace-only (bm_load, the table, music) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_exit | 0x408970 | trace-only (game state) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_get_line_size | 0x408980 | compared (out-arguments) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_leave | 0x4089c0 | trace-only (fade, the level pool, music) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_mouse_in_panel | folded (0x4063a0) | compared | (b) only: no player-path run reached it yet (below) |
| credits_frame | 0x4089f0 | compared when the timer has not elapsed and no Esc | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_finish | 0x408a90 | trace-only (fade, music, the timer) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_draw | 0x408ac0 | trace-only (draws; may call credits_finish) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |
| credits_draw_lines | 0x408ba0 | trace-only (draws; writes credits_left_align) | (a) writer-r9-help-credits (R9 reach-update), writer-credits-mainmenu (23:22); (b) |

70 ported functions: 42 compared (some only for the calls that cannot act: the predicates above), 28 trace-only. Coverage: 47 in (a), 70 in (b), 0 in (c); the 23 (b)-only functions are listed under "Open". Left in C++ (1): `credits_parse_table` 0x408620 (a `TextFile` local with a destructor:
the brief's rule; the Rust's `credits_init` calls it through a shim). The dynamic initialisers (the three timers, the
five tutorial page tables, the entry table, the console command: 0x4011b0-0x4011c0, 0x408590-0x4085a0,
0x41a940-0x41a950, 0x42e630-0x42e8f0) are static initialisers, not functions the port takes. 0 not ported.

### Traps

- **The comment block above a function goes inside the rename window.** The windows open above each address comment
  (as status learned in round 8); the strict sweep was run right after (67 match, 0 lost).
- **Function names a header does not declare** (`tutorial_layout`, `tutorial_ok_hit_test`) need declarations in the unit
  under the define: the renamed bodies call the public names, which only the glue defines.
- **`assess_point`** is defined after the table that the extern declaration of `assess_text_origin` must follow: moved
  above the tables under the define (the shipped build keeps the original order).

### Difftest (Observed, 2026-12-17)

`node tools/rust-side_screens-difftest.mjs` (build lock): 700,000 cases (10,000 per function), **0 differences**, on the
first run (22:40, 70,000 cases; 22:51, 700,000). The random state: every record of the four units (19 and 7 buttons,
both lists' counts -2..29 and scroll positions -2..22, the thumbs, modes -1..3, pressed -1..19 without 18 / -1..7
without 6, drag index -1..3, the hover and selected quest (none or one of 0..39), the first description line -3..8,
the line counts -1..19, the timers valid or not, the tutorial entries with a NULL page table, random screen / level /
script and page counts, the current entry and its page inside its own table, a credits buffer of 0..29 lines with
every prefix combination, the scroll y), the quest table (side flags 0 / 1 / 2, NULL names), the characters (the
char_info name "onif" / "OniF" / with digits, the 0x200 flag, damage, species, resistance levels 0..5 mostly 2, HP
negative or large, a weapon or none), the inactive living list and the party (empty, one, two), the level objects and
the door (random bytes), the three resolutions, both suffixes, game_flags with the multiplayer bit, the console
flags and arg_type, the level time (-1, 0..2), L828 as the real format and two others, NULL damage / level names
("INVALID"), and the cursor on a journal or assess button, a thumb, the quest rows or anywhere; the stand-ins' answers
(scales 0..3.1, missing bitmaps, sizes -1..2047, split lines 0..max with pieces up to 2 past the text, font heights
0..39, string widths -3..896, every key the screens take and others, wheel deltas, quest bits and steps -1..11,
flags, scout and door answers). **70 of 70 mutants caught**: 69 in the `--mutate all` run (70,000 cases each); the
first credits_draw mutant (`y < -20` to `y < -19`) was not caught (no case reaches y = -20 exactly: equivalent in
practice) and was replaced by `credits_left_align = 1` (caught, 6,920 differences in 10,000 calls). The test's world
needed no fix (0 differences from the first run); it constrains three things the C++ reads unbounded: the journal's
and assess's pressed button (not the last HiLite + 1 past the array), the tutorial page (inside its entry's table),
the description's first line (-3..8, so `i - 2 < 16`).

`cargo test --release` (src/rust/pathfinding): 207 passed, 0 failed (23:00, `side_screens::tests::forms` among them).

**Purity of the compared functions' callees (read in the source, 2026-12-17):** `RealtimeTimer::valid` / `elapsed`
(`modern/rust_mem_time.cpp`, Rust mem_time: `elapsed(*t, *mem_time_ts_d.realtime)`, the frame's stamp: the same
answer twice in a frame); `savegame::get_flag` and `level_script_find_index` (lookups); `Character::get_resistance`,
`get_max_stat`, `equip_bonus`, `living_combat::get_protection`, `get_display_name` (through `localize_script_name`, a
table lookup): no write, no random number. `gr_split_str` and `gr_get_string_size` set `gr_current_font` (the same
value on both sides) and are not logged by `GrTrace` (`modern/gr_trace.cpp` has neither).

## The screen check

**The screen state parts (request to helper_trace, `R9\lead\requests.md`, 22:16):** journal (screen 10: mouse mode,
pressed button, drag index, hover and selected quest as indexes, the scroll positions and counts of both lists, the
first description line and the line count, both thumbs, the visibility flags, the leave flags, the 19 button flags),
assess (screen 20: mouse mode, pressed, scroll position, line count, the thumb, visibility, the pause flag, the 7 button
flags, a hash of assess_text), tutorial (whenever a hint is shown: the entry index, page, was-paused, Ignore_tutorial,
the box x / y / w), credits (screen 21: the bits of credits_scroll_y, the line count, the left-align flag, the timer's
validity, a hash of the lines). `modern/screen_trace.cpp` is not this module's file.

**Planted faults** (`[Debug] RustSideScreensFault=N` in the normal `--rust` exe, read by the glue at the first frame and
logged as `rust side_screens: PLANTED FAULT N`; 0 or absent in every normal run; set only through a scenario's `#ini`
line; the same device as status's `RustStatusFault`):
- `1` journal **state**: `journal_select_quest` stores the line count + 1 (also at journal_init's select of none).
- `2` journal **draw**: a quest row's name 1 px right.
- `3` assess **state**: `assess_format_info` counts one line more.
- `4` assess **draw**: the text 1 px lower.
- `5` tutorial **state**: `tutorial_show` stores the box x + 1 (the box and its text move too).
- `6` tutorial **draw**: the hint lines 1 px right.
- `7` credits **state**: `credits_init` starts the scroll 1 px lower.
- `8` credits **draw**: each credits line 1 px right.

### Acceptance (requested 23:10, `R9\game\requests.md`; not run at 23:34)

The `--rust` and `--rust-check` exes of 31516745 (with helper_trace's format 4, 3f7b748f, merged) are in the request.
Player-path scenarios that open the screens (the game agent's `.result` files): the journal: writer-journal-shop
(22:30, 21 of 28 functions) and writer-r9-journal-automap (reach-update); the credits: writer-credits-mainmenu (23:22,
9 of 10) and writer-r9-help-credits; the tutorial: writer-tutorial-newgame (queued) and writer-ls-masad-newgame (round 6;
the three hint functions). **Assess has no player-path run that opens screen 20 yet**: writer-assess-skill, -skill-v2,
-party and -wolong ran (22:29-23:00) and none opened it (the skill check against the target's level fails, the
writer's notes). Owed: every result of the request, and the planted faults 1-8.

## Open

- **Class (b) only (23 functions):** the assess window's 17 (all but assess_load_bitmaps: no scenario opens screen 20
  yet), the journal's list and description scroll arrows and the thumb drag (journal_list_scroll_up / _down,
  journal_desc_scroll_up / _down, journal_drag_scrollbar: side_screens-journal-scroll and -v2 ran (22:55, 23:17) and
  the journal opened, but no quest row was hovered (journal_get_quest not called) on 18-murod or pt-30: their journals
  are empty or the rows are elsewhere, Unknown), and credits_mouse_in_panel (reach-update: "a caller runs, the call is not made"; why the
  interface's panel test skips case 21 in those runs is Unknown).
- The dual calls (journal_handle_click, assess_format_info) and the acceptance runs, above.

## For the lead

- Difftest: `node tools/rust-side_screens-difftest.mjs` and `--mutate all` (build lock).
- Builds: `--config experimental --compiler clang --arch x64` with `--rust`, `--rust-check` and plain; VC6
  `--config fixed`; `VC6_STRICT=1 node tools/vc6-sweep.mjs --only "new_journal|new_assess|new_tutorial|new_credits"
  --check src/decomp/vc6-matches.txt`. No settle site (no `SETTLE_UNINIT` build needed for this module).
- Acceptance: the writer's `writer-journal-shop`, `writer-r9-journal-automap`, `writer-assess-*` (the one that opens
  the screen), `writer-tutorial-newgame`, `writer-credits-mainmenu`, `writer-r9-help-credits`, and this module's
  `side_screens-journal-scroll`, on the settled build against `--rust` (screen trace with draws, `GrTrace`, state
  trace) and `--rust-check` (no `rust side_screens: ... differs` line); the planted faults on the `--rust` exe with
  `#ini Debug RustSideScreensFault=1..8`.
