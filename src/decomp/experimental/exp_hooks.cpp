// The calls from the game's code into the fixed and experimental builds' features (include/experimental/experimental.h). Each
// feature's init runs once, at the first frame (the game's window, renderer and input exist by then).
#include "experimental/experimental.h"

#ifdef FIXED_BUILD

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

void exp_frame_begin()
{
    if (!exp_started)
        exp_start();
    exp_controller_frame();
}

void exp_frame_end()
{
    exp_display_frame();
#ifdef RUST_PFGEOM_CHECK
    rust_pfgeom_frame();
#endif
#ifdef RUST_PATHFINDING
    rust_pathfinding_frame();
#endif
#ifdef RUST_COMBAT
    rust_combat_frame();
#endif
#ifdef RUST_GHOST_RIDER
    rust_ghost_rider_frame();
#endif
#ifdef RUST_CAMERA
    rust_camera_frame();
#endif
#ifdef RUST_MATRIX
    rust_matrix_frame();
#endif
#ifdef RUST_KHOSANI_LAB
    rust_khosani_lab_frame();
#endif
#ifdef RUST_LOCALIZE
    rust_localize_frame();
#endif
#ifdef RUST_PARTY_INVENTORY
    rust_party_inventory_frame();
#endif
#ifdef RUST_AI_THINK
    rust_ai_think_frame();
#endif
#ifdef RUST_GAMETARGET
    rust_gametarget_frame();
#endif
#ifdef RUST_PHOENIX
    rust_phoenix_frame();
#endif
#ifdef EXPERIMENTAL_BUILD
    exp_autosave_frame();
#endif
}

void exp_level_loaded(bool ok)
{
    exp_log("level loaded: %d", ok ? 1 : 0);
#ifdef RUST_PATHFINDING
    if (ok)
        rust_pathfinding_level_loaded();
#endif
#ifdef RUST_COMBAT
    rust_combat_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_GHOST_RIDER
    rust_ghost_rider_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_CAMERA
    rust_camera_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_MATRIX
    rust_matrix_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_KHOSANI_LAB
    rust_khosani_lab_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_LOCALIZE
    rust_localize_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_PARTY_INVENTORY
    rust_party_inventory_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_AI_THINK
    rust_ai_think_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_GAMETARGET
    rust_gametarget_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef RUST_PHOENIX
    rust_phoenix_level_loaded(); // called with the result: ok or not, the module decides
#endif
#ifdef EXPERIMENTAL_BUILD
    exp_autosave_level_loaded(ok);
#endif
}

#endif // FIXED_BUILD
