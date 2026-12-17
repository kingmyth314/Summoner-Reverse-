# Round 8 scenario writer: targets (2026-12-17)

Written without a run (the writer never runs the game); every result below is the game agent's
(`R8\scen-queue\<name>.result`, two plain runs and one coverage run each). Scenarios: `tools/repro/writer-*.txt` on the
writer's branch. Kind: **player** = only the game's own input (keys, clicks; `info`, `capture`, `party`, `dlg`,
`items` only read); **mixed** = a harness command sets something up (`bag`, `shop`, `npcgoto`), the screen is then
driven by the player's input; **harness** = the screen itself is opened by the harness. Only player paths count for a
screen's acceptance (plan step 0.2); mixed and harness runs count toward class (a) with a note.

## How the positions were found (Inferred unless a run is named)

- The test window is 2560x1440, the game 1024x768, the 4:3 interface pillarboxed: capture pixel
  `cx = 160 + 0.9375 gx`, `cy = 0.9375 gy` from the **1024 column** (`resolution_index` 2) of each unit's button table.
  Checked against the Dec 13 captures `inv1` and `hud` (the inventory list at 547, 136 is at capture 673, 138).
  *Note for the status porter:* the 640 column is not the one in use.
- List rows are one font height apart: 24 game pixels (22.5 capture pixels), Observed in `inv1` / `hud`.
- **Key bindings:** both test folders' `[KeyBindings]` map S to Down, Tab to S, E to I, CapsLock to Tab, W/A/D to the
  arrows (Observed in both `summonerfix.ini`, identical, 2026-12-17). `postkey S` does not open the skills; the
  scenarios use the HUD icons, or `#ini KeyBindings S=S` / `Tab=Tab` (repro-run restores the ini).
- **Double clicks:** two presses within `mouse_double_click_time` (400 ms = 24 frames of the virtual clock); `click X Y
  3` twice gives presses 7 frames apart. Unrelated clicks are kept 40+ frames apart.
- **Skill points are spent on the status screen** (new_status.cpp's +/- pair), not on the Skills roll-out
  (new_skill.cpp: tabs, use a skill, drag it to a hot button). pt-05 is the only test save with points (Flece, 2;
  `tools/savinfo.mjs` over all 66 saves).
- The load captures `lc-pt-*` (2026-11-04) predate the 2026-11-06 re-placing of the saves; the load view also turns by
  itself for the first frames (Observed: writer-dialogue-wolong v1). NPC positions come from recon runs only.

## Step 0.2: one player-path scenario per screen

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-inv-basic | pt-08 | inventory: open (I), select a row, double click -> the item popup (closed by its close button, then by Esc), ring 1 onto ring 2 twice (swap), Sharp Dagger onto the weapon slot and the sword back (equip), the category icons, the member arrows, the close X | player | RAN 07:08, repeatable (2,100 frames, plain twice + coverage, ScreenTrace and GrTrace identical); NEW 32 incl. inventory_drag_to_equip, inventory_equip_item, inventory_swap_rings, inventory_draw_drag_item, item_info_popup_* (16 of 23) |
| writer-status-pages | pt-08 | status: open (R), next member twice, previous twice, the skill list's arrows, a row tooltip, close by R and by the X | player | RAN 07:11, repeatable (1,500); NEW status_show_next/prev_member, status_confirm_skills_switch_member, status_confirm_close, status_show_skill_tooltip, status_update_buttons |
| writer-status-points | pt-05 | spending a skill point: Flece (F6), R, + + - on row 0, R -> "Accept changes?" Yes; R, +, previous member -> the switch question, No | player | RAN 07:11, repeatable (1,800); NEW status_handle_skill_buttons, status_skill_increment, status_skill_decrement, status_apply_skill_points, status_confirm_skills_cb, status_confirm_skills_b_cb |
| writer-skill-rollout | pt-08 | Skills roll-out by the HUD icon: row 0 dragged to hot button 2, the six tabs, the party arrows, the arrow to the Spells roll-out and back, the close X, Esc | player | RAN 07:10, repeatable (2,200); NEW skills_handle_mouse, skills_row_hit, skills_release_drag, skills_goto_spells, skills_page2/4, hud_hot_buttons_drag, hud_drag_icon_begin, spells_goto_skills, spells_page0/3/4, ui_party_next/prev |
| writer-spell-assign | pt-08 | Spells roll-out (Rosalind, the HUD icon): row 0 to hot button 1, row 1 to hot button 4, C closes, Joseph's roll-out, the next-member arrow, Esc | player | RAN 07:10, repeatable (1,500); NEW spells_handle_mouse, spells_row_hit, spells_release_drag, spells_update_buttons, spells_button_action |
| writer-hud-buttons | pt-08 | every HUD button once (combat, status, spells, journal, inventory, skills, menu, map, solo, pause; toggles twice), portraits (left and right click), tooltips | player | RAN 07:08, repeatable (3,000); NEW hud_key_pause, hud_toggle_solo_mode, hud_key_automap, hud_toggle_combat_mode, hud_portraits_handle_click, hud_portrait_action |
| writer-pickup-bag | pt-08 | the pickup screen: X on a loot bag, a row unchecked, the check button, X, Enter, a second bag closed by its close button | mixed (`bag`) | RAN 07:08, repeatable (1,800); NEW pickup_take_selected, pickup_close, pickup_button_action, pickup_update_buttons, pickup_list_handle_click, pickup_leave |
| writer-dialogue-wolong (v1-v3) | pt-21 | a conversation started by a click on an NPC, paged by clicks on "more" / the first topic | player | v1 07:08, v2 07:10, v3 07:15: repeatable, but **no conversation opened**: the woman with the talk mark on the Wolong dock does not answer a click (v1 walked the party beside her; v2 clicked her at 703, 345; v3 at her right side, clear of Joseph, and at her shoulder). Whether she can be talked to at all is Unknown |
| writer-shop-npcclick (v1), -v2 | pt-08 | the merchant clicked (after a teleport), his trade topic, buy, sell, close | mixed (`npcgoto`) | v1 RAN 07:19, repeatable, no conversation: the camera (AUTO) keeps turning after the teleport, so a click planned from another run's capture missed. v2 (07:27) times the press on frame 600, where writer-recon-teleport-tm8 shows him at (583, 230): RAN 07:35, repeatable; **the conversation and the shop opened** (new_dialogue 5/6, new_buysell 25/42 incl. buysell_buy_item, buysell_sell_item). The walk from the load point to him was not written: pt-08 (and pt-03) load on a bridge out of sight of every merchant (recon r8a / r3a), and with the camera turning by itself each step of a walk needs its own recon run |
| writer-dialogue-azha | 13-azha | Azha clicked from the load point (testsaves README: "click Azha, 5 units away"), the press timed on frame 700 from writer-recon-npc-f13's capture, then clicks on "more" / the first topic | player | RAN 07:27, repeatable; **the conversation opened by the click**: new_dialogue 5/6, dialogue box 25/32 incl. dialogue_box::scroll_next_page (never reached before) |

## Further scenarios (the porters' requests, R8\writer\requests.md)

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-inv-more | pt-35 | scroll arrows, thumb, mouse wheel (WM_MOUSEWHEEL posted), right click -> Info / Esc / Destroy No / Destroy Yes / Use, an equipped item's popup, unequip by drag, the top arrows, Q and R | player (one `postmsg`) | RAN 07:09, repeatable (3,000); NEW ui_choice_popup_*, inventory_popup_result, inventory_confirm_destroy(_cb), inventory_destroy_selected_item, inventory_use_selected_item, inventory_scroll_up/down, inventory_page_up/down, inventory_drag_scrollbar |
| writer-status-more | pt-03 | a row tooltip, right click on a chain row (the modifier-key popup), the combat-style popup, the top arrows, I and Q from the status screen, the close X | player | RAN 07:10, repeatable (2,000); NEW status_ai_popup_show / _frame, status_confirm_inventory, status_goto_shop_or_inventory, ui_has_owner_character, ui_choice_popup_show |
| writer-hud-keys | pt-08 | Tab x3, Shift+Tab, Space, H, Enter (twice each), M, C, S, Q, I, R (each closed by Esc), the play menu, F1, X, Ctrl+S (quicksave), Ctrl+L (quickload) | player (`#ini KeyBindings`) | RAN 07:15; NEW party_cycle, quicksave, quickload and the HUD toggles |
| writer-window-arrows (v1), -v2 | pt-03 | ui_window::handle_arrow_key -> nav_* in the debug Load state's window, the only window with arrows (grep) | harness (`calli 401020 8`) | v1 RAN 07:18, repeatable: handle_arrow_key ran, no nav_* (Tab gave no keyboard selection); v2 (07:25) clicks a list first: RAN 07:36, still no nav_* (the list keeps the selection, or the arrows are eaten by the gadgets first). nav_* stays class (b) |
| writer-skill-more (v1), -v2 | pt-08 / pt-35 | a skill tooltip, the Summon popup, every tab of every member captured, casting Heal | player | v1 RAN 07:17: skills_show_tooltip reached; Summon greyed on pt-08 (skill_is_available false: the skill_spell porter), so Esc closed the roll-out and the rest went to the world. v2 (pt-35, all four members, no Esc) RAN 07:36, repeatable: NEW skills_page3, skills_page4; the Summon popup still did not open (skills_build_summon_menu unreached) |
| writer-spell-more | pt-35 | the Spells roll-out of all four members: six class tabs each, a still hover on a row (spells_show_tooltip) | player | RAN 07:36, repeatable; NEW spells_show_tooltip, spells_page0-5, spells_category_tooltip, spells_button_action |
| writer-shop-more | pt-08 | the open shop: scroll arrows, wheel, thumb, the five categories, a category tooltip, Info (the popup over the shop), Buy, a double-click buy, sell mode, Sell, the top arrows (status and back, journal) | mixed (`shop`) | RAN 07:18, repeatable (2,600); new_buysell 33/42; NEW buysell_page_up/down, buysell_goto_status / _inventory, item_info_popup_open_type and the popup over the shop |

## Round 9 screens (the player's path)

| Scenario | Save | What it reaches | Path | Result |
|---|---|---|---|---|
| writer-r9-journal-automap | pt-08 | journal (Q): rows of both lists, the arrows, the top arrows, the close; map (M): layer arrows, recenter, drag, Ctrl+click label typed and deleted, the close | player | RAN 07:24, repeatable (2,400); the round-9 units are not in round 8's coverage build, so their reach is not measured yet |
| writer-r9-help-credits | pt-03 | the help screen (F1) from play and from the main menu, its pages; the credits from the main menu | player | RAN 07:31, repeatable (round-9 units not measured) |

## Recon runs (read-only, not for acceptance)

`writer-recon-shop-r3a` / `-r8a` (camera turns and `npcgoto` at the end) and `writer-recon-npc-pt-17/19/22/26/31/34`
(captures after loading). Observed (07:09-07:17): neither pt-03 nor pt-08 loads within sight of a merchant (both start on
a bridge); the "talk mark" also shows over party members (pt-22, pt-31), so it does not by itself mark an NPC who
answers a click. The game agent copied the r3a recon into `tools/repro/` on its branch; it is not an acceptance
scenario.

## Paths not found (2026-12-17)

- **The shop by a walk:** both saves with merchants in their level (pt-03, pt-08) load on a bridge out of sight of the
  merchant, and the AUTO camera turns by itself, so each step of a walk needs its own recon run. The shop is opened by a
  click on the merchant and his topic after a teleport (mixed). A purpose-made test save beside a merchant would make it
  a player path (a game-agent job: testsaves.mjs place).
- **The Summon popup** (skills_build_summon_menu, skills_summon_popup_frame): released Summon rows on pt-08 and pt-35 gave
  no popup (skill_is_available false there; the skill_spell porter traces it to the ring flags). The aimed-attack popup
  needs an attack in combat. Not written.
- **ui_window::nav_*:** the only window with arrows is the debug Load state's; neither Tab nor a click on a list gave a
  keyboard selection that the arrows move (v1, v2). Class (b).
- **The Wolong woman** (pt-21) never answers a click: not a speaker of the level's conversation file (Inferred from
  character_can_talk_to); the talk mark also shows over party members.
- **Timed clicks:** an NPC click is planned from a capture of the same frame in an earlier run of the same scenario
  prefix (repeatable runs show the same view at the same frame); a capture from any other frame misses.
