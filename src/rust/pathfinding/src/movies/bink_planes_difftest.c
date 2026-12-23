// tools/rust-movies-difftest.mjs --planes (round 15, src/rust/notes/bink_decoder.md): FFmpeg's binkvideo and binkaudio_rdft (a
// black box, with the C++ host's swscale and swresample calls) against the Rust decoder: every Y/U/V plane of every frame, both
// surface types into a buffer with a wider pitch and an offset, and every 16-bit audio sample. Prints "bink planes: N differences"
// (video planes, surfaces, audio block sizes, audio samples with |diff| > 1); audio samples off by exactly 1 are counted apart.
//   bink_planes_difftest.exe <fault> <max frames, 0 all> <movie>...
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <libavformat/avformat.h>
#include <libavcodec/avcodec.h>
#include <libswscale/swscale.h>
#include <libswresample/swresample.h>
int bp_open(const unsigned char *p, size_t n, int fault);
int bp_decode(unsigned n);
const unsigned char *bp_plane(int p, int *stride);
void bp_rgb(int rgb24, unsigned char *dst, int pitch);
size_t bp_audio(short *out, size_t cap, int *blocks, size_t bcap, size_t *nb);

static long long g_diffs;
static int open_dec(AVFormatContext *fmt, int type, AVCodecContext **c) {
  int s = av_find_best_stream(fmt, type, -1, -1, NULL, 0); if (s < 0) return s;
  const AVCodec *cd = avcodec_find_decoder(fmt->streams[s]->codecpar->codec_id); *c = avcodec_alloc_context3(cd);
  avcodec_parameters_to_context(*c, fmt->streams[s]->codecpar); (*c)->thread_count = 1; avcodec_open2(*c, cd, NULL); return s;
}
int main(int argc, char **argv) {
  if (argc < 4) { fprintf(stderr, "usage: bink_planes_difftest <fault> <max frames> <movie>...\n"); return 2; }
  int fault = atoi(argv[1]), maxf = atoi(argv[2]);
  av_log_set_level(AV_LOG_ERROR);
  long long a1_total = 0, a_total = 0;
  for (int mi = 3; mi < argc; mi++) {
    const char *path = argv[mi];
    FILE *f = fopen(path, "rb"); if (!f) { printf("%s: missing\n", path); g_diffs++; continue; }
    fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET); unsigned char *buf = malloc(n); fread(buf, 1, n, f); fclose(f);
    int frames = bp_open(buf, n, fault);
    AVFormatContext *fmt = NULL; avformat_open_input(&fmt, path, NULL, NULL); avformat_find_stream_info(fmt, NULL);
    AVCodecContext *vc = NULL, *ac = NULL; int vs = open_dec(fmt, AVMEDIA_TYPE_VIDEO, &vc), as = open_dec(fmt, AVMEDIA_TYPE_AUDIO, &ac);
    SwrContext *sw = NULL; AVChannelLayout st; av_channel_layout_default(&st, 2);
    if (ac) { swr_alloc_set_opts2(&sw, &st, AV_SAMPLE_FMT_S16, ac->sample_rate, &ac->ch_layout, ac->sample_fmt, ac->sample_rate, 0, NULL); swr_init(sw); }
    size_t cap = 64u << 20; short *fa = malloc(cap * 2), *ra = malloc(cap * 2); int *fb = malloc(4 << 20), *rb = malloc(4 << 20);
    size_t fan = 0, fbn = 0, rbn = 0, ran = bp_audio(ra, cap, rb, 1 << 20, &rbn);
    AVPacket *pk = av_packet_alloc(); AVFrame *fr = av_frame_alloc();
    long long planes = 0, surf[2] = {0, 0}; int fi = 0, rustfail = 0, first = -1;
    while (av_read_frame(fmt, pk) >= 0 && !(maxf && fi >= maxf)) {
      if (pk->stream_index == as && ac && avcodec_send_packet(ac, pk) == 0)
        while (avcodec_receive_frame(ac, fr) == 0) { int oc = swr_get_out_samples(sw, fr->nb_samples); unsigned char *op[1] = { (unsigned char *)(fa + fan) };
          int got = swr_convert(sw, op, oc, (const unsigned char **)fr->extended_data, fr->nb_samples); if (fbn < (1 << 20)) fb[fbn++] = got; fan += (size_t)got * 2; }
      if (pk->stream_index == vs && avcodec_send_packet(vc, pk) == 0)
        while (avcodec_receive_frame(vc, fr) == 0) {
          int r = bp_decode(fi); if (r) rustfail++;
          long long b = 0;
          for (int p = 0; p < 3; p++) { int sd; const unsigned char *rp = bp_plane(p, &sd); int w = p ? fr->width / 2 : fr->width, h = p ? fr->height / 2 : fr->height;
            for (int y = 0; y < h; y++) b += memcmp(rp + (size_t)y * sd, fr->data[p] + (size_t)y * fr->linesize[p], w) != 0; }
          for (int s = 0; s < 2; s++) { int bpp = s ? 3 : 2, pitch = fr->width * bpp + 40; size_t nn = (size_t)pitch * (fr->height + 6);
            unsigned char *A = malloc(nn), *B = malloc(nn); memset(A, 0xcd, nn); memset(B, 0xcd, nn);
            struct SwsContext *c = sws_getContext(fr->width, fr->height, fr->format, fr->width, fr->height, s ? AV_PIX_FMT_BGR24 : AV_PIX_FMT_RGB565LE,
              s ? (SWS_BILINEAR | SWS_FULL_CHR_H_INT | SWS_ACCURATE_RND) : SWS_POINT, NULL, NULL, NULL);
            unsigned char *dd[4] = { A + 3 * pitch + 7 * bpp, 0, 0, 0 }; int dl[4] = { pitch, 0, 0, 0 };
            sws_scale(c, (const unsigned char *const *)fr->data, fr->linesize, 0, fr->height, dd, dl); sws_freeContext(c);
            bp_rgb(s, B + 3 * pitch + 7 * bpp, pitch); if (memcmp(A, B, nn)) surf[s]++; free(A); free(B); }
          if ((b || r) && first < 0) { first = fi; printf("DIFF %s frame %d: %lld plane rows differ, Rust decoder result %d\n", path, fi, b, r); }
          planes += b != 0 || r != 0; fi++;
        }
      av_packet_unref(pk);
    }
    // audio: block sizes, then the samples
    size_t bd = 0, m = fan < ran ? fan : ran, d1 = 0, dmore = 0; int maxd = 0;
    if (!maxf) { if (fbn != rbn) bd = (size_t)-1; else for (size_t k = 0; k < fbn; k++) bd += fb[k] != rb[k]; if (fan != ran) bd++; }
    for (size_t i = 0; i < m; i++) { int d = abs(fa[i] - ra[i]); if (d == 1) d1++; else if (d > 1) dmore++; if (d > maxd) maxd = d; }
    printf("%s: %d frames (header %d): %lld differ in the planes, RGB565 %lld, BGR24 %lld, Rust errors %d; audio %zu values in %zu blocks (Rust %zu in %zu), block sizes %s, "
           "samples off by 1: %zu (%.4f%%), by more: %zu, largest %d\n", path, fi, frames, planes, surf[0], surf[1], rustfail, fan, fbn, ran, rbn,
           bd == (size_t)-1 ? "DIFFERENT COUNTS" : bd ? "DIFFER" : "same", d1, m ? 100.0 * d1 / m : 0.0, dmore, maxd);
    g_diffs += planes + surf[0] + surf[1] + (bd != 0) + dmore;
    a1_total += d1; a_total += m;
    free(fa); free(ra); free(fb); free(rb); free(buf);
  }
  printf("audio, all movies: %lld of %lld samples off by exactly 1\n", a1_total, a_total);
  printf("bink planes: %lld differences\n", g_diffs);
  return g_diffs ? 1 : 0;
}
