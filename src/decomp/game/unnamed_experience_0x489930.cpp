// unnamed_experience_0x489930.cpp - Sum.exe v1.40, code 0x489930-0x489c3f: experience.tbl and the level-up
// table queries. THE FILE NAME IS A PLACEHOLDER: no assert path, no strings.tbl block, module "-" in
// sum.symbols (see NOTES.md; the block may belong to the same file as the containers before it or the
// effect objects after it).
// Written from the Sum.exe disassembly (tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966), /O2 /Ob1.
// Confidence per function: exact (control flow, calls, constants and globals match), likely (same, but one
// detail of statement order or expression form is a guess), unsure (the shape itself is a guess).
// Data: .data 0x59c248-0x59c25b ("experience.tbl", "D"); .bss 0x2305420-0x2305617 (xp_level_table).
// Float constants 1.0f (0x57e990), 3.0f (0x57ef1c), 10.0f (0x57eb7c) are shared .rdata.

#include <math.h>
#include "vsdk/math/vector.h"
#include "vsdk/parse/parse.h"
#include "engine/characterinfo/characterinfo.h"
#include "summoner/summoner.h"
// The Rust port, round 4 (src/rust/notes/gameplay.md, 2026-12-15): with RUST_GAMEPLAY (tools/link-build.mjs --rust /
// --rust-check, clang x64 only) a window around each ported function renames its definition to the C++ reference
// cpp_<name>, while the calls in the bodies keep the public names, which modern/rust_gameplay.cpp defines. Nothing
// changes without RUST_GAMEPLAY.
#ifdef RUST_GAMEPLAY
#include "engine/rust/gameplay_rust.h"
#endif
#ifdef RUST_TABLES_GAME
#include "engine/rust/tables_game_rust.h"   // round 12: the rename windows below (src/rust/notes/tables_game.md)
#endif

#ifdef RUST_DATA_PARTY_AUTO   // data-to-rust
extern xp_level xp_level_table[NUM_XP_LEVELS];
#else
xp_level xp_level_table[NUM_XP_LEVELS];               // 0x2305420
#endif   // data-to-rust

#ifndef RUST_TABLES_GAME_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_TABLES_GAME
#define experience_parse_table cpp_experience_parse_table
#endif
// 0x489930  Confidence: exact. GameInit. The number that starts each line (the level) is read and dropped.
void experience_parse_table()
{
    TextFile tf;
    xp_level *lv;
    int i;

    tf.Open("experience.tbl", path_tables);
    for (i = NUM_XP_LEVELS, lv = xp_level_table; i != 0; i--, lv++) {
        tf.ParseInt();
        experience_parse_level(&tf, lv);
    }
    tf.Close();
}
#ifdef RUST_TABLES_GAME
#undef experience_parse_table
#endif
#endif // RUST_TABLES_GAME_RETIRED

#ifndef RUST_GAMEPLAY_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_GAMEPLAY
#define experience_parse_level cpp_experience_parse_level
#endif
// 0x4899d0  Confidence: exact (VC6 byte match, m-1019 w1, D10000). One line after the level number: xp, skill points, skill cap, then per
// species group the HP+ and AP+ gains.
void experience_parse_level(TextFile *tf, xp_level *level)
{
    int i;

    level->xp = tf->ParseInt();
    level->skill_points = (ubyte)tf->ParseInt();
    level->skill_cap = (ubyte)tf->ParseInt();
    xp_level_gain *g = level->groups;
    for (i = 0; i < 4; i++, g++) {
        experience_parse_stat_gain(tf, &g->hp, &g->hp_random);
        experience_parse_stat_gain(tf, &g->ap, &g->ap_random);
    }
}
#ifdef RUST_GAMEPLAY
#undef experience_parse_level
#endif

#ifdef RUST_GAMEPLAY
#define experience_parse_stat_gain cpp_experience_parse_stat_gain
#endif
// 0x489a30  Confidence: exact. An optional "D" (random gain) before the value.
void experience_parse_stat_gain(TextFile *tf, ubyte *value, ubyte *random)
{
    *random = tf->Accept("D");
    *value = (ubyte)tf->ParseInt();
}
#ifdef RUST_GAMEPLAY
#undef experience_parse_stat_gain
#endif

#ifdef RUST_GAMEPLAY
#define xp_for_level cpp_xp_for_level
#endif
// 0x489a60  Confidence: exact (D11400: the per-level step written as 50000 + (i - 20) * 10000, which the
// compiler strength-reduces into the binary's step register). Below 20 the table; from 20 on the level 19
// value plus 50000, 60000, ... per level. Five times as much in a network game.
int xp_for_level(int level)
{
    int xp;
    int i;

    if (level < 20) {
        xp = xp_level_table[level].xp;
    } else {
        xp = xp_level_table[19].xp;
        for (i = 20; i <= level; i++)
            xp += 50000 + (i - 20) * 10000;
    }
    if (game_flags & 2)
        xp *= 5;
    return xp;
}
#ifdef RUST_GAMEPLAY
#undef xp_for_level
#endif

#ifdef RUST_GAMEPLAY
#define xp_level_reached cpp_xp_level_reached
#endif
// 0x489aa0  Confidence: exact.
bool xp_level_reached(int level, int xp)
{
    return xp >= xp_for_level(level + 1);
}
#ifdef RUST_GAMEPLAY
#undef xp_level_reached
#endif

#ifdef RUST_GAMEPLAY
#define xp_level_up_gains cpp_xp_level_up_gains
#endif
// 0x489ac0  Confidence: likely (the clamp of the random gains is written as a comparison with 3.0f; the
// level index, not the level, is capped at 20). The level-up: level + 1, the new level's skill points and
// cap, and the species group's HP / AP gains (random ones at least 3).
void xp_level_up_gains(int species, short *level, float *max_hp, short *max_ap, int *points, int *cap)
{
    int i;
    xp_level *lv;
    float gain;

    i = ++*level;
    if (i > 20)
        i = 20;
    lv = &xp_level_table[i];
    *points = lv->skill_points;
    *cap = lv->skill_cap;
    if (lv->groups[species].hp_random) {
        gain = (float)(int)floor(frand() * lv->groups[species].hp + 1.0f);
        if (3.0f > gain)
            gain = 3.0f;
    } else {
        gain = (float)lv->groups[species].hp;
    }
    *max_hp += gain;
    if (lv->groups[species].ap_random) {
        gain = (float)(int)floor(frand() * lv->groups[species].ap + 1.0f);
        if (3.0f > gain)
            gain = 3.0f;
        *max_ap = (short)(*max_ap + gain);
    } else {
        *max_ap += lv->groups[species].ap;
    }
}
#ifdef RUST_GAMEPLAY
#undef xp_level_up_gains
#endif

#ifdef RUST_GAMEPLAY
#define xp_level_skill_cap cpp_xp_level_skill_cap
#endif
// 0x489bf0  Confidence: exact. 1.0 at level 0 and below, 10.0 above 20.
float xp_level_skill_cap(int level)
{
    if (level <= 0)
        return 1.0f;
    if (level > 20)
        return 10.0f;
    return (float)xp_level_table[level].skill_cap;
}
#ifdef RUST_GAMEPLAY
#undef xp_level_skill_cap
#endif

#ifdef RUST_GAMEPLAY
#define xp_max_level cpp_xp_max_level
#endif
// 0x489c20  Confidence: exact.
int xp_max_level()
{
    return (game_flags & 2) ? 75 : 50;
}
#ifdef RUST_GAMEPLAY
#undef xp_max_level
#endif
#endif // RUST_GAMEPLAY_RETIRED
