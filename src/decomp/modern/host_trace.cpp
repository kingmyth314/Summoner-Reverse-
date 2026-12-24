// host_trace.cpp - the host trace (round 14, step 0 item 3, 2026-12-22; src/rust/notes/round14-plan.md). Not original
// source; compiled only into MODERN_BUILD. A test instrument: it changes nothing the game does.
//
// [Debug] HostTrace=1 (off by default; with it off nothing is opened) writes agent\hosttrace.txt (or [Debug]
// HostTraceFile, relative to the game folder): one line per Win32 call of the host that changes the window, the display
// mode, the gamma ramp or a thread, so stage 2's Rust host ([Debug] RustHost=1) can be compared with the C++ host (0)
// by tools/host-trace-diff.mjs. Lines:
//     # hosttrace 1
//     E <epoch>                        a new epoch (a save load: exp_repro_epochs, the StateTrace's frame numbers)
//     <frame> <call> <arguments> [-> <result>]
//     T <call> <arguments> [-> <result>]    the same from another thread than the game's (its place is not repeatable)
// <frame> is exp_repro_frame, or "-" before the first epoch (and in builds without FIXED_BUILD). Window handles are never
// printed (they change from run to run); a window is named by its role (game, probe, config). The gamma ramp is printed
// as the FNV-1a 64 hash of its 3 x 256 words. Calls traced (Observed in the source, 2026-12-22):
//   display.cpp   ChangeDisplaySettingsA (CDS_TEST probes too), ShowWindow, SetWindowLongA, SetWindowPos, SetActiveWindow,
//                 SetForegroundWindow, the pixel-format probe's CreateWindowA / DestroyWindow
//   gamma.cpp     SetDeviceGammaRamp (the brightness ramp and its restore)
//   keys.cpp      CreateThread (the hotkey and ini-watcher threads), the config window's ShowWindow / SetForegroundWindow
//   vk_device.cpp vkAcquireFullScreenExclusiveModeEXT, vkReleaseFullScreenExclusiveModeEXT
// Not traced: the cursor clip (the host has no ClipCursor: only os_init's ClipCursor(NULL) in game code, Rust since round 7),
// the stream timer's timeSetEvent (ds_shims.cpp, DsTrace logs it), agent mode's thread (the harness, not the host).
#ifdef MODERN_BUILD

#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include "modern/modern.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif

// Round 15 stage 1 (harness, 2026-12-23; src/rust/notes/harness_r15.md): under RUST_REPRO_HOST the writer is also Rust
// (src/rust/pathfinding/src/repro_host/host_trace.rs) and the public names are its own: [Debug] RustTraces 0 this C++ (cpp_*
// below, whole), 1 the Rust, 2 both, the Rust into hosttrace.rs.txt, one lock around the two. Stable Rust cannot define a C
// variadic function, so modern_host_trace(fmt, ...) stays here as a front that formats the C++ hosts' lines; it is left out when
// every host part that calls it is retired. Under RUST_HARNESS_RETIRED (--retire harness) the C++ writer is compiled out.
#ifdef RUST_REPRO_HOST
#define modern_host_trace_init cpp_modern_host_trace_init
#define modern_host_trace_on cpp_modern_host_trace_on
#define modern_host_trace cpp_modern_host_trace
#define modern_host_trace_hash cpp_modern_host_trace_hash
#endif
#ifndef RUST_HARNESS_RETIRED

static bool ht_on;
static FILE *ht_file;
static CRITICAL_SECTION ht_cs;
static DWORD ht_main_thread;
static int ht_epoch_seen = -1;

void modern_host_trace_init()
{
    if (!modern_host() || modern_ini_int("Debug", "HostTrace", 0) == 0)
        return;
    char name[MAX_PATH], path[MAX_PATH], dir[MAX_PATH];
    modern_ini_str("Debug", "HostTraceFile", "agent\\hosttrace.txt", name, sizeof name);
    _snprintf(path, MAX_PATH, "%s\\%s", modern_dir(), name);
    path[MAX_PATH - 1] = 0;
    _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
    dir[MAX_PATH - 1] = 0;
    CreateDirectoryA(dir, NULL);
    ht_file = fopen(path, "wb");
    if (!ht_file) {
        modern_log("host trace: cannot write %s", path);
        return;
    }
    InitializeCriticalSection(&ht_cs);
    ht_main_thread = GetCurrentThreadId();   // modern_host_init runs on the game's thread (WinMain)
    fputs("# hosttrace 1\n", ht_file);
    fflush(ht_file);
    ht_on = true;
    modern_log("host trace: %s", path);
}

bool modern_host_trace_on() { return ht_on; }

void modern_host_trace(const char *fmt, ...)
{
    if (!ht_on)
        return;
    EnterCriticalSection(&ht_cs);
    if (GetCurrentThreadId() != ht_main_thread) {
        fputs("T ", ht_file);
    } else {
#ifdef FIXED_BUILD
        int epoch = exp_repro_epochs;
        if (epoch != ht_epoch_seen) {
            ht_epoch_seen = epoch;
            fprintf(ht_file, "E %d\n", epoch);
        }
        if (epoch == 0)
            fputs("- ", ht_file);
        else
            fprintf(ht_file, "%d ", exp_repro_frame);
#else
        fputs("- ", ht_file);
#endif
    }
    va_list ap;
    va_start(ap, fmt);
    vfprintf(ht_file, fmt, ap);
    va_end(ap);
    fputc('\n', ht_file);
    fflush(ht_file);   // rare calls; the lines survive a crash
    LeaveCriticalSection(&ht_cs);
}

unsigned long long modern_host_trace_hash(const void *p, size_t n)
{
    unsigned long long h = 1469598103934665603ull;
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 1099511628211ull;
    return h;
}
#endif // RUST_HARNESS_RETIRED

#ifdef RUST_REPRO_HOST
#undef modern_host_trace_init
#undef modern_host_trace_on
#undef modern_host_trace
#undef modern_host_trace_hash
#ifndef RUST_HARNESS_RETIRED
// The C++ writer for the Rust's switch.
extern "C" void cpp_host_trace_init_c() { cpp_modern_host_trace_init(); }
extern "C" int cpp_host_trace_on_c() { return cpp_modern_host_trace_on() ? 1 : 0; }
extern "C" void cpp_host_trace_line_c(const char *line) { cpp_modern_host_trace("%s", line); }
#endif
#if !defined(RUST_HARNESS_RETIRED) || !defined(RUST_HOST_DISPLAY_RETIRED) || !defined(RUST_HOST_KEYS_RETIRED) || \
    (defined(MODERN_VULKAN) && !defined(RUST_HOST_VK_DEVICE_RETIRED))
extern "C" void rs_host_trace_line(const char *line);
void modern_host_trace(const char *fmt, ...)
{
    if (!modern_host_trace_on())
        return;
    char line[1024];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    rs_host_trace_line(line);
}
#endif
#endif // RUST_REPRO_HOST

#endif
