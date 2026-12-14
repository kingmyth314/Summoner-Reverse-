// The character_instance module's differential test (Rust port round 3, 2026-12-14; src/rust/notes/character_instance.md).
// Built by tools/rust-character_instance-difftest.mjs with the 64-bit build's clang flags: the unit
// (vsdk/character_instance.cpp with RUST_CHARACTER_INSTANCE, so its bodies are the cpp_* reference members), the glue in
// check mode (modern/rust_character_instance.cpp with RUST_CHARACTER_INSTANCE_CHECK), the real matrix, vector,
// quaternion, floatmath and anim_track units the shims reach, and the module's Rust alone (difftest_root.rs). No game
// files.
//
//   rust-character_instance-difftest.exe [rounds (300)] [seed (1)]
//
// Random characters (skeletons with key tracks, bone weights, fades and triggers; meshes with bone trees, tag bones and
// bind matrices) are built in memory below 4 GB (the PTR32 fields of the file formats need that). Each round makes
// instances of them and drives them through random call sequences of every public function of the unit: the check-mode
// glue compares each outermost call (the Rust on the real state, the state written back, the C++, then results and the
// whole state: the instance, times, weights, bone cache, skinning matrices, out-parameters). The check build's
// trace-only functions (alloc_buffers, free_buffers, page_in_textures, report_memory, ca_system_init / _close) are
// compared here directly: the Rust export and the C++ reference body on two copies, their effects (buffers, the logs of
// the stand-ins below) compared. One row per function: "<name> <N> cases <D> differences". Exit code 0 only when there is
// no difference.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <stddef.h>
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/os/console.h"
#include "engine/rust/character_instance_rust.h"
#include "experimental/experimental.h"
#define RG_CPP_REF(Ref, p) static_cast<Ref *>(p)   // as engine/rust/rust_glue.h

// ---- Stand-ins: what the linked units need, and logs of the trace-only functions' effects --------------------------

static char effect_log[1 << 16];
static int effect_len;
static void logf_(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(effect_log + effect_len, sizeof effect_log - effect_len, fmt, ap);
    va_end(ap);
    if (k > 0 && effect_len + k < (int)sizeof effect_log)
        effect_len += k;
}
static int exp_log_lines;
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    if (exp_log_lines++ < 40) {
        vprintf(fmt, ap);
        printf("\n");
    }
    va_end(ap);
}
int exp_ini_int(const char *, const char *, int def) { return def; }
char string_buffer[1024];
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
void process_command(int) {}
void print_to_console(const char *, int) {}
console_command::console_command(const char *, const char *, void (*)()) {}
void DebugError(const char *file, int line, const char *msg)
{
    printf("DebugError %s:%d %s\n", file, line, msg);
    exit(3);
}
void gr_page_in(int bm, int flags) { logf_("page_in %d %d;", bm, flags); }
bool progress_update(int flags)
{
    logf_("progress %d;", flags);
    return false;
}
int mem_report_verbose_standin;
void mem_report_indent() { logf_("indent;"); }
void mem_report_unindent() { logf_("unindent;"); }
int mem_report_is_verbose() { return mem_report_verbose_standin; }
void mem_report_line(const char *label, const char *fmt, ...)
{
    char buf[200];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    logf_("line [%s] [%s];", label, buf);
}
void ca_init(int pool_size) { logf_("ca_init %d;", pool_size); }
void ca_close() { logf_("ca_close;"); }
void ca_init_globals_2ee4598() { logf_("ca_init_globals;"); }
void ca_close_globals_544a40() { logf_("ca_close_globals;"); }
// skeleton.cpp's body (0x543fc0), copied: the test does not link skeleton.cpp (file reading).
vector3 skeleton::get_root_velocity()
{
    float t = (float)(end - start) * (1.0f / 160.0f);
    vector3 v = root_disp * (1.0f / (t * (1.0f / 30.0f)));
    return v;
}
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

// ---- Random numbers -------------------------------------------------------------------------------------------------

static uint64_t rng_state = 1;
static uint32_t rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)(rng_state >> 11);
}
static int ri(int lo, int hi) { return lo + (int)(rnd() % (uint32_t)(hi - lo + 1)); }
static float uni(float lo, float hi) { return lo + (hi - lo) * ((float)(rnd() & 0xffffff) / 16777216.0f); }
static bool chance(int pct) { return (int)(rnd() % 100) < pct; }

// ---- Memory below 4 GB for the PTR32 records -------------------------------------------------------------------------

static unsigned char *low_base, *low_cur, *low_end;
static void low_init()
{
    for (uintptr_t a = 0x10000000; a < 0xe0000000 && !low_base; a += 0x01000000)
        low_base = (unsigned char *)VirtualAlloc((void *)a, 64 << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low_base) {
        printf("no memory below 4 GB\n");
        exit(2);
    }
    low_cur = low_base;
    low_end = low_base + (64 << 20);
}
static void low_reset() { low_cur = low_base; }
static void *low_alloc(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (low_cur + n > low_end) {
        printf("low memory full\n");
        exit(2);
    }
    void *p = low_cur;
    low_cur += n;
    memset(p, 0, n);
    return p;
}

// ---- Random characters ------------------------------------------------------------------------------------------------

static const char *const trigger_names[] = { "left-foot", "right-foot", "hit", "fire", "sound" };
static char *low_string(const char *s)
{
    char *p = (char *)low_alloc(strlen(s) + 1);
    strcpy(p, s);
    return p;
}

static void random_matrix43(matrix43 *m, float spread)
{
    for (int r = 0; r < 4; r++)
        for (int c = 0; c < 3; c++)
            m->m[r][c] = r < 3 ? (r == c ? uni(0.5f, 1.5f) : uni(-0.5f, 0.5f)) : uni(-spread, spread);
    if (chance(3))
        m->m[0][0] = 0.0f;
}
static void random_cquat(cquat *q)
{
    float x = uni(-1, 1), y = uni(-1, 1), z = uni(-1, 1), w = uni(-1, 1);
    float l = sqrtf(x * x + y * y + z * z + w * w);
    if (l < 1e-3f)
        w = l = 1.0f;
    q->x = (short)(x / l * 16383);
    q->y = (short)(y / l * 16383);
    q->z = (short)(z / l * 16383);
    q->w = (short)(w / l * 16383);
}

static skeleton *random_skeleton(int num_bones)
{
    skeleton *s = (skeleton *)low_alloc(sizeof(skeleton));
    s->is_state = chance(55);
    s->root_rotation = chance(30);
    s->start = chance(50) ? 0 : ri(0, 2000);
    int len = chance(15) ? ri(0, 1439) : ri(1440, 24000);
    if (chance(3))
        len = 0;
    s->end = s->start + len;
    s->root_disp = vector3(uni(-200, 200), uni(-20, 20), uni(-200, 200));
    s->num_bones = num_bones;
    s->bone_weights = (ubyte *)low_alloc(num_bones + 4);
    for (int b = 0; b < num_bones; b++)
        s->bone_weights[b] = chance(20) ? 0 : (ubyte)ri(1, 10);
    s->fade_in = chance(20) ? 0 : ri(1, 2400);
    s->fade_out = chance(20) ? 0 : ri(1, 2400);
    s->tracks = (anim_track *)low_alloc(sizeof(anim_track) * num_bones);
    for (int b = 0; b < num_bones; b++) {
        anim_track *t = &s->tracks[b];
        int nr = chance(10) ? 0 : ri(1, 4), np = chance(15) ? 0 : ri(1, 4);
        t->num_rot_keys = (ushort)nr;
        t->num_pos_keys = (ushort)np;
        // One key past the end: get_rotation reads key 1 of a one-key track (see the anim_track unit).
        t->rot_keys = (anim_rot_key *)low_alloc(sizeof(anim_rot_key) * (nr + 1));
        t->pos_keys = (anim_pos_key *)low_alloc(sizeof(anim_pos_key) * (np + 1));
        int time = s->start;
        for (int k = 0; k <= nr; k++) {
            t->rot_keys[k].time = time;
            time += ri(1, len / 3 + 2);
            random_cquat(&t->rot_keys[k].q);
            t->rot_keys[k].ease_in = (signed char)ri(-20, 120);
            t->rot_keys[k].ease_out = (signed char)ri(-20, 120);
        }
        time = s->start;
        for (int k = 0; k <= np; k++) {
            t->pos_keys[k].time = time;
            time += ri(1, len / 3 + 2);
            t->pos_keys[k].pos = vector3(uni(-50, 50), uni(-50, 50), uni(-50, 50));
            t->pos_keys[k].in = vector3(uni(-5, 5), uni(-5, 5), uni(-5, 5));
            t->pos_keys[k].out = vector3(uni(-5, 5), uni(-5, 5), uni(-5, 5));
        }
    }
    for (int k = 0; k < 5; k++) {
        if (chance(60)) {
            s->triggers[k].name = low_string(trigger_names[ri(0, 4)]);
            s->triggers[k].time = s->start + ri(-100, len + 100);
        }
    }
    return s;
}

static ca_character *random_character()
{
    ca_character *ch = (ca_character *)calloc(1, sizeof(ca_character));
    snprintf(ch->name, sizeof ch->name, "test%u", rnd() % 1000);
    vim *v = (vim *)low_alloc(sizeof(vim));
    int nb = ri(1, 24);
    v->skin.num_bones = nb;
    v->skin.bones = (ca_bone *)low_alloc(sizeof(ca_bone) * (nb + 2));
    for (int b = 0; b < nb + 2; b++) {
        ca_bone *bn = &v->skin.bones[b];
        bn->parent = b == 0 ? -1 : (chance(5) ? -1 : ri(0, b - 1));
        random_matrix43(&bn->bind, 20.0f);
        bn->tag_offset = vector3(uni(-10, 10), uni(-10, 10), uni(-10, 10));
        bn->tag_value = ri(-5, 100);
        bn->base_pos = vector3(uni(-10, 10), uni(-10, 10), uni(-10, 10));
    }
    v->skin.num_ext = ri(0, 3);
    v->skin.ext = (ca_bone_ext *)low_alloc(sizeof(ca_bone_ext) * (v->skin.num_ext + 1));
    for (int e = 0; e < v->skin.num_ext; e++) {
        random_matrix43(&v->skin.ext[e].m, 5.0f);
        // an earlier tag bone, now and then one past the last (printed, identity); never itself (no loop)
        v->skin.ext[e].parent = chance(8) ? (e > 0 && chance(90) ? nb + ri(0, e - 1) : nb + v->skin.num_ext) : ri(-1, nb - 1);
    }
    v->skin.root_bone = chance(80) ? 0 : ri(0, nb - 1);
    v->center = vector3(uni(-5, 5), uni(-5, 5), uni(-5, 5));
    v->radius = uni(0, 50);
    v->num_textures = ri(0, 6);
    for (int i = 0; i < 6; i++)
        v->textures[i] = ri(-1, 500);
    ca_mesh *m = (ca_mesh *)calloc(1, sizeof(ca_mesh));
    m->vim = v;
    m->skin = &v->skin;
    ch->mesh = m;
    ch->num_anims = ri(1, 12);
    for (int a = 0; a < ch->num_anims; a++)
        ch->skeletons[a] = random_skeleton(nb);
    return ch;
}
static void free_character(ca_character *ch)
{
    free(ch->mesh);
    free(ch);
}

// ---- The trace-only functions, compared directly ------------------------------------------------------------------------

static unsigned long long direct_cases[RS_CI_FN_COUNT], direct_diffs[RS_CI_FN_COUNT];
enum { D_FREE = 0, D_ALLOC = 1, D_RESET = 2, D_PAGE_IN = 38, D_REPORT = 44, D_INIT = 45, D_CLOSE = 46 };

static bool same_buffers(const character_instance *a, const character_instance *b)
{
    // The bytes (padding included: a copy constructor would not copy it), the four pointers left out.
    unsigned char x[sizeof(character_instance)], y[sizeof(character_instance)];
    memcpy(x, a, sizeof x);
    memcpy(y, b, sizeof y);
    memset(x + offsetof(character_instance, times), 0, 4 * sizeof(void *));
    memset(y + offsetof(character_instance, times), 0, 4 * sizeof(void *));
    if (memcmp(x, y, sizeof x)) {
        printf("    instance bytes differ\n");
        return false;
    }
    if (!a->times != !b->times || !a->weights != !b->weights || !a->bone_cache != !b->bone_cache
        || !a->skin_matrices != !b->skin_matrices) {
        printf("    buffer presence differs\n");
        return false;
    }
    int nb = a->character->mesh->skin->num_bones;
    if (a->times && memcmp(a->times, b->times, a->character->num_anims * sizeof(int)))
        return false;
    if (a->weights && memcmp(a->weights, b->weights, 100 * sizeof(float)))
        return false;
    if (a->bone_cache && memcmp(a->bone_cache, b->bone_cache, nb * sizeof(ci_bone_matrix)))
        return false;
    if (a->skin_matrices && memcmp(a->skin_matrices, b->skin_matrices, nb * sizeof(matrix43)))
        return false;
    return true;
}
static void direct_note(int f, bool same, const char *what)
{
    direct_cases[f]++;
    if (!same) {
        if (direct_diffs[f]++ < 5)
            printf("  %s differs (%s)\n", rust_character_instance_function_name(f), what);
    }
}

static void direct_round(ca_character *ch)
{
    // alloc_buffers on two blank instances (as the constructors leave them), then free_buffers.
    character_instance a, b;   // the default constructor: all zero
    a.character = b.character = ch;
    a.held_anim = b.held_anim = -1;
    rs_ci_alloc_buffers(&a);
    RG_CPP_REF(character_instance_ci_cpp, &b)->cpp_alloc_buffers();
    direct_note(D_ALLOC, same_buffers(&a, &b), "buffers");
    // reset_anims when it allocates (weights NULL), on fresh blanks
    character_instance c, d;
    c.character = d.character = ch;
    bool clear = chance(50);
    rs_ci_reset_anims(&c, clear);
    RG_CPP_REF(character_instance_ci_cpp, &d)->cpp_reset_anims(clear);
    direct_note(D_RESET, same_buffers(&c, &d), "allocating reset");
    rs_ci_free_buffers(&c, 1);
    RG_CPP_REF(character_instance_ci_cpp, &d)->cpp_free_buffers(1);
    direct_note(D_FREE, !memcmp(&c, &d, sizeof c) || same_buffers(&c, &d), "freed");
    rs_ci_free_buffers(&a, 1);
    RG_CPP_REF(character_instance_ci_cpp, &b)->cpp_free_buffers(1);
    direct_note(D_FREE, same_buffers(&a, &b), "freed");
    // page_in_textures, report_memory, ca_system_init / close: the stand-ins' logs.
    char first[sizeof effect_log];
    int first_len;
    effect_len = 0;
    rs_ci_page_in_textures(&a);
    memcpy(first, effect_log, first_len = effect_len);
    effect_len = 0;
    RG_CPP_REF(character_instance_ci_cpp, &b)->cpp_page_in_textures();
    direct_note(D_PAGE_IN, first_len == effect_len && !memcmp(first, effect_log, effect_len), "log");
    mem_report_verbose_standin = chance(50);
    effect_len = 0;
    int r1 = rs_ci_report_memory(&a);
    memcpy(first, effect_log, first_len = effect_len);
    effect_len = 0;
    int r2 = RG_CPP_REF(character_instance_ci_cpp, &b)->cpp_report_memory();
    direct_note(D_REPORT, r1 == r2 && first_len == effect_len && !memcmp(first, effect_log, effect_len), "log or result");
    int arg = ri(-1, 0x4000);
    effect_len = 0;
    rs_ci_ca_system_init(arg);
    rs_ci_ca_system_close();
    memcpy(first, effect_log, first_len = effect_len);
    effect_len = 0;
    cpp_ca_system_init(arg);
    direct_note(D_INIT, first_len > effect_len && !memcmp(first, effect_log, effect_len), "log");
    int init_len = effect_len;
    cpp_ca_system_close();
    direct_note(D_CLOSE, first_len == effect_len && !memcmp(first + init_len, effect_log + init_len, effect_len - init_len), "log");
    effect_len = 0;
}

// ---- The random call sequences (through the check-mode glue) -------------------------------------------------------------

static bool trace_ops;   // CI_DT_TRACE=1: each call to stderr (to find a call that does not return)
static int anim_of(ca_character *ch) { return ri(0, ch->num_anims - 1); }
static float weight_value()
{
    int k = ri(0, 9);
    if (k == 0) return 0.0f;
    if (k == 1) return 1.0f;
    // No negative weights: with state weights of both signs the sum can be tiny and nonzero, the phase step huge, and
    // increment_tick's wrap loop (phase -= 1 while phase >= 1) never ends at a phase of 2^24 or more, on both sides
    // (the original's loop; the game sets no negative weight, Inferred).
    if (k == 2) return uni(0.0f, 1e-3f);
    return uni(0.0f, 1.5f);
}

static void random_calls(character_instance *ci, ca_character *ch, int steps)
{
    int nb = ch->mesh->skin->num_bones, ne = ch->mesh->skin->num_ext;
    for (int s = 0; s < steps; s++) {
        int op = ri(0, 44);
        if (trace_ops)
            fprintf(stderr, "step %d op %d\n", s, op);
        switch (op) {
        case 0: case 1: case 2: case 3: case 4: {
            float ft = chance(80) ? uni(0.0f, 0.08f) : uni(0.0f, 1.0f);
            if (chance(2)) ft = 0.0f;
            High_lod = chance(10);
            ci_root_to_position = chance(30);
            ci->process(ft, chance(15), ri(0, 2));
            break;
        }
        case 5: case 6: ci->start_anim(anim_of(ch), weight_value(), chance(25), chance(70) ? 1.0f : uni(0.2f, 3.0f)); break;
        case 7: case 8: ci->set_state_weight(anim_of(ch), weight_value()); break;
        case 9: ci->stop_anim(anim_of(ch)); break;
        case 10: ci->rewind_anim(anim_of(ch)); break;
        case 11: ci->clear_state_anims(); break;
        case 12: ci->clear_action_anims(); break;
        case 13: ci->reset_anims(chance(50)); break;
        case 14: ci->set_anim_speed(anim_of(ch), uni(0.1f, 3.0f)); break;
        case 15: {
            // The game calls it only inside increment_tick, which clamps the time to the anim's range before the next
            // bone build; a time past the end with fade_out 0 gives a weight of -inf and quaternion_slerp's wrap loop
            // (while t < 0, t += 1) never ends, on both sides. So the test clamps after its direct call, as the game.
            int a = anim_of(ch);
            ci->advance_anim_time(a, ri(-200, 2000));
            skeleton *sk = ch->skeletons[a];
            if (ci->times[a] > sk->end) ci->times[a] = sk->end;
            if (ci->times[a] < sk->start) ci->times[a] = sk->start;
            break;
        }
        case 16: ci->increment_tick(chance(90) ? ri(0, 800) : ri(-500, 20000)); break;
        case 17: ci->setup_matrices(); break;
        case 18: case 19: ci->setup_matrices_b(); break;
        case 20: {
            ubyte anims[8];
            int n = character_instance::get_active_anims(ci, anims);
            int bone = chance(85) ? ri(0, nb - 1) : ri(-2, nb + ne + (chance(10) ? 2 : 0));
            if (bone >= nb + ne && !chance(5))
                bone = nb - 1;   // the out-of-range tag bone prints a line: rarely
            matrix43 m = ci->build_bone_matrices(bone, n, anims);
            (void)m;
            break;
        }
        case 21: { matrix43 m = ci->compute_bone_matrix(ri(-1, nb + ne - 1)); (void)m; break; }
        case 22: { vector3 p; matrix o; ci->get_bone_transform(&p, &o, ri(0, nb + ne - 1)); break; }
        case 23: {
            matrix io(vector3(uni(-1, 1), uni(-1, 1), uni(-1, 1)), vector3(uni(-1, 1), uni(-1, 1), uni(-1, 1)),
                      vector3(uni(-1, 1), uni(-1, 1), uni(-1, 1)));
            vector3 ip(uni(-100, 100), uni(-100, 100), uni(-100, 100)), op_;
            matrix oo;
            ci->get_bone_world_transform(ri(0, nb + ne - 1), &io, &ip, &oo, &op_);
            break;
        }
        case 24: case 25: { vector3 p; int v; ci->get_tag_pos(&p, &v, ri(0, nb + 1)); break; }
        case 26: { vector3 c; float r; ci->get_bounding_sphere(&c, &r); break; }
        case 27: { vector3 p; matrix43 m; ci->get_bone_bind_inverse(0, 0, &p, &m, ri(0, nb - 1)); break; }
        case 28: ci->get_root_velocity(); break;
        case 29: { vector3 d = ci->get_motion_delta(chance(90) ? uni(0, 0.1f) : uni(-1, 10)); (void)d; break; }
        case 30: { vector3 d = ci->get_root_offset(0.0f); (void)d; break; }
        case 31: { vector3 d = ci->sum_root_velocity(); (void)d; break; }
        case 32: { quaternion q = ci->take_turn_delta(0.0f); (void)q; break; }
        case 33: { float v = uni(-0.5f, 1.5f); ci->get_set_time(&v, chance(30)); break; }
        case 34: ci->get_anim_time_left(anim_of(ch)); ci->get_anim_elapsed(anim_of(ch)); break;
        case 35: ci->get_anim_length(anim_of(ch)); ci->get_anim_root_speed(anim_of(ch)); break;
        case 36: { vector3 v; ci->get_anim_root_velocity(anim_of(ch), &v); break; }
        case 37: case 38: ci->anim_trigger_hit(trigger_names[ri(0, 4)]); break;
        case 39: { vector3 p(uni(-5, 5), uni(-5, 5), uni(-5, 5)); ci->set_pos(&p); break; }
        case 40: ci->set_tint((ubyte)rnd(), (ubyte)rnd(), (ubyte)rnd()); ci->ca_noop_1arg(uni(0, 1)); ci->ca_noop_2arg(ri(0, 9), ri(0, 9)); break;
        case 41: { matrix43 m; random_matrix43(&m, 1); ci->ca_stub_ret30_51b380(m); ca_system_init_stub(); ca_system_close_stub(); break; }
        case 42: imax((int)rnd() - 0x7fffffff, (int)rnd() - 0x7fffffff); imax(ri(-3, 3), ri(-3, 3)); break;
        case 43: {
            skeleton *sk = ch->skeletons[anim_of(ch)];
            skeleton_get_bone_blend_weight(sk, ri(0, nb - 1), ri(sk->start - 100, sk->end + 100));
            break;
        }
        case 44: {
            quaternion rots[6];
            vector3 pos[6];
            float w[6];
            for (int i = 0; i < 6; i++) {
                cquat c;
                random_cquat(&c);
                rots[i].unpack_short4(c);
                pos[i] = vector3(uni(-5, 5), uni(-5, 5), uni(-5, 5));
                w[i] = chance(20) ? 0.0f : uni(0, 1);
            }
            matrix43 out;
            ci->blend_bone_keys(&out, rots, pos, w, ri(0, 6));
            break;
        }
        }
    }
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 300;
    rng_state = argc > 2 ? strtoull(argv[2], NULL, 10) * 0x9e3779b97f4a7c15ull + 1 : 1;
    low_init();
    trace_ops = getenv("CI_DT_TRACE") != NULL;
    for (int r = 0; r < rounds; r++) {
        low_reset();
        ca_character *ch = random_character();
        direct_round(ch);
        for (int i = 0; i < 3; i++) {
            character_instance *ci = new character_instance(ch);
            random_calls(ci, ch, ri(50, 400));
            delete ci;
        }
        free_character(ch);
    }
    unsigned long long total = 0;
    for (int f = 0; f < RS_CI_FN_COUNT; f++) {
        unsigned long long rs, cpp, checks, diffs;
        rust_character_instance_function_counts(f, &rs, &cpp, &checks, &diffs);
        checks += direct_cases[f];
        diffs += direct_diffs[f];
        total += diffs;
        printf("%-32s %10llu cases %8llu differences (Rust calls %llu)\n", rust_character_instance_function_name(f), checks,
               diffs, rs);
    }
    unsigned long long e1, e2, e3, x;
    rust_character_instance_function_counts(RS_CI_FN_COUNT, &e1, &x, &x, &x);
    rust_character_instance_function_counts(RS_CI_FN_COUNT + 1, &e2, &x, &x, &x);
    rust_character_instance_function_counts(RS_CI_FN_COUNT + 2, &e3, &x, &x, &x);
    printf("events (Rust): blend index outside the array %llu, bone set from the never-written quaternion %llu, "
           "anim index outside 0..num_anims %llu\n", e1, e2, e3);
    printf("total: %llu differences\n", total);
    return total ? 1 : 0;
}
