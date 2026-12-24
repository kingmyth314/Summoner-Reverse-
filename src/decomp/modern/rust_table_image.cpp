// The Rust port, round 14 stage 1 (2026-12-22, src/rust/notes/round14-plan.md): the glue of the table image writer
// (modern/table_image.cpp; Rust: src/rust/pathfinding/src/table_image.rs, notes src/rust/notes/table_image.md). Empty
// without RUST_TABLE_IMAGE. Not original code.
//
// Under RUST_TABLE_IMAGE the C++ writer stays compiled whole, its two entry points renamed cpp_modern_table_image_*
// (table_image.cpp), and this file defines the public names. [Debug] RustTraces (modern_rust_traces, host.cpp) picks
// the writer at every call: 0 the C++ (the default in stage 1), 1 the Rust, 2 both on the same points, the C++ first
// (the Rust one writes the same file name with ".rs" before the extension: the two files must be byte-identical).
//
// The Rust reads the game's data through rs_ti_globals[], the addresses of TI_GLOBALS (include/engine/rust/
// table_image_rust.h) in that order: the linker resolves each name to whichever side defines it. rs_ti_global_sizes[]
// lets the Rust check that the schema it was generated with (table_image/schema.rs) has this build's sizes.
#if defined(RUST_TABLE_IMAGE) && !defined(RUST_TABLE_IMAGE_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include "modern/modern.h"

#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD)
#include "engine/rust/table_image_rust.h"

#define TI_ADDR(n) (void *)&(n),
#define TI_SIZE(n) sizeof(n),
extern "C" void *const rs_ti_globals[] = { TI_GLOBALS(TI_ADDR) };
extern "C" const size_t rs_ti_global_sizes[] = { TI_GLOBALS(TI_SIZE) };
extern "C" const int rs_ti_global_count = (int)(sizeof rs_ti_globals / sizeof rs_ti_globals[0]);

// the host's functions the Rust calls (C names)
extern "C" int ti_rs_host() { return modern_host() ? 1 : 0; }
extern "C" int ti_rs_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
extern "C" void ti_rs_ini_str(const char *sec, const char *key, const char *def, char *out, int size)
{
    modern_ini_str(sec, key, def, out, size);
}
extern "C" const char *ti_rs_dir() { return modern_dir(); }
extern "C" void ti_rs_log(const char *s) { modern_log("%s", s); }

extern "C" void rs_table_image_frame();
extern "C" void rs_table_image_level(int ok);
void cpp_modern_table_image_frame();
void cpp_modern_table_image_level(bool ok);

#ifdef RUST_TABLE_IMAGE_RETIRED
// --retire table_image: no C++ writer; the Rust one writes under every RustTraces value (the .rs name under 2)
void modern_table_image_frame() { rs_table_image_frame(); }
void modern_table_image_level(bool ok) { rs_table_image_level(ok ? 1 : 0); }
#else
void modern_table_image_frame()
{
    int t = modern_rust_traces();
    if (t != 1)
        cpp_modern_table_image_frame();
    if (t != 0)
        rs_table_image_frame();
}

void modern_table_image_level(bool ok)
{
    int t = modern_rust_traces();
    if (t != 1)
        cpp_modern_table_image_level(ok);
    if (t != 0)
        rs_table_image_level(ok ? 1 : 0);
}
#endif
#else
void cpp_modern_table_image_frame();
void cpp_modern_table_image_level(bool ok);
void modern_table_image_frame() { cpp_modern_table_image_frame(); }
void modern_table_image_level(bool ok) { cpp_modern_table_image_level(ok); }
#endif

#endif
