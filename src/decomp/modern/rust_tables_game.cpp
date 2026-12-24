// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module tables_game (the table parsers of
// the game's records: conversations, items, materials, spells, experience, credits, surfaces, music and feedback,
// sounds, boss attacks) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_TABLES_GAME. Not original
// code. Notes: src/rust/notes/tables_game.md.
//
// - The public names of the ten parsers. Each keeps its frame here (the File / TextFile / NoRlsAllocPool locals with
//   their constructors and destructors, in the C++'s order) and passes the objects to the Rust body
//   (src/rust/pathfinding/src/tables_game.rs), which parses into them.
// - The shims rs_tables_game_cb_*: every call the Rust makes into the C++ (TextFile's members, the pools, the
//   conversation records' members, the game functions).
// - --rust-check: a parser runs once per game start or per level and writes pools, sound handles, bitmaps and paths,
//   so it cannot run twice: all ten are trace-only and the check build runs the C++ (cpp_<name>). Their checks are the
//   table image ([Debug] TableImage, helper_b), FileTrace and the difftest (tools/rust-tables_game-difftest.mjs).
#if defined(RUST_TABLES_GAME) && !defined(RUST_TABLES_GAME_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/tables_game.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include "vsdk/os/debug.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/snd/snd.h"
#include "summoner/interface/new_credits.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "experimental/experimental.h"
#include "engine/rust/tables_game_rust.h"
#include "engine/rust/rust_glue.h"

extern Mempool level_mempool;                       // game/s3d.cpp
void spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref);   // game/spells.cpp

static const char *const fn_names[TG_F_COUNT] = {
    "boss_ai_parse_table", "music_feedback_parse_tables", "surfaces_parse_table", "items_parse_table",
    "materials_parse_table", "credits_parse_table", "spells_parse_table", "conversation::parse_table",
    "experience_parse_table", "sounds_parse_table",
};
static const unsigned char fn_checked[TG_F_COUNT] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };

// ---- The shims ------------------------------------------------------------------------------------------------------

extern "C" {
#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_tables_game_cb_tf_open(TextFile *tf, const char *name, int path_id) { return tf->Open(name, path_id); }
void rs_tables_game_cb_tf_close(TextFile *tf) { tf->Close(); }
void rs_tables_game_cb_tf_rewind(TextFile *tf) { tf->Rewind(); }
bool rs_tables_game_cb_tf_skip_to(TextFile *tf, const char *s, const char *stop) { return tf->SkipTo(s, stop); }
void rs_tables_game_cb_tf_expect(TextFile *tf, const char *s) { tf->Expect(s); }
bool rs_tables_game_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
bool rs_tables_game_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
int rs_tables_game_cb_tf_parse_int(TextFile *tf) { return tf->ParseInt(); }
float rs_tables_game_cb_tf_parse_float(TextFile *tf) { return tf->ParseFloat(); }
int rs_tables_game_cb_tf_parse_string(TextFile *tf, char *buf, int size, char open, char close)
{
    return tf->ParseString(buf, size, open, close);
}
int rs_tables_game_cb_tf_parse_type_string(TextFile *tf, const char **names, int n) { return tf->ParseTypeString(names, n); }
bool rs_tables_game_cb_tf_read_line(TextFile *tf, char *buf, int size) { return tf->ReadLine(buf, size); }
unsigned int rs_tables_game_cb_tf_checksum(TextFile *tf) { return tf->Checksum(); }
void rs_tables_game_cb_tf_get_position(TextFile *tf, TextFilePosition *pos) { tf->GetPosition(pos); }
void rs_tables_game_cb_tf_set_position(TextFile *tf, TextFilePosition *pos) { tf->SetPosition(pos); }
int rs_tables_game_cb_tf_parse_int_list(TextFile *tf, int *list, int max) { return tf->ParseIntList(list, max, 0); }
#endif

#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tables_game_cb_pool_init(NoRlsAllocPool *p, void *buf, int size) { p->Init(buf, size); }
void *rs_tables_game_cb_pool_alloc(NoRlsAllocPool *p, int size) { return p->Alloc(size); }
void rs_tables_game_cb_pool_reset(NoRlsAllocPool *p) { p->Reset(); }
void rs_tables_game_cb_sp_reset(StringPool *sp) { sp->Reset(); }
const char *rs_tables_game_cb_sp_add_unique(StringPool *sp, const char *s) { return sp->AddUnique(s); }
char *rs_tables_game_cb_sp_add_quoted(StringPool *sp, TextFile *tf) { return sp->AddQuoted(tf); }
#endif

#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tables_game_cb_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
int rs_tables_game_cb_spell_find_by_name(const char *name) { return spell_find_by_name(name); }
bool rs_tables_game_cb_file_find(File *f, const char *name, int path_id) { return f->find(name, path_id); }
void rs_tables_game_cb_file_strip_ext(char *out, const char *name) { file_strip_ext(out, name); }
int rs_tables_game_cb_bm_find(const char *name) { return bm_find(name); }
int rs_tables_game_cb_bm_load(const char *name, int path_id, int unk) { return bm_load(name, path_id, unk); }
void rs_tables_game_cb_surface_sound_table_reset() { surface_sound_table_reset(); }
int rs_tables_game_cb_snd_get_handle(const char *name, float a, float b, float c, int group, bool from_start)
{
    return snd_get_handle(name, a, b, c, group, from_start);
}
const char *rs_tables_game_cb_localize_get_language_name() { return localize_get_language_name(); }
char *rs_tables_game_cb_localize_remap_charset(char *text, int to_font) { return localize_remap_charset(text, to_font); }
bool rs_tables_game_cb_is_blank(const char *s) { return is_blank(s); }
int rs_tables_game_cb_damage_type_to_status(int spell) { return damage_type_to_status(spell); }
int rs_tables_game_cb_hero_model_index(const char *name) { return hero_model_index(name); }
void rs_tables_game_cb_credits_exit() { credits_exit(); }
void rs_tables_game_cb_set_current_mempool(Mempool *pool) { set_current_mempool(pool); }
#endif
Mempool *rs_tables_game_cb_level_mempool() { return &level_mempool; }
// The game's operator new[] (the current Mempool decides where the block lies), as credits_parse_table's new char[].
char *rs_tables_game_cb_new_chars(size_t n) { return new char[n]; }
#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tables_game_cb_credits_get_line_size(int *w, int *h, char *s) { credits_get_line_size(w, h, s); }
int rs_tables_game_cb_gr_split_str(int *lens, int *offs, const char *s, int max_w, int max_lines, char ignore, int font)
{
    return gr_split_str(lens, offs, s, max_w, max_lines, ignore, font);
}
int rs_tables_game_cb_file_add_path(const char *dir, const char *exts) { return file_add_path(dir, exts); }
void rs_tables_game_cb_spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref) { spells_parse_sound(tf, spell, ref); }
void rs_tables_game_cb_experience_parse_level(TextFile *tf, xp_level *level) { experience_parse_level(tf, level); }
#endif
void rs_tables_game_cb_snd_init_sounds() { snd_init_sounds(); }
#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tables_game_cb_sounds_parse_entry(TextFile *tf, int index) { sounds_parse_entry(tf, index); }
#endif

#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_tables_game_cb_conv_has_speaker(conversation *c, const char *name) { return c->has_speaker(name); }
bool rs_tables_game_cb_conv_has_speaker_hash(conversation *c, unsigned int hash) { return c->has_speaker_hash(hash); }
int rs_tables_game_cb_name_hash_nocase(const char *name) { return name_hash_nocase(name); }
int rs_tables_game_cb_conv_find_name(conversation *c, const char *name) { return c->find_name(name); }
int rs_tables_game_cb_conv_add_name(conversation *c, char *name) { return c->add_name(name); }
conversation_speaker *rs_tables_game_cb_conv_alloc_speaker(conversation *c, const char *name) { return c->alloc_speaker(name); }
int rs_tables_game_cb_conv_parse_cflags(conversation *c, TextFile *tf) { return c->parse_cflags(tf); }
conversation_topic *rs_tables_game_cb_conv_alloc_topic(conversation *c, const char *name, const char *text, bool listed)
{
    return c->alloc_topic(name, text, listed);
}
conversation_speaker *rs_tables_game_cb_conv_find_speaker(conversation *c, const char *name) { return c->find_speaker(name); }
void rs_tables_game_cb_conv_add_speaker(conversation *c, conversation_speaker *s) { c->add_speaker(s); }
conversation_topic *rs_tables_game_cb_speaker_find_topic(conversation_speaker *s, const char *name) { return s->find_topic(name); }
void rs_tables_game_cb_speaker_add_topic(conversation_speaker *s, conversation_topic *t) { s->add_topic(t); }
void rs_tables_game_cb_topic_add_line(conversation_topic *t, conversation_line *line) { t->add_line(line); }
#endif
// The push member of each reference kind (parse_table's switch on the kind).
void rs_tables_game_cb_topic_push(conversation_topic *t, int kind, void *r)
{
    switch (kind) {
    case 0: t->push_add_topic((conversation_topic_ref *)r); break;
    case 1: t->push_remove_topic((conversation_topic_ref *)r); break;
    case 2: t->push_add_initial_topic((conversation_topic_ref *)r); break;
    case 3: t->push_remove_initial_topic((conversation_topic_ref *)r); break;
    case 4: t->push_hide_topic((conversation_topic_ref *)r); break;
    case 5: t->push_unhide_topic((conversation_topic_ref *)r); break;
    case 6: t->push_hide_quest((conversation_quest_ref *)r); break;
    case 7: t->push_unhide_quest((conversation_quest_ref *)r); break;
    case 8: t->push_set_important((conversation_speaker_ref *)r); break;
    case 9: t->push_clear_important((conversation_speaker_ref *)r); break;
    case 10: t->push_set_hail_topic((conversation_topic_ref *)r); break;
    }
}
#ifndef RUST_TABLES_GAME_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_tables_game_cb_line_init(conversation_line *line, const char *text, int kind, const char *who) { line->init(text, kind, who); }
void rs_tables_game_cb_line_append_action(conversation_line *line, dialogue_action *a) { line->append_action(a); }
void rs_tables_game_cb_action_init(dialogue_action *a, const char *name, int kind, int value, int species)
{
    a->init(name, kind, value, species);
}
int rs_tables_game_cb_item_type_find(const char *name) { return item_type_find(name); }
int rs_tables_game_cb_level_script_find(const char *name) { return level_script_find(name); }
void rs_tables_game_cb_trim_whitespace(char *dest, const char *src, int max) { trim_whitespace(dest, src, max); }
int rs_tables_game_cb_quest_find_by_name(const char *name) { return quest_find_by_name(name); }
#endif
int rs_tables_game_cb_savegame_used() { return savegame_state.used; }
}

// ---- The counters and the report ------------------------------------------------------------------------------------

RG_COUNTERS(TG_F_COUNT);
RG_MODULE(M, "tables_game", TG_F_COUNT, fn_names, rs_tables_game_counters, fn_checked);
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_TABLES_GAME_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

static void report_at_exit() { rg_report(&M, &report_fmt, check_build, "at exit", NULL); }
void rust_tables_game_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build)
            exp_log("rust tables_game: check mode (--rust-check): the %d parsers are trace-only (they run once and write "
                    "pools, sounds, bitmaps and paths): the C++ runs; their checks are the table image, FileTrace and the "
                    "difftest", TG_F_COUNT);
        else
            exp_log("rust tables_game: --rust: the %d table parsers run in Rust", TG_F_COUNT);
        break;
    case 2:
        rg_report(&M, &report_fmt, check_build, "5 s", NULL);
        break;
    }
}
void rust_tables_game_level_loaded() {}

// ---- The public names -----------------------------------------------------------------------------------------------
// The frames: the locals the C++ declares, constructed in its order and destroyed at the end (the destructors run on
// every return, as the C++'s do). In the game builds (--rust: RUST_FILE_OBJECTS and RUST_ALLOCATORS are on) the Rust owns
// them (rs_tables_game_frame_*); the difftest, which links neither module, keeps them here.

#if !defined(RUST_TABLES_GAME_CHECK) && defined(RUST_FILE_OBJECTS) && defined(RUST_ALLOCATORS)
// The frames in Rust (helper_a's device 1: file_objects_* / allocators_* construct and destroy the locals).

void boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS],
                         int num_offense_points)
{
    rs_tables_game_frame_boss_ai_parse_table(filename, num_stages, &table[0][0], num_offense_points);
}
void music_feedback_parse_tables() { rs_tables_game_frame_music_feedback_parse_tables(); }
void surfaces_parse_table(const char *level_name) { rs_tables_game_frame_surfaces_parse_table(level_name); }
void items_parse_table() { rs_tables_game_frame_items_parse_table(); }
void materials_parse_table() { rs_tables_game_frame_materials_parse_table(); }
void credits_parse_table() { rs_tables_game_frame_credits_parse_table(); }
void spells_parse_table() { rs_tables_game_frame_spells_parse_table(); }
int conversation::parse_table(const char *script_name) { return rs_tables_game_frame_conversation_parse_table(this, script_name); }
void experience_parse_table() { rs_tables_game_frame_experience_parse_table(); }
void sounds_parse_table() { rs_tables_game_frame_sounds_parse_table(); }

#elif !defined(RUST_TABLES_GAME_CHECK)
// Without the frame-object device (the difftest): the frames in C++.

void boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS],
                         int num_offense_points)
{
    File f;
    TextFile tf;
    rs_tables_game_boss_ai_parse_table(&tf, filename, num_stages, &table[0][0], num_offense_points);
}
void music_feedback_parse_tables()
{
    TextFile tf;
    rs_tables_game_music_feedback_parse_tables(&tf);
}
void surfaces_parse_table(const char *level_name)
{
    File file;
    TextFile tf;
    rs_tables_game_surfaces_parse_table(&file, &tf, level_name);
}
void items_parse_table()
{
    TextFile tf;
    rs_tables_game_items_parse_table(&tf);
}
void materials_parse_table()
{
    TextFile tf;
    rs_tables_game_materials_parse_table(&tf);
}
void credits_parse_table()
{
    TextFile tf;
    TextFilePosition pos;
    rs_tables_game_credits_parse_table(&tf, &pos);
}
void spells_parse_table()
{
    TextFile tf;
    rs_tables_game_spells_parse_table(&tf);
}
int conversation::parse_table(const char *script_name)
{
    char pending_buffer[POOL64(0x2000)];
    char ext_buffer[POOL64(0x2000)];
    char speaker_buffer[POOL64(0x2000)];
    NoRlsAllocPool pending_pool;
    NoRlsAllocPool ext_pool;
    NoRlsAllocPool speaker_pool;
    TextFile tf;
    return rs_tables_game_conversation_parse_table(this, &tf, &pending_pool, pending_buffer, &ext_pool, ext_buffer,
                                                   &speaker_pool, speaker_buffer, script_name);
}
void experience_parse_table()
{
    TextFile tf;
    rs_tables_game_experience_parse_table(&tf);
}
void sounds_parse_table()
{
    TextFile tf;
    rs_tables_game_sounds_parse_table(&tf);
}

#else // RUST_TABLES_GAME_CHECK: trace-only, the C++ runs

void boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS],
                         int num_offense_points)
{
    RG_TRACE_ONLY(&M, TG_F_BOSS_AI_PARSE_TABLE, cpp_boss_ai_parse_table(filename, num_stages, table, num_offense_points));
}
void music_feedback_parse_tables() { RG_TRACE_ONLY(&M, TG_F_MUSIC_FEEDBACK_PARSE_TABLES, cpp_music_feedback_parse_tables()); }
void surfaces_parse_table(const char *level_name) { RG_TRACE_ONLY(&M, TG_F_SURFACES_PARSE_TABLE, cpp_surfaces_parse_table(level_name)); }
void items_parse_table() { RG_TRACE_ONLY(&M, TG_F_ITEMS_PARSE_TABLE, cpp_items_parse_table()); }
void materials_parse_table() { RG_TRACE_ONLY(&M, TG_F_MATERIALS_PARSE_TABLE, cpp_materials_parse_table()); }
void credits_parse_table() { RG_TRACE_ONLY(&M, TG_F_CREDITS_PARSE_TABLE, cpp_credits_parse_table()); }
void spells_parse_table() { RG_TRACE_ONLY(&M, TG_F_SPELLS_PARSE_TABLE, cpp_spells_parse_table()); }
int conversation::parse_table(const char *script_name)
{
    RG_TRACE_ONLY(&M, TG_F_CONVERSATION_PARSE_TABLE, RG_CPP_REF(conversation_tg_cpp, this)->cpp_parse_table(script_name));
}
void experience_parse_table() { RG_TRACE_ONLY(&M, TG_F_EXPERIENCE_PARSE_TABLE, cpp_experience_parse_table()); }
void sounds_parse_table() { RG_TRACE_ONLY(&M, TG_F_SOUNDS_PARSE_TABLE, cpp_sounds_parse_table()); }

#endif // RUST_TABLES_GAME_CHECK

#endif // RUST_TABLES_GAME
