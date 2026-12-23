// [Debug] StartupLists=1: the lists the static initialisers build, element by element, at WinMain before any game code (Rust
// port round 13, start-up device, helper_b, 2026-12-21; src/rust/notes/startup.md). Not original code.
//
// agent\startuplists.txt ([Debug] StartupListsFile), one element per line, in list order:
//   cmdline I NAME | HELP | arg 0/1 | found 0/1      the CmdLineParam list, forwards; a broken back link prints BROKEN
//   command I NAME | HELP | rva:CALLBACK             Console_commands; the callback as an address in this exe
//   window I ID                                      the ui_window list from its sentinel (empty at WinMain: the
//                                                    constructor does not link a window, ui_window::init does)
// Compare two builds' files with tools/startup-lists-diff.mjs (with the two exes, it names the callbacks).
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "modern/modern.h"

// link-build --retire traces_b (RUST_TRACES_B_RETIRED): none of this file (the glue calls the Rust writer).
#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD) && !defined(RUST_TRACES_B_RETIRED)
#include "vsdk/os/console.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/ui/window.h"

extern CmdLineParam cmdline_param_port;   // game/summoner.cpp: any named parameter leads to the list's head

static const char *text(const char *s) { return s ? s : "(null)"; }

// Round 14, stage 1 (src/rust/notes/traces_b.md): under RUST_TRACES_B, [Debug] RustTraces=1 writes the file with the Rust
// writer (src/rust/pathfinding/src/traces_b/startup.rs) instead, 2 with both (the Rust's file <file>.rs.txt).
// The entry point is cpp_modern_startup_lists_winmain there (modern/rust_traces_b.cpp calls the Rust, then this unless 1).
#ifdef RUST_TRACES_B
#define modern_startup_lists_winmain cpp_modern_startup_lists_winmain
#endif

void modern_startup_lists_winmain()
{
    if (!modern_host() || modern_ini_int("Debug", "StartupLists", 0) == 0)
        return;
    char name[MAX_PATH], file[MAX_PATH];
    modern_ini_str("Debug", "StartupListsFile", "agent\\startuplists.txt", name, sizeof name);
    _snprintf(file, MAX_PATH, "%s\\agent", modern_dir());
    CreateDirectoryA(file, NULL);
    _snprintf(file, MAX_PATH, "%s\\%s", modern_dir(), name);
    file[MAX_PATH - 1] = 0;
    FILE *f = fopen(file, "w");
    if (!f) {
        modern_log("startup lists: cannot write %s", file);
        return;
    }
    // The head is the one element without a name. A list that was never set up (NULL links) or does not close is said so.
    CmdLineParam *head = &cmdline_param_port;
    int i = 0;
    while (head && head->name && i++ < 1000)
        head = head->prev;
    if (!head || head->name) {
        fprintf(f, "cmdline BROKEN (no head)\n");
    } else {
        i = 0;
        CmdLineParam *p = head->next;
        for (; p && p != head && i < 1000; p = p->next, i++)
            fprintf(f, "cmdline %d %s | %s | arg %d | found %d%s\n", i, text(p->name), text(p->help), p->has_argument, p->name_found,
                    p->prev && p->prev->next == p && (i || p->prev == head) ? "" : " | BROKEN");
        fprintf(f, "cmdline end %d%s\n", i, p == head ? "" : " BROKEN");
    }
    for (i = 0; i < current_command_count; i++) {
        const console_command *c = Console_commands[i];
        fprintf(f, "command %d %s | %s | rva:%llx\n", i, text(c->name), text(c->description),
                (unsigned long long)((const char *)(void *)c->callback - (const char *)GetModuleHandleA(NULL)));
    }
    fprintf(f, "command end %d\n", current_command_count);
    i = 0;
    ui_window *w = ui_window_sentinel.next;
    for (; w && w != &ui_window_sentinel && i < 1000; w = w->next, i++)
        fprintf(f, "window %d %d\n", i, w->id);
    fprintf(f, "window end %d next %s prev %s\n", i, ui_window_sentinel.next ? "set" : "null", ui_window_sentinel.prev ? "set" : "null");
    fclose(f);
    modern_log("startup lists: written to %s", file);
}
#elif !defined(RUST_TRACES_B_RETIRED)
void modern_startup_lists_winmain() {}
#endif
