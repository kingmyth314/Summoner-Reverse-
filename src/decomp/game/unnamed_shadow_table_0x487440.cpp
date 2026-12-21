// unnamed_shadow_table_0x487440.cpp - Sum.exe v1.40, code 0x487440-0x48789f: shadows.tbl, the blob
// shadows of the living entities in the draw lists, the move-target decal and the ground decals.
// THE FILE NAME IS A PLACEHOLDER: the original .cpp name of this unit is not known (no assert path, no
// strings.tbl section, sum.symbols module "-"). Rename the file when the name turns up.
// Written from the Sum.exe disassembly (tools/asm.mjs, llvm-objdump). Target: VC++ 6.0 (cl 12.00.8966),
// /O2 /Ob1. Confidence per function: exact (control flow, calls, constants and globals match), likely (same,
// but one detail of statement order or expression form is a guess), unsure (the shape itself is a guess).
//
// Unit range (decomp63, NOTES.md): .data 0x59c120-0x59c17f starts with the variable shadows_enabled (= 1)
// right after the render-scene unit's last literal ("$vis_set" 0x59c114) and ends with the shadows.tbl
// literals ("+Prop:" 0x59c138 .. "shadows.tbl" 0x59c174); multichat.cpp's .data starts at 0x59c180 with
// its command table. .bss 0x22fb720-0x22fedd3 (the 0xaf records and their count; multichat.cpp's ring
// starts at 0x22fedd8). The first function, shadow_get_character_anchor (0x487440), is the first to use
// this .data (0x59c128); the render-scene unit's last function (0x487370) uses only that unit's. The end
// of the unit is not marked: the three equip packet functions after place_ground_decal (0x4878a0..)
// touch no .data or .bss of their own; they are kept in their own placeholder file (see NOTES).
// "#End" (0x58bd08) is a pooled copy of another unit's literal.

#include <string.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_projectors_0x4c0250.h"
#include "engine/rendering/unnamed_shadows_0x4a37d0.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "summoner/player/player.h"
#ifdef FIXED_BUILD
#include <math.h>
#include "experimental/experimental.h"   // [Fixes] ShadowSizes (opt-in)
#endif
#ifdef RUST_SCENE_EFFECTS
#include "engine/rust/scene_effects_rust.h"   // the reference classes of the windows below
#endif

#define SHADOW_DEG_TO_RAD 0.017453f   // 0x57ef38 (shared __real@ constant)

// ---- .data (0x59c120-0x59c137) ------------------------------------------------------------------------
#ifdef RUST_DATA_SCENE_AUTO   // data-to-rust
extern bool shadows_enabled;
extern int move_target_bm;
extern float shadow_anchor_height;
extern float shadow_fov;
extern float shadow_near;
extern float shadow_far;
extern shadow_entry shadow_entries[MAX_SHADOW_ENTRIES];
extern int shadows_num_entries;
#else
bool shadows_enabled = true;          // 0x59c120 (read by shadows_render too)
int move_target_bm = -1;              // 0x59c124
float shadow_anchor_height = 2.0f;    // 0x59c128 (name ours)
float shadow_fov = 0.15f;             // 0x59c12c (name ours)
float shadow_near = 1.0f;             // 0x59c130 (name ours)
float shadow_far = 5.0f;              // 0x59c134 (name ours)

// ---- .bss (0x22fb720-0x22fedd3) -----------------------------------------------------------------------
shadow_entry shadow_entries[MAX_SHADOW_ENTRIES];   // 0x22fb720 (name ours)
int shadows_num_entries;              // 0x22fedd0
#endif   // data-to-rust

#ifndef RUST_SCENE_EFFECTS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_SCENE_EFFECTS
#define shadow_get_character_anchor cpp_shadow_get_character_anchor
#endif
// 0x487440  Confidence: exact (the order of the position statements). The root bone of the current
// mesh, an identity orientation whose uvec points down.
void shadow_get_character_anchor(Character *c, vector3 *pos, matrix *orient)
{
    c->instance->get_bone_transform(pos, orient, c->instance->character->mesh->skin->root_bone);
    orient->make_identity();
    orient->uvec.x *= -1.0f;
    orient->uvec.y *= -1.0f;
    orient->uvec.z *= -1.0f;
    pos->x = c->pos.x + pos->x;
    pos->y = c->pos.y + pos->y;
    pos->z = c->pos.z + pos->z;
    pos->y = shadow_anchor_height + pos->y;
}
#ifdef RUST_SCENE_EFFECTS
#undef shadow_get_character_anchor
#endif

#ifdef RUST_SCENE_EFFECTS
#define shadows_parse_table cpp_shadows_parse_table
#endif
// 0x4874c0  Confidence: exact (where the flags byte is cleared). "#Object Shadow info", then records
// "$Object:" "name" "$Radius:" r "$Scale:" s ["+Prop:"] up to "#End"; at most 0xaf are kept. Nothing reads
// the table back (shadow_entries is referenced only here).
void shadows_parse_table()
{
    TextFile tf;
    shadow_entry entry;

#if defined(RUST_SCENE_EFFECTS) || defined(SETTLE_UNINIT)
    // Settled (round 10): +0x40 and the bytes behind the name are never written, and the record is copied whole.
    memset(&entry, 0, sizeof(entry));
#endif
    shadows_num_entries = 0;
    if (tf.Open("shadows.tbl", PATH_ANY))
        return;
    tf.Expect("#Object Shadow info");
    while (!tf.Accept("#End")) {
        tf.Expect("$Object:");
        tf.ParseString(entry.name, 0x40, '"', '"');
        entry.flags = 0;
        tf.Expect("$Radius:");
        entry.radius = tf.ParseFloat();
        tf.Expect("$Scale:");
        entry.scale = tf.ParseFloat();
        if (tf.Accept("+Prop:"))
            entry.flags |= 1;
        if (shadows_num_entries < MAX_SHADOW_ENTRIES)
            shadow_entries[shadows_num_entries++] = entry;
    }
    tf.Close();
}
#ifdef RUST_SCENE_EFFECTS
#undef shadows_parse_table
#endif

#ifdef RUST_SCENE_EFFECTS
#define shadow_draw_character cpp_shadow_draw_character
#endif
// 0x487630  Confidence: exact. Species 0xcd / 0xce / 9 cast no shadow in AI mode 6.
void shadow_draw_character(Character *c, float radius, const vector3 *offset)
{
    vector3 pos;
    matrix orient;

    if (c->info->species == 0xcd || c->info->species == 0xce || c->info->species == 9) {
        if (c->ai.is_mode(6, -1))
            return;
    }
    shadow_get_character_anchor(c, &pos, &orient);
#ifdef FIXED_BUILD
    // FIXED_BUILD: K272 ShadowSizes (opt-in: off unless [Fixes] ShadowSizes=1, a proposal to compare in game). The
    // table's own header: "$Radius: the radius of the shadow bitmap around the object", "$Scale: ... the fudge
    // factor to make the character's shadow look right from the overhead view". So the blob (Shadow01.tga, drawn
    // over the projector's square) gets a half width of radius x scale on the ground: the projector's half angle is
    // atan(that / the anchor's height above the character's feet). The far plane keeps 2 m below the feet (as the
    // 5 m does for an anchor about 3 m up), so a tall character's shadow is not cut off, and lies deep enough that
    // the record's sphere (centre half way between near and far, radius half their distance), which
    // projector_collect_lobj_faces walks the level's BSP with, reaches the edge of the shadow on the ground:
    // far >= near + ((h - near)^2 + half^2) / (h - near). A mesh the table does not name keeps the original projector.
    static int sized = -1;
    if (sized < 0)
        sized = exp_fix_opt_in("ShadowSizes");
    if (sized) {
        const char *mesh = c->instance->character->name;
        int i;
        for (i = 0; i < shadows_num_entries; i++) {
            if (_stricmp(shadow_entries[i].name, mesh) == 0)
                break;
        }
        float height = pos.y - c->pos.y;
        if (i < shadows_num_entries && height > shadow_near + 0.5f && shadow_entries[i].radius > 0.0f) {
            float half = shadow_entries[i].radius * shadow_entries[i].scale;
            float fov = (float)atan(half / height);
            float depth = height - shadow_near;
            float far_dist = height + 2.0f;
            float sphere_far = shadow_near + (depth * depth + half * half) / depth;
            if (fov > 1.2f)
                fov = 1.2f;
            if (far_dist < sphere_far)
                far_dist = sphere_far;
            if (far_dist < shadow_far)
                far_dist = shadow_far;
            shadow_record_add(&pos, &orient, fov, shadow_near, far_dist, shadow_bm, NULL, false);
            return;
        }
    }
#endif
    shadow_record_add(&pos, &orient, shadow_fov, shadow_near, shadow_far, shadow_bm, NULL, false);
}
#ifdef RUST_SCENE_EFFECTS
#undef shadow_draw_character
#endif

#ifdef RUST_SCENE_EFFECTS
#define shadows_draw_characters cpp_shadows_draw_characters
#endif
// 0x4876b0  Confidence: exact. Living-entity entries within a sort key of 20 m, party members, NPCs and
// monsters (types 7, 4, 5) whose char_info has no +No Shadow, from the end of the list.
void shadows_draw_characters(const vector3 *eye_pos, const matrix *eye_orient, int count,
                             levelrender_entry **list)
{
    int i;

    if (!shadows_enabled)
        return;
    for (i = count - 1; i >= 0; i--) {
        levelrender_entry *e = list[i];
        Character *c = (Character *)e->object;
        if (e->type != LRE_CHARACTER || e->dist > 20.0f)
            continue;
        if (c->type != 7 && c->type != 4 && c->type != 5)
            continue;
        int info = charinfo_find_by_name(c->instance->character->name);
        if (info >= 0 && (char_infos[info].flags & CIF_NO_SHADOW))
            continue;
        shadow_draw_character(c, 20.0f, &vector3_zero);
    }
}
#ifdef RUST_SCENE_EFFECTS
#undef shadows_draw_characters
#endif

#ifdef RUST_SCENE_EFFECTS
#define move_target_set_bitmap cpp_move_target_set_bitmap
#endif
// 0x487750  Confidence: exact.
void move_target_set_bitmap(int bm)
{
    move_target_bm = bm;
}
#ifdef RUST_SCENE_EFFECTS
#undef move_target_set_bitmap
#endif

#ifdef RUST_SCENE_EFFECTS
#define move_target_draw_decal cpp_move_target_draw_decal
#endif
// 0x487760  Confidence: exact (the two axis vectors are built after the pushes, as inline constructors).
// While cur_character walks to a clicked point (goal priority 999999), a one-frame 1 x 1 m decal at the
// path's destination.
void move_target_draw_decal()
{
    vector3 dest;

    if (!cur_character->ai.is_traveling_sub0())
        return;
    if (cur_character->ai.goals[0].priority != 999999)
        return;
    if (!cur_character->ai.path_get_destination(&dest))
        return;
    vector3 v(0.0f, 0.0f, 0.5f);
    vector3 u(0.5f, 0.0f, 0.0f);
    decal_place(move_target_bm, &dest, &u, &v, 0, false, 0, 0.75f);
}
#ifdef RUST_SCENE_EFFECTS
#undef move_target_draw_decal
#endif

#ifdef RUST_SCENE_EFFECTS
#define place_ground_decal cpp_place_ground_decal
#endif
// 0x487800  Confidence: exact (the inline vector products). A one-frame decal turned by -yaw degrees:
// u = fvec * w, v = rvec * h.
void place_ground_decal(int bm, vector3 *pos, float yaw, float w, float h)
{
    matrix m;

    m.make_identity();
    yaw = -yaw;
    m.set_from_angles(0.0f, 0.0f, yaw * SHADOW_DEG_TO_RAD);
    vector3 v = m.rvec * h;
    vector3 u = m.fvec * w;
    decal_place(bm, pos, &u, &v, 0, false, 0, 0.75f);
}
#ifdef RUST_SCENE_EFFECTS
#undef place_ground_decal
#endif
#endif // RUST_SCENE_EFFECTS_RETIRED
