# Round 16: the switch (plan, 2026-12-24)

The last round of the Rust port: the 64-bit game is built from Rust alone. Base: a2c46dbd (pushed), tag `cpp-reference-2026-12-23`.

## The owner's answers (2026-12-24)

- **Multiplayer is not ported.** It was "last"; now it is out, and the game tells a player who picks it on the menu.
- **The C++ stays in the repository, and every C++ build stays buildable** (shipped, fixed, experimental; VC6 and clang; 32 and 64 bits). It
  only leaves the Rust game's build. This replaces the earlier idea of deleting it at the end.
- **The testing tools stay in the Rust game**, off by default.
- **The Rust movie decoder is the default** (the credits looked right to the owner). FFmpeg stays for the C++ builds only.
- **The controller check with the owner comes last.**

## Steps

| Step | Contents | Done when |
|---|---|---|
| 1 | `MovieDecoder` defaults to `rust`; the message box for Multiplayer | movies play with no FFmpeg DLL in the folder; the box is seen in a capture and Ok returns to the menu |
| 2 | Missing references, recorded with the golden exe while it is at hand: the 5 gamma and options scenarios, the 3 `items-popup` parts, one scenario that draws the item popup | each recorded twice and equal, or listed as not repeatable |
| 3 | One command builds the exe with cargo alone: no `link-build` folder, no C++ archive, no alias list, no libc++; CI builds it | the exe is equal in play to `rustonly3`; a clean checkout builds it without `CLANG_DIR`'s C++ step |
| 4 | Clean-up of the Rust: planted-fault keys, check-mode glue, the FFmpeg path, `cpp_*` calls. The normal-play checks: real clock, real save dates, no test key set | each row of "Before the switch" is done or decided |
| 5 | Full retest on the final exe: 417 OpenGL, 14 editor, 30 Vulkan, the new ones, saves both ways with `Sum-orig.exe`; a desktop block (ask the owner first) | no unexplained difference |
| 6 | The controller check with the owner; docs, quick start, player instructions | the owner says the switch is final |

Order matters in one place: step 4 removes the check mode, so whatever still needs a side-by-side comparison (step 2) comes before it.
After the switch: SummonerFix into the game's code, the script editor for players.

## Log

- **Steps 1, 3 and 4 done** (commits 6103bbd4 to c1ef3dd5). After each one the exe's functions were compared with the previous exe's; what differed was replayed.
- **A leftover found late:** 43 branches of the features module still asked for the C++ side (a switch fixed to 1). Taken out; the instructions are the same but for three
  functions where the compiler wrote a comparison another way.
- **Step 2:** the three `items-popup` parts and `inventory-popup-scroll` (new) recorded twice with the settled exe, equal, stored in the golden set. The five gamma and
  options scenarios wait for the block on the owner's desktop. `mainmenu-screen` differs from golden on purpose (the new message box), so its golden stays the C++'s.
- **Normal play** checked without any `Fixed*` key: real clock, real save dates, autosave label. The first try wrote no autosave because the folder held 33 saves (the game's own limit is 32).
- **Saves with the original:** 33 exchanges. The original's load list puts the newest file first, and `repro.sav` carries a date in the future: a run with `Sum-orig.exe` loads
  whatever the last `repro-run` left there. The exchange script happens to leave the right file; a repeat outside it must put the save into `repro.sav` too.
- **The table image's known class** (`pf_grid` rows without cells, door padding) is checked field by field now, with the row's `num_cells` read on both sides (a planted value is
  reported). A table that did not change is not repeated in the dump, so its last dump counts.
- **Step 5, replays done:** 417 OpenGL (381 equal, 36 explained), 14 editor, 30 Vulkan (28 equal, 2 explained, 0 validation messages): the table is in `docs/future/rust-port.md`, round 16.
  `writer-hud-keys` and `features-widescreen-keys` post Ctrl+S, whose effect depends on the window's focus in both builds: judge them only when nothing else runs, against a run of the C++ made the same way.
- **Pushed** 2026-12-24 22:15 with the tag; GitHub's CI passed (9 min 24 s). **The block on the owner's desktop** passed the same evening; it found the minimise fault (both versions; `docs/future/rust-port.md`, round 16).
- **Left:** the controller.
