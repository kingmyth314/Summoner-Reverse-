# Round 20, lane mods (2026-12-26)

Mods are folders in `mods\` beside the exe, with loose data files, `.vpp` archives or both. Off until the player turns them on. Code:
`src/rust/pathfinding/src/mods.rs` and `mods/`; the hook is `mod_find` in `vfile.rs`. Everything below was **Observed** on 2026-12-26 unless tagged otherwise.

## How the game opens files (step 0)

All reads but two end in `File::find` (`vfile.rs`). It takes, in this order: an absolute name from the disk; a loose file in the search path asked for, or in
every search path whose endings fit; a loose file in the game's folder; the archives, by bare name through one hash table (the first archive added wins: tables,
summoner, chars, items, effects, music, sounds, cutscene, levelm, levele, levelt). A loose file therefore comes before an archive.

| Files | Opened by | Passes the search paths | A mod reaches it |
|---|---|---|---|
| tables, scripts, conversations, texts (`.tbl`, `.csc`) | `TextFile::Open` -> `File::open` | no | yes |
| pictures, fonts (`.tga`, `.vbm`, `.m2v`, `.vf`) | `bitmaps`, `gr2d` -> `File::open` | no | yes |
| models, animations, effects (`.v3d`, `.mvf`, `.vim`, `.svf`, `.vfx`, `.rfx`, `.vaf`) | `FileReader` / `File::open` | no | yes |
| level geometry and paths (`.s3d`, `.vis`, `.pfg`, `.arr`, `.lcf`, `.lkf`) | `level_load`, `path_assets` -> `File::open` | no | yes |
| sounds and music (`.wav`) | `sound_lib`: `File::find`, then Windows' `mmioOpen` on the path, or on the archive with an offset | half | yes |
| movies (`.bik`) | `file_make_path(path_movies)`, then opened directly | **yes** | loose only (own hook) |
| a level's reverb (`.eax`) | a loose file directly, then `File::open` in the archives | **yes** | yes (own hook; **not run**) |
| the interface at double size (`features/hires.rs`) | the packed copy on purpose | **yes** | no, on purpose |
| lists of files (developer level list, the script editor's lists) | `FindFirstFile` in the loose folders; packed scripts from the archive tables | **yes** | no: the lists do not show a mod's files, opening one by name works |
| saves, `summoner.cfg`, `.plr` | `File::open` with their own paths | no | never: their endings are not on the list of mod files |

`file_blast_into_buffer` and `packfile_read_whole_file` have no caller. Decision: hook in below the search paths, by bare name, for reads only. That needs none of
the 512 search paths or the 16 archive slots, and gives one simple rule. Files opened for writing, deleted or renamed look at the disk alone and never touch a mod.

## Rules

- `[Mods] Enabled=0|1` in `summonerfix.ini` (default 0) is the one switch; settings page Extras, "Use mods". `Active=A|B` names the folders in their order.
  `-nomods` on the command line leaves them out once. With no active mod nothing is read and `File::find` is the old one.
- The later mod wins, loose or packed. Inside one mod: a loose file, then its archives, the last in the alphabet first. Any mod wins over the game, also over the
  game's loose files.
- Names: letters, digits, space and `_ - . ( ) ' & , !`, no device names, 59 letters for a file, 40 for a folder. Endings: a fixed list of data files. Programs, saves
  and settings are never opened. Names in an archive never become paths. Links and junctions leave the mod out. Paths over 250 letters too (the game's buffers).
- An archive is checked as a whole (header, length, every name, every size). Any fault leaves the whole mod out with a sentence that says why.
- `mods\last-start.txt` (only with `Enabled=1`) says what became of each mod, and which files more than one of them has.
- `mods\starting.txt` exists while the game starts with mods. If a start does not reach the menu, the next one leaves the same, unchanged mods out and says so.
- `[Debug] OpenTrace=FILE` (new) logs every file looked for and opened, in order.
- Copies without a limit that a mod's table could have reached are bounded: `file_add_path`, `File::find`, the last extension, `TextFile::Open`; and a save buffer
  that the tables outgrow ends with a message instead of writing past its end. These bounds were **not run** with a mod made for them.

## Interface for a page and the script editor

`mods::Shelf::of_game()` (works without the game running): `list()` (folder, `Info` with name, author, version, text; on, fault, notes, number of files), `enabled`,
`enable`, `active`, `set_on`, `move_by(folder, places)`, `conflicts()`, `create(folder, &Info)`, `place(folder, file)` (the path where a program may write that file of the
mod). `mods::game`: `running()`, `why_none()`, `restart_needed(&shelf)`, `owner_of(file)`, `reread()` after a file was written into a running mod.
`create` and `place` have unit tests; `reread`, `owner_of` and `restart_needed` have no caller yet and were **not run**.

The script editor does not know mods yet: when a running mod has the script that is open, Save writes into the game's `data\` as before, and the mod's file still
wins, so the change is not seen (**Inferred** from the code, not run). It cannot change a mod's file. Its next version should save through `place` and `reread`.

## Saves

The game loaded a save only when all 13 part sizes and the item list were its own. `items.tbl` is full (521 of 521), so a mod can replace or remove items, not add any.
`mods/saves.rs` matches a save's items by name when the lists differ; with the same list nothing changes, and the file is never changed by loading.
This works with mods off too: it has to, for a save made with one. It only concerns saves that the game refused before.

| The save names | Then |
|---|---|
| changed values, texts, pictures, sounds | no difference to the save |
| an item the game does not know, carried | left out, the rest loads (base exe: back to the main menu) |
| such an item, worn | the slot is empty; a weapon becomes the member's first weapon (the loader never empties that slot) |
| such an item, in a container on the ground | left out (unit-tested map, **not run** in the game) |
| items at other places of the list | found by name |
| a character the level does not have | passed over, with their group; one the save lacks stands as in a new level |
| a level or level script the game does not have | the save is refused (**Inferred** from the code) |
| other events, conversation topics or map labels (their parts have other sizes) | the save is refused (**Inferred** from the code) |

What a save loses this way is gone once the player saves again without the mod.

## Tests

`tools/mods-test.mjs all --game DIR` makes 12 good and 12 broken mods from a test folder's own files. In the game (OpenGL, `repro-run`, Lenele):

- a table (shop prices times ten, a purchase refused), a level script (Joseph arrives 1.5 to the side), pictures (red streets), a sound, music, a level file, a movie
  (`MovieTrace`: 175 pictures instead of 416), texts; loose and packed;
- two mods with the same `strings.tbl` in both orders: the later one's words, also when it is the packed one;
- 11 broken mods and a missing folder together with a good one: each left out with its reason, the good one works, the game's course is identical to no mods;
- a sound with a path of about 200 letters; `Enabled=0`; `-nomods`; a table of nonsense (the start stops, the next one runs without mods and says why);
- mods off against the base: OpenTrace, state, file, picture and OpenGL traces identical in `writer-files-save-reload`, `shop-walkup` and `undead-rider`;
- saves with and without: item new, worn, removed; a character missing.
- Unit tests: names, archives with 200,000 random damages, `mod.txt`, order, conflicts, a real folder with links and locked files, the save's parts. Five planted
  faults (size check, order, links, worn items, a backslash in names) made eight tests fail and were taken out.

Not run: Vulkan with mods; a new level under a new name; a mod's `.eax`; a mod with tens of thousands of files; the editor with a running mod.

Limits: a file that is a valid file but wrong inside goes to the game's own readers, which trust it. At the start the guard catches that; later (a level's file) the game
can stop with its error box or crash. Seen: `items.tbl` with "Sword of Spirits" renamed, while other tables still name it, crashed the loading of a level.
A new character put into `lenele1d_v2_script.tbl` did not appear; why was not looked into.

## Making a mod

1. In the game's folder make a folder `mods`, and in it one for your mod, for example `mods\Red Streets`.
2. Get the files you want to change out of the game's archives: `node tools/vpp.mjs extract tables.vpp "items.tbl" --out somewhere`.
   Texts, prices, items, scripts and conversations are in `tables.vpp`, a town's pictures in `levelt.vpp`, sounds in `sounds.vpp`, music in `music.vpp`.
3. Change a copy, **keep its name**, and put it into your mod's folder. Folders inside are up to you: only the file's name counts. Movies (`.bik`) work the same way.
4. If you like, write a `mod.txt` beside it with Notepad:

       name = Red Streets
       author = Your name
       version = 1.0
       text = The streets of Lenele in red.

5. Turn it on in `summonerfix.ini`, and start the game anew after every change:

       [Mods]
       Enabled=1
       Active=Red Streets|Another Mod

   The later mod wins when two change the same file.
6. If something is missing, read `mods\last-start.txt`. If the game does not start any more, start it again: it leaves the mods out. Or start it with `-nomods`.

Good to know:
- Two mods that change the same table do not mix: the later one's whole file counts.
- For a new item take the place of one that single player never uses (such as "Tome of Masad" in `items.tbl`), in every language's part of the file, and give it its
  name in `item_names.tbl` at the same number. An item's name stands in other tables too: change it everywhere, or the game can crash.
- Many files are handier in one archive: `node tools/mods-test.mjs pack my.vpp file1 file2 ...`.
- Give away only what you made yourself: the game's own files belong to its owners.
