// unnamed_crc32_0x5520d0.cpp - Sum.exe v1.40, code 0x5520d0-0x552192: Crc32 (vsdk/os/crc32.h; module
// "-" in sum.symbols). The file name is a placeholder: no path string, no strings.tbl block.
// Written from the Sum.exe disassembly (tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966), /O2.
// Confidence per function: exact = expect identical code, likely = same semantics, small layout risk,
// unsure = the source shape is a guess.
//
// Unit range: after the polygon clip object (its .bss ends 0x2f136e7) and before the ui_inputbox
// gadget (0x5521a0). .bss 0x2f136e8-0x2f13ae8 (the table and its flag), no .data. The constructor is
// inline (crc32.h; its COMDAT is 0x514eb0 in the vfile unit).
//
// The CRC has no initial or final inversion (value starts at 0 and is returned as is), so it is not
// the zlib / PKZIP CRC-32 of the same polynomial.

#include "vsdk/os/crc32.h"

#ifdef RUST_FILES
// The Rust port, round 7 (module files): the C++ reference bodies are renamed in windows below; in --rust-check
// this unit's world calls go to the glue's recorder (modern/rust_files.cpp, "Check mode"). Not original code.
#include "engine/rust/files_rust.h"
#ifdef RUST_FILES_CHECK
#endif
#endif

#ifdef RUST_DATA_ENGINE_AUTO   // data-to-rust
extern unsigned int crc32_table[256];
extern bool crc32_table_inited;
#else
unsigned int crc32_table[256];        // 0x2f136e8
bool crc32_table_inited;              // 0x2f13ae8
#endif   // data-to-rust

#ifndef RUST_FILES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILES
#define Crc32 Crc32_files_cpp
#define init_table cpp_init_table
#endif
// 0x5520d0  Confidence: exact. value is the scratch register of the table build (stored every step).
void Crc32::init_table()
{
    int i;
    int bit;

    for (i = 0; i < 256; i++) {
        value = i;
        for (bit = 8; bit; bit--) {
            if (value & 1)
                value = (value >> 1) ^ 0xedb88320;
            else
                value = value >> 1;
        }
        crc32_table[i] = value;
    }
    crc32_table_inited = true;
    value = 0;
}
#ifdef RUST_FILES
#undef Crc32
#undef init_table
#endif

#ifdef RUST_FILES
#define Crc32 Crc32_files_cpp
#define init cpp_init
#endif
// 0x552120  Confidence: exact. sum.symbols Crc32__Crc32 (a reset; the constructor is inline).
void Crc32::init()
{
    value = 0;
}
#ifdef RUST_FILES
#undef Crc32
#undef init
#endif

#ifdef RUST_FILES
#define Crc32 Crc32_files_cpp
#define update cpp_update
#endif
// 0x552130  Confidence: likely (8966 keeps the table word in its own register; the binary XORs into the shifted value).
unsigned int Crc32::update(const void *buf, int len)
{
    int i;

    if (!crc32_table_inited)
        init_table();
    for (i = 0; len--; i++)
        value = crc32_table[(value & 0xff) ^ ((const unsigned char *)buf)[i]] ^ (value >> 8);
    return value;
}
#ifdef RUST_FILES
#undef Crc32
#undef update
#endif

#ifdef RUST_FILES
#define Crc32 Crc32_files_cpp
#define get cpp_get
#endif
// 0x552190  Confidence: exact. No caller.
unsigned int Crc32::get()
{
    return value;
}
#ifdef RUST_FILES
#undef Crc32
#undef get
#endif
#endif // RUST_FILES_RETIRED
