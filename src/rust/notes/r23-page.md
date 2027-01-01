# Round 23, lane page: the encyclopedia's screen (2026-12-31)

`[Game] Encyclopedia` (0), `[Game] QuestHints` (1), `[Game] EncyclopediaKey` (none). Files: `encyclopedia/page.rs` (state, input, rows, places: no game calls), `encyclopedia/page/game.rs` (opens it, input, pause, the
journal's button), `encyclopedia/draw.rs` (a child of `settings/game_page_draw.rs`, for its pen), `encyclopedia/page/invented.rs` (invented entries), `encyclopedia/page/tests.rs`. One-line hooks in `side_screens.rs` (two: input, drawing), `host_keys.rs`,
`ls_core.rs`, `mainmenu.rs`, `settings/game_page_draw.rs`; the page is another `Who` of `settings/page_host.rs`.

## Step 0: where the journal has room (Observed, captures of the unchanged exe at 640x480, 800x600, 1024x768, 1366x768 and 1920x1080, 2026-12-31)
The journal is one picture, full but for its title line: between the right arrow and the close button there is only a bronze line, x 410 to 597 of 640 and 660 to 958 of 1024. The button stands on that line, at the same share at each of the three sizes. Wide
screens show the 1024 picture in the middle, and the button goes with it.

## What the page takes from the entries
- **One function makes the entries:** `source()` in `encyclopedia/page/game.rs`, once each time the page opens. `[Debug] EncyclopediaSample` = 1 (a few invented entries), 2 (615 entries, one with 600 answers), 3 (none) is for tests.
- The page shows the entries of a part in the order it gets them (in a search, those with the words in their title first), quests under the headings "Main story", "Other quests" and "Finished". The heading comes from the entry's key `next` and from guide.rs's notes
  "main story" and "finished" (`section`): change them there and here together.
- A text may hold line breaks. Characters above 127 are the game font's own numbers, as record hands them over; the search folds them to plain letters (`fold`).
- A link to a number outside the list, or to the entry itself, shows as plain text.
- `Entry::note` stands grey under the title in the text. In the list it stands beside a title of one row when both are whole there; else a place's note ("you are here") has a row of its own and the others are left out. Quests have none in the list, the headings say it.
- Hints are never searched, never counted as news, and shown one at a time. When an entry's hints change, they are closed again. They stand after the first texts of an entry, before its first heading, link or answer. When the button would be below the screen there (640x480 with
  `TextSize=150` and a long journal text), the hints come before the text, without heading and explanation.

## Design
- **Marks (a small green square)** on an entry and its tab: its text is not the one last looked at. What the book holds when it is first opened after a game is started or loaded is not marked: otherwise everything would be, in every session. So what was heard between loading and the
  first opening has no mark. An entry is read when the player leaves it; an entry that only a search passed over is not.
- Kept until another game is loaded (`forget`, beside `history::forget`): marks, opened hints, the part and the entry last seen in each part. Nothing goes into a save.
- **Keys:** typing searches (title and text, all words, without accents), Backspace and Delete take letters away, Esc ends the search, then closes. Tab and Shift+Tab: parts. Arrows, Page Up and Down, Home, End: the list, or after Right or Enter the text, where Up and Down stop at links and
  Enter opens them; Left goes back to the list. Backspace without a search, the mouse's fourth button or Back: to where the link was. The page's own key closes it unless it is a letter, which belongs to the search.
- **Where it opens:** play, a conversation, the journal; not over a message box or the tutorial, in cutscenes, the editor or a battle. It pauses only what was not paused.
- The rows are made when the entry, its hints or the size change, the list's titles when the size changes.
- **Titles in the list are never cut** (second pass, 2026-12-31: "Find the Ring of ..." stood there three times): what does not fit goes on in a second or third row, a little to the right. The rows of an entry are one thing for the mouse and the arrow keys. Finished quests are grey.
- **A search finds the beginnings of words:** "ring" finds "rings", not "offering".

## Evidence
All Observed on 2026-12-31 unless said otherwise. The runs against the base and in the conversation used the exe of commit 2b905792; the only change to the game after it is the name of one setting.
- **Off is the game as before:** `screens-journal` (1,800 frames), `side_screens-journal-scroll-v2` (2,380), `writer-journal-shop` (3,375), `conversation-merden` (3,600) against an exe of the base commit: state, file, picture, OpenGL and renderer traces are the same bytes, and the
  traces show that the screens of the scenarios were open. (A first set of runs at another window size never opened the journal and proved nothing; it was thrown away.) With the setting on and the page not opened, `conversation-merden` is the same bytes as well.
- **From the journal:** opened with the button for 70 frames, used, closed: the state trace of all 1,800 frames is that of the run without it.
- **In a conversation:** open from frame 950 to 1250 of a talk with Merden. While it is open only the wall clock (`t`) and the sum hash `h` change (Inferred: because the clock is in it); then each of the 2,649 frames is that of the other run 300 frames before in all 12 other columns
  (random state, camera, party, characters, AI, script world ...). Typing M and I, and Right and Esc, did nothing in the game.
- **In a cutscene:** the key twice in the intro of the Giant Salamanka: all five traces are the same bytes as without it.
- **In the game, with captures looked at:** an empty book; a book that grew during the game (marks on entries and tabs, gone from those looked at, still on the others at the next opening; none after a load); `QuestHints=0`; a link and the mouse's fourth button back to the same place;
  the history page's key given to the encyclopedia too: the history page opens and the encyclopedia does not follow it; with `Encyclopedia=0` no button and no key.
- **Settings rows:** `settingspage fit` found "Quest hints in the encyclopedia" too wide; it is "Quest hints" now. What it still names, "Names and notes on the map", is round 22's. The key's row under Controls was measured by it, not looked at.
- **Cost:** 1024x768, OpenGL, `FrameRateCap=240`, full book: 240 frames a second in play with the setting off and on, and with the page open. That says less than 4.2 ms a frame, no more. For the time to open see the second pass.
- **Faults:** 29 planted one at a time in a copy of page.rs. 24 were caught at once; the other five (a search that keeps the old entry, the way back losing its search or its place, the first place found, an opened hint off the screen) after the tests were
  made stricter.
- **By posted keys and mouse (1024x768):** the journal's button opens it and Close returns to the journal; tabs, rows, links, Back, the wheel over list and text, dragging the scroll bar of the 600 answers, a search; the key in play, with the letter B as the key (the search stays empty); Esc closes;
  in the main menu the key does nothing.
- **Sizes, captures looked at** (one to four of the five taken at each): OpenGL 640x480, 800x600 and 1920x1080 (at 800x600 the journal only; at 1920x1080 the page with `InterfaceScale=133`), 1024x768, 1366x768, `TextSize=150` at 640x480, 1024x768 and 1366x768, the last also with
  `InterfaceScale=133`. Vulkan: 1024x768, 640x480 with `TextSize=150`, 1920x1080 with `InterfaceScale=133`, `Antialiasing=4` with `RenderScale=2`, `RenderScale=0.5`, a 1024x768 picture in a 1300x700 window; the log has no message of the validation layer. `repro-run --vkvalidate` over the conversation and the journal run with the page open: 0 errors, 0 warnings.

## Second pass, with real entries (2026-12-31, Observed)
- pt-05, pt-22, pt-32 and pt-43 at 640x480, 1366x768, 1920x1080, and with `TextSize=150` at 640x480 and 1366x768: seven captures each, 140 in all; 27 of the last set and most of two earlier sets looked at. pt-43 starts with a cutscene, in which the page does not open, as it should;
  one Esc ends it.
- **Links:** in the four books each of the 1,353 links leads to an entry with the title it shows; no two entries of a part have the same title, none is empty, and no text has a character outside the plain letters (a script over `book entries`).
- **From the key to the first picture** (it stands in the log each time the page opens): 3 to 15 ms in the 20 openings of the last set; pt-43 (130 entries) 6 to 9 ms. Once 25 ms with 120 entries, and 20 ms for pt-41 (130 entries) right after the game was started.
- **Faults:** 22 more planted one at a time; 19 were caught at once, the other three (a note that touches the title, a page up that ends on a heading, hints that change their place when one is opened) after the tests were made stricter.
- **Off is still the game as before**, now with the other lanes' code in the exe: the four scenarios above against the base exe: 1,800, 2,380, 3,375 and 3,600 frames identical, and the file, picture, OpenGL and renderer traces the same bytes. The conversation run with the page open was
  repeated too, with the same result as above.
- Once the page did not open in pt-41 when it was loaded by agent command straight after pt-43's cutscene; loaded on its own it opens (twice each in two loads). Inferred: the cutscene's input lock (`ui_input_locked`) stays when a load cuts it off. Whether a player can get there was not checked.
- **Vulkan** with the validation layer, the page open in the conversation: 0 errors, 0 warnings.
- The last change (the counts of a search on the tabs: all with brackets or all without) came after the comparisons with the base; it is only in the drawing of the open page.

## Not checked, and weak points
- The German and French texts and fonts (the English font has no accented letters: they are left out of the drawing), the controller, the script editor, a party defeat and a message box while the key is pressed (their conditions are in `may_open`, Inferred).
- At 640x480 with `TextSize=150` a list title has about 11 letters. The texts of the page are English, as the settings pages' are.
