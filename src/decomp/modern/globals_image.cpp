// [Debug] GlobalsImage=1: every writable byte of this exe's own image (.data and .bss: the data objects of the game, the
// engine and the Rust library) at WinMain (before any game code: after the static initialisers) and after GameInit (the first
// exp_frame_end). Rust port round 12, step 0 device 6 (helper_b, 2026-12-20), second form round 13 (2026-12-21);
// src/rust/notes/table_image.md. Not original code.
//
// The first form hashed each object in the game, from a list beside the exe, with sizes guessed from the link map and every
// word as text and as raw bytes. This one only writes the bytes down; tools/globals-image-diff.mjs, which has both exes, their
// maps and the debug information, decides what a word is and compares the objects. So the game needs no list file.
//
// The file, agent\globalsimage.bin ([Debug] GlobalsImageFile), little endian: "GIMG2\0\0\0", then per point
//   'P' u32, label char[16], image base u64, image size u32, number of regions u32, the regions (lo u64, hi u64, kind u32, 0 u32:
//   the committed memory outside the image; kind 1 the heaps and mapped files, 2 another module's image);
//   'C' u32, rva u32, length u32, the bytes: a run of 64-byte blocks that are not all zero (what no run covers is zero);
//   'E' u32: the point's end.
//
// Off by default (one ini read at WinMain). malloc only.

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "modern/modern.h"

// link-build --retire traces_b (RUST_TRACES_B_RETIRED): none of this file (the glue calls the Rust writer).
#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD) && !defined(RUST_TRACES_B_RETIRED)

static int gi_state;           // 0 unread, 1 on, -1 off, 2 done
static FILE *gi_file;

// Round 14, stage 1 (src/rust/notes/traces_b.md): under RUST_TRACES_B, [Debug] RustTraces=1 writes the image with the Rust
// writer (src/rust/pathfinding/src/traces_b/globals.rs) instead, and 2 with both, into <file> and <file>.rs.bin. Under 2
// both pictures must be of the same memory: both files are opened and both states set first, then the process's other
// threads are stopped (tb_freeze: the process heap locked first, so none is stopped holding it), the C++ picture is
// taken, then the Rust one, the threads go on, and only then the KB log lines and the files' close.
#ifdef RUST_TRACES_B
// The two entry points are cpp_* (modern/rust_traces_b.cpp defines the public names and calls them).
#define modern_globals_image_winmain cpp_modern_globals_image_winmain
#define modern_globals_image_frame cpp_modern_globals_image_frame
extern "C" {
int  tb_rust_traces();
int  rs_tb_gi_open();
void rs_tb_gi_take_winmain();
int  rs_tb_gi_frame_mark();
void rs_tb_gi_take_init();
void rs_tb_gi_close();
void rs_tb_gi_log(int point);
void tb_freeze(int on);
}
#endif

static void put32(unsigned int v) { fwrite(&v, 4, 1, gi_file); }
static void put64(unsigned long long v) { fwrite(&v, 8, 1, gi_file); }

struct region { unsigned long long lo, hi; unsigned int kind; };
static region *list_regions(int *count, unsigned long long image_lo, unsigned long long image_hi)
{
    region *r = NULL;
    int n = 0, cap = 0;
    unsigned long long a = 0x10000;
    MEMORY_BASIC_INFORMATION mi;
    while (a < 0x7ffffffeffffull && VirtualQuery((void *)(size_t)a, &mi, sizeof mi)) {
        unsigned long long lo = (unsigned long long)(size_t)mi.BaseAddress, hi = lo + mi.RegionSize;
        if (mi.State == MEM_COMMIT && !(lo >= image_lo && lo < image_hi)) {
            unsigned int kind = mi.Type == MEM_IMAGE ? 2 : 1;
            if (n && r[n - 1].hi == lo && r[n - 1].kind == kind) {
                r[n - 1].hi = hi;
            } else {
                if (n == cap) {
                    region *more = (region *)realloc(r, (cap = cap ? cap * 2 : 1024) * sizeof(region));
                    if (!more)
                        break;
                    r = more;
                }
                r[n].lo = lo;
                r[n].hi = hi;
                r[n++].kind = kind;
            }
        }
        if (hi <= a)
            break;
        a = hi;
    }
    *count = n;
    return r;
}

static bool block_zero(const unsigned char *p, unsigned int n)
{
    for (unsigned int i = 0; i < n; i++)
        if (p[i])
            return false;
    return true;
}

static unsigned int gi_take(const char *name, bool log = true)
{
    const unsigned char *m = (const unsigned char *)GetModuleHandleA(NULL);
    const IMAGE_NT_HEADERS *nt = (const IMAGE_NT_HEADERS *)(m + ((const IMAGE_DOS_HEADER *)m)->e_lfanew);
    const IMAGE_SECTION_HEADER *s = IMAGE_FIRST_SECTION(nt);
    unsigned long long base = (unsigned long long)(size_t)m, written = 0;
    char label[16] = "";
    lstrcpynA(label, name, sizeof label);
    int n = 0;
    region *r = list_regions(&n, base, base + nt->OptionalHeader.SizeOfImage);
    put32('P');
    fwrite(label, sizeof label, 1, gi_file);
    put64(base);
    put32(nt->OptionalHeader.SizeOfImage);
    put32((unsigned int)n);
    for (int i = 0; i < n; i++) {
        put64(r[i].lo);
        put64(r[i].hi);
        put32(r[i].kind);
        put32(0);
    }
    free(r);
    for (int i = 0; i < nt->FileHeader.NumberOfSections; i++) {
        if (!(s[i].Characteristics & IMAGE_SCN_MEM_WRITE))
            continue;
        unsigned int at = 0, size = s[i].Misc.VirtualSize;
        const unsigned char *b = m + s[i].VirtualAddress;
        while (at < size) {
            unsigned int len = size - at < 64 ? size - at : 64;
            if (block_zero(b + at, len)) {
                at += len;
                continue;
            }
            unsigned int from = at;
            while (at < size && at - from < (1u << 20)) {
                len = size - at < 64 ? size - at : 64;
                if (block_zero(b + at, len))
                    break;
                at += len;
            }
            put32('C');
            put32(s[i].VirtualAddress + from);
            put32(at - from);
            fwrite(b + from, 1, at - from, gi_file);
            written += at - from;
        }
    }
    put32('E');
    fflush(gi_file);
    if (log)
        modern_log("globals image: %s: %u KB", label, (unsigned int)(written >> 10));
    return (unsigned int)(written >> 10);
}

void modern_globals_image_winmain()
{
#ifdef RUST_TRACES_B
    int tbm = tb_rust_traces();
    if (tbm == 1) {
        gi_state = -1;
        if (rs_tb_gi_open()) {
            rs_tb_gi_take_winmain();
            rs_tb_gi_log(0);
        }
        return;
    }
#endif
    gi_state = -1;
    if (!modern_host() || modern_ini_int("Debug", "GlobalsImage", 0) == 0)
        return;
    char name[MAX_PATH], file[MAX_PATH];
    modern_ini_str("Debug", "GlobalsImageFile", "agent\\globalsimage.bin", name, sizeof name);
    _snprintf(file, MAX_PATH, "%s\\agent", modern_dir());
    CreateDirectoryA(file, NULL);
    _snprintf(file, MAX_PATH, "%s\\%s", modern_dir(), name);
    file[MAX_PATH - 1] = 0;
    gi_file = fopen(file, "wb");
    if (!gi_file) {
        modern_log("globals image: cannot write %s", file);
        return;
    }
    setvbuf(gi_file, NULL, _IOFBF, 1 << 20);
    fwrite("GIMG2\0\0", 8, 1, gi_file);
    gi_state = 1;
    modern_log("globals image: on, to %s", file);
#ifdef RUST_TRACES_B
    if (tbm == 2) {
        int r = rs_tb_gi_open();
        tb_freeze(1);       // the other threads stopped for both pictures (modern/rust_traces_b.cpp)
        unsigned int kb = gi_take("winmain", false);
        if (r)
            rs_tb_gi_take_winmain();
        tb_freeze(0);
        modern_log("globals image: %s: %u KB", "winmain", kb);
        if (r)
            rs_tb_gi_log(0);
        return;
    }
#endif
    gi_take("winmain");
}

void modern_globals_image_frame()
{
#ifdef RUST_TRACES_B
    int tbm = tb_rust_traces();
    if (tbm == 1) {
        if (rs_tb_gi_frame_mark()) {
            rs_tb_gi_take_init();
            rs_tb_gi_close();
            rs_tb_gi_log(1);
        }
        return;
    }
#endif
    if (gi_state != 1)
        return;
    gi_state = 2;   // once: the point after GameInit
#ifdef RUST_TRACES_B
    if (tbm == 2) {
        int r = rs_tb_gi_frame_mark();
        tb_freeze(1);
        unsigned int kb = gi_take("init", false);
        if (r)
            rs_tb_gi_take_init();
        tb_freeze(0);
        fclose(gi_file);
        gi_file = NULL;
        if (r)
            rs_tb_gi_close();
        modern_log("globals image: %s: %u KB", "init", kb);
        if (r)
            rs_tb_gi_log(1);
        return;
    }
#endif
    gi_take("init");
    fclose(gi_file);
    gi_file = NULL;
}

#elif !defined(RUST_TRACES_B_RETIRED)
void modern_globals_image_winmain() {}
void modern_globals_image_frame() {}
#endif
