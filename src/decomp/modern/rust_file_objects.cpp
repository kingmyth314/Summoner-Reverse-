// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module file_objects (the objects that
// live in a frame: TextFile, File, FileReader, LineFile, StringPool, TextBuffer, the timers; step 0, helper_a) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_FILE_OBJECTS. Not original code.
//
// - Device 1 (src/rust/notes/devices.md): the public constructors and destructors forward to the Rust, and start with
//   FO_REF_SKIP, so the C++ reference (a constructor of the derived class X_fo_cpp in the unit) can run its own body
//   alone. The C names file_objects_<Class>_ctor / _dtor are what other modules' Rust calls to own such an object.
// - Device 3: TextBuffer_printf is a naked jump to the Rust variadic (FO_VARIADIC_JMP).
// - The shims file_objects_cb_* the Rust calls: the public C++ names (parse_strings, vfile, files, the allocators,
//   the file trace), so whichever side owns them answers.
// - --rust-check: the seven constructors that only write their object, and TextFile::Checksum, are compared (Rust,
//   restore, the C++ reference, compare, keep the C++); the rest is trace-only (file opens, the common block, the heap,
//   the console text: they cannot run twice), covered by tools/rust-file_objects-difftest.mjs.
#if defined(RUST_FILE_OBJECTS) && !defined(RUST_FILE_OBJECTS_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include "vsdk/os/memory.h"
#include "vsdk/os/crc32.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "experimental/experimental.h"
#include "engine/rust/file_objects_rust.h"
#define RG_SNAP_BYTES 1024
#include "engine/rust/rust_glue.h"

extern "C" {
void *fo_ref_obj;          // device 1: the object whose public constructor / destructor is skipped once
const void *fo_ref_tag;

void rs_file_objects_TextFile_ctor(void *);
void rs_file_objects_TextFile_dtor(void *);
int rs_file_objects_TextFile_Open(void *, const char *, int);
unsigned int rs_file_objects_TextFile_Checksum(void *);
void rs_file_objects_StringPool_ctor(void *);
void rs_file_objects_StringPool_ctor_buf(void *, char *, int, bool);
void rs_file_objects_StringPool_ctor_size(void *, int);
void rs_file_objects_StringPool_dtor(void *);
void rs_file_objects_GameTimer_ctor(void *);
void rs_file_objects_RealtimeTimer_ctor(void *);
void rs_file_objects_LineFile_ctor(void *);
void rs_file_objects_LineFile_dtor(void *);
void rs_file_objects_TextBuffer_ctor(void *, char *, int, int);
void rs_file_objects_TextBuffer_dtor(void *);
void rs_file_objects_File_ctor(void *);
void rs_file_objects_File_dtor(void *);
void rs_file_objects_FileReader_ctor(void *);
extern unsigned long long rs_file_objects_counters[FO_COUNT];
}

static const char *const fn_names[FO_COUNT] = {
    "TextFile::TextFile", "TextFile::~TextFile", "TextFile::Open", "TextFile::Checksum",
    "StringPool::StringPool()", "StringPool::StringPool(buf)", "StringPool::StringPool(int)", "StringPool::~StringPool",
    "GameTimer::GameTimer", "RealtimeTimer::RealtimeTimer", "LineFile::~LineFile", "LineFile::LineFile",
    "TextBuffer::TextBuffer", "TextBuffer::~TextBuffer", "File::File", "FileReader::FileReader", "File::~File",
    "TextBuffer_printf",
};
static const unsigned char fn_checked[FO_COUNT] = { 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0 };
RG_COUNTERS(FO_COUNT);
RG_MODULE(M, "file_objects", FO_COUNT, fn_names, rs_file_objects_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_FILE_OBJECTS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_file_objects_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust file_objects: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_file_objects_level_loaded() {}

void modern_ft_table_open(const char *, const char *, int);   // modern/file_trace.cpp (C++ linkage)

// ---- The shims the Rust calls ----------------------------------------------------------------------------------------
extern "C" {
#ifndef RUST_FILE_OBJECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void file_objects_cb_TextFile_Close(TextFile *t) { t->Close(); }
void file_objects_cb_TextFile_Rewind(TextFile *t) { t->Rewind(); }
int file_objects_cb_packfile_find_in_packfile(const char *vpp, const char *name, int *size, int *offset)
{
    return packfile_find_in_packfile(vpp, name, size, offset);
}
int file_objects_cb_File_open(File *f, const char *name, int mode, int path_id) { return f->open(name, mode, path_id); }
int file_objects_cb_File_size(File *f, const char *name, int path_id) { return f->size(name, path_id); }
int file_objects_cb_File_read(File *f, void *buf, int len, int min_ver, int unused) { return f->read(buf, len, min_ver, unused); }
int file_objects_cb_File_close(File *f) { return f->close(); }
void *file_objects_cb_allocate_in_commonblock(int size) { return allocate_in_commonblock(size); }
void file_objects_cb_deallocate_from_commonblock(void *p) { deallocate_from_commonblock(p); }
#endif
void file_objects_cb_table_open(const char *name, const char *buf, int size)
{
    modern_ft_table_open(name, buf, size);
}
#ifndef RUST_FILE_OBJECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void file_objects_cb_crc_init(Crc32 *c) { c->init(); }
unsigned int file_objects_cb_crc_update(Crc32 *c, const void *buf, int len) { return c->update(buf, len); }
void file_objects_cb_StringPool_Init(StringPool *p, char *pool, int max_length, bool allocated) { p->Init(pool, max_length, allocated); }
void file_objects_cb_StringPool_Allocate(StringPool *p, int max_length) { p->Allocate(max_length); }
void file_objects_cb_StringPool_Release(StringPool *p) { p->Release(); }
void file_objects_cb_TextBuffer_clear(TextBuffer *t) { t->clear(); }
void file_objects_cb_TextBuffer_append(TextBuffer *t, const char *s) { t->append(s); }
#endif
char *file_objects_cb_new_array(size_t size) { return new char[size]; }
void file_objects_cb_delete(void *p) { delete (char *)p; }   // the C++'s `delete buf` (operator delete)
int file_objects_cb_fclose(FILE *fp) { return fclose(fp); }
int *file_objects_textbuffer_min_size_ptr() { return file_objects_textbuffer_min_size(); }
const char *file_objects_textbuffer_overrun_text_ptr() { return file_objects_textbuffer_overrun_text(); }
}

// ---- Check mode: a constructor that only writes its object ---------------------------------------------------------
// Rust on the object, its bytes kept, the object restored, the C++ reference (FO_CPP_CONSTRUCT: the public
// constructor, which is running now, is skipped for it), the two compared byte for byte; the C++'s bytes stay.
#ifdef RUST_FILE_OBJECTS_CHECK
// Both sides on scratch copies filled with 0xAA (so a field one side leaves unwritten shows), compared; then the C++
// reference on the object itself (its public constructor, running now, is skipped for it). rs_call is the Rust
// constructor (called on the scratch copy, or on the object when nested).
#define FO_CHECK_CTOR(F, X, Xcpp, rs_call, ...)                                                                        \
    do {                                                                                                              \
        if (rg_nested(&M, F)) { rs_call(this); break; }                                                                     \
        rg_check k;                                                                                                   \
        rg_begin(&k, &M, F);                                                                                          \
        alignas(16) unsigned char sa[sizeof(X)], sb[sizeof(X)];                                                       \
        memset(sa, 0xAA, sizeof sa);                                                                                  \
        memset(sb, 0xAA, sizeof sb);                                                                                  \
        rs_call(sa);                                                                                                  \
        __atomic_fetch_add(&M.cpp[F], 1, __ATOMIC_RELAXED);                                                           \
        FO_CPP_CONSTRUCT(X, Xcpp, sb, ##__VA_ARGS__);                                                                 \
        if (memcmp(sa, sb, sizeof(X)) != 0) {                                                                         \
            int at = 0;                                                                                               \
            while (sa[at] == sb[at]) at++;                                                                            \
            rg_note(&k, " byte 0x%x: rust %02x c++ %02x", at, sa[at], sb[at]);                                        \
        }                                                                                                             \
        if (rg_end(&k))                                                                                               \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                             \
        FO_CPP_CONSTRUCT(X, Xcpp, this, ##__VA_ARGS__);                                                               \
    } while (0)
#else
#define FO_CHECK_CTOR(F, X, Xcpp, rs_fn, ...) rs_fn(this)
#endif

// ---- The public names (device 1) ------------------------------------------------------------------------------------
TextFile::TextFile()
{
    FO_REF_SKIP(this, TextFile);
    FO_CHECK_CTOR(FO_TEXTFILE_CTOR, TextFile, TextFile_fo_cpp, rs_file_objects_TextFile_ctor);
}
TextFile::~TextFile()
{
    FO_REF_SKIP(this, TextFile);
    rs_file_objects_TextFile_dtor(this);
}
int TextFile::Open(const char *name, int path_id) { return rs_file_objects_TextFile_Open(this, name, path_id); }
#ifndef RUST_FILE_OBJECTS_CHECK
unsigned int TextFile::Checksum() { return rs_file_objects_TextFile_Checksum(this); }
#else
unsigned int TextFile::Checksum()
{
    RG_NESTED(&M, FO_TEXTFILE_CHECKSUM, RG_CPP_REF(TextFile_fo_cpp, this)->cpp_Checksum());
    rg_check k;
    rg_begin(&k, &M, FO_TEXTFILE_CHECKSUM);
    unsigned int r = rs_file_objects_TextFile_Checksum(this);
    __atomic_fetch_add(&M.cpp[FO_TEXTFILE_CHECKSUM], 1, __ATOMIC_RELAXED);
    unsigned int c = RG_CPP_REF(TextFile_fo_cpp, this)->cpp_Checksum();
    rg_ck_i(&k, "crc", r, c);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
#endif

StringPool::StringPool()
{
    FO_REF_SKIP(this, StringPool);
    FO_CHECK_CTOR(FO_STRINGPOOL_CTOR, StringPool, StringPool_fo_cpp, rs_file_objects_StringPool_ctor);
}
StringPool::StringPool(char *pool, int max_length, bool allocated) { rs_file_objects_StringPool_ctor_buf(this, pool, max_length, allocated); }
StringPool::StringPool(int max_length) { rs_file_objects_StringPool_ctor_size(this, max_length); }
StringPool::~StringPool()
{
    FO_REF_SKIP(this, StringPool);
    rs_file_objects_StringPool_dtor(this);
}

GameTimer::GameTimer()
{
    FO_REF_SKIP(this, GameTimer);
    FO_CHECK_CTOR(FO_GAMETIMER_CTOR, GameTimer, GameTimer_fo_cpp, rs_file_objects_GameTimer_ctor);
}
RealtimeTimer::RealtimeTimer()
{
    FO_REF_SKIP(this, RealtimeTimer);
    FO_CHECK_CTOR(FO_REALTIMETIMER_CTOR, RealtimeTimer, RealtimeTimer_fo_cpp, rs_file_objects_RealtimeTimer_ctor);
}

LineFile::LineFile()
{
    FO_REF_SKIP(this, LineFile);
    FO_CHECK_CTOR(FO_LINEFILE_CTOR, LineFile, LineFile_fo_cpp, rs_file_objects_LineFile_ctor);
}
LineFile::~LineFile()
{
    FO_REF_SKIP(this, LineFile);
    rs_file_objects_LineFile_dtor(this);
}

TextBuffer::TextBuffer(char *b, int sz, int lines) { rs_file_objects_TextBuffer_ctor(this, b, sz, lines); }
TextBuffer::~TextBuffer()
{
    FO_REF_SKIP(this, TextBuffer);
    rs_file_objects_TextBuffer_dtor(this);
}
FO_VARIADIC_JMP(void TextBuffer_printf(TextBuffer *tb, const char *fmt, ...), rs_file_objects_TextBuffer_printf)

File::File()
{
    FO_REF_SKIP(this, File);
    FO_CHECK_CTOR(FO_FILE_CTOR, File, File_fo_cpp, rs_file_objects_File_ctor);
}
File::~File()
{
    FO_REF_SKIP(this, File);
    rs_file_objects_File_dtor(this);
}
FileReader::FileReader()
{
    FO_REF_SKIP(this, FileReader);
    FO_CHECK_CTOR(FO_FILEREADER_CTOR, FileReader, FileReader_fo_cpp, rs_file_objects_FileReader_ctor);
}

// ---- The C names (device 1) -----------------------------------------------------------------------------------------
// Through the public C++ constructors and destructors, so check mode and the counters see these calls too.
extern "C" {
void file_objects_TextFile_ctor(void *p) { new (p) TextFile(); }
void file_objects_TextFile_dtor(void *p) { ((TextFile *)p)->~TextFile(); }
int file_objects_TextFile_Open(void *p, const char *name, int path_id) { return ((TextFile *)p)->Open(name, path_id); }
unsigned int file_objects_TextFile_Checksum(void *p) { return ((TextFile *)p)->Checksum(); }
void file_objects_File_ctor(void *p) { new (p) File(); }
void file_objects_File_dtor(void *p) { ((File *)p)->~File(); }
void file_objects_FileReader_ctor(void *p) { new (p) FileReader(); }
void file_objects_LineFile_ctor(void *p) { new (p) LineFile(); }
void file_objects_LineFile_dtor(void *p) { ((LineFile *)p)->~LineFile(); }
void file_objects_StringPool_ctor(void *p) { new (p) StringPool(); }
void file_objects_StringPool_ctor_buf(void *p, char *pool, int max_length, bool allocated) { new (p) StringPool(pool, max_length, allocated); }
void file_objects_StringPool_ctor_size(void *p, int max_length) { new (p) StringPool(max_length); }
void file_objects_StringPool_dtor(void *p) { ((StringPool *)p)->~StringPool(); }
void file_objects_TextBuffer_ctor(void *p, char *buf, int size, int max_lines) { new (p) TextBuffer(buf, size, max_lines); }
void file_objects_TextBuffer_dtor(void *p) { ((TextBuffer *)p)->~TextBuffer(); }
void file_objects_GameTimer_ctor(void *p) { new (p) GameTimer(); }
void file_objects_RealtimeTimer_ctor(void *p) { new (p) RealtimeTimer(); }
}

#endif // RUST_FILE_OBJECTS
