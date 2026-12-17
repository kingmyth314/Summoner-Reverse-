# skill_spell: round 8 notes (2026-12-17)

Module `skill_spell` of round 8 (`round8-plan.md`, lane 8): the Skills roll-out (screen 6, `game/new_skill.cpp`,
Sum.exe 0x427240-0x42984f) and the Spells roll-out (screen 5, `game/new_spell.cpp`, 0x429850-0x42b1b7), with the
shared skill and spell entry points at the end of each unit (`skill_is_usable`, `skill_is_available`,
`character_use_skill`; `character_can_cast_now`, `spell_is_usable`, `spells_count_in_group`, `character_cast_spell`,
`character_use_skill_on`, `character_cast_at_point`), which the HUD, the inventory, `world_mouse_frame` (gametarget,
in Rust since round 2) and the AI call.

Files: `src/rust/pathfinding/src/skill_spell.rs` (the Rust), `src/decomp/modern/rust_skill_spell.cpp` (the glue),
`src/decomp/include/engine/rust/skill_spell_rust.h` (layout asserts, declarations), the rename windows in the two
units, `tools/rust-skill_spell-difftest.mjs` with `src/rust/pathfinding/src/skill_spell/difftest.cpp` and
`difftest_root.rs`.

## Times (Observed, from the clock, 2026-12-17)

| Step | Time |
|---|---|
| Start (base 35732b76 fast-forwarded, Sum.exe and hybrid-addrs.txt copied) | 06:51 |
| Briefs, plan, templates and both units read; advisor | 06:54 |
| End of the pre-port check (77 of 77 compiled functions byte-match; step 4 struck); rename windows, strict sweep 0 lost, committed (27e6f6d7) | 06:59 |
| Rust written (78 functions); `cargo build` clean | 07:06 |
| Header, glue (both modes), difftest written; first difftest run | 07:16 |
| Difftest 780,000 cases, 0 differences (after two fixes in the test's world, one Rust change: below); port committed (771556cc) | 07:21 |
| First link build of the Rust started (`--rust`, through the build lock) | 07:23 |
| Acceptance (4 scenarios) and both planted faults back; notes final; exes removed from both folders | 08:42 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, open functions (Observed, 2026-12-17).** Every function of both units is tagged `Confidence: exact`, and all
77 compiled functions byte-match (`src/decomp/vc6-matches.txt`: 39 of new_skill.cpp, 38 of new_spell.cpp;
`spells_leave` is empty and folded into `empty_function` by the linker). The strict sweep of the two units after the
rename windows: `2 units: 77 match, 0 wrong target, 0 differ ... 0 lost`. No `likely`, no `unsure`.

**Step 2, reading against the disassembly.** Byte-identical code has the same constants, compares, branches, call
targets and x87 order by construction. The float expressions, and how the 64-bit build evaluates them
(`-ffp-eval-method=double`), which the Rust copies (`skill_spell.rs`, top comment and helpers):
- `(int)(b->w * scale + 0.5f)` (both load_bitmaps): `scaled_size`, as mainmenu / ui_screens.
- `(int)(get_skill * 10.0f + 0.5f)` (the drawn level, skills_draw_list): `level_value`, in double.
- `get_skill > (float)sqrt((double)value) * 0.0014084507f` (appraise): the root rounded to float by its cast, the
  product and the compare in double (`appraise_beats`).
- `get_skill + 0.05f >= (double)door->lock` and `get_skill + 0.05f >= box->lock` (pick lock): in double
  (`pick_beats`). A unit test shows the difference: 0.5 + 0.05f falls short of 0.55f in double but reaches it in
  float.
- `get_skill(SKILL_ASSESS) > target->info->level * 0.04f` (assess): in double (`assess_beats`).
- `c->ap < spells[spell].cost` (a short against a float): exact either way; the Rust compares in double.

**C++ fixes:** none (no D number taken).

**Step 3, undefined behaviour of the original, and what the Rust builds do:**
- **skills_draw_list's level buffer** is `char text[8]`: a level of 8 characters (`get_skill` <= -99999.95, as the
  "skill not allowed" answer -999999 of `Character::get_skill`, or >= 999999.95) writes its NUL one past it. Found by
  the difftest (its stand-in answered -999999: the two sides then diverged in different ways). In play a listed skill
  has `get_skill > 0` when the page is built (Inferred: the list is rebuilt from `get_skill > 0`, and the Creation
  page every frame), so the case needs a skill to become "not allowed" while the screen is open. The Rust's buffer is
  16 bytes, the text drawn is the same, and the Rust counts such texts (`rs_skill_spell_level_text_overflows`, logged by
  the glue with the report as "level texts of 8+ characters"). Not settled under `SETTLE_UNINIT`: it is a write past a
  stack buffer, not a never-written read.
- `skills_handle_mouse` passes an `int` with only byte 0 written to `interface_set_screen(1, &identify)`;
  `inventory_init(*(bool *)arg)` reads one byte (Observed in `interface_set_screen`, 2026-12-17). The Rust passes an
  int of 1 (bytes 1-3 zero, never read). Not a settle site.
- `skills_handle_mouse` reads `skills_list[skills_hover_row]` before the hit test, also for row -1 (the word before
  `skills_list` in the 64-bit .bss); `skills_update_buttons` reads `skills_buttons[pressed + 1]` (record 49 for pressed
  48, past the array; pressed 48 cannot happen: button 48's table flags are 0, so `skills_handle_click` never presses
  it); `skills_icon_bms[skills_list[i]][state]`, `skill_table[skill]`, `spells[spell]` unbounded. The Rust keeps all of
  them as raw pointer arithmetic on the same C++ symbols (the same bytes are read). The difftest keeps them in range.
- `ui_choice_popup_show(..., (int)skills_popup_flags, (int)skills_popup_enabled)` casts two arrays to `int`; the
  64-bit exe is not large-address aware and has image base 0x400000 (link-build.mjs), so the cast keeps the address.
  The glue's shim does the same cast (`skill_spell_cb_ui_choice_popup_show`).
- The original's `printf` of the container pick ("Pick skill %f, container %f") goes through a shim
  (`skill_spell_cb_printf_pick`, `_success`), with the same `get_skill` calls in the same order.
- No never-written read found: no settle site, no `SETTLE_UNINIT` site added.

**Step 4 (dual calls against the original): struck.** Every compiled function byte-matches, so a dual call can only
show what the byte match proves. Nothing was added to `R8\dual\requests.md`.

**The scope ledger.** All 78 functions are ported. reach-r6.md lists 32 of them as never reached, none for "no caller
in the source", "multiplayer only" or "script editor only" (Observed in its "Never reached, with a reason" table,
2026-12-17): they are reached through the screens' buttons and popups (callers in the units), the per-screen refresh
table (`skills_refresh_for_character`, `spells_refresh_for_character`: `unnamed_interface_0x411270.cpp:112`), the
interface's leave switch (`spells_leave`) and gametarget (`character_cast_at_point`, `character_use_skill_on`), so
none falls under the ledger's not-ported reasons.

## The port

- **Data:** stays C++'s (the button tables and records, the layout tables, the icon names and bitmaps, the lists,
  mouse modes, popup arrays). The Rust reads it by its plain names; the namespace-scope `const` tables get `extern`
  declarations under `RUST_SKILL_SPELL` in the units (internal linkage otherwise). `skill_table` and `spells` are read
  at their 64-bit record offsets (asserted in the header: `skill_info` 0x48, `spell_info` 0xa8). Character, Player,
  door, container and item fields go through accessor shims (`skill_spell_cb_char_*` and others).
- **Calls out:** every one through an `extern "C"` shim `skill_spell_cb_*` in the glue; member functions
  (`Character::get_skill`, `ai_state::is_mode`, `GameTimer::elapsed`, `savegame::get_flag`, ...) included. Internal
  calls of the Rust go to the Rust directly (as ui_screens).
- **Widgets:** none. Both screens draw their own `ui_button_state` records and use the interface core's choice popup
  and tooltip (`ui_choice_popup_show / _frame / _draw`, `ui_tooltip_set`, `ClearFrameFlag5bd77c`) through the C names,
  which the ui_core lane may point at its Rust.
- **Build branches:** neither unit has a `FIXED_BUILD`, `EXPERIMENTAL_BUILD` or `MODERN_BUILD` site of its own
  (Observed, grep, 2026-12-17). Both include `experimental/ui_shift.h` last, so under `FIXED_BUILD` their
  `gr_string`, `gr_get_clip`, `gr::set_clip`, `gr_screen_width` and `gr_screen_height` are the widescreen wrappers
  (`ui_gr_string`, `ui_gr_get_clip`, `gr::ui_set_clip`, `ui_gr_screen_width / _height`; feature: widescreen). The glue's
  shims call those wrappers under `FIXED_BUILD` (else the plain functions), so the draw hash sees the Rust's draws and
  clip records as the C++'s.
- **Names:** every export is `rs_skill_spell_*`, every shim `skill_spell_cb_*`; the fault switches
  `skill_spell_plant_state` / `_draw`.

### Function ledger

Check mode (`--rust-check`): Rust first on a snapshot of both units' .bss (button records, lists, pages, mouse modes,
hover and pressed rows, popup arrays, icon bitmaps) and of the interface unit's tooltip state (`ui_tooltip_rect_*`,
`ui_tooltip_x / _y`, `ui_tooltip_text`, `ui_tooltip_text_w / _h`, `ui_tooltip_visible`: `ui_tooltip_set` writes them),
the snapshot written back, the C++, results and bytes compared, the game keeps the C++'s; outermost call only. No
function draws a random number. The predictions of "would act" use only the pure queries the functions call
themselves (`point_in_rect`, `mouse_is_down`); the callees of the compared functions were read and write nothing:
`mouse_was_pressed`, `mouse_is_down`, `interface_input_ready`, `GameTimer` / `RealtimeTimer::elapsed`,
`savegame::get_flag`, `Character::get_skill` / `find_move` / `has_status` / `spell_on_cooldown`, `party_count_active`
(Observed in the source, 2026-12-17).

Coverage: (a) = reached by a scenario run plain against `--rust` (pending the acceptance runs below; the scenario
named is the one that reaches it: reach-r6.md and the writer's round-8 results); (b) = a caught mutant in the
difftest (every function has one); (c) none.

| Function | Address | Check mode | Reached by |
|---|---|---|---|
| skills_load_bitmaps | 0x427240 | trace-only (bm_load) | every level load |
| skills_init | 0x427520 | compared | writer-skill-rollout |
| skills_count_in_group | 0x427570 | compared | writer-skill-rollout |
| skills_update_species_tab | 0x4276a0 | compared | writer-skill-rollout |
| skills_count_page | 0x427950 | compared | writer-skill-rollout |
| skills_set_page | 0x427b50 | compared | writer-skill-rollout |
| skills_select_first_page | 0x427db0 | compared | writer-skill-rollout |
| skills_leave | 0x427df0 | compared unless a popup is open (mode 4 / 5) | writer-skill-rollout |
| skills_frame | 0x427e10 | compared unless it would act (screen key, release on a lit button, modes 2, 4, 5) | writer-skill-rollout |
| skills_update_member_buttons | 0x427ed0 | compared | writer-skill-rollout |
| skills_handle_click | 0x427f30 | compared unless a screen key (Esc, S, C, I, R) | writer-skill-rollout |
| skills_row_hit_icon | 0x4281e0 | compared | writer-skill-rollout |
| skills_row_hit_text | 0x428230 | compared | writer-skill-rollout |
| skills_category_tooltip | 0x4282a0 | compared (tooltip state in the snapshot) | writer-skill-rollout |
| skills_show_tooltip | 0x428390 | compared (tooltip state in the snapshot) | writer-skill-more |
| skills_update_buttons | 0x4284d0 | compared unless a release would act | writer-skill-rollout |
| skills_button_action | 0x428550 | trace-only | writer-skill-rollout |
| skills_goto_spells | 0x4286a0 | trace-only (screen 5) | writer-skill-rollout |
| skills_page0 / page2 / page4 / page5 | 0x4286b0.. | compared | writer-skill-rollout (page0, 2, 4), screens-journal (page5) |
| skills_page1 / page3 | 0x4286c0 / 0x4286e0 | compared | none yet (Stealth / Examination tabs: requested from the writer) |
| skills_handle_mouse | 0x428710 | trace-only (uses skills, opens popups and screens) | writer-skill-rollout, writer-skill-more |
| skills_build_summon_menu | 0x428980 | compared | none yet (needs Summon available: requested) |
| skills_build_aimed_attack_menu | 0x428a80 | compared | none yet (requested) |
| skills_row_hit | 0x428b10 | compared | writer-skill-rollout |
| skills_release_drag | 0x428b40 | compared | writer-skill-rollout |
| skills_summon_popup_frame | 0x428b60 | trace-only (choice popup, uses the skill) | none yet (requested) |
| skills_aimed_attack_popup_frame | 0x428bd0 | trace-only | none yet (requested) |
| skills_draw | 0x428c30 | trace-only (draws) | writer-skill-rollout |
| skills_draw_list | 0x428cf0 | trace-only (draws) | writer-skill-rollout |
| skills_refresh_for_character | 0x429050 | compared | writer-skill-rollout |
| skills_get_panel_width | 0x429060 | compared | writer-skill-rollout |
| skills_mouse_in_panel | 0x429070 | compared | writer-skill-rollout |
| skill_is_usable | 0x4290a0 | compared | writer-skill-rollout (and the HUD every frame) |
| skill_is_available | 0x4291d0 | compared | combat-skills, stealth-skills (not called in the four screen scenarios: skill_is_usable refused every row there, Inferred: pt-08 is a town level) |
| character_use_skill | 0x429410 | trace-only (AP, AI goals, doors, containers, sounds) | combat-skills, stealth-skills, gametarget-ground-point |
| spells_load_bitmaps | 0x429850 | trace-only (bm_load) | every level load |
| spells_init | 0x429b30 | compared | writer-spell-assign |
| spells_leave | folded | compared | writer-spell-assign |
| spells_update_species_tab | 0x429b80 | compared | writer-spell-assign |
| spells_count_page | 0x429e30 | compared | writer-spell-assign |
| spells_set_page | 0x42a030 | compared | writer-spell-assign |
| spells_select_first_page | 0x42a150 | compared | writer-spell-assign |
| spells_frame | 0x42a190 | compared unless it would act (screen key, release on a lit button, mode 2) | writer-spell-assign |
| spells_update_member_buttons | 0x42a210 | compared | writer-spell-assign |
| spells_handle_click | 0x42a270 | compared unless a screen key (Esc, C, S, I, R) | writer-spell-assign |
| spells_row_hit_icon | 0x42a4b0 | compared | writer-spell-assign |
| spells_row_hit_text | 0x42a510 | compared | writer-spell-assign |
| spells_category_tooltip | 0x42a5b0 | compared (tooltip state in the snapshot) | writer-skill-rollout |
| spells_show_tooltip | 0x42a6a0 | compared (tooltip state in the snapshot) | none yet (requested) |
| spells_update_buttons | 0x42a780 | compared unless a release would act | writer-spell-assign |
| spells_button_action | 0x42a800 | trace-only | writer-spell-assign |
| spells_goto_skills | 0x42a950 | trace-only (screen 6) | writer-skill-rollout |
| ui_party_prev / ui_party_next | 0x42a960 / 0x42a970 | trace-only (party_cycle) | writer-skill-rollout |
| spells_page0 / page3 / page4 | 0x42a980.. | compared | writer-skill-rollout |
| spells_page1 / page2 / page5 | 0x42a990.. | compared | none yet (requested) |
| spells_handle_mouse | 0x42a9e0 | trace-only (casts, drags) | writer-spell-assign |
| spells_row_hit | 0x42ab00 | compared | writer-spell-assign |
| spells_release_drag | 0x42ab40 | compared | writer-spell-assign |
| spells_draw | 0x42ab60 | trace-only (draws) | writer-spell-assign |
| spells_draw_list | 0x42ac10 | trace-only (draws) | writer-spell-assign |
| spells_refresh_for_character | 0x42ad90 | compared | writer-spell-assign |
| spells_get_panel_width | 0x42ada0 | compared | writer-spell-assign |
| spells_mouse_in_panel | 0x42adb0 | compared | writer-spell-assign |
| character_can_cast_now | 0x42ade0 | compared | writer-spell-assign, ai_think-cast-spell |
| spell_is_usable | 0x42ae20 | compared | writer-spell-assign, ai_think-cast-spell |
| spells_count_in_group | 0x42aee0 | compared | writer-spell-assign |
| character_cast_spell | 0x42af30 | trace-only (AI goals, pick overrides) | ai_think-cast-spell |
| character_use_skill_on | 0x42b050 | trace-only | none yet (Assess / Backstab on a target: requested) |
| character_cast_at_point | 0x42b170 | trace-only | none yet (a location spell: requested) |

78 ported: 58 compared (7 of them only for the calls that cannot act: skills_leave, both frames, both handle_clicks,
both update_buttons), 20 trace-only; 0 left in C++ (no destructor locals, no EH frames, no variadic functions, no
constructors; the `printf` calls go through shims); 0 not ported. Never reached by any scenario so far (before the
writer's next round): 12 (class (b) until a scenario reaches them).

### Traps

- **The widescreen wrappers beyond gr_string.** `ui_shift.h` also renames `gr_get_clip`, `gr::set_clip` (as
  `set_clip`) and `gr_screen_width / _height` in both units; the draw shims must call `ui_gr_get_clip`,
  `gr::ui_set_clip`, `ui_gr_screen_width / _height` under `FIXED_BUILD` (advisor, 2026-12-17), or the clip records of
  the draw hash would differ.
- **The appraise target in the difftest.** `character_use_skill(SKILL_APPRAISE, target)` reads `((item_info *)
  target)->type`; a test world that passed a character there crashed both sides (fixed in the test, 2026-12-17).
- **Double evaluation of the pick-lock test:** `pick_beats(0.5, 0.55)` is false in double and true in float (unit
  test). An f32 port would open locks the original does not.
- **The tooltip state** belongs to the interface unit (ui_core's lane), not to these units: the compared tooltip
  functions snapshot it by its C++ names. If the ui_core lane makes that state Rust-owned under other names, the glue's
  `extern` declarations need its names (Unknown until the merge).

### Difftest (Observed, 2026-12-17)

`node tools/rust-skill_spell-difftest.mjs`: 780,000 cases (10,000 per function), **0 differences** (16 s). Two fixes
in the test's own world on the way (the appraise target; the 8-byte level buffer, which made the test avoid -999999
answers in the two draw cases) and one Rust change (the 16-byte buffer and its counter). The random state covers
every skill_table / spells field the units read, the species tabs (all 16 and others), progressions, NULL
`cur_character` where the functions test it, `cur_summon` / `summon_player` / the multiplayer owner, towns, the ring
flags, `All_summons`, `Max_skills`, AP, cooldowns, weapons, doors (locked, open, none), containers, items, the mouse
over rows and buttons, every mouse mode, pressed buttons -1..47 and 49, hover rows -1.., screen keys and others, the
choice popup's answers, NULL and empty localized strings.
`--mutate all`: see "Results".

## The screen check

- **The state hash extension** (screens 5 and 6 in `st_screen_hash` / `st_screen_dump`): the trace code is not this
  lane's; the exact change is in `R8\lead\requests.md` (skill_spell, 07:15): page, mouse mode, pressed button, hover
  row, popup pending, the list count and all 7 list rows (the groups for skills), the popup count, flags, enabled
  bytes and names (as strings), and the 49 button records, as `S6` / `B6 <i>` and `S5` / `B5 <i>` lines.
- **Planted faults** (never in a normal build; both read by the Rust from constants the glue defines):
  - state: `--define SKILL_SPELL_PLANT_STATE` (skills_set_page lists passive skills as active rows: the state hash with
    the extension, and the draws, change on every Skills page with a passive skill);
  - draw: `--define SKILL_SPELL_PLANT_DRAW` (skills_draw_list draws every row 2 pixels to the right: only the draw
    hash changes).
  Built as `node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --define
  SKILL_SPELL_PLANT_STATE --out build/link-exp-clang-x64-rust-pstate` (and `_DRAW`, `-pdraw`). The exe logs
  "PLANTED STATE FAULT" / "PLANTED DRAW FAULT" in its first `rust skill_spell:` line.

## Results

**Mutants (Observed, 2026-12-17 07:25-08:00):** `--mutate all` caught 71 of 78 (39,000 cases each); the 7 missed
mutants changed rare paths (a seventh active row, the pick-lock branch, a hit on row 3, equal skill values, the
radius-1 walls) or crashed the C++ side through a NULL `cur_character` (skills_refresh_for_character). They were
replaced by mutants on common paths and rerun one by one (390,000 cases each): all 7 caught (42 to 5,000 differences
in 5,000 calls of the function). **78 of 78 caught.**

**Acceptance runs (Observed, game agent, 2026-12-17 07:47-07:48; `R8\game\results\skill_spell-*.txt`):** the
`--rust` and `--rust-check` exes of 22ffd4c2 against the game agent's settled (`Sum-r8g-set0`) and plain
(`Sum-r8g-pl0`) builds of 35732b76 (the units' C++ differs only by the rename windows):

| Scenario | rs vs settled / plain: state trace, ScreenTrace (state + draws), GrTrace | rc vs settled | rc `differs` lines |
|---|---|---|---|
| writer-skill-rollout (2,200 frames) | identical / identical | state and screen trace identical; GrTrace identical but frame 1 | 0 |
| writer-skill-more (1,900) | identical / identical | the same | 0 |
| writer-spell-assign (1,500) | identical / identical | the same | 0 |
| ui_screens-menus (1,800) | identical / identical | the same | 0 |

The check exe's frame 1 (the save's load) draws one loading-screen frame fewer (flip, clear, viewport counts one
lower): the loading screen is paced by the wall clock and the check exe loads slower (game agent, Inferred); every
later frame is identical. Check-mode counters in writer-skill-rollout (C++ calls / compared, 0 differences): e.g.
spells_mouse_in_panel 2,900, character_can_cast_now 860, spell_is_usable 163, spells_count_in_group 21; in
writer-spell-assign spells_release_drag 48, spells_row_hit 10, character_can_cast_now 1,747. The screen trace of these
runs has no screen 5 / 6 part yet (the lead's request is pending), so its state hash covers only the shared interface
state there; the draw hash covers every draw of both screens.

Functions run in Rust by these scenarios with identical traces (class (a)): every function of the ledger whose
"Reached by" names writer-skill-rollout, writer-skill-more, writer-spell-assign (the `rs` NOT CALLED lists, Observed:
skills_show_tooltip ran in writer-skill-more; spells_handle_mouse, spells_row_hit, spells_release_drag,
spells_refresh_for_character in writer-spell-assign). Not reached by them: skill_is_available, character_use_skill,
character_cast_spell (reached by round-6 scenarios through the HUD and AI: not yet run against `--rust` this round)
and the 12 never-reached functions: class (b) for now.

**Builds (Observed, 2026-12-17, through the build lock):** x64 experimental `--rust` (07:31), `--rust-check` (07:41),
plain (07:52), `--define SETTLE_UNINIT` (07:58), the two fault exes (08:12, 08:22), VC6 `--config fixed` (08:30): each
`unresolved 0; multiply defined 0`. Strict sweep of the two units: 77 match, 0 lost. `cargo test --release`
(whole crate): 186 passed (4 of them skill_spell's).

## For the lead

- Run `node tools/rust-skill_spell-difftest.mjs` and `--mutate all` (build lock).
- Apply the screen-trace request (screens 5 and 6), then the acceptance runs on `writer-skill-rollout`,
  `writer-skill-more`, `writer-spell-assign` and `ui_screens-menus`: settled against `--rust` (screen trace with draws,
  GrTrace, state trace), `--rust-check` (no `differs` line), and the two fault exes.
- Run the round-6 scenarios that reach the shared entry points through the HUD and the AI (`combat-skills`,
  `stealth-skills`, `gametarget-ground-point`, `ai_think-cast-spell`) plain against `--rust`: they are the class-(a)
  evidence of `character_use_skill`, `skill_is_available` and `character_cast_spell`.
- Shared edits made by this module: none outside its slot (the units' rename windows and `extern` declarations are
  under `RUST_SKILL_SPELL`).

## Planted faults (Observed, game agent, 2026-12-17 08:33; `R8\game\results\skill_spell-faults-writer-skill-rollout.txt`)

On writer-skill-rollout against the settled build:
- **State fault** (`SKILL_SPELL_PLANT_STATE`): **caught** at frame 209 (the first Skills frame): the draw hash differs
  in 1,992 of 2,201 frames, GrTrace from frame 209; the state hash does not differ, because these exes' screen trace
  has no screen 6 part yet (the lead's request, `R8\lead\requests.md`, 07:15, is not applied in them); the state trace
  is identical (the module's state is not in it). Showing that the S6 extension sees the fault needs one rerun after
  the lead applies the request (Unknown until then).
- **Draw fault** (`SKILL_SPELL_PLANT_DRAW`): **caught** at frame 209: draw hash in 1,031 frames, GrTrace from frame
  209; state hash and state trace identical.
Both exes logged their "PLANTED ... FAULT" line.

## Open

- The screen 5 / 6 state hash (lead's request) and one rerun of the state fault with it.
- Class (a) for skill_is_available, character_use_skill, character_cast_spell needs the round-6 scenarios
  (combat-skills, stealth-skills, gametarget-ground-point, ai_think-cast-spell) run plain against `--rust`; 12
  functions are reached by no scenario yet (requested from the writer, `R8\writer\requests.md`, 07:27).
- If the ui_core lane renames or moves the tooltip state, the check glue's `extern` declarations follow it.
- (2026-12-17 08:40) In every screen scenario `skill_is_usable` refused every row before `skill_is_available` ran
  (NOT CALLED in all four), Inferred because pt-08 (the Lenele dock) is a town level (`level_is_town`): the rows were
  drawn greyed (state 3), so the hover / pressed draw branches, the popups and casting from a row have not run in Rust
  in the game. Writer request corrected (a non-town save); the game-state scenarios requested from the game agent
  (`R8\game\requests.md`, acceptance 3). Both are the top open items.
