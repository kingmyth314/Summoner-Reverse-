// engine/rust/game_sound_rust.h - the Rust port, round 9 (2026-12-17): the module game_sound (game/gamesound.cpp, the
// game's one-shots, surfaces, music and feedback; vsdk/unnamed_sound_emitter_0x546150.cpp, the sound emitters). Not
// original code. Notes: src/rust/notes/game_sound.md. Used by the two units (their rename windows, their data table, and
// under RUST_GAME_SOUND_CHECK their out-calls), the glue modern/rust_game_sound.cpp and the difftest
// (src/rust/pathfinding/src/game_sound/difftest.cpp).
//
// - The C++ reference bodies: cpp_<name>; for the five emitter functions modern/sound_trace.cpp already wraps (its
//   wrapper calls cpp_<name>, which the glue defines), the unit's bodies are named gs_cpp_<name>.
// - The data stays the C++'s. gamesound.cpp's file statics are reached through one table of pointers (game_sound_gs_d);
//   the globals by their names. The x64 layouts the Rust mirrors are asserted here and in game_sound.rs.
// - The out-calls (game_sound_w_*): every call the two units make into the sound library (snd_*), the effects layer
//   (ds_get_channel, ds3d_update_buffer). The Rust always calls them; in --rust they make the call. Under
//   RUST_GAME_SOUND_CHECK the units' C++ calls them too (the #defines at the end), so the check can record the C++'s
//   calls and replay them to the Rust: a sound plays once.
// - The plain helpers (game_sound_c_*): the timers' members, rand, frand, species_is_hero, _stricmp, the two sprintf
//   texts, the level geometry reads. Both sides of the check call them for real (they change only compared state).
#ifndef ENGINE_RUST_GAME_SOUND_RUST_H
#define ENGINE_RUST_GAME_SOUND_RUST_H

#include <stddef.h>
#include "engine/gamesound/gamesound.h"
#include "vsdk/snd/snd.h"
#include "vsdk/math/vector.h"

// ---- Function indices (the Rust's counters use the same order) --------------------------------------------------------
enum {
    GS_F_SOUND_REF_LOAD, GS_F_GAME_PLAY_SOUND, GS_F_SOUND_PLAY_2D, GS_F_SOUND_PLAY_3D_AT, GS_F_SURFACE_PLAY_SOUND,
    GS_F_LOBJ_FACE_GET_SURFACE, GS_F_MUSIC_PLAY, GS_F_MUSIC_IS_PLAYING, GS_F_MUSIC_GET_CURRENT, GS_F_MUSIC_STOP,
    GS_F_MUSIC_SET_VOLUME, GS_F_SURFACE_SOUND_TABLE_RESET, GS_F_MUSIC_FIND_BY_NAME, GS_F_FEEDBACK_PLAY,
    GS_F_EM_RESET, GS_F_EM_FIND_FREE, GS_F_EM_FIND_QUIETEST, GS_F_EM_STOP, GS_F_EM_PLAY, GS_F_EM_STUB_FALSE,
    GS_F_EM_UPDATE_VOLUME, GS_F_EM_UPDATE_PAN, GS_F_EM_UPDATE_FREQUENCY, GS_F_EMITTERS_INIT, GS_F_CREATE_EMITTER,
    GS_F_EM_DELETE, GS_F_EM_UPDATE_POSITION, GS_F_EM_PAUSE, GS_F_EM_UNPAUSE,
    GS_F_COUNT,
    GS_C_COUNT = GS_F_COUNT
};

// ---- The C++ reference bodies (the units' windows) ---------------------------------------------------------------------
void cpp_sound_ref_load(sound_ref *ref, bool load);
int cpp_game_play_sound(int handle, float volume, float pan, int unused, int group);
int cpp_sound_play_2d(int sound, float volume);
int cpp_sound_play_3d_at(int sound, const vector3 *pos);
int cpp_surface_play_sound(int surface, int kind, const vector3 *pos);
int cpp_lobj_face_get_surface(int lobj_index, int face);
void cpp_music_play(int index, bool loop);
bool cpp_music_is_playing();
int cpp_music_get_current();
void cpp_music_stop(int fade_ms);
void cpp_music_set_volume(float volume);
void cpp_surface_sound_table_reset();
int cpp_music_find_by_name(const char *name);
void cpp_feedback_play(int species, int event, const vector3 *pos);
void cpp_sound_emitter_reset(int emitter);
int cpp_sound_emitter_find_free();
int cpp_sound_emitter_find_quietest();
void cpp_sound_emitter_stop(int emitter, int fade_ms);
void cpp_sound_emitter_play(int emitter);
bool cpp_sound_emitter_stub_false();
void cpp_sound_emitter_update_volume(int emitter, float scale);
void cpp_sound_emitter_update_pan(int emitter);
void cpp_sound_emitter_update_frequency(int emitter);
int cpp_sound_emitters_init();
// The five that modern/sound_trace.cpp wraps (its public wrapper calls cpp_<name>, defined by the glue).
int gs_cpp_sound_create_emitter(int sound, int update_ms, int delay_ms);
int gs_cpp_sound_emitter_delete(int emitter, int fade);
void gs_cpp_sound_emitter_update_position(int emitter, const vector3 *pos, const vector3 *vel, float scale);
void gs_cpp_sound_emitter_pause(int emitter);
void gs_cpp_sound_emitter_unpause(int emitter);

// ---- gamesound.cpp's file statics (the table is defined in the unit under RUST_GAME_SOUND) -----------------------------
struct game_sound_data {
    int *surface_default;               // surface_default (a global, listed for the Rust's convenience)
    surface_type *surface_types;        // [MAX_SURFACE_TYPES]
    int *num_surface_types;
    int *feedback_sounds;               // [MAX_FEEDBACK_SOUNDS]
    ubyte *feedback_first_sound;        // [MAX_FEEDBACK_PARTY][MAX_FEEDBACK_EVENTS]
    ubyte *feedback_sound_count;
    ubyte *feedback_chance;
};
static_assert(sizeof(game_sound_data) == 7 * sizeof(void *), "game_sound_data: the Rust mirrors it field by field");
extern "C" const game_sound_data game_sound_gs_d;

// ---- The x64 layouts the Rust mirrors -----------------------------------------------------------------------------------
#ifdef _WIN64
static_assert(sizeof(sound_emitter) == 0x80 && offsetof(sound_emitter, prev) == 0x08 && offsetof(sound_emitter, sound) == 0x10 &&
              offsetof(sound_emitter, sig) == 0x14 && offsetof(sound_emitter, volume) == 0x18 && offsetof(sound_emitter, pan) == 0x1c &&
              offsetof(sound_emitter, volume_scale) == 0x20 && offsetof(sound_emitter, frequency_set) == 0x24 &&
              offsetof(sound_emitter, frequency) == 0x28 && offsetof(sound_emitter, pos) == 0x2c &&
              offsetof(sound_emitter, last_pos) == 0x38 && offsetof(sound_emitter, vel) == 0x44 &&
              offsetof(sound_emitter, update_ms) == 0x50 && offsetof(sound_emitter, update_timer) == 0x54 &&
              offsetof(sound_emitter, flags) == 0x58 && offsetof(sound_emitter, repeat_delay) == 0x5c &&
              offsetof(sound_emitter, repeat_timer) == 0x60 && offsetof(sound_emitter, seg_a) == 0x64 &&
              offsetof(sound_emitter, seg_b) == 0x70,
              "sound_emitter: the Rust's SoundEmitter mirrors this x64 layout");
static_assert(sizeof(sound_ref) == 0x10 && offsetof(sound_ref, handle) == 0x08 && offsetof(sound_ref, params) == 0x0c,
              "sound_ref: the Rust's SoundRef mirrors this x64 layout");
static_assert(sizeof(music_track) == 0x10 && offsetof(music_track, filename) == 0x08, "music_track: x64 layout");
static_assert(sizeof(surface_type) == 8, "surface_type: two ints");
static_assert(sizeof(snd_sound) == 0x40 && offsetof(snd_sound, volume) == 0x28 && offsetof(snd_sound, min_range) == 0x2c &&
              offsetof(snd_sound, max_range) == 0x30, "snd_sound: the Rust's SndSound mirrors this layout");
static_assert(sizeof(vector3) == 12, "vector3: three floats");
#endif

// ---- The out-calls and helpers (modern/rust_game_sound.cpp) -----------------------------------------------------------
extern "C" {
int game_sound_w_snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start);
int game_sound_w_snd_load(int handle, bool streamed);
int game_sound_w_snd_play(int handle, float volume, float pan, int a, int unused);
int game_sound_w_snd_play_looping(int handle, float volume, float pan, int a, int unused);
int game_sound_w_snd_play_streamed(int handle, float volume, float pan);
int game_sound_w_snd_play_streamed_looping(int handle, float volume, float pan);
int game_sound_w_snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused);
void game_sound_w_snd_stop(int sig);
void game_sound_w_snd_stop_fade(int sig, int ms);
bool game_sound_w_snd_is_playing(int sig);
void game_sound_w_snd_set_volume(int sig, float volume);
void game_sound_w_snd_set_group_volume(int group, float volume);
void game_sound_w_snd_set_pan(int sig, float pan);
void game_sound_w_snd_set_frequency(int sig, int freq);
int game_sound_w_snd_get_sound_info(int handle, snd_sound *out);
snd_sound *game_sound_w_snd_get_sound(int handle);
bool game_sound_w_snd_file_exists(const char *name);
void game_sound_w_snd_get_format(int handle, int *a, int *b, int *c);
float game_sound_w_snd_calc_volume_3d(int handle, const vector3 *pos, float scale);
float game_sound_w_sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale);
float game_sound_w_snd_calc_pan(const vector3 *pos);
float game_sound_w_sound_emitter_calc_pan(const vector3 *a, const vector3 *b);
int game_sound_w_sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel);
int game_sound_w_sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel);
int game_sound_w_ds_get_channel(int sig);
int game_sound_w_ds3d_update_buffer(int channel, float min_range, float max_range, const vector3 *pos, const vector3 *vel);

void game_sound_c_rt_set_timeout(int *timer, int ms);
int game_sound_c_rt_elapsed(int *timer);
void game_sound_c_gt_set_timeout(int *timer, int ms);
void game_sound_c_gt_invalidate(int *timer);
int game_sound_c_gt_valid(int *timer);
int game_sound_c_gt_elapsed(int *timer);
int game_sound_c_species_is_hero(int species);
float game_sound_c_frand();
int game_sound_c_rand();
int game_sound_c_stricmp(const char *a, const char *b);
void game_sound_c_text_no_buffer(const char *name);
void game_sound_c_text_no_emitter_file(const char *name);
const void *game_sound_c_lobj_faces(int lobj_index);
const int *game_sound_c_texture_bms();
int game_sound_c_game_flags();

// ---- The Rust (src/rust/pathfinding/src/game_sound.rs) ----------------------------------------------------------------
extern unsigned long long rs_game_sound_counters[GS_C_COUNT];
void rs_game_sound_sound_ref_load(sound_ref *ref, bool load);
int rs_game_sound_game_play_sound(int handle, float volume, float pan, int unused, int group);
int rs_game_sound_sound_play_2d(int sound, float volume);
int rs_game_sound_sound_play_3d_at(int sound, const vector3 *pos);
int rs_game_sound_surface_play_sound(int surface, int kind, const vector3 *pos);
int rs_game_sound_lobj_face_get_surface(int lobj_index, int face);
void rs_game_sound_music_play(int index, bool loop);
bool rs_game_sound_music_is_playing();
int rs_game_sound_music_get_current();
void rs_game_sound_music_stop(int fade_ms);
void rs_game_sound_music_set_volume(float volume);
void rs_game_sound_surface_sound_table_reset();
int rs_game_sound_music_find_by_name(const char *name);
void rs_game_sound_feedback_play(int species, int event, const vector3 *pos);
void rs_game_sound_emitter_reset(int emitter);
int rs_game_sound_emitter_find_free();
int rs_game_sound_emitter_find_quietest();
void rs_game_sound_emitter_stop(int emitter, int fade_ms);
void rs_game_sound_emitter_play(int emitter);
bool rs_game_sound_emitter_stub_false();
void rs_game_sound_emitter_update_volume(int emitter, float scale);
void rs_game_sound_emitter_update_pan(int emitter);
void rs_game_sound_emitter_update_frequency(int emitter);
int rs_game_sound_emitters_init();
int rs_game_sound_create_emitter(int sound, int update_ms, int delay_ms);
int rs_game_sound_emitter_delete(int emitter, int fade);
void rs_game_sound_emitter_update_position(int emitter, const vector3 *pos, const vector3 *vel, float scale);
void rs_game_sound_emitter_pause(int emitter);
void rs_game_sound_emitter_unpause(int emitter);
}

// ---- Under RUST_GAME_SOUND_CHECK, in the two units: their out-calls through the recorders ------------------------------
// Included after every header of the unit, so the declarations in snd.h / ds.h keep their names.
#if defined(GAME_SOUND_UNIT) && defined(RUST_GAME_SOUND_CHECK)
#define snd_get_handle game_sound_w_snd_get_handle
#define snd_load game_sound_w_snd_load
#define snd_play game_sound_w_snd_play
#define snd_play_looping game_sound_w_snd_play_looping
#define snd_play_streamed game_sound_w_snd_play_streamed
#define snd_play_streamed_looping game_sound_w_snd_play_streamed_looping
#define snd_play_3d game_sound_w_snd_play_3d
#define snd_stop game_sound_w_snd_stop
#define snd_stop_fade game_sound_w_snd_stop_fade
#define snd_is_playing game_sound_w_snd_is_playing
#define snd_set_volume game_sound_w_snd_set_volume
#define snd_set_group_volume game_sound_w_snd_set_group_volume
#define snd_set_pan game_sound_w_snd_set_pan
#define snd_set_frequency game_sound_w_snd_set_frequency
#define snd_get_sound_info game_sound_w_snd_get_sound_info
#define snd_get_sound game_sound_w_snd_get_sound
#define snd_file_exists game_sound_w_snd_file_exists
#define snd_get_format game_sound_w_snd_get_format
#define snd_calc_volume_3d game_sound_w_snd_calc_volume_3d
#define sound_emitter_calc_volume game_sound_w_sound_emitter_calc_volume
#define snd_calc_pan game_sound_w_snd_calc_pan
#define sound_emitter_calc_pan game_sound_w_sound_emitter_calc_pan
#define sound_emitter_calc_doppler game_sound_w_sound_emitter_calc_doppler
#define sound_emitter_calc_doppler_segment game_sound_w_sound_emitter_calc_doppler_segment
#define ds_get_channel game_sound_w_ds_get_channel
#define ds3d_update_buffer game_sound_w_ds3d_update_buffer
#endif

#endif // ENGINE_RUST_GAME_SOUND_RUST_H
