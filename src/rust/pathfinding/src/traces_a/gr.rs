//! GrTrace in Rust (modern/gr_trace.cpp, round 6's pilot gr_hash; the reference stays compiled as cpp_grt_*): a hash of
//! every call the game makes into the renderer back end, per game frame. Same keys, same file, same lines; under
//! RustTraces=2 the file has ".rs" before the extension. vk_dispatch.cpp's entry points reach this through the glue
//! (modern/rust_traces_a.cpp) at depth 0 only, as they reach the C++ writer.
#![allow(static_mut_refs)]

use core::ffi::c_char;

use super::fields::*;
use super::out::{self, fold32, Fixed, Fnv, Sink, FNV_BASIS, FNV_PRIME};
use super::sys::{self, Out};

pub const K_STATE: i32 = 0;
pub const K_SET_MODE: i32 = 9;
pub const K_TCACHE_SET: i32 = 5;
pub const K_PAGE_IN: i32 = 10;
pub const K_SET_BITMAP: i32 = 11;
pub const K_APPLY_TINT: i32 = 17;
pub const K_BITMAP: i32 = 18;
pub const K_LINE: i32 = 20;
pub const K_LINE_3D: i32 = 21;
pub const K_TMAPPER: i32 = 22;
pub const K_READ_BACK: i32 = 23;
pub const K_SET_FOG: i32 = 24;
pub const K_SET_AA: i32 = 25;
pub const K_LEVEL: i32 = 28;
pub const K_MESH: i32 = 29;
pub const K_COUNT: usize = 30;
static NAMES: [&[u8]; K_COUNT] = [
    b"state", b"tcache_close", b"texture_init", b"tcache_flush", b"tcache_frame", b"tcache_set", b"mark_dirty",
    b"tcache_free", b"get_mode", b"set_mode", b"page_in", b"set_bitmap", b"close", b"flip", b"clear", b"zclear",
    b"set_viewport", b"apply_tint", b"bitmap", b"set_color", b"line", b"line_3d", b"tmapper", b"read_back", b"set_fog",
    b"set_aa", b"init_context", b"init", b"level", b"mesh",
];

const STATE_A: usize = 0x3c - 0x2c;
const STATE_B: usize = 0xa0 - 0x44;

struct Gr {
    on: i32, // -1: the keys not read yet; 0 off; 1 on
    file: Out,
    last: i32,
    before_epoch: i32,
    calls_all: i32,
    dump_from: i32,
    dump_to: i32,
    epoch_seen: i32,
    frame: Fnv,
    call: Fnv,
    saved: Fnv,
    frame_calls: i32,
    kind_n: [i32; K_COUNT],
    kind_h: [u64; K_COUNT],
    cur_kind: i32,
    dumping: bool,
    det: Fixed<640>,
    last_state: [u8; STATE_A + STATE_B],
    have_state: bool,
    state_epoch: i32,
    fault: i32,
}

static mut G: Gr = Gr {
    on: -1,
    file: Out::none(),
    last: 0,
    before_epoch: 0,
    calls_all: 0,
    dump_from: -1,
    dump_to: -1,
    epoch_seen: -1,
    frame: Fnv { h: 0 },
    call: Fnv { h: 0 },
    saved: Fnv { h: 0 },
    frame_calls: 0,
    kind_n: [0; K_COUNT],
    kind_h: [0; K_COUNT],
    cur_kind: 0,
    dumping: false,
    det: Fixed::new(),
    last_state: [0; STATE_A + STATE_B],
    have_state: false,
    state_epoch: -1,
    fault: 0,
};

unsafe fn init() {
    let g = &mut G;
    g.on = 0;
    if !super::table_ok() {
        return;
    }
    if sys::ta_host() == 0 || sys::ini(cs!("GrTrace"), 0) == 0 {
        return;
    }
    g.fault = sys::fault();
    g.last = sys::ini(cs!("GrTraceLast"), 0);
    g.before_epoch = sys::ini(cs!("GrTraceBeforeEpoch"), 0);
    g.calls_all = sys::ini(cs!("GrTraceCalls"), 0);
    g.dump_from = sys::ini(cs!("GrTraceDumpFrom"), -1);
    g.dump_to = sys::ini(cs!("GrTraceDumpTo"), -1);
    let mut name = [0u8; 260];
    sys::ta_ini_str(cs!("Debug"), cs!("GrTraceFile"), cs!("agent\\grtrace.txt"), name.as_mut_ptr() as *mut c_char, 260);
    let mut path = [0u8; 260];
    sys::trace_path(&name, true, false, &mut path);
    let mut lb = Fixed::<512>::new();
    if !g.file.open(path.as_ptr() as *const c_char, 1 << 20) {
        lb.put(b"gr trace (rust writer): cannot write ");
        lb.put(sys::cstr_bytes(path.as_ptr() as *const c_char));
        sys::log(&lb);
        return;
    }
    g.file.put(b"# grtrace 1\n");
    lb.put(b"gr trace (rust writer): ");
    lb.put(sys::cstr_bytes(path.as_ptr() as *const c_char));
    sys::log(&lb);
    g.frame.reset();
    if g.fault == 1 {
        g.frame.h ^= 1; // (fault 1, planted: a wrong seed of every frame's hash)
    }
    g.on = 1;
}

unsafe fn recording() -> bool {
    let g = &mut G;
    if g.on < 0 {
        init();
    }
    if g.on <= 0 {
        return false;
    }
    if sys::ta_gl_shim_mode() == 2 {
        return false;
    }
    let epochs = gi(G_EXP_EPOCHS);
    if epochs == 0 && g.before_epoch == 0 {
        return false;
    }
    if g.last > 0 && gi(G_EXP_FRAME) > g.last {
        return false;
    }
    if epochs != g.state_epoch {
        g.state_epoch = epochs;
        g.have_state = false;
    }
    true
}

unsafe fn begin_raw(kind: i32) {
    let g = &mut G;
    g.cur_kind = kind;
    g.call.reset();
    g.call.i(kind);
    g.det.clear();
}

/// The readable arguments (only while dumping).
macro_rules! det {
    ($($e:expr);* $(;)?) => {{
        if G.dumping {
            let o = &mut G.det;
            $( $e(o); )*
        }
    }};
}

unsafe fn begin(kind: i32) {
    let g = &mut G;
    let frame = gi(G_EXP_FRAME);
    g.dumping = g.calls_all != 0 || (frame >= g.dump_from && frame <= g.dump_to);
    let mut st = [0u8; STATE_A + STATE_B];
    let s = ga(G_GR_SCREEN);
    core::ptr::copy_nonoverlapping(s.add(0x2c), st.as_mut_ptr(), STATE_A);
    core::ptr::copy_nonoverlapping(s.add(0x44), st.as_mut_ptr().add(STATE_A), STATE_B);
    if !g.have_state || st != g.last_state {
        g.last_state = st;
        g.have_state = true;
        begin_raw(K_STATE);
        g.call.bytes(&st);
        if g.dumping {
            let o = &mut g.det;
            o.put(b" off ");
            out::d(o, gi(GS_OFFSET_X) as i64);
            o.put(b",");
            out::d(o, gi(GS_OFFSET_Y) as i64);
            o.put(b" clip ");
            out::d(o, gi(GS_CLIP_LEFT) as i64);
            o.put(b",");
            out::d(o, gi(GS_CLIP_TOP) as i64);
            o.put(b",");
            out::d(o, gi(GS_CLIP_RIGHT) as i64);
            o.put(b",");
            out::d(o, gi(GS_CLIP_BOTTOM) as i64);
            o.put(b" wh ");
            out::d(o, gi(GS_CLIP_WIDTH) as i64);
            o.put(b",");
            out::d(o, gi(GS_CLIP_HEIGHT) as i64);
            o.put(b" color ");
            out::d(o, gi(GC_R) as i64);
            o.put(b",");
            out::d(o, gi(GC_G) as i64);
            o.put(b",");
            out::d(o, gi(GC_B) as i64);
            o.put(b",");
            out::d(o, gi(GC_A) as i64);
            o.put(b" tex ");
            out::d(o, gi(GS_TEXTURE) as i64);
            o.put(b",");
            out::d(o, gi(GS_TEXTURE_2) as i64);
            o.put(b" fog ");
            out::d(o, gt(GS_FOG_ENABLED) as i64);
            o.put(b" ");
            out::d(o, gi(GF_R) as i64);
            o.put(b",");
            out::d(o, gi(GF_G) as i64);
            o.put(b",");
            out::d(o, gi(GF_B) as i64);
            o.put(b" ");
            out::gf(o, gf(GS_FOG_NEAR));
            o.put(b",");
            out::gf(o, gf(GS_FOG_FAR));
            o.put(b" tint ");
            out::d(o, gt(GS_TINT_ENABLED) as i64);
            o.put(b" ");
            out::gf(o, gf(GS_TINT_R));
            o.put(b",");
            out::gf(o, gf(GS_TINT_G));
            o.put(b",");
            out::gf(o, gf(GS_TINT_B));
        }
        end();
    }
    begin_raw(kind);
}

unsafe fn end() {
    let g = &mut G;
    let h = g.call.h;
    g.frame.u64(h);
    let k = g.cur_kind as usize;
    g.kind_n[k] += 1;
    g.kind_h[k] = (g.kind_h[k] ^ h).wrapping_mul(FNV_PRIME);
    if g.dumping {
        let f = &mut g.file;
        f.put(b"C ");
        out::d(f, gi(G_EXP_FRAME) as i64);
        f.put(b" ");
        out::d(f, g.frame_calls as i64);
        f.put(b" ");
        f.put(NAMES[k]);
        f.put(b" ");
        out::x(f, h, 16);
        let n = g.det.n;
        f.put(&g.det.b[..n]);
        f.put(b"\n");
    }
    g.frame_calls += 1;
}

unsafe fn part_begin() {
    let g = &mut G;
    g.saved = g.call;
    g.call.reset();
}
unsafe fn part_end(label: &[u8]) {
    let g = &mut G;
    let p = g.call.h;
    g.call = g.saved;
    g.call.u64(p);
    if g.dumping {
        let o = &mut g.det;
        o.put(b" ");
        o.put(label);
        o.put(b":");
        out::x(o, fold32(p) as u64, 8);
    }
}

/// grt_bm_name
unsafe fn bm_name(bm: i32) -> *const u8 {
    if bm < 0 || bm as i64 >= v(K_MAX_BITMAPS) {
        return b"-\0".as_ptr();
    }
    let n = sys::ta_bm_filename(bm) as *const u8;
    if !n.is_null() && *n != 0 {
        n
    } else {
        b"?\0".as_ptr()
    }
}

/// A word for the C lines: printable, no spaces, at most cap - 1 characters.
unsafe fn word<S: Sink>(o: &mut S, n: *const u8, cap: usize) {
    let mut w = [0u8; 48];
    let mut k = 0;
    while *n.add(k) != 0 && k < cap - 1 {
        let c = *n.add(k);
        w[k] = if c <= b' ' || c >= 0x7f { b'_' } else { c };
        k += 1;
    }
    o.put(&w[..k]);
}

/// A bitmap by name and size, and an animated one's frame.
unsafe fn bm(bm: i32) {
    let g = &mut G;
    g.call.i(if bm < 0 { -1 } else { 0 });
    if bm < 0 || bm as i64 >= v(K_MAX_BITMAPS) {
        return;
    }
    g.call.s_cstr(bm_name(bm));
    let (mut w, mut h) = (0i32, 0i32);
    sys::ta_bm_dimensions(bm, &mut w, &mut h);
    g.call.i(w);
    g.call.i(h);
    let anim = sys::ta_bm_anim_frame(bm);
    if anim > 0 {
        g.call.i(anim);
    }
    if g.dumping {
        let o = &mut g.det;
        o.put(b" bm ");
        out::d(o, bm as i64);
        o.put(b":");
        word(o, bm_name(bm), 48);
        o.put(b":");
        out::d(o, w as i64);
        o.put(b"x");
        out::d(o, h as i64);
        if anim > 0 {
            o.put(b" frame ");
            out::d(o, anim as i64);
        }
    }
}

unsafe fn mode(m: u32) {
    let g = &mut G;
    g.call.i(m as i32);
    if g.dumping {
        g.det.put(b" mode ");
        out::x(&mut g.det, m as u64, 0);
    }
}

unsafe fn view() {
    let g = &mut G;
    g.call.raw(ga(G_VIEW_POS), size(G_VIEW_POS));
    g.call.raw(ga(G_VIEW_MATRIX), size(G_VIEW_MATRIX));
    g.call.f(gf(G_PROJ_XMUL));
    g.call.f(gf(G_PROJ_YMUL));
    g.call.i(gt(G_FAR_CLIP_ON) as i32);
    g.call.f(gf(G_FAR_CLIP_Z));
}

#[no_mangle]
pub unsafe extern "C" fn rs_gr_trace_on() -> i32 {
    if G.on < 0 {
        init();
    }
    G.on
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_simple(kind: i32) {
    if !recording() {
        return;
    }
    begin(kind);
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_tcache_set(b: i32, stage: i32) {
    if !recording() {
        return;
    }
    begin(K_TCACHE_SET);
    bm(b);
    G.call.i(stage);
    det!(|o: &mut Fixed<640>| o.put(b" stage "); |o: &mut Fixed<640>| out::d(o, stage as i64));
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_bm_call(kind: i32, b: i32) {
    if !recording() {
        return;
    }
    begin(kind);
    bm(b);
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_set_mode(m: u32) {
    if !recording() {
        return;
    }
    begin(K_SET_MODE);
    mode(m);
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_page_in(b: i32, stage: i32) {
    if !recording() {
        return;
    }
    begin(K_PAGE_IN);
    bm(b);
    G.call.i(stage);
    det!(|o: &mut Fixed<640>| o.put(b" stage "); |o: &mut Fixed<640>| out::d(o, stage as i64));
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_set_bitmap(m: u32, b: i32, stage: i32) {
    if !recording() {
        return;
    }
    begin(K_SET_BITMAP);
    mode(m);
    bm(b);
    G.call.i(stage);
    det!(|o: &mut Fixed<640>| o.put(b" stage "); |o: &mut Fixed<640>| out::d(o, stage as i64));
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_apply_tint(rgb: *const u8) {
    if !recording() {
        return;
    }
    begin(K_APPLY_TINT);
    if !rgb.is_null() {
        G.call.raw(rgb, 3);
        if G.dumping {
            let o = &mut G.det;
            o.put(b" rgb ");
            out::d(o, *rgb as i64);
            o.put(b",");
            out::d(o, *rgb.add(1) as i64);
            o.put(b",");
            out::d(o, *rgb.add(2) as i64);
        }
    }
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_bitmap(b: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, m: u32) {
    if !recording() {
        return;
    }
    begin(K_BITMAP);
    for v in [x, y, w, h, sx, sy, sw, sh] {
        G.call.i(v);
    }
    if G.dumping {
        let o = &mut G.det;
        o.put(b" at ");
        out::d(o, x as i64);
        o.put(b",");
        out::d(o, y as i64);
        o.put(b" ");
        out::d(o, w as i64);
        o.put(b"x");
        out::d(o, h as i64);
        o.put(b" src ");
        out::d(o, sx as i64);
        o.put(b",");
        out::d(o, sy as i64);
        o.put(b" ");
        out::d(o, sw as i64);
        o.put(b"x");
        out::d(o, sh as i64);
    }
    bm(b);
    mode(m);
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_line(x1: f32, y1: f32, x2: f32, y2: f32, m: u32) {
    if !recording() {
        return;
    }
    begin(K_LINE);
    G.call.f(x1);
    G.call.f(y1);
    G.call.f(x2);
    G.call.f(y2);
    if G.dumping {
        let o = &mut G.det;
        o.put(b" ");
        out::gf(o, x1);
        o.put(b",");
        out::gf(o, y1);
        o.put(b" ");
        out::gf(o, x2);
        o.put(b",");
        out::gf(o, y2);
    }
    mode(m);
    end();
}

/// The fields of a projected vertex the OpenGL back end reads.
unsafe fn vertex(v: *const u8, multi: bool, idx: i32) {
    let g = &mut G;
    if v.is_null() {
        g.call.i(-1);
        return;
    }
    let fl = ri(v, V_FLAGS1A);
    let (sx, sy, z) = (rf(v, V_SX), rf(v, V_SY), rf(v, V_Z));
    g.call.f(sx);
    g.call.f(sy);
    g.call.f(z);
    g.call.i(fl);
    if fl & 1 != 0 {
        g.call.f(rf(v, V_U));
        g.call.f(rf(v, V_V));
        g.call.f(rf(v, V_SW));
    }
    if fl & 4 != 0 {
        g.call.i(ri(v, V_R));
        g.call.i(ri(v, V_G));
        g.call.i(ri(v, V_B));
    }
    if fl & 8 != 0 {
        g.call.i(ri(v, V_A));
    }
    if multi {
        g.call.f(rf(v, V_U2));
        g.call.f(rf(v, V_V2));
    }
    if idx < 4 && g.dumping {
        let o = &mut g.det;
        o.put(b" v");
        out::d(o, idx as i64);
        o.put(b" ");
        out::gf(o, sx);
        o.put(b",");
        out::gf(o, sy);
        o.put(b",");
        out::gf(o, z);
        o.put(b" f");
        out::x(o, fl as u32 as u64, 0);
        if fl & 1 != 0 {
            o.put(b" uv ");
            out::gf(o, rf(v, V_U));
            o.put(b",");
            out::gf(o, rf(v, V_V));
        }
        if fl & 4 != 0 {
            o.put(b" rgb ");
            out::d(o, ri(v, V_R) as i64);
            o.put(b",");
            out::d(o, ri(v, V_G) as i64);
            o.put(b",");
            out::d(o, ri(v, V_B) as i64);
        }
        if fl & 8 != 0 {
            o.put(b" a ");
            out::d(o, ri(v, V_A) as i64);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_line_3d(v1: *const u8, v2: *const u8, m: u32) {
    if !recording() {
        return;
    }
    begin(K_LINE_3D);
    mode(m);
    vertex(v1, false, 0);
    vertex(v2, false, 1);
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_tmapper(nv: i32, verts: *const *const u8, m: u32) {
    if !recording() {
        return;
    }
    begin(K_TMAPPER);
    if G.fault != 2 {
        G.call.i(nv); // (fault 2, planted: the vertex count skipped)
    }
    det!(|o: &mut Fixed<640>| o.put(b" nv "); |o: &mut Fixed<640>| out::d(o, nv as i64));
    mode(m);
    let multi = (m & 0x1f) >= 4;
    bm(gi(GS_TEXTURE));
    if multi {
        bm(gi(GS_TEXTURE_2));
    }
    let mut k = 0;
    while k < nv && !verts.is_null() {
        vertex(*verts.add(k as usize), multi, k);
        k += 1;
    }
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_read_back(x: i32, y: i32, w: i32, h: i32) {
    if !recording() {
        return;
    }
    begin(K_READ_BACK);
    for v in [x, y, w, h] {
        G.call.i(v);
    }
    if G.dumping {
        let o = &mut G.det;
        o.put(b" ");
        out::d(o, x as i64);
        o.put(b",");
        out::d(o, y as i64);
        o.put(b" ");
        out::d(o, w as i64);
        o.put(b"x");
        out::d(o, h as i64);
    }
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_set_fog(set_range: i32) {
    if !recording() {
        return;
    }
    begin(K_SET_FOG);
    G.call.i(set_range);
    det!(|o: &mut Fixed<640>| o.put(b" range "); |o: &mut Fixed<640>| out::d(o, set_range as i64));
    end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_grt_set_aa(on: i32) {
    if !recording() {
        return;
    }
    begin(K_SET_AA);
    G.call.i(if on != 0 { 1 } else { 0 });
    end();
}

/// The level geometry: everything levelrender_draw_list_opengl reads from its object and the view.
#[no_mangle]
pub unsafe extern "C" fn rs_grt_level(l: *const u8, alpha: i32, num_lights: u32, lights: *const *const u8) {
    if !recording() {
        return;
    }
    begin(K_LEVEL);
    G.call.i(alpha);
    G.call.i(num_lights as i32);
    if l.is_null() {
        G.call.i(-1);
        end();
        return;
    }
    let name = rp(l, LO_NAME);
    let flags = ri(l, LO_FLAGS);
    G.call.s_cstr(name);
    G.call.i(flags);
    part_begin();
    view();
    G.call.f(gf(G_SMALL_MESH));
    part_end(b"view");
    part_begin();
    let mut k = 0;
    while k < num_lights && !lights.is_null() {
        let g = *lights.add(k as usize);
        k += 1;
        if g.is_null() {
            G.call.i(-1);
            continue;
        }
        G.call.raw(at(g, LI_POS), size(LI_POS));
        G.call.f(rf(g, LI_R));
        G.call.f(rf(g, LI_G));
        G.call.f(rf(g, LI_B));
        G.call.f(rf(g, LI_INTENSITY));
        G.call.i(rt(g, LI_HAS_RANGE) as i32);
        G.call.f(rf(g, LI_NEAR));
        G.call.f(rf(g, LI_FAR));
    }
    part_end(b"lights");
    let m = rp(l, LO_MESH);
    let (mut nv, mut nf) = (0i32, 0i32);
    if !m.is_null() {
        nv = ri(m, GE_NUM_VERTICES);
        nf = ri(m, GE_NUM_FACES);
        let ng = ri(m, GE_NUM_GROUPS);
        G.call.i(nv);
        G.call.i(nf);
        G.call.i(ng);
        G.call.f(rf(m, GE_RADIUS));
        part_begin();
        if nv > 0 {
            let n = nv as usize;
            G.call.bulk(rp(m, GE_VERTICES), n * v(S_VECTOR3) as usize);
            G.call.bulk(rp(m, GE_NORMALS), n * v(S_VECTOR3) as usize);
            G.call.bulk(rp(m, GE_UVS), n * v(S_VECTOR2) as usize);
            G.call.bulk(rp(m, GE_VERTEX_DUP), n * v(S_SHORT) as usize);
        }
        part_end(b"geom");
        part_begin();
        if nv > 0 {
            G.call.bulk(rp(l, LO_VERTEX_RGB), nv as usize * 3);
        }
        part_end(b"rgb");
        let faces = rp(l, LO_FACES);
        part_begin();
        if nf > 0 {
            for f in 0..nf as usize {
                let fp = rec(faces, S_LOBJ_FACE, f);
                G.call.i(ri(fp, LF_TEXTURE));
                let w = (fp.add(4) as *const i32).read_unaligned();
                G.call.i((w << 8) >> 8); // lightmap: the low 24 bits, signed
                G.call.i(w >> 24); // _unk7: the high byte, signed
            }
            G.call.bulk(rp(m, GE_FACES), nf as usize * v(S_S3D_FACE) as usize);
        }
        part_end(b"faces");
        let groups = rp(m, GE_GROUPS);
        if ng > 0 {
            G.call.bulk(groups, ng as usize * v(S_RENDER_GROUP) as usize);
        }
        part_begin();
        let mut fb = 0i32;
        let mut gi_ = 0;
        while gi_ < ng {
            if fb < nf {
                let tex = ri(rec(faces, S_LOBJ_FACE, fb as usize), LF_TEXTURE);
                if tex != 0 {
                    let bms = gp(G_LEVEL_TEX_BMS) as *const i32;
                    bm(*bms.add(tex as usize - 1));
                }
            }
            fb += ri(rec(groups, S_RENDER_GROUP, gi_ as usize), RG_NUM_FACES);
            gi_ += 1;
        }
        part_end(b"tex");
    }
    if G.dumping {
        let o = &mut G.det;
        o.put(b" lobj ");
        word(o, if name.is_null() { b"~\0".as_ptr() } else { name }, 40);
        o.put(b" flags ");
        out::x(o, flags as u32 as u64, 0);
        o.put(b" alpha ");
        out::d(o, alpha as i64);
        o.put(b" lights ");
        out::u(o, num_lights as u64);
        o.put(b" verts ");
        out::d(o, nv as i64);
        o.put(b" faces ");
        out::d(o, nf as i64);
    }
    end();
}

/// The characters: what gr_opengl_render_character_mesh reads besides the light table.
#[no_mangle]
pub unsafe extern "C" fn rs_grt_mesh(mesh: *const u8, pos: *const u8, orient: *const u8, light: *const u8, a5: i32,
                                     has_instance: i32, a7: i32, a8: i32) {
    if !recording() {
        return;
    }
    begin(K_MESH);
    for x in [a5, has_instance, a7, a8] {
        G.call.i(x);
    }
    if mesh.is_null() {
        G.call.i(-1);
        end();
        return;
    }
    part_begin();
    if !pos.is_null() {
        G.call.raw(pos, v(S_VECTOR3) as usize);
    }
    if !orient.is_null() {
        G.call.raw(orient, v(S_MATRIX) as usize);
    }
    part_end(b"place");
    part_begin();
    view();
    part_end(b"view");
    part_begin();
    let appearance = if light.is_null() { core::ptr::null_mut() } else { rp(light, LD_APPEARANCE) };
    if !light.is_null() {
        G.call.i(ri(light, LD_UNK08));
        G.call.i(load(at(light, LD_MODEL_PREFIX), LD_MODEL_PREFIX) as i32);
        G.call.i(!appearance.is_null() as i32);
    }
    let vb = gi(G_VFX_RENDER_BM);
    G.call.i((vb >= 0) as i32);
    if vb >= 0 {
        bm(vb);
        if !light.is_null() {
            G.call.raw(rs(light, LD_TINT), 3);
        }
    }
    part_end(b"light");
    let ns = ri(mesh, VIM_NUM_SUBMESHES);
    let nv = if ns > 0 { ri(mesh, VIM_NUM_VERTICES) } else { 0 };
    G.call.i(nv);
    G.call.i(ns);
    if ns > 0 {
        G.call.raw(at(mesh, VIM_CENTER), size(VIM_CENTER));
        G.call.f(rf(mesh, VIM_RADIUS));
    } else if G.dumping {
        let o = &mut G.det;
        o.put(b" (no submeshes; not hashed: center ");
        out::gf(o, rf(mesh, VIM_CENTER_X));
        o.put(b",");
        out::gf(o, rf(mesh, VIM_CENTER_Y));
        o.put(b",");
        out::gf(o, rf(mesh, VIM_CENTER_Z));
        o.put(b" radius ");
        out::gf(o, rf(mesh, VIM_RADIUS));
        o.put(b")");
    }
    let subs = rp(mesh, VIM_SUBMESHES);
    let mut k = 0;
    while k < ns && !subs.is_null() {
        let sm = rec(subs, S_SUBMESH, k as usize);
        let u18 = ri(sm, SM_UNK18);
        let size0 = ri(sm, SM_SIZE0);
        let size1 = ri(sm, SM_SIZE1);
        G.call.i(u18);
        G.call.i(size0);
        G.call.i(size1);
        if size1 == 0 || u18 < 0 {
            k += 1;
            continue;
        }
        part_begin();
        let tex = if !light.is_null() && !appearance.is_null() {
            *(appearance as *const i32).add(u18 as usize)
        } else {
            gai_rec(mesh, VIM_TEXTURES, u18 as usize)
        };
        bm(tex);
        let max = v(K_CA_MAX_MESH_VERTS) as i32;
        let n = (if size0 <= max { size0 } else { max }) as usize;
        G.call.bulk(rp(sm, SM_BLOCK0), n * v(S_VECTOR3) as usize);
        G.call.bulk(rp(sm, SM_BLOCK1), n * v(S_VECTOR3) as usize);
        G.call.bulk(rp(sm, SM_BLOCK2), n * 2 * 4);
        G.call.bulk(rp(sm, SM_BLOCK4), n * v(S_SHORT) as usize);
        let b5 = rp(sm, SM_BLOCK5);
        if !b5.is_null() {
            G.call.bulk(b5, n * 8);
        }
        G.call.bulk(rp(sm, SM_BLOCK3), size1 as usize * v(S_TRI) as usize);
        let mut lab = Fixed::<8>::new();
        lab.put(b"s");
        out::d(&mut lab, k as i64);
        part_end(lab.as_bytes());
        k += 1;
    }
    let ci = if has_instance != 0 { gp(G_CA_RENDER_INSTANCE) } else { core::ptr::null_mut() };
    let mut nc = -1i32;
    if !ci.is_null() {
        part_begin();
        let aa = ri(ci, CI_ACTION_ANIM);
        let sa = ri(ci, CI_STATE_ANIM);
        G.call.i(aa);
        G.call.i(sa);
        G.call.i(ri(ci, CI_FRAME));
        G.call.f(rf(ci, CI_PHASE));
        let anim = if aa > -1 { aa } else { sa };
        let times = rp(ci, CI_TIMES) as *const i32;
        let ch = rp(ci, CI_CHARACTER);
        if !times.is_null() && !ch.is_null() && anim > -1 && anim < ri(ch, CC_NUM_ANIMS) {
            G.call.i(*times.add(anim as usize));
        }
        part_end(b"anim");
        let mut nb = ri(mesh, VIM_SKIN_BONES);
        if !ch.is_null() {
            let cm = rp(ch, CC_MESH);
            if !cm.is_null() {
                let sk = rp(cm, CM_SKIN);
                if !sk.is_null() {
                    nc = ri(sk, SK_NUM_BONES);
                }
            }
        }
        if nc >= 0 && nc < nb {
            nb = nc;
        }
        part_begin();
        let skin = rp(ci, CI_SKIN_MATRICES);
        if !skin.is_null() && nb > 0 && nb <= 512 {
            G.call.bulk(skin, nb as usize * v(S_MATRIX43) as usize);
        }
        part_end(b"skin");
        if G.dumping {
            let o = &mut G.det;
            o.put(b" bones ");
            out::d(o, ri(mesh, VIM_SKIN_BONES) as i64);
            o.put(b"/");
            out::d(o, nc as i64);
        }
    }
    if G.dumping {
        let o = &mut G.det;
        o.put(b" verts ");
        out::d(o, nv as i64);
        o.put(b" subs ");
        out::d(o, ns as i64);
        o.put(b" inst ");
        out::d(o, (!ci.is_null()) as i64);
        o.put(b" a5 ");
        out::d(o, a5 as i64);
        o.put(b" a7 ");
        out::d(o, a7 as i64);
        o.put(b" a8 ");
        out::d(o, a8 as i64);
        if !pos.is_null() {
            let p = pos as *const f32;
            o.put(b" pos ");
            out::gf(o, p.read_unaligned());
            o.put(b",");
            out::gf(o, p.add(1).read_unaligned());
            o.put(b",");
            out::gf(o, p.add(2).read_unaligned());
        }
        if !ci.is_null() {
            o.put(b" anim ");
            out::d(o, ri(ci, CI_ACTION_ANIM) as i64);
            o.put(b"/");
            out::d(o, ri(ci, CI_STATE_ANIM) as i64);
            o.put(b" frame ");
            out::d(o, ri(ci, CI_FRAME) as i64);
        }
    }
    end();
}

/// Element k of an int array field (F(N, T, a[0])).
#[inline(always)]
unsafe fn gai_rec(base: *const u8, i: usize, k: usize) -> i32 {
    load(at(base, i).add(k * size(i)), i) as i32
}

unsafe fn frame_reset() {
    let g = &mut G;
    g.frame.reset();
    if g.fault == 1 {
        g.frame.h ^= 1; // (fault 1)
    }
    g.frame_calls = 0;
    g.kind_n = [0; K_COUNT];
    g.kind_h = [FNV_BASIS; K_COUNT];
}

/// Once per game frame (modern_gr_trace_frame; the glue calls gl_trace_frame itself).
#[no_mangle]
pub unsafe extern "C" fn rs_gr_trace_frame() {
    let g = &mut G;
    if g.on < 0 {
        init();
    }
    if g.on <= 0 {
        return;
    }
    let epoch = gi(G_EXP_EPOCHS);
    let frame = gi(G_EXP_FRAME);
    if (epoch == 0 && g.before_epoch == 0) || (g.last > 0 && frame > g.last) {
        frame_reset();
        return;
    }
    let f = &mut g.file;
    if epoch != g.epoch_seen {
        g.epoch_seen = epoch;
        f.put(b"E ");
        out::d(f, (epoch + if g.fault == 3 { 1 } else { 0 }) as i64); // (fault 3, planted: the epoch off by one)
        f.put(b"\n");
    }
    f.put(b"F ");
    out::d(f, frame as i64);
    f.put(b" h ");
    out::x(f, g.frame.h, 16);
    f.put(b" n ");
    out::d(f, g.frame_calls as i64);
    for k in 0..K_COUNT {
        if g.kind_n[k] != 0 {
            f.put(b" | ");
            f.put(NAMES[k]);
            f.put(b" ");
            out::d(f, g.kind_n[k] as i64);
            f.put(b" ");
            out::x(f, fold32(g.kind_h[k]) as u64, 8);
        }
    }
    f.put(b"\n");
    frame_reset();
    g.file.flush();
}
