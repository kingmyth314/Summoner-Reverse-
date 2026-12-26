# Round 20, savecore: the save editor's engine in Rust (2026-12-26)

`src/rust/pathfinding/src/save_edit/` is `src/saveeditor/saveedit.c` and `saveeditor_model.c` in Rust, for a screen inside the game.
The screen that uses it: [r20-saveedit.md](r20-saveedit.md). The C editor is unchanged and stays the reference. The save format: `docs/sum-exe/savegame.md`.

| File | Contents |
|---|---|
| `mod.rs` | the interface, with an example of its use |
| `document.rs` | `Document`: an opened save, its fields, the changes, the new save |
| `edit.rs` | `apply`: the C program's 16 edits (`--gold`, `--add-item` ...) |
| `layout.rs` | `Save`: checked bytes; the only place that knows offsets |
| `tables.rs` | `Tables`: items, story flags, quests, automap layers |
| `text.rs` | Latin-1 text, numbers, the name hash, a small hash table |
| `files.rs` | the only part with Windows calls: `read`, `write_new`, `write_next_slot` |
| `tests.rs` | unit tests with a made-up save |

## For the screen

1. `files::read(path)`, then `Document::open(bytes, tables)`. An error is a text; damaged files are refused or shown as far as they go.
2. `groups()` are the pages (general, each member, skills, inventory, flags by level); `fields(group)` the rows. A `FieldInfo` has
   the label, the value as text, the value as the game shows it, the opened save's value, what it takes (`Kind`), why it is locked,
   and a warning when the game would do something else with the value. `addable_items()` is the list for "add an item".
3. `set(field, text)` checks at once. `Refused.plain` is for the player, `Refused.engine` is the C program's wording.
4. `build()` gives the new bytes and one log line per change; the document keeps the opened save. `files::write_next_slot(folder, bytes)`
   writes the first free `summoner<N>.sav`, the names the game uses itself. Nothing here can write to a file that exists: files are made
   with `CREATE_NEW`. The Load screen lists only the newest 32 saves (Observed in the code).

Text is Latin-1 bytes, as in the saves. The screen hands the bytes to the game's font as they are.

## The tables: what the game already has in memory

All Observed in the code or tables on 2026-12-26, not run in the game.

| Needed | In the game | Into the engine |
|---|---|---|
| item names, charges | `item_types[num_item_types]` (`data/party/game_items.rs`): the name is the English key; `charge_effect` (+0x90) is null or has `max_charges` at +4 | `Tables::set_items(names and charges)`, 0 without a charge effect |
| translated item names | `rs_localize_item_name(name)` | the screen translates the label itself; the engine keeps the key, whose hash is in the save |
| skill names | `skill_names`, the first 36 (`data/party/game_characterinfo.rs`) | `Tables::skill_names`; the C editor reads them from Sum.exe, which is not needed here |
| automap layers | `level_script_table[51].automap_layers` | `Tables::set_layers(level, n)` |
| story flags: names | **not in memory**: `level_script_table` keeps only the hashes | `Tables::events_from_text(events.tbl, language)`, the text through the game's file layer (`rs_files_packfile_find_in_packfile`, `rs_files_packfile_read_whole_file`), as `events_parse_table` gets it |
| quests | `quest_table`, `quest_count` | come with `events_from_text` |
| language | `rs_localize_get_language_name()` | the argument of `events_from_text` |

So a screen needs one file, `events.tbl`, and only for the story flags; no second copy of the other tables. `Tables::load` with a source
of table texts does it all from files, as the C editor does; the comparison uses that way. `set_items`, `set_layers` and `skill_names`
run with the game's memory since stage 2 (r20-saveedit.md).

Limits of the game that the warnings use (Observed in the code): the highest level in the story is 50; the inventory has 521 entries;
an item of more than one charge does not stack and gets the count 1 on loading; the saved maximum HP is the base value, so HP above it
can be right. What is worn is made from the member's record on loading, not from the inventory; the engine shows it and cannot change it.
A dead party member has another record type and is not in the list.

## Differences from the C on purpose

The bytes and the refusals are the C's, except:

1. **HP or maximum HP too large for the save** (from about 3.4028236e38): the C writes infinity, the Rust refuses. A fault of the C; Observed.
2. **A negative section size** whose sum still fits the file: the C opens the save, and sections then overlap, so an edit of one can
   destroy another. The Rust refuses the save. A fault of the C on damaged files only; Observed.
3. **A wrong number of living things**: the C reads records past their section to the end of the file and can show and edit members that are
   none. The Rust stops at the section's end. Damaged files only; Observed.
4. A description with a zero byte is refused; it cannot reach the C.
5. `Document::set` refuses at once with the reason the C model gives only when saving.
6. When writing fails, the new file is deleted by its handle, and the free slot is found by creating it, so no other program can come between.

Kept as the C has it: an item with one charge is treated as stacking. "Tail of the Rokhul" has one charge and does not stack in play. Tried in the Rust game and in
`Sum.exe` (Observed, 2026-12-26): one entry with the count 3 stays 3 after loading, so the screen's way (the count of the entry) is right. The C tool's `--add-item` on one the
party already holds writes a second entry; 1 + 2 became 1 on loading in both games: the added ones are lost.

## Evidence

`node tools/saveedit-compare.mjs [--tables Summoner/tables.vpp]` builds two small programs (`tools/saveedit-compare/`: `driver.c` with the
C engine, `src/main.rs` with the Rust files compiled from their place), runs one case file through both and compares the answers.
They are not part of the game. The cases are made with a third reader, `tools/lib/savedata.mjs`.

Observed, 2026-12-26, seed 1: 67 saves, 999,247 cases, 263 pairs of written files identical, no difference but the ones above, no crash of
the C program; 50 to 77 s with the building (the time depends on what else the PC does). Seed 2, before the last kind of case (negative sizes) was added:
993,456 cases, the same result. Of the damaged cases, the values and edits of a save with one of the damages of points 2 and 3 are run but not compared
(12,288 of them): there the Rust is only shown not to stop or hang.

What it covers: the tables; all values of all 67 test saves; every field at its lowest, middle and highest value and just outside; every
item type and story flag; odd option texts; a full inventory; made-up saves with every quest in the journal and with odd inventories
(the same item twice, no name, 0 charges, any count); random sequences of up to 60 edits; saves cut and with wrong bytes. The Rust runs with
overflow checks and a time limit. The engine is also compiled alone, optimised, and its object file must not refer to any panic function
except running out of memory (`llvm-nm`).

The first full run found nothing wrong in the bytes. While the comparison was made it found, in the Rust: the wrong reason when two different
options were given twice, the wrong reason when more of a nameless item was added, and possible panics inside `alloc`'s maps and sort (never
reached; replaced by `ByHash`).

Faults planted in the source, one at a time, and taken out again:

| Fault | Found by |
|---|---|
| maximum AP written over AP; one-charge items not stacking; rest of the inventory section not zeroed; AP one too high; a word of a refusal; HP slightly off; one flag's change lost | different answers |
| a finished quest left in the journal; a word of the log of `fix-charges` | at first **not found**; found after the made-up saves were added |
| a negative section size taken | at first **not found** (the damage never hit it); found after that case was added |
| an access without a check | the symbol check |
| a multiplication that can overflow | the overflow checks |
| an endless loop | the time limit |
| members read past their section | not by the comparison (not compared); by the unit test `sections_do_not_overlap` |

The unit tests are part of `node tools/rust-game.mjs --test` (386 passed).

Not checked: no save made here was loaded in the game, no screen uses the engine yet, and the tables were not taken from the game's memory.
