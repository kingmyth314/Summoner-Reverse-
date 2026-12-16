// The differential test of the Rust port's ls_core module (2026-12-16, round 6: src/rust/notes/ls_core.md;
// tools/rust-ls_core-difftest.mjs builds and runs it). Not original code, no game files.
//
// Each case builds a random fake world: the level script table's flag / int / float name hashes and automap layers,
// the conversation save table (script names, "_m1" slots, speaker and topic counts), up to ten quests with steps and
// +Invalidate: entries, the savegame buffer laid out by the C++ (init_buffer and the 14 layout functions) and then
// filled at random (visit counts, level blocks, conversation blocks with real speaker / topic hashes, quest bits, the
// level item list, the current level's two-stage entries, map labels, hot buttons), cur_level_index, the level and
// script names, the console globals, a fake speaker list. Then one function runs on the C++ reference body (the
// public names bound to cpp_<name> by modern/rust_ls_core.cpp compiled with RUST_LS_CORE_CPPONLY) and, from the
// same start, on the Rust export rs_ls_core_<name>. Compared: the return value and outputs, every byte of the state
// (the buffer, the savegame object, the tables, the unit's globals, the fake records), and the ordered log of the
// calls into other C++ (the mocks below). The report goes to stderr (the unit's own printf output is stdout's).
// Exit code 0 when nothing differs.
//
// What it does not cover (the functions that walk characters, objects, containers, doors or the camera with a
// non-empty world, and the file I/O): see the notes' ledger; those are reached by the scenarios.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include "engine/rust/ls_core_rust.h"
#include "vsdk/os/console.h"
#include "vsdk/localize/localize.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/rendering/levelrender.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/automap.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"

// ---- generators: the world, and the mocks' answers (reset per side) ----
static uint64_t rng_state, ans_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static uint32_t ans() { ans_state ^= ans_state << 13; ans_state ^= ans_state >> 7; ans_state ^= ans_state << 17; return (uint32_t)ans_state; }

// ---- the call log ----
static char call_log[1 << 15];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    if (log_len >= sizeof call_log - 200)
        return;
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (k > 0)
        log_len += (size_t)k;
}

// ---- mocks of the game functions the tested code calls ----
int character_save_state_size() { return 0x17c; }
int lc_find_by_hash(unsigned int hash) { int r = (ans() % 3) ? (int)(ans() % 50) : -1; logf("lc_find %08x=%d;", hash, r); return r; }
char *localize_string_or_invalid(char **p) { return *p ? *p : (char *)"INVALID"; }
void file_strip_ext(char *out, const char *name)
{
    strcpy(out, name);
    char *d = strrchr(out, '.');
    if (d)
        *d = 0;
}
void file_change_ext(char *out, const char *name, const char *ext) { file_strip_ext(out, name); strcat(out, ext); }
void process_command(int t) { logf("process_command %d;", t); }
void print_to_console(const char *text, int flags) { logf("console \"%s\" %d;", text, flags); }
Character *party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index)
{
    logf("join %s %d %d %d %d;", name, level, leader, place_at_start, char_index);
    return NULL;
}
void party_set_level(int level) { logf("party_set_level %d;", level); }
void script_party_acquire_item(const char *name, int count) { logf("acquire %s %d;", name, count); }
int party_count_item_by_name(const char *name) { int r = ans() % 3; logf("count_item %s=%d;", name ? name : "(null)", r); return r; }
int conversation::set_topic_available(const char *speaker_name, const char *topic_name, bool available)
{
    logf("topic_available %s %s %d;", speaker_name, topic_name, available);
    return 0;
}
void dialogue_show_line(const char *text, int kind, conversation_slot *talker) { logf("show_line \"%s\" %d %p;", text, kind, (void *)talker); }
void hud_show_message(const char *text) { logf("hud \"%s\";", text); }
void party_inventory_add_type(int type, int count, int charges, int sort) { logf("inv_add %d %d %d %d;", type, count, charges, sort); }
void item_get_display_name(char *buf, ItemType *type) { sprintf(buf, "item#%d", (int)(type - item_types)); }
int party_inventory_find_type(ItemType *type) { int r = (ans() % 3) ? (int)(ans() % 4) : -1; logf("inv_find %d=%d;", (int)(type - item_types), r); return r; }
void party_inventory_remove(int slot, bool free_item, int sort) { logf("inv_remove %d %d %d;", slot, free_item, sort); }
void level_script_reparse() { logf("reparse;"); }
int music_find_by_name(const char *name) { logf("music %s;", name ? name : "(null)"); return 7; }
int gameseq_get_state() { int r = 3 + ans() % 2; logf("gameseq=%d;", r); return r; }
void sound_emitter_pause(int e) { logf("pause %d;", e); }
void sound_emitter_unpause(int e) { logf("unpause %d;", e); }
static char mock_use(const char *name) { logf("use %s;", name); return (char)(ans() & 1); }
static void mock_action(dialogue_action *a) { logf("action %d;", a->kind); }

// ---- the Rust exports under test ----
typedef savegame SG;
extern "C" {
int rs_ls_core_data_offset(SG *s, int level, int type, int index);
int rs_ls_core_get_visit_count(SG *s, int level);
void rs_ls_core_set_visit_count(SG *s, int level, int n);
void rs_ls_core_inc_visit_count(SG *s, int level);
int rs_ls_core_get_flag(SG *s, int level, const char *name);
void rs_ls_core_set_flag(SG *s, int level, const char *name, bool value);
int rs_ls_core_get_bit(SG *s, int level, int index);
void rs_ls_core_set_bit(SG *s, int level, int index, bool value);
int rs_ls_core_get_int(SG *s, int level, const char *name);
void rs_ls_core_set_int(SG *s, int level, const char *name, int value);
float rs_ls_core_get_float(SG *s, int level, const char *name);
void rs_ls_core_set_float(SG *s, int level, const char *name, float value);
int rs_ls_core_find_flag_level(SG *s, unsigned int hash);
void rs_ls_core_init_conversation_slot(SG *s, int level, int slot, conversation_speaker *sp);
bool rs_ls_core_has_conversation_data(SG *s, int level, int slot);
int rs_ls_core_get_speaker_bit(SG *s, int level, int slot, const char *speaker, int kind);
void rs_ls_core_set_speaker_bit(SG *s, int level, int slot, const char *speaker, int kind, bool v, bool p);
int rs_ls_core_get_topic_bit(SG *s, int level, int slot, const char *speaker, const char *topic, int kind);
void rs_ls_core_set_topic_bit(SG *s, int level, int slot, const char *speaker, const char *topic, int kind, bool v, bool p);
int rs_ls_core_get_quest_bit(SG *s, int q);
void rs_ls_core_set_quest_bit(SG *s, int q, bool v);
void rs_ls_core_quest_evaluate(SG *s, unsigned int h);
int rs_ls_core_level_item_add(SG *s, const char *name);
int rs_ls_core_level_item_remove(SG *s, const char *name);
int rs_ls_core_level_item_has(SG *s, const char *name);
void rs_ls_core_two_stage_set(SG *s, bool open, bool locked, lobj *obj);
void rs_ls_core_two_stage_get(SG *s, bool *open, bool *locked, lobj *obj);
void rs_ls_core_automap_label_add(SG *s, int level, int script, automap_label *l);
void rs_ls_core_automap_label_remove(SG *s, int level, int script, automap_label *l);
void rs_ls_core_automap_labels_reset_level(SG *s, int level, int script);
int rs_ls_core_automap_label_count(SG *s);
void rs_ls_core_hot_buttons_clear_member(SG *s, int member);
void rs_ls_core_hot_button_clear(SG *s, int member, int slot);
void rs_ls_core_hot_button_set(SG *s, int kind, int id, int member, int slot);
bool rs_ls_core_hot_button_get(SG *s, int *kind, int *id, int member, int slot);
void rs_ls_core_clear_buffer(SG *s);
void rs_ls_core_init_buffer(SG *s, ubyte *buf, int size);
void rs_ls_core_layout_header(SG *s);
void rs_ls_core_layout_thumbnail(SG *s);
void rs_ls_core_layout_level_data(SG *s);
void rs_ls_core_layout_conversation(SG *s);
void rs_ls_core_layout_items(SG *s);
void rs_ls_core_layout_inventory(SG *s);
void rs_ls_core_layout_living(SG *s);
void rs_ls_core_layout_camera(SG *s);
void rs_ls_core_layout_item_objects(SG *s);
void rs_ls_core_layout_quest_flags(SG *s);
void rs_ls_core_layout_level_items(SG *s);
void rs_ls_core_layout_two_stage(SG *s);
void rs_ls_core_layout_automap_labels(SG *s);
void rs_ls_core_layout_hot_buttons(SG *s);
void rs_ls_core_report_sizes(SG *s, int *off);
int rs_ls_core_report_read_sizes(SG *s, int *off);
int rs_ls_core_write_header(SG *s, const char *description);
int rs_ls_core_write_thumbnail(SG *s);
int rs_ls_core_write_items(SG *s);
int rs_ls_core_write_inventory(SG *s);
int rs_ls_core_chunk_stub(SG *s);
int rs_ls_core_read_header(SG *s, char *ln, char *sn, int *unk, float *t, char *desc, int *version);
void rs_ls_core_set_pending_load(SG *s, const char *filename, int slot);
int rs_ls_core_pending_load_length(SG *s);
void rs_ls_core_level_script_event_flag_clear();
void rs_ls_core_game_stage_set(int stage);
int rs_ls_core_game_stage_get();
int rs_ls_core_savegame_location_allowed();
void rs_ls_core_cmd_preparse_scripts();
void rs_ls_core_cmd_gamestage();
void rs_ls_core_cmd_savegame();
void rs_ls_core_cmd_loadgame();
void rs_ls_core_level_script_select();
int rs_ls_core_level_script_load_steps(const char *level_file);
void rs_ls_core_navpoints_reset();
void rs_ls_core_conversation_execute_action(dialogue_action *a);
char rs_ls_core_level_script_use(const char *name);
int rs_ls_core_level_script_flag_hash_known(unsigned int hash);
int rs_ls_core_level_script_int_hash_known(unsigned int hash);
int rs_ls_core_name_hash_nocase(const char *name);
int rs_ls_core_quest_find_by_name(const char *name);
void rs_ls_core_quest_journal_set_entry(int quest, int value);
int rs_ls_core_quest_get_current_step(int quest);
int rs_ls_core_level_script_find(const char *level_name);
int rs_ls_core_level_script_find_index(int level, const char *script_name);
int rs_ls_core_level_table_find_id(int level);
void rs_ls_core_level_format_display_name(char *out, int level);
char *rs_ls_core_level_table_display_name(int level);
void rs_ls_core_level_ambient_pause_all();
void rs_ls_core_level_ambient_unpause_all();
void rs_ls_core_set_flag(SG *s, int level, const char *name, bool value);
void rs_ls_core_refresh_object_flags();
void rs_ls_core_refresh_character_flags();
}

// ---- name pools ----
static const char *const flag_names[] = {
    "ready_for_end", "trapped_titus", "trapped_luminar", "trapped_pyrul", "got_scrolls", "found_yago",
    "got_ring_of_jade", "got_ring_of_forest", "got_ring_of_wind", "got_ring_of_water", "found_rosalind2",
    "found_joseph", "act2_done", "found_galienne", "got_ring_of_fire", "got_ring_of_stone", "found_jekhar",
    "got_ring_of_light", "iona_ext_found_rosalind", "got_ring_of_darkness", "lenele1c_flag_found_flece",
    "sewer_grate_open", "sewer_found_tb", "lpalaceint_yago_found", "room8", "pyrulstart", "got_laharah_spirit",
    "mach_intro", "Room1", "BOSS_DEAD", "met_flece", "x", "unused_flag",
};
#define NFLAGS (int)(sizeof flag_names / sizeof *flag_names)
static const char *const var_names[] = { "counter", "Kills", "timer_a", "gold_paid", "zz", "visits", "angle" };
static const char *const script_names[] = { "default", "Script2", "night_m1", "boss", "TALK_m1", "after" };
static const char *const speaker_names[] = { "Flece", "Jekhar", "Rosalind", "Guard", "Old Man", "Merchant" };
static const char *const topic_names[] = { "hello", "Ring", "quest", "bye", "rumors", "Gold", "secret" };
static const char *const item_names[] = { "Short Sword", "Gold", "Brown Dragon Scale", "chest01", "Key", "Ring of Preservation" };
static const char *const obj_names[] = { "door01", "Door-Gate", "chest_a", "LAB-Rm4-door01", "lid" };
static const char *const level_names[] = { "masad", "Wolong", "KhosaniLab", "lenele1c", "nowhere", "SEWER", "worldmap1.lvl", "eleh" };
static const char *const quest_names[] = { "Find Flece", "The Rings", "side job", "Escort", "Lost cat" };

static unsigned int hash_pool[NUM_LEVEL_SCRIPTS * 32];
static conversation_speaker spk[6];
static conversation_topic top[6 * 4];
static lobj lobjs_fake[5];
static automap_label labels_fake[4];
static dialogue_action action_fake;
static char strbuf[4][0x200];
static char display_texts[51][24];
static char *display_slots[51];

static void random_world()
{
    // the level script table's name lists
    int pos = 0;
    for (int l = 0; l < NUM_LEVEL_SCRIPTS; l++) {
        level_script_info *t = &level_script_table[l];
        t->flag_hashes = &hash_pool[pos];
        t->num_flags = rnd_in(13);
        for (int i = 0; i < t->num_flags; i++)
            hash_pool[pos++] = name_hash_nocase(flag_names[rnd_in(NFLAGS)]);
        t->int_hashes = &hash_pool[pos];
        t->num_ints = rnd_in(4);
        for (int i = 0; i < t->num_ints; i++)
            hash_pool[pos++] = name_hash_nocase(var_names[rnd_in(7)]);
        t->float_hashes = &hash_pool[pos];
        t->num_floats = rnd_in(4);
        for (int i = 0; i < t->num_floats; i++)
            hash_pool[pos++] = name_hash_nocase(var_names[rnd_in(7)]);
        t->automap_layers = rnd_in(4) ? 0 : 1;
    }
    // the conversation save table
    for (int l = 0; l < NUM_LEVEL_SCRIPTS; l++) {
        int n = rnd_in(8);
        for (int s = 0; s < SAVEGAME_NUM_SLOTS; s++) {
            conversation_save_info *in = CONVERSATION_SAVE_INFO(l, s);
            in->name = s < n ? script_names[rnd_in(6)] : NULL;
            in->num_speakers = rnd_in(5);
            in->num_topics = rnd_in(9);
            in->level_cap = 100;
            // An "_m1" slot has no block: its pointer is the next block's, which init_conversation_slot and the topic
            // search would read with this slot's counts (past the buffer when they differ). The fake world gives such
            // slots no speakers, so neither side follows foreign counts.
            if (in->name && strstr(in->name, "_m1")) {
                in->num_speakers = 0;
                in->num_topics = 0;
            }
        }
    }
    // quests
    quest_count = rnd_in(11);
    for (int q = 0; q < quest_count; q++) {
        quest_info *qi = &quest_table[q];
        qi->name = quest_names[rnd_in(5)];
        qi->num_steps = (ubyte)rnd_in(6);
        qi->invalidate_step = (signed char)(rnd_in(3) ? -1 : (qi->num_steps ? rnd_in(qi->num_steps) : -1));
        for (int i = 0; i < 12; i++) {
            qi->steps[i].text = "step";
            qi->steps[i].flag_hash = rnd_in(4) ? name_hash_nocase(flag_names[rnd_in(NFLAGS)]) : 0;
        }
    }
    num_item_types = rnd_in(12);
    for (int i = 0; i < num_item_types; i++) {
        item_types[i].name = item_names[rnd_in(6)];
        item_types[i].flags = rnd();
    }
    // the buffer, laid out by the C++
    savegame_state.init_buffer(savegame_buffer, SAVEGAME_BUFFER_SIZE);
    savegame_state.layout_header();
    savegame_state.layout_thumbnail();
    savegame_state.layout_level_data();
    savegame_state.layout_inventory();
    savegame_state.layout_conversation();
    savegame_state.layout_items();
    savegame_state.layout_living();
    savegame_state.layout_camera();
    savegame_state.layout_item_objects();
    savegame_state.layout_quest_flags();
    savegame_state.layout_level_items();
    savegame_state.layout_two_stage();
    savegame_state.layout_automap_labels();
    savegame_state.layout_hot_buttons();
    savegame *s = &savegame_state;
    for (int l = 0; l < NUM_LEVEL_SCRIPTS; l++) {
        s->visit_counts[l] = rnd_in(3);
        for (int i = 0; i < s->levels[l].size; i++)
            s->levels[l].data[i] = (ubyte)(rnd_in(4) ? rnd() : 0);
        for (int j = 0; j < SAVEGAME_NUM_SLOTS; j++) {
            savegame_section *c = &s->conversations[l][j];
            conversation_save_info *in = CONVERSATION_SAVE_INFO(l, j);
            // (the slots after the first unnamed one keep the previous layout's pointers: never written)
            if (!in->name)
                break;
            if (c->size < 4)
                continue;
            ubyte *d = c->data;
            *(int *)d = rnd_in(3) ? 1 : 0;
            int ns = in->num_speakers, nt = in->num_topics, left = nt;
            for (int i = 0; i < ns; i++) {
                ((unsigned *)(d + 4))[i] = name_hash_nocase(speaker_names[rnd_in(6)]);
                int k = i == ns - 1 ? left : rnd_in(left + 1);
                ((int *)(d + 4 + ns * 4))[i] = k;
                left -= k;
            }
            for (int i = 0; i < nt; i++)
                ((unsigned *)(d + 4 + ns * 8))[i] = name_hash_nocase(topic_names[rnd_in(7)]);
            for (int i = 4 + ns * 8 + nt * 4; i < c->size; i++)
                d[i] = (ubyte)rnd();
        }
    }
    for (int i = 0; i < s->quest_flags.size; i++)
        s->quest_flags.data[i] = (ubyte)rnd();
    int nli = rnd_in(20);
    *(int *)s->level_item_hashes.data = nli;
    for (int i = 0; i < nli; i++)
        ((unsigned *)(s->level_item_hashes.data + 4))[i] = name_hash_nocase(item_names[rnd_in(6)]);
    cur_level_index = rnd_in(10) ? rnd_in(NUM_LEVEL_SCRIPTS) : -1;
    strcpy(level_info.script_name, script_names[rnd_in(6)]);
    strcpy(level_info.filename, level_names[rnd_in(8)]);
    if (cur_level_index >= 0) {
        int n = rnd_in(8);
        ((int *)s->two_stage.data)[cur_level_index] = n;
        for (int i = 0; i < n; i++) {
            char nm[0x100];
            strcpy(nm, level_info.script_name);
            strcat(nm, obj_names[rnd_in(5)]);
            ((unsigned *)(s->two_stage.data + SAVEGAME_NUM_LEVELS * 4))[cur_level_index * SAVEGAME_MAX_TWO_STAGE + i] =
                rnd_in(5) ? name_hash_nocase(nm) : rnd();
        }
        for (int i = 0; i < SAVEGAME_TWO_STAGE_BITS_BYTES; i++)
            s->two_stage.data[0x6138 + i] = (ubyte)rnd();
    }
    int nl = rnd_in(10) ? rnd_in(12) : 0x80;
    *(int *)s->map_labels.data = nl;
    for (int i = 0; i < nl; i++) {
        savegame_automap_label *r = (savegame_automap_label *)(s->map_labels.data + 4) + i;
        r->level = rnd_in(4);
        r->script = rnd_in(3);
        r->x = (float)rnd_in(3);
        r->z = (float)rnd_in(3);
        r->layer = rnd_in(3);
        snprintf(r->text, sizeof r->text, "label %d", rnd_in(5));
    }
    for (int i = 0; i < s->hot_buttons.size; i++)
        s->hot_buttons.data[i] = (ubyte)(rnd_in(3) ? rnd() % 3 : rnd());
    strcpy(s->pending_load, rnd_in(2) ? "" : "slot1.sav");
    // the fake records
    for (int i = 0; i < 6; i++) {
        memset(&spk[i], 0, sizeof spk[i]);
        spk[i].next = i < 5 && rnd_in(4) ? &spk[i + 1] : NULL;
        spk[i].flags = (ushort)rnd();
        spk[i].name = speaker_names[rnd_in(6)];
        spk[i].topics = NULL;
        conversation_topic **tail = &spk[i].topics;
        int nt = rnd_in(5);
        for (int k = 0; k < nt; k++) {
            conversation_topic *t = &top[i * 4 + k % 4];
            memset(t, 0, sizeof *t);
            t->flags = rnd();
            t->name = topic_names[rnd_in(7)];
            *tail = t;
            tail = &t->next;
            if (k == 3)
                break;
        }
    }
    for (int i = 0; i < 5; i++) {
        memset(&lobjs_fake[i], 0, sizeof lobjs_fake[i]);
        lobjs_fake[i].name = (char *)obj_names[rnd_in(5)];
        lobjs_fake[i].flags = rnd_in(2) ? 0x100 : 0;
    }
    for (int i = 0; i < 4; i++) {
        labels_fake[i].type = 0;
        labels_fake[i].x = (float)rnd_in(3);
        labels_fake[i].z = (float)rnd_in(3);
        labels_fake[i].layer = rnd_in(3);
        snprintf(labels_fake[i].text, sizeof labels_fake[i].text, rnd_in(8) ? "label %d" : "a label that is much too long %d", rnd_in(5));
    }
    memset(&action_fake, 0, sizeof action_fake);
    action_fake.kind = rnd_in(14);
    action_fake.name = topic_names[rnd_in(7)];
    action_fake.flag = flag_names[rnd_in(NFLAGS)];
    action_fake.value = rnd_in(4) ? rnd_in(8) : (int)rnd() % 2000 - 1000;
    action_fake.species = rnd_in(3) ? -1 : rnd_in(4);
    memset(strbuf, 0, sizeof strbuf);
    // globals
    level_script_event_active = rnd_in(4) == 0;
    flece_joined = rnd() & 1;
    jekhar_joined = rnd() & 1;
    rosalind_joined = rnd() & 1;
    level_entered_by_load = rnd() & 1;
    Preparse_scripts = rnd() & 1;
    party_gold = rnd_in(3) ? rnd_in(500) : 0;
    navpoint_count = rnd_in(10);
    level_item_count = rnd_in(10);
    level_ambient_count = rnd_in(4);
    level_script_use_fn = rnd_in(4) ? mock_use : NULL;
    level_script_action_fn = rnd_in(4) ? mock_action : NULL;
    level_script_init_fn = NULL;
    game_flags = rnd_in(4) ? 0 : (rnd_in(2) ? GF_MULTIPLAYER : GF_SOLO_MODE);
    calling_a_command_function = rnd_in(2);
    doing_help_for_comand = rnd_in(3) == 0;
    checking_status_for_command = rnd_in(3) == 0;
    arg_type = 1u << rnd_in(8);
    command_argument_int = rnd_in(25) - 1;
    static const char *const args_[] = { "", "bad.name", "a/b", "waytoolongfilename_abcdefghijk", "x*y" };
    strcpy(next_arg, args_[rnd_in(5)]);
    savegame_file_version = rnd();
}

// ---- the state compared ----
struct range { void *p; size_t n; const char *name; };
static const range state[] = {
    { savegame_buffer, sizeof savegame_buffer, "buffer" },
    { &savegame_state, sizeof savegame_state, "savegame_state" },
    { quest_table, sizeof quest_table, "quest_table" },
    { &quest_count, sizeof quest_count, "quest_count" },
    { level_script_table, sizeof level_script_table, "level_script_table" },
    { hash_pool, sizeof hash_pool, "hash_pool" },
    { spk, sizeof spk, "speakers" },
    { top, sizeof top, "topics" },
    { strbuf, sizeof strbuf, "outputs" },
    { &level_script_event_active, 1, "level_script_event_active" },
    { &flece_joined, 1, "flece_joined" },
    { &jekhar_joined, 1, "jekhar_joined" },
    { &rosalind_joined, 1, "rosalind_joined" },
    { &Preparse_scripts, 1, "Preparse_scripts" },
    { &party_gold, 4, "party_gold" },
    { &navpoint_count, 4, "navpoint_count" },
    { &level_item_count, 4, "level_item_count" },
    { &cur_level_index, 4, "cur_level_index" },
    { &savegame_file_version, 4, "savegame_file_version" },
    { &level_script_init_fn, sizeof(void *) * 1, "level_script_init_fn" },
    { &level_script_frame_fn, sizeof(void *), "level_script_frame_fn" },
    { &level_script_use_fn, sizeof(void *), "level_script_use_fn" },
    { &level_script_action_fn, sizeof(void *), "level_script_action_fn" },
    { string_buffer, 0x400, "string_buffer" },
};
static size_t state_total()
{
    size_t t = 0;
    for (const range &r : state)
        t += r.n;
    return t;
}
static unsigned char snap0[0x60000], after_cpp[0x60000];
static void snap_out(unsigned char *b) { for (const range &r : state) { memcpy(b, r.p, r.n); b += r.n; } }
static void snap_in(const unsigned char *b) { for (const range &r : state) { memcpy(r.p, b, r.n); b += r.n; } }
static const char *snap_diff(const unsigned char *b, char *out, size_t cap)
{
    for (const range &r : state) {
        if (memcmp(b, r.p, r.n)) {
            size_t o = 0;
            while (((const unsigned char *)r.p)[o] == b[o])
                o++;
            snprintf(out, cap, "%s +0x%zx cpp %02x rs %02x", r.name, o, b[o], ((const unsigned char *)r.p)[o]);
            return out;
        }
        b += r.n;
    }
    return NULL;
}

// ---- one case ----
struct args_t {
    int level, slot, kind, index, value, member, q;
    bool b1, b2;
    unsigned hash;
    const char *name, *name2;
    float f;
};
static const char *const fn_names[] = {
    "data_offset", "get_visit_count", "set_visit_count", "inc_visit_count", "get_flag", "set_flag", "get_bit",
    "set_bit", "get_int", "set_int", "get_float", "set_float", "find_flag_level", "init_conversation_slot",
    "has_conversation_data", "get_speaker_bit", "set_speaker_bit", "get_topic_bit", "set_topic_bit", "get_quest_bit",
    "set_quest_bit", "quest_evaluate", "level_item_add", "level_item_remove", "level_item_has", "two_stage_set",
    "two_stage_get", "automap_label_add", "automap_label_remove", "automap_labels_reset_level", "automap_label_count",
    "hot_buttons_clear_member", "hot_button_clear", "hot_button_set", "hot_button_get", "clear_buffer", "init_buffer",
    "layouts", "report_sizes", "report_read_sizes", "write_header", "write_thumbnail", "write_items", "write_inventory",
    "chunk_stub", "read_header", "set_pending_load", "pending_load_length", "level_script_event_flag_clear",
    "game_stage_set", "game_stage_get", "savegame_location_allowed", "cmd_Preparse_scripts", "cmd_gamestage",
    "cmd_savegame", "cmd_loadgame", "level_script_select", "level_script_load_steps", "navpoints_reset",
    "conversation_execute_action", "level_script_use", "level_script_flag_hash_known", "level_script_int_hash_known",
    "name_hash_nocase", "quest_find_by_name", "quest_journal_set_entry", "quest_get_current_step", "level_script_find",
    "level_script_find_index", "level_table_find_id", "level_format_display_name", "level_table_display_name",
    "level_ambient_pause_all", "level_ambient_unpause_all", "savegame_refresh_object_flags",
    "savegame_refresh_character_flags",
};
#define NFN (int)(sizeof fn_names / sizeof *fn_names)
static unsigned long long calls[NFN], diffs[NFN];

static long long fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
#define SG_ &savegame_state
static long long run(int f, bool rs, const args_t &a)
{
    savegame *s = &savegame_state;
    switch (f) {
    case 0: return rs ? rs_ls_core_data_offset(SG_, a.level, a.kind, a.index) : s->data_offset(a.level, a.kind, a.index);
    case 1: return rs ? rs_ls_core_get_visit_count(SG_, a.level) : s->get_visit_count(a.level);
    case 2: if (rs) rs_ls_core_set_visit_count(SG_, a.level, a.value); else s->set_visit_count(a.level, a.value); return 0;
    case 3: if (rs) rs_ls_core_inc_visit_count(SG_, a.level); else s->inc_visit_count(a.level); return 0;
    case 4: return rs ? rs_ls_core_get_flag(SG_, a.level, a.name) : s->get_flag(a.level, a.name);
    case 5: if (rs) rs_ls_core_set_flag(SG_, a.level, a.name, a.b1); else s->set_flag(a.level, a.name, a.b1); return 0;
    case 6: return rs ? rs_ls_core_get_bit(SG_, a.level, a.index) : s->get_bit(a.level, a.index);
    case 7: if (rs) rs_ls_core_set_bit(SG_, a.level, a.index, a.b1); else s->set_bit(a.level, a.index, a.b1); return 0;
    case 8: return rs ? rs_ls_core_get_int(SG_, a.level, a.name) : s->get_int(a.level, a.name);
    case 9: if (rs) rs_ls_core_set_int(SG_, a.level, a.name, a.value); else s->set_int(a.level, a.name, a.value); return 0;
    case 10: return fbits(rs ? rs_ls_core_get_float(SG_, a.level, a.name) : s->get_float(a.level, a.name));
    case 11: if (rs) rs_ls_core_set_float(SG_, a.level, a.name, a.f); else s->set_float(a.level, a.name, a.f); return 0;
    case 12: return rs ? rs_ls_core_find_flag_level(SG_, a.hash) : s->find_flag_level(a.hash);
    case 13:
        if (rs) rs_ls_core_init_conversation_slot(SG_, a.level, a.slot, &spk[0]); else s->init_conversation_slot(a.level, a.slot, &spk[0]);
        return 0;
    case 14: return rs ? rs_ls_core_has_conversation_data(SG_, a.level, a.slot) : s->has_conversation_data(a.level, a.slot);
    case 15: return rs ? rs_ls_core_get_speaker_bit(SG_, a.level, a.slot, a.name, a.kind) : s->get_speaker_bit(a.level, a.slot, a.name, a.kind);
    case 16:
        if (rs) rs_ls_core_set_speaker_bit(SG_, a.level, a.slot, a.name, a.kind, a.b1, a.b2);
        else s->set_speaker_bit(a.level, a.slot, a.name, a.kind, a.b1, a.b2);
        return 0;
    case 17:
        return rs ? rs_ls_core_get_topic_bit(SG_, a.level, a.slot, a.name, a.name2, a.kind)
                  : s->get_topic_bit(a.level, a.slot, a.name, a.name2, a.kind);
    case 18:
        if (rs) rs_ls_core_set_topic_bit(SG_, a.level, a.slot, a.name, a.name2, a.kind, a.b1, a.b2);
        else s->set_topic_bit(a.level, a.slot, a.name, a.name2, a.kind, a.b1, a.b2);
        return 0;
    case 19: return rs ? rs_ls_core_get_quest_bit(SG_, a.q) : s->get_quest_bit(a.q);
    case 20: if (rs) rs_ls_core_set_quest_bit(SG_, a.q, a.b1); else s->set_quest_bit(a.q, a.b1); return 0;
    case 21: if (rs) rs_ls_core_quest_evaluate(SG_, a.hash); else s->quest_evaluate(a.hash); return 0;
    case 22: return rs ? rs_ls_core_level_item_add(SG_, a.name) : s->level_item_add(a.name);
    case 23: return rs ? rs_ls_core_level_item_remove(SG_, a.name) : s->level_item_remove(a.name);
    case 24: return rs ? rs_ls_core_level_item_has(SG_, a.name) : s->level_item_has(a.name);
    case 25: {
        lobj *o = &lobjs_fake[(unsigned)a.index % 5];
        if (rs) rs_ls_core_two_stage_set(SG_, a.b1, a.b2, o); else s->two_stage_set(a.b1, a.b2, o);
        return 0;
    }
    case 26: {
        lobj *o = &lobjs_fake[(unsigned)a.index % 5];
        bool *op = (bool *)&strbuf[0][0], *lk = (bool *)&strbuf[0][1];
        if (rs) rs_ls_core_two_stage_get(SG_, op, lk, o); else s->two_stage_get(op, lk, o);
        return 0;
    }
    case 27:
        if (rs) rs_ls_core_automap_label_add(SG_, a.level, a.slot, &labels_fake[(unsigned)a.index % 4]);
        else s->automap_label_add(a.level, a.slot, &labels_fake[(unsigned)a.index % 4]);
        return 0;
    case 28:
        if (rs) rs_ls_core_automap_label_remove(SG_, a.level, a.slot, &labels_fake[(unsigned)a.index % 4]);
        else s->automap_label_remove(a.level, a.slot, &labels_fake[(unsigned)a.index % 4]);
        return 0;
    case 29: if (rs) rs_ls_core_automap_labels_reset_level(SG_, a.level, a.slot); else s->automap_labels_reset_level(a.level, a.slot); return 0;
    case 30: return rs ? rs_ls_core_automap_label_count(SG_) : s->automap_label_count();
    case 31: if (rs) rs_ls_core_hot_buttons_clear_member(SG_, a.member); else s->hot_buttons_clear_member(a.member); return 0;
    case 32: if (rs) rs_ls_core_hot_button_clear(SG_, a.member, a.slot); else s->hot_button_clear(a.member, a.slot); return 0;
    case 33: if (rs) rs_ls_core_hot_button_set(SG_, a.kind, a.value, a.member, a.slot); else s->hot_button_set(a.kind, a.value, a.member, a.slot); return 0;
    case 34: {
        int *k = (int *)&strbuf[0][0], *id = (int *)&strbuf[0][4];
        return rs ? rs_ls_core_hot_button_get(SG_, k, id, a.member, a.slot) : s->hot_button_get(k, id, a.member, a.slot);
    }
    case 35: if (rs) rs_ls_core_clear_buffer(SG_); else s->clear_buffer(); return 0;
    case 36: if (rs) rs_ls_core_init_buffer(SG_, savegame_buffer, a.value & 0x3fff); else s->init_buffer(savegame_buffer, a.value & 0x3fff); return 0;
    case 37:
        if (rs) {
            rs_ls_core_layout_header(SG_); rs_ls_core_layout_thumbnail(SG_); rs_ls_core_layout_level_data(SG_);
            rs_ls_core_layout_inventory(SG_); rs_ls_core_layout_conversation(SG_); rs_ls_core_layout_items(SG_);
            rs_ls_core_layout_living(SG_); rs_ls_core_layout_camera(SG_); rs_ls_core_layout_item_objects(SG_);
            rs_ls_core_layout_quest_flags(SG_); rs_ls_core_layout_level_items(SG_); rs_ls_core_layout_two_stage(SG_);
            rs_ls_core_layout_automap_labels(SG_); rs_ls_core_layout_hot_buttons(SG_);
        } else {
            s->layout_header(); s->layout_thumbnail(); s->layout_level_data(); s->layout_inventory(); s->layout_conversation();
            s->layout_items(); s->layout_living(); s->layout_camera(); s->layout_item_objects(); s->layout_quest_flags();
            s->layout_level_items(); s->layout_two_stage(); s->layout_automap_labels(); s->layout_hot_buttons();
        }
        return s->used;
    case 38: { int off = 0x1a8; if (rs) rs_ls_core_report_sizes(SG_, &off); else s->report_sizes(&off); return off; }
    case 39: {
        int off = 0x1a8;
        if (a.b1) { int o2 = off; s->report_sizes(&o2); log_len = 0; if (a.b2) s->header.data[0x1a8 + 4 * (a.index % 13)] ^= 1; }
        int r = rs ? rs_ls_core_report_read_sizes(SG_, &off) : s->report_read_sizes(&off);
        return r * 100000 + off;
    }
    case 40: return rs ? rs_ls_core_write_header(SG_, a.name) : s->write_header(a.name);
    case 41: return rs ? rs_ls_core_write_thumbnail(SG_) : s->write_thumbnail();
    case 42: return rs ? rs_ls_core_write_items(SG_) : s->write_items();
    case 43: return rs ? rs_ls_core_write_inventory(SG_) : s->write_inventory();
    case 44: return rs ? rs_ls_core_chunk_stub(SG_) : s->chunk_stub();
    case 45: {
        if (a.b1) { s->write_header("desc"); log_len = 0; if (a.b2) s->header.data[a.index % 0x1f8] ^= (ubyte)(1 << (a.kind & 7)); }
        int unk = 0;
        float t = 0;
        int ver = 0;
        int r = rs ? rs_ls_core_read_header(SG_, strbuf[0], strbuf[1], &unk, &t, strbuf[2], a.slot ? &ver : NULL)
                   : s->read_header(strbuf[0], strbuf[1], &unk, &t, strbuf[2], a.slot ? &ver : NULL);
        return ((long long)r << 40) ^ ((long long)unk << 20) ^ fbits(t) ^ ((long long)ver << 8);
    }
    case 46: if (rs) rs_ls_core_set_pending_load(SG_, a.name, a.value); else s->set_pending_load(a.name, a.value); return 0;
    case 47: return rs ? rs_ls_core_pending_load_length(SG_) : s->pending_load_length();
    case 48: if (rs) rs_ls_core_level_script_event_flag_clear(); else level_script_event_flag_clear(); return 0;
    case 49: if (rs) rs_ls_core_game_stage_set(a.value); else game_stage_set(a.value); return 0;
    case 50: return rs ? rs_ls_core_game_stage_get() : game_stage_get();
    case 51: return rs ? rs_ls_core_savegame_location_allowed() : savegame_location_allowed();
    case 52: if (rs) rs_ls_core_cmd_preparse_scripts(); else cmd_Preparse_scripts(); return 0;
    case 53: if (rs) rs_ls_core_cmd_gamestage(); else cmd_gamestage(); return 0;
    case 54: if (rs) rs_ls_core_cmd_savegame(); else cmd_savegame(); return 0;
    case 55: if (rs) rs_ls_core_cmd_loadgame(); else cmd_loadgame(); return 0;
    case 56: if (rs) rs_ls_core_level_script_select(); else level_script_select(); return 0;
    case 57: return rs ? rs_ls_core_level_script_load_steps(a.name) : level_script_load_steps(a.name);
    case 58: if (rs) rs_ls_core_navpoints_reset(); else navpoints_reset(); return 0;
    case 59: if (rs) rs_ls_core_conversation_execute_action(&action_fake); else conversation_execute_action(&action_fake); return 0;
    case 60: return rs ? rs_ls_core_level_script_use(a.name) : level_script_use(a.name);
    case 61: return rs ? rs_ls_core_level_script_flag_hash_known(a.hash) : level_script_flag_hash_known(a.hash);
    case 62: return rs ? rs_ls_core_level_script_int_hash_known(a.hash) : level_script_int_hash_known(a.hash);
    case 63: return rs ? rs_ls_core_name_hash_nocase(a.name) : name_hash_nocase(a.name);
    case 64: return rs ? rs_ls_core_quest_find_by_name(a.name) : quest_find_by_name(a.name);
    case 65: if (rs) rs_ls_core_quest_journal_set_entry(a.q, a.value); else quest_journal_set_entry(a.q, a.value); return 0;
    case 66: return rs ? rs_ls_core_quest_get_current_step(a.q) : quest_get_current_step(a.q);
    case 67: return rs ? rs_ls_core_level_script_find(a.name) : level_script_find(a.name);
    case 68: return rs ? rs_ls_core_level_script_find_index(a.level, a.name) : level_script_find_index(a.level, a.name);
    case 69: return rs ? rs_ls_core_level_table_find_id(a.level) : level_table_find_id(a.level);
    case 70: if (rs) rs_ls_core_level_format_display_name(strbuf[3], a.level); else level_format_display_name(strbuf[3], a.level); return 0;
    case 71: return (long long)(intptr_t)(rs ? rs_ls_core_level_table_display_name(a.index) : level_table_display_name(a.index));
    case 72: if (rs) rs_ls_core_level_ambient_pause_all(); else level_ambient_pause_all(); return 0;
    case 73: if (rs) rs_ls_core_level_ambient_unpause_all(); else level_ambient_unpause_all(); return 0;
    case 74: if (rs) rs_ls_core_refresh_object_flags(); else savegame_refresh_object_flags(); return 0;
    case 75: if (rs) rs_ls_core_refresh_character_flags(); else savegame_refresh_character_flags(); return 0;
    }
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    int only = argc > 3 ? atoi(argv[3]) : -1;
    rng_state = seed * 0x9e3779b97f4a7c15ull + 1;
    if (state_total() > sizeof snap0) { fprintf(stderr, "snapshot too small (%zu)\n", state_total()); return 2; }
    // the world the tested code reads but never writes
    living_list.live_next = &living_list;
    living_list_inactive.live_next = &living_list_inactive;
    party_list.next = &party_list;
    player_list_other.next = &player_list_other;
    obj_active_list.next = &obj_active_list;
    cur_summon = NULL;
    static conversation_speaker db_speaker;
    db_speaker.name = "Merchant";
    conversation_db.speaker = &db_speaker;
    static const struct { int id; const char *text; } xs[] = {
        { 352, "Unknown" }, { 469, "<%s gained %d XP>" }, { 470, "<party gained %d XP>" },
        { 471, "<%s gained %d skill points>" }, { 472, "<party received %d gold>" }, { 473, "<party paid %d gold>" },
        { 474, "<gained item: \"%s\">" }, { 475, "<lost item: \"%s\">" }, { 476, "Quest Journal Updated" },
    };
    for (auto &x : xs)
        localize_strings[x.id] = (char *)x.text;
    static const char *const dn[] = { "Masad Village", "Lenele 2", "#hash", "9 lives", "", "Wolong" };
    for (int i = 0; i < 51; i++) {
        level_display_names[i].name = level_script_table[(i * 7) % 51].name;
        snprintf(display_texts[i], sizeof display_texts[i], "%s", dn[i % 6]);
        display_slots[i] = i % 11 == 5 ? NULL : display_texts[i];
        level_display_names[i].text = &display_slots[i];
    }
    for (int i = 0; i < 26; i++)
        level_table[i].display_name = &display_slots[i * 2];
    for (int i = 0; i < 0x80; i++)
        level_ambients[i].emitter = 100 + i;

    static char logc[sizeof call_log];
    unsigned long long total = 0;
    int shown = 0;
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = only >= 0 ? only : rnd_in(NFN);
        args_t a;
        a.level = rnd_in(10) ? rnd_in(NUM_LEVEL_SCRIPTS) : rnd_in(60) - 5;
        a.slot = rnd_in(10) ? rnd_in(SAVEGAME_NUM_SLOTS) : rnd_in(12) - 2;
        a.kind = rnd_in(10) ? rnd_in(4) : rnd_in(8) - 2;
        a.index = rnd_in(4) ? rnd_in(64) : (int)rnd() % 40000;
        a.value = rnd_in(4) ? rnd_in(24) - 1 : (int)rnd();
        a.member = rnd_in(8) - 1;
        a.q = rnd_in(10) ? rnd_in(12) : rnd_in(240) - 20;
        // A negative quest reaches get / set_quest_bit only through no caller (all bound it at 0): its negative shift
        // is undefined in C++ (clang folds it differently from x86's masking), so those two get 0..239 only.
        if ((f == 19 || f == 20) && a.q < 0)
            a.q = -a.q;
        a.b1 = rnd() & 1;
        a.b2 = rnd() & 1;
        a.f = (float)(int)rnd() / 1000.0f;
        static const char *const misc[] = { "hello", "GOT_RING_OF_FIRE", "", "Chest01", "masad", "Merchant", "the lost cat" };
        switch (rnd_in(8)) {
        case 0: a.name = flag_names[rnd_in(NFLAGS)]; break;
        case 1: a.name = var_names[rnd_in(7)]; break;
        case 2: a.name = speaker_names[rnd_in(6)]; break;
        case 3: a.name = item_names[rnd_in(6)]; break;
        case 4: a.name = level_names[rnd_in(8)]; break;
        case 5: a.name = script_names[rnd_in(6)]; break;
        case 6: a.name = quest_names[rnd_in(5)]; break;
        default: a.name = misc[rnd_in(7)]; break;
        }
        if (f == 15 || f == 16 || f == 17 || f == 18)
            a.name = speaker_names[rnd_in(6)];
        if (f == 63 && rnd_in(20) == 0)
            a.name = rnd_in(2) ? NULL : "\xc4\xd6\xdc mixed CASE \xe9";
        if (f == 64 && rnd_in(20) == 0)
            a.name = NULL;
        a.name2 = topic_names[rnd_in(7)];
        // Arguments the game never passes (both sides would read out of bounds, the C++ first): a level index outside
        // the table for the display name; an item type outside the table for the actions that index item_types; the
        // topic bits of an "_m1" slot, which has no block of its own (its pointer is the next slot's block, whose
        // counts the topic search would follow past the buffer).
        if (f == 70 && (a.level < -1 || a.level >= NUM_LEVEL_SCRIPTS))
            a.level = -1;
        if (f == 68 && (a.level < 0 || a.level >= NUM_LEVEL_SCRIPTS))
            a.level = rnd_in(NUM_LEVEL_SCRIPTS);
        if (f == 59 && (action_fake.kind == 4 || action_fake.kind == 5 || action_fake.kind == 7 || action_fake.kind == 9))
            action_fake.value = num_item_types ? rnd_in(num_item_types) : 0;
        if ((f == 17 || f == 18) && a.level >= 0 && a.level < NUM_LEVEL_SCRIPTS && a.slot >= 0 && a.slot < SAVEGAME_NUM_SLOTS &&
            savegame_state.conversations[a.level][a.slot].size == 0)
            a.slot = SAVEGAME_NUM_SLOTS;
        a.hash = rnd_in(4) ? name_hash_nocase(flag_names[rnd_in(NFLAGS)]) : rnd();
        uint64_t aseed = rnd() | ((uint64_t)rnd() << 32) | 1;

        snap_out(snap0);
        ans_state = aseed;
        log_len = 0;
        static const bool trace_ = getenv("LSC_TRACE") != NULL;
        if (trace_) {
            fprintf(stderr, "case %ld f %d cpp: level %d slot %d kind %d", n, f, a.level, a.slot, a.kind);
            if (a.level >= 0 && a.level < NUM_LEVEL_SCRIPTS && a.slot >= 0 && a.slot < SAVEGAME_NUM_SLOTS) {
                conversation_save_info *in = CONVERSATION_SAVE_INFO(a.level, a.slot);
                savegame_section *c = &savegame_state.conversations[a.level][a.slot];
                fprintf(stderr, " name %s ns %d nt %d size %d data %p first %d", in->name ? in->name : "-", in->num_speakers,
                        in->num_topics, c->size, (void *)c->data, c->data ? *(int *)c->data : 0);
                if (c->data && in->name)
                    for (int i = 0; i < in->num_speakers; i++)
                        fprintf(stderr, " c%d=%d", i, ((int *)(c->data + 4 + in->num_speakers * 4))[i]);
            }
            fprintf(stderr, "\n");
        }
        long long rc = run(f, false, a);
        if (trace_) fprintf(stderr, "case %ld f %d rs\n", n, f);
        size_t lc = log_len;
        memcpy(logc, call_log, lc);
        snap_out(after_cpp);
        snap_in(snap0);
        ans_state = aseed;
        log_len = 0;
        long long rr = run(f, true, a);
        char buf[256];
        const char *d = snap_diff(after_cpp, buf, sizeof buf);
        calls[f]++;
        bool differ = rc != rr || d || lc != log_len || memcmp(logc, call_log, lc);
        if (differ) {
            diffs[f]++;
            total++;
            if (shown++ < 12) {
                fprintf(stderr, "case %ld %s: result cpp %lld rs %lld; %s\n", n, fn_names[f], rc, rr, d ? d : "state same");
                if (lc != log_len || memcmp(logc, call_log, lc))
                    fprintf(stderr, "  log cpp: %.*s\n  log rs:  %.*s\n", (int)(lc > 300 ? 300 : lc), logc,
                            (int)(log_len > 300 ? 300 : log_len), call_log);
            }
        }
    }
    fprintf(stderr, "ls_core difftest: %ld cases, seed %llu: %llu differences\n", cases, (unsigned long long)seed, total);
    for (int f = 0; f < NFN; f++)
        fprintf(stderr, "  %-34s %llu calls %llu differences\n", fn_names[f], calls[f], diffs[f]);
    return total ? 1 : 0;
}
