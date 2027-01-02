---
title: Analysis tools
nav_order: 3
---

# Analysis tools

Helper scripts live in the repository's `tools/` folder.

## `tools/rea-daemon.mjs`

A long-lived REA MCP session with no client-side timeout. **This is the required route for
`Sum.exe` inside the Claude desktop app**, which cuts off MCP calls at about 60 s no matter
what the timeout settings say (see [Tooling setup](setup.md#timeouts-on-large-binaries)).
It is also handy for scripted batches of queries.

- Spawns `rea mcp` from the global npm install.
- Watches a queue folder (default `.rea-queue/` in the repository root).
- For each `<id>.req.json` file containing `{"name": "<tool>", "arguments": {...}}`, it
  sends one `tools/call` and writes `<id>.res.json` with `isError`, `elapsedMs` and the
  result text.
- Processes one request at a time, so all calls share one Ghidra analysis.

```bash
node tools/rea-daemon.mjs
```

## `tools/rea-query.ps1`

Submits one or more calls to the daemon and prints the results with REA's repeated
boilerplate removed: evidence ID, result and any non-generic limitations.

```powershell
.\tools\rea-query.ps1 -Calls '[{"name":"open_binary","arguments":{"path":"C:\\...\\Summoner\\Sum.exe","provider_id":"ghidra"}},{"name":"procedure_pseudo_code","arguments":{"procedure":"0x501510"}}]'
```

| Parameter | Default | Meaning |
|---|---|---|
| `-Calls` | (required) | JSON array of `{name, arguments}` objects |
| `-Max` | 6000 | Maximum characters printed per result; the full result stays in the queue folder |
| `-TimeoutSec` | 900 | Overall wait limit |
| `-Queue` | `.rea-queue` | Queue folder, relative to the repository root |

## Typical session

1. Start the daemon in a background terminal.
2. Send `open_binary` for `Summoner\Sum.exe` with `provider_id: "ghidra"`.
3. The first analysis query takes about 100 s; after that, queries take about 1 s.
4. Send `close_binary` when finished, then stop the daemon.

## `tools/start-x32dbg.ps1`

Starts x32dbg, if it is not already running, and waits until its MCP server listens on
`127.0.0.1:9095`. With `-Game`, it also loads `Summoner\Sum.exe` into the debugger. See
[Live debugging](setup.md#live-debugging-x64dbg--mcp).

## `tools/build-summonerfix.ps1` and `tools/test-run.ps1`

Build SummonerFix (`-Install` copies it next to Sum.exe), and start the game for a timed
test with screenshots, dialog text and the SummonerFix log. See [SummonerFix](summonerfix/index.md).

## `tools/docs-check.mjs`

`node tools/docs-check.mjs` checks the documentation before a push (2026-10-26): every page in `docs/` has front
matter with a `title` and a `nav_order` ([Documentation standard](contributing.md)), and every relative link in
`docs/`, `README.md` and `AGENTS.md` points at a file that exists and, with `#fragment`, at a heading of that page
under both GitHub's and kramdown's rules for heading ids. The two differ for headings that start with a digit or
contain underscores (function names such as `FUN_00501510`): such a heading is linked through an explicit
`<a name="..."></a>` on the line before it. External links are not fetched. Exit code 1 when a problem is found.

## `tools/testsaves/testsaves.mjs` (the test saves)

Added 2026-11-03. Makes the saves in `testsaves/` (see its README): one save just before each fight of the boss list,
from a new game, in agent mode, with the original `Sum.exe` and SummonerFix in a test folder (`SUMMONER_GAME`).
`base` saves a new game; `build ID|all` loads it, sets the recipe's story flags (`flagl`), changes level (`level`),
skips the cutscenes, raises Joseph and adds the other heroes (`xpto`, `join`), places the party outside the fight's
trigger and saves (`savenow`); `finish` writes `testsaves/ID.sav` with `savedit`: the tier's gear (`--equip`), healing
and AP items, summoning rings, gold, the flags and a description; `verify` loads each save, starts the fight as a
tester would, fights 25 s and compares the party's HP. The recipes are `tools/testsaves/recipes.json`.
`gear FILE TIER` (2026-11-06) puts a tier's kit on an existing save in place, for the play-through set: each party
member's gear, the healing items and gold up to the kit's, and on Joseph the two newest summoning rings the party
carries (moved out of the inventory). Since the same day `finish` takes the party from the save, not the recipe
(heroes who join in the level, such as Rosalind and Jekhar in 12, had kept their starting gear).
`place FILE LAYER '{"Joseph":[x,y,z],...}' [--hold LEVEL:FLAG]` (2026-11-10; the procedure used by hand for the
repaired fight saves since 2026-11-08) moves the party of an existing save and rewrites it in place. It makes the
party immortal before the load, sends the leader to Joseph's spot with `posgoto`, and clicks at his feet to cancel
a move goal kept from before the teleport. It then writes every member's position and layer onto its spot and
clears its stuck-move field, selects Joseph again with a click on his portrait (the click at the feet selects
whoever is under the cursor, and the selected member is saved: party state bits 7-9), and saves at once with
`savenow`, with the description kept. `--hold` sets a story flag in memory before the party is placed and clears it
in the file: a party put inside a trigger is saved before the intro can fire, and loading the save plays it
(save 15). Original `Sum.exe` only (32-bit structure offsets). **Observed** 2026-11-10: a copy of save 18 placed
on its own spot came back with the same party state, positions and description; `savinfo` showed only the level
time and AP changed.

Lessons from building them (**Observed** 2026-11-03):
- a boss's intro cutscene sends its "go" once: when the intro played during the build, the boss in the save waited
  for a "go" that never came. The build therefore never lets an intro play: the party stands outside the trigger
  (for Luminar and Pijian, outside the 20 and 15 units of their proximity intros), and for a fight whose intro
  plays on arrival (Titus) the intro flag is set before arriving and cleared in the finished save;
- fights started by a conversation choice (Lord Korel, Zane, Azha the Archlich) need that conversation, and Korel
  stayed hidden even with `unhide_korel` set; they belong to the play-through set (**correction, 2026-11-08:**
  saves 05, 06 and 13 now exist, made from play-through saves: `testsaves/README.md`);
- `join` crashes in masad; the heroes join after the first level change;
- skipping Titus's intro with Esc right after loading left him at his start point for good; letting it play, he
  fought. The check therefore lets every cutscene play (up to 70 s) before pressing Esc. Why the skip loses the
  intro's end handler there is not known (the riders' intros skipped with Esc did start their fights).

Results of `verify all` on 2026-11-03 (19 saves, the original `Sum.exe` with SummonerFix): the party took damage
within 35 s in 15; the Undead Rider killed the party (Game Over); Titus and Luminar were in combat with no damage
yet; the quest Fire Salamanka is passive. Details in `testsaves/README.md`.

## `tools/testsaves/sidequests.mjs` (side quests played)

Added 2026-11-09. Plays the game's side quests in agent mode, one fresh load of a play-through save each, and reports
what each conversation did to the journal, the inventory, gold and Joseph's experience. Results and the findings are
on [Side quests](sum-exe/side-quests.md).
- `list`: the side quests of `events.tbl`, each with the characters whose dialogue opens it (`+Unhide Quest`) and
  closes it (`+Hide Quest`), from every `*_dlg.tbl` of `tables.vpp` except `Miniquests_dlg.tbl` (a developer copy
  whose rewards are all 999 XP).
- `run [ID ...]`: the specs of `tools/testsaves/sidequests.json`. A spec names a play-through save, an optional
  `exitto`, and steps: talk to a character until a target topic (the shortest path through the character's topics,
  `+Add Topic` / `+Add Initial Topic` / `+Unhide` edges, read from the dialogue table), `give` items
  (`party_inventory_add_by_name`, `0x46bb00`), `identify` them, `kill` a script character, `exitto`, `follow` an escort (stand 2 units behind the character
  every 3 s until a level flag is set; once she stands still, kill the characters she sent in), or any agent
  command. After each talk it saves (`savenow`) and compares the save with the one before (`savinfo`).
- Shortcuts, each reported in the results: an item a quest sends the player to find is given; when a target topic
  cannot be reached, the event flags (`+Unhide by event`, set with `flagl`) and items (`+Unhide by item`) that unlock
  it or a topic on the way are supplied and the talk tried once more; a quest item flagged "not identified" is marked
  identified (bit 0 of `item_types[i].flags`, `+0x5c`; the agent's `identify` where the exe has it, as the 64-bit
  build needs), as the Lore skill would. The party is immortal throughout.
- Lessons (**Observed** 2026-11-08/09): after "Farewell" `dlg` still reports mode 3, with state 0; a topic list of
  eight or more entries needs scrolling, which the driver does not do (the statue's five parts were therefore handed
  over one at a time); a character with one topic plays it at once, with no list; `talkto` matches names by prefix,
  and names keep their `#suffix`, so `Monk#heretic` reaches the heretic monk and `Torvel` may reach `Torvel#part2`;
  `callt` and `callstr` read hexadecimal arguments only with `0x`.

## `tools/check.mjs` and CI

Added 2026-11-03. `node tools/check.mjs [--sweep|--no-sweep] [--quick]` runs the invariants of
[AGENTS.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/AGENTS.md) that need no game: `docs-check`, `node --check` on every tool, a
parse of every `.ps1`, a search of the tracked files for user-folder paths, and the byte-match sweep when
`src/decomp`'s game, engine or header source differs from `origin/main` (`--sweep` forces it; it needs `VC6_DIR`).
It also cross-checks the setting names that tie the parts together:
- every `// FIXED_BUILD: <id> <Key>` / `// EXPERIMENTAL_BUILD: <id> <Key>` marker names a setting some code reads; a key
  that resembles one (`reverb` for `LevelReverb`, the slip of 2026-11-01) is an error, one that resembles none is a fix
  with no switch, listed (three: `ResolutionDefault`, `CustomResolution`, `MoviesOpenGL`);
- SummonerFix's `FixOn` keys (and, since 2026-11-10, its opt-in `FixOptIn` keys, which the source builds read through
  `exp_fix_opt_in`) and the config app's fix list are the same set;
- every key SummonerFix stands down for (`RebuiltFixInSource`) has a marker;
- every key the config app writes is read by SummonerFix or the game;
- every non-debug key read is in `src/summonerfix/summonerfix.ini` (a warning).

Exit 1 on an error. **Observed** 2026-11-03: its first run found `[Fixes] SummonStashNoMove` (C317) missing from
`summonerfix.ini` (added); with the level reverb's marker set back to `K261 reverb` it reports "did it mean
LevelReverb?".

**CI** (`.github/workflows/ci.yml`, GitHub Actions, Windows): on every push to `main` and every pull request it
downloads llvm-mingw 20260908, runs `check.mjs --no-sweep`, builds SummonerFix with its config app and the save
editor (built only: its tests need the game's tables and saves), builds the Rust game and runs its unit tests (since 2026-12-24), and builds the fixed and experimental 64-bit C++ exes, failing unless
link-build reports `0 failed; unresolved 0; multiply defined 0`. The 64-bit build needs no VC6 since 2026-11-03
(`VC6_DIR` is only required for the other builds), so it runs there without FFmpeg or the Vulkan SDK (movies skipped,
OpenGL only). No VC6, no game files and no secrets are involved, and nothing it builds is uploaded.

## `tools/symbols.mjs`

Works with the symbol file `symbols/sum.symbols` (format described in its header).

| Command | What it does |
|---|---|
| `check` | Validates format, duplicates and sort order |
| `apply-x32dbg` | Labels every symbol in x32dbg (Sum.exe must be loaded; see `start-x32dbg.ps1 -Game`) |
| `apply-rea` | Not possible: REA's Windows Ghidra provider is read-only. Use `tools/decomp.mjs` |
| `fetch-functions` | Saves Ghidra's function list to `symbols/ghidra-functions.tsv` |
| `progress` | Named and unnamed functions per 64 KB of `.text` |

## `tools/tu-map.mjs`

Builds the [Source-file map](sum-exe/source-map.md) by scanning `.text` for references to the
source-path strings. No Ghidra needed. `--md <path>` also writes the Markdown table.

## `tools/lib/rea-queue.mjs`

Node client for the REA daemon queue (`reaCall(name, args)`), used by `symbols.mjs`. It avoids
the PowerShell argument-quoting problems of `rea-query.ps1`. Pass Windows paths with
backslashes: a forward-slash path is accepted by `open_binary` but doesn't bind the session.

## Other files in `tools/lib/`

| File | Used by |
|---|---|
| `tools/lib/savedata.mjs` | reads and writes saves for `savinfo.mjs` and `savedit.mjs` |
| `tools/lib/pictures.mjs` | reads captures, counts differing pixels and writes PNGs for `picture-pairs.mjs` |
| `tools/lib/vc6obj.mjs` | reads VC6 object files and listings for `vc6-compare.mjs` and `hybrid-build.mjs` |

## `tools/decomp.mjs`

Decompiles functions through the REA daemon and substitutes names from `symbols/`. That covers
functions, globals and fields of known structures (`DAT_025d8d34` becomes
`gr_screen.max_w`). It also lists the unnamed functions each one calls.

```bash
node tools/decomp.mjs FrameDone 0x5328d0
node tools/decomp.mjs --asm timer_get
node tools/decomp.mjs --callees GameTick
```

## `tools/rea-open.mjs`

Opens `Summoner\Sum.exe` in the running REA daemon session (with the backslash path it needs).
The first analysis query afterwards takes about 100 s.

## `tools/vpp.mjs`

Lists or extracts `.vpp` packfiles, using the format worked out in
[Packfiles](sum-exe/vsdk-packfile.md).

```
node tools/vpp.mjs list Summoner/tables.vpp [filter]
node tools/vpp.mjs extract Summoner/tables.vpp "*.tbl" [--out <dir>]
```

The filter is a case-insensitive substring, or a glob with `*` and `?`. Files are extracted
to `extracted/<packfile>/` by default. That folder is git-ignored: **extracted game data must
never be committed**.

Other tools:
- `tools/console-commands.mjs`, `tools/console-vars.mjs`, `tools/make-console-page.mjs`:
  the [console command](sum-exe/console.md) tables.
- `tools/name-from-strings.mjs`: functions that reference given strings.

## `tools/strings-tu.mjs`

Places game functions in their original source files. It uses the `// file.cpp` sections of
`strings.tbl`: any function that reads `localize_strings[id]` belongs to the file that owns
that id. Extract `strings.tbl` first with `tools/vpp.mjs`.

```
node tools/strings-tu.mjs            # function -> file(s)
node tools/strings-tu.mjs --md       # address ranges per file (used in the source map)
node tools/strings-tu.mjs --symbols  # unnamed functions as I-confidence stubs
```

## `tools/disasm.mjs`

Linear disassembly through REA's `inspect_native_instruction`. Use it for code Ghidra did not
turn into a function (game-state handlers, console callbacks), where `tools/decomp.mjs`
fails. It stops at the first `ret` past any forward branch. Call targets are labelled with
symbol names, and immediates that point at strings are printed.

```
node tools/disasm.mjs 0x431c60 [max_instructions]
```

REA makes one call per instruction, so a large function takes minutes. Prefer `tools/asm.mjs`.

## `tools/asm.mjs`

Fast local disassembly with `llvm-objdump`, which comes with LLVM-MinGW (already needed for the
SummonerFix build). The whole of Sum.exe takes about 2 seconds. The listing is cached in
`build/sum.asm` (git-ignored) and rebuilt when Sum.exe changes. Output is annotated with names from
`symbols/sum.symbols` and with the strings that immediates point at.

```
node tools/asm.mjs fn <addr|name> [max_lines]   # one function, up to the next known function start
node tools/asm.mjs grep <regex> [max]           # matching instructions in game code, with the containing function
node tools/asm.mjs callers <addr|name>          # call sites of a function
node tools/asm.mjs strings <lo> <hi> [--unnamed] # strings each function references (finds names quickly)
```

References to `localize_strings[id]` are shown as `L<id> "text"` when `extracted/tables/strings.tbl` has
been extracted (`node tools/vpp.mjs extract Summoner/tables.vpp strings.tbl`).

Limitation: llvm-objdump disassembles linearly, so right after a jump table embedded in the code it can be out of step
for a few instructions (seen just before `0x500990`). If a listing looks wrong there, check it against `tools/disasm.mjs`
or Ghidra.

For example, `node tools/asm.mjs grep "\+ 0x5f8\]"` lists every access to a character's current HP.

## `tools/vc6-compare.mjs`

Compiles a `src/decomp` unit with Visual C++ 6.0 and compares each function that has a `// 0xADDR` comment with
Sum.exe's bytes at that address. Relocated fields (call / jmp targets, absolute addresses) are masked, using the
relocations of the `.obj`; the `/FAsc` listing gives the demangled names and the instruction text. Object and
listing go to a temporary folder outside the repository. It needs `VC6_DIR`, the `VC98` folder of an extracted
VC6 Professional or Enterprise (Standard Edition has no optimiser) with **Service Pack 5's compiler files** in `BIN`
(Sum.exe's build, `c2.dll` 12.00.8966; see [Decompilation plan](decomp-plan.md), "Build 8966 is Visual Studio 6.0
Service Pack 5", for which files and how to get them without installing). With the release build (8168) the
results differ in register choice and branch layout. It runs from PowerShell or cmd (Git Bash rewrites
`/switches`). `DECOMP_INCLUDE` points it at another header tree (a merge stage) instead of `src/decomp/include`, and
`VC6_FLAGS_FILE` at that tree's flags file instead of `src/decomp/vc6-flags.txt`.
Without `--flags`, each file is compiled with its line in `src/decomp/vc6-flags.txt` (game units `/O2 /GX /MT` by
default; the vsdk library `/Ox /Ow /GX /MT`, some with `/Ob0`, D7502; `/Od /Ob1 /GX /MT` for the unoptimised unit),
otherwise `/O2 /GX /MT`.

```powershell
$env:VC6_DIR = 'C:\path\to\VC98'
node tools/vc6-compare.mjs src/decomp/vsdk/frametime.cpp                     # default flags /O2 /MT
node tools/vc6-compare.mjs src/decomp/vsdk/matrix.cpp --flags "/O2 /Ob0 /MT"  # a unit built without inlining
node tools/vc6-compare.mjs src/decomp/game/objects.cpp --flags "/Od /Ob1 /GX /MT" --json
```

| Option | Meaning |
|---|---|
| `--flags "<cl flags>"` | compiler flags (default `/O2 /MT`; Sum.exe links the multithreaded CRT, DECISIONS.md D4904) |
| `--json` | one JSON record per file and function instead of the table |
| `--keep` | keep the temporary folder (printed) with the `.obj` and `.cod` |
| `-v` | also list relocation targets that differ from the expected address, and other notes |
| `--score` | for each function that differs, its distance from a match: the instructions outside the longest common subsequence of ours and the original's, relocations and branch displacements masked (what `vc6-nearmiss.mjs` ranks by) |
| `--align ADDR` | (implies `--score`) the function at ADDR (hex) as an aligned listing of ours and the original's, one row per instruction: `=` same bytes, `~` a pair with the same mnemonic and different bytes, `-` only ours, `+` only the original's. Shows where the differences sit, which `vc6-side.mjs` (row by row, no alignment) does not once one side has an extra instruction |

Per function it prints `match`, `differs` (the first differing offset, both sizes and instruction counts, and the
two instructions at that offset) or `not found` (no compiled function of that name: inlined, or the comment is not
on a definition), then a summary line. The k-th definition of a name in the source is paired with the k-th compiled
function of that name. A function is a match when its bytes equal the original's up to its length and the
original has only padding (nop / int3) before the next known function start.

Relocation targets (calls, global addresses, constants) are checked too (2026-10-17, DECISIONS.md D9100): each is
resolved through the file's own markers, every function marker and global with an address comment in the tree,
`symbols/sum.symbols`, labels of the same function, or, for constants, the bytes at the original's target. With
`--strict` (or `VC6_STRICT=1`, which `vc6-sweep.mjs` passes on) a function whose bytes match but whose target is
wrong counts as `target`, not `match`; other overloads of the same name, byte-identical folded functions and `jmp`
thunks are accepted. The summary counts checked and unchecked targets (`-v` lists the unchecked ones).
`tools/vc6-targets.mjs <sweep list>` lists every wrong target of a strict sweep. Strict mode is the standard since
2026-10-17: `src/decomp/vc6-matches.txt` holds strict results. The original's instruction counts come from `build/sum.asm`
(`tools/asm.mjs`'s cache; run that once first).

With `--score`, a function with an exception frame (`/GX` and a local with a destructor) is scored only up to its
own end: VC6 puts the unwind funclets in `text$x`, after all the functions, and the listing gives them offsets that
start again from the function's own. Our side is cut at the first instruction whose offset goes backwards
(2026-10-22; before that the funclets counted as extra instructions: `cutscene_script_load` 32, now 25,
`editor_dialog_show` 137, now 71). The ranking of round 5 and earlier overrated such functions.

Two pitfalls: a helper function placed between a `// 0xADDR` comment and the function it names takes the marker,
so the named function is reported `not found` (keep the comment directly above its definition); and the k-th
definition of a name pairs with the k-th compiled function of that name, so overloads have to stay in source order.

## Byte-matching workflow tools

Added 2026-10-17 (they were scratch scripts during the 2026-10-16 rounds). The source-side techniques the rounds found
are on [Matching devices](matching-devices.md). All need `VC6_DIR` set to the Service
Pack 5 `VC98` folder ([Setup](setup.md)) and run from PowerShell or cmd.

| Tool | What it does |
|---|---|
| `tools/vc6-sweep.mjs [--root DIR] [--out FILE] [--only REGEX] [--jobs N] [--check LIST]` | Runs `vc6-compare.mjs` on every unit of a tree (the repo's `src/decomp` by default, or a merge stage / worker copy with its own `include/` and `vc6-flags.txt`) and writes `<file> <address> <match\|differs\|not_found>` lines. `--check src/decomp/vc6-matches.txt` lists every address that matched there and no longer does, and exits 1 if there is one: the "no match lost" check before every commit. |
| `src/decomp/vc6-matches.txt` | The committed per-address result of the last full strict sweep (2026-11-10: 5,618 of 5,926 match, call and data targets included). Regenerate with `--out src/decomp/vc6-matches.txt` after a strict sweep that `--check` passed. |
| `tools/decomp-confidence.mjs [list] [--apply]` | Sets the `Confidence:` marker of every compared function from the sweep list: match -> `exact`, an `exact` that differs -> `likely`. Without `--apply` it lists the changes. Run after each committed sweep. |
| `tools/decomp-uncompared.mjs <list> [--list]` | Written functions (a sum.symbols address in a `// 0xADDR` comment) that the sweep never compared, by reason: inside another marker's comment block (mostly compiler-generated initialisers and destructors of globals), a note, or not a definition. |
| `tools/vc6-targets.mjs <sweep list>` | For a strict sweep list, every function marked `target` and which reference is wrong (symbol, the address or bytes ours expects, what Sum.exe has). |
| `tools/vc6-side.mjs <listing.cod> <name> <address>` | One function's VC6 output next to Sum.exe's disassembly, differing mnemonics marked `*`. The listing comes from `vc6-compare.mjs --keep` (or `--json`'s `tmp`). |
| `tools/vc6-try.mjs [--root DIR] <file> <address> <variants.json> [--side NAME]` | Tries source variants (`[{"name", "from", "to"}]`, exact text replacements) one at a time and reports whether the function then matches and the file's match count; the file is always restored. `--side` prints each failing variant's first differing lines; NAME is a substring of the mangled name and the first `PROC` containing it wins, so for a member or an overloaded name pass the mangled form (`?draw@dialogue_box@@`), or a bare `draw` may show another class's function. |
| `tools/vc6-nearmiss.mjs [--root DIR] [--only REGEX] [--jobs N] [--top N] [--max D] [--out FILE]` | Ranks every function that still differs by its distance from a match (`vc6-compare.mjs --score`: the instructions outside the longest common subsequence of ours and the original's, relocations and branch displacements masked; 0 means only branch distances differ). The closest ones are where a byte-match round starts. The whole tree takes under a minute with `--jobs 8`. |
| `tools/vc6-localhash.mjs [--probe] name...` | The frame order VC6 gives the locals of an unoptimised (`/Od`, `#pragma optimize` off) function: by a hash of their names, not their declaration order (DECISIONS.md D6101, D23500, D25200). Prints the predicted order, highest address first, with each name's bucket; `--probe` also compiles the names as int locals and prints VC6's order. A wrong slot order in such a function is fixed by renaming locals. |
| `tools/texture-upscale.mjs --game DIR --out DIR --esrgan EXE [--model M] [--only F] [--vpp LIST] [--limit N]` | Builds a loose-file texture pack from the player's own install with Real-ESRGAN: 4x up to 256 pixels, 2x up to 512, alpha and the green colour key handled separately, new mip chains, the VBM textures (16-bit, frame by frame) and the fonts (`<font>-hires.tga`, used by the experimental build), files placed where the game reads them ([Texture upscaling](future/texture-upscale.md)). The output is derived from the game's art: never commit it. |
| `tools/texture-pack-original.mjs --game DIR --pack DIR --out DIR [--list]` | From a full texture pack, the pack the original game can use (hard links): without the interface art of `summoner.vpp`, the tables' icon and automap images, 2D cutscene stills and the experimental build's fonts ([Texture upscaling](future/texture-upscale.md#the-pack-for-the-original-game-2026-10-25)). |
| `tools/vc6-flagsweep.mjs <root> <out.json> [dir]` | Compiles every unit of `dir` (default `vsdk`) with its flags, with `/O2` -> `/Ox /Ow` and with `/Ow` added, and records each match set. A unit switches only when the new set contains every old match (DECISIONS.md D7502). |
| `tools/decomp-merge.mjs <worker> <base> <stage>` | Three-way merge of a worker's copy of `src/decomp` into a stage: takes, merges (`git merge-file`) or adds each changed file; DECISIONS.md conflicts keep both appended blocks; other conflicts are listed (exit 1). |
| `tools/decomp-sigcheck.mjs [src/decomp]` | Free functions whose header declaration and definition differ in parameters (a silent overload). One known, accepted: `charinfo_load_move_anim`. |

The round workflow (2026-10-16): snapshot the tree for each worker, let it work in its own copy, merge it into a
stage with `decomp-merge.mjs` against its snapshot, compile everything with mingw
(`i686-w64-mingw32-g++ -fsyntax-only -std=c++98 -w -Iinclude`), run `decomp-sigcheck.mjs`, check for duplicate
`// 0xADDR` markers, run `vc6-sweep.mjs --root <stage> --check src/decomp/vc6-matches.txt` with `VC6_STRICT=1`, then copy the stage
into `src/decomp`, rewrite `vc6-matches.txt`, run `decomp-confidence.mjs --apply` and `decomp-progress.mjs`, and commit.

## `tools/link-build.mjs` (the standalone rebuilt exe)

Added 2026-10-19. Compiles every unit of `src/decomp` with its VC6 flags (`vc6-flags.txt`) and links them, with
the link support in `src/link`, into `build/link/Sum-rebuilt.exe`: an executable built entirely from the
decompiled source and VC6 SP5's own libraries (LIBCMT, the Windows and DirectX import libraries, MSACM32).

```powershell
$env:VC6_DIR = 'C:\path\to\VC98'
node tools/link-build.mjs --define SHIPPED_NOCD --define REBUILT_OPENGL
node tools/link-build.mjs --config fixed        # build/link-fixed/Sum-fixed.exe (docs/builds.md)
node tools/link-build.mjs --config experimental # build/link-exp/Sum-exp.exe (docs/experimental-build.md)
```

The fixed and experimental configurations also compile `src/decomp/experimental/*.cpp` (not part of Sum.exe, so not
in `vc6-matches.txt` and never swept; until 2026-11-01 only the experimental one did, [Fixed build](fixed-build.md#features-from-the-experimental-build-2026-11-01)). `<exe>.fixes` lists the `// FIXED_BUILD: <bug> <Key>` markers, and for the
experimental build also the `// EXPERIMENTAL_BUILD: <feature> <Key>` ones; SummonerFix leaves those parts out.

| Option | Meaning |
|---|---|
| `--config shipped\|fixed\|experimental` | a build configuration of [Fixed and experimental builds](builds.md): its define set (`fixed` = `FIXED_BUILD SHIPPED_NOCD REBUILT_OPENGL`, `experimental` adds `EXPERIMENTAL_BUILD`), its own folder (`build/link`, `build/link-fixed`, `build/link-exp`) and exe name (`Sum-rebuilt`, `Sum-fixed`, `Sum-exp`). A `FIXED_BUILD` build also writes `<exe>.fixes`, the `[Fixes]` keys its source already fixes, from the `// FIXED_BUILD: <bug> <key>` markers; SummonerFix leaves those patches out. Without `--config` the build is as before |
| `--define NAME` | a `/D` for every unit. `SHIPPED_NOCD`: the no-CD edit the shipped exe carries (D2600, D9812). `REBUILT_OPENGL`: the game's OpenGL renderer in a window, with SummonerFix's texture-size cap (D9812) |
| `--compiler clang` | build with clang and lld instead of VC6 ([Modern C++ port](future/modern-port.md#l1-done-the-clang-build-2026-10-25), rung L1). `CLANG_DIR` is the folder with `clang++.exe` and `ld.lld.exe` (LLVM 16 or later; llvm-mingw works, since its clang has the MSVC target). VC6_DIR is still needed: the headers and libraries are VC6's. Output: `build/<folder>-clang`, `<exe>-clang.exe`, with its `.addr` and `.fixes`. It defines `MODERN_BUILD` (rung L2: the plain C++ form where the matching source has a VC6-only device) and writes its warnings to `warnings.txt` (the count is printed; [L2](future/modern-port.md#l2-warning-clean-2026-10-25)) |
| `--writable-literals` | clang build only: merge `.rdata` into `.data`, so string literals are writable as in VC6's exe. Off by default since L2: a write into a literal then faults where it happens |
| `--mix FILE` | 32-bit clang build only: the units listed in FILE (one per line, as in `vc6-matches.txt`) are compiled by clang, and every other unit links the VC6 object from the same configuration's VC6 build (`build/<folder>/obj`, which must be current). For bisecting a behaviour only the clang build shows, down to the unit; within a unit, `#pragma clang optimize off` around halves of the functions narrows it to one ([the NPC goal case](future/modern-port.md#the-clang-builds-extra-npc-goals-two-float-roundings-2026-10-25)). Use `--out` for a separate folder |
| `--arch x64` | clang build only: the x86_64 build ([L3](future/modern-port.md#the-64-bit-spike-2026-10-25)), with llvm-mingw's 64-bit headers, C runtime and import libraries (none of VC6's), debug information (`-g`), float expressions evaluated in double as on the original's x87 (`-ffp-eval-method=double`, 2026-10-26), a stand-in for EAX (`src/link/x64_stubs.c`) and the Bink calls through FFmpeg (`src/decomp/modern/bink.cpp`; set `FFMPEG_DIR` to an FFmpeg shared build for its headers, and put its five DLLs beside the exe; without it movies are skipped; with `VULKAN_SDK` set it also builds the Vulkan renderer and compiles `src/decomp/modern/shaders` with the SDK's `glslc`, selected by `[Display] Renderer=Vulkan`: [Vulkan renderer](future/vulkan-renderer.md#build)). Output: `build/<folder>-clang-x64`, `<exe>-clang-x64.exe` and its `.addr` (joined through demangled qualified names, rows against the base 0x400000; for the in-source agent mode). The game's OpenGL renderer, or Vulkan as above. Linked at 0x400000 without large-address awareness, so every address stays below 2 GB (the 4-byte `PTR32` fields of the relocated file formats rely on it). Runs without SummonerFix through the in-source host ([L3b](future/modern-port.md#l3b-the-in-source-host-2026-10-25)), so `tools/agent.mjs` and the check tools drive it as they drive the 32-bit builds |
| `--profile-units U1,U2,...` | 64-bit clang build only (2026-12-13, for the [Rust port](future/rust-port.md)'s round 2): the listed units (paths as in `vc6-matches.txt`, e.g. `game/gametarget.cpp`; an unknown name is an error) are compiled with clang's source-based coverage (`-fprofile-instr-generate -fcoverage-mapping`) and the exe links the profile runtime. At a normal exit (the agent's `quit`, which `agent.mjs stop` and `repro-run` send) the exe writes a `.profraw` where `LLVM_PROFILE_FILE` says (default `default.profraw` in the game folder); a killed exe writes none. Then `llvm-profdata merge -sparse X.profraw -o X.profdata` and `llvm-cov report` / `export` / `show -show-branches=count` with `-object` the exe from the build folder and `-instr-profile X.profdata` (all three tools are in llvm-mingw's `bin`) give calls per function, regions and both outcomes of each branch. Meant to combine with `--rust` (not run). Output: `build/<folder>-clang-x64-prof`, `<exe>-clang-x64-prof.exe`; other builds are untouched. Used for the reach of the round-2 units (`src/rust/notes/reach.md`) |
| (clang builds) | also compile `src/decomp/modern/*.cpp`, the in-source host: settings, the output window, agent mode. It stays off while SummonerFix is loaded |
| `--force` | link with unresolved symbols (`/FORCE:UNRESOLVED`), to list what is missing |
| `--recompile` | compile every unit again (objects are cached in `build/link/obj` by date; until 2026-11-03 a header change needed this, now a unit counts with every header it includes, directly or through other headers, found next to the including file or in the decomp include folders; the FSR shader headers still need it; **Observed** 2026-11-03: touching `new_buysell.h` recompiled exactly the 7 units that include it) |
| `--out DIR` | output folder (default `build/link`) |

`src/link` holds what Sum.exe takes from outside its own code: the three DirectX 7 GUIDs (from the DX7 SDK's
dxguid.lib; VC6's is older), stub sources whose only use is an import library with the right names for
binkw32.dll (decorated stdcall names) and EAX.DLL (ordinal 5), and a no-op libjpeg stub. Sum.exe links libjpeg 6b
statically: when the IJG source is in `third_party/jpeg6b/jpeg-6b` (git-ignored; [sources](reference/sources.md))
the tool builds its common and compression objects with VC6 instead (clang for `--arch x64`; `--jpeg DIR` for
another place), with `jconfig.vc` as `jconfig.h` but `boolean` as `int`, as in Sum.exe's library (since 2026-11-10;
[why](future/modern-port.md#print-screen-wrote-an-empty-jpeg-the-libjpeg-struct-layouts-2026-11-10)). Nothing of
these is a third-party binary in the repository.

After a full `hybrid-build` (which writes `build/hybrid-all/hybrid-addrs.txt`, every name it resolved to a Sum.exe
address) the tool also writes `Sum-rebuilt.addr`: Sum.exe address, size and rebuilt address of every symbol both
builds know. **SummonerFix runs in the rebuilt exe through it** (`src/summonerfix/rebuilt.c`): when `<exe>.addr`
sits next to the exe, `SumVa` translates Sum.exe addresses (an address inside a symbol keeps its offset) and
`OrigVa` translates return addresses back, and only the registry layer, the OpenGL texture-size fix, the display
module, the key bindings, agent mode and the bug-fix module are installed. `PatchBytes` checks the original bytes
first, so only patch sites in byte-identical code apply; `[Fixes] Enabled=0` keeps the gameplay fixes off and leaves
the unconditional no-sound crash guard (DirectSound fails on a machine without a sound device, in the original too).
Run it from a separate folder holding hard links to the `.vpp` archives and the Bink and EAX DLLs, copies of
`data`, `summoner.cfg` and a save, SummonerFix's `dinput.dll` and an ini, and the exe with its `.addr` file;
`tools/agent.mjs` drives it with `SUMMONER_GAME=<folder>` and `SUMMONER_EXE=Sum-rebuilt.exe`. Without SummonerFix
a VC6 exe reads the real registry (`ConnectionSpeed` there decides whether it starts WinSock, and Windows Firewall then
asks about the new exe); the clang builds answer it from `summonerfix.ini` themselves (since 2026-10-26,
`src/decomp/modern/registry.cpp`). For the 64-bit exe the folder also needs the five FFmpeg DLLs, and the exe its
`.addr` and `.fixes` files ([Reproduce and play](quickstart.md#step-4-run-the-tests)).

| Tool | What it compares |
|---|---|
| `tools/link-datacheck.mjs [--show N]` | the rebuilt exe's initial data against Sum.exe's, symbol by symbol through the address table: pointers count as equal when they translate, or point to the same string; each object up to the next symbol in either build. Found D9814 |
| `tools/link-memcheck.mjs A B [--also A2,A3] [--static] [--exe EXE]` | two run-time dumps written by the agent command `dumpdata OUT TABLE` (every data symbol of an address table, read at its own address) at the same point in both games, compared the same way. Bytes both processes still hold as in their exe file are skipped (static data is the datacheck's; `--static` keeps them), and two pointers without a table row (vtables) are equal when the first dword they point at translates. `--also` takes more original dumps: a symbol then counts only when the rebuilt value differs from every one and the original runs agree in it. `--exe` names the rebuilt exe the dump came from: its `.addr` sits next to it, its `.map` next to it or in the build folder that made it (default `build/link/Sum-rebuilt.exe`). Until 2026-10-25 the tool always read `Sum-rebuilt`'s table, so the checks of `Sum-fixed`, `Sum-exp` and the clang builds translated pointers with the wrong one, and counted hundreds of symbols as different that are equal (the clang build on Wolong2: 474 with the wrong table, 10 with its own); `link-savecheck` now passes its `--exe` |
| `tools/link-screencheck.mjs OUT [SCENARIO ...] [--runs 3] [--game DIR] [--threshold 40] [--exe Sum-rebuilt.exe] [--fixes]` | the same screens (16 scenarios: the main menu and its screens, the prologue at two moments, the village cinematic, the game view and its panels) in the original (`--runs` times) and the rebuilt exe, compared pixel by pixel; pixels that differ between the original runs are masked with a 6-pixel margin. Writes each capture as PNG, a `-diff.png` with the differing pixels in red, and `results.txt`. Walking characters move differently from run to run, so the game scenarios need three or more original runs. Options (added to this row 2026-11-10 from the script): `--game DIR` is the test folder that holds `Sum-orig.exe`, the tested exe and `savetest/` (default `../../SummonerToolchain/rebuilt-test` from the repository root); `--threshold` is the per-pixel difference that counts (40); `--exe` is the exe compared with `Sum-orig.exe` (`Sum-rebuilt.exe`); `--fixes` runs both with SummonerFix's fixes on |
| `tools/crop-bmp.mjs IN.bmp OUT.png X Y W H [SCALE]` | cuts a rectangle out of a 24-bit agent-mode capture and enlarges it SCALE times (default 3) into a PNG, to look at small interface details (2026-10-16) |
| `tools/imgdiff.mjs A B [--out DIFF.bmp] [--tolerance 8] [--max-percent 0.5] [--resize] [--json]` | two images of the same screen (2026-10-26, for the renderer parity tests: OpenGL against Vulkan), RGB only. Reads uncompressed 24- and 32-bit BMPs (bottom-up or top-down) and non-interlaced PNGs (8-bit grey, RGB, RGBA and palette; 16-bit, and 1/2/4-bit grey and palette, are decoded too but untested), so both of agent mode's capture formats. A pixel differs when a channel differs by more than the tolerance. One line (or `--json`): the size, the percent of pixels that differ, the percent **beyond a 1-px shift** (a differing pixel counts only when A's pixel matches none of the 3x3 pixels around the same position in B, or B's none of the 3x3 in A: an edge moved by one pixel does not count, a new detail one pixel wide does), the mean absolute difference per channel, the largest difference, the PSNR and the bounding box. Both percents are of all compared pixels. `--out` writes a 24-bit BMP: A darkened to grey, the pixels beyond a shift in red, the shift-only ones in yellow. Exit 0 when the beyond-shift percent is at most `--max-percent`, 1 above it, 2 on an error; different sizes are an error unless `--resize` (the overlapping top-left area, named in the output). Observed on 2026-10-26: synthetic 200x150 images (a 50x40 rectangle moved by one pixel: 0.27% differ, 0% beyond a shift, exit 0; moved by three: 0.79% beyond, exit 1; a 10x10 colour change and a 160-pixel line count in full; the same image as 24-bit BMP, top-down 32-bit BMP, RGB, RGBA and palette PNG: 0 differences); two 1280x720 soak captures, a PNG with itself: 0%, exit 0; Wolong against sewer: 59.08% differ, 56.96% beyond a shift, PSNR 13.32 dB, exit 1, in 0.2 s |
| `tools/link-soak.mjs OUT [--exe EXE] [--game DIR] [--from LEVEL] [--only A,B]` | long play of one exe in its test folder (2026-10-25, for the [64-bit exe](future/modern-port.md)): `--exe` defaults to the player build `Sum-exp-clang-x64.exe` (until 2026-11-03 `Sum-fixed-clang-x64.exe`); from the newest test save, 48 levels in one session (all but the test level, the world map and `endgame`), each with `level NAME NAME` and the full party; it waits until the game is in play with no cutscene running (Esc skips one), then summons a golem, casts three walls of fire, captures (`OUT/<level>.png`) and waits out cutscenes again before the next level. A crash, an error dialog, a hang or never reaching play is noted and the exe restarted from the save. Run it for `Sum-orig.exe` too: three levels crash in the original as well, and only the differences count. Under the [Vulkan renderer](future/vulkan-renderer.md) with `[Debug] VulkanValidation=1`, each level's line also counts the validation layer's errors and warnings in the log (2026-10-26; the layer logs its first 200 messages per run) |
| `tools/link-savecheck.mjs OUT LEVEL:SCRIPT ... [--runs 3] [--rebuilt-runs 1] [--game DIR] [--ini-backup FILE] [--exe Sum-rebuilt.exe] [--fixes] [--play 5000] [--reuse-orig]` | the level save check of the hybrid, for the standalone exe in its test folder: per level, the original `--runs` times and the rebuilt exe once, each from the newest test save (`[Debug] TestSaves=1`, the test folder's `savetest/`), `level` with the full party, a wait until play with no cutscene running (Esc skips one), a `dumpdata` and a save with `savenow` (since 2026-10-25: the quicksave refused in combat and in some areas, so the original made no save on about half the levels); then the save comparison (`tools/save-compare.mjs`, shared with `hybrid-test.mjs`) and `link-memcheck.mjs --also`. Results go to `OUT/results.txt` level by level. The save shows game state, the dump the globals no save holds; neither sees rendering or timing (the prologue camera effect, D9815, and the Create Game centring, D9817, would pass). Since 2026-11-05 a `.sav` path may stand in place of `LEVEL:SCRIPT`: each run loads that save (copied into `savetest/` as the newest save) instead of warping, waits for play, plays on `--play` ms (5000) with no input, then dumps and saves, so the test saves in `testsaves/` can be compared with the story state of a real game; `--reuse-orig` keeps the original's runs already in `OUT`, for comparing several exes with one set (same `--fixes`, same `--play`). The shipped build for it is `--config shipped --define SHIPPED_NOCD --define REBUILT_OPENGL` (without `SHIPPED_NOCD` it asks for the CD). Options (added to this row 2026-11-10 from the script): `--game DIR` is the test folder (default `../../SummonerToolchain/rebuilt-test` from the repository root), which must hold `savetest/` with the start save; `--rebuilt-runs N` runs the rebuilt exe N times (1); `--ini-backup FILE` is the copy of `summonerfix.ini` restored before each session and at the end (default `<game>/summonerfix.ini.savecheck`, made on the first run); `--exe` is the exe compared with `Sum-orig.exe` (`Sum-rebuilt.exe`, its `.addr` beside it); `--fixes` runs both with SummonerFix's fixes on. `OUT` must have no spaces |
| `tools/standalone-probe.ps1 -Exe EXE -Map MAP [-Load] [-Lldb FILE]` | runs a rebuilt exe without SummonerFix (its `dinput.dll` moved aside and put back) and reads the game's state from outside every 3 s with `ReadProcessMemory`: sequence state, interface screen, fps, the real-time clock, level time, mouse position. MAP is a 64-bit exe's link map (plus its load address) or a 32-bit rebuilt exe's `.addr` table. `-Load` clicks Load Saved Game and the newest save with real mouse input (it takes the foreground for a moment); `-Lldb FILE` attaches llvm-mingw's lldb (`CLANG_DIR`) and writes the backtrace if the game crashes. The 64-bit harness until agent mode is in the source ([L3](future/modern-port.md#l3-64-bit-2026-10-25-the-64-bit-exe-plays)); screen captures of the OpenGL window come back black |
| `--exe NAME --fixes` (both checks) | `--exe` tests another exe than `Sum-rebuilt.exe` (its `.addr` next to it), for example `Sum-fixed.exe`; `--fixes` runs both exes with SummonerFix's fixes on (`[Fixes] Enabled=1`), the comparison for the fixed build ([Fixed and experimental builds](builds.md)) |
| `tools/fixed-compile.mjs [--root DIR] FILE [--experimental]` | compiles one unit of a `src/decomp` tree as the fixed build does (its `vc6-flags.txt` flags plus `/DFIXED_BUILD`) and lists the errors and warnings, with paths shortened to the tree. The check for `FIXED_BUILD` code; the byte-matching tools never see that define |
| `tools/build-saveeditor.ps1` | builds the save editor (`src/saveeditor`) into `build/saveeditor/`: `SummonerSaveEditor.exe` (the window, [Save editor](save-editor.md)), `saveedit.exe` (the command line of `tools/savedit.mjs`) and `app_test.exe` |
| `tools/saveedit-test.mjs --corpus DIR` | the save editor's acceptance tests on a folder of copies of saves: a byte-identical round trip of every save, and 76 edit cases (71 until the charge cases of 2026-11-08) run with `savedit.mjs` and `saveedit.exe`, outputs compared byte for byte |
| `tools/saveeditor-uitest.ps1 -Corpus DIR` | starts `SummonerSaveEditor.exe` on copies and drives it with window messages (no mouse): edits on four pages, the save compared with `savedit.mjs`, a refusal, a clean close |

The hybrid cannot see data errors in byte-matching functions (they use Sum.exe's own data there) or globals that
the code uses as one record but the source declares apart (D9813); the standalone exe shows both.

## `tools/installer.mjs` and `tools/installer-test.mjs` (the setup program)

*Added 2027-01-01.* What the program does: [Setup program](installer.md).

| Command | |
|---|---|
| `node tools/installer.mjs [--game EXE] [--version V] [--name NAME]` | `build/rust/Summoner-setup.exe` and its SHA-256: the game's exe (default `build/rust/Summoner-x64.exe`) without symbols, packed into `src/rust/installer`. It stops if the result needs a DLL that is not part of Windows or names a folder of this computer |
| `node tools/installer.mjs --test` | its unit tests |
| `node tools/installer-test.mjs [--setup EXE]` | plays it through against made-up copies in the temp folder; needs no game files |

## `tools/rust-game.mjs` (the 64-bit game)

Added 2026-12-24 (round 16). Builds the 64-bit game, which is Rust alone: `cargo build --release` in `src/rust/game`, linked by
llvm-mingw. No C++ is compiled. Needs `cargo` and `CLANG_DIR` ([Reproduce and play](quickstart.md)). The tool checks the finished exe's header, and since 2026-12-30 the two exported values that ask the graphics drivers for the strong chip.

| Command | Output |
|---|---|
| `node tools/rust-game.mjs [--name NAME]` | `build/rust/NAME.exe` and its map (default `Summoner-x64`); also `NAME.addr`, the table of Sum.exe addresses that agent commands need, when `build/hybrid-all/hybrid-addrs.txt` exists. A player needs only the exe |
| `node tools/rust-game.mjs --test` | the unit tests of `src/rust/pathfinding` (570 on 2026-12-30) |

Helpers: `tools/rust-build.mjs` (finds cargo), `tools/addr-table.mjs` (writes the `.addr` table, for this tool and `link-build.mjs`), `tools/rust-shaders.mjs` (rewrites the Vulkan shaders' compiled words in
`src/rust/pathfinding/src/host_ffi/` after a shader change; the only step that needs the Vulkan SDK; since 2026-12-29 also the Rust game's own shaders, `src/rust/pathfinding/shaders/` into `host_ffi/shaders/`; `--check` compares without writing), `tools/rust-names.tsv` (the original
names of functions that have another name in the Rust, for the `.addr` table).

The tools that compared each Rust module with its C++ (the difftests, `link-build --rust`, `--rust-check` and `--retire`, `spike-build`, the data move) were
removed the same day: [their descriptions](future/rust-port-tools.md), and their code at the tag `rust-beside-cpp-2026-12-24`.

## `tools/picture-pairs.mjs` and `tools/frame-time.mjs`: what a graphics setting changes and costs

Added 2026-12-29 (round 21); the full options are in the head of each file.

| Command | What it does |
|---|---|
| `node tools/picture-pairs.mjs --save S --script X --frames 300,900 --key Display.PixelLight --off 0 --on 1 --out DIR --game DIR --exe E.exe` | plays a repeatable scenario twice and puts the same frames side by side, with a picture of the difference and the count of differing pixels; says if the state traces are equal. `--set SECTION.KEY=VALUE` for both runs, `--vkvalidate`, `--crop X,Y,W,H`, `--exe-off` for another exe in the first run |
| `node tools/frame-time.mjs --save S --key Display.PixelLight --off 0 --on 1 --game DIR --exe E.exe` | the milliseconds per frame with a setting off and on, three runs each in turn. A difference within the spread is marked as not measurable. It notices compilers, **not other games**: run it on a quiet machine |

With `Antialiasing=4` two runs of the same exe already differ in some pictures (7 to 21 of 61, **Observed** 2026-12-30): compare pictures without it.

Scenarios of round 22 in `tools/repro/`: `settings-style.txt` (the graphics style, live switches and the compare key by keyboard), `photo-snow.txt` (the photo mode; without its lines ending in `#p` the game must play the same), `fight-info.txt` (health bars and the enemy's box).
A key held as a test must be one the game does not use: F7 selects a party member, F12 changes the camera, Z turns the sundial.

A frame asked for with `--frames` must not be one at which the scenario itself runs a `capturefull`: the command comes late and the run counts as failed (2026-12-29).

## The game's test keys (`[Debug]`)

The 64-bit builds, Rust and C++, read these from `summonerfix.ini`. All are off by default, and they stay in the Rust game (owner, 2026-12-24).
`repro-run.mjs` sets most of them; a scenario sets others with `#ini Debug KEY=VALUE` lines.

| Key | What it does | Compare with |
|---|---|---|
| `FixedSeed`, `FixedFrameTime`, `FixedFramePace` | a repeatable run: the random seed, the virtual clock, its pace. The save screen, the autosave and the dates of written files then use a fixed date; without `FixedFrameTime` they use the real clock | |
| `StateTrace` | the game's state, frame by frame | `trace-diff.mjs` |
| `ScreenTrace`, `ScreenTraceDraws`, `ScreenTraceDrawsSkip`, `ScreenTraceSaveTimes` | every interface screen's state and what it draws (format 4: [fields](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/screen_trace_r9.md)) | `screen-trace-diff.mjs` |
| `GrTrace`, `GlTrace`, `PixTrace` | the calls into the renderer, the calls into OpenGL, the finished picture (sections below) | `gr-trace-diff.mjs`, `gl-trace-diff.mjs`, `pix-trace-diff.mjs` |
| `SoundTrace`, `DsTrace`, `DsReadBack` | calls of the sound library; calls into DirectSound, ACM and the timer; and with `DsReadBack` each value read back from the device | `sound-trace-diff.mjs`, `ds-trace-diff.mjs` |
| `FileTrace` | every file the game reads or writes, by content | `file-trace-diff.mjs` |
| `HostTrace` | windows, display modes, brightness and keys: the calls into Windows | `host-trace-diff.mjs` |
| `MovieTrace`, `MovieSilent` | a hash of each decoded picture and piece of sound; plays movies without sound | byte for byte |
| `TableImage`, `GlobalsImage`, `StartupLists` | the game's tables, all its data, its start-up lists (sections below) | `table-image-diff.mjs`, `globals-image-diff.mjs`, `startup-lists-diff.mjs` |
| `FillAlloc`, `AllocTrace` | fills new memory with a pattern; logs allocations | `alloc-trace-diff.mjs` |
| `MultiInstance`, `TestSaves`, `Agent` | several games at once; the `savetest\` folder; agent mode | |
| `VulkanValidation`, `VulkanTiming` | the Khronos validation layer (`repro-run.mjs --vkvalidate` counts its messages: 200 means at least 200); slow frames | |
| `PixTracePlant`, `PlantCrash` | a deliberately wrong pixel, a deliberate crash: tests of the checks and of the crash log | |

## The traces and images in detail

### `tools/align-check.mjs` (aligned SSE reads and writes of misaligned data)

Added 2026-12-23 (round 15). `node tools/align-check.mjs EXE` reads a 64-bit exe's machine code and lists the instructions that need a 16-byte
aligned address (`movaps`, `movdqa`, packed arithmetic) and whose address is known and is not aligned: through RIP, or through a register loaded
from a `.refptr` (how the C++ reaches a Rust static) or a `lea`. Exit 1 if it finds one. About 30 s. Run it on every new Rust build: whether an
under-aligned Rust array works is a matter of where the linker puts it. The fix is `#[repr(C, align(16))]` on the static.

**Observed 2026-12-23:** on the `--rust` build of 60b12cbb it finds the four stores to `vk_render_done` in the C++ `vk_shutdown` that crashed every
`RustHost=0` Vulkan run at exit, and nothing else (23,696 aligned operands, 2,197 of them through a tracked register). It cannot see an address
that reaches the instruction through a function argument, memory or a computed pointer.

### The renderer call hash (round 6 pilot gr_hash, 2026-12-16)

- `[Debug] GrTrace=1` (64-bit build, off by default; `modern/gr_trace.cpp`, hooked in `modern/vk_dispatch.cpp`): a
  per-frame hash of every call the game makes into the renderer back end (every `gr_opengl_*` entry point, the level
  draw list and the character mesh renderer, with their arguments, the drawing state, bitmaps by name and the vertex
  data), taken where OpenGL and Vulkan meet, so it is the same for both. One `F` line per frame in
  `agent\grtrace.txt` (`GrTraceFile`), with a count and sub-hash per kind of call; `C` lines (each call with readable
  arguments) for `GrTraceDumpFrom`..`GrTraceDumpTo` or, with `GrTraceCalls=1`, every frame; `GrTraceLast=N`. Set the
  keys with `#ini Debug ...` lines in a scenario; `repro-run.mjs` does not copy the file.
- `node tools/gr-trace-diff.mjs A B [--all] [--common]` names the first frame, the kind of call and (with `C` lines
  for that frame) the call and part that differ. Results and limits: `src/rust/notes/gr_hash.md`.
- Since 2026-12-18 (round 10) a bitmap's record also holds an animated texture's current frame, and a level object's
  record its groups' textures. Before, two runs that drew other frames of the water had the same trace.

### The OpenGL call hash (round 10, 2026-12-18)

- `[Debug] GlTrace=1` (64-bit `FIXED_BUILD` builds, off by default; `modern/gl_shims.cpp`): a per-frame hash of every
  OpenGL call of the drawing units (`vsdk/gr_opengl.cpp`, `game/levelrender.cpp`, the character mesh in C++ and Rust),
  which go through small C functions (`gl_shim_*`) in every 64-bit build. `GrTrace` hashes what the game asks the back
  end for; this hashes what the back end sends on: for a draw the bytes of the client arrays it reads, its indexes and
  the content of its textures; for a texture upload its size, formats and pixels; the state changes. Textures are
  numbered by first use since the save load. The format is `GrTrace`'s, in `agent\gltrace.txt` (`GlTraceFile`;
  `GlTraceLast`, default `StateTraceLast`; `GlTraceDumpFrom` / `GlTraceDumpTo` for `C` lines).
- `node tools/gl-trace-diff.mjs A B [--all] [--common]`: as `gr-trace-diff.mjs`. OpenGL only: with
  `Renderer=Vulkan` the log has no calls. Results and limits: `src/rust/notes/gl_trace.md`.

### The picture hash (round 11, 2026-12-19)

- `[Debug] PixTrace=N` (64-bit `FIXED_BUILD` builds, off by default; `modern/pix_trace.cpp`): at every frame N divides and at
  the last one, a hash of the finished picture, the one an agent `capture` takes (after the bars, the brightness and the
  badge), at full size, under OpenGL and under Vulkan. One `P` line each in `agent\pixtrace.txt` (`PixTraceFile`;
  `PixTraceLast`, default `StateTraceLast`), with a hash for each cell of a 16 x 9 grid. Nothing before the first save load,
  nothing from the loading screen. `PixTracePlant=FRAME X Y` (OpenGL) changes one pixel by one level first: a test of the check.
- `node tools/pix-trace-diff.mjs A B [--all] [--common]` names the first picture that differs and its cells, with their pixels.
  Another renderer or window size is "not comparable" (exit code 2), never a pass.
- `repro-run.mjs --pixtrace N`, `--gltrace`, `--grtrace` turn the picture, OpenGL and renderer hashes on and copy them to
  `TRACE.pix.txt`, `.gl.txt` and `.gr.txt`.
- `repro-run.mjs --pixref TRACE.pix.txt` (`PixTraceRef`) also saves each picture that differs from that run's, 10 at most, as
  `TRACE.odd-EPOCH-FRAME.bmp`; `--pixsave FRAME` (`PixTraceSave`) saves that frame's. A difference that does not come back can
  be looked at this way.
- Compare pictures of the settled build and a Rust build, in one test folder. Plain is not settled. Results, costs and limits:
  `src/rust/notes/pix_trace.md`.

### Constants folded in double (round 10, 2026-12-18)

- `node tools/const-fold-scan.mjs [--obj DIR] [--all] [--json FILE]`: the constant float expressions (`1.0f / 255.0f`) that
  clang folded in double under `-ffp-eval-method=double`, where Sum.exe holds the float: every 8-byte constant in the
  64-bit objects that is not the double of any float, with its source line and the constant the Sum.exe function reads. It
  needs built objects, `CLANG_DIR` and `Summoner/Sum.exe`. Not found: divisions VC6 turned into a multiplication.

### Round 12 (added 2026-12-20): the table image, the start-up order, the globals image

Step 0's devices 5 and 6 of the Rust port's round 12 (helper_b). The design and the results are in
`src/rust/notes/table_image.md`. All three are 64-bit clang builds only and off by default.

**The table image:** `[Debug] TableImage=1` (`src/decomp/modern/table_image.cpp`).
- **What it does:** it writes a hash of each of 70 tables that the parsers and loaders fill, and a hash of every record of a
  table that changed. It does this after `GameInit` and after every level load, and with `TableImageEvery=N` also every N frames
  of a repeatable run. The file is `agent\tableimage.txt` (`TableImageFile`).
- **How a record is hashed:** field by field, from clang's `__builtin_dump_struct`. Pointers count as what they point to (a
  table index, a pool offset, a Sum.exe address), never as an address.
- **Field values:** `TableImageDump=NAME,NAME` (or `all`) adds each record's fields.
- **Finding a faulting walker:** `TableImageVerbose=1` logs each table before it is walked, and a fault inside a walker is
  logged with its table, record and field.
- **Comparing:** `node tools/table-image-diff.mjs A B [--all] [--max N]` names the point, the table, the records and, with
  dumps, the fields that differ.
- **With repeatable runs:** `repro-run.mjs --tableimage [--tableimage-dump NAMES] [--tableimage-every N]` writes
  `TRACE.tables.txt`.
- **Why it is needed:** a parser cannot run twice, so the Rust check mode does not cover the table parsers. This compares
  what they leave in memory between the settled build and `--rust`.

**The start-up order:** `node tools/init-order.mjs EXE [EXE2] [--all]` lists the static initialisers of a link-build exe in
the order they run.
- **Where it reads them:** from the exe's `.ctors` and `.CRT$XC*` entries, named by the map beside the exe.
- **The order:** `.CRT$XC*` runs first, then `.ctors` from its last entry to its first, as mingw-w64's `__do_global_ctors` does.
- **With two exes:** it prints the first place where the two lists differ, matched by function name.

**The globals image:** `[Debug] GlobalsImage=1` (`src/decomp/modern/globals_image.cpp`). *Replaced 2026-12-21 by its second form (round 13,
below): the game now writes the bytes and the compare tool reads the objects from the exe. This first form is kept here as it was.*
- **What it did:** it hashes every data object of the game's and the engine's units, plus the Rust library's unmangled
  statics. It does this at `WinMain` (after the static initialisers) and after `GameInit`. The file is `agent\globalsimage.txt`.
- **The list of objects:** it comes from `EXE.globals`, which `node tools/globals-list.mjs EXE` writes from the map. Copy it
  beside the exe in the test folder.
- **How words are hashed:** a word holding an address inside the exe is hashed as `object+offset`, one pointing into memory
  outside the exe as `heap`.
- **Comparing:** `GlobalsImageDump=NAME` adds the words of that object. `node tools/globals-image-diff.mjs A B` lists the
  objects that differ, matched by name: a Rust-owned object is compared with its C++ original.
- **With repeatable runs:** `repro-run.mjs --globalsimage` writes `TRACE.globals.txt`.

### Round 13 (added 2026-12-21, helper_b): the observed start-up order, the start-up lists, the globals image's second form

Round 13's step 0, items 4, 5 and 8 (`src/rust/notes/startup.md`, `src/rust/notes/table_image.md`). 64-bit clang builds only.

**`node tools/init-trace.mjs EXE [--all]`:** the static initialisers' order observed by running. It builds `tools/init-trace.cpp` (a small
debugger) into `build/init-trace`, starts the exe with a breakpoint on every initialiser `init-order.mjs` lists and on `WinMain`, and ends it
at `WinMain`: no window, no game code, no test folder (FFmpeg's DLLs from `FFMPEG_DIR`). Exit code 0 when each ran once, all before
`WinMain`, in the predicted order. It starts an exe, so it runs under the game lock in a round. *Added 2026-12-23 (round 15 step 0):*
`--main` also stops at the C entry `main` (MinGW's in link-build's exe, the Rust one of `src/rust/game` in spike-build's) and prints after
how many initialisers it was entered; exit code 0 then also needs `main` entered after all of them and right before `WinMain`.
*Added 2026-12-23 (round 15 stage 2):* a `--retire startup` exe has no initialiser of the game's: its `WinMain` runs the table `rs_startup_order`
(`src/rust/pathfinding/src/startup/order.rs`). `init-order.mjs` lists the table after the initialisers and, with two exes, compares it with the other's
slots; `init-trace.mjs` then also stops at each of its functions and ends at `rs_host_display_init`, `WinMain`'s next call.

**The start-up lists:** `[Debug] StartupLists=1` (`src/decomp/modern/startup_lists.cpp`) writes `agent\startuplists.txt` at `WinMain`
(`StartupListsFile`): the command-line parameters in list order, the console commands with their callbacks, and the window list.
`node tools/startup-lists-diff.mjs A B [--exe-a EXE --exe-b EXE]` compares two element by element (with the exes it names the
callbacks). `repro-run.mjs --startuplists` writes `TRACE.startup.txt`.

**The globals image, second form:** `[Debug] GlobalsImage=1` now writes every non-zero 64-byte block of the exe's writable sections
(`.data`, `.bss`) and the list of committed memory outside the image, at `WinMain` and after `GameInit`, to `agent\globalsimage.bin`
(`repro-run.mjs --globalsimage` copies it to `TRACE.globals.bin`; about 4 MB). The game needs no list file any more
(`tools/globals-list.mjs` is gone).
- `node tools/globals-image-diff.mjs A.bin B.bin --exe-a EXE --exe-b EXE [--max N] [--show NAME|all] [--known LIST]` reads the objects
  from each exe (`tools/exe-objects.mjs`: its symbol table, its DWARF and its map) and compares them object by object: sizes from the debug
  information (a Rust static's from its section), names matched across the port's renames, one form per word (a pointer by what it names,
  any other word by its bytes), an address without a name reported. Keep a copy of the exe with each image: an image read with another
  build's exe is nonsense. *Added 2026-12-21 (helper_b):* keep the exe's `.map` beside the copy too. Without it the tool cannot recognise
  the Rust statics, so every object moved to Rust shows as "only in A" and is not compared (**Observed**: the editor's 161 objects).
  *Added 2026-12-23 (round 15 step 0):* Rust names are matched without their crate hash (`normalName` in `exe-objects.mjs` drops the v0
  `Cs<base62>_` and the legacy `17h<16 hex>E`), so a link-build exe (the crate as a staticlib) and a spike-build exe (an rlib) can be
  compared. Words that point into a DLL loaded below 4 GB (the Vulkan `vk*` dispatch pointers) are read as numbers and differ between two
  runs of one exe (**Observed**, `writer-lights-fire-vulkan`).
- `--constants --exe-a EXE --exe-b EXE`: the same for the read-only data, from the exe files.
- `--moved` lists the objects that are C++ in one exe and Rust in the other. Read-only objects are compared in the images too (from
  the exe file, relocated to where the exe was loaded).
- The table image's `surface_types` and `feedback` read `game/gamesound.cpp`'s file statics by their link symbols since 2026-12-21 (before,
  through the address table, which has no row for a file static: they read other bytes; `src/rust/notes/table_image.md`).

### Round 15, step 0: the golden traces (golden, added 2026-12-23)

After the switch no settled C++ build stands beside the Rust exe, so its traces are compared with **golden traces**: the settled build
of `cpp-reference-2026-12-23` (60b12cbb, `--define SETTLE_UNINIT`) played through the batch once, every trace on, stored gzipped with that
exe and its `.addr` and `.map` (a globals image can only be read with the exe that wrote it). The golden folder is kept outside the
repository (traces and an exe are never committed); its `README.txt` lists the files. Layout: `<set>/<scenario>/<suffix>.gz`, where set is
`batch` (OpenGL, the scenarios of `tools/repro/` without `editor-*`), `vk` (the 30 of the Vulkan list, `[Display] Renderer=Vulkan`,
`repro-run --vkvalidate`) or `editor` (the 14 editor scenarios, with `out/`: the files the editor wrote), and suffix is the batch's file
name after `<kind>-<scenario>.` (`txt`, `txt.pix.txt`, `txt.gl.txt`, `screen.txt`, `host.txt`, `movie.txt` ...); a scenario counts as
stored only with its `manifest.tsv` (size and sha256 of each file) and `.stored`, written after every file was read back.

*Since 2026-12-30 there is a second reference, `golden-2026-12-30`:* the Rust exe of round 21 (5e29dc31) with `AnisotropicFilter=0`, `Shadows=Original`,
`QuicksaveSlots=1`, `ItemComparison=0` and `LootKey=none`. Since round 21's repair of the letters every picture trace with text differs from the C++ reference, so a new fault
could hide there; judge a new version against this one. It holds all 421 OpenGL scenarios, the 30 of Vulkan and the 14 of the editor. A run can still go astray once: the camera turns
a little further when a held direction key (`postkey Left 90`) ends some frames later on a busy computer. Replay a scenario that differs three times on both exes before looking for a fault.

| Tool | What |
|---|---|
| `node tools/golden-diff.mjs --golden DIR --set batch\|vk\|editor --runs RUNS --kind KIND [--exe EXE] [--list FILE \| --scen a,b] [--not-golden FILE] [--ds-strict] [--jobs N] [--tsv FILE]` | compares the runs `RUNS/<KIND>-<scenario>.*` (the round 14/15 batch scripts' layout) with the golden set: every instrument with the tool the batch's judge uses (state, pictures by judge14's rule, the screen trace cut at the last `atframe`, files, GlTrace, GrTrace, sound, DsTrace, start-up lists, table image, globals image with the golden exe and `--exe`), plus the host trace (then without the window-focus lines), the movie trace and the captures byte for byte, the Vulkan validation count (`vk`) and the editor's files (`editor`). Then applies `not-golden.txt` (default `DIR/not-golden.txt`): a difference it names for that scenario and instrument is shown as `ng <instrument> (<class>)` and not counted. One line per scenario (`OK` or `!!` and the differing parts); exit 0 when all are OK. Without a not-golden entry DsTrace differences are info only (the batch's DsTrace is unpaced) unless `--ds-strict` |
| `not-golden.txt` lines | `<set> <scenario\|*> <instrument\|*> <class> [from N \| frames N,N,...]` (golden-diff reads the lines of its `--set`; a scenario with a `*` line and no golden run, such as the four that always crash, is shown as not golden); instrument `state pix screen files gl gr sound ds startup tables:<table> globals:<object> host movie captures editor-files vkval`; `from N` covers only a difference whose first frame (as the tool prints it) is N or later, `frames` lists picture frames. Made from two runs of the settled exe (run 1 the golden one, run 2 right after it in the same folder) |

**Observed 2026-12-23** (settled exe of 60b12cbb rebuilt with `--recompile` after the machine crash of 16:15, which voided the first start;
every run, trace and result from before it was discarded):
- Stored: 417 of the 422 OpenGL scenarios, all 30 Vulkan (`--vkvalidate` 0/0 in each), all 14 editor scenarios; 2.5 GB gzipped (about 12:1).
  Not stored: the four that crash in every build (both runs crash at the same frame with identical partial StateTraces: `ai_think-stealth`
  540, `avoidance-console` 3960, `player-console` 420, `writer-gameplay-character` 300; kept as a `crash` set) and `save_check-load` (its
  header names no save: it is a save-check-pair scenario). The five scenarios that move the gamma value or the display mode were not run
  (step 0 rule; left to the owner's desk block).
- Run 1 against run 2: DsTrace differs in most scenarios (unpaced: listed for every scenario). Beyond it, 18 OpenGL scenarios and 2 Vulkan
  ones differ somewhere: only pictures in 10 (one cell, or one frame), the state itself from a frame on in 7 OpenGL scenarios
  (`camera-modes` 901, `items-popup`, `writer-fxs-palace-lamps` 727, `writer-lights-titus` 2613, `writer-tour-khosanistrng` 732,
  `writer-wave-console` 1047, `writer-wave-iona` 352) and in `writer-tex-formats` 341 and `writer-wave-iona-vulkan` 169 under Vulkan
  (**Unknown** why two settled runs part there), the table image's `pf_grid` in `writer-ls-lpalaceint-sneak-v2`. The host traces are
  identical without the window-focus lines in every scenario, the movie traces identical.
- The test folder matters for the save list: `writer-files-saveload-screens-v2` (no savetest setup) differed from frame 120 when played in
  another folder (found by retire_b). Of the 9 scenarios that open screen 8, the other 8 use `tools/savetest-setup.mjs` and matched golden in a
  second folder; the v2 scenario now names `setup` in its header too, and then matched in a second folder as well.
- Proof: 10 scenarios played again (settled run 3, and the `--rust` exe of 60b12cbb) against golden: 10 of 10 OK for each, the only
  differences DsTrace (unpaced) and the window-focus lines of the host trace.



Plan: [src/rust/notes/round14-plan.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/round14-plan.md).

| Key or flag | What |
|---|---|
| `[Debug] HostTrace=1` (`[Debug] HostTraceFile`, default `agent\hosttrace.txt`; `modern/host_trace.cpp`) | one line per Win32 call of the host that changes the window, the display mode, the gamma ramp or a thread: `<frame> <call> <arguments> -> <result>` (`-` before the first epoch, `E <epoch>` at each save load, `T` for a line from another thread than the game's). Window handles are named by role (`game`, `probe`, `config`); the gamma ramp is its FNV-1a 64 hash. Traced: `ChangeDisplaySettingsA` (with the `CDS_TEST` probes), `ShowWindow`, `SetWindowLongA`, `SetWindowPos`, `SetActiveWindow`, `SetForegroundWindow`, the pixel-format probe window (`display.cpp`); `SetDeviceGammaRamp` (`gamma.cpp`); `CreateThread` and the config window (`keys.cpp`); full-screen exclusive acquire and release (`vk_device.cpp`). Not traced: the cursor clip (the host has none; `os_init`'s `ClipCursor(NULL)` is game code), the stream timer (`DsTrace` has it), agent mode's thread. Testing only, off by default |
| `node tools/host-trace-diff.mjs A B [--context K] [--no-threads]` | compares two host traces: the game thread's lines in order (the first difference with K lines of context), the `T` lines as a multiset; exit 1 on a difference |

### Round 14, the gamma ramp guard (desk, added 2026-12-22)

Testing only (on the "Before the switch" list: it is not part of the game). `[Display] Brightness=Ramp`, and `Auto` when the shader
pass fails, set the monitor's gamma ramp with `SetDeviceGammaRamp` (`modern/gamma.cpp`) and put it back at exit; a run that crashes or
is stopped from outside can leave the ramp changed. The desk block of round 14 (the runs that change the screen mode, the ramp and play
movie sound) saved the ramp once before its first run and compared it after each.

| Tool | What |
|---|---|
| `powershell -NoProfile -ExecutionPolicy Bypass -File tools/gamma-ramp.ps1 save FILE` | the primary display's current ramp (`GetDC(NULL)`, `GetDeviceGammaRamp`) to FILE: 1,536 bytes, the red, green and blue tables of 256 WORDs |
| `... gamma-ramp.ps1 compare FILE` | exit 0 and `same (HASH)` if the current ramp equals FILE's, exit 1 and `DIFFERS` otherwise (HASH: the first 16 hex digits of the SHA-256 of the 1,536 bytes) |
| `... gamma-ramp.ps1 restore FILE` | sets FILE's ramp (`SetDeviceGammaRamp`) and reads it back: `RESTORED`, `already the saved ramp`, or `RESTORE FAILED` (exit 1) |
| `... gamma-ramp.ps1 show` | the current ramp's hash and three red entries |

Observed 2026-12-22: on the test machine the ramp before the block was the identity (R[0] 0, R[128] 32896, R[255] 65535).

### `tools/editor-run.mjs` (the script editor on both exes; round 13, added 2026-12-21)

Plays one script editor scenario (`tools/repro/editor-*.txt`) in the editor's own test folder (default
`%USERPROFILE%\SummonerToolchain\editor-test`; it refuses a folder whose name does not say "editor", the shared test folders and an exe
whose name does not say "editor") and collects every file the editor wrote.

`node tools/editor-run.mjs --script S --exe NAME --out DIR [--orig] [--fill] [--game DIR] [--limit SEC] [--grow MB] [--extra "repro-run options"]`

`--game DIR` (added to this entry 2026-12-21, from the script's usage and code) is the editor's test folder; the default is the one
above. The same refusal applies to it (its name must say "editor"), it is passed to `repro-run.mjs` as `--game` and to `agent.mjs` as
`SUMMONER_GAME`.

- Without `--orig` it runs `repro-run.mjs` (frame mode, a 64-bit build); with `--orig` it drives `Sum-orig.exe` by wall clock through
  `agent.mjs`: the menu's Load of `savetest\repro.sav`, the scenario's commands in batches, and the input patch of
  `src/rust/notes/editor-trial.md` (section 1) right after the scenario's `poke 5fbfd8 81`. `Sum-orig.exe` runs go through the `orig` lock.
- Header lines: `#save`, `#loose` (tables extracted from `tables.vpp` into `data\scripts` / `data\tables` / `data\tables\levels`; Save refuses packed
  files), `#level` (C221's lines checked first), `#strip NAME LINE` with `#strip-after CAPTURE` (the C221 scenario only), `#noc221`,
  and (2026-12-21, stage 2) `#ini SECTION KEY=VALUE`, which `--orig` now sets too (it copies `summonerfix.ini` to
  `summonerfix.ini.before-editor-run` and puts it back after the run); `editor-console` uses it for `[ConsoleKeys]`.
- **One run at a time in the folder** (Observed 2026-12-21): a 64-bit run beside a `Sum-orig.exe` run in the same folder shares
  `agent\cmd.txt` and gave nonsense, and a file copied into the folder during a run is collected and deleted as one the editor wrote
  (an exe installed mid-run was lost that way). Install exes and start runs only while no run is going.
- A mouse command ending in `# @at X Y Z` (and, for a drag, `@rel DX DY`) is aimed at that world position: `--orig` reads the eye just
  before it, `--fill` writes the pixels into the scenario from a 64-bit run (run it twice). Lines ending in `#t` (typing) and captures
  are left out of the fill run, so the agent's answer stays under its 16 KB.
- Safety: its own exe is stopped at `--limit` (300 s) or when the four folders grow by more than `--grow` MB (50). The first run writes
  `editor-run-baseline.json`; every run first deletes the `.tbl`, `.bak` and `.int` files of the four folders that are not in it, one by one.
- Output: the new and changed files, `files.txt`, the agent's answer, PNG copies of the run's captures.
- Results and the scenarios: `src/rust/notes/editor-trial.md`, sections 5 and 6.
- Compare with the golden traces only with `#ini Display GameWidth=1024` and `GameHeight=768`: the automatic size shows other ground under a fixed pixel
  (**Observed** 2026-12-25).

### Round 17: the settings window and the editor for players (added 2026-12-25)

| Tool | What |
|---|---|
| `tools/settings-window-test.ps1 -Rust EXE [-C EXE] [-Out DIR] [-Shots] [-Part P]` | the Rust game's settings window against `SummonerFixConfig.exe`: the same clicks in both, by window messages, must write the same ini byte for byte; then the Rust window alone (no ini, bad values, undo) and whether every text fits at 100 to 200 %. About 45 s; needs no game files |
| `node tools/editor-player.mjs --game DIR --exe NAME --out DIR [--case LIST] [--sum]` | the editor as a player has it: input by `[Editor] Enabled` and not by agent mode, packed files, a file another program holds open |
| `node tools/editor-unchanged.mjs --game DIR --exe NAME --out DIR SAVE:LEVEL:SCRIPT ...` | the no-edit check: load, Save, load in a new process, Save again; lists every value that changed. `--compare A B` compares two files |
| `node tools/editor-values.mjs OUTDIR --game DIR` | after `editor-values.txt`: do the saved scripts say what the packed ones say (positions, levels, types, teams, held items)? |
| `node tools/check.mjs --quick --list-keys` | every key of `summonerfix.ini` with who reads it; a key that neither the game nor SummonerFix reads is an error in the normal run |
| agent command `configkey` | opens the settings pages in the game as `F10` does, without the key press (until round 19 the settings window) |

New scenarios in `tools/repro/`: one for each bug of the editor (`editor-c220-*`, `editor-g220` to `editor-g227-dead`, `editor-k220*`), `editor-save-load` (Save, then
Load in one session), `editor-clean` (packed files only), `editor-level`, `editor-values`, `editor-window-*` (the creature window's OK),
`editor-ctrl-s` and `editor-hud-keys` (the editor's keys and the game's), `editor-ambient-rename*`, `editor-no-create-back`. A test folder for them must be
private to one run at a time: a slot of a shared lock does not protect it.

### Round 18: declarations against functions (added 2026-12-25)

`node tools/extern-check.mjs` (4 s, section 6 of `check.mjs`) compares every `extern` declaration of the Rust game with the function or static it names: number of arguments, kind and width of each argument and of the
result, size of a static. The compiler only compares declarations with each other. Exit 1 on a real mismatch or a name defined nowhere. Without the `windows-sys` sources on the disk the Win32 names are not judged.
Scenarios `tools/repro/r18-*.txt`: one per bug fixed in the round; the one of G7 needs the prepared file named in its header.

### Round 19: battles and the settings page (added 2026-12-25)

Agent commands of the 64-bit Rust game, agent mode only:
- `battle spawn N KIND TEAM DX DZ [LEVEL] [SPACING] [LOOKDX LOOKDZ]` places N fighters of a kind beside the leader (`~` for a space in a name); `battle mask TEAM HEX`, `party TEAM [HEX]`, `hunt 1|0`, `awake 1|0`, `order NAME`, `status`, `list [TEAM|all]`,
  `kinds [FIRST]`, `room`, `story`, `empty` (the level's own creatures), `clear` (the fighters), `perf on|off` (wall time of each frame). Every line also goes to `agent\battle.txt`. `hunt`, `awake` and `perf` need `[Debug] FixedFrameTime`.
  Scenarios: `tools/repro/battle-*.txt`; what they showed: `src/rust/notes/r19-battle.md`. When you time a battle, take a capture and look whether the battle is in the picture.
- `applysetting [KEY VALUE ...]` changes display settings in the running game (`-` is an empty value: the default), all or nothing, without writing the ini; `applysetting fail N` lets the next N swapchains fail (Vulkan).
- `skirmish start SETUP | status | end | again | change | menu | list | save | party` runs the battle mode (`src/rust/pathfinding/src/skirmish/`; setups in the folder `skirmish\` beside the ini); `setup` opens the setup screen, `fit` measures its texts; for tests also `play 1` (a test player that casts), `play 2` (one that moves and uses weapons), `cast`, `castby`, `strike`, `refill`,
  `slay`, `near`. A battle starts from the main menu, so `repro-run.mjs`, which loads a save, cannot play one.
- `[Debug] OldMultiplayer=1`: the main menu keeps the Multiplayer button and its message, as the golden traces have it. Scenarios that show the main menu carry it.
  It takes 7 words, so at most three settings in one line; what is left over is ignored (2026-12-30). Since round 22 also `Display.PixelLight`, `Shadows`, `AmbientShade`, `Glow`, `Mipmaps` and `AnisotropicFilter` under Vulkan.
- `photo`: the photo mode's camera, or why the mode cannot begin (round 22). While it is on, `waitframes` counts its own pictures and an `atframe` cannot pass, because the game's frames stand still.
- `book` (Rust game, 2026-12-31) counts what the encyclopedia knows; `book list` writes all of it, `book entries` the story flags and things the hints look at and the finished entries with every hint, into `agent\book.txt`; `book blind` ignores what was recorded and uses only
  what an older save gives away; `book tables` reads the conversation tables again. **The lists are the game's text: never commit them.**
- `settingspage 1|0|PAGE|old|fit` opens and closes the settings pages or opens one of them; `old` opens the original Options screen (screen 12); `fit` measures whether every text of the table fits.
  `[Debug] OldOptions=1` lets `F2` and the Options buttons open the original screen; scenarios that test it have `#ini Debug OldOptions=1`. Scenarios of the pages: `tools/repro/settings-*.txt`. In frame mode a posted key types no letter: use `postmsg 102 CODE 0`.
- Internal: `[Pending]` in `summonerfix.ini` holds the old values of settings that wait for a restart; `-after PID` makes a new start wait for the old game to end.
- `level` starts a new game in memory (the story in it is gone); `exitto` keeps the party.

### Round 20: saves, mods, the save editor (added 2026-12-26)

- `node tools/saveedit-compare.mjs [--tables FILE.vpp] [--seed N] [--saves N] [--only TEXT] [--quick] [--no-build] [--limit SECONDS]` compares the save editor's engine in Rust (`src/rust/pathfinding/src/save_edit/`) with the C one
  (`src/saveeditor/`): every test save, every field, damaged files, random edits; about a million cases in a minute or so. Exit 1 on a difference. It needs `CLANG_DIR` and cargo; in a worktree name the main checkout's `Summoner/tables.vpp`. Run it after a change to either engine.
- `node tools/mods-test.mjs` makes test mods from a test folder's own files (never commit those); `pack OUT.vpp FILE...` writes an archive for a mod.
- `[Debug] OpenTrace=FILE` lists every file the game looks for and opens, in order (`FileTrace` has only written files and parsed tables).
- Agent commands: `modfile NAME|reread` (which mod a file comes from; look at the mods again), `saveedit rows|fit` (the save editor's open page as text; texts too wide for their place).
- Scenario `tools/repro/quicksave-slots.txt`: three quicksaves in turn. To play an older scenario as before round 20: `#ini Game QuicksaveSlots=1`, `#ini Game ItemComparison=0`, `#ini Game LootKey=none`.
- `node tools/editor-undo.mjs`: the script editor's undo in a running game: each kind of action alone, and random sequences of actions, undos and redos; the saved files must equal those of the actions left standing.
- `node tools/editor-levels.mjs`: opens each of the 134 levels from the editor, edits, undoes everything and saves; the bytes must equal a Save before the first action.
- `node tools/editor-mods.mjs --game DIR --exe NAME --out DIR [--cases LIST]`: Save into a mod with mouse and keys, compared byte for byte with a plain Save; refusals too. DIR and NAME must say "editor"; about 15 s a case.
- Agent commands `editor ...` (listed at the head of `src/rust/pathfinding/src/harness/editor.rs`), among them `editor kinds`, `editor do KIND A B` and `editor place [game|auto|mod NAME|new NAME]`. Scenarios: `editor-undo-buttons`, `editor-levels-visit`, `editor-questions`.
- `settings-mouse` flips a value in `summoner.cfg` at each run: compare runs that start from the same file.

## `tools/repro-run.mjs` and `tools/trace-diff.mjs` (repeatable runs)

Added 2026-12-12 ([Repeatable runs](future/repeatable-runs.md)). With the `[Debug]` keys below, two runs of the same
64-bit exe, save and frame-numbered agent script play out the same frame for frame, and a per-frame state trace
shows the first frame where two runs, or two builds, differ.

```
set SUMMONER_GAME=C:\path\to\test folder
set SUMMONER_EXE=Sum-exp-clang-x64.exe
node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt --out a.txt
node tools/trace-diff.mjs a.txt b.txt          # identical, or the first divergent frame, object and field
```

`repro-run.mjs` is build-agnostic (any exe with these keys, any test folder: `--game` / `--exe` or `SUMMONER_GAME` /
`SUMMONER_EXE`). It backs up `summonerfix.ini` to `summonerfix.ini.before-repro` (and refuses to start while that file
exists, the sign of a run that did not finish), sets the keys in the first `[Debug]` section plus `[Game]
SkipIntroMovies=1` and `[Experimental] Autosave=0`, copies the save to `savetest\repro.sav`, starts the game
(`agent.mjs start`), sends `loadsave repro.sav` and the scenario as one script, waits for the last frame, stops the
game, restores the ini and copies the trace to `--out`. It prints the party at the end and any `LATE` or unknown
command as a problem (exit code 1).

| Option | Meaning |
|---|---|
| `--save FILE`, `--script FILE`, `--out FILE` | the save, the scenario (agent commands with `atframe N` / `waitframes N` between them; `#` comments), the trace's copy |
| `--frames N` | the frame to stop at (default: the script's last `atframe`) |
| `--seed N` | `FixedSeed` (default 12345) |
| `--dt T` | `FixedFrameTime` (default `1/60`) |
| `--pace` | `FixedFramePace=1`: real time per frame (the state is the same either way) |
| `--every N`, `--dump-from A --dump-to B` | full dumps every N frames (default 60), and every frame from A to B |
| `--rand` | `StateTraceRand=1`: the callers of each `rand` call per frame |
| `--before "CMDS"` | commands run before the load (e.g. `wait 40000` in the main menu) |
| `--log FILE` | the agent's whole answer to the scenario (every command's output: `party`, `flag`, `npcdead` ... lines; added 2026-12-13) |

In a scenario file (2026-12-13, later): a line `#ini SECTION KEY=VALUE` sets that ini key for the run, restored with
the rest afterwards (for example `#ini ConsoleKeys Numpad1=ghost_combat`, so `postkey Numpad1` runs a console
command); a comment starts with `#` at the start of a line or after white space, so a name such as `Iron Golem#1`
keeps its `#` (before, everything after any `#` was dropped).

`trace-diff.mjs A B [--max N] [--epoch N | --first-epoch]` compares two traces epoch by epoch (an epoch starts at each
agent `loadsave`, the trace's `E` line). **Correction (2026-12-16, round 7, found by the game agent):** until then it
compared only the first epoch, so a scenario that loads a save again (on that date `ikaemos-hover`,
`writer-files-save-reload` and `writer-files-save-reload-console`) was compared only up to that load. Now each epoch is
compared on its own (`epoch i: ...` lines, then `identical: all N epochs`), different epoch counts are a difference,
`--epoch N` compares one epoch and `--first-epoch` is the old behaviour. Observed: a party value planted at frame 900 of
epoch 2 is reported by the new default and missed by `--first-epoch`. Within an epoch it compares the frames both have:
`identical: N frames`, or the first divergent frame and the parts of its line that differ (rand, clocks, game state, camera, party,
living characters, other objects; since 2026-12-13 also AI, combat records, status effects and spells, inventory, story
flags, level script world), the first frame where the game state differs, the `R` lines of that frame if
present, and from the dumps before and after it the characters and objects (by handle), their AI and combat records,
the script objects (by index), the spells, inventory, story, level and camera lines, and the fields that differ
([the widened trace](future/repeatable-runs.md#the-widened-trace-2026-12-13)). Older traces without the new parts
compare as before. With `StateTraceScripts` (2026-12-15) it also compares the `w` / `q` / `e` columns (script
variables, cutscene queue, script triggers and events), the `T` event lines (`identical` then needs them equal too;
when different, it prints both runs' events at the divergent frame and the first frame where the events differ) and
the `W Q E Y J Z` dumps, and names the save's flags, ints and floats by their name hashes (`N` lines) against the string
literals of `src/decomp/game` (`src/rust/notes/scripts-check.md`). Exit
code 0 identical, 1 different. *Since 2026-12-16:* two traces of different lengths are `different: the lengths differ`
(exit 1), even when every common frame agrees, because a run that crashed early must not count as identical (round 5
counted `items-popup` that way). `--common` gives the old verdict over the common frames.

The keys (first `[Debug]` section): `FixedSeed=N`, `FixedFrameTime=1/60` (or ms), `FixedFramePace=1`, `StateTrace=1`,
`StateTraceFile` (default `agent\statetrace.txt`), `StateTraceEvery` (60), `StateTraceDumpFrom` / `StateTraceDumpTo`,
`StateTraceLast`, `StateTraceRand`, `StateTraceScripts` (2026-12-15, off by default: the level scripts' own state, the
`w q e` columns, `T` / `N` lines and `W Q E Y J Z` dumps; with it off the trace is byte for byte as before; set it for one
run with a `#ini Debug StateTraceScripts=1` line in the scenario). `FixedFrameTime` also switches the agent to frame mode (`atframe`, `waitframes`;
`click`, `key`, `postkey`, `drag` and `wait` become frame steps; see the agent commands below and the page). The
fixed seed, the fixed frame time and the epoch exist in every fixed and experimental build; the trace and frame mode
in the clang builds' host.

**Parallel runs (2026-12-16):** `[Debug] MultiInstance=1` (64-bit build, off by default) skips the game's
single-instance check (`os_init` in `vsdk/unnamed_os_0x530b90.cpp`, under `MODERN_BUILD`; the shipped bytes do not
change, strict sweep 0 lost). With it, two test folders, each with its own exe name (agent.mjs finds and stops the
game by exe name) and its own ini, `agent\` and `savetest\`, can run `repro-run.mjs --game DIR --exe NAME` at the
same time. **Observed:** `walk-masad` (4,800 frames) gave the same trace solo and in both of two runs started
together. On this machine (8 cores, integrated GPU) two runs together took 18 s against 10 s for one, so the gain is
about 10%, not double.

**The settled reference build (2026-12-16):** `link-build ... --define SETTLE_UNINIT` gives a plain build that
sets the original's never-written reads to the values the Rust builds use (no configuration defines it):
- `blend_bone_keys`' quaternion (identity; the same as `CI_RESULT_IDENTITY`);
- conversation's `side.y` (0);
- `combat_cast_frame`'s target list (zeroed);
- skeleton's four reads (identity or zeros);
- the footstep's pitch, `Character::play_footstep`'s `frequency` when `snd_get_frequency` fails (0; also under
  `RUST_OBJECTS`; found by the sound log, src/rust/notes/sound_log.md).
- the Khosani lab's flipper number when `sscanf` converts nothing (-1) and `$badplace`'s position when the navpoint
  is missing (zeros; both added 2026-12-16 by the retirement pilot: the Rust had them since round 1, the reference
  build did not);
- two reads in the level-script machinery (ls_core, 2026-12-16): the door console commands' `lobj *` (NULL) and
  `write_party_state`'s summon name (zeroed: up to 31 bytes of every save were stack garbage, so plain saves can
  differ from `--rust` saves there; src/rust/notes/ls_core.md);
- two in `script_internal.cpp` (ls_common, 2026-12-16): `script_parse_objects`' trigger buffer on the `+No create`
  path, and `script_object_spawn_at_navpoint`'s position and orientation when the start navpoint is missing (zeros;
  src/rust/notes/ls_common.md);
- three from rounds 1-2 that the first list missed (added 2026-12-16, after round 6's scenarios): pathfinding's `u`
  in `pf_sweep_test_wall` (NaN), when a zero-length or parallel move leaves `seg2d_intersect_params` without writing it;
  `pf_graph_search`'s `goal_entry.flags`, `goal_node.flags` and `goal_node.layer` (0, 0, -1); ai_think's attack-slot
  direction `sd` (zeros). The first was found by `writer-ls-sewerboss`: the original's stack held 0 there, which
  counted as a corner hit and pushed a standing Bacite Shaman 0.015 units on its first frame in the sewer.

Since 2026-12-19 (round 11) it also settles the weapon tag position in `combat_get_weapon_tag_position` (the bone a hit effect is
attached to when the weapon's mesh lacks the tag; `src/rust/notes/combat.md`) and the texture coordinates `gr_opengl_tmapper` never
writes (`src/rust/notes/gl_backend.md`).

Rust-port scenarios are compared against it, so that known garbage does not hide new differences; check mode and the
dual calls still use plain. **Observed:** the seven round-5 scenarios that differed between plain and `--rust` are
identical to `--rust` on this build, in every frame.

**The sound call log (round 6 pilot, 2026-12-16):** `[Debug] SoundTrace=1` (64-bit `FIXED_BUILD` builds, off by
default; `modern/sound_trace.cpp`) writes one line per call the game makes into the sound library (the snd_* layer,
the emitters, EAX: sample, volume, pan, position, sig, channel, results) to `agent\soundtrace.txt`, with the trace's
frame numbers, until `SoundTraceLast` (default `StateTraceLast`). `repro-run.mjs` does not copy it: copy it after the
run. `node tools/sound-trace-diff.mjs A B [--top] [--no-results] [--skip NAME] [--all]` names the first call that
differs and whether only a sound-system answer (device or real time) differs. **Observed:** two plain runs identical
on `walk-masad` by default and on the Undead Rider with `--top --no-results` (real-time answers change the game's own
sound calls there); the settled build identical to `--rust` on both; the log depends on the sound device and setting.

**The device log (round 9, helper_sound, 2026-12-17; `src/rust/notes/ds_trace.md`):** in every 64-bit build the
sound units call DirectSound, ACM, mmio and the multimedia timer through small C functions (`modern/ds_shims.cpp`,
`ds_shim_*`; the COM interfaces as proxy objects whose vtables are the shims), which the Rust port calls too.
`[Debug] DsTrace=1` (64-bit `FIXED_BUILD` builds, off by default) writes one line per call to `agent\dstrace.txt`
(`DsTraceFile`; `DsTraceLast`, default `StateTraceLast`; `DsTraceBeforeEpoch`): frame, thread (`m` the game, `t` the
stream timer), method, object by kind and creation order (`B12`, never a pointer), arguments, result, out values, data
as hashes, and a hash per 64 KiB of each mmio file's and ACM stream's data. Copy it after the run, as the sound log.
`node tools/ds-trace-diff.mjs A B [--no-results] [--no-queries] [--strict-timer] [--skip NAME] [--all] [--last N]
[--raw-ids] [--mmio-blocks]` compares the game thread's calls in order (first difference classed `answer` / `result` /
`call`), the timer thread's calls without the refills whose number depends on real time, and the ACM streams' decoded
data blocks where both runs have them; ids are renumbered by first appearance. `--no-results` drops results, the
device's real-time answers and the channel ends (stop, release) that follow them. The shims also hold the sound lanes'
check-mode recorder (`ds_shim_rec_*`, `ds_shim_replay_*`, per thread). **Observed** 2026-12-17: unpaced runs go about 5
times faster than real time, so by default two plain walks differ at a `?dsb.get_status` answer; with `--no-results`
two plain walks, settled against `--rust` (walk, and the Undead Rider paced with `repro-run --pace`) are identical; a
planted fault in the ds layer (volume - 1) is caught at frame 1 and not by SoundTrace or the state trace.
**A gap (Observed 2026-12-18, the lead):** the data blocks hash what the converter (ACM) and the mmio files produced,
not the bytes a stream refill copies into the sound buffer (a refill unlocks more than ACM wrote, and the rest depends
on the play cursor). So a fault in that copy is not seen: `SNDSTREAM_PLANT_FAULT_ACM` (the first byte of each copied
chunk + 1; 40 Rust calls of `snd_stream_fill_acm` in `walk-masad`) gave an identical log with and without
`--mmio-blocks`. The sndstream module's check mode and difftest compare that copy (src/rust/notes/sndstream.md).
*Closed 2026-12-18 (round 10):* `b wrt` lines hash exactly the bytes each ACM refill copies, per stream in blocks of
16 KiB, and `ds-trace-diff.mjs` compares them. **Observed** on `walk-masad` with `--no-results`: that fault is caught
(4 streams differ) and only by these lines; two settled runs, and settled against `--rust`, are identical.
`[Debug] DsReadBack=1` (needs `DsTrace`) asks the device back after each Set call (volume, pan, frequency, format, the 3D buffer's and
the listener's values, an EAX property) and writes the answer on the Set's line after its result: ` rb 0x<hr> <values>` (2026-12-22).

**Observed** 2026-12-12: the Undead Rider scenario identical over 6,000 frames in 6 runs (one paced, one after 2,400
extra menu frames) and over 12,000 frames in 2; the walk scenario identical over 4,800 frames; `--seed 54321`
diverged at frame 1 (rand) and 2 (characters); a click one frame later at that frame; the `--rust` build identical to
the C++ build on both scenarios.

### The save list's files, and the save check pair (round 9 writer, added 2026-12-17)

- `node tools/savetest-setup.mjs setup|setup-future|setup-future3|restore|show GAMEFOLDER` gives two test folders the same
  `savetest\` for the save / load screen scenarios (`tools/repro/writer-saveload-*`): `setup` moves the folder's saves
  except repro.sav into `savetest-aside\` (nothing deleted) and copies testsaves/01..10 in as w01..w10.sav with fixed
  file times (2026-12-01 12:01..12:10; `setup-future`: 2030-01-01, newer than any run, for the -v2 scenarios, which
  then select only fixed-time rows: the screen draws only the selected row's time, game/new_saveload.cpp;
  `setup-future3`: w09 / w10 are pt-03 copies, the rows writer-saveload-playmenu-v3 loads);
  `restore` deletes exactly w01..w10.sav and moves the others back. The Load list then has 11 rows, more than its page
  of 9, so its arrows, wheel and thumb act. **Observed** 2026-12-17: the game agent ran it around every
  writer-saveload run in both slots; with `setup-future` / `-future3` the save screen's state and screen traces
  repeat in both epochs (writer-saveload-mainmenu-v2, -playmenu-v3).
- `bash tools/save-check-pair.sh EXE_A EXE_B OUTDIR` (inside one game slot, from the checkout): the input
  `tools/repro/save_check-load.txt` needs. For each writer build it plays `save_check-saves.txt` with the file
  trace, extracts the frame-1,400 save (`file-trace-diff.mjs --extract 2`), loads it in both builds with
  `save_check-load.txt`, and compares the loaders' state traces and saves. **Inferred**: written 2026-12-17, not run.

## `tools/hybrid-build.mjs` (the hybrid game)

Added 2026-10-18. It compiles `src/decomp` files with VC6 into a DLL whose functions replace the original ones
inside the running Sum.exe, so decompiled code runs in the real game one file, or one function, at a time. SummonerFix
loads the DLL when `[Hybrid] Dll` names it (`src/summonerfix/hybrid.c`) and writes a `jmp` at the start of each
replaced original. Everything else (the other functions, the globals, the C runtime) stays the game's own. See
[Decompilation plan](decomp-plan.md), "The hybrid game".

```powershell
$env:VC6_DIR = 'C:\path\to\VC98'
node tools/hybrid-build.mjs src/decomp/game/new_credits.cpp            # one file -> build/hybrid/hybrid.dll
node tools/hybrid-build.mjs src/decomp/game/*.cpp src/decomp/vsdk/*.cpp --out build/hybrid-all
node tools/hybrid-build.mjs src/decomp/game/new_credits.cpp --only 0x408620   # inject one function
```

Copy `hybrid.dll` into the game folder and set `[Hybrid] Dll=hybrid.dll`. Without rebuilding, `Skip=0x408620,...`
leaves functions original and `Only=<file>` replaces only the addresses the file lists (for a search: build the
whole tree once, then halve the list until the one function that breaks something is left). The log says how
many functions were replaced. Functions SummonerFix patches (any `PatchBytes` inside them) and ranges its hooks
recognise their callers by (`KeepOriginal`, display.c) stay original, so no fix is lost.

| Option | Meaning |
|---|---|
| `--only 0xADDR,...` | inject only these functions; the others of the files stay the original |
| `--out DIR` | output folder (default `build/hybrid`) |
| `--force` | link even with names that have no address (calls to them jump to 0; for experiments only) |
| `-v` | list every global kept in the DLL and every function too short for the jmp |

**Coverage.** With `[Hybrid] Coverage=1` the loader sends each replaced function through an 11-byte stub
(`inc dword [counter]; jmp function`), and the agent command `hybridcov NAME` writes `agent\NAME.txt` with
`0xADDRESS calls` for every replaced function. `node tools/hybrid-coverage.mjs <file>... [--list ran|never]` joins
one or more of these files with `src/decomp/vc6-matches.txt`: of the functions that do not match byte for byte,
which a run executed (tested in the game when the run's checks passed) and which none did (the scenarios to find).

**`tools/hybrid-test.mjs`** runs the checks the hybrid work uses. It needs `SUMMONERFIX_INI_BACKUP` (or
`--ini-backup`) naming a copy of the game's `summonerfix.ini`, which it puts back after each run, and works only in
`Summoner/savetest` (`[Debug] TestSaves=1`); the player's own saves are never touched.

| Command | What it does |
|---|---|
| `session [KEY=VALUE@Section ...]` | start the game in agent mode on the newest test save with those ini keys (the stale `agent\cmd.txt` of a killed session is removed first: it would run at the next start) |
| `scenario <dir> <tag> [--runs 3] [--level NAME:SCRIPT \| --steps "..."]` | the scenario (a level change with the full party by default, or agent commands) on the original game `--runs` times and on the hybrid once; a quicksave after each (on the hybrid the coverage dump follows it, so the save chain counts) (`savetest/quicksave.sav`, back-dated so the next session loads the same save), copied to `<dir>/<tag>-orig<N>.sav` / `-hyb.sav`, then `compare` |
| `compare <dir> <tag> [--runs 3] [--show 25]` | the hybrid's save against the original runs, dword by dword after the thumbnail: a value that varies between the original runs may vary as much in the hybrid; LENT records are walked (party members' records are 8 bytes longer) and named by record, type and name hash |
| `search <orig.sav> --level NAME:SCRIPT --region lo-hi\|a,b,c [--majority]` | the halving search over `[Hybrid] Only` for the functions that change the given save bytes; `--majority` counts a step as failing on two of three runs (for a difference that comes and goes) |

Three original runs are the minimum: NPC positions and timers vary between runs of the original.

**Dual calls** (`src/summonerfix/dualcall.c`). `[Hybrid] Dual=<file>` lists functions to check against the
original on the game's own calls, for code where a whole run cannot be compared (a fight never plays out the same
twice). For the first `DualSamples` calls of each, the checker copies the game's data (Sum.exe's `.data`/`.bss`,
44 MB), the caller's stack above the arguments and the C runtime's `rand` state; calls the original (its first
5 bytes restored for the call) with the caller's registers and arguments; keeps the result (memory, `eax`, `st0`,
the bytes the callee popped, `rand`); puts the copies back and calls the decompiled function the same way; and logs
each difference as `dual: 0xADDR call N differs` with the memory ranges, or `... same`. The game continues with the
decompiled result. Sound is switched off for the two calls (`snd_disabled`), and state the two calls cannot share
is left out of the comparison and of the restore: open files, OpenGL texture ids, the sound and music streaming
that another thread writes, the C runtime's own data (its heap bookkeeping, locks, FILE and atexit tables: putting
it back would rewind the heap under blocks allocated meanwhile), the frame clock and the AI profiler.
`DualIgnore=ADDR:LEN,...` adds ranges. Both calls run on a virtual clock (`QueryPerformanceCounter`,
`timeGetTime`, `GetTickCount` start where the real clock stood and advance one step per read, restarted for the
second call), and the frame clock's state is put back afterwards. The list file has one function per line,
`0xADDRESS kind`, the kind from `hybrid.txt`'s second column (what the function returns, from its mangled name:
`v` nothing, `f` a float in st0, `b` a bool or char in al, `s` a short in ax, `i` eax), so only the real return
value is compared. Heap memory is not copied: functions that load files, construct or destroy objects, or
allocate or free memory must not be listed (a constructor and a level loader hung or corrupted the heap in
tests). `[Debug] TraceDual=1` logs the start of each check, which names a call that never returns. A check costs
about 20 ms. Calls made inside a check run unchecked (no nesting), so a callee listed with its caller is checked
only where something else calls it; listing both also produced a false difference once (`spell_probe_ground_point`
with `get_node_world_transform`, 2026-10-18): check a function and its callees in separate runs. Keys the agent
presses during a check can land in one of the two calls (`key_down_state` and its counters differ): not an error.

How the objects are rewritten (all in the COFF symbol table; the code is VC6's as compiled):

| Symbol | Becomes |
|---|---|
| a decompiled function (`// 0xADDR` marker) | kept, and exported through an alias `f_<address>_<size>` (the size of the original, so the loader can see SummonerFix patches inside it) |
| every reference to a decompiled function, from any object | its **original** address: the call goes through the loader's jmp, so `Skip` / `Only` decide for each function on its own (the function's own symbol stays: an inline function's COMDAT section needs it) |
| an undefined name (another file's function or global, a CRT function) | absolute, with its Sum.exe address: the tree's address comments (sources and headers, `// folded (0x...)` and folded-declaration comment blocks), else `symbols/sum.symbols`, else Sum.exe's import table (`__imp__Name@N` -> the IAT slot) |
| a name another object of the same build defines | left alone: the linker joins them |
| a global, function-local static (`static T x;  // 0xADDR`) or its construction guard (`(guard 0xADDR)`), a table whose comment block starts with its address, a global named after its address | absolute: the game's own variable |
| in a function that byte-matches (listed in `vc6-matches.txt` and checked again against Sum.exe at build time), every reference to data (strings, floats, globals) | the address the original has at the same offset: the game's own data, including data SummonerFix patched. A listed function that no longer matches is reported and keeps its data in the DLL |
| other constants (strings, floats of non-matching functions; jump tables) | stay in the DLL |

Functions the shipped Sum.exe has edited in the file stay original: the no-CD edit in `cd_find_drive` and
`cd_set_root` (DECISIONS.md D2600), which the decomp writes unpatched, so their decompiled form asks for the disc.

Three linker facts it works around (**observed** with LINK 6.00):
- LINK adds the image base to an absolute symbol in a `rel32` relocation (a call), as if it were an RVA. Each such
  call is pointed at a shadow symbol of value `address - base`.
- LINK reads an absolute symbol that is static (storage class 3) as 0, in `dir32` relocations too. Those symbols are
  made external under a unique name.
- A static function cannot be exported by name, and thousands of `/EXPORT` options overflow the command line: every
  injected function gets an external alias `_f_<address>_<size>`, listed in a `.def` file.

The DLL has no entry point, no imports, no C runtime and no relocations (`/FIXED /BASE:0x50000000`; `binkw32.dll`
sits at `0x30000000` in Sum.exe). The build reports names with no address (the link fails unless `--force`), globals
that keep a copy in the DLL (`hybrid-globals.txt`: harmless for a constant table, a divergence for a variable), and
names that got an address of the wrong kind (a function outside the code, data inside it), and global variables (`.bss`, not function-local statics) that have no address: replaced and original functions would each use their own copy, so give them one. Originals shorter than
5 bytes stay original.

## `tools/agent.mjs` (agent mode)

Plays the game from scripts, through SummonerFix's agent mode (`[Debug] Agent=1`,
`src/summonerfix/agent.c`). The real mouse and keyboard are not used:
- key presses go into the game's `key_mark`, mouse buttons into `mouse_mark_button`;
- the cursor position replaces the real one in the `ScreenToClient` hook;
- screenshots come from the back buffer;
- the game is kept "in the foreground", so it does not pause.

```
node tools/agent.mjs start [--width 1366]    # set Agent=1 in the game's ini, launch, wait until ready
node tools/agent.mjs run "info; click left 858 368; wait 1500; key I; wait 1000; capture inv"
node tools/agent.mjs shot [name]             # screenshot -> Summoner\agent\name.png
node tools/agent.mjs stop                    # quit (kill after 15 s)
```

`start` returns once the main menu is up with no movie open (`movie_bink_handle` NULL), pressing Esc to skip the
intro movies (2026-10-25). The main menu sets state 1 before it plays them, and the builds with an OpenGL movie path
(the fixed builds, the 64-bit exe) play them while the original under OpenGL does not, so fixed-time clicks after
`start` landed in the movie in those builds and the save checks loaded no save.

**Commands:**
- `key NAME [ms]`, `keydown NAME`, `keyup NAME` (straight into `key_mark`);
- `postkey NAME [ms]`: a real `WM_KEYDOWN`/`WM_KEYUP` posted to the game window, for window-message paths such as `[ConsoleKeys]`;
- `postmsg MSG WPARAM LPARAM` (hex): any window message, e.g. `postmsg 20b 10000 0` for side button 1 (`WM_XBUTTONDOWN`). A posted `WM_MOUSEMOVE` (200) does not move the cursor, the game asks Windows for it: use `move`;
- `speedkey 1|0`: acts as if the speed key were held or released (the real key is read with `GetAsyncKeyState`, which agent mode cannot set);
- `move X Y`, `click [left|right|middle] [X Y] [ms]`, `down/up BUTTON`, `drag X1 Y1 X2 Y2`;
- `wait MS`, `capture NAME` (half size: every second pixel each way, the size agent coordinates are in);
  `capturefull NAME` (every pixel of the window; the in-source host of the clang builds only, 2026-10-26);
- `info` (game state, screen, fps, cursor), `peek ADDR [N]`, `poke ADDR BYTE` (**one byte** of writable game
  data, hex: an int takes four pokes, and `poke ADDR 10000` writes 00; used to test the script editor flag), `quit`;
- `flag NAME [0|1]` reads or sets a story flag of the current level (`savegame_get_flag` / `savegame_set_flag`),
  `navgoto NAVPOINT` puts the party on a level navpoint (for example `$end2trig`),
  `npcgoto NAME` puts it 4 units from a level script character (`script_object_find_character`; the name may contain spaces, for example
  `Luminar`) and prints where that character is. Testing only. Since 2026-11-06 both go through the game's own
  teleport, `party_teleport_to` (`0x439750`): the current character on the navpoint's or the character's layer, the
  others lined up 0.75 apart, `camera_reset_to_player`. Before, they wrote only the current character's position:
  its layer stayed, the others and the camera stayed behind, and saves made after them had a leader stuck in a pit
  or on a ledge, or followers 100 units and more away (`testsaves/README.md`);
  `posgoto X Y Z LAYER` (2026-11-06) moves the party the same way to a point and layer, for example a follower's
  position read from a save; it repaired the test saves above (both agents; SummonerFix's run in game, the clang
  host's built but not run). In combat mode a single click on the ground does not move the leader; a double click does;
- `level NAME SCRIPT` changes level as a level exit does (`game_change_level`, run on the game thread), for example
  `level IonaEXT02 IonaEXT02_v2`. Unlike the `play_and_load_cutscene` warp it loads the level's own script
  characters, so story bosses are there. Start it from a loaded save: from a cutscene warp the load crashed in
  `skeleton_read_tag_record` (2026-10-17);
- `goldpile N` leaves a loose gold pile of N gold 2 units beside the current character (`item_create_by_name("Gold")`,
  `item_obj_spawn`, on the game thread; the object's address is in the log). For G40;
- `pad LX LY RX RY BUTTONS [MS]` feeds a synthetic XInput controller state through SummonerFix's controller code for MS ms (default 100): sticks -32768..32767, BUTTONS the XINPUT_GAMEPAD mask in hex plus 10000 for LT and 20000 for RT. Works with `[Controller] Enabled=0`; see [SummonerFix](summonerfix/index.md#controller-gamepad-support-controller) (2026-10-21, not yet run). In a rebuilt exe (its `.fixes` lists `Controller`) SummonerFix forwards `pad` to the
  exe's own controller code (`experimental/controller.cpp`, exports `ExpControllerSetSynthetic` /
  `ExpControllerSyntheticDone`), and since 2026-11-03 the in-source host of the clang builds has `pad` too, calling the
  same code (fixed and experimental configurations only). *Correction, 2026-11-03:* an earlier note of the same day
  said no rebuilt exe's controller could be driven from a script; that missed the forwarding in `controller.c`;
- `summon SPELL` raises a summon for the current character, 2 units beside it, as the summon spells do
  (`summon_create(cur_character, pos, layer, SPELL, -1)`, game thread; `cur_summon` is in the log). SPELL is the
  decimal index in `spells.tbl` order (38 golem ... 45 mist elemental ... 53 forest dragon). The summon then waits
  for its appearance effect before it emerges, as after a cast. Used to reproduce C317 (2026-10-20). Since 2026-11-03 it refuses when no Player record is free (five: four heroes and a summon), where the game itself would stop with "No more player slots".
  Since 2026-12-29 the Rust game also refuses during a cutscene whose script animations are in the summon memory: the new creature overwrote them and
  the game crashed (**Observed**, `combat-golems.txt` in a 1366x768 window; the C++ builds still do). A cast cannot reach this
  ([notes](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/r21-summon-crash.md)). Clicks in a scenario are pixels, so another window size can move a cutscene onto a later command;
- `npchp FRACTION NAME` damages a level script character (a boss, by its script object name, e.g. `Giant Salamanka`)
  down to FRACTION of its base max HP, through `character_add_hp` as `npckill` does, so a boss passes its HP stages one
  at a time and its stage checks and transition cutscenes run as after real damage (game thread; HP before and after in
  the log). Used for the boss progression runs of 2026-10-20;
- `firewall N [START] [summon]` places N walls of fire (spell `0x1d`, `spell_place_ground_effect`) in a row, the first START units (default 6) beside the current
  character, cast by it or with `summon` by the active summon (game thread; the count placed is in the log). Used to show that C270 cannot happen and to reproduce G270;
- `spellhit TARGET SPELL POWER` runs `living_entity_get_hit_by_spell` on the character at TARGET (hex address,
  from `peek 5fcc88` after selecting it) with spell SPELL (hex) and POWER, cast by the current character with source
  type 6, as special abilities are applied (game thread). For G100, `spellhit 90a4e8 3e 100`;
- `flagl LEVEL NAME [0|1]` reads or sets a story flag of any level (the `level_script_table` index, as in savedit);
- `calli ADDR A [B]` calls a cdecl game function with integer arguments on the game thread and logs eax (G32:
  `calli 4a2480 0x58`, `boss_species_mounted_stage`);
- `call0 ADDR [N]` calls a void game function with no arguments N times on the game thread and logs
  `level_filename` / `level_script_name` after each call, then restores the three level names (for the world map
  encounter pickers, G6: `call0 4fc4b0 40`);
- repeatable runs (the in-source host, 2026-12-12; [Repeatable runs](future/repeatable-runs.md)): `loadsave FILE`
  loads a save of the save folder as the Load screen does (with a repro key set: the epoch, frame 0); `frame` prints
  the frame counter; with `[Debug] FixedFrameTime` the agent is in frame mode, where a script runs on the game thread
  at the frame boundary, `atframe N` and `waitframes N` time it in frames, `click`, `key`, `postkey`, `drag` and `wait`
  become frame steps (hold times in frames), `capture` does not wait and `pad` is refused; `postkeydown K` /
  `postkeyup K` are the halves of `postkey`;
- `useitem NAME[@TARGET]` makes the current character use a party inventory item as the inventory screen's "Use"
  does, through `character_use_inventory_item` (`0x46bc00`), and logs `used`, the entry's count and the item's
  charges before and after. TARGET is a level script character for a spell that needs one (default: the user);
  `NAME@@[TARGET]` casts a spell aimed at a place (Blizzard Scroll) at the target's feet and layer with handle -1,
  as a click on the ground does (`world_use_item_at_point`, `0x418540`): with a NULL point the game crashes
  (**Observed**, access violation, 2026-11-08). SummonerFix's agent mode (2026-11-08, for the item charges), and
  the in-source host since 2026-11-09;
- `identify NAME` (`~` for spaces) clears bit 0 (not identified) of the item type's flags, standing in for the Lore
  skill. The in-source host only (2026-11-09): with SummonerFix the tools poke `item_types[i].flags` (`+0x5c`, records
  0x100 bytes apart), which is wrong in the 64-bit build, whose records hold 8-byte pointers. **Observed** 2026-11-09:
  the poke read flags 0 there and Wid's hand-over never appeared; with `identify` it did;
- `npckill NAME` gives a level script character 1,000,000 damage through `character_add_hp` (a type 4 NPC is made
  type 5 first, since type 4 ignores damage); `npcdead NAME` prints `script_object_find` and `script_npc_is_dead`
  for it. A character still hidden behind "wait for go" only reaches "dying" (`+0x320` bit `0x8`), not dead (`0x80`).
  Since 2026-11-04 a character left "dying" also gets no current move (`+0x6cc` = -1), so its death finishes: a
  Liangshan wave soldier killed while walking stayed "dying" for good, and the wave after it never came (in the
  in-source host since 2026-11-05). Stand within about 35 units of the character first (`npcgoto` it): farther
  away, the renderer keeps a type 4 or 5 character's AI asleep (`ai.flags` 0x40, beyond Ã¢ÂÂ1200) and the death never
  finishes (**Observed** 2026-11-05 at Wolong; `testsaves/README.md`);
- `nudge DX DZ` moves the current character by DX, DZ world units, for example after `navgoto` to stand just outside
  a monster group's detection range;
- `callstr ADDR STRING [ARG [ARG2]]` calls the cdecl game function at ADDR with a string (`~` stands for a space) and up to two more arguments (ints; the first may also be
  a float's bits when ARG contains a dot) on the game thread and logs the returned eax. For example `callstr 4f95a0
  puzzle-flippers31` (the Khosani lab's use hook) or `callstr 4773d0 puzzle-flippers32 0.01`
  (`door_is_open_by_name`). The caller must know the function's arguments;
- `pokecode ADDR BYTE` writes one byte of game code (the page is made writable around the write), to switch a fix on
  and off in a running game for before / after captures; `k310` prints the `[Debug] TraceGlLights` counters (both SummonerFix's agent mode only, like
  `hybridcov`; `capturefull` is the in-source host's only, checked 2026-11-03);
- Commands that run on the game thread (`level`, `calli`, `callt`, `bag`, `knock` ...) now wait until it has run them
  (up to 10 s), so the next command cannot change their arguments first (a `calli` straight after a `callt` used to
  run with the `callt` address);
- **Boss fights with the whole party (2026-10-18).** `level` goes through `game_change_level`, which removes the party
  and spawns only Joseph unless `Full_party` (`0x609fe0`) is 1: `poke 609fe0 1` before `level` brings all four (fresh,
  at the level the script's story stage gives). Murod: `level jadetemple jadetemple`, then `navgoto $murodtrigger`.
  Luminar: `level IonaEXT02 IonaEXT02_v2`. To kill a member properly, `callt 450850 CHAR 0xC9742400 -1 0 0`
  (`character_add_hp(-1000000)`) and then write `FF FF FF FF` to its current move (`+0x6cc`): the death waits for the
  move otherwise, and the member stays "dying" (`0x8`). Switch `immortal` off first. `callt` reads THIS with
  base 0, so a pointer needs its `0x` (without it, `8ed980` is read as 8 and the game crashes; **Observed**
  2026-11-08). The same call kills an enemy that is not a level script object, where `npckill` answers
  "script object -1" (`testsaves/README.md`, 2026-11-08). Dead heroes leave the living
  list but stay in `party_list`;
- `count ADDR STRIDE N MASK` counts the records of a table (N records, STRIDE bytes apart, hex) whose first byte has a
  bit of MASK set, for example `count 2f077b8 74 128 1` for the used `sound_emitters` (K110);
- `shop NAME` opens the shop of a level script character as a click on a shopkeeper does (`shop_set_shopkeeper_from_char`, then screen 7, on the game thread); the log says whether NAME is one of the level's shopkeepers (`level_shopkeeper_find`). For example `shop Arms Merchant` on the test save's level (2026-10-26);
- `savenow` writes `quicksave.sav` as the quicksave does once its checks pass (the thumbnail, the conversation state, `savegame::write`), without `savegame_location_allowed`, so combat and the area rules ("Cannot save in this area") do not refuse it. Used by `link-savecheck.mjs` (2026-10-25);
- `exitto LEVEL SCRIPT [ENTRY]` leaves the level as a level exit or a story cutscene does (the end of
  Nar-Leaving-Masad: the level and script names, `level_entry_point`, `gameseq_set_state(4)`), keeping the game state.
  `level` instead goes through `game_change_level`, whose state 2 (`state_title_enter`) resets the party inventory and
  rebuilds the save layout: **Observed** 2026-11-03, the journal's "Find Yago" was gone after `level sewer sewer` and
  after `level lenele1b lenele1b`, and kept after `exitto lenele1b lenele1b 1`. Use `exitto` for anything that
  should keep the story; `level` is a new game started in that level. SummonerFix's agent mode, and the in-source host since 2026-11-05;
- `join NAME LEVEL` adds a hero to the party at LEVEL through `party_member_join` (`0x439ba0`), which above level 1
  awards `xp_for_level(LEVEL)` through `character_add_xp` with quiet set, as for a hero joining in the story (HP, AP and
  skills as from play); `xpto NAME LEVEL` raises a party member, Joseph included, to LEVEL the same way. Not in masad,
  the prologue level: `join` crashed there (2026-11-03, a NULL read at `0x51b262`), as the other heroes' files are not
  loaded; join after the next level change. SummonerFix's agent mode (2026-11-03, for the test saves), and the in-source host since 2026-11-05;
- Commands for playing the story from a script (2026-11-04, for the play-through test saves; SummonerFix's agent
  mode, and since 2026-11-05 the in-source host of the clang builds, where `items` and `open` take this process's
  addresses; run there on 2026-11-09, see below):
  - `dlg [N]` prints the open conversation: `dialogue_mode` (`0x5bc48c`: 0 closed, 1 text, 3 topics), the speaker,
    the last N lines of the text box (`0x2544408`, default 8) and the offered topics of the topic box (`0x2545b68`)
    with their box coordinates. **Observed** 2026-11-04 at 2560x1440: the dialogue panel sits about 165 capture pixels
    right of the box origin, so a topic is clicked at x + 165, y - 15, and "more" in text mode at box x + 190, box
    y. Clicks need a `move` to the point first (the game picks the topic under the cursor before the press);
  - `talkto NAME` talks to the nearest character whose name starts with NAME (`~` for spaces) as a click on it does
    (`player_talk_to`, `0x43c5a0`; the party walks up as after a click). It finds characters that are not level
    script objects, such as Wolong's Sizhe, for whom `npcgoto` and `script_npc_talk` find nothing. Close the open
    conversation first: **Observed** 2026-11-09, `talkto` with a conversation's last page still on screen crashed the
    original twice (read of 0x4 in `dialogue_frame`, `0x409470`). Of two characters with the same prefix it takes
    the nearer, so stand on the far side of the one wanted (`posgoto`);
    since 2026-11-09 it skips characters with flag `0x2`, `0x8` or `0x80` (hidden or disabled, as a `hide` action and
    `script_npc_set_disabled` leave them; dying; dead), and says how many it skipped. Flag `0x20` and `obj_flags` bit 0
    are no test: standing NPCs such as Torva have the AI off too and are talked to by a click (a first filter on them
    closed 30 side quests instead of 51 in a test run). Before that it reached hidden characters, and a talk to Torvel's
    hidden double produced the false bug G312 (withdrawn, [Game bugs](sum-exe/game-bugs.md#claims-that-did-not-hold));
  - `party` (2026-11-10) prints one line per party member (living-list entries of type 7): name, with `*` on the
    current character, position, layer, HP and flags (`+0x320`), the same line in both hosts. Before it, test
    scripts read the party with `peek` at 32-bit structure offsets, which give nonsense in the 64-bit exe.
    **Observed** 2026-11-10: save 18 loaded in the original and in the 64-bit exe printed the same four lines;
  - `doors [RADIUS]` (2026-11-10, for the `pf_check_direct_walk` candidate in the [roadmap](roadmap.md)) prints the
    level's doors within RADIUS (default 60, horizontal) of the current character, nearest first, at most 40, one
    line each, the same in both hosts:
    `door I lobj J OBJECT pos X Y Z layer L open|closed[ opening|closing] edges E dist D dy DY lock K name NAME`.
    I is the index into the door array, the one the navigation walls carry; the position is the middle of the
    door's navigation walls (y from the door's floor point), or the level object's position when it has none
    (`edges 0`); open is `door_is_open(door, 0.4)`, the test the pathfinder makes; dy is the height above the
    current character; NAME is the level script's name for the door (`-` none). It runs on the game thread. Layout:
    [AI, Doors on a path](sum-exe/ai.md#doors-on-a-path-2026-11-10). `dooropen I 1|0` opens door I with
    `door_set_open(lobj, -1, 1, 1)` (locks ignored, with the sound) or closes it with `door_set_closed(lobj)`, the
    functions of the console's `door_open` / `door_close`, on the game thread. **Observed** 2026-11-10 in both hosts: the same door line from the original exe and the 64-bit build, and `dooropen I 0` closing the door (`closed closing`, then `closed` after about 3 s);
  - `items [R]` lists the item objects (type 3) and containers (type 11) within R (default 15) of the current
    character with their address, distance and contents, and `open ADDR` opens such a container as a click does
    (`pickup_container` and `interface_set_screen(4)`). For loot that is hard to see, for example the Ring of Light
    in Iona's tomb;
- `bag N [ITEM]` leaves an unlocked loot bag with N items (default Health Tonic, `~` for spaces) beside the current
  character, built as `monster_drop_loot` builds one; the log gives the container address. Open it with
  `interface_set_screen(4, &container)`: write the address into `pickup_container` (`0x5c3b6c`) with `poke` and run
  `calli 412620 4 0x5c3b6c` (K12).
- `callt ADDR THIS [ARG ...]` calls a thiscall game function with up to six int arguments on the game thread and
  logs eax (esp is restored after the call, so a wrong argument count does not unbalance the stack); for example
  `callt 4740c0 0x91208c 0 5` queues a heal on the current character's AI (`ai_goal_add_cast_spell` on Character
  `+0x324`), and `callt 454700 0x911d68 0 15000 -1 0 HANDLE 0` adds a 15 s status as a melee status hit does (G271);
- `knock MS` knocks the current character down for MS ms through `ai_knock_down_local` and logs the AI mode before
  and after and the result (K80).

For combat tests: `[Debug] TraceArmourSpells=1` logs every hit that reaches the armour roll and every spell an
armour casts (caster, target, team), `[Debug] TraceHitVfx=1` logs each melee hit's target with its skin material
and the hit effect spawned, `[Debug] TracePhoenixInferno=1` logs each Phoenix Inferno hit with the party member
the loop was on (G215), `[Debug] LuminarBeamTargetGone=1` makes the Luminar's beam lose its target before the
hit and counts those frames (C250), `[Debug] TraceBlessCount=1` logs the AI healer's Bless candidate count and `BlessPassAlways=1` makes that pass run in any fight (C210), `[Debug] TraceGroupAttack=1` logs the Support-style attack orders (G211), `[Debug] TraceSupportPick=1` logs AI support spell picks (G229), `[Debug] TraceDetectCone=1` logs the party AI's detection cone tests (G210), `[Debug] TraceMusic=1` logs every track started (K130, K150), `[Debug] TraceAreaSpell=1` logs enemy casters' area-spell candidate distances (G241), `[Debug] TraceHitSound=1` logs where spell hit sounds play (K300), `[Debug] TraceTentacle=1` logs the experimental Tentacle Beast grab (G250), and the HUD's Solo button keeps the other party members out of a fight.
The inventory equips by drag only when the button is held about 0.4 s before the mouse moves (`down left; wait
400; move ...; up left`); `drag` is too fast. The console cheat `Give_all_items` does nothing in retail levels (only
the test level's script writes it, nothing reads it); add items with `savedit.mjs --add-item` instead.

Console commands need `postkey` with a `[ConsoleKeys]` binding (`key` goes through DirectInput and never reaches
the console keys). `[Debug] TestSaves=1` keeps test saves in `Summoner/savetest`. To reach a story level, bind
`play_and_load_cutscene <cutscene>` (cutscene names and levels are in `cutscene.tbl`); it sets `game_flags` bit
`0x8`, which returns to the main menu after the cutscene, so clear it while the cutscene plays
(`poke 0x5fbfd8` with the value minus 8) to keep playing. Starting a new game from the menu it returns to crashed
once (game-bugs C280). `TB-Intro` puts Joseph alone in the sewer boss room with the Iron Golem and two hostile
Broken Brass Golems (metal targets); `immortal` keeps him alive.

Coordinates are screenshot pixels, which are half the window size (1280x720 on a 2560x1440
screen). Key names are the ones `summonerfix.ini [KeyBindings]` uses.

**Useful positions** at 1280x720 screenshots: main menu Load Saved Game (858, 368), then
the load screen's Load (798, 368).

Set `Agent=0` again for normal play.

**The commands in the 64-bit build, 2026-11-09 (Observed).** The in-source host's play-through commands had been
built but not run. In `Sum-exp-clang-x64.exe`, from fresh loads of the play-through saves:
- `sidequests.mjs run tongue wid logaros nhuva` gave the original's results line for line: the same topics clicked,
  journal entries, items and experience. This covers `dlg`, `talkto`, `callstr`, `flagl`, `npcgoto`, `npckill`,
  `savenow` and, after the fix above, `identify`.
- From pt-08, a scratch script ran the same commands in the 64-bit exe and in `Sum-orig.exe`, with the same log in
  both:
  - `useitem Healing Draught` and `useitem Health Tonic`: count 15 Ã¢ÂÂ 14 and 20 Ã¢ÂÂ 19;
  - `useitem` of an unknown name: refused;
  - `join Jekhar 9`: level 9, 5,600 XP, 398 HP, 26 AP;
  - `xpto Joseph 10`: level 10, 8,700 XP;
  - `bag 2`, `items 6`, `open` (the loot screen, screen 4), `shop Arms Merchant` (screen 7), `npcdead`, `savenow`.

  The two saves written at the end were the same in `savinfo` (inventory, party, levels).
- `npchp` and `npcdead` find level script characters only: both builds answered "no such character" for Joseph.
- Differences that are expected: the container addresses `items` prints are 64-bit (`open` reads them with `strtoull`
  since 2026-11-09). `peek` inside a table of structs shows the 64-bit layout, so offsets taken from Sum.exe, such as
  `item_types` `+0x5c`, are wrong there.

## `tools/savinfo.mjs`

Read-only savegame inspector, based on [Savegame format](sum-exe/savegame.md). It prints the header (level, description,
play time, section sizes), the gold and the party inventory, the party members from the `LENT` chunk (level,
experience, HP/AP, skill points and equipped items), the story flags that are set and the non-zero variables of each
level, and the active journal quests. `--all` also lists the other entity records, and `--flags-all` lists every level
and every flag, set or not.

Names come from the game tables, read at run time from `Summoner/tables.vpp` in memory (nothing is extracted):
item names from `items.tbl`, flag, variable and quest names from `events.tbl`, and the automap layer counts, which
the flag offsets depend on, from the `<level>.tbl` files. `--tables FILE.vpp` names another packfile, `--tables-dir DIR`
a folder of extracted `.tbl` files, and `--items-tbl FILE` / `--events-tbl FILE` single files; `--lang` picks the
language section (default `english`). Without `items.tbl` the items are shown by hash. The flags are shown only when
the tables reproduce the save's level-data size exactly (25,035 bytes in v1.40); otherwise savinfo says why.

`--json` prints everything as one JSON document for a GUI or a script: `{tool, format, tables, saves: [...]}`. Each
save has the header fields, `inventory` (gold and entries with name, hash, count), `party` (with all 36 skill bytes
and the equipment by slot), and `levels`: all 51 levels with every flag (0 or 1), int and float variable. The exit
code is 2 when a file could not be read or is not a v1.40 save.

```
node tools/savinfo.mjs Summoner/savegame/summoner7.sav
node tools/savinfo.mjs --json Summoner/savegame/summoner7.sav > save.json
```

## `tools/savedit.mjs`

Savegame editor. It **never overwrites a file**: it writes a new output file, refuses if that file exists or is the
input, and leaves the original untouched. Every edit is checked before anything is written, so one bad edit (an
unknown item, flag or level, a bad number) writes nothing. It can change the description, the party's gold, the
party inventory, story flags, and a party member's level, experience, HP/max HP, AP/max AP, skill points and skills.
On load the game recomputes only the skill cap from the level, so raising the level does not add the HP, AP or skill
points of the skipped levels. Only party members (record type 7, which dead heroes keep) are counted by `--member`;
type 8 is a dying summon, with no level, XP or skill block. The chunks are found from the size table, not by a tag
search (fixed 2026-10-15). Tested 2026-10-14: an edited copy (5000 gold, 10 skill points) loaded and showed both values.

**Equipment (2026-11-03).** `--equip POS=Name` (repeatable, for the member selected by `--member`) puts a new item
in one of the nine positions of the member's record: `neck`, `finger1`, `finger2`, `hands`, `feet`, `weapon`,
`shield`, `torso`, `legs`; `--unequip POS` empties one. The item's `+Slot:` in `items.tbl` (a `$Type: "Weapon"`
without one is a weapon) must fit the position, as on the inventory screen: heavy armour goes to `torso` and empties
`legs`, a two-handed weapon empties `shield`. The hero's skill requirements are not checked. The loader equips
through `character_equip_item`, which refuses an unidentified item, so the item's type is also marked identified.
**Observed** 2026-11-03: Joseph with Summoner Platemail, Gauntlets and Sabaton, Decapitator, Guardian Kite Shield,
Battle Torque and Ring of Power, loaded in the original `Sum.exe`, shows all seven on the inventory screen; before the
identification step the torque and the ring were missing.

Options are applied in command-line order (2026-10-16). `--skill`, `--add-item`, `--remove-item`, `--set-item-count`
and `--flag` may be repeated. `--member I` (an index from 0, or `Joseph`, `Flece`, `Jekhar`, `Rosalind`) selects the
party member for the field options after it, and may be given again for the next member. A field given twice for
the same member, a skill id given twice, or `--desc` / `--gold` given twice is refused instead of letting the last
value win.

**Items.** Items are found by `name_hash_nocase` (`0x4d5f50`): CRC-32 of the lower-cased name, table polynomial
`0xedb88320`, starting at 0 with no final inversion (checked against the Ring of Light and Ring of Darkness entries
of a fresh save). A name is accepted only if its hash is one of the item types in the save's own `ITEM` chunk, the
list the loader resolves against, so an item the game does not know (which would fail the load) is refused, with
similar names from `items.tbl` as hints. Case does not matter.

| Option | Effect |
|---|---|
| `--add-item "Name[=N]"` | one more inventory entry of N items (default 1). Tested: a save with `--add-item "Robe of Restoration"` loaded with the Robe in the party inventory |
| `--remove-item "Name[=N]"` | removes N of the item (default all), from the last entries first; refused if the party has fewer |
| `--set-item-count "Name=N"` | the party holds exactly N: the first entry gets N, other entries of the item are removed, 0 removes it, and an item the party lacks is added |
| `--fix-charges` | (no value, 2026-11-08) every entry of an item with charges that has 0 left gets its full charges; an item of more than one charge gets count 1. Needs items.tbl |

**Charges (2026-11-08).** The third word of an inventory entry is the item's charges left (see
[Savegame](sum-exe/savegame.md)). Until 2026-11-08 both editors wrote 0 there for every added item, and the game
refuses to use an item at 0 charges: potions added that way could not be drunk (**Observed** in the original
`Sum.exe`), which spoiled the healing items of 60 of the 63 test saves. A new entry now gets the item's
`+Charge Effect:` maximum from items.tbl (0 for an item without one, -1, which the game reads as full, when
items.tbl is not loaded); `--set-item-count` also fills an existing entry at 0. An item of more than one charge
(Cleansing Elixir 5, Tears of Usaman 3, the spell books) never stacks, so it is added as 1 whatever N says, and the
output says so. `--fix-charges` repairs a save made before.

**Every item, tested 2026-11-08** (**Observed** in the original `Sum.exe`). All 521 item types of the game were
added with `savedit` (two of each) to two copies of pt-35, about 260 types each. Loaded, every one was in the party
inventory with its full charges in memory (279 and 278 entries with the save's own items). Of the 44 items with a
charge effect, the 42 that are used were then used once each with the agent's `useitem`: the 15 self-only
consumables (potions, elixirs, brews, Food), the 26 runes, scrolls, tracts, books, tablets and tomes (on the user;
Blizzard Scroll at the user's feet), and Tail of the Rokhul. The other two, Blinding Buckler and Frozen Club, spend
their charges on hits, not through "Use" (checked only in memory, full charges). Every use succeeded: a stack lost one, an item of several charges lost a
charge (Cleansing Elixir 5 -> 4, Tears of Usaman 3 -> 2, Nandi's Potion 4 -> 3, books and tomes 5 -> 4), and Tail
of the Rokhul, which can be recharged, kept its entry at 0 charges. Control: pt-35 as it was before the repair
(potions written with 0 charges): Healing Elixir and Recovery Draught `used 0`, count unchanged; its Health Tonic,
written by the game, `used 1`.

The entries, the count and the trailing length of `INVT` are rewritten together (at most 0x209 entries).

**Story flags.** `--flag LEVEL:NAME=0|1` clears or sets a flag; the level is a name from `level_script_table`
(case does not matter) or its index 0..50. A flag of another level is refused with the level it belongs to. The
flag is bit `i & 7` of byte `i >> 3` of the level's block, where i is the flag's position in that level's list
(`savegame_data_offset` `0x4cfbd0`, `savegame_set_flag` `0x4cfd30`). The block offsets come from `events.tbl` and the
automap layer counts, and the edit is refused unless they add up to the save's level-data size. Setting a flag to 1
also clears the journal bit of every quest whose `+Invalidate:` flag it is, as `quest_evaluate` (`0x4d0c90`) does in
game. Not done offline: the game's refresh of item objects and scripted characters tied to the flag; the item objects
are refreshed again on load (`savegame_read_level_items`), the characters are not (*inferred*).

The same table options as savinfo (`--tables`, `--tables-dir`, `--items-tbl`, `--events-tbl`, `--lang`) apply.

```
node tools/savedit.mjs Summoner/savegame/summoner7.sav edited.sav --gold 5000 --skillpoints 10 --desc "edited"
node tools/savedit.mjs in.sav out.sav --member Rosalind --skill 20=100 --skill 21=90 --member Joseph --hp 500
node tools/savedit.mjs in.sav out.sav --member Joseph --equip "torso=Summoner Platemail" --equip "finger1=Ring of Power"
node tools/savedit.mjs in.sav out.sav --add-item "Healing Draught=5" --remove-item "Ring of Light" --flag masad:masad_flag_run_away=1
```

To use the result, copy it into `Summoner/savegame` under an unused name such as `summoner15.sav`.

The two tools share `tools/lib/savedata.mjs`, which reads the tables and the save into plain objects
(`loadTables`, `describeSave`, `levelBlocks`, the inventory and flag helpers) and never writes a file; a GUI can use it
directly.

## `tools/tu-split.mjs`

Proposes translation-unit (source file) boundaries for the whole of `.text` from data locality: which `.bss`
globals each function uses, plus the `.cpp` module tags. The method and its limits are on the
[Source-file map](sum-exe/source-map.md#translation-units-from-data-locality) page. `--score` reports units that
mix two files, files split over several units, and the tags that look stray.

```
node tools/tu-split.mjs --out units.txt
node tools/tu-split.mjs --score
```

## `tools/tu-split2.mjs`

The better unit splitter: it finds file boundaries from data, calls, initialiser groups and code style, without
needing module tags (98% of known boundaries found blind). `--score` measures it against the `.cpp` tags, `--blind`
ignores the tags, `--loo` hides one file at a time, `--eval` prints every measurement. See the
[Source-file map](sum-exe/source-map.md#version-2-boundaries-from-the-binary-alone-2026-10-15).

```
node tools/tu-split2.mjs --out units.txt
node tools/tu-split2.mjs --score
```

## `tools/decomp-progress.mjs`

Counts which functions of each original source file have rewritten source in `src/decomp/` (by the `// 0xADDR` comments)
and their confidence (exact / likely / unsure). Since 2026-10-17 it also reads `src/decomp/vc6-matches.txt` and
shows, per file and in total, how many written functions VC6 compares and how many of those byte-match; on functions
VC6 does not compare, the marker is a reading of the code, not a compiler check. `--md` prints a Markdown table.

```
node tools/decomp-progress.mjs
```

## `tools/addsym.mjs`

Merges proposed symbols (`0xADDR|name|kind|module|conf|comment` lines) into `symbols/sum.symbols` in address
order. Lines with a known address or name, or a bad field, are skipped and listed. `--dry-run` only reports.

```
node tools/addsym.mjs proposals.txt --dry-run
```

## `tools/tbl-fields.mjs`

Pairs each `$Field:` / `+Field:` string in a `.tbl` parser with the offset its value is stored at. It works
on a listing from `tools/asm.mjs`. See [Game data tables](sum-exe/game-tables.md) for the method and its limits.

```
node tools/asm.mjs fn spells_parse_table 6000 > spells.txt
node tools/tbl-fields.mjs spells.txt
```
