// The calls from the game's code into the fixed and experimental builds' features (include/experimental/experimental.h). Each
// feature's init runs once, at the first frame (the game's window, renderer and input exist by then).
#include "experimental/experimental.h"
#include "experimental/exp_module_hooks.h"

#if defined(FIXED_BUILD) && !defined(RUST_HOST_FEATURES_RETIRED)   // RETIRED: --retire host_features (features_host.md)

static bool exp_started;

static void exp_start()
{
    exp_started = true;
#ifdef EXPERIMENTAL_BUILD
    exp_log("experimental build: started");
#else
    exp_log("fixed build: started");
#endif
    exp_controller_init();
    exp_cheats_init();
#ifdef EXPERIMENTAL_BUILD
    exp_autosave_init();
#endif
    exp_display_init();
}

void EXP_CPP(exp_frame_begin)()
{
    if (!exp_started)
        exp_start();
    exp_controller_frame();
}

void EXP_CPP(exp_frame_end)()
{
    exp_display_frame();
    exp_module_frames();
#ifdef EXPERIMENTAL_BUILD
    exp_autosave_frame();
#endif
    exp_instrument_frames();
}

void EXP_CPP(exp_level_loaded)(bool ok)
{
    exp_log("level loaded: %d", ok ? 1 : 0);
    exp_module_level_loaded(ok);
#ifdef EXPERIMENTAL_BUILD
    exp_autosave_level_loaded(ok);
#endif
    exp_instrument_level_loaded(ok);
}

#endif // FIXED_BUILD
