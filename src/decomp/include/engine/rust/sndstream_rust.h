// engine/rust/sndstream_rust.h - the Rust port's module sndstream (round 9, 2026-12-17; src/rust/notes/sndstream.md):
// the C++ reference bodies of vsdk/unnamed_sndstream_0x566560.cpp (cpp_*), the Rust exports (rs_sndstream_*), the
// glue's world calls (sndstream_w_*) and the layout asserts of the structures the Rust mirrors. Not original source.
// Included by the unit and by modern/rust_sndstream.cpp under RUST_SNDSTREAM only.
#ifndef ENGINE_RUST_SNDSTREAM_RUST_H
#define ENGINE_RUST_SNDSTREAM_RUST_H

#include <stddef.h>
#include "vsdk/snd/unnamed_sndstream_0x566560.h"

// ---- the C++ reference bodies (the unit's rename window) ---------------------------------------------------------------
MMRESULT cpp_snd_start_timer(int delay, int stream);
void CALLBACK cpp_snd_timer_proc(UINT id, UINT msg, snd_callback_param user, snd_callback_param dw1, snd_callback_param dw2);
void cpp_snd_stream_kill_timer(snd_stream_slot *s);
unsigned int cpp_snd_stream_get_writable(int stream);
int  cpp_snd_stream_fill_acm(int stream, unsigned int bytes, unsigned int *written);
int  cpp_snd_stream_fill_pcm(int stream, unsigned int bytes, unsigned int *written);
int  cpp_snd_stream_fill_silence(int stream, unsigned int bytes);
void cpp_snd_stream_stop(int stream);
int  cpp_snd_stream_rewind(int stream);
void cpp_snd_stream_service(int stream);
int  cpp_snd_stream_find_free();
int  cpp_snd_stream_start(int buffer, int channel, bool looping);
void cpp_snd_stream_init();
void cpp_snd_stream_close_all();
BOOL CALLBACK cpp_acm_driver_enum_callback(HACMDRIVERID id, snd_callback_param instance, DWORD support);
int  cpp_acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits);
int  cpp_acm_stream_close(HACMSTREAM s);
int  cpp_acm_convert(HACMSTREAM s, void *src, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used, DWORD *src_used);
int  cpp_acm_stream_size(HACMSTREAM s, DWORD dst_bytes);
int  cpp_acm_stream_size_b(HACMSTREAM s, DWORD src_bytes);
int  cpp_acm_init();
void cpp_acm_close();
int  cpp_wav_open(const char *path, int offset, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm, MMCKINFO *riff);
int  cpp_wav_descend_data(HMMIO *h, MMCKINFO *data, MMCKINFO *riff);
int  cpp_wav_read(HMMIO h, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read);
void cpp_wav_close(HMMIO *h);

extern "C" {
// ---- the Rust (src/rust/pathfinding/src/sndstream.rs) ------------------------------------------------------------------
enum { RS_SNDSTREAM_COUNT = 26 };
extern unsigned long long rs_sndstream_counters[RS_SNDSTREAM_COUNT];
extern int rs_sndstream_plant_fault;
MMRESULT rs_sndstream_snd_start_timer(int delay, int stream);
void rs_sndstream_snd_timer_proc(UINT id, UINT msg, snd_callback_param user, snd_callback_param dw1, snd_callback_param dw2);
void rs_sndstream_snd_stream_kill_timer(snd_stream_slot *s);
unsigned int rs_sndstream_snd_stream_get_writable(int stream);
int  rs_sndstream_snd_stream_fill_acm(int stream, unsigned int bytes, unsigned int *written);
int  rs_sndstream_snd_stream_fill_pcm(int stream, unsigned int bytes, unsigned int *written);
int  rs_sndstream_snd_stream_fill_silence(int stream, unsigned int bytes);
void rs_sndstream_snd_stream_stop(int stream);
int  rs_sndstream_snd_stream_rewind(int stream);
void rs_sndstream_snd_stream_service(int stream);
int  rs_sndstream_snd_stream_find_free();
int  rs_sndstream_snd_stream_start(int buffer, int channel, bool looping);
void rs_sndstream_snd_stream_init();
void rs_sndstream_snd_stream_close_all();
BOOL rs_sndstream_acm_driver_enum_callback(HACMDRIVERID id, snd_callback_param instance, DWORD support);
int  rs_sndstream_acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits);
int  rs_sndstream_acm_stream_close(HACMSTREAM s);
int  rs_sndstream_acm_convert(HACMSTREAM s, void *src, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used,
                              DWORD *src_used);
int  rs_sndstream_acm_stream_size(HACMSTREAM s, DWORD dst_bytes);
int  rs_sndstream_acm_stream_size_b(HACMSTREAM s, DWORD src_bytes);
int  rs_sndstream_acm_init();
void rs_sndstream_acm_close();
int  rs_sndstream_wav_open(const char *path, int offset, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm, MMCKINFO *riff);
int  rs_sndstream_wav_descend_data(HMMIO *h, MMCKINFO *data, MMCKINFO *riff);
int  rs_sndstream_wav_read(HMMIO h, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read);
void rs_sndstream_wav_close(HMMIO *h);

// ---- the callbacks the Rust passes to the OS: the public names, as the C++ passes them ----------------------------------
extern LPTIMECALLBACK const sndstream_cb_timer_proc;
extern ACMDRIVERENUMCB const sndstream_cb_enum;

// ---- the calls the shims do not see (the glue's own recorder in check mode): the unit's check build routes its calls
// here too (the #defines at the top of the unit) --------------------------------------------------------------------------
void  sndstream_w_EnterCriticalSection(CRITICAL_SECTION *cs);
void  sndstream_w_LeaveCriticalSection(CRITICAL_SECTION *cs);
void  sndstream_w_InitializeCriticalSection(CRITICAL_SECTION *cs);
void  sndstream_w_DeleteCriticalSection(CRITICAL_SECTION *cs);
HMODULE sndstream_w_LoadLibraryA(const char *name);
BOOL  sndstream_w_FreeLibrary(HMODULE h);
void *sndstream_w_malloc(size_t n);
void  sndstream_w_free(void *p);
}

// ---- the layouts the Rust mirrors (sndstream.rs asserts the same numbers) -----------------------------------------------
#ifdef _WIN64
static_assert(sizeof(snd_stream_slot) == 0x1c, "snd_stream_slot");
static_assert(sizeof(ds_buffer) == 0x270, "ds_buffer (64-bit)");
static_assert(offsetof(ds_buffer, pdsb) == 0x210 && offsetof(ds_buffer, format) == 0x220 &&
              offsetof(ds_buffer, pcm_format) == 0x228 && offsetof(ds_buffer, acm_stream) == 0x230 &&
              offsetof(ds_buffer, hmmio) == 0x238 && offsetof(ds_buffer, data_ck) == 0x240 &&
              offsetof(ds_buffer, riff_ck) == 0x254, "ds_buffer fields (64-bit)");
static_assert(sizeof(ds_channel) == 0x38 && offsetof(ds_channel, pdsb) == 0, "ds_channel (64-bit)");
static_assert(sizeof(MMCKINFO) == 20 && sizeof(WAVEFORMATEX) == 18 && sizeof(PCMWAVEFORMAT) == 16, "wave formats");
static_assert(sizeof(MMIOINFO) == 100 && offsetof(MMIOINFO, pchNext) == 40 && offsetof(MMIOINFO, pchEndRead) == 48,
              "MMIOINFO (pack 1)");
static_assert(sizeof(ACMSTREAMHEADER) == 124 && offsetof(ACMSTREAMHEADER, pbDst) == 40, "ACMSTREAMHEADER (pack 1)");
static_assert(sizeof(ACMDRIVERDETAILSA) == 924 && offsetof(ACMDRIVERDETAILSA, szShortName) == 44 &&
              offsetof(ACMDRIVERDETAILSA, szLongName) == 76, "ACMDRIVERDETAILSA (pack 1)");
static_assert(sizeof(CRITICAL_SECTION) == 40, "CRITICAL_SECTION");
static_assert(sizeof(bool) == 1, "acm_initialized");
#endif

#endif // ENGINE_RUST_SNDSTREAM_RUST_H
