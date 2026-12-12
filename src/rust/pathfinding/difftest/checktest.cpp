// The Rust pilot's check-mode test (docs/future/rust-port.md, 2026-12-12): runs the public names of the pathfinding
// geometry unit through src/decomp/modern/rust_pfgeom.cpp built with RUST_PFGEOM_CHECK, the game's own check wrapper,
// outside the game. exp_log prints to stdout. Built and run by tools/pfgeom-difftest.mjs --check-wrapper.
//
// With the plain Rust library: no "differs" line and 0 differences in the counters. With --features naive_f32 (the
// f32 experiment): "differs" lines and non-zero counters, and each public call still returns the C++ result. Exit
// code 0 when the wrapper returned the C++ result every time.
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include "engine/ai/pfgeom_rust.h"
#include "experimental/experimental.h"

void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    printf("log: ");
    vprintf(fmt, ap);
    printf("\n");
    va_end(ap);
}

avoid_obstacle avoid_obstacles[AVOID_NUM_OBSTACLES];
char avoid_obstacle_counts[PF_NUM_SIZES * PF_MAX_LAYERS];
char avoid_obstacle_counts_b[PF_NUM_SIZES * PF_MAX_LAYERS];
bool avoid_segment_hits_prim(const avoid_obstacle *, const vector2 *, const vector2 *, float) { return false; }

// The vector unit's other functions (never reached).
extern "C" void stub_frand() __asm__("_Z5frandv");
extern "C" void stub_frand_range() __asm__("_Z11frand_rangeff");
extern "C" void stub_m1() __asm__("_ZN6matrix16set_from_forwardERK7vector3");
extern "C" void stub_m2() __asm__("_ZN6matrix21set_from_unit_forwardERK7vector3");
extern "C" void stub_m3() __asm__("_ZN6matrixC1Efff");
extern "C" void stub_frand() { abort(); }
extern "C" void stub_frand_range() { abort(); }
extern "C" void stub_m1() { abort(); }
extern "C" void stub_m2() { abort(); }
extern "C" void stub_m3() { abort(); }

static int wrong;
#define EXPECT_CPP(what, got, want)                                                       \
    do {                                                                                  \
        if ((got) != (want)) { printf("WRONG: %s returned the Rust result\n", what); wrong++; } \
    } while (0)

int main()
{
    rust_pfgeom_frame();   // the start line and the atexit report

    // The f32-against-double case of tests.rs: true in the C++ (double), false in f32 arithmetic.
    vector2 a(0.0f, 0.0f), b(34.0f / 3.0f, 17.0f), p(426.0f / 7.0f, 639.0f / 7.0f);
    seg2d s = { &a, &b };
    EXPECT_CPP("seg2d_point_left_of", seg2d_point_left_of(&p, &s, 0), cpp_seg2d_point_left_of(&p, &s, 0));

    // Some rounding-sensitive arithmetic.
    for (int i = 1; i < 50; i++) {
        float x = i / 7.0f, x0 = 1.0f / 3.0f, y0 = i / 11.0f, x1 = 5.0f / 3.0f, y1 = 2.0f / 7.0f;
        float r = float_lerp_range(x, x0, y0, x1, y1), c = cpp_float_lerp_range(x, x0, y0, x1, y1);
        if (memcmp(&r, &c, 4)) { printf("WRONG: float_lerp_range returned the Rust result\n"); wrong++; }
        vector2 q0(i / 3.0f, -i / 7.0f), q1(-i / 9.0f, i / 5.0f), q2(i / 13.0f, i / 3.0f), q3(-i / 3.0f, -i / 11.0f);
        seg2d sa = { &q0, &q1 }, sb = { &q2, &q3 };
        vector2 o1(0, 0), o2(0, 0);
        int k1 = seg2d_segment_intersect(&sa, &sb, &o1);
        float d1 = seg2d_denom;
        int k2 = cpp_seg2d_segment_intersect(&sa, &sb, &o2);
        EXPECT_CPP("seg2d_segment_intersect", k1, k2);
        if (memcmp(&o1, &o2, sizeof o1) || memcmp(&d1, &seg2d_denom, 4)) { printf("WRONG: seg2d_segment_intersect left the Rust out / globals\n"); wrong++; }
        float t1 = 0, u1 = 0, t2 = 0, u2 = 0;
        bool b1 = seg2d_intersect_params(&q0, &q1, &q2, &q3, &t1, &u1), b2 = cpp_seg2d_intersect_params(&q0, &q1, &q2, &q3, &t2, &u2);
        EXPECT_CPP("seg2d_intersect_params", b1, b2);
        if (memcmp(&t1, &t2, 4) || memcmp(&u1, &u2, 4)) { printf("WRONG: seg2d_intersect_params left the Rust t / u\n"); wrong++; }
    }
    pf_select_graph(1, 2);
    if (pf_cur_graph != &pf_graphs[1][2] || pf_cur_size != 1 || pf_cur_layer != 2) { printf("WRONG: pf_select_graph\n"); wrong++; }
    printf("checktest: %d wrong results\n", wrong);
    return wrong ? 1 : 0;   // the atexit report follows
}
