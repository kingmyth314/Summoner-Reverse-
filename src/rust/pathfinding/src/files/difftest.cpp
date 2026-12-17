// The driver of tools/rust-files-difftest.mjs (round 7, module files; src/rust/notes/files.md). Not original code.
//
// Linked with the module's eight units and its glue, all compiled with RUST_FILES and RUST_FILES_CHECK, and with the
// Rust (files.rs alone, rustc): every call below goes through the glue's check mode, which runs the C++ (recording
// its world calls) and then the Rust (replaying them) and counts the differences per function; the report is printed
// at exit (exp_log below) and read by the tool. The stand-ins here replace the other units the module calls: the
// virtual file layer's paths, the parser's ParseString, the allocator's common block, the host registry (a fake in
// memory, never the real one), the screen and the keys. The files are real: the driver writes packfiles, text files and
// marker files into its working folder (the tool's build/files-difftest/work) and reads them through the units.
//
//   files-difftest.exe <cases> <seed>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <direct.h>
#include <ctype.h>
#include <new>
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "modern/modern.h"
#include "engine/rust/files_rust.h"
#include "experimental/experimental.h"
#include "vsdk/os/vstring.h"

// Two never-ported callers in the units name it (os_registry_read_String, build_stamp_get_name_String).
String &String::operator=(const char *) { return *this; }

// ---- Stand-ins -------------------------------------------------------------------------------------------------------

void exp_log(const char *f, ...)
{
    va_list ap;
    va_start(ap, f);
    vprintf(f, ap);
    va_end(ap);
    printf("\n");
    fflush(stdout);
}
void DebugError(const char *file, int line, const char *msg)
{
    printf("DebugError %s:%d %s\n", file, line, msg);
    fflush(stdout);
    exit(3);
}
char install_path[260] = "hdd\\";
char cd_root_path[256] = "cd\\";
int path_models_levels_copy = 7;
char *localize_strings[1000];
gr::Mode gr_string_mode;
static int gr_calls;
void file_get_filename(char *out, const char *path)
{
    const char *p = path, *s = path;
    for (; *p; p++)
        if (*p == '\\' || *p == '/' || *p == ':')
            s = p + 1;
    strcpy(out, s);
}
void file_set_cd_root(const char *path)
{
    if (path)
        strcpy(cd_root_path, path);
}
char *file_get_full_dir(int path_id, char *out)
{
    sprintf(out, "levels%d", path_id % 2);
    return out;
}
int TextFile::ParseString(char *dest, int size, char open_quote, char close_quote)
{
    while (*cursor == ' ' || *cursor == '\t' || *cursor == '\n')
        cursor++;
    if (*cursor != open_quote)
        DebugError("difftest", 1, "a string");
    cursor++;
    int len = 0;
    while (cursor[len] && cursor[len] != close_quote)
        len++;
    if (len >= size)
        DebugError("difftest", 2, "too long");
    memcpy(dest, cursor, len);
    dest[len] = 0;
    cursor += len + 1;
    return len;
}
void *allocate_in_commonblock(int size) { return malloc(size); }
void deallocate_from_commonblock(void *p) { free(p); }
int timer_get(int scale) { return (int)(GetTickCount() * (long long)scale / 1000); }
void os_poll() {}
void timer_wait(int) {}
static int inkey_esc;
int key_inkey() { return inkey_esc ? 1 : 0; }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    *w = (int)strlen(s) * 8;
    *h = 12;
}
int gr_screen_width() { return 1024; }
int gr_screen_height() { return 768; }
void gr_clear() { gr_calls++; }
void gr_flip() { gr_calls++; }
void gr_string(int x, int y, const char *s, int font, gr::Mode mode) { gr_calls++; }
void ui_draw_text_box(int x, int y, int w, int h) { gr_calls++; }

// The host registry: a fake in memory. Keys under HKCU "Software\..." and any key under HKLM open; a path with "bad"
// cannot be created; values per (path, name).
struct fake_key {
    bool used;
    char path[300];
};
static fake_key fkeys[24];
struct fake_val {
    char path[300], name[64];
    DWORD type, len;
    unsigned char data[300];
};
static fake_val fvals[96];
static int nfvals;
static fake_key *fk(HKEY h)
{
    UINT_PTR v = (UINT_PTR)h;
    return v >= 0x7000 && v < 0x7000 + 24 && fkeys[v - 0x7000].used ? &fkeys[v - 0x7000] : NULL;
}
static LONG fake_open(HKEY root, LPCSTR sub, PHKEY out, bool create)
{
    if (!sub || (!create && root == HKEY_CURRENT_USER && _strnicmp(sub, "Software\\", 9)) || root == HKEY_USERS)
        return ERROR_FILE_NOT_FOUND;
    if (create && strstr(sub, "bad"))
        return ERROR_ACCESS_DENIED;
    for (int i = 0; i < 24; i++)
        if (!fkeys[i].used) {
            fkeys[i].used = true;
            _snprintf(fkeys[i].path, 299, "%p:%s", root, sub);
            fkeys[i].path[299] = 0;
            *out = (HKEY)(UINT_PTR)(0x7000 + i);
            return ERROR_SUCCESS;
        }
    return ERROR_NOT_ENOUGH_MEMORY;
}
LONG WINAPI modern_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD, REGSAM, PHKEY out) { return fake_open(h, sub, out, false); }
LONG WINAPI modern_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD, LPSTR, DWORD, REGSAM, LPSECURITY_ATTRIBUTES, PHKEY out, LPDWORD disp)
{
    LONG r = fake_open(h, sub, out, true);
    if (r == ERROR_SUCCESS && disp)
        *disp = REG_OPENED_EXISTING_KEY;
    return r;
}
static fake_val *fv(fake_key *k, LPCSTR name)
{
    for (int i = 0; i < nfvals; i++)
        if (!strcmp(fvals[i].path, k->path) && !_stricmp(fvals[i].name, name ? name : ""))
            return &fvals[i];
    return NULL;
}
LONG WINAPI modern_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD, LPDWORD type, LPBYTE data, LPDWORD cb)
{
    fake_key *k = fk(h);
    if (!k)
        return ERROR_INVALID_HANDLE;
    fake_val *v = fv(k, name);
    if (!v)
        return ERROR_FILE_NOT_FOUND;
    if (type)
        *type = v->type;
    if (data && cb && *cb < v->len) {
        *cb = v->len;
        return ERROR_MORE_DATA;
    }
    if (data)
        memcpy(data, v->data, v->len);
    if (cb)
        *cb = v->len;
    return ERROR_SUCCESS;
}
LONG WINAPI modern_RegSetValueExA(HKEY h, LPCSTR name, DWORD, DWORD type, const BYTE *data, DWORD cb)
{
    fake_key *k = fk(h);
    if (!k)
        return ERROR_INVALID_HANDLE;
    if (cb > 300)
        return ERROR_INVALID_PARAMETER;
    fake_val *v = fv(k, name);
    if (!v) {
        if (nfvals >= 96)
            return ERROR_NOT_ENOUGH_MEMORY;
        v = &fvals[nfvals++];
        strcpy(v->path, k->path);
        _snprintf(v->name, 63, "%s", name ? name : "");
        v->name[63] = 0;
    }
    v->type = type;
    v->len = cb;
    memcpy(v->data, data, cb);
    return ERROR_SUCCESS;
}
LONG WINAPI modern_RegCloseKey(HKEY h)
{
    fake_key *k = fk(h);
    if (!k)
        return ERROR_INVALID_HANDLE;
    k->used = false;
    return ERROR_SUCCESS;
}
LONG WINAPI modern_RegDeleteValueA(HKEY, LPCSTR) { return ERROR_FILE_NOT_FOUND; }
LONG WINAPI modern_RegDeleteKeyA(HKEY, LPCSTR) { return ERROR_FILE_NOT_FOUND; }

// The build stamp's data (the unit's globals).
extern int build_stamp_checksum;
extern long build_stamp_expiry;
extern char build_stamp_name[72];
int build_stamp_check();
void build_stamp_get_name(char *out, int size);

// Command-line parameters, registered by their constructors (cmdline.cpp's C++).
static CmdLineParam p_glide("-glide", "Glide", false);
static CmdLineParam p_level("-level", "a level", true);
static CmdLineParam p_window("-Window", "windowed", false);
static CmdLineParam p_res("-res", "a resolution", true);
static CmdLineParam p_x("-x", "x", false);
static CmdLineParam *params[] = { &p_glide, &p_level, &p_window, &p_res, &p_x };

// ---- The driver --------------------------------------------------------------------------------------------------------

static unsigned long long rng = 88172645463325252ull;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 11);
}
static int rn(int n) { return n > 0 ? (int)(rnd() % (unsigned)n) : 0; }
static void put_file(const char *name, const void *p, size_t n)
{
    FILE *f = fopen(name, "wb");
    if (f) {
        fwrite(p, 1, n, f);
        fclose(f);
    }
}
static void set_file(const char *name, bool present)
{
    if (present)
        put_file(name, "x", 1);
    else
        DeleteFileA(name);
}
static void rand_word(char *out, int maxlen, bool upper_ok)
{
    static const char cs[] = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.-";
    int n = 1 + rn(maxlen);
    for (int i = 0; i < n; i++)
        out[i] = cs[rn(upper_ok ? 64 : 26)];
    out[n] = 0;
}
static void flip_case(char *s)
{
    for (; *s; s++)
        if (rn(3) == 0)
            *s = (char)(isupper((unsigned char)*s) ? tolower((unsigned char)*s) : toupper((unsigned char)*s));
}

// The packfiles: names and contents kept for the queries.
struct pack_info {
    char name[32];
    int kind;
    int n;
    char names[120][60];
    unsigned sizes[120];
};
static pack_info packs[16];
static int npacks;
// Writes a .vpp: kind 0 valid, 1 bad signature, 2 version 0, 3 a short file, 4 no files.
static void write_vpp(const char *dir, const char *name, int kind)
{
    pack_info &pi = packs[npacks++];
    strcpy(pi.name, name);
    pi.kind = kind;
    pi.n = kind == 4 ? 0 : rn(110);
    int dir_sectors = (pi.n + 31) / 32;
    size_t total = 2048 * (1 + dir_sectors);
    for (int i = 0; i < pi.n; i++) {
        char w[40];
        rand_word(w, 20, true);
        static const char *ext[] = { ".tbl", ".TXT", ".s3d", ".wav", "" };
        _snprintf(pi.names[i], 59, "%s%03d%s", w, i, ext[rn(5)]);
        pi.names[i][59] = 0;
        if (rn(20) == 0 && i > 0)
            strcpy(pi.names[i], pi.names[rn(i)]);   // a duplicate name within the pack
        pi.sizes[i] = rn(8) == 0 ? 0 : 1 + rn(6000);
        total += (pi.sizes[i] + 2047) / 2048 * 2048;
    }
    unsigned char *b = (unsigned char *)calloc(1, total);
    unsigned *h = (unsigned *)b;
    h[0] = kind == 1 ? 0x12345678 : PACKFILE_SIGNATURE;
    h[1] = kind == 2 ? 0 : 1 + rn(3);
    h[2] = pi.n;
    h[3] = (unsigned)total;
    for (int i = 0; i < pi.n; i++) {
        memcpy(b + 2048 + i * 64, pi.names[i], strlen(pi.names[i]));
        memcpy(b + 2048 + i * 64 + 60, &pi.sizes[i], 4);
    }
    size_t at = 2048 * (1 + dir_sectors);
    for (int i = 0; i < pi.n; i++) {
        for (unsigned k = 0; k < pi.sizes[i]; k++)
            b[at + k] = (unsigned char)rnd();
        at += (pi.sizes[i] + 2047) / 2048 * 2048;
    }
    char path[300];
    sprintf(path, "%s%s", dir, name);
    put_file(path, b, kind == 3 ? 100 : total);
    if (rn(2) == 0)
        put_file(name, b, kind == 3 ? 100 : total);   // a copy in the current folder (packfile_read_whole_file)
    free(b);
}

static void test_packfiles(int cases)
{
    _mkdir("hdd");
    _mkdir("cd");
    const char *init[] = { "tables.vpp", "summoner.vpp", "chars.vpp", "items.vpp", "effects.vpp", "music.vpp", "sounds.vpp", "cutscene.vpp" };
    const int where[] = { 0, 0, 0, 1, 0, 1, 2, 0 };   // 0 hdd, 1 cd, 2 missing
    const int kind[] = { 0, 0, 0, 0, 1, 2, 0, 3 };
    for (int i = 0; i < 8; i++)
        if (where[i] < 2)
            write_vpp(where[i] ? "cd\\" : "hdd\\", init[i], kind[i]);
    write_vpp("hdd\\", "extra1.vpp", 0);
    write_vpp("cd\\", "extra2.vpp", 0);
    write_vpp("hdd\\", "Extra3.VPP", 4);
    write_vpp("cd\\", "extra4.vpp", 0);
    packfile_init();
    const char *adds[] = { "extra1.vpp", "EXTRA1.vpp", "extra2.vpp", "Extra3.VPP", "extra4.vpp", "nothere.vpp", "tables.vpp",
                           "a_name_that_is_much_longer_than_31_chars.vpp" };
    for (int i = 0; i < 8; i++)
        packfile_add(adds[rn(8)]);

    // the lookup: synthetic entries (static: packfile_find may return them later)
    static PackfileEntry extra[8];
    static char extra_names[8][16];
    for (int i = 0; i < 8; i++) {
        sprintf(extra_names[i], "synth%d.bin", i);
        extra[i].hash = cpp_packfile_hash(extra_names[i]);
        extra[i].name = extra_names[i];
        extra[i].packfile = NULL;
        packfile_lookup_insert(&extra[i]);
    }
    for (int c = 0; c < cases; c++) {
        char q[400], w[64];
        const pack_info &pi = packs[rn(npacks)];
        int what = rn(12);
        if (what < 4 && pi.n) {
            // find by a known name, case changed, maybe under folders
            strcpy(w, pi.names[rn(pi.n)]);
            flip_case(w);
            if (rn(2))
                sprintf(q, "data\\%s\\%s", rn(2) ? "sub" : "x/y", w);
            else
                strcpy(q, w);
            PackfileEntry *e = packfile_find(q);
            if (e && e->packfile) {
                if (packfile_fopen(e)) {
                    packfile_fopen(e);   // open already: 0
                    unsigned char buf[9000];
                    for (int k = rn(6); k >= 0; k--) {
                        if (rn(2))
                            packfile_fseek(e, rn((int)e->size + 10), rn(3) == 0 ? SEEK_CUR : SEEK_SET);
                        int sz = 1 + rn(4), cnt = rn(2000);
                        packfile_fread(buf, sz, cnt, e, 0);
                    }
                    packfile_fstatus(e);
                    packfile_fclose(e);
                    if (!(e->packfile->flags & PACKFILE_ON_CD)) {
                        packfile_fclose(e);                              // closed already (hard drive: no-op)
                        packfile_fread(buf, 1, 10, e, 0);                // not open: 0
                        packfile_fseek(e, 0, SEEK_SET);
                    }
                }
            }
        } else if (what < 6) {
            rand_word(w, 30, true);
            packfile_find(w);
            packfile_hash(w);
            packfile_find_packfile(rn(2) ? w : pi.name);
        } else if (what == 6) {
            int sz = 0, off = 0;
            if (pi.n) {
                strcpy(w, pi.names[rn(pi.n)]);
                flip_case(w);
            } else
                rand_word(w, 10, true);
            char vpp[40];
            strcpy(vpp, pi.name);
            if (rn(2))
                flip_case(vpp);
            // a pack whose header failed keeps num_files with no entries: the original reads NULL there (notes)
            if (pi.kind != 1 && pi.kind != 2)
                packfile_find_in_packfile(rn(5) ? vpp : "none.vpp", w, &sz, &off);
        } else if (what == 7) {
            static char big[600000];
            packfile_read_whole_file(big, rn(4) ? (int)sizeof big : 100, rn(5) ? pi.name : "none.vpp");
        } else if (what == 8) {
            Packfile pf;
            memset(&pf, 0, sizeof pf);
            packfile_header hd;
            hd.signature = rn(4) ? PACKFILE_SIGNATURE : rnd();
            hd.version = rn(3);
            hd.num_files = rn(4) ? rn(50) : -rn(5);
            hd.file_size = (int)rnd();
            packfile_check_header(&pf, &hd);
            PackfileEntry ents[40];
            memset(ents, 0, sizeof ents);
            for (int i = 0; i < 40; i++)
                ents[i].size = rn(5) ? rn(100000) : rnd();
            pf.entries = ents;
            pf.num_files = rn(41);
            packfile_assign_offsets(&pf, rn(1000));
        } else if (what == 9) {
            rand_word(w, 40, true);
            packfile_hash(rn(10) ? w : NULL);
            packfile_fread(NULL, 1, 1, NULL, 0);
            packfile_fopen(NULL);
            packfile_fclose(NULL);
            packfile_fseek(NULL, 0, 0);
        } else if (what == 10 && c % 40 == 0) {
            // a directory sector into a pack of its own (the entries table and the pool grow a little)
            static Packfile spf;
            static int sidx;
            if (packfile_num_entries + 8 < MAX_PACKFILE_FILES) {
                spf.num_files = 8;
                packfile_alloc_directory(&spf);
                unsigned char sector[2048];
                memset(sector, 0, sizeof sector);
                for (int i = 0; i < 8; i++) {
                    char nm[60];
                    rand_word(nm, 40, true);
                    memcpy(sector + i * 64, nm, strlen(nm));
                    unsigned s = rnd();
                    memcpy(sector + i * 64 + 60, &s, 4);
                }
                sidx = 0;
                packfile_read_directory(&spf, sector, 8, &sidx);
            }
        } else {
            packfile_hash(pi.n ? pi.names[rn(pi.n)] : "x");
        }
    }
}

static void test_crc(int cases)
{
    unsigned char buf[600];
    for (int i = 0; i < (int)sizeof buf; i++)
        buf[i] = (unsigned char)rnd();
    Crc32 c;
    if (rn(2))
        c.init_table();
    for (int k = 0; k < cases; k++) {
        if (rn(5) == 0)
            c.init();
        c.update(buf + rn(100), rn(500));
        c.get();
        if (rn(200) == 0)
            c.init_table();
    }
}

static void test_stringpool(int cases)
{
    static char backing[8192];
    for (int round = 0; round < cases / 50 + 1; round++) {
        StringPool *sp;
        StringPool a(backing, 4096 + rn(4096), false);
        StringPool b(1024 + rn(8192));
        sp = rn(2) ? &a : &b;
        char made[64][40];
        int nmade = 0;
        for (int k = 0; k < 50; k++) {
            char w[300];
            int what = rn(10);
            if (sp->GetLength() + 300 >= sp->max_length) {
                if (rn(2))
                    sp->Reset();
                else
                    sp->SetLength((unsigned)rn(sp->GetLength() + 1));
                continue;
            }
            if (what < 3) {
                rand_word(w, 36, true);
                const char *p = sp->Add(w);
                if (p && nmade < 64)
                    strcpy(made[nmade++], w);
            } else if (what < 6) {
                if (nmade && rn(3)) {
                    strcpy(w, made[rn(nmade)]);
                    flip_case(w);
                } else
                    rand_word(w, 36, true);
                sp->AddUnique(w);
            } else if (what < 8) {
                char text[400];
                rand_word(w, 250, true);
                if (nmade && rn(2))
                    strcpy(w, made[rn(nmade)]);
                sprintf(text, "  \"%s\" rest", w);
                alignas(16) unsigned char store[sizeof(TextFile)];
                memset(store, 0, sizeof store);
                TextFile *tf = (TextFile *)store;
                tf->cursor = text;
                if (rn(2))
                    sp->AddQuoted(tf);
                else
                    sp->AddUniqueQuoted(tf);
            } else if (what == 8) {
                sp->Add(NULL);
                sp->AddUnique(NULL);
                sp->SetLength((unsigned)rn(100000) - 50000);
            } else {
                sp->GetLength();
                if (rn(10) == 0) {
                    sp->Reset();
                    nmade = 0;
                }
            }
        }
        if (rn(2)) {
            a.Release();
            a.Release();
        }
        if (rn(3) == 0) {
            b.Release();
            b.Allocate(512 + rn(1000));
        }
        StringPool z;
        z.Init(backing + 4096, 100, false);
        z.Add("x");
    }
}

static void test_cmdline(int cases)
{
    static const char *toks[] = { "-glide", "-GLIDE", "-level", "-Level", "-window", "-res", "-x", "640", "lvl_1", "\"quoted",
                                  "words\"", "\"one\"", "plain", "-res", "800x600", "\t", "a\"b", "" };
    cmdline_init(rn(2) != 0, 0);
    for (int c = 0; c < cases; c++) {
        char line[2048] = "";
        int n = rn(14);
        bool dash_unknown = false;
        for (int i = 0; i < n; i++) {
            const char *t = toks[rn(18)];
            if (rn(12) == 0) {
                t = "-zzz";
                dash_unknown = true;
            }
            strcat(line, t);
            strcat(line, rn(4) ? " " : "\t ");
        }
        cmdline_free();
        bool ck = !dash_unknown && rn(2);
        int what = rn(4);
        if (what == 0) {
            cmdline_parse(line, ck, rn(2) != 0);
        } else if (what == 1) {
            cmdline_split(line, rn(2) != 0);
            if (rn(2))
                cmdline_match_params();
            else if (cmdline_num_args)
                cmdline_take_argument(params[rn(5)], rn(cmdline_num_args));
            if (ck)
                cmdline_check_unknown(line);
        } else {
            cmdline_parse(line, ck, false);
        }
        for (CmdLineParam *p : params) {
            if (p->found() && p->arg && rn(2))
                p->get_arg_int();
            if (rn(3) == 0)
                p->free_arg();
        }
    }
    cmdline_free();
}

static void test_registry(int cases)
{
    static const char *subs[] = { NULL, "", "Sub", "deep\\er\\key", "bad", "HKEY_CURRENT_USER\\Software\\X", "hkey_local_machine\\SYSTEM\\Y",
                                  "HKEY_USERS\\z", "HKEY_CLASSES_ROOT\\.txt", "HKEY_CURRENT_USER\\Software\\Volition\\Summoner" };
    static const char *names[] = { "CmdLineOptions", "Gamma", "Version", "Name", "", "missing", "Multiplayer Char" };
    os_registry_set_app_key("Volition", "Summoner");
    os_registry_write_string(NULL, "CmdLineOptions", "-level testlvl -glide");
    for (int c = 0; c < cases; c++) {
        const char *sub = subs[rn(10)];
        const char *name = names[rn(7)];
        char out[2100];
        char s[400];
        DWORD d = rnd();
        switch (rn(11)) {
        case 0:
            os_registry_set_app_key(rn(4) ? "Volition" : (rn(2) ? NULL : "Other"), rn(4) ? "Summoner" : (rn(2) ? NULL : "App"));
            break;
        case 1:
            rand_word(s, rn(4) ? 30 : 290, true);
            os_registry_write_string(sub, name, s);
            break;
        case 2:
            os_registry_write_dword(sub, name, d);
            break;
        case 3:
            os_registry_read_dword(sub, name, &d, 77);
            break;
        case 4:
            os_registry_read_string(sub, name, out, "default");
            break;
        case 5:
            os_registry_read_string_nodefault(sub, name, out);
            break;
        case 6: {
            unsigned char buf[16];
            os_registry_read(sub, name, buf, rn(17));
            break;
        }
        case 7:
            os_registry_write(sub, name, rn(5), "abcdefgh", rn(9));
            break;
        case 8:
            os_registry_resolve_key(out, sub);
            break;
        case 9: {
            static const char *hk[] = { "HKEY_CLASSES_ROOT", "hkey_current_user", "HKEY_LOCAL_MACHINE", "HKey_Users" };
            os_registry_hkey_from_string(hk[rn(4)]);
            break;
        }
        default:
            os_registry_read_string(NULL, "CmdLineOptions", out, "");
        }
    }
}

static void test_cd(int cases)
{
    _mkdir("levels0");
    _mkdir("levels1");
    static const char *vols[] = { NULL, "SUMMONER_1", "summoner_2", "OTHER" };
    for (int c = 0; c < cases; c++) {
        set_file("setup.exe", rn(2) != 0);
        set_file("levelm.vpp", rn(2) != 0);
        set_file("levels1\\eleh.s3d", rn(2) != 0);
        switch (rn(7)) {
        case 0:
            cd_find_drive(vols[rn(4)]);
            break;
        case 1:
            cd_set_root(rn(40) - 10);
            break;
        case 2:
            cd_select_drive();
            break;
        case 3:
            cd_has_level_data();
            break;
        case 4:
            set_file("levelm.vpp", true);   // CdCheck finds a drive (no message box)
            CdCheck();
            break;
        case 5:
            set_file("levelm.vpp", true);
            cd_prompt_disc2();
            break;
        default:
            path_models_levels_copy = rn(3);
            cd_has_level_data();
        }
    }
    set_file("setup.exe", false);
    set_file("levelm.vpp", false);
}

static void test_build_stamp(int cases)
{
    for (int c = 0; c < cases; c++) {
        int k = rn(4);
        build_stamp_checksum = k == 0 ? 0x01010101 : (int)rnd();
        build_stamp_expiry = rn(3) == 0 ? 0x02020202 : (rn(2) ? 100 : 0x7fffffff);
        if (rn(2))
            rand_word(build_stamp_name, 60, true);
        if (k == 3) {
            // a valid stamp: the checksum the name gives
            int sum = 0;
            for (int i = 0; i < (int)strlen(build_stamp_name); i++) {
                sum += build_stamp_name[i];
                int carry = sum & 1;
                sum >>= 1;
                if (carry)
                    sum |= 0x80000000;
            }
            build_stamp_checksum = sum | 0x80000000;
        }
        build_stamp_check();
        char out[80];
        build_stamp_get_name(out, sizeof out);
    }
}

static void test_linefile(int cases)
{
    for (int c = 0; c < cases; c++) {
        // a text file with line ends of one kind or mixed
        char text[6000];
        int n = 0, style = rn(5);
        int lines = rn(40);
        for (int i = 0; i < lines && n < 5500; i++) {
            char w[120];
            rand_word(w, rn(3) ? 30 : 110, true);
            n += sprintf(text + n, "%s", w);
            int s = style == 4 ? rn(4) : style;
            const char *e = s == 0 ? "\r\n" : s == 1 ? "\n" : s == 2 ? "\r" : "\n\r";
            if (i < lines - 1 || rn(2))
                n += sprintf(text + n, "%s", e);
        }
        put_file("lines.txt", text, n);
        int bufsize = rn(4) ? 64 + rn(4000) : 8 + rn(56);
        LineFile *f = LineFile_open(rn(10) ? "lines.txt" : "nofile.txt", bufsize);
        if (f) {
            char line[300];
            int guard = 0;
            while (guard++ < 200 && f->read_line(line, 2 + rn(rn(4) ? 200 : 20)))
                ;
            if (rn(3) == 0) {
                f->read_line(NULL, 10);
                f->detect_eol();
                f->fill_buffer();
            }
            f->flush();
            if (rn(2))
                f->close();
            delete f;
        }
        LineFile *o = LineFile_create("out.txt", rn(2) != 0, 64 + rn(4000));
        if (o) {
            for (int i = rn(8); i > 0; i--) {
                char s[200];
                static const char *parts[] = { "abc", "\r\n", "\n", "\r", "x y", "\n\r", "\r\r\n", "" };
                s[0] = 0;
                for (int k = rn(6); k > 0; k--)
                    strcat(s, parts[rn(8)]);
                o->write(s);
            }
            o->flush();
            if (rn(2))
                o->open_write("out2.txt", false, 128);
            o->close();
            delete o;
        }
    }
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 2000;
    rng ^= (unsigned long long)(argc > 2 ? atoi(argv[2]) : 1) * 0x9e3779b97f4a7c15ull;
    for (int i = 0; i < 1000; i++)
        localize_strings[i] = (char *)"text";
    rust_files_frame();   // the banner; the report at exit
    printf("test %s at %lu ms\n", "registry", GetTickCount()); fflush(stdout);
    test_registry(cases);
    printf("test %s at %lu ms\n", "cmdline", GetTickCount()); fflush(stdout);
    test_cmdline(cases);
    printf("test %s at %lu ms\n", "crc", GetTickCount()); fflush(stdout);
    test_crc(cases * 4);
    printf("test %s at %lu ms\n", "stringpool", GetTickCount()); fflush(stdout);
    test_stringpool(cases);
    printf("test %s at %lu ms\n", "build_stamp", GetTickCount()); fflush(stdout);
    test_build_stamp(cases / 4 + 10);
    printf("test %s at %lu ms\n", "cd", GetTickCount()); fflush(stdout);
    test_cd(cases / 8 + 10);
    printf("test %s at %lu ms\n", "linefile", GetTickCount()); fflush(stdout);
    test_linefile(cases / 8 + 10);
    printf("test %s at %lu ms\n", "packfiles", GetTickCount()); fflush(stdout);
    test_packfiles(cases * 2);
    packfile_release_string_pool();
    printf("files difftest: done (%d gr calls)\n", gr_calls);
    fflush(stdout);
    return 0;
}
