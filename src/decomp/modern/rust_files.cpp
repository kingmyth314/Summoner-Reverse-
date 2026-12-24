// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module files (file_packfile, linefile,
// crc32, stringpool, cmdline, registry, summoner_cd, build_stamp) for tools/link-build.mjs --rust / --rust-check.
// Empty without RUST_FILES. Not original code. Notes: src/rust/notes/files.md.
//
// The public names of the units' 71 ported functions are defined here (the units' own bodies are cpp_<name>, members
// of the reference classes of engine/rust/files_rust.h for the member functions). --rust: each forwards to the Rust
// export rs_files_<name> (src/rust/pathfinding/src/files.rs).
//
// Check mode (--rust-check), the outermost call only (the depth guard), every function: these functions read files,
// the registry, the OS and the clock, so they cannot simply run twice. The order is C++ first:
//   1. the snapshot of the state the call can write (the units' data, the caller's object);
//   2. the C++ runs with the recorder on: each of its world calls (fopen, fread, the registry, new, printf ...; the
//      units #define them to the files_w_* shims under RUST_FILES_CHECK) is made and recorded with its arguments,
//      its result and the bytes it wrote;
//   3. the C++'s end state is kept, the snapshot written back, the blocks the C++ allocated saved;
//   4. the Rust runs in replay mode: its world calls are not made; each is matched against the next recorded call
//      (kind and arguments) and gets the C++'s result and bytes;
//   5. compared: the results, the snapshot, the bytes written to the caller's buffers ("post ranges", sized after
//      the C++ ran), the contents of the blocks allocated in the call, and that the Rust made the same world calls
//      (none missing, none extra). Then the C++'s state is written back, so the game always goes on with the C++.
// Frees (delete, deallocate_from_commonblock) are not recorded: the Rust's are skipped in replay (notes).
// No function of the module draws a random number. Differences go to experimental.log ("rust files: <name> differs").
#if defined(RUST_FILES) && !defined(RUST_FILES_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <io.h>
#include <time.h>
#include <new>
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/os.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/key.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "modern/modern.h"
#include "engine/rust/files_rust.h"
#define RG_SNAP_BYTES (1536 * 1024)
#define RG_SNAP_RANGES 128
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

static const char *const fn_names[FF_COUNT] = {
    "packfile_init", "packfile_release_string_pool", "packfile_lookup_insert", "packfile_check_header",
    "packfile_read_directory", "packfile_hash", "packfile_assign_offsets", "packfile_alloc_directory", "packfile_load_cd",
    "packfile_load_hdd", "packfile_add", "packfile_find_packfile", "packfile_find", "packfile_fopen", "packfile_fclose",
    "packfile_fseek", "packfile_fread", "packfile_fstatus", "packfile_read_whole_file", "packfile_find_in_packfile",
    "Crc32::init_table", "Crc32::init", "Crc32::update", "Crc32::get",
    "StringPool::Init", "StringPool::Allocate", "StringPool::Reset", "StringPool::Release", "StringPool::GetLength",
    "StringPool::Add", "StringPool::AddUnique", "StringPool::AddQuoted", "StringPool::AddUniqueQuoted",
    "StringPool::SetLength",
    "cmdline_init", "cmdline_free", "cmdline_parse", "cmdline_split", "cmdline_match_params", "cmdline_take_argument",
    "cmdline_check_unknown", "CmdLineParam::free_arg", "CmdLineParam::found", "CmdLineParam::get_arg_int",
    "os_registry_write", "os_registry_resolve_key", "os_registry_hkey_from_string", "os_registry_read",
    "os_registry_set_app_key", "os_registry_read_string_nodefault", "os_registry_read_string",
    "os_registry_write_string", "os_registry_read_dword", "os_registry_write_dword",
    "cd_find_drive", "cd_select_drive", "cd_set_root", "cd_has_level_data", "CdCheck", "cd_prompt_disc2",
    "build_stamp_check", "build_stamp_get_name",
    "LineFile::open_read", "LineFile::open_write", "LineFile::detect_eol", "LineFile::fill_buffer", "LineFile::close",
    "LineFile::read_line", "LineFile::write", "LineFile::flush", "LineFile_open",
};
RG_COUNTERS(FF_COUNT);
RG_MODULE(M, "files", FF_COUNT, fn_names, rs_files_counters, NULL);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_FILES_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report(const char *when)
{
    char extra[160];
    _snprintf(extra, sizeof extra, "; events: name60 %llu, buffer overflow %llu, message overflow %llu",
              rs_files_counters[FE_NAME60], rs_files_counters[FE_OVERFLOW], rs_files_counters[FE_MSG_OVERFLOW]);
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_files_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust files: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_files_level_loaded() {}

#ifdef FILES_PLANT_FAULT
// The acceptance's negative control (notes): the Rust's packfile_fread changes one byte of every .tbl read.
static struct files_plant {
    files_plant() { rs_files_plant_fault = 1; }
} files_plant_on;
#endif

// ---- The recorder ------------------------------------------------------------------------------------------------------

enum { W_OFF, W_REC, W_REPLAY };
enum {
    K_FOPEN = 1, K_FCLOSE, K_FREAD, K_FWRITE, K_FSEEK, K_SETVBUF, K_FFLUSH, K_PRINTF, K_TIMER, K_TIME, K_CMDLINE, K_ATEXIT,
    K_NEW, K_NEWOBJ, K_ALLOC, K_REGOPEN, K_REGCREATE, K_REGQUERY, K_REGSET, K_REGCLOSE, K_GETCWD, K_SETCWD, K_DRIVETYPE,
    K_VOLINFO, K_FINDFIRST, K_FINDCLOSE, K_MSGBOX, K_EXIT, K_POLL, K_WAIT, K_INKEY, K_STRSIZE, K_SCRW, K_SCRH, K_CLEAR,
    K_TEXTBOX, K_STRING, K_FLIP
};
static const char *const k_names[] = { "?", "fopen", "fclose", "fread", "fwrite", "fseek", "setvbuf", "fflush", "printf",
    "timer_get", "time", "GetCommandLineA", "atexit", "new[]", "new LineFile", "allocate_in_commonblock", "RegOpenKeyExA",
    "RegCreateKeyExA", "RegQueryValueExA", "RegSetValueExA", "RegCloseKey", "GetCurrentDirectoryA", "SetCurrentDirectoryA",
    "GetDriveTypeA", "GetVolumeInformationA", "_findfirst", "_findclose", "MessageBoxA", "exit", "os_poll", "timer_wait",
    "key_inkey", "gr_get_string_size", "gr_screen_width", "gr_screen_height", "gr_clear", "ui_draw_text_box", "gr_string",
    "gr_flip" };

struct wrec {
    int kind;
    long long ret;
    size_t off, len;      // the bytes the call wrote (in wblob)
    char args[200];
};
static int wmode;
static wrec *wr;
static int wn, wcap, wpos;
static unsigned char *wblob;
static size_t wblob_len, wblob_cap;
static rg_check *wck;     // the comparison being replayed
static bool wbad;         // one mismatch noted already
static bool w_skip_blocks;

static void w_args(char *out, const char *f, va_list ap)
{
    int n = _vsnprintf(out, sizeof(((wrec *)0)->args) - 1, f, ap);
    if (n < 0)
        n = sizeof(((wrec *)0)->args) - 1;
    out[sizeof(((wrec *)0)->args) - 1] = 0;
}
static wrec *w_add(int kind, long long ret, const char *f, ...)
{
    if (wn == wcap) {
        wcap = wcap ? wcap * 2 : 1024;
        wr = (wrec *)realloc(wr, wcap * sizeof(wrec));
    }
    wrec *r = &wr[wn++];
    r->kind = kind;
    r->ret = ret;
    r->off = wblob_len;
    r->len = 0;
    va_list ap;
    va_start(ap, f);
    w_args(r->args, f, ap);
    va_end(ap);
    return r;
}
static void w_blob(wrec *r, const void *p, size_t n)
{
    if (!p || !n)
        return;
    if (wblob_len + n > wblob_cap) {
        while (wblob_len + n > wblob_cap)
            wblob_cap = wblob_cap ? wblob_cap * 2 : (1 << 20);
        wblob = (unsigned char *)realloc(wblob, wblob_cap);
    }
    memcpy(wblob + wblob_len, p, n);
    wblob_len += n;
    r->len += n;
}
// The next recorded call for the Rust's call of `kind` with these arguments; NULL (and a note) when there is none of
// that kind.
static wrec *w_take(int kind, const char *f, ...)
{
    char a[200];
    va_list ap;
    va_start(ap, f);
    w_args(a, f, ap);
    va_end(ap);
    if (wpos >= wn) {
        if (!wbad && wck)
            rg_note(wck, " world: extra %s(%s);", k_names[kind], a);
        wbad = true;
        // A Rust that left the C++'s path can loop on replayed world calls (CdCheck's and cd_prompt_disc2's drive
        // loops): after a million extra calls the check ends the process rather than hang.
        static unsigned long long extra;
        if (++extra > 1000000) {
            exp_log("rust files: %s differs: the Rust made a million world calls the C++ did not; stopping", fn_names[wck ? wck->f : 0]);
            exit(4);
        }
        return NULL;
    }
    wrec *r = &wr[wpos++];
    if (r->kind != kind || strcmp(r->args, a)) {
        if (!wbad && wck)
            rg_note(wck, " world #%d: rs %s(%.60s) cpp %s(%.60s);", wpos - 1, k_names[kind], a, k_names[r->kind], r->args);
        wbad = true;
        if (r->kind != kind)
            return NULL;
    }
    return r;
}
static void w_out(const wrec *r, void *dst, size_t off, size_t n)
{
    if (dst && off + n <= r->len)
        memcpy(dst, wblob + r->off + off, n);
}

// Post ranges: bytes the call writes to the caller's memory, sized after the C++ ran.
struct post_range {
    const char *name;
    void *p;
    size_t n, off;
};
static post_range posts[16];
static int nposts;
static unsigned char *post_buf;
static size_t post_len, post_cap;
static void post_add(const char *name, void *p, size_t n)
{
    if (!p || !n || nposts >= 16)
        return;
    if (post_len + n > post_cap) {
        while (post_len + n > post_cap)
            post_cap = post_cap ? post_cap * 2 : 65536;
        post_buf = (unsigned char *)realloc(post_buf, post_cap);
    }
    posts[nposts] = { name, p, n, post_len };
    memcpy(post_buf + post_len, p, n);
    post_len += n;
    nposts++;
}

static void w_begin()
{
    wn = wpos = 0;
    wblob_len = 0;
    nposts = 0;
    post_len = 0;
    wbad = false;
    w_skip_blocks = false;
    wmode = W_REC;
}
// After the C++: the blocks it allocated are saved as post ranges (their C++ contents), then replay.
static void w_mid()
{
    if (!w_skip_blocks)
        for (int i = 0; i < wn; i++)
            if ((wr[i].kind == K_NEW || wr[i].kind == K_NEWOBJ || wr[i].kind == K_ALLOC) && wr[i].ret)
                post_add(k_names[wr[i].kind], (void *)(intptr_t)wr[i].ret, (size_t)atoll(wr[i].args));
    wmode = W_REPLAY;
}
// After the Rust: the calls left over, the post ranges compared and the C++'s bytes written back.
static void w_end(rg_check *k)
{
    if (wpos < wn && !wbad)
        rg_note(k, " world: missing %s(%.60s) (%d of %d made);", k_names[wr[wpos].kind], wr[wpos].args, wpos, wn);
    for (int i = 0; i < nposts; i++) {
        const post_range &g = posts[i];
        const unsigned char *a = post_buf + g.off, *b = (const unsigned char *)g.p;
        if (memcmp(a, b, g.n)) {
            size_t o = 0;
            while (o < g.n && a[o] == b[o])
                o++;
            rg_note(k, " %s +0x%zx rs %02x cpp %02x;", g.name, o, b[o], a[o]);
            memcpy(g.p, a, g.n);
        }
    }
    wmode = W_OFF;
    wck = NULL;
}

// ---- The world calls ---------------------------------------------------------------------------------------------------

static unsigned long long fnv(const void *p, size_t n)
{
    unsigned long long h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
#define S(x) ((x) ? (const char *)(x) : "(null)")
#define REPLAY(kind, ...) wrec *r = w_take(kind, __VA_ARGS__)

extern "C" {
FILE *files_w_fopen(const char *path, const char *mode)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FOPEN, "%s|%s", S(path), S(mode));
        return r ? (FILE *)(intptr_t)r->ret : NULL;
    }
    FILE *f = fopen(path, mode);
    if (wmode == W_REC)
        w_add(K_FOPEN, (intptr_t)f, "%s|%s", S(path), S(mode));
    return f;
}
int files_w_fclose(FILE *fp)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FCLOSE, "%p", fp);
        return r ? (int)r->ret : 0;
    }
    int v = fclose(fp);
    if (wmode == W_REC)
        w_add(K_FCLOSE, v, "%p", fp);
    return v;
}
size_t files_w_fread(void *buf, size_t size, size_t count, FILE *fp)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FREAD, "%zu|%zu|%p", size, count, fp);
        if (!r)
            return 0;
        w_out(r, buf, 0, r->len);
        return (size_t)r->ret;
    }
    long p0 = wmode == W_REC ? ftell(fp) : -1;
    size_t n = fread(buf, size, count, fp);
    if (wmode == W_REC) {
        wrec *r = w_add(K_FREAD, (long long)n, "%zu|%zu|%p", size, count, fp);
        // a short read writes a partial item too: the bytes written are what the position moved (binary streams)
        size_t got = n * size;
        long p1 = p0 >= 0 ? ftell(fp) : -1;
        if (p0 >= 0 && p1 > p0 && (size_t)(p1 - p0) > got && (size_t)(p1 - p0) <= size * count)
            got = (size_t)(p1 - p0);
        w_blob(r, buf, got);
    }
    return n;
}
size_t files_w_fwrite(const void *buf, size_t size, size_t count, FILE *fp)
{
    unsigned long long h = wmode ? fnv(buf, size * count) : 0;
    if (wmode == W_REPLAY) {
        REPLAY(K_FWRITE, "%zu|%zu|%p|%016llx", size, count, fp, h);
        return r ? (size_t)r->ret : 0;
    }
    size_t n = fwrite(buf, size, count, fp);
    if (wmode == W_REC)
        w_add(K_FWRITE, (long long)n, "%zu|%zu|%p|%016llx", size, count, fp, h);
    return n;
}
int files_w_fseek(FILE *fp, long offset, int origin)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FSEEK, "%p|%ld|%d", fp, offset, origin);
        return r ? (int)r->ret : -1;
    }
    int v = fseek(fp, offset, origin);
    if (wmode == W_REC)
        w_add(K_FSEEK, v, "%p|%ld|%d", fp, offset, origin);
    return v;
}
int files_w_setvbuf(FILE *fp, char *buf, int mode, size_t size)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_SETVBUF, "%p|%p|%d|%zu", fp, buf, mode, size);
        return r ? (int)r->ret : 0;
    }
    int v = setvbuf(fp, buf, mode, size);
    if (wmode == W_REC)
        w_add(K_SETVBUF, v, "%p|%p|%d|%zu", fp, buf, mode, size);
    return v;
}
int files_w_fflush(FILE *fp)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FFLUSH, "%p", fp);
        return r ? (int)r->ret : 0;
    }
    int v = fflush(fp);
    if (wmode == W_REC)
        w_add(K_FFLUSH, v, "%p", fp);
    return v;
}
int files_w_printf(const char *f, ...)
{
    char text[1024];
    va_list ap;
    va_start(ap, f);
    int n = _vsnprintf(text, sizeof text - 1, f, ap);
    va_end(ap);
    text[sizeof text - 1] = 0;
    if (wmode == W_REPLAY) {
        REPLAY(K_PRINTF, "%.190s", text);
        return r ? (int)r->ret : n;
    }
    int v = printf("%s", text);
    if (wmode == W_REC)
        w_add(K_PRINTF, v, "%.190s", text);
    return v;
}
#ifndef RUST_FILES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int files_w_timer_get(int scale)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_TIMER, "%d", scale);
        return r ? (int)r->ret : 0;
    }
    int v = timer_get(scale);
    if (wmode == W_REC)
        w_add(K_TIMER, v, "%d", scale);
    return v;
}
#endif
time_t files_w_time(time_t *t)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_TIME, "%d", t != NULL);
        time_t v = r ? (time_t)r->ret : 0;
        if (t)
            *t = v;
        return v;
    }
    time_t v = time(t);
    if (wmode == W_REC)
        w_add(K_TIME, (long long)v, "%d", t != NULL);
    return v;
}
char *files_w_GetCommandLineA()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_CMDLINE, "");
        return r ? (char *)(intptr_t)r->ret : (char *)"";
    }
    char *v = GetCommandLineA();
    if (wmode == W_REC)
        w_add(K_CMDLINE, (intptr_t)v, "");
    return v;
}
int files_w_atexit(void (*fn)())
{
    if (wmode == W_REPLAY) {
        REPLAY(K_ATEXIT, "");
        return r ? (int)r->ret : 0;
    }
    int v = atexit(fn);
    if (wmode == W_REC)
        w_add(K_ATEXIT, v, "");
    return v;
}
void *files_w_new_chars(size_t n)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_NEW, "%zu", n);
        // a Rust off the C++'s path gets a real block (leaked), so the check reports a difference instead of a crash
        return r ? (void *)(intptr_t)r->ret : new char[n];
    }
    return new char[n];
}
void files_w_delete_chars(void *p, int array_form)
{
    if (wmode == W_REPLAY)
        return;   // the C++ freed its block already (frees are not compared)
    if (array_form)
        delete[] (char *)p;
    else
        delete (char *)p;
}
LineFile *files_w_linefile_new()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_NEWOBJ, "%zu", sizeof(LineFile));
        // the C++'s block, constructed again for the Rust (the C++ left its own end state in it); when the C++ freed
        // it again (LineFile_open failed), a scratch object instead, so nothing writes to the freed block
        static LineFile scratch;
        if (r && r->ret && w_skip_blocks)
            return new (&scratch) LineFile;
        return r && r->ret ? new ((void *)(intptr_t)r->ret) LineFile : NULL;
    }
    return new LineFile;
}
void files_w_linefile_delete(LineFile *f)
{
    if (wmode == W_REPLAY)
        return;
    delete f;
}
#ifndef RUST_FILES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *files_w_allocate_in_commonblock(int size)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_ALLOC, "%d", size);
        return r ? (void *)(intptr_t)r->ret : NULL;
    }
    void *v = allocate_in_commonblock(size);
    if (wmode == W_REC)
        w_add(K_ALLOC, (intptr_t)v, "%d", size);
    return v;
}
void files_w_deallocate_from_commonblock(void *p)
{
    if (wmode == W_REPLAY)
        return;
    deallocate_from_commonblock(p);
}
#endif

LONG files_w_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_REGOPEN, "%p|%s|%lu|%lx", h, S(sub), opt, (unsigned long)sam);
        if (!r)
            return ERROR_FILE_NOT_FOUND;
        w_out(r, out, 0, sizeof(HKEY));
        return (LONG)r->ret;
    }
    LONG v = modern_RegOpenKeyExA(h, sub, opt, sam, out);
    if (wmode == W_REC) {
        wrec *r = w_add(K_REGOPEN, v, "%p|%s|%lu|%lx", h, S(sub), opt, (unsigned long)sam);
        w_blob(r, out, sizeof(HKEY));
    }
    return v;
}
LONG files_w_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                             PHKEY out, LPDWORD disp)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_REGCREATE, "%p|%s|%lu|%s|%lu|%lx|%d|%d", h, S(sub), res, S(cls), opt, (unsigned long)sam, sa != NULL, disp != NULL);
        if (!r)
            return ERROR_FILE_NOT_FOUND;
        w_out(r, out, 0, sizeof(HKEY));
        w_out(r, disp, sizeof(HKEY), sizeof(DWORD));
        return (LONG)r->ret;
    }
    LONG v = modern_RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp);
    if (wmode == W_REC) {
        wrec *r = w_add(K_REGCREATE, v, "%p|%s|%lu|%s|%lu|%lx|%d|%d", h, S(sub), res, S(cls), opt, (unsigned long)sam, sa != NULL,
                        disp != NULL);
        HKEY o = out ? *out : NULL;
        DWORD d = disp ? *disp : 0;
        w_blob(r, &o, sizeof o);
        w_blob(r, &d, sizeof d);
    }
    return v;
}
LONG files_w_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb)
{
    DWORD cap = cb ? *cb : 0;
    if (wmode == W_REPLAY) {
        REPLAY(K_REGQUERY, "%p|%s|%d|%d|%d|%lu", h, S(name), reserved != NULL, type != NULL, data != NULL, cap);
        if (!r)
            return ERROR_FILE_NOT_FOUND;
        DWORD t = 0, c = 0;
        w_out(r, &t, 0, 4);
        w_out(r, &c, 4, 4);
        if (type)
            *type = t;
        if (cb)
            *cb = c;
        if (data && r->len > 8)
            w_out(r, data, 8, r->len - 8);
        return (LONG)r->ret;
    }
    LONG v = modern_RegQueryValueExA(h, name, reserved, type, data, cb);
    if (wmode == W_REC) {
        wrec *r = w_add(K_REGQUERY, v, "%p|%s|%d|%d|%d|%lu", h, S(name), reserved != NULL, type != NULL, data != NULL, cap);
        DWORD t = type ? *type : 0, c = cb ? *cb : 0;
        w_blob(r, &t, 4);
        w_blob(r, &c, 4);
        // the bytes the call can have written: up to the caller's size
        if (data && v == ERROR_SUCCESS)
            w_blob(r, data, c < cap ? c : cap);
    }
    return v;
}
LONG files_w_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb)
{
    unsigned long long d = data ? fnv(data, cb) : 0;
    if (wmode == W_REPLAY) {
        REPLAY(K_REGSET, "%p|%s|%lu|%lu|%lu|%016llx", h, S(name), reserved, type, cb, d);
        return r ? (LONG)r->ret : ERROR_FILE_NOT_FOUND;
    }
    LONG v = modern_RegSetValueExA(h, name, reserved, type, data, cb);
    if (wmode == W_REC)
        w_add(K_REGSET, v, "%p|%s|%lu|%lu|%lu|%016llx", h, S(name), reserved, type, cb, d);
    return v;
}
LONG files_w_RegCloseKey(HKEY h)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_REGCLOSE, "%p", h);
        return r ? (LONG)r->ret : 0;
    }
    LONG v = modern_RegCloseKey(h);
    if (wmode == W_REC)
        w_add(K_REGCLOSE, v, "%p", h);
    return v;
}

DWORD files_w_GetCurrentDirectoryA(DWORD n, LPSTR buf)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_GETCWD, "%lu", n);
        if (!r)
            return 0;
        w_out(r, buf, 0, r->len);
        return (DWORD)r->ret;
    }
    DWORD v = GetCurrentDirectoryA(n, buf);
    if (wmode == W_REC) {
        wrec *r = w_add(K_GETCWD, v, "%lu", n);
        if (v && v < n)
            w_blob(r, buf, v + 1);
    }
    return v;
}
BOOL files_w_SetCurrentDirectoryA(LPCSTR path)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_SETCWD, "%.180s", S(path));
        return r ? (BOOL)r->ret : FALSE;
    }
    BOOL v = SetCurrentDirectoryA(path);
    if (wmode == W_REC)
        w_add(K_SETCWD, v, "%.180s", S(path));
    return v;
}
UINT files_w_GetDriveTypeA(LPCSTR root)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_DRIVETYPE, "%s", S(root));
        return r ? (UINT)r->ret : 0;
    }
    UINT v = GetDriveTypeA(root);
    if (wmode == W_REC)
        w_add(K_DRIVETYPE, v, "%s", S(root));
    return v;
}
BOOL files_w_GetVolumeInformationA(LPCSTR root, LPSTR label, DWORD n, LPDWORD serial, LPDWORD maxlen, LPDWORD flags, LPSTR fs,
                                   DWORD fsn)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_VOLINFO, "%s|%lu|%d%d%d%d|%lu", S(root), n, serial != NULL, maxlen != NULL, flags != NULL, fs != NULL, fsn);
        if (!r)
            return FALSE;
        w_out(r, label, 0, r->len);
        return (BOOL)r->ret;
    }
    BOOL v = GetVolumeInformationA(root, label, n, serial, maxlen, flags, fs, fsn);
    if (wmode == W_REC) {
        wrec *r = w_add(K_VOLINFO, v, "%s|%lu|%d%d%d%d|%lu", S(root), n, serial != NULL, maxlen != NULL, flags != NULL, fs != NULL,
                        fsn);
        if (v && label)
            w_blob(r, label, strnlen(label, n) + (strnlen(label, n) < n));
    }
    return v;
}
intptr_t files_w_findfirst(const char *path, void *fd)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FINDFIRST, "%.180s", S(path));
        return r ? (intptr_t)r->ret : -1;
    }
    intptr_t v = _findfirst(path, (struct _finddata_t *)fd);
    if (wmode == W_REC)
        w_add(K_FINDFIRST, v, "%.180s", S(path));
    return v;
}
int files_w_findclose(intptr_t h)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FINDCLOSE, "%lld", (long long)h);
        return r ? (int)r->ret : -1;
    }
    int v = _findclose(h);
    if (wmode == W_REC)
        w_add(K_FINDCLOSE, v, "%lld", (long long)h);
    return v;
}
int files_w_MessageBoxA(HWND w, LPCSTR text, LPCSTR caption, UINT type)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_MSGBOX, "%p|%.90s|%.60s|%x", w, S(text), S(caption), type);
        return r ? (int)r->ret : IDCANCEL;
    }
    int v = MessageBoxA(w, text, caption, type);
    if (wmode == W_REC)
        w_add(K_MSGBOX, v, "%p|%.90s|%.60s|%x", w, S(text), S(caption), type);
    return v;
}
void files_w_exit(int code)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_EXIT, "%d", code);
        (void)r;
        return;
    }
    exit(code);
}
#ifndef RUST_FILES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void files_w_os_poll()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_POLL, "");
        (void)r;
        return;
    }
    os_poll();
    if (wmode == W_REC)
        w_add(K_POLL, 0, "");
}
void files_w_timer_wait(int ms)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_WAIT, "%d", ms);
        (void)r;
        return;
    }
    timer_wait(ms);
    if (wmode == W_REC)
        w_add(K_WAIT, 0, "%d", ms);
}
int files_w_key_inkey()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_INKEY, "");
        return r ? (int)r->ret : 0;
    }
    int v = key_inkey();
    if (wmode == W_REC)
        w_add(K_INKEY, v, "");
    return v;
}
void files_w_gr_get_string_size(int *w, int *h, const char *text, int len, int font)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_STRSIZE, "%.150s|%d|%d", S(text), len, font);
        if (r) {
            w_out(r, w, 0, 4);
            w_out(r, h, 4, 4);
        }
        return;
    }
    gr_get_string_size(w, h, text, len, font);
    if (wmode == W_REC) {
        wrec *r = w_add(K_STRSIZE, 0, "%.150s|%d|%d", S(text), len, font);
        w_blob(r, w, 4);
        w_blob(r, h, 4);
    }
}
int files_w_gr_screen_width()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_SCRW, "");
        return r ? (int)r->ret : 0;
    }
    int v = gr_screen_width();
    if (wmode == W_REC)
        w_add(K_SCRW, v, "");
    return v;
}
int files_w_gr_screen_height()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_SCRH, "");
        return r ? (int)r->ret : 0;
    }
    int v = gr_screen_height();
    if (wmode == W_REC)
        w_add(K_SCRH, v, "");
    return v;
}
void files_w_gr_clear()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_CLEAR, "");
        (void)r;
        return;
    }
    gr_clear();
    if (wmode == W_REC)
        w_add(K_CLEAR, 0, "");
}
void files_w_ui_draw_text_box(int x, int y, int w, int h)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_TEXTBOX, "%d|%d|%d|%d", x, y, w, h);
        (void)r;
        return;
    }
    ui_draw_text_box(x, y, w, h);
    if (wmode == W_REC)
        w_add(K_TEXTBOX, 0, "%d|%d|%d|%d", x, y, w, h);
}
#endif
void files_w_gr_string(int x, int y, const char *text, int len)
{
    if (wmode == W_REPLAY) {
        REPLAY(K_STRING, "%d|%d|%.150s|%d", x, y, S(text), len);
        (void)r;
        return;
    }
    gr_string(x, y, text, len, gr_string_mode);
    if (wmode == W_REC)
        w_add(K_STRING, 0, "%d|%d|%.150s|%d", x, y, S(text), len);
}
#ifndef RUST_FILES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void files_w_gr_flip()
{
    if (wmode == W_REPLAY) {
        REPLAY(K_FLIP, "");
        (void)r;
        return;
    }
    gr_flip();
    if (wmode == W_REC)
        w_add(K_FLIP, 0, "");
}
void files_w_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
#endif

// ---- Calls into other units --------------------------------------------------------------------------------------------

#ifndef RUST_FILES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void files_cb_file_get_filename(char *out, const char *path) { file_get_filename(out, path); }
void files_cb_file_set_cd_root(const char *path) { file_set_cd_root(path); }
char *files_cb_file_get_full_dir(int path_id, char *out) { return file_get_full_dir(path_id, out); }
int files_cb_parse_string(TextFile *tf, char *dest, int size, char open_quote, char close_quote)
{
    return tf->ParseString(dest, size, open_quote, close_quote);
}
#endif
const char *files_cb_xstr(int id) { return localize_strings[id]; }
const char *files_cb_install_path() { return install_path; }
const char *files_cb_cd_root_path() { return cd_root_path; }
int files_cb_path_models_levels_copy() { return path_models_levels_copy; }
void files_cb_cmdline_free_public() { cmdline_free(); }
} // extern "C"

// The units' `new` in --rust-check.
const files_rec_tag_t files_rec_tag = { 0 };
void *operator new(size_t n, const files_rec_tag_t &)
{
    void *p = ::operator new(n);
    if (wmode == W_REC)
        w_add(K_NEWOBJ, (intptr_t)p, "%zu", n);
    return p;
}
void *operator new[](size_t n, const files_rec_tag_t &)
{
    void *p = ::operator new[](n);
    if (wmode == W_REC)
        w_add(K_NEW, (intptr_t)p, "%zu", n);
    return p;
}

// ---- The comparison ----------------------------------------------------------------------------------------------------

#ifdef RUST_FILES_CHECK
static rg_snapshot snap;

static inline void ck(rg_check *k, long long r, long long v) { rg_ck_i(k, "result", r, v); }
static inline void ck(rg_check *k, const void *r, const void *v) { rg_ck_p(k, "result", r, v); }

// One outermost comparison, C++ first (the file comment). `snapf` lists the ranges; `post(v)` adds the post ranges
// once the C++ result is known.
template <class R, class SN, class C, class X, class P>
static R run_check(int f, SN snapf, C cpp, X rs, P post)
{
    if (rg_nested(&M, f))
        return cpp();
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    snapf();
    rg_snap_save(&snap);
    w_begin();
    M.cpp[f]++;
    R v = cpp();
    post(v);
    w_mid();
    rg_snap_mid(&snap);
    wck = &k;
    R r = rs();
    w_end(&k);
    ck(&k, r, v);
    rg_snap_compare(&snap, &k, false);
    rg_snap_copy_in(&snap, snap.first);   // the game goes on with the C++'s state
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}
#define NOPOST [&](...) {}
#define CHECKED(R, F, SNAP, CPP, RS, POST) return run_check<R>(F, [&] { SNAP; }, [&]() -> R { return CPP; }, [&]() -> R { return RS; }, POST)
#define VCHECKED(F, SNAP, CPP, RS, POST) run_check<int>(F, [&] { SNAP; }, [&]() -> int { CPP; return 0; }, [&]() -> int { RS; return 0; }, POST)
#else
#define CHECKED(R, F, SNAP, CPP, RS, POST) return RS
#define VCHECKED(F, SNAP, CPP, RS, POST) RS
#endif

#define SNAP(name, p, n) rg_snap_add(&snap, name, (void *)(p), (size_t)(n))
#define SNAPV(v) RG_SNAP_VAR(&snap, v)

// The packfile layer's whole state (packfile_init, packfile_add, the loads).
#define SNAP_PACKFILES()                                                                                                 \
    do {                                                                                                                 \
        SNAPV(Packfile_lookup);                                                                                          \
        SNAPV(packfile_entries);                                                                                         \
        SNAPV(Packfiles);                                                                                                \
        SNAPV(packfile_num_entries);                                                                                     \
        SNAPV(Num_packfiles);                                                                                            \
        SNAPV(packfile_initialized);                                                                                     \
        SNAPV(packfile_string_pool);                                                                                     \
        if (packfile_string_pool.pool && packfile_string_pool.max_length > 0)                                            \
            SNAP("pool bytes", packfile_string_pool.pool, packfile_string_pool.max_length);                              \
    } while (0)
// A pool's object and the bytes an Add of up to `n` bytes can write.
static void snap_pool_add(StringPool *sp, size_t n)
{
#ifdef RUST_FILES_CHECK
    rg_snap_add(&snap, "pool", sp, sizeof *sp);
    if (sp->pool && sp->max_length > sp->length && sp->length >= 0) {
        size_t room = (size_t)(sp->max_length - sp->length);
        rg_snap_add(&snap, "pool bytes", sp->pool + sp->length, n < room ? n : room);
    }
#endif
}
#define SNAP_CMDLINE()                                                                                                   \
    do {                                                                                                                 \
        SNAPV(cmdline_args);                                                                                             \
        SNAPV(cmdline_num_args);                                                                                         \
        for (CmdLineParam *p_ = files_cmdline_head->next; p_ && p_ != files_cmdline_head; p_ = p_->next)                  \
            SNAP("param", p_, sizeof(CmdLineParam));                                                                     \
    } while (0)
static inline size_t slen(const char *s) { return s ? strlen(s) + 1 : 0; }

// ---- file_packfile.cpp -------------------------------------------------------------------------------------------------

void packfile_init()
{
    VCHECKED(FF_PACKFILE_INIT, SNAP_PACKFILES(), cpp_packfile_init(), rs_files_packfile_init(), NOPOST);
}
void packfile_release_string_pool()
{
    VCHECKED(FF_PACKFILE_RELEASE_STRING_POOL, SNAPV(packfile_string_pool), cpp_packfile_release_string_pool(),
             rs_files_packfile_release_string_pool(), NOPOST);
}
void packfile_lookup_insert(PackfileEntry *entry)
{
    VCHECKED(FF_PACKFILE_LOOKUP_INSERT, SNAPV(Packfile_lookup), cpp_packfile_lookup_insert(entry), rs_files_packfile_lookup_insert(entry),
             NOPOST);
}
int packfile_check_header(Packfile *pf, packfile_header *header)
{
    CHECKED(int, FF_PACKFILE_CHECK_HEADER, SNAP("pf", pf, sizeof *pf), cpp_packfile_check_header(pf, header),
            rs_files_packfile_check_header(pf, header), NOPOST);
}
int packfile_read_directory(Packfile *pf, ubyte *sector, int num, int *index)
{
    CHECKED(int, FF_PACKFILE_READ_DIRECTORY,
            SNAP("pf", pf, sizeof *pf); SNAP("index", index, sizeof *index);
            if (num > 0) SNAP("entries", pf->entries + *index, sizeof(PackfileEntry) * num); SNAPV(Packfile_lookup);
            snap_pool_add(&packfile_string_pool, (size_t)num * 61),
            cpp_packfile_read_directory(pf, sector, num, index), rs_files_packfile_read_directory(pf, sector, num, index), NOPOST);
}
int packfile_hash(const char *name)
{
    CHECKED(int, FF_PACKFILE_HASH, (void)0, cpp_packfile_hash(name), rs_files_packfile_hash(name), NOPOST);
}
void packfile_assign_offsets(Packfile *pf, int first_sector)
{
    VCHECKED(FF_PACKFILE_ASSIGN_OFFSETS, if (pf->num_files > 0) SNAP("entries", pf->entries, sizeof(PackfileEntry) * pf->num_files),
             cpp_packfile_assign_offsets(pf, first_sector), rs_files_packfile_assign_offsets(pf, first_sector), NOPOST);
}
int packfile_alloc_directory(Packfile *pf)
{
    CHECKED(int, FF_PACKFILE_ALLOC_DIRECTORY, SNAP("pf", pf, sizeof *pf); SNAPV(packfile_num_entries),
            cpp_packfile_alloc_directory(pf), rs_files_packfile_alloc_directory(pf), NOPOST);
}
int packfile_load_cd(Packfile *pf)
{
    CHECKED(int, FF_PACKFILE_LOAD_CD, SNAP_PACKFILES(), cpp_packfile_load_cd(pf), rs_files_packfile_load_cd(pf), NOPOST);
}
int packfile_load_hdd(Packfile *pf)
{
    CHECKED(int, FF_PACKFILE_LOAD_HDD, SNAP_PACKFILES(), cpp_packfile_load_hdd(pf), rs_files_packfile_load_hdd(pf), NOPOST);
}
int packfile_add(const char *name)
{
    CHECKED(int, FF_PACKFILE_ADD, SNAP_PACKFILES(), cpp_packfile_add(name), rs_files_packfile_add(name), NOPOST);
}
Packfile *packfile_find_packfile(const char *name)
{
    CHECKED(Packfile *, FF_PACKFILE_FIND_PACKFILE, (void)0, cpp_packfile_find_packfile(name), rs_files_packfile_find_packfile(name),
            NOPOST);
}
PackfileEntry *packfile_find(const char *name)
{
    CHECKED(PackfileEntry *, FF_PACKFILE_FIND, (void)0, cpp_packfile_find(name), rs_files_packfile_find(name), NOPOST);
}
int packfile_fopen(PackfileEntry *entry)
{
    CHECKED(int, FF_PACKFILE_FOPEN, if (entry) SNAP("entry", entry, sizeof *entry), cpp_packfile_fopen(entry),
            rs_files_packfile_fopen(entry), NOPOST);
}
void packfile_fclose(PackfileEntry *entry)
{
    VCHECKED(FF_PACKFILE_FCLOSE, if (entry) SNAP("entry", entry, sizeof *entry), cpp_packfile_fclose(entry),
             rs_files_packfile_fclose(entry), NOPOST);
}
int packfile_fseek(PackfileEntry *entry, int offset, int origin)
{
    CHECKED(int, FF_PACKFILE_FSEEK, (void)0, cpp_packfile_fseek(entry, offset, origin), rs_files_packfile_fseek(entry, offset, origin),
            NOPOST);
}
int packfile_fread(void *buf, int size, int count, PackfileEntry *entry, int unused)
{
    CHECKED(int, FF_PACKFILE_FREAD, (void)0, cpp_packfile_fread(buf, size, count, entry, unused),
            rs_files_packfile_fread(buf, size, count, entry, unused),
            [&](int v) { if (v > 0 && size > 0) post_add("buf", buf, (size_t)v * (size_t)size); });
}
int packfile_fstatus(PackfileEntry *entry)
{
    CHECKED(int, FF_PACKFILE_FSTATUS, (void)0, cpp_packfile_fstatus(entry), rs_files_packfile_fstatus(entry), NOPOST);
}
int packfile_read_whole_file(char *buf, int size, const char *name)
{
    CHECKED(int, FF_PACKFILE_READ_WHOLE_FILE, (void)0, cpp_packfile_read_whole_file(buf, size, name),
            rs_files_packfile_read_whole_file(buf, size, name), [&](int v) {
                Packfile *pf = v ? cpp_packfile_find_packfile(name) : NULL;
                if (pf && !(pf->flags & PACKFILE_ON_CD) && pf->file_size > 0)
                    post_add("buf", buf, (size_t)pf->file_size);
            });
}
int packfile_find_in_packfile(const char *vpp, const char *name, int *size, int *offset)
{
    CHECKED(int, FF_PACKFILE_FIND_IN_PACKFILE, SNAP("size", size, sizeof *size); SNAP("offset", offset, sizeof *offset),
            cpp_packfile_find_in_packfile(vpp, name, size, offset), rs_files_packfile_find_in_packfile(vpp, name, size, offset),
            NOPOST);
}

// ---- Crc32 ---------------------------------------------------------------------------------------------------------------

#define CRC_CPP RG_CPP_REF(Crc32_files_cpp, this)
#define SNAP_CRC_TABLE() do { SNAPV(crc32_table); SNAPV(crc32_table_inited); } while (0)
void Crc32::init_table()
{
    VCHECKED(FF_CRC_INIT_TABLE, SNAP_CRC_TABLE(); SNAP("crc", this, sizeof *this), CRC_CPP->cpp_init_table(),
             rs_files_crc_init_table(this), NOPOST);
}
void Crc32::init()
{
    VCHECKED(FF_CRC_INIT, SNAP("crc", this, sizeof *this), CRC_CPP->cpp_init(), rs_files_crc_init(this), NOPOST);
}
unsigned int Crc32::update(const void *buf, int len)
{
    CHECKED(unsigned int, FF_CRC_UPDATE, SNAP("crc", this, sizeof *this); if (!crc32_table_inited) SNAP_CRC_TABLE(),
            CRC_CPP->cpp_update(buf, len), rs_files_crc_update(this, buf, len), NOPOST);
}
unsigned int Crc32::get()
{
    CHECKED(unsigned int, FF_CRC_GET, (void)0, CRC_CPP->cpp_get(), rs_files_crc_get(this), NOPOST);
}

// ---- StringPool ------------------------------------------------------------------------------------------------------------

#define SP_CPP RG_CPP_REF(StringPool_files_cpp, this)
#define SNAP_SP() SNAP("pool", this, sizeof *this)
void StringPool::Init(char *pool, int max_length, bool allocated)
{
    VCHECKED(FF_SP_INIT, SNAP_SP(), SP_CPP->cpp_Init(pool, max_length, allocated), rs_files_sp_init(this, pool, max_length, allocated),
             NOPOST);
}
void StringPool::Allocate(int max_length)
{
    VCHECKED(FF_SP_ALLOCATE, SNAP_SP(), SP_CPP->cpp_Allocate(max_length), rs_files_sp_allocate(this, max_length), NOPOST);
}
void StringPool::Reset()
{
    VCHECKED(FF_SP_RESET, SNAP_SP(), SP_CPP->cpp_Reset(), rs_files_sp_reset(this), NOPOST);
}
void StringPool::Release()
{
    VCHECKED(FF_SP_RELEASE, SNAP_SP(), SP_CPP->cpp_Release(), rs_files_sp_release(this), NOPOST);
}
int StringPool::GetLength()
{
    CHECKED(int, FF_SP_GETLENGTH, (void)0, SP_CPP->cpp_GetLength(), rs_files_sp_get_length(this), NOPOST);
}
char *StringPool::Add(const char *s)
{
    CHECKED(char *, FF_SP_ADD, snap_pool_add(this, slen(s)), SP_CPP->cpp_Add(s), rs_files_sp_add(this, s), NOPOST);
}
const char *StringPool::AddUnique(const char *s)
{
    CHECKED(const char *, FF_SP_ADDUNIQUE, snap_pool_add(this, slen(s)), SP_CPP->cpp_AddUnique(s), rs_files_sp_add_unique(this, s),
            NOPOST);
}
char *StringPool::AddQuoted(TextFile *tf)
{
    CHECKED(char *, FF_SP_ADDQUOTED, snap_pool_add(this, 257); SNAP("textfile", tf, sizeof *tf), SP_CPP->cpp_AddQuoted(tf),
            rs_files_sp_add_quoted(this, tf), NOPOST);
}
const char *StringPool::AddUniqueQuoted(TextFile *tf)
{
    CHECKED(const char *, FF_SP_ADDUNIQUEQUOTED, snap_pool_add(this, 257); SNAP("textfile", tf, sizeof *tf),
            SP_CPP->cpp_AddUniqueQuoted(tf), rs_files_sp_add_unique_quoted(this, tf), NOPOST);
}
void StringPool::SetLength(unsigned int length)
{
    VCHECKED(FF_SP_SETLENGTH, SNAP_SP(), SP_CPP->cpp_SetLength(length), rs_files_sp_set_length(this, length), NOPOST);
}

// ---- cmdline.cpp -----------------------------------------------------------------------------------------------------------

void cmdline_init(bool check_unknown, int unused)
{
    VCHECKED(FF_CMDLINE_INIT, SNAP_CMDLINE(), cpp_cmdline_init(check_unknown, unused), rs_files_cmdline_init(check_unknown, unused),
             NOPOST);
}
void cmdline_free()
{
    VCHECKED(FF_CMDLINE_FREE, SNAP_CMDLINE(), cpp_cmdline_free(), rs_files_cmdline_free(), NOPOST);
}
void cmdline_parse(char *cmd_line, bool check_unknown, bool skip_first)
{
    VCHECKED(FF_CMDLINE_PARSE, SNAP_CMDLINE(); SNAP("cmd_line", cmd_line, slen(cmd_line)), cpp_cmdline_parse(cmd_line, check_unknown, skip_first),
             rs_files_cmdline_parse(cmd_line, check_unknown, skip_first), NOPOST);
}
void cmdline_split(char *cmd_line, bool skip_first)
{
    VCHECKED(FF_CMDLINE_SPLIT, SNAP_CMDLINE(); SNAP("cmd_line", cmd_line, slen(cmd_line)), cpp_cmdline_split(cmd_line, skip_first),
             rs_files_cmdline_split(cmd_line, skip_first), NOPOST);
}
void cmdline_match_params()
{
    VCHECKED(FF_CMDLINE_MATCH_PARAMS, SNAP_CMDLINE(), cpp_cmdline_match_params(), rs_files_cmdline_match_params(), NOPOST);
}
void cmdline_take_argument(CmdLineParam *param, int index)
{
    VCHECKED(FF_CMDLINE_TAKE_ARGUMENT, SNAP_CMDLINE(); SNAP("param", param, sizeof *param), cpp_cmdline_take_argument(param, index),
             rs_files_cmdline_take_argument(param, index), NOPOST);
}
void cmdline_check_unknown(char *cmd_line)
{
    VCHECKED(FF_CMDLINE_CHECK_UNKNOWN, (void)0, cpp_cmdline_check_unknown(cmd_line), rs_files_cmdline_check_unknown(cmd_line), NOPOST);
}
#define CLP_CPP RG_CPP_REF(CmdLineParam_files_cpp, this)
void CmdLineParam::free_arg()
{
    VCHECKED(FF_CLP_FREE_ARG, SNAP("param", this, sizeof *this), CLP_CPP->cpp_free_arg(), rs_files_clp_free_arg(this), NOPOST);
}
bool CmdLineParam::found()
{
    CHECKED(bool, FF_CLP_FOUND, (void)0, CLP_CPP->cpp_found(), rs_files_clp_found(this), NOPOST);
}
int CmdLineParam::get_arg_int()
{
    CHECKED(int, FF_CLP_GET_ARG_INT, (void)0, CLP_CPP->cpp_get_arg_int(), rs_files_clp_get_arg_int(this), NOPOST);
}

// ---- registry.cpp ----------------------------------------------------------------------------------------------------------

int os_registry_write(const char *subkey, const char *name, DWORD type, const void *data, DWORD size)
{
    CHECKED(int, FF_REG_WRITE, (void)0, cpp_os_registry_write(subkey, name, type, data, size),
            rs_files_reg_write(subkey, name, type, data, size), NOPOST);
}
HKEY os_registry_resolve_key(char *out_path, const char *subkey)
{
    CHECKED(HKEY, FF_REG_RESOLVE_KEY, (void)0, cpp_os_registry_resolve_key(out_path, subkey),
            rs_files_reg_resolve_key(out_path, subkey), [&](HKEY) { post_add("out_path", out_path, slen(out_path)); });
}
HKEY os_registry_hkey_from_string(const char *s)
{
    CHECKED(HKEY, FF_REG_HKEY_FROM_STRING, (void)0, cpp_os_registry_hkey_from_string(s), rs_files_reg_hkey_from_string(s), NOPOST);
}
int os_registry_read(const char *subkey, const char *name, void *data, DWORD size)
{
    CHECKED(int, FF_REG_READ, (void)0, cpp_os_registry_read(subkey, name, data, size), rs_files_reg_read(subkey, name, data, size),
            NOPOST);
}
int os_registry_set_app_key(const char *company, const char *app)
{
    CHECKED(int, FF_REG_SET_APP_KEY, SNAPV(os_registry_app_key); SNAPV(os_registry_app_key_set),
            cpp_os_registry_set_app_key(company, app), rs_files_reg_set_app_key(company, app), NOPOST);
}
int os_registry_read_string_nodefault(const char *subkey, const char *name, char *out)
{
    CHECKED(int, FF_REG_READ_STRING_NODEFAULT, (void)0, cpp_os_registry_read_string_nodefault(subkey, name, out),
            rs_files_reg_read_string_nodefault(subkey, name, out), [&](int v) { if (v == 0) post_add("out", out, slen(out)); });
}
void os_registry_read_string(const char *subkey, const char *name, char *out, const char *default_value)
{
    VCHECKED(FF_REG_READ_STRING, (void)0, cpp_os_registry_read_string(subkey, name, out, default_value),
             rs_files_reg_read_string(subkey, name, out, default_value), [&](int) { post_add("out", out, slen(out)); });
}
int os_registry_write_string(const char *subkey, const char *name, const char *s)
{
    CHECKED(int, FF_REG_WRITE_STRING, (void)0, cpp_os_registry_write_string(subkey, name, s), rs_files_reg_write_string(subkey, name, s),
            NOPOST);
}
int os_registry_read_dword(const char *subkey, const char *name, DWORD *out, DWORD default_value)
{
    CHECKED(int, FF_REG_READ_DWORD, SNAP("out", out, sizeof *out), cpp_os_registry_read_dword(subkey, name, out, default_value),
            rs_files_reg_read_dword(subkey, name, out, default_value), NOPOST);
}
int os_registry_write_dword(const char *subkey, const char *name, DWORD value)
{
    CHECKED(int, FF_REG_WRITE_DWORD, (void)0, cpp_os_registry_write_dword(subkey, name, value),
            rs_files_reg_write_dword(subkey, name, value), NOPOST);
}

// ---- summoner_cd.cpp -------------------------------------------------------------------------------------------------------

#define SNAP_CD() do { SNAPV(cd_root); SNAP("cd_root_path", cd_root_path, 256); } while (0)
int cd_find_drive(const char *volume)
{
    CHECKED(int, FF_CD_FIND_DRIVE, (void)0, cpp_cd_find_drive(volume), rs_files_cd_find_drive(volume), NOPOST);
}
int cd_select_drive()
{
    CHECKED(int, FF_CD_SELECT_DRIVE, SNAP_CD(), cpp_cd_select_drive(), rs_files_cd_select_drive(), NOPOST);
}
int cd_set_root(int drive)
{
    CHECKED(int, FF_CD_SET_ROOT, SNAP_CD(), cpp_cd_set_root(drive), rs_files_cd_set_root(drive), NOPOST);
}
int cd_has_level_data()
{
    CHECKED(int, FF_CD_HAS_LEVEL_DATA, (void)0, cpp_cd_has_level_data(), rs_files_cd_has_level_data(), NOPOST);
}
void CdCheck()
{
    VCHECKED(FF_CDCHECK, SNAP_CD(), cpp_CdCheck(), rs_files_cd_check(), NOPOST);
}
void cd_prompt_disc2()
{
    VCHECKED(FF_CD_PROMPT_DISC2, SNAP_CD(), cpp_cd_prompt_disc2(), rs_files_cd_prompt_disc2(), NOPOST);
}

// ---- the build stamp ------------------------------------------------------------------------------------------------------

int build_stamp_check()
{
    CHECKED(int, FF_BUILD_STAMP_CHECK, (void)0, cpp_build_stamp_check(), rs_files_build_stamp_check(), NOPOST);
}
void build_stamp_get_name(char *out, int size)
{
    VCHECKED(FF_BUILD_STAMP_GET_NAME, (void)0, cpp_build_stamp_get_name(out, size), rs_files_build_stamp_get_name(out, size),
             [&](int) { post_add("out", out, slen(out)); });
}

// ---- LineFile -----------------------------------------------------------------------------------------------------------------

#define LF_CPP RG_CPP_REF(LineFile_files_cpp, this)
// The object, and its buffer when it has one.
static void snap_lf(LineFile *f, bool buffer)
{
#ifdef RUST_FILES_CHECK
    rg_snap_add(&snap, "linefile", f, sizeof *f);
    if (buffer && f->buffer && f->buffer_size > 0)
        rg_snap_add(&snap, "linefile buffer", f->buffer, (size_t)f->buffer_size);
#endif
}
int LineFile::open_read(const char *name, int size)
{
    CHECKED(int, FF_LF_OPEN_READ, snap_lf(this, false), LF_CPP->cpp_open_read(name, size), rs_files_lf_open_read(this, name, size), NOPOST);
}
int LineFile::open_write(const char *name, bool append, int size)
{
    CHECKED(int, FF_LF_OPEN_WRITE, snap_lf(this, false), LF_CPP->cpp_open_write(name, append, size),
            rs_files_lf_open_write(this, name, append, size), NOPOST);
}
int LineFile::detect_eol()
{
    CHECKED(int, FF_LF_DETECT_EOL, snap_lf(this, true), LF_CPP->cpp_detect_eol(), rs_files_lf_detect_eol(this), NOPOST);
}
int LineFile::fill_buffer()
{
    CHECKED(int, FF_LF_FILL_BUFFER, snap_lf(this, true), LF_CPP->cpp_fill_buffer(), rs_files_lf_fill_buffer(this), NOPOST);
}
void LineFile::close()
{
    VCHECKED(FF_LF_CLOSE, snap_lf(this, false), LF_CPP->cpp_close(), rs_files_lf_close(this), NOPOST);
}
char *LineFile::read_line(char *buf, int size)
{
    CHECKED(char *, FF_LF_READ_LINE, snap_lf(this, true), LF_CPP->cpp_read_line(buf, size), rs_files_lf_read_line(this, buf, size),
            [&](char *v) { if (v) post_add("line", v, strlen(v) + 1); });
}
int LineFile::write(const char *s)
{
    CHECKED(int, FF_LF_WRITE, (void)0, LF_CPP->cpp_write(s), rs_files_lf_write(this, s), NOPOST);
}
void LineFile::flush()
{
    VCHECKED(FF_LF_FLUSH, (void)0, LF_CPP->cpp_flush(), rs_files_lf_flush(this), NOPOST);
}
LineFile *LineFile_open(const char *name, int size)
{
    CHECKED(LineFile *, FF_LINEFILE_OPEN, (void)0, cpp_LineFile_open(name, size), rs_files_linefile_open(name, size),
            [&](LineFile *v) { if (!v) w_skip_blocks = true; });
}

#endif // RUST_FILES
