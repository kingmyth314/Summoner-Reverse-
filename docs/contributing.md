---
title: Documentation standard
nav_order: 7
---

# Documentation standard

Every finding is written up in this `docs/` folder as it is made, so the repository can
be pushed to GitHub and published with GitHub Pages at any time.

## Where things go

| Content | Location |
|---|---|
| A topic about `Sum.exe` | `docs/sum-exe/<topic>.md` with `parent: Sum.exe` |
| Another binary (for example `Summoner.exe`) | new section `docs/<binary>/index.md` with `has_children: true` |
| A third-party patch or mod | `docs/patches/<name>.md` with `parent: Patches` |
| Every new name | `symbols/sum.symbols` via `node tools/symbols.mjs add` (the source of truth); `docs/reference/address-map.md` only for addresses that need narrative context |
| Every external link or downloaded file | `docs/reference/sources.md` |
| Tool or environment changes | `docs/setup.md` or `docs/tools.md` |
| A Rust port round | its plan and notes in `src/rust/notes/`, its results in `docs/future/rust-port.md` (one section per round); testing-only changes on the list "Before the switch" in `docs/future/rust-full-port.md` |
| Headline findings | the table in `docs/index.md` and the root `README.md` |
| What a player gets | the first section of `README.md` and `docs/index.md`, in plain words; history goes further down or on the linked pages (2026-12-30) |

## Page rules

1. **Front matter.** Every page starts with `title`, `nav_order`, and `parent` when it
   belongs to a section (Just the Docs theme).
2. **Summary first.** Open with one or two sentences that state the conclusion.
3. **Evidence level on every claim:** **Observed** (read from code, assembly or bytes, or seen when it ran: *added 2026-12-21*),
   **Inferred** (concluded from code, not run), or **Unknown** (open question).
4. **Name functions twice:** our label and Ghidra's default, for example
   `FrameTimer` (`FUN_00501510`). Addresses are lowercase hex with `0x`.
5. **Show the code.** Quote the assembly for anything that hinges on exact instructions,
   and use cleaned-up pseudocode for structure.
6. **Evidence table.** End analysis pages with the REA evidence IDs for key claims.
7. **Corrections stay visible.** When a finding changes, fix the page and add a short
   `{: .important }` note that says what changed.
8. **Dates are absolute** (2026-12-21), never "yesterday" or "last round" (*written down 2026-12-21; the rule was in AGENTS.md*).
9. **A bug goes into `sum-exe/game-bugs.md` only once it is confirmed in the code and in the game**, through a path a player can take; a
   test command that reaches what a player cannot proves nothing (G312 was withdrawn for that).
10. **Diagrams** use Mermaid code blocks, which render on both GitHub and the Pages site.

## What never goes in the repository

- Game files: executables, DLLs, `.vpp`, `.bik` (enforced by `.gitignore`).
- A player's saves. Only the purpose-made test saves in `testsaves/` are allowed (2026-11-03), built as its README says.
- Third-party binaries such as patch DLLs. Record source, size and SHA-256 instead.
- Credentials or personal paths beyond what is needed to reproduce the setup.

## Screenshots

Allowed since 2026-11-03 (the owner's decision): pictures of our own tools' windows, and captures of the game running
that show a change (before and after). They go in `docs/assets/screens/`, a few hundred KB at most (game captures
960 wide as JPEG, windows as PNG), and each has a caption with the exe, the build or setting, and the date. Every
byte stays in the history, so keep the set small (about 20). No personal paths or names in the picture: the save
editor's first page shows the save's full path, so it is captured on another page. These are not the game's own
image files, which stay out (above).

## Before a push

1. `node tools/docs-check.mjs`: no missing front matter, no broken relative link or `#anchor`. A renamed heading
   changes its anchor, and the tool finds the links that still use the old one.
2. When a result changes what works, update [Current state](status.md), the summary box at the top of a long page
   (as in the [Modern C++ port](future/modern-port.md)), and `AGENTS.md` if a command, invariant or pitfall changed.
   The pages stay chronological under their summary.
3. The VC6 sweep still ends with `0 lost` (`AGENTS.md`, "Invariants").

## Publishing to GitHub Pages

*(Done on 2026-11-01: the site is published from `main`, folder `/docs`; kept for reference.)*

1. Create a GitHub repository and push this folder.
2. In the repository, open **Settings > Pages**, choose **Deploy from a branch**, pick the
   branch, and set the folder to `/docs`.
3. GitHub builds the site with the Just the Docs remote theme from `docs/_config.yml`.

To preview locally (optional; requires Ruby):

```bash
cd docs
bundle init
bundle add github-pages --group jekyll_plugins
bundle exec jekyll serve
```
