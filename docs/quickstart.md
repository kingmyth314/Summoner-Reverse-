---
title: Reproduce and play
nav_order: 1.5
---

# Reproduce and play
{: .no_toc }

How to get from a fresh clone of this repository to each result it claims: the byte-matching proof, the 32-bit
fixed and experimental builds, the 64-bit game, and the test harness. Each recipe ends with what you
should see. Checked from a fresh clone on 2026-10-26 (**Observed**): the sweep gave 5,613 matches and the 64-bit
player build linked with nothing unresolved *(that was the C++ build; the Rust game is built from a clean checkout by the CI workflow on every push)*. Where things stand now: [Current state](status.md).

**Only want to play?** You need the first, second, fourth and fifth row of the table below (the game, Node.js, llvm-mingw, Rust), then go to [step 3](#step-3-build-and-install-the-64-bit-game-rust).

1. TOC
{:toc}

## What you supply

Nothing below is in the repository: no game files, compilers or third-party DLLs.

| Item | Version used | Where it goes | Needed for |
|---|---|---|---|
| **Summoner** PC, v1.40 (sold in digital stores) | `Sum.exe` 1,785,856 bytes; this project's copy has SHA-256 `f22c84a17ae4023a9113a68c76647feee41044ecde56ffb358744db47f8bf9d3`, which carries a no-CD edit in `cd_find_drive` / `cd_set_root` ([decompilation plan](decomp-plan.md)). Steam's copy is the same file (**Observed** 2027-01-01) | the install copied (or hard-linked) to `Summoner\` inside the repository (git-ignored) | everything |
| **Node.js** | 26 (24 until 2026-12-22) | on `PATH` | every tool in `tools/` |
| **Visual C++ 6.0 + Service Pack 5** | `c2.dll` 12.00.8966 | anywhere outside the repository; `VC6_DIR` = its `VC98` folder | the byte match, the 32-bit VC6 builds; also the VC6 headers and libraries the 32-bit clang build links against ([Setup](setup.md), [Sources](reference/sources.md)) |
| **llvm-mingw** (UCRT, x86_64 host) | 20260908 (clang 23.1.1); LLVM 16 or later needed (`-ffp-eval-method`) | `CLANG_DIR` = its `bin` folder | the 64-bit game (its linker), the clang builds, SummonerFix |
| **Rust** (rustup, stable) | 1.100.1, target `x86_64-pc-windows-gnullvm` | on `PATH` | the 64-bit game |
| **FFmpeg**, LGPL shared build | n9.0 (BtbN) | `FFMPEG_DIR` = the extracted folder (headers in `include\`); its five DLLs beside the 64-bit exe | movies in the 64-bit C++ builds (without it they are skipped); the Rust game needs none |
| **Vulkan SDK** (LunarG, optional) | 1.4.363.0 | its installer sets `VULKAN_SDK` | the Vulkan renderer in the 64-bit C++ builds (without it, `Renderer=Vulkan` falls back to OpenGL); the Rust game has its shaders compiled in |
| libjpeg 6b source (optional) | `jpegsrc.v6b.tar.gz` | `third_party\jpeg6b\jpeg-6b` | JPEG screenshots in the rebuilt exes (without it a stub is linked and says so) |

The downloads, with URLs and checksums, are in [Sources](reference/sources.md). The analysis tools (REA, Ghidra,
x64dbg) are only needed to repeat the reverse engineering, not to build: [Tooling setup](setup.md).

## Step 1: verify the byte matching

```powershell
$env:VC6_DIR = 'C:\path\to\vc6sp5\VC98'
$env:VC6_STRICT = '1'
node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt
```

Compiles every unit with VC6 SP5 and compares each function with `Summoner\Sum.exe`. **Expect:**
`259 units: 5618 match, 2 wrong target, 305 differ, 1 not found` and `5618 matched there, 5618 now, 0 lost` (5,613 and 310 before the round of 2026-11-10).
A different `Sum.exe` than the one above may lose a few matches (the no-CD bytes are already accounted for).

## Step 2: build the 32-bit exes (VC6)

```powershell
node tools/link-build.mjs --config shipped        # build\link\Sum-rebuilt.exe: the decompiled game as it shipped
node tools/link-build.mjs --config fixed          # build\link-fixed\Sum-fixed.exe: 61 bugs fixed in the source (2026-12-21)
node tools/link-build.mjs --config experimental   # build\link-exp\Sum-exp.exe: plus the new features
```

**Expect** `259 units (... 0 failed); unresolved 0; multiply defined 0`. These run like the original: in the game
folder with SummonerFix's `dinput.dll` ([SummonerFix](summonerfix/index.md), built with
`tools/build-summonerfix.ps1`). What each configuration changes: [builds](builds.md),
[fixed build](fixed-build.md), [experimental build](experimental-build.md).

## Step 3: build and install the 64-bit game (Rust)

```powershell
$env:CLANG_DIR = 'C:\path\to\llvm-mingw\bin'
rustup target add x86_64-pc-windows-gnullvm
node tools/rust-game.mjs
```

Output: `build\rust\Summoner-x64.exe`. **Install:** copy that one file into a Summoner folder, beside `Sum.exe`. It needs no other DLL, no
SummonerFix, no settings program and no ini (**Observed** 2026-12-25 in a clean folder). There is no finished download yet (2026-12-30). Since 2027-01-01 a [setup program](installer.md) can do the copying; it is built here too.

**Settings** (updated 2026-12-25): press `F10` or `F2`, or choose Options. All settings are on six pages inside the game; the window, the view, VSync, the frame cap and the render scale change at once, the others offer a restart, and a display change you do not confirm within 15 seconds goes back.
If the game does not start or shows no picture, start `Summoner-x64.exe -settings`: a normal window opens with the key bindings, display,
game options, controller, cheats and the script editor. What you save there goes into `summonerfix.ini` beside the exe, and only what you changed.
The template that explains the keys is `src/summonerfix/summonerfix.ini`; copying it is optional. *(2026-12-30: four newer keys are not in it: `[Game]` `FriendlyFire`, `QuicksaveSlots`, `ItemComparison`, `LootKey`; they are [explained here](rust-game-fixes.md).)*

**Renderer:** OpenGL is the default. Choose Vulkan on the page Display for real character shadows, smooth light, soft shading and the render scale; without a graphics driver for Vulkan 1.3 the game starts with OpenGL instead and says so in `summonerfix.log`.

**Battle** (since 2026-12-25), in the main menu where Multiplayer was: your heroes and computer friends against an army, outside the story. Choose one of six ready-made battles, or put your own together: place, hero, level, companions, up to five groups
on each side (40 fighters a side) and whether friendly fire is on. It gives no experience or loot and never touches your saved games. *Save as* keeps your battle as `skirmish\NAME.txt` beside the exe; such a file can be given to others.

**Script editor**, for modders: tick it in the settings (page Extras), then press `ScrollLock` in play. Save keeps dated copies, and the settings window (`-settings`) can undo
all of its files: [Script editor](sum-exe/script-editor.md#in-the-64-bit-game).

Start `Summoner-x64.exe`. Saves go to `savegame\` as in the original, and load in the original and in every other build. `summonerfix.log` beside it says what
it found. Bugs of the original it fixes, always on: [Bug fixes in the 64-bit game](rust-game-fixes.md). Network multiplayer is not part of this game (owner, 2026-12-24); since 2026-12-25 the main menu has **Battle** in its place (above). `Renderer=Direct3D` and `Glide` start OpenGL.

## Moving it to another computer

*Added 2026-12-30.* Nothing is installed: the game is a folder. Copy the whole Summoner folder, with `Summoner-x64.exe` in it, to the other computer (any place you can write to), and start the exe there.

| In the folder | Needed? | Why |
|---|---|---|
| `Summoner-x64.exe` | yes | the game |
| the 11 files `*.vpp` (`tables`, `summoner`, `chars`, `items`, `effects`, `music`, `sounds`, `cutscene`, `levelm`, `levele`, `levelt`) | yes | all of the game's data; the exe opens them by name (**Observed**, `files.rs`, `main_loop.rs`) |
| `data\` | take it whole | the three movies are in `data\movies`; other files in it replace those in the archives, a texture pack for example (**Observed** in the code and in use) |
| `savegame\` | if you want your saves | the same saves work on both computers |
| `summonerfix.ini` | optional | your settings and key bindings. Without it the game starts with its defaults, fitted to the new screen, which is the better start on a computer with another graphics card or monitor |
| `summoner.cfg` | optional | the volumes and the detail options |
| `mods\`, `skirmish\` | if you have them | your mods and your own battles |
| `Sum.exe`, `Summoner.exe`, `dinput.dll`, `binkw32.dll`, `lch_strings.tbl` and the rest | no | they belong to the original game, its launcher and SummonerFix; they do no harm (**Observed**: only the launcher, `Summoner.exe`, names `lch_strings.tbl`; no source of this game does) |

**What the other computer needs**
- **No other program and no DLL.** The exe asks only for libraries that are part of Windows (**Observed** 2026-12-30: its import table), and for `vulkan-1.dll` when you choose Vulkan, which comes with the graphics driver. The settings are in
  the ini, not in the registry, so there is nothing to carry over there. Rust, Node.js and the other build tools stay at home.
- **64-bit Windows 11** (**Observed**: all tests ran there). Windows 10 should work (**Inferred**: nothing the game uses is known to be missing), but was not tested. A 32-bit Windows cannot start it.
- **For Vulkan, a graphics driver with Vulkan 1.3** (**Observed** in `host_vk_device/device.rs`). With a separate graphics card and a built-in one, Vulkan takes the separate one. If Vulkan cannot start, the game uses OpenGL.
  To use it: `F10`, Display, Renderer, Vulkan, and restart. The line `renderer: Vulkan started` in `summonerfix.log` says that it worked.

**If Windows stops the exe:** it is not signed. SmartScreen may show "Windows protected your PC" (**Inferred**; More info, then Run anyway, for a file you built yourself). With Windows 11's Smart App Control on, Windows can refuse
an unsigned program with no such choice: it did so with other freshly built programs of this project (**Observed** 2026-10-21, [SummonerFix](summonerfix/index.md)). This exe itself was not tried against either.

**Try it out** (since 2026-12-30). Open PowerShell in the game's folder and type one of these; both only write a text file, nothing is sent anywhere:

| Command | What it does |
|---|---|
| `.\Summoner-x64.exe -report` | writes `summoner-report.txt`: Windows, graphics card and driver, whether OpenGL and Vulkan start, missing or damaged game files, settings that differ from the standard, the end of the log. Your user name, the computer's name and folders outside the game are left out |
| `.\Summoner-x64.exe -speedtest` | asks first, then plays the same battle with each renderer, about 45 seconds in all, and adds the speed to the report. Settings and saves stay as they are |

**If files are missing or cut short,** the game says which, in a window, instead of crashing. On a computer with two graphics chips the exe asks NVIDIA's and AMD's drivers for the strong one (**Inferred**: how the drivers answer was not tested); for Vulkan the card can be chosen (`[Display] GraphicsCard`).

**If it starts without a picture,** start `Summoner-x64.exe -settings` and choose other display settings, or take `summonerfix.ini` away once.

Not tested: a move to a second computer from start to end. The parts were: a folder with only the game's own data files, the three movies and the exe started and played on the test computer (**Observed** 2026-12-25).

## Step 3b: the 64-bit C++ build

The build the Rust game was made from, kept as its reference.

```powershell
$env:CLANG_DIR = 'C:\path\to\llvm-mingw\bin'
$env:FFMPEG_DIR = 'C:\path\to\ffmpeg-n9.0-latest-win64-lgpl-shared-9.0'
node tools/link-build.mjs --config experimental --compiler clang --arch x64
```

Output: `build\link-exp-clang-x64\Sum-exp-clang-x64.exe`. It needs no SummonerFix: its display, key bindings,
brightness, settings and widescreen are in its own source ([the player build](future/modern-port.md#the-player-build-the-64-bit-experimental-exe-2026-10-26)).
**Install** into a Summoner folder, beside `Sum.exe`:

| File | From |
|---|---|
| `Sum-exp-clang-x64.exe` | the build folder |
| `avformat-63.dll`, `avcodec-63.dll`, `avutil-61.dll`, `swscale-10.dll`, `swresample-7.dll` | FFmpeg's `bin` folder |
| `summonerfix.ini` | the one SummonerFix uses (`src/summonerfix/summonerfix.ini` is the template); the 64-bit exe reads the same keys |
| `SummonerFixConfig.exe` (optional) | `tools/build-summonerfix.ps1`; edits the ini, `F10` opens it in game |
| `Sum-exp-clang-x64.addr` (only for tests) | the build folder: agent-mode commands with Sum.exe addresses need it; the game starts and plays without it (checked 2026-10-26) |

Start `Sum-exp-clang-x64.exe`. Settings come from `summonerfix.ini` (`[Display] GameWidth`, `[KeyBindings]` ...),
not from the registry. `summonerfix.log` beside it says what the build found (`modern host`, `registry: game WxH`,
`movies: ...`). Saves go to `savegame\` as in the original, and are interchangeable with the 32-bit builds' saves.

**Not yet tested in 64-bit:** a real controller *(2026-11-03: the brightness slider, the monitor ramp, the mouse bindings and the controller code, through agent mode's `pad`, were checked: [fixed build](fixed-build.md#checked-2026-11-03))*.

## Step 4: run the tests

The tests drive the game through **agent mode** ([Tools](tools.md#toolsagentmjs-agent-mode)): `tools/agent.mjs` writes commands
to `agent\cmd.txt` and the game answers in `agent\result.txt`. Use a **test folder**, never your own saves:

1. A folder outside the repository (the tools default to `..\..\SummonerToolchain\rebuilt-test`, or `--game DIR`
   / `SUMMONER_GAME`) holding hard links to the `.vpp` archives, copies of `data\`, `summoner.cfg`, `binkw32.dll`,
   `eax.dll`, an ini, and test saves in `savetest\` (`[Debug] TestSaves=1` makes every exe use that folder).
2. `Sum.exe` copied there as `Sum-orig.exe`, with SummonerFix's `dinput.dll`, for the original's runs.
3. The exe under test with its `.addr` file. The `.addr` maps Sum.exe addresses to the rebuilt exe's; link-build
   writes it only after a full hybrid build (`node tools/hybrid-build.mjs src/decomp/game/*.cpp src/decomp/vsdk/*.cpp --out build/hybrid-all`),
   so run that once.

| Test | Command | Expect |
|---|---|---|
| Save state per level | `node tools/link-savecheck.mjs OUT Wolong:Wolong ... --exe Sum-fixed-clang-x64.exe --fixes` | the 64-bit exe: about 5-35 dwords beyond the original runs' spread per level, all monster and NPC positions and goals (float rounding), plus a 144-dword block of party timers on some runs (test timing) ([details](future/modern-port.md#float-expressions-in-double--ffp-eval-methoddouble-2026-10-26)) |
| Every level | `node tools/link-soak.mjs OUT --exe Sum-exp-clang-x64.exe` | 45 of 48 levels; the same 3 crash in the original (a character killed by the test's fire walls whose death move has no animation) |
| Screens | `node tools/link-screencheck.mjs OUT --exe ...` | identical menus and prologue; small differences in animated views |
| Two builds, frame by frame (since 2026-12-12) | `node tools/repro-run.mjs --save S --script tools/repro/X.txt --out T`, then `node tools/trace-diff.mjs A B` | the first frame where two runs or builds differ; the way the Rust rounds compare builds ([repeatable runs](future/repeatable-runs.md)) |

**Practical rules** (each cost a failed run once): stop one exe (`node tools/agent.mjs stop`) before starting
another, since the game is single-instance (the 64-bit build has `[Debug] MultiInstance=1` for test folders since 2026-12-16); set ini keys inside the existing section, as a second `[Debug]` section
is ignored; Esc on the main menu quits the game.
