// unnamed_poly_split_0x55f110.cpp - Sum.exe v1.40, code 0x55f110-0x55fc6f: multipass polygons cut along
// the section lines of bitmaps larger than the card's texture size, and the section lookup the back ends
// use (vsdk\gr in sum.symbols). The file name is a placeholder: no path string, no strings.tbl block.
// Written from the Sum.exe disassembly (tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966).
// Confidence per function: exact = expect identical code, likely = same semantics, small layout risk,
// unsure = the source shape is a guess.
//
// Unit range (decomp66 NOTES.md): after the slider unit (0x55f10b), before the vfx dummy code (0x55fc70).
// .bss 0x2f8f750-0x2f91a5b (after the ds3d object's 0x2f8f749), no .data. Built without inline expansion
// (float_min / float_max, imax and the vector3 operators are calls).

#include <math.h>
#include "vsdk/gr/unnamed_poly_split_0x55f110.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/math/vector.h"
#ifdef RUST_GR3D
#include "engine/rust/gr3d_rust.h"
#endif

// ---- .bss -------------------------------------------------------------------------------------------
#ifdef RUST_DATA_GR_AUTO   // data-to-rust
extern gr_poly_split_rec *gr_poly_split_free_list;
extern gr_poly_split_rec gr_poly_split_pool[GR_POLY_SPLIT_POOL];
extern gr_poly_split_rec *gr_poly_split_active_list;
#else
gr_poly_split_rec *gr_poly_split_free_list;          // 0x2f8f750
gr_poly_split_rec gr_poly_split_pool[GR_POLY_SPLIT_POOL];   // 0x2f8f758
gr_poly_split_rec *gr_poly_split_active_list;        // 0x2f91a58
#endif   // data-to-rust

#ifndef RUST_GR3D_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_GR3D // the Rust port: this body is the C++ reference (engine/rust/gr3d_rust.h)
#define gr_poly_split_sections_draw cpp_gr_poly_split_sections_draw
#endif
// 0x55f110  Confidence: likely (the list code is vsdk.h's plist macros; the pool's free list is built in a
// local first). A piece is cut while a section line crosses it; the scan restarts nowhere, it continues
// with the second half.
void gr_poly_split_sections_draw(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    gr_poly_split_rec *head;
    gr_poly_split_rec *r;
    gr_poly_split_rec *p;
    gr_poly_split_rec *a;
    gr_poly_split_rec *b;
    int bw, bh;
    float step;
    float lo, hi, c;
    float line;
    int first, last;
    int i, j, k, axis;

    head = NULL;
    for (r = gr_poly_split_pool; r < gr_poly_split_pool + GR_POLY_SPLIT_POOL; r++)
        plist_append(head, r);
    gr_poly_split_free_list = head;
    p = gr_poly_split_free_list;
    plist_remove(gr_poly_split_free_list, p);
    gr_poly_split_active_list = NULL;
    plist_append(gr_poly_split_active_list, p);
    p->nv = nv;
    for (i = 0; i < nv; i++)
        p->verts[i] = verts[i];
    for (i = 0; i < npasses; i++) {
        if (!passes[i].sectioned)
            continue;
        bm_get_dimensions(passes[i].bitmap, &bw, &bh);
        for (axis = 0; axis < 2; axis++) {
            if (axis == 0) {
                step = 256.0f / bw;
                if (!(step < 1.0f))
                    continue;
                c = verts[0]->pass[i].u;
            } else {
                step = 256.0f / bh;
                if (!(step < 1.0f))
                    continue;
                c = verts[0]->pass[i].v;
            }
            hi = c;
            lo = c;
            for (j = 1; j < nv; j++) {
                if (axis == 0)
                    c = verts[j]->pass[i].u;
                else
                    c = verts[j]->pass[i].v;
                lo = float_min(lo, c);
                hi = float_max(hi, c);
            }
            first = (int)ceil(lo / step);
            last = (int)floor(hi / step);
            for (k = first; k <= last; k++) {
                line = k * step;
                p = gr_poly_split_active_list;
                while (p != NULL) {
                    a = gr_poly_split_free_list;
                    b = a->next != a ? a->next : NULL;
                    if (a == NULL || b == NULL)
                        return;
                    if (gr_poly_split_at_tex_line(p, a, b, npasses, passes, i, axis, line)) {
                        plist_remove(gr_poly_split_free_list, a);
                        plist_remove(gr_poly_split_free_list, b);
                        a->next = p->next;
                        a->prev = p;
                        p->next->prev = a;
                        p->next = a;
                        b->next = a;
                        b->prev = p;
                        p->next->prev = b;
                        p->next = b;
                        plist_remove(gr_poly_split_active_list, p);
                        p = a;
                    } else {
                        p = p->next;
                        if (p == gr_poly_split_active_list)
                            break;
                    }
                }
            }
        }
    }
    p = gr_poly_split_active_list;
    while (p != NULL) {
        gr_tmapper_multipass(p->nv, p->verts, npasses, passes);
        p = p->next;
        if (p == gr_poly_split_active_list)
            break;
    }
}
#ifdef RUST_GR3D
#undef gr_poly_split_sections_draw
#endif

#ifdef RUST_GR3D // the Rust port: this body is the C++ reference (engine/rust/gr3d_rust.h)
#define gr_poly_split_at_tex_line cpp_gr_poly_split_at_tex_line
#endif
// 0x55f580  Confidence: exact (D21400: the indices zeroed by one chained assignment, the nearest vertex
// stored straight into e2a / e2b before the corner test, bestd through a pointer). Two crossed edges, or one crossed edge and the
// vertex nearest the line (when the line runs through a corner), give the cut; a goes from the first
// edge's end to the second edge, b the other way round, each closed by the two new vertices.
bool gr_poly_split_at_tex_line(gr_poly_split_rec *p, gr_poly_split_rec *a, gr_poly_split_rec *b, int npasses,
                               gr_tmapper_pass *passes, int pass, int axis, float line)
{
    int crossings, e1a, e1b, e2a, e2b;
    e1a = e1b = e2a = e2b = crossings = 0;      // D21400: one chain (store order and frame slots)
    int j, k;
    int best;
    float bestd;
    float d;
    float c0, c1;
    float t1, t2;
    gr_multipass_vertex *n1;
    gr_multipass_vertex *n2;

    for (j = 0; j < p->nv; j++) {
        k = (j + 1) % p->nv;
        if (axis == 0) {
            c0 = p->verts[j]->pass[pass].u;
            c1 = p->verts[k]->pass[pass].u;
        } else {
            c0 = p->verts[j]->pass[pass].v;
            c1 = p->verts[k]->pass[pass].v;
        }
        if (float_strictly_between(c0, c1, line)) {
            if (crossings == 0) {
                e1a = j;
                e1b = k;
            } else if (crossings == 1) {
                e2a = j;
                e2b = k;
            }
            crossings++;
        }
    }
    if (crossings == 0)
        return false;
    if (crossings < 2) {
        float *bp = &bestd;                     // D21400: keeps best in a register
        best = -1;
        *bp = 3.4028235e38f;
        for (j = 0; j < p->nv; j++) {
            if (axis == 0)
                d = (float)fabs(p->verts[j]->pass[pass].u - line);
            else
                d = (float)fabs(p->verts[j]->pass[pass].v - line);
            if (d < *bp) {
                *bp = d;
                best = j;
            }
        }
        e2a = best;
        e2b = (best + 1) % p->nv;
        if (e2a == e1a || e2a == e1b || e2b == e1a || e2b == e1b)
            return false;
    }
    if (axis == 0) {
        t1 = (line - p->verts[e1a]->pass[pass].u) / (p->verts[e1b]->pass[pass].u - p->verts[e1a]->pass[pass].u);
        t2 = (line - p->verts[e2a]->pass[pass].u) / (p->verts[e2b]->pass[pass].u - p->verts[e2a]->pass[pass].u);
    } else {
        t1 = (line - p->verts[e1a]->pass[pass].v) / (p->verts[e1b]->pass[pass].v - p->verts[e1a]->pass[pass].v);
        t2 = (line - p->verts[e2a]->pass[pass].v) / (p->verts[e2b]->pass[pass].v - p->verts[e2a]->pass[pass].v);
    }
    n1 = gr_poly_split_edge_vertex(p->verts[e1a], p->verts[e1b], t1, npasses, passes);
    n2 = gr_poly_split_edge_vertex(p->verts[e2a], p->verts[e2b], t2, npasses, passes);
    if (axis == 0) {
        n1->pass[pass].u = line;
        n2->pass[pass].u = line;
    } else {
        n1->pass[pass].v = line;
        n2->pass[pass].v = line;
    }
    a->nv = 0;
    for (j = 0; j < p->nv; j++) {
        k = (e1b + j) % p->nv;
        if (k == e2b)
            break;
        a->verts[a->nv] = p->verts[k];
        a->nv++;
    }
    a->verts[a->nv] = n2;
    a->nv++;
    a->verts[a->nv] = n1;
    a->nv++;
    b->nv = 0;
    for (j = 0; j < p->nv; j++) {
        k = (e2b + j) % p->nv;
        if (k == e1b)
            break;
        b->verts[b->nv] = p->verts[k];
        b->nv++;
    }
    b->verts[b->nv] = n1;
    b->nv++;
    b->verts[b->nv] = n2;
    b->nv++;
    return true;
}
#ifdef RUST_GR3D
#undef gr_poly_split_at_tex_line
#endif

#ifdef RUST_GR3D // the Rust port: this body is the C++ reference (engine/rust/gr3d_rust.h)
#define float_strictly_between cpp_float_strictly_between
#endif
// 0x55f8b0  Confidence: exact (float_min / float_max out of line, D4004).
bool float_strictly_between(float a, float b, float x)
{
    float lo = float_min(a, b);
    float hi = float_max(a, b);
    if (x > lo && x < hi)
        return true;
    return false;
}
#ifdef RUST_GR3D
#undef float_strictly_between
#endif

#ifdef RUST_GR3D // the Rust port: this body is the C++ reference (engine/rust/gr3d_rust.h)
#define gr_poly_split_edge_vertex cpp_gr_poly_split_edge_vertex
#endif
// 0x55f900  Confidence: likely (the colour bytes are converted to float before the lerps, as in
// gr_clip_edge; D24703: a->pass[i] / b->pass[i] / n->pass[i] indexed in place, no pass pointer locals,
// gives the binary's induction pointers; only the load of b's red byte is scheduled one place later).
gr_multipass_vertex *gr_poly_split_edge_vertex(gr_multipass_vertex *a, gr_multipass_vertex *b, float t,
                                               int npasses, gr_tmapper_pass *passes)
{
    gr_multipass_vertex *n = gr_poly_alloc_clip_vertex();
    float r, g, bl, al;
    int i;

    *(vector3 *)n->v = (*(vector3 *)b->v - *(vector3 *)a->v) * t + *(vector3 *)a->v;
    n->v->codes = 0;
    n->v->flags = 0;
    gr_project_vertex(n->v);
    for (i = 0; i < npasses; i++) {
        if (passes[i].enabled) {
            n->pass[i].u = (b->pass[i].u - a->pass[i].u) * t + a->pass[i].u;
            n->pass[i].v = (b->pass[i].v - a->pass[i].v) * t + a->pass[i].v;
        }
        if (passes[i].vertex_color) {
            r = a->pass[i].r;
            g = a->pass[i].g;
            bl = a->pass[i].b;
            n->pass[i].r = (ubyte)(int)((b->pass[i].r - r) * t + r);
            n->pass[i].g = (ubyte)(int)((b->pass[i].g - g) * t + g);
            n->pass[i].b = (ubyte)(int)((b->pass[i].b - bl) * t + bl);
        }
        if (passes[i].vertex_alpha) {
            al = a->pass[i].a;
            n->pass[i].a = (ubyte)(int)((b->pass[i].a - al) * t + al);
        }
    }
    return n;
}
#ifdef RUST_GR3D
#undef gr_poly_split_edge_vertex
#endif
#endif // RUST_GR3D_RETIRED

// 0x55fb00  Confidence: exact. The section of the bitmap (in card-sized pieces) that holds the polygon's
// mean uv, and the uv offset and scale into it. The bitmap size is clamped in place (bw / bh hold the
// imax results; D16201). LOGIC FIX (D16201): the scales are bitmap size / card size (0x55fc1e and
// 0x55fc3c: fdiv st, st(1) with st = the bitmap size), not the inverse.
int gr_poly_get_section(int nv, gr_multipass_vertex **verts, int pass, int bm, float *u_offset,
                        float *v_offset, float *u_scale, float *v_scale)
{
    int bw, bh;
    int cols, rows;
    int col, row;
    float su, sv;
    float n;
    int i;

    bm_get_dimensions(bm, &bw, &bh);
    bw = imax(bw, gr_screen.max_bitmap_w);
    bh = imax(bh, gr_screen.max_bitmap_h);
    su = 0.0f;
    sv = 0.0f;
    for (i = 0; i < nv; i++) {
        gr_multipass_vertex *v = verts[i];
        su += v->pass[pass].u;
        sv += v->pass[pass].v;
    }
    cols = (gr_screen.max_bitmap_w + bw - 1) / gr_screen.max_bitmap_w;
    n = (float)nv;
    rows = (gr_screen.max_bitmap_h + bh - 1) / gr_screen.max_bitmap_h;
    col = (int)floor(su / n * bw / gr_screen.max_bitmap_w);
    row = (int)floor(sv / n * bh / gr_screen.max_bitmap_h);
    *u_offset = (float)col * gr_screen.max_bitmap_w / bw;
    *u_scale = (float)bw / gr_screen.max_bitmap_w;
    *v_offset = (float)row * gr_screen.max_bitmap_h / bh;
    *v_scale = (float)bh / gr_screen.max_bitmap_h;
    return abs(row) % rows * cols + abs(col) % cols;
}
