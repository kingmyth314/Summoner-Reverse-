/* The C half of tools/saveedit-compare.mjs: runs its case file with the C engine and model of src/saveeditor, which it only links.
 * The case lines and the answers are described in src/main.rs, which does the same with the Rust engine.
 *   driver.exe CASES TABLES.VPP [--verbose] */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "saveeditor_model.h"

#define START 0xcbf29ce484222325ull
static int verbose;
static uint64_t fnv(uint64_t h, const void *d, size_t n)
{
    const unsigned char *p = d;
    while (n--) h = (h ^ *p++) * 0x100000001b3ull;
    return h;
}

typedef struct { char *s; size_t n, cap; } sbuf;
static void put(sbuf *b, const char *fmt, ...)
{
    va_list ap;
    int n;
    for (;;) {
        va_start(ap, fmt);
        n = vsnprintf(b->s ? b->s + b->n : NULL, b->cap - b->n, fmt, ap);
        va_end(ap);
        if (b->n + (size_t)n < b->cap) { b->n += (size_t)n; return; }
        b->cap = (b->cap + (size_t)n) * 2 + 64;
        b->s = realloc(b->s, b->cap);
    }
}
static void puthex(sbuf *b, const char *s) { put(b, "%s", ""); for (; *s; s++) put(b, "%02x", (unsigned char)*s); }
static void digest(const char *s, size_t n)
{
    size_t i;
    if (verbose) for (i = 0; i < n; i++) printf("%02x", (unsigned char)s[i]);
    else printf("%016llx:%lu", (unsigned long long)fnv(START, s, n), (unsigned long)n);
}
static void no(const char *why) { printf("no\t"); for (; *why; why++) printf("%02x", (unsigned char)*why); }
static char *unhex(const char *s)
{
    size_t n = strlen(s) / 2, i;
    char *o = malloc(n + 1);
    for (i = 0; i < n; i++) { char t[3] = {s[i * 2], s[i * 2 + 1], 0}; o[i] = (char)strtol(t, NULL, 16); }
    o[n] = 0;
    return o;
}
static wchar_t *wide(const char *s) { static wchar_t w[1024]; MultiByteToWideChar(CP_ACP, 0, s, -1, w, 1024); return w; }

static void yes(const se_save *base, const se_save *new, const char *log)
{
    size_t i, k, n = 0;
    uint64_t h = START;
    for (i = 0; i < base->size; i += 64) {
        size_t len = base->size - i < 64 ? base->size - i : 64;
        if (!memcmp(base->data + i, new->data + i, len)) continue;
        for (k = i; k < i + len; k++) if (base->data[k] != new->data[k]) { uint32_t at = (uint32_t)k; n++; h = fnv(h, &at, 4); h = fnv(h, new->data + k, 1); }
    }
    printf("ok\t%lu\t%016llx\t", (unsigned long)n, (unsigned long long)h);
    digest(log, strlen(log));
}

static void dump_tables(const se_tables *t)
{
    sbuf b = {0};
    int i, k;
    for (i = 0; i < t->nitems; i++) { put(&b, "item %08x ", t->items[i].hash); puthex(&b, t->items[i].name); put(&b, " %d\n", t->items[i].charges); }
    for (i = 0; i < SE_LEVEL_COUNT; i++) {
        const se_level_def *l = &t->levels[i];
        put(&b, "level %s %d %d %.0f\n", l->name, l->nints, l->nfloats, l->layers);
        for (k = 0; k < l->nflags; k++) { put(&b, "flag %08x ", se_name_hash(l->flags[k])); puthex(&b, l->flags[k]); put(&b, "\n"); }
    }
    for (i = 0; i < t->nquests; i++) {
        const se_quest *q = &t->quests[i];
        put(&b, "quest "); puthex(&b, q->name);
        put(&b, " %d %08x\n", q->main, q->invalidate ? se_name_hash(q->invalidate) : 0);
    }
    for (i = 0; i < t->nwarnings; i++) { put(&b, "warning "); puthex(&b, t->warnings[i]); put(&b, "\n"); }
    put(&b, "missing %d\n", t->nmissing);
    digest(b.s, b.n);
    free(b.s);
}

static void dump_document(const sem_doc *d)
{
    sbuf b = {0};
    int i, k;
    uint32_t time;
    memcpy(&time, &d->hdr.level_time, 4);
    put(&b, "header "); puthex(&b, d->hdr.level); put(&b, " "); puthex(&b, d->hdr.script); put(&b, " %08x\n", time);
    put(&b, "description "); puthex(&b, d->cur.desc); put(&b, "\ngold "); puthex(&b, d->cur.gold); put(&b, "\n");
    for (i = 0; i < d->nmembers; i++) {
        put(&b, "member "); puthex(&b, d->mi[i].label); put(&b, " %d %d", d->mi[i].record, d->mi[i].dead);
        for (k = 0; k < SEM_NFIELDS; k++) { put(&b, " "); puthex(&b, d->cur.m[i].field[k]); if (k == SEM_F_SKILLPOINTS && !d->mi[i].skillpoints_ok) put(&b, "!"); }
        for (k = 0; k < SE_SKILL_COUNT; k++) { char v[8]; sprintf(v, "%d", d->cur.m[i].skills[k]); put(&b, " "); puthex(&b, v); }
        put(&b, "\n");
    }
    for (i = 0; i < d->cur.ninv; i++) {
        char v[32];
        sprintf(v, "%lld", (long long)d->cur.inv[i].count);
        put(&b, "held %08x ", d->cur.inv[i].hash); puthex(&b, v); put(&b, " %d\n", sem_item_editable(d, d->cur.inv[i].hash));
    }
    if (!d->have_blocks) { put(&b, "no flags: "); puthex(&b, d->flags_why); put(&b, "\n"); }
    else for (i = 0; i < SE_LEVEL_COUNT; i++) {
        put(&b, "flags %d ", i);
        for (k = 0; k < sem_flag_count(d, i); k++) put(&b, "%c", sem_flag_editable(d, i, k) ? '0' + d->cur.flags[i][k] : 'x');
        put(&b, "\n");
    }
    digest(b.s, b.n);
    free(b.s);
}

static char err[1 << 16], logtext[1 << 20];

/* The edits of a document line; the texts for what the window checks itself are the window's (saveeditor_app.c). */
static const char *document(sem_doc *d, char **a, int n)
{
    int i;
    sem_revert(d);
    for (i = 0; i < n; i++) {
        char *p[5] = {0}, *q = a[i];
        int k = 0;
        long long v;
        while (k < 4) { p[k++] = q; q = strchr(q, ':'); if (!q) break; *q++ = 0; }
        if (!strcmp(p[0], "desc")) { char *s = unhex(p[1]); int r = sem_set_desc(d, s); free(s); if (r) return "--desc is longer than 255 characters"; }
        else if (!strcmp(p[0], "gold")) { char *s = unhex(p[1]); sem_set_gold(d, s); free(s); }
        else if (!strcmp(p[0], "stat")) { char *s = unhex(p[3]); int r = sem_set_field(d, atoi(p[1]), atoi(p[2]), s); free(s); if (r) return "This save does not have this field."; }
        else if (!strcmp(p[0], "skill")) {
            v = strtoll(p[3], NULL, 10);
            if (atoi(p[1]) >= d->nmembers) return "This save does not have this field.";
            if (v < 0 || v > 255 || sem_set_skill(d, atoi(p[1]), atoi(p[2]), (int)v)) return "A skill value is a whole number from 0 to 255.";
        } else if (!strcmp(p[0], "item") || !strcmp(p[0], "add")) {
            uint32_t h = strtoul(p[1], NULL, 16);
            v = strtoll(p[2], NULL, 10);
            if (p[0][0] == 'i' && (v < 0 || v > 0x7fffffff)) return "A count is a whole number from 0 to 2147483647.";
            if (p[0][0] == 'a' && (v < 1 || v > 0x7fffffff)) return "The number to add is a whole number from 1 to 2147483647.";
            if (!sem_item_editable(d, h)) { sprintf(err, "item 0x%08lx has no usable name in the tables, so its count cannot be changed", (unsigned long)h); return err; }
            if (p[0][0] == 'i' ? sem_inv_set(d, h, v) : sem_inv_add(d, h, v)) return "Cannot add that many (a count is at most 2147483647).";
        } else if (!strcmp(p[0], "flag")) {
            if (sem_set_flag(d, atoi(p[1]), atoi(p[2]), atoi(p[3]))) return "This save does not have this field.";
        } else { fprintf(stderr, "bad field %s\n", p[0]); exit(2); }
    }
    return NULL;
}

int main(int argc, char **argv)
{
    static char line[1 << 20];
    se_tables t;
    se_table_opts to = {0};
    FILE *f = fopen(argv[1], "rb");
    unsigned char *base = NULL, *data = NULL;
    size_t nbase = 0, ndata = 0;
    se_save save = {0};
    sem_doc doc;
    int have_doc = 0;
    verbose = argc > 3;
    if (!f) return 2;
    memset(&doc, 0, sizeof doc);
    to.tables_vpp = _wcsdup(wide(argv[2]));
    se_tables_load(&t, &to);
    setvbuf(stdout, NULL, _IOFBF, 1 << 16);
    while (fgets(line, sizeof line, f)) {
        static char *a[4096];
        int n = 0;
        char *p = line, op;
        line[strcspn(line, "\r\n")] = 0;
        while (n < 4096) { a[n++] = p; p = strchr(p, '\t'); if (!p) break; *p++ = 0; }
        op = a[0][0];
        if (op == 'T') dump_tables(&t);
        else if (op == 'S' || op == 'B') {
            if (op == 'S') {
                FILE *g = fopen(a[1], "rb");
                if (!g) return 2;
                free(base);
                base = malloc(1 << 20);
                nbase = fread(base, 1, 1 << 20, g);
                fclose(g);
            }
            free(data);
            data = malloc(nbase + 1);
            memcpy(data, base, nbase);
            ndata = nbase;
            if (op == 'B') {
                size_t len = strtoul(a[1], NULL, 10);
                if (len < ndata) ndata = len;
                for (p = a[2]; *p;) {
                    size_t at = strtoul(p, &p, 10);
                    int v = (int)strtol(p + 1, &p, 10);
                    if (at < ndata) data[at] = (unsigned char)v;
                    if (*p == ',') p++;
                }
            }
            se_free(&save);
            if (have_doc) sem_close(&doc);
            if (se_load_mem(&save, data, ndata, err, sizeof err)) no(err); else printf("ok");
            printf("\t");
            have_doc = !sem_open_mem(&doc, data, ndata, &t, err, sizeof err);
            if (have_doc) printf("ok"); else no(err);
        } else if (op == 'P') { if (have_doc) dump_document(&doc); else printf("no document"); }
        else if (!save.data || (op == 'D' && !have_doc)) printf("no save");
        else {
            se_save copy;
            const char *why = NULL;
            int rc = 0;
            se_load_mem(&copy, save.data, save.size, err, sizeof err);
            logtext[0] = 0;
            if (op == 'E') {
                static se_op ops[4096];
                int i;
                for (i = 2; i < n; i++) {
                    char *eq = strchr(a[i], '=');
                    *eq = 0;
                    ops[i - 2].kind = se_op_kind_from_name(a[i]);
                    ops[i - 2].value = unhex(eq + 1);
                }
                rc = se_apply(&copy, &t, ops, n - 2, logtext, sizeof logtext, err, sizeof err);
                for (i = 2; i < n; i++) free((char *)ops[i - 2].value);
            } else if (!(why = document(&doc, a + 2, n - 2))) {
                sem_ops o;
                rc = sem_build_ops(&doc, &o, err, sizeof err) < 0;
                if (!rc && !o.n) { why = "there are no changes to save"; }
                else if (!rc) rc = se_apply(&copy, &t, o.ops, o.n, logtext, sizeof logtext, err, sizeof err);
                if (!rc) sem_ops_free(&o);
            }
            if (why || rc) no(why ? why : err);
            else {
                if (strcmp(a[1], "-") && se_write_new(&copy, wide(a[1]), err, sizeof err)) { fprintf(stderr, "%s\n", err); return 2; }
                yes(&save, &copy, logtext);
            }
            se_free(&copy);
        }
        putchar('\n');
        if (op == 'B' || op == 'P') fflush(stdout); /* a crash on a damaged save must leave the answers before it */
    }
    fflush(stdout);
    return 0;
}
