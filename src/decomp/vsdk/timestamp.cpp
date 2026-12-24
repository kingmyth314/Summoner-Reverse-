// timestamp.cpp - Sum.exe v1.40, code 0x5017f0-0x501b16
// Written from the Sum.exe disassembly (build/sum.asm). Target: VC++ 6.0 (cl 12.00.8966), /O2 /Ob1.
// Confidence per function: exact / likely / unsure (see frametime.cpp header).

#include <stdlib.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/vfile/file.h"    // File::read_int (0x525990), File::write_int (0x526250)

// ---- .data ---------------------------------------------------------------------------------
#ifdef RUST_DATA_ENGINE_AUTO   // data-to-rust
extern int Timestamp_ticker;
extern int Timestamp_realtime_ticker;
extern int Timestamp_paused __asm__("vsdk_timestamp$_ZL16Timestamp_paused");
#else
int Timestamp_ticker = 1;           // 0x5a5758  only this file uses it
int Timestamp_realtime_ticker = 1;  // 0x5a575c  only this file uses it

// ---- .bss ----------------------------------------------------------------------------------
static int Timestamp_paused;        // 0x257f0ac
#endif   // data-to-rust
#ifdef RUST_FILE_OBJECTS
#include "engine/rust/file_objects_rust.h"   // round 12, file_objects: the reference windows below
#endif
#ifdef RUST_MEM_TIME
// The Rust port, round 7 (module mem_time, src/rust/notes/mem_time.md; not original code): the ported bodies below
// are the C++ reference cpp_* (rename windows; the constructors stay C++); the glue modern/rust_mem_time.cpp defines
// the public names. The data stays here; the Rust reaches it through this table.
#include "engine/rust/mem_time_rust.h"
#ifndef RUST_DATA_RETIRED   // link-build --retire data: src/rust/pathfinding/src/retired_data.rs
extern "C" const mem_time_ts_data mem_time_ts_d = { &Timestamp_ticker, &Timestamp_realtime_ticker, &Timestamp_paused };
#endif
#endif

#ifndef RUST_MEM_TIME_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_MEM_TIME
#define UpdateTicker cpp_UpdateTicker
#define IncrementPauseCounter cpp_IncrementPauseCounter
#define DecrementPauseCounter cpp_DecrementPauseCounter
#endif
// 0x5017f0  Confidence: exact (the "room" local may instead be written out twice; same code).
// Called once per frame by FrameDone with the frame's milliseconds.
void UpdateTicker(int ms)
{
    if (!Timestamp_paused) {
        int room = MAX_TIME - Timestamp_ticker;
        if (ms > room)
            Timestamp_ticker = ms - room;
        else
            Timestamp_ticker += ms;
    }

    int room = MAX_TIME - Timestamp_realtime_ticker;
    if (ms > room)
        Timestamp_realtime_ticker = ms - room;
    else
        Timestamp_realtime_ticker += ms;
}

// 0x501840  Confidence: exact.
void IncrementPauseCounter()
{
    Timestamp_paused++;
}

// 0x501850  Confidence: exact.
void DecrementPauseCounter()
{
    Timestamp_paused--;
}

#ifdef RUST_MEM_TIME
#undef UpdateTicker
#undef IncrementPauseCounter
#undef DecrementPauseCounter
#endif
#endif // RUST_MEM_TIME_RETIRED

// ==== GameTimer (Timestamp_ticker) ==========================================================

#ifndef RUST_FILE_OBJECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILE_OBJECTS
#define GameTimer GameTimer_fo_cpp
#endif
// 0x501860  Confidence: exact (constructor returns this in EAX).
GameTimer::GameTimer()
{
    value = -1;
}
#ifdef RUST_FILE_OBJECTS
#undef GameTimer
#endif
#endif // RUST_FILE_OBJECTS_RETIRED

#ifndef RUST_MEM_TIME_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_MEM_TIME
#define GameTimer GameTimer_mt_cpp
#define reset cpp_reset
#define SetTimeout cpp_SetTimeout
#define SetRandomTimeout cpp_SetRandomTimeout
#define invalidate cpp_invalidate
#define elapsed cpp_elapsed
#define GetRemainingTime cpp_GetRemainingTime
#define GetElapsedTime cpp_GetElapsedTime
#define valid cpp_valid
#define read cpp_read
#define write cpp_write
#endif
// 0x501870  Confidence: exact.
void GameTimer::reset()
{
    value = -1;
}

// 0x501880  Confidence: exact. Negative timeouts are allowed and wrap below 0.
void GameTimer::SetTimeout(int ms)
{
    if (ms >= 0) {
        int room = MAX_TIME - Timestamp_ticker;
        if (ms > room)
            value = ms - room;
        else
            value = Timestamp_ticker + ms;
    } else {
        value = Timestamp_ticker + ms;   // stored, then tested and stored again
        if (value < 0)
            value += MAX_TIME;
    }
}

// 0x5018d0  Confidence: exact. rand() is called before the arguments are loaded.
void GameTimer::SetRandomTimeout(int min_ms, int max_ms)
{
    SetTimeout(rand() % (max_ms - min_ms + 1) + min_ms);
}

// 0x501900  Confidence: exact.
void GameTimer::invalidate()
{
    value = -1;
}

// 0x501910  Confidence: exact (VC6 byte match, match14; was exact). Invalid timers never elapse; half the wrap range decides the side.
bool GameTimer::elapsed()
{
    if (value < 0)
        return false;
    if (value > Timestamp_ticker)
        return value - Timestamp_ticker > HALF_MAX_TIME ? true : false;
    return Timestamp_ticker - value <= HALF_MAX_TIME ? true : false;
}

// 0x501940  Confidence: exact (VC6 byte match, match14; was likely) (VC6 CSEs the differences; the final "return value - ticker" is
// emitted as NEG of ticker - value).
int GameTimer::GetRemainingTime()
{
    if (value < 0)
        return MAX_TIME;
    if (value > Timestamp_ticker) {
        if (value - Timestamp_ticker > HALF_MAX_TIME)
            return value - Timestamp_ticker - MAX_TIME;
        return value - Timestamp_ticker;
    }
    int d = Timestamp_ticker - value;
    if (d > HALF_MAX_TIME)
        return value - Timestamp_ticker + MAX_TIME;
    return -d;
}

// 0x501980  Confidence: exact (a call, not inlined).
int GameTimer::GetElapsedTime()
{
    return -GetRemainingTime();
}

// 0x501990  Confidence: exact (VC6 byte match, match14; was exact).
bool GameTimer::valid()
{
    return value >= 0 ? true : false;
}

// 0x5019a0  Confidence: exact. Savegame load: the stored remaining time becomes a new timeout.
void GameTimer::read(File *f)
{
    SetTimeout(f->read_int(0, 0));
}

// 0x5019c0  Confidence: exact. GetRemainingTime is called before f is loaded into ECX.
void GameTimer::write(File *f)
{
    f->write_int(GetRemainingTime());
}

#ifdef RUST_MEM_TIME
#undef GameTimer
#undef RealtimeTimer
#undef reset
#undef SetTimeout
#undef SetRandomTimeout
#undef invalidate
#undef elapsed
#undef GetRemainingTime
#undef GetElapsedTime
#undef valid
#undef read
#undef write
#endif
#endif // RUST_MEM_TIME_RETIRED

// ==== RealtimeTimer (Timestamp_realtime_ticker) =============================================

#ifndef RUST_FILE_OBJECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILE_OBJECTS
#define RealtimeTimer RealtimeTimer_fo_cpp
#endif
// 0x5019e0  Confidence: exact.
RealtimeTimer::RealtimeTimer()
{
    value = -1;
}
#ifdef RUST_FILE_OBJECTS
#undef RealtimeTimer
#endif
#endif // RUST_FILE_OBJECTS_RETIRED

#ifndef RUST_MEM_TIME_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_MEM_TIME
#define RealtimeTimer RealtimeTimer_mt_cpp
#define reset cpp_reset
#define SetTimeout cpp_SetTimeout
#define SetRandomTimeout cpp_SetRandomTimeout
#define invalidate cpp_invalidate
#define elapsed cpp_elapsed
#define GetRemainingTime cpp_GetRemainingTime
#define GetElapsedTime cpp_GetElapsedTime
#define valid cpp_valid
#define read cpp_read
#define write cpp_write
#endif
// 0x5019f0  Confidence: exact.
void RealtimeTimer::reset()
{
    value = -1;
}

// 0x501a00  Confidence: exact (same shape as GameTimer::SetTimeout).
void RealtimeTimer::SetTimeout(int ms)
{
    if (ms >= 0) {
        int room = MAX_TIME - Timestamp_realtime_ticker;
        if (ms > room)
            value = ms - room;
        else
            value = Timestamp_realtime_ticker + ms;
    } else {
        value = Timestamp_realtime_ticker + ms;
        if (value < 0)
            value += MAX_TIME;
    }
}

// 0x501a50  Confidence: exact.
void RealtimeTimer::SetRandomTimeout(int min_ms, int max_ms)
{
    SetTimeout(rand() % (max_ms - min_ms + 1) + min_ms);
}

// 0x501a80  Confidence: exact.
void RealtimeTimer::invalidate()
{
    value = -1;
}

// 0x501a90  Confidence: exact (VC6 byte match, match14; was exact).
bool RealtimeTimer::elapsed()
{
    if (value < 0)
        return false;
    if (value > Timestamp_realtime_ticker)
        return value - Timestamp_realtime_ticker > HALF_MAX_TIME ? true : false;
    return Timestamp_realtime_ticker - value <= HALF_MAX_TIME ? true : false;
}

// 0x501ac0  Confidence: exact (VC6 byte match, match14; was likely).
int RealtimeTimer::GetRemainingTime()
{
    if (value < 0)
        return MAX_TIME;
    if (value > Timestamp_realtime_ticker) {
        if (value - Timestamp_realtime_ticker > HALF_MAX_TIME)
            return value - Timestamp_realtime_ticker - MAX_TIME;
        return value - Timestamp_realtime_ticker;
    }
    int d = Timestamp_realtime_ticker - value;
    if (d > HALF_MAX_TIME)
        return value - Timestamp_realtime_ticker + MAX_TIME;
    return -d;
}

// 0x501b00  Confidence: exact.
int RealtimeTimer::GetElapsedTime()
{
    return -GetRemainingTime();
}

// 0x501b10  Confidence: exact (VC6 byte match, match14; was exact).
bool RealtimeTimer::valid()
{
    return value >= 0 ? true : false;
}
#ifdef RUST_MEM_TIME
#undef GameTimer
#undef RealtimeTimer
#undef reset
#undef SetTimeout
#undef SetRandomTimeout
#undef invalidate
#undef elapsed
#undef GetRemainingTime
#undef GetElapsedTime
#undef valid
#undef read
#undef write
#endif
#endif // RUST_MEM_TIME_RETIRED
