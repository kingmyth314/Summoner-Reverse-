# Round 20: items (2026-12-26)

Item comparison in the item window, and a key that shows the names of loot. Module notes; the plan is [round20-plan.md](round20-plan.md).

## Step 0: the questions, answered before building

**Which place counts** (Observed in the code, `rs_character_equip_item`, `party_inventory.rs`, and `rs_inventory_drag_to_equip`). An item type has
a slot (`item_slot_names`), a character ten places (`CH_EQUIPMENT`, 0x7c8):

| Type's slot | Goes to place | Also comes off |
|---|---|---|
| 0 neck | 0 | |
| 1 finger | 1 or 2, the player's choice | |
| 2 hands | 3 | |
| 3 feet | 4 | |
| 4 one-handed weapon (the default of a weapon without `+Slot`) | 5 | |
| 5 shield | 6 | a two-handed weapon in 5 |
| 6 torso | 7 | |
| 7 legs | 8 | full armour ("heavy") in 7 |
| 8 heavy | 7 | leggings in 8 |
| 9 two-handed | 5 | a shield in 6 |

So the comparison is against everything that comes off, added up as the game adds it (`Character::skill_equip_mod` multiplies the speeds and adds
the rest); a ring is compared with both fingers. There is no ammunition: bows are weapons without arrows (Observed: no item of the tables is
ammunition, the word "arrow" is only in spell names).

**Speed**: the table's number is a duration factor; the window prints 1 / it. Higher is faster and better (Observed in `skill_equip_mod`'s comment and
`rs_ring_format_info`).

**Prices** (Observed, `docs/sum-exe/shops-loot.md`): a shop sells for `$Value` and buys for floor(0.7 x `$Value`), fixed when the shop's list is
made. The item window prints `$Value` in both, so the comparison shows the difference of `$Value`, without calling it better or worse.

**Free keys** (Observed in `hud.rs`, `rs_hud_handle_keys`, the camera, the chain attack, the debug keys, `keys.rs`): used are Esc, 1-6, Tab, R, I, S, H,
X, C, M, Q, Enter, Space, NumLock, F1-F12, Ctrl+S, Ctrl+L, the arrows, Shift, Ctrl, Alt (chain attacks: Alt is **not** free), CapsLock, the key
left of 1, ScrollLock (the editor), PrintScreen. The letters A, B (in shops and the inventory), D-G, J-L, N-P, T-W, Y, Z are free in play. The loot
key's default is **V**: it is at the same place on German and French keyboards, beside X (use the nearest thing).

**What lies in the world** (Observed in `gametarget.rs`, `render_scene.rs`, `objects.rs`, `tables_levels.rs`):
- Dropped items and the loot of the dead lie in container objects (type 11), drawn as a "Leather Bag" or a "Backpack"; the bodies hold nothing.
  Of the item objects (type 3) only "Gold" is ever drawn, and only while it is not in a container. So the key finds loot by its bag.
- The chests, crates, barrels and so on of a level are level objects named in the level script's `#Clicks` section (`lc_entries`). The section
  also names plants, statues, doors and people that only show a text. What a container gives is the script's `+Messagebox`: never shown by a label.

## A. Item comparison (`[Game] ItemComparison`, 1 by default, 0 = off)

`item_compare.rs` (the pure part is tested by `item_compare_tests.rs`). The item window (`item_info_popup_*` in `inventory.rs`) opens as before; when
the item can be worn, the window moves to the upper edge of the screen (`popup_move`, `POPUP_DY`: title, text, scroll bar, drag and model move
together) and a panel stands under it: who wears what in the item's place, then a row for each value with This, Worn and Change. The hero is the one
the inventory or the shop has chosen.
- Better is a green `+`, worse a red `-`, the same `=`: the sign says it without the colour. A price has a sign but no colour.
- The two rings stand beside each other. An effect (a spell the item casts) is "+ new" or "- lost".
- "nothing" when nothing is worn there; "X cannot use this item."; "Nobody can use this item before it is identified."; "X wears: this item".
- The original's text and its 0x100-byte buffer are not touched. The panel has its own strings and four sizes of text (1.0, .92, .84, .76), and takes
  the first at which nothing is cut or left out. If something is cut even at .76, `[Debug] ExperimentalLog=1` has a line "item comparison: ...".
- Off: `POPUP_DY` stays 0 and nothing is drawn.

## B. Loot key (`[Game] LootKey`, V by default, None = off)

`loot_names.rs`, called once from `rs_ui_core_interface_draw` before the hero panel. While the key is held, names stand over
- bags and gold that lie in the world and were drawn in this frame (gold with its amount),
- the level's containers the cursor can pick (`#Clicks`) whose object name says what they are (chest, trunk, crate, barrel, bookshelf, books, desk,
  well, cart, box, sack). Hidden and emptied ones have none. The plants, statues, doors and people of the same list have none either. A name
  says what the thing is, never what it holds.

Limits: 20 units, 3 units of height (another floor), 24 names. In sight means all of these: the camera's ray reaches it (`rs_world_pick_lobj`, the
cursor's own test); the hero's line of sight (`rs_char_motion_has_line_of_sight_to_point`); and the same line through **every** object of the level.
The last one was added after a test: the game's line of sight only knows the objects drawn in the frame, so a closed door the camera had turned away
from did not block it, and a bag behind it got a name (Observed 2026-12-26). The rays are cast again every eighth frame.
Nothing is shown while a screen, the settings, a conversation, a tutorial, a message box or a cutscene is open, on the world map, or in the editor.
Names never lie on each other (the nearest first, the others above or below it), and stay above the hero panel, whose right half is higher than
its left at 640x480 and 800x600.

## Tests (2026-12-26, all Observed)

Unit tests: `node tools/rust-game.mjs --test` (plain `cargo test` does not link, on the base either).

| Check | Result |
|---|---|
| All 521 item types opened in the game by 4 heroes (`pt-31`), at 1024x768, 800x600, 640x480 | 1,312 comparisons per size (328 types can be worn); nothing cut, nothing left out |
| The numbers of those comparisons against `items.tbl`, by a script | 3,505 numbers and 1,831 modifier rows, 0 wrong |
| Shop, real clicks: merchant, Info in Buy, the moved close button | right |
| Bag behind a closed door, hero and bag in line; door opened and closed again | a name only while the door was open |
| Key held against key off: pictures every 10 frames | the same while the inventory, the map, a conversation, a shop or a cutscene is open |
| Key held against `LootKey=None`, and V held against not held on the exe before this round | the same state traces: the key changes nothing, and V was free |
| Time of the key | median 6 to 10 us a frame, at most 0.65 ms |

Planted faults, each seen and taken out again: a wrong place in `taken` (unit test), too small a step in `place` (unit test), the line of sight
left out (a name through the closed door in every picture).

A longer text (item type 185, 17 lines) scrolls by its arrows and by dragging the bar in the moved window (Observed).

**Both features off** (`ItemComparison=0`, `LootKey=none`) against the exe before this round, 22 scenarios (inventory, item window, shops, bags,
picking, keys, settings): the state traces are identical in all 22; pictures (one in 60 frames), OpenGL calls and drawing calls are the same bytes in
20. The other two:
- `ui_window-pickup-scroll`: one frame of 1,201 had other OpenGL calls in the first run. Not seen again: the base exe twice and this one were
  identical in a repeat. Cause Unknown.
- `settings-mouse`: 11 of 37 pictures and 639 frames of drawing calls differ. The settings window has two new rows (Observed in captures); that
  they are the whole difference is Inferred.

Not tested: a fifth hero (the saves used have four at most), other languages in the game (the unit test puts texts of any length through the
layout; nothing leaves its box), the Vulkan renderer, `InterfaceScale` below 100, a script-hidden container in the game (the flag is checked in the code),
another floor in the game (unit test only).
