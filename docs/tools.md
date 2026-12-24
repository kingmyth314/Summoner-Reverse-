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
editor (built only: its tests need the game's tables and saves), and builds the fixed and experimental 64-bit exes, failing unless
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
| `--rust` / `--rust-check` | 64-bit clang build only (2026-12-12, the [Rust pilot](future/rust-port.md#pilot-2026-12-12)): the pathfinding geometry unit also comes from Rust, and since the [second module](future/rust-port.md#second-module-pathfindingcpp-2026-12-12) (same day) the runtime part of `game/pathfinding.cpp` (24 functions) too. The tool runs `cargo build --release --target x86_64-pc-windows-gnullvm` in `src/rust/pathfinding` (until the second module `src/rust/pfgeom`; target folder `build/rust-pathfinding`, through `tools/rust-build.mjs`; a clear error when cargo is missing) and links `libpathfinding.a`. It defines `RUST_PFGEOM` and `RUST_PATHFINDING`: the ported functions become `cpp_*`, and `src/decomp/modern/rust_pfgeom.cpp` / `rust_pathfinding.cpp` forward the public names to the Rust (with `rust pathfinding:` call counters in `experimental.log`). `--rust-check` also defines `RUST_PFGEOM_CHECK` and `RUST_PATHFINDING_CHECK`: every call runs both, returns the C++ result, and logs differences and per-function counters to `experimental.log` (`[Debug] ExperimentalLog=1`; for the second module `[Debug] RustRecord=1` also records calls for `tools/pathfinding-replay.mjs`). Output: `build/<folder>-clang-x64-rust` / `-rustcheck`, `<exe>-clang-x64-rust.exe` / `-rustcheck.exe`; the normal player build is untouched |
| `--retire M1,M2` | 64-bit clang build only (2026-12-16, the round-6 retirement pilot; round 7 made it a table of modules, `src/rust/notes/retire.md`): a `--rust` build without the listed modules' C++. Each defines `RUST_<MODULE>_RETIRED`, under which the module's unit compiles none of its ported functions (no `cpp_*` copies) and its glue no forwarders and no check code; the public names the rest of the game calls are linked straight to the Rust exports by lld's `/alternatename` (the table `RETIRE` in the tool: per module the define, unit(s), glue, header and aliases), and the address table gives their Sum.exe rows the Rust addresses. The link prints the `.text` each retired unit and glue keep. Implies `--rust`; refused with `--rust-check`. Modules: 56 since 2026-12-19 (round 11; the list is the table `RETIRE`, and an unknown name prints it). Only `khosani_lab`, `phoenix` and `ghost_rider` have aliases; the 53 `bodiesOnly` rows compile out the reference bodies and keep the glue's forwarders. The names go into the exe's file name, so a long list makes too long a name (Inferred, not tried) (none is retired from the normal `--rust` build: that is the owner's decision, module by module). The retired modules are checked across two exes: this exe against the settled reference build (below). Output: `build/<folder>-clang-x64-rust-retire-<m1>-<m2>`, `<exe>-clang-x64-rust-retire-<m1>-<m2>.exe`; other builds are untouched. *Since 2026-12-23 (round 15):* `--retire all` retires every module that has a row (without the Vulkan SDK the two Vulkan rows are left out) and `-NAME` takes one out again (`--retire all,-hud`); more than four modules are named by their number, `all` by `all`. Every retired module also sets the cargo feature `retired_<m>` (declared for all modules in `src/rust/pathfinding/Cargo.toml`), under which its Rust may call the other modules' Rust directly (`tools/glue-rewire.mjs`, below); `retire.json` carries the features to `spike-build.mjs`. Each set of features has its own cargo folder, `build/rust-pathfinding-retired<N>-<hash>`, whatever the order of the names *Round 15 stage 2 (2026-12-23):* a module whose whole glue file leaves the retired build has its public names as alias rows too; long lists are files, `tools/retire-aliases/<module>.txt` (qualified name, C++ symbol, Rust export, between tabs). |
| `--profile-units U1,U2,...` | 64-bit clang build only (2026-12-13, for the [Rust port](future/rust-port.md)'s round 2): the listed units (paths as in `vc6-matches.txt`, e.g. `game/gametarget.cpp`; an unknown name is an error) are compiled with clang's source-based coverage (`-fprofile-instr-generate -fcoverage-mapping`) and the exe links the profile runtime. At a normal exit (the agent's `quit`, which `agent.mjs stop` and `repro-run` send) the exe writes a `.profraw` where `LLVM_PROFILE_FILE` says (default `default.profraw` in the game folder); a killed exe writes none. Then `llvm-profdata merge -sparse X.profraw -o X.profdata` and `llvm-cov report` / `export` / `show -show-branches=count` with `-object` the exe from the build folder and `-instr-profile X.profdata` (all three tools are in llvm-mingw's `bin`) give calls per function, regions and both outcomes of each branch. Meant to combine with `--rust` (not run). Output: `build/<folder>-clang-x64-prof`, `<exe>-clang-x64-prof.exe`; other builds are untouched. Used for the reach of the round-2 units (`src/rust/notes/reach.md`) |
| `--data LIST` | with `--rust`, `--rust-check` or `--retire` (2026-12-21, round 13, `src/rust/notes/data-move.md`): the C++ data objects of the listed unit groups come from Rust. LIST: switches `<group>_auto` / `<group>_hand` (groups in `tools/data-groups.mjs`), `auto` (every group's AUTO) or `all`. Each switch defines `RUST_DATA_<GROUP>_AUTO` / `_HAND` for the C++ guards and passes the cargo feature `data_<group>_auto` / `_hand`, built in a target folder of its own (`build/rust-pathfinding-data-<switches>`, and with `--out DIR` also `-<DIR's name>`, so a test build never replaces another build's library). `--define RUST_DATA_*` is refused (the Rust side would be missing). Since 2026-12-21 (stage 2) a group's `_hand` brings its `_auto` with it, and the build says so (hand objects point at file statics that only the AUTO half exports). Output: `build/<folder>-clang-x64-rust-data-<switches>` (`-data-auto`, `-data-all`; more than three: `-data-<n>groups-<6 hex digits>`); other builds are untouched. **Since round 13's all-data step (2026-12-21, helper_a's branch; on main when the lead merges it):** with no `--data`, `--rust`, `--rust-check` and `--retire` turn **every group on** (same output names as before, cargo's `build/rust-pathfinding`); `--data none` turns them all off (the data of rounds 1 to 12: output `-data-none`, target `build/rust-pathfinding-data-none`). `--data-ref` and `--define RUST_DATA_PILOT` keep every group off. `tools/spike-build.mjs` passes the same groups to cargo, read from the build's `defines.txt` |
| `--data-ref` | with `--rust` alone (2026-12-21): compiles the game's units with every data group off, `-fdata-sections` (each object in its own section, so its size and alignment are exact) and `-fstandalone-debug` (every type in every object's debug information), into `build/link-exp-clang-x64-rust-dataref`, and links nothing. The objects `tools/data-to-rust.mjs` and `tools/data-check.mjs` read. About 5 minutes |
| (clang builds) | also compile `src/decomp/modern/*.cpp`, the in-source host: settings, the output window, agent mode. It stays off while SummonerFix is loaded |
| `--force` | link with unresolved symbols (`/FORCE:UNRESOLVED`), to list what is missing |
| `--recompile` | compile every unit again (objects are cached in `build/link/obj` by date; until 2026-11-03 a header change needed this, now a unit counts with every header it includes, directly or through other headers, found next to the including file or in the decomp include folders; the FSR shader headers still need it; **Observed** 2026-11-03: touching `new_buysell.h` recompiled exactly the 7 units that include it) |
| `--out DIR` | output folder (default `build/link`) |

`tools/retire-aliases-screens.mjs` (round 15 stage 2, 2026-12-23) is data, not a command: `screenAliases`, the linker alias rows (public C++ name = Rust export)
of 16 screen, console and editor modules whose glue file is empty in the `--retire` build. link-build imports it into its RETIRE table.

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

## `tools/pfgeom-difftest.mjs` and `tools/rust-build.mjs` (the Rust pilot)

Added 2026-12-12 ([Rust pilot](future/rust-port.md#pilot-2026-12-12)). The same day the crate became
`src/rust/pathfinding` (the pilot's unit is its module `pfgeom`) and `tools/rust-pfgeom.mjs` became `tools/rust-build.mjs`
([second module](future/rust-port.md#second-module-pathfindingcpp-2026-12-12)); the paths below are the new ones. The
difftest builds the crate with `--no-default-features` (the geometry module alone), because the search module needs
the game's globals.

`node tools/pfgeom-difftest.mjs [--cases N] [--seed S] [--no-run] [--features naive_f32|naive_int]` is the
differential test of the Rust port of the pathfinding geometry unit. It needs no game files. It builds:
- the Rust library;
- the C++ unit with `RUST_PFGEOM` (so its functions are `cpp_*`);
- the vector unit (for `vector2::normalize`);
- `src/rust/pathfinding/difftest/difftest.cpp`.

It compiles them with the 64-bit build's float flags (`-ffp-eval-method=double -O2`) into
`build/pfgeom-difftest/pfgeom-difftest.exe` and runs it.

The test builds a new synthetic navigation mesh every 2,000 cases: nodes, edges, transition walls, cells, BSP trees,
hashed grids and obstacles. It then compares the C++ and the Rust on N random queries per function (default 100,000)
for all 24 functions:
- return values, out-parameters and every global the unit writes;
- floats by bits, two NaNs as equal (counted and listed per function).

It prints a table per function, the first 5 differences with their inputs in hex, and some coverage counts (the
result codes of `seg2d_segment_intersect`, for example). Exit code 0 means no difference.

`--features` builds the crate with an experiment feature, to measure what the test catches. Never use them for the
game: run a plain build before linking the exe.
- `naive_f32`: f32 arithmetic everywhere.
- `naive_int`: Rust's saturating float-to-int conversions.

`--check-wrapper` builds and runs the game's check mode instead: `src/decomp/modern/rust_pfgeom.cpp` with
`RUST_PFGEOM_CHECK`, driven by `src/rust/pathfinding/difftest/checktest.cpp`, with an `exp_log` that prints. With the
plain library it must log no difference. With `--features naive_f32` it must log differences and still return the
C++ results.

**Observed** 2026-12-12: seeds 1-5, 0 differences, 2.9 s each; `naive_f32` 509,195 differences, `naive_int` 6,994.
`--check-wrapper`: 0 differences in 149 calls (plain); 111 in 149, 31 logged lines and every call returning the C++
result (`naive_f32`).
`cargo test` in `src/rust/pathfinding` runs the hand-made unit tests (13 for the geometry module; 17 with the second
module's 4).

`tools/rust-build.mjs` (`cargoBuildRust`) is the shared cargo step that link-build (`--rust`), the difftest and the
replay use. It finds `cargo` on PATH or in `%USERPROFILE%\.cargo\bin`, builds into `build/rust-pathfinding` (the
geometry module alone: `build/rust-pfgeom-only`; with an experiment feature, a folder with its name), and returns the
library's path.

## `tools/spike-build.mjs` and `tools/addr-table.mjs` (the inversion spike)

Added on the spike branch, 2026-12-15 (round 5; notes: `src/rust/notes/spike.md`). **On `main` since 2026-12-16**
(round 7: rebased onto the prep commit 20682d9 and merged; `link-build` now writes its `.addr` through
`tools/addr-table.mjs` too, with the `--retire` alias rows). Observed after the rebase: the spike exe and the `--rust`
exe play `walk-masad` identically over 4,800 frames, and both `.addr` files have 8,719 rows; the `--std` variant was
not rerun.
**`--no-cpp`** (2026-12-24, round 15), with `--from` a `link-build --retire all` folder: the linker is given none of the C++ objects (`game/`, `vsdk/`, `modern/`, `experimental/`,
`clang_support`), so the link itself proves that the exe needs no C++ of ours; a missing name is a link error (**Observed**: links and plays).

`node tools/spike-build.mjs [--from DIR] [--name NAME] [--std]` builds the 64-bit player exe with cargo. The Rust
entry is the bin crate `src/rust/game`. It calls the C++ `WinMain`, which comes in as `build/spike/libsumgame.a`: the
objects of link-build's last `--config experimental --compiler clang --arch x64 --rust` build (DIR, default
`build/link-exp-clang-x64-rust`), without the Rust library. The ported modules come from the pathfinding crate as an
rlib. The tool runs `cargo build --release --offline` and writes `build/spike/<NAME>.exe` (default
`Sum-exp-clang-x64-spike`) and its `.addr`. `--std` links Rust's std (the crate's feature `std`). Observed 2026-12-15:
the walk-masad trace is identical to link-build's `--rust` exe.
`tools/addr-table.mjs` (`writeX64AddrTable`) is the x64 `.addr` writer, moved out of link-build and shared by both tools.
*Added 2026-12-23 (round 15 step 0; `src/rust/notes/spike.md`, last section):* DIR may be a `link-build --retire` folder. Every 64-bit
Rust link of link-build now writes `DIR/retire.json` (the retired modules, their cargo features `retired_*`, the `/alternatename` alias
rows and the linker arguments made from them; empty lists without `--retire`), and spike-build passes the same to cargo: the features to
the crate (own target folder `build/rust-game-r<6 hex>`), the aliases to the link as a response file (`build/spike/<NAME>.link.rsp`,
`SUMMONER_LINK_RSP` in `src/rust/game/build.rs`) and the alias rows to the `.addr`. A `--retire` folder without `retire.json` (linked
before) is refused. **Observed 2026-12-23:** the retire-80 cargo exe links and plays 10 scenarios as link-build's retire-80 exe in every
trace; a normal spike gives the same `.addr` byte for byte as before the change.

## `tools/data-to-rust.mjs` and `tools/glue-collapse.mjs` (round 12's pilots)

Added 2026-12-20 (round 12; results in `src/rust/notes/pilots-r12.md`). Both read a finished 64-bit clang build; neither runs the game.

**`data-to-rust.mjs`** writes Rust definitions for the data objects of one C++ unit from its object file: the types from the DWARF
debug information (its own reader: llvm-mingw has no `llvm-dwarfdump`), the start values from the section bytes and relocations (string
pointers become `c"..."`), the alignment clang gives (arrays of 16 bytes or more: 16). Each structure gets a compile-time size assert;
a union, a bitfield or a packed layout becomes its bytes. What it cannot do (a dynamic initialiser, a vtable, internal linkage, no debug
information, a relocation it cannot place, a pointer into `.rdata` that is not a literal) it marks `BY HAND`, with a zeroed placeholder.
About 1 s per unit; the survey of all units about 10 s (`--rsdir` also writes each unit's Rust, to compile them all).

```
node tools/data-to-rust.mjs build/link-exp-clang-x64-rust/obj/game_new_journal.obj --except '^journal_repeat_timer$' --out FILE.rs
node tools/data-to-rust.mjs --survey build/link-exp-clang-x64-rust [--units RE] [--tsv FILE] [--rsdir DIR]
```

*Updated 2026-12-21:* the `--survey BUILDDIR` form above is round 12's. Since round 13 the survey takes no folder argument: it reads
`--ref DIR` (default: the `link-build ... --rust --data-ref` folder) and `--plain DIR` (default `build/link-exp-clang-x64`), as the
script's usage and the round 13 entry below say (`node tools/data-to-rust.mjs --survey [--ref DIR] [--plain DIR] [--units RE] [--tsv
FILE] [--rsdir DIR]`; Observed in its usage text).

Checked (Observed, 2026-12-20): `game/new_journal.cpp`, 36 of 37 objects generated, linked and run in the data pilot exe (4 scenarios
identical to the settled build); of the census's 2,460 live data objects it flags none on 2,037; the Rust of all 211 units compiles.

**`glue-collapse.mjs`** finds a module's callbacks (`rs_<m>_cb_*` that its Rust calls) that only pass the call on: it follows each through
the disassembly, and a hop counts only if the function is one `jmp`; a chain ending in a Rust export collapses. `--write` adds
`#[cfg_attr(feature = "retired_<m>", link_name = "rs_<target>")]` on the Rust declaration's own line (no line moves) and puts the C++ definition under
`#ifndef RUST_<M>_RETIRED` (link-build passes the cargo feature only for `--retire` with that module; it exists for `ls_common` so far).
About 4 s.

```
node tools/glue-collapse.mjs build/link-exp-clang-x64-rust-retire-56modules ls_common [--tsv FILE] [--write]
```

Checked (Observed, 2026-12-20): `ls_common`, 108 of 167 callbacks collapsed; the rehearsal exe links with unresolved 0, the census
shows them gone, and 4 level-script scenarios play identically to the settled build.

## `tools/retire-aliases.tsv` (round 15)

Added 2026-12-23 (`src/rust/notes/round15-s2-scripts.md`). When a module's whole glue file leaves the `--retire` build, its public C++ names
stay linkable as linker aliases onto the Rust exports. The rows stand in this table, one a line, tab separated: module, name as lld's map prints it
(`-` for an overloaded name), mangled symbol, Rust export. `link-build.mjs` adds them to the module's row of its `RETIRE` table, so `retire.json`
(for `spike-build.mjs`) and the `.addr` file have them too. A function that returns a structure through a hidden pointer cannot stand here: its
Rust export takes the arguments in another order. The linker gets all aliases in a response file, `retire-args.rsp` in the output folder: a
Windows command line holds 32,767 characters.

## `tools/retire-aliases-characters.mjs` (round 15)

Added 2026-12-23. No program: a table `link-build.mjs` imports. In a `--retire` build it makes the public C++ names of 14 modules aliases of
their Rust exports (`src/rust/notes/stage2-characters.md`).

## `tools/retired-tables.mjs` (round 15)

Added 2026-12-23 (round 15 stage 2). `node tools/retired-tables.mjs OBJDIR [--check]` reads the tables the C++ compiler computed for the Rust
(field offsets, sizes, addresses of globals) out of the objects of a finished 64-bit `--rust` build (`<out>/obj`) and writes them as Rust statics,
`src/rust/pathfinding/src/rewire/tables_<module>.rs`, which the retired build links instead. `--check` writes nothing and says which files differ:
run it after a structure of the game changed. The alias rows of the same modules are data, `tools/retire-aliases-system.mjs`, read by
`link-build.mjs --retire`. Both are explained in `src/rust/notes/s2_system.md`.

## `tools/glue-rewire.mjs` (round 15)

Added 2026-12-23 (design `src/rust/notes/round15-rewire-design.md`, results `src/rust/notes/round15-rewire.md`). `glue-collapse.mjs`
grown up: for every module at once, it says how each C++ callback the Rust calls can be replaced by a direct call of the other module's
Rust, writes the mechanical ones, and checks what is written. Nothing it writes is compiled without `--retire` of the module.

```
node tools/glue-rewire.mjs --make-ir build/rewire.ll                                            # the crate's LLVM IR (cargo; the build lock)
node tools/cpp-census.mjs RETIREDIR --rest --glue glue.tsv                                      # which glue is live, and its class
node tools/glue-rewire.mjs RUSTDIR --plan OUT --ir build/rewire.ll --glue glue.tsv --against RETIREDIR [--modules a,b]
node tools/glue-rewire.mjs --apply OUT/hud.tsv [--kinds jmp,name,adjust]
node tools/glue-rewire.mjs RUSTDIR --verify --ir build/rewire.ll                                # every rewire in the sources, again
node tools/glue-rewire.mjs --make-ir r.ll --features retired_hud,retired_options; node tools/glue-rewire.mjs --abi-check r.ll
```

**Correction, 2026-12-24:** `--abi-check` needs an IR made with the retired features (`--make-ir FILE --retired`). Without them it saw nothing of `src/rewire/` and answered 0 (Observed: 0 of 7,397 calls; with them 27,519 calls on the merged stage 2). It refuses such an IR now, compares only the named arguments of variadic functions, and counts calls into the multiplayer placeholders apart.

| Kind | What the machine code shows | Written by `--apply` |
|---|---|---|
| `jmp` | a chain of functions that are one `jmp` each, into a Rust export | `link_name` under `retired_<m>` on the declaration's own line; the C++ definition under `#ifndef RUST_<M>_RETIRED` |
| `name` | the same, for a public C++ name another module's glue defines | the `link_name` only |
| `adjust` | sets, shifts or loads arguments, then such a chain | the C++ definition as `jmp`; the same symbol as a Rust function in `src/rust/pathfinding/src/rewire/<m>.rs` |
| `cpp-also` | as `jmp`, but other C++ calls it too | only when named in `--kinds`: the `link_name`, the C++ stays |
| `abi` | as `jmp`, but declaration and target disagree in the ABI | never bound; a converting Rust function, where the tool can write one, only when named in `--kinds` |
| `field` | only reads memory (a field, a table entry) | only when named: the proposed Rust body |
| `table` | the Rust only takes its address, for a function table | only when named: the `link_name` |
| `hook` | passes a run-time switch or an instrument | never |
| `work` | does something itself, or its address is taken | never |
| `done` | bound already, or defined in `src/rewire/` | |

`--verify` derives every bound declaration and every function in `src/rewire/` again and exits 1 when one is not what the machine code says (bodies
it could not have written are listed as by hand). **Observed 2026-12-23:** it reported both planted faults, a declaration bound to the wrong function
of the same signature and a wrong member offset.

RUSTDIR is a finished `--rust` build (a `--rust-check` build is refused). The ABI is compared in the crate's unoptimised IR, the callback's
`declare` against the target's `define`: argument count, types (a bool is `i1`, an `i8` is not), sign and zero extension, struct results.
`--verify` names a rewire bound to another function than the C++ reaches; `--abi-check` compares every direct call in the crate, hand-written
bodies included. Both exit with 1 when something is wrong.

## `tools/vtable-diff.mjs` (round 15)

Added 2026-12-23 (round 15 stage 2; `src/rust/notes/objects_r15.md`). Compares the virtual tables of a `--rust` exe, which clang wrote, with those of a
`--retire` exe, which are Rust statics: `node tools/vtable-diff.mjs OLD.exe NEW.exe [--list] [--fault CLASS:SLOT]`. From every slot of both tables it follows
the jumps to the Rust export and compares the names; it checks the offset to the top, the number of slots and that the Rust table's type information is 0. The
pure virtual slots and the destructors that clang wrote have no Rust name in OLD; they are matched by rule and counted. `--list` prints every slot,
`--fault` compares as if one slot of NEW were wrong. Needs `CLANG_DIR` (`llvm-nm`). Exit 1 on a difference.

## The data move: `data-to-rust.mjs --write`, `data-check.mjs`, `data-guards-check.mjs` (round 13)

Added 2026-12-21 (round 13, stage 1; `src/rust/notes/data-move.md`). The C++ data objects of the game and engine units move to Rust
by unit group (`tools/data-groups.mjs`: eleven groups by subsystem, plus `first`, wave 1's ten units, and since 2026-12-21 `editor`, the script editor's two units), each group with two switches,
AUTO (what the tool does alone) and HAND (the rest), all off by default. Shared object reader: `tools/data-obj.mjs`; the C++
statement finder and guard writer: `tools/data-source.mjs`.

```
node tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust --data-ref     # the reference objects, ~5 min
node tools/data-to-rust.mjs --survey [--units RE] [--tsv FILE] [--rsdir DIR]                      # the counts, ~3 s
node tools/data-to-rust.mjs --write [--units RE]                                                  # C++ guards and Rust files
node tools/data-to-rust.mjs --unguard [--units RE]                                                # the guards taken out again
node tools/data-guards-check.mjs [REV] [--units RE] [--jobs N]                                     # the guards change nothing, ~4 min
node tools/link-build.mjs ... --rust --data first_auto                                            # a build with a group on
node tools/data-check.mjs --build build/link-exp-clang-x64-rust-data-first_auto                    # the object-file check, ~5 s
```

**`data-to-rust.mjs --write`** reads the reference objects and the plain build's (an object only the Rust builds have is the glue's
when it is a constant inside a `#ifdef RUST_` block, and is left alone; one the plain build folded away is data). For every object of a
chosen unit it writes, in the C++ source, `#ifdef RUST_DATA_<GROUP>_AUTO|_HAND   // data-to-rust`, the extern declarations, `#else`, the
original lines unchanged, `#endif   // data-to-rust`; in `src/rust/pathfinding/src/data/` the unit's generated Rust (`<group>/<unit>.rs`),
a first `hand_<unit>.rs` it never overwrites, `mod.rs` and `manifest.tsv` (every object: unit, group, kind, symbol, exported name,
section, size, alignment, remarks). An object with internal linkage is exported as `<unit>$<symbol>` (`__asm__` label in the C++); a
function's static becomes a reference to an extern of its own name (`data_<symbol>`). HAND: start-up (its own start value or
constructor runs at start-up), a vtable, a static function's address, a pointer to an object by hand, an object clang split or shrank,
a statement it cannot read. "Address used at start-up" alone is not a reason. A reference build older than a source stops it (`--stale`
overrides, for a source whose only change is its guards).

**`data-check.mjs`** compares, per object of the groups a build has on, the reference C++ object (size from the debug information and its
own section) with the Rust one in the library the build linked: size, alignment, constant or variable, every byte that is not a pointer,
and each pointer's target by name and offset or, for a string literal, by its whole text. It also checks the build's own C++ objects:
none still defines the object, and each that used it refers to the Rust name. What it cannot compare is `NOT COMPARED` and fails the run
(`--allow-uncompared` lets it pass); objects whose value start-up code computes are checked for size, alignment and kind only and counted;
a Rust object padded to its alignment (Rust cannot give a 24-byte array 16-byte alignment without making it 32) passes when the tail is
zero, and is counted. `--groups LIST --lib X` checks a library or one Rust object without a build; `--cpp OBJ --rust LIB` one C++ object
by matching names (the journal pilot).

Changed 2026-12-21 (round 13, stage 2; Observed on the wave 2 and the data lanes' builds): "used by the reference code" no longer counts a
reference from inside another moved object's own section (`levelrender_fan_tables` pointing at `levelrender_fan3`: that pointer is compared
as the table's) nor one inside the reference's static initialisers and exit destructors (`_GLOBAL__sub_I_*`, `__cxx_global_var_init*`,
`__dtor_*`: a start-up object's start value or `rs_startup_<unit>` replaces them; data_a's rule). A Rust alignment that is a multiple of
the C++ one passes and is counted ("with a larger alignment in Rust": LLVM aligns a 16-byte global, a 12-byte `vector3` padded by `Al8`, to 16).

**What data-check does not see (2026-12-21, the data lanes, Observed):** the bytes of a start-up object. Its C++ reference holds zeros
(the constructor fills it at start-up), so a wrong start value or constant written into its Rust start function, or into its Rust
definition, passes data-check. Only the globals image (`repro-run --globalsimage`, `tools/globals-image-diff.mjs`, at `winmain` and `init`)
and the start-up lists (`tools/startup-lists-diff.mjs`) see them: keep both in every acceptance of a build with a HAND group on.

Options (added 2026-12-21, from the script's usage text): `node tools/data-check.mjs --build DIR [--ref DIR] [--units RE]
[--allow-uncompared] [--verbose]`. `--ref DIR` is the reference objects' folder (default `build/link-exp-clang-x64-rust-dataref`, the
`--data-ref` build); `--units RE` checks only the units whose name matches; `--cpp OBJ --rust LIB` takes `--only RE`. `--verbose` is
listed in the usage, but the script does not read it on 2026-12-21 (Observed: no other mention in `tools/data-check.mjs`).

**`data-guards-check.mjs`** preprocesses every unit that differs from REV, old and new, under nine define sets (the clang builds plain,
settled, `--rust`, `--rust-check`, `--retire` of every module and fixed; VC6 shipped, fixed and experimental) and compares the tokens.
Equal tokens give the same object; only the debug line numbers move (`__LINE__` would show, it is expanded).

## `tools/align-check.mjs` (aligned SSE reads and writes of misaligned data)

Added 2026-12-23 (round 15). `node tools/align-check.mjs EXE` reads a 64-bit exe's machine code and lists the instructions that need a 16-byte
aligned address (`movaps`, `movdqa`, packed arithmetic) and whose address is known and is not aligned: through RIP, or through a register loaded
from a `.refptr` (how the C++ reaches a Rust static) or a `lea`. Exit 1 if it finds one. About 30 s. Run it on every new Rust build: whether an
under-aligned Rust array works is a matter of where the linker puts it. The fix is `#[repr(C, align(16))]` on the static.

**Observed 2026-12-23:** on the `--rust` build of 60b12cbb it finds the four stores to `vk_render_done` in the C++ `vk_shutdown` that crashed every
`RustHost=0` Vulkan run at exit, and nothing else (23,696 aligned operands, 2,197 of them through a tracked register). It cannot see an address
that reaches the instruction through a function argument, memory or a computed pointer.

## `tools/cpp-census.mjs` (what is still C++ in the Rust game)

Added 2026-12-19 (round 11). Reads the objects of a finished 64-bit `--rust` link build and the Rust library it linked, builds the
program's call graph and starts at `WinMain` and the static initialisers. Code comes from `llvm-objdump -d -r`, inlined copies
from the debug information (`llvm-symbolizer`), data (tables, vtables) and the Rust from the COFF relocations. Every C++ function of a
`game/` or `vsdk/` unit gets one answer: **reference** (a `cpp_*` copy, or a body whose hook always goes to the Rust), **ported**
(live in the plain build, no live referrer here: the Rust replaced its callers), **unreachable** (dead in both) or **live**, with
"only via" multiplayer, the script editor, Direct3D and Glide or the test harness. It also lists the references that live code still
calls (a module with one cannot be retired) and the size of everything outside `game/` and `vsdk/`. About 25 s.

```
node tools/cpp-census.mjs build/link-exp-clang-x64 --list plain.tsv            # once: a build without Rust (plain or settled)
node tools/cpp-census.mjs --plain plain.tsv --answers src/rust/notes/cpp-left.md [--profile X.profdata] [--skip UNITS]   # after every merge
```

| Option | Meaning |
|---|---|
| `BUILDDIR` | the build folder (default `build/link-exp-clang-x64-rust`; needs `obj/*.obj` and `objs.rsp`) |
| `--plain FILE` | the `--list` of a build without Rust. Without it "ported" is only a name match |
| `--list FILE` | every function, tab separated: unit, name, instructions, kind, answer, via, count, callers, symbol, class |
| `--rest` | (2026-12-20) also the data objects and virtual tables C++ still defines, with their bytes and how many Rust reads, and the modules' glue sorted by what it does (a rule of thumb: names and callees). Since 2026-12-21 (round 13) it also lists every live game and engine data object still defined in C++ by name (unit, name, section, bytes, whether Rust reads it) |
| `--answers NOTES` | compares with the ledger's rows: functions without a row, rows whose answer changed, rows whose function is gone or now a reference |
| `--skip UNITS` | a regular expression of units to leave out of the ledger's totals and of `--answers` (a round's own units) |
| `--profile X.profdata` | adds the calls of a merged coverage profile (`link-build --rust --profile-units` with every unit). A function that ran counts as to port, whatever the graph says |
| `--unit NAME` | prints that unit's functions with their callers |
| `--glue FILE` | (with `--rest`; round 15 step 0, 2026-12-23) one line per live glue function, tab separated: unit, class letter (A to K as in `--rest`), instructions, symbol, name, its Rust callers (up to 8), what it refers to (up to 12, each `symbol@unit`, Rust as `@rust`). The input of the glue rewiring ([round15-rewire-design.md](../src/rust/notes/round15-rewire-design.md)); on the `--retire` 80 exe 9,848 lines, the same counts as `--rest` |

Checked on 2026-12-19 (Observed): of 1,861 functions that ran in round 6's survey, 10 are called unreachable in the plain build, all of
them 7 instructions or fewer (the inlined copy left no instruction of its own); of 148 `living_entity.cpp` functions that ran in the
round-11 survey, none. The graph cannot see a call the compiler folded away: in the
`--rust` exe's own coverage (60 scenarios) 12 functions ran that it calls ported, dead or reachable only through a dead unit, all constructors,
destructors and one- or two-line functions (the largest, 26 instructions, builds a global the compiler turns into data). `--profile` corrects
them. "Live" means reachable, not that it runs: a function behind a multiplayer test inside a game unit is live.

## `tools/pathfinding-replay.mjs` and `[Debug] RustRecord` (the Rust port's second module)

Added 2026-12-12 ([second module](future/rust-port.md#second-module-pathfindingcpp-2026-12-12)). The differential
test of the Rust port of `game/pathfinding.cpp`, outside the game, through the game's own check wrapper
(`src/decomp/modern/rust_pathfinding.cpp` with `RUST_PATHFINDING_CHECK`). It builds
`src/rust/pathfinding/difftest/replay.cpp` with the real C++ units the ported code calls (`pathfinding.cpp` with
`RUST_PATHFINDING`, the geometry unit as plain C++, the vector, shadows, avoidance and visibility units) and the Rust
library, with the 64-bit build's float flags, into `build/pathfinding-replay/pathfinding-replay.exe`, and runs it.
What the units reference and the harness never calls (the loaders' `File` calls, console commands, rendering) is
resolved by generated stubs that return 0, listed in `build/pathfinding-replay/stubs.txt` (77 on 2026-12-12).

| Command | What it does |
|---|---|
| `node tools/pathfinding-replay.mjs synth [N] [SEED] [walls]` | N (20,000) random calls of all 24 functions on random, structurally valid worlds (a new one every 200 calls: rooms, cells, BSP, wall grid, visibility nodes linked across layers, doors, avoidance obstacles, polygons, segment lists with corner nodes and link blocks, splines); `walls` adds layer-transition walls, which can make both sides loop for ever on a random world (the watchdog then stops the run) |
| `node tools/pathfinding-replay.mjs replay FILE` | a recording of the game (below): the graphs and avoidance tables rebuilt with their pointers relocated, every recorded call run again with the doors answering as in the game; also counts the C++ results that differ from the game's (informational: each call starts from a fresh node pool shortened to the recorded free count; the C++ against the Rust is the test) |
| `node tools/pathfinding-replay.mjs roundtrip [N] [SEED]` | a synthetic world recorded by the game's recorder, N recorded calls, the world wiped (the old block filled with `0xcd`), then the file replayed: must give 0 differences and 0 mismatches |

Add `--no-run` to only build, `--features naive_f32` for the f32 experiment (it must find differences; rebuild without
it afterwards). The exit code is 0 when the check wrapper logged no difference. A watchdog stops a call that runs over
20 s and prints its index and seed. With `PF_POOL_KEEP=1` in the environment, `synth` never re-initialises the node
pool between calls and prints its free count every 1,000 calls: a falling count is a leak (none on 2026-12-12).

**`[Debug] RustRecord=1`** (the `--rust-check` build only) writes `rust_pathfinding.rec` beside the exe: at each level
load the navigation graph (its block in `level_mempool` and the globals of `PF_REC_GLOBALS` in
`include/engine/ai/pathfinding_rust.h`), the avoidance tables each time they changed (ignoring the fields every call
rewrites first), and every outermost call of `ai_path_find`, `pf_check_direct_walk`, `pf_slide_move` and
`pf_find_nearest_navigable_point`: the inputs, the search id, the node pool's free count, the doors asked and their
answers, and the C++ result. The file grows by the graph's size per level plus about 100 to 1,000 bytes per call
(Inferred from the record layout), and about 150 KB more each time the avoidance tables change. Then
`node tools/pathfinding-replay.mjs replay <path>`.

**Observed** 2026-12-12: `synth 200000 7`: 0 differences in 404,754 compared calls (1,953,012 calls on each side);
`synth 50000 3 walls`: 0 in 101,289; `roundtrip 3000 5`: 2,545 calls replayed, 39,252 pointers relocated, 0
differences, 0 mismatches; `synth 20000 1 --features naive_f32`: 2,327 differences in 40,727 compared calls (plain: 0).
Each run takes seconds.

## The round-1 differential tests (Rust port, 2026-12-13)

Added by the parallel round ([Rust port](future/rust-port.md#parallel-round-1-2026-12-13)). Each builds the Rust
crate and the module's C++ unit and glue with the 64-bit build's float flags, outside the game (no game files), runs
the C++ and the Rust on the same random inputs and reports the differences; `--no-run` only builds. Details in each
tool's header and in `src/rust/notes/<module>.md`.

| Command | What it compares |
|---|---|
| `node tools/rust-combat-difftest.mjs [--cases N] [--seed S] [--no-run] [--features naive_f32]` | `game/combat.cpp` against `combat.rs` on random fake worlds: the result, every world byte, and the log of world-changing calls, so the trace-only functions are covered too |
| `node tools/rust-camera-difftest.mjs [--cases N] [--seed S] [--features F] [--no-run] [--check-wrapper]` | the 41 ported camera functions on random camera states, word by word; `--check-wrapper` runs the in-game check mode outside the game |
| `node tools/rust-matrix-difftest.mjs [--cases N] [--seed S] [--no-run] [--naive]` | `vsdk/matrix.cpp` against `matrix.rs`, aliased arguments and the thresholds of `get_axis_angle` included |
| `node tools/rust-khosani_lab-difftest.mjs [--cases N] [--seed S] [--mode board\|all] [--naive] [--no-run] [--trace]` | the Khosani laboratory's flipper puzzle through the real check wrapper; `--trace` runs the trace-only functions against logging stand-ins |

| `node tools/rust-ghost_rider-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | (added 2026-12-13, later) 21 of the Undead Rider unit's 39 functions (the console commands, the animation-set and mount functions, the move pointers, the remap, the target flags, the minions, `ghost_set_solo`) on six fake characters: return value, every character byte, `ghost`, the move pointers and the log of calls into other C++ (logging mocks). The unit's own public names are bound to its C++ bodies (the glue's other functions are renamed with `llvm-objcopy`), so the C++ side is the C++ alone |
| `node tools/rust-mutants.mjs matrix\|combat [--only NAME] [--cases N] [--seed S]` | (added 2026-12-13, later) negative controls per function: one deliberate one-line change in one function, in a copy of the C++ unit under `build/rust-mutants/` (never the source tree), passed to the module's difftest with `--cpp-unit FILE`; that function's row must show differences. Tables: the 25 matrix functions and the 3 combat functions no scenario reaches |

`--naive` / `--features naive_f32` are negative controls (plain f32 arithmetic): the test must report differences.
`--mutate` (ghost_rider) and `tools/rust-mutants.mjs` are per-function negative controls; every mutant was caught on
2026-12-13 (`src/rust/notes/coverage.md`). `tools/rust-matrix-difftest.mjs` and `tools/rust-combat-difftest.mjs` take
`--cpp-unit FILE` (compile FILE instead of the unit) for them.
*Corrected 2026-12-13:* this paragraph said the ghost_rider module has no such test (its functions draw random
numbers or change the world; its test is the repeatable runs). The 18 of its functions the difftest leaves out (random
numbers, navigation mesh, level geometry, live AI state) are still tested by the repeatable runs only.

### Round 2 (added 2026-12-13, night)

The same pattern for the five modules of round 2 (`src/rust/notes/<module>.md`). Each takes `--cases N`, `--seed S`,
`--no-run`, and `--mutate NAME|all` (a one-line change of one function in a copy of the C++ unit under `build/`; every
mutant must be caught).

| Command | Tests |
|---|---|
| `node tools/rust-localize-difftest.mjs [--cpp-unit FILE]` | the text tables (the module where Rust owns its data): synthetic string and name tables, loads, lookups, the charset remap, the French punctuation and the escapes; two live instances compared by content (result class and bytes) and whole state after loads. The game's own dump: environment variable `SUMMONER_LOCALIZE_DUMP=<file>` (the check build also writes `<file>.rust`) |
| `node tools/rust-phoenix-difftest.mjs` | the Phoenix Rider's AI (all 38 ported functions) on fake characters with logging mocks |
| `node tools/rust-ai_think-difftest.mjs` | the AI's think and goal functions (all 32) with logging mocks |
| `node tools/rust-party_inventory-difftest.mjs [--check-glue]` | the party inventory (all 30); `--check-glue` runs the real check wrappers against the C++ |
| `node tools/rust-gametarget-difftest.mjs` | the world mouse (all 23) with stand-ins |

### Round 3 (added 2026-12-14)

The same pattern for the fourteen modules of round 3 (`src/rust/notes/<module>.md`); the same options. On the merged
tree of 2026-12-14 every one gave 0 differences and caught every mutant (614 in all; Observed).

| Command | Tests |
|---|---|
| `node tools/rust-ai-difftest.mjs` | the AI frame and the `ai_state` members (80 functions) with logging mocks |
| `node tools/rust-ai_combat-difftest.mjs` | the AI's combat decisions (28) |
| `node tools/rust-ai_move-difftest.mjs` | the AI's movement (17), including D27202 |
| `node tools/rust-boss_ai-difftest.mjs` | the shared boss code (57) on a fake world |
| `node tools/rust-serpent-difftest.mjs` | the Serpent Rider (45) |
| `node tools/rust-tiger-difftest.mjs` | the Tiger Rider (50) |
| `node tools/rust-small_bosses-difftest.mjs` | the Giant Salamanka, Murod and Murod Oni (51) |
| `node tools/rust-player-difftest.mjs [--check-glue]` | the party and player code (23); `--check-glue` runs the real check wrappers |
| `node tools/rust-items-difftest.mjs [--check-glue]` | item types and item use (29) |
| `node tools/rust-vecquat-difftest.mjs` | the vector and quaternion math (81) on random and edge inputs, five seeds |
| `node tools/rust-character_instance-difftest.mjs` | the animation instances (49), bone poses and times included |
| `node tools/rust-objects-difftest.mjs` | the object slots and item objects, owned by Rust (27) |
| `node tools/rust-ai_groups-difftest.mjs` | the AI groups, owned by Rust (18) |
| `node tools/rust-characters-difftest.mjs` | the character pool owned by Rust: `living_entity_create`, its slot and name choice, the layout |

`tools/rust-camera-difftest.mjs` (round 1): its missing-symbol test matched any name containing "camera" and failed
on the player module's shim `rs_cb_pl_camera_set_target`; since 2026-12-14 it matches only the camera module's own
names.

### Round 4 (added 2026-12-15)

The ten modules of round 4 (`src/rust/notes/<module>.md`), the same options (`--cases N`, `--seed S`, `--mutate
all|NAME`). Each porter's `--mutate all` caught every mutant (577 in all; avoidance first caught 65 of 67 and replaced
its two weak mutants; Observed in each module's notes). On the merged tree of 2026-12-15 every difftest exited 0 with
0 differences (Observed; the mutants were not rerun there).

| Command | Tests |
|---|---|
| `node tools/rust-avoidance-difftest.mjs [--check-glue]` | the obstacle avoidance (67 functions; 67 mutants); `--check-glue` runs the real check wrappers |
| `node tools/rust-goals_doors-difftest.mjs` | the AI goals and the doors (65; 65 mutants) |
| `node tools/rust-spells-difftest.mjs [--check-glue]` | the spell casting of spells.cpp (36; 36 mutants) |
| `node tools/rust-gameplay-difftest.mjs` | gameplay.cpp and the experience unit (42; 42 mutants) |
| `node tools/rust-pyrul_machival-difftest.mjs` | the Pyrul and Machival bosses (52; 66 mutants) |
| `node tools/rust-late_bosses-difftest.mjs` | Evil Urath, Luminar and Titus (72; 136 mutants) |
| `node tools/rust-tentacle-difftest.mjs` | the Tentacle Beast (24) and the experimental grab's 27 helpers (61 mutants) |
| `node tools/rust-evil_joseph-difftest.mjs` | Evil Joseph and the cutscene camera unit (26; 37 mutants) |
| `node tools/rust-skeleton-difftest.mjs [--rounds N]` | vsdk/skeleton.cpp and vsdk/character.cpp (48; 48 mutants); built on its own with rustc |
| `node tools/rust-cutscene-difftest.mjs` | the cutscene player (19; 19 mutants) |

### Round 5 (added 2026-12-15)

The eight porting modules and two pilots of round 5 (`src/rust/notes/<module>.md`), the same options as above where
the notes do not say otherwise. Each porter's `--mutate all` caught every mutant (434 in all; Observed in each
module's notes). On the merged tree of 2026-12-15 every difftest exited 0 with 0 differences (Observed, 23:16-23:21;
the mutants were not rerun there).

| Command | Tests |
|---|---|
| `node tools/rust-characterinfo-difftest.mjs` | the character, skill and chain-skill tables (65 functions; 68 mutants); runs the real TextFile over generated `.tbl` text |
| `node tools/rust-visibility_states-difftest.mjs` | the pathfinding visibility and the boot, title and load-game states (25; 25 mutants and 3 float controls that undo D27213-D27215) |
| `node tools/rust-conversation-difftest.mjs` | conversation.cpp and conversationctl.cpp (51; 51 mutants) |
| `node tools/rust-fx-difftest.mjs [--check-glue]` | the game's effects (54; 54 mutants) |
| `node tools/rust-effect_mem-difftest.mjs` | the engine's effect memory (37; 37 mutants) |
| `node tools/rust-vfx-difftest.mjs` | the particle systems: vfx, emitter and mesh units (45; 45 mutants) |
| `node tools/rust-parse_strings-difftest.mjs` | the table parser, the String unit and plainstring (103; 103 mutants), with or without game tables |
| `node tools/rust-ca_mesh-difftest.mjs` | the character mesh renderer (12; 12 mutants) |
| `node tools/rust-mainmenu-difftest.mjs` | the main menu screen, the round's interface pilot (15; 15 mutants) |
| `node tools/rust-registry-difftest.mjs` | the host's registry layer, `modern/registry.cpp` (17 and the CRT pieces it uses; 24 mutants), 40 ini variants |

New checks of round 5 (Observed in their notes):
- `[Debug] ScreenTrace=1` (64-bit build, off by default; `modern/screen_trace.cpp`): a per-frame hash of the
  interface state (screen, game state, mouse, focused gadget, popups, message box text) into its own file beside the
  trace; `ScreenTraceDraws=1` adds a hash of the interface's 2D draws (strings, bitmaps, positions). `node
  tools/screen-trace-diff.mjs A B` names the first field that differs. The main menu pilot found that the state hash
  alone missed a draw-only fault, which the draw hash caught (src/rust/notes/mainmenu.md).
- `[Debug] FileTrace=1` (64-bit build, off by default; `modern/file_trace.cpp`; round 6 pilot save_check,
  2026-12-16): the bytes of every file the game writes through `File` (the saves: `savenow` Observed; the quicksave,
  the Save screen and the experimental build's autosave take the same `savegame::write`, Inferred), with the save's
  section map, and the parsed records of eight table families (items, materials, spells, experience, the character
  records with their move lists, the music tracks, the localized strings, the level script table with events.tbl's
  hashes; pointer fields printed as their strings; the other table files only by name and text hash), in
  `agent\filetrace.txt`. A save's thumbnail differs between two runs of one exe (cause Unknown), so the diff leaves
  it out unless `--thumbnail` is given. `tools/repro-run.mjs --filetrace`
  copies it to `TRACE.files.txt`; `node tools/file-trace-diff.mjs A B [--all]` names the first save (offset and
  section) or table (record and field) that differs, and `node tools/file-trace-diff.mjs A --extract N OUT` writes the
  N-th written file of a trace (a save to load in another build). Results: src/rust/notes/save_check.md.
- `[Debug] RegistryDump=1` (64-bit build): a probe of every value the registry layer returns, and every call the game
  makes to it, into `registry-dump.txt` beside the exe (src/rust/notes/registry.md).
- `[Debug] StateTraceScripts=1`: the level scripts' state in the trace (the section on `tools/repro-run.mjs` below;
  src/rust/notes/scripts-check.md).
- `link-build` (2026-12-15): the 64-bit link passes `-Xlink=-largeaddressaware:no` and `-Xlink=-highentropyva:no`,
  and the PE-header step retries a held exe and ends the build if either flag is still set. Before, a failed header
  write (EBUSY) left the exe large-address aware, and it crashed once the heap went above 4 GB.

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

### The OpenGL recorder (round 11, 2026-12-19)

- `modern/gl_shims.cpp` also records the C++ side's OpenGL calls and answers the Rust side's from the record, for the check mode
  of the drawing modules (`gl_shim_rec_begin`, `gl_shim_replay_begin` and the others in `include/modern/gl_shims.h`).
  `node tools/gl-recorder-test.mjs` tests it out of the game. Rules and limits: `src/rust/notes/gl_trace.md`, "The recorder".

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

### Round 11 (added 2026-12-19)

The comparison tests of the round's six modules. Like the earlier ones they run outside the game and need only the
compilers; `--mutate` / `--mutants` is the negative control (a deliberate fault in a copy, which the test must report).

| Command | Compares |
|---|---|
| `node tools/rust-gl_backend-difftest.mjs [--cases N] [--seed S] [--check] [--mutate NAME\|all]` | the OpenGL back end (44 functions; 44 mutants); `--check` runs the check-mode glue with the real recorder |
| `node tools/rust-bitmaps-difftest.mjs [--game DIR] [--cases N] [--seed S] [--check] [--mutate NAME\|all]` | textures and picture files (60; 60 mutants); with `--game` every picture of the game's archives (8,461), without it made-up files only |
| `node tools/rust-levelrender-difftest.mjs [--cases N] [--seed S] [--check-wrapper] [--mutate NAME\|all]` | the level's drawing (11; 33 mutants); `--check-wrapper` runs the check-mode glue |
| `node tools/rust-char_harm-difftest.mjs [--cases N] [--seed S] [--only F] [--mutate NAME\|all]` | characters: damage, statuses, spells, death (41; 56 mutants) |
| `node tools/rust-char_motion-difftest.mjs [--cases N] [--seed S] [--only F] [--mutants] [--check-glue]` | characters: movement and animation (60; 88 mutants, and 63 of the glue) |
| `node tools/rust-char_records-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | characters: experience, loot, speech, loading (29; 45 mutants) |

Planted faults, in the Rust side only, off unless the key is set. They show that a check in the game can see a fault at all:

| Key | Fault | Seen by |
|---|---|---|
| `[Debug] RustGlBackendFault=1\|2` | a blend mode drawn as additive; one bit of the last texel of a texture's last level | `src/rust/notes/gl_backend.md` |
| `[Debug] RustBitmapsFault=1\|2` | `src/rust/notes/bitmaps.md` | 1: `GlTrace`, `PixTrace` and captures, not the state trace or `GrTrace`; 2: check mode only (**Observed**) |
| `LEVELRENDER_FAULT_DRAW`, `LEVELRENDER_FAULT_WAVE` (build defines) | a lightmapped draw in 64 loses its last triangle; the waving objects' noise 2% too large | `src/rust/notes/levelrender.md` |
| `[Debug] RustCharHarmFault=1\|2` | a status lasts twice as long; an elemental resistance is wrong | `src/rust/notes/char_harm.md` |
| `[Debug] RustCharMotionFault=1..3`, `RustCharRecordsFault=1..3` | tables in `src/rust/notes/char_motion.md` and `char_records.md` | the same tables |

### Round 12 (added 2026-12-20)

The comparison tests of the round's six porters' modules (helper_a's `rust-file_objects-difftest.mjs` is below, with its devices). Like the
earlier ones they run outside the game and need only the compilers; `--mutate` is the negative control.

| Command | Compares |
|---|---|
| `node tools/rust-tables_game-difftest.mjs [--cases N] [--seed S] [--game DIR] [--no-run] [--mutate NAME\|all]` | the parsers of the game's records (10; 12 mutants), on the 126 real tables of `tables.vpp` (read-only, from `--game`) and made-up broken ones |
| `node tools/rust-tables_levels-difftest.mjs [--vpp PATH] [--no-run] [--mutate NAME\|all [--show]]` | the parsers of the levels (9; 12 mutants), on all 589 tables of `tables.vpp` and 51 made-up broken ones |
| `node tools/rust-path_assets-difftest.mjs [--game DIR] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | the path graph loader and the asset readers (23; 22 mutants), on the 2,077 files of the game's 11 archives and made-up broken files |
| `node tools/rust-object_life-difftest.mjs [--cases N] [--seed S] [--only NAME] [--no-run] [--mutate NAME\|all]` | the spell cast, constructors, destructors and the small rest (78 rows; 60 mutants) |
| `node tools/rust-main_loop-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | the main loop and the crash handler (23; 23 mutants): frames, timer waits, made-up crash records |
| `node tools/rust-console_saves-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | the console and the saves (45; 44 mutants) |
| `node tools/rust-mp_shared-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | round 15 (2026-12-23): what the multiplayer units do in a single-player game (14; 14 mutants), and the data of the multiplayer placeholder (`mp_stub`) against the C++ tables |
| `node tools/rust-editor_world-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 13 (2026-12-21): the script editor's frame, input, picking, drawing, placing and deleting, the ray tests, spheres and boxes, the small widget helpers (43; 43 mutants), each function alone against stand-ins (its own lane's callees included), a crash in one side counted as a difference (src/rust/notes/editor_world.md) |

Planted faults, in the Rust side only, off unless the key is set:

| Key | Fault | Seen by (**Observed**, 2026-12-20) |
|---|---|---|
| `[Debug] RustPathAssetsFault=1\|2` | 1: the path graph's reverse layer links dropped; 2: each item camera entry's bank set to its heading | `src/rust/notes/path_assets.md` |
| `[Debug] RustConsoleSavesFault=1\|2` | 1: 0.5 added to the console's float arguments; 2: a new save named one number higher | 1: `GlTrace`, `PixTrace`, captures; 2: `FileTrace` in `writer-saveload-newslot` only |
| `[Debug] RustEditorWorldFault=1\|2\|3` | 1: the level navpoints' markers drawn in (0, 0xa0, 0xa1); 2: the first new camera navpoint named `$camera002`; 3: Del removes no navpoint | Inferred, not yet run (2026-12-21): 1 `GlTrace`, `PixTrace`; 2 and 3 the saved script (editor scenarios with New in camera mode or Del) |
| `[Debug] PlantCrash=<frame>` (repeatable runs only; `modern/repro.cpp`) | a write through a null pointer at that frame, in every 64-bit build | the crash handler's `errorlog.txt`, compared between builds (`src/rust/notes/main_loop.md`) |

The other lanes' faults are loose commits named in their notes (`tables_game.md`, `tables_levels.md`, `object_life.md`, `main_loop.md`).
A never-written value settled in round 12 under `RUST_<MODULE> || SETTLE_UNINIT`: `vim_reload_bitmaps`' header (path_assets),
`level_load`'s `num_models` (main_loop), `cutscene_parse_table`'s line buffer (tables_levels), `items_parse_table`'s stack record (tables_game),
three in `spell_cast_execute` (object_life).

### Round 13, editor_windows (added 2026-12-21)

| Command | Compares |
|---|---|
| `node tools/rust-editor_windows-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME[,NAME..]\|A-B\|all]` | the script editor's windows (42: `script_editor_create_ui`, the ambient, door, door lock, creature, level item and mode windows, their callbacks, the show / list functions, the action lists; 42 mutants). The world is the unit's whole `.bss` and `.data` (read from its object with llvm-objdump) and the other units' data the lane reads; linked at image base 0x400000 for the 32-bit pointer fields |

| Key | Fault | Seen by |
|---|---|---|
| `[Debug] RustEditorWindowsFault=1\|2` | 1: the ambient window's OK button reads "Ok"; 2: the door window's roll-off boxes keep at least 0.2 (not 0.1) | to be run by the editor agent (`src/rust/notes/editor_windows.md`) |

`tools/repro-run.mjs`: since 2026-12-20 a trace the exe does not write (`--tableimage` on an exe without the table image) no longer stops the
copying of the others; the run still ends with an error naming it. Before, the file trace was lost silently.

### Constants folded in double (round 10, 2026-12-18)

- `node tools/const-fold-scan.mjs [--obj DIR] [--all] [--json FILE]`: the constant float expressions (`1.0f / 255.0f`) that
  clang folded in double under `-ffp-eval-method=double`, where Sum.exe holds the float: every 8-byte constant in the
  64-bit objects that is not the double of any float, with its source line and the constant the Sum.exe function reads. It
  needs built objects, `CLANG_DIR` and `Summoner/Sum.exe`. Not found: divisions VC6 turned into a multiplication.

### Round 6 (added 2026-12-16)

The level-script porters' and the interface porter's difftests (`src/rust/notes/<module>.md`). Each porter's
`--mutate all` caught every mutant (Observed in each module's notes); on the merged tree of 2026-12-16 each exited 0
with 0 differences (Observed, 09:23; the mutants were not rerun there).

| Command | Tests |
|---|---|
| `node tools/rust-ls_core-difftest.mjs` | `game/level_scripts.cpp`, the level-script machinery part 1 (113 functions; 76 mutants) |
| `node tools/rust-ls_common-difftest.mjs` | `level_scripts_common.cpp` and `script_internal.cpp` (103; 103 mutants; a mutant run over 60 s counts as caught) |
| `node tools/rust-ls_lenele-difftest.mjs` | the Masad, Lenele, Eleh and test level scripts (72; 72 mutants) |
| `node tools/rust-ls_world-difftest.mjs` | the worldmap, random-level and Khosani level scripts (51; 51 mutants) |
| `node tools/rust-ls_iona-difftest.mjs` | the Iona, Ikaemosu, catacombs and sewers level scripts (67; 67 mutants) |
| `node tools/rust-ls_wolong-difftest.mjs [--naive]` | the Wolong, Liangshan and Jade Temple level scripts (63; 64 mutants; `--naive` is the unrounded-float negative control) |
| `node tools/rust-ls_temples-difftest.mjs` | the palace and temple interior level scripts (43; 43 mutants) |
| `node tools/rust-ui_screens-difftest.mjs` | the play menu (screen 9) and the help pages (screen 22) (28; 28 mutants) |
| `node tools/rust-harness-difftest.mjs --out DIR --exe NAME SCENARIO...` | the harness in Rust (`modern/agent.cpp`, `modern/repro.cpp`): runs each scenario with `[Debug] RustHarness=0` and `=1` on one `--rust` exe and compares traces and agent results (runs the game; src/rust/notes/harness.md) |

New keys and options of round 6 (Observed in their notes):
- `[Debug] RustHarness=0|1|2` (`--rust` builds): 0 the C++ harness (the default under `--rust` until 2026-12-16), 1 the Rust harness (the default under `--rust` since 2026-12-17: round 7's 185 scenarios were trace-identical under 0 and 1), 2
  the C++ harness plus the Rust trace of the same frames in `<trace>.rs` (default under `--rust-check`).
- `[Debug] ScreenTraceDrawsSkip=N` (default 2): the first N frames after a load are not draw-hashed (screen trace
  format 2, which also records each draw's colour and shift; src/rust/notes/ui_screens.md).
- `link-build --retire <module>`: the `--rust` exe without that module's C++ (src/rust/notes/retire.md; above).

### Round 7 (added 2026-12-16)

The round-7 porters' difftests (`src/rust/notes/<module>.md`). Each porter's `--mutate all` caught every mutant
(Observed in each module's notes). Each builds the module's C++ and Rust into one test exe and compares them on
generated cases.

| Command | Tests |
|---|---|
| `node tools/rust-game_misc-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | eight small game units (55 functions; 55 mutants) |
| `node tools/rust-engine_misc-difftest.mjs [--cases N] [--seed S] [--mutate ROW\|all]` | ten small engine units (70; 70 mutants; NaN-equal snapshot compare) |
| `node tools/rust-vfile-difftest.mjs [--rounds N] [--mutate NAME\|all] [--fault]` | the virtual file layer (113; 113 mutants); `--fault` turns the planted read fault on, and the test must report differences |
| `node tools/rust-files-difftest.mjs [--cases N] [--runs R] [--mutate NAME\|all]` | packfiles, command line, CRC, string pool, line files (71; 76 mutants): the record and replay check over generated packfiles and a fake registry |
| `node tools/rust-mem_time-difftest.mjs [--cases N] [--runs R] [--debug-runs D] [--mutate NAME\|all]` | timer, timestamp, frame time, debug (36; 55 mutants), with clock replay |
| `node tools/rust-input_os-difftest.mjs [--cases N] [--seeds K] [--mutate NAME\|all]` | input, keyboard, mouse, OS (65; 68 mutants) |
| `node tools/rust-ui_gadget-difftest.mjs [--cases N] [--mutate NAME\|all]` | gadget, button, static, state bitmap (66; 66 mutants) |
| `node tools/rust-ui_widgets-difftest.mjs [--cases N] [--mutate NAME\|all]` | element, manager, slider, progress, checkbox, input box, container (75; 78 mutants) |

Planted faults (negative controls for the game checks; Observed in the game agent's runs, 2026-12-16):
- `--define RUST_VFILE_FAULT`: the Rust changes one table byte; `FileTrace` catches it (`items.tbl`), the state trace does not.
- `--define FILES_PLANT_FAULT`: the Rust's `packfile_fread` flips one byte of every `.tbl` read. Under `--rust` the
  exe stops before the main menu, so `FileTrace` never sees it. Under `--rust-check` the check catches it (Observed 2026-12-17:
  429 differences at byte 0x40 in `writer-files-save-reload`, the game identical to the settled build).
- `[Debug] RustUiWidgetsFault=1|2` (`--rust` builds): a state fault or a draw fault in the widgets; the screen trace and
  `GrTrace` catch both on `writer-ui-state8-widgets-v2`.
- ui_gadget's two faults are patches (`src/rust/notes/ui_gadget.md`), not switches.

Gotcha (2026-12-16): `[Debug] MultiInstance` exists only in the 64-bit build. `Sum-orig.exe`, and every 32-bit exe,
stays single-instance, so two of them in two test folders fail: the second exits with code 1.

### Round 8 (added 2026-12-17)

The round-8 porters' difftests, the in-game interface screens (`src/rust/notes/<module>.md`). Each takes
`[--cases N] [--seed S] [--no-run] [--mutate NAME|all]` (ui_core and status also `--stubs`). Every porter's
`--mutate all` caught every mutant (Observed in each module's notes).

| Command | Tests |
|---|---|
| `node tools/rust-ui_window-difftest.mjs` | the VSDK window and the pickup screen (38 functions; 38 mutants) |
| `node tools/rust-ui_core-difftest.mjs` | the interface core: colours, shared drawing, the choice popup, message box, tooltip (71; 71) |
| `node tools/rust-hud-difftest.mjs` | the HUD (61; 61) |
| `node tools/rust-dialogue-difftest.mjs` | the conversation boxes and screen (57; 59) |
| `node tools/rust-inventory-difftest.mjs` | the inventory screen and the item info popup (93; 93) |
| `node tools/rust-shops-difftest.mjs` | the shop screen and item paging (50; 50) |
| `node tools/rust-status-difftest.mjs` | the status screen (52; 52) |
| `node tools/rust-skill_spell-difftest.mjs` | the skill and spell screens (78; 78) |

**The screen trace, format 3** (`# screentrace 3`, 2026-12-17): the state hash now also covers the inventory (screen
1, and the item popup wherever it shows), status (2), pickup (4), spells (5), skills (6), the shop (7) and the
conversation panel (13), and in every frame the HUD (`H0`, `P0 <k>`, `B0 <i>`), the interface core (`U0`, `C0 <k>`:
tooltip, choice popup, message lines) and the VSDK window list (`WN`). Strings are hashed by content, pointers by
validity or handle, timers by validity, never a clock value; the interface pulse and the leader marker phase are left
out because they count from process start (frame 0 differed between two runs of one exe, Observed 2026-12-17).
`tools/screen-trace-diff.mjs` keys the new lines and refuses to compare a format-3 trace with a format-2 one.

Planted faults (negative controls; each caught by the screen trace on the merged exes, Observed 2026-12-17):
- `--define <MODULE>_PLANT_STATE` and `<MODULE>_PLANT_DRAW` for `HUD`, `UI_CORE`, `DIALOGUE`, `INVENTORY`, `SHOPS` and
  `SKILL_SPELL` (with `--rust --out build/<name>`): the state fault is seen by the screen state hash (H0, U0, S13, S1,
  S7, S6), the draw fault by the draw hash only.
- `[Debug] RustStatusFault=1|2` and `RustUiWindowFault=1..4` (`--rust` builds): status's state fault is seen by R2,
  the window's by S4 and WN.

`GrTrace` does not repeat even on plain in three scenarios (Observed 2026-12-17), so compare it only before these
frames: `writer-hud-buttons` 1429, `writer-hud-keys` 840 (the automap), `writer-ls-lpalaceint-v2` 644.

### Round 9 (added 2026-12-17)

**The screen trace, format 4** (`# screentrace 4`, 2026-12-17, round 9's trace helper; fields in
`src/rust/notes/screen_trace_r9.md`): the state hash now also covers the level automap (screen 3: `S3`, the labels
`L3 <i>`), save and load (8: `S8`, the rows `R8 <i>`), the journal (10: `S10`), the options (12: `S12`, the edited
values `O12`), assess (20: `S20`), the credits (21: `S21`), the tutorial hint whenever it is shown (`T0`) and, on the
world map, its markers (`WM`, `WL <i>`), with each screen's button records (`B<screen> <i>`); in the options also the
applied copy (`C12`). The save rows' file times (printed in `R8` as `t`) are hashed only with `[Debug]
ScreenTraceSaveTimes=1`: they are the file system's, different per test folder and per run (repro-run.mjs dated
`repro.sav` "now" until 2026-12-18, and a fixed 2027-01-01 since: the next entry); the new row's `time()` is hashed, fixed under repeatable runs by `modern_repro_time`
(`include/modern/repro_time.h`, the next entry). `tools/screen-trace-diff.mjs` keys the new lines and refuses to compare format 4
with format 3.

**A fixed clock for the save screen** (2026-12-17, round 9; owner's answer the same day; notes
`src/rust/notes/screen_trace_r9.md`, "Job 2"): under repeatable runs only (`[Debug] FixedFrameTime`, the clang builds'
`FIXED_BUILD`), `modern_repro_time` (`include/modern/repro_time.h`, defined in `modern/repro.cpp`) gives the save
list's new row the date 2026-01-01 12:00:00 UTC plus the virtual clock's seconds; without the key it is `time()`, the
real clock. `game/new_saveload.cpp` routes `time()` to it under `MODERN_BUILD` (a macro after its includes; the VC6
bytes are unchanged); the Rust saveload port calls the same function. Each call is logged in summonerfix.log ("repro
time: fixed N" / "repro time: real N"). It is undone with the harness at the project's end
([Before the switch](future/rust-full-port.md#before-the-switch-items-to-circle-back-to)). The save files' own dates
stay the file system's (repro-run.mjs dates `repro.sav` "now"). *Changed later the same day (lead):* repro-run.mjs dates
`repro.sav` 2027-01-01 00:00 UTC, a fixed date later than any real file, so it still sorts first and two runs draw
the same date. Observed 2026-12-17: the same fixed value in two
repeatable runs of `writer-files-saveload-screens-v2`, the real time in a plain agent session; and four round-9
scenarios gave identical format-4 traces in two runs each, a planted `options_edit` change showing as `O12` (notes).

### The difftests of rounds 9 and 10 (entries added 2026-12-21)

These fifteen scripts were on `main` since rounds 9 (2026-12-17) and 10 (2026-12-18) but had no entry here until 2026-12-21. The
lines below are from each script's header (Observed). Like the earlier ones they run outside the game with no game files, need
`CLANG_DIR` and rustc with the `x86_64-pc-windows-gnullvm` target, build the module's Rust alone with rustc, and take `--mutate
NAME|all` as the negative control (a deliberate change in a copy under `build/`, never in the source tree; exit code 0 only if every
mutant was caught). Results: `src/rust/notes/<module>.md`.

| Command | Compares |
|---|---|
| `node tools/rust-saveload-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the save and load screen (screen 8, `game/new_saveload.cpp`, 36 functions) with logging stand-ins |
| `node tools/rust-options-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the options screen (screen 12, `game/new_options.cpp`, all 36) |
| `node tools/rust-automap-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the map screen and the world map markers, labels, reveal grid, console commands, states 7 and 9 (64) |
| `node tools/rust-side_screens-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all]` | round 9: the journal, assess, tutorial and credits screens (70) |
| `node tools/rust-sound_lib-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all] [--check]` | round 9: the sound library and EAX (53 public functions); `--check` runs the check-mode glue with its recorder |
| `node tools/rust-ds_layer-difftest.mjs [--cases N] [--seed S] [--runs R] [--no-run] [--mutate NAME\|all]` | round 9: the DirectSound and DirectSound3D layer, through the check mode itself over a fake device with failures (mutants in the Rust) |
| `node tools/rust-sndstream-difftest.mjs [--check] [--cases N] [--seed S] [--no-run] [--mutate NAME\|all]` | round 9: the sound streams with real mmio and ACM over generated wave files, a fake buffer and timer; `--check` the check mode with real multimedia timers (mutants in the Rust) |
| `node tools/rust-game_sound-difftest.mjs [--cases N] [--seed S] [--no-run] [--mutate NAME\|all] [--force-3d]` | round 9: `game/gamesound.cpp` and the sound emitters through the real check over a fake sound library; `--force-3d` runs the dead DirectSound3D branches |
| `node tools/rust-render_scene-difftest.mjs [--cases N] [--seed S] [--only F] [--no-run] [--stubs] [--check-glue] [--mutate NAME\|all]` | round 10: the scene (all 77 functions) on fake worlds; `--check-glue` tests the check build's glue |
| `node tools/rust-scene_effects-difftest.mjs [--rounds N] [--seed S] [--no-run] [--mutate NAME\|all] [--jobs J]` | round 10: shadows, shadow table, decals, projectors, lamp glows, snow (six units); odd seeds with `[Fixes] ShadowSizes`, even without |
| `node tools/rust-level_load-difftest.mjs [--rounds N] [--seed S] [--no-run] [--mutate NAME\|all] [--syntax] [--all]` | round 10: level loading (`game/s3d.cpp`, the alternative textures, the frame unit) over made-up level files; `--all` three seeds, then the mutants |
| `node tools/rust-lights-difftest.mjs [--rounds N] [--seed S] [--no-run] [--check] [--mutate NAME\|all]` | round 10: the units `vsdk/unnamed_lights_0x51e070.cpp`, `vsdk/unnamed_attached_lights_0x51fb10.cpp` and `vsdk/unnamed_ca_render_0x520420.cpp`; `--check` the `--rust-check` glue |
| `node tools/rust-gr3d-difftest.mjs [--cases N] [--seed S] [--only NAME] [--check-wrapper] [--mutate NAME\|all]` | round 10: 3D and polygons (five units); `--check-wrapper` the check-mode glue |
| `node tools/rust-gr2d-difftest.mjs [--cases N] [--seed S] [--no-run] [--stubs] [--mutate NAME\|all] [--check]` | round 10: 2D drawing and fonts (`vsdk/gr.cpp`, `vsdk/gr_font.cpp`, 63); `--check` the check glue, and each planted `[Debug] RustGr2dFault` 1 to 3 must be reported |
| `node tools/rust-vfx_lines-difftest.mjs [--rounds N] [--seed S] [--no-run] [--mutate NAME\|all]` | round 10: effect materials and lines (four units), the glue in check mode |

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
Both switches are read once in `modern_host_init` (`modern/host.cpp`) and are 0 when SummonerFix is loaded (the host is off).

| Key or flag | What |
|---|---|
| `[Debug] RustTraces=0\|1\|2` (64-bit builds) | who writes the trace and image files: 0 the C++ writer (the default in every build during stage 1), 1 the Rust writer only, 2 both. Under 2 the Rust writer writes the same file name with `.rs` before the extension (`trace.txt` -> `trace.rs.txt`; no extension: `.rs` appended), so the existing diff tools compare the pair unchanged. Any other value counts as 0. Accessors: `modern_rust_traces()` and `modern_rust_trace_path()` in C++ (`include/modern/modern.h`), `glue::rust_traces()`, `rust_writes_traces()`, `cpp_writes_traces()`, `trace_path_for()` and `trace_path_rs()` in Rust (`src/rust/pathfinding/src/glue.rs`). A writer that does not exist in Rust yet keeps writing from the C++ |
| `[Debug] RustHost=0\|1` | the host's side for stage 2: 1 the Rust host (the default in builds with `RUST_HOST`, set by `--rust`, `--rust-check` and `--retire`), 0 the C++ host; always 0 in the other builds. Accessors `modern_rust_host()`, `glue::rust_host()`. **Observed 2026-12-22:** nothing reads it yet |
| `link-build --rust` (also `--rust-check`, `--retire`) | also defines `RUST_TRACES_A`, `RUST_TRACES_B`, `RUST_TABLE_IMAGE`, `RUST_DS_TRACE`, `RUST_GL_TRACE` and `RUST_HOST`, and builds the crate with the instruments' cargo features `traces_a`, `traces_b`, `table_image`, `ds_trace`, `gl_trace` (`tools/rust-build.mjs` `INSTRUMENTS`; `spike-build.mjs` maps the defines back to the features) |
| `[Debug] HostTrace=1` (`[Debug] HostTraceFile`, default `agent\hosttrace.txt`; `modern/host_trace.cpp`) | one line per Win32 call of the host that changes the window, the display mode, the gamma ramp or a thread: `<frame> <call> <arguments> -> <result>` (`-` before the first epoch, `E <epoch>` at each save load, `T` for a line from another thread than the game's). Window handles are named by role (`game`, `probe`, `config`); the gamma ramp is its FNV-1a 64 hash. Traced: `ChangeDisplaySettingsA` (with the `CDS_TEST` probes), `ShowWindow`, `SetWindowLongA`, `SetWindowPos`, `SetActiveWindow`, `SetForegroundWindow`, the pixel-format probe window (`display.cpp`); `SetDeviceGammaRamp` (`gamma.cpp`); `CreateThread` and the config window (`keys.cpp`); full-screen exclusive acquire and release (`vk_device.cpp`). Not traced: the cursor clip (the host has none; `os_init`'s `ClipCursor(NULL)` is game code), the stream timer (`DsTrace` has it), agent mode's thread. Testing only, off by default |
| `link-build --retire traces_a,traces_b,table_image,ds_trace,gl_trace` | the rehearsal exe without an instrument's C++ writer: defines `RUST_<NAME>_RETIRED`, which each lane puts around its C++ writer once its Rust writer is proven (**Observed 2026-12-22:** no lane uses it yet, so the rows change nothing) |
| `node tools/host-trace-diff.mjs A B [--context K] [--no-threads]` | compares two host traces: the game thread's lines in order (the first difference with K lines of context), the `T` lines as a multiset; exit 1 on a difference |
| `tools/cpp-census.mjs --rest` | since 2026-12-22 splits the live C++ outside `game/` and `vsdk/` into "to port" and "behind a switch": a function that only `cpp_*` entry points outside `game/` and `vsdk/` reach (the C++ side of `RustHost`, `RustHarness`, `RustTraces`) is reference. The table image, globals image and start-up lists count as harness (before, as host) |

### Round 14, vk_a: the Vulkan device in Rust (added 2026-12-22)

Notes: [src/rust/notes/vk_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/vk_host.md). Under `--rust`,
`--rust-check` and `--retire` (with the Vulkan SDK) `modern/vk_device.cpp` and `modern/vk_post.cpp` run in Rust (`RUST_HOST_VK_DEVICE`, cargo
feature `host_vk_device`); `[Debug] RustHost=0` runs their C++ in the same exe.

| Key | What |
|---|---|
| `[Debug] RustVkFault=1\|2\|3` (test only; read at `vk_init`, Rust host only) | a planted fault in the Rust device: 1 the frame's first colour clear dark red instead of black (the forwarding only: the bars around the picture); 2 the read-back's red and blue swapped (captures and `PixTrace`); 3 the depth image's layout barrier at the frame's start left out (validation errors under `repro-run --vkvalidate`). 0 or absent in every normal run |

### Round 14, traces_b (added 2026-12-22)

Notes: [src/rust/notes/traces_b.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/traces_b.md). The sound
trace, the file trace, the globals image, the start-up lists and `experimental/repro.cpp` have Rust writers (`RUST_TRACES_B`, the
`--rust` builds); `[Debug] RustTraces` picks the side as for every instrument.

| Key or tool | What |
|---|---|
| `[Debug] RustTraces=2` with `SoundTrace`, `FileTrace`, `GlobalsImage`, `StartupLists` | the Rust files beside the C++ ones: `soundtrace.rs.txt`, `repro-filetrace.rs.txt` (or `filetrace.rs.txt`), `globalsimage.rs.bin`, `startuplists.rs.txt`. Each must equal its C++ twin byte for byte (`cmp`). Under 1 only the Rust file is written, under the C++'s name |
| `[Debug] RustTraces` and the repeatable runs | 1: the Rust drives `FixedSeed`, `FixedFrameTime`, `FixedFramePace` and the epoch (compare a run under 0 with one under 1: the state trace and the other traces). 2: the C++ drives and the Rust runs beside it on every call and compares; the counts and the first 20 differences in `agent\reprocheck.rs.txt` (`[Debug] ReproCheckFile`), rewritten at every epoch and every 600 frames, the last line `T epochs E frame F differences N` |
| `[Debug] RustTracesBFault=1..3` (test only) | a planted fault in this lane's Rust writers (a wrong seed, a skipped field, an off-by-one; the table in the notes); each must make the Rust file differ from the C++'s (or `reprocheck` report differences). Logged when set |
| `node tools/rust-traces_b-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the Rust number printing (`traces_b/fmt.rs`: `%.9g`, `%.6f`, `%d`, `%u`, `%lld`, `%x`, `%016llx`, FNV-1a, the two word sanitisers) against the C runtime's `printf` with the game build's flags, out of the game; `--mutate` runs the negative controls. Output `build/traces_b-difftest` |

### Round 15, the rest of the harness in Rust (harness, added 2026-12-23)

Notes: [src/rust/notes/harness_r15.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/harness_r15.md). The call
hooks of the sound trace, `rand` / `srand`, the save screen's clock, the alloc note, the planted crash, the host trace, and the entry
points of the device log and the OpenGL log are Rust in the `--rust` builds; the C++ stays behind the switches below.

| Key or tool | What |
|---|---|
| `[Debug] RustTraces=0\|1\|2` | now also picks the side of `HostTrace` (2: `agent\hosttrace.rs.txt` beside the C++'s) and `AllocTrace` (2: `agent\alloctrace.rs.txt`; the key is read from the ini by the first allocation, before WinMain), of the sound trace's hooks (2: the Rust hook around the C++ hook, each with its own arguments and depth) and of the device log's handle table and entry points. Each pair must be byte-identical (`cmp`) |
| `[Debug] RustHarness=0\|1\|2` | now also picks the side of `rand` / `srand`, of the save screen's clock, the written files' dates and `PlantCrash`. 2 runs both generators on every call and logs what it compared: `rust harness: at exit: rand compared N, differences D; clock compared ...` in `summonerfix.log` |
| `[Debug] RustHarnessFault=1..6` (test only, the Rust side only) | a planted fault: 1 `srand` seeds with one more (the state trace under `RustHarness=1`, the counts under 2); 2 `HostTrace`'s frame one too high; 3 `AllocTrace`'s sizes one too high; 4 the fixed clock one second late; 5 the sound trace's `snd_set_volume` without its volume; 6 `glBindTexture` not given to the Rust GlTrace |
| `[Debug] RustDsTraceFault=4` (test only) | the Rust handle table counts its ids by two (the `blk` / `wrt` lines and the id comparison, logged as `ds trace: handle ids differ`) |
| `node tools/rust-harness_r15-difftest.mjs [--seeds N (4)] [--count N (4000)] [--no-run]` | the real `repro.cpp` (without the trace), `host_trace.cpp`, `ds_shims.cpp` and `sound_trace.cpp` against the Rust, out of the game: the generator on five threads with its accessor and its log of callers, the clock and the file dates, the alloc note, the host trace, the handle table past its 512 slots, all 51 sound hooks. Sides 0, 1, 2 and an exe of the `--retire` form write the same files; the planted faults are caught. Links two exes: run it through the build lock. Output `build/h15-difftest` |
| `link-build --retire harness,traces_b,host_ds,ds_trace,host_gl,gl_trace` | the rehearsal without any C++ instrument and without the two check-mode recorders. `ds_trace` needs `host_ds` in the list, `gl_trace` needs `host_gl` (an `#error` says so) |

### Round 14, the table image in Rust (added 2026-12-22, table_image)

Notes: [src/rust/notes/table_image.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/table_image.md), section "The table image in Rust".

| Key or tool | What |
|---|---|
| `[Debug] TableImage=1` with `RustTraces=1` or `2` (builds with `RUST_TABLE_IMAGE`: `--rust`, `--rust-check`, `--retire`) | the Rust writer of the table image (`src/rust/pathfinding/src/table_image.rs`) writes it: under 1 instead of the C++ (same file), under 2 beside it (`agent\tableimage.rs.txt`; under repro-run `agent\repro-tableimage.rs.txt`); `cmp` the pair or `table-image-diff` it. The other `TableImage*` keys work the same; log lines start `table image (rust):` |
| `[Debug] RustTableImageFault=1\|2\|3` (test only) | a planted fault in the Rust writer: 1 the record hash seed, 2 `materials`' field `weight_mult` skipped, 3 the point number one higher. Each makes the `.rs` file differ from the C++ one from the first point |
| `node src/rust/pathfinding/src/table_image/schema-gen.mjs [--defines FILE]` | regenerates `table_image/schema.rs`: clang's `__builtin_dump_struct` calls for the 76 record types the table image dumps, with every value's place found by bit-index probes, and the members, constants and globals the walkers read. Run it after a header change of such a type (the Rust stays off with an error line when a global's size differs) |
| `cargo test --features table_image` (in `src/rust/pathfinding`) | the writer's number formatting against `_snprintf`, its comma lists against the C++'s `strstr` loop, the `.addr` parsing against `sscanf`, the schema's consistency |

### Round 14, step 0 (added 2026-12-22, helper_b): the host's interfaces, the Vulkan validation count

Notes: [src/rust/notes/host-crates.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/host-crates.md).

**`node tools/host-ffi-check.mjs [--gen] [--gen-dir DIR] [--fault 1|2|3] [--keep]`:** Rust against C for what the host shares with
other code. Run it under the build lock: it builds a C++ program and runs `cargo test`.
- **FFmpeg:** the offsets and sizes of the 55 structure fields `modern/bink.cpp` reads and its 16 constants, from a C++ program built
  against `FFMPEG_DIR`'s headers, against `src/rust/pathfinding/src/host_ffi/ffmpeg.rs`.
- **Vulkan:** size, alignment and every field of the 99 structures the renderer uses (`modern/vk_*.cpp` and those nested in them),
  `vulkan_core.h` against the `ash` crate's types (`host_ffi/vk_layout_gen.rs`, which the tool generates; `--gen` rewrites it, and a stale
  one is an error).
- **Shaders:** every SPIR-V word the C++ exe embeds (`obj/gen/vk_shaders.h` of the newest 64-bit clang link build, or `--gen-dir`)
  against the Rust's (`host_ffi/vk_shaders.rs`, compiled by the crate's `build.rs` with `glslc` and link-build's options).
- The Rust side is the test `host_ffi_dump` with the cargo feature `host_vulkan` (target folder `build/rust-host-ffi`). Exit code 1 on any
  difference. `--fault N` plants a fault in the Rust side's output (1 a wrong offset, 2 a missing field, 3 a changed shader word), which
  must be reported. **Observed (2026-12-22):** all 966 lines agree; the three faults are caught.

**`repro-run.mjs --vkvalidate`:** the run under the Vulkan renderer with the Khronos validation layer (`[Display] Renderer=Vulkan`,
`[Debug] VulkanValidation=1`; `Mode=Exclusive` becomes `Window`, any other mode is kept). Afterwards it counts the validation errors and
warnings in `summonerfix.log` (the host deletes the log at each start, so it is the run's), prints `vkvalidate: N errors, M warnings` and
writes `TRACE.vkval.txt` (the counts per message id, then the messages). The exe logs only its first 200 messages, so 200 means "at
least". A log without `vulkan: validation layer on` fails the run. `--vkcount LOG --out TRACE` counts a kept log without a run.

### Round 14, the Rust GlTrace writer (gl, added 2026-12-22)

Notes: [src/rust/notes/gl_trace.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/gl_trace.md), "The Rust writer".

| Command or key | What |
|---|---|
| `[Debug] RustTraces=1\|2` with `GlTrace=1` (`--rust` builds, `RUST_GL_TRACE`) | `src/rust/pathfinding/src/gl_trace.rs` writes the OpenGL call hash: under 1 alone into `GlTraceFile`, under 2 beside the C++ writer into the same name with `.rs` before the extension (`agent\gltrace.rs.txt`), from the same calls; the pair must be byte-identical (`cmp`, or `tools/gl-trace-diff.mjs`) |
| `node tools/rust-gl_trace-difftest.mjs [--seeds N (8)] [--frames F (3000)] [--fmt N (400000)] [--no-run] [--keep]` | the real `modern/gl_shims.cpp` and the Rust writer on random calls of all 48 entry points (with check-mode replays among them), out of the game: the Rust `%g` / `%.9g` against `_snprintf`; per seed the `RustTraces=2` pair identical and `RustTraces=0` against `1` identical; each planted fault caught. Links an exe: run it through the build lock |
| `[Debug] RustGlTraceFault=1\|2\|3` (test only) | the Rust writer only: 1 a wrong seed of an upload's pixel hash; 2 the fog colour's alpha left out of `Fogfv`; 3 the F lines' frame number one too high. Caught by comparing the `RustTraces=2` pair |

### Round 14 stage 2, the OpenGL shims in Rust (gl2, added 2026-12-22)

Notes: [src/rust/notes/gl_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/gl_host.md). Builds with
`RUST_HOST_GL` (`--rust`, `--rust-check`, `--retire`): the 48 `gl_shim_*` entry points and `gr_opengl_set_pixel_format` are Rust
(`src/rust/pathfinding/src/host_gl.rs`); `[Debug] RustHost=0` runs the C++ shims (`cpp_gl_shim_*`) in the same exe. GlTrace and the
check-mode recorder record before the call in both hosts, so they compare the two; PixTrace and captures compare the pixels.

| Command or key | What |
|---|---|
| `[Debug] RustGlFault=1\|2\|3` (test only; `RustHost=1` only) | a fault in the Rust forwarding, after the record: 1 the blend function's `GL_ONE_MINUS_SRC_ALPHA` destination factor passed as `GL_ONE`; 2 `GL_TEXTURE_ENV_MODE` `GL_MODULATE` passed as `GL_REPLACE`; 3 `GL_TEXTURE_MAG_FILTER` `GL_LINEAR` passed as `GL_NEAREST`. PixTrace and the captures must differ, GlTrace stays identical |
| `node tools/rust-host_gl-difftest.mjs [--seeds N (6)] [--frames F (300)] [--no-run] [--keep]` | the real `modern/gl_shims.cpp` (with `RUST_HOST_GL`) and the Rust shims (rustc alone, windows-sys from a cargo build in `build/`) drawing random frames through every entry point into a real OpenGL context of a hidden window, each frame read back through `gl_shim_glReadPixels` and hashed, with check-mode records and replays: per seed `RustHost=0` twice (repeatable) and `1`, frames and the C++ GlTrace identical, no pixel changed by a replay; each `RustGlFault` caught by the pixels and not by GlTrace; under `RustHost=0` the key changes nothing. Needs a `--rust` build first; links an exe: run it through the build lock |

### Round 14, traces_a (added 2026-12-22): the screen trace, GrTrace and PixTrace writers in Rust

Notes: [src/rust/notes/traces_a.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/traces_a.md).
Builds with `RUST_TRACES_A` (`--rust`, `--rust-check`, `--retire`) have both writers of each of the three traces; `[Debug]
RustTraces` (above) picks them. Under `RustTraces=2` the Rust files are `agent\screentrace.rs.txt`, the GrTrace and PixTrace
file names with `.rs` before the extension (repro-run's `repro-grtrace.rs.txt`, `repro-pixtrace.rs.txt`), and a saved odd
picture `pixodd-E-F.rs.bmp`; each must be byte-identical to its C++ twin (`cmp`).

| Key or tool | What |
|---|---|
| `[Debug] RustTracesAFault=1..3` (test-only; 0 the default) | plants a fault in the three Rust writers, logged at start: 1 a wrong hash seed (every screen S line, every Gr F line, every Pix P line), 2 a skipped field (`game_mouse_z` in the screen hash; the tmapper's vertex count in GrTrace; the last cell of a P line), 3 off by one (the epoch of the screen and Gr E lines, the frame of the P lines). A dual run with it must give files that differ |
| `node tools/rust-traces_a-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the hashes and the number printing of the Rust writers (`traces_a/out.rs`) against the C++ writers' own hashers (extracted from the three `.cpp` files into `build/traces_a-difftest/extracted.h`) and the C runtime's `%g`, `%.9g`, `%d`, `%u`, `%x`, `%08x`, `%016llx`, `%lld` (built with the 64-bit player build's flags). `--mutate` runs the negative controls. Needs `CLANG_DIR` and rustc |
| `node src/rust/pathfinding/src/traces_a/genfields.mjs HEADER OUT [--check]` | regenerates (or checks) `traces_a/fields_list.rs` from `include/engine/rust/traces_a_rust.h`'s descriptor list |

### Round 15, number formatting (format, added 2026-12-23)

Notes: `src/rust/notes/format.md`, `src/rust/notes/crt_inventory.md`.

| Tool | What |
|---|---|
| `node tools/rust-format-difftest.mjs [--rounds N] [--seed S] [--tables DIR] [--mutate NAME\|all]` | the crate's own formatter and number readers (`glue::cfmt`) against the C runtime the game links: every format of up to four characters after the `%`, random conversions and values, every format literal of the crate and (with `--tables`, a folder of extracted tables) of the game's texts, `_snprintf`'s cut, `sscanf`, `atof`, `strtol`, a FILE in text mode. `--mutate` runs the negative controls. Needs `CLANG_DIR` and rustc |
| `node tools/crt-inventory.mjs [--lib FILE.a] [--exe GAME.exe] [--md]` | the C runtime functions the crate declares, with files and call counts; `--lib`: which a built library still refers to; `--exe`: the DLL each comes from. Needs `CLANG_DIR` |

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

### Round 14 stage 2, the display host in Rust (display, added 2026-12-22)

`modern/display.cpp`, `gamma.cpp` and `host.cpp` in Rust (`src/rust/pathfinding/src/host_display/`; notes
`src/rust/notes/display_host.md`): define `RUST_HOST_DISPLAY`, cargo feature `host_display`, both set by `--rust`, `--rust-check` and
`--retire`; the C++ stays behind `[Debug] RustHost=0`.

| Key or tool | What |
|---|---|
| `[Debug] RustHost=0\|1` (builds with `RUST_HOST_DISPLAY`) | also picks the display, brightness and settings host: the Rust reads the key itself as the first thing of `modern_host_init` (WinMain's first call) and keeps the choice for the run. 1 (the default) logs `modern host: RustHost=1 (round 14 stage 2: the Rust host)` |
| `[Debug] RustDisplayFault=1\|2\|3` (test only, read under RustHost=1) | a planted fault in what the Rust gives OpenGL or Win32: 1 every mapped `glViewport` one pixel to the right; 2 the window one pixel narrower at set-up (HostTrace's `SetWindowPos` line shows it); 3 the bars beside the picture cleared dark blue. Each makes the picture (PixTrace) differ from a run without it. Logged when set |
| `node tools/rust-host_display-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the Rust's arithmetic (`host_display/pure.rs`: the output map, the window's fit, the viewport edges, the thumbnail's box filter, the captures' down-sampling and BMP headers, the address table's parsing and look-up, the log line, the gamma ramp, the FNV hash) and its printf conversions (`cfmt.rs`) against the C++ units' own code, extracted from their source into `build/host_display-difftest/extracted.h`, and the C runtime's `printf` / `fscanf` (the 64-bit player build's flags), out of the game. `--mutate` runs the negative controls. Links an exe: run it through the build lock |
| `tools/repro/display-badge.txt` | the fast-mode badge over the paused play menu (agent mode's `speedkey`, `[Game] SpeedMode=Hold`), for comparing the badge between hosts |
| `tools/repro/display-window-options.txt` | the first visit of `writer-options-playmenu` with its positions moved to a 1600x1200 `Mode=Window` window (the original's positions are the borderless window's). For the desk block (it moves the gamma) |

### Round 14, stage 2: the host parts' build rows (helper, added 2026-12-22)

Notes: [src/rust/notes/host-cnames.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/host-cnames.md) (the C names and the table of parts).

| Key or flag | What |
|---|---|
| `link-build --rust` (also `--rust-check`, `--retire`) | since 2026-12-22 (stage 2) also defines `RUST_HOST_DS`, `RUST_HOST_GL`, `RUST_HOST_DISPLAY`, `RUST_HOST_KEYS`, `RUST_HOST_MOVIES`, `RUST_HOST_FEATURES`, `RUST_HOST_JPEG`, and with the Vulkan SDK `RUST_HOST_VK_DEVICE`, `RUST_HOST_VK_DRAW`, with the cargo features `host_<part>` (`tools/rust-build.mjs` `HOST_PARTS`; the two Vulkan features turn on `host_vulkan`, so every `--rust` build with the SDK compiles `ash`). Each lane renames its C++ `cpp_*` under its define; `[Debug] RustHost` picks the side |
| `link-build --retire host_ds,host_gl,host_display,host_keys,host_movies,host_vk_device,host_vk_draw,host_features,host_jpeg` | the rehearsal without a host part's C++: defines `RUST_HOST_<PART>_RETIRED` and (all but `host_features`) the cargo feature `retired_host_<part>`, under which the Rust calls no `cpp_*`. `host_jpeg` also links neither libjpeg's 24 objects nor `jpeg_stub.c`. **Observed 2026-12-22:** with no lane's code in yet, the eight rows other than `host_jpeg` link with `unresolved 0`; `host_jpeg` leaves the eight `jpeg_*` entry points unresolved until the jpeg lane's Rust defines them |
| libjpeg under `RUST_HOST_JPEG` | once `src/rust/pathfinding/src/host_jpeg.rs` exists, the 24 objects are compiled with the eight public names as `cpp_*` (`-Djpeg_std_error=cpp_jpeg_std_error` ...) into `jpeg-cpp/` of the build folder, so a build without the define never links them |
| `node tools/traces-b-layout.mjs [--obj PATH] [--check]` | the traces_b layout table (`tb_layout`, 153 rows, `modern/rust_traces_b.cpp`) as Rust constants: reads the glue's object of a `--rust` build (default `build/link-exp-clang-x64-rust/obj/modern_rust_traces_b.obj`, with `llvm-readobj`: the bytes give the values, the `ADDR64` relocations mark the rows that are addresses) and writes `src/rust/pathfinding/src/traces_b/layout_values.rs`; `--check` only compares (exit 1 on a difference). The Rust reads the constants and the address rows from the table, and compares every constant with the table at start (a difference turns its writers off, logged). **Observed 2026-12-22:** 129 constants, 24 addresses. Run it after a change to a structure the table names |
| `tools/cpp-census.mjs --host-names FILE` | one line per live C++ function outside `game/` and `vsdk/`: group, unit, name, instructions, `to port` or `behind a switch` (tab separated) |

### Round 14, stage 2: the Vulkan back end's drawing half in Rust (vk_b, added 2026-12-22)

Notes: [src/rust/notes/vk_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/vk_host.md) (section vk_b).

| Key or flag | What |
|---|---|
| `node tools/rust-host_vk_draw-difftest.mjs [--seeds N (6)] [--n N (2000)] [--no-mutants] [--no-run]` | the real `modern/vk_draw.cpp`, `vk_tcache.cpp` and `vk_scene_level.cpp` (compiled into `host_vk_draw/difftest.cpp` with stand-ins for the device and the game, and recorders behind the Vulkan function pointers) against the Rust pure parts (`host_vk_draw/pure.rs`, rustc alone) on random inputs: the pipelines' blend factors, `gr_opengl_set_mode`'s state, the viewport mapping, the scissor and push constants of a draw, the tmapper's and bitmap's vertices, the read-back box filter, the texture sizes and levels, the image memory's free lists, the draw list's index renumbering. Each seed must agree; each of the 12 mutants (`--cfg vkb_mutants`) and planted fault 1 must be caught. No game files, no Vulkan device. Links an exe: run it through the build lock. Output `build/host_vk_draw-difftest` |
| `[Debug] RustVkDrawFault=1\|2\|3` (test only, read at `vk_draw_init`, the Rust host only) | 1 blend pair 3 (`SRC_ALPHA`, `ONE_MINUS_SRC_ALPHA`) gets the destination factor `ONE` (the forwarding only: the pipelines); 2 a level vertex's red and blue swapped where the draw list's client arrays become vertices; 3 every viewport one pixel lower (`gr_opengl_set_viewport`'s mapping). Each is meant to show in PixTrace and the captures, not in GrTrace (which is taken before the back end) |

### Round 14, the movie host in Rust (movies, added 2026-12-22)

Notes: [src/rust/notes/movies_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/movies_host.md).
Builds with `RUST_HOST_MOVIES` (`--rust`, `--rust-check`, `--retire`) have both movie hosts: the Rust one
(`src/rust/pathfinding/src/movies.rs`: the eight Bink calls through FFmpeg, `movie_play`, `movie_blit_frame`) and the C++ one
(`modern/bink.cpp`, `vsdk/unnamed_movie_0x5172f0.cpp`, as `cpp_*`); `[Debug] RustHost` picks one at start-up.
`--retire host_movies` leaves only the Rust. The two keys below are read by both hosts (and by every 64-bit build), so a
trace compares the hosts and the builds.

| Key or tool | What |
|---|---|
| `[Debug] MovieTrace=1` (`[Debug] MovieTraceFile`, default `agent\movietrace.txt`; test only) | one line per Bink event, opened at the first `BinkOpen`: `O <file> <w> <h> <frames> <fps num> <fps den> <audio rate or 0> on\|off\|silent` at each open, `E <file> 1\|2\|3` for an open that failed (no FFmpeg, not opened, no video decoder), `F <frame> <surface> <w> <h> <pitch> <x> <y> <hash>` for each frame `BinkCopyToBuffer` writes (FNV-1a 64 of the rows written), `S` / `K <frame> <surface>` for a copy skipped (no new frame / no scaler), `A <block> <samples> <hash>` for each audio block given to `waveOut` (FNV-1a 64 of its 16-bit stereo bytes), `X <block>` for a chunk dropped with every buffer busy, `C <frame> <frames> <blocks> <dropped>` at the close. `<file>` is the name after the last separator. No times: the pacing follows the wall clock, so the trace of a movie played to its end is the same in every run (Inferred; drops can differ with sound on). The only witness of movie sound: no other trace sees `waveOut` |
| `[Debug] MovieSilent=1` (test only) | no `waveOut`: the audio is decoded and converted as with sound, and each block traced as it would be given (no buffer is ever busy, so nothing is dropped); the movie plays without sound. For the runs that must not use the sound card |
| `[Debug] RustMovieFault=1\|2\|3` (test only) | the Rust host only: 1 the stereo channels swapped in each block given to `waveOut` (the forwarding only), 2 the last row of each frame not written, 3 `BinkNextFrame` skips a frame once (10 to 12). Each must make the MovieTrace differ from the C++ host's |
| `node tools/rust-movies-difftest.mjs [--game DIR] [--frames N] [--fault 1\|2\|3\|all] [--mutate NAME\|all]` | out of the game: the C++ and the Rust Bink calls on every `data\movies\*.bik` of DIR (default the main checkout's `Summoner\`, read only), each frame copied by both in both surface types (RGB565 and 24-bit BGR, a wider pitch and an offset, the whole buffers compared), the handles' four fields after every call, the results, then the two MovieTrace files and the two logs byte for byte; `MovieSilent=1`, so nothing is played. `--fault` and `--mutate` are the negative controls. Copies FFmpeg's five DLLs from `FFMPEG_DIR\bin` into `build/movies-difftest`. Links an exe: run it through the build lock |

### Round 15, the Bink decoder in Rust (bink, added 2026-12-23)

Notes: [src/rust/notes/bink_decoder.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/bink_decoder.md). In builds
with `RUST_HOST_MOVIES` the Rust movie host can decode the movies itself (`src/rust/pathfinding/src/movies/bink_dec.rs`, `bink_audio.rs`,
`bink_rgb.rs`; written from public descriptions and black-box measurements of FFmpeg, not from FFmpeg's source). The default stays FFmpeg.

| Key or tool | What |
|---|---|
| `[Debug] MovieDecoder=ffmpeg\|rust` | the Rust host only (`RustHost=1`): `rust` decodes the Bink files with the Rust decoder (video, audio, the two colour conversions) and loads no FFmpeg DLL; the default `ffmpeg` keeps round 14's FFmpeg path. Read at the first `BinkOpen`; the log says `movies: the Rust Bink decoder (MovieDecoder=rust)`. MovieTrace lines are the same as FFmpeg's, except the audio blocks' hashes (the samples differ by at most 1 in 0.05 % of the values, notes) |
| `[Debug] RustBinkFault=1\|2\|3` (test only) | with `MovieDecoder=rust`: 1 the inverse DCT's rounding constant 128 instead of 127, 2 the run blocks' scan number one higher, 3 the residue blocks' vertical motion negated. A log line names the fault; each must make the picture differ |
| `node tools/rust-movies-difftest.mjs --planes [--frames N] [--bink-fault 1\|2\|3\|all]` | the decoder alone (`movies/bink_planes_root.rs`, rustc) against FFmpeg's `binkvideo` and `binkaudio_rdft` through its API (`movies/bink_planes_difftest.c`, with the host's swscale and swresample calls): every Y, U and V plane of every frame, both surface types into a buffer with a wider pitch and an offset, the audio blocks' sizes and every 16-bit sample; samples off by exactly 1 are counted apart, anything more is a difference. Links an exe: through the build lock |
| `node tools/rust-movies-difftest.mjs --decoder rust [--bink-fault 1\|2\|3\|all]` | the host difftest (above) with the Rust side on `MovieDecoder=rust`: pixels, handles, results, logs and the MovieTrace against the C++ host on FFmpeg; the audio lines are compared by number and size only. `--bink-fault`: each planted fault must be reported |
| `tools/repro-run.mjs`: a scenario's `#ini Game SkipIntroMovies=0` | (2026-12-23) keeps the intro movies; every other scenario still runs with `SkipIntroMovies=1`. For the intro's MovieTrace |
| `AGENT_NO_MOVIE_ESC=1` (environment, `tools/agent.mjs start`) | (2026-12-23) no Esc while a movie is open: the intro plays to its end. Without it an Esc sent as a movie ends can reach the main menu and quit the game |

### Round 14 stage 2, the keys host (keys, added 2026-12-22)

`modern/keys.cpp` and `experimental/controller.cpp` in Rust (`src/rust/pathfinding/src/host_keys.rs`, define `RUST_HOST_KEYS`; notes
[keys_host.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/keys_host.md)). `[Debug] RustHost=0` runs the C++ in the same exe.

| Tool or key | What |
|---|---|
| `node tools/rust-host_keys-difftest.mjs [--seeds N] [--seed S] [--max-tries T] [--no-run]` | the C++ (both units `#include`d by the driver `src/rust/pathfinding/src/host_keys/difftest.cpp`) against the Rust (rustc alone, `--cfg host_keys_difftest`), out of the game: per seed a fake ini (odd entries: hex codes, long names, comments, mouse buttons, out-of-range numbers), a fake clock, a fake XInput (which DLLs exist, a state table per frame) and fake game globals; init, window messages, the entry points, reloads, the speed key, the controller's 300 frames with synthetic states; every call out and a state dump must be equal, and the parsers (`KeyParse`, `pad_key_parse`, `KeyNameOf`, `KeyParseSection`) too. Then the 13 mutants and the 3 planted faults must each make a seed differ. **Observed 2026-12-22:** 300 seeds equal (457,654 events), all 16 caught |
| `[Debug] RustKeysFault=1..3` | test only, the Rust host only: 1 every bound game key of `[KeyBindings]` one higher; 2 each `[ConsoleKeys]` command stored for the key one scan code higher; 3 `[Game] SpeedFactor` one higher (the badge, the `hotkeys:` log line). A log line names the fault |
| `tools/repro/keys-*.txt` | four scenarios for the lane: `keys-bindings-mouse` (keys as mouse buttons, mouse and side buttons as keys, a hex code), `keys-editor-console` (`ScriptEditorKey`, console keys), `keys-speed-badge` (the badge in the picture), `keys-controller-ini` (`[Controller] Enabled=1`; the agent's `pad` is refused in frame mode) |

### Round 14 stage 2, libjpeg's compression path in Rust (jpeg, added 2026-12-22)

`src/rust/notes/jpeg.md`; the IJG notice: [Credits](credits.md). In builds with `RUST_HOST_JPEG` (`--rust`, `--rust-check`, `--retire`)
the Rust defines libjpeg's eight entry points that `jpeg_write_file` calls, and `[Debug] RustHost=0` forwards them to the C library
(compiled with those names renamed `cpp_*`).

| Tool or key | What |
|---|---|
| `node tools/rust-jpeg-difftest.mjs [--cases N] [--seed S] [--objs DIR]` | the C library against the Rust on random pictures and settings (sizes 1x1 to 1280x960, qualities, the three DCTs, optimised tables, smoothing, restarts, sampling factors, colour spaces, multi-scan scripts, markers, row chunks; a third of the cases exactly the game's calls, half of those through the public names under each `RustHost`); every file byte-identical, and the computed parameters and warning counts equal. A layout check of the five public structures first. `--objs DIR`: link a link build's own libjpeg objects (its `jpeg-cpp` folder). Links an exe: through the build lock |
| `... --mutate all` / `--mutate N` | the negative control: 29 one-line changes of the Rust (a copy in `build/jpeg-difftest`), each must be caught |
| `... --faults` | the three planted faults, each must be caught |
| `[Debug] RustJpegFault=1..3` | test only, the Rust side: 1 the luminance table's DC step one larger, 2 the 0x00 after a 0xFF data byte left out, 3 the file's last byte not written (the stdio destination, the forwarding to the C runtime alone). 0 (the default) none |

### Round 14 stage 2, the features in Rust (features, added 2026-12-22)

`src/decomp/experimental/` except the controller and repro.cpp in Rust (`src/rust/pathfinding/src/features/`, define `RUST_HOST_FEATURES`,
cargo feature `host_features`; notes `src/rust/notes/features_host.md`). `[Debug] RustHost` picks the side at run time; the C++ is kept as
`cpp_*`. Every feature keeps its ini key.

| Tool or key | What |
|---|---|
| `node tools/rust-features-difftest.mjs [--cases N] [--seed S] [--mutate NAME\|all]` | the features' pure part (`features/pure.rs`: the widescreen placement and shifts, the cheats' clamp and experience rounding, the game options' thresholds, autosave's clamps, name match, slot choice and clock, the level reverb's flags and parse, the frame cap and field of view, the hi-res headers and scaling) against the C++'s formulas (`features/difftest.cpp`, the game build's clang flags), out of the game; `--mutate` runs the negative controls (29 mutants of `pure.rs`), each must be caught. Output `build/features-difftest` |
| `[Debug] RustFeaturesFault=1..3` (test only) | a planted fault in the Rust features: 1 the widescreen clip one pixel right of the shift (`gr::ui_set_clip`'s call only), 2 the autosave description's slot number one higher, 3 the experience multiplier truncates instead of rounding. Not logged (experimental.log is one of the witnesses) |
| `tools/repro/features-*.txt` | four scenarios with the features' keys on (widescreen in a 1600x900 window, autosave over three level changes and a timer, cheats in a fight, the other keys at once) |

### Round 13, the list box (added 2026-12-21, the listbox porter)

Notes: [src/rust/notes/listbox.md](https://github.com/kingmyth314/Summoner-Reverse-/blob/main/src/rust/notes/listbox.md).

| Command or key | What |
|---|---|
| `node tools/rust-listbox-difftest.mjs [--cases N (112000)] [--seed S] [--no-run] [--mutate NAME\|all]` | the list box unit's 56 functions, C++ against Rust on random list box worlds (layout stand-ins answer from the content); `--mutate all` runs 61 one-line mutants, each must be caught |
| `[Debug] RustListboxFault=1\|2` (`--rust` builds) | 1: one more pixel between the entries (`recalc_content_size`: state trace, draws); 2: the text shadow at x + 2 (`draw`: draw hash, GrTrace, GlTrace, PixTrace only). 0 or absent in every normal run; set it only through a scenario's `#ini` line |
| `link-build --retire listbox` | the `--rust` exe without the unit's 56 C++ reference bodies (`RUST_LISTBOX_RETIRED`, bodies only) |

### Round 13, editor_files (added 2026-12-21)

**`node tools/rust-editor_files-difftest.mjs [--cases N (54000)] [--seed S] [--no-run] [--stubs] [--mutate NAME|all]`**: the difftest of the
script editor's files lane (54 functions: the script, level table and level item writers, Save, Load, the action and parameter dialogs, the
message boxes; `src/rust/notes/editor_files.md`). The editor's unit is compiled with all three editor lanes' defines, so every public name the
lane calls is a logging stand-in of the test (`src/rust/pathfinding/src/editor_files/difftest.cpp`); `File::write_line` logs every line, so the
files are compared line by line. A case that makes either side crash is caught (a vectored handler); both sides crashing is counted apart (an
input the original crashes on too), one side crashing is a difference. `--mutate all`: 54 mutants, one per function. It links an exe: run it
through the build lock in a round.

Planted fault, Rust side only, off unless the key is set: `[Debug] RustEditorFilesFault=1` writes `+Actionx:` for `+Action:` in a saved
script's `#Objects`, `=2` drops its `#Doors` line (both seen by comparing the saved script with the settled build's).

### Round 12, step 0 (helper_a, added 2026-12-20)

**`[Debug] FillAlloc=<byte>` and `[Debug] AllocTrace=1`** (`modern/repro.cpp`, `include/modern/repro_alloc.h`; notes
`src/rust/notes/allocators.md`): repeatable runs only (`FixedSeed` or `FixedFrameTime` set). The game's allocator (the C++ of
`vsdk/memory.cpp` in the clang fixed builds, or the Rust of the module allocators) reports every block it hands out: `operator new`'s
`malloc` block and `Mempool::allocate_in_mempool`'s block. FillAlloc fills it with the byte (decimal or `0x..`); AllocTrace writes
`agent\alloctrace.txt` (or `[Debug] AllocTraceFile`): `<ordinal> h <size>` or `<ordinal> m <size> <pool> <offset>` per block of the main
thread, `E <n>` at each epoch, `#` comments; never a heap address. Not covered by the fill: direct `malloc` callers, the stack,
`NoRlsAllocPool` reuse. Observed 2026-12-20: built and linked in `--rust`; in-game runs are the game agent's (round 12).

**`tools/alloc-trace-diff.mjs A B [--from-epoch N] [--context K]`**: compares two AllocTrace logs (the ordinal is not compared, the
rest of each line is); prints `identical (...)` or the first differing line with context and the blocks per epoch; exit 1 on a
difference, also when one log is shorter.

**`tools/rust-file_objects-difftest.mjs [--cases N] [--seed S] [--runs R] [--no-run] [--mutate NAME|all]`**: the difftest of the modules
file_objects and allocators and of devices 2 and 3 (`src/rust/notes/devices.md`): each function's Rust export against its C++
reference (the units' bodies, the derived reference classes, `allocators_cpp`'s operators) from one saved world (the object, a bump
heap of the driver, a test Mempool, the common block), rows per function; links with `-force:unresolved` (the units' other callees
are never reached; a name the test does reach and nobody defines jumps to nowhere, so a crash there means a missing stand-in).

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
*Round 14, stage 1 (ds, 2026-12-22; `src/rust/notes/ds_trace.md`, "Round 14"):* in `--rust` builds the log has a Rust
writer (`src/rust/pathfinding/src/ds_trace.rs`, `RUST_DS_TRACE`). `[Debug] RustTraces=1` has it write `DsTraceFile` alone,
`RustTraces=2` both (the Rust's file is `agent\dstrace.rs.txt`; it must be byte-identical to the C++'s: `cmp`).
`[Debug] RustDsTraceFault=1..3` (test only) plants a fault in the Rust writer: 1 a wrong block-hash seed, 2 the `blk` /
`wrt` lines without their block number, 3 every call line's frame + 1. `node tools/rust-ds_trace-difftest.mjs [--runs N
(12)] [--frames F (400)] [--seed S] [--keep]` runs the real shims out of the game (mmio, ACM, DirectSound without
playing, a timer thread refilling a buffer) in both modes and checks the files are identical, each fault is caught, and
`RustTraces=0` / `1` write one file. **Observed** 2026-12-22: 12 runs identical, the three faults caught; in the game, 13 sound scenarios (`--rust`, `RustTraces=2`) byte-identical and each fault caught on two.
*Round 14, stage 2 (ds2, 2026-12-22; `src/rust/notes/ds_host.md`):* in `--rust` builds the shims themselves are Rust
(`src/rust/pathfinding/src/host_ds.rs`, `RUST_HOST_DS`): the proxies and their method tables, ACM, mmio, the timer and every
argument word of the log's lines. `[Debug] RustHost=0` (and check mode) runs the C++ shims (`cpp_ds_shim_*`) in the same exe,
so `DsTrace` of `RustHost=0` and `1` compares the two hosts. `[Debug] DsReadBack=1` (test only, both hosts, needs `DsTrace`)
asks the device back after each Set call (volume, pan, frequency, format, the 3D buffer's and the listener's values, an EAX
property) and writes the answer on the Set's line after its result: ` rb 0x<hr> <values>`. `[Debug] RustDsFault=1..3` (test
only, the Rust host) plants a fault: 1 the device gets a volume 100 off (seen only with `DsReadBack`), 2 the value word of
`dsb.set_pan` left out, 3 a seek from the start lands 2 bytes further. `node tools/rust-host_ds-difftest.mjs [--runs N
(8)] [--frames F (300)] [--seed S] [--fmt N (200000)] [--no-run] [--keep]` checks the method tables against `vsdk/snd/ds.h` by
method name, the number words against the C runtime, and out of the game (real devices, nothing played) that the log of
`RustHost=0` and `1` is byte-identical in deterministic runs, each fault is caught, the timer-thread runs' `RustTraces=2`
pairs are identical, and the `--retire host_ds` form equals `RustHost=1`. **Observed** 2026-12-22: all of these passed (4 + 2 + 4 + 2 runs, 200,000 numbers, 44 slots).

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
- `postmsg MSG WPARAM LPARAM` (hex): any window message, e.g. `postmsg 20b 10000 0` for side button 1 (`WM_XBUTTONDOWN`);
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
  for its appearance effect before it emerges, as after a cast. Used to reproduce C317 (2026-10-20). Since 2026-11-03 it refuses when no Player record is free (five: four heroes and a summon), where the game itself would stop with "No more player slots";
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
