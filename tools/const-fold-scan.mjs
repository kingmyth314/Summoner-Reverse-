// Find constant float expressions that clang folded in double (round 10, 2026-12-18).
//
// The clang builds compile with -ffp-eval-method=double, the x87's precision. A float literal keeps its float value there,
// but an expression of literals (1.0f / 255.0f, 2048.0f / 65535.0f) is folded in double, where VC6 stored the result as a
// float constant in Sum.exe's .rdata. A product with it can then land on the other side of a whole number.
// Such a constant shows in the 64-bit object as an 8-byte operand that is not the double of any float: this script lists
// every one, with its source line (the objects have line tables, so header inlines and macros are found too), and the
// constants of the same value in the Sum.exe function the source comment names.
//
// usage: node tools/const-fold-scan.mjs [--obj DIR] [--all] [--json FILE]      needs CLANG_DIR, Summoner/Sum.exe, built objects
//   --obj DIR   an object folder of link-build (default build/link-exp-clang-x64/obj); only game_* and vsdk_* are read
//   --all       also the three classes left out by default:
//                 "threshold": a value halfway between two floats (or one step off). clang folds (float)x > c into a
//                              comparison of the unrounded x; the result is the same;
//                 "literal":   Sum.exe's function reads the same value as a double, so the source's literal is a double
//                 "pair":      two float literals next to each other, loaded by one 8-byte move.
// Not found: an expression whose folded value is a float anyway, one folded into an integer, and a division the source
// writes as x / 255.0f where VC6 multiplied by the reciprocal (clang divides; compare with tools/asm.mjs by hand).
import { readFileSync, readdirSync, existsSync, writeFileSync, statSync } from "node:fs";
import { spawnSync, execFileSync } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { loadSymbols, loadFunctions } from "./symbols.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const dir = resolve(opt("--obj", join(repo, "build", "link-exp-clang-x64", "obj"))), all = args.includes("--all");
const CLANG = process.env.CLANG_DIR, objdump = CLANG && join(CLANG, "llvm-objdump.exe");
const exePath = join(repo, "Summoner", "Sum.exe");
if (!objdump || !existsSync(objdump) || !existsSync(dir) || !existsSync(exePath)) {
  console.error("needs CLANG_DIR, an object folder (--obj) and Summoner/Sum.exe"); process.exit(2);
}

// ---- Sum.exe: the float and double constants each function reads -----------------------------------------------------
const exe = readFileSync(exePath), pe = exe.readUInt32LE(0x3c), base = exe.readUInt32LE(pe + 0x34);
const sections = [];
for (let i = 0, p = pe + 24 + exe.readUInt16LE(pe + 20); i < exe.readUInt16LE(pe + 6); i++, p += 40)
  sections.push({ va: base + exe.readUInt32LE(p + 12), size: exe.readUInt32LE(p + 16), raw: exe.readUInt32LE(p + 20) });
const fileOff = (va) => { const s = sections.find((x) => va >= x.va && va < x.va + x.size); return s ? va - s.va + s.raw : -1; };
const asmPath = join(repo, "build", "sum.asm");
if (!existsSync(asmPath) || statSync(asmPath).mtimeMs < statSync(exePath).mtimeMs)
  writeFileSync(asmPath, execFileSync(objdump, ["-d", "--no-show-raw-insn", "-M", "intel", exePath], { maxBuffer: 1 << 30 }));
const { symbols } = loadSymbols();
const starts = [...new Set([...(loadFunctions() ?? []).map((f) => f.addr), ...symbols.filter((s) => s.kind === "func").map((s) => s.addr)])].sort((a, b) => a - b);
const refs = [];                      // { at, op, size, va, value }
for (const l of readFileSync(asmPath, "latin1").split("\n")) {
  const m = /^\s*([0-9a-f]+):\s+(f\w+)\s+(dword|qword) ptr \[(0x[0-9a-f]+)\]/.exec(l);
  if (!m) continue;
  const va = parseInt(m[4], 16), o = fileOff(va), size = m[3] === "dword" ? 4 : 8;
  if (o >= 0) refs.push({ at: parseInt(m[1], 16), op: m[2], size, va, value: size === 4 ? exe.readFloatLE(o) : exe.readDoubleLE(o) });
}
function sumRefs(addr) {
  if (!addr) return [];
  const next = starts.find((a) => a > addr) ?? Infinity;
  return refs.filter((r) => r.at >= addr && r.at < next);
}

// ---- the source comment "// 0x... Confidence" above a line ------------------------------------------------------------
const sources = new Map();
function addrAbove(file, line) {
  if (!sources.has(file)) sources.set(file, existsSync(file) ? readFileSync(file, "latin1").split(/\r?\n/) : []);
  const L = sources.get(file);
  for (let i = Math.min(line, L.length) - 1; i >= 0; i--) { const m = /^\/\/ 0x([0-9a-f]{6})\b/.exec(L[i]); if (m) return parseInt(m[1], 16); }
  return 0;
}
const sourceLine = (file, line) => { addrAbove(file, 1); return (sources.get(file)[line - 1] ?? "").trim(); };

// ---- the objects ------------------------------------------------------------------------------------------------------
const buf = new DataView(new ArrayBuffer(8));
const isFloat = (v) => Math.fround(v) === v || !Number.isFinite(v);
const halfway = (v) => { buf.setFloat64(0, v); return Math.abs((buf.getUint32(4) & 0x1fffffff) - 0x10000000) <= 1; };
// Two float literals stored together (a vector2 or two fields), loaded as one 8-byte value.
const pair = (op, v) => {
  if (!/^(movs|movu?p|mova)|^mov/.test(op)) return false;
  buf.setFloat64(0, v);
  return [0, 4].every((k) => { const x = buf.getFloat32(k); return Number.isFinite(x) && Math.fround(Number(x.toPrecision(6))) === x; });
};
const plausible = (v) => Number.isFinite(v) && v !== 0 && Math.abs(v) > 1e-15 && Math.abs(v) < 1e15;
function rdataOf(file) {
  const b = readFileSync(file), n = b.readUInt16LE(2), names = b.readUInt32LE(8) + 18 * b.readUInt32LE(12);
  for (let i = 0, p = 20 + b.readUInt16LE(16); i < n; i++, p += 40) {
    let name = b.toString("latin1", p, p + 8).replace(/\0.*$/, "");
    if (name[0] === "/") { const q = names + Number(name.slice(1)); name = b.toString("latin1", q, b.indexOf(0, q)); }
    if (name === ".rdata") { const raw = b.readUInt32LE(p + 20), size = b.readUInt32LE(p + 16); return b.subarray(raw, raw + size); }
  }
  return Buffer.alloc(0);
}
const hits = [], failed = [];
const objs = readdirSync(dir).filter((f) => /^(game|vsdk)_.*\.obj$/.test(f)).sort();
for (const o of objs) {
  const r = spawnSync(objdump, ["-d", "-r", "-l", "-C", "--no-show-raw-insn", join(dir, o)], { encoding: "latin1", maxBuffer: 1 << 29 });
  if (r.status !== 0) { failed.push(o); continue; }
  const rdata = rdataOf(join(dir, o)), main = o.replace(/\.obj$/, "").replace(/^(game|vsdk)_/, "$1/");
  let fn = "", file = "", line = 0, mainFile = "", mainLine = 0, pending = null;
  const add = (op, v) => {
    if (isFloat(v) || !plausible(v)) return;
    hits.push({ obj: o, fn, op, value: v, file, line, mainFile, mainLine });
  };
  for (const l of r.stdout.split(/\r?\n/)) {
    let m;
    if ((m = /^[0-9a-f]+ <(.*)>:$/.exec(l))) { fn = m[1]; mainFile = ""; pending = null; continue; }
    if ((m = /^; (.*\.(?:cpp|h|c|inc)):(\d+)$/.exec(l))) {
      file = m[1].replace(/\\/g, "/"); line = Number(m[2]);
      if (file.endsWith(main + ".cpp")) { mainFile = file; mainLine = line; }
      continue;
    }
    if (pending && (m = /IMAGE_REL_AMD64_REL32(?:_\d)?\s+\.rdata(?:\+0x([0-9a-f]+))?\s*$/.exec(l))) {
      const at = pending.disp + (m[1] ? parseInt(m[1], 16) : 0);
      for (let k = 0; k < pending.n; k++) if (at + 8 * k + 8 <= rdata.length) add(pending.op, rdata.readDoubleLE(at + 8 * k));
      pending = null; continue;
    }
    m = /^\s*[0-9a-f]+:\s+(\w+)\s+(.*)$/.exec(l);
    if (!m) continue;
    pending = null;
    const [, op, rest] = m, ri = /(0x[0-9a-f]+)?\(%rip\)/.exec(rest);
    if (op === "movabsq") { const q = /\$(-?)0x([0-9a-f]+)/.exec(rest); if (q) { buf.setBigUint64(0, BigInt.asUintN(64, BigInt("0x" + q[2]) * (q[1] ? -1n : 1n))); add(op, buf.getFloat64(0)); } continue; }
    if (!ri) continue;
    const n = /sd$|^movddup$|^movq$|^movlpd$|^movhpd$/.test(op) ? 1 : /pd$/.test(op) ? 2 : 0;
    if (n) pending = { op, n, disp: ri[1] ? parseInt(ri[1], 16) : 0 };
  }
}

// ---- classes and the report -------------------------------------------------------------------------------------------
for (const h of hits) {
  h.sum = addrAbove(h.mainFile || h.file, h.mainFile ? h.mainLine : h.line);
  const near = sumRefs(h.sum).filter((r) => Math.abs(Math.abs(r.value) - Math.abs(h.value)) <= Math.abs(h.value) * 1e-6);
  h.refs = [...new Map(near.map((r) => [r.va, { va: r.va, size: r.size, value: r.value, ops: [...new Set(near.filter((x) => x.va === r.va).map((x) => x.op))] }])).values()];
  h.cls = halfway(h.value) ? "threshold" : pair(h.op, h.value) ? "pair"
    : h.refs.some((r) => r.size === 8 && Math.abs(r.value) === Math.abs(h.value)) ? "literal" : "folded";
  h.text = sourceLine(h.file, h.line);
}
const key = (h) => [h.cls, h.file, h.line, h.value, h.sum].join("|");
const uniq = [...new Map(hits.map((h) => [key(h), h])).values()].filter((h) => all || h.cls === "folded");
for (const h of uniq) h.users = [...new Set(hits.filter((x) => x.file === h.file && x.line === h.line).map((x) => x.obj))].length;
uniq.sort((a, b) => a.cls.localeCompare(b.cls) || a.file.localeCompare(b.file) || a.line - b.line);
for (const h of uniq) {
  console.log(`${h.cls} ${h.file.replace(/^.*src\/decomp\//, "")}:${h.line}  ${h.op} ${h.value}  (as a float ${Math.fround(h.value)})  in ${h.fn.slice(0, 60)}`);
  console.log(`    ${h.text.slice(0, 150)}`);
  console.log(`    Sum.exe ${h.sum ? "0x" + h.sum.toString(16) : "?"}: ${h.refs.map((r) => `${r.ops.join("/")} ${r.size === 4 ? "float" : "double"} 0x${r.va.toString(16)} = ${r.value}`).join(", ") || "no constant of this value in that function"}`);
}
const count = (c) => new Set(hits.filter((h) => h.cls === c).map(key)).size;
console.log(`${objs.length} objects, ${failed.length} unreadable; folded ${count("folded")}, literal ${count("literal")}, threshold ${count("threshold")}, pair ${count("pair")} (distinct source places)`);
if (opt("--json")) writeFileSync(opt("--json"), JSON.stringify(uniq, null, 1));
if (failed.length) { console.error(failed.join(" ")); process.exit(1); }
