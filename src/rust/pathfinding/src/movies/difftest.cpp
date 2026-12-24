// The driver of tools/rust-movies-difftest.mjs (round 14 stage 2, src/rust/notes/movies_host.md): modern/bink.cpp's
// eight Bink calls (compiled with RUST_HOST_MOVIES, so cpp_Bink*) against the Rust's (movies/bink.rs, rs_bink_* through
// the dt_* exports of difftest_root.rs) on every movie named on the command line, out of the game. Each frame is copied
// by both sides in both surface types (RGB565 and 24-bit BGR) into buffers with a pitch wider than the frame and an
// offset, filled with a pattern first, and the whole buffers compared; the handles' four public fields after every call;
// the return values; then the two MovieTrace files (every frame's and every audio block's hash, MovieSilent=1 so nothing
// is played) and the two logs, byte for byte. Not part of any build of the game.
//
//   difftest.exe <dir> <fault> <max frames per movie, 0 all> <movie>...
// <dir> holds FFmpeg's five DLLs; the traces go to <dir>\agent\. Prints "movies difftest: N differences".
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <string>
#include <vector>

static const char *g_dir;
static int g_fault;
static const char *g_decoder; // DT_DECODER=rust: the Rust side runs with [Debug] MovieDecoder=rust
static int g_binkfault;     // DT_BINKFAULT=n: and [Debug] RustBinkFault=n
static FILE *g_log_cpp, *g_log_rs;

// ---- the C++ host's stand-ins (modern.h; C++ names) ----
const char *modern_dir() { return g_dir; }
void modern_log(const char *fmt, ...)
{
    char line[1024];
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(line, sizeof line - 3, fmt, ap);
    va_end(ap);
    if (n < 0 || n > (int)sizeof line - 3)
        n = (int)sizeof line - 3;
    line[n++] = '\n';
    fwrite(line, 1, n, g_log_cpp);
}
static int ini_int(const char *sec, const char *key, int def, bool rust)
{
    if (strcmp(sec, "Debug"))
        return def;
    if (!strcmp(key, "MovieTrace") || !strcmp(key, "MovieSilent"))
        return 1;
    if (rust && !strcmp(key, "RustMovieFault"))
        return g_fault;
    if (rust && !strcmp(key, "RustBinkFault"))
        return g_binkfault;
    return def;
}
static void ini_str(const char *sec, const char *key, const char *def, char *out, int size, bool rust)
{
    const char *v = def;
    if (!strcmp(sec, "Debug") && !strcmp(key, "MovieTraceFile"))
        v = rust ? "agent\\movietrace-rust.txt" : "agent\\movietrace-cpp.txt";
    if (rust && g_decoder && !strcmp(sec, "Debug") && !strcmp(key, "MovieDecoder"))
        v = g_decoder;
    lstrcpynA(out, v, size);
}
int modern_ini_int(const char *sec, const char *key, int def) { return ini_int(sec, key, def, false); }
void modern_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { ini_str(sec, key, def, out, size, false); }

// ---- the Rust's (movies/sys.rs's glue) ----
extern "C" {
int mv_ini_int(const char *sec, const char *key, int def) { return ini_int(sec, key, def, true); }
void mv_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { ini_str(sec, key, def, out, size, true); }
const char *mv_dir() { return g_dir; }
void mv_log(const char *s)
{
    char line[1024];
    int n = _snprintf(line, sizeof line - 3, "%s", s);
    if (n < 0 || n > (int)sizeof line - 3)
        n = (int)sizeof line - 3;
    line[n++] = '\n';
    fwrite(line, 1, n, g_log_rs);
}

void *WINAPI cpp_BinkOpen(const char *name, unsigned int flags);
void WINAPI cpp_BinkClose(void *bink);
int WINAPI cpp_BinkCopyToBuffer(void *bink, void *dest, int destpitch, unsigned int destheight, unsigned int destx,
                                unsigned int desty, unsigned int flags);
void WINAPI cpp_BinkNextFrame(void *bink);
int WINAPI cpp_BinkWait(void *bink);
int WINAPI cpp_BinkDoFrame(void *bink);
void *WINAPI cpp_BinkOpenDirectSound(unsigned int param);
int WINAPI cpp_BinkSetSoundSystem(void *open, unsigned int param);

void *WINAPI dt_open(const char *name, unsigned int flags);
void WINAPI dt_close(void *bink);
int WINAPI dt_copy(void *bink, void *dest, int destpitch, unsigned int destheight, unsigned int destx, unsigned int desty,
                   unsigned int flags);
void WINAPI dt_next(void *bink);
int WINAPI dt_wait(void *bink);
int WINAPI dt_do_frame(void *bink);
void *WINAPI dt_open_ds(unsigned int param);
int WINAPI dt_set_sound(void *open, unsigned int param);
}

static long long g_diffs;
static void diff(const char *what, const char *movie, unsigned frame)
{
    if (g_diffs++ < 20)
        printf("DIFF %s: %s frame %u\n", what, movie, frame);
}

static std::string slurp(const std::string &p)
{
    std::string s;
    FILE *f = fopen(p.c_str(), "rb");
    if (!f)
        return "(missing)";
    char b[65536];
    size_t n;
    while ((n = fread(b, 1, sizeof b, f)) > 0)
        s.append(b, n);
    fclose(f);
    return s;
}

int main(int argc, char **argv)
{
    if (argc < 5) {
        fprintf(stderr, "usage: difftest <dir> <fault> <max frames> <movie>...\n");
        return 2;
    }
    g_dir = argv[1];
    g_fault = atoi(argv[2]);
    g_decoder = getenv("DT_DECODER");
    g_binkfault = getenv("DT_BINKFAULT") ? atoi(getenv("DT_BINKFAULT")) : 0;
    unsigned max_frames = (unsigned)atoi(argv[3]);
    std::string d = g_dir;
    g_log_cpp = fopen((d + "\\log-cpp.txt").c_str(), "wb");
    g_log_rs = fopen((d + "\\log-rust.txt").c_str(), "wb");
    if (!g_log_cpp || !g_log_rs)
        return 2;

    if (cpp_BinkOpenDirectSound(0) != dt_open_ds(0) || cpp_BinkSetSoundSystem((void *)cpp_BinkOpenDirectSound, 0) !=
        dt_set_sound((void *)dt_open_ds, 0))
        diff("BinkOpenDirectSound / BinkSetSoundSystem", "-", 0);
    // a missing file: both NULL, an E line each
    std::string missing = d + "\\no-such-movie.bik";
    if ((cpp_BinkOpen(missing.c_str(), 0) != NULL) != (dt_open(missing.c_str(), 0) != NULL))
        diff("BinkOpen of a missing file", "-", 0);

    long long frames_total = 0, copies = 0;
    for (int a = 4; a < argc; a++) {
        const char *movie = argv[a];
        void *c = cpp_BinkOpen(movie, 0), *r = dt_open(movie, 0);
        if (!c || !r) {
            if ((c != NULL) != (r != NULL))
                diff("BinkOpen", movie, 0);
            printf("%s: not opened (%s)\n", movie, c ? "rust" : "c++");
            if (c) cpp_BinkClose(c);
            if (r) dt_close(r);
            continue;
        }
        unsigned *hc = (unsigned *)c, *hr = (unsigned *)r;
        if (memcmp(hc, hr, 16))
            diff("header after BinkOpen", movie, 0);
        unsigned w = hc[0], h = hc[1];
        unsigned frames = 0;
        size_t cap = 0;
        unsigned char *bc = NULL, *br = NULL;
        for (;;) {
            if (cpp_BinkDoFrame(c) != dt_do_frame(r))
                diff("BinkDoFrame", movie, hc[3]);
            for (int s = 0; s < 2; s++) {
                unsigned flags = (s == 0 ? 0xa : 1) | 0x80000000u, bpp = s == 0 ? 2 : 3;
                int pitch = (int)(w * bpp + 40);
                unsigned dx = 7, dy = 3;
                size_t n = (size_t)pitch * (h + 6);
                if (n > cap) {
                    free(bc);
                    free(br);
                    bc = (unsigned char *)malloc(n);
                    br = (unsigned char *)malloc(n);
                    cap = n;
                }
                memset(bc, 0xcd, n);
                memset(br, 0xcd, n);
                int kc = cpp_BinkCopyToBuffer(c, bc, pitch, h, dx, dy, flags);
                int kr = dt_copy(r, br, pitch, h, dx, dy, flags);
                if (kc != kr)
                    diff(s == 0 ? "BinkCopyToBuffer 565 result" : "BinkCopyToBuffer 24 result", movie, hc[3]);
                if (memcmp(bc, br, n))
                    diff(s == 0 ? "BinkCopyToBuffer 565 pixels" : "BinkCopyToBuffer 24 pixels", movie, hc[3]);
                copies++;
            }
            if (memcmp(hc, hr, 16))
                diff("header after the frame", movie, hc[3]);
            frames++;
            if (hc[3] == hc[2] || hr[3] == hr[2] || (max_frames && frames >= max_frames))
                break;
            cpp_BinkNextFrame(c);
            dt_next(r);
            if (memcmp(hc, hr, 16))
                diff("header after BinkNextFrame", movie, hc[3]);
        }
        // past the end: BinkNextFrame stays on the last frame; a DoFrame after the drain finds nothing (an S line)
        cpp_BinkNextFrame(c);
        dt_next(r);
        if (memcmp(hc, hr, 16))
            diff("header after the last BinkNextFrame", movie, hc[3]);
        if (cpp_BinkWait(c) != dt_wait(r))   // both 0: the last frame's time has passed long ago (no pacing here)
            diff("BinkWait", movie, hc[3]);
        printf("%s: %ux%u, %u of %u frames compared\n", movie, w, h, frames, hc[2]);
        frames_total += frames;
        free(bc);
        free(br);
        cpp_BinkClose(c);
        dt_close(r);
    }
    fclose(g_log_cpp);
    fclose(g_log_rs);
    std::string tc = slurp(d + "\\agent\\movietrace-cpp.txt"), tr = slurp(d + "\\agent\\movietrace-rust.txt");
    if (g_decoder) {
        // split off the A lines; the rest must be identical, the A lines are counted
        auto split = [](const std::string &t, std::string &rest, std::vector<std::string> &a) { size_t p = 0; while (p < t.size()) { size_t e = t.find('\n', p); if (e == std::string::npos) e = t.size() - 1; std::string l = t.substr(p, e - p + 1); if (l[0] == 'A') a.push_back(l.substr(0, l.rfind(' '))); else rest += l; p = e + 1; } };
        std::string rc, rr; std::vector<std::string> ac, ar; split(tc, rc, ac); split(tr, rr, ar);
        size_t ad = ac.size() != ar.size() ? (size_t)-1 : 0; for (size_t k = 0; ad != (size_t)-1 && k < ac.size(); k++) ad += ac[k] != ar[k];
        printf("audio blocks: %zu / %zu, %s\n", ac.size(), ar.size(), ad == (size_t)-1 ? "DIFFERENT COUNTS" : (ad ? "some block sizes differ" : "same numbers and sizes (hashes compared by the decoder difftest)"));
        if (ad) g_diffs++;
        tc = rc; tr = rr;
    }
    if (tc != tr) {
        size_t i = 0;
        while (i < tc.size() && i < tr.size() && tc[i] == tr[i])
            i++;
        size_t line = 1;
        for (size_t k = 0; k < i; k++)
            line += tc[k] == '\n';
        printf("DIFF MovieTrace files at byte %zu (line %zu; sizes %zu / %zu)\n", i, line, tc.size(), tr.size());
        g_diffs++;
    }
    size_t lines = 0, alines = 0, flines = 0;
    for (size_t k = 0; k < tc.size(); k++)
        if (tc[k] == '\n') {
            lines++;
            if (k + 1 < tc.size())
                alines += tc[k + 1] == 'A', flines += tc[k + 1] == 'F';
        }
    std::string lc = slurp(d + "\\log-cpp.txt"), lr = slurp(d + "\\log-rust.txt");
    if (g_decoder) { // FFmpeg's load line, and the wall clock (the two decoders take different times)
        for (size_t k; (k = lc.find("movies: FFmpeg loaded\n")) != std::string::npos;) lc.erase(k, 22);
        for (std::string *t : {&lc, &lr}) for (size_t k = 0; (k = t->find(", wall ", k)) != std::string::npos; k += 7) { size_t e = t->find(" s;", k + 7); if (e != std::string::npos) t->replace(k + 7, e - k - 7, "*"); }
    }
    if (g_decoder) // the Rust decoder's own log lines
        for (const char *drop : {"movies: the Rust Bink decoder (MovieDecoder=rust)\n"}) for (size_t k; (k = lr.find(drop)) != std::string::npos;) lr.erase(k, strlen(drop));
    if (g_decoder) for (size_t k; (k = lr.find("movies: planted fault ")) != std::string::npos && lr.compare(k, 40, "movies: planted fault 0") ;) { size_t e = lr.find('\n', k); if (lr.find("(RustBinkFault)", k) < e) lr.erase(k, e - k + 1); else break; }
    for (size_t k; (k = lr.find("movietrace-rust.txt")) != std::string::npos;)   // the one intended difference: the file names
        lr.replace(k, 19, "movietrace-cpp.txt");
    for (std::string *s : {&lc, &lr})   // the wall time of a playback is real time (0.57 s against 0.56 s, 2026-12-23)
        for (size_t k = 0; (k = s->find(", wall ", k)) != std::string::npos; k += 7)
            s->erase(k + 7, s->find(' ', k + 7) - (k + 7));
    if (lc != lr) {
        printf("DIFF the logs (sizes %zu / %zu)\n", lc.size(), lr.size());
        g_diffs++;
    }
    printf("traces: %zu lines (%zu frame lines, %zu audio blocks); logs %zu bytes\n", lines, flines, alines, lc.size());
    printf("%lld frames, %lld copies\n", frames_total, copies);
    printf("movies difftest: %lld differences\n", g_diffs);
    return g_diffs ? 1 : 0;
}
