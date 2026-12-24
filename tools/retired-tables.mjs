#!/usr/bin/env node
// The address and layout tables the C++ glue gives the Rust, as Rust data for the --retire build (round 15 stage 2, s2_system,
// 2026-12-23; src/rust/notes/s2_system.md). The compiler fills these tables in the glue (offsetof, sizeof, &variable); a retired build
// has no glue, so the same values are written down here, read from the object files of a --rust build of the same source.
//   node tools/retired-tables.mjs OBJDIR            writes the src/rust/pathfinding/src/rewire/tables_*.rs
//   node tools/retired-tables.mjs OBJDIR --check    compares them (exit 1: a structure or a variable moved; write them again)
// OBJDIR: <build>/obj of a `link-build --config experimental --compiler clang --arch x64 --rust` build.
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const repo = join(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2), dir = args.find((a) => !a.startsWith("--")), check = args.includes("--check");
if (!dir || !existsSync(dir)) { console.error("usage: node tools/retired-tables.mjs OBJDIR [--check]"); process.exit(2); }
// file -> [object, symbol, exported name, element size: 8 (a pointer or a 64-bit value) or 4, what it is, its length when no _count says it]
const TABLES = {
  mem_time: [
    ["vsdk_timer", "mem_time_timer_d", "mem_time_timer_d", 8, "vsdk/timer.cpp's `mem_time_timer_d`: the addresses of the timer's variables", 7],
    ["vsdk_timestamp", "mem_time_ts_d", "mem_time_ts_d", 8, "vsdk/timestamp.cpp's `mem_time_ts_d`: the tickers", 3],
    ["vsdk_frametime", "mem_time_ft_d", "mem_time_ft_d", 8, "vsdk/frametime.cpp's `mem_time_ft_d`: the frame time's variables", 21]],
  files: [["vsdk_cmdline", "files_cmdline_head", "files_cmdline_head", 8, "vsdk/cmdline.cpp's `files_cmdline_head`: the head of the list of parameters", 1]],
  harness: [
    ["modern_rust_harness", "rs_harness_fields", "rs_harness_fields", 8, "`rs_harness_fields[]` (HARNESS_FIELDS): name, value, then size and kind in one word"],
    ["modern_rust_harness", "rs_harness_field_count", "rs_harness_field_count", 4, "its length"],
    ["modern_repro", "_ZL11script_vars", "rs_harness_script_vars", 8, "modern/repro.cpp's `script_vars[]`: unit, name, address, then kind and size in one word"],
    ["modern_repro", "rs_harness_script_var_count", "rs_harness_script_var_count", 4, "its length"]],
  traces_a: [
    ["modern_rust_traces_a", "rs_traces_a_fields", "rs_traces_a_fields", 8, "`rs_traces_a_fields[]` (TRACES_A_FIELDS): name, value, then size and kind in one word"],
    ["modern_rust_traces_a", "rs_traces_a_field_count", "rs_traces_a_field_count", 4, "its length"]],
  traces_b: [
    ["modern_rust_traces_b", "tb_layout", "tb_layout", 8, "`tb_layout[]`: addresses, offsets and sizes in traces_b/layout.rs's order"],
    ["modern_rust_traces_b", "tb_layout_count", "tb_layout_count", 4, "its length"]],
  table_image: [
    ["modern_rust_table_image", "rs_ti_globals", "rs_ti_globals", 8, "`rs_ti_globals[]` (TI_GLOBALS): the addresses"],
    ["modern_rust_table_image", "rs_ti_global_sizes", "rs_ti_global_sizes", 8, "`rs_ti_global_sizes[]`"],
    ["modern_rust_table_image", "rs_ti_global_count", "rs_ti_global_count", 4, "their length"]],
  host_movies: [
    ["modern_rust_movies", "mv_consts", "mv_consts", 4, "`mv_consts[]`: GR_GLIDE, GR_DIRECT3D, GR_OPENGL, KEY_ESC, FIXED_BUILD, BM_FORMAT_888, sizeof(File), alignof(File)", 8],
    ["modern_rust_movies", "mv_d3d_codes", "mv_d3d_codes", 4, "`mv_d3d_codes[]`: DDERR_SURFACELOST, DD_OK", 2]],
  host_keys: [["modern_rust_host_keys", "_ZZ19host_keys_c_globalsE1g", "host_keys_globals_table", 8, "`host_keys_c_globals()`'s `g`: the addresses of the game's input variables", 11]],
};
const cstr = (b, p) => b.toString("latin1", p, b.indexOf(0, p));
function coff(path) {
  const b = readFileSync(path); if (b.readUInt16LE(0) !== 0x8664) throw new Error(`${path}: not an x64 object`);
  const nsec = b.readUInt16LE(2), psym = b.readUInt32LE(8), nsym = b.readUInt32LE(12), str = psym + nsym * 18, secs = [], syms = [], byName = new Map();
  for (let i = 0; i < nsec; i++) { const p = b.readUInt16LE(16) + 20 + i * 40; let nrel = b.readUInt16LE(p + 32), prel = b.readUInt32LE(p + 24); if (nrel === 0xffff && b.readUInt32LE(p + 36) & 0x01000000) { nrel = b.readUInt32LE(prel) - 1; prel += 10; }
    const rel = new Map(); for (let k = 0; k < nrel; k++) rel.set(b.readUInt32LE(prel + k * 10), [b.readUInt32LE(prel + k * 10 + 4), b.readUInt16LE(prel + k * 10 + 8)]);
    secs.push({ size: b.readUInt32LE(p + 16), raw: b.readUInt32LE(p + 20), rel, bss: !!(b.readUInt32LE(p + 36) & 0x80) }); }
  for (let i = 0; i < nsym; i++) { const p = psym + i * 18, name = b.readUInt32LE(p) === 0 ? cstr(b, str + b.readUInt32LE(p + 4)) : b.toString("latin1", p, p + 8).replace(/\0+$/, "");
    const s = { name, value: b.readUInt32LE(p + 8), sec: b.readInt16LE(p + 12), cls: b[p + 16] }; syms[i] = s; if (s.cls === 2 || s.cls === 3 && !byName.has(name)) byName.set(name, s); i += b[p + 17]; }
  return { b, secs, syms, byName };
}
const objs = new Map(), obj = (o) => { if (!objs.has(o)) objs.set(o, coff(join(dir, o + ".obj"))); return objs.get(o); };
function table(o, sym, el) {
  const c = obj(o), s = c.byName.get(sym); if (!s || s.sec <= 0) throw new Error(`${o}.obj has no ${sym}`);
  const sec = c.secs[s.sec - 1]; let end = sec.size; for (const t of c.syms) if (t && t.sec === s.sec && t.value > s.value && t.value < end && !/^\.L|^\.rdata|^\.data/.test(t.name)) end = t.value;
  if (el === 4 && /count$/.test(sym)) end = s.value + 4;
  const v = []; for (let p = s.value; p + el <= end; p += el) {
    const r = sec.rel.get(p); if (!r) { v.push(el === 4 ? { n: BigInt(sec.bss ? 0 : c.b.readInt32LE(sec.raw + p)) } : { n: sec.bss ? 0n : c.b.readBigUInt64LE(sec.raw + p) }); continue; }
    if (r[1] !== 1) throw new Error(`${sym}+${p - s.value}: relocation type ${r[1]}`);
    const t = c.syms[r[0]], add = Number(c.b.readBigInt64LE(sec.raw + p));
    if (t.sec > 0 && (t.cls === 3 || /^\.L|^\?\?_C/.test(t.name))) { const ts = c.secs[t.sec - 1]; if (ts.bss) throw new Error(`${sym}: points at the unit's own ${t.name}`); v.push({ s: cstr(c.b, ts.raw + t.value + add) }); }   // a string of the unit
    else v.push({ p: t.name, a: add }); }
  return v;
}
let bad = 0, n = 0;
for (const [file, list] of Object.entries(TABLES)) {
  const syms = new Map(); let body = "";
  for (const [o, sym, name, el, what, len] of list) {
    const v = table(o, sym, el); let tail = v.length;   // up to the next symbol: can hold padding or the unit's strings, so the length comes from _count or the row
    const counted = list.find(([, c]) => c === sym.replace(/s$/, "") + "_count" || c === sym + "_count" || (sym === "_ZL11script_vars" && c === "rs_harness_script_var_count"));
    if (counted) { const k = Number(table(counted[0], counted[1], 4)[0].n), per = /_fields$/.test(sym) ? 3 : sym === "_ZL11script_vars" ? 4 : 1; if (v.length < k * per) throw new Error(`${sym}: ${v.length} words, ${k} rows`); tail = k * per; } else if (sym === "rs_ti_global_sizes") tail = Number(table(o, "rs_ti_global_count", 4)[0].n);
    else if (len) { if (v.length < len) throw new Error(`${sym}: ${v.length} elements, ${len} expected`); tail = len; } else if (!(el === 4 && v.length === 1)) throw new Error(`${sym}: no length`);
    v.length = tail; n += v.length;
    body += `\n/// ${what} (${o}.obj).\n#[no_mangle]\n`;
    if (el === 4 && v.length === 1) { body += `pub static ${name}: i32 = ${v[0].n};\n`; continue; }
    if (el === 4) { body += `pub static ${name}: [i32; ${v.length}] = [${v.map((x) => x.n).join(", ")}];\n`; continue; }
    body += `pub static ${name}: Table<${v.length}> = Table([\n`;
    for (const x of v) { if (x.s != null) body += `    s(c${JSON.stringify(x.s)}),\n`; else if (x.p) { if (!syms.has(x.p)) syms.set(x.p, `d${syms.size}`); body += `    a(&raw const ${syms.get(x.p)}, ${x.a}),\n`; } else body += `    n(0x${x.n.toString(16)}),\n`; }
    body += "]);\n";
  }
  let out = `//! Written by tools/retired-tables.mjs from the objects of a --rust build; do not edit (--check compares). The tables the C++ glue of\n//! this module fills with the compiler's offsetof, sizeof and addresses, for the --retire build, which has no glue.\n#![allow(non_upper_case_globals, dead_code)]\n`;
  if (/Table\(/.test(body)) out += `\n/// Words of 8 bytes: an address, a string or a number.\n#[repr(C, align(16))]\npub struct Table<const N: usize>([*const u8; N]);\nunsafe impl<const N: usize> Sync for Table<N> {}\nconst fn n(v: usize) -> *const u8 {\n    core::ptr::without_provenance(v)\n}\nconst fn s(v: &'static core::ffi::CStr) -> *const u8 {\n    v.as_ptr().cast()\n}\nconst fn a(v: *const u8, off: isize) -> *const u8 {\n    v.wrapping_offset(off)\n}\n`;
  if (syms.size) out += `\nextern "C" {\n${[...syms].map(([s, d]) => `    #[link_name = "${s}"] static ${d}: u8;`).join("\n")}\n}\n`;
  out += body; const p = join(repo, "src", "rust", "pathfinding", "src", "rewire", `tables_${file}.rs`);
  if (check) { const same = existsSync(p) && readFileSync(p, "utf8").replace(/\r\n/g, "\n") === out; if (!same) { bad++; console.log(`DIFFERS: rewire/tables_${file}.rs`); } } else writeFileSync(p, out);
}
console.log(`${n} words in ${Object.keys(TABLES).length} files${check ? `, ${bad} files differ` : " written"}`); process.exit(bad ? 1 : 0);
