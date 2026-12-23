// The table image's schema generator (round 14 stage 1, 2026-12-22; notes src/rust/notes/table_image.md). Not original
// code, not part of any game build: tools-only, compiled and run by schema-gen.mjs beside it, which writes schema.rs.
//
// modern/table_image.cpp hashes a record field by field from clang's __builtin_dump_struct. Rust has no such thing, so
// this program asks clang for the same description and writes it down: for each record type the table image dumps, the
// exact calls __builtin_dump_struct makes to its callback (format, type text, name, conversion), and where each value
// lies. The calls come from a dump of a probe buffer; where a value lies comes from the values themselves: the probe's
// bit B is set in pass k when bit k of B is set, so the value of a field read in pass k has, in its bit 0, bit k of the
// field's first bit index. An array or a record clang cannot print ("*%p") passes its address: its offset directly.
// A pass with every bit set tells the read size of each unsigned value (and float from double). The generator
// cross-checks: every pass must make the same calls, and the bit offsets must be inside the record.
//
// It also prints, for the hand-written walkers, the offsets, sizes and signedness of the members they read, the
// constants, and the size and array count of each global of TI_GLOBALS (include/engine/rust/table_image_rust.h).
//
// Output: JSON lines on stdout (schema-gen.mjs turns them into Rust).

#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>
#include <stdlib.h>
#include <ctype.h>
#include <stddef.h>
#include <type_traits>
#include "modern/modern.h"
#include "engine/rust/table_image_rust.h"

// ---- recording ----
struct ev_arg { char conv; int len; bool star; const char *s; long long i; double d; const void *p; };
struct ev { char fmt[64]; int n; ev_arg a[8]; };
static ev evs[20000];
static int nev;
static bool overflow;

static int rec_cb(const char *fmt, ...)
{
    if (nev >= (int)(sizeof evs / sizeof evs[0])) { overflow = true; return 0; }
    ev &e = evs[nev++];
    strncpy(e.fmt, fmt, sizeof e.fmt - 1);
    e.fmt[sizeof e.fmt - 1] = 0;
    e.n = 0;
    va_list ap;
    va_start(ap, fmt);
    // the same parse as table_image.cpp's ti_cb
    for (const char *f = fmt; *f && e.n < 8; f++) {
        if (*f != '%') continue;
        if (f[1] == '%') { f++; continue; }
        bool star = f > fmt && f[-1] == '*';
        f++;
        while (*f && strchr("-+ #0", *f)) f++;
        while (isdigit((unsigned char)*f)) f++;
        if (*f == '.') { f++; while (isdigit((unsigned char)*f)) f++; }
        int len = 0;
        if (*f == 'h') { len = 1; f++; if (*f == 'h') { len = 2; f++; } }
        else if (*f == 'l') { len = 3; f++; if (*f == 'l') { len = 4; f++; } }
        else if (*f == 'z' || *f == 'j' || *f == 't') { len = 5; f++; }
        else if (*f == 'L') { len = 6; f++; }
        ev_arg &x = e.a[e.n++];
        x.conv = *f; x.len = len; x.star = star; x.s = NULL; x.i = 0; x.d = 0; x.p = NULL;
        switch (*f) {
        case 's': x.s = va_arg(ap, const char *); break;
        case 'd': case 'i':
            if (len == 4 || len == 5) x.i = va_arg(ap, long long);
            else if (len == 3) x.i = va_arg(ap, long);
            else { int v = va_arg(ap, int); x.i = len == 1 ? (short)v : len == 2 ? (signed char)v : v; }
            break;
        case 'u': case 'x': case 'X': case 'o': case 'c':
            if (len == 4 || len == 5) x.i = (long long)va_arg(ap, unsigned long long);
            else if (len == 3) x.i = va_arg(ap, unsigned long);
            else { unsigned v = va_arg(ap, unsigned); x.i = len == 1 ? (unsigned short)v : len == 2 ? (unsigned char)v : v; }
            break;
        case 'f': case 'F': case 'e': case 'E': case 'g': case 'G': case 'a': case 'A':
            x.d = len == 6 ? (double)va_arg(ap, long double) : va_arg(ap, double);
            break;
        case 'p': x.p = va_arg(ap, const void *); break;
        default: break;
        }
    }
    va_end(ap);
    return 0;
}

static void json_str(const char *s)
{
    putchar('"');
    for (; s && *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (c == '"' || c == '\\') printf("\\%c", c);
        else if (c == '\n') printf("\\n");
        else if (c < 0x20 || c > 0x7e) printf("\\u%04x", c);
        else putchar(c);
    }
    putchar('"');
}

// the value's bit 0 (for the bit-index passes)
static int bit0(const ev_arg &x)
{
    switch (x.conv) {
    case 's': return (int)((size_t)x.s & 1);
    case 'p': return (int)((size_t)x.p & 1);
    case 'f': case 'F': case 'e': case 'E': case 'g': case 'G': case 'a': case 'A': {
        // a float arrives as a double: its bits survive the round trip (the low bit included, NaN payloads too)
        float f = (float)x.d;
        double back = (double)f;
        unsigned long long db; memcpy(&db, &x.d, 8);
        unsigned long long bb; memcpy(&bb, &back, 8);
        if (db == bb) { unsigned fb; memcpy(&fb, &f, 4); return (int)(fb & 1); }
        return (int)(db & 1);
    }
    default: return (int)(x.i & 1);
    }
}

static unsigned char *probe;
static size_t probe_size;
static void fill_pass(int k)   // k < 0: every bit set
{
    for (size_t o = 0; o < probe_size; o++) {
        unsigned char b = 0;
        for (int j = 0; j < 8; j++) {
            unsigned long long bit = o * 8 + j;
            if (k < 0 || ((bit >> k) & 1)) b |= (unsigned char)(1 << j);
        }
        probe[o] = b;
    }
}

static int failures;

template <class T> static void dump_type(const char *key)
{
    probe_size = sizeof(T);
    probe = (unsigned char *)_aligned_malloc(probe_size + 64, 64);
    static ev first[20000];
    static unsigned long long bitoff[20000];
    int passes = 1;
    while ((1ull << passes) < probe_size * 8) passes++;
    int n0 = 0;
    memset(bitoff, 0, sizeof bitoff);
    for (int k = 0; k < passes; k++) {
        fill_pass(k);
        nev = 0;
        __builtin_dump_struct((const T *)probe, &rec_cb);
        if (k == 0) { memcpy(first, evs, sizeof(ev) * nev); n0 = nev; }
        else if (nev != n0) { fprintf(stderr, "%s: pass %d made %d calls, pass 0 %d\n", key, k, nev, n0); failures++; }
        for (int i = 0; i < nev && i < n0; i++) {
            if (strcmp(evs[i].fmt, first[i].fmt)) { fprintf(stderr, "%s: call %d differs between passes\n", key, i); failures++; }
            if (evs[i].n >= 4 && !evs[i].a[evs[i].n - 1].star && evs[i].a[0].conv == 's')
                bitoff[i] |= (unsigned long long)bit0(evs[i].a[evs[i].n - 1]) << k;
        }
    }
    // every bit set: the read size of each unsigned value
    fill_pass(-1);
    nev = 0;
    __builtin_dump_struct((const T *)probe, &rec_cb);
    printf("{\"type\":");
    json_str(key);
    printf(",\"size\":%zu,\"align\":%zu,\"calls\":[", sizeof(T), alignof(T));
    for (int i = 0; i < n0; i++) {
        const ev &e = first[i];
        const ev &ones = evs[i];
        printf("%s{\"fmt\":", i ? "," : "");
        json_str(e.fmt);
        printf(",\"args\":[");
        for (int j = 0; j < e.n; j++) {
            const ev_arg &x = e.a[j];
            printf("%s{\"conv\":\"%c\",\"len\":%d,\"star\":%s", j ? "," : "", x.conv ? x.conv : '?', x.len, x.star ? "true" : "false");
            if (x.conv == 's' && (j < e.n - 1 || e.n < 4)) { printf(",\"s\":"); json_str(x.s); }   // not a field's text value (a pointer)
            if (x.conv == 'u' && j == 3 && e.n == 5) printf(",\"width\":%lld", x.i);   // a bit-field's width
            printf("}");
        }
        printf("]");
        if (e.n >= 4 && e.a[0].conv == 's') {
            const ev_arg &v = e.a[e.n - 1];
            if (v.star) {
                long long off = (const unsigned char *)v.p - probe;
                if (off < 0 || off >= (long long)probe_size) { fprintf(stderr, "%s: call %d address outside the record\n", key, i); failures++; }
                printf(",\"off\":%lld", off);
            } else {
                unsigned long long b = bitoff[i];
                if (b >= probe_size * 8) { fprintf(stderr, "%s: call %d bit offset %llu outside the record\n", key, i, b); failures++; }
                printf(",\"bit\":%llu", b);
                const ev_arg &o = ones.a[ones.n - 1];
                if (o.conv == 'f' || o.conv == 'F' || o.conv == 'e' || o.conv == 'E' || o.conv == 'g' || o.conv == 'G' || o.conv == 'a' || o.conv == 'A') {
                    unsigned long long db; memcpy(&db, &o.d, 8);
                    printf(",\"fsize\":%d", (db & 0x1fffffffull) == 0 ? 4 : 8);
                } else if (o.conv != 's' && o.conv != 'p') {
                    printf(",\"ones\":\"%llx\"", (unsigned long long)o.i);
                }
            }
        }
        printf("}");
    }
    printf("]}\n");
    _aligned_free(probe);
}

template <class T> struct ti_arr { static const size_t count = 0, elem = 0; };
template <class T, size_t N> struct ti_arr<T[N]> { static const size_t count = N, elem = sizeof(T); };

#define RT(e) std::remove_cv_t<std::remove_reference_t<decltype(e)>>
#define TY(key, ...) dump_type<__VA_ARGS__>(key);
// a member read by hand: offset, size, signedness, whether a pointer
#define MEM(key, T, m) { T *z_ = (T *)0; (void)z_; \
    printf("{\"const\":\"%s\",\"off\":%zu,\"size\":%zu,\"signed\":%d,\"ptr\":%d}\n", key, offsetof(T, m), sizeof(((T *)0)->m), \
           (int)std::is_signed<RT(((T *)0)->m)>::value, (int)std::is_pointer<RT(((T *)0)->m)>::value); }
#define VAL(key, e) printf("{\"value\":\"%s\",\"v\":%lld}\n", key, (long long)(e));
#define GLOBAL(n) printf("{\"global\":\"%s\",\"size\":%zu,\"count\":%zu,\"elem\":%zu}\n", #n, sizeof(n), ti_arr<RT(n)>::count, ti_arr<RT(n)>::elem);

int main()
{
    setvbuf(stdout, NULL, _IOFBF, 1 << 20);
    // ---- the record types the table image dumps (its tables' rec() calls, and the registry ti_types) ----
    TY("materials", RT(materials[0]))
    TY("item_types", RT(item_types[0]))
    TY("item_weapon", RT(item_types[0].weapon))
    TY("spells", RT(spells[0]))
    TY("spell_groups", RT(spell_groups[0]))
    TY("xp_levels", RT(xp_level_table[0]))
    TY("music_tracks", RT(music_tracks[0]))
    TY("sounds", RT(sounds[0]))
    TY("boss_evil_joseph", RT(evil_joseph.moves[0][0]))
    TY("boss_ghost_rider", RT(ghost.attacks[0][0]))
    TY("boss_giant_salamanka", RT(gsal.moves[0][0]))
    TY("boss_machival", RT(machival.attacks[0][0]))
    TY("boss_murod_oni", RT(murod_oni.moves[0][0]))
    TY("boss_phoenix", RT(phoenix.attacks[0][0]))
    TY("boss_pyrul", RT(pyrul.attacks[0][0]))
    TY("boss_serpent", RT(serpent.attacks[0][0]))
    TY("boss_titus", RT(titus.moves[0][0]))
    TY("conversation_speaker", conversation_speaker)
    TY("conversation_topic", conversation_topic)
    TY("conversation_line", conversation_line)
    TY("conversation_topic_ref", conversation_topic_ref)
    TY("conversation_quest_ref", conversation_quest_ref)
    TY("conversation_speaker_ref", conversation_speaker_ref)
    TY("conversation_save_info", conversation_save_info)
    TY("level_effects", RT(level_effects[0]))
    TY("level_ambients", RT(level_ambients[0]))
    TY("level_triggers", RT(level_triggers[0]))
    TY("level_shopkeepers", RT(level_shopkeepers[0]))
    TY("level_shop_items", RT(level_shop_items[0]))
    TY("level_info", RT(level_info))
    TY("navpoints", RT(navpoints[0]))
    TY("script_objects", RT(script_objects[0]))
    TY("lc_entries", RT(lc_entries[0]))
    TY("doors", RT(*level_s3d.door_records))
    TY("level_items", RT(level_items[0]))
    TY("cutscenes", RT(cutscene_entries[0]))
    TY("automap_labels", RT(automap_labels[0]))
    TY("pf_nodes", RT(*pf_nodes))
    TY("pf_edges", RT(*pf_edges))
    TY("pf_walls", RT(*pf_walls))
    TY("pf_layer_lists", RT(pf_layer_lists[0]))
    TY("pf_graphs", RT(pf_graphs[0][0]))
    TY("pf_vis_nodes", pf_vis_node)
    TY("pf_cells", pf_cell)
    TY("pf_grid_row", pf_grid_row)
    TY("pf_grid_cell", pf_grid_cell)
    TY("pf_bounds", RT(pf_bounds))
    TY("fonts", RT(gr_fonts[0]))
    TY("font_chars", RT(*gr_fonts[0].chars))
    TY("effect_bases", RT(effect_bases[0]))
    TY("ca_preload", RT(ca_preload_tbl))
    TY("ca_characters", RT(ca_characters[0]))
    TY("cutscene_script", RT(cutscene_script_objects[0]))
    TY("cutscene_navpoints", RT(cutscene_navpoints[0]))
    // the registry's records (table_image.cpp's ti_types, TI_S)
    TY("xp_level_gain", xp_level_gain) TY("quaternion", quaternion) TY("ca_trigger", ca_trigger) TY("GameTimer", GameTimer)
    TY("vector3", vector3) TY("vector2", vector2) TY("matrix", matrix) TY("boss_attack", boss_attack) TY("sound_ref", sound_ref)
    TY("item_mod", item_mod) TY("item_stat_mod", item_stat_mod) TY("script_action", script_action)
    TY("cutscene_camera_sequence", cutscene_camera_sequence) TY("rect2d", rect2d) TY("item_charge_effect", item_charge_effect)
    TY("item_triggered_effect", item_triggered_effect) TY("cutscene_effect", cutscene_effect)
    TY("cutscene_shot_effect", cutscene_shot_effect) TY("cutscene_minitrack", cutscene_minitrack) TY("cutscene_fog", cutscene_fog)
    TY("cutscene_visset", cutscene_visset) TY("cutscene_fade", cutscene_fade)
    // the registry's numbers (TI_P): their sizes
    VAL("SZ_LONG", sizeof(long)) VAL("SZ_BOOL", sizeof(bool)) VAL("SZ_DWORD", sizeof(DWORD)) VAL("SZ_BOOL_WIN", sizeof(BOOL))
    VAL("SZ_uint", sizeof(uint)) VAL("SZ_ushort", sizeof(ushort)) VAL("SZ_ubyte", sizeof(ubyte))

    // ---- the members the hand-written walkers read ----
    typedef RT(pf_graphs[0][0]) pf_graph_t;
    typedef RT(pf_layer_lists[0]) pf_layer_list_t;
    typedef RT(conversation_db) conversation_t;
    typedef RT(level_script_table[0]) level_script_t;
    typedef RT(quest_table[0]) quest_t;
    typedef RT(quest_table[0].steps[0]) quest_step_t;
    typedef RT(gr_fonts[0]) font_t;
    typedef RT(ca_characters[0]) ca_character_t;
    typedef RT(level_s3d) s3d_t;
    typedef RT(sounds[0]) sound_t;
    typedef RT(item_types[0]) item_t;
    typedef RT(cutscene_entries[0]) cutscene_t;
    typedef RT(*conversation_db.speakers->topics->lines->actions) action_t;
    MEM("PFG_POINTS", pf_graph_t, points) MEM("PFG_COUNT", pf_graph_t, count) MEM("PFG_POINTS_B", pf_graph_t, points_b)
    MEM("PFG_COUNT_B", pf_graph_t, count_b) MEM("PFG_CELLS", pf_graph_t, cells) MEM("PFG_NUM_BSP", pf_graph_t, num_bsp)
    MEM("PFG_GRID_ROWS", pf_graph_t, grid.rows) MEM("PFG_GRID_NUM_ROWS", pf_graph_t, grid.num_rows)
    MEM("PFV_LINKS", pf_vis_node, links) MEM("PFV_NUM_LINKS", pf_vis_node, num_links)
    MEM("PFC_NEXT", pf_cell, next)
    MEM("PFR_CELLS", pf_grid_row, cells) MEM("PFR_NUM_CELLS", pf_grid_row, num_cells)
    MEM("PFGC_WALLS", pf_grid_cell, walls) MEM("PFGC_NUM_WALLS", pf_grid_cell, num_walls)
    MEM("PFL_LIST", pf_layer_list_t, list) MEM("PFL_COUNT", pf_layer_list_t, count)
    VAL("PFL_ITEM_SIZE", sizeof(*pf_layer_lists[0].list)) VAL("PFL_ITEM_SIGNED", std::is_signed<RT(*pf_layer_lists[0].list)>::value)
    VAL("PF_BSP_SIZE", sizeof(pf_bsp))
    MEM("PFB_TYPE", pf_bsp, type) MEM("PFB_DATA", pf_bsp, data) MEM("PFB_FRONT", pf_bsp, front) MEM("PFB_BACK", pf_bsp, back)
    MEM("CONV_NAME_COUNT", conversation_t, name_count) MEM("CONV_NAMES", conversation_t, names) MEM("CONV_SPEAKERS", conversation_t, speakers)
    MEM("CONV_POOL_START", conversation_t, pool.start) MEM("CONV_POOL_BLOCK_SIZE", conversation_t, pool.block_size)
    VAL("CONV_NAMES_ES", sizeof(conversation_db.names[0]))
    MEM("CSP_NEXT", conversation_speaker, next) MEM("CSP_TOPICS", conversation_speaker, topics)
    MEM("CTO_NEXT", conversation_topic, next) MEM("CTO_LINES", conversation_topic, lines)
    MEM("CTO_ADD_TOPICS", conversation_topic, add_topics) MEM("CTO_REMOVE_TOPICS", conversation_topic, remove_topics)
    MEM("CTO_ADD_INITIAL_TOPICS", conversation_topic, add_initial_topics) MEM("CTO_REMOVE_INITIAL_TOPICS", conversation_topic, remove_initial_topics)
    MEM("CTO_HIDE_TOPICS", conversation_topic, hide_topics) MEM("CTO_UNHIDE_TOPICS", conversation_topic, unhide_topics)
    MEM("CTO_HIDE_QUESTS", conversation_topic, hide_quests) MEM("CTO_UNHIDE_QUESTS", conversation_topic, unhide_quests)
    MEM("CTO_SET_IMPORTANT", conversation_topic, set_important) MEM("CTO_CLEAR_IMPORTANT", conversation_topic, clear_important)
    MEM("CTO_SET_HAIL_TOPICS", conversation_topic, set_hail_topics)
    MEM("CLI_NEXT", conversation_line, next) MEM("CLI_ACTIONS", conversation_line, actions)
    MEM("CTR_NEXT", conversation_topic_ref, next) MEM("CQR_NEXT", conversation_quest_ref, next) MEM("CSR_NEXT", conversation_speaker_ref, next)
    MEM("ACT_KIND", action_t, kind) MEM("ACT_VALUE", action_t, value) MEM("ACT_SPECIES", action_t, species)
    MEM("ACT_NAME", action_t, name) MEM("ACT_FLAG", action_t, flag) MEM("ACT_NEXT", action_t, next)
    MEM("LS_NAME", level_script_t, name) MEM("LS_NUM_FLAGS", level_script_t, num_flags) MEM("LS_FLAG_HASHES", level_script_t, flag_hashes)
    MEM("LS_NUM_INTS", level_script_t, num_ints) MEM("LS_INT_HASHES", level_script_t, int_hashes)
    MEM("LS_NUM_FLOATS", level_script_t, num_floats) MEM("LS_FLOAT_HASHES", level_script_t, float_hashes)
    MEM("LS_AUTOMAP_LAYERS", level_script_t, automap_layers) VAL("LS_SIZE", sizeof(level_script_t))
    MEM("Q_NAME", quest_t, name) MEM("Q_SIDE_QUEST", quest_t, side_quest) MEM("Q_NUM_STEPS", quest_t, num_steps)
    MEM("Q_INVALIDATE_STEP", quest_t, invalidate_step) MEM("Q_STEPS", quest_t, steps) VAL("Q_SIZE", sizeof(quest_t))
    MEM("QS_TEXT", quest_step_t, text) MEM("QS_FLAG_HASH", quest_step_t, flag_hash) VAL("QS_SIZE", sizeof(quest_step_t))
    VAL("Q_NUM_STEP_SLOTS", sizeof(quest_table[0].steps) / sizeof(quest_table[0].steps[0]))
    MEM("F_SIGNATURE", font_t, signature) MEM("F_CHARS", font_t, chars) MEM("F_NUM_CHARS", font_t, num_chars)
    MEM("F_NUM_KERN_PAIRS", font_t, num_kern_pairs) MEM("F_KERN_DATA", font_t, kern_data) MEM("F_PIXEL_DATA", font_t, pixel_data)
    MEM("F_PIXEL_BYTES", font_t, pixel_data_size) MEM("F_PALETTE", font_t, palette) MEM("F_FORMAT", font_t, format)
    VAL("F_SIZE", sizeof(font_t)) VAL("F_CHAR_SIZE", sizeof(*gr_fonts[0].chars))
    MEM("CA_FLAGS", ca_character_t, flags) VAL("CA_SIZE", sizeof(ca_character_t))
    MEM("S3D_DOOR_RECORDS", s3d_t, door_records) MEM("S3D_NUM_DOOR_RECORDS", s3d_t, num_door_records)
    VAL("DOOR_SIZE", sizeof(*level_s3d.door_records))
    MEM("SND_NAME", sound_t, name)
    MEM("IT_KIND", item_t, kind) MEM("IT_WEAPON", item_t, weapon) MEM("IT_ARMOUR_TEXTURES", item_t, armour_textures)
    VAL("IT_ARMOUR_TEXTURE_SIZE", sizeof(item_types[0].armour_textures[0][0][0]))
    MEM("SP_POOL", StringPool, pool) MEM("SP_LENGTH", StringPool, length) MEM("SP_MAX_LENGTH", StringPool, max_length)
    MEM("NRA_START", NoRlsAllocPool, start) MEM("NRA_CURRENT", NoRlsAllocPool, current) MEM("NRA_BLOCK_SIZE", NoRlsAllocPool, block_size)
    MEM("MP_DESTINATION", Mempool, destination) MEM("MP_SIZE", Mempool, size)
    MEM("LI_FILENAME", RT(level_info), filename) VAL("LI_FILENAME_LEN", sizeof(level_info.filename))
    VAL("BOSS_EVIL_JOSEPH_OFF", offsetof(RT(evil_joseph), moves)) VAL("BOSS_EVIL_JOSEPH_N", sizeof(evil_joseph.moves) / sizeof(evil_joseph.moves[0]))
    VAL("BOSS_GHOST_RIDER_OFF", offsetof(RT(ghost), attacks)) VAL("BOSS_GHOST_RIDER_N", sizeof(ghost.attacks) / sizeof(ghost.attacks[0]))
    VAL("BOSS_GIANT_SALAMANKA_OFF", offsetof(RT(gsal), moves)) VAL("BOSS_GIANT_SALAMANKA_N", sizeof(gsal.moves) / sizeof(gsal.moves[0]))
    VAL("BOSS_MACHIVAL_OFF", offsetof(RT(machival), attacks)) VAL("BOSS_MACHIVAL_N", sizeof(machival.attacks) / sizeof(machival.attacks[0]))
    VAL("BOSS_MUROD_ONI_OFF", offsetof(RT(murod_oni), moves)) VAL("BOSS_MUROD_ONI_N", sizeof(murod_oni.moves) / sizeof(murod_oni.moves[0]))
    VAL("BOSS_PHOENIX_OFF", offsetof(RT(phoenix), attacks)) VAL("BOSS_PHOENIX_N", sizeof(phoenix.attacks) / sizeof(phoenix.attacks[0]))
    VAL("BOSS_PYRUL_OFF", offsetof(RT(pyrul), attacks)) VAL("BOSS_PYRUL_N", sizeof(pyrul.attacks) / sizeof(pyrul.attacks[0]))
    VAL("BOSS_SERPENT_OFF", offsetof(RT(serpent), attacks)) VAL("BOSS_SERPENT_N", sizeof(serpent.attacks) / sizeof(serpent.attacks[0]))
    VAL("BOSS_TITUS_OFF", offsetof(RT(titus), moves)) VAL("BOSS_TITUS_N", sizeof(titus.moves) / sizeof(titus.moves[0]))
    VAL("CSI_STRIDE", (char *)CONVERSATION_SAVE_INFO(0, 1) - (char *)CONVERSATION_SAVE_INFO(0, 0))
    // ---- the constants ----
    VAL("PF_NUM_SIZES", PF_NUM_SIZES) VAL("PF_MAX_LAYERS", PF_MAX_LAYERS) VAL("MAX_ITEM_TYPES", MAX_ITEM_TYPES)
    VAL("MAX_QUESTS", MAX_QUESTS) VAL("NUM_LEVEL_SCRIPTS", NUM_LEVEL_SCRIPTS) VAL("MAX_CUTSCENES", MAX_CUTSCENES)
    VAL("MAX_FONTS", MAX_FONTS) VAL("CA_MAX_CHARACTERS", CA_MAX_CHARACTERS) VAL("CA_LOADED", CA_LOADED)
    VAL("FONT_FORMAT_PAL8", FONT_FORMAT_PAL8) VAL("SND_MAX_SOUNDS", SND_MAX_SOUNDS) VAL("BOSS_MAX_OFFENSE_POINTS", BOSS_MAX_OFFENSE_POINTS)
    VAL("MAX_EFFECT_NAMES", MAX_EFFECT_NAMES)
    // ---- the globals (TI_GLOBALS, in its order) ----
    TI_GLOBALS(GLOBAL)
    fflush(stdout);
    if (overflow) { fprintf(stderr, "event buffer overflow\n"); failures++; }
    fprintf(stderr, "schema-gen: %d failures\n", failures);
    return failures ? 1 : 0;
}
