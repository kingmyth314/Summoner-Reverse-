# Round 22, lane story: "Continue" in the main menu, and what was said (2026-12-30)

`[Game] ContinueButton` (default 0 until 2026-12-31, 1 since) and `[Game] HistoryKey` (default none). Files: `continue_button.rs`, `history.rs`, `history/game.rs`,
`settings/text_page.rs`; one-line hooks in `mainmenu.rs`, `dialogue.rs`, `conversation.rs`, `ls_core.rs`, `host_keys.rs`, `settings/page_host.rs`.

## Step 0: where the main menu has room, and which saves can be bad

- **Room (Observed, captures of the unchanged exe at 640x480, 1024x768 and 1920x1080, 2026-12-30).** The menu is one picture (640x480 or 1024x768), drawn
  4:3 in the middle of a wide window. Its right column is full: the entries stand 77 lines apart (1024 picture) and the logo reaches down to the first. The dark
  corner at the bottom left is empty at every size: x 5 to 200, y 630 to 768 of the 1024 picture, left of the figure's foot and under the flames. The
  button goes there, with two lines of text under it. The key C is free (the menu uses Esc, Q, S, N, L, M, F1, F2).
- **Saves (Observed in the code).** `console_saves::read_info`, which fills the Load screen's list, refuses a file that is too short, has a wrong header or
  another version. `saveload_scan_saves` leaves out those and the saves of a level or script the game does not know, and sorts by whole seconds, newest first.
  So row 0 of that list is "the newest usable save". It holds 32 saves; more are not looked at, as in the Load screen. Damage behind a good header
  shows only on loading, in the original's Load screen as here.

## "Continue" (`continue_button.rs`)

- **Which save.** `saveload_scan_saves` fills the Load screen's list; within one second the files' 100 ns times decide (`newest`), as the quicksave slots
  do. Each candidate is then read whole and checked with the save editor's reader (`sound`): the sections add up to the file's length, and the inventory with its closing
  length, the item types and the party can be read. That catches the damage step 0 left open: a file cut off, or one whose length was written and its contents not.
  The first sound one is shown; if there is none, there is no button and C does nothing.
- **Loading** is `rs_saveload_load_selected`, the Load screen's own "Load", with the list read again at the click (the file may have gone since).
- **When it looks.** When the menu is shown, and when the key is turned on (read once a second while the menu shows). With 0 the folder is not read.
- **The picture** is made from the player's own menu pictures while the game runs, as "Battle" is: frame of the Options button, C from CREDITS, O and N from OPTIONS, T, I, U and E
  from QUIT GAME, at 22/25 of their size. Lit and pressed letters come from the same buttons' lit and pressed pictures. Only coordinates are in the source.
- **Under it** stand the place and the save's name (an autosave's without the place it repeats), at 0.7 of the font (at least 12 lines high, times `TextSize`, at most the font's size), wrapped;
  what has no room ends in dots.
- It acts when the mouse button is let go on it, as the menu's own buttons. While one of those is held, it does nothing.

## What was said (`history.rs`, `history/game.rs`, `settings/text_page.rs`)

- **What is kept:** each conversation's heading (whom, where), every line of the conversation box with its speaker, the chosen answers in the player's language, and what the
  conversation brought (gold, experience, journal). A line without quotation marks is told, not said, and has no name (the game's own rule for its talking heads). Speech over people's heads
  and the cutscenes' speech do not go through the box and are not kept.
- **Where:** copied into the C runtime's heap, so the pools emptied at each level do not matter. At most 4,000 lines and 512 KB of text; the oldest go. Forgotten when
  the main menu shows and when a save is about to be read; kept from level to level. Nothing goes into a save.
- **Only from when the key is set.** With no key nothing is copied.
- **The page** is another `Who` of `page_host.rs`, so keys and mouse go to it alone. It opens in play and in a conversation (screens 0 and 13), not in cutscenes, in the
  editor, over a message box or the tutorial, nor in a battle. It pauses the game as the settings pages do (`game_pause`, only when it is not paused already), so the conversation's
  timers and voices stop with it. Lines the conversation box has not come to yet are left out (`dialogue::unread`).
- **Keys:** arrows, Page Up and Down, Home, End, the wheel, the scroll bar; the key itself, Esc, Enter, Space or Close close it. It opens at the newest line.

## Evidence (2026-12-30, Observed unless said; Intel Arc 140V)

- **Unit tests:** the crate's 510 pass, 10 of them new. 14 faults planted one at a time in copies of the two files (a limit gone, the empty heading kept, colours lost over a cut, too wide rows,
  scrolling below 0, unread lines shown, the button over the figure, a letter off its picture, names swapped, too long dots, the oldest file first, and each of the
  three checks of `sound` off) were all caught. Two of them were not at first; the test with one wrong byte was added for them.
- **Off is the game before.** Exe of `5e29dc31` against this one, both keys at their defaults: main menu (`mainmenu-screen`, 900 frames), `conversation-merden` (3,600), `r18-k293-long-conversation` (6,000),
  `writer-saveload-mainmenu-v2` (2,400): state, file, picture (every 60th frame) and renderer traces identical. The OpenGL traces are identical except for one deletion more or less in
  frame 1 of two of them; the old exe alone gives both forms of that frame.
- **On, not opened:** `conversation-merden` with both keys set gives the state, file, picture and renderer traces of the run without them.
- **Opened in a conversation:** open from frame 950 to 1250 of a talk with Merden, against the same input without it: nothing moves in the 300 frames (the random state included), and
  each of the 1,741 frames after is that of the other run 300 frames before (all state columns; only the clock of the wall differs).
- **Continue, by posted click and key C:** own save, quicksave and autosave each as the newest load their own level; an empty file, one of 300 bytes, one with a wrong header, one cut at
  120,000 bytes and one with zeros from 0x8000 on, each newer than the good one, are passed over; only damaged ones or no save: no button, C and the click do nothing; off: the same. Pressed and let go elsewhere, or
  pressed elsewhere and let go on it: nothing. L, Esc and Options work as before. Turned on in the file while the menu shows: the button comes within a second.
- **The history, by posted keys and mouse:** every scroll key, the wheel, the bar and all five ways to close it; Zhimin's long talk (118 lines in the tables); while the box still says "More", the lines behind it are not in
  the page, after the next click they are; kept over a change of level; empty after
  a load and after the main menu; does not open in the main menu; a click and a movement key do not move the party while it is open.
- **Sizes looked at:** 640x480, 1024x768, 1366x768, 1920x1080; `TextSize=150` at 640x480 and 1366x768; `InterfaceScale=133` alone and with `TextSize=150`. Vulkan with the validation layer: 0 messages, at `Antialiasing=4`,
  `RenderScale` 0.5 and 2, and a 1024x768 picture in a 1300x700 window.

## Weak points, and what was not checked

- At `TextSize=150` a long save name under the button is cut after a few letters.
- The hint "Arrows or the wheel" and the page's texts are English, as the settings pages' are.
- Continue looks at the 32 newest saves the Load screen lists.
- Not tried: a conversation with a member of the party speaking for the group, the German and French texts, a save the player has open in another program, real voices by ear.
- **Frame time: not settled.** Compilers of other lanes ran without a pause (a watch of 25 minutes found no 12 quiet seconds). Without the frame cap beside them, Vulkan, 1920x1080, siege of Wolong, off / on in turn: 2.7 / 4.8, 4.5 / 2.6 and
  6.6 ms / no third run; that is noise. Inferred: in play the key costs a comparison and a clock read a frame, and draws nothing (the renderer trace is identical); the button is only in the main menu.
