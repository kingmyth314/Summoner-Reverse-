# Round 23, lane guide: what stands in the encyclopedia (2026-12-31)

Code: `src/rust/pathfinding/src/encyclopedia/guide.rs` (the entries), `subjects.rs` (names of the lore), `hints.rs` (the steps of help).
Pure functions: `guide::entries(&Book) -> Vec<Entry>`, no game calls. The model (`model.rs`) is unchanged. No text of the game is in the
repository: the lists hold names and topics only, the texts of the tests are invented.

## The entries

| Part | Key | What it shows |
|---|---|---|
| Quests | `next` | "Where next": the journal text of the main quest that can be worked on now, the other open ones, what is open where the party stands, the hints of that quest |
| Quests | `quest:ID` | journal text, who gave it, who ended it, at most 12 passages about it in the order of the book (more: links to the speakers), links to lore and places; hints while it is open |
| People | `who:NAME`, `who:NAME@PLACE` | quests, the talk in the order of the book under its places, the subjects they speak of most |
| People | `voices:PLACE` | everybody without a name who has neither a quest nor two questions to answer, one entry for each place, at the end |
| Places | `place:NAME` | open quests begun there or that name it, people met there, lore |
| Lore | `lore:KEY` | everything heard of one subject, from every speaker with the place: answers to a question about it first, then passages about it, then "Also mentioned" (long ones cut to the sentences that name it) |

- Versions of a level with one name are one place; the "#..." marks do not show; random levels are "On the road: ...". A line repeated by another
  version of a level shows once. Greetings show without a question.
- Order of quests: open main, open side, finished main, finished side. "Where next" passes over main quests that only wait for others (`waits`).
- **No spoilers:** a title is the first name of the subject's list *that was heard*, not the best one. An entry, link or count comes from the book only.
  A name that needs its place ("the Order" on Iona) never makes an entry by itself.
- **False hits:** whole words, capitals as in the list, the longest name wins and uses up its letters, oaths and longer names of other things count for
  nothing (`NOT_THESE`). The ambiguous names were checked by their contexts in the tables, the result by samples (below).
- **Other languages (Inferred):** people, places and quests come from the tables and work; the subjects and the topics the hints wait for are English, so
  the part Lore is empty or thin there and the hints advance by the journal's stage only. The hints are English.

## Cost (Observed, 2026-12-31, Core Ultra 7 256V, optimised build, best of 10)

The test books are made of the tables and hold every version of every level, more than one playthrough can hear.

| Book | Topics | Entries | Time of `entries` |
|---|---|---|---|
| start, before Iona | 1,184 | 198 | 9 to 10 ms |
| up to both rings | 2,423 | 305 | 19 to 22 ms |
| up to Murod | 3,040 | 412 | 26 to 30 ms |
| everything | 4,491 | 474 | 33 to 35 ms in a background process, 20 to 22 ms at high priority |

That is more than the plan's "a few ms". Copying the full book alone takes 3 to 5 ms, and finding the names 4 to 5 ms; the rest is spread over all
steps. It is not cut into parts: call it once when the page opens, never in every frame.

## Hints

73 quests have hints: 20 of the main story and 53 of the 56 side quests. Each has stations; the last station whose sign the book shows counts
(stage of the journal, a topic heard, another quest seen or done, a place visited), so a step that is done is not told again.
**Without hints:** 20 (Bleargh), 26 (the blue shard) and 74 (Ajaymes): nothing in v1.40 begins them (`docs/sum-exe/side-quests.md`).
A test compares every quest id with this list. Every topic named in `hints.rs` was looked up in the tables (0 missing).

A quest that the story drops says so in its first hint. The flag comes from `+Invalidate` in events.tbl; the words name a ring or the emperor only when
the journal has that quest: `RingOfLight`, `BothRings` (act2_done), `Murod` (act3_finished), `LastDemon` (ready_for_end), `Siege` (pedrog_talk).

Sources. "dlg" = the dialogue table of the level, "items" = level_items.tbl with the level's navpoints, "drop" = the character tables,
"ls" = `src/decomp/game/level_script_*.cpp`, "stage" = the stages of events.tbl.

| Quest | Source |
|---|---|
| 0 Find Yago | stage; dlg masad, lenele1aa, sewer; ls lenele1aa (Jekhar at his navpoint; the grate), courtyard (`lsf_lenele1c_flag_found_flece`), lpalaceint (`ls_lpalaceint_sneak_frame`, the disguise) |
| 1 Ring of Light | stage; dlg ionaext, catacombs; ls ionaext (`lsf_iona_ext_found_rosalind`), catacombs (the spheres, the skull door) |
| 2 The audience | ls lpalaceint (`ls_lpalaceint_frame`) |
| 3 Ring of Stone | stage; dlg lenele1b_v2, tancredhouse, lpalaceint_v2; items (four daggers); ls ikaemosu (`Puzzle-Slot01` to `04`) |
| 4 Ring of Fire | stage; dlg templeint, rand-hills01_v3, khosanistrng; ls worldmap (`found_khosani`, chance 0.7 near `$hills001`), khosani_lab (the five tests) |
| 5 Tancred's Assassin | dlg wolong (Aoqi closes it) |
| 6 Murod | stage; dlg lenele2d, tancredhouse_v3; ls temple_inside |
| 7 Joseph, 8 his hand | stage; dlg eleh, wolong, wolongcaverns; items (Tomb Key, Anzhi's Box) |
| 9 to 12, 14 dragon rings, Pijian | dlg wolongcaverns, wolong2, liangshan; ls liangshan (the waves), jadetemple |
| 13, 19 heir, destiny | stage; ls templeint2 |
| 15 to 18 the demons | stage; dlg khosanistrng_v3 to _v6, ionaext02, lenele3d; ls khosani_lab, iona_ext2 and ikaemosl2 (not to be hurt without the ring) |
| 21 to 25, 72 | dlg lenele1b, lenele1aa; drop (bacites, Fire Salamanka) |
| 27, 28, 65 | items sewer; dlg lenele1b, lenele1ab |
| 29, 30 | dlg and ls lenele2aa, lenele2ab |
| 31, 41, 43, 58, 66 | items WolongCaverns, Liangshan, Wolong2, Rand-Orenia01, Rand-OreniaNite01_v2; dlg khosanistrng, wolong2, jadetemple, rand-desert |
| 32 | items LPalaceInt; dlg lenele1d |
| 33 | ls worldmap (the same function: the first encounter after page 7 is bought); items (pages 2, 3, 4, 6), drop (the book, page 1); dlg khosanistrng, rand-forest01 |
| 34, 52 | items sewer_v3, LPalaceInt02, IkaemosExt2; dlg khosanistrng |
| 35 to 39 | items LPalaceInt02, Lenele3d; dlg khosanistrng (Uhika) |
| 40, 50 | dlg khosanistrng, rand-forest01; items IkaemosBottomInt2 |
| 42, 46, 48 | dlg and ls liangshan, wolongcaverns, wolong, rand-orenia01, rand-orenianite01 |
| 44 | items Liangshan, IonaExt02_v2 (the right mirror), IkaemosExt2 and lenele3a (wrong ones), Rand-Iceland01, _v3, Rand-IcelandNite01_v3 |
| 45 | ls worldmap (`ls_worldmap1_pick_encounter_stage15`: in the hills, once, flag `extra_5`), rand-iceland01_v4; dlg khosanistrng |
| 47, 53, 54, 56, 57, 75 | dlg ionaext, ionaext02, templeint, lenele1d_v2; items catacombs, TempleInt, sewer |
| 49 | stage (nine, each names the next owner); dlg of each |
| 51, 55 | dlg lenele3a, rand-desert, ionaext, khosanistrng |
| 59 to 64, 67 to 69 | dlg rand-grassland01, lenele1aa, lenele1ab, lenele1b, sewer, lpalaceint, templeint; items Rand-Forestnite1, IkaemosExt, IonaEXT; drop (gargoyle blood) |
| 70, 71 | dlg khosanistrng, lenele3d; items IonaExt02_v2 |
| 73 | dlg lenele1ab, lenele1aa; clicks of IonaEXT_script (`BookshelfBooks16` gives the book; where it stands is in the level's geometry, not looked up) |

Left out because it is not proved: which bookshelf holds volume 67 (the hint says "one of the bookshelves"); how often an encounter with a wanted person
comes; the direction of the hat, the egg and the flower inside their levels. **No hint was played in the game** (Unknown until somebody does):
they are read from tables and level scripts.

## Checks (Observed, 2026-12-31)

- 24 unit tests with invented books: links and keys, no name from outside the book, titles, oaths, whole words, voices, repeated lines, order of "Where next", hint stations, windows.
- Faults planted in the source, one by one, each found by a test, then taken out: words found inside words, oaths counted, the place rule off, links not counted anew, the best title instead of a heard one, "the Order" as an entry, "#" marks left, repeated lines left, no voices, waiting quests first, an entry for an unheard subject, hints that ignore what was heard, the first station always, a window that names the rings at once (14).
- A program outside the repository builds books of everything and of each act from the extracted tables and writes the entries as text. Read as a player would:
  the quest list and its hints, the list of people, a dozen subjects, some of the biggest people and places. What it changed: trades went to the voices
  (474 entries instead of 630), curses by a goddess no longer count, one title for a place and its lore in a list of links, two words that matched too much.
- Not checked: the page with real entries, other languages, a book recorded in the running game.
