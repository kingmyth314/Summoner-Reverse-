// The differential test of the Rust port's pilot `registry` (round 5, 2026-12-15; src/rust/notes/registry.md), built
// and run by tools/rust-registry-difftest.mjs. Not original code. No game files.
//
// The check build's arrangement out of the game: modern/registry.cpp compiled with RUST_REGISTRY_CHECK (its bodies
// cpp_modern_Reg*, its world calls through the recorder), the glue modern/rust_registry.cpp in check mode (the public
// modern_Reg* run the Rust dry, write the state back, run the C++ and compare: results, the fake key table, the cached
// size, the caller's out-values, and the two lists of world calls), and the Rust module. This file stands in for the
// host (modern_ini_* over a scratch ini, modern_log, modern_dir, modern_host) and drives random calls:
//   - the seven public functions, on random handles (the predefined keys, open fake handles, unused fake values),
//     paths (the marker in any case, anywhere, cut short, long enough to be truncated), names (the six config names in
//     any case, the ini's [Registry] keys, unknown, NULL, ""), buffers (NULL, short, exact, large) and set values
//     (every type, every size, no terminator); the host switched off now and then (every call to the real registry);
//     writes are made only where they cannot reach the real registry (a fake key, or an invalid handle);
//   - the pure pieces against the CRT: atoi, strtoul(16), sscanf("%2x"), DisplayClampScale, the _snprintf device.
// One run per ini variant (argv: cases, seed, variant, ini path), because the game size is read once.
//
// Output: one row per tested function, "  <name>  <N> calls  <D> differences", then the total line. Exit code 0 only
// if there was no difference.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "modern/modern.h"
#include "engine/rust/registry_rust.h"
#include "../../summonerfix/screensize.h"
#include <ctype.h>
// The rand accessor the shared snapshot links (the module draws no random numbers; repro.cpp is not linked).
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

extern "C" void registry_check_counts(int f, unsigned long long *checks, unsigned long long *diffs);

// ---- The host's stand-ins ----------------------------------------------------------------------------------------------

static char ini[MAX_PATH];
static bool host_on = true;
static int logs, shown;
bool modern_host() { return host_on; }
int modern_ini_int(const char *section, const char *key, int def) { return (int)GetPrivateProfileIntA(section, key, def, ini); }
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    GetPrivateProfileStringA(section, key, def, out, (DWORD)size, ini);
}
const char *modern_dir() { return "C:\\RegistryDifftest\\Folder With Spaces"; }
const char *modern_ini_path() { return ini; }
void modern_log(const char *fmt, ...) { logs++; }
void exp_log(const char *fmt, ...)
{
    char line[1200];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    if (strstr(line, "differs") && shown < 12) {
        shown++;
        fprintf(stderr, "%s\n", line);
    }
}

// ---- Random ------------------------------------------------------------------------------------------------------------

static unsigned long long rng;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 16);
}
static int pick(int n) { return (int)(rnd() % (unsigned)n); }

static const char *const config_names[] = {"Resolution Width", "Resolution Height", "Selected Video Card", "Video Card 0",
                                           "Soundcard", "InstallPath"};

// A random text of the characters a path or a name may hold.
static void rand_text(char *out, int len)
{
    static const char cs[] = "abcXYZ019 \\_.-\xc0\xe9";
    for (int i = 0; i < len; i++)
        out[i] = cs[pick(sizeof cs - 1)];
    out[len] = 0;
}

static char keys[24][300];   // the [Registry] keys of this run's ini
static int nkeys;

static const char *rand_name(char *buf)
{
    switch (pick(12)) {
    case 0: return NULL;
    case 1: return "";
    case 2: case 3: {
        strcpy(buf, config_names[pick(6)]);
        for (char *p = buf; *p; p++)
            if (pick(3) == 0)
                *p = (char)(rnd() & 1 ? toupper(*p) : tolower(*p));
        return buf;
    }
    case 4: case 5: case 6: case 7: {
        const char *k = keys[pick(nkeys)];
        const char *bs = strrchr(k, '\\');
        return pick(2) && bs ? bs + 1 : k;   // the last part (for a sub key) or the whole key (from the root)
    }
    case 8: rand_text(buf, pick(400)); return buf;
    default: rand_text(buf, 1 + pick(12)); return buf;
    }
}

static const char *rand_path(char *buf)
{
    static const char *const heads[] = {"Software\\Volition\\Summoner", "SOFTWARE\\VOLITION\\SUMMONER", "x\\Volition\\SummonerY",
                                        "volition\\summoner\\", "Volition\\Summone", "Software\\Volition", "",
                                        "Software\\Volition\\Summoner\\Version", "\xc0\\Volition\\Summoner"};
    if (pick(10) == 0)
        return NULL;
    const char *h = heads[pick(sizeof heads / sizeof *heads)];
    char tail[700];
    int t = pick(4);
    tail[0] = 0;
    if (t == 1)
        rand_text(tail, pick(20));
    else if (t == 2)
        rand_text(tail, 100 + pick(500));
    else if (t == 3) {
        const char *k = keys[pick(nkeys)];
        const char *bs = strrchr(k, '\\');
        if (bs)
            _snprintf(tail, sizeof tail, "%.*s", (int)(bs - k), k);
        tail[sizeof tail - 1] = 0;
    }
    _snprintf(buf, 1200, "%s%s%s", h, tail[0] && pick(3) ? "\\" : "", tail);
    buf[1199] = 0;
    return buf;
}

// ---- The handles --------------------------------------------------------------------------------------------------------

static HKEY open_keys[32];
static int nopen;
static void note_open(LONG r, HKEY h)
{
    UINT_PTR v = (UINT_PTR)h;
    if (r == ERROR_SUCCESS && v >= REGISTRY_FAKE_BASE && v < REGISTRY_FAKE_BASE + REGISTRY_MAX_FAKE && nopen < 32)
        open_keys[nopen++] = h;
    else if (r == ERROR_SUCCESS && h && v != 0xCDCDCDCD)
        RegCloseKey(h);   // a real key (the host was off): closed at once, not by the layer
}
static HKEY unused_fake()
{
    for (int i = 0; i < 64; i++) {
        unsigned s = (unsigned)pick(REGISTRY_MAX_FAKE);
        bool used = false;
        for (int j = 0; j < nopen; j++)
            used |= open_keys[j] == (HKEY)(UINT_PTR)(REGISTRY_FAKE_BASE + s);
        if (!used)
            return (HKEY)(UINT_PTR)(REGISTRY_FAKE_BASE + s);
    }
    return (HKEY)(UINT_PTR)(REGISTRY_FAKE_BASE + REGISTRY_MAX_FAKE + 3);
}
// A parent for open / query: a fake key mostly, HKCU (reads only), an unused fake value.
static HKEY rand_read_handle()
{
    int c = pick(10);
    if (c < 6 && nopen)
        return open_keys[pick(nopen)];
    if (c < 8)
        return HKEY_CURRENT_USER;
    return unused_fake();
}
// A handle for a write: an open fake key, or an invalid one (never a real key, so the real registry is not changed).
static HKEY rand_write_handle() { return nopen && pick(5) ? open_keys[pick(nopen)] : unused_fake(); }

// ---- Cases --------------------------------------------------------------------------------------------------------------

static unsigned long long calls[7];

static void one_case()
{
    char nb[1200], pb[1200];
    host_on = pick(25) != 0;
    int f = pick(100);
    if (getenv("REGISTRY_DIFFTEST_TRACE"))
        fprintf(stderr, " kind %d host %d open %d\n", f, host_on, nopen);
    if (f < 18) {   // open
        HKEY parent = pick(3) ? HKEY_CURRENT_USER : rand_read_handle();
        if (!host_on && parent == HKEY_CURRENT_USER && pick(2))
            parent = unused_fake();
        HKEY out = (HKEY)(UINT_PTR)0xCDCDCDCD;
        LONG r = modern_RegOpenKeyExA(parent, rand_path(pb), 0, KEY_QUERY_VALUE, pick(8) ? &out : &out);
        calls[0]++;
        note_open(r, out);
    } else if (f < 24) {   // create: the marker in the path, or a fake parent (else the real registry would get a key)
        HKEY parent = nopen && pick(2) ? open_keys[pick(nopen)] : HKEY_CURRENT_USER;
        const char *p = rand_path(pb);
        if (!host_on || (parent == HKEY_CURRENT_USER && (!p || !strstr(p, "olition\\") || !strstr(p, "ummoner")))) {
            parent = unused_fake();   // invalid: the real call fails
            if (!host_on)
                p = "SummonerRegistryDifftest\\none";
        }
        if (host_on && parent == HKEY_CURRENT_USER) {
            // Only paths the layer answers (the marker found as CharLowerA sees it).
            char low[1200];
            lstrcpynA(low, p, sizeof low);
            CharLowerA(low);
            if (!strstr(low, "volition\\summoner"))
                parent = unused_fake();
        }
        HKEY out = (HKEY)(UINT_PTR)0xCDCDCDCD;
        DWORD disp = 0xCDCDCDCD;
        LONG r = modern_RegCreateKeyExA(parent, p, 0, pick(2) ? (LPSTR) "" : NULL, 0, KEY_ALL_ACCESS, NULL, &out, pick(2) ? &disp : NULL);
        calls[1]++;
        note_open(r, out);
    } else if (f < 62) {   // query
        HKEY h = rand_read_handle();
        unsigned char buf[2400];
        memset(buf, pick(256), sizeof buf);
        DWORD type = rnd(), cb;
        int shape = pick(6);
        cb = shape == 0 ? 0 : shape == 1 ? (DWORD)pick(8) : shape == 2 ? (DWORD)pick(64) : shape == 5 ? 4 : (DWORD)pick(2400);
        LONG r = modern_RegQueryValueExA(h, rand_name(nb), NULL, pick(3) ? &type : NULL, pick(5) ? buf : NULL, pick(6) ? &cb : NULL);
        (void)r;
        calls[2]++;
    } else if (f < 76) {   // set
        HKEY h = rand_write_handle();
        static const DWORD types[] = {REG_DWORD, REG_SZ, REG_EXPAND_SZ, REG_BINARY, REG_MULTI_SZ, REG_NONE, 77};
        unsigned char data[2400];
        int len = pick(4) ? pick(40) : pick(2400);
        for (int i = 0; i < (int)sizeof data; i++)
            data[i] = pick(6) ? (unsigned char)('a' + pick(26)) : (unsigned char)rnd();
        if (pick(2))
            data[pick(len + 1)] = 0;
        data[sizeof data - 1] = 0;
        DWORD cb = pick(3) ? (DWORD)len : pick(2) ? (DWORD)len + 1 : pick(2) ? 0x80000001u : (DWORD)strlen((char *)data);
        bool null_data = pick(20) == 0;
        if (null_data)
            cb = 0;
        // A size past the buffer (0x80000001: the sz branch's negative precision) only on a fake key: the real
        // RegSetValueExA reads that much before it looks at the handle.

        bool fake_used = false;
        for (int j = 0; j < nopen; j++)
            fake_used |= open_keys[j] == h;
        if (cb >= sizeof data && (cb != 0x80000001u || !fake_used))
            cb = sizeof data - 1;

        LONG r = modern_RegSetValueExA(h, rand_name(nb), 0, types[pick(7)], null_data ? NULL : data, cb);
        (void)r;
        calls[3]++;
    } else if (f < 82) {   // delete value
        modern_RegDeleteValueA(rand_write_handle(), rand_name(nb));
        calls[4]++;
    } else if (f < 86) {   // delete key: the game's path (answered) or a key that does not exist
        HKEY parent = pick(2) || !nopen ? HKEY_CURRENT_USER : open_keys[pick(nopen)];
        const char *p = rand_path(pb);
        char low[1200];
        if (p) {
            lstrcpynA(low, p, sizeof low);
            CharLowerA(low);
        }
        if (!host_on || (parent == HKEY_CURRENT_USER && (!p || !strstr(low, "volition\\summoner"))))
            p = "SummonerRegistryDifftest\\does not exist";
        if (!host_on)
            parent = HKEY_CURRENT_USER;
        modern_RegDeleteKeyA(parent, p);
        calls[5]++;
    } else {   // close: an open fake key, or an invalid one
        HKEY h;
        if (nopen && pick(4)) {
            int i = pick(nopen);
            h = open_keys[i];
            open_keys[i] = open_keys[--nopen];
        } else
            h = unused_fake();
        modern_RegCloseKey(h);
        calls[6]++;
    }
}

// ---- The pure pieces against the CRT ------------------------------------------------------------------------------------

struct pure_row {
    const char *name;
    unsigned long long n, d;
};
static pure_row pure[5] = {{"atoi"}, {"strtoul16"}, {"scan_hex2"}, {"clamp_scale"}, {"cat3"}};

static void pure_diff(pure_row *r, const char *what)
{
    r->d++;
    if (r->d <= 5)
        fprintf(stderr, "  %s differs: %s\n", r->name, what);
}

static void pure_case()
{
    static const char cs[] = " \t\n\v+-0123456789abcdefABCDEFxXgz\x80";
    char s[40], why[200];
    int len = pick(16);
    for (int i = 0; i < len; i++)
        s[i] = cs[pick(sizeof cs - 1)];
    s[len] = 0;
    if (pick(8) == 0)
        _snprintf(s, sizeof s, "%s%u%u", pick(2) ? "-" : "", rnd(), rnd());

    pure[0].n++;
    int a = atoi(s), b = rs_registry_atoi(s);
    if (a != b) {
        _snprintf(why, sizeof why, "\"%s\" crt %d rs %d", s, a, b);
        pure_diff(&pure[0], why);
    }
    pure[1].n++;
    unsigned c = (unsigned)strtoul(s, NULL, 16), d = rs_registry_strtoul16(s);
    if (c != d) {
        _snprintf(why, sizeof why, "\"%s\" crt %08x rs %08x", s, c, d);
        pure_diff(&pure[1], why);
    }
    pure[2].n++;
    unsigned x = 0xA5A5A5A5, y = 0xA5A5A5A5;
    int rx = sscanf(s, "%2x", &x), ry = rs_registry_scan_hex2(s, &y);
    if (rx == EOF)
        rx = 0;   // the unit tests != 1
    if (rx != ry || x != y) {
        _snprintf(why, sizeof why, "\"%s\" crt %d %08x rs %d %08x", s, rx, x, ry, y);
        pure_diff(&pure[2], why);
    }
    pure[3].n++;
    int p = (int)(rnd() % 400) - 150;
    if (DisplayClampScale(p) != rs_registry_clamp_scale(p)) {
        _snprintf(why, sizeof why, "%d", p);
        pure_diff(&pure[3], why);
    }
    pure[4].n++;
    char pa[300], pb[300], pc[300], o1[300], o2[300];
    rand_text(pa, pick(4) ? pick(10) : pick(299));
    rand_text(pb, pick(3));
    rand_text(pc, pick(4) ? pick(10) : pick(299));
    size_t cap = 1 + pick(299);
    memset(o1, 0x5A, sizeof o1);
    memset(o2, 0x5A, sizeof o2);
    _snprintf(o1, cap, "%s%s%s", pa, pb, pc);
    o1[cap - 1] = 0;
    rs_registry_cat3(o2, cap, pa, pb, pc);
    if (memcmp(o1, o2, sizeof o1)) {
        _snprintf(why, sizeof why, "cap %u lengths %u %u %u", (unsigned)cap, (unsigned)strlen(pa), (unsigned)strlen(pb),
                  (unsigned)strlen(pc));
        pure_diff(&pure[4], why);
    }
}

// ---- The ini --------------------------------------------------------------------------------------------------------------

static void write_ini(int variant)
{
    FILE *f = fopen(ini, "wb");
    if (!f) {
        fprintf(stderr, "cannot write %s\n", ini);
        exit(2);
    }
    // [Display] / [Sound] by variant: the Auto size with and without the interface scale, numbers, junk.
    static const char *const displays[] = {
        "GameWidth=1024\r\nGameHeight=768\r\nRenderer=OpenGL\r\n",
        "GameWidth=Auto\r\nInterfaceScale=75\r\nRenderer=Direct3D\r\n",
        "GameWidth=aUtO\r\nInterfaceScale=40\r\nCenterHud=0\r\nRenderer=glide\r\n",
        "GameWidth=Auto\r\nInterfaceScale=150\r\n",
        "GameWidth= 1280x\r\nGameHeight=-5\r\nRenderer=Vulkan\r\n",
        "GameWidth=-640\r\nGameHeight=abc\r\n",
        "GameWidth=99999999999\r\nGameHeight=99999999999\r\n",
        "GameWidth=\r\n",
        "",
        "GameWidth=Auto\r\nInterfaceScale=50\r\nCenterHud=2\r\nRenderer=DIRECT3D\r\n",
        "GameWidth=1\r\nGameHeight=1\r\n",
        "GameWidth=auto\r\nInterfaceScale=100\r\n",
    };
    static const char *const sounds[] = {"", "Soundcard=None\r\n", "Soundcard=\r\n", "Soundcard=A very long sound card name that is cut at sixty-three bytes by the buffer\r\n"};
    fprintf(f, "[Display]\r\n%s\r\n[Sound]\r\n%s\r\n[Registry]\r\n", displays[variant % 12], sounds[(variant / 12) % 4]);
    // [Registry]: keys at the root and in sub keys, values of every shape.
    static const char *const vals[] = {"dword:1A", "dword: ff", "dword:-1", "dword:0x10", "dword:zz", "dword:100000000",
                                       "dword:", "dword:+7", "dword:0000002a", "sz:", "sz:hello world", "sz:\xc0\xe9",
                                       "hex:", "hex:0a1b2", "hex: 1 2", "hex:0x0x", "hex:-1-f", "hex:zz", "hex:1",
                                       "hex:00ff7f80", "hex:+f+f", "other:1", "dword", "DWORD:12"};
    static const char *const heads[] = {"", "Version\\", "Sub\\", "Sub\\Deeper\\", "LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLL\\"};
    nkeys = 0;
    for (int i = 0; i < 24; i++) {
        _snprintf(keys[i], sizeof keys[i], "%sK%d", heads[pick(5)], i);
        keys[i][sizeof keys[i] - 1] = 0;
        nkeys++;
        char v[2100];
        if (pick(12) == 0) {   // a long sz or hex value
            bool hex = pick(2);
            strcpy(v, hex ? "hex:" : "sz:");
            int n = (int)strlen(v), want = 1000 + pick(1090);
            while (n < want)
                v[n++] = hex ? "0123456789abcdef"[pick(16)] : (char)('a' + pick(26));
            v[n] = 0;
        } else
            strcpy(v, vals[pick(sizeof vals / sizeof *vals)]);
        fprintf(f, "%s=%s\r\n", keys[i], v);
    }
    fprintf(f, "Version\\Major=dword:00000001\r\n");
    fclose(f);
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 2000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    int variant = argc > 3 ? atoi(argv[3]) : 0;
    if (argc > 4)
        lstrcpynA(ini, argv[4], sizeof ini);
    else
        lstrcpynA(ini, "registry-difftest.ini", sizeof ini);
    rng = 0x9E3779B97F4A7C15ull ^ ((unsigned long long)seed << 20) ^ (unsigned long long)variant * 0x1234567ull;
    write_ini(variant);
    const bool trace = getenv("REGISTRY_DIFFTEST_TRACE") != NULL;
    for (int i = 0; i < cases; i++) {
        if (trace)
            fprintf(stderr, "case %d\n", i);
        one_case();
        // The table (16 handles) stays full for a while now and then, so opens fail with ERROR_NOT_ENOUGH_MEMORY.
        if (nopen >= REGISTRY_MAX_FAKE && pick(8) == 0)
            while (nopen > 4)
                modern_RegCloseKey(open_keys[--nopen]), calls[6]++;
    }
    for (int i = 0; i < cases * 5; i++)
        pure_case();

    static const char *const names[7] = {"RegOpenKeyExA", "RegCreateKeyExA", "RegQueryValueExA", "RegSetValueExA",
                                         "RegDeleteValueA", "RegDeleteKeyA", "RegCloseKey"};
    unsigned long long total = 0, compared = 0;
    for (int f = 0; f < 7; f++) {
        unsigned long long c, d;
        registry_check_counts(f, &c, &d);
        fprintf(stderr, "  %-18s %llu calls %llu differences (%llu compared)\n", names[f], calls[f], d, c);
        total += d;
        compared += c;
    }
    for (pure_row &r : pure) {
        fprintf(stderr, "  %-18s %llu calls %llu differences\n", r.name, r.n, r.d);
        total += r.d;
    }
    fprintf(stderr, "registry difftest: variant %d, %d cases, seed %u, %llu compared calls, %d log lines: %llu differences\n",
            variant, cases, seed, compared, logs, total);
    return total ? 1 : 0;
}
