// modern/sound_trace.h - the sound call log (round 6 pilot "sound_log", 2026-12-16; src/rust/notes/sound_log.md).
// Not original source. The 64-bit builds with FIXED_BUILD only (SOUND_TRACE_WRAPPED); every other build, the VC6
// byte-match build included, sees nothing of this header.
//
// The three units of the sound library that the game calls (vsdk/unnamed_snd_0x5204c0.cpp, the snd_* layer;
// vsdk/unnamed_sound_emitter_0x546150.cpp, the emitters; vsdk/unnamed_eax_0x521e40.cpp, EAX) each define their
// SOUND_TRACE_UNIT_* macro and include this header first. In that unit the public functions listed below are then
// named cpp_<name> (their declarations in vsdk/snd/snd.h as well, so the unit's own internal calls go straight to the
// bodies), and modern/sound_trace.cpp defines the public names: a wrapper that writes one line per call to the log
// when [Debug] SoundTrace=1, and calls the body. A call from one of the three units into another (an emitter playing
// its sound with snd_play, snd_mute_reverb calling eax_mute_reverb) goes through the wrapper and is logged one level
// deeper. With the key off a wrapper only tests a flag. The pattern of engine/rust/registry_rust.h (REGISTRY_WRAPPED).
#ifndef MODERN_SOUND_TRACE_H
#define MODERN_SOUND_TRACE_H

#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD)
#define SOUND_TRACE_WRAPPED 1
#endif

#ifdef SOUND_TRACE_WRAPPED

#ifdef SOUND_TRACE_UNIT_SND
#define snd_init cpp_snd_init
#define snd_get_handle cpp_snd_get_handle
#define snd_load cpp_snd_load
#define snd_unload cpp_snd_unload
#define snd_free cpp_snd_free
#define snd_level_page_in cpp_snd_level_page_in
#define snd_level_release cpp_snd_level_release
#define snd_play cpp_snd_play
#define snd_play_looping cpp_snd_play_looping
#define snd_play_streamed cpp_snd_play_streamed
#define snd_play_streamed_looping cpp_snd_play_streamed_looping
#define snd_play_3d cpp_snd_play_3d
#define snd_stop cpp_snd_stop
#define snd_stop_all cpp_snd_stop_all
#define snd_stop_fade cpp_snd_stop_fade
#define snd_is_playing cpp_snd_is_playing
#define snd_set_volume cpp_snd_set_volume
#define snd_set_volume_in_group cpp_snd_set_volume_in_group
#define snd_set_pan cpp_snd_set_pan
#define snd_set_frequency cpp_snd_set_frequency
#define snd_get_frequency cpp_snd_get_frequency
#define snd_set_group cpp_snd_set_group
#define snd_set_group_volume cpp_snd_set_group_volume
#define snd_get_num_playing_channels cpp_snd_get_num_playing_channels
#define snd_change_listener cpp_snd_change_listener
#define snd_do_frame cpp_snd_do_frame
#define snd_pause_all cpp_snd_pause_all
#define snd_unpause_all cpp_snd_unpause_all
#define snd_calc_volume_3d cpp_snd_calc_volume_3d
#define sound_emitter_calc_volume cpp_sound_emitter_calc_volume
#define snd_calc_pan cpp_snd_calc_pan
#define sound_emitter_calc_pan cpp_sound_emitter_calc_pan
#define sound_emitter_calc_doppler cpp_sound_emitter_calc_doppler
#define sound_emitter_calc_doppler_segment cpp_sound_emitter_calc_doppler_segment
#define snd_is_eax_enabled cpp_snd_is_eax_enabled
#define snd_restore_reverb cpp_snd_restore_reverb
#define snd_mute_reverb cpp_snd_mute_reverb
#define snd_set_eax_environment cpp_snd_set_eax_environment
#endif

#ifdef SOUND_TRACE_UNIT_EMITTER
#define sound_create_emitter cpp_sound_create_emitter
#define sound_emitter_create_segment cpp_sound_emitter_create_segment
#define sound_emitter_delete cpp_sound_emitter_delete
#define sound_emitter_update_position cpp_sound_emitter_update_position
#define sound_emitter_set_pos_vel cpp_sound_emitter_set_pos_vel
#define sound_emitter_pause cpp_sound_emitter_pause
#define sound_emitter_unpause cpp_sound_emitter_unpause
#define sound_emitter_set_frequency cpp_sound_emitter_set_frequency
#endif

#ifdef SOUND_TRACE_UNIT_EAX
#define eax_mute_reverb cpp_eax_mute_reverb
#define eax_restore_reverb cpp_eax_restore_reverb
#define eax_save_props cpp_eax_save_props
#define eax_load_props cpp_eax_load_props
#define eax_set_listener_props cpp_eax_set_listener_props
#endif

#endif // SOUND_TRACE_WRAPPED
#endif // MODERN_SOUND_TRACE_H
