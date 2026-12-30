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
