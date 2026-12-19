// modern/repro_time.h - the save screen's clock under repeatable runs (round 9, helper_trace, 2026-12-17). Not original
// source. src/rust/notes/screen_trace_r9.md, "Job 2".
//
// The save list's "new savegame" row is dated by time() (game/new_saveload.cpp, saveload_scan_saves), and the screen
// draws that date and hour. Two runs of one scenario, or two builds, a minute apart drew different text. Under
// repeatable runs only ([Debug] FixedFrameTime, the virtual frame clock of experimental/repro.cpp; FIXED_BUILD in the
// clang builds) modern_repro_time gives a fixed date, 2026-12-31 12:00:00 UTC plus the virtual clock's whole seconds
// (1 at each epoch, then T per game frame). Everywhere else, the shipped player build included, it is time() itself:
// the real clock. The owner's condition (2026-12-17): outside repeatable runs everything reads the real clock, and the
// override goes with the harness at the project's end (docs/future/rust-full-port.md, "Before the switch").
//
// A plain C function, so the C++ (new_saveload.cpp routes time() here under MODERN_BUILD) and the Rust port's glue
// call the same clock. Defined in modern/repro.cpp.
//
// Stand-in for the out-of-game tests: a harness that links a glue file using it but not repro.cpp defines
// REPRO_TIME_STANDIN in exactly one of its files before including this header (time() itself).
#ifndef MODERN_REPRO_TIME_H
#define MODERN_REPRO_TIME_H

#include <time.h>
#include <stdio.h>

// 2026-12-31 12:00:00 UTC. Until 2026-12-19 it was 2026-01-01. Since then the files the game writes carry this date too
// (modern_repro_stamp), and the save list sorts by date: a save just written must stay where its real date put it, right
// after repro.sav (2027-01-01, tools/repro-run.mjs) and before the older ones.
#define REPRO_TIME_FIXED_BASE 1798718400

extern "C" time_t modern_repro_time(time_t *t);

// The file just written through File gets that date as its file date, under repeatable runs of the 64-bit build only (round
// 11, 2026-12-19): the save screen draws the date of the selected save, so a run's own save showed another date in every
// run. Called by modern/file_trace.cpp's close hook, before the fclose. Everywhere else it does nothing.
extern "C" void modern_repro_stamp(FILE *fp);

#ifdef REPRO_TIME_STANDIN
extern "C" time_t modern_repro_time(time_t *t) { return time(t); }
#endif

#endif // MODERN_REPRO_TIME_H
