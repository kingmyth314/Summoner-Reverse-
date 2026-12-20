// [Debug] GlobalsImage=1: a hash of every data object of the game's and the engine's units at WinMain (before any
// game code: after the static initialisers) and after GameInit (the first exp_frame_end) (Rust port round 12, step 0
// device 6, helper_b, 2026-12-20; src/rust/notes/table_image.md). Not original code.
//
// The objects come from <exe>.globals beside the exe (tools/globals-list.mjs EXE writes it from the link map: rva,
// size, unit, name; the Rust library's unmangled statics as unit "rust"). The image goes to agent\globalsimage.txt
// ([Debug] GlobalsImageFile): "P <n> winmain|init", then "G <unit> <name> <size> <hash>" per object. Compare two with
// tools/globals-image-diff.mjs. [Debug] GlobalsImageDump=NAME[,NAME] or "all" adds "D <name> <offset> <value>" lines,
// one per 8 bytes.
//
// Addresses are not hashed as numbers (they differ between builds by nature): an 8-byte word that holds an address
// inside this exe becomes "<name>+<offset>" (the object of the list that holds it), or "S:<Sum.exe address>" (the
// address table), or "img"; a 4-byte half that holds one (the PTR32 fields: the image is below 4 GB) the same; a word
// that points into committed memory outside the exe (the heap, the memory pools' malloc'd blocks) becomes "heap".
// Limit: a number that happens to equal such an address is read as one (Observed 2026-12-20: common, the image spans
// 77 MB of .data/.bss; small tables such as xp_level_table hold such numbers). So each object also gets a hash of its
// raw bytes, and globals-image-diff counts an object (or, with D lines, a word) as equal when either form is equal.
//
// Off by default (one ini read at WinMain). malloc only.

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "modern/modern.h"

#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD)

typedef unsigned long long u64;
static const u64 FNV0 = 0xcbf29ce484222325ull;
static inline u64 fnv(u64 h, const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 0x100000001b3ull;
    return h;
}

struct gobj { u64 va; u64 size; char unit[48]; char name[96]; };
static gobj *objs;
static int num_objs;
static int gi_state;           // 0 unread, 1 on, -1 off
static FILE *gi_file;
static int gi_point;
static char gi_dump[512];
static u64 image_lo, image_hi;

struct addr_rev { u64 va; unsigned int orig, size; };
static addr_rev *rev;
static int num_rev;

static bool want_dump(const char *name)
{
    if (!gi_dump[0])
        return false;
    if (!strcmp(gi_dump, "all"))
        return true;
    size_t n = strlen(name);
    for (const char *p = gi_dump; (p = strstr(p, name)) != NULL; p += n)
        if ((p == gi_dump || p[-1] == ',') && (p[n] == 0 || p[n] == ','))
            return true;
    return false;
}

static bool read_list(const char *suffix, bool globals)
{
    char path[MAX_PATH];
    GetModuleFileNameA(NULL, path, MAX_PATH);
    char *dot = strrchr(path, '.');
    if (!dot)
        return false;
    strcpy(dot, suffix);
    FILE *f = fopen(path, "r");
    if (!f) {
        if (globals)
            modern_log("globals image: no %s (tools/globals-list.mjs EXE writes it; copy it beside the exe)", path);
        return false;
    }
    u64 base = (u64)(size_t)GetModuleHandleA(NULL);
    long long slide = (long long)base - 0x400000;
    int cap = 4096;
    if (globals) {
        objs = (gobj *)malloc(cap * sizeof(gobj));
        unsigned long long rva, size;
        char line[1024], unit[48], name[96];
        int at;
        while (objs && fgets(line, sizeof line, f)) {
            // "rva size unit name": the name is the rest of the line (long C++ names are cut to 95 characters)
            if (sscanf(line, "%I64x %I64x %47s %n", &rva, &size, unit, &at) != 3)
                continue;
            _snprintf(name, sizeof name, "%s", line + at);
            name[sizeof name - 1] = 0;
            name[strcspn(name, "\r\n")] = 0;
            if (num_objs == cap)
                objs = (gobj *)realloc(objs, (cap *= 2) * sizeof(gobj));
            if (!objs)
                break;
            gobj &o = objs[num_objs++];
            o.va = base + rva;
            o.size = size;
            strcpy(o.unit, unit);
            strcpy(o.name, name);
        }
    } else {
        rev = (addr_rev *)malloc(cap * 4 * sizeof(addr_rev));
        cap *= 4;
        unsigned int orig, size;
        u64 va;
        while (rev && fscanf(f, "%x %x %I64x", &orig, &size, &va) == 3) {
            if (num_rev == cap)
                rev = (addr_rev *)realloc(rev, (cap *= 2) * sizeof(addr_rev));
            if (!rev)
                break;
            rev[num_rev].va = va + slide;
            rev[num_rev].orig = orig;
            rev[num_rev].size = size ? size : 1;
            num_rev++;
        }
        if (rev)
            qsort(rev, num_rev, sizeof(addr_rev), [](const void *a, const void *b) {
                u64 x = ((const addr_rev *)a)->va, y = ((const addr_rev *)b)->va;
                return x < y ? -1 : x > y;
            });
    }
    fclose(f);
    return true;
}

static const gobj *obj_find(u64 a)
{
    int lo = 0, hi = num_objs;
    while (lo < hi) {
        int mid = (lo + hi) / 2;
        if (objs[mid].va <= a)
            lo = mid + 1;
        else
            hi = mid;
    }
    // the nearest object at or below with a size that holds it (aliases have size 0)
    for (int i = lo - 1; i >= 0 && i >= lo - 8; i--)
        if (a - objs[i].va < objs[i].size)
            return &objs[i];
    return NULL;
}

static const addr_rev *rev_find(u64 a)
{
    int lo = 0, hi = num_rev;
    while (lo < hi) {
        int mid = (lo + hi) / 2;
        if (rev[mid].va <= a)
            lo = mid + 1;
        else
            hi = mid;
    }
    if (lo == 0)
        return NULL;
    const addr_rev &r = rev[lo - 1];
    return a - r.va < r.size ? &r : NULL;
}

// What an address outside the exe points to: 'h' committed private or mapped memory (the heaps, malloc'd pools, the
// packfiles' views), 'd' another
// module's image (a DLL: the OpenGL driver's functions), 0 neither. The committed regions are listed once per point
// (VirtualQuery over the address space). The heaps of this process lie below 4 GB (Observed 2026-12-20: 0x570e70,
// 0x1f9d52a0), so numbers can look like heap addresses: values below 1 MB are never taken for one, and a DLL only
// above 4 GB (two packed 16-bit values, 0x00c800c8, fell into a DLL's image in one run and not in the next).
struct region { u64 lo, hi; char kind; };
static region *regions;
static int num_regions, cap_regions;
static void list_regions()
{
    num_regions = 0;
    u64 a = 0x10000;
    MEMORY_BASIC_INFORMATION mi;
    while (a < 0x7ffffffeffffull && VirtualQuery((void *)(size_t)a, &mi, sizeof mi)) {
        u64 lo = (u64)(size_t)mi.BaseAddress, hi = lo + mi.RegionSize;
        if (mi.State == MEM_COMMIT && (mi.Type == MEM_PRIVATE || mi.Type == MEM_IMAGE || mi.Type == MEM_MAPPED) && !(lo >= image_lo && lo < image_hi)) {
            if (num_regions == cap_regions) {
                cap_regions = cap_regions ? cap_regions * 2 : 1024;
                regions = (region *)realloc(regions, cap_regions * sizeof(region));
            }
            if (regions)
                regions[num_regions++] = { lo, hi, (char)(mi.Type == MEM_IMAGE ? 'd' : 'h') };
        }
        if (hi <= a)
            break;
        a = hi;
    }
}
static char outside(u64 v)
{
    if (v < 0x100000ull || v >= 0x800000000000ull || (v >= image_lo && v < image_hi))
        return 0;
    int lo = 0, hi = num_regions;
    while (lo < hi) {
        int mid = (lo + hi) / 2;
        if (regions[mid].lo <= v) lo = mid + 1; else hi = mid;
    }
    if (lo == 0 || v >= regions[lo - 1].hi)
        return 0;
    char k = regions[lo - 1].kind;
    return k == 'd' && v < 0x100000000ull ? 0 : k;
}

static int image_token(char *out, size_t n, u64 v)
{
    const gobj *o = obj_find(v);
    if (o)
        return _snprintf(out, n, "%s+%llu", o->name, v - o->va);
    const addr_rev *r = rev_find(v);
    if (r)
        return _snprintf(out, n, "S:%x+%llu", r->orig, v - r->va);
    return _snprintf(out, n, "img");
}

// One 8-byte word (or the tail) as canonical text.
static int word_text(char *out, size_t n, const unsigned char *p, size_t len)
{
    if (len == 8) {
        u64 v;
        memcpy(&v, p, 8);
        if (v >= image_lo && v < image_hi)
            return image_token(out, n, v);
                char o = outside(v);
        if (o)
            return _snprintf(out, n, "%s", o == 'h' ? "heap" : "dll");
        // the halves: a PTR32 field (32-bit pointers of the relocated file formats) into the exe only (level_mempool's
        // buffer is in the exe; the heaps lie at 0x0b000000 to 0x20000000 here, where packed bytes such as 0x1d04031d
        // fall too: taking halves there made objects differ between runs, Observed 2026-12-20)
        unsigned int half[2] = { (unsigned int)v, (unsigned int)(v >> 32) };
        char kind[2];
        for (int i = 0; i < 2; i++)
            kind[i] = half[i] >= image_lo && half[i] < image_hi ? 'i' : 0;
        if (!kind[0] && !kind[1])
            return _snprintf(out, n, "%016llx", v);
        int k = 0;
        for (int i = 0; i < 2; i++) {
            if (i) k += _snprintf(out + k, n - k, ":");
            if (kind[i] == 'i') k += image_token(out + k, n - k, half[i]);
            else if (kind[i]) k += _snprintf(out + k, n - k, "%s", kind[i] == 'h' ? "heap" : "dll");
            else k += _snprintf(out + k, n - k, "%08x", half[i]);
        }
        return k;
    }
    int k = 0;
    for (size_t i = 0; i < len; i++)
        k += _snprintf(out + k, n - k, "%02x", p[i]);
    return k;
}

static void gi_take(const char *label)
{
    fprintf(gi_file, "P %d %s\n", gi_point++, label);
    list_regions();
    char text[512];
    int heap_words = 0;
    for (int i = 0; i < num_objs; i++) {
        const gobj &o = objs[i];
        if (!o.size)
            continue;
        bool dump = want_dump(o.name);
        u64 h = FNV0, raw = FNV0;
        const unsigned char *b = (const unsigned char *)(size_t)o.va;
        // words at 8-byte aligned addresses; a head and a tail of the object in bytes
        u64 a = o.va, end = o.va + o.size;
        while (a < end) {
            size_t len = (a & 7) ? (size_t)(8 - (a & 7)) : 8;
            if (a + len > end)
                len = (size_t)(end - a);
            int k = word_text(text, sizeof text, b + (a - o.va), len);
            if (k < 0 || k > (int)sizeof text - 1)
                k = (int)sizeof text - 1;
            if (text[0] == 'h' && text[1] == 'e')
                heap_words++;
            h = fnv(h, text, (size_t)k);
            h = fnv(h, "|", 1);
            raw = fnv(raw, b + (a - o.va), len);
            if (dump) {
                u64 rv = 0;
                memcpy(&rv, b + (a - o.va), len);
                fprintf(gi_file, "D %s %llu %.*s %llx\n", o.name, a - o.va, k, text, rv);
            }
            a += len;
        }
        // two hashes: the words as text (addresses as what they name) and as raw bytes; a number that only looks like
        // an address of the image is the same raw in both builds (globals-image-diff takes either as equal)
        fprintf(gi_file, "G %s %s %llu %016llx %016llx\n", o.unit, o.name, o.size, h, raw);
    }
    fflush(gi_file);
    modern_log("globals image: point %d %s: %d objects (%d heap words)", gi_point - 1, label, num_objs, heap_words);
}

void modern_globals_image_winmain()
{
    gi_state = -1;
    if (!modern_host() || modern_ini_int("Debug", "GlobalsImage", 0) == 0)
        return;
    if (!read_list(".globals", true) || !num_objs)
        return;
    read_list(".addr", false);
    qsort(objs, num_objs, sizeof(gobj), [](const void *a, const void *b) {
        u64 x = ((const gobj *)a)->va, y = ((const gobj *)b)->va;
        return x < y ? -1 : x > y;
    });
    HMODULE m = GetModuleHandleA(NULL);
    const IMAGE_NT_HEADERS *nt = (const IMAGE_NT_HEADERS *)((const char *)m + ((const IMAGE_DOS_HEADER *)m)->e_lfanew);
    image_lo = (u64)(size_t)m;
    image_hi = image_lo + nt->OptionalHeader.SizeOfImage;
    char name[MAX_PATH], file[MAX_PATH];
    modern_ini_str("Debug", "GlobalsImageFile", "agent\\globalsimage.txt", name, sizeof name);
    modern_ini_str("Debug", "GlobalsImageDump", "", gi_dump, sizeof gi_dump);
    _snprintf(file, MAX_PATH, "%s\\agent", modern_dir());
    CreateDirectoryA(file, NULL);
    _snprintf(file, MAX_PATH, "%s\\%s", modern_dir(), name);
    file[MAX_PATH - 1] = 0;
    gi_file = fopen(file, "w");
    if (!gi_file) {
        modern_log("globals image: cannot write %s", file);
        return;
    }
    setvbuf(gi_file, NULL, _IOFBF, 1 << 20);
    fprintf(gi_file, "# globalsimage 1: %d objects\n", num_objs);
    gi_state = 1;
    modern_log("globals image: on, %d objects, to %s", num_objs, file);
    gi_take("winmain");
}

void modern_globals_image_frame()
{
    if (gi_state != 1)
        return;
    gi_state = 2;   // once: the point after GameInit
    gi_take("init");
}

#else
void modern_globals_image_winmain() {}
void modern_globals_image_frame() {}
#endif
