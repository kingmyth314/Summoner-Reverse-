// modern/ds_shims.h - the DirectSound, ACM, mmio and multimedia-timer shims of the sound units (round 9,
// helper_sound, 2026-12-17; src/rust/notes/ds_trace.md). Not original source. The 64-bit builds only (DS_SHIMS:
// MODERN_BUILD and _WIN64); the VC6 byte-match build and the 32-bit clang build see nothing of this header.
//
// Every device call of the sound units goes through one small C function, ds_shim_<...>, which the C++ units and the
// Rust port call alike (the owner's answer of 2026-12-17: the Rust calls DirectSound's COM interfaces through C shims,
// which move into Rust at the host round; docs/future/rust-full-port.md, "Before the switch").
// - COM methods: ds_shim_DirectSoundCreate / ds_shim_EAXDirectSoundCreate return a proxy object whose vtable slots are
//   the ds_shim_ds_* / dsb_* / ds3db_* / ds3dl_* / ksps_* functions below; CreateSoundBuffer, DuplicateSoundBuffer and
//   QueryInterface wrap what they return. So every `buf->Lock(...)` of the C++ units reaches ds_shim_dsb_lock(buf, ...)
//   with the bodies unchanged, and every interface pointer the sound data holds is a proxy: the Rust passes it as
//   `self` to the same functions.
// - Win32 calls: the units that make them define DS_SHIM_UNIT and include this header first; their acm* / mmio* /
//   time* / CoUninitialize / DirectSoundCreate / EAXDirectSoundCreate are then macros for ds_shim_<name> (the API's
//   exact signature).
// - [Debug] DsTrace=1 (64-bit FIXED_BUILD builds): one line per call in agent\dstrace.txt (tools/ds-trace-diff.mjs).
// - Check mode, per thread: between ds_shim_rec_begin / _end the calls are made and recorded; between
//   ds_shim_replay_begin / _end they are not made but matched against the records and answered from them.
#ifndef MODERN_DS_SHIMS_H
#define MODERN_DS_SHIMS_H

#if defined(MODERN_BUILD) && defined(_WIN64)
#define DS_SHIMS 1
#endif

#ifdef DS_SHIMS

#include <windows.h>
#include <mmsystem.h>
#include <mmreg.h>
#include <msacm.h>
#include "vsdk/snd/ds.h"

#ifdef __cplusplus
extern "C" {
#endif

// ---- creation and COM ---------------------------------------------------------------------------------------------
HRESULT __stdcall ds_shim_DirectSoundCreate(const GUID *guid, IDirectSound **out, IUnknown *outer);
HRESULT __stdcall ds_shim_EAXDirectSoundCreate(const GUID *guid, IDirectSound **out, IUnknown *outer);
void    __stdcall ds_shim_CoUninitialize(void);

// ---- every proxy kind (D device, B buffer, P 3D buffer, L listener, K property set) --------------------------------
HRESULT ds_shim_query_interface(void *self, const GUID *iid, void **out);
ULONG   ds_shim_add_ref(void *self);
ULONG   ds_shim_release(void *self);

// ---- IDirectSound -------------------------------------------------------------------------------------------------
HRESULT ds_shim_ds_create_sound_buffer(void *self, const DSBUFFERDESC *desc, void **out, void *outer);
HRESULT ds_shim_ds_duplicate_sound_buffer(void *self, void *src, void **out);
HRESULT ds_shim_ds_set_cooperative_level(void *self, HWND hwnd, DWORD level);

// ---- IDirectSoundBuffer -------------------------------------------------------------------------------------------
HRESULT ds_shim_dsb_get_caps(void *self, DSBCAPS *caps);
HRESULT ds_shim_dsb_get_current_position(void *self, DWORD *play, DWORD *write);
HRESULT ds_shim_dsb_get_frequency(void *self, DWORD *freq);
HRESULT ds_shim_dsb_get_status(void *self, DWORD *status);
HRESULT ds_shim_dsb_lock(void *self, DWORD offset, DWORD bytes, void **p1, DWORD *n1, void **p2, DWORD *n2, DWORD flags);
HRESULT ds_shim_dsb_play(void *self, DWORD reserved1, DWORD priority, DWORD flags);
HRESULT ds_shim_dsb_set_format(void *self, const WAVEFORMATEX *fmt);
HRESULT ds_shim_dsb_set_volume(void *self, LONG vol);
HRESULT ds_shim_dsb_set_pan(void *self, LONG pan);
HRESULT ds_shim_dsb_set_frequency(void *self, DWORD freq);
HRESULT ds_shim_dsb_stop(void *self);
HRESULT ds_shim_dsb_unlock(void *self, void *p1, DWORD n1, void *p2, DWORD n2);

// ---- IDirectSound3DBuffer -----------------------------------------------------------------------------------------
HRESULT ds_shim_ds3db_set_max_distance(void *self, float d, DWORD apply);
HRESULT ds_shim_ds3db_set_min_distance(void *self, float d, DWORD apply);
HRESULT ds_shim_ds3db_set_mode(void *self, DWORD mode, DWORD apply);
HRESULT ds_shim_ds3db_set_position(void *self, float x, float y, float z, DWORD apply);
HRESULT ds_shim_ds3db_set_velocity(void *self, float x, float y, float z, DWORD apply);

// ---- IDirectSound3DListener ---------------------------------------------------------------------------------------
HRESULT ds_shim_ds3dl_set_doppler_factor(void *self, float f, DWORD apply);
HRESULT ds_shim_ds3dl_set_orientation(void *self, float fx, float fy, float fz, float tx, float ty, float tz, DWORD apply);
HRESULT ds_shim_ds3dl_set_position(void *self, float x, float y, float z, DWORD apply);
HRESULT ds_shim_ds3dl_set_rolloff_factor(void *self, float f, DWORD apply);
HRESULT ds_shim_ds3dl_set_velocity(void *self, float x, float y, float z, DWORD apply);
HRESULT ds_shim_ds3dl_commit_deferred_settings(void *self);

// ---- IKsPropertySet (EAX) -----------------------------------------------------------------------------------------
HRESULT ds_shim_ksps_get(void *self, const GUID *set, ULONG id, void *inst, ULONG inst_len, void *data, ULONG len,
                         ULONG *returned);
HRESULT ds_shim_ksps_set(void *self, const GUID *set, ULONG id, void *inst, ULONG inst_len, void *data, ULONG len);
HRESULT ds_shim_ksps_query_support(void *self, const GUID *set, ULONG id, ULONG *support);

// ---- ACM ------------------------------------------------------------------------------------------------------------
DWORD    ds_shim_acmGetVersion(void);
MMRESULT ds_shim_acmDriverEnum(ACMDRIVERENUMCB fn, DWORD_PTR instance, DWORD flags);
MMRESULT ds_shim_acmDriverDetailsA(HACMDRIVERID id, LPACMDRIVERDETAILSA details, DWORD flags);
MMRESULT ds_shim_acmMetrics(HACMOBJ obj, UINT metric, LPVOID out);
MMRESULT ds_shim_acmDriverOpen(LPHACMDRIVER out, HACMDRIVERID id, DWORD flags);
MMRESULT ds_shim_acmDriverPriority(HACMDRIVERID id, DWORD priority, DWORD flags);
MMRESULT ds_shim_acmDriverClose(HACMDRIVER h, DWORD flags);
MMRESULT ds_shim_acmStreamOpen(LPHACMSTREAM out, HACMDRIVER drv, LPWAVEFORMATEX src, LPWAVEFORMATEX dst,
                               LPWAVEFILTER filter, DWORD_PTR callback, DWORD_PTR instance, DWORD flags);
MMRESULT ds_shim_acmStreamClose(HACMSTREAM s, DWORD flags);
MMRESULT ds_shim_acmStreamSize(HACMSTREAM s, DWORD input, LPDWORD output, DWORD flags);
MMRESULT ds_shim_acmStreamPrepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags);
MMRESULT ds_shim_acmStreamConvert(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags);
MMRESULT ds_shim_acmStreamUnprepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags);

// ---- mmio -----------------------------------------------------------------------------------------------------------
HMMIO    ds_shim_mmioOpenA(LPSTR path, LPMMIOINFO info, DWORD flags);
MMRESULT ds_shim_mmioClose(HMMIO h, UINT flags);
LONG     ds_shim_mmioSeek(HMMIO h, LONG offset, int origin);
LONG     ds_shim_mmioRead(HMMIO h, HPSTR buf, LONG n);
MMRESULT ds_shim_mmioDescend(HMMIO h, LPMMCKINFO ck, const MMCKINFO *parent, UINT flags);
MMRESULT ds_shim_mmioAscend(HMMIO h, LPMMCKINFO ck, UINT flags);
MMRESULT ds_shim_mmioGetInfo(HMMIO h, LPMMIOINFO info, UINT flags);
MMRESULT ds_shim_mmioAdvance(HMMIO h, LPMMIOINFO info, UINT flags);
MMRESULT ds_shim_mmioSetInfo(HMMIO h, LPCMMIOINFO info, UINT flags);

// ---- the multimedia timer -------------------------------------------------------------------------------------------
MMRESULT ds_shim_timeSetEvent(UINT delay, UINT resolution, LPTIMECALLBACK fn, DWORD_PTR user, UINT flags);
MMRESULT ds_shim_timeKillEvent(UINT id);
MMRESULT ds_shim_timeBeginPeriod(UINT period);
MMRESULT ds_shim_timeEndPeriod(UINT period);

// ---- check mode (per thread; ds_trace.md, "Check mode") -------------------------------------------------------------
// ds_shim_mode(): 0 off, 1 recording, 2 replaying, on the calling thread. A nested begin while a mode is on only
// counts (the outer mode goes on; the matching end only uncounts): a compared function called inside another
// module's compared function, with the mode already on, should run one side only and not compare.
#ifdef RUST_DS_TRACE_RETIRED
static __inline int ds_shim_mode(void) { return 0; }    // no recorder in the --retire exe (round 15)
#else
int  ds_shim_mode(void);
#endif
void ds_shim_rec_begin(void);                  // the calls until rec_end are made for real and recorded
void ds_shim_rec_end(void);
void ds_shim_replay_begin(void);               // the calls until replay_end are matched against the records, not made
int  ds_shim_replay_end(char *msg, int cap);   // the differences (missing, extra, other arguments, other bytes); the
                                               // first described in msg; the records are dropped
int  ds_shim_rec_count(void);                  // records made since rec_begin (on this thread)
// Puts this thread's record / replay aside (nestable, 8 deep): the calls until ds_shim_resume are made for real and
// neither recorded nor matched, and a check begun in between gets a context of its own (ds_layer: its calls out of
// its units into other modules, which it records one level up itself).
void ds_shim_suspend(void);
void ds_shim_resume(void);
// The device log's frame hook (from modern_sound_trace_frame, game thread).
void ds_trace_frame(void);
#ifdef __cplusplus
}
#endif

// ---- the renames of the units that make Win32 sound calls ------------------------------------------------------------
#ifdef DS_SHIM_UNIT
#undef DirectSoundCreate
#define DirectSoundCreate ds_shim_DirectSoundCreate
#undef EAXDirectSoundCreate
#define EAXDirectSoundCreate ds_shim_EAXDirectSoundCreate
#undef CoUninitialize
#define CoUninitialize ds_shim_CoUninitialize
#undef acmGetVersion
#define acmGetVersion ds_shim_acmGetVersion
#undef acmDriverEnum
#define acmDriverEnum ds_shim_acmDriverEnum
#undef acmDriverDetails
#define acmDriverDetails ds_shim_acmDriverDetailsA
#undef acmMetrics
#define acmMetrics ds_shim_acmMetrics
#undef acmDriverOpen
#define acmDriverOpen ds_shim_acmDriverOpen
#undef acmDriverPriority
#define acmDriverPriority ds_shim_acmDriverPriority
#undef acmDriverClose
#define acmDriverClose ds_shim_acmDriverClose
#undef acmStreamOpen
#define acmStreamOpen ds_shim_acmStreamOpen
#undef acmStreamClose
#define acmStreamClose ds_shim_acmStreamClose
#undef acmStreamSize
#define acmStreamSize ds_shim_acmStreamSize
#undef acmStreamPrepareHeader
#define acmStreamPrepareHeader ds_shim_acmStreamPrepareHeader
#undef acmStreamConvert
#define acmStreamConvert ds_shim_acmStreamConvert
#undef acmStreamUnprepareHeader
#define acmStreamUnprepareHeader ds_shim_acmStreamUnprepareHeader
#undef mmioOpen
#define mmioOpen ds_shim_mmioOpenA
#undef mmioClose
#define mmioClose ds_shim_mmioClose
#undef mmioSeek
#define mmioSeek ds_shim_mmioSeek
#undef mmioRead
#define mmioRead ds_shim_mmioRead
#undef mmioDescend
#define mmioDescend ds_shim_mmioDescend
#undef mmioAscend
#define mmioAscend ds_shim_mmioAscend
#undef mmioGetInfo
#define mmioGetInfo ds_shim_mmioGetInfo
#undef mmioAdvance
#define mmioAdvance ds_shim_mmioAdvance
#undef mmioSetInfo
#define mmioSetInfo ds_shim_mmioSetInfo
#undef timeSetEvent
#define timeSetEvent ds_shim_timeSetEvent
#undef timeKillEvent
#define timeKillEvent ds_shim_timeKillEvent
#undef timeBeginPeriod
#define timeBeginPeriod ds_shim_timeBeginPeriod
#undef timeEndPeriod
#define timeEndPeriod ds_shim_timeEndPeriod
#endif // DS_SHIM_UNIT

#endif // DS_SHIMS
#endif // MODERN_DS_SHIMS_H
