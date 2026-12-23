// The differential test of the Rust port of libjpeg 6b's compression path (round 14 stage 2, 2026-12-22;
// src/rust/notes/jpeg.md): random pictures and parameter sets through the C library (compiled as link-build.mjs compiles it
// for the 64-bit build, its eight public names renamed cpp_*) and through the Rust (rs_jpeg_*), each to its own file; the two
// files must be byte-identical, and so must the parameters each side computed (a snapshot of the compress object's
// values after set_defaults and after start_compress) and the warning counts. Built and run by tools/rust-jpeg-difftest.mjs.
// Not original code; no game files.
//
//   jpeg-difftest.exe CASES SEED [FAULT]    FAULT: [Debug] RustJpegFault for the Rust side (0 none); exit 0 when every
//                                           case matched (FAULT 0), or when a difference was found (FAULT > 0)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
extern "C" {
#include "jpeglib.h"
}

// ---- Both sides' entry points ------------------------------------------------------------------------------------------
extern "C" {
struct jpeg_error_mgr *cpp_jpeg_std_error(struct jpeg_error_mgr *);
void cpp_jpeg_CreateCompress(j_compress_ptr, int, size_t);
void cpp_jpeg_destroy_compress(j_compress_ptr);
void cpp_jpeg_finish_compress(j_compress_ptr);
void cpp_jpeg_start_compress(j_compress_ptr, boolean);
JDIMENSION cpp_jpeg_write_scanlines(j_compress_ptr, JSAMPARRAY, JDIMENSION);
void cpp_jpeg_set_defaults(j_compress_ptr);
void cpp_jpeg_stdio_dest(j_compress_ptr, FILE *);

struct jpeg_error_mgr *rs_jpeg_std_error(struct jpeg_error_mgr *);
void rs_jpeg_CreateCompress(j_compress_ptr, int, size_t);
void rs_jpeg_destroy_compress(j_compress_ptr);
void rs_jpeg_abort_compress(j_compress_ptr);
void rs_jpeg_finish_compress(j_compress_ptr);
void rs_jpeg_start_compress(j_compress_ptr, boolean);
JDIMENSION rs_jpeg_write_scanlines(j_compress_ptr, JSAMPARRAY, JDIMENSION);
JDIMENSION rs_jpeg_write_raw_data(j_compress_ptr, JSAMPIMAGE, JDIMENSION);
void rs_jpeg_set_defaults(j_compress_ptr);
void rs_jpeg_stdio_dest(j_compress_ptr, FILE *);
void rs_jpeg_set_quality(j_compress_ptr, int, boolean);
void rs_jpeg_set_linear_quality(j_compress_ptr, int, boolean);
int rs_jpeg_quality_scaling(int);
void rs_jpeg_set_colorspace(j_compress_ptr, J_COLOR_SPACE);
void rs_jpeg_suppress_tables(j_compress_ptr, boolean);
void rs_jpeg_write_marker(j_compress_ptr, int, const JOCTET *, unsigned int);
void rs_jpeg_write_tables(j_compress_ptr);
void rs_jpeg_set_test_fault(int);
void rs_jpeg_fdct_float(float *);
void rs_jpeg_fdct_islow(int *);
void rs_jpeg_fdct_ifast(int *);
void jpeg_fdct_float(float *);   // the C library's own (jfdctflt.c ...), not renamed
void jpeg_fdct_islow(int *);
void jpeg_fdct_ifast(int *);
void rs_jpeg_set_test_rust_host(int);
const unsigned char *rs_jpeg_layout(int, size_t *);
size_t rs_jpeg_layout_len(int);
}

struct Api {
    const char *name;
    struct jpeg_error_mgr *(*std_error)(struct jpeg_error_mgr *);
    void (*create)(j_compress_ptr, int, size_t);
    void (*destroy)(j_compress_ptr);
    void (*abort_)(j_compress_ptr);
    void (*finish)(j_compress_ptr);
    void (*start)(j_compress_ptr, boolean);
    JDIMENSION (*write_scanlines)(j_compress_ptr, JSAMPARRAY, JDIMENSION);
    JDIMENSION (*write_raw)(j_compress_ptr, JSAMPIMAGE, JDIMENSION);
    void (*set_defaults)(j_compress_ptr);
    void (*stdio_dest)(j_compress_ptr, FILE *);
    void (*set_quality)(j_compress_ptr, int, boolean);
    void (*set_linear_quality)(j_compress_ptr, int, boolean);
    int (*quality_scaling)(int);
    void (*set_colorspace)(j_compress_ptr, J_COLOR_SPACE);
    void (*suppress_tables)(j_compress_ptr, boolean);
    void (*write_marker)(j_compress_ptr, int, const JOCTET *, unsigned int);
    void (*write_tables)(j_compress_ptr);
};
static const Api C_API = {"C", cpp_jpeg_std_error, cpp_jpeg_CreateCompress, cpp_jpeg_destroy_compress, jpeg_abort_compress,
    cpp_jpeg_finish_compress, cpp_jpeg_start_compress, cpp_jpeg_write_scanlines, jpeg_write_raw_data, cpp_jpeg_set_defaults,
    cpp_jpeg_stdio_dest, jpeg_set_quality, jpeg_set_linear_quality, jpeg_quality_scaling, jpeg_set_colorspace,
    jpeg_suppress_tables, jpeg_write_marker, jpeg_write_tables};
static const Api RS_API = {"Rust", rs_jpeg_std_error, rs_jpeg_CreateCompress, rs_jpeg_destroy_compress, rs_jpeg_abort_compress,
    rs_jpeg_finish_compress, rs_jpeg_start_compress, rs_jpeg_write_scanlines, rs_jpeg_write_raw_data, rs_jpeg_set_defaults,
    rs_jpeg_stdio_dest, rs_jpeg_set_quality, rs_jpeg_set_linear_quality, rs_jpeg_quality_scaling, rs_jpeg_set_colorspace,
    rs_jpeg_suppress_tables, rs_jpeg_write_marker, rs_jpeg_write_tables};
// The public names (the Rust's, RustHost picks the side): only the game's eight
static const Api PUB_API = {"public", jpeg_std_error, jpeg_CreateCompress, jpeg_destroy_compress, 0, jpeg_finish_compress,
    jpeg_start_compress, jpeg_write_scanlines, 0, jpeg_set_defaults, jpeg_stdio_dest, 0, 0, 0, 0, 0, 0, 0};

// ---- Random numbers -----------------------------------------------------------------------------------------------------
static uint64_t rng = 1;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t rnd() { rng += 0x9e3779b97f4a7c15ull; return mix(rng); }
static int rndi(int n) { return (int)(rnd() % (unsigned)n); }
static int rndr(int a, int b) { return a + rndi(b - a + 1); }

// ---- A case: the picture and the parameters -----------------------------------------------------------------------------
struct Case {
    int game;                 // 1: exactly jpeg_write_file's calls (the game's settings)
    int w, h, comps;
    int in_cs, jpeg_cs;       // jpeg_cs -1: the default for in_cs
    int quality, force_baseline, linear;   // quality -1: the default 75; linear: set_linear_quality with quality as the scale
    int dct, optimize, smoothing;
    int restart_interval, restart_in_rows;
    int samp;                 // 0 the defaults, else random sampling factors (seeded by samp)
    int sampf[4][2];
    int scans;                // 0 one scan, else a sequential script: one component a scan, or a random grouping
    jpeg_scan_info script[10];
    int jfif_minor, density;  // -1: keep
    int marker;               // an APP marker after start_compress
    int chunk;                // rows per write_scanlines call (0: all at once)
    int write_all;            // start_compress's write_all_tables
    int pattern;
};

static unsigned char *make_picture(const Case &k)
{
    size_t n = (size_t)k.w * k.h * k.comps;
    unsigned char *p = (unsigned char *)malloc(n ? n : 1);
    int base[4] = {rndi(256), rndi(256), rndi(256), rndi(256)};
    for (int y = 0; y < k.h; y++)
        for (int x = 0; x < k.w; x++)
            for (int c = 0; c < k.comps; c++) {
                int v;
                switch (k.pattern) {
                case 0: v = rndi(256); break;                                          // noise
                case 1: v = (base[c] + x * (c + 1) + y * (3 - c)) & 255; break;          // gradients
                case 2: v = ((x / 7 + y / 5) & 1) ? 255 : 0; break;                       // hard edges (large coefficients)
                case 3: v = ((x * 31 + y * 17) / 64 % 2) ? base[c] : 255 - base[c]; break; // flat blocks, a screen's look
                default: v = (int)((base[c] + (x ^ y) * (c + 3)) & 255) ^ (rndi(8) == 0 ? rndi(256) : 0); break;
                }
                p[((size_t)y * k.w + x) * k.comps + c] = (unsigned char)v;
            }
    return p;
}

static void random_case(Case &k, int i)
{
    memset(&k, 0, sizeof k);
    k.pattern = rndi(5);
    int sizes = rndi(10);
    if (sizes == 0) { k.w = rndr(1, 17); k.h = rndr(1, 17); }
    else if (sizes < 7) { k.w = rndr(1, 160); k.h = rndr(1, 120); }
    else if (sizes < 9) { k.w = rndr(100, 400); k.h = rndr(60, 300); }
    else { static const int g[][2] = {{640, 480}, {800, 600}, {1024, 768}, {1280, 960}, {1280, 720}, {512, 384}}; int j = rndi(6); k.w = g[j][0]; k.h = g[j][1]; }
    k.game = rndi(3) == 0;
    k.comps = 3;
    k.in_cs = JCS_RGB;
    k.jpeg_cs = -1;
    k.quality = -1;
    k.dct = JDCT_FLOAT;
    k.chunk = k.game ? 0 : (rndi(3) ? 0 : rndr(1, 40));
    k.write_all = 1;
    k.jfif_minor = -1;
    k.density = -1;
    if (k.game)
        return;
    int cs = rndi(10);
    if (cs == 1) { k.in_cs = JCS_GRAYSCALE; k.comps = 1; }
    else if (cs == 2) { k.jpeg_cs = JCS_GRAYSCALE; }
    else if (cs == 3) { k.in_cs = JCS_YCbCr; }
    else if (cs == 4) { k.in_cs = JCS_CMYK; k.comps = 4; }
    else if (cs == 5) { k.in_cs = JCS_CMYK; k.comps = 4; k.jpeg_cs = JCS_YCCK; }
    else if (cs == 6) { k.jpeg_cs = JCS_RGB; }
    else if (cs == 7) { k.in_cs = JCS_UNKNOWN; k.comps = rndr(1, 4); }
    if (rndi(2)) k.quality = rndi(4) == 0 ? rndr(-5, 110) : rndr(1, 100);
    k.force_baseline = rndi(2);
    k.linear = k.quality > 0 && rndi(6) == 0;
    if (k.linear) k.quality = rndi(4) ? rndr(1, 5000) : rndr(5000, 40000);   // up to 16-bit steps and the 32767 clamp
    if (k.linear && rndi(3) == 0) {   // a step of exactly 256 (16, 10, 17 or 12 scaled): the DQT's 8/16-bit boundary
        static const int s[] = {1600, 2560, 1507, 2134};
        k.quality = s[rndi(4)];
    }
    k.dct = rndi(3);
    k.optimize = rndi(4) == 0;
    if (rndi(5) == 0) k.smoothing = rndr(1, 100);
    if (rndi(6) == 0) k.restart_interval = rndr(1, 20);
    else if (rndi(8) == 0) k.restart_in_rows = rndr(1, 4);
    int ncomp = k.jpeg_cs == JCS_GRAYSCALE || k.in_cs == JCS_GRAYSCALE ? 1 : k.in_cs == JCS_UNKNOWN ? k.comps : (k.in_cs == JCS_CMYK ? 4 : 3);
    if (rndi(4) == 0) {
        k.samp = 1;
        int total = 0;
        for (int c = 0; c < ncomp; c++) {
            static const int f[] = {1, 1, 1, 2, 2, 4};   // no 3: with a 2 or 4 beside it the C ends with JERR_FRACT_SAMPLE_NOTIMPL
            k.sampf[c][0] = f[rndi(6)];
            k.sampf[c][1] = f[rndi(6)];
            total += k.sampf[c][0] * k.sampf[c][1];
        }
        if (total > 10)   // C_MAX_BLOCKS_IN_MCU: keep the MCU legal
            for (int c = 0; c < ncomp; c++) k.sampf[c][0] = k.sampf[c][1] = 1 + (c == 0 && rndi(2));
    }
    if (ncomp > 1 && rndi(6) == 0) {
        k.scans = 0;
        int c = 0;
        while (c < ncomp) {
            int n = rndi(2) ? 1 : rndr(1, ncomp - c);
            jpeg_scan_info &s = k.script[k.scans++];
            memset(&s, 0, sizeof s);
            s.comps_in_scan = n;
            for (int j = 0; j < n; j++) s.component_index[j] = c + j;
            s.Ss = 0; s.Se = 63; s.Ah = 0; s.Al = 0;
            c += n;
        }
    }
    if (rndi(8) == 0) k.jfif_minor = rndi(3);
    if (rndi(8) == 0) k.density = rndr(1, 300);
    k.marker = rndi(8) == 0;
    k.write_all = rndi(10) != 0;
    (void)i;
}

// ---- One side -----------------------------------------------------------------------------------------------------------
static uint64_t hv(uint64_t h, uint64_t v) { return mix(h ^ (v + 0x9e3779b97f4a7c15ull)); }

// The values a side computed, without pointers.
static uint64_t snapshot(j_compress_ptr c, int after_start)
{
    uint64_t h = 77;
    h = hv(h, c->image_width); h = hv(h, c->image_height); h = hv(h, c->input_components); h = hv(h, c->in_color_space);
    h = hv(h, c->data_precision); h = hv(h, c->num_components); h = hv(h, c->jpeg_color_space);
    for (int t = 0; t < NUM_QUANT_TBLS; t++)
        if (c->quant_tbl_ptrs[t]) { for (int i = 0; i < 64; i++) h = hv(h, c->quant_tbl_ptrs[t]->quantval[i]); h = hv(h, c->quant_tbl_ptrs[t]->sent_table); }
        else h = hv(h, 999);
    for (int t = 0; t < NUM_HUFF_TBLS; t++)
        for (int ac = 0; ac < 2; ac++) {
            JHUFF_TBL *ht = ac ? c->ac_huff_tbl_ptrs[t] : c->dc_huff_tbl_ptrs[t];
            if (ht) {   // huffval past the symbol count is never written (malloc's bytes): left out
                int n = 0;
                for (int i = 0; i < 17; i++) { h = hv(h, ht->bits[i]); if (i) n += ht->bits[i]; }
                for (int i = 0; i < n && i < 256; i++) h = hv(h, ht->huffval[i]);
                h = hv(h, ht->sent_table);
            }
            else h = hv(h, 998);
        }
    for (int i = 0; i < 16; i++) h = hv(h, c->arith_dc_L[i] | c->arith_dc_U[i] << 8 | c->arith_ac_K[i] << 16);
    h = hv(h, c->num_scans); h = hv(h, c->raw_data_in); h = hv(h, c->arith_code); h = hv(h, c->optimize_coding);
    h = hv(h, c->CCIR601_sampling); h = hv(h, c->smoothing_factor); h = hv(h, c->dct_method); h = hv(h, c->restart_interval);
    h = hv(h, c->restart_in_rows); h = hv(h, c->write_JFIF_header); h = hv(h, c->JFIF_major_version); h = hv(h, c->JFIF_minor_version);
    h = hv(h, c->density_unit); h = hv(h, c->X_density); h = hv(h, c->Y_density); h = hv(h, c->write_Adobe_marker);
    h = hv(h, c->next_scanline); h = hv(h, c->global_state);
    for (int ci = 0; ci < c->num_components; ci++) {
        jpeg_component_info *p = &c->comp_info[ci];
        h = hv(h, p->component_id); h = hv(h, p->h_samp_factor); h = hv(h, p->v_samp_factor); h = hv(h, p->quant_tbl_no);
        h = hv(h, p->dc_tbl_no); h = hv(h, p->ac_tbl_no);
        if (after_start) {
            h = hv(h, p->component_index); h = hv(h, p->width_in_blocks); h = hv(h, p->height_in_blocks); h = hv(h, p->DCT_scaled_size);
            h = hv(h, p->downsampled_width); h = hv(h, p->downsampled_height); h = hv(h, p->component_needed);
        }
    }
    if (after_start) {
        h = hv(h, c->progressive_mode); h = hv(h, c->max_h_samp_factor); h = hv(h, c->max_v_samp_factor); h = hv(h, c->total_iMCU_rows);
        h = hv(h, c->comps_in_scan); h = hv(h, c->MCUs_per_row); h = hv(h, c->MCU_rows_in_scan); h = hv(h, c->blocks_in_MCU);
        for (int i = 0; i < c->blocks_in_MCU && i < 10; i++) h = hv(h, c->MCU_membership[i]);
        h = hv(h, c->Ss); h = hv(h, c->Se); h = hv(h, c->Ah); h = hv(h, c->Al);
        // the MCU fields only of the components in the current scan: the others are not set yet (malloc's bytes in both)
        for (int i = 0; i < c->comps_in_scan; i++) {
            jpeg_component_info *p = c->cur_comp_info[i];
            h = hv(h, p - c->comp_info);
            h = hv(h, p->MCU_width); h = hv(h, p->MCU_height); h = hv(h, p->MCU_blocks); h = hv(h, p->MCU_sample_width);
            h = hv(h, p->last_col_width); h = hv(h, p->last_row_height);
        }
    }
    return h;
}

struct Result { uint64_t snap1, snap2, snap3; long warnings; int state; };

static void run_side(const Api &a, const Case &k, const unsigned char *pix, const char *file, Result &r)
{
    struct jpeg_compress_struct cinfo;
    struct jpeg_error_mgr jerr;
    memset(&cinfo, 0xcd, sizeof cinfo);   // the game's object is on the stack, uninitialised
    memset(&jerr, 0xcd, sizeof jerr);
    FILE *fp = fopen(file, "wb");
    if (!fp) { printf("cannot write %s\n", file); exit(2); }
    JSAMPROW *rows = (JSAMPROW *)malloc(sizeof(JSAMPROW) * (k.h ? k.h : 1));
    for (int i = 0; i < k.h; i++) rows[i] = (JSAMPROW)(pix + (size_t)i * k.w * k.comps);
    cinfo.err = a.std_error(&jerr);
    a.create(&cinfo, JPEG_LIB_VERSION, sizeof cinfo);
    a.stdio_dest(&cinfo, fp);
    cinfo.image_width = k.w;
    cinfo.image_height = k.h;
    cinfo.input_components = k.comps;
    cinfo.in_color_space = (J_COLOR_SPACE)k.in_cs;
    a.set_defaults(&cinfo);
    if (!k.game) {
        if (k.jpeg_cs >= 0) a.set_colorspace(&cinfo, (J_COLOR_SPACE)k.jpeg_cs);
        if (k.linear) a.set_linear_quality(&cinfo, k.quality, k.force_baseline);
        else if (k.quality != -1) a.set_quality(&cinfo, k.quality, k.force_baseline);
        cinfo.optimize_coding = k.optimize;
        cinfo.smoothing_factor = k.smoothing;
        cinfo.restart_interval = k.restart_interval;
        cinfo.restart_in_rows = k.restart_in_rows;
        if (k.samp)
            for (int c = 0; c < cinfo.num_components && c < 4; c++) {
                cinfo.comp_info[c].h_samp_factor = k.sampf[c][0];
                cinfo.comp_info[c].v_samp_factor = k.sampf[c][1];
            }
        if (k.scans) { cinfo.scan_info = k.script; cinfo.num_scans = k.scans; }
        if (k.jfif_minor >= 0) cinfo.JFIF_minor_version = (UINT8)k.jfif_minor;
        if (k.density >= 0) { cinfo.density_unit = 1; cinfo.X_density = (UINT16)k.density; cinfo.Y_density = (UINT16)(k.density + 1); }
    }
    cinfo.dct_method = (J_DCT_METHOD)k.dct;
    r.snap1 = snapshot(&cinfo, 0);
    a.start(&cinfo, k.write_all);
    r.snap2 = snapshot(&cinfo, 1);
    if (k.marker) {
        static const JOCTET text[] = "made by the jpeg difftest";
        a.write_marker(&cinfo, JPEG_APP0 + 5, text, sizeof text - 1);
    }
    if (!k.chunk)
        a.write_scanlines(&cinfo, rows, k.h);
    else
        for (int y = 0; y < k.h; y += k.chunk) {
            int n = k.h - y < k.chunk ? k.h - y : k.chunk;
            a.write_scanlines(&cinfo, rows + y, n);
        }
    a.finish(&cinfo);
    r.snap3 = snapshot(&cinfo, 0);
    r.warnings = jerr.num_warnings;
    r.state = cinfo.global_state;
    fclose(fp);
    a.destroy(&cinfo);
    free(rows);
}

static unsigned char *read_file(const char *name, size_t *n)
{
    FILE *f = fopen(name, "rb");
    if (!f) { *n = 0; return 0; }
    fseek(f, 0, SEEK_END);
    long len = ftell(f);
    fseek(f, 0, SEEK_SET);
    unsigned char *b = (unsigned char *)malloc(len ? len : 1);
    *n = fread(b, 1, len, f);
    fclose(f);
    return b;
}

static void describe(const Case &k)
{
    printf("  case: game %d, %dx%d comps %d, in_cs %d jpeg_cs %d, quality %d%s fb %d, dct %d, optimize %d, smoothing %d, restart %d/%d rows, "
           "samp %d, scans %d, jfif_minor %d density %d, marker %d, chunk %d, write_all %d, pattern %d\n",
           k.game, k.w, k.h, k.comps, k.in_cs, k.jpeg_cs, k.quality, k.linear ? " (linear)" : "", k.force_baseline, k.dct, k.optimize,
           k.smoothing, k.restart_interval, k.restart_in_rows, k.samp, k.scans, k.jfif_minor, k.density, k.marker, k.chunk, k.write_all, k.pattern);
}

// ---- The layout check ---------------------------------------------------------------------------------------------------
#define L(n, v) {n, v}
static const struct { const char *n; size_t v; } C_LAYOUT[] = {
#define F(f) L("compress." #f, offsetof(jpeg_compress_struct, f))
    L("compress.size", sizeof(jpeg_compress_struct)), F(err), F(mem), F(progress), F(client_data), F(is_decompressor), F(global_state),
    F(dest), F(image_width), F(image_height), F(input_components), F(in_color_space), F(input_gamma), F(data_precision),
    F(num_components), F(jpeg_color_space), F(comp_info), F(quant_tbl_ptrs), F(dc_huff_tbl_ptrs), F(ac_huff_tbl_ptrs), F(arith_dc_L),
    F(arith_dc_U), F(arith_ac_K), F(num_scans), F(scan_info), F(raw_data_in), F(arith_code), F(optimize_coding), F(CCIR601_sampling),
    F(smoothing_factor), F(dct_method), F(restart_interval), F(restart_in_rows), F(write_JFIF_header), F(JFIF_major_version),
    F(JFIF_minor_version), F(density_unit), F(X_density), F(Y_density), F(write_Adobe_marker), F(next_scanline), F(progressive_mode),
    F(max_h_samp_factor), F(max_v_samp_factor), F(total_iMCU_rows), F(comps_in_scan), F(cur_comp_info), F(MCUs_per_row),
    F(MCU_rows_in_scan), F(blocks_in_MCU), F(MCU_membership), F(Ss), F(Se), F(Ah), F(Al), F(master), F(main), F(prep), F(coef),
    F(marker), F(cconvert), F(downsample), F(fdct), F(entropy), F(script_space), F(script_space_size),
#undef F
#define F(f) L("error." #f, offsetof(jpeg_error_mgr, f))
    L("error.size", sizeof(jpeg_error_mgr)), F(error_exit), F(emit_message), F(output_message), F(format_message), F(reset_error_mgr),
    F(msg_code), F(msg_parm), F(trace_level), F(num_warnings), F(jpeg_message_table), F(last_jpeg_message), F(addon_message_table),
    F(first_addon_message), F(last_addon_message),
#undef F
#define F(f) L("dest." #f, offsetof(jpeg_destination_mgr, f))
    L("dest.size", sizeof(jpeg_destination_mgr)), F(next_output_byte), F(free_in_buffer), F(init_destination), F(empty_output_buffer),
    F(term_destination),
#undef F
#define F(f) L("progress." #f, offsetof(jpeg_progress_mgr, f))
    L("progress.size", sizeof(jpeg_progress_mgr)), F(pass_counter), F(pass_limit), F(completed_passes), F(total_passes),
#undef F
#define F(f) L("comp." #f, offsetof(jpeg_component_info, f))
    L("comp.size", sizeof(jpeg_component_info)), F(component_id), F(component_index), F(h_samp_factor), F(v_samp_factor),
    F(quant_tbl_no), F(dc_tbl_no), F(ac_tbl_no), F(width_in_blocks), F(height_in_blocks), F(DCT_scaled_size), F(downsampled_width),
    F(downsampled_height), F(component_needed), F(MCU_width), F(MCU_height), F(MCU_blocks), F(MCU_sample_width), F(last_col_width),
    F(last_row_height), F(quant_table), F(dct_table),
#undef F
    L("quant.size", sizeof(JQUANT_TBL)), L("quant.sent_table", offsetof(JQUANT_TBL, sent_table)),
    L("huff.size", sizeof(JHUFF_TBL)), L("huff.huffval", offsetof(JHUFF_TBL, huffval)), L("huff.sent_table", offsetof(JHUFF_TBL, sent_table)),
    L("scan.size", sizeof(jpeg_scan_info)), L("scan.Ss", offsetof(jpeg_scan_info, Ss)), L("scan.Al", offsetof(jpeg_scan_info, Al)),
};

static int layout_check()
{
    int n = (int)(sizeof C_LAYOUT / sizeof C_LAYOUT[0]), bad = 0, i;
    for (i = 0;; i++) {
        size_t v = 0;
        const unsigned char *name = rs_jpeg_layout(i, &v);
        if (!name)
            break;
        char nm[64];
        size_t len = rs_jpeg_layout_len(i);
        memcpy(nm, name, len);
        nm[len] = 0;
        if (i >= n || strcmp(nm, C_LAYOUT[i].n) != 0 || v != C_LAYOUT[i].v) {
            printf("layout: %s = %zu in Rust, %s = %zu in C\n", nm, v, i < n ? C_LAYOUT[i].n : "-", i < n ? C_LAYOUT[i].v : 0);
            bad++;
        }
    }
    if (i != n) { printf("layout: %d entries in Rust, %d in C\n", i, n); bad++; }
    printf("layout: %d fields compared, %d differ\n", n, bad);
    return bad;
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 2000;
    rng = argc > 2 ? strtoull(argv[2], 0, 10) : 1;
    int fault = argc > 3 ? atoi(argv[3]) : 0;
    if (layout_check())
        return 1;
    rs_jpeg_set_test_fault(fault);
    // quality_scaling over its whole domain
    for (int q = -10; q <= 120; q++)
        if (jpeg_quality_scaling(q) != rs_jpeg_quality_scaling(q)) { printf("quality_scaling(%d) differs\n", q); return 1; }
    // The three DCTs block by block, bit for bit: samples (-128..127, as forward_DCT gives them) and wider values
    {
        int bad[3] = {0, 0, 0};
        for (int b = 0; b < 300000; b++) {
            float fc[64], fr[64];
            int ic[64], ir[64], jc[64], jr[64];
            int wide = b % 4 == 3;
            for (int i = 0; i < 64; i++) {
                int v = wide ? rndr(-2048, 2047) : (b % 4 == 2 ? (rndi(2) ? 127 : -128) : rndr(-128, 127));
                fc[i] = fr[i] = wide && b % 8 == 7 ? (float)v * 0.37f + (float)rndi(1000) * 0.001f : (float)v;
                ic[i] = ir[i] = jc[i] = jr[i] = v;
            }
            jpeg_fdct_float(fc); rs_jpeg_fdct_float(fr);
            jpeg_fdct_islow(ic); rs_jpeg_fdct_islow(ir);
            jpeg_fdct_ifast(jc); rs_jpeg_fdct_ifast(jr);
            if (memcmp(fc, fr, sizeof fc)) bad[0]++;
            if (memcmp(ic, ir, sizeof ic)) bad[1]++;
            if (memcmp(jc, jr, sizeof jc)) bad[2]++;
        }
        printf("dct blocks: 300000 each, float %d, islow %d, ifast %d differ\n", bad[0], bad[1], bad[2]);
        if (bad[0] || bad[1] || bad[2]) { printf("case -1 differs (the DCT blocks)\n"); if (!fault) return 1; }
    }
    int diffs = 0, compared = 0, game = 0;
    uint64_t bytes = 0;
    for (int i = 0; i < cases; i++) {
        Case k;
        random_case(k, i);
        unsigned char *pix = make_picture(k);
        Result rc, rr;
        run_side(C_API, k, pix, "c.jpg", rc);
        // The game's cases also go through the public names, alternately to the C (RustHost=0) and the Rust (1)
        const Api *b = &RS_API;
        if (k.game && (i & 1)) { b = &PUB_API; rs_jpeg_set_test_rust_host((i >> 1) & 1); }
        run_side(*b, k, pix, "r.jpg", rr);
        size_t nc, nr;
        unsigned char *fc = read_file("c.jpg", &nc), *fr = read_file("r.jpg", &nr);
        compared++;
        game += k.game;
        bytes += nc;
        int same = nc == nr && memcmp(fc, fr, nc) == 0;
        if (!same || rc.snap1 != rr.snap1 || rc.snap2 != rr.snap2 || rc.snap3 != rr.snap3 || rc.warnings != rr.warnings || rc.state != rr.state) {
            diffs++;
            size_t at = 0;
            while (at < nc && at < nr && fc[at] == fr[at]) at++;
            if (diffs <= 5) {
                printf("case %d differs (%s side): files %zu / %zu bytes, first difference at %zu; snapshots %s %s %s; warnings %ld / %ld; state %d / %d\n",
                       i, b->name, nc, nr, at, rc.snap1 == rr.snap1 ? "=" : "!", rc.snap2 == rr.snap2 ? "=" : "!", rc.snap3 == rr.snap3 ? "=" : "!",
                       rc.warnings, rr.warnings, rc.state, rr.state);
                describe(k);
            }
            if (fault)
                break;
        }
        free(fc);
        free(fr);
        free(pix);
    }
    printf("at exit: %d differences in %d compared cases (%d with the game's settings, %llu bytes of JPEG), fault %d\n", diffs, compared, game,
           (unsigned long long)bytes, fault);
    return fault ? (diffs ? 0 : 1) : (diffs ? 1 : 0);
}
