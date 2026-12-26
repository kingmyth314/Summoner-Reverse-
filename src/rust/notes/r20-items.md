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
