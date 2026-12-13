// The driver of tools/rust-khosani_lab-difftest.mjs (Rust port round 1, 2026-12-13): random flipper boards through the
// real check wrapper (modern/rust_khosani_lab.cpp with RUST_KHOSANI_LAB_CHECK), which runs the C++ puzzle
// (game/level_script_khosani_lab.cpp, cpp_*) and the Rust (module khosani_lab) and compares the grid, the path buffer,
// the spline ids and every avoid_spline_create / _free. Not original code; no game files.
//
//   difftest.exe CASES SEED MODE      MODE: board (only the 33 cells that hold a flipper) or all (every grid cell)
//
// avoid_spline_create / _free are modelled here (20 slots, as AVOID_NUM_SPLINES), so a full pool (-1) happens too.
// A watchdog ends the run (exit 3) if one case takes more than 5 s: the beam loop of the original has no bound.
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <windows.h>
#include "engine/ai/unnamed_avoidance_0x4a6710.h"

extern int ls_khosanilab_puzzle_grid[8][5];
extern bool ls_khosanilab_flippers[10][7];
extern int ls_khosanilab_flipper_ids[10][7];
extern int ls_khosanilab_path_spline_count;
void ls_khosanilab_puzzle_build_grid();
void ls_khosanilab_puzzle_idle_path();
void ls_khosanilab_puzzle_clear_paths();
extern "C" void rs_kl_check_totals(unsigned long long *checks, unsigned long long *diffs);
extern "C" unsigned long long rs_khosani_lab_counters[50];

static unsigned long long logged;
void exp_log(const char *fmt, ...)
{
    if (++logged > 40)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}

// The spline pool model.
static bool slot_used[20];
static unsigned long long creates, frees, full;
int avoid_spline_create(avoid_spline_def *def)
{
    creates++;
    for (int i = 0; i < 20; i++)
        if (!slot_used[i]) {
            slot_used[i] = true;
            return i;
        }
    full++;
    return -1;
}
void avoid_spline_free(int index)
{
    frees++;
    if (index >= 0 && index < 20)
        slot_used[index] = false;
}

static unsigned long long rng_state;
static unsigned rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (unsigned)(rng_state >> 11);
}

static volatile LONG case_index = -1;
static volatile DWORD case_start;
static unsigned long long case_beams, case_turns;   // the Rust's trace_beam / choose_turn counts at the case's start
static DWORD WINAPI watchdog(void *)
{
    for (;;) {
        Sleep(200);
        if (case_index >= 0 && GetTickCount() - case_start > 5000) {
            // The check wrapper runs the C++ first: no Rust call yet means the C++ is the one still running.
            printf("watchdog: case %ld runs for more than 5 s (an endless beam?) in the %s (Rust trace_beam +%llu, choose_turn "
                   "+%llu); grid writes off the grid so far %llu; board:", case_index,
                   rs_khosani_lab_counters[6] == case_beams ? "C++" : "Rust", rs_khosani_lab_counters[6] - case_beams,
                   rs_khosani_lab_counters[12] - case_turns, rs_khosani_lab_counters[45]);
            for (int i = 1; i < 9; i++) {
                printf(" ");
                for (int j = 1; j < 6; j++)
                    printf("%d%s", *(volatile unsigned char *)&ls_khosanilab_flippers[i][j], j < 5 ? "," : "");
            }
            printf("\n");
            fflush(stdout);
            ExitProcess(3);
        }
    }
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rng_state = 0x9e3779b97f4a7c15ull * (unsigned long long)(argc > 2 ? atol(argv[2]) : 1) + 1;
    bool all = argc > 3 && !strcmp(argv[3], "all");
    CreateThread(NULL, 0, watchdog, NULL, 0, NULL);
    unsigned long long builds = 0, idles = 0, clears = 0, start_open = 0;
    for (long i = 0; i < cases; i++) {
        case_beams = rs_khosani_lab_counters[6];
        case_turns = rs_khosani_lab_counters[12];
        case_start = GetTickCount();
        case_index = i;
        unsigned r = rnd() % 100;
        if (r < 3) {
            ls_khosanilab_puzzle_clear_paths();
            clears++;
        } else if (r < 6) {
            ls_khosanilab_puzzle_idle_path();
            idles++;
        } else {
            unsigned density = rnd() % 101;   // percent of raised flippers, varied per case
            for (int y = 0; y < 10; y++)
                for (int x = 0; x < 7; x++) {
                    bool cell = all ? (y >= 1 && y <= 8 && x >= 1 && x <= 5) : ls_khosanilab_flipper_ids[y][x] > 0;
                    ls_khosanilab_flippers[y][x] = cell && rnd() % 100 < density;
                }
            ls_khosanilab_puzzle_build_grid();
            builds++;
            if (ls_khosanilab_puzzle_grid[0][2] & 1)
                start_open++;
        }
    }
    case_index = -1;
    unsigned long long checks, diffs;
    rs_kl_check_totals(&checks, &diffs);
    const unsigned long long *c = rs_khosani_lab_counters;
    printf("khosani_lab difftest (%s, %ld cases): %llu differences in %llu compared calls (build_grid %llu, start cell open "
           "%llu; idle_path %llu; clear_paths %llu); splines created %llu, freed %llu, pool full %llu\n",
           all ? "all" : "board", cases, diffs, checks, builds, start_open, idles, clears, creates, frees, full);
    printf("  Rust calls: trace_beam %llu, flood_connected %llu, choose_turn %llu, emit_segment %llu, cell_to_world %llu, "
           "add_point %llu, flush_path %llu; grid writes off the grid %llu, spline slots past 10 %llu\n",
           c[6], c[3], c[12], c[14], c[15], c[16], c[1], c[45], c[46]);
    printf("  NOT CALLED (Rust):");
    for (int f = 0; f < 18; f++)
        if (!c[f])
            printf(" #%d", f);
    if (!c[42])
        printf(" build_grid");
    printf("\n");
    return diffs ? 1 : 0;
}
