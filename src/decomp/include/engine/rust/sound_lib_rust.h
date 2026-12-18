// engine/rust/sound_lib_rust.h - the Rust port, round 9 (2026-12-17; src/rust/notes/sound_lib.md): the module
// sound_lib, the sound library's snd_* layer (vsdk/unnamed_snd_0x5204c0.cpp) and EAX (vsdk/unnamed_eax_0x521e40.cpp)
// in Rust (src/rust/pathfinding/src/sound_lib.rs). Not original source. Only builds with RUST_SOUND_LIB see it.
//
// Three parts, picked by SOUND_LIB_PART:
//   1 (the two units, first thing after modern/sound_trace.h): the renames of the ported C++ bodies to
//     sound_lib_cpp_<name>. sound_trace.h has named the game-facing ones cpp_<name>, and modern/sound_trace.cpp's
//     wrappers call cpp_<name>: for a ported one modern/rust_sound_lib.cpp now defines cpp_<name> (the Rust, or the
//     check), the others' public names likewise. Functions not ported or left in C++ keep their names.
//   2 (the two units, after their includes, check build only): the units' world calls (ds_*, ds3d_*,
//     sound_emitters_init, GetVersionEx, atexit; EAX's ds_get_eax_property_set / ds_disable_eax) go to the glue's
//     recorder sound_lib_w_*: in a compared call the C++ makes them for real and they are recorded, the Rust's same
//     calls are replayed from the record and never made (no sound plays twice, no buffer is made twice).
//   none (the glue, the difftest): the declarations.
#if SOUND_LIB_PART == 1

#ifdef SOUND_TRACE_UNIT_SND
// Wrapped by sound_trace.h (cpp_<name> there), ported: 32.
#undef snd_init
#define snd_init sound_lib_cpp_snd_init
#undef snd_get_handle
#define snd_get_handle sound_lib_cpp_snd_get_handle
#undef snd_unload
#define snd_unload sound_lib_cpp_snd_unload
#undef snd_free
#define snd_free sound_lib_cpp_snd_free
#undef snd_level_page_in
#define snd_level_page_in sound_lib_cpp_snd_level_page_in
#undef snd_level_release
#define snd_level_release sound_lib_cpp_snd_level_release
#undef snd_play
#define snd_play sound_lib_cpp_snd_play
#undef snd_play_looping
#define snd_play_looping sound_lib_cpp_snd_play_looping
#undef snd_play_streamed
#define snd_play_streamed sound_lib_cpp_snd_play_streamed
#undef snd_play_streamed_looping
#define snd_play_streamed_looping sound_lib_cpp_snd_play_streamed_looping
#undef snd_play_3d
#define snd_play_3d sound_lib_cpp_snd_play_3d
#undef snd_stop
#define snd_stop sound_lib_cpp_snd_stop
#undef snd_stop_all
#define snd_stop_all sound_lib_cpp_snd_stop_all
#undef snd_stop_fade
#define snd_stop_fade sound_lib_cpp_snd_stop_fade
#undef snd_is_playing
#define snd_is_playing sound_lib_cpp_snd_is_playing
#undef snd_set_volume
#define snd_set_volume sound_lib_cpp_snd_set_volume
#undef snd_set_pan
#define snd_set_pan sound_lib_cpp_snd_set_pan
#undef snd_set_frequency
#define snd_set_frequency sound_lib_cpp_snd_set_frequency
#undef snd_get_frequency
#define snd_get_frequency sound_lib_cpp_snd_get_frequency
#undef snd_set_group_volume
#define snd_set_group_volume sound_lib_cpp_snd_set_group_volume
#undef snd_change_listener
#define snd_change_listener sound_lib_cpp_snd_change_listener
#undef snd_do_frame
#define snd_do_frame sound_lib_cpp_snd_do_frame
#undef snd_pause_all
#define snd_pause_all sound_lib_cpp_snd_pause_all
#undef snd_unpause_all
#define snd_unpause_all sound_lib_cpp_snd_unpause_all
#undef snd_calc_volume_3d
#define snd_calc_volume_3d sound_lib_cpp_snd_calc_volume_3d
#undef sound_emitter_calc_volume
#define sound_emitter_calc_volume sound_lib_cpp_sound_emitter_calc_volume
#undef snd_calc_pan
#define snd_calc_pan sound_lib_cpp_snd_calc_pan
#undef sound_emitter_calc_pan
#define sound_emitter_calc_pan sound_lib_cpp_sound_emitter_calc_pan
#undef sound_emitter_calc_doppler
#define sound_emitter_calc_doppler sound_lib_cpp_sound_emitter_calc_doppler
#undef sound_emitter_calc_doppler_segment
#define sound_emitter_calc_doppler_segment sound_lib_cpp_sound_emitter_calc_doppler_segment
#undef snd_is_eax_enabled
#define snd_is_eax_enabled sound_lib_cpp_snd_is_eax_enabled
#undef snd_set_eax_environment
#define snd_set_eax_environment sound_lib_cpp_snd_set_eax_environment
// Not wrapped, ported: 10 (and the unit's static snd_params_equal, which keeps its name: the Rust has its own).
#define snd_init_sounds sound_lib_cpp_snd_init_sounds
#define snd_init_group_volumes sound_lib_cpp_snd_init_group_volumes
#define snd_close sound_lib_cpp_snd_close
#define snd_get_volume sound_lib_cpp_snd_get_volume
#define snd_get_format sound_lib_cpp_snd_get_format
#define snd_get_sound sound_lib_cpp_snd_get_sound
#define snd_get_sound_info sound_lib_cpp_snd_get_sound_info
#define sounds_parse_entry sound_lib_cpp_sounds_parse_entry
#define snd_is_ds3d_enabled sound_lib_cpp_snd_is_ds3d_enabled
#define snd_calc_rolloff sound_lib_cpp_snd_calc_rolloff
#endif // SOUND_TRACE_UNIT_SND

#ifdef SOUND_TRACE_UNIT_EAX
// Wrapped, ported: 5.
#undef eax_mute_reverb
#define eax_mute_reverb sound_lib_cpp_eax_mute_reverb
#undef eax_restore_reverb
#define eax_restore_reverb sound_lib_cpp_eax_restore_reverb
#undef eax_save_props
#define eax_save_props sound_lib_cpp_eax_save_props
#undef eax_load_props
#define eax_load_props sound_lib_cpp_eax_load_props
#undef eax_set_listener_props
#define eax_set_listener_props sound_lib_cpp_eax_set_listener_props
// Not wrapped, ported: 6.
#define eax_set_environment sound_lib_cpp_eax_set_environment
#define eax_set_environment_by_name sound_lib_cpp_eax_set_environment_by_name
#define eax_close sound_lib_cpp_eax_close
#define eax_init sound_lib_cpp_eax_init
#define eax_buffer_init sound_lib_cpp_eax_buffer_init
#define eax_get_listener_props sound_lib_cpp_eax_get_listener_props
#endif // SOUND_TRACE_UNIT_EAX

#elif SOUND_LIB_PART == 2

#undef SOUND_LIB_PART
#include "engine/rust/sound_lib_rust.h"
#ifdef SOUND_TRACE_UNIT_SND
#define ds_init sound_lib_w_ds_init
#define ds_close sound_lib_w_ds_close
#define ds3d_update_listener sound_lib_w_ds3d_update_listener
#define ds_do_frame sound_lib_w_ds_do_frame
#define ds_pause_all sound_lib_w_ds_pause_all
#define ds_unpause_all sound_lib_w_ds_unpause_all
#define ds_load_buffer sound_lib_w_ds_load_buffer
#define ds_unload_buffer sound_lib_w_ds_unload_buffer
#define ds_play sound_lib_w_ds_play
#define ds_play_streamed sound_lib_w_ds_play_streamed
#define ds_play_3d sound_lib_w_ds_play_3d
#define ds_stop sound_lib_w_ds_stop
#define ds_stop_all sound_lib_w_ds_stop_all
#define ds_stop_fade sound_lib_w_ds_stop_fade
#define ds_is_playing sound_lib_w_ds_is_playing
#define ds_set_volume sound_lib_w_ds_set_volume
#define ds_set_pan sound_lib_w_ds_set_pan
#define ds_set_frequency sound_lib_w_ds_set_frequency
#define ds_get_frequency sound_lib_w_ds_get_frequency
#define ds_get_format sound_lib_w_ds_get_format
#define ds_set_group_volume sound_lib_w_ds_set_group_volume
#define ds_get_num_playing_channels sound_lib_w_ds_get_num_playing_channels
#define ds_is_ds3d_enabled sound_lib_w_ds_is_ds3d_enabled
#define ds_is_eax_enabled sound_lib_w_ds_is_eax_enabled
#define ds_estimate_duration sound_lib_w_ds_estimate_duration
#define ds_set_eax_environment sound_lib_w_ds_set_eax_environment
#define sound_emitters_init sound_lib_w_sound_emitters_init
#undef GetVersionEx
#define GetVersionEx sound_lib_w_GetVersionEx
#define atexit sound_lib_w_atexit
#endif
#ifdef SOUND_TRACE_UNIT_EAX
#define ds_get_eax_property_set sound_lib_w_ds_get_eax_property_set
#define ds_disable_eax sound_lib_w_ds_disable_eax
#endif

#else // the declarations

#ifndef ENGINE_RUST_SOUND_LIB_RUST_H
#define ENGINE_RUST_SOUND_LIB_RUST_H

#include <windows.h>
#include <stddef.h>
#include <stdio.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/snd/ds.h"

struct snd_sound;
class TextFile;

// The layouts the Rust mirrors (sound_lib.rs asserts the same).
static_assert(sizeof(vector3) == 12, "vector3");
static_assert(sizeof(matrix) == 36, "matrix: rvec, uvec, fvec");
static_assert(sizeof(EAXLISTENERPROPERTIES) == 0x38, "EAXLISTENERPROPERTIES");

// The function indexes (the glue's names, the Rust's counters), in unit order.
#define SOUND_LIB_FUNCTIONS(X)                                                                                         \
    X(SND_PARAMS_EQUAL, "snd_params_equal") X(SND_INIT, "snd_init") X(SND_INIT_SOUNDS, "snd_init_sounds")             \
    X(SND_INIT_GROUP_VOLUMES, "snd_init_group_volumes") X(SND_CLOSE, "snd_close")                                     \
    X(SND_CHANGE_LISTENER, "snd_change_listener") X(SND_DO_FRAME, "snd_do_frame") X(SND_PAUSE_ALL, "snd_pause_all")   \
    X(SND_UNPAUSE_ALL, "snd_unpause_all") X(SND_GET_HANDLE, "snd_get_handle") X(SND_UNLOAD, "snd_unload")             \
    X(SND_FREE, "snd_free") X(SND_LEVEL_PAGE_IN, "snd_level_page_in") X(SND_LEVEL_RELEASE, "snd_level_release")       \
    X(SND_PLAY, "snd_play") X(SND_GET_VOLUME, "snd_get_volume") X(SND_PLAY_LOOPING, "snd_play_looping")               \
    X(SND_PLAY_STREAMED, "snd_play_streamed") X(SND_PLAY_STREAMED_LOOPING, "snd_play_streamed_looping")               \
    X(SND_CALC_VOLUME_3D, "snd_calc_volume_3d") X(SOUND_EMITTER_CALC_VOLUME, "sound_emitter_calc_volume")             \
    X(SND_CALC_PAN, "snd_calc_pan") X(SOUND_EMITTER_CALC_PAN, "sound_emitter_calc_pan")                               \
    X(SOUND_EMITTER_CALC_DOPPLER, "sound_emitter_calc_doppler")                                                       \
    X(SOUND_EMITTER_CALC_DOPPLER_SEGMENT, "sound_emitter_calc_doppler_segment") X(SND_PLAY_3D, "snd_play_3d")         \
    X(SND_STOP, "snd_stop") X(SND_STOP_ALL, "snd_stop_all") X(SND_STOP_FADE, "snd_stop_fade")                         \
    X(SND_IS_PLAYING, "snd_is_playing") X(SND_SET_VOLUME, "snd_set_volume") X(SND_SET_PAN, "snd_set_pan")             \
    X(SND_SET_FREQUENCY, "snd_set_frequency") X(SND_GET_FREQUENCY, "snd_get_frequency")                               \
    X(SND_GET_FORMAT, "snd_get_format") X(SND_SET_GROUP_VOLUME, "snd_set_group_volume")                               \
    X(SND_GET_SOUND, "snd_get_sound") X(SND_GET_SOUND_INFO, "snd_get_sound_info")                                     \
    X(SOUNDS_PARSE_ENTRY, "sounds_parse_entry") X(SND_IS_DS3D_ENABLED, "snd_is_ds3d_enabled")                         \
    X(SND_IS_EAX_ENABLED, "snd_is_eax_enabled") X(SND_CALC_ROLLOFF, "snd_calc_rolloff")                               \
    X(SND_SET_EAX_ENVIRONMENT, "snd_set_eax_environment")                                                             \
    X(EAX_SET_ENVIRONMENT, "eax_set_environment") X(EAX_SET_ENVIRONMENT_BY_NAME, "eax_set_environment_by_name")       \
    X(EAX_CLOSE, "eax_close") X(EAX_INIT, "eax_init") X(EAX_BUFFER_INIT, "eax_buffer_init")                           \
    X(EAX_MUTE_REVERB, "eax_mute_reverb") X(EAX_RESTORE_REVERB, "eax_restore_reverb")                                 \
    X(EAX_SAVE_PROPS, "eax_save_props") X(EAX_GET_LISTENER_PROPS, "eax_get_listener_props")                           \
    X(EAX_LOAD_PROPS, "eax_load_props") X(EAX_SET_LISTENER_PROPS, "eax_set_listener_props")
#define SOUND_LIB_ENUM(id, name) SL_##id,
enum { SOUND_LIB_FUNCTIONS(SOUND_LIB_ENUM) SL_COUNT };
#undef SOUND_LIB_ENUM
// Counter slots after the functions: events.
enum { SL_EV_OFF_THREAD = SL_COUNT, SL_EV_NESTED, SL_EV_EAX_DEVICE, SL_EV_RECORD_FULL, SL_COUNTERS };
static_assert(SL_COUNT == 54, "54 ported functions (sound_lib.rs C_COUNT)");

extern "C" {
// ---- The Rust (src/rust/pathfinding/src/sound_lib.rs) -----------------------------------------------------------------
extern unsigned long long rs_sound_lib_counters[SL_COUNTERS];
// The glue's (read by the Rust): the acceptance's planted fault (SOUND_LIB_PLANT_FAULT), FIXED_BUILD (snd_play_3d's K260).
extern int sound_lib_plant_fault;
extern int sound_lib_fixed_build;
int   rs_sound_lib_snd_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound,
                            bool dsinit);
void  rs_sound_lib_snd_init_sounds();
void  rs_sound_lib_snd_init_group_volumes();
void  rs_sound_lib_snd_close();
void  rs_sound_lib_snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient);
void  rs_sound_lib_snd_do_frame();
void  rs_sound_lib_snd_pause_all(int a, int b);
void  rs_sound_lib_snd_unpause_all();
int   rs_sound_lib_snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group,
                                  bool from_start);
void  rs_sound_lib_snd_unload(int handle);
void  rs_sound_lib_snd_free(int handle);
void  rs_sound_lib_snd_level_page_in();
void  rs_sound_lib_snd_level_release();
int   rs_sound_lib_snd_play(int handle, float volume, float pan, int a, int unused);
float rs_sound_lib_snd_get_volume(int handle, float scale);
int   rs_sound_lib_snd_play_looping(int handle, float volume, float pan, int a, int unused);
int   rs_sound_lib_snd_play_streamed(int handle, float volume, float pan);
int   rs_sound_lib_snd_play_streamed_looping(int handle, float volume, float pan);
float rs_sound_lib_snd_calc_volume_3d(int handle, const vector3 *pos, float scale);
float rs_sound_lib_sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale);
float rs_sound_lib_snd_calc_pan(const vector3 *pos);
float rs_sound_lib_sound_emitter_calc_pan(const vector3 *a, const vector3 *b);
int   rs_sound_lib_sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel);
int   rs_sound_lib_sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel);
int   rs_sound_lib_snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused);
void  rs_sound_lib_snd_stop(int sig);
void  rs_sound_lib_snd_stop_all();
void  rs_sound_lib_snd_stop_fade(int sig, int ms);
bool  rs_sound_lib_snd_is_playing(int sig);
void  rs_sound_lib_snd_set_volume(int sig, float volume);
void  rs_sound_lib_snd_set_pan(int sig, float pan);
void  rs_sound_lib_snd_set_frequency(int sig, int freq);
int   rs_sound_lib_snd_get_frequency(int sig, unsigned int *freq);
void  rs_sound_lib_snd_get_format(int handle, int *a, int *b, int *c);
void  rs_sound_lib_snd_set_group_volume(int group, float volume);
snd_sound *rs_sound_lib_snd_get_sound(int handle);
int   rs_sound_lib_snd_get_sound_info(int handle, snd_sound *out);
void  rs_sound_lib_sounds_parse_entry(TextFile *tf, int index);
bool  rs_sound_lib_snd_is_ds3d_enabled();
bool  rs_sound_lib_snd_is_eax_enabled();
float rs_sound_lib_snd_calc_rolloff(float min_range, float rolloff, float volume);
void  rs_sound_lib_snd_set_eax_environment(const char *name);
int   rs_sound_lib_eax_set_environment(int env);
int   rs_sound_lib_eax_set_environment_by_name(const char *name);
void  rs_sound_lib_eax_close();
int   rs_sound_lib_eax_init();
void  rs_sound_lib_eax_buffer_init(IUnknown *buffer);
void  rs_sound_lib_eax_mute_reverb();
void  rs_sound_lib_eax_restore_reverb();
int   rs_sound_lib_eax_save_props(const char *filename);
void  rs_sound_lib_eax_get_listener_props(EAXLISTENERPROPERTIES *props);
int   rs_sound_lib_eax_load_props(const char *filename);
void  rs_sound_lib_eax_set_listener_props(EAXLISTENERPROPERTIES *props);

// ---- The world calls (modern/rust_sound_lib.cpp): the recorder. The units call them in the check build (part 2), the
// Rust always. Outside a compared call each is the plain call. ---------------------------------------------------------
int   sound_lib_w_ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit);
void  sound_lib_w_ds_close();
int   sound_lib_w_ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient);
void  sound_lib_w_ds_do_frame();
void  sound_lib_w_ds_pause_all(int all);
void  sound_lib_w_ds_unpause_all();
int   sound_lib_w_ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed);
void  sound_lib_w_ds_unload_buffer(int buffer);
int   sound_lib_w_ds_play(int buffer, float volume, float pan, int looping, int a);
int   sound_lib_w_ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority);
int   sound_lib_w_ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range,
                             float volume, bool looping, int a);
void  sound_lib_w_ds_stop(int sig);
void  sound_lib_w_ds_stop_all();
void  sound_lib_w_ds_stop_fade(int sig, int ms);
bool  sound_lib_w_ds_is_playing(int sig);
void  sound_lib_w_ds_set_volume(int sig, float volume);
void  sound_lib_w_ds_set_pan(int sig, float pan);
void  sound_lib_w_ds_set_frequency(int sig, unsigned int freq);
int   sound_lib_w_ds_get_frequency(int sig, unsigned int *freq);
void  sound_lib_w_ds_get_format(int buffer, int *rate, int *bits, int *channels);
void  sound_lib_w_ds_set_group_volume(int group, float volume);
int   sound_lib_w_ds_get_num_playing_channels();
bool  sound_lib_w_ds_is_ds3d_enabled();
bool  sound_lib_w_ds_is_eax_enabled();
float sound_lib_w_ds_estimate_duration(int buffer);
void  sound_lib_w_ds_set_eax_environment(const char *name);
IKsPropertySet *sound_lib_w_ds_get_eax_property_set();
void  sound_lib_w_ds_disable_eax();
int   sound_lib_w_sound_emitters_init();
BOOL  sound_lib_w_GetVersionEx(OSVERSIONINFOA *vi);
int   sound_lib_w_atexit(void (*fn)());   // registers the public snd_close, whatever fn is (the only use)

// ---- The other shims for the Rust (not recorded: reads, or run on both sides) ------------------------------------------
bool  sound_lib_nosound_found();                       // cmdline_param_nosound.found()
int   sound_lib_snd_load(int handle, bool streamed);   // the C++ body (left in C++: a File local), not the public name
bool  sound_lib_snd_file_exists(const char *name);     // the C++ (left in C++: a File local)
void  sound_lib_name_too_long(const char *name);       // sprintf(string_buffer, "Sound filename %s too long\n", name)
float sound_lib_v3_normalized_dir(vector3 *out, const vector3 *a, const vector3 *b);
void  sound_lib_v3_normalize(vector3 *v);                 // vector3::normalize (sound_emitter_calc_volume's local)
float sound_lib_ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest);
int   sound_lib_tf_parse_string(TextFile *tf, char *dest, int size, char open_quote, char close_quote);
float sound_lib_tf_parse_float(TextFile *tf);
// EAX: the property set's methods (in the 64-bit build the objects are helper_sound's proxies, so these reach
// ds_shim_ksps_* and are logged by DsTrace). set: 0 = listener properties, 1 = buffer properties.
long  sound_lib_ks_set(IKsPropertySet *ps, int set, unsigned long id, void *data, unsigned long len);
long  sound_lib_ks_get(IKsPropertySet *ps, int set, unsigned long id, void *data, unsigned long len,
                       unsigned long *returned);
long  sound_lib_ks_query_support(IKsPropertySet *ps, int set, unsigned long id, unsigned long *support);
unsigned long sound_lib_ks_release(IKsPropertySet *ps);
long  sound_lib_unknown_query_ks(IUnknown *obj, IKsPropertySet **out);
// eax_save_props / eax_load_props's file.
FILE *sound_lib_fopen(const char *name, const char *mode);
int   sound_lib_fclose(FILE *f);
void  sound_lib_fprintf_d(FILE *f, int v);             // "%d\n"
void  sound_lib_fprintf_f(FILE *f, float v);           // "%f\n" (the float promoted to double)
void  sound_lib_fscanf_d(FILE *f, int *v);             // "%d\n"
void  sound_lib_fscanf_f(FILE *f, float *v);           // "%f\n"
}

// ---- The C++ reference bodies (the units, renamed by part 1) ---------------------------------------------------------
int   sound_lib_cpp_snd_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound,
                             bool dsinit);
void  sound_lib_cpp_snd_init_sounds();
void  sound_lib_cpp_snd_init_group_volumes();
void  sound_lib_cpp_snd_close();
void  sound_lib_cpp_snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient);
void  sound_lib_cpp_snd_do_frame();
void  sound_lib_cpp_snd_pause_all(int a, int b);
void  sound_lib_cpp_snd_unpause_all();
int   sound_lib_cpp_snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group,
                                   bool from_start);
void  sound_lib_cpp_snd_unload(int handle);
void  sound_lib_cpp_snd_free(int handle);
void  sound_lib_cpp_snd_level_page_in();
void  sound_lib_cpp_snd_level_release();
int   sound_lib_cpp_snd_play(int handle, float volume, float pan, int a, int unused);
float sound_lib_cpp_snd_get_volume(int handle, float scale);
int   sound_lib_cpp_snd_play_looping(int handle, float volume, float pan, int a, int unused);
int   sound_lib_cpp_snd_play_streamed(int handle, float volume, float pan);
int   sound_lib_cpp_snd_play_streamed_looping(int handle, float volume, float pan);
float sound_lib_cpp_snd_calc_volume_3d(int handle, const vector3 *pos, float scale);
float sound_lib_cpp_sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale);
float sound_lib_cpp_snd_calc_pan(const vector3 *pos);
float sound_lib_cpp_sound_emitter_calc_pan(const vector3 *a, const vector3 *b);
int   sound_lib_cpp_sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel);
int   sound_lib_cpp_sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel);
int   sound_lib_cpp_snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused);
void  sound_lib_cpp_snd_stop(int sig);
void  sound_lib_cpp_snd_stop_all();
void  sound_lib_cpp_snd_stop_fade(int sig, int ms);
bool  sound_lib_cpp_snd_is_playing(int sig);
void  sound_lib_cpp_snd_set_volume(int sig, float volume);
void  sound_lib_cpp_snd_set_pan(int sig, float pan);
void  sound_lib_cpp_snd_set_frequency(int sig, int freq);
int   sound_lib_cpp_snd_get_frequency(int sig, unsigned int *freq);
void  sound_lib_cpp_snd_get_format(int handle, int *a, int *b, int *c);
void  sound_lib_cpp_snd_set_group_volume(int group, float volume);
snd_sound *sound_lib_cpp_snd_get_sound(int handle);
int   sound_lib_cpp_snd_get_sound_info(int handle, snd_sound *out);
void  sound_lib_cpp_sounds_parse_entry(TextFile *tf, int index);
bool  sound_lib_cpp_snd_is_ds3d_enabled();
bool  sound_lib_cpp_snd_is_eax_enabled();
float sound_lib_cpp_snd_calc_rolloff(float min_range, float rolloff, float volume);
void  sound_lib_cpp_snd_set_eax_environment(const char *name);
int   sound_lib_cpp_eax_set_environment(int env);
int   sound_lib_cpp_eax_set_environment_by_name(const char *name);
void  sound_lib_cpp_eax_close();
int   sound_lib_cpp_eax_init();
void  sound_lib_cpp_eax_buffer_init(IUnknown *buffer);
void  sound_lib_cpp_eax_mute_reverb();
void  sound_lib_cpp_eax_restore_reverb();
int   sound_lib_cpp_eax_save_props(const char *filename);
void  sound_lib_cpp_eax_get_listener_props(EAXLISTENERPROPERTIES *props);
int   sound_lib_cpp_eax_load_props(const char *filename);
void  sound_lib_cpp_eax_set_listener_props(EAXLISTENERPROPERTIES *props);
// Left in C++: their bodies (cpp_snd_load is sound_trace.h's name in the 64-bit FIXED_BUILD builds).
#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD)
int   cpp_snd_load(int handle, bool streamed);
#define SOUND_LIB_SND_LOAD_BODY cpp_snd_load
#else
int   snd_load(int handle, bool streamed);
#define SOUND_LIB_SND_LOAD_BODY snd_load
#endif

// The data the Rust shares (the units', C++'s; the unit makes snd_sounds_initialized global under RUST_SOUND_LIB).
extern bool snd_sounds_initialized;

#endif // ENGINE_RUST_SOUND_LIB_RUST_H
#endif // SOUND_LIB_PART
