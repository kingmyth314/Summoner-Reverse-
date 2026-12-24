// engine/rust/startup_rust.h - the start-up device of the Rust port (round 13, 2026-12-21; src/rust/notes/startup.md). Not
// original source. Used only under RUST_INIT_<UNIT> (tools/link-build.mjs --rust --define RUST_INIT_<UNIT>, off by default).
//
// A unit's objects with a start-up initialiser are filled in by the Rust function rs_startup_<unit>
// (src/rust/pathfinding/src/startup/<unit>.rs), in the order the unit defines them. The unit keeps its own place in the
// program's order because the call is itself a C++ initialiser of the unit:
//   STARTUP_STORAGE(T, name)   the object as zeroed bytes under its own symbol, without its constructor or its exit
//                              destructor. Once Rust owns the data, the data tool's `extern T name;` stands here instead;
//                              the Rust function does not change.
//   STARTUP_SLOT(unit)         after the unit's last start-up object, once.
// All start-up objects of a unit move together: an initialiser left in C++ would run before or after the whole slot, not
// between two of the objects.
#ifndef ENGINE_RUST_STARTUP_RUST_H
#define ENGINE_RUST_STARTUP_RUST_H

// The alignment is what clang gives the object itself (16 from 16 bytes on: it reads such objects with movdqa).
#define STARTUP_STORAGE(T, name)                                                                                          \
    extern T name;                                                                                                       \
    alignas(sizeof(T) >= 16 ? 16 : alignof(T)) unsigned char startup_raw_##name[sizeof(T)] __asm__(#name);
// The same for an array `T name[n]` (stage 2, 2026-12-21: the editor's parameter labels and the action defaults table).
#define STARTUP_STORAGE_ARRAY(T, n, name)                                                                                 \
    extern T name[n];                                                                                                    \
    alignas(sizeof(T) * (n) >= 16 ? 16 : alignof(T)) unsigned char startup_raw_##name[sizeof(T) * (n)] __asm__(#name);
#ifdef RUST_STARTUP_RETIRED   // link-build --retire startup: no slot; WinMain's Rust runs the ordered list (src/rust/pathfinding/src/startup/order.rs)
#define STARTUP_SLOT(unit)
#else
#define STARTUP_SLOT(unit)                                                                                              \
    extern "C" void rs_startup_##unit();                                                                                 \
    static const bool startup_slot_##unit = (rs_startup_##unit(), true);
#endif

#endif // ENGINE_RUST_STARTUP_RUST_H
