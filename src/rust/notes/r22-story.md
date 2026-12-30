# Round 22, lane story: "Continue" in the main menu, and what was said (2026-12-30)

`[Game] ContinueButton` (default 0) and `[Game] HistoryKey` (default none). Files: `continue_button.rs`, `history.rs`, `history/game.rs`,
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
