// The calls of exp_frame_end and exp_level_loaded (experimental/exp_hooks.cpp) into the Rust modules' glue and the harness's
// instruments, as four inline functions, so that the C++ hooks and the Rust ones (round 14 stage 2, features lane:
// src/rust/pathfinding/src/features/hooks.rs, through modern/rust_features.cpp) make the same calls in the same order from one
// list. Moved here from exp_hooks.cpp unchanged (2026-12-22). Included by those two files only.
#ifndef EXPERIMENTAL_EXP_MODULE_HOOKS_H
#define EXPERIMENTAL_EXP_MODULE_HOOKS_H

#ifdef FIXED_BUILD

// exp_frame_end, after exp_display_frame: each Rust module's counters.
static inline void exp_module_frames()
{
}

// exp_frame_end, after exp_autosave_frame: the instruments' frame hooks.
static inline void exp_instrument_frames()
{
#ifdef MODERN_BUILD
    { void modern_screen_trace_frame(); modern_screen_trace_frame(); }   // modern/screen_trace.cpp: [Debug] ScreenTrace
    { void modern_file_trace_frame(); modern_file_trace_frame(); }       // modern/file_trace.cpp: [Debug] FileTrace
    { void modern_globals_image_frame(); modern_globals_image_frame(); } // modern/globals_image.cpp: [Debug] GlobalsImage
    { void modern_table_image_frame(); modern_table_image_frame(); }     // modern/table_image.cpp: [Debug] TableImage
#endif
#if defined(MODERN_BUILD) && defined(_WIN64)
    { void modern_gr_trace_frame(); modern_gr_trace_frame(); }   // modern/gr_trace.cpp: [Debug] GrTrace
#endif
#if defined(MODERN_BUILD) && defined(_WIN64)
    { void modern_sound_trace_frame(); modern_sound_trace_frame(); }     // modern/sound_trace.cpp: [Debug] SoundTrace
#endif
}

// exp_level_loaded, after its log line: each Rust module's level hook.
static inline void exp_module_level_loaded(bool ok)
{
    (void)ok;
}

// exp_level_loaded, after exp_autosave_level_loaded: the instruments' level hooks.
static inline void exp_instrument_level_loaded(bool ok)
{
    (void)ok;
#ifdef MODERN_BUILD
    { void modern_table_image_level(bool); modern_table_image_level(ok); }   // modern/table_image.cpp: [Debug] TableImage
#endif
}

#endif // FIXED_BUILD
#endif // EXPERIMENTAL_EXP_MODULE_HOOKS_H
