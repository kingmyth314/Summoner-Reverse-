// file_objects_rust.h - round 12, step 0 (helper_a, 2026-12-20): the devices for objects that live in a frame, virtual
// tables and functions with variable arguments (src/rust/notes/devices.md), and the C names of the module
// file_objects (src/rust/notes/file_objects.md). Not original code.
//
// Device 1 (frame objects): the public constructors and destructors of TextFile, File, FileReader, LineFile, StringPool,
// TextBuffer, GameTimer and RealtimeTimer are defined in modern/rust_file_objects.cpp under RUST_FILE_OBJECTS and
// forward to the Rust. Their C++ bodies stay in their units as the reference, as constructors of a class derived from
// the public one (X_fo_cpp below). FO_CPP_CONSTRUCT / FO_CPP_DESTRUCT run such a reference; the public constructor or
// destructor of the base, which the derived one calls, is skipped for that one object by FO_REF_SKIP.
// Device 2 (virtual tables): FO_VTABLE_ACCESSOR gives the address a constructor stores, never a copy of the table.
// Device 3 (variable arguments): FO_VARIADIC_JMP makes the public C++ name a jump to a Rust variadic function.
#ifndef ENGINE_RUST_FILE_OBJECTS_RUST_H
#define ENGINE_RUST_FILE_OBJECTS_RUST_H

#include <stddef.h>
#include <new>

// ---- Device 1: running a C++ reference constructor or destructor --------------------------------------------------
// One object at a time (difftests and check code run on the main thread only).
template <class T> struct fo_tag { static char c; };
template <class T> char fo_tag<T>::c;
extern "C" void *fo_ref_obj;            // modern/rust_file_objects.cpp (or a difftest's stand-in, FO_REF_STANDIN)
extern "C" const void *fo_ref_tag;
#ifdef FO_REF_STANDIN
extern "C" { void *fo_ref_obj; const void *fo_ref_tag; }
#endif
struct fo_ref_guard {
    void *po;
    const void *pt;
    fo_ref_guard(void *o, const void *t) : po(fo_ref_obj), pt(fo_ref_tag) { fo_ref_obj = o; fo_ref_tag = t; }
    ~fo_ref_guard() { fo_ref_obj = po; fo_ref_tag = pt; }
};
// True once, for the object being built or destroyed as a reference (same address and class): the public
// constructor / destructor returns at once. Members of the class that are frame objects themselves have another tag.
static inline bool fo_ref_take(void *o, const void *t)
{
    if (fo_ref_obj != o || fo_ref_tag != t)
        return false;
    fo_ref_obj = NULL;
    fo_ref_tag = NULL;
    return true;
}
#define FO_REF_SKIP(this_, X) do { if (fo_ref_take((void *)(this_), &fo_tag<X>::c)) return; } while (0)
#define FO_CPP_CONSTRUCT(X, Xcpp, p, ...) do { fo_ref_guard fo_g_((void *)(p), &fo_tag<X>::c); new ((void *)(p)) Xcpp(__VA_ARGS__); } while (0)
// The same as an expression (inside a check macro's argument).
#define FO_CPP_CONSTRUCT_EXPR(X, Xcpp, p, ...) (fo_ref_guard((void *)(p), &fo_tag<X>::c), (void)new ((void *)(p)) Xcpp(__VA_ARGS__))
#define FO_CPP_DESTRUCT(X, Xcpp, p) do { fo_ref_guard fo_g_((void *)(p), &fo_tag<X>::c); ((Xcpp *)(p))->~Xcpp(); } while (0)
// After FO_CPP_CONSTRUCT of a class with a vtable: the derived reference class stored its own table; put the base's back.
#define FO_VT_FIX(p, vt) (*(const void **)(p) = (vt))

// ---- Device 2: the address of a class's vtable (Itanium ABI: the first slot is 16 bytes after the symbol) -----------
// FO_VTABLE_ACCESSOR(module_vt_name, "_ZTV<mangled class>") in a glue file defines extern "C" const void *module_vt_name().
#define FO_VTABLE_ACCESSOR(fn, mangled)                                                                               \
    extern "C" const char fn##_sym[] __asm__(mangled);                                                              \
    extern "C" const void *fn(void) { return (const void *)(fn##_sym + 16); }
static inline bool fo_vt_verify(const void *obj, const void *vt) { return *(const void *const *)obj == vt; }

// ---- Device 3: a public variadic C++ name that jumps to a Rust variadic function ----------------------------------
// FO_VARIADIC_JMP(void name(T a, const char *fmt, ...), rs_module_name): no register or stack is touched.
#define FO_VARIADIC_JMP(decl, target) extern "C" void target(); __attribute__((naked)) decl { __asm__ volatile("jmp " #target); }
// Difftests: the same literal argument list to both sides.
#define FO_VA_BOTH(rs_fn, cpp_fn, ...) do { rs_fn(__VA_ARGS__); cpp_fn(__VA_ARGS__); } while (0)

#if defined(RUST_FILE_OBJECTS) && defined(__cplusplus)
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/linefile.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/vstring.h"

// The x64 layouts the Rust mirrors (file_objects.rs) and the porters' storage types rely on (devices.md).
#ifdef _WIN64
static_assert(sizeof(TextFile) == 0x58 && offsetof(TextFile, cursor) == 0x8 && offsetof(TextFile, filename) == 0x10 &&
              offsetof(TextFile, line) == 0x50 && offsetof(TextFile, size) == 0x54, "TextFile layout");
static_assert(sizeof(File) == 0x118 && offsetof(File, found) == 0x4 && offsetof(File, full_path) == 0x5 &&
              offsetof(File, packentry) == 0x108 && offsetof(File, slot) == 0x114, "File layout");
static_assert(sizeof(FileReader) == 0x20 && offsetof(FileReader, mode) == 0 && offsetof(FileReader, buffer) == 0x10, "FileReader layout");
static_assert(sizeof(LineFile) == 0x30 && offsetof(LineFile, fp) == 0 && offsetof(LineFile, buffer) == 0x8 &&
              offsetof(LineFile, flags) == 0x28, "LineFile layout");
static_assert(sizeof(StringPool) == 0x18 && offsetof(StringPool, allocated) == 0x8 && offsetof(StringPool, max_length) == 0xc &&
              offsetof(StringPool, length) == 0x10 && offsetof(StringPool, count) == 0x14, "StringPool layout");
static_assert(sizeof(TextBuffer) == 0x20 && offsetof(TextBuffer, external) == 0x8 && offsetof(TextBuffer, size) == 0xc &&
              offsetof(TextBuffer, length) == 0x10 && offsetof(TextBuffer, max_lines) == 0x14 &&
              offsetof(TextBuffer, num_lines) == 0x18, "TextBuffer layout");
static_assert(sizeof(GameTimer) == 4 && sizeof(RealtimeTimer) == 4, "timer layout");
#endif

// The C++ reference bodies (the rename windows in the units).
struct TextFile_fo_cpp : TextFile {
    TextFile_fo_cpp();
    ~TextFile_fo_cpp();
    int cpp_Open(const char *name, int path_id);
    unsigned int cpp_Checksum();
};
struct File_fo_cpp : File { File_fo_cpp(); ~File_fo_cpp(); };
struct FileReader_fo_cpp : FileReader { FileReader_fo_cpp(); };
struct LineFile_fo_cpp : LineFile { LineFile_fo_cpp(); ~LineFile_fo_cpp(); };
struct StringPool_fo_cpp : StringPool {
    StringPool_fo_cpp();
    StringPool_fo_cpp(char *pool, int max_length, bool allocated);
    StringPool_fo_cpp(int max_length);
    ~StringPool_fo_cpp();
};
struct TextBuffer_fo_cpp : TextBuffer { TextBuffer_fo_cpp(char *b, int sz, int lines); ~TextBuffer_fo_cpp(); };
struct GameTimer_fo_cpp : GameTimer { GameTimer_fo_cpp(); };
struct RealtimeTimer_fo_cpp : RealtimeTimer { RealtimeTimer_fo_cpp(); };
void cpp_TextBuffer_printf(TextBuffer *tb, const char *fmt, ...);
int *file_objects_textbuffer_min_size();                 // unnamed_string_0x5566e0.cpp (its statics)
const char *file_objects_textbuffer_overrun_text();

// Function slots (counters, report): the order of file_objects.rs's C_* constants.
enum {
    FO_TEXTFILE_CTOR, FO_TEXTFILE_DTOR, FO_TEXTFILE_OPEN, FO_TEXTFILE_CHECKSUM,
    FO_STRINGPOOL_CTOR, FO_STRINGPOOL_CTOR_BUF, FO_STRINGPOOL_CTOR_SIZE, FO_STRINGPOOL_DTOR,
    FO_GAMETIMER_CTOR, FO_REALTIMETIMER_CTOR, FO_LINEFILE_DTOR, FO_LINEFILE_CTOR,
    FO_TEXTBUFFER_CTOR, FO_TEXTBUFFER_DTOR, FO_FILE_CTOR, FO_FILEREADER_CTOR, FO_FILE_DTOR, FO_TEXTBUFFER_PRINTF,
    FO_COUNT
};
#endif

// The C names (device 1): what Rust code of other modules calls to own one of these objects (devices.md).
extern "C" {
void file_objects_TextFile_ctor(void *p);
void file_objects_TextFile_dtor(void *p);
int file_objects_TextFile_Open(void *p, const char *name, int path_id);
unsigned int file_objects_TextFile_Checksum(void *p);
void file_objects_File_ctor(void *p);
void file_objects_File_dtor(void *p);
void file_objects_FileReader_ctor(void *p);
void file_objects_LineFile_ctor(void *p);
void file_objects_LineFile_dtor(void *p);
void file_objects_StringPool_ctor(void *p);
void file_objects_StringPool_ctor_buf(void *p, char *pool, int max_length, bool allocated);
void file_objects_StringPool_ctor_size(void *p, int max_length);
void file_objects_StringPool_dtor(void *p);
void file_objects_TextBuffer_ctor(void *p, char *buf, int size, int max_lines);
void file_objects_TextBuffer_dtor(void *p);
void file_objects_GameTimer_ctor(void *p);
void file_objects_RealtimeTimer_ctor(void *p);
}

#endif
