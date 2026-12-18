// sndstream/difftest_world.h - the differential test of the Rust port's module sndstream (round 9, 2026-12-17;
// src/rust/notes/sndstream.md; tools/rust-sndstream-difftest.mjs). Forced into the unit's compile (-include) so the
// unit's mmio / ACM / timer calls reach the test's world, under the names of helper_sound's shims (ds_shim_<API>,
// modern/ds_shims.h). When the unit includes modern/ds_shims.h itself (64-bit builds after round 9's helper commit),
// that header makes the same renames and this one only declares nothing twice. Not original source.
#ifndef SNDSTREAM_DIFFTEST_WORLD_H
#define SNDSTREAM_DIFFTEST_WORLD_H

#include <windows.h>
#include <mmsystem.h>
#include <mmreg.h>
#include <msacm.h>

#if !__has_include("modern/ds_shims.h")
#ifdef __cplusplus
extern "C" {
#endif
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
HMMIO    ds_shim_mmioOpenA(LPSTR path, LPMMIOINFO info, DWORD flags);
MMRESULT ds_shim_mmioClose(HMMIO h, UINT flags);
LONG     ds_shim_mmioSeek(HMMIO h, LONG offset, int origin);
LONG     ds_shim_mmioRead(HMMIO h, HPSTR buf, LONG n);
MMRESULT ds_shim_mmioDescend(HMMIO h, LPMMCKINFO ck, const MMCKINFO *parent, UINT flags);
MMRESULT ds_shim_mmioAscend(HMMIO h, LPMMCKINFO ck, UINT flags);
MMRESULT ds_shim_mmioGetInfo(HMMIO h, LPMMIOINFO info, UINT flags);
MMRESULT ds_shim_mmioAdvance(HMMIO h, LPMMIOINFO info, UINT flags);
MMRESULT ds_shim_mmioSetInfo(HMMIO h, LPCMMIOINFO info, UINT flags);
MMRESULT ds_shim_timeSetEvent(UINT delay, UINT resolution, LPTIMECALLBACK fn, DWORD_PTR user, UINT flags);
MMRESULT ds_shim_timeKillEvent(UINT id);
MMRESULT ds_shim_timeBeginPeriod(UINT period);
MMRESULT ds_shim_timeEndPeriod(UINT period);
#ifdef __cplusplus
}
#endif

#ifdef SNDSTREAM_DIFFTEST_UNIT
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
#endif // SNDSTREAM_DIFFTEST_UNIT
#endif // no modern/ds_shims.h

#endif
