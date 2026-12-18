// engine/rust/ds_layer_rust.h - the Rust port, round 9 (2026-12-17): the module ds_layer, the DirectSound layer
// (vsdk/unnamed_ds_0x55bf90.cpp, vsdk/unnamed_ds3d_0x55ddb0.cpp). Not original code. Notes: src/rust/notes/ds_layer.md.
// Used by the two units' rename windows (with DS_LAYER_UNIT defined first), the glue modern/rust_ds_layer.cpp and the
// difftest (src/rust/pathfinding/src/ds_layer/difftest.cpp).
//
// - The C++ reference bodies cpp_*: in the units, under RUST_DS_LAYER, every one of the 62 ported functions is renamed
//   (DS_LAYER_UNIT below), so the units' own calls go straight to the C++ bodies; the public names are the glue's.
// - The Rust exports rs_ds_layer_* (src/rust/pathfinding/src/ds_layer.rs), declared with the C++ types (same ABI).
// - The world calls of the check build (RUST_DS_LAYER_CHECK): the units' calls out of the module (sndstream's wav_* /
//   acm_* / snd_stream_*, the EAX unit's eax_*, malloc / free, LoadLibrary / FreeLibrary) are #defined to the glue's
//   recorders ds_layer_w_*, the same functions the Rust calls. The device calls go through helper_sound's shims
//   (modern/ds_shims.cpp: proxy objects), which record and replay them themselves.
// - The data stays the C++'s; the x64 layouts the Rust mirrors are asserted below.
#ifndef ENGINE_RUST_DS_LAYER_RUST_H
#define ENGINE_RUST_DS_LAYER_RUST_H

#include <windows.h>
#include <mmsystem.h>
#include <stddef.h>
#include "vsdk/snd/ds.h"
#include "vsdk/snd/unnamed_sndstream_0x566560.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"

// ---- The C++ reference bodies (the units' definitions under RUST_DS_LAYER) ---------------------------------------------
bool cpp_ds_is_3d_buffer(IDirectSoundBuffer *buf);
int cpp_ds_duplicate_buffer(IDirectSoundBuffer *src, int channel);
int cpp_ds_eax_init();
int cpp_ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit);
void cpp_ds_init_buffers();
void cpp_ds_init_channels();
void cpp_ds_channel_init(int channel);
void cpp_ds_init_volume_table();
void cpp_ds_close();
void cpp_ds_close_channels();
void cpp_ds_channel_release(int channel);
void cpp_ds_close_buffers();
void cpp_ds_sound_release(int buffer);
int cpp_ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed);
int cpp_ds_load_buffer_data(int buffer, bool streamed);
int cpp_ds_create_buffer(int buffer);
int cpp_ds_fill_buffer(HMMIO h, MMCKINFO *ck, IDirectSoundBuffer *buf, unsigned int size);
int cpp_ds_get_3d_interface(IDirectSoundBuffer *buf, IDirectSound3DBuffer **out);
int cpp_ds_load_buffer_acm(int buffer);
int cpp_ds_wav_open(int buffer);
int cpp_ds_find_free_buffer(const char *name);
int cpp_ds_find_buffer(const char *name);
void cpp_ds_unload_buffer(int buffer);
int cpp_ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range, float volume, bool looping, int a);
int cpp_ds_volume_to_attenuation(float volume);
int cpp_ds_find_free_channel(int priority);
int cpp_ds_play(int buffer, float volume, float pan, int looping, int a);
int cpp_ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority);
int cpp_ds_stream_open(int buffer, int channel);
int cpp_ds_stream_read_chunk(HMMIO h, MMCKINFO *ck, HACMSTREAM s, IDirectSoundBuffer *buf, unsigned int size);
void cpp_ds_stop(int sig);
void cpp_ds_stop_fade(int sig, int ms);
void cpp_ds_do_frame();
void cpp_ds_channel_update_fade(int channel);
int cpp_ds_channel_is_playing(int channel);
void cpp_ds_pause_all(int all);
void cpp_ds_channel_unpause(int channel);
void cpp_ds_unpause_all();
void cpp_ds_stop_all();
void cpp_ds_set_volume(int sig, float volume);
void cpp_ds_set_pan(int sig, float pan);
void cpp_ds_set_frequency(int sig, unsigned int freq);
bool cpp_ds_is_playing(int sig);
void cpp_ds_get_format(int buffer, int *rate, int *bits, int *channels);
int cpp_ds_get_frequency(int sig, unsigned int *freq);
int cpp_ds_get_channel(int sig);
int cpp_ds_get_num_playing_channels();
IDirectSoundBuffer * cpp_ds_get_primary_buffer();
IKsPropertySet * cpp_ds_get_eax_property_set();
const char * cpp_ds_error_string(HRESULT hr);
bool cpp_ds_is_ds3d_enabled();
bool cpp_ds_is_eax_enabled();
void cpp_ds_disable_eax();
void cpp_ds_set_group_volume(int group, float volume);
float cpp_ds_estimate_duration(int buffer);
void cpp_ds_set_eax_environment(const char *name);
int cpp_ds3d_update_buffer(int channel, float min_range, float max_range, const vector3 *pos, const vector3 *vel);
int cpp_ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient);
void cpp_ds3d_close();
void cpp_ds3d_release_listener();
int cpp_ds3d_init(bool eax);
int cpp_ds3d_init_listener();

// ---- The Rust (ds_layer.rs) -------------------------------------------------------------------------------------------
extern "C" bool rs_ds_layer_ds_is_3d_buffer(IDirectSoundBuffer *buf);
extern "C" int rs_ds_layer_ds_duplicate_buffer(IDirectSoundBuffer *src, int channel);
extern "C" int rs_ds_layer_ds_eax_init();
extern "C" int rs_ds_layer_ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit);
extern "C" void rs_ds_layer_ds_init_buffers();
extern "C" void rs_ds_layer_ds_init_channels();
extern "C" void rs_ds_layer_ds_channel_init(int channel);
extern "C" void rs_ds_layer_ds_init_volume_table();
extern "C" void rs_ds_layer_ds_close();
extern "C" void rs_ds_layer_ds_close_channels();
extern "C" void rs_ds_layer_ds_channel_release(int channel);
extern "C" void rs_ds_layer_ds_close_buffers();
extern "C" void rs_ds_layer_ds_sound_release(int buffer);
extern "C" int rs_ds_layer_ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed);
extern "C" int rs_ds_layer_ds_load_buffer_data(int buffer, bool streamed);
extern "C" int rs_ds_layer_ds_create_buffer(int buffer);
extern "C" int rs_ds_layer_ds_fill_buffer(HMMIO h, MMCKINFO *ck, IDirectSoundBuffer *buf, unsigned int size);
extern "C" int rs_ds_layer_ds_get_3d_interface(IDirectSoundBuffer *buf, IDirectSound3DBuffer **out);
extern "C" int rs_ds_layer_ds_load_buffer_acm(int buffer);
extern "C" int rs_ds_layer_ds_wav_open(int buffer);
extern "C" int rs_ds_layer_ds_find_free_buffer(const char *name);
extern "C" int rs_ds_layer_ds_find_buffer(const char *name);
extern "C" void rs_ds_layer_ds_unload_buffer(int buffer);
extern "C" int rs_ds_layer_ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range, float volume, bool looping, int a);
extern "C" int rs_ds_layer_ds_volume_to_attenuation(float volume);
extern "C" int rs_ds_layer_ds_find_free_channel(int priority);
extern "C" int rs_ds_layer_ds_play(int buffer, float volume, float pan, int looping, int a);
extern "C" int rs_ds_layer_ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority);
extern "C" int rs_ds_layer_ds_stream_open(int buffer, int channel);
extern "C" int rs_ds_layer_ds_stream_read_chunk(HMMIO h, MMCKINFO *ck, HACMSTREAM s, IDirectSoundBuffer *buf, unsigned int size);
extern "C" void rs_ds_layer_ds_stop(int sig);
extern "C" void rs_ds_layer_ds_stop_fade(int sig, int ms);
extern "C" void rs_ds_layer_ds_do_frame();
extern "C" void rs_ds_layer_ds_channel_update_fade(int channel);
extern "C" int rs_ds_layer_ds_channel_is_playing(int channel);
extern "C" void rs_ds_layer_ds_pause_all(int all);
extern "C" void rs_ds_layer_ds_channel_unpause(int channel);
extern "C" void rs_ds_layer_ds_unpause_all();
extern "C" void rs_ds_layer_ds_stop_all();
extern "C" void rs_ds_layer_ds_set_volume(int sig, float volume);
extern "C" void rs_ds_layer_ds_set_pan(int sig, float pan);
extern "C" void rs_ds_layer_ds_set_frequency(int sig, unsigned int freq);
extern "C" bool rs_ds_layer_ds_is_playing(int sig);
extern "C" void rs_ds_layer_ds_get_format(int buffer, int *rate, int *bits, int *channels);
extern "C" int rs_ds_layer_ds_get_frequency(int sig, unsigned int *freq);
extern "C" int rs_ds_layer_ds_get_channel(int sig);
extern "C" int rs_ds_layer_ds_get_num_playing_channels();
extern "C" IDirectSoundBuffer * rs_ds_layer_ds_get_primary_buffer();
extern "C" IKsPropertySet * rs_ds_layer_ds_get_eax_property_set();
extern "C" const char * rs_ds_layer_ds_error_string(HRESULT hr);
extern "C" bool rs_ds_layer_ds_is_ds3d_enabled();
extern "C" bool rs_ds_layer_ds_is_eax_enabled();
extern "C" void rs_ds_layer_ds_disable_eax();
extern "C" void rs_ds_layer_ds_set_group_volume(int group, float volume);
extern "C" float rs_ds_layer_ds_estimate_duration(int buffer);
extern "C" void rs_ds_layer_ds_set_eax_environment(const char *name);
extern "C" int rs_ds_layer_ds3d_update_buffer(int channel, float min_range, float max_range, const vector3 *pos, const vector3 *vel);
extern "C" int rs_ds_layer_ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient);
extern "C" void rs_ds_layer_ds3d_close();
extern "C" void rs_ds_layer_ds3d_release_listener();
extern "C" int rs_ds_layer_ds3d_init(bool eax);
extern "C" int rs_ds_layer_ds3d_init_listener();
extern "C" unsigned long long rs_ds_layer_counters[63];   // 62 functions, then the event E_SETFREQ_NO_CHANNEL
extern "C" int rs_ds_layer_plant_fault;

// ---- The world outside the module (modern/rust_ds_layer.cpp; recorded and replayed in check mode) -----------------------
extern "C" {
void *ds_layer_w_load_dsound();
void ds_layer_w_free_library(void *h);
void *ds_layer_w_malloc(size_t n);
void ds_layer_w_free(void *p);
int ds_layer_w_wav_open(const char *path, int offset, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm, MMCKINFO *riff);
int ds_layer_w_wav_descend_data(HMMIO *h, MMCKINFO *data, MMCKINFO *riff);
int ds_layer_w_wav_read(HMMIO h, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read);
void ds_layer_w_wav_close(HMMIO *h);
int ds_layer_w_acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits);
int ds_layer_w_acm_stream_close(HACMSTREAM s);
int ds_layer_w_acm_stream_size(HACMSTREAM s, DWORD dst_bytes);
int ds_layer_w_acm_stream_size_b(HACMSTREAM s, DWORD src_bytes);
int ds_layer_w_acm_convert(HACMSTREAM s, void *src, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used,
                           DWORD *src_used);
void ds_layer_w_acm_close();
void ds_layer_w_snd_stream_init();
void ds_layer_w_snd_stream_close_all();
void ds_layer_w_snd_stream_stop(int stream);
int ds_layer_w_snd_stream_start(int buffer, int channel, bool looping);
int ds_layer_w_eax_init();
void ds_layer_w_eax_close();
void ds_layer_w_eax_buffer_init(IUnknown *buffer);
int ds_layer_w_eax_set_environment_by_name(const char *name);
// not recorded (the same on both sides)
void ds_layer_lock();
void ds_layer_unlock();
void ds_layer_rt_set_timeout(int *t, int ms);
bool ds_layer_rt_elapsed(int *t);
}

// ---- The layouts the Rust mirrors (x64) ---------------------------------------------------------------------------------
#ifdef _WIN64
static_assert(sizeof(MMCKINFO) == 20 && sizeof(WAVEFORMATEX) == 18, "ds_layer.rs Mmckinfo / WaveFormatEx");
static_assert(sizeof(ds_buffer) == 624 && offsetof(ds_buffer, offset) == 512 && offsetof(ds_buffer, pdsb) == 528 &&
              offsetof(ds_buffer, hmmio) == 568 && offsetof(ds_buffer, data_ck) == 576 &&
              offsetof(ds_buffer, riff_ck) == 596 && offsetof(ds_buffer, ref_count) == 616, "ds_layer.rs DsBuffer");
static_assert(sizeof(ds_channel) == 56 && offsetof(ds_channel, buffer) == 16 && offsetof(ds_channel, fade_timer) == 44 &&
              offsetof(ds_channel, flags) == 48 && sizeof(RealtimeTimer) == 4, "ds_layer.rs DsChannel");
static_assert(sizeof(snd_stream_slot) == 28, "ds_layer.rs SndStreamSlot");
static_assert(sizeof(DSBUFFERDESC) == 40 && offsetof(DSBUFFERDESC, lpwfxFormat) == 16 && sizeof(DSBCAPS) == 20,
              "ds_layer.rs DsBufferDesc / DsbCaps");
static_assert(sizeof(matrix) == 36 && sizeof(vector3) == 12, "ds_layer.rs Matrix / Vector3");
#endif

#endif // ENGINE_RUST_DS_LAYER_RUST_H

// ---- The units' rename window (included by the units with DS_LAYER_UNIT defined) -----------------------------------------
#if defined(DS_LAYER_UNIT) && !defined(DS_LAYER_UNIT_DONE)
#define DS_LAYER_UNIT_DONE
#define ds_is_3d_buffer cpp_ds_is_3d_buffer
#define ds_duplicate_buffer cpp_ds_duplicate_buffer
#define ds_eax_init cpp_ds_eax_init
#define ds_init cpp_ds_init
#define ds_init_buffers cpp_ds_init_buffers
#define ds_init_channels cpp_ds_init_channels
#define ds_channel_init cpp_ds_channel_init
#define ds_init_volume_table cpp_ds_init_volume_table
#define ds_close cpp_ds_close
#define ds_close_channels cpp_ds_close_channels
#define ds_channel_release cpp_ds_channel_release
#define ds_close_buffers cpp_ds_close_buffers
#define ds_sound_release cpp_ds_sound_release
#define ds_load_buffer cpp_ds_load_buffer
#define ds_load_buffer_data cpp_ds_load_buffer_data
#define ds_create_buffer cpp_ds_create_buffer
#define ds_fill_buffer cpp_ds_fill_buffer
#define ds_get_3d_interface cpp_ds_get_3d_interface
#define ds_load_buffer_acm cpp_ds_load_buffer_acm
#define ds_wav_open cpp_ds_wav_open
#define ds_find_free_buffer cpp_ds_find_free_buffer
#define ds_find_buffer cpp_ds_find_buffer
#define ds_unload_buffer cpp_ds_unload_buffer
#define ds_play_3d cpp_ds_play_3d
#define ds_volume_to_attenuation cpp_ds_volume_to_attenuation
#define ds_find_free_channel cpp_ds_find_free_channel
#define ds_play cpp_ds_play
#define ds_play_streamed cpp_ds_play_streamed
#define ds_stream_open cpp_ds_stream_open
#define ds_stream_read_chunk cpp_ds_stream_read_chunk
#define ds_stop cpp_ds_stop
#define ds_stop_fade cpp_ds_stop_fade
#define ds_do_frame cpp_ds_do_frame
#define ds_channel_update_fade cpp_ds_channel_update_fade
#define ds_channel_is_playing cpp_ds_channel_is_playing
#define ds_pause_all cpp_ds_pause_all
#define ds_channel_unpause cpp_ds_channel_unpause
#define ds_unpause_all cpp_ds_unpause_all
#define ds_stop_all cpp_ds_stop_all
#define ds_set_volume cpp_ds_set_volume
#define ds_set_pan cpp_ds_set_pan
#define ds_set_frequency cpp_ds_set_frequency
#define ds_is_playing cpp_ds_is_playing
#define ds_get_format cpp_ds_get_format
#define ds_get_frequency cpp_ds_get_frequency
#define ds_get_channel cpp_ds_get_channel
#define ds_get_num_playing_channels cpp_ds_get_num_playing_channels
#define ds_get_primary_buffer cpp_ds_get_primary_buffer
#define ds_get_eax_property_set cpp_ds_get_eax_property_set
#define ds_error_string cpp_ds_error_string
#define ds_is_ds3d_enabled cpp_ds_is_ds3d_enabled
#define ds_is_eax_enabled cpp_ds_is_eax_enabled
#define ds_disable_eax cpp_ds_disable_eax
#define ds_set_group_volume cpp_ds_set_group_volume
#define ds_estimate_duration cpp_ds_estimate_duration
#define ds_set_eax_environment cpp_ds_set_eax_environment
#define ds3d_update_buffer cpp_ds3d_update_buffer
#define ds3d_update_listener cpp_ds3d_update_listener
#define ds3d_close cpp_ds3d_close
#define ds3d_release_listener cpp_ds3d_release_listener
#define ds3d_init cpp_ds3d_init
#define ds3d_init_listener cpp_ds3d_init_listener
#ifdef RUST_DS_LAYER_CHECK
// the check build's world calls: to the glue's recorders
#define malloc ds_layer_w_malloc
#define free ds_layer_w_free
#undef LoadLibrary
#define LoadLibrary(name) ((HMODULE)ds_layer_w_load_dsound())
#define FreeLibrary(h) ds_layer_w_free_library(h)
#define wav_open ds_layer_w_wav_open
#define wav_descend_data ds_layer_w_wav_descend_data
#define wav_read ds_layer_w_wav_read
#define wav_close ds_layer_w_wav_close
#define acm_stream_open ds_layer_w_acm_stream_open
#define acm_stream_close ds_layer_w_acm_stream_close
#define acm_stream_size ds_layer_w_acm_stream_size
#define acm_stream_size_b ds_layer_w_acm_stream_size_b
#define acm_convert ds_layer_w_acm_convert
#define acm_close ds_layer_w_acm_close
#define snd_stream_init ds_layer_w_snd_stream_init
#define snd_stream_close_all ds_layer_w_snd_stream_close_all
#define snd_stream_stop ds_layer_w_snd_stream_stop
#define snd_stream_start ds_layer_w_snd_stream_start
#define eax_init ds_layer_w_eax_init
#define eax_close ds_layer_w_eax_close
#define eax_buffer_init ds_layer_w_eax_buffer_init
#define eax_set_environment_by_name ds_layer_w_eax_set_environment_by_name
#endif
#endif
