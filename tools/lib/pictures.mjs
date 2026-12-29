// Small picture helpers for tools/picture-pairs.mjs: read the exe's 32-bit BMPs, count differing pixels, put two pictures side by side, write
// a PNG. Pictures are { w, h, px } with px = R, G, B bytes from the top left.
import { readFileSync, writeFileSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";

/** An uncompressed 24- or 32-bit BMP (blue first), bottom-up or top-down. */
export function readBmp(path) {
  const b = readFileSync(path), off = b.readUInt32LE(10), w = b.readInt32LE(18), hr = b.readInt32LE(22), n = b.readUInt16LE(28) / 8;
  if (b.toString("latin1", 0, 2) !== "BM" || (n !== 3 && n !== 4)) throw new Error(`${path}: not a 24- or 32-bit BMP`);
  const h = Math.abs(hr), stride = (w * n + 3) & ~3, px = Buffer.alloc(w * h * 3);
  if (off + stride * h > b.length) throw new Error(`${path}: the file is too short`);
  for (let y = 0; y < h; y++) {
    let s = off + (hr < 0 ? y : h - 1 - y) * stride, d = y * w * 3;
    for (let x = 0; x < w; x++, s += n, d += 3) { px[d] = b[s + 2]; px[d + 1] = b[s + 1]; px[d + 2] = b[s]; }
  }
  return { w, h, px };
}

export function writePng(path, { w, h, px }) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) px.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3);
  const chunk = (type, data) => {
    const td = Buffer.concat([Buffer.from(type, "latin1"), data]), len = Buffer.alloc(4), crc = Buffer.alloc(4);
    len.writeUInt32BE(data.length); crc.writeUInt32BE(crc32(td) >>> 0);
    return Buffer.concat([len, td, crc]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  writeFileSync(path, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw, { level: 6 })), chunk("IEND", Buffer.alloc(0))]));
}

/** How two pictures of one size differ: pixels with any difference, pixels where a channel differs by more than `tolerance`, the largest
 *  difference, the mean over all channels, and the box around the pixels that differ at all. */
export function difference(a, b, tolerance = 8) {
  if (a.w !== b.w || a.h !== b.h) throw new Error(`the pictures have different sizes: ${a.w}x${a.h} and ${b.w}x${b.h}`);
  let any = 0, over = 0, max = 0, sum = 0, x0 = a.w, y0 = a.h, x1 = -1, y1 = -1;
  for (let y = 0, i = 0; y < a.h; y++) for (let x = 0; x < a.w; x++, i += 3) {
    const r = Math.abs(a.px[i] - b.px[i]), g = Math.abs(a.px[i + 1] - b.px[i + 1]), l = Math.abs(a.px[i + 2] - b.px[i + 2]), m = Math.max(r, g, l);
    if (!m) continue;
    any++; sum += r + g + l; if (m > max) max = m; if (m > tolerance) over++;
    if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
  }
  return { pixels: a.w * a.h, any, over, max, mean: sum / (a.w * a.h * 3), box: any ? [x0, y0, x1, y1] : null };
}

/** The difference as a picture: each channel's difference times `gain`. */
export function differencePicture(a, b, gain = 4) {
  const px = Buffer.alloc(a.px.length);
  for (let i = 0; i < px.length; i++) px[i] = Math.min(255, Math.abs(a.px[i] - b.px[i]) * gain);
  return { w: a.w, h: a.h, px };
}

/** A part of a picture, each pixel `zoom` times as large. */
export function crop(p, x, y, w, h, zoom = 1) {
  if (x < 0 || y < 0 || w < 1 || h < 1 || x + w > p.w || y + h > p.h) throw new Error(`the part ${x},${y},${w},${h} is not inside ${p.w}x${p.h}`);
  const px = Buffer.alloc(w * zoom * h * zoom * 3);
  for (let r = 0, d = 0; r < h * zoom; r++) for (let c = 0; c < w * zoom; c++, d += 3) {
    const s = ((y + Math.floor(r / zoom)) * p.w + x + Math.floor(c / zoom)) * 3;
    px[d] = p.px[s]; px[d + 1] = p.px[s + 1]; px[d + 2] = p.px[s + 2];
  }
  return { w: w * zoom, h: h * zoom, px };
}

/** Pictures of one height in a row, with a white line of 4 pixels between them. */
export function sideBySide(...list) {
  const h = list[0].h, w = list.reduce((n, p) => n + p.w, 0) + 4 * (list.length - 1), px = Buffer.alloc(w * h * 3, 255);
  let x = 0;
  for (const p of list) {
    if (p.h !== h) throw new Error("pictures of different heights");
    for (let y = 0; y < h; y++) p.px.copy(px, (y * w + x) * 3, y * p.w * 3, (y + 1) * p.w * 3);
    x += p.w + 4;
  }
  return { w, h, px };
}
