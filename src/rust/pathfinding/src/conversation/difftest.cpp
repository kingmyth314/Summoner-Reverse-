// The differential test of the Rust port's conversation module (2026-12-15, round 5: src/rust/notes/conversation.md;
// tools/rust-conversation-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 51 ported functions run on random fake worlds: up to five speakers with up to six topics each (flags, names,
// texts with and without quotes, lines of every kind with actions, the +Add/+Remove/+Hide/+Set hail topic lists,
// quest and important-speaker lists), the offered-topic and free lists, the name table, the pool (a record block
// for new allocations), conversation_db's speaker, topic, level and slot; six fake characters linked into
// living_list in random order (positions, centre offsets, orientations, flags, layers, script objects, handles,
// species, char_info flags and sizes), cur_character; the controller (state, approach, camera mode, facing, the bit
// fields, timers, the five camera poses, the talker lists over its 16 slots); the text box (ring start and count,
// lines with tops, heights, kinds, texts and talkers) and the topic box; the dialogue camera option, the frame time,
// the console globals, the level index and the conversation save table. Each case calls one function on the C++
// reference body (cpp_<name>, the units compiled with RUST_CONVERSATION) and, from the same start, on the Rust
// export (rs_conversation_<name>). The units' public names (which the C++ bodies call) are bound to the C++ bodies,
// so the C++ side is the C++ alone. Compared: the return value, every byte of the world, and the ordered log of the
// calls into other C++ (the mocks below: each logs its arguments and answers from a per-case stream that both sides
// replay identically). Exit code 0 when nothing differs.
//
// What a fake world never holds: a `+Remove initial topic:` list of more than one entry (the original's loop there
// does not end when the removed topic is the hail topic and another entry follows: both sides would hang), a
// conversation without a current topic, more than 16 offered topics.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <ctype.h>
#include <math.h>
#include "engine/rust/conversation_rust.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr.h"
#include "engine/camera/camera.h"
#include "engine/ai/pathfinding.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"

// ---- a small generator (xorshift): the world, and the mocks' answers (reset per side) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
static uint64_t ans_state;
static uint32_t ans() { ans_state ^= ans_state << 13; ans_state ^= ans_state >> 7; ans_state ^= ans_state << 17; return (uint32_t)ans_state; }
static float ans_f(float lo, float hi) { return lo + (hi - lo) * (float)(ans() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static char call_log[1 << 16];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static const char *s_or(const char *s) { return s ? s : "(null)"; }

// ---- the fake world ----
enum { NCH = 6, NINFO = 4 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCH];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NINFO];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static char_info *info(int i) { return (char_info *)infos[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCH; i++)
        if (p == ch(i))
            return i;
    if (p == (void *)&living_list)
        return 90;
    return p ? -2 : -1;
}
alignas(16) static unsigned char recs[1 << 16];   // the records and strings of the world
static size_t recs_used;
alignas(16) static unsigned char poolbuf[0x4000]; // the pool's block (new allocations)
static void *ralloc(size_t n)
{
    void *p = recs + recs_used;
    memset(p, 0, n);
    recs_used = (recs_used + n + 15) & ~(size_t)15;
    return p;
}
static char *rstr(const char *s) { char *p = (char *)ralloc(strlen(s) + 1); strcpy(p, s); return p; }
static long rec_off(const void *p)
{
    if (p >= (void *)recs && p < (void *)(recs + sizeof recs))
        return (long)((const unsigned char *)p - recs);
    if (p >= (void *)poolbuf && p < (void *)(poolbuf + sizeof poolbuf))
        return 0x100000 + (long)((const unsigned char *)p - poolbuf);
    int c = char_index(p);
    if (c != -2)
        return c;
    return p ? -2 : -1;
}

static const char *const speaker_names[] = { "Ilaru the Priestess", "Krys the Lantern Maker", "guard", "Rosalind", "Oolm", "nobody" };
static const char *const topic_names[] = { "\"Hail\"", "\"Farewell.\"", "\"Who are you?\"", "\"Hail\"#2", "quest", "\"Shop\"", "\"farewell\"" };
static const char *const topic_texts[] = { "\"Hello there.\"", "\"Farewell.\"", "Leave.", "\"Who are you?\"", "\"I must say farewell\"",
                                           "(nod)", "\"Show me your wares.\"" };
static const char *const line_texts[] = { "\"We meet again.\"", "He looks away.", "\"Go now.\" she says", "...", "\"The temple is closed.\"" };

static conversation_speaker *speakers_w[5];
static int nspk;
static conversation_topic *topics_w[32];
static int ntop;
static conversation_line *lines_w[64];
static int nline;

static conversation_topic_ref *mk_tref(int maxn)
{
    conversation_topic_ref *head = NULL;
    int n = rnd_in(maxn + 1);
    for (int i = 0; i < n && ntop; i++) {
        conversation_topic_ref *r = (conversation_topic_ref *)ralloc(sizeof *r);
        r->topic = topics_w[rnd_in(ntop)];
        r->speaker = speakers_w[rnd_in(nspk)];
        r->next = head;
        head = r;
    }
    return head;
}

static void random_world()
{
    recs_used = 0;
    memset(recs, 0, sizeof recs);
    memset(poolbuf, 0, sizeof poolbuf);
    memset(chars, 0, sizeof chars);
    memset(infos, 0, sizeof infos);
    memset((void *)&living_list, 0, sizeof living_list);
    conversation &db = conversation_db;
    conversation_controller &cc = conversation_active;

    // speakers and topics
    nspk = 1 + rnd_in(5);
    ntop = 0;
    nline = 0;
    for (int s = 0; s < nspk; s++) {
        conversation_speaker *sp = (conversation_speaker *)ralloc(sizeof *sp);
        speakers_w[s] = sp;
        sp->name = rstr(speaker_names[rnd_in(6)]);
        sp->flags = (ushort)(rnd() & 0x1f);
        sp->move_in_time = (ushort)(rnd_in(4) ? 3000 : rnd_in(70000));
        sp->move_out_time = (ushort)(rnd_in(4) ? 1500 : rnd_in(70000));
        int nt = rnd_in(7);
        conversation_topic *prev = NULL;
        for (int k = 0; k < nt && ntop < 32; k++) {
            conversation_topic *t = (conversation_topic *)ralloc(sizeof *t);
            topics_w[ntop++] = t;
            t->flags = rnd() & 0x7f;
            t->name = rstr(topic_names[rnd_in(7)]);
            t->text = rstr(topic_texts[rnd_in(7)]);
            int nl = rnd_in(4);
            conversation_line *lp = NULL;
            for (int j = 0; j < nl && nline < 64; j++) {
                conversation_line *l = (conversation_line *)ralloc(sizeof *l);
                lines_w[nline++] = l;
                l->text = rstr(line_texts[rnd_in(5)]);
                l->kind = rnd_in(8) - 1;
                int na = rnd_in(3);
                for (int a = 0; a < na; a++) {
                    dialogue_action *ac = (dialogue_action *)ralloc(sizeof *ac);
                    ac->kind = rnd_in(13);
                    ac->next = l->actions;
                    l->actions = ac;
                }
                if (lp)
                    lp->next = l;
                else
                    t->lines = l;
                lp = l;
            }
            t->lines_tail = lp;
            if (prev)
                prev->next = t;
            else
                sp->topics = t;
            prev = t;
        }
        sp->topics_tail = prev;
    }
    for (int s = 0; s < nspk; s++) {
        conversation_speaker *sp = speakers_w[s];
        sp->next = s + 1 < nspk ? speakers_w[s + 1] : NULL;
        if (sp->topics && rnd_in(5))
            for (conversation_topic *t = sp->topics; t; t = t->next)
                if (!rnd_in(2) || !t->next) { sp->greeting = t; break; }
    }
    // the topics' lists (refs into the world)
    for (int i = 0; i < ntop; i++) {
        conversation_topic *t = topics_w[i];
        t->add_topics = mk_tref(2);
        t->remove_topics = mk_tref(2);
        t->add_initial_topics = mk_tref(2);
        t->remove_initial_topics = mk_tref(1);   // at most one: the original's loop there (see the top)
        t->hide_topics = mk_tref(2);
        t->unhide_topics = mk_tref(2);
        t->set_hail_topics = mk_tref(1);
        for (int q = rnd_in(3); q > 0; q--) {
            conversation_quest_ref *r = (conversation_quest_ref *)ralloc(sizeof *r);
            r->quest = rnd_in(40);
            r->next = rnd_in(2) ? t->hide_quests : t->unhide_quests;
            if (r->next == t->hide_quests) t->hide_quests = r; else t->unhide_quests = r;
        }
        for (int q = rnd_in(3); q > 0; q--) {
            conversation_speaker_ref *r = (conversation_speaker_ref *)ralloc(sizeof *r);
            r->speaker = rnd_in(4) ? speakers_w[rnd_in(nspk)] : NULL;
            if (rnd_in(2)) { r->next = t->set_important; t->set_important = r; }
            else { r->next = t->clear_important; t->clear_important = r; }
        }
    }
    // conversation_db
    db.name_count = rnd_in(8);
    for (unsigned i = 0; i < db.name_count; i++)
        db.names[i] = rstr(speaker_names[rnd_in(6)]);
    db.speakers = rnd_in(8) ? speakers_w[0] : NULL;
    db.speaker = speakers_w[rnd_in(nspk)];
    db.topic = ntop ? topics_w[rnd_in(ntop)] : (conversation_topic *)ralloc(sizeof(conversation_topic));
    if (!db.topic->text) { db.topic->name = rstr("\"Farewell.\""); db.topic->text = rstr("\"Farewell.\""); }
    db.level = rnd_in(4) ? rnd_in(40) : -1;
    db.slot = rnd_in(7);
    db.journal_updated = rnd_in(2);
    memset(&db.pool, 0, sizeof db.pool);
    db.pool.start = (char *)poolbuf;
    int used = rnd_in(0x100) * 16;
    db.pool.current = (char *)poolbuf + used;
    db.pool.block_size = sizeof poolbuf;
    db.pool.remaining = (unsigned)(sizeof poolbuf - used);
    list_init(&db.topic_list);
    list_init(&db.free_entries);
    int offered = rnd_in(5);
    for (int i = 0; i < 16; i++) {
        db.entries[i].topic = ntop ? topics_w[rnd_in(ntop)] : NULL;
        if (i < offered && ntop)
            list_append(&db.topic_list, &db.entries[i]);
        else
            list_append(&db.free_entries, &db.entries[i]);
    }

    // characters
    for (int i = 0; i < NINFO; i++) {
        info(i)->species = rnd_in(6);
        info(i)->flags = (rnd() & 0x7000) | (rnd() & 0xff);
        info(i)->size = rnd_in(4);
    }
    int order[NCH];
    for (int i = 0; i < NCH; i++) order[i] = i;
    for (int i = NCH - 1; i > 0; i--) { int j = rnd_in(i + 1); int x = order[i]; order[i] = order[j]; order[j] = x; }
    int nlive = 1 + rnd_in(NCH);
    Character *prev = &living_list;
    for (int k = 0; k < nlive; k++) {
        prev->live_next = ch(order[k]);
        prev = ch(order[k]);
    }
    prev->live_next = &living_list;
    for (int i = 0; i < NCH; i++) {
        Character *c = ch(i);
        c->pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
        c->centre_offset = vector3(rnd_f(-0.2f, 0.2f), rnd_f(0.5f, 1.5f), rnd_f(-0.2f, 0.2f));
        float *m = &c->orient.rvec.x;
        for (int k = 0; k < 9; k++) m[k] = rnd_f(-1, 1);
        c->flags = rnd() & 0x1ff;
        c->ai.target = rnd_in(500);
        c->layer = rnd_in(3);
        c->script_object = rnd_in(5) - 1;
        c->info = info(rnd_in(NINFO));
        c->handle = 200 + 7 * i;
    }
    cur_character = ch(rnd_in(NCH));

    // the controller
    {
        Character *spk = ch(rnd_in(NCH));
        cc.speaker = spk;
        *(int *)&cc.timer = rnd_in(10000);
        cc.state = rnd_in(4);
        cc.approach = rnd_in(5);
        cc.cam_mode = rnd_in(4);
        cc.facing = rnd_in(2);
        cc.slide_x = rnd_f(-50, 50);
        cc.slide_z = rnd_f(-50, 50);
        *(int *)&cc.cam_timer = rnd_in(10000);
        cc.move_in_time = rnd_in(3) ? 3000.0f : rnd_f(0, 70000);
        cc.move_out_time = rnd_in(3) ? 1500.0f : rnd_f(0, 70000);
        cc.name = speaker_names[rnd_in(6)];
        cc.frame_height = rnd_f(0, 3);
        cc.speaker_flags = rnd() & 0x1f;
        cc.flag0 = rnd() & 1; cc.busy = rnd() & 1; cc.shot_valid = rnd() & 1; cc.shot_side = rnd() & 1;
        cc.shot_cut = rnd() & 1; cc.sliding = rnd() & 1;
        cc.player_pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
        dialog_camera_pose *poses[] = { &cc.game, &cc.start, &cc.shot, &cc.blend, &cc.out };
        for (dialog_camera_pose *p : poses) {
            p->pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
            p->dir = vector3(rnd_f(-1, 1), rnd_f(-1, 1), rnd_f(-1, 1));
        }
        cc.speaker_dir = vector3(rnd_f(-1, 1), rnd_f(-1, 1), rnd_f(-1, 1));
        list_init(&cc.active);
        list_init(&cc.free_slots);
        int nact = rnd_in(5);
        for (int i = 0; i < 16; i++) {
            conversation_slot *s = &cc.slots[i];
            s->character = rnd_in(4) ? ch(rnd_in(NCH)) : NULL;
            s->move = rnd_in(3) - 1;
            s->talking = rnd() & 1;
            s->kind = rnd_in(3) - 1;
            if (i < nact) list_append(&cc.active, s); else list_append(&cc.free_slots, s);
        }
        if (!rnd_in(8))   // all slots in use
            while (cc.free_slots.next != &cc.free_slots) { conversation_slot *s = cc.free_slots.next; list_remove(s); list_append(&cc.active, s); }
    }
    conversation_dest_found = rnd() & 1;

    // the text box and the topic box
    memset((void *)&dialogue_text_box, 0, sizeof dialogue_text_box);
    dialogue_box &tb = dialogue_text_box;
    tb.first = rnd_in(64);
    tb.count = rnd_in(4) ? rnd_in(12) : rnd_in(65);
    tb.lines = 3 + rnd_in(10);
    tb.scroll_target = -rnd_in(300);
    int top = 0;
    for (int i = 0; i < 64; i++) {
        dialogue_line &l = tb.line[(tb.first + i) % 64];
        l.top = top;
        l.height = rnd_in(3) * 14;
        top += l.height;
        l.kind = rnd_in(3);
        l._unk14 = rnd_in(3) ? 0x1000 + i : 0;
        int pick = rnd_in(4);
        l.talker = pick == 0 ? NULL : &conversation_active.slots[rnd_in(16)];
    }
    tb.text_height = top / 2 + rnd_in(100);
    memset((void *)&dialogue_topic_box, 0, sizeof dialogue_topic_box);
    dialogue_topic_box.count = rnd_in(4);
    dialogue_selected_topic = rnd_in(4) - 1;

    // globals
    memset(&Summoner_options, 0, sizeof Summoner_options);
    Summoner_options.dialogue_camera = rnd_in(4);
    reported_frametime = rnd_in(4) ? rnd_f(0.005f, 0.1f) : rnd_f(0, 30);
    memset((void *)&game_camera, 0, sizeof game_camera);
    game_camera.eye_pos = vector3(rnd_f(-50, 50), rnd_f(0, 10), rnd_f(-50, 50));
    float *em = &game_camera.eye_orient.rvec.x;
    for (int k = 0; k < 9; k++) em[k] = rnd_f(-1, 1);
    camera_view_pos = vector3(rnd_f(-50, 50), rnd_f(0, 10), rnd_f(-50, 50));
    static const char *const args[] = { "Krys the Lantern Maker \"Hail\"", "guard", "guard quest extra", "", "  oolm   \"hail\"#2 ",
                                        "rosalind \"Who are you?\"" };
    strcpy(next_arg, args[rnd_in(6)]);
    command_argument_int = rnd_in(5) - 1;
    calling_a_command_function = rnd() & 1;
    doing_help_for_comand = rnd_in(4) == 0;
    cur_level_index = rnd_in(50);
    for (int i = 0; i < 357 * 4; i++)
        conversation_save_table[i] = (void *)(uintptr_t)(rnd_in(3) - 1);
    strcpy(level_info.script_name, rnd_in(2) ? "default" : "act4");
}

// ---- the snapshot of the world ----
struct range { void *p; size_t n; const char *name; };
static range ranges[] = {
    { &conversation_db, sizeof conversation_db, "conversation_db" },
    { &conversation_active, sizeof conversation_active, "conversation_active" },
    { &conversation_dest_found, sizeof conversation_dest_found, "conversation_dest_found" },
    { recs, sizeof recs, "records" },
    { poolbuf, sizeof poolbuf, "pool block" },
    { chars, sizeof chars, "characters" },
    { infos, sizeof infos, "char_infos" },
    { &living_list, sizeof living_list, "living_list" },
    { &cur_character, sizeof cur_character, "cur_character" },
    { &dialogue_text_box, sizeof dialogue_text_box, "dialogue_text_box" },
    { &dialogue_topic_box, sizeof dialogue_topic_box, "dialogue_topic_box" },
    { &dialogue_selected_topic, sizeof dialogue_selected_topic, "dialogue_selected_topic" },
    { &game_camera, sizeof game_camera, "game_camera" },
    { &Summoner_options, sizeof Summoner_options, "Summoner_options" },
    { next_arg, sizeof next_arg, "next_arg" },
    { &command_argument_int, sizeof command_argument_int, "command_argument_int" },
    { &doing_help_for_comand, sizeof doing_help_for_comand, "doing_help_for_comand" },
    { &calling_a_command_function, sizeof calling_a_command_function, "calling_a_command_function" },
};
enum { NR = sizeof ranges / sizeof ranges[0] };
static unsigned char snap0[0x40000], snapc[0x40000];
static size_t snap_total()
{
    size_t t = 0;
    for (int i = 0; i < NR; i++) t += ranges[i].n;
    return t;
}
static void snap_out(unsigned char *b) { size_t o = 0; for (int i = 0; i < NR; i++) { memcpy(b + o, ranges[i].p, ranges[i].n); o += ranges[i].n; } }
static void snap_in(const unsigned char *b) { size_t o = 0; for (int i = 0; i < NR; i++) { memcpy(ranges[i].p, b + o, ranges[i].n); o += ranges[i].n; } }
static const char *snap_diff(const unsigned char *a, char *buf, size_t cap)
{
    size_t o = 0;
    for (int i = 0; i < NR; i++) {
        const unsigned char *x = a + o, *y = (const unsigned char *)ranges[i].p;
        if (memcmp(x, y, ranges[i].n)) {
            size_t k = 0;
            while (x[k] == y[k]) k++;
            snprintf(buf, cap, "%s +0x%zx cpp %02x rs %02x", ranges[i].name, k, x[k], y[k]);
            return buf;
        }
        o += ranges[i].n;
    }
    return NULL;
}

// ---- the mocks (the calls out of the units) ----
// conversation.cpp's
int NoRlsAllocPool::InitBlocks(int block_size, bool can_grow) { logf("InitBlocks %d %d;", block_size, can_grow); return 0; }
void NoRlsAllocPool::Reset() { logf("Reset;"); if (start) { current = start; remaining = this->block_size; } }
void NoRlsAllocPool::Release() { logf("Release;"); start = current = NULL; remaining = 0; }
void *NoRlsAllocPool::Alloc(int size)
{
    logf("Alloc %d;", size);
    if (remaining < (unsigned)size)
        return NULL;
    void *p = current;
    current += size;
    remaining -= size;
    return p;
}
void DebugError(const char *file, int line, const char *msg) { logf("DebugError %d;", line); }
void empty_function() { logf("empty;"); }
void conversation_speaker::init(const char *name) { logf("speaker_init %s;", s_or(name)); memset(this, 0, sizeof *this); this->name = name; move_in_time = 3000; move_out_time = 1500; }
void conversation_topic::init(const char *name, const char *text)
{
    logf("topic_init %s %s;", s_or(name), s_or(text));
    memset(this, 0, sizeof *this);
    this->name = name;
    this->text = text;
}
void conversation_speaker::refresh_topic_flags()
{
    logf("refresh %ld;", rec_off(this));
    for (conversation_topic *t = topics; t; t = t->next)
        if (t->initial) { t->fresh = 1; t->listed = 1; }
}
conversation_topic *conversation_speaker::find_topic(const char *n)
{
    logf("find_topic %ld %s;", rec_off(this), s_or(n));
    for (conversation_topic *t = topics; t; t = t->next)
        if (!_stricmp(t->name, n)) return t;
    return NULL;
}
void quest_journal_set_entry(int quest, int value) { logf("quest %d %d;", quest, value); }
int name_hash_nocase(const char *s)
{
    unsigned h = 5381;
    for (; *s; s++) h = h * 33 + (unsigned)tolower((unsigned char)*s);
    return (int)h;
}
int conversation::parse_table(const char *script) { logf("parse_table %s;", s_or(script)); return ans() % 3 == 0 ? -1 : 0; }
int level_script_find(const char *name) { logf("level_script_find %s;", s_or(name)); return (int)(ans() % 40) - 1; }
int level_script_find_index(int level, const char *name) { logf("find_index %d %s;", level, s_or(name)); return (int)(ans() % 8) - 1; }
bool savegame::has_conversation_data(int level, int slot) { logf("has_data %d %d;", level, slot); return ans() & 1; }
void savegame::init_conversation_slot(int level, int slot, conversation_speaker *s) { logf("init_slot %d %d %ld;", level, slot, rec_off(s)); }
int savegame::get_speaker_bit(int level, int slot, const char *s, int kind) { logf("get_sbit %d %d %s %d;", level, slot, s_or(s), kind); return ans() & 1; }
void savegame::set_speaker_bit(int level, int slot, const char *s, int kind, bool v, bool p) { logf("set_sbit %d %d %s %d %d %d;", level, slot, s_or(s), kind, v, p); }
int savegame::get_topic_bit(int level, int slot, const char *s, const char *t, int kind) { logf("get_tbit %d %d %s %s %d;", level, slot, s_or(s), s_or(t), kind); return ans() % 3; }
void savegame::set_topic_bit(int level, int slot, const char *s, const char *t, int kind, bool v, bool p) { logf("set_tbit %d %d %s %s %d %d %d;", level, slot, s_or(s), s_or(t), kind, v, p); }
char *stristr(const char *str, const char *sub)
{
    size_t n = strlen(sub);
    for (const char *p = str; *p; p++)
        if (!_strnicmp(p, sub, n)) return (char *)p;
    return n ? NULL : (char *)str;
}
int dialogue_topic_box_add_kind3(conversation_topic *t)
{
    logf("box_add %ld;", rec_off(t));
    if (dialogue_topic_box.count < 64) {
        dialogue_topic_box.entry[dialogue_topic_box.count].topic = t;
        dialogue_topic_box.count++;
    }
    return 0;
}
// conversationctl.cpp's
bool Character::move_finished(int move) { logf("move_finished %d %d;", char_index(this), move); return ans() & 1; }
int Character::pick_talk_move() { logf("pick_talk %d;", char_index(this)); return (int)(ans() % 4); }
int Character::play_move(int move, float speed, bool keep, bool clear, bool held)
{
    logf("play_move %d %d %08x %d %d %d;", char_index(this), move, fb(speed), keep, clear, held);
    return (int)(ans() % 40);
}
int dialogue_box::last_visible_line() { logf("last_visible;"); return (int)(ans() % 66) - 1; }
int dialogue_box::first_visible_line() { logf("first_visible;"); return (int)(ans() % 66) - 1; }
void Character::get_display_name(char *buf) { logf("display_name %d;", char_index(this)); sprintf(buf, "Name%d", char_index(this)); }
void dialogue_screen_open(const char *name) { logf("screen_open %s;", s_or(name)); }
void dialogue_screen_close() { logf("screen_close;"); }
void camera::push_state() { logf("push_state;"); }
void camera::pop_state() { logf("pop_state;"); }
void camera::resume_follow() { logf("resume_follow;"); }
void camera::set_follow_flags(bool a, bool b) { logf("follow_flags %d %d;", a, b); }
void GameTimer::SetTimeout(int ms) { logf("SetTimeout %d;", ms); *(int *)this = ms; }
bool GameTimer::elapsed() { logf("elapsed %d;", *(int *)this); return ans() % 3 == 0; }
int GameTimer::GetRemainingTime() { logf("remaining %d;", *(int *)this); return ans() % 4 == 0 ? 0 : (int)(ans() % 5000); }
float Character::size_height() { logf("height %d;", char_index(this)); return ans_f(0.5f, 4.0f); }
float Character::size_radius() { logf("radius %d;", char_index(this)); return ans_f(0.2f, 2.0f); }
void vector3::normalize_safe()
{
    double l = sqrt((double)x * x + (double)y * y + (double)z * z);
    if (l == 0.0) { x = 1.0f; y = 0.0f; z = 0.0f; return; }
    x = (float)(x / l); y = (float)(y / l); z = (float)(z / l);
}
float vector2::len() const { return (float)sqrt((double)x * x + (double)y * y); }
float distance(const vector3 *a, const vector3 *b)
{
    double dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
    return (float)sqrt(dx * dx + dy * dy + dz * dz);
}
vector3 operator*(float s, const vector3 &v) { return vector3(s * v.x, s * v.y, s * v.z); }
void matrix::set_from_forward(const vector3 &f)
{
    fvec = f;
    rvec = vector3(f.z, 0.5f * f.y, -f.x);
    uvec = vector3(f.y * f.z, f.x - f.z, f.x * f.y + 1.0f);
}
void matrix::get_axis_angle(vector3 *axis, float *angle) const
{
    *axis = vector3(rvec.y - uvec.x, fvec.x - rvec.z, uvec.z - fvec.y);
    *angle = (float)atan2(rvec.x + uvec.y, fvec.z + 0.25);
}
void matrix::set_from_axis_angle(const vector3 &axis, float angle)
{
    float c = (float)cos(angle), s = (float)sin(angle);
    rvec = vector3(c + axis.x, s * axis.z, -s * axis.y);
    uvec = vector3(-s * axis.z, c + axis.y, s * axis.x);
    fvec = vector3(s * axis.y, -s * axis.x, c + axis.z);
}
matrix43::matrix43(const matrix &rot)
{
    m[0][0] = rot.rvec.x; m[0][1] = rot.rvec.y; m[0][2] = rot.rvec.z;
    m[1][0] = rot.uvec.x; m[1][1] = rot.uvec.y; m[1][2] = rot.uvec.z;
    m[2][0] = rot.fvec.x; m[2][1] = rot.fvec.y; m[2][2] = rot.fvec.z;
    m[3][0] = 0.0f; m[3][1] = 0.0f; m[3][2] = 0.0f;
}
float Character::distance_between_edges(Character *o, bool a, int b) { logf("dist_edges %d %d %d %d;", char_index(this), char_index(o), a, b); return ans_f(0, 3); }
int Character::is_moving() { logf("is_moving %d;", char_index(this)); return ans() % 3 == 0; }
float Character::stopping_distance(vector3 *v) { logf("stopping %d %p;", char_index(this), (void *)v); return ans_f(0, 4); }
bool Character::clip_move_to_navmesh(vector3 *mv)
{
    logf("clip %d %08x %08x %08x;", char_index(this), fb(mv->x), fb(mv->y), fb(mv->z));
    if (ans() % 3 == 0) { mv->x *= 0.5f; mv->z = -mv->z; return false; }
    return true;
}
void Character::walk_to_point(vector3 p, int priority) { logf("walk_to %d %08x %08x %08x %d;", char_index(this), fb(p.x), fb(p.y), fb(p.z), priority); }
bool ai_state::is_combat_e_or_sneak_attack() { logf("combat_e;"); return ans() % 4 == 0; }
void ai_state::goals_clear() { logf("goals_clear %ld;", (long)((char *)this - (char *)chars)); }
void ai_state::go_idle() { logf("go_idle %ld;", (long)((char *)this - (char *)chars)); }
bool ai_state::is_traveling_sub0() { logf("traveling;"); return ans() & 1; }
int ai_state::goal_find(int mask, int type, int a, int b, int c, vector3 *d, int e, int f)
{
    logf("goal_find %ld %d %d %d %d %d %p %d %d;", (long)((char *)this - (char *)chars), mask, type, a, b, c, (void *)d, e, f);
    return ans() % 2 ? -1 : (int)(ans() % 8);
}
void Character::ai_add_goal9(vector3 *p, int layer, int priority, bool a)
{
    logf("goal9 %d %08x %08x %08x %d %d %d;", char_index(this), fb(p->x), fb(p->y), fb(p->z), layer, priority, a);
}
void combat_mode_set(bool on) { logf("combat_mode %d;", on); }
bool pf_find_nearest_navigable_point(vector3 *p, int size, int layer)
{
    logf("nearest %08x %08x %08x %d %d;", fb(p->x), fb(p->y), fb(p->z), size, layer);
    if (ans() & 1) { p->x += 0.125f; p->z -= 0.25f; return true; }
    return false;
}
ai_path *ai_path_find(const vector3 *from, int from_layer, vector3 *to, int to_layer, int size, float cost)
{
    logf("path_find %ld %d %08x %08x %d %d %08x;", rec_off(from), from_layer, fb(to->x), fb(to->z), to_layer, size, fb(cost));
    return ans() & 1 ? (ai_path *)(recs + 0x10) : NULL;
}
void ai_path_free(ai_path *p) { logf("path_free %ld;", rec_off(p)); }
int pf_trace_edge_crossings(const vector3 *pos, int layer, vector3 dest)
{
    logf("trace_edges %08x %08x %d %08x %08x %08x;", fb(pos->x), fb(pos->z), layer, fb(dest.x), fb(dest.y), fb(dest.z));
    return (int)(ans() % 3);
}
bool Character::has_status(int s) { logf("has_status %d %d;", char_index(this), s); return ans() & 1; }
int status_effect_update_fx(int handle, int status) { logf("status_fx %d %d;", handle, status); return 0; }
void Character::status_effect_cure(int s, bool force, bool restore) { logf("cure %d %d %d %d;", char_index(this), s, force, restore); }
void script_object_suspend(int i) { logf("suspend %d;", i); }
void script_object_resume_index(int i) { logf("resume %d;", i); }
char *Character::get_name() { logf("get_name %d;", char_index(this)); static char n[16]; sprintf(n, "char%d", char_index(this)); return n; }
shopkeeper *level_shopkeeper_find(const char *name) { logf("shopkeeper %s;", s_or(name)); return ans() & 1 ? (shopkeeper *)recs : NULL; }
void shop_set_shopkeeper_from_char(void *c) { logf("set_shopkeeper %d;", char_index(c)); }
void interface_set_screen(int id, void *arg) { logf("set_screen %d %p;", id, arg); }
void dialogue_topic_box_reset() { logf("box_reset;"); dialogue_topic_box.count = 0; dialogue_topic_box.first = 0; }
void dialogue_show_line(const char *text, int kind, conversation_slot *talker)
{
    logf("show_line %s %d %ld;", s_or(text), kind, talker ? (long)(talker - conversation_active.slots) : -1L);
    dialogue_box &tb = dialogue_text_box;
    if (tb.count < 64) {
        dialogue_line &l = tb.line[(tb.first + tb.count) % 64];
        l.top = tb.text_height;
        l.height = 14 * (1 + (int)(ans() % 3));
        l.kind = kind;
        l._unk14 = (int)(ans() % 2);
        l.talker = talker;
        tb.text_height += l.height;
        tb.count++;
    }
}
void conversation_execute_action(dialogue_action *a) { logf("action %ld %d;", rec_off(a), a->kind); }
int gr_get_font_height(int font) { logf("font_height %d;", font); return 14; }
void process_command(int types) { logf("process_command %d;", types); }
void print_to_console(const char *text, int flags) { logf("print %s %d;", s_or(text), flags); }

// The units' public names: bound to the C++ bodies, so the C++ side is the C++ alone.
static conversation_cv_cpp *dbp(conversation *p) { return static_cast<conversation_cv_cpp *>(p); }
static conversation_controller_cv_cpp *ctp(conversation_controller *p) { return static_cast<conversation_controller_cv_cpp *>(p); }
int conversation::alloc_storage() { return dbp(this)->cpp_alloc_storage(); }
void conversation::clear() { dbp(this)->cpp_clear(); }
void conversation::free() { dbp(this)->cpp_free(); }
void conversation::add_speaker(conversation_speaker *s) { dbp(this)->cpp_add_speaker(s); }
conversation_speaker *conversation::alloc_speaker(const char *n) { return dbp(this)->cpp_alloc_speaker(n); }
conversation_topic *conversation::alloc_topic(const char *n, const char *t, bool l) { return dbp(this)->cpp_alloc_topic(n, t, l); }
int conversation::set_speaker(const char *n) { return dbp(this)->cpp_set_speaker(n); }
void conversation::clear_speaker() { dbp(this)->cpp_clear_speaker(); }
void conversation::set_topic(conversation_topic *t) { dbp(this)->cpp_set_topic(t); }
conversation_topic *conversation::select_greeting() { return dbp(this)->cpp_select_greeting(); }
void conversation::apply_topic_effects() { dbp(this)->cpp_apply_topic_effects(); }
bool conversation::has_speaker(const char *n) { return dbp(this)->cpp_has_speaker(n); }
bool conversation::has_speaker_hash(unsigned int h) { return dbp(this)->cpp_has_speaker_hash(h); }
conversation_topic *conversation::first_topic() { return dbp(this)->cpp_first_topic(); }
conversation_topic *conversation::next_topic(conversation_topic *t) { return dbp(this)->cpp_next_topic(t); }
int conversation::add_name(char *n) { return dbp(this)->cpp_add_name(n); }
int conversation::find_name(const char *n) { return dbp(this)->cpp_find_name(n); }
int conversation::set_topic_available(const char *s, const char *t, bool a) { return dbp(this)->cpp_set_topic_available(s, t, a); }
conversation_speaker *conversation::find_speaker(const char *n) { return dbp(this)->cpp_find_speaker(n); }
int conversation::load(const char *l, const char *s) { return dbp(this)->cpp_load(l, s); }
void conversation::save_state() { dbp(this)->cpp_save_state(); }
void conversation::save_topics() { dbp(this)->cpp_save_topics(); }
void conversation::restore_state() { dbp(this)->cpp_restore_state(); }
void conversation::build_topic_list() { dbp(this)->cpp_build_topic_list(); }
void conversation::remove_topic_entry(conversation_topic *t) { dbp(this)->cpp_remove_topic_entry(t); }
void conversation::farewell() { dbp(this)->cpp_farewell(); }
conversation_slot *conversation_controller::add_talker(Character *c, int k) { return ctp(this)->cpp_add_talker(c, k); }
conversation_slot *conversation_controller::topic_talker(conversation_topic *t) { return ctp(this)->cpp_topic_talker(t); }
conversation_slot *conversation_controller::line_talker(conversation_line *l) { return ctp(this)->cpp_line_talker(l); }
void conversation_controller::update_talk_anims() { ctp(this)->cpp_update_talk_anims(); }
void conversation_slot::reset() { static_cast<conversation_slot_cv_cpp *>(this)->cpp_reset(); }
void conversation_controller::open_dialogue() { ctp(this)->cpp_open_dialogue(); }
void conversation_controller::camera_capture() { ctp(this)->cpp_camera_capture(); }
void conversation_controller::camera_compute_shot() { ctp(this)->cpp_camera_compute_shot(); }
void conversation_controller::camera_blend(dialog_camera_pose *o, dialog_camera_pose *a, dialog_camera_pose *b, float t) { ctp(this)->cpp_camera_blend(o, a, b, t); }
int conversation_controller::camera_update() { return ctp(this)->cpp_camera_update(); }
int conversation_controller::frame() { return ctp(this)->cpp_frame(); }
bool character_has_ai_goal_10(Character *c) { return cpp_character_has_ai_goal_10(c); }
int conversation_controller::camera_begin(const char *n, Character *c) { return ctp(this)->cpp_camera_begin(n, c); }
void conversation_controller::end_cleanup(bool s) { ctp(this)->cpp_end_cleanup(s); }
void conversation_controller::choose_topic(conversation_topic *t) { ctp(this)->cpp_choose_topic(t); }
void conversation_controller::request_end() { ctp(this)->cpp_request_end(); }
void conversation_controller::reset_state() { ctp(this)->cpp_reset_state(); }
bool conversation_controller::is_idle() { return ctp(this)->cpp_is_idle(); }
void conversation_controller::end() { ctp(this)->cpp_end(); }
void conversation_controller::select_topic(conversation_topic *t) { ctp(this)->cpp_select_topic(t); }
int conversation_controller::load_for_level(const char *l, const char *s) { return ctp(this)->cpp_load_for_level(l, s); }
int conversation_begin(const char *n, Character *c) { return cpp_conversation_begin(n, c); }
void cmd_dialogue_make_topic_available() { cpp_cmd_dialogue_make_topic_available(); }
void cmd_dialogue_make_topic_unavailable() { cpp_cmd_dialogue_make_topic_unavailable(); }
void cmd_dcamera() { cpp_cmd_dcamera(); }

// ---- one case ----
static const char *const fn_names[RS_CV_COUNT] = {
    "conversation::alloc_storage", "conversation::clear", "conversation::free", "conversation::add_speaker",
    "conversation::alloc_speaker", "conversation::alloc_topic", "conversation::set_speaker", "conversation::clear_speaker",
    "conversation::set_topic", "conversation::select_greeting", "conversation::apply_topic_effects",
    "conversation::has_speaker", "conversation::has_speaker_hash", "conversation::first_topic", "conversation::next_topic",
    "conversation::add_name", "conversation::find_name", "conversation::set_topic_available", "conversation::find_speaker",
    "conversation::load", "conversation::save_state", "conversation::save_topics", "conversation::restore_state",
    "conversation::build_topic_list", "conversation::remove_topic_entry", "conversation::farewell",
    "add_talker", "topic_talker", "line_talker", "update_talk_anims", "slot_reset", "open_dialogue", "camera_capture",
    "camera_compute_shot", "camera_blend", "camera_update", "frame", "character_has_ai_goal_10", "camera_begin",
    "end_cleanup", "choose_topic", "request_end", "reset_state", "is_idle", "end", "select_topic", "load_for_level",
    "conversation_begin", "cmd_dialogue_make_topic_available", "cmd_dialogue_make_topic_unavailable", "cmd_dcamera",
};
static unsigned long long calls[RS_CV_COUNT], diffs[RS_CV_COUNT];

struct args_t {
    const char *s1, *s2;
    char *name;
    bool b;
    unsigned h;
    int k;
    float t;
    conversation_speaker *spk;
    conversation_topic *top;
    conversation_line *line;
    conversation_slot *slot;
    Character *c;
};

static long long run(int f, bool rust, const args_t &a)
{
    conversation *db = &conversation_db;
    conversation_controller *cc = &conversation_active;
    conversation_cv_cpp *D = dbp(db);
    conversation_controller_cv_cpp *C = ctp(cc);
    switch (f) {
    case 0: return rust ? rs_conversation_alloc_storage(db) : D->cpp_alloc_storage();
    case 1: rust ? rs_conversation_clear(db) : D->cpp_clear(); return 0;
    case 2: rust ? rs_conversation_free(db) : D->cpp_free(); return 0;
    case 3: rust ? rs_conversation_add_speaker(db, a.spk) : D->cpp_add_speaker(a.spk); return 0;
    case 4: return rec_off(rust ? rs_conversation_alloc_speaker(db, a.s1) : D->cpp_alloc_speaker(a.s1));
    case 5: return rec_off(rust ? rs_conversation_alloc_topic(db, a.s1, a.s2, a.b) : D->cpp_alloc_topic(a.s1, a.s2, a.b));
    case 6: return rust ? rs_conversation_set_speaker(db, a.s1) : D->cpp_set_speaker(a.s1);
    case 7: rust ? rs_conversation_clear_speaker(db) : D->cpp_clear_speaker(); return 0;
    case 8: rust ? rs_conversation_set_topic(db, a.top) : D->cpp_set_topic(a.top); return 0;
    case 9: return rec_off(rust ? rs_conversation_select_greeting(db) : D->cpp_select_greeting());
    case 10: rust ? rs_conversation_apply_topic_effects(db) : D->cpp_apply_topic_effects(); return 0;
    case 11: return rust ? rs_conversation_has_speaker(db, a.s1) : D->cpp_has_speaker(a.s1);
    case 12: return rust ? rs_conversation_has_speaker_hash(db, a.h) : D->cpp_has_speaker_hash(a.h);
    case 13: return rec_off(rust ? rs_conversation_first_topic(db) : D->cpp_first_topic());
    case 14: return rec_off(rust ? rs_conversation_next_topic(db, a.top) : D->cpp_next_topic(a.top));
    case 15: return rust ? rs_conversation_add_name(db, a.name) : D->cpp_add_name(a.name);
    case 16: return rust ? rs_conversation_find_name(db, a.s1) : D->cpp_find_name(a.s1);
    case 17: return rust ? rs_conversation_set_topic_available(db, a.s1, a.s2, a.b) : D->cpp_set_topic_available(a.s1, a.s2, a.b);
    case 18: return rec_off(rust ? rs_conversation_find_speaker(db, a.s1) : D->cpp_find_speaker(a.s1));
    case 19: return rust ? rs_conversation_load(db, a.s1, a.s2) : D->cpp_load(a.s1, a.s2);
    case 20: rust ? rs_conversation_save_state(db) : D->cpp_save_state(); return 0;
    case 21: rust ? rs_conversation_save_topics(db) : D->cpp_save_topics(); return 0;
    case 22: rust ? rs_conversation_restore_state(db) : D->cpp_restore_state(); return 0;
    case 23: rust ? rs_conversation_build_topic_list(db) : D->cpp_build_topic_list(); return 0;
    case 24: rust ? rs_conversation_remove_topic_entry(db, a.top) : D->cpp_remove_topic_entry(a.top); return 0;
    case 25: rust ? rs_conversation_farewell(db) : D->cpp_farewell(); return 0;
    case 26: { conversation_slot *s = rust ? rs_conversation_add_talker(cc, a.c, a.k) : C->cpp_add_talker(a.c, a.k); return s ? s - cc->slots : -1; }
    case 27: { conversation_slot *s = rust ? rs_conversation_topic_talker(cc, a.top) : C->cpp_topic_talker(a.top); return s ? s - cc->slots : -1; }
    case 28: { conversation_slot *s = rust ? rs_conversation_line_talker(cc, a.line) : C->cpp_line_talker(a.line); return s ? s - cc->slots : -1; }
    case 29: rust ? rs_conversation_update_talk_anims(cc) : C->cpp_update_talk_anims(); return 0;
    case 30: rust ? rs_conversation_slot_reset(a.slot) : static_cast<conversation_slot_cv_cpp *>(a.slot)->cpp_reset(); return 0;
    case 31: rust ? rs_conversation_open_dialogue(cc) : C->cpp_open_dialogue(); return 0;
    case 32: rust ? rs_conversation_camera_capture(cc) : C->cpp_camera_capture(); return 0;
    case 33: rust ? rs_conversation_camera_compute_shot(cc) : C->cpp_camera_compute_shot(); return 0;
    case 34: rust ? rs_conversation_camera_blend(cc, &cc->blend, &cc->shot, &cc->start, a.t) : C->cpp_camera_blend(&cc->blend, &cc->shot, &cc->start, a.t); return 0;
    case 35: return rust ? rs_conversation_camera_update(cc) : C->cpp_camera_update();
    case 36: return rust ? rs_conversation_frame(cc) : C->cpp_frame();
    case 37: return rust ? rs_conversation_character_has_ai_goal_10(a.c) : cpp_character_has_ai_goal_10(a.c);
    case 38: return rust ? rs_conversation_camera_begin(cc, a.s1, a.c) : C->cpp_camera_begin(a.s1, a.c);
    case 39: rust ? rs_conversation_end_cleanup(cc, a.b) : C->cpp_end_cleanup(a.b); return 0;
    case 40: rust ? rs_conversation_choose_topic(cc, a.top) : C->cpp_choose_topic(a.top); return 0;
    case 41: rust ? rs_conversation_request_end(cc) : C->cpp_request_end(); return 0;
    case 42: rust ? rs_conversation_reset_state(cc) : C->cpp_reset_state(); return 0;
    case 43: return rust ? rs_conversation_is_idle(cc) : C->cpp_is_idle();
    case 44: rust ? rs_conversation_end(cc) : C->cpp_end(); return 0;
    case 45: rust ? rs_conversation_select_topic(cc, a.top) : C->cpp_select_topic(a.top); return 0;
    case 46: return rust ? rs_conversation_load_for_level(cc, a.s1, a.s2) : C->cpp_load_for_level(a.s1, a.s2);
    case 47: return rust ? rs_conversation_begin(a.s1, a.c) : cpp_conversation_begin(a.s1, a.c);
    case 48: rust ? rs_conversation_cmd_dialogue_make_topic_available() : cpp_cmd_dialogue_make_topic_available(); return 0;
    case 49: rust ? rs_conversation_cmd_dialogue_make_topic_unavailable() : cpp_cmd_dialogue_make_topic_unavailable(); return 0;
    case 50: rust ? rs_conversation_cmd_dcamera() : cpp_cmd_dcamera(); return 0;
    }
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    int only = argc > 3 ? atoi(argv[3]) : -1;
    rng_state = seed * 0x9e3779b97f4a7c15ull + 1;
    if (snap_total() > sizeof snap0) { printf("snapshot too small\n"); return 2; }
    localize_strings[467] = (char *)"farewell";
    localize_strings[468] = (char *)"<Quest Journal Updated>";
    static char logc[sizeof call_log];
    static unsigned char after_cpp[0x40000];
    unsigned long long total = 0;
    int shown = 0;
    for (long n = 0; n < cases; n++) {
        random_world();
        int f = only >= 0 ? only : rnd_in(RS_CV_COUNT);
        args_t a;
        memset(&a, 0, sizeof a);
        static const char *const lv[] = { "temple", "IonaExt", "forest" };
        a.s1 = (f == 19 || f == 46) ? lv[rnd_in(3)] : (rnd_in(4) ? speakers_w[rnd_in(nspk)]->name : speaker_names[rnd_in(6)]);
        a.s2 = (f == 17) ? topic_names[rnd_in(7)] : (f == 19 || f == 46) ? "default" : topic_texts[rnd_in(7)];
        a.name = rstr(speaker_names[rnd_in(6)]);
        a.b = rnd() & 1;
        a.h = rnd_in(3) ? name_hash_nocase(speaker_names[rnd_in(6)]) : rnd();
        a.k = rnd_in(3);
        a.t = rnd_in(8) ? rnd_f(0, 1) : (rnd_in(2) ? 0.5f : 1.0f);
        a.spk = speakers_w[rnd_in(nspk)];
        a.top = ntop && rnd_in(8) ? topics_w[rnd_in(ntop)] : (f == 14 && ntop ? topics_w[0] : NULL);
        if (f == 14 && !a.top) a.top = conversation_db.topic;
        a.line = nline ? lines_w[rnd_in(nline)] : NULL;
        if (f == 28 && !a.line) { a.line = (conversation_line *)ralloc(sizeof(conversation_line)); a.line->text = "\"x\""; }
        a.slot = &conversation_active.slots[rnd_in(16)];
        a.c = ch(rnd_in(NCH));
        if (f == 27 && !a.top) a.top = conversation_db.topic;
        uint64_t aseed = rnd() | ((uint64_t)rnd() << 32) | 1;

        snap_out(snap0);
        ans_state = aseed;
        log_len = 0;
        long long rc = run(f, false, a);
        memcpy(logc, call_log, log_len);
        size_t lc = log_len;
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
                printf("case %ld %s: result cpp %lld rs %lld; %s\n", n, fn_names[f], rc, rr, d ? d : "state same");
                if (lc != log_len || memcmp(logc, call_log, lc)) {
                    size_t k = 0;
                    while (k < lc && k < log_len && logc[k] == call_log[k]) k++;
                    size_t from = k > 80 ? k - 80 : 0;
                    printf("  log cpp: ...%.*s\n  log rs:  ...%.*s\n", (int)(lc - from > 200 ? 200 : lc - from), logc + from,
                           (int)(log_len - from > 200 ? 200 : log_len - from), call_log + from);
                }
            }
        }
    }
    printf("per function:\n");
    for (int f = 0; f < RS_CV_COUNT; f++)
        printf("  %-40s %llu calls %llu differences\n", fn_names[f], calls[f], diffs[f]);
    printf("conversation difftest: %ld cases, seed %llu: %llu differences\n", cases, (unsigned long long)seed, total);
    return total ? 1 : 0;
}
