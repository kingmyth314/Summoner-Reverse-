// stringpool.cpp - Sum.exe v1.40, code 0x544b80-0x544e3e (vsdk\os\stringpool.cpp)
// Written from the Sum.exe disassembly (tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966), /O2 /Ob1.
// Confidence per function: exact = expect identical code, likely = same semantics, small layout risk,
// unsure = the source shape is a guess.
//
// No data of its own except the two literals (0x5ac9e4 message, 0x5aca04 path). The global pools are
// defined, constructed and destroyed in the units that own them (their atexit handlers jump to
// StringPool::~StringPool).
//
// Function order in the binary: Init .. AddUniqueQuoted, then the three constructors, the destructor and
// SetLength (0x544dc0-0x544e30). The constructors may be inline functions emitted at the end of the
// object (as Mempool's in effect_mem.cpp, DECISIONS.md D12); they are written out of line here, in
// address order (decomp22 D203).

#include <string.h>
#include "vsdk/os/stringpool.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/parse/parse.h"

#ifdef RUST_FILE_OBJECTS
#include "engine/rust/file_objects_rust.h"   // round 12, file_objects: the reference windows below
#endif
#ifdef RUST_FILES
// The Rust port, round 7 (module files): the C++ reference bodies are renamed in windows below; in --rust-check
// this unit's world calls go to the glue's recorder (modern/rust_files.cpp, "Check mode"). Not original code.
#include "engine/rust/files_rust.h"
#ifdef RUST_FILES_CHECK
#define new new (files_rec_tag)
#endif
#endif

// Original __FILE__ of this unit (literal 0x5aca04).
#define STRINGPOOL_CPP "D:\\projects\\Summoner\\pccode\\vsdk\\os\\stringpool.cpp"

#ifndef RUST_FILES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define Init cpp_Init
#endif
// 0x544b80  Confidence: exact (VC6 byte match, match14; was likely) (store order allocated, max_length, length, pool is the scheduler's).
// count is not cleared.
void StringPool::Init(char *pool, int max_length, bool allocated)
{
    this->allocated = allocated;
    this->max_length = max_length;
    length = 0;
    this->pool = pool;
}
#ifdef RUST_FILES
#undef StringPool
#undef Init
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define Allocate cpp_Allocate
#endif
// 0x544ba0  Confidence: exact. new char[] reaches operator new (0x512550).
void StringPool::Allocate(int max_length)
{
    allocated = true;
    this->max_length = max_length;
    length = 0;
    count = 0;
    pool = new char[max_length];
}
#ifdef RUST_FILES
#undef StringPool
#undef Allocate
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define Reset cpp_Reset
#endif
// 0x544bd0  Confidence: exact.
void StringPool::Reset()
{
    length = 0;
    count = 0;
}
#ifdef RUST_FILES
#undef StringPool
#undef Reset
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define Release cpp_Release
#endif
// 0x544be0  Confidence: exact. Nothing is cleared when pool is NULL.
void StringPool::Release()
{
    if (pool != NULL) {
        if (allocated)
            delete[] pool;
        pool = NULL;
        allocated = false;
        length = 0;
        max_length = 0;
        count = 0;
    }
}
#ifdef RUST_FILES
#undef StringPool
#undef Release
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define GetLength cpp_GetLength
#endif
// 0x544c10  Confidence: exact.
int StringPool::GetLength()
{
    return length;
}
#ifdef RUST_FILES
#undef StringPool
#undef GetLength
#endif
#endif // RUST_FILES_RETIRED

#ifndef RUST_FILES_RETIRED   // round 15 stage 2 (src/rust/notes/s2_system.md)
// 0x544c20  Confidence: exact.
int StringPool::GetRemaining()
{
    return max_length - length;
}

// 0x544c30  Confidence: exact.
char *StringPool::GetBuffer()
{
    return pool;
}
#endif // RUST_FILES_RETIRED

#ifndef RUST_FILES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define Add cpp_Add
#endif
// 0x544c40  Confidence: likely (register choice under 8966; m-1021b w11, D19201: new_length before dest, closer).
// Error line 233 (0xe9).
char *StringPool::Add(const char *s)
{
    if (s == NULL)
        return NULL;

    int len = strlen(s);
    int new_length = length + len + 1;
    char *dest = pool + length;
    if (new_length > max_length)
        VSDK_ERROR(STRINGPOOL_CPP, 233, "Length of string pool exceeded.");

    length = new_length;
    strcpy(dest, s);
    count++;
    return dest;
}
#ifdef RUST_FILES
#undef StringPool
#undef Add
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define AddUnique cpp_AddUnique
#endif
// 0x544cd0  Confidence: exact.
const char *StringPool::AddUnique(const char *s)
{
    if (s == NULL)
        return NULL;

    char *p = pool;
    int i;
    for (i = 0; i < count; i++) {
        if (_stricmp(p, s) == 0)
            break;
        p += strlen(p) + 1;
    }
    if (i != count)
        return p;
    return Add(s);
}
#ifdef RUST_FILES
#undef StringPool
#undef AddUnique
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define AddQuoted cpp_AddQuoted
#endif
// 0x544d40  Confidence: exact.
char *StringPool::AddQuoted(TextFile *tf)
{
    char buf[256];

    tf->ParseString(buf, 256, '"', '"');
    return Add(buf);
}
#ifdef RUST_FILES
#undef StringPool
#undef AddQuoted
#endif

#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define AddUniqueQuoted cpp_AddUniqueQuoted
#endif
// 0x544d80  Confidence: exact.
const char *StringPool::AddUniqueQuoted(TextFile *tf)
{
    char buf[256];

    tf->ParseString(buf, 256, '"', '"');
    return AddUnique(buf);
}
#ifdef RUST_FILES
#undef StringPool
#undef AddUniqueQuoted
#endif
#endif // RUST_FILES_RETIRED

#ifndef RUST_FILE_OBJECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILE_OBJECTS
#define StringPool StringPool_fo_cpp
#endif
// 0x544dc0  Confidence: exact (VC6 byte match, match14; was exact).
StringPool::StringPool()
{
    allocated = false;
    length = 0;
    max_length = 0;
    pool = NULL;
    count = 0;
}
#ifdef RUST_FILE_OBJECTS
#undef StringPool
#endif
#endif // RUST_FILE_OBJECTS_RETIRED

#ifndef RUST_FILE_OBJECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILE_OBJECTS
#define StringPool StringPool_fo_cpp
#endif
// 0x544de0  Confidence: exact.
StringPool::StringPool(char *pool, int max_length, bool allocated)
{
    Init(pool, max_length, allocated);
}
#ifdef RUST_FILE_OBJECTS
#undef StringPool
#endif
#endif // RUST_FILE_OBJECTS_RETIRED

#ifndef RUST_FILE_OBJECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILE_OBJECTS
#define StringPool StringPool_fo_cpp
#endif
// 0x544e00  Confidence: exact. StringPool__StringPool_size (localize_init_string_pool).
StringPool::StringPool(int max_length)
{
    Allocate(max_length);
}
#ifdef RUST_FILE_OBJECTS
#undef StringPool
#endif
#endif // RUST_FILE_OBJECTS_RETIRED

#ifndef RUST_FILE_OBJECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILE_OBJECTS
#define StringPool StringPool_fo_cpp
#endif
// 0x544e20  Confidence: exact (jmp Release).
StringPool::~StringPool()
{
    Release();
}
#ifdef RUST_FILE_OBJECTS
#undef StringPool
#endif
#endif // RUST_FILE_OBJECTS_RETIRED

#ifndef RUST_FILES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILES
#define StringPool StringPool_files_cpp
#define SetLength cpp_SetLength
#endif
// 0x544e30  Confidence: exact (the compare is unsigned: ja). Truncates back to a saved length.
void StringPool::SetLength(unsigned int length)
{
    if (length <= (unsigned int)max_length)
        this->length = length;
}
#ifdef RUST_FILES
#undef StringPool
#undef SetLength
#endif
#endif // RUST_FILES_RETIRED
