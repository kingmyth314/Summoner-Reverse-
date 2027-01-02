---
title: Setup program
nav_order: 1.55
---

# The setup program (`Summoner-setup.exe`)

**Status (2027-01-01):** built and tested, **not published**. Whether a game program may be offered for download at all is still open ([Public release](public-release.md)).

The owner's idea, 2027-01-01: a program that turns a player's own copy of Summoner into the Rust version, so that a download never has to contain the original. One file of 3.4 MB: the [64-bit game](rust-game-fixes.md) is packed inside.

## What it does

1. **It looks for your copy:** in its own folder, in Steam's libraries, in GOG's list, in Windows' list of programs, and in the usual folders. If it finds none, you show it the file `Sum.exe`.
2. **It checks the copy:** `Sum.exe` must be there, and the eleven archives (`*.vpp`) must be complete. An archive that was cut short is noticed, because each one holds its own size.
3. **It adds the new game,** in one of two ways:

| Choice | What happens |
|---|---|
| **Install** | `Summoner-x64.exe` and two small text files go into the folder of your copy. No file that was there is changed. The saves work in both games |
| **Make a separate copy** | the game's files (1.4 GB) and your saves are copied to `Games\Summoner` in your own folder, and the new game goes there. Needed when Windows does not let programs write to the original's folder, `Program Files` for example |

It can put a shortcut on the desktop. **To update or remove** the new game, start the setup program again. Removing takes away only what it put there; your saves and settings stay, and so does any file you changed in a separate copy.

It uses no network, asks for no administrator rights and writes nothing into the registry.

## Without the window

| Command | |
|---|---|
| `Summoner-setup.exe -check [DIR]` | says what it finds, changes nothing |
| `Summoner-setup.exe -install DIR [-to DIR2] [-shortcut DIR3]` | adds the game to the copy in DIR; with `-to`, makes a separate copy in DIR2 |
| `Summoner-setup.exe -remove DIR` | removes the new game |

It ends with code 0, or with 1 and a sentence about what is wrong.

## Why an installer and not a patch

**Observed (2027-01-01):** the new game is a new program. 0.32 % of its bytes stand in the original's `Sum.exe` too, and a patch made against the original is as large as the new game compressed alone. A patch would contain the whole new game all the same, so the setup program says openly what it is.

## Checks (Observed, 2027-01-01)

- `tools/installer-test.mjs`: 30 cases with made-up copies, among them a running game, a write-protected folder, half a copy, a file in use, a missing `Sum.exe`, a cut-short archive, a damaged setup program. Installing beside the original, making a separate copy and removing leave the original's files byte for byte the same.
- With a Steam copy, which was only read: found by itself, copied in about 4 seconds, and the game started from the copy and loaded a save. The Steam folder's files kept their sizes and times.
- The windows: one copy and several, installing again, a separate copy with its progress bar, stopping it, removing, "Play now".
- Steam's `Sum.exe` and eleven archives are the same, byte for byte, as the ones this project works with.
- The game's new build options (no folder names of this computer) change nothing in play: 18 recorded scenarios equal the reference.

**Not tested:** a copy from GOG or from the original discs, another language, Windows 10, a virus scanner other than Windows' own. **Known:** the program is not signed, so Windows may warn about it or refuse it. It was written for v1.40; the archives of older versions were not compared.

## Building it

```powershell
node tools/rust-game.mjs
node tools/installer.mjs
node tools/installer-test.mjs
```

The source is `src/rust/installer/`. Both build tools stop if a folder name of the building computer is left in a program.
