// The differential test of the Rust port's module characters (round 3, 2026-12-14; src/rust/notes/characters.md),
// built and run by tools/rust-characters-difftest.mjs. Not original code. No game files.
//
// The C++ reference is living_entity_create's own source text: the .mjs cuts it out of game/living_entity.cpp (from
// its "// 0x461b80" line to the end of its rename window) into create_extract.inc, included below as
// cpp_living_entity_create. The Rust side is the glue's public living_entity_create (modern/rust_characters.cpp,
// compiled with RUST_CHARACTERS) and through it rs_living_entity_create and the glue's shims. Both run on the same
// memory: the Rust's pool static (the one the game uses), the two list sentinels (difftest_lists.c) and four records
// outside the pool.
//
// Each case: a random pool (free and used records, random names, sometimes full), random living_list and
// living_list_inactive membership, a random char_info, random arguments; the state is saved, the C++ runs, its call
// log and end state are kept, the state is restored, the Rust runs; logs, end states and returned records must be
// equal. The callees are logging mocks (Character::init, ai_state::reset, Character::set_name,
// Character::find_ground, pf_find_nearest_navigable_point, vector3_to_string_buf, DebugError); their random effects
// come from the case seed, re-seeded for each side. A full pool ends in VSDK_ERROR's endless loop: the DebugError mock
// ends it after three calls: each side runs on a worker thread that the mock ends with ExitThread (no unwinding).
// Also per case: rs_characters_first_free, rs_characters_pick_name and rs_characters_audit against C++ written from
// the same source lines (the scan and the name loop of living_entity_create; the glue's audit's definition).
//
//   difftest.exe CASES SEED
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdarg.h>
#include <windows.h>
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/plainstring.h"
#include "engine/rust/characters_rust.h"
#pragma clang diagnostic ignored "-Winvalid-offsetof"

void rust_characters_frame();
void rust_characters_level_loaded();

// ---- The log -----------------------------------------------------------------------------------------------------------
struct entry {
    int kind;
    long long a[8];
    char s[96];
};
static entry log_buf[64];
static int log_n;
static void logv(int kind, long long a0 = 0, long long a1 = 0, long long a2 = 0, long long a3 = 0, long long a4 = 0,
                 long long a5 = 0, long long a6 = 0, long long a7 = 0, const char *s = NULL)
{
    if (log_n >= 64)
        return;
    entry *e = &log_buf[log_n++];
    memset(e, 0, sizeof *e);
    e->kind = kind;
    long long v[8] = { a0, a1, a2, a3, a4, a5, a6, a7 };
    memcpy(e->a, v, sizeof v);
    if (s)
        strncpy(e->s, s, sizeof e->s - 1);
}
static long long fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- The mocks' randomness (re-seeded per side) ---------------------------------------------------------------------------
static unsigned long long mock_seed;
static unsigned mock_next()
{
    mock_seed ^= mock_seed << 13;
    mock_seed ^= mock_seed >> 7;
    mock_seed ^= mock_seed << 17;
    return (unsigned)(mock_seed >> 11);
}

static long long slot_of(const void *p)
{
    const unsigned char *b = (const unsigned char *)&living_entity_pool[0];
    const unsigned char *q = (const unsigned char *)p;
    if (q >= b && q < b + sizeof(Character) * MAX_LIVING_ENTITIES)
        return (q - b);
    return -1 - (long long)(size_t)p % 100000;   // not in the pool
}

// ---- Fake char_infos -----------------------------------------------------------------------------------------------------------
static const char *const info_names[6] = {
    "Goblin", "goblin", "Orc", "Ab", "ThisIsAVeryLongCharacterInfoNameOfMoreThanSixtyThreeCharactersXYZ", "Zz",
};
alignas(16) static unsigned char info_mem[6][sizeof(char_info)];
static char_info *info(int i) { return (char_info *)info_mem[i]; }

// Records outside the pool (in lists, as the party could be).
alignas(16) static unsigned char extra_mem[4][sizeof(Character)];
static Character *extra(int i) { return (Character *)extra_mem[i]; }

// ---- The mocks ---------------------------------------------------------------------------------------------------------------------
enum { K_INIT = 1, K_RESET, K_SET_NAME, K_FIND_GROUND, K_NEAREST, K_TOSTRING, K_ERROR };
static int case_type_after_init;   // what the mock init stores in type (-1: the argument)
void Character::init(int type, int info_index, const vector3 *pos, const matrix *orient, bool unused, int level)
{
    logv(K_INIT, slot_of(this), type, info_index, (long long)(size_t)pos, (long long)(size_t)orient, unused, level);
    live_list_append(&living_list, this);
    this->type = case_type_after_init < 0 ? type : case_type_after_init;
    this->info = ::info(info_index % 6);
    name[0] = 0;
}
void ai_state::reset()
{
    logv(K_RESET, slot_of(this), flags);
    flags = mock_next() & 0xff0f;   // bit 0x40 sometimes set already
}
void Character::set_name(const char *name)
{
    logv(K_SET_NAME, slot_of(this), (long long)strlen(name), 0, 0, 0, 0, 0, 0, name);
    strncpy(this->name, name, sizeof this->name - 1);   // the real strcpy would overflow on a long name
    this->name[sizeof this->name - 1] = 0;
}
void Character::find_ground()
{
    logv(K_FIND_GROUND, slot_of(this), fbits(pos.x), fbits(pos.y), fbits(pos.z), layer);
    ground_face = (mock_next() % 3 == 0) ? -1 : (short)(mock_next() % 50);
}
bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    logv(K_NEAREST, slot_of(pos), size, layer, fbits(pos->x), fbits(pos->y), fbits(pos->z));
    pos->y = (float)((int)(mock_next() % 20001) - 10000) / 7.0f;
    if (mock_next() % 5 == 0)
        pos->y = 16777216.0f;   // where y + 1 rounds back
    return mock_next() & 1;
}
char *vector3_to_string_buf(char *dest, int size, const vector3 *v, int precision)
{
    logv(K_TOSTRING, size, (long long)(size_t)v, precision, fbits(v->x), fbits(v->y), fbits(v->z));
    if (size > 0)
        dest[0] = 0;
    return dest;
}

static int error_calls;
void DebugError(const char *file, int line, const char *msg)
{
    logv(K_ERROR, line, (long long)strlen(file), (long long)strlen(msg), 0, 0, 0, 0, 0, msg);
    if (++error_calls >= 3)
        ExitThread(0);
}
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}

// ---- The C++ reference: living_entity_create's source, cut from living_entity.cpp ------------------------------------
#define LIVING_ENTITY_CPP "D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp"
#include "create_extract.inc"

// The pure parts, as living_entity_create's lines (for the direct tests of first_free / pick_name).
static int cpp_first_free()
{
    int i;
    for (i = 0; i < MAX_LIVING_ENTITIES; i++)
        if (living_entity_pool[i].type == 0)
            break;
    return i;
}
static int cpp_pick_name(const char *info_name, const Character *skip, char *out)
{
    int count = 1;
    for (;;) {
        bool dup = false;
        sprintf(out, "%s#%d", info_name, count);
        for (Character *o = living_list.live_next; o != &living_list; o = o->live_next)
            if (o != skip && _stricmp(o->name, out) == 0) {
                dup = true;
                break;
            }
        if (!dup)
            return count;
        count++;
    }
}
static void cpp_audit(long long *out)
{
    long long used = 0;
    for (int i = 0; i < MAX_LIVING_ENTITIES; i++)
        if (living_entity_pool[i].type != 0)
            used++;
    out[0] = used;
    long long capped = 0;
    Character *heads[2] = { &living_list, &living_list_inactive };
    for (int h = 0; h < 2; h++) {
        long long len = 0, in_pool = 0, sum = 0;
        int steps = 0;
        for (Character *o = heads[h]->live_next; o != heads[h] && o != NULL; o = o->live_next) {
            if (steps == 1000) {
                capped = 1;
                break;
            }
            steps++;
            len++;
            if (o >= &living_entity_pool[0] && o < &living_entity_pool[MAX_LIVING_ENTITIES]) {
                in_pool++;
                sum += (o - &living_entity_pool[0]) + 1;
            }
        }
        out[1 + h * 3] = len;
        out[2 + h * 3] = in_pool;
        out[3 + h * 3] = sum;
    }
    out[7] = capped;
}

// ---- The state ---------------------------------------------------------------------------------------------------------------
struct state {
    unsigned char pool[sizeof(Character) * MAX_LIVING_ENTITIES];
    unsigned char ll[sizeof(Character)], lli[sizeof(Character)];
    unsigned char ex[4][sizeof(Character)];
};
static state saved, after_cpp;
static void save(state *s)
{
    memcpy(s->pool, &living_entity_pool[0], sizeof s->pool);
    memcpy(s->ll, &living_list, sizeof s->ll);
    memcpy(s->lli, &living_list_inactive, sizeof s->lli);
    memcpy(s->ex, extra_mem, sizeof s->ex);
}
static void load(const state *s)
{
    memcpy(&living_entity_pool[0], s->pool, sizeof s->pool);
    memcpy(&living_list, s->ll, sizeof s->ll);
    memcpy(&living_list_inactive, s->lli, sizeof s->lli);
    memcpy(extra_mem, s->ex, sizeof s->ex);
}

static unsigned long long rng;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 11);
}

static const char *const used_names[] = { "Goblin#1", "GOBLIN#2", "goblin#3", "Orc#1", "Orc#2", "Ab#1", "Ab#3", "Zz#1", "", "Goblin" };

static void make_case()
{
    memset(&living_entity_pool[0], 0, sizeof(Character) * MAX_LIVING_ENTITIES);
    memset(&living_list, 0, sizeof(Character));
    memset(&living_list_inactive, 0, sizeof(Character));
    memset(extra_mem, 0, sizeof extra_mem);
    living_list.live_next = living_list.live_prev = &living_list;
    living_list_inactive.live_next = living_list_inactive.live_prev = &living_list_inactive;
    int mode = rnd() % 20;   // 0: full pool; 1: empty; else a random fill
    int free_pct = mode == 0 ? 0 : mode == 1 ? 100 : (int)(rnd() % 101);
    if (mode == 2)
        free_pct = 1;
    for (int i = 0; i < MAX_LIVING_ENTITIES; i++) {
        Character *c = &living_entity_pool[i];
        bool used = (int)(rnd() % 100) >= free_pct;
        c->type = used ? (int)(1 + rnd() % 9) : 0;
        strcpy(c->name, used_names[rnd() % 10]);
        c->layer = (int)(rnd() % 4);
        c->ground_face = (short)(rnd() % 7) - 1;
        c->ai.flags = rnd();
        Character *head = rnd() % 3 ? &living_list : &living_list_inactive;   // once: the macro names its head four times
        if (used && rnd() % 4 != 0)
            live_list_append(head, c);
    }
    for (int i = 0; i < 4; i++) {
        strcpy(extra(i)->name, used_names[rnd() % 10]);
        extra(i)->type = 7;
        if (rnd() % 2)
            live_list_append(&living_list, extra(i));
    }
    for (int i = 0; i < 6; i++) {
        info(i)->name = info_names[i];
        info(i)->size = (int)(rnd() % 4);
    }
}

// One side's call, on a worker thread (always: a mutant may reach the endless error loop where the C++ does not),
// which the DebugError mock ends.
struct call_args {
    bool rust;
    int type, info_index;
    const vector3 *pos;
    const matrix *orient;
    bool a;
    int layer, level;
    bool placed;
    Character *result;
};
static DWORD WINAPI side_thread(void *p)
{
    call_args *c = (call_args *)p;
    c->result = c->rust ? living_entity_create(c->type, c->info_index, c->pos, c->orient, c->a, c->layer, c->level, 0, c->placed)
                        : cpp_living_entity_create(c->type, c->info_index, c->pos, c->orient, c->a, c->layer, c->level, 0, c->placed);
    return 0;
}
static void run_side(call_args *c)
{
    HANDLE h = CreateThread(NULL, 1 << 20, side_thread, c, 0, NULL);
    WaitForSingleObject(h, INFINITE);
    CloseHandle(h);
}

static int fails;
static void fail(int k, const char *what)
{
    if (++fails <= 20)
        printf("case %d: %s\n", k, what);
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 100000;
    rng = 0x9e3779b97f4a7c15ull ^ (unsigned long long)(argc > 2 ? atoll(argv[2]) : 1) * 0x2545f4914f6cdd1dull;
    for (int i = 0; i < 6; i++)
        memset(info_mem[i], 0, sizeof info_mem[i]);

    // The glue's first frame: its runtime layout check and first audit (printed through exp_log).
    make_case();
    rust_characters_frame();

    static entry log_cpp[64];
    int n_cpp;
    unsigned long long compared = 0, full_cases = 0, placed_cases = 0, tostring_calls = 0, long_names = 0;
    for (int k = 0; k < cases; k++) {
        make_case();
        int type = (int)(rnd() % 9);
        int info_index = (int)(rnd() % 6);
        vector3 posv(0.0f, 0.0f, 0.0f);
        posv.x = (float)(int)(rnd() % 1000) * 0.25f;
        const vector3 *pos = &posv;
        const matrix *orient = (const matrix *)(size_t)(0x1000 + rnd() % 100);
        bool a = rnd() & 1;
        int layer = (int)(rnd() % 5) - 1;
        int level = (int)(rnd() % 30);
        bool placed = rnd() % 4 == 0;
        case_type_after_init = rnd() % 3 == 0 ? (int)(rnd() % 9) : -1;
        unsigned long long mseed = rng | 1;

        // The pure functions on the case's state.
        {
            int r = rs_characters_first_free(), c = cpp_first_free();
            if (r != c)
                fail(k, "first_free");
            if (c == MAX_LIVING_ENTITIES)
                full_cases++;
            char rn[256], cn[256];
            const Character *skip = rnd() % 2 ? &living_entity_pool[rnd() % MAX_LIVING_ENTITIES] : NULL;
            int rk = rs_characters_pick_name(info_names[info_index], skip, rn, (int)sizeof rn);
            int ck = cpp_pick_name(info_names[info_index], skip, cn);
            if (rk != ck || strcmp(rn, cn) != 0)
                fail(k, "pick_name");
            if (strlen(cn) > 63)
                long_names++;
            long long ra[8], ca[8];
            rs_characters_audit(ra);
            cpp_audit(ca);
            if (memcmp(ra, ca, sizeof ra) != 0)
                fail(k, "audit");
        }

        save(&saved);
        // C++.
        log_n = 0;
        error_calls = 0;
        mock_seed = mseed;
        call_args ca = { false, type, info_index, pos, orient, a, layer, level, placed, NULL };
        run_side(&ca);
        Character *rc_cpp = ca.result;
        n_cpp = log_n;
        memcpy(log_cpp, log_buf, sizeof log_buf);
        save(&after_cpp);
        // Rust (through the glue's public name).
        load(&saved);
        log_n = 0;
        error_calls = 0;
        mock_seed = mseed;
        ca.rust = true;
        ca.result = NULL;
        run_side(&ca);
        Character *rc_rs = ca.result;
        compared++;
        if (placed)
            placed_cases++;
        for (int i = 0; i < log_n; i++)
            if (log_buf[i].kind == K_TOSTRING)
                tostring_calls++;
        if (rc_cpp != rc_rs)
            fail(k, "returned record");
        if (n_cpp != log_n || memcmp(log_cpp, log_buf, sizeof(entry) * (size_t)log_n) != 0) {
            char t[200];
            int i = 0;
            while (i < n_cpp && i < log_n && memcmp(&log_cpp[i], &log_buf[i], sizeof(entry)) == 0)
                i++;
            snprintf(t, sizeof t, "call log (C++ %d calls, Rust %d; first difference at %d: kind %d / %d)", n_cpp, log_n, i,
                     i < n_cpp ? log_cpp[i].kind : 0, i < log_n ? log_buf[i].kind : 0);
            fail(k, t);
        }
        state *now = (state *)malloc(sizeof(state));
        save(now);
        if (memcmp(now, &after_cpp, sizeof(state)) != 0) {
            const unsigned char *x = (const unsigned char *)now, *y = (const unsigned char *)&after_cpp;
            size_t i = 0;
            while (x[i] == y[i])
                i++;
            char t[120];
            snprintf(t, sizeof t, "end state (first byte %zu: record %zu +%zu)", i, i / sizeof(Character), i % sizeof(Character));
            fail(k, t);
        }
        free(now);
    }
    printf("characters difftest: %llu cases compared (%llu with a full pool, %llu placed, %llu position texts, %llu names over 63), %d differences\n",
           compared, full_cases, placed_cases, tostring_calls, long_names, fails);
    return fails ? 1 : 0;
}
