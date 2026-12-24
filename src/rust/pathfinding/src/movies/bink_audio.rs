//! Bink audio, the RDFT variant with interleaved stereo (round 15, lane "bink", 2026-12-23; notes/bink_decoder.md, "Audio"):
//! from the MultimediaWiki page and Kostya's posts, details settled against FFmpeg's float output (a black box): the frame
//! (4,096 interleaved values for 44,100 Hz stereo), two 29-bit floats, 8-bit band quantisers 10^(0.0664 v), coefficient groups
//! of 8 with a run flag and a 4-bit width, an inverse real DFT scaled by 2^-21, and a 256-value overlap (1/16 of the frame)
//! weighted by the interleaved position. Computed in f64 (FFmpeg computes in float with its own FFT, so the samples can differ
//! in the last bit: measured in the difftest, notes). Output: 16-bit stereo, rounded to nearest even and clamped, as
//! swresample's flt -> s16 does (settled by experiment).
#![allow(clippy::excessive_precision, clippy::needless_range_loop)]

use super::bink_dec::Bits;

/// 10^(0.066399999 v), v = 0..95.
pub static QUANT: [f64; 96] = [
    1.0000000000000000, 1.1651987203420313, 1.3576880578867072, 1.5819763876732489,
    1.8433168625281788, 2.1478304494027216, 2.5026492911557017, 2.9160837515195150,
    3.3978170556807288, 3.9591320852355141, 4.6131756393814980, 5.3752663517203541,
    6.2632534745221360, 7.2979349336909722, 8.5035444458761287, 9.9083191067064504,
    11.545160743874856, 13.452406524906035, 15.674726868341308, 18.264171688702145,
    21.281389479782892, 24.797047788943402, 28.893488351937041, 33.666655653894423,
    39.228344086113609, 45.708816330276456, 53.259854296387061, 62.058314071753230,
    72.310268142990765, 84.255831907801976, 98.174787520324131, 114.39313678853247,
    133.29073660190903, 155.31019572199119, 180.96724131133445, 210.86279799979454,
    245.69706239710092, 286.28590269689801, 333.57996747438898, 388.68695123289456,
    452.89753819021394, 527.71563194529369, 614.89357904714279, 716.47321145226203,
    834.83366914352155, 972.74712298447434, 1133.4437029179012, 1320.6871522196725,
    1538.8629797385245, 1793.0811747730527, 2089.2958903149479, 2434.4448978108403,
    2836.6120796723794, 3305.2167653410056, 3851.2343454283650, 4487.4533310304132,
    5228.7748789112247, 6092.5617978639139, 7099.0452104757806, 8271.7983948966084,
    9638.2889046607906, 11230.521897997554, 13085.789744319902, 15247.545464746447,
    17766.420463879491, 20701.410389570847, 24121.256895203216, 28106.057667332167,
    32749.142427834755, 38159.258849212027, 44463.119580302162, 51808.370037382760,
    60367.046470564906, 70339.605298330120, 81959.618082977759, 95499.242110007428,
    111275.59470021439, 129658.18054998825, 151077.54605872257, 176035.36334003770,
    205116.18009875630, 239001.11057251680, 278483.78819942073, 324488.95364596607,
    378094.11355340487, 440554.77728128171, 513333.86272871774, 598135.95995973470,
    696947.25513563480, 812082.04982993228, 946236.96527457214, 1102554.1010782577,
    1284694.6276842437, 1496924.5362079651, 1744214.5540381083, 2032356.5663671494,
];
const CRIT: [u32; 25] = [100, 200, 300, 400, 510, 630, 770, 920, 1080, 1270, 1480, 1720, 2000, 2320, 2700, 3150, 3700, 4400, 5300, 6400, 7700, 9500, 12000, 15500, 24500];
const RLE: [usize; 16] = [2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 32, 64];
pub const N: usize = 4096;
const OVERLAP: usize = N / 16;
pub const OUT: usize = N - OVERLAP; // interleaved values per frame: 1,920 stereo samples

pub struct Audio {
    bands: [usize; 27],
    nb: usize,
    prev: [f64; OVERLAP],
    first: bool,
    tw: [(f64, f64); N / 2],
    pub fault: i32,
}

// sin and cos without a math library: Taylor series on [0, pi/4] and the octant symmetries (|error| < 1e-16)
fn sin_small(x: f64) -> f64 {
    let x2 = x * x;
    let mut t = x;
    let mut s = x;
    let mut k = 1.0;
    for _ in 0..12 {
        t *= -x2 / ((k + 1.0) * (k + 2.0));
        s += t;
        k += 2.0;
    }
    s
}
fn cos_small(x: f64) -> f64 {
    let x2 = x * x;
    let mut t = 1.0;
    let mut s = 1.0;
    let mut k = 0.0;
    for _ in 0..12 {
        t *= -x2 / ((k + 1.0) * (k + 2.0));
        s += t;
        k += 2.0;
    }
    s
}
/// (cos, sin) of 2 pi k / n
fn cis(k: usize, n: usize) -> (f64, f64) {
    const PI: f64 = core::f64::consts::PI;
    let k = k % n;
    let oct = (k * 8) / n; // 0..7
    let r = k * 8 - oct * n; // remainder in units of 1/(8n) turns... use exact fractions
    let frac = |num: usize| -> f64 { 2.0 * PI * num as f64 / (8 * n) as f64 };
    // angle = oct * pi/4 + rem, rem = 2 pi r / (8 n)
    let a = frac(r);
    let (c, s) = match oct {
        0 => (cos_small(a), sin_small(a)),
        1 => { let b = PI / 4.0 - a; (sin_small(b), cos_small(b)) }
        2 => (-sin_small(a), cos_small(a)),
        3 => { let b = PI / 4.0 - a; (-cos_small(b), sin_small(b)) }
        4 => (-cos_small(a), -sin_small(a)),
        5 => { let b = PI / 4.0 - a; (-sin_small(b), -cos_small(b)) }
        6 => (sin_small(a), -cos_small(a)),
        _ => { let b = PI / 4.0 - a; (cos_small(b), -sin_small(b)) }
    };
    (c, s)
}

impl Audio {
    /// rate: the track's sample rate; stereo RDFT only (the game's movies), else None.
    pub fn new(rate: u32, stereo: bool, dct: bool) -> Option<Audio> {
        if rate != 44100 || !stereo || dct {
            return None;
        }
        let half = (rate * 2 + 1) / 2; // the interleaved pair counts as one channel at twice the rate
        let mut nb = 0;
        while nb < 25 && CRIT[nb] < half {
            nb += 1;
        }
        let mut bands = [0usize; 27];
        bands[0] = 1;
        for i in 1..nb {
            bands[i] = (CRIT[i - 1] as u64 * (N as u64 / 2) / half as u64) as usize;
        }
        bands[nb] = N / 2;
        let mut a = Audio { bands, nb, prev: [0.0; OVERLAP], first: true, tw: [(0.0, 0.0); N / 2], fault: 0 };
        for k in 0..N / 2 {
            a.tw[k] = cis(k, N);
        }
        Some(a)
    }

    /// One frame from the bit stream (aligned to 32 bits after it): OUT interleaved 16-bit values.
    pub fn frame(&mut self, b: &mut Bits, out: &mut [i16; OUT]) -> bool {
        let mut c = [0f64; N];
        let getf = |b: &mut Bits| -> f64 {
            let e = b.bits(5) as i32;
            let m = b.bits(23) as f64;
            let s = b.bit();
            let mut v = m;
            // v * 2^(e - 23)
            let mut p = e - 23;
            while p > 0 { v *= 2.0; p -= 1; }
            while p < 0 { v *= 0.5; p += 1; }
            if s != 0 { -v } else { v }
        };
        c[0] = getf(b);
        c[1] = getf(b);
        let mut q = [0f64; 26];
        for i in 0..self.nb {
            let v = b.bits(8) as usize;
            q[i] = QUANT[if v > 95 { 95 } else { v }];
        }
        let mut k = 0usize;
        while self.bands[k] * 2 < 2 {
            k += 1;
        }
        let mut i = 2usize;
        while i < N {
            let j = if b.bit() != 0 { i + RLE[b.bits(4) as usize] * 8 } else { i + 8 };
            let j = if j > N { N } else { j };
            let w = b.bits(4);
            if w == 0 {
                while i < j { c[i] = 0.0; i += 1; }
                while self.bands[k] * 2 < i { k += 1; }
                continue;
            }
            while i < j {
                while self.bands[k] * 2 <= i { k += 1; }
                let v = b.bits(w);
                if v != 0 {
                    let neg = b.bit() != 0;
                    let x = v as f64 * q[k - 1];
                    c[i] = if neg { -x } else { x };
                } else {
                    c[i] = 0.0;
                }
                i += 1;
            }
            if b.over {
                return false;
            }
        }
        // x[n] = c0 + (-1)^n c1 + 2 sum (a_k cos + b_k sin)(2 pi k n / N): a complex inverse DFT of the Hermitian spectrum
        let mut re = [0f64; N];
        let mut im = [0f64; N];
        re[0] = c[0];
        re[N / 2] = c[1];
        for kk in 1..N / 2 {
            re[kk] = c[2 * kk];
            im[kk] = -c[2 * kk + 1];
            re[N - kk] = c[2 * kk];
            im[N - kk] = c[2 * kk + 1];
        }
        self.ifft(&mut re, &mut im);
        let scale = 1.0 / 2097152.0;
        let mut x = [0f64; N];
        for n in 0..N {
            x[n] = re[n] * scale;
        }
        if !self.first {
            for n in 0..OVERLAP {
                x[n] = (self.prev[n] * (OVERLAP - n) as f64 + x[n] * n as f64) / OVERLAP as f64;
            }
        }
        self.first = false;
        self.prev.copy_from_slice(&x[N - OVERLAP..]);
        for n in 0..OUT {
            let f = x[n] as f32; // FFmpeg's samples are floats
            let mut y = f as f64 * 32768.0;
            if self.fault == 1 { y += 0.5; }
            out[n] = lrint_clip(y);
        }
        b.align32();
        !b.over
    }

    /// In-place inverse complex DFT (sum of X[k] e^{+2 pi i k n / N}), radix 2.
    fn ifft(&self, re: &mut [f64; N], im: &mut [f64; N]) {
        let mut j = 0usize;
        for i in 1..N {
            let mut bit = N >> 1;
            while j & bit != 0 { j ^= bit; bit >>= 1; }
            j |= bit;
            if i < j { re.swap(i, j); im.swap(i, j); }
        }
        let mut len = 2;
        while len <= N {
            let step = N / len;
            for s in (0..N).step_by(len) {
                for t in 0..len / 2 {
                    let (wc, ws) = self.tw[t * step];
                    let (ar, ai) = (re[s + t + len / 2], im[s + t + len / 2]);
                    let (br, bi) = (ar * wc - ai * ws, ar * ws + ai * wc);
                    let (cr, ci) = (re[s + t], im[s + t]);
                    re[s + t] = cr + br; im[s + t] = ci + bi;
                    re[s + t + len / 2] = cr - br; im[s + t + len / 2] = ci - bi;
                }
            }
            len <<= 1;
        }
    }
}

/// Round to nearest, ties to even, clamped to 16 bits (swresample's flt -> s16, Observed).
fn lrint_clip(y: f64) -> i16 {
    let fl = { let t = y as i64 as f64; if t > y { t - 1.0 } else { t } };
    let d = y - fl;
    let mut r = fl as i64;
    if d > 0.5 || (d == 0.5 && r & 1 != 0) { r += 1; }
    if r > 32767 { 32767 } else if r < -32768 { -32768 } else { r as i16 }
}

/// The frames in one audio packet (the bytes after the track's length field: a 4-byte sample count, then the frames).
pub fn packet_frames(a: &mut Audio, pkt: &[u8], mut f: impl FnMut(&[i16; OUT])) {
    if pkt.len() < 4 {
        return;
    }
    let mut b = Bits::new(&pkt[4..]);
    let total = (pkt.len() - 4) * 8;
    let mut out = [0i16; OUT];
    while b.pos() + 32 < total {
        if !a.frame(&mut b, &mut out) {
            return;
        }
        f(&out);
    }
}
