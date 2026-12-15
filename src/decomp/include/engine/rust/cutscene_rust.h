// engine/rust/cutscene_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/cutscene.md,
// 2026-12-15): the cutscene player (game/unnamed_cutscene_0x434900.cpp) also written in Rust
// (src/rust/pathfinding/src/cutscene.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_CUTSCENE (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_CUTSCENE each of the 19 ported functions sits in a window that renames its definition to cpp_<name>; the
// cutscene members become members of cutscene_cs_cpp below (the shared window device, src/rust/notes/README.md): a
// struct derived from cutscene with no data of its own, called by the glue as RG_CPP_REF(cutscene_cs_cpp, this). The
// calls inside the bodies keep the public names, which modern/rust_cutscene.cpp defines. The seven functions left in
// C++ (the two constructors, the destructor, cutscene::load_files, cutscene_parse_table, cmd_play_cutscene,
// cmd_play_and_load_cutscene: each has a File or TextFile local with a destructor, or is a constructor/destructor)
// are not renamed.
//
// The data stays C++'s; the Rust reaches it by its plain names. The records are #[repr(C)] mirrors in cutscene.rs;
// Character, char_info, effect_object and the boss records are read through byte offsets. The asserts below hold
// those numbers (64-bit), and cutscene.rs carries the same ones.
#ifndef ENGINE_RUST_CUTSCENE_RUST_H
#define ENGINE_RUST_CUTSCENE_RUST_H

#include <stddef.h>
#include "summoner/unnamed_cutscene_0x434900.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/ai/ai.h"
#include "engine/ai/unnamed_tiger_0x499e50.h"
#include "engine/ai/unnamed_serpent_0x495290.h"
#include "engine/ai/unnamed_phoenix_0x497ac0.h"
#include "summoner/level_info.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(cutscene_effect) == 0x10 && offsetof(cutscene_effect, character) == 8
              && sizeof(cutscene_shot_effect) == 0x20 && offsetof(cutscene_shot_effect, shot) == 8
              && offsetof(cutscene_shot_effect, character) == 0x10 && offsetof(cutscene_shot_effect, length) == 0x18
              && sizeof(cutscene_minitrack) == 0x10 && offsetof(cutscene_minitrack, shot) == 8
              && sizeof(cutscene_fog) == 0xc && offsetof(cutscene_fog, far_dist) == 4 && offsetof(cutscene_fog, shot) == 8
              && sizeof(cutscene_visset) == 0x88 && offsetof(cutscene_visset, count) == 2 && offsetof(cutscene_visset, names) == 8
              && sizeof(cutscene_fade) == 0x10 && offsetof(cutscene_fade, time) == 4 && offsetof(cutscene_fade, length) == 8
              && offsetof(cutscene_fade, shot) == 0xc && sizeof(cutscene_saved_actor) == 8,
              "cutscene_rust: records");
static_assert(sizeof(cutscene_entry) == 0x280 && offsetof(cutscene_entry, flags) == 8 && offsetof(cutscene_entry, level) == 0x10
              && offsetof(cutscene_entry, script) == 0x18 && offsetof(cutscene_entry, num_cameras) == 0x20
              && offsetof(cutscene_entry, num_effects) == 0x48 && offsetof(cutscene_entry, effects) == 0x50
              && offsetof(cutscene_entry, num_shot_effects) == 0x60 && offsetof(cutscene_entry, shot_effects) == 0x68
              && offsetof(cutscene_entry, soundtrack) == 0xb8 && offsetof(cutscene_entry, num_minitracks) == 0xc0
              && offsetof(cutscene_entry, minitracks) == 0xc8 && offsetof(cutscene_entry, num_fogs) == 0xe8
              && offsetof(cutscene_entry, fogs) == 0xf0 && offsetof(cutscene_entry, num_vissets) == 0x170
              && offsetof(cutscene_entry, vissets) == 0x178 && offsetof(cutscene_entry, num_fades) == 0x1f8
              && offsetof(cutscene_entry, fades) == 0x200,
              "cutscene_rust: cutscene_entry");
static_assert(sizeof(cutscene_camera_sequence) == 0x78 && offsetof(cutscene_camera_sequence, start) == 0x10
              && offsetof(cutscene_camera_sequence, end) == 0x14,
              "cutscene_rust: cutscene_camera_sequence");
static_assert(sizeof(cutscene) == 0x17e0 && offsetof(cutscene, data) == 0 && offsetof(cutscene, path_id) == 8
              && offsetof(cutscene, time_offset) == 0xc && offsetof(cutscene, end_time) == 0x10
              && offsetof(cutscene, start_time) == 0x14 && offsetof(cutscene, num_sequences) == 0x18
              && offsetof(cutscene, sequences) == 0x20 && offsetof(cutscene, cur_sequence) == 0x1790
              && offsetof(cutscene, cur_fade_event) == 0x1792 && offsetof(cutscene, sequence_started) == 0x1794
              && offsetof(cutscene, effect_handles) == 0x1798 && offsetof(cutscene, fx_handles) == 0x17a0
              && offsetof(cutscene, soundtrack_sound) == 0x17c8 && offsetof(cutscene, minitrack_sounds) == 0x17cc
              && offsetof(cutscene, vis_index) == 0x17dc,
              "cutscene_rust: cutscene");
static_assert(offsetof(Character, type) == 0x18 && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, flags) == 0x340
              && offsetof(Character, ai.target) == 0x3b0 && offsetof(Character, anim_stand) == 0x610
              && offsetof(Character, anim_ready) == 0x61c && offsetof(Character, run_speed) == 0x718
              && offsetof(Character, cutscene_object) == 0x744 && offsetof(Character, mount_link) == 0x74c
              && offsetof(Character, mount_flags) == 0x750 && offsetof(Character, info) == 0x788
              && offsetof(Character, prop_tag) == 0x790 && offsetof(Character, default_prop_tag) == 0x794
              && sizeof(((Character *)0)->flags) == 4 && sizeof(((Character *)0)->obj_flags) == 4,
              "cutscene_rust: Character");
static_assert(offsetof(char_info, species) == 0x20, "cutscene_rust: char_info");
static_assert(offsetof(effect_object, handle) == 0x90 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, owner) == 0xd0 && offsetof(obj, obj_flags) == 0x94,
              "cutscene_rust: effect_object");
static_assert(offsetof(tiger_boss, target_stage) == 4 && offsetof(serpent_boss, target_stage) == 4
              && offsetof(serpent_boss, handles) == 0x514 && offsetof(phoenix_boss, target_stage) == 4
              && offsetof(level_info_block, filename) == 0,
              "cutscene_rust: boss records, level_info");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it. The Rust's counter array
// has RS_CS_SLOTS slots: the functions, then four events (cutscene.rs).
#define RS_CS_COUNT 19
#define RS_CS_SLOTS 23

// The C++ bodies of the members (the window device).
struct cutscene_cs_cpp : cutscene {
    bool cpp_bind_actors(cutscene_entry *e);
    bool cpp_load_sounds(cutscene_entry *e);
    void cpp_unload();
    int cpp_set_data_path(const char *name);
    void cpp_clear_data_path();
    bool cpp_load_data(cutscene_entry *e);
    void cpp_get_fog_distances(float *near_out, float *far_out);
    void cpp_apply_vis_overrides();
};

// The C++ bodies of the free functions (the unit under RUST_CUTSCENE).
int cpp_cutscene_parse_visset(cutscene_entry *e, TextFile *tf);
void cpp_cutscene_play(const char *name);
void cpp_cutscene_start_special_cases(const char *name);
void cpp_cutscene_cleanup();
void cpp_cutscene_end_special_cases(const char *name);
void cpp_cutscene_sequence_update();
void cpp_cutscene_events_frame();
void cpp_cutscene_shutdown_stub();
void cpp_cutscene_play_escape();
void cpp_cutscene_change_level_for(const char *name);
void cpp_cmd_stop_cutscene();

// The Rust exports (src/rust/pathfinding/src/cutscene.rs).
extern "C" {
extern unsigned long long rs_cutscene_counters[RS_CS_SLOTS];
bool rs_cutscene_bind_actors(cutscene *self, cutscene_entry *e);
bool rs_cutscene_load_sounds(cutscene *self, cutscene_entry *e);
void rs_cutscene_unload(cutscene *self);
int rs_cutscene_set_data_path(cutscene *self, const char *name);
void rs_cutscene_clear_data_path(cutscene *self);
bool rs_cutscene_load_data(cutscene *self, cutscene_entry *e);
void rs_cutscene_get_fog_distances(cutscene *self, float *near_out, float *far_out);
void rs_cutscene_apply_vis_overrides(cutscene *self);
int rs_cutscene_parse_visset(cutscene_entry *e, TextFile *tf);
void rs_cutscene_play(const char *name);
void rs_cutscene_start_special_cases(const char *name);
void rs_cutscene_cleanup();
void rs_cutscene_end_special_cases(const char *name);
void rs_cutscene_sequence_update();
void rs_cutscene_events_frame();
void rs_cutscene_shutdown_stub();
void rs_cutscene_play_escape();
void rs_cutscene_change_level_for(const char *name);
void rs_cutscene_cmd_stop_cutscene();
}

#endif
