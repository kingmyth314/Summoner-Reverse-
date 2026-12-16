# save_check: round 6 pilot notes (2026-12-16)

Pilot `save_check` of round 6 (`round6-plan.md`, "New checks"): a check of the bytes of every save the game writes and
of the records of the tables it parses, beside the state trace. No porting. Everything below is **Observed** on
2026-12-16 unless tagged.

## What was built

- `src/decomp/modern/file_trace.cpp` (new, `MODERN_BUILD`; empty hooks without `FIXED_BUILD`), behind `[Debug]
  FileTrace=1` (off by default; with it off no file is opened and every hook returns at once). Output
  `agent\filetrace.txt` (`[Debug] FileTraceFile`), format in the file's head comment:
  - **files written**: every file opened by `File::open` in write mode, its bytes as passed to `File::write` (before
    the cipher), emitted at `File::close` with an FNV-1a hash, the path relative to the game folder (so the two test
    folders give the same name) and, when the bytes are `savegame_state`'s buffer, the save's section map (header,
    thumbnail, visit counts, each level's data block, each conversation block, items, inventory, living, camera,
    item objects, quest flags, level items, two-stage, map labels, hot buttons). This covers every save: `savenow`,
    the quicksave (Ctrl+S, `quicksave` 0x40e7c0), the Save screen and the experimental autosave all end in
    `savegame::write` -> `File::write` (Inferred from the code for the last three; only `savenow` ran here);
  - **tables**: every `TextFile::Open` writes an `O` line (file name, size, text hash); at the end of the first frame
    after any open, the parsed records of **eight table families** are dumped from the game's arrays: items
    (`item_types`), materials, spells, experience, the character records (`char_infos`, with every move list
    walked; one `.tbl` per character), the music tracks, the 1,000 localized strings, and (added after the acceptance
    runs; one plain and one `--rust` run at 08:18-08:20 gave identical file traces with it) the level script table with events.tbl's flag / int / float hashes. About 20
    other table files get only their `O` line (below). Pointer fields are zeroed in the record bytes and printed as what they point
    at (the string, the pointed-at block's bytes, or an index into the array); runtime fields that are not parse
    results are zeroed and not printed (`ItemType.mesh`, every `sound_ref.handle`, `move_info.anim`). A table whose
    dump did not change since its last dump writes its `T` line with `same` and no records.
  - The dumps read the public symbols, which are Rust statics under the same names where Rust owns the data
    (`char_infos`, `move_infos`, `localize_strings`), so the C++ and `--rust` builds dump alike.
- Hooks, each one line under `#ifdef MODERN_BUILD`: `vsdk/unnamed_vfile_0x5128b0.cpp` (`File::open_found`'s write
  branch, `File::close`), `vsdk/unnamed_vfile_rw_0x525720.cpp` (`File::write`), `vsdk/parse.cpp` (`TextFile::Open`,
  which no Rust module renames), `experimental/exp_hooks.cpp` (`exp_frame_end`). The hooks sit in the file layer, not
  in `savegame::write` or the table parsers, because those units (`level_scripts.cpp`, items, spells, characterinfo)
  are or will be ported and their C++ leaves the `--rust` exe.
- `tools/file-trace-diff.mjs A B [--all] [--thumbnail]`: names the first written file (first differing offset, its
  save section, differing bytes per section) or table dump (first differing record, its name, byte offset in the
  record, differing pointer fields) that differs; `A --extract N OUT` writes the N-th written file of a trace (a save
  to load in another build; the extract of plain2's last save was byte-identical to `savetest\quicksave.sav` on disk).
- `tools/repro-run.mjs --filetrace` sets the keys and copies the trace to `TRACE.files.txt`.
- Scenarios `tools/repro/save_check-saves.txt` (02-iron-golem: `savenow` at frames 200, 900, 1400; F3 at 600) and `tools/repro/save_check-load.txt` (a walk and a `savenow` after loading another build's save).
- Strict sweep of the three touched units: 183 match, 0 lost; `tools/check.mjs`: 0 errors, full sweep 5,618 matched, 0 lost. Plain and `--rust` x64 and the 32-bit clang build: unresolved 0, multiply defined 0.

## Acceptance (Observed, 2026-12-16, 07:04-07:15)

One run writes 3 saves (270,755 bytes each), 243 `O` lines and 28 table dumps (8.8 MB trace).

| Comparison | State trace | File trace |
|---|---|---|
| plain run 1 against plain run 2 | identical, 1,500 frames | identical with the thumbnail left out (below); the raw traces differ in it |
| plain against `--rust` (all round 1-6 modules) | identical | identical (thumbnail apart) |
| planted save fault (`write_camera`: `state[8] += 1`, scratch build) | identical | caught in all 3 saves: `section camera +0x24`, 1 byte |
| planted table fault (items' armour `$Weight` multiplier 0.01 -> 0.0101) | **identical** | caught at the first dump: `items` record 279 (Heavy_Boots), offset 0x12c |
| plain's save loaded in plain / in `--rust`; `--rust`'s save loaded in plain / in `--rust` (900 frames) | all four identical | all four identical (thumbnail apart) |

The table fault left the 1,500-frame state trace unchanged: nothing the trace hashes reads armour weight in that
scenario. Only the file trace saw it.

**The thumbnail is not repeatable.** Two runs of the same exe give 56 to 107 different bytes in the save's thumbnail
section (201x151 pixels read back from the frame), and the cross-load runs 2,592 to 5,449; every other section is
identical. The frame-900 save's thumbnail was identical in every run. The cause is Unknown (the state trace is
identical, so the rendered state should be; a render input outside the trace, or the read-back, Inferred). The tool
therefore counts thumbnail differences and does not compare them unless `--thumbnail` is given; the `gr_hash` pilot's
renderer hash is the place to find the cause.

## What is not covered, and why

- **No quicksave or Save-screen save ran.** The scenario presses F3 at frame 600, which opens the Save screen
  (`new_hud.cpp`: `hud_key_save` -> screen 8) and writes nothing by itself; the quicksave is Ctrl+S (`quicksave`
  0x40e7c0). The scenario was first written believing F3 was the quicksave (corrected 2026-12-16 after the runs).
- **The autosave** (experimental build) was not run: `repro-run` forces `[Experimental] Autosave=0` after the
  scenario's `#ini` lines, and its description holds the wall clock time (`autosave.cpp`: `localtime`), so its header
  differs between any two runs by design (Inferred from the code).
- **Tables not dumped**: the boss tables (`*_boss.tbl`, arrays inside each boss's state, partly Rust-owned), the level
  tables (`level_items.tbl` goes into the save's level-items section, which the save bytes cover; the level script
  tables, `_dlg.tbl`, `_surfaces.tbl`, `cutscene.tbl`), the
  alternate textures, cameras, credits and detail levels. Their opens are recorded (`O` lines, text hash) but not their
  records. Each needs a dump function of about 10-20 lines with its struct's pointer fields.
- Text-mode files (`File::write_line`) are not recorded; no save uses them.
- Save **loading** is checked only through the state trace after a load, not byte by byte (the load reads the file
  into the same buffer; a check of `read_*` would compare the game state, which the trace already does).

## For the later rounds

- Run `--filetrace` in the porters' scenarios whenever a module touches the save or a table (level scripts:
  `savegame`; items, spells, characterinfo, gameplay): the state trace can miss a wrong table value for the whole
  scenario.
- Port order is free of this check: it reads arrays, not the code that fills them, so it stays valid when the
  parsers and `savegame` move to Rust, as long as the data keeps its symbol and layout.
- Find the thumbnail's nondeterminism before relying on it; until then compare saves without it.
- **A lock collision** (cause Unknown): from 12:02:48Z the lock handed `rebuilt-test2` (slot 1) to session after
  session while `Sum-revert-b.exe` (started 07:02:16 local) ran from that folder; this agent's call logged
  "removed dead ticket" three times at 12:03:26.9Z just before its start (lock log lines 72-75), and other agents'
  sessions (game, retire, sound_log, gr_hash) ended within seconds in the same minute. Three of this agent's starts
  (07:03:27-07:03:58 local) failed with EBUSY on `agent\repro-statetrace.txt`; each had already copied
  `savetest\repro.sav`, rewritten `summonerfix.ini` (restored by repro-run) and may have deleted `agent\cmd.txt` while
  that exe ran, so the run of `Sum-revert-b.exe` should be judged with that window in mind. The session script then
  waited for any exe running from its folder before starting.

## Times (2026-12-16, from `date`)

Start 06:44; file trace, hooks and tool written 06:51; plain and `--rust` built 06:55 / 06:59; sweep 0 lost 06:59;
first good runs 07:04-07:05; fault builds 07:03 / 07:11; cross-load and fault runs 07:12-07:15; notes committed 07:17; level script dump, 32-bit clang build and check.mjs (full sweep 5,618, 0 lost) 07:25-08:15; plain3 / rust3 08:18-08:20.
