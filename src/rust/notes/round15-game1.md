# Round 15, stage 1: the retired exe played against golden (game1, 2026-12-23 to 24)

Question: does the exe with every module's C++ retired (`--retire all`) play as the settled C++ build did (the golden traces,
`tools/golden-diff.mjs`)? Exes: ra4 (`--retire all`) and ru4 (`--rust`), both of 534b33d9. Every scenario of the batch has every instrument on.

## Result

- **Observed:** all 417 batch scenarios played on ra4: 388 equal to golden, 29 not. Each of the 29 was classified below; none is a fault of the game's code.
- Two real faults were found on the way: F1 in the game's Rust (fixed before ra4), F2 in the test harness (fixed after ra4).
- An instrument that golden's own two settled runs do not repeat (`not-golden.txt`: mostly DsTrace) is not judged. For seven scenarios the picture, screen,
  state or OpenGL traces are judged only up to the frame where the two settled runs part.

## Faults

- **F1** (Observed on ra2; fixed in 534b33d9): a wrong console argument does `longjmp` over Rust frames whose `rust_eh_personality` returned nothing, and the game
  ended without a report. Scenarios: `writer-ls-console`, `writer-console-engine`, `writer-console-gr3d-args`, `console-wrong-arguments` (new). All play to the end on ra4.
- **F2** (Observed in play and in code; the lead fixed it after ra4): the harness's `out!` evaluated its arguments inside the test for room in the 16 KB answer, and `calli`, `callt`
  and others pass the act itself as an argument: once the answer was full, commands no longer ran. The C++ evaluates them first. `items-popup` showed it at frame 1317.
  Not in the game: only agent mode has it.

## The 29

| Class | Scenarios | Evidence |
|---|---|---|
| `pf_grid` rows without cells, `doors` padding (table image) | 19 | below |
| One picture cell, same OpenGL calls | 3 (`ls_temples-palace-sneak`, `ls_world-worldmap-stage9-v2`, `writer-pickup-bag`) | below |
| Held key cut short (focus) | 5 | below |
| F2 | `items-popup` | above |
| Files read after the script's last frame | `writer-spells-hit04-blind-joseph-v2` | Observed: equal up to the last scripted frame, 1600; the game was stopped only about 900 frames later and had opened the next files. Equal to golden on replay |

**Table image.** Observed, by dumping both tables on ra4, ru4 and the settled exe in all 19 scenarios (`--tableimage-dump pf_grid,doors`): nothing differs but
- `pf_grid_row::cells` (8 bytes at +0x08 on x64) of rows whose `num_cells` is 0. `pf_read_region` (0x49cc50, `game/pathfinding.cpp`) writes the pointer only when the row has cells, in C++ and in
  Rust alike; the row comes from the static `pf_grid_row_pool`, so it keeps what an earlier level left there. The only reader, `pf_grid_hash_find`, loops up to `num_cells` and never uses it;
- the byte `sound_ref::_pad0b` of a door's `open_sound`, which no code writes (alignment after `params[3]`). The dump shows it through the overlapping name `_unk6c`: params 255,10,1 and a
  padding byte of 0 read as 68351. With another padding byte the number falls inside the exe's address range and is printed as a pointer, which differs with the exe's load address.
  Every named field is equal.
The settled exe differs from golden in the same way in the same scenarios.

**One picture cell.** Not a property of the Rust (Observed): golden's run 1 against run 2, both the settled exe, has one stray cell with identical OpenGL calls in 9 of 417 scenarios; the retired
exes had it in 5 of 776 batch runs. The cause is **Unknown**.

**Held key cut short.** The camera (and only it) parts from golden while the script holds a key. The game's `WM_KILLFOCUS` handler calls `key_flush`, which releases held keys; another
window taking the focus is outside the test.
- Observed: `writer-motion-steer-iona` (focus lost at frame 602, parts at 604), `writer-goals_doors-locked-door` (694, 696), `writer-lights-fire-vulkan` (559, 561): the host trace has the
  `SetWindowPos ... HWND_BOTTOM` line of a lost focus two frames earlier, golden's has none there.
- Inferred: `writer-load-catacombs` (parts at 579, key held 500 to 590) and `writer-3d-slew-walls-v2` (parts at 301, key sent at 300; focus lost at frame 1): the same shape, no line at the frame itself.
- Replayed on ra4, all five equal golden (`writer-goals_doors-locked-door` twice; a first replay had one stray picture cell). The settled exe lost a held key too: in one replay of
  `writer-motion-steer-iona` it parted from golden at frame 611 (its host trace was not kept).

## One picture wholly different: still open

`levels48`, one replay on ra4: the picture of frame 5760, 60 frames after a level load, differs in 99 of 144 cells; game state and OpenGL calls are equal, and so is the picture of frame 5820.
- **Observed:** not seen again in the other plays of `levels48`: retired ra, ra2, ra4 (one batch run and four repeats), and settled (golden, one replay, four repeats).
- **Observed:** the settled exe does the same elsewhere: golden's run 1 against run 2 of `late_bosses-luminar-fight` has one such picture (frame 8700, 99 cells, same OpenGL calls).
- So it is not a property of the Rust alone; it was never seen on the settled exe in `levels48` itself. No picture was kept, and the cause is **Unknown**.

## Other runs (Observed, 2026-12-23 to 24)

- Editor: 14 of 14 equal golden on ra2, 2 of 2 on ra4. Vulkan with the validation layer: 28 of the 30 played on ra4, all equal golden (stopped for the next exe).
- `[Debug] PlantCrash=600` on ru4, ra4, the first Rust-only exe and the settled exe: each writes `errorlog.txt` and ends by itself within 14 s, no box. By name the Rust-only report's
  stack reads plant_crash_tick, game_tick, main_loop, WinMain, as the settled one does.
- `[Debug] FillAlloc=0xCD`: ru4 and ra4 play `walk-masad` and `writer-statscreen` equally. `mp_shared-console`: settled, ru2 and ra2 equal. No placeholder line (`mp_stub`, `gr_stub`) in any run's log.
- `items-popup` with F2 fixed (Rust-only exe of b830f234): every frame both runs have agrees with golden. It still ends at another frame each time: its script (20 KB sent) is longer than the
  agent's 16 KB buffer, so its last commands never arrive and `repro-run` ends the game when it likes. The scenario was split on 2026-12-24 (below).
- A table name whose sound file does not exist cannot reach `snd_load`: `snd_get_handle` refuses it first (Observed in code), so that failure path was not played.
- The linker folds functions with the same code; `startup-lists-diff.mjs` then named `whee`'s handler differently in every ra4 run. The tool now applies the rule of `exe-objects.mjs`.

Not run: `writer-sound-options-volume`, `writer-options-playmenu`, `writer-ui-options`, `writer-console-summoner`, `display-window-options` (they change the desktop); scenarios without a golden
run: `ai_think-stealth`, `avoidance-console`, `player-console`, `writer-gameplay-character`, `save_check-load`.

## Stage 2: the Rust-only exe of b830f234 against golden (Observed, 2026-12-24, unless tagged)

Batch 417 of 417 played: 389 equal golden at the first run, 28 not. Editor 14 of 14, Vulkan 30 of 30 with the validation layer (0 errors, 0 warnings). No fault of the Rust-only exe found.

| Class of the 28 | Scenarios | Evidence |
|---|---|---|
| Table image (above) | 21 | For 20, dumps of this exe and of the settled one differ only in rows without cells and `_unk6c`. `writer-ls-khosanistrng-act1` (`doors[1]`) equalled golden on replay and its first run was not dumped: class **Inferred** |
| One picture cell | 2 (`writer-tour-ionaext`, `writer-doors-console`) | That cell equals golden on replay |
| Focus lost | 2 (`input_os-sysinfo`, `gametarget-ground-point`) | State equals golden on replay (`gametarget-ground-point` then had one stray picture cell) |
| Files read after golden's end | 2 (`phoenix-dive`, `writer-spells-hit04-blind-flece-v2`) | Only the length of the file list differs, the same way in both runs |
| Script over 16 KB | `items-popup` | All common frames agree before the cut; split below |

`writer-tour-ionaext` lost the focus in two of its three replays (host trace: frames 1123 and 2975) and its state parts from golden two frames later; its first run and the other replay have golden's state.

- **Both writers** (`RustTraces=2`) on ru4: 16 scenarios, 191 pairs of files, all byte-identical.
- **Check mode** (`--rust-check` of cdc9e0a6), 10 scenarios: 104 modules report, 0 differences; 120 pairs of trace files identical. Judged against golden, this build differs in the first frame
  after a load (the draws of the loading screen, known since `mainmenu.md`), in the file trace (it reads the tables once for each side) and in sound calls. State equals golden in the nine that have a golden run.
- **Saves both ways**: a town (`pt-20`), a dungeon (`pt-12`) and a late save (`pt-41`), written and loaded by the Rust-only exe, the settled exe and `Sum-orig.exe`, 33 saves. Every field `savinfo` reads
  (party, inventory, gold, flags, journal; not the clock) equals the original's; positions agree within 0.02. The Rust-only and the settled exe write byte-identical saves from the same source, and
  their state traces after loading any of them are identical (300 frames).
- **Texts**: `summoner.cfg` (written once in `writer-options-mainmenu`, the same 64 bytes) and `RegistryDump=1` (345 lines) are byte-identical to the settled exe's in three
  scenarios. `experimental.log` differs only in measured times, `summonerfix.log` only in the instruments' own lines (Rust writer named, address count, image size).
- **`FillAlloc=0xCD`**: `walk-masad`, `writer-statscreen`, `writer-files-save-reload` equal the settled exe with the same fill.
- **`items-popup` in three parts**: `items-popup-types-a`, `-types-b`, `-inventory`; each script and answer is under 16 KB, settled twice and the Rust-only exe are identical in every trace, and the
  capture shows the inventory. The old scenario opens and closes the popup in one frame, and **no trace sees that**: with those calls removed the state, screen, picture, OpenGL and table traces of a first
  version of `-types-a` did not change. The committed parts leave the popup open for one frame, so the screen trace records its item, line count and buttons for all 360 types. The popup is not drawn there.
  No golden run yet; the old `items-popup` is kept.
