# Round 23: the encyclopedia (plan, 2026-12-31)

**The owner, 2026-12-31:** "could you put together a dynamicly updating encyclopedia/lore guide into the game, that updates based on who you have talked to or what quests you have completed. The quest tracking/journal system is alright but doesn't give you back that you might pick up from other characters. We could also use this to add hints to quests or where to go next."

It goes before the rounds planned until now, which move one place back (`rounds-19-on.md`). Rust game only. Nothing for the controller, no network, no C++ change.

## What the player gets
A book, opened from the journal screen or with a key. It fills itself while playing:
- **Quests:** open and finished, the journal's text, **who said what about it**, and hints, one step at a time and only when asked for.
- **People:** everyone talked to: where, and what they told, question by question.
- **Places:** where the party has been, whom it met there, which open quests lead there.
- **Lore:** gods, rings, demons, peoples, kingdoms, the past: everything heard about a subject, from all its tellers, in one place.
- **Where next:** the open main quest's next step.
Nothing shows that the party has not heard, seen or been given. Hints are the one exception, and they say so before they are opened.

## Step 0, answered by the lead (Observed, 2026-12-31)
1. **What was heard can live in the save as it is.** The save keeps four bits per topic. Bit 0 (`flag0`, `T_FLAG0`) is written and read back by save and load, and nothing else in the C++ or the Rust reads or sets it. Over the 67 saves of `testsaves/`, 799 filled conversation slots with 76,389 topics: never set.
   So a topic that was spoken sets its bit 0. Same size, same format, each save has its own knowledge, no file beside it. That `Sum.exe` carries the bit through its own load and save is **Inferred** from the C++; to be shown in the game.
2. No speaker appears twice in one slot, no topic name twice under one speaker (same 799 slots), so a name finds one bit.
3. **The texts are in the player's own files:** 58 `*_dlg.tbl` (1,754 speakers under 424 names, 4,360 topics, 585,000 characters), the quests in `events.tbl` (stages with the flags that switch them; an English, a German and a French section). They are read when the book opens, never copied into this repository.
4. The save's topic functions answer only for levels with a visit count above 0. For a speaker with `CFLAG_PERSISTENT` the bits are copied to the level's other scripts; whether one can get lost on the way (docs/sum-exe/savegame.md) must be settled by **record**.

## Lanes
| Lane | Builds | First question (step 0) | Files |
|---|---|---|---|
| **record** | a spoken topic sets its bit; the reader of all conversation tables and quests; what can be worked out for saves from before (a changed start topic, a hidden topic, a quest that is open show which topics must have been said: only what is certain); `book()` | Is a bit ever lost: new script of the same level, persistent speakers, multiplayer scripts, leaving without saving? How long does reading the tables take? | `encyclopedia/record.rs`, `tables.rs`; one line each in `conversation.rs` |
| **guide** | from a `Book` the entries of the four parts: subjects with their other names, links between entries, "Where next", the hints. Pure functions, no game calls | Which names carry the lore? How are the hints of the 56 side quests made from the tables (who opens, who closes, which thing or event it waits for) and which need a hand-written line? | `encyclopedia/guide.rs`, `subjects.rs`, `hints.rs` |
| **page** | the screen: parts, list, text, links, search by typing, back, "new" marks, hints that open step by step; a button on the journal screen; settings | Where does the journal screen have room at every size? | `encyclopedia/page.rs`, `encyclopedia/draw.rs`, `side_screens.rs` (one hook), `settings/` |
The lead joins them: `encyclopedia/mod.rs` and `model.rs`. Until then **guide** and **page** work with a made-up `Book` of invented texts (`model::sample()`, extend it as needed).

## Rules
1. `[Game] Encyclopedia` = 0 or 1, `[Game] EncyclopediaKey` (default none), `[Game] QuestHints` = 0 or 1. With `Encyclopedia=0` nothing is recorded, no table is read, no button shows, a save is the same byte for byte. It starts off; the owner chooses.
2. **No text of the game in the repository**, not in code, tests, notes or commit messages. Names of quests, people, places and topics are allowed where the code must find them. What we write ourselves (hints, short words about a subject) is in our own words, short, plain, and marked in the book as a hint, never as the game's text.
3. **No spoilers.** An entry's title, a link, a count, a search result may only name what the book already holds. Names the player has not met do not show as "???" either.
4. A hint has up to three steps: the direction, the person or place, the exact thing to do. Main quests follow the stage of `events.tbl` that is on. A hint must be true: each is checked against the tables or the level scripts, and says nothing where we do not know. `docs/sum-exe/side-quests.md` has every side quest as played.
5. The bit is set when a topic is spoken, not when it is offered. The recorded state traces must not change with the setting on.
6. Texts fit at 640x480, 1366x768, with `TextSize=150`, with `InterfaceScale=133`. Other languages: people, places and quests work from the tables; subjects need name lists per language and fall back to none.
7. Memory: what the book keeps past a level uses the C runtime's heap (AGENTS.md, gotchas).

## After the merge
Unit tests, `check.mjs`, the conversation, journal and save scenarios with the setting off against `golden-2026-12-30`; saves both ways with `Sum.exe`; the whole book looked through over the saves of `testsaves/playthrough/` in order for spoilers and wrong hints; both renderers; frame time.

## Result (2026-12-31)
Done; the checks and what was not tested: `docs/future/rust-port.md`, "Round 23". Open: whether the encyclopedia is on by default (owner).
