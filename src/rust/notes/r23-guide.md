# Round 23, lane guide: what stands in the encyclopedia (2026-12-31)

Code: `src/rust/pathfinding/src/encyclopedia/guide.rs` (the entries), `subjects.rs` (names of the lore), `hints.rs` (the steps of help).
Pure functions: `guide::entries(&Book) -> Vec<Entry>`, no game calls. No text of the game is in the
repository: the lists hold names and topics only, the texts of the tests are invented.

## The entries

| Part | Key | What it shows |
|---|---|---|
| Quests | `next` | "Where next": the hints of the next step of the story, the journal text of its quest unless the story has passed it, what can be done as well, the other open main quests, what is open where the party stands |
| Quests | `quest:ID` | journal text, who gave it, who ended it, at most 12 passages about it in the order of the book (more: links to the speakers), links to lore and places; hints while it is open |
| People | `who:NAME`, `who:NAME@PLACE` | quests, the talk in the order of the book under its places, the subjects they speak of most |
| People | `voices:PLACE` | everybody without a name who has neither a quest nor two questions to answer, one entry for each place, at the end |
| Places | `place:NAME` | open quests begun there or that name it, people met there, lore |
| Lore | `lore:KEY` | everything heard of one subject, from every speaker with the place: answers to a question about it first, then passages about it, then "Also mentioned" (long ones cut to the sentences that name it) |

- Versions of a level with one name are one place; the "#..." marks do not show; random levels are "On the road: ...". A line repeated by another
  version of a level shows once. Greetings show without a question.
- Order of quests: open main, open side, finished main, finished side. "Where next": see the second pass.
- **No spoilers:** a title is the first name of the subject's list *that was heard*, not the best one. An entry, link or count comes from the book only.
  A name that needs its place ("the Order" on Iona) never makes an entry by itself.
- **False hits:** whole words, capitals as in the list, the longest name wins and uses up its letters, oaths and longer names of other things count for
  nothing (`NOT_THESE`). The ambiguous names were checked by their contexts in the tables, the result by samples (below).
- **Other languages (Inferred):** people, places and quests come from the tables and work; the subjects and the topics the hints wait for are English, so
  the part Lore is empty or thin there and the hints advance by flags, things carried and places (the names in the tables are not translated) but not by talks. The hints are English.

## Cost (Observed, 2026-12-31, Core Ultra 7 256V, optimised build, best of 10)

The test books are made of the tables and hold every version of every level, more than one playthrough can hear.

| Book | Topics | Entries | Time of `entries` |
|---|---|---|---|
| start, before Iona | 1,184 | 198 | 7 to 10 ms |
| up to both rings | 2,423 | 305 | 16 to 22 ms |
| up to Murod | 3,040 | 412 | 24 to 30 ms |
| everything | 4,491 | 470 | 33 to 35 ms in a background process, 20 to 22 ms at high priority |

That is more than the plan's "a few ms". Copying the full book alone takes 3 to 5 ms, and finding the names 4 to 5 ms; the rest is spread over all
steps. It is not cut into parts: call it once when the page opens, never in every frame.

## Hints

73 quests have hints: 20 of the main story and 53 of the 56 side quests. Each has stations; the last station whose sign the book shows counts
(since the second pass: a flag, a thing carried, a topic heard, another quest seen or done, a place visited; the stage of the journal no longer
counts), so a step that is done is not told again.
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

## Second pass: hints that follow the story (2026-12-31)

**Fault (Observed):** in most saves of `testsaves/playthrough` the hints told steps that were long done ("leave the village" in Lenele, "take the Ring of
Light first" with the ring in the bag), or "Where next" named a quest that only waits. Cause: the journal's stage stops at the first stage whose flag is
missing (`record_game.rs`, `stage`), and a talk that was left out leaves a gap for ever. The journal text stays as the game has it; the hints left it.

**What the book holds now** (`model.rs`): `flags` and `items`, of the names that `hints::asks` gives, those that are set in any level or carried by the party;
`Quest::reached`, the last stage whose own flag is set, gaps or not. Nothing new is saved: saves without the recorder's bits work the same.

**Rules** (`hints.rs`)
- The main story is one ordered list (`STORY`). The last point whose sign is met is where the story stands, whatever is missing before it.
- A point that only waits for other quests gives the hints of its quest's own entry, never "Where next".
- Where two ways are open (Ring of Fire or of Stone; the demon of light or of stone): the way whose place the party is in, else the one whose quest is
  open, else the one further along, else the order of the list. The other stands under "Can be done as well".
- With no open quest the story's next step stands without a quest name and with a note (after the emperor's death: pt-30).
- "Where next" leaves the journal text out when the story has passed it (`behind`): it would name a step that is done. The quest's own entry keeps it.
- One link to each entry on a page (`guide.rs`, `once`), the first; a heading whose links all went goes too. Giver and ender in one list when they are the same.

**Where "Where next" stands in the 44 saves** (**Observed**, the 64-bit Rust exe, `loadsave` and `book entries`, one run each). "Proof": the flag the next save
of the set has and this one has not, or what the README says of the save.

| Save | "Where next" says | Proof |
|---|---|---|
| pt-01 | past the soldier, the boat, Lenele | pt-02 is on the map |
| pt-02 | Lenele | pt-03 is there |
| pt-03 | Marketplace, until Jekhar speaks | pt-04 `lenele1c_flag_found_flece`, which comes after him |
| pt-04 | through the sewers to the palace | pt-05 `tb_killed`, `lpalaceint_yago_found` |
| pt-05 | Iona, the abbot | pt-06 `iona_ext_found_rosalind` |
| pt-06 | the key from Brother Ovaard | pt-07 `ionaext_st_got_ovaard_key`, `got_ring_of_light` |
| pt-07, pt-08 | back to Yago in the palace | pt-09 `talked_to_yago`, `found_jekhar` |
| pt-09, pt-10 | Ring of Fire: Prince Sornehan; Stone as well | pt-11 `found_khosani`; pt-12 `got_ring_of_fire` (1) |
| pt-11 | the Ordeal, its last test, the ring | pt-12 `sal_killed`, `got_ring_of_fire` |
| pt-12, pt-13 | Ring of Stone: the queen | pt-14 `got_ring_of_stone` (2) |
| pt-14, pt-15 | back to Lenele, Pedrog before the gate | pt-16 is there |
| pt-16 | Pedrog outside the walls | pt-17 `pedrog_talk` |
| pt-17 | through the city to the temple's altar | pt-18 `sornehan_played` |
| pt-18 | the altar, a rider attacks | pt-19 `act2_done` |
| pt-19 | gear, the slaves, Joseph | pt-20 `found_joseph` |
| pt-20 | Wolong, Rosalind and Sizhe | pt-21 `found_rosalind2` |
| pt-21 | Sizhe, what he needs | pt-22 `got_draught` |
| pt-22 | the plants in the caverns, the pool | pt-23 `got_ring_of_water` |
| pt-23 | out to the village, the fighting | pt-24 `wolong2_charge` |
| pt-24 | General Pijian | pt-25 `wolong2_pijian`, `got_ring_of_wind` |
| pt-25 | the forest of Liangshan, the shrine | pt-26 is there |
| pt-26 | the Guardian of the Shrine, the waves | pt-27 `waves`, `got_ring_of_forest` |
| pt-27 | the Jade Temple | pt-28 is there |
| pt-28 | the two riders at the door | pt-29 `tiger_dead`, `ghost_dead` |
| pt-29 | the emperor | pt-30 `got_ring_of_jade` |
| pt-30 | no quest; Qifeng takes you away | pt-31 `act3_finished` |
| pt-31 | the Ulsadana | pt-32 `open_yago` |
| pt-32 | Iona, Yago | pt-33 `found_yago` |
| pt-33 | Lenele with Jekhar and Rosalind | pt-34 `lenele3_intro` |
| pt-34 | the palace, the two who have the scrolls | pt-35 `got_scrolls`, `bothdead` |
| pt-35 | the scrolls to the Ulsadana | pt-36 `khosani_st_got_fire_ring` |
| pt-36 | the labyrinth, Pyrul | pt-37 `trapped_pyrul` |
| pt-37 | the Guardian, two rings | pt-38 `khosani_st_got_light_and_stone` |
| pt-38 | Luminar on Iona; Stone as well | pt-39 `trapped_luminar` |
| pt-39 | Titus in Ikaemos | pt-40 `trapped_titus` |
| pt-40 | the Ulsadana, then the Guardian | pt-41 `ready_for_end` |
| pt-41 | the Temple of Urath, no way back | pt-42 `mach_intro` |
| pt-42 | three enemies, Machival last | pt-42b `urath_killed`, `joseph_killed` |
| pt-42b | Machival | pt-43 `mach_killed` |
| pt-43 | the forge or the way out; after loading only the way out | README, "The endings" (G130) |

(1) The set went to the Khosani without the talk with the prince: the meeting in the hills (`level_script_worldmap.cpp`, by chance near `$hills001`) asks for no
talk. The hint gives the way the story tells. (2) These saves have no `got_ikaemos_map`, without which the map does not open Ikaemos to a player.

Fight saves (**Observed**): 03 beat Carados; 05 and 06 Ring of Fire, as pt-09; 13 (the hand is healed in it) out to the village, as pt-23; 16 the Guardian of the
Shrine and the waves, General Wentao last. The other fight saves were run too. They were put together with few flags and no journal, and
three have too few to tell: 18 speaks of the riders at the door (the save has no flag of their death), 20 is at the scrolls and 21 at Qifeng, although
the demons of act 4 stand beside the party. 07, 09 and 11 have no flag that counts and show no "Where next".

**Side quests:** every stage of the journal was replaced by its own flag, and a thing the quest asks for counts as soon as it is carried, so it may be found
before anybody asked. Only a talk is the sign where no flag or thing exists: 24, 25 and the first step of 63. Those three lag when the
book did not hear the talk (an old save). The names were looked up in the tables (0 missing), the things not tried in the game (**Inferred**).

## Checks (Observed, 2026-12-31)

- 24 unit tests with invented books: links and keys, no name from outside the book, titles, oaths, whole words, voices, repeated lines, order of "Where next", hint stations, windows.
- Faults planted in the source, one by one, each found by a test, then taken out: words found inside words, oaths counted, the place rule off, links not counted anew, the best title instead of a heard one, "the Order" as an entry, "#" marks left, repeated lines left, no voices, waiting quests first, an entry for an unheard subject, hints that ignore what was heard, the first station always, a window that names the rings at once (14).
- A program outside the repository builds books of everything and of each act from the extracted tables and writes the entries as text. Read as a player would:
  the quest list and its hints, the list of people, a dozen subjects, some of the biggest people and places. What it changed: trades went to the voices
  (470 entries instead of 630), curses by a goddess no longer count, one title for a place and its lore in a list of links, two words that matched too much.
- Not checked: the page with real entries, other languages, a book recorded in the running game.
- Second pass: 29 unit tests. New: every station of every quest and every point of the story alone is enough (all gaps), a fork by place, by progress and with one way done, waiting quests, no open quest, no old journal text, one link to an entry. 24 faults planted one by one, 12 of them new; 22 were found at once, the other
  two (the place at a fork, the name of a finished quest) only after their tests were made sharper. All are taken out.
