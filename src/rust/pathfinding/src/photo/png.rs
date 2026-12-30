//! A picture as a PNG file: 24 bits, not compressed (stored blocks), so the crate needs nothing for it. About 3 MB at 1366x768.
use alloc::vec::Vec;

const fn table() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ c >> 1 } else { c >> 1 };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}
static CRC: [u32; 256] = table();

fn crc(b: &[u8]) -> u32 {
    !b.iter().fold(!0, |c, &x| CRC[((c ^ x as u32) & 0xff) as usize] ^ c >> 8)
}
fn adler(parts: impl Iterator<Item = u8>) -> u32 {
    let (mut a, mut b, mut n) = (1u32, 0u32, 0);
    for x in parts {
        a += x as u32;
        b += a;
        n += 1;
        if n == 5552 {
            (a, b, n) = (a % 65521, b % 65521, 0);
        }
    }
    b % 65521 << 16 | a % 65521
}

/// A chunk whose length is known before its content.
fn chunk(out: &mut Vec<u8>, name: &[u8; 4], len: usize, fill: impl FnOnce(&mut Vec<u8>)) {
    out.extend_from_slice(&(len as u32).to_be_bytes());
    let at = out.len();
    out.extend_from_slice(name);
    fill(out);
    debug_assert_eq!(out.len(), at + 4 + len);
    let c = crc(&out[at..]);
    out.extend_from_slice(&c.to_be_bytes());
}

const BLOCK: usize = 65535;

/// `pixel(x, y)`: red, green, blue, from the upper left corner.
pub fn file(w: usize, h: usize, pixel: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
    let row = 1 + 3 * w; // the filter's number (0: none) before each line
    let raw = row * h;
    let mut lines = Vec::with_capacity(raw);
    for y in 0..h {
        lines.push(0);
        for x in 0..w {
            lines.extend_from_slice(&pixel(x, y));
        }
    }
    let blocks = raw.div_ceil(BLOCK).max(1);
    let data = 2 + 5 * blocks + raw + 4;
    let mut out = Vec::with_capacity(data + 100);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    chunk(&mut out, b"IHDR", 13, |o| {
        o.extend_from_slice(&(w as u32).to_be_bytes());
        o.extend_from_slice(&(h as u32).to_be_bytes());
        o.extend_from_slice(&[8, 2, 0, 0, 0]);
    });
    chunk(&mut out, b"IDAT", data, |o| {
        o.extend_from_slice(&[0x78, 0x01]);
        for i in 0..blocks {
            let part = &lines[i * BLOCK..raw.min((i + 1) * BLOCK)];
            o.push((i + 1 == blocks) as u8);
            o.extend_from_slice(&(part.len() as u16).to_le_bytes());
            o.extend_from_slice(&(!(part.len() as u16)).to_le_bytes());
            o.extend_from_slice(part);
        }
        o.extend_from_slice(&adler(lines.iter().copied()).to_be_bytes());
    });
    chunk(&mut out, b"IEND", 0, |_| {});
    out
}

/// photo-0001.png ...
pub fn name(n: u32) -> alloc::string::String {
    alloc::format!("photo-{n:04}.png")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sums_of_the_standards() {
        assert_eq!(crc(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc(b"IEND"), 0xae42_6082);
        assert_eq!(adler(b"Wikipedia".iter().copied()), 0x11e6_0398);
        let long = alloc::vec![0xffu8; 200_000];
        let slow = long.iter().fold((1u64, 0u64), |(a, b), &x| ((a + x as u64) % 65521, (b + (a + x as u64)) % 65521));
        assert_eq!(adler(long.iter().copied()) as u64, slow.1 << 16 | slow.0);
    }

    /// Reads the file again: the chunks, their sums, the stored blocks.
    fn read(f: &[u8]) -> (usize, usize, Vec<u8>) {
        assert_eq!(&f[..8], b"\x89PNG\r\n\x1a\n");
        let be = |i: usize| u32::from_be_bytes(f[i..i + 4].try_into().unwrap()) as usize;
        let (mut at, mut size, mut raw) = (8, (0, 0), Vec::new());
        while at < f.len() {
            let n = be(at);
            assert_eq!(crc(&f[at + 4..at + 8 + n]) as usize, be(at + 8 + n));
            let d = &f[at + 8..at + 8 + n];
            match &f[at + 4..at + 8] {
                b"IHDR" => size = (be(at + 8), be(at + 12)),
                b"IDAT" => {
                    assert_eq!((d[0] as u32 * 256 + d[1] as u32) % 31, 0);
                    let mut p = 2;
                    loop {
                        let n = u16::from_le_bytes([d[p + 1], d[p + 2]]);
                        assert_eq!(!n, u16::from_le_bytes([d[p + 3], d[p + 4]]));
                        raw.extend_from_slice(&d[p + 5..p + 5 + n as usize]);
                        let last = d[p] == 1;
                        p += 5 + n as usize;
                        if last {
                            break;
                        }
                    }
                    assert_eq!(d[p..], adler(raw.iter().copied()).to_be_bytes());
                }
                b"IEND" => assert_eq!(at + 12, f.len()),
                _ => panic!(),
            }
            at += 12 + n;
        }
        (size.0, size.1, raw)
    }
    #[test]
    fn a_picture_comes_back() {
        for (w, h) in [(1, 1), (3, 2), (300, 200), (21845, 1), (21845, 2)] {
            let px = |x: usize, y: usize| [x as u8, y as u8, (x * 7 + y) as u8];
            let (rw, rh, raw) = read(&file(w, h, px));
            assert_eq!((rw, rh, raw.len()), (w, h, h * (1 + 3 * w)));
            for (x, y) in [(0, 0), (w - 1, 0), (w / 2, h - 1), (w - 1, h - 1)] {
                let at = y * (1 + 3 * w);
                assert_eq!((raw[at], &raw[at + 1 + 3 * x..at + 4 + 3 * x]), (0, &px(x, y)[..]));
            }
        }
    }
    #[test]
    fn names() {
        assert_eq!((name(1).as_str(), name(12345).as_str()), ("photo-0001.png", "photo-12345.png"));
    }
}
