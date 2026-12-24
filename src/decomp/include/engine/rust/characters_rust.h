// engine/rust/characters_rust.h - the Rust port's module characters (round 3, 2026-12-14; not original source):
// Rust owns the storage of living_entity_pool (game/living_entity.cpp) and its allocator living_entity_create.
// Design: src/rust/notes/characters-design.md. Used by modern/rust_characters.cpp and the difftest only.
#ifndef ENGINE_RUST_CHARACTERS_RUST_H
#define ENGINE_RUST_CHARACTERS_RUST_H

#include "engine/objects/living_entity.h"

// The 64-bit Character layout the Rust uses (src/rust/pathfinding/src/characters.rs); the glue static_asserts each
// against offsetof, and compares them with rs_characters_layout at the first frame.
#define RS_CHAR_SIZE 2088
#define RS_CHAR_ALIGN 8
#define RS_CHAR_OFF_TYPE 24
#define RS_CHAR_OFF_POS 28
#define RS_CHAR_OFF_POS_Y 32
#define RS_CHAR_OFF_NAME 776
#define RS_CHAR_OFF_LIVE_NEXT 816
#define RS_CHAR_OFF_AI_FLAGS 928
#define RS_CHAR_OFF_GROUND_FACE 1774
#define RS_CHAR_OFF_LAYER 1776
#define RS_CHAR_OFF_INFO 1928
#define RS_INFO_OFF_NAME 0
#define RS_INFO_OFF_SIZE 228
#define RS_POOL_TYPE_BYTES 365408   // 175 x 2088 = 365,400 rounded up to the Rust type's 16-byte alignment
#define RS_LAYOUT_COUNT 16

// Functions (counter slots), then events.
enum { RS_CH_CREATE, RS_CH_FIRST_FREE, RS_CH_PICK_NAME, RS_CH_AUDIT, RS_CH_FN_COUNT,
       RS_CH_EV_FULL = RS_CH_FN_COUNT, RS_CH_EV_NAME_LONG, RS_CH_COUNT };

extern "C" {
extern unsigned long long rs_characters_counters[RS_CH_COUNT];
Character *rs_living_entity_create(int type, int info_index, const vector3 *pos, const matrix *orient, bool a,
                                   int layer, int level, int unused, bool placed);
int rs_characters_first_free();
int rs_characters_pick_name(const char *info_name, const Character *skip, char *out, int cap);
int rs_characters_layout(long long *out, int cap);
int rs_characters_audit(long long *out);
// Character::Character's and ~Character's bodies (0x44e060, 0x44e150); called only under RUST_CHARACTERS_RETIRED.
void rs_characters_ctor(Character *self_);
void rs_characters_dtor(Character *self_);

// The glue's shims, called by the Rust.
void rs_cb_characters_init(Character *c, int type, int info_index, const vector3 *pos, const matrix *orient, bool a,
                           int level);
void rs_cb_characters_ai_reset(Character *c);
void rs_cb_characters_set_name(Character *c, const char *name);
bool rs_cb_characters_find_nearest(vector3 *pos, int size, int layer);
void rs_cb_characters_find_ground(Character *c);
void rs_cb_characters_pos_to_string(char *dest, int size, const vector3 *pos, int precision);
void rs_cb_characters_error_full();
}

// The C++ body of living_entity_create (the rename window in game/living_entity.cpp).
Character *cpp_living_entity_create(int type, int info_index, const vector3 *pos, const matrix *orient, bool a,
                                    int layer, int level, int unused, bool placed);

#endif
