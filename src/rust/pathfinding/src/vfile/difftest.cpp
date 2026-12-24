// The vfile module's differential test driver (Rust port round 7, 2026-12-16; src/rust/notes/vfile.md), built by
// tools/rust-vfile-difftest.mjs with the three vfile units (RUST_VFILE: their bodies the C++ reference), the glue in
// check mode (modern/rust_vfile.cpp, RUST_VFILE_CHECK: every public call runs the C++ live, then the Rust replaying
// its world calls, and compares) and the Rust module alone. Not game code.
//
// It builds a small tree of real files under the folder given on the command line (data\a: binary files of every size
// around the 32 KB buffer; data\b: text files; out\: written and read back; a fake packfile pack.bin), registers search
// paths and runs random calls of every ported function through the public names. The glue counts the compared calls and
// the differences per function. The five trace-only functions (file_init, file_shutdown, file_find_files,
// File::read_String_raw, File::read_String) are compared here directly: the C++ body and the Rust export on the same
// input, their results and the state they write. The FileTrace hooks are counted: one open per write-mode open, one
// close per close of a file not in a packfile, and the written bytes the hook saw equal to the bytes the files got.
//
//   rust-vfile-difftest.exe ROUNDS SEED ROOT\ [fault]   (ROOT ends with a backslash; the tool creates it)
// Output: a row per function ("<name> <n> cases <d> differences"), then the hook rows; exit code 1 on any difference.
#define REPRO_RAND_STANDIN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <direct.h>
#include "modern/repro_rand.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/crc32.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/matrix.h"
#include "engine/rust/vfile_rust.h"

extern "C" {
const char *rust_vfile_function_name(int f);
void rust_vfile_function_counts(int f, unsigned long long *checks, unsigned long long *diffs, unsigned long long *cpp,
                                unsigned long long *rs);
unsigned long long rust_vfile_event(int e);
extern int rust_vfile_sample_all;
extern int rs_vfile_fault;
void rs_vfile_file_init(const char *, int);
void rs_vfile_file_shutdown();
void rs_vfile_file_find_files(file_find_list *, int, const char *, int, void *);
void rs_vfile_File_read_String_raw(File *, String *);
int rs_vfile_File_get_attributes(File *, const char *, int);
void rs_vfile_file_delete_small_files(const char *, int);
void rs_vfile_File_read_String(File *, String *, int, const char *);
}
enum { F_COUNT = 113 };

// ---- Stand-ins for the units' callees ------------------------------------------------------------------------------------
char string_buffer[0x400];
int path_root;
static int log_lines;
void exp_log(const char *fmt, ...)
{
    if (++log_lines > 60)
        return;
    va_list ap;
    va_start(ap, fmt);
    vfprintf(stdout, fmt, ap);
    va_end(ap);
    fputc('\n', stdout);
}
int imin(int a, int b) { return a < b ? a : b; }
bool progress_update(int) { return true; }
void vector3::zero() { x = y = z = 0.0f; }
void quaternion::make_identity() { w = 1.0f; x = y = z = 0.0f; }
void matrix::make_identity()
{
    rvec.x = 1; rvec.y = 0; rvec.z = 0;
    uvec.x = 0; uvec.y = 1; uvec.z = 0;
    fvec.x = 0; fvec.y = 0; fvec.z = 1;
}
char *stristr(const char *str, const char *sub)
{
    if (!str || !sub)
        return NULL;
    size_t n = strlen(sub);
    for (const char *p = str;; p++) {
        if (!_strnicmp(p, sub, n))
            return (char *)p;
        if (!*p)
            return NULL;
    }
}
char *strlwr(char *s)
{
    for (char *p = s; *p; p++)
        if (*p >= 'A' && *p <= 'Z')
            *p += 32;
    return s;
}
// StringPool: a run of NUL-terminated strings.
StringPool::StringPool(char *p, int max, bool a) { pool = p; max_length = max; allocated = a; length = 0; count = 0; }
StringPool::~StringPool() {}
char *StringPool::Add(const char *s)
{
    int n = (int)strlen(s) + 1;
    if (length + n > max_length)
        return NULL;
    char *r = pool + length;
    memcpy(r, s, n);
    length += n;
    count++;
    return r;
}
const char *StringPool::AddUnique(const char *s)
{
    for (int i = 0; i < length; i += (int)strlen(pool + i) + 1)
        if (!strcmp(pool + i, s))
            return pool + i;
    return Add(s);
}
// String (8 bytes in the original, 16 here): enough for File's String readers.
String::String(const char *s) { max_len = 0; buf = NULL; *this = s; }
String::~String() { free(); }
void String::free() { ::free(buf); buf = NULL; }
void String::alloc(int len) { free(); buf = (char *)calloc(len + 1, 1); max_len = len; }
const char *String::c_str() const { return buf ? buf : ""; }
int String::size() const { return buf ? (int)strlen(buf) : 0; }
String &String::operator=(const char *s)
{
    int n = (int)strlen(s);
    alloc(n);
    memcpy(buf, s, n + 1);
    return *this;
}
String &String::append_char(char c)
{
    int n = size();
    char *b = (char *)calloc(n + 2, 1);
    if (buf)
        memcpy(b, buf, n);
    b[n] = c;
    ::free(buf);
    buf = b;
    max_len = n + 1;
    return *this;
}
String String::substr(int, int) const { return String(c_str()); }
String operator+(const String &a, const char *b)
{
    String r(a.c_str());
    for (const char *p = b; *p; p++)
        r.append_char(*p);
    return r;
}
unsigned int Crc32::update(const void *, int) { return 0; }
// The FileTrace hooks: counted.
static unsigned long long ft_opens, ft_closes, ft_write_bytes;
void modern_ft_file_open(int, const char *) { ft_opens++; }
void modern_ft_file_close(int) { ft_closes++; }
void modern_ft_file_write(int, const void *, int len) { ft_write_bytes += len; }
// The packfile: entries of a real file pack.bin (sector * 2048), one stream.
static Packfile pack;
static PackfileEntry pentries[8];
static int npentries;
static FILE *packfp;
static char packpath[512];
void packfile_init() {}
void packfile_release_string_pool() {}
PackfileEntry *packfile_find(const char *name)
{
    const char *p = strrchr(name, '\\');
    p = p ? p + 1 : name;
    for (int i = 0; i < npentries; i++)
        if (!_stricmp(pentries[i].name, p))
            return &pentries[i];
    return NULL;
}
int packfile_fopen(PackfileEntry *e)
{
    if (!packfp)
        packfp = fopen(packpath, "rb");
    return packfp && !fseek(packfp, e->sector * 2048, SEEK_SET);
}
void packfile_fclose(PackfileEntry *) {}
int packfile_fseek(PackfileEntry *e, int off, int origin) { return !fseek(packfp, e->sector * 2048 + off, origin); }
int packfile_fread(void *buf, int size, int n, PackfileEntry *, int) { return (int)fread(buf, size, n, packfp); }
int packfile_fstatus(PackfileEntry *) { return 1; }

// ---- The driver ----------------------------------------------------------------------------------------------------------
static unsigned rng = 1;
static unsigned rnd(unsigned n)
{
    rng = rng * 1103515245u + 12345u;
    return n ? (rng >> 8) % n : 0;
}
static char root[512];
static int pid_a, pid_b, pid_out, pid_dup;
enum { N_EXTRA = 10 };
static unsigned long long extra_rows_diffs[N_EXTRA], extra_rows_cases[N_EXTRA];
static const char *const extra_names[N_EXTRA] = { "file_init(direct)", "file_shutdown(direct)", "file_find_files(direct)",
                                            "read_String_raw(direct)", "read_String(direct)", "hook_open", "hook_close",
                                            "hook_write", "File_get_attributes(direct)",
                                            "file_delete_small_files(direct)" };

static void write_file(const char *rel, const void *data, size_t n)
{
    char p[600];
    snprintf(p, sizeof p, "%s%s", root, rel);
    FILE *fp = fopen(p, "wb");
    if (fp) {
        fwrite(data, 1, n, fp);
        fclose(fp);
    }
}
static const int sizes[] = { 0, 1, 2, 3, 13, 100, 4095, 32767, 32768, 32769, 40000, 65536, 70001 };
enum { NSIZES = sizeof sizes / sizeof sizes[0] };
static void make_tree()
{
    char p[600];
    const char *dirs[] = { "data", "data\\a", "data\\b", "out", "out\\deep" };
    for (const char *d : dirs) {
        snprintf(p, sizeof p, "%s%s", root, d);
        _mkdir(p);
    }
    static unsigned char buf[80000];
    for (int i = 0; i < NSIZES; i++) {
        for (int k = 0; k < sizes[i]; k++)
            buf[k] = (unsigned char)rnd(256);
        // Some NUL bytes and strings with a uint16 length in the first ones.
        if (sizes[i] > 64) {
            buf[0] = 5; buf[1] = 0; memcpy(buf + 2, "hello", 5);
            memcpy(buf + 20, "abc\0def\0", 8);
        }
        snprintf(p, sizeof p, "data\\a\\f%d.dat", i);
        write_file(p, buf, sizes[i]);
    }
    const char *texts[] = { "line one\r\nline two\r\n\r\nline four\n", "no newline at end", "\r\n\r\n\n\nx\n", "",
                            "a\rb\rc\r", "$Weight: 12.5\r\n$Name: items\r\n" };
    for (int i = 0; i < 6; i++) {
        snprintf(p, sizeof p, "data\\b\\t%d.txt", i);
        write_file(p, texts[i], strlen(texts[i]));
    }
    write_file("root0.cfg", "cfg file\r\n", 10);
    write_file("data\\b\\items.tbl", "$Weight: 0.01\r\n$Weight: 9\r\n", 26);
    // The packfile: 4 entries at sectors 1..4, sizes up to 2 KB, and one of 40000 bytes at sector 5.
    static unsigned char pk[2048 * 30];
    for (int k = 0; k < (int)sizeof pk; k++)
        pk[k] = (unsigned char)rnd(256);
    write_file("pack.bin", pk, sizeof pk);
    snprintf(packpath, sizeof packpath, "%spack.bin", root);
    strcpy(pack.name, "test.vpp");
    pack.flags = 0;
    static char names[8][16];
    int psz[] = { 0, 10, 2047, 2048, 40000 };
    for (int i = 0; i < 5; i++) {
        snprintf(names[i], sizeof names[i], "p%d.pak", i);
        pentries[i].name = names[i];
        pentries[i].sector = i + 1 + (i == 4 ? 1 : 0);
        pentries[i].size = psz[i];
        pentries[i].packfile = &pack;
    }
    npentries = 5;
}

static const char *pick_name()
{
    static char n[600];
    switch (rnd(12)) {
    case 0: snprintf(n, sizeof n, "f%u.dat", rnd(NSIZES)); break;
    case 1: snprintf(n, sizeof n, "F%u.DAT", rnd(NSIZES)); break;
    case 2: snprintf(n, sizeof n, "t%u.txt", rnd(6)); break;
    case 3: snprintf(n, sizeof n, "p%u.pak", rnd(6)); break;
    case 4: strcpy(n, "root0.cfg"); break;
    case 5: strcpy(n, "missing.dat"); break;
    case 6: strcpy(n, "noext"); break;
    case 7: snprintf(n, sizeof n, "w%u.sav", rnd(4)); break;
    case 8: strcpy(n, "items.tbl"); break;
    case 9: snprintf(n, sizeof n, "%sdata\\a\\f%u.dat", root, rnd(NSIZES)); break;   // absolute
    case 10: strcpy(n, "x.longext12"); break;
    default: snprintf(n, sizeof n, "data\\a\\f%u.dat", rnd(NSIZES)); break;
    }
    return n;
}
static int pick_id()
{
    switch (rnd(8)) {
    case 0: return 0;
    case 1: return pid_a;
    case 2: return pid_b;
    case 3: return pid_out;
    case 4: return PATH_ANY;
    case 5: return path_root;
    case 6: return 300;   // unregistered
    default: return pid_dup;
    }
}

// file_make_path indexes the table with PATH_ANY (no caller passes it; it crashes the C++ too): not for those.
static int pick_id_no_any()
{
    int id = pick_id();
    return id == PATH_ANY ? pid_b : id;
}

// The files the driver writes: counted for the hook rows.
static unsigned long long expect_opens, expect_closes, written_bytes;

static void free_list(file_find_list *l)
{
    file_find_node *p = l->next;
    while (p != (file_find_node *)l) {
        file_find_node *n = p->next;
        delete p;
        p = n;
    }
}
static bool reject_odd(file_find_node *n) { return (strlen(n->name) & 1) == 0; }

static void direct_find_files()
{
    const char *pats[] = { "*", "*.dat", "*.txt", "f1*", "nothing*" };
    int ids[] = { pid_a, pid_b, 0, pid_out };
    for (int k = 0; k < 6; k++) {
        file_find_list l1, l2;
        int id = ids[rnd(4)];
        const char *pat = pats[rnd(5)];
        int flags = (int)rnd(8);
        void *cb = rnd(3) == 0 ? (void *)reject_odd : NULL;
        cpp_file_find_files(&l1, id, pat, flags, cb);
        rs_vfile_file_find_files(&l2, id, pat, flags, cb);
        extra_rows_cases[2]++;
        file_find_node *a = l1.next, *b = l2.next;
        bool diff = false;
        while (a != (file_find_node *)&l1 && b != (file_find_node *)&l2) {
            if (strcmp(a->name, b->name) || a->attributes != b->attributes || a->time != b->time)
                diff = true;
            a = a->next;
            b = b->next;
        }
        if ((a != (file_find_node *)&l1) != (b != (file_find_node *)&l2))
            diff = true;
        if (diff)
            extra_rows_diffs[2]++;
        free_list(&l1);
        free_list(&l2);
    }
}
// Round 15 (retire_b): the two functions that are public Rust in a --retire vfile build only. The C++ body against the Rust,
// each on its own File: the result, the search's fields, and that the four attribute patterns read as they were set.
static void direct_attributes()
{
    static const DWORD attrs[] = { FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_ARCHIVE,
                                   FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_HIDDEN };
    static const int want[] = { 0, 2, 4, 6, 0 };
    char p[600];
    snprintf(p, sizeof p, "%sout\\attr.bin", root);
    write_file("out\\attr.bin", "x", 1);
    for (int k = 0; k < 9; k++) {
        const char *name = k < 5 ? "attr.bin" : k == 5 ? "p1.pak" : k == 6 ? "missing.bin" : k == 7 ? pick_name() : NULL;
        int id = k < 5 || k == 6 ? pid_out : k == 5 ? 0 : pick_id();
        if (k < 5)
            SetFileAttributesA(p, attrs[k]);
        File a, b;
        memset(a.full_path, 0, sizeof a.full_path);   // the constructor leaves it unwritten; the compare below reads it all
        memset(b.full_path, 0, sizeof b.full_path);
        int ra = ((File_vf_cpp *)&a)->get_attributes(name, id);
        int rb = rs_vfile_File_get_attributes(&b, name, id);
        extra_rows_cases[8]++;
        if (ra != rb || (k < 5 && rb != want[k]) || (k == 5 && rb != 3) || strcmp(a.full_path, b.full_path) ||
            a.path_id != b.path_id || a.found != b.found || a.packentry != b.packentry)
            extra_rows_diffs[8]++;
    }
    SetFileAttributesA(p, FILE_ATTRIBUTE_NORMAL);
    DeleteFileA(p);
}
// The same ten files (0, 9, 10, 11 bytes; a read-only one; one the pattern does not take) and a directory, for each side.
static unsigned small_files_after(bool rust, const char *pat)
{
    static const int len[] = { 0, 1, 9, 10, 11, 4000, 5, 5, 0, 3 };
    static char buf[4000];
    char rel[64], p[600];
    unsigned left = 0;
    snprintf(p, sizeof p, "%sout\\small_dir.cfg", root);
    _mkdir(p);
    for (int i = 0; i < 10; i++) {
        snprintf(rel, sizeof rel, "out\\small%d.%s", i, i == 7 ? "pcx" : "cfg");
        write_file(rel, buf, len[i]);
        snprintf(p, sizeof p, "%s%s", root, rel);
        if (i == 8)
            SetFileAttributesA(p, FILE_ATTRIBUTE_READONLY);
    }
    if (rust)
        rs_vfile_file_delete_small_files(pat, pid_out);
    else
        file_delete_small_files(pat, pid_out);
    for (int i = 0; i < 10; i++) {
        snprintf(p, sizeof p, "%sout\\small%d.%s", root, i, i == 7 ? "pcx" : "cfg");
        if (GetFileAttributesA(p) != INVALID_FILE_ATTRIBUTES) {
            left |= 1u << i;
            SetFileAttributesA(p, FILE_ATTRIBUTE_NORMAL);
            DeleteFileA(p);
        }
    }
    snprintf(p, sizeof p, "%sout\\small_dir.cfg", root);
    if (_rmdir(p) == 0)
        left |= 1u << 10;
    return left;
}
static void direct_delete_small_files()
{
    static const char *const pats[] = { "small*.cfg", "small*.pcx", "nothing*.cfg" };
    static const unsigned want[] = { 1u << 3 | 1u << 4 | 1u << 5 | 1u << 7 | 1u << 10, 0x7ffu & ~(1u << 7), 0x7ffu };
    for (int k = 0; k < 3; k++) {
        unsigned a = small_files_after(false, pats[k]), b = small_files_after(true, pats[k]);
        extra_rows_cases[9]++;
        if (a != b || b != want[k])
            extra_rows_diffs[9]++;
    }
}
static void direct_init()
{
    char p2[600];
    const char *paths[] = { root, NULL, p2 };
    strcpy(p2, root);
    p2[strlen(p2) - 1] = 0;   // without the trailing backslash
    char save[0x100];
    for (int k = 0; k < 3; k++) {
        memcpy(save, install_path, sizeof save);
        cpp_file_init(paths[k], 0);
        char a[0x100];
        memcpy(a, install_path, sizeof a);
        vector3 z = file_zero_vector;
        memcpy(install_path, save, sizeof save);
        file_zero_vector.x = 7.0f;
        rs_vfile_file_init(paths[k], 0);
        extra_rows_cases[0]++;
        if (memcmp(a, install_path, strlen(a) + 1) || z.x != file_zero_vector.x)
            extra_rows_diffs[0]++;
        memcpy(install_path, save, sizeof save);
    }
}
static void direct_strings(File *f1, File *f2)
{
    // Both opened on data\a\f6.dat (4095 bytes) at offset 0: a uint16 length 5 and "hello".
    for (int k = 0; k < 2; k++) {
        String s1(""), s2("");
        if (k == 0) {
            File_vf_cpp::read_String_raw(static_cast<File_vf_cpp *>(f1), &s1);
            rs_vfile_File_read_String_raw(f2, &s2);
        } else {
            int mv = (int)rnd(2);
            static_cast<File_vf_cpp *>(f1)->read_String(&s1, mv, "dflt");
            rs_vfile_File_read_String(f2, &s2, mv, "dflt");
        }
        extra_rows_cases[3 + k]++;
        if (strcmp(s1.c_str(), s2.c_str()) || f1->tell() != f2->tell())
            extra_rows_diffs[3 + k]++;
    }
}

static void close_file(File &f)
{
    if (f.slot < 0)
        return;
    if (!f.packentry)
        expect_closes++;
    if (file_slots[f.slot].mode & FILE_WRITE)
        written_bytes += file_slots[f.slot].num_bytes;
    f.close();
}

static void read_ops(File &f, FileReader &r)
{
    static unsigned char buf[80000];
    vector3 v, dv = { 1, 2, 3 };
    quaternion q, dq(0, 0, 0, 1);
    matrix m, dm;
    dm.make_identity();
    matrix43 m4, dm4;
    memset(&dm4, 0, sizeof dm4);
    char s[300];
    int n = 1 + (int)rnd(12);
    for (int i = 0; i < n && f.slot >= 0; i++) {
        int mv = rnd(10) == 0 ? 1 : 0;
        switch (rnd(35)) {
        case 33: { static char big[0x10001]; f.read_string_buf(big, -1, mv, NULL); f.sync_string_buf(big, -1, mv, NULL); f.read_string(big, -1, mv, NULL); } break;   // the size -1 (s3d.cpp)
        case 0: f.read(buf, (int)rnd(5) == 0 ? 32768 + (int)rnd(40000) : (int)rnd(300), mv, 0); break;
        case 1: f.read_int(mv, -5); break;
        case 2: f.read_float(mv, 2.5f); break;
        case 3: f.read_int16(mv, 7); break;
        case 4: f.read_uint16(mv, 7); break;
        case 5: f.read_int8(mv, 'd'); break;
        case 6: f.read_uint8(mv, 9); break;
        case 7: f.read_bool(mv, true); break;
        case 8: f.read_uint(mv, 11); break;
        case 9: f.read_vector(&v, mv, &dv); break;
        case 10: f.read_quaternion(&q, mv, &dq); break;
        case 11: f.read_matrix(&m, mv, &dm); break;
        case 12: f.read_matrix43(&m4, mv, &dm4); break;
        case 13: f.read_string_buf(s, rnd(2) ? 200 : 4, mv, rnd(2) ? "def" : NULL); break;
        case 14: f.read_string(s, rnd(2) ? 200 : 3, mv, rnd(2) ? "def" : NULL); break;
        case 15: { static char line[80000]; f.read_line(line, 300, mv); } break;   // the size is never used: a line as long as the file
        case 16: f.seek((int)rnd(70000), 0); break;
        case 17: f.seek((int)rnd(200) - 100, 1); break;
        case 18: f.seek(-(int)rnd(100), 2); break;
        case 19: f.tell(); f.eof(); f.error(); f.is_open(); f.get_version(); f.check_flags(1); f.check_version(mv); break;
        case 20: f.set_version((int)rnd(3)); break;
        case 21: { ubyte b = 3; f.sync_uint8(&b, mv, 4); short h = 2; f.sync_int16(&h, mv, 5); ushort u = 1; f.sync_uint16(&u, mv, 6); } break;
        case 22: { int x = 1; f.sync_int(&x, mv, 2); unsigned int y = 3; f.sync_uint(&y, mv, 4); float z = 1; f.sync_float(&z, mv, 2); } break;
        case 23: f.sync_vector(&v, mv, &dv); f.sync_quaternion(&q, mv, &dq); f.sync_matrix(&m, mv, &dm); break;
        case 24: f.sync_string_buf(s, 100, mv, "dd"); f.sync_bytes(buf, (int)rnd(100), mv); break;
        case 25: { vector3 va[5]; file_read_vector_array(&f, va, 5, mv, &dv); file_sync_vector_array(&f, va, 3, mv, &dv); } break;
        case 26: { short ha[6]; file_read_int16_array(&f, ha, 6); file_sync_int16_array(&f, ha, 4); } break;
        case 27: { vector2 pa[3], dp; dp.x = 1; dp.y = 2; file_sync_float_pair_array(&f, pa, 3, mv, &dp); } break;
        case 28: r.attach_file(&f); r.read_int(); r.read_float(); r.read_vector(&v); r.read_quaternion(&q); r.tell(); r.eof(); r.error(); break;
        case 29: r.attach_file(&f); r.read_int16(); r.read_uint16(); r.read_int8(); r.read_uint8(); r.read_string(s, 100); r.read(buf, (int)rnd(100)); r.seek((int)rnd(50), (int)rnd(3)); break;
        case 30: f.get_async_status(); { char pp[300]; int off; f.get_packfile_path(pp, &off, rnd(2) ? 300 : 10); } break;
        case 31: f.size(NULL, PATH_ANY); break;
        case 32: if (rnd(3) == 0) f.set_cipher_key(rnd(2) ? 0x1234567u : 0); break;
        default: f.get_full_path(); break;
        }
    }
}
static void memory_reader_ops()
{
    unsigned char mem[64];
    for (int k = 0; k < 64; k++)
        mem[k] = (unsigned char)rnd(256);
    mem[10] = 0;
    FileReader r;
    r.attach_memory(mem, (int)rnd(65));
    char s[80];
    vector3 v = { 0, 0, 0 };
    quaternion q(0, 0, 0, 0);
    for (int i = 0; i < 20; i++) {
        switch (rnd(14)) {
        case 0: r.read_int(); break;
        case 1: r.read_float(); break;
        case 2: r.read_int16(); break;
        case 3: r.read_uint16(); break;
        case 4: r.read_int8(); break;
        case 5: r.read_uint8(); break;
        case 6: r.read_vector(&v); break;
        case 7: r.read_quaternion(&q); break;
        case 8: r.read_string(s, (int)rnd(20)); break;
        case 9: r.read(s, (int)rnd(30)); break;
        case 10: r.seek((int)rnd(80) - 10, (int)rnd(4)); break;
        case 11: r.tell(); break;
        case 12: r.eof(); r.error(); break;
        default: r.attach_memory(mem, (int)rnd(65)); break;
        }
    }
}
static void write_ops(File &f)
{
    vector3 v = { 1.5f, -2, 3 };
    quaternion q(0.1f, 0.2f, 0.3f, 0.9f);
    matrix m;
    m.make_identity();
    matrix43 m4;
    for (int k = 0; k < 12; k++)
        ((float *)&m4)[k] = (float)k;
    char s[100] = "sync string";
    unsigned char raw[3000];
    for (int k = 0; k < (int)sizeof raw; k++)
        raw[k] = (unsigned char)rnd(256);
    int n = 1 + (int)rnd(14);
    for (int i = 0; i < n; i++) {
        switch (rnd(22)) {
        case 0: f.write_bool(rnd(2) != 0); break;
        case 1: f.write_int8((char)rnd(256)); break;
        case 2: f.write_uint8((ubyte)rnd(256)); break;
        case 3: f.write_int16((short)rnd(65536)); break;
        case 4: f.write_uint16((ushort)rnd(65536)); break;
        case 5: f.write_int((int)rnd(1 << 30) - (1 << 29)); break;
        case 6: f.write_uint(rnd(1 << 30)); break;
        case 7: f.write_float((float)rnd(1000) / 7.0f); break;
        case 8: f.write_vector(&v); break;
        case 9: f.write_quaternion(&q); break;
        case 10: f.write_matrix(&m); break;
        case 11: f.write_matrix43(&m4); break;
        case 12: { bool nul = rnd(3) == 0; char as[16] = "a string"; f.write_string(nul ? NULL : as, nul || rnd(2) ? -1 : 3); } break;
        case 13: { char zs[16] = "zstring"; bool enc = (file_slots[f.slot].flags & 1) != 0; f.write_string_z(rnd(3) || enc ? zs : NULL); } break;   // the cipher writes into the buffer: no literal
        case 14: f.write(raw, (int)rnd(3000)); break;
        case 15: { ubyte b = 3; f.sync_uint8(&b, 0, 4); short h = -2; f.sync_int16(&h, 0, 5); ushort u = 1; f.sync_uint16(&u, 0, 6); } break;
        case 16: { int x = -1; f.sync_int(&x, 0, 2); unsigned int y = 3; f.sync_uint(&y, 0, 4); float z = 1.25f; f.sync_float(&z, 0, 2); } break;
        case 17: f.sync_vector(&v, 0, &v); f.sync_quaternion(&q, 0, &q); f.sync_matrix(&m, 0, &m); break;
        case 18: f.sync_string_buf(s, 100, 0, "dd"); f.sync_bytes(raw, (int)rnd(100), 0); break;
        case 19: { vector3 va[3] = { v, v, v }; file_write_vector_array(&f, va, 3); file_sync_vector_array(&f, va, 2, 0, &v); } break;
        case 20: { short ha[4] = { 1, -2, 3, -4 }; file_write_int16_array(&f, ha, 4); file_sync_int16_array(&f, ha, 4); vector2 pa[2]; pa[0].x = 1; pa[0].y = 2; pa[1] = pa[0]; file_sync_float_pair_array(&f, pa, 2, 0, pa); } break;
        default: if (rnd(4) == 0) f.set_cipher_key(rnd(2) ? 0xabcdefu : 0); break;
        }
    }
}
static void path_ops()
{
    char out[600], tmp[300];
    switch (rnd(16)) {
    case 0: { int id = (int)rnd(3) ? pick_id() : 0; if (id == PATH_ANY || id == 300) id = 0; file_get_full_dir(id, out); } break;
    case 1: file_make_path(pick_id_no_any(), rnd(4) ? pick_name() : NULL, out); break;
    case 2: file_make_cd_path(pick_id_no_any(), rnd(4) ? pick_name() : NULL, out); break;
    case 3: file_path_id_valid((int)rnd(600) - 50); file_path_id_valid(pick_id()); break;
    case 4: strcpy(tmp, pick_name()); file_strip_ext(out, tmp); file_strip_ext(tmp, tmp); break;
    case 5: strcpy(tmp, pick_name()); file_change_ext(out, tmp, rnd(2) ? ".abc" : "x"); file_change_ext(tmp, tmp, ".y"); break;
    case 6: file_get_filename(out, pick_name()); strcpy(tmp, "a\\b\\c.d"); file_get_filename(tmp, tmp); break;
    case 7: file_get_ext(pick_name()); break;
    case 8: file_exists_on_disk(pick_name(), pick_id()); break;
    case 9: rnd(2) ? vfile_raise_access_level() : vfile_lower_access_level(); break;
    case 10: file_set_cd_root(rnd(4) ? root : NULL); break;
    case 11: { int id = file_add_path(rnd(2) ? "data\\a" : "Data/A", rnd(2) ? ".dat .xyz" : ".dat .abcdef .q"); (void)id; } break;
    case 12: { int id = file_add_path("tmp\\path", ".tmp"); if (id > 0 && rnd(2)) file_remove_path(id); } break;
    case 13: file_make_path_dirs(pid_out); snprintf(out, sizeof out, "%sout\\deep\\er", root); file_make_dirs(out); break;
    case 14: { char cwd[300]; _getcwd(cwd, sizeof cwd); snprintf(out, sizeof out, "%sdata", root); file_chdir(out); file_chdir("nonexistent_dir"); file_chdir(cwd); file_chdrive(_getdrive()); } break;
    default: { File f; if (f.find(pick_name(), pick_id()) && f.open_found(FILE_READ) == 0) close_file(f); f.is_absolute_path(pick_name()); f.is_absolute_path(root); f.find_free_slot(); PackfileEntry *e; snprintf(out, sizeof out, "%sroot0.cfg", root); f.find_at(out, &e, rnd(2) != 0); f.find_in_path(pick_name(), pick_id_no_any(), &e, rnd(2) != 0); f.find_in_path("p2.pak", 0, &e, rnd(2) != 0); f.size(pick_name(), pick_id()); } break;
    }
}
static void file_ops()
{
    File f;
    FileReader r;
    int what = (int)rnd(10);
    if (what < 6) {
        int rc = f.open(pick_name(), FILE_READ, pick_id());
        if (rc == 0)
            read_ops(f, r);
        close_file(f);
    } else if (what < 8) {
        char name[32];
        snprintf(name, sizeof name, "w%u.sav", rnd(4));
        int text = rnd(4) == 0;
        int rc;
        if (rnd(3) == 0) {
            f.find(name, pid_out);
            rc = f.open_found(FILE_WRITE | (text ? FILE_TEXT : 0));
        } else
            rc = f.open(name, FILE_WRITE | (text ? FILE_TEXT : 0), rnd(2) ? pid_out : PATH_ANY);
        if (rc == 0) {
            expect_opens++;
            if (text) {
                for (int i = 0; i < 3; i++)
                    { bool nul = rnd(3) == 0; f.write_line(nul ? NULL : "text line", nul || rnd(2) ? -1 : 4); }   // (NULL, len > 0) reads past the "" literal in the C++
            } else
                write_ops(f);
        }
        close_file(f);
        // Read it back.
        if (f.open(name, FILE_READ, pid_out) == 0)
            read_ops(f, r);
        close_file(f);
    } else if (what == 8) {
        char name[32];
        snprintf(name, sizeof name, "w%u.sav", rnd(4));
        File g;
        g.Delete(rnd(2) ? name : NULL, pid_out);
        if (g.open(name, FILE_WRITE, pid_out) == 0) {
            expect_opens++;
            g.write_int(5);
        }
        close_file(g);
        g.make_backup("bak.bin", name, pid_out);
        file_delete("bak.bin", pid_out);
        file_delete("missing.bin", pid_out);
    } else {
        // Two files open at once, a third and a fourth, a fifth fails (no slot).
        File fs[5];
        for (int i = 0; i < 5; i++) {
            char n[32];
            snprintf(n, sizeof n, "f%u.dat", rnd(NSIZES));
            fs[i].open(n, FILE_READ, pid_a);
        }
        read_ops(fs[rnd(4)], r);
        for (int i = 0; i < 5; i++)
            close_file(fs[i]);
    }
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 200;
    rng = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    if (argc < 4) {
        fprintf(stderr, "usage: difftest ROUNDS SEED ROOT\\\n");
        return 2;
    }
    strcpy(root, argv[3]);
    rust_vfile_sample_all = 1;
    // "fault": the planted read fault of the Rust (notes): the comparison must see it in the reads of items.tbl.
    if (argc > 4 && !strcmp(argv[4], "fault"))
        rs_vfile_fault = 1;
    make_tree();
    file_init(root, 0);
    strcpy(root, install_path);   // the short form when the path is long (C310)
    snprintf(packpath, sizeof packpath, "%spack.bin", root);
    file_add_path("", ".cfg .vpp .pak");
    pid_a = file_add_path("data\\a", ".dat");
    pid_b = file_add_path("data/b", ".txt .TBL");
    pid_out = file_add_path("out", ".sav .bin .txt");
    pid_dup = file_add_path("DATA\\A", ".dat .xyz");
    path_root = 0;
    direct_init();
    for (int i = 0; i < rounds; i++) {
        path_ops();
        file_ops();
        if (rnd(4) == 0)
            memory_reader_ops();
        if (rnd(20) == 0)
            direct_find_files();
        if (rnd(10) == 0) {
            File f1, f2;
            if (f1.open("f6.dat", FILE_READ, pid_a) == 0 && f2.open("f6.dat", FILE_READ, pid_a) == 0)
                direct_strings(&f1, &f2);
            close_file(f1);
            close_file(f2);
        }
    }
    for (int i = 0; i < 20; i++)
        direct_attributes();
    direct_delete_small_files();
    // file_shutdown with no file open: the C++ body and the Rust on the same tables.
    {
        static file_path_entry save[FILE_MAX_PATHS], after[FILE_MAX_PATHS];
        char ip[0x100], ip_after[0x100], cd[256], cd_after[256];
        memcpy(save, file_path_table, sizeof save);
        memcpy(ip, install_path, sizeof ip);
        memcpy(cd, cd_root_path, sizeof cd);
        cpp_file_shutdown();
        memcpy(after, file_path_table, sizeof after);
        memcpy(ip_after, install_path, sizeof ip_after);
        memcpy(cd_after, cd_root_path, sizeof cd_after);
        bool inited = file_inited;
        memcpy(file_path_table, save, sizeof save);
        memcpy(install_path, ip, sizeof ip);
        memcpy(cd_root_path, cd, sizeof cd);
        file_inited = true;
        rs_vfile_file_shutdown();
        extra_rows_cases[1]++;
        if (memcmp(after, file_path_table, sizeof after) || ip_after[0] != install_path[0] || cd_after[0] != cd_root_path[0] ||
            inited != file_inited)
            extra_rows_diffs[1]++;
    }
    extra_rows_cases[5] = extra_rows_cases[6] = extra_rows_cases[7] = 1;
    extra_rows_diffs[5] = ft_opens != expect_opens;
    extra_rows_diffs[6] = ft_closes != expect_closes;
    extra_rows_diffs[7] = ft_write_bytes != written_bytes;
    unsigned long long total = 0, cases = 0, uncalled = 0;
    for (int f = 0; f < F_COUNT; f++) {
        unsigned long long c, d, cpp, rs;
        rust_vfile_function_counts(f, &c, &d, &cpp, &rs);
        printf("%-28s %llu cases %llu differences (C++ %llu, Rust %llu)\n", rust_vfile_function_name(f), c, d, cpp, rs);
        total += d;
        cases += c;
        if (!c && !rs)
            uncalled++;
    }
    for (int k = 0; k < N_EXTRA; k++) {
        printf("%-28s %llu cases %llu differences\n", extra_names[k], extra_rows_cases[k], extra_rows_diffs[k]);
        total += extra_rows_diffs[k];
    }
    printf("hooks: opens %llu (expected %llu), closes %llu (expected %llu), write bytes %llu (written %llu)\n", ft_opens,
           expect_opens, ft_closes, expect_closes, ft_write_bytes, written_bytes);
    printf("events:");
    for (int e = 0; e < 6; e++)
        printf(" %llu", rust_vfile_event(e));
    printf("\nTOTAL: %llu differences in %llu compared calls; %llu functions with no case\n", total, cases, uncalled);
    return total ? 1 : 0;
}
