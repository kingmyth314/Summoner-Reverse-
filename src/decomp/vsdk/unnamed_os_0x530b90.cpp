// unnamed_os_0x530b90.cpp - Sum.exe v1.40, code 0x530b90-0x531bea (sum.symbols module vsdk\os): the
// single-instance check, the main window and its window procedure, the message handler list, timer_wait,
// the random seed; after them the CPU identification / "sysinfo" code and the clipboard reader, which are
// built without optimisation.
// Written from the Sum.exe disassembly (tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966), /O2.
// Confidence per function: exact = expect identical code, likely = same semantics, small layout risk,
// unsure = the source shape is a guess.
//
// File name not known (no path string, no strings.tbl block; Summoner 2 has timer_wait in timer.cpp but the
// PC timer.cpp starts at 0x532820), so a placeholder. One object: the .bss 0x2cbfce0-0x2cbff27 holds the os
// globals with ccmd_sysinfo (0x2cbff00) in their middle, and the gap after os_seed_random is nop padding (the
// compiler's), while the /Od code ends with int3 fill (the linker's gap before the next object at 0x531bf0).
// So the original most likely switched optimisation off (`#pragma optimize("", off)`) before the CPU code;
// intrinsics stay on (os_clipboard_get_text's strlen is repne scasb).
//
// Module - in sum.symbols, same object: os_poll 0x530ca0, os_pump_messages 0x530cb0 (decomp76, D5806),
// and (decomp74, D5608) cpu_read_tsc 0x5312c0, cpu_identify 0x5312d6, PrintSystemInfo 0x53171f,
// init_ccmd_sysinfo_entry 0x531a80, init_ccmd_sysinfo 0x531a8a, cmd_sysinfo 0x531aa8 and ccmd_sysinfo
// (0x2cbff00).

#include <windows.h>
#include <objbase.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#ifdef MODERN_BUILD
#include <cpuid.h>                                   // __cpuid: the modern build has no __asm (L3)
#endif
#include "vsdk/os/os.h"
#ifdef MODERN_BUILD
#include "modern/modern.h"                          // modern_ini_int: [Debug] MultiInstance in os_init
#endif
#include "modern/modern.h"                            // MODERN_BUILD only (the in-source host's window, L3b)
#include "vsdk/os/timer.h"
#include "vsdk/os/console.h"
#include "vsdk/os/vstring.h"
#ifdef RUST_INPUT_OS
#define INPUT_OS_UNIT                                  // the Rust port's rename windows and check-mode recorder (input_os)
#include "engine/rust/input_os_rust.h"
#endif

// ---- .bss (0x2cbfce0-0x2cbff27, address order) ------------------------------------------------------
#ifdef RUST_DATA_ENGINE_AUTO   // data-to-rust
extern char os_mutex_name[0x80];
extern os_msg_handler os_msg_handlers[32];
extern char os_window_title[0x80];
extern CRITICAL_SECTION os_critical_section;
extern char os_window_class[0x88];
extern int os_prev_instance_found;
extern HWND main_wnd;
extern HANDLE os_main_thread;
extern HANDLE os_instance_mutex;
extern bool is_main_wnd_active;
extern int os_inited;
extern int os_num_msg_handlers;
#else
char os_mutex_name[0x80];                // 0x2cbfce0
os_msg_handler os_msg_handlers[32];      // 0x2cbfd60 (no bounds check in os_add_msg_handler)
char os_window_title[0x80];              // 0x2cbfde0 (sum.symbols 0x98: the critical section starts at 0x2cbfe60)
#ifndef RUST_INPUT_OS
static
#endif
CRITICAL_SECTION os_critical_section;          // 0x2cbfe60 (name ours) initialised by os_init, no other use (not static in the Rust builds: the Rust's os_init initialises it)
char os_window_class[0x88];              // 0x2cbfe78
// 0x2cbff00 ccmd_sysinfo (console_command, defined with the sysinfo code).
int os_prev_instance_found;              // 0x2cbff0c
HWND main_wnd;                           // 0x2cbff10
#ifndef RUST_INPUT_OS
static
#endif
HANDLE os_main_thread;                   // 0x2cbff14 (name ours) SetThreadPriority target, never set (NULL; not static in the Rust builds: the Rust reads it)
HANDLE os_instance_mutex;                // 0x2cbff18
bool is_main_wnd_active;                 // 0x2cbff1c
int os_inited;                           // 0x2cbff20 (name ours) set by os_init, never read
int os_num_msg_handlers;                 // 0x2cbff24
#endif   // data-to-rust

#ifndef RUST_INPUT_OS_RETIRED   // link-build --retire: src/rust/notes/retire.md
static void os_atexit_nop();

#ifdef RUST_INPUT_OS
#define os_find_window_callback cpp_os_find_window_callback
#endif
// 0x530b90  Confidence: exact.
BOOL CALLBACK os_find_window_callback(HWND hwnd, LPARAM title)
{
    char text[128];

    if (GetWindowTextA(hwnd, text, 127) && strstr(text, (const char *)title)) {
        os_prev_instance_found = 1;
        return FALSE;
    }
    return TRUE;
}
#undef os_find_window_callback

#ifdef RUST_INPUT_OS
#define timer_wait cpp_timer_wait
#endif
// 0x530bf0  Confidence: exact (sum.symbols module vsdk\os; declared in vsdk/os/timer.h).
void timer_wait(int ms)
{
    Sleep(ms);
}
#undef timer_wait

#ifdef RUST_INPUT_OS
#define os_get_main_wnd cpp_os_get_main_wnd
#endif
// 0x530c00  Confidence: exact.
HWND os_get_main_wnd()
{
    return main_wnd;
}
#undef os_get_main_wnd

#ifdef RUST_INPUT_OS
#define os_foreground cpp_os_foreground
#endif
// 0x530c10  Confidence: exact.
bool os_foreground()
{
    return is_main_wnd_active;
}
#undef os_foreground

#ifdef RUST_INPUT_OS
#define os_add_msg_handler cpp_os_add_msg_handler
#endif
// 0x530c20  Confidence: exact.
void os_add_msg_handler(os_msg_handler handler)
{
    os_msg_handlers[os_num_msg_handlers++] = handler;
}
#undef os_add_msg_handler

// 0x530c40  Confidence: exact (VC6 byte match, match23; was likely; bare ret; no reference, so the signature is unknown).
void os_stub_ret_530c40()
{
}

// 0x530c50  Confidence: exact (VC6 byte match, match23; was likely; bare ret; no reference).
void os_stub_ret_530c50()
{
}

// 0x530c60  Confidence: exact.
void os_set_window_title(const char *title)
{
    strcpy(os_window_title, title);
    SetWindowTextA(main_wnd, os_window_title);
}

#ifdef RUST_INPUT_OS
#define os_poll cpp_os_poll
#endif
// 0x530ca0  Confidence: exact. The message pump the game loops call (decomp76).
void os_poll()
{
    os_pump_messages(0);
}
#undef os_poll

#ifdef RUST_INPUT_OS
#define os_pump_messages cpp_os_pump_messages
#endif
// 0x530cb0  Confidence: exact (VC6 byte match, match23; was likely; the return value: 0 on both paths, the loop's from PeekMessage's 0). Every
// waiting message is translated and dispatched; the argument is not read (decomp76).
int os_pump_messages(int unused)
{
    MSG msg;

    while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
        TranslateMessage(&msg);
        DispatchMessageA(&msg);
    }
    return 0;
}
#undef os_pump_messages

#ifdef RUST_INPUT_OS
#define os_init cpp_os_init
#endif
// 0x530d10  Confidence: exact.
// A copy that finds the mutex calls ReleaseMutex on the handle it opened (it does not own it) and never
// closes it; either way the running copy's window is brought to the front and this one exits.
void os_init(const char *name, const char *title)
{
    strcpy(os_mutex_name, name);
    strcpy(os_window_title, title);
    strcpy(os_window_class, name);

#ifdef MODERN_BUILD
    // [Debug] MultiInstance=1 (64-bit host only, off by default; Rust port round 6, 2026-12-16): skip the
    // single-instance check so that several test folders can run the game at the same time (parallel
    // repeatable runs). The mutex is not created at all, so a normal copy started later still runs.
    if (!modern_ini_int("Debug", "MultiInstance", 0)) {
#endif
    HANDLE mutex = OpenMutexA(MUTEX_ALL_ACCESS, FALSE, os_mutex_name);
    if (mutex) {
        ReleaseMutex(mutex);
        HWND wnd = FindWindowA(os_window_class, os_window_title);
        if (wnd)
            SetForegroundWindow(wnd);
        exit(1);
    }
    os_instance_mutex = CreateMutexA(NULL, TRUE, os_mutex_name);
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        HWND wnd = FindWindowA(os_window_class, os_window_title);
        if (wnd)
            SetForegroundWindow(wnd);
        exit(1);
    }
#ifdef MODERN_BUILD
    }
#endif
    CoInitialize(NULL);
    InitializeCriticalSection(&os_critical_section);
    os_init_window(0);
    os_inited = 1;
    os_find_previous_instance();
    atexit(os_atexit_nop);
}
#undef os_init

#ifdef RUST_INPUT_OS
#define os_find_previous_instance cpp_os_find_previous_instance
#endif
// 0x530e40  Confidence: exact (VC6 byte match, match23; was likely; the backward scan: VC6 folded the first '\\' test against the NUL it had just
// stored, so the loop tests '/' and ':' first).
// Looks for a window titled "[run] - <exe name> -"; the result (os_prev_instance_found) is never read.
void os_find_previous_instance()
{
    char path[128];
    char title[256];

    os_prev_instance_found = 0;
    HMODULE module = GetModuleHandleA(NULL);
    if (module == NULL)
        return;
    if ((int)GetModuleFileNameA(module, path, 127) < 1)
        return;
    char *p = strstr(path, ".exe");
    if (p == NULL)
        return;
    *p = '\0';
    while (*p != '\\' && *p != '/' && *p != ':')
        p--;
    p++;
    if (strlen(p) < 1)
        return;
    sprintf(title, "[run] - %s -", p);
    EnumWindows(os_find_window_callback, (LPARAM)title);
}
#undef os_find_previous_instance

#ifdef RUST_INPUT_OS
#define os_init_window cpp_os_init_window
#endif
// 0x530ee0  Confidence: exact (os_init pushes 0; the argument is not read).
int os_init_window(int unused)
{
    os_create_window();
    return 0;
}
#undef os_init_window

#ifdef RUST_INPUT_OS
#define os_create_window cpp_os_create_window
#endif
// 0x530ef0  Confidence: exact (VC6 byte match, cl 8966; was likely: the WNDCLASSEX field stores are scheduled; the
// source order is a guess).
// A 32x32 WS_POPUP window in the screen centre; the renderers resize it.
int os_create_window()
{
    WNDCLASSEXA wc;
    HINSTANCE instance = GetModuleHandleA(NULL);

    wc.hInstance = instance;
    wc.lpszClassName = os_window_class;
    wc.lpfnWndProc = os_wndproc;
    wc.style = CS_VREDRAW | CS_HREDRAW | CS_OWNDC | CS_BYTEALIGNCLIENT;
    wc.cbSize = sizeof(wc);
    wc.hIcon = LoadIconA(instance, "APP_ICON");
    wc.hIconSm = NULL;
    wc.hCursor = LoadCursorA(NULL, IDC_ARROW);
    wc.lpszMenuName = NULL;
    wc.cbClsExtra = 0;
    wc.cbWndExtra = 0;
    wc.hbrBackground = NULL;
    if (!RegisterClassExA(&wc))
        return 0;

    main_wnd = CreateWindowExA(0, os_window_class, os_window_title, WS_POPUP,
                               (GetSystemMetrics(SM_CXSCREEN) - 32) / 2,
                               (GetSystemMetrics(SM_CYSCREEN) - 32) / 2,
                               32, 32, NULL, NULL, instance, NULL);
    ShowCursor(FALSE);
    ClipCursor(NULL);
    SetActiveWindow(main_wnd);
    SetForegroundWindow(main_wnd);
    return 1;
}
#undef os_create_window

#ifdef RUST_INPUT_OS
#define os_wndproc cpp_os_wndproc
#ifdef RUST_INPUT_OS_CHECK
#define os_msg_handlers input_os_wp_handlers   // the handler calls through the recorder (input_os.md)
#endif
#endif
// 0x530ff0  Confidence: exact (VC6 byte match, m-1020b w15; D13907: the handled messages break to one
// `return 0` after the switch, DefWindowProc is the default, and the four ignored messages are separate
// cases (one case group makes 8966 test 0x310-0x311 as a range); the 256-byte buffer is the sprintf target).
// Activation makes the window topmost with SetWindowPos flags 0 (so it also activates and resizes it to the
// screen) and raises the thread priority of os_main_thread, which nothing sets. SC_SCREENSAVE is swallowed.
LRESULT CALLBACK os_wndproc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam)
{
    char buf[256];
    int i;

    os_msg_handler *h = os_msg_handlers;
    for (i = 0; i < os_num_msg_handlers; i++, h++)
        (*h)(msg, wparam, lparam);

    switch (msg) {
    case WM_ACTIVATE:
    case WM_ACTIVATEAPP: {
        bool was_active = is_main_wnd_active;
        if (msg == WM_ACTIVATE)
            is_main_wnd_active = LOWORD(wparam) == WA_ACTIVE || LOWORD(wparam) == WA_CLICKACTIVE;
        else
            is_main_wnd_active = wparam != 0;
        if (was_active != is_main_wnd_active) {
            if (is_main_wnd_active) {
#ifdef MODERN_BUILD
                // The in-source host keeps its output window and lets Alt+Tab leave it (modern/display.cpp).
                if (!modern_window_activate(main_wnd, true))
#endif
                SetWindowPos(main_wnd, HWND_TOPMOST, 0, 0, GetSystemMetrics(SM_CXSCREEN),
                             GetSystemMetrics(SM_CYSCREEN), 0);
                SetThreadPriority(os_main_thread, THREAD_PRIORITY_HIGHEST);
            } else {
#ifdef MODERN_BUILD
                if (!modern_window_activate(main_wnd, false))
#endif
                SetWindowPos(main_wnd, HWND_NOTOPMOST, 0, 0, GetSystemMetrics(SM_CXSCREEN),
                             GetSystemMetrics(SM_CYSCREEN), 0);
                SetThreadPriority(os_main_thread, THREAD_PRIORITY_NORMAL);
            }
        }
        break;
    }
    case WM_DESTROY:
        PostQuitMessage(0);
        break;
    case WM_SYSCOMMAND:
        sprintf(buf, "Sys command called '%d'\n", wparam);
        if (wparam == SC_SCREENSAVE)
            break;
        return DefWindowProcA(hwnd, WM_SYSCOMMAND, wparam, lparam);
    case WM_TIMER:
        break;
    case WM_PALETTEISCHANGING:
        break;
    case WM_PALETTECHANGED:
        break;
    case WM_DISPLAYCHANGE:
        break;
    case WM_QUERYNEWPALETTE:
        return 1;
    default:
        return DefWindowProcA(hwnd, msg, wparam, lparam);
    }
    return 0;
}
#undef os_wndproc
#undef os_msg_handlers

// 0x531250  Confidence: exact (VC6 byte match, match23; was likely; bare ret; os_init registers it with atexit; no sum.symbols entry, name ours).
static void os_atexit_nop()
{
}

#ifdef RUST_INPUT_OS
#define os_close_main_window cpp_os_close_main_window
#endif
// 0x531260  Confidence: exact.
void os_close_main_window()
{
    ReleaseMutex(os_instance_mutex);
    PostMessageA(main_wnd, WM_DESTROY, 0, 0);
}
#undef os_close_main_window

#ifdef RUST_INPUT_OS
#define os_seed_random cpp_os_seed_random
#endif
// 0x531280  Confidence: exact (the last rand is a tail jump).
void os_seed_random(int seed)
{
    if (seed == -1)
        srand(time(NULL));
    else
        srand(seed);
    rand();
    rand();
    rand();
}
#undef os_seed_random

// 0x5312c0-0x531b43: cpu_read_tsc, cpu_identify, PrintSystemInfo, the sysinfo console command (module -;
// written by decomp74, D5608). The original's optimisation switch stands before them:
#pragma optimize("", off)

#ifdef RUST_INPUT_OS
#define cpu_read_tsc cpp_cpu_read_tsc
#endif
// 0x5312c0  Confidence: exact (/Od: frame, one local; the __asm block saves EBX / ESI / EDI). The low
// dword of the time stamp counter.
unsigned int cpu_read_tsc()
{
    unsigned int t;

#if defined(_MSC_VER) && !defined(MODERN_BUILD)
    __asm {
        rdtsc
        mov t, eax
    }
#elif defined(MODERN_BUILD)
    t = (unsigned int)__builtin_ia32_rdtsc();
#else
    t = 0;                                           // (syntax check only)
#endif
    return t;
}
#undef cpu_read_tsc

#ifdef RUST_INPUT_OS
#define cpu_identify cpp_cpu_identify
#endif
// 0x5312d6  Confidence: exact (VC6 byte match, match23; was likely; /Od; locals renamed and declared in reverse so that the /Od frame order
// (D6101 hash buckets, the same under 8966) gives the binary's slots, D7003; the zeroed CPUID result as a struct
// whose first member is stored
// with an immediate, the rest from EAX; the brand string buffer cleared with memset). (family, mmx, 3dnow,
// katmai, tsc, name, mhz): CPUID level 1 gives the family and the feature bits (without CPUID: a 486, no
// features); AMD's extended levels give 3DNow! and the brand string; the speed is the TSC over 100 ms at
// raised priority. Bugs (NOTES): mmx is always set to 1 (mmx_ok is never cleared), and the AMD / Intel
// names test the pointer `mmx`, not *mmx, so they always say MMX; the priority calls pass a NULL handle,
// so they change nothing.
void cpu_identify(int *family, int *mmx, int *amd3dnow, int *katmai, int *tsc, char *name, int *mhz)
{
    DWORD time_end;
    DWORD begin;
    unsigned int tsc_end;
    int tsc_diff;
    unsigned int tsc0;
    int prev_priority;
    int rate;
    DWORD saved_pclass;
    char brand_text[64];
    unsigned int eax1;
    int mmx_ok = 1;
    unsigned int features;

    *family = 0;
    *mmx = 0;
    *amd3dnow = 0;
    *tsc = 0;
    *katmai = 0;
    if (mhz)
        *mhz = 0;
    struct {
        unsigned int max_level;
        char vendor[16];
    } regs = { 0 };

#if defined(_MSC_VER) && !defined(MODERN_BUILD)
    __asm {
        push eax
        push ebx
        push ecx
        push edx
        pushfd
        pop eax
        mov ebx, eax
        xor eax, 0x200000
        push eax
        popfd
        pushfd
        pop eax
        xor eax, ebx
        je no_cpuid
        mov eax, 0
        cpuid
        mov regs.max_level, eax
        mov dword ptr [regs + 4], ebx
        mov dword ptr [regs + 8], edx
        mov dword ptr [regs + 12], ecx
        mov eax, 1
        cpuid
        mov eax1, eax
        mov features, edx
        jmp done
no_cpuid:
        mov eax1, 0x400
        mov features, 0
done:
        pop edx
        pop ecx
        pop ebx
        pop eax
    }
#elif defined(MODERN_BUILD)
    {
        // The same reads through the intrinsic (every CPU that runs the modern build has CPUID). The vendor
        // string is EBX, EDX, ECX, as the asm stores it.
        unsigned int a, b, c, d;
        __cpuid(0, a, b, c, d);
        regs.max_level = a;
        memcpy(regs.vendor + 0, &b, 4);
        memcpy(regs.vendor + 4, &d, 4);
        memcpy(regs.vendor + 8, &c, 4);
        __cpuid(1, a, b, c, d);
        eax1 = a;
        features = d;
    }
#else
    eax1 = 0x400;                               // (syntax check only)
    features = 0;
#endif

    *family = (eax1 >> 8) & 0xf;
    if (*family < 5) {
        *family = 4;
        if (name)
            sprintf(name, "Not Pentium Compatible");
        return;
    }
    if (features & 0x10)
        *tsc = 1;
    if (features & 0x800000) {
    } else {
        *mmx = 0;
    }
    if (mmx_ok == 0)
        *mmx = 0;
    else
        *mmx = 1;
    if (*family > 5 && (features & 0x2000000))
        *katmai = 1;

    if (!_stricmp(regs.vendor, "AuthenticAMD")) {
#if defined(_MSC_VER) && !defined(MODERN_BUILD)
        __asm {
            mov eax, 0x80000000
            cpuid
            mov eax1, eax
        }
#elif defined(MODERN_BUILD)
        {
            unsigned int b, c, d;
            __cpuid(0x80000000u, eax1, b, c, d);
        }
#endif
        if (eax1 < 0x80000005) {
            if (name)
                sprintf(name, "AMD-K%d, MMX:%s", *family, mmx ? "Yes" : "No");
        } else {
#if defined(_MSC_VER) && !defined(MODERN_BUILD)
            __asm {
                mov eax, 0x80000001
                cpuid
                mov eax1, eax
                mov features, edx
            }
#elif defined(MODERN_BUILD)
            {
                unsigned int b, c;
                __cpuid(0x80000001u, eax1, b, c, features);
            }
#endif
            if (features & 0x80000000)
                *amd3dnow = 1;
            if (name) {
                memset(brand_text, 0, sizeof(brand_text));
#if defined(_MSC_VER) && !defined(MODERN_BUILD)
                __asm {
                    mov eax, 0x80000002
                    cpuid
                    mov dword ptr brand_text[0], eax
                    mov dword ptr brand_text[4], ebx
                    mov dword ptr brand_text[8], ecx
                    mov dword ptr brand_text[12], edx
                    mov eax, 0x80000003
                    cpuid
                    mov dword ptr brand_text[16], eax
                    mov dword ptr brand_text[20], ebx
                    mov dword ptr brand_text[24], ecx
                    mov dword ptr brand_text[28], edx
                    mov eax, 0x80000004
                    cpuid
                    mov dword ptr brand_text[32], eax
                    mov dword ptr brand_text[36], ebx
                    mov dword ptr brand_text[40], ecx
                    mov dword ptr brand_text[44], edx
                }
#elif defined(MODERN_BUILD)
                for (int leaf = 0; leaf < 3; leaf++) {
                    unsigned int r[4];
                    __cpuid(0x80000002u + leaf, r[0], r[1], r[2], r[3]);
                    memcpy(brand_text + 16 * leaf, r, 16);   // EAX, EBX, ECX, EDX, as the asm stores them
                }
#endif
                strcpy(name, brand_text);
            }
        }
    } else if (!_stricmp(regs.vendor, "GenuineIntel")) {
        if (name) {
            switch (*family) {
            case 5:
                sprintf(name, "Intel Pentium");
                if (mmx)
                    strcat(name, " w/ MMX");
                break;
            case 6:
                if (*katmai)
                    sprintf(name, "Intel Pentium III");
                else if (mmx)
                    sprintf(name, "Intel Pentium II w/ MMX");
                else
                    sprintf(name, "Intel Pentium Pro");
                break;
            default:
                sprintf(name, "Intel i%d86", *family);
                break;
            }
        }
    } else if (name) {
        if (*mmx)
            sprintf(name, "%d86 w/ MMX Compatible", *family);
        else
            sprintf(name, "%d86 Compatible", *family);
    }

    if (mhz) {
        *mhz = 0;
        if (*tsc) {
            saved_pclass = GetPriorityClass(0);
            prev_priority = GetThreadPriority(0);
            SetPriorityClass(0, REALTIME_PRIORITY_CLASS);
            SetThreadPriority(0, THREAD_PRIORITY_TIME_CRITICAL);
            Sleep(100);
            do {
                begin = timeGetTime();
                tsc0 = cpu_read_tsc();
                while (timeGetTime() < begin + 100)
                    ;
                tsc_end = cpu_read_tsc();
                time_end = timeGetTime();
            } while (tsc0 > tsc_end);
            tsc_diff = tsc_end - tsc0;
            rate = (tsc_diff + 833333) / 1666667;
            *mhz = rate * 1666667 / 100000;
            SetPriorityClass(0, saved_pclass);
            SetThreadPriority(0, prev_priority);
        }
    }
}
#undef cpu_identify

#ifdef RUST_INPUT_OS
#define PrintSystemInfo cpp_PrintSystemInfo
#endif
// 0x53171f  Confidence: exact (/Od; the two buffers through new and delete temporaries; locals renamed and
// declared so that the D6101 / D7003 bucket order gives the binary's frame, D11301). Appends the CPU
// type, speed, extensions and RAM size to tb; with test_ram, copies 256 KB blocks for one second and
// prints freq / (ticks per copy), the copies per second, as "MB/s" (four times the real rate, NOTES).
void PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram)
{
    int cpu_mhz;
    int katmai;
    char text_buf[0x400];
    int tsc_val;
    int mmx_flag;
    int amd_val;
    char name1[0x80];
    MEMORYSTATUS memstat;
    int fam;
    int ram_val;
    char *dst_v;
    int speed3;
    char *src_v;
    LARGE_INTEGER freq8;
    int copies_v;
    DWORD end_time_;
    __int64 per_copy2;
    LARGE_INTEGER stop_b;
    LARGE_INTEGER start7;

    memset(name1, 0, sizeof(name1));
    cpu_identify(&fam, &mmx_flag, &amd_val, &katmai, &tsc_val, name1, &cpu_mhz);
    TextBuffer_printf(tb, "CPU Type: %s\n", name1);
    TextBuffer_printf(tb, "CPU Speed: %d Mhz\n", cpu_mhz);
    strcpy(text_buf, "");
    if (fam > 5)
        strcat(text_buf, "[PPro] ");
    if (mmx_flag)
        strcat(text_buf, "[MMX] ");
    if (amd_val)
        strcat(text_buf, "[3DNow] ");
    if (katmai)
        strcat(text_buf, "[Katmai] ");
    TextBuffer_printf(tb, "CPU Extensions: %s\n", text_buf);

    memstat.dwLength = sizeof(memstat);
    GlobalMemoryStatus(&memstat);
    ram_val = (memstat.dwTotalPhys + 0x200000) >> 22;
    ram_val <<= 2;
    sprintf(text_buf, "%d MB", ram_val);
    TextBuffer_printf(tb, "Total RAM: %s\n", text_buf);

    if (test_ram) {
        dst_v = new char[0x400000];
        src_v = new char[0x400000];
        QueryPerformanceCounter(&start7);
        copies_v = 0;
        end_time_ = timeGetTime() + 1000;
        while (timeGetTime() < end_time_) {
#if defined(_MSC_VER) && !defined(MODERN_BUILD)
            __asm {
                push esi
                push edi
                push ecx
                mov esi, src_v
                mov edi, dst_v
                mov ecx, 0x10000
                rep movsd
                pop ecx
                pop edi
                pop esi
            }
#elif defined(MODERN_BUILD)
            memcpy(dst_v, src_v, 0x10000 * 4);           // rep movsd, 0x10000 dwords
            (void)*(volatile char *)dst_v;                // keeps the copy (the result is never read)
#endif
            copies_v++;
        }
        QueryPerformanceCounter(&stop_b);
        QueryPerformanceFrequency(&freq8);
        delete dst_v;
        delete src_v;
        per_copy2 = (stop_b.QuadPart - start7.QuadPart) / copies_v;
        speed3 = (int)(freq8.QuadPart / per_copy2);
        TextBuffer_printf(tb, "RAM Speed: %d MB/s\n", speed3);
    }
}
#undef PrintSystemInfo

// 0x531a80 init_ccmd_sysinfo_entry (/Od: push ebp; call 0x531a8a; pop ebp) /
// 0x531a8a init_ccmd_sysinfo: the dynamic initialiser of the definition below. Compiler-generated.
// Confidence: likely (the object's .bss slot 0x2cbff00 lies among the os globals above).
void cmd_sysinfo();
#endif // RUST_INPUT_OS_RETIRED
#ifdef RUST_DATA_ENGINE_HAND   // data-to-rust
extern console_command ccmd_sysinfo;
#else
console_command ccmd_sysinfo("sysinfo", "Shows system info", cmd_sysinfo);   // 0x2cbff00
#endif   // data-to-rust
#ifdef RUST_DATA_ENGINE_HAND   // the start-up slot of the unit's objects above (engine/rust/startup_rust.h; round 13, data_c)
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(os)
#endif

#ifndef RUST_CONSOLE_SAVES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_CONSOLE_SAVES
#define cmd_sysinfo cpp_cmd_sysinfo
#endif
// 0x531aa8  Confidence: exact (/Od; EH frame for the TextBuffer; `buffer` hashes after `tb`, so tb gets the
// top slot as in the binary, D11301). The console's "sysinfo": the system info through a 2 KB text buffer.
void cmd_sysinfo()
{
    if (calling_a_command_function) {
        char buffer[0x800];
        TextBuffer tb(buffer, 0x800, 0);

        PrintSystemInfo(&tb, 1, true);
        print_to_console(tb.get_text(), 0);
    }
    if (doing_help_for_comand)
        print_to_console("Shows system info", 0);
}
#ifdef RUST_CONSOLE_SAVES
#undef cmd_sysinfo
#endif
#endif // RUST_CONSOLE_SAVES_RETIRED

#ifndef RUST_INPUT_OS_RETIRED   // link-build --retire: src/rust/notes/retire.md
// 0x531b44  Confidence: exact (VC6 byte match, cl 8966; was likely: /Od code: frame pointer, locals h -4, text -8,
// i -0xc, len -0x10).
// Both failure returns skip CloseClipboard, leaving the clipboard open; buf needs max_len + 1 bytes.
void os_clipboard_get_text(char *buf, int max_len)
{
    char *text;
    HANDLE h;
    int i;
    int len;

    *buf = '\0';
    OpenClipboard(NULL);
    h = GetClipboardData(CF_TEXT);
    if (h == NULL)
        return;
    text = (char *)GlobalLock(h);
    if (text == NULL)
        return;
    len = strlen(text);
    if (len > max_len)
        len = max_len;
    for (i = 0; i < len; i++)
        buf[i] = text[i];
    buf[i] = '\0';
    GlobalUnlock(h);
    CloseClipboard();
}

#pragma optimize("", on)
#endif // RUST_INPUT_OS_RETIRED
