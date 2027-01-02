# Round 23, lane record: what the party was told

2026-12-31. The base of the encyclopedia: `encyclopedia/record.rs` (what was spoken), `record_game.rs` (its link with the game), `tables.rs`
(the conversation tables read again). `record::book()` gives a `model::Book`; the guide makes entries of it, the page shows them.
Switch: `[Game] Encyclopedia=0|1`, 0 when the key is missing (1 since 2027-01-01, the owner's choice).

## What the save keeps

- Each topic has four bits in the save (0 spoken, 1 offered at first, 2 hidden, 3 greeting). The game stores and restores bit 0 and never
  sets it (**Observed** in the code). With the switch on `rs_conversation_select_topic` sets it: for a greeting and for a chosen topic, not for an offered one.
- A quest has one bit. 200 are stored, the game has 76 quests. With the switch on, bit `100 + quest` is set when a quest leaves the
  journal (`record::left_mark`; a table with more than 100 quests gets no marks).
- Nothing else is written; the save keeps its length and the original reads it.

## Does the bit survive? (step 0)

**Observed**, in the game, with the topics spoken to one persistent speaker (Merden):

| Step | Kept |
|---|---|
| another script of the same level (`lenele1b` to `lenele1b_v2`) | yes |
| another level, and back | yes |
| save and load | yes |
| through the original `Sum.exe`: load, two changes of script, save | yes: 0 of 64,624 conversation bytes and 0 of 25 quest bytes differ |
| a level left without a save | yes |
| a fresh game (agent `level`) | empty, as it must be |

The one way to lose a bit (**Observed** with a changed table): a script entered for the first time takes the bits of its persistent speakers from the
first script of the level that has data. If that one lacks a topic, the new script starts with 0 for it, and on leaving writes the 0 into all
scripts of the level, also into the one where the topic was spoken. The shipped tables do not do this (**Inferred**: the persistent speakers
that three scripts share have the same number of topics in each). Cure: with the switch on, `rs_conversation_save_topics` never writes a 0 for bit 0 (`keep`).

## The tables

The reader follows the game's own parser (comments, `#` sections of languages, quotes, the order of fields) and returns nothing for a table that
is broken. All 58 tables with 6,008 topics take 16 to 31 ms (**Observed**); each is read once, when a book is first made, so nothing is spread
over frames. Loose tables in `data\tables\levels` are used like the game uses them.

Quests are **not** read again from `events.tbl`: their names, stages and flags are in the game's memory, already in the player's language and
with a mod's changes. The stage follows the journal's rule.

If a visited table no longer fits the save (a mod changed during a game) or cannot be read, topics that were recorded stay (they are found by
name; those of an unreadable table are not shown), and conclusions that need every script are left out. For a table that
cannot be read that is every inferred entry; the game itself stops with an error at such a table when it enters the level (**Inferred**).

## Saves from before

What is certain without bits is marked `inferred`:

- a topic that is offered or hidden now and was not at first, when only one topic can have done that;
- a greeting changed by only one topic;
- the mark over a speaker's head, changed by only one topic;
- 69 flags that one topic sets and no script;
- a quest that only one topic opens (scripts open some: those are listed in `SCRIPT_QUESTS`);
- what must have been said before one of these.

Not known, and not shown: a topic without a trace; who of several told it; quests a script opened and ended.

**Finished or never met?** The save has no difference: both have bit 0. With the switch on the mark tells. Before that a quest counts as done
only if its opening topic is known as spoken. A quest may therefore be missing in the book of an old save; none is shown that was not met.

A mod that changed which topics are offered at first, under the same names and number, in a game already begun, can mislead the first rule.

## The book of the test saves

`testsaves/playthrough/`, **Observed**; all entries inferred, none of these saves has bits:

| Saves | Heard | People | Quests open | Done |
|---|---|---|---|---|
| pt-01 to 04 | 3 | 1 | 1 | 0 |
| pt-05, 06 | 31 | 3 | 5 | 1 |
| pt-07, 08 | 33 | 4 | 5 | 1 |
| pt-09, 10 | 41 | 5 | 4 | 3 |
| pt-11 to 13 | 46 | 7 | 4, then 3 | 3, then 4 |
| pt-14 to 16 | 46 | 7 | 2 | 5 |
| pt-17 to 19 | 49 | 7 | 1 | 5, then 6 |
| pt-20 | 59 | 8 | 1 | 6 |
| pt-21 | 75 | 9 | 5 | 6 |
| pt-22 | 86 | 12 | 5 | 6 |
| pt-23, 24 | 76 | 11 | 3 | 7 |
| pt-25, 26 | 83 | 12 | 2 | 9 |
| pt-27 to 29 | 93 | 13 | 1 | 10 |
| pt-30 | 93 | 13 | 0 | 11 |
| pt-31 | 100 | 14 | 4 | 11 |
| pt-32 | 112 | 14 | 4 | 11 |
| pt-33 to 35 | 126 | 14 | 4 | 11 |
| pt-36, 37 | 128 | 14 | 4, then 3 | 11, then 12 |
| pt-38 to 40 | 129 | 14 | 3, 2, 1 | 12, 13, 14 |
| pt-41 to 43 | 137 | 14 | 2 | 14 |

pt-23 has fewer than pt-22 because a quest left the journal there, and without its mark ten topics have no certain trace any more.
Of the 22 fight saves, 19 have an empty book (made with `level`, no story), 05 and 06 have 41 topics, 13 has 76.

## Checks

`book` (agent command): the counts; `book list` also writes every entry into `agent\book.txt`; `book blind` the same as if nothing had been
recorded; `book tables` reads all tables. The lists hold the game's text: never into the repository.

Random conversations (**Observed**, 12 runs in 9 saves): every clicked topic was in the book after the talk, no topic was there that had not been
clicked or given by the conversation itself, and nothing that `book blind` worked out was unspoken. Two speakers of one name with the same words are one entry.

Faults planted, each seen and removed: the switch ignored (the save and the state trace differ with 0), the quest mark without the switch (the
save differs), a topic not written to the save (random conversations, read after a load), no cure (the changed table above: 2 entries became 1).

With 0 the 2,400 frames of a scenario with a talk, two saves and a change of script have the same state trace, the same files opened and the
same save as the build before this round. With 1 the trace differs only in the story hash, by the bits themselves, and the save in those bits.

## A fault of the original

**Observed** in `Sum.exe` and in the Rust build without this round: enter `lenele1e` before `lenele1d`, and the persistent speakers of `lenele1d`
lose their first topics: Beelon offers one topic after the greeting, not two. Cause (**Inferred** from the code): the last place of a level
in the save's table, a script for several players, is the first place of the next level; the source search takes it, and since `lenele1d`
counts as not visited, every bit reads 0. Whether a player can enter the two in that order is *unknown*. Not changed here.
