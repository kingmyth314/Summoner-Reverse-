// host.cpp - the in-source host's settings, address table, save folder and log (include/modern/modern.h; rung L3b).
// Not original source; compiled only into MODERN_BUILD.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "modern/modern.h"

// Round 14 stage 2 (2026-12-22, src/rust/notes/display_host.md): with RUST_HOST_DISPLAY (--rust) this unit's public functions are
// the C++ reference, renamed cpp_*; modern/rust_host_display.cpp defines the public names and picks [Debug] RustHost. Under
// RUST_HOST_DISPLAY_RETIRED (--retire host_display) the unit is compiled out.
#if defined(RUST_HOST_DISPLAY_RETIRED)
#define HOST_DISPLAY_CPP 0
#else
#define HOST_DISPLAY_CPP 1
#endif
#if defined(RUST_HOST_DISPLAY) && HOST_DISPLAY_CPP
#define modern_log cpp_modern_log
#define modern_sum_va cpp_modern_sum_va
#define modern_host_init cpp_modern_host_init
#define modern_host cpp_modern_host
#define modern_rust_traces cpp_modern_rust_traces
#define modern_rust_host cpp_modern_rust_host
#define modern_rust_trace_path cpp_modern_rust_trace_path
#define modern_dir cpp_modern_dir
#define modern_ini_path cpp_modern_ini_path
#define modern_save_folder cpp_modern_save_folder
#define modern_ini_int cpp_modern_ini_int
#define modern_ini_str cpp_modern_ini_str
// defined below, called above their definitions
int modern_ini_int(const char *section, const char *key, int def);
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size);
#endif
#if HOST_DISPLAY_CPP

static bool host_on;
static char host_dir[MAX_PATH];
static char host_ini[MAX_PATH];
static char host_log[MAX_PATH];
static bool host_test_saves;   // [Debug] TestSaves=1 without SummonerFix
static int host_rust_traces;   // [Debug] RustTraces (round 14, modern.h): 0 C++ writer, 1 Rust writer, 2 both
static int host_rust_host;     // [Debug] RustHost (round 14, modern.h): 0 the C++ host, 1 the Rust host (default under --rust)

// The address table: Sum.exe address, size, this exe's address against the preferred base 0x400000
// (tools/link-build.mjs writes <exe>.addr for the 32-bit and the x64 clang builds).
struct addr_row { unsigned int orig, size; unsigned long long va; };
static addr_row *host_rows;
static int host_num_rows;
static long long host_slide;   // the actual load address minus 0x400000 (ASLR may move a 64-bit exe)

void modern_log(const char *fmt, ...)
{
    char line[1024];
    SYSTEMTIME t;
    GetLocalTime(&t);
    int n = _snprintf(line, sizeof line, "%02d:%02d:%02d.%03d ", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    va_list ap;
    va_start(ap, fmt);
    n += _vsnprintf(line + n, sizeof line - n - 3, fmt, ap);
    va_end(ap);
    if (n < 0 || n > (int)sizeof line - 3)
        n = (int)sizeof line - 3;
    line[n++] = '\r';
    line[n++] = '\n';
    HANDLE f = CreateFileA(host_log, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, 0, NULL);
    if (f != INVALID_HANDLE_VALUE) {
        DWORD wr;
        WriteFile(f, line, (DWORD)n, &wr, NULL);
        CloseHandle(f);
    }
}

static void load_address_table()
{
    char path[MAX_PATH];
    GetModuleFileNameA(NULL, path, MAX_PATH);
    char *dot = strrchr(path, '.');
    if (!dot)
        return;
    strcpy(dot, ".addr");
    FILE *f = fopen(path, "r");
    if (!f) {
        modern_log("modern host: no address table (%s); agent commands with Sum.exe addresses will fail", path);
        return;
    }
    int cap = 16384;
    host_rows = (addr_row *)malloc(cap * sizeof(addr_row));
    addr_row r;
    while (host_rows && fscanf(f, "%x %x %I64x", &r.orig, &r.size, &r.va) == 3) {   // %I64x: VC6's runtime too
        if (host_num_rows == cap)
            host_rows = (addr_row *)realloc(host_rows, (cap *= 2) * sizeof(addr_row));
        if (host_rows)
            host_rows[host_num_rows++] = r;
    }
    fclose(f);
    qsort(host_rows, host_num_rows, sizeof(addr_row), [](const void *a, const void *b) {
        unsigned int x = ((const addr_row *)a)->orig, y = ((const addr_row *)b)->orig;
        return x < y ? -1 : x > y;
    });
    host_slide = (long long)(size_t)GetModuleHandleA(NULL) - 0x400000;
    modern_log("modern host: %d addresses from %s", host_num_rows, path);
}

void *modern_sum_va(unsigned int sum_addr)
{
    size_t lo = 0, hi = (size_t)host_num_rows;
    while (lo < hi) {
        size_t mid = (lo + hi) / 2;
        if (host_rows[mid].orig <= sum_addr)
            lo = mid + 1;
        else
            hi = mid;
    }
    if (lo == 0)
        return NULL;
    const addr_row &r = host_rows[lo - 1];
    if (sum_addr - r.orig >= (r.size ? r.size : 1))
        return NULL;
    return (void *)(size_t)((long long)r.va + host_slide + (sum_addr - r.orig));
}

void modern_host_init()
{
    char exe[MAX_PATH];
    GetModuleFileNameA(NULL, exe, MAX_PATH);
    lstrcpynA(host_dir, exe, MAX_PATH);
    char *slash = strrchr(host_dir, '\\');
    if (slash)
        *slash = 0;
    _snprintf(host_ini, MAX_PATH, "%s\\summonerfix.ini", host_dir);
    _snprintf(host_log, MAX_PATH, "%s\\summonerfix.log", host_dir);

    // SummonerFix is the dinput.dll beside the exe; Windows loads the system one for a 64-bit exe (it skips the
    // 32-bit DLL) or when there is none.
    char dll[MAX_PATH] = "";
    HMODULE di = GetModuleHandleA("dinput.dll");
    if (di)
        GetModuleFileNameA(di, dll, MAX_PATH);
    char *dslash = strrchr(dll, '\\');
    host_on = !(dslash && (size_t)(dslash - dll) == strlen(host_dir) && _strnicmp(dll, host_dir, dslash - dll) == 0);
    if (!host_on)
        return;

    DeleteFileA(host_log);
    modern_log("modern host (no SummonerFix): %s, %d-bit", exe, (int)sizeof(void *) * 8);
    load_address_table();
    // Before every instrument's start-up (the globals image and start-up lists below are the first).
    host_rust_traces = modern_ini_int("Debug", "RustTraces", 0);
    if (host_rust_traces < 0 || host_rust_traces > 2)
        host_rust_traces = 0;
    if (host_rust_traces)
        modern_log("modern host: RustTraces=%d (%s)", host_rust_traces,
                   host_rust_traces == 1 ? "the Rust writers only" : "the C++ and the Rust writers, the Rust files named *.rs.*");
    modern_host_trace_init();   // [Debug] HostTrace (host_trace.cpp), before the first traced call
#ifdef RUST_HOST
    host_rust_host = modern_ini_int("Debug", "RustHost", 1) ? 1 : 0;   // --rust: the Rust host by default (stage 2 fills it)
#else
    host_rust_host = 0;                                                 // no Rust host in this build
#endif
    if (host_rust_host)
        modern_log("modern host: RustHost=1 (round 14 stage 1: nothing behind it yet)");
    if (modern_ini_int("Debug", "TestSaves", 0)) {
        char dir[MAX_PATH];
        _snprintf(dir, MAX_PATH, "%s\\savetest", host_dir);
        CreateDirectoryA(dir, NULL);
        host_test_saves = true;
        modern_log("modern host: save folder -> savetest (TestSaves)");
    }
    { void modern_globals_image_winmain(); modern_globals_image_winmain(); }   // [Debug] GlobalsImage (globals_image.cpp)
    { void modern_startup_lists_winmain(); modern_startup_lists_winmain(); }   // [Debug] StartupLists (startup_lists.cpp)
}

bool modern_host() { return host_on; }
extern "C" int modern_rust_traces() { return host_rust_traces; }
extern "C" int modern_rust_host() { return host_rust_host; }

extern "C" int modern_rust_trace_path(const char *path, char *out, int size)
{
    // the extension: the last '.' after the last separator (the Rust twin, glue.rs trace_path_rs, does the same)
    int n = (int)strlen(path), dot = n;
    for (int i = n - 1; i >= 0 && path[i] != '\\' && path[i] != '/'; i--)
        if (path[i] == '.') {
            dot = i;
            break;
        }
    if (n + 3 + 1 > size)
        return -1;
    memcpy(out, path, dot);
    memcpy(out + dot, ".rs", 3);
    memcpy(out + dot + 3, path + dot, n - dot);
    out[n + 3] = 0;
    return n + 3;
}
const char *modern_dir() { return host_dir; }
const char *modern_ini_path() { return host_ini; }
// "savetest" with [Debug] TestSaves=1 without SummonerFix, else NULL: the caller keeps the original's "savegame"
// literal, the one string SummonerFix's TestSaves finds and changes when it is loaded (a second copy in this unit
// took its search away).
const char *modern_save_folder() { return host_test_saves ? "savetest" : NULL; }

int modern_ini_int(const char *section, const char *key, int def)
{
    return (int)GetPrivateProfileIntA(section, key, def, host_ini);
}

void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    GetPrivateProfileStringA(section, key, def, out, (DWORD)size, host_ini);
}

#endif   // HOST_DISPLAY_CPP
