//! The arithmetic of display.cpp, gamma.cpp and host.cpp without a Win32 call, for the unit tests and the difftest
//! (host_display/difftest.cpp runs the C++'s own expressions on the same inputs): the output map, the window's fit, the
//! thumbnail's box filter, the captures' down-sampling, the address table, the log line, the FNV-1a hash.
#![allow(dead_code)]

/// display.cpp's `display_map`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Map {
    pub cw: i32,
    pub ch: i32,
    pub scale: f64,
    pub off_x: i32,
    pub off_y: i32,
    pub off_y_top: i32,
    pub menu_shift: bool,
}

/// `(int)(v < 0 ? v - 0.5 : v + 0.5)`.
#[inline]
pub fn round_int(v: f64) -> i32 {
    (if v < 0.0 { v - 0.5 } else { v + 0.5 }) as i32
}

/// get_map after its checks (client size above 0, game size above 0): `state` is gameseq_state_cur, `full_panel`
/// exp_ws_full_panel() (only asked in play, as the C++'s `&&`), `center` [Display] CenterMenus.
pub fn compute_map(cw: i32, ch: i32, max_w: i32, max_h: i32, state: i32, full_panel: impl Fn() -> bool, center: i32) -> Option<Map> {
    if cw <= 0 || ch <= 0 {
        return None;
    }
    let sx = cw as f64 / max_w as f64;
    let sy = ch as f64 / max_h as f64;
    let scale = if sx < sy { sx } else { sy };
    let off_x = ((cw as f64 - max_w as f64 * scale) / 2.0 + 0.5) as i32;
    let off_y = ((ch as f64 - max_h as f64 * scale) / 2.0 + 0.5) as i32;
    let mut m = Map { cw, ch, scale, off_x, off_y, off_y_top: off_y, menu_shift: false };
    let panel = state == 4 && full_panel();
    if center != 0 && max_w > 1024 && (state != 4 || panel) {
        m.off_x += (((max_w - 1024) as f64) / 2.0 * m.scale + 0.5) as i32;
        m.menu_shift = state != 4;
    }
    if center != 0 && max_h > 768 && (state != 4 || panel) {
        let d = (((max_h - 768) as f64) / 2.0 * m.scale + 0.5) as i32;
        m.off_y -= d;
        m.off_y_top += d;
        m.menu_shift = state != 4;
    }
    Some(m)
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// window_rect's windowed branch: the client size `w` x `h` in the work area `wa`, `adjust` = AdjustWindowRect with
/// WS_OVERLAPPEDWINDOW.
pub fn window_rect_windowed(w: i32, h: i32, wa: Rect, adjust: &mut dyn FnMut(&mut Rect)) -> Rect {
    let mut r = Rect { left: 0, top: 0, right: w, bottom: h };
    adjust(&mut r);
    let fw = (r.right - r.left) - w;
    let fh = (r.bottom - r.top) - h;
    let mut fit = 1.0f64;
    if w > 0 && h > 0 {
        let fx = ((wa.right - wa.left) - fw) as f64 / w as f64;
        let fy = ((wa.bottom - wa.top) - fh) as f64 / h as f64;
        fit = if fx < fy { fx } else { fy };
    }
    if fit < 1.0 && fit > 0.0 {
        r = Rect { left: 0, top: 0, right: round_int(w as f64 * fit), bottom: round_int(h as f64 * fit) };
        adjust(&mut r);
    }
    let ww = r.right - r.left;
    let hh = r.bottom - r.top;
    let mut x = wa.left + ((wa.right - wa.left) - ww) / 2;
    let mut y = wa.top + ((wa.bottom - wa.top) - hh) / 2;
    if x < wa.left {
        x = wa.left;
    }
    if y < wa.top {
        y = wa.top;
    }
    Rect { left: x, top: y, right: x + ww, bottom: y + hh }
}

/// The game rectangle `x, y, w, h` (game pixels) in window pixels: edges mapped, as modern_gl_viewport and the
/// thumbnail's read-back do. Returns (x0, y0, x1, y1).
pub fn map_rect(m: &Map, x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    (
        m.off_x + round_int(x as f64 * m.scale),
        m.off_y + round_int(y as f64 * m.scale),
        m.off_x + round_int((x + w) as f64 * m.scale),
        m.off_y + round_int((y + h) as f64 * m.scale),
    )
}

/// modern_gl_read_pixels' box filter: `src` is fw x fh RGBA, `dst` w x h RGBA.
pub fn box_filter(src: &[u8], fw: i32, fh: i32, dst: &mut [u8], w: i32, h: i32) {
    for dy in 0..h {
        let sy0 = dy * fh / h;
        let mut sy1 = (dy + 1) * fh / h;
        if sy1 <= sy0 {
            sy1 = sy0 + 1;
        }
        for dx in 0..w {
            let sx0 = dx * fw / w;
            let mut sx1 = (dx + 1) * fw / w;
            if sx1 <= sx0 {
                sx1 = sx0 + 1;
            }
            let mut sum = [0u32; 4];
            let mut n = 0u32;
            let mut sy = sy0;
            while sy < sy1 && sy < fh {
                let mut sx = sx0;
                while sx < sx1 && sx < fw {
                    let o = (sy as usize * fw as usize + sx as usize) * 4;
                    for c in 0..4 {
                        sum[c] = sum[c].wrapping_add(src[o + c] as u32);
                    }
                    sx += 1;
                    n += 1;
                }
                sy += 1;
            }
            let o = (dy as usize * w as usize + dx as usize) * 4;
            for c in 0..4 {
                dst[o + c] = if n != 0 { (sum[c] / n) as u8 } else { 0 };
            }
        }
    }
}

/// The 54 bytes of the BMP headers (BITMAPFILEHEADER, packed, and BITMAPINFOHEADER) of a 24-bit bottom-up picture.
pub fn bmp_header(ow: i32, oh: i32, ostride: i32) -> [u8; 54] {
    let mut h = [0u8; 54];
    let image = (ostride * oh) as u32;
    h[0] = b'B';
    h[1] = b'M';
    h[2..6].copy_from_slice(&(54u32.wrapping_add(image)).to_le_bytes());
    h[10..14].copy_from_slice(&54u32.to_le_bytes());
    h[14..18].copy_from_slice(&40u32.to_le_bytes());
    h[18..22].copy_from_slice(&ow.to_le_bytes());
    h[22..26].copy_from_slice(&oh.to_le_bytes());
    h[26..28].copy_from_slice(&1u16.to_le_bytes());
    h[28..30].copy_from_slice(&24u16.to_le_bytes());
    // biCompression BI_RGB = 0
    h[34..38].copy_from_slice(&image.to_le_bytes());
    h
}

/// save_frame's down-sampling: `full` is the back buffer read bottom-up as BGR rows of `stride` bytes; `out` gets
/// ow x oh rows of `ostride` bytes (zeroed by the caller), every `s`-th pixel.
pub fn downsample_bgr(full: &[u8], stride: i32, s: i32, ow: i32, oh: i32, ostride: i32, out: &mut [u8]) {
    for y in 0..oh {
        for x in 0..ow {
            let d = (y * ostride + x * 3) as usize;
            let f = ((y * s) * stride + (x * s) * 3) as usize;
            out[d..d + 3].copy_from_slice(&full[f..f + 3]);
        }
    }
}

/// modern_capture_bgra's down-sampling: `bgra` is w x h, top row first; `out` bottom-up BGR rows.
pub fn downsample_bgra(bgra: &[u8], w: i32, h: i32, s: i32, ow: i32, oh: i32, ostride: i32, out: &mut [u8]) {
    for y in 0..oh {
        for x in 0..ow {
            let d = (y * ostride + x * 3) as usize;
            let f = (((h - 1 - y * s) as isize as usize) * w as usize + (x * s) as usize) * 4;
            out[d..d + 3].copy_from_slice(&bgra[f..f + 3]);
        }
    }
}

/// host.cpp's `addr_row`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AddrRow {
    pub orig: u32,
    pub size: u32,
    pub va: u64,
}
const _: () = assert!(core::mem::size_of::<AddrRow>() == 16);

/// One `%x` / `%I64x` of fscanf at `*i`: leading white space, an optional sign, an optional 0x, at least one hex digit.
fn scan_hex(t: &[u8], i: &mut usize) -> Option<u64> {
    while *i < t.len() && matches!(t[*i], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        *i += 1;
    }
    let mut neg = false;
    if *i < t.len() && (t[*i] == b'+' || t[*i] == b'-') {
        neg = t[*i] == b'-';
        *i += 1;
    }
    if *i + 1 < t.len() && t[*i] == b'0' && (t[*i + 1] == b'x' || t[*i + 1] == b'X') && *i + 2 < t.len() && (t[*i + 2] as char).is_ascii_hexdigit() {
        *i += 2;
    }
    let mut v: u64 = 0;
    let mut any = false;
    while *i < t.len() {
        let c = t[*i];
        let d = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => break,
        };
        v = v.wrapping_mul(16).wrapping_add(d as u64);
        any = true;
        *i += 1;
    }
    if !any {
        return None;
    }
    Some(if neg { v.wrapping_neg() } else { v })
}

/// The next row of `fscanf(f, "%x %x %I64x", ...)`, or None where the C++'s loop stops.
pub fn scan_row(t: &[u8], i: &mut usize) -> Option<AddrRow> {
    let orig = scan_hex(t, i)? as u32;
    let size = scan_hex(t, i)? as u32;
    let va = scan_hex(t, i)?;
    Some(AddrRow { orig, size, va })
}

/// modern_sum_va's look-up in the sorted rows.
pub fn sum_va(rows: &[AddrRow], slide: i64, a: u32) -> usize {
    let (mut lo, mut hi) = (0usize, rows.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if rows[mid].orig <= a {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        return 0;
    }
    let r = rows[lo - 1];
    if a.wrapping_sub(r.orig) >= (if r.size != 0 { r.size } else { 1 }) {
        return 0;
    }
    (r.va as i64).wrapping_add(slide).wrapping_add(a.wrapping_sub(r.orig) as i64) as usize
}

/// modern_log's line: the time stamp "hh:mm:ss.mmm ", the message as `_vsnprintf` left it in the 1,008 bytes after it
/// (`r`: its result, -1 when the message did not fit), "\r\n". Returns the length.
pub fn log_line(out: &mut [u8; 1024], hms: (u16, u16, u16, u16), msg: &[u8], r: i32) -> usize {
    let mut ts: super::cfmt::Buf<32> = super::cfmt::Buf::new();
    let two = |b: &mut super::cfmt::Buf<32>, v: u16| {
        if v < 10 {
            b.s(b"0");
        }
        b.u(v as u64);
    };
    two(&mut ts, hms.0);
    ts.s(b":");
    two(&mut ts, hms.1);
    ts.s(b":");
    two(&mut ts, hms.2);
    ts.s(b".");
    if hms.3 < 100 {
        ts.s(b"0");
    }
    if hms.3 < 10 {
        ts.s(b"0");
    }
    ts.u(hms.3 as u64);
    ts.s(b" ");
    let t = ts.n.min(1024);
    out[..t].copy_from_slice(&ts.b[..t]);
    let room = 1024 - t - 3;
    let m = msg.len().min(room);
    out[t..t + m].copy_from_slice(&msg[..m]);
    let mut n = t as i32 + r;
    if n < 0 || n > 1024 - 3 {
        n = 1024 - 3;
    }
    let mut n = n as usize;
    out[n] = b'\r';
    n += 1;
    out[n] = b'\n';
    n += 1;
    n
}

/// FNV-1a 64 (host_trace.cpp's modern_host_trace_hash).
pub fn fnv1a64(b: &[u8]) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for &c in b {
        h = (h ^ c as u64).wrapping_mul(1099511628211);
    }
    h
}

/// gamma.cpp's ramp from gr_gamma_ramp: each value clamped to 0..255, v << 8 | v, the same for red, green and blue.
pub fn ramp_from(table: &[i32; 256], out: &mut [[u16; 256]; 3]) {
    for i in 0..256 {
        let v = table[i].clamp(0, 255) as u16;
        let w = v << 8 | v;
        out[0][i] = w;
        out[1][i] = w;
        out[2][i] = w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_borderless_1440p() {
        let m = compute_map(2560, 1440, 1024, 768, 4, || false, 1).unwrap();
        assert_eq!((m.off_x, m.off_y, m.off_y_top, m.menu_shift), (320, 0, 0, false));
        assert_eq!(m.scale, 1.875);
        let m = compute_map(2560, 1440, 1280, 768, 2, || false, 1).unwrap();
        assert!(m.menu_shift);
    }
    #[test]
    fn rows_scan_like_fscanf() {
        let t = b"401000 20 600f70\r\n401020 20 600f80\nzz 1 2";
        let mut i = 0;
        let a = scan_row(t, &mut i).unwrap();
        let b = scan_row(t, &mut i).unwrap();
        assert_eq!(a, AddrRow { orig: 0x401000, size: 0x20, va: 0x600f70 });
        assert_eq!(b.orig, 0x401020);
        assert!(scan_row(t, &mut i).is_none());
        let rows = [a, b];
        assert_eq!(sum_va(&rows, 0x1000, 0x401004), 0x601f74);
        assert_eq!(sum_va(&rows, 0, 0x400000), 0);
        assert_eq!(sum_va(&rows, 0, 0x401040), 0);
    }
    #[test]
    fn log_line_cut() {
        let mut o = [0u8; 1024];
        let n = log_line(&mut o, (1, 2, 3, 4), b"hello", 5);
        assert_eq!(&o[..n], b"01:02:03.004 hello\r\n");
        let n = log_line(&mut o, (1, 2, 3, 4), &[b'x'; 1008], -1);
        assert_eq!(&o[..n], b"01:02:03.004\r\n");
        let n = log_line(&mut o, (1, 2, 3, 4), &[b'x'; 1008], 1008);
        assert_eq!(n, 1023);
    }
}
