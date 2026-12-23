//! A Bink (`BIKi`) decoder written from public format descriptions and black-box measurements of FFmpeg's output (round 15,
//! lane "bink", 2026-12-23; src/rust/notes/bink_decoder.md lists every source and every detail settled by experiment).
//! FFmpeg's source was not read. This file: the container and the video codec, to YUV 4:2:0 planes. The audio codec and the
//! conversion to the game's surface types are in `bink_audio.rs` and `bink_rgb.rs`.
//!
//! no_std, no allocator: buffers come from the C runtime's `malloc` (sys.rs), as the rest of the movie host does.
#![allow(clippy::missing_safety_doc, clippy::needless_range_loop, dead_code)]

use super::bink_tables::*;
use super::sys::*;
use core::ffi::c_void;
use core::ptr::null_mut;

// ---- the bit reader: least significant bit first (the stream is 32-bit little-endian words) ----
pub struct Bits<'a> {
    d: &'a [u8],
    pos: usize, // in bits
    pub over: bool,
}

impl<'a> Bits<'a> {
    pub fn new(d: &'a [u8]) -> Self {
        Bits { d, pos: 0, over: false }
    }
    #[inline]
    fn peek(&self, n: u32) -> u32 {
        // up to 25 bits
        let byte = self.pos >> 3;
        let mut w: u32 = 0;
        for k in 0..4 {
            if byte + k < self.d.len() {
                w |= (self.d[byte + k] as u32) << (8 * k);
            }
        }
        (w >> (self.pos & 7)) & ((1u32 << n) - 1)
    }
    #[inline]
    pub fn bits(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        let v = if n <= 24 { self.peek(n) } else { self.peek(16) | (self.peek2(n - 16) << 16) };
        self.pos += n as usize;
        if self.pos > self.d.len() * 8 {
            self.over = true;
        }
        v
    }
    fn peek2(&self, n: u32) -> u32 {
        let save = Bits { d: self.d, pos: self.pos + 16, over: false };
        save.peek(n)
    }
    #[inline]
    pub fn bit(&mut self) -> u32 {
        self.bits(1)
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    pub fn align32(&mut self) {
        self.pos = (self.pos + 31) & !31;
    }
    pub fn seek(&mut self, p: usize) {
        self.pos = p;
    }
}

#[derive(Clone, Copy)]
struct Tree {
    t: usize,
    syms: [u8; 16],
}

impl Tree {
    fn read(b: &mut Bits) -> Tree {
        let mut syms = [0u8; 16];
        for i in 0..16 {
            syms[i] = i as u8;
        }
        let t = b.bits(4) as usize;
        if t == 0 {
            return Tree { t, syms };
        }
        if b.bit() != 0 {
            // explicit: count - 1, then the symbols; the rest follow in ascending order
            let n = b.bits(3) as usize + 1;
            let mut used = [false; 16];
            let mut out = [0u8; 16];
            for i in 0..n {
                let s = b.bits(4) as usize;
                out[i] = s as u8;
                used[s] = true;
            }
            let mut k = n;
            for s in 0..16 {
                if !used[s] && k < 16 {
                    out[k] = s as u8;
                    k += 1;
                }
            }
            syms = out;
        } else {
            // shuffle: depth + 1 merge levels; one bit per merge step, 1 = take from the second run
            let d = b.bits(2) as usize;
            let mut tmp = [0u8; 16];
            for lev in 0..=d {
                let size = 1usize << lev;
                let mut o = 0;
                let mut j = 0;
                while j < 16 {
                    let (mut a, mut c) = (j, j + size);
                    let (ae, ce) = (j + size, j + 2 * size);
                    while a < ae && c < ce {
                        if b.bit() != 0 {
                            tmp[o] = syms[c];
                            c += 1;
                        } else {
                            tmp[o] = syms[a];
                            a += 1;
                        }
                        o += 1;
                    }
                    while a < ae {
                        tmp[o] = syms[a];
                        a += 1;
                        o += 1;
                    }
                    while c < ce {
                        tmp[o] = syms[c];
                        c += 1;
                        o += 1;
                    }
                    j += 2 * size;
                }
                syms = tmp;
            }
        }
        Tree { t, syms }
    }
    #[inline]
    fn get(&self, b: &mut Bits) -> u32 {
        let e = HUFF[self.t][b.peek(7) as usize];
        b.pos += (e & 15) as usize;
        if b.pos > b.d.len() * 8 {
            b.over = true;
        }
        self.syms[(e >> 4) as usize] as u32
    }
}

// ---- bundles ----
const BTYPE: usize = 0;
const SUB: usize = 1;
const COL: usize = 2;
const PAT: usize = 3;
const XOFF: usize = 4;
const YOFF: usize = 5;
const IDC: usize = 6;
const DDC: usize = 7;
const RUN: usize = 8;
const NB: usize = 9;
const QCAP: usize = 8192;

struct Bundle {
    q: *mut i32,
    len: usize,
    rd: usize,
    done: bool,
}

fn bitlen(mut v: usize) -> u32 {
    let mut n = 0;
    while v != 0 {
        n += 1;
        v >>= 1;
    }
    n
}

pub struct Video {
    pub width: usize,
    pub height: usize,
    /// The planes of the picture just decoded (Y, U = Cb, V = Cr), and the one before it.
    pub cur: [*mut u8; 3],
    prev: [*mut u8; 3],
    pw: [usize; 3],
    ph: [usize; 3],
    bq: [*mut i32; NB],
    pub frames_decoded: u32,
    /// Planted faults ([Debug] RustBinkFault): 1 the IDCT's rounding constant off by one, 2 the run blocks' scan off by one,
    /// 3 the motion vectors' y sign flipped in residue blocks.
    pub fault: i32,
    pub dbg: [usize; 4],
}

#[derive(Debug)]
pub enum Err {
    At(u32),
}

impl Video {
    pub unsafe fn new(width: usize, height: usize) -> *mut Video {
        let v = calloc(1, core::mem::size_of::<Video>()) as *mut Video;
        if v.is_null() {
            return null_mut();
        }
        let (cw, ch) = ((width + 1) / 2, (height + 1) / 2);
        // planes padded to whole blocks
        let pad = |n: usize| (n + 7) & !7;
        (*v).width = width;
        (*v).height = height;
        (*v).pw = [pad(width), pad(cw), pad(cw)];
        (*v).ph = [pad(height), pad(ch), pad(ch)];
        for p in 0..3 {
            let n = (*v).pw[p] * (*v).ph[p];
            (*v).cur[p] = calloc(1, n) as *mut u8;
            (*v).prev[p] = calloc(1, n) as *mut u8;
            if (*v).cur[p].is_null() || (*v).prev[p].is_null() {
                Video::free(v);
                return null_mut();
            }
        }
        for k in 0..NB {
            (*v).bq[k] = malloc(QCAP * 4) as *mut i32;
            if (*v).bq[k].is_null() {
                Video::free(v);
                return null_mut();
            }
        }
        v
    }

    pub unsafe fn free(v: *mut Video) {
        if v.is_null() {
            return;
        }
        for p in 0..3 {
            free((*v).cur[p] as *mut c_void);
            free((*v).prev[p] as *mut c_void);
        }
        for k in 0..NB {
            free((*v).bq[k] as *mut c_void);
        }
        free(v as *mut c_void);
    }

    /// The plane's row stride (the planes are padded to whole blocks).
    pub fn stride(&self, p: usize) -> usize {
        self.pw[p]
    }

    /// Decodes one video packet (the part of a Bink frame after its audio).
    pub unsafe fn decode(&mut self, pkt: &[u8]) -> Result<(), Err> {
        if pkt.len() < 4 {
            return Err(Err::At(line!()));
        }
        // the previous picture becomes the reference
        for p in 0..3 {
            core::mem::swap(&mut self.cur[p], &mut self.prev[p]);
        }
        let mut b = Bits::new(&pkt[4..]); // BIKi: a 32-bit word first (the second plane's offset; not needed)
        // packet order: Y, then the plane output as V (Cr), then U (Cb)
        for (k, p) in [0usize, 2, 1].iter().enumerate() {
            let _ = k;
            self.plane(&mut b, *p)?;
            b.align32();
        }
        if b.over {
            return Err(Err::At(line!()));
        }
        self.frames_decoded += 1;
        Ok(())
    }

    unsafe fn plane(&mut self, b: &mut Bits, p: usize) -> Result<(), Err> {
        let (w, h) = (self.pw[p], self.ph[p]);
        let (bw, bh) = (w >> 3, h >> 3);
        let dst = self.cur[p];
        let refp = self.prev[p];
        // trees: block types, sub-block types, 17 colour trees (16 high-nibble contexts, then the low nibble), pattern, x, y, runs
        let t_btype = Tree::read(b);
        let t_sub = Tree::read(b);
        let mut t_col = [Tree { t: 0, syms: [0; 16] }; 17];
        for i in 0..17 {
            t_col[i] = Tree::read(b);
        }
        let t_pat = Tree::read(b);
        let t_x = Tree::read(b);
        let t_y = Tree::read(b);
        let t_run = Tree::read(b);
        let widths: [u32; NB] = [
            bitlen(bw + 511),
            bitlen(bw + 511),
            bitlen(bw * 64 + 511),
            bitlen(bw * 8 + 511),
            bitlen(bw + 511),
            bitlen(bw + 511),
            bitlen(bw + 511),
            bitlen(bw + 511),
            bitlen(bw * 48 + 511),
        ];
        let mut bd: [Bundle; NB] = core::array::from_fn(|k| Bundle { q: self.bq[k], len: 0, rd: 0, done: false });
        let mut last_high: usize = 0;
        let mut tmp = [0u8; 64];
        for by in 0..bh {
            // refill each used-up bundle, in order; a chunk of count 0 ends the bundle for this plane
            for k in 0..NB {
                let bu = &mut bd[k];
                if bu.done || bu.rd < bu.len {
                    continue;
                }
                let t = b.bits(widths[k]) as usize;
                bu.len = 0;
                bu.rd = 0;
                if t == 0 {
                    bu.done = true;
                    continue;
                }
                if t > QCAP {
                    return Err(Err::At(line!()));
                }
                let q = bu.q;
                match k {
                    BTYPE | SUB => {
                        let tree = if k == BTYPE { &t_btype } else { &t_sub };
                        if b.bit() != 0 {
                            let v = b.bits(4) as i32;
                            for i in 0..t {
                                *q.add(i) = v;
                            }
                            bu.len = t;
                        } else {
                            let mut last = 0i32; // a run at the start of a chunk repeats 0
                            let mut n = 0;
                            while n < t {
                                let v = tree.get(b) as i32;
                                if v < 12 {
                                    *q.add(n) = v;
                                    last = v;
                                    n += 1;
                                } else {
                                    let r = [4, 8, 12, 32][(v - 12) as usize];
                                    if n + r > t {
                                        return Err(Err::At(line!()));
                                    }
                                    for _ in 0..r {
                                        *q.add(n) = last;
                                        n += 1;
                                    }
                                }
                            }
                            bu.len = t;
                        }
                    }
                    COL => {
                        let one = b.bit() != 0;
                        let n = if one { 1 } else { t };
                        for i in 0..n {
                            let hi = t_col[last_high].get(b) as usize;
                            last_high = hi;
                            let lo = t_col[16].get(b) as i32;
                            *q.add(i) = ((hi as i32) << 4) | lo;
                        }
                        if one {
                            let v = *q;
                            for i in 1..t {
                                *q.add(i) = v;
                            }
                        }
                        bu.len = t;
                    }
                    PAT => {
                        for i in 0..t {
                            let a = t_pat.get(b) as i32;
                            let c = t_pat.get(b) as i32;
                            *q.add(i) = a | (c << 4);
                        }
                        bu.len = t;
                    }
                    XOFF | YOFF => {
                        let tree = if k == XOFF { &t_x } else { &t_y };
                        if b.bit() != 0 {
                            let mut v = b.bits(4) as i32;
                            if v != 0 && b.bit() != 0 {
                                v = -v;
                            }
                            for i in 0..t {
                                *q.add(i) = v;
                            }
                        } else {
                            for i in 0..t {
                                let mut v = tree.get(b) as i32;
                                if v != 0 && b.bit() != 0 {
                                    v = -v;
                                }
                                *q.add(i) = v;
                            }
                        }
                        bu.len = t;
                    }
                    IDC | DDC => {
                        let mut v = if k == IDC {
                            b.bits(11) as i32
                        } else {
                            let m = b.bits(10) as i32;
                            if m != 0 && b.bit() != 0 {
                                -m
                            } else {
                                m
                            }
                        };
                        *q = v;
                        let mut i = 1;
                        while i < t {
                            let n = core::cmp::min(8, t - i);
                            let len = b.bits(4);
                            for j in 0..n {
                                let mut d = 0i32;
                                if len != 0 {
                                    d = b.bits(len) as i32;
                                    if d != 0 && b.bit() != 0 {
                                        d = -d;
                                    }
                                }
                                v += d;
                                *q.add(i + j) = v;
                            }
                            i += 8;
                        }
                        bu.len = t;
                    }
                    _ => {
                        // RUN
                        if b.bit() != 0 {
                            let v = b.bits(4) as i32;
                            for i in 0..t {
                                *q.add(i) = v;
                            }
                        } else {
                            for i in 0..t {
                                *q.add(i) = t_run.get(b) as i32;
                            }
                        }
                        bu.len = t;
                    }
                }
            }
            if b.over {
                return Err(Err::At(line!()));
            }
            macro_rules! take {
                ($k:expr) => {{
                    let bu = &mut bd[$k];
                    if bu.rd >= bu.len {
                        return Err(Err::At(line!()));
                    }
                    let v = *bu.q.add(bu.rd);
                    bu.rd += 1;
                    v
                }};
            }
            let mut bx = 0;
            while bx < bw {
                let t = take!(BTYPE);
                self.dbg = [p, bx, by, t as usize];
                let o = by * 8 * w + bx * 8;
                match t {
                    0 => copy8(dst.add(o), refp.add(o), w),
                    1 => {
                        if by & 1 != 0 {
                            bx += 2;
                            continue; // the scaled block's lower half: decoded with the row above
                        }
                        let st = take!(SUB);
                        match st {
                            3 => self.run_block(b, &mut bd, &mut tmp)?,
                            5 => {
                                let mut c = [0i32; 64];
                                coefs(b, &mut c, false)?;
                                let qi = b.bits(4) as usize;
                                c[0] = take!(IDC);
                                let blk = idct(&dequant(&c, &QUANT_INTRA[qi]), self.fault);
                                for i in 0..64 {
                                    tmp[i] = blk[i] as u8;
                                }
                            }
                            6 => {
                                let v = take!(COL) as u8;
                                tmp = [v; 64];
                            }
                            8 => pattern(&mut bd, &mut tmp)?,
                            9 => {
                                for i in 0..64 {
                                    tmp[i] = take!(COL) as u8;
                                }
                            }
                            _ => return Err(Err::At(line!())),
                        }
                        if bx + 1 >= bw || by + 1 >= bh {
                            return Err(Err::At(line!()));
                        }
                        for y in 0..16 {
                            for x in 0..16 {
                                *dst.add(o + y * w + x) = tmp[(y >> 1) * 8 + (x >> 1)];
                            }
                        }
                        bx += 2;
                        continue;
                    }
                    2 | 4 | 7 => {
                        let mx = take!(XOFF);
                        let mut my = take!(YOFF);
                        if self.fault == 3 && t == 4 {
                            my = -my;
                        }
                        let sx = bx as i32 * 8 + mx;
                        let sy = by as i32 * 8 + my;
                        if sx < 0 || sy < 0 || sx as usize + 8 > w || sy as usize + 8 > h {
                            return Err(Err::At(line!()));
                        }
                        copy8(dst.add(o), refp.add(sy as usize * w + sx as usize), w);
                        if t == 4 {
                            let mut r = [0i32; 64];
                            residue(b, &mut r)?;
                            for i in 0..64 {
                                let n = DCT_SCAN[i] as usize;
                                let px = dst.add(o + (n >> 3) * w + (n & 7));
                                *px = (*px as i32 + r[i]) as u8;
                            }
                        } else if t == 7 {
                            let mut c = [0i32; 64];
                            coefs(b, &mut c, false)?;
                            let qi = b.bits(4) as usize;
                            c[0] = take!(DDC);
                            let blk = idct(&dequant(&c, &QUANT_INTER[qi]), self.fault);
                            for y in 0..8 {
                                for x in 0..8 {
                                    let px = dst.add(o + y * w + x);
                                    *px = (*px as i32 + blk[y * 8 + x]) as u8;
                                }
                            }
                        }
                    }
                    3 => {
                        self.run_block(b, &mut bd, &mut tmp)?;
                        put8(dst.add(o), w, &tmp);
                    }
                    5 => {
                        let mut c = [0i32; 64];
                        coefs(b, &mut c, false)?;
                        let qi = b.bits(4) as usize;
                        c[0] = take!(IDC);
                        let blk = idct(&dequant(&c, &QUANT_INTRA[qi]), self.fault);
                        for y in 0..8 {
                            for x in 0..8 {
                                *dst.add(o + y * w + x) = blk[y * 8 + x] as u8;
                            }
                        }
                    }
                    6 => {
                        let v = take!(COL) as u8;
                        for y in 0..8 {
                            for x in 0..8 {
                                *dst.add(o + y * w + x) = v;
                            }
                        }
                    }
                    8 => {
                        pattern(&mut bd, &mut tmp)?;
                        put8(dst.add(o), w, &tmp);
                    }
                    9 => {
                        for i in 0..64 {
                            tmp[i] = take!(COL) as u8;
                        }
                        put8(dst.add(o), w, &tmp);
                    }
                    _ => return Err(Err::At(line!())),
                }
                bx += 1;
            }
            if b.over {
                return Err(Err::At(line!()));
            }
        }
        Ok(())
    }

    unsafe fn run_block(&self, b: &mut Bits, bd: &mut [Bundle; NB], out: &mut [u8; 64]) -> Result<(), Err> {
        let mut si = b.bits(4) as usize;
        if self.fault == 2 {
            si = (si + 1) & 15;
        }
        let sc = &RUN_SCANS[si];
        let mut i = 0usize;
        macro_rules! take {
            ($k:expr) => {{
                let bu = &mut bd[$k];
                if bu.rd >= bu.len {
                    return Err(Err::At(line!()));
                }
                let v = *bu.q.add(bu.rd);
                bu.rd += 1;
                v
            }};
        }
        while i < 63 {
            let run = take!(RUN) as usize + 1;
            if i + run > 64 {
                return Err(Err::At(line!()));
            }
            if b.bit() != 0 {
                let c = take!(COL) as u8;
                for _ in 0..run {
                    out[sc[i] as usize] = c;
                    i += 1;
                }
            } else {
                for _ in 0..run {
                    out[sc[i] as usize] = take!(COL) as u8;
                    i += 1;
                }
            }
        }
        if i == 63 {
            out[sc[63] as usize] = take!(COL) as u8;
        }
        Ok(())
    }
}

unsafe fn pattern(bd: &mut [Bundle; NB], out: &mut [u8; 64]) -> Result<(), Err> {
    macro_rules! take {
        ($k:expr) => {{
            let bu = &mut bd[$k];
            if bu.rd >= bu.len {
                return Err(Err::At(line!()));
            }
            let v = *bu.q.add(bu.rd);
            bu.rd += 1;
            v
        }};
    }
    let c0 = take!(COL) as u8;
    let c1 = take!(COL) as u8;
    for y in 0..8 {
        let p = take!(PAT);
        for x in 0..8 {
            out[y * 8 + x] = if (p >> x) & 1 != 0 { c1 } else { c0 };
        }
    }
    Ok(())
}

#[inline]
unsafe fn copy8(d: *mut u8, s: *const u8, stride: usize) {
    for y in 0..8 {
        core::ptr::copy(s.add(y * stride), d.add(y * stride), 8);
    }
}

#[inline]
unsafe fn put8(d: *mut u8, stride: usize, v: &[u8; 64]) {
    for y in 0..8 {
        core::ptr::copy_nonoverlapping(v.as_ptr().add(y * 8), d.add(y * stride), 8);
    }
}

// ---- the coefficient lists (Kostya's descriptions, 2009 and 2023) ----
struct List {
    e: [(u8, u8); 192], // (coefficient, mode): mode 0 = node of 20, 1 = node of 16, 2 = node of 4, 3 = one coefficient
    start: usize,
    end: usize,
}

impl List {
    fn new(init: &[(u8, u8)]) -> List {
        let mut l = List { e: [(0, 0); 192], start: 96, end: 96 };
        for &x in init {
            l.e[l.end] = x;
            l.end += 1;
        }
        l
    }
    #[inline]
    fn prepend(&mut self, x: (u8, u8)) -> Result<(), Err> {
        if self.start == 0 {
            return Err(Err::At(line!()));
        }
        self.start -= 1;
        self.e[self.start] = x;
        Ok(())
    }
    #[inline]
    fn push(&mut self, x: (u8, u8)) -> Result<(), Err> {
        if self.end >= self.e.len() {
            return Err(Err::At(line!()));
        }
        self.e[self.end] = x;
        self.end += 1;
        Ok(())
    }
}

/// DCT coefficients (scan order; [0] is left for the DC): a 4-bit bit count, then a pass per bit level.
fn coefs(b: &mut Bits, c: &mut [i32; 64], _residue: bool) -> Result<(), Err> {
    let nb = b.bits(4);
    let mut l = List::new(&[(4, 0), (24, 0), (44, 0), (1, 3), (2, 3), (3, 3)]);
    if nb == 0 {
        return Ok(());
    }
    let mut lev = nb as i32 - 1;
    while lev >= 0 {
        let mask = 1i32 << lev;
        let put = |b: &mut Bits, c: &mut [i32; 64], k: usize| {
            let mut v = mask | if lev > 0 { b.bits(lev as u32) as i32 } else { 0 };
            if b.bit() != 0 {
                v = -v;
            }
            c[k] = v;
        };
        let mut i = l.start;
        while i < l.end {
            let (c0, mode) = l.e[i];
            if (c0 == 0 && mode == 0) || b.bit() == 0 {
                i += 1;
                continue;
            }
            match mode {
                0 | 2 => {
                    l.e[i] = if mode == 0 { (c0 + 4, 1) } else { (0, 0) };
                    for k in 0..4u8 {
                        if b.bit() != 0 {
                            l.prepend((c0 + k, 3))?; // absolute indices: the current entry does not move
                        } else {
                            put(b, c, (c0 + k) as usize);
                        }
                    }
                    if mode == 2 {
                        i += 1;
                    }
                }
                1 => {
                    l.e[i] = (c0, 2);
                    l.push((c0 + 4, 2))?;
                    l.push((c0 + 8, 2))?;
                    l.push((c0 + 12, 2))?;
                }
                _ => {
                    put(b, c, c0 as usize);
                    l.e[i] = (0, 0);
                    i += 1;
                }
            }
        }
        lev -= 1;
    }
    Ok(())
}

/// Residue ("lossy" in Bink's names): 7 bits = masks - 1, 3 bits = the first mask's bit; refinements of the set values,
/// then the list pass, per mask, until the masks are used up.
fn residue(b: &mut Bits, r: &mut [i32; 64]) -> Result<(), Err> {
    let mut masks = b.bits(7) as i32 + 1;
    let mut l = List::new(&[(4, 0), (24, 0), (44, 0), (0, 2)]);
    let mut nz = [0u8; 64];
    let mut nnz = 0usize;
    let mut mask = 1i32 << b.bits(3);
    while masks > 0 && mask != 0 {
        for j in 0..nnz {
            if b.bit() != 0 {
                let k = nz[j] as usize;
                r[k] += if r[k] < 0 { -mask } else { mask };
                masks -= 1;
                if masks <= 0 {
                    return Ok(());
                }
            }
        }
        let mut i = l.start;
        while i < l.end {
            let (c0, mode) = l.e[i];
            if (c0 == 0 && mode == 0) || b.bit() == 0 {
                i += 1;
                continue;
            }
            match mode {
                0 | 2 => {
                    l.e[i] = if mode == 0 { (c0 + 4, 1) } else { (0, 0) };
                    for k in 0..4u8 {
                        if b.bit() != 0 {
                            l.prepend((c0 + k, 3))?; // absolute indices: the current entry does not move
                        } else {
                            let kk = (c0 + k) as usize;
                            r[kk] = if b.bit() != 0 { -mask } else { mask };
                            nz[nnz] = kk as u8;
                            nnz += 1;
                            masks -= 1;
                            if masks <= 0 {
                                return Ok(());
                            }
                        }
                    }
                    if mode == 2 {
                        i += 1;
                    }
                }
                1 => {
                    l.e[i] = (c0, 2);
                    l.push((c0 + 4, 2))?;
                    l.push((c0 + 8, 2))?;
                    l.push((c0 + 12, 2))?;
                }
                _ => {
                    let kk = c0 as usize;
                    r[kk] = if b.bit() != 0 { -mask } else { mask };
                    nz[nnz] = kk as u8;
                    nnz += 1;
                    l.e[i] = (0, 0);
                    i += 1;
                    masks -= 1;
                    if masks <= 0 {
                        return Ok(());
                    }
                }
            }
        }
        mask >>= 1;
    }
    Ok(())
}

/// Scan order to natural order, `(c * q) >> 11` in 32-bit arithmetic.
fn dequant(c: &[i32; 64], q: &[i32; 64]) -> [i32; 64] {
    let mut o = [0i32; 64];
    for k in 0..64 {
        if c[k] != 0 {
            let n = DCT_SCAN[k] as usize;
            o[n] = c[k].wrapping_mul(q[n]) >> 11;
        }
    }
    o
}

const C1414: i32 = 2896;
const C1848: i32 = 3784;
const C1082: i32 = 2217;
const C2613: i32 = 5352;

#[inline]
fn mul(a: i32, c: i32) -> i32 {
    a.wrapping_mul(c) >> 11
}

#[inline]
fn idct1(x: [i32; 8]) -> [i32; 8] {
    // the Arai-Agui-Nakajima flow graph (inverse), in 32-bit wrapping arithmetic
    let t10 = x[0].wrapping_add(x[4]);
    let t11 = x[0].wrapping_sub(x[4]);
    let t13 = x[2].wrapping_add(x[6]);
    let t12 = mul(x[2].wrapping_sub(x[6]), C1414).wrapping_sub(t13);
    let e0 = t10.wrapping_add(t13);
    let e3 = t10.wrapping_sub(t13);
    let e1 = t11.wrapping_add(t12);
    let e2 = t11.wrapping_sub(t12);
    let z13 = x[5].wrapping_add(x[3]);
    let z10 = x[5].wrapping_sub(x[3]);
    let z11 = x[1].wrapping_add(x[7]);
    let z12 = x[1].wrapping_sub(x[7]);
    let o7 = z11.wrapping_add(z13);
    let o11 = mul(z11.wrapping_sub(z13), C1414);
    let z5 = mul(z10.wrapping_add(z12), C1848);
    let o10 = mul(z12, C1082).wrapping_sub(z5);
    let o12 = mul(z10, -C2613).wrapping_add(z5);
    let o6 = o12.wrapping_sub(o7);
    let o5 = o11.wrapping_sub(o6);
    let o4 = o10.wrapping_add(o5);
    [
        e0.wrapping_add(o7),
        e1.wrapping_add(o6),
        e2.wrapping_add(o5),
        e3.wrapping_sub(o4),
        e3.wrapping_add(o4),
        e2.wrapping_sub(o5),
        e1.wrapping_sub(o6),
        e0.wrapping_sub(o7),
    ]
}

/// Columns first, then rows, then `(x + 127) >> 8` (the caller stores the low byte: no clamping).
fn idct(c: &[i32; 64], fault: i32) -> [i32; 64] {
    let mut t = *c;
    for i in 0..8 {
        let o = idct1([t[i], t[8 + i], t[16 + i], t[24 + i], t[32 + i], t[40 + i], t[48 + i], t[56 + i]]);
        for j in 0..8 {
            t[j * 8 + i] = o[j];
        }
    }
    let bias = if fault == 1 { 128 } else { 127 };
    let mut out = [0i32; 64];
    for i in 0..8 {
        let o = idct1([t[i * 8], t[i * 8 + 1], t[i * 8 + 2], t[i * 8 + 3], t[i * 8 + 4], t[i * 8 + 5], t[i * 8 + 6], t[i * 8 + 7]]);
        for j in 0..8 {
            out[i * 8 + j] = o[j].wrapping_add(bias) >> 8;
        }
    }
    out
}

// ---- the container ----
pub struct Header {
    pub frames: u32,
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    pub tracks: u32,
    pub rate: u32,   // the first audio track's sample rate
    pub aflags: u32, // and its flags (bit 13 stereo, bit 12 DCT)
    pub index_at: usize,
}

pub fn parse_header(h: &[u8]) -> Option<Header> {
    let u32at = |o: usize| -> u32 { u32::from_le_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]) };
    if h.len() < 44 || &h[0..3] != b"BIK" || h[3] != b'i' {
        return None;
    }
    let tracks = u32at(40);
    if tracks > 256 || h.len() < 44 + tracks as usize * 12 {
        return None;
    }
    let mut hd = Header {
        frames: u32at(8),
        width: u32at(20),
        height: u32at(24),
        fps_num: u32at(28),
        fps_den: u32at(32),
        tracks,
        rate: 0,
        aflags: 0,
        index_at: 44 + tracks as usize * 12,
    };
    if tracks > 0 {
        let o = 44 + tracks as usize * 4;
        hd.rate = (h[o] as u32) | ((h[o + 1] as u32) << 8);
        hd.aflags = (h[o + 2] as u32) | ((h[o + 3] as u32) << 8);
    }
    Some(hd)
}

/// Frame `n` of a file held in memory: (audio parts per track, the video packet). `idx` = the header's index offset.
pub fn frame_parts<'a>(file: &'a [u8], hd: &Header, n: u32) -> Option<(&'a [u8], &'a [u8])> {
    if n >= hd.frames {
        return None;
    }
    let u32at = |o: usize| -> Option<u32> {
        if o + 4 > file.len() {
            None
        } else {
            Some(u32::from_le_bytes([file[o], file[o + 1], file[o + 2], file[o + 3]]))
        }
    };
    let s = (u32at(hd.index_at + 4 * n as usize)? & !1) as usize;
    let e = if n + 1 < hd.frames { (u32at(hd.index_at + 4 * (n as usize + 1))? & !1) as usize } else { file.len() };
    if s > e || e > file.len() {
        return None;
    }
    let mut p = s;
    let audio_start = p;
    for _ in 0..hd.tracks {
        let al = u32at(p)? as usize;
        p += 4 + al;
        if p > e {
            return None;
        }
    }
    Some((&file[audio_start..p], &file[p..e]))
}
