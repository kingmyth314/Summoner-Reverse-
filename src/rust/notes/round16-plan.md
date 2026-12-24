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
