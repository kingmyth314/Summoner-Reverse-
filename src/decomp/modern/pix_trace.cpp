// pix_trace.cpp - the picture hash of repeatable runs (Rust port round 11, helper, 2026-12-19; src/rust/notes/pix_trace.md).
// Not original source. The 64-bit FIXED_BUILD builds only.
//
// [Debug] PixTrace=N (0, the default: off; then each shown frame costs one test): a hash of the finished picture at every
// frame N divides and at the last one, in agent\pixtrace.txt (PixTraceFile). The picture is what an agent capture takes:
// the window after the bars, the brightness and the badge, just before it is shown, under OpenGL (modern/display.cpp,
// modern_swap_buffers) and Vulkan (modern/vk_device.cpp, vk_end_frame). Every pixel counts, at full size; only blue,
// green and red (the alpha byte is not shown).
//     # pixtrace 1 every <N> grid 16x9 renderer <gl|vk>
//     E <epoch>
//     P <frame> <w>x<h> h <hash of the cells> <144 cell hashes, row by row from the top left>
// Nothing before the first epoch (a save load) nor at its frame 0, which is the rest of the frame that asked for the load
// (the main menu, whose pictures depend on real time); nothing from the loading screen, nor from the rest of a
// frame that showed it (how often it draws, and so what it leaves in the window's buffers, depends on real time),
// one line a frame at most. PixTraceLast (default StateTraceLast): the last frame, always written; none after it.
// PixTracePlant=FRAME X Y (OpenGL): a test of the check itself: at that frame the red of the window's pixel X, Y (from the
// top left) is changed by one level before the picture is read. FRAME must be one that is written.
// PixTraceRef=FILE (absolute): another run's trace. A picture whose hash is not that trace's is also saved, as
// agent\pixodd-<epoch>-<frame>.bmp, 10 a run at most: how a difference that does not come back is caught.
// Under OpenGL it is also read a second time, and a # line says how many pixels that reading has otherwise.
// PixTraceSave=FRAME: that frame's picture is saved the same way (FRAME must be one that is hashed).
// Compare with tools/pix-trace-diff.mjs.
//
// A line is written when the next frame is shown: a frame that loads a level can show a picture before its loading screen.
// OpenGL: no line for a frame in which the game cleared nothing. The one that orders a level load draws the interface alone,
// over whatever older picture the swapped buffer holds. (The Vulkan back end clears every frame.)
//
// The pixel buffer is malloc's, kept: the game's operator new allocates from the current mempool, so anything here that
// used it would move the game's own blocks (src/rust/notes/gl_trace.md).
#include "modern/modern.h"

#if defined(FIXED_BUILD) && defined(MODERN_BUILD) && defined(_WIN64) && !defined(RUST_TRACES_A_RETIRED)
// (Not with RUST_TRACES_A_RETIRED: link-build --retire traces_a, the rehearsal exe without the C++ writer; round 14, 2026-12-22.)

#include <windows.h>
#include <GL/gl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "experimental/experimental.h"

#ifdef RUST_TRACES_A
// Round 14 stage 1 (2026-12-22, src/rust/notes/traces_a.md): the glue modern/rust_traces_a.cpp owns the public names and
// calls this writer, the Rust one, or both ([Debug] RustTraces); this writer is unchanged under its cpp_ names.
#define modern_pix_trace_wanted cpp_modern_pix_trace_wanted
#define modern_pix_trace_buffer cpp_modern_pix_trace_buffer
#define modern_pix_trace_picture cpp_modern_pix_trace_picture
#define modern_pix_trace_gl cpp_modern_pix_trace_gl
#endif

extern bool loading_screen_active;      // summoner/gameplay.h (0x609fbc)
extern "C" unsigned gl_shim_clears;     // modern/gl_shims.cpp: the game's glClear calls so far

#ifndef GL_BGRA_EXT
#define GL_BGRA_EXT 0x80E1
#endif

enum { PT_COLS = 16, PT_ROWS = 9 };
#define PT_H0 1469598103934665603ull
#define PT_PRIME 1099511628211ull

static int pt_every = -1;               // -1: the keys not read yet; 0 off
static int pt_last, pt_epoch = -1, pt_frame = -1;
static char pt_line[192 + PT_ROWS * PT_COLS * 9];       // the line of pt_epoch / pt_frame, not written yet
static int pt_written_epoch = -1;
static unsigned pt_clears;                              // gl_shim_clears when the last picture was shown
static bool pt_odd;                                     // this picture is not the reference's
static bool pt_cleared;                                 // this picture's frame cleared something
struct pt_ref { int epoch, frame; unsigned long long h; };
static pt_ref *pt_refs;
static int pt_nrefs, pt_saved, pt_save = -1;
static int pt_load_epoch = -1, pt_load_frame = -1;      // the last frame in which the loading screen was shown
static int pt_plant[3] = { -1, 0, 0 };
static char pt_path[MAX_PATH];
static FILE *pt_file;
static unsigned char *pt_pixels;
static size_t pt_cap;

static void pt_init()
{
    pt_every = 0;
    int every = modern_host() ? modern_ini_int("Debug", "PixTrace", 0) : 0;
    if (every <= 0)
        return;
    pt_last = modern_ini_int("Debug", "PixTraceLast", modern_ini_int("Debug", "StateTraceLast", 0));
    char name[MAX_PATH], dir[MAX_PATH];
    modern_ini_str("Debug", "PixTracePlant", "", name, sizeof name);
    if (name[0] && sscanf(name, "%d %d %d", &pt_plant[0], &pt_plant[1], &pt_plant[2]) != 3)
        pt_plant[0] = -1;
    modern_ini_str("Debug", "PixTraceFile", "agent\\pixtrace.txt", name, sizeof name);
    if (name[0] && name[1] == ':')
        _snprintf(pt_path, MAX_PATH, "%s", name);
    else {
        _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
        dir[MAX_PATH - 1] = 0;
        CreateDirectoryA(dir, NULL);
        _snprintf(pt_path, MAX_PATH, "%s\\%s", modern_dir(), name);
    }
    pt_path[MAX_PATH - 1] = 0;
    pt_save = modern_ini_int("Debug", "PixTraceSave", -1);
    modern_ini_str("Debug", "PixTraceRef", "", name, sizeof name);
    FILE *f = name[0] ? fopen(name, "r") : NULL;
    if (f) {
        static char line[4096];
        int epoch = 0, cap = 0;
        while (fgets(line, sizeof line, f)) {
            pt_ref r = { epoch, 0, 0 };
            if (sscanf(line, "E %d", &epoch) == 1 || sscanf(line, "P %d %*s h %llx", &r.frame, &r.h) != 2)
                continue;
            if (pt_nrefs == cap) {
                cap = cap ? cap * 2 : 256;
                pt_refs = (pt_ref *)realloc(pt_refs, cap * sizeof *pt_refs);
                if (!pt_refs)
                    abort();
            }
            pt_refs[pt_nrefs++] = r;
        }
        fclose(f);
        modern_log("pix trace: %d pictures to compare with from %s", pt_nrefs, name);
    } else if (name[0])
        modern_log("pix trace: cannot read %s", name);
    pt_every = every;
}

// The waiting line to the file.
static void pt_flush()
{
    if (pt_file) {
        if (pt_epoch != pt_written_epoch)
            fprintf(pt_file, "E %d\n", pt_epoch);
        pt_written_epoch = pt_epoch;
        fputs(pt_line, pt_file);
        fflush(pt_file);    // the run may end by the process being stopped
    }
    pt_line[0] = 0;
}

// The picture as a 32-bit BMP.
static void pt_bmp(const unsigned char *px, int w, int h, bool bottom_up)
{
    if (pt_saved++ >= 10)
        return;
    char path[MAX_PATH];
    _snprintf(path, MAX_PATH, "%s\\agent\\pixodd-%d-%d.bmp", modern_dir(), exp_repro_epochs, exp_repro_frame);
    path[MAX_PATH - 1] = 0;
    FILE *f = fopen(path, "wb");
    if (!f)
        return;
    BITMAPFILEHEADER fh = { 0x4D42, 0, 0, 0, sizeof(BITMAPFILEHEADER) + sizeof(BITMAPINFOHEADER) };
    BITMAPINFOHEADER ih = { sizeof ih, w, bottom_up ? h : -h, 1, 32, BI_RGB, (DWORD)(w * h * 4), 0, 0, 0, 0 };
    fh.bfSize = fh.bfOffBits + ih.biSizeImage;
    fwrite(&fh, sizeof fh, 1, f);
    fwrite(&ih, sizeof ih, 1, f);
    fwrite(px, 4, (size_t)w * h, f);
    fclose(f);
}

// Whether the picture about to be shown is one to hash.
bool modern_pix_trace_wanted()
{
    if (pt_every <= 0) {
        if (pt_every == 0)
            return false;
        pt_init();
        if (pt_every <= 0)
            return false;
    }
    int frame = exp_repro_frame;
    pt_cleared = gl_shim_clears != pt_clears;
    pt_clears = gl_shim_clears;
    if (pt_line[0] && (frame != pt_frame || exp_repro_epochs != pt_epoch))
        pt_flush();
    if (loading_screen_active) {
        pt_line[0] = 0;     // this frame's, if it showed a picture before the loading screen
        pt_load_epoch = exp_repro_epochs;
        pt_load_frame = frame;
        return false;
    }
    if (exp_repro_epochs <= 0 || frame <= 0 || (pt_last > 0 && frame > pt_last))
        return false;
    if (pt_load_frame == frame && pt_load_epoch == exp_repro_epochs)
        return false;
    if (frame % pt_every != 0 && frame != pt_last)
        return false;
    return exp_repro_epochs != pt_epoch || frame != pt_frame;
}

// A buffer for w x h pixels of 4 bytes, or NULL.
unsigned char *modern_pix_trace_buffer(int w, int h)
{
    size_t need = (size_t)w * h * 4;
    if (w <= 0 || h <= 0)
        return NULL;
    if (need > pt_cap) {
        free(pt_pixels);
        pt_pixels = (unsigned char *)malloc(need);
        pt_cap = pt_pixels ? need : 0;
    }
    return pt_pixels;
}

// The picture as B, G, R, x, its rows from the top (bottom_up: from the bottom, as OpenGL reads them).
void modern_pix_trace_picture(const unsigned char *px, int w, int h, bool bottom_up, const char *renderer)
{
    unsigned long long cell[PT_ROWS][PT_COLS], all = PT_H0;
    int edge[PT_COLS + 1];
    for (int c = 0; c <= PT_COLS; c++)
        edge[c] = (int)((long long)w * c / PT_COLS);
    for (int r = 0; r < PT_ROWS; r++)
        for (int c = 0; c < PT_COLS; c++)
            cell[r][c] = PT_H0;
    for (int y = 0; y < h; y++) {
        unsigned long long *row = cell[(long long)y * PT_ROWS / h];
        const unsigned char *line = px + (size_t)(bottom_up ? h - 1 - y : y) * w * 4;
        for (int c = 0; c < PT_COLS; c++) {
            unsigned long long v = row[c], p = 0;
            int x = edge[c];
            for (; x + 2 <= edge[c + 1]; x += 2) {
                memcpy(&p, line + (size_t)x * 4, 8);
                v = (v ^ (p & 0x00ffffff00ffffffull)) * PT_PRIME;
                v ^= v >> 29;
            }
            if (x < edge[c + 1]) {
                p = 0;
                memcpy(&p, line + (size_t)x * 4, 3);
                v = (v ^ p) * PT_PRIME;
                v ^= v >> 29;
            }
            row[c] = v;
        }
    }
    for (int r = 0; r < PT_ROWS; r++)
        for (int c = 0; c < PT_COLS; c++) {
            all = (all ^ cell[r][c]) * PT_PRIME;
            all ^= all >> 29;
        }
    if (!pt_file) {
        pt_file = fopen(pt_path, "w");
        if (!pt_file) {
            modern_log("pix trace: cannot write %s", pt_path);
            pt_every = 0;
            return;
        }
        setvbuf(pt_file, NULL, _IOFBF, 1 << 14);
        modern_log("pix trace: %s", pt_path);
        fprintf(pt_file, "# pixtrace 1 every %d grid %dx%d renderer %s\n", pt_every, PT_COLS, PT_ROWS, renderer);
    }
    pt_epoch = exp_repro_epochs;
    pt_frame = exp_repro_frame;
    int n = sprintf(pt_line, "P %d %dx%d h %016llx", pt_frame, w, h, all);
    for (int r = 0; r < PT_ROWS; r++)
        for (int c = 0; c < PT_COLS; c++)
            n += sprintf(pt_line + n, " %08x", (unsigned)(cell[r][c] ^ (cell[r][c] >> 32)));
    strcpy(pt_line + n, "\n");
    pt_odd = false;
    for (int k = 0; k < pt_nrefs; k++)
        if (pt_refs[k].epoch == pt_epoch && pt_refs[k].frame == pt_frame && pt_refs[k].h != all)
            pt_odd = true;
    if (pt_odd || pt_frame == pt_save)
        pt_bmp(px, w, h, bottom_up);
}

// OpenGL: the back buffer of a w x h window (modern_swap_buffers, where a capture is taken). OpenGL itself, not the shims:
// nothing of this reaches GlTrace, and what is changed is put back.
void modern_pix_trace_gl(int w, int h)
{
    if (!pt_cleared)
        return;
    unsigned char *px = modern_pix_trace_buffer(w, h);
    if (!px)
        return;
    GLint old_align, old_read;
    glGetIntegerv(GL_PACK_ALIGNMENT, &old_align);
    glGetIntegerv(GL_READ_BUFFER, &old_read);
    glPixelStorei(GL_PACK_ALIGNMENT, 4);
    glReadBuffer(GL_BACK);
    if (exp_repro_frame == pt_plant[0]) {
        int x = pt_plant[1], y = h - 1 - pt_plant[2];
        unsigned char v[4] = { 0, 0, 0, 0 };
        GLfloat old[4];
        GLint box[4];
        GLboolean on = glIsEnabled(GL_SCISSOR_TEST);
        glReadPixels(x, y, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, v);
        glGetFloatv(GL_COLOR_CLEAR_VALUE, old);
        glGetIntegerv(GL_SCISSOR_BOX, box);
        glEnable(GL_SCISSOR_TEST);
        glScissor(x, y, 1, 1);
        glClearColor((v[0] ^ 1) / 255.0f, v[1] / 255.0f, v[2] / 255.0f, v[3] / 255.0f);
        glClear(GL_COLOR_BUFFER_BIT);
        glScissor(box[0], box[1], box[2], box[3]);
        glClearColor(old[0], old[1], old[2], old[3]);
        if (!on)
            glDisable(GL_SCISSOR_TEST);
        modern_log("pix trace: planted at frame %d, pixel %d %d: red %d -> %d", exp_repro_frame, x, pt_plant[2], v[0], v[0] ^ 1);
    }
    glReadPixels(0, 0, w, h, GL_BGRA_EXT, GL_UNSIGNED_BYTE, px);
    modern_pix_trace_picture(px, w, h, true, "gl");
    unsigned *again = pt_odd ? (unsigned *)malloc((size_t)w * h * 4) : NULL;
    if (again) {
        int other = 0;
        glReadPixels(0, 0, w, h, GL_BGRA_EXT, GL_UNSIGNED_BYTE, again);
        for (size_t k = 0; k < (size_t)w * h; k++)
            other += ((again[k] ^ ((const unsigned *)px)[k]) & 0xffffff) != 0;
        free(again);
        size_t n = strlen(pt_line);
        _snprintf(pt_line + n, sizeof pt_line - 1 - n, "# frame %d: read again, %d pixels otherwise\n", pt_frame, other);
    }
    glReadBuffer((GLenum)old_read);
    glPixelStorei(GL_PACK_ALIGNMENT, old_align);
}

#endif // FIXED_BUILD && MODERN_BUILD && _WIN64
