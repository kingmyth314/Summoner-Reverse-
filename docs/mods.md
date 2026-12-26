---
title: Mods
nav_order: 6.478
---

# Mods in the 64-bit game
{: .no_toc }

`Summoner-x64.exe` can use mods: folders with changed tables, scripts, conversations, textures, sounds, music, levels or movies (since 2026-12-26). **A mod never changes
a file of the game.** Switch it off, or take its folder away, and the original is back. `Sum.exe` and the C++ builds do not know mods.

1. TOC
{:toc}

## Using mods

1. Put the mod's folder into a folder `mods` beside the exe, for example `mods\Red Streets`.
2. In the settings (`F10`), page Extras, turn on "Use mods". A page Mods appears: turn the mod on there, and start the game anew when it asks for it.
3. When two mods change the same file, the lower one in the list wins. The page says which files that concerns.

- A mod that cannot be used is left out, and the page says why. If a start with mods does not reach the menu, the next start leaves them out. `-nomods` on the command line leaves them out once.
- A mod holds data only. The game never runs a program from a mod's folder, and never looks outside it.
- **Saves:** a save made with a mod loads without it. What the game does not know then is missing (items, a character), and it tells you what; it is gone for good only when you save over that save.
  A save made with other story flags, or in a level the game does not have, is refused.

## Making a mod with the script editor

The game's own [script editor](sum-exe/script-editor.md#in-the-64-bit-game) can save a level's script, creatures, items and ambient sounds straight into a mod: in its Save window choose "Change", then a new
mod or one you have. It makes the folder, and offers to turn the mod on from the next start. Only this needs no other tool; for everything else see below.

## Making a mod by hand

1. In the game's folder make a folder `mods`, and in it one for your mod, for example `mods\Red Streets`.
2. Get the files you want to change out of the game's archives: `node tools/vpp.mjs extract tables.vpp "items.tbl" --out somewhere`.
   Texts, prices, items, scripts and conversations are in `tables.vpp`, a town's pictures in `levelt.vpp`, sounds in `sounds.vpp`, music in `music.vpp`.
3. Change a copy, **keep its name**, and put it into your mod's folder. Folders inside are up to you: only the file's name counts. Movies (`.bik`) work the same way.
4. If you like, write a `mod.txt` beside it with Notepad:

       name = Red Streets
       author = Your name
       version = 1.0
       text = The streets of Lenele in red.

5. Turn on "Use mods" on the settings page Extras, then your mod on the page Mods, save, and start the game anew after every change. The same by hand in `summonerfix.ini`:

       [Mods]
       Enabled=1
       Active=Red Streets|Another Mod

   The later mod wins when two change the same file.
6. If something is missing, read `mods\last-start.txt`. If the game does not start any more, start it again: it leaves the mods out. Or start it with `-nomods`.

Good to know:
- Two mods that change the same table do not mix: the later one's whole file counts.
- For a new item take the place of one that single player never uses (such as "Tome of Masad" in `items.tbl`), in every language's part of the file, and give it its
  name in `item_names.tbl` at the same number. An item's name stands in other tables too: change it everywhere, or the game can crash.
- A new character in a level script needs a start position of its own. The original gives a second character with the same `$Start position` to the one who stands there
  already, and the new one never appears. Add a new entry under `$Navpoints` (copy one, change name and place) and name it as the start position.
- New flags in `events.tbl` go to the end of a level's list, never in between, and saves from before may be refused.
- Many files are handier in one archive: `node tools/mods-test.mjs pack my.vpp file1 file2 ...`.
- Give away only what you made yourself: the game's own files belong to its owners.

## Limits

- The game has room for no more items than it has (521), so a mod can replace items but not add any.
- A file that can be read but is wrong inside can still crash the game when its level loads.
- Not tried: a level under a new name; other languages than English.

**Observed** in the running game, 2026-12-26: a mod for each kind of file, two mods in both orders, eleven broken ones and a missing folder, saves with and without their mod. How it works inside:
[src/rust/notes/r20-mods.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/r20-mods.md).
