// extern-check.mjs: checks every `extern` declaration of the Rust game against the definition it reaches (round 18, 2026-12-25).
//
//   node tools/extern-check.mjs [--all] [--inexact] [--symbol NAME] [--json FILE] [--root DIR]
//
// The modules were ported separately and call each other through `extern "C"` declarations, so rustc never compares a call with the function
// it reaches: the lint clashing_extern_declarations compares declarations with each other only, and says nothing about a single wrong one.
// This reads the source (its own small Rust parser: modules, `use`, type aliases, struct layouts, constants, item macros; no cargo, a few
// seconds) and compares each declaration with the #[no_mangle] / #[export_name] definition of the same symbol.
// REAL (exit 1): undefined behaviour or a wrong value: another number of arguments, another class or width of an argument or of the return
//   value (integer, float, pointer; i32 against i64, pointer, bool or u8), a value read from a function that returns none, another return
//   convention, another ABI, a callback of another shape, a static declared larger or more aligned than it is, or used by value as another
//   type.
//   Read or called by name and defined nowhere: the linker only lets that pass while the optimiser drops the call.
// harmless (counted; --all lists them): a pointer to another type, i32 against u32, u8 against bool, a result that the declaration leaves
//   out, a declaration whose name is only used as an address (`static x: u8` or `fn f();` with addr_of! or `as usize`).
// pointee (counted; --all): pointers to types of another kind or size; read them by eye (a prefix of a struct is normal).
// --inexact lists each declaration whose text does not mean the definition's exact type. Win32 functions are compared with windows-sys when
// cargo has it on disk (else they and undefined names are not judged), the C runtime's with the table below. Not checked: calls through a function pointer made by a cast or a transmute.
import { readFileSync, existsSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve, dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir } from "node:os";

const args = process.argv.slice(2), opt = (n) => { const i = args.indexOf(n); return i < 0 ? null : args[i + 1]; };
const repo = resolve(opt("--root") ?? join(dirname(fileURLToPath(import.meta.url)), ".."));
const problems = [];                                  // what this parser could not follow: an error, so that nothing is skipped in silence

// ---- Tokens and token trees ---------------------------------------------------------------------------------------------------------------
// A token is { k: "id"|"num"|"str"|"chr"|"life"|"p", v, f: file, a, b: offsets }; a group is { k: "g", v: "(" "[" or "{", c: [...] }.
const files = [];
const lineOf = (t) => { let n = 1; const s = files[t.f].src; for (let i = 0; i < t.a; i++) if (s.charCodeAt(i) === 10) n++; return n; };
const at = (t) => `${files[t.f].name}:${lineOf(t)}`;
const RE = /\s+|\/\/[^\n]*|(?<com>\/\*)|(?<raw>(?:br|cr|r)(?<h>#*)")|(?<str>[bc]?"(?:[^"\\]|\\[^])*")|(?<chr>b?'(?:[^'\\\n]|\\x[0-9a-fA-F]{2}|\\u\{[^}]*\}|\\.)')|(?<life>'[A-Za-z_]\w*)|(?<num>\d(?:[eE][+-]\d|\w)*(?:\.\d(?:[eE][+-]\d|\w)*|\.(?![\w.]))?)|(?<id>(?:r#)?[A-Za-z_]\w*)|(?<p>::|->|=>|\.\.\.|\.\.=|\.\.|<<=|>>=|&&|\|\||[=!<>+\-*\/%^&|]=|[^])/gy;
function parseFile(path, name) {
  const src = readFileSync(path, "utf8"), f = files.push({ path, name, src }) - 1;
  const top = [], stack = [], open = { "(": ")", "[": "]", "{": "}" }; let cur = top; RE.lastIndex = 0;
  for (let m; RE.lastIndex < src.length && (m = RE.exec(src));) {
    const g = m.groups, a = m.index; let k;
    if (g.com) { let d = 1, i = a + 2; while (d && i < src.length) { if (src.startsWith("*/", i)) { d--; i += 2; } else if (src.startsWith("/*", i)) { d++; i += 2; } else i++; } RE.lastIndex = i; continue; }
    if (g.raw) { const e = src.indexOf('"' + g.h, RE.lastIndex); const v = src.slice(RE.lastIndex, e); RE.lastIndex = e + 1 + g.h.length; cur.push({ k: "str", v, f, a, b: RE.lastIndex }); continue; }
    if (g.str !== undefined) k = "str"; else if (g.chr !== undefined) k = "chr"; else if (g.life !== undefined) k = "life"; else if (g.num !== undefined) k = "num"; else if (g.id !== undefined) k = "id"; else if (g.p !== undefined) k = "p"; else continue;
    let v = m[0]; if (k === "str") v = v.replace(/^[bc]?"|"$/g, "");
    if (k === "p" && open[v]) { const n = { k: "g", v, c: [], f, a, b: 0 }; cur.push(n); stack.push(cur); cur = n.c; n.end = open[v]; continue; }
    if (k === "p" && (v === ")" || v === "]" || v === "}")) { const up = stack.pop(); if (!up) { problems.push(`${name}: unbalanced ${v}`); return top; } const n = up[up.length - 1]; if (n.end !== v) problems.push(`${name}: ${v} closes ${n.v}`); n.b = RE.lastIndex; cur = up; continue; }
    cur.push({ k, v, f, a, b: RE.lastIndex });
  }
  if (stack.length) problems.push(`${name}: a group is not closed`);
  return top;
}
const P = (t, v) => t && t.k === "p" && t.v === v, I = (t, v) => t && t.k === "id" && (v === undefined || t.v === v), G = (t, v) => t && t.k === "g" && t.v === v;
const text = (ts) => ts.map((t) => t.k === "g" ? t.v + text(t.c) + { "(": ")", "[": "]", "{": "}" }[t.v] : t.k === "str" ? JSON.stringify(t.v) : t.v).join(" ");
const splitAt = (ts, sep) => { const out = [[]]; let angle = 0; for (const t of ts) { if (P(t, "<")) angle++; else if (P(t, ">")) angle = Math.max(0, angle - 1); else if (P(t, ">>")) angle = Math.max(0, angle - 2); if (P(t, sep) && !angle) out.push([]); else out[out.length - 1].push(t); } if (!out[out.length - 1].length) out.pop(); return out; };

// ---- cfg ------------------------------------------------------------------------------------------------------------------------------------
const TRUE = new Set(["windows", 'target_arch="x86_64"', 'target_pointer_width="64"', 'target_os="windows"', 'target_endian="little"', 'panic="abort"']);
function cfg(ts) {
  if (I(ts[0]) && G(ts[1], "(")) { const l = splitAt(ts[1].c, ",").map(cfg); return ts[0].v === "not" ? !l[0] : ts[0].v === "any" ? l.some(Boolean) : l.every(Boolean); }
  return TRUE.has(ts.map((t) => t.k === "str" ? `"${t.v}"` : t.v).join(""));
}
// The attributes in front of an item: { on, link, exp, nomangle, repr: [], path, first: token }.
function addAttr(A, g) {
  let c = g.c; if (I(c[0], "unsafe") && G(c[1], "(")) c = c[1].c;
  const n = c[0]?.v;
  if (n === "cfg") A.on &&= cfg(c[1].c);
  else if (n === "cfg_attr") { const [q, ...r] = splitAt(c[1].c, ","); if (cfg(q)) for (const x of r) addAttr(A, { c: x }); }
  else if (n === "link_name") A.link = c[2].v; else if (n === "export_name") A.exp = c[2].v; else if (n === "no_mangle") A.nomangle = true;
  else if (n === "repr") A.repr.push(...splitAt(c[1].c, ",")); else if (n === "path") A.path = c[2].v;
}
const noAttr = () => ({ on: true, repr: [], first: null });

// ---- Types ------------------------------------------------------------------------------------------------------------------------------------
// { t: "path", segs, args } | { t: "ptr"|"ref", mut, to } | { t: "arr", el, len } | { t: "slice", el } | { t: "tup", els } | { t: "fn", abi, ps, ret, va } | { t: "never" } | { t: "dyn" }
class Cur { constructor(ts, i = 0) { this.ts = ts; this.i = i; } get c() { return this.ts[this.i]; } p(v) { if (P(this.c, v)) { this.i++; return true; } return false; } id(v) { if (I(this.c, v)) { this.i++; return true; } return false; }
  gt() { const t = this.c; if (P(t, ">")) { this.i++; return true; } if (t?.k === "p" && /^>[>=]/.test(t.v)) { this.ts = [...this.ts]; this.ts[this.i] = { ...t, v: t.v.slice(1) }; return true; } return false; } }
function parseType(q) {
  const t = q.c; if (!t) return null;
  if (P(t, "!")) { q.i++; return { t: "never" }; }
  if (P(t, "*")) { q.i++; const mut = I(q.c, "mut"); q.i++; const to = parseType(q); return to && { t: "ptr", mut, to }; }
  if (P(t, "&") || P(t, "&&")) { q.i++; if (q.c?.k === "life") q.i++; const mut = q.id("mut"); const to = parseType(q); return to && { t: "ref", mut, to }; }
  if (G(t, "(")) { q.i++; const els = splitAt(t.c, ",").map((x) => parseType(new Cur(x))); return els.length === 1 && !P(t.c[t.c.length - 1], ",") ? els[0] : { t: "tup", els }; }
  if (G(t, "[")) { q.i++; const k = new Cur(t.c), el = parseType(k); return k.p(";") ? { t: "arr", el, len: k.ts.slice(k.i) } : { t: "slice", el }; }
  if (I(t, "dyn") || I(t, "impl")) { while (q.c && !P(q.c, ",") && !P(q.c, ">") && !P(q.c, "=") && !P(q.c, ";")) q.i++; return { t: "dyn" }; }
  if (I(t, "for") && P(q.ts[q.i + 1], "<")) { q.i += 2; while (q.c && !q.gt()) q.i++; return parseType(q); }
  if (I(t, "unsafe") || I(t, "extern") || I(t, "fn")) {
    q.id("unsafe"); let abi = "Rust"; if (q.id("extern")) { abi = "C"; if (q.c?.k === "str") { abi = q.c.v; q.i++; } } if (!q.id("fn") || !G(q.c, "(")) return null;
    return { t: "fn", abi, ...parseSig(q) };
  }
  if (P(t, "<")) { return null; }                    // <T as Trait>::X: none in a signature today
  const segs = [], ar = []; let a0 = q.p("::");
  for (;;) {
    if (!I(q.c)) return null; segs.push(q.c.v.replace(/^r#/, "")); q.i++;
    if (P(q.c, "<") || (P(q.c, "::") && P(q.ts[q.i + 1], "<"))) {
      q.p("::"); q.i++;
      while (q.c && !q.gt()) { if (q.c.k === "life") q.i++; else if (q.c.k === "num" || G(q.c, "{")) { ar.push({ t: "const", len: [q.c] }); q.i++; } else { const x = parseType(q); if (!x) return null; ar.push(x); } q.p(","); }
    }
    if (!P(q.c, "::")) break; q.i++;
  }
  return { t: "path", segs: a0 ? ["::", ...segs] : segs, args: ar };
}
// At the parameter group: { ps: [{ n, ty }], ret, va }.
function parseSig(q) {
  const ps = []; let va = false;
  for (let x of splitAt(q.c.c, ",")) {
    const A = noAttr(); while (P(x[0], "#")) { addAttr(A, x[1]); x = x.slice(2); } if (!A.on) continue;
    if (P(x[x.length - 1], "...")) { va = true; continue; }
    const c = x.findIndex((t) => P(t, ":")), k = new Cur(c < 0 ? x : x.slice(c + 1)), ty = parseType(k);
    ps.push({ n: c < 0 ? null : text(x.slice(0, c)), ty, src: k.ts, bad: !ty || k.i < k.ts.length });
  }
  q.i++; let ret = null, r0 = q.i; if (q.p("->")) ret = parseType(q) ?? { t: "?" };
  return { ps, ret, va, rs: q.ts.slice(r0, q.i) };
}

// ---- Scopes and items ---------------------------------------------------------------------------------------------------------------------------
let scopes = 0;
class Scope { constructor(up, mod, name) { this.up = up; this.mod = mod; this.name = name; this.items = new Map(); this.uses = new Map(); this.globs = []; this.id = ++scopes; }
  put(ns, n, it) { const k = ns + n.replace(/^r#/, ""); if (!this.items.has(k)) this.items.set(k, it); } get module() { let s = this; while (!s.mod) s = s.up; return s; } }
const decls = [], defs = new Map(), macros = new Map(), pendingMacros = [], bodies = [];
const ITEMISH = new Set(["extern", "no_mangle", "export_name", "struct", "union", "enum", "type", "mod", "fn", "use"]);
function useTree(ts, base, S) {
  let q = 0; const segs = [...base];
  if (P(ts[0], "::")) q++;
  for (; q < ts.length; q++) {
    const t = ts[q];
    if (P(t, "*")) { S.globs.push(segs); return; }
    if (G(t, "{")) { for (const x of splitAt(t.c, ",")) useTree(x, segs, S); return; }
    if (I(t)) { if (t.v === "self" && segs.length) { S.uses.set(segs[segs.length - 1], segs); return; } segs.push(t.v.replace(/^r#/, "")); if (I(ts[q + 1], "as")) { S.uses.set(ts[q + 2].v, segs); return; } }
  }
  S.uses.set(segs[segs.length - 1], segs);
}
const rootDirs = new Map();
function walk(ts, S, dir) {
  bodies.push([ts, S]);
  let A = noAttr();
  for (let i = 0; i < ts.length; i++) {
    const t = ts[i];
    if (P(t, "#")) { if (P(ts[i + 1], "!")) { const X = noAttr(); if (G(ts[i + 2], "[")) addAttr(X, ts[i + 2]); if (!X.on) return false; i += 2; continue; } if (G(ts[i + 1], "[")) { A.first ??= t; addAttr(A, ts[i + 1]); i++; continue; } }
    const B = A, start = B.first ?? t; let j = i;
    if (!B.on) { // skip the item or statement
      A = noAttr(); while (j < ts.length && !P(ts[j], ";") && !P(ts[j], ",") && !G(ts[j], "{")) j++;
      if (G(ts[j], "{") && P(ts[j + 1], ";")) j++;
      for (let k = i; k <= j && k < ts.length; k++) ts[k] = { k: "p", v: ";", f: ts[k].f, a: ts[k].a, b: ts[k].b };
      i = j; continue;
    }
    A = noAttr();
    if (I(ts[j], "pub")) { j++; if (G(ts[j], "(")) j++; A = B; A.first ??= t; i = j - 1; A.pub = true; if (I(ts[j], "fn") || I(ts[j])) continue; }
    if (t.k === "g") { if (t.v === "{") walk(t.c, new Scope(S, false, S.name), dir); else walk(t.c, S, dir); continue; }
    if (!I(t)) continue;
    const n = ts[i + 1], prev = ts[i - 1];
    switch (t.v) {
      case "mod": if (!I(n)) break;
        if (G(ts[i + 2], "{")) { const M = new Scope(S, true, n.v); M.parentMod = S.module; M.inline = true; if (walk(ts[i + 2].c, M, join(dir, n.v)) !== false) S.put("t:", n.v, { k: "mod", S: M }); i += 2; }
        else if (P(ts[i + 2], ";")) {
          const M = new Scope(null, true, n.v); M.parentMod = S.module;
          const own = files[t.f].path, base = S.inline ? dir : dirname(own), cand = B.path ? [join(base, B.path)] : [join(dir, n.v + ".rs"), join(dir, n.v, "mod.rs")], p = cand.find((x) => existsSync(x));
          if (!p) problems.push(`${at(t)}: no file for mod ${n.v}`);
          else { const c = parseFile(p, relative(repo, p).replace(/\\/g, "/")); const d = /(^|[\\/])mod\.rs$/.test(p) || B.path ? dirname(p) : join(dirname(p), n.v); if (walk(c, M, d) !== false) S.put("t:", n.v, { k: "mod", S: M }); }
          i += 2;
        } break;
      case "use": { let e = i + 1; while (e < ts.length && !P(ts[e], ";")) e++; useTree(ts.slice(i + 1, e), [], S); i = e; break; }
      case "type": if (!I(n) || P(prev, "*")) break; { const g = generics(ts, i + 2); if (!P(ts[g.i], "=")) break; const q = new Cur(ts, g.i + 1), ty = parseType(q); S.put("t:", n.v, { k: "alias", ty, S, gs: g.gs }); i = q.i; } break;
      case "struct": case "union": case "enum": if (!I(n)) break; {
        const g = generics(ts, i + 2); let e = g.i; while (I(ts[e], "where") || (ts[e] && !G(ts[e], "{") && !G(ts[e], "(") && !P(ts[e], ";"))) e++;
        S.put("t:", n.v, { k: t.v, name: n.v, repr: B.repr.map((x) => text(x)), reprT: B.repr, body: ts[e], S, gs: g.gs, tok: n }); if (G(ts[e], "(")) S.put("v:", n.v, { k: "ctor" }); i = e; break; }
      case "const": if (I(n) && P(ts[i + 2], ":") && !P(prev, "*") && !I(prev, "raw")) { const q = new Cur(ts, i + 3), ty = parseType(q); if (P(q.c, "=")) { let e = q.i + 1; while (e < ts.length && !P(ts[e], ";")) e++; S.put("v:", n.v, { k: "const", ty, ex: ts.slice(q.i + 1, e), S }); i = q.i; } } break;
      case "static": { let m = i + 1; const mut = I(ts[m], "mut"); if (mut) m++; if (!I(ts[m]) || !P(ts[m + 1], ":")) break;
        const q = new Cur(ts, m + 2), ty = parseType(q), it = { k: "static", name: ts[m].v, mut, ty, S, tok: ts[m], start }; S.put("v:", it.name, it);
        if (B.nomangle || B.exp) define(B.exp ?? it.name, it); i = q.i; break; }
      case "extern": { let abi = "C", e = i + 1; if (ts[e]?.k === "str") abi = ts[e++].v; if (I(n, "crate")) break;
        if (G(ts[e], "{")) { externBlock(ts[e], abi, S); i = e; } else { A = Object.assign(B, { abi, first: start }); i = e - 1; } break; }
      case "unsafe": case "async": case "default": A = Object.assign(B, { first: start }); break;
      case "fn": if (!I(n)) break; {
        const g = generics(ts, i + 2); if (!G(ts[g.i], "(")) break; const q = new Cur(ts, g.i), sig = parseSig(q), it = { k: "fn", name: n.v, abi: B.abi ?? "Rust", ...sig, S, tok: n, start, gs: g.gs };
        if (!prev || !I(prev, "impl")) S.put("v:", n.v, it);
        if (B.nomangle || B.exp) define(B.exp ?? n.v, it);
        while (q.c && !G(q.c, "{") && !P(q.c, ";")) q.i++; i = q.i - 1; break; }
      case "macro_rules": if (P(n, "!") && I(ts[i + 2])) { const b = ts[i + 3], rs = []; const parts = []; let c = []; for (const x of b.c) { if (P(x, ";")) { if (c.length) parts.push(c); c = []; } else { c.push(x); if (c.length === 3 && P(c[1], "=>")) { parts.push(c); c = []; } } }
          for (const p of parts) if (p.length === 3) rs.push([p[0].c, p[2].c]);
          const M = { name: ts[i + 2].v, rs, S, f: t.f }; if (!macros.has(M.name)) macros.set(M.name, []); macros.get(M.name).push(M); i += 3; } break;
      default: if (P(n, "!") && ts[i + 2]?.k === "g") { if (macroUse(ts, i, S, dir)) i += 2; else i++; } break;
    }
  }
  return true;
}
function generics(ts, i) { const gs = []; if (!P(ts[i], "<")) return { i, gs }; let d = 1; i++; let fresh = true; for (; i < ts.length && d; i++) { const t = ts[i]; if (P(t, "<")) d++; else if (P(t, ">")) d--; else if (P(t, ">>")) d -= 2; else if (d === 1 && P(t, ",")) fresh = true; else if (fresh && I(t) && t.v !== "const") { gs.push(t.v); fresh = false; } else if (fresh && t.k === "life") fresh = false; } return { i, gs }; }
function define(sym, it) { it.sym = sym; if (!defs.has(sym)) defs.set(sym, []); defs.get(sym).push(it); }
function externBlock(g, abi, S) {
  let A = noAttr(); const ts = g.c;
  for (let i = 0; i < ts.length; i++) {
    const t = ts[i];
    if (P(t, "#") && G(ts[i + 1], "[")) { A.first ??= t; addAttr(A, ts[i + 1]); i++; continue; }
    if (I(t, "pub")) { A.first ??= t; if (G(ts[i + 1], "(")) i++; continue; }
    if (I(t, "unsafe") || I(t, "safe")) { A.first ??= t; continue; }
    const B = A; let it = null;
    if (I(t, "fn")) { const q = new Cur(ts, i + 2), sig = parseSig(q); it = { k: "fn", name: ts[i + 1].v, abi, ...sig, S, tok: ts[i + 1], start: B.first ?? t, block: g, ext: true, end: q.c }; i = q.i; if (!P(q.c, ";")) problems.push(`${at(t)}: ${it.name}: declaration not understood`); }
    else if (I(t, "static")) { let m = i + 1; const mut = I(ts[m], "mut"); if (mut) m++; const q = new Cur(ts, m + 2), ty = parseType(q); it = { k: "static", name: ts[m].v, mut, ty, S, tok: ts[m], start: B.first ?? t, block: g, ext: true, end: q.c, ts0: ts[m + 2], ts1: ts[q.i - 1] }; i = q.i; if (!P(q.c, ";")) problems.push(`${at(t)}: ${it.name}: declaration not understood`); }
    else if (I(t, "type")) { S.put("t:", ts[i + 1].v, { k: "foreign" }); while (!P(ts[i], ";")) i++; }
    else if (I(t) && P(ts[i + 1], "!") && ts[i + 2]?.k === "g") { const x = macroBody(t, ts[i + 2]); if (x) externBlock({ ...g, c: x }, abi, S); else problems.push(`${at(t)}: macro ${t.v}! inside an extern block`); i += 2; }
    else if (!P(t, ";")) problems.push(`${at(t)}: '${t.v}' in an extern block`);
    if (it && B.on) { it.sym = B.link ?? it.name.replace(/^r#/, ""); it.linked = !!B.link; S.put("v:", it.name, it); decls.push(it); }
    A = noAttr();
  }
}
// ---- Item macros: the ones whose body can hold an item are expanded, anywhere they are used.
const itemMacro = new Map();
function makesItems(M) {
  if (itemMacro.has(M)) return itemMacro.get(M); itemMacro.set(M, false); let r = false;
  const look = (ts) => { for (let i = 0; i < ts.length && !r; i++) { const t = ts[i]; if (t.k === "g") look(t.c); else if (I(t) && ITEMISH.has(t.v)) r = true; else if (P(ts[i + 1], "!") && I(t) && P(ts[i - 1], "$")) r = true; else if (P(ts[i + 1], "!") && I(t) && macros.has(t.v)) r ||= macros.get(t.v).some(makesItems); } };
  for (const [, b] of M.rs) look(b); itemMacro.set(M, r); return r;
}
function macroUse(ts, i, S, dir) {
  const l = macros.get(ts[i].v); if (!l) { if (!BUILTIN.has(ts[i].v)) pendingMacros.push([ts, i, S, dir]); return false; }
  if (!makesItems(l.find((m) => m.f === ts[i].f) ?? l[0])) return false;
  const x = macroBody(ts[i], ts[i + 2]); if (!x) { problems.push(`${at(ts[i])}: no rule of ${ts[i].v}! fits`); return false; }
  ts[i + 2] = { ...ts[i + 2], c: [] }; walk(x, S, dir); return true;
}
function macroBody(name, g) {
  const l = macros.get(name.v) ?? []; const M = l.find((m) => m.f === name.f) ?? l[0]; if (!M) return null;
  for (const [pat, body] of M.rs) { const b = new Map(), e = mmatch(pat, g.c, 0, b); if (e === g.c.length) return mark(subst(body, b, [])); }
  return null;
}
const mark = (ts) => { for (const t of ts) { t.exp = true; if (t.k === "g") mark(t.c); } return ts; };
const BUILTIN = new Set("addr_of addr_of_mut concat stringify assert assert_eq debug_assert debug_assert_eq panic unreachable matches format vec println eprintln print write writeln offset_of cfg include_bytes include_str env option_env todo unimplemented line file module_path column global_asm asm naked_asm ptr thread_local assert_ne compile_error is_x86_feature_detected format_args".split(" "));
function frag(kind, ts, i) {
  const t = ts[i]; if (!t) return -1;
  switch (kind) {
    case "ident": return I(t) ? i + 1 : -1;
    case "tt": return i + 1;
    case "literal": return P(t, "-") && ts[i + 1]?.k === "num" ? i + 2 : ["num", "str", "chr"].includes(t.k) || I(t, "true") || I(t, "false") ? i + 1 : -1;
    case "lifetime": return t.k === "life" ? i + 1 : -1;
    case "block": return G(t, "{") ? i + 1 : -1;
    case "vis": return I(t, "pub") ? (G(ts[i + 1], "(") ? i + 2 : i + 1) : i;
    case "ty": case "path": { const q = new Cur(ts, i); return parseType(q) ? q.i : -1; }
    default: { let e = i; while (e < ts.length && !P(ts[e], ",") && !P(ts[e], ";") && !P(ts[e], "=>")) e++; return e > i ? e : -1; }
  }
}
function mmatch(pat, ts, i, b) {
  for (let p = 0; p < pat.length; p++) {
    const x = pat[p];
    if (P(x, "$") && I(pat[p + 1]) && P(pat[p + 2], ":")) { const e = frag(pat[p + 3].v, ts, i); if (e < 0) return -1; b.set(pat[p + 1].v, ts.slice(i, e)); i = e; p += 3; continue; }
    if (P(x, "$") && G(pat[p + 1], "(")) {
      let o = p + 2, sep = null; if (!/^[*+?]$/.test(pat[o]?.v)) sep = pat[o++]; const op = pat[o].v, reps = [];
      for (;;) { let k = i; if (reps.length && sep) { if (!(ts[k]?.k === sep.k && ts[k]?.v === sep.v)) break; k++; } if (k >= ts.length && pat[p + 1].c.length) break; const nb = new Map(), e = mmatch(pat[p + 1].c, ts, k, nb); if (e < 0 || e === k) break; reps.push(nb); i = e; if (op === "?") break; }
      const names = (l, s = []) => { for (let q = 0; q < l.length; q++) { if (l[q].k === "g") names(l[q].c, s); else if (P(l[q], "$") && I(l[q + 1])) s.push(l[q + 1].v); } return s; };
      if (op === "+" && !reps.length) return -1; for (const n of names(pat[p + 1].c)) b.set(n, { reps: reps.map((r) => r.get(n)) }); b.set(pat[p + 1], reps); p = o; continue;
    }
    const t = ts[i]; if (!t || t.k !== x.k || t.v !== x.v) return -1;
    if (x.k === "g") { const e = mmatch(x.c, t.c, 0, b); if (e !== t.c.length) return -1; }
    i++;
  }
  return i;
}
function subst(body, b, idx) {
  const out = [];
  for (let i = 0; i < body.length; i++) {
    const t = body[i];
    if (P(t, "$") && I(body[i + 1], "crate")) { out.push({ ...body[++i] }); continue; }
    if (P(t, "$") && I(body[i + 1]) && b.has(body[i + 1].v)) { const v = b.get(body[++i].v); if (Array.isArray(v)) out.push(...v.map(copy)); continue; }
    if (P(t, "$") && G(body[i + 1], "(")) {
      const inner = body[i + 1].c; let o = i + 2, sep = null; if (!/^[*+?]$/.test(body[o]?.v)) sep = body[o++];
      const used = new Set(); (function f(l) { for (let q = 0; q < l.length; q++) { if (l[q].k === "g") f(l[q].c); else if (P(l[q], "$") && I(l[q + 1])) used.add(l[q + 1].v); } })(inner);
      const loop = [...used].filter((n) => b.get(n)?.reps), n = Math.max(0, ...loop.map((x) => b.get(x).reps.length));
      for (let r = 0; r < n; r++) { const nb = new Map(b); for (const x of loop) nb.set(x, b.get(x).reps[r]); if (r && sep) out.push({ ...sep }); out.push(...subst(inner, nb, idx)); }
      i = o; continue;
    }
    out.push(t.k === "g" ? { ...t, c: subst(t.c, b, idx) } : { ...t });
  }
  return out;
}
const copy = (t) => t.k === "g" ? { ...t, c: t.c.map(copy) } : { ...t };

// ---- Names ------------------------------------------------------------------------------------------------------------------------------------
let rootOf = new Map();
function rootScope(S) { let m = S.module; while (m.parentMod) m = m.parentMod; return m; }
function inModule(M, ns, n, seen) {
  const it = M.items.get(ns + n); if (it) return it;
  const key = M.id + ns + n; if (seen.has(key)) return null; seen.add(key);
  if (M.uses.has(n)) { const r = lookup(M.uses.get(n), M, ns, seen); if (r) return r; }
  for (const g of M.globs) { const T = lookup(g, M, "t:", seen); if (T?.k === "mod") { const r = inModule(T.S, ns, n, seen); if (r) return r; } else if (T?.k === "extcrate") { const r = external([...T.segs, n]); if (r) return r; } }
  return null;
}
function lookup(segs, S, ns, seen = new Set()) {
  if (win && S === win.S) { const n = segs[segs.length - 1]; return PRIM[n] || n === "Option" || n === "c_void" ? { k: "ext", n, segs } : winType(n); }
  let cur = null, i = 0; const last = segs.length - 1;
  if (segs[0] === "crate") { cur = { k: "mod", S: rootScope(S) }; i = 1; }
  else if (segs[0] === "self") { cur = { k: "mod", S: S.module }; i = 1; }
  else if (segs[0] === "super") { let m = S.module; while (segs[i] === "super") { m = m.parentMod; i++; } cur = { k: "mod", S: m }; }
  else {
    const n = segs[0], w = i === last ? ns : "t:";
    for (let s = S; s; s = s.up) { cur = inModule(s, w, n, seen); if (cur || s.mod) break; }
    if (!cur) { const c = crates.get(n); if (c) cur = { k: "mod", S: c }; else return external(segs); }
    i = 1;
  }
  for (; i <= last && cur; i++) { if (cur.k === "extcrate") return external([...cur.segs, ...segs.slice(i)]); if (cur.k !== "mod") return null; cur = inModule(cur.S, i === last ? ns : "t:", segs[i], seen); }
  return cur;
}
const PRIM = { i8: ["int", 1, 1], i16: ["int", 2, 1], i32: ["int", 4, 1], i64: ["int", 8, 1], isize: ["int", 8, 1], u8: ["int", 1, 0], u16: ["int", 2, 0], u32: ["int", 4, 0], u64: ["int", 8, 0], usize: ["int", 8, 0], bool: ["bool", 1, 0], char: ["int", 4, 0], f32: ["f", 4, 0], f64: ["f", 8, 0],
  c_char: ["int", 1, 1], c_schar: ["int", 1, 1], c_uchar: ["int", 1, 0], c_short: ["int", 2, 1], c_ushort: ["int", 2, 0], c_int: ["int", 4, 1], c_uint: ["int", 4, 0], c_long: ["int", 4, 1], c_ulong: ["int", 4, 0], c_longlong: ["int", 8, 1], c_ulonglong: ["int", 8, 0], c_float: ["f", 4, 0], c_double: ["f", 8, 0] };
const ATOM = { AtomicBool: "bool", AtomicU8: "u8", AtomicI8: "i8", AtomicU16: "u16", AtomicI16: "i16", AtomicU32: "u32", AtomicI32: "i32", AtomicU64: "u64", AtomicI64: "i64", AtomicUsize: "usize", AtomicIsize: "isize" };
function external(segs) {
  const n = segs[segs.length - 1], r = segs[0] === "::" ? segs[1] : segs[0];
  if (segs.length === 1 && !["core", "std", "alloc", "ash", "windows_sys"].includes(n)) { if (PRIM[n] || n === "Option" || n === "Box" || n === "Vec" || n === "String") return { k: "ext", n, segs }; return null; }
  if (r === "windows_sys") { const w = winType(n); if (w) return w; }
  if (/^[a-z_]+$/.test(n) && !PRIM[n] && n !== "c_void") return { k: "extcrate", segs };
  return { k: "ext", n, segs, crate: r };
}
const crates = new Map();

// ---- windows-sys, when cargo has it on disk: types and functions by name ----------------------------------------------------------------------------
let win = null;
function winLoad() {
  if (win) return win; win = { fns: new Map(), raw: new Map(), S: new Scope(null, true, "windows_sys") };
  const reg = join(process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "registry", "src"); if (!existsSync(reg)) return win;
  const dir = readdirSync(reg).map((d) => join(reg, d, "windows-sys-0.61.2", "src", "Windows", "Win32")).find((d) => existsSync(d)); if (!dir) return win; win.there = true;
  const go = (d) => { for (const e of readdirSync(d, { withFileTypes: true })) { const p = join(d, e.name); if (e.isDirectory()) go(p); else if (e.name === "mod.rs") { const s = readFileSync(p, "utf8"); for (const m of s.matchAll(/^windows_link::link!\("[^"]+" "([^"]+)" fn (\w+)(\([^;]*);?\);$|^pub type (\w+) = ([^;]+);$/gm)) { if (m[2]) win.fns.set(m[2], [m[1], m[3]]); else if (!win.raw.has(m[4])) win.raw.set(m[4], m[5]); }
    for (const m of s.matchAll(/((?:^#\[[^\n]*\]\n)*)^pub (struct|union) (\w+) (\{[^}]*\}|\([^;]*\);)/gm)) if (!win.raw.has(m[3])) win.raw.set(m[3], m[1] + `pub ${m[2]} ${m[3]} ${m[4]}`); } } };
  go(dir); for (const [n, t] of Object.entries({ BOOL: "i32", HRESULT: "i32", PCSTR: "*const u8", PSTR: "*mut u8", PCWSTR: "*const u16", PWSTR: "*mut u16", BSTR: "*const u16" })) win.raw.set(n, t);
  win.raw.set("GUID", "#[repr(C)] pub struct GUID { pub data1: u32, pub data2: u16, pub data3: u16, pub data4: [u8; 8] }"); return win;
}
const winF = () => { if (win.f === undefined) win.f = files.push({ path: "", name: "windows-sys", src: "" }) - 1; return win.f; };
function lex(s) { const keep = files.length; const tmp = []; const f = winF(); RE.lastIndex = 0; const top = [], st = []; let cur = top; for (let m; RE.lastIndex < s.length && (m = RE.exec(s));) { const g = m.groups; const k = g.str !== undefined ? "str" : g.num !== undefined ? "num" : g.id !== undefined ? "id" : g.p !== undefined ? "p" : null; if (!k) continue; const v = k === "str" ? m[0].slice(1, -1) : m[0]; if ("([{".includes(v)) { const n = { k: "g", v, c: [], f, a: 0, b: 0 }; cur.push(n); st.push(cur); cur = n.c; } else if (")]}".includes(v)) cur = st.pop(); else cur.push({ k, v, f, a: 0, b: 0 }); } return top; }
function winType(n) {
  winLoad(); const c = win.S.items.get("t:" + n); if (c) return c; const r = win.raw.get(n); if (!r) return null;
  if (/^(#\[|pub )/.test(r)) { win.S.items.set("t:" + n, { k: "ext", n }); const B = win.S; B.items.delete("t:" + n); walkWin(lex(r), B); return B.items.get("t:" + n); }
  const q = new Cur(lex(r)); const it = { k: "alias", ty: parseType(q), S: win.S, gs: [] }; win.S.items.set("t:" + n, it); return it;
}
const walkWin = (ts, S) => { const n = bodies.length; walk(ts, S, ""); bodies.length = n; };

// ---- Layouts ------------------------------------------------------------------------------------------------------------------------------------
// { c: "int"|"bool"|"f"|"ptr"|"void"|"agg"|"never"|"?", size, align, sg, to: [type, scope, env], fn: signature }
const UNK = (why) => ({ c: "?", size: null, align: null, why });
const VOID = { c: "void", size: 0, align: 1 };
const memo = new Map();
function lay(ty, S, env = null, depth = 0) {
  if (!ty || depth > 40) return UNK("not understood");
  switch (ty.t) {
    case "ptr": case "ref": { const to = ty.to; const fat = to.t === "slice" || to.t === "dyn" || (to.t === "path" && to.segs[0] === "str"); return { c: "ptr", size: fat ? 16 : 8, align: 8, to: [to, S, env], mut: ty.mut, fat }; }
    case "fn": return { c: "ptr", size: 8, align: 8, fn: [ty, S, env] };
    case "never": return { c: "never", size: 0, align: 1 };
    case "tup": { if (!ty.els.length) return VOID; return fieldsOf(ty.els.map((t) => lay(t, S, env, depth + 1)), false); }
    case "arr": { const el = lay(ty.el, S, env, depth + 1), n = evalc(ty.len, S, env); return { c: "agg", size: el.size === null || n === null ? null : el.size * n, align: el.align, el, n, why: n === null ? `length ${text(ty.len)}` : el.why }; }
    case "path": break;
    default: return UNK(ty.t);
  }
  const n0 = ty.segs[0];
  if (env && ty.segs.length === 1 && env.has(n0)) { const e = env.get(n0); return lay(e[0], e[1], e[2], depth + 1); }
  let it = lookup(ty.segs, S, "t:");
  if (it?.k === "ext" && PRIM[it.n] ) { const p = PRIM[it.n]; return { c: p[0], size: p[1], align: p[1], sg: p[2], name: it.n }; }
  if (!it) return UNK(`${ty.segs.join("::")} not found`);
  if (it.k === "foreign") return { c: "agg", size: 0, align: 1, name: n0, opaque: true };
  if (it.k === "alias") return lay(it.ty, it.S, bind(it.gs, ty.args, S, env), depth + 1);
  if (it.k === "ext") {
    const a = ty.args[0] && (() => lay(ty.args[0], S, env, depth + 1));
    if (it.n === "c_void") return { c: "agg", size: 1, align: 1, name: "c_void", opaque: true };
    if (it.n === "Option") { const x = a(); return x.c === "ptr" ? { ...x, opt: true } : UNK("Option"); }
    if (["MaybeUninit", "UnsafeCell", "Cell", "ManuallyDrop", "Wrapping", "SyncUnsafeCell"].includes(it.n)) return a();
    if (it.n === "NonNull" || it.n === "Box" || it.n === "AtomicPtr") return { c: "ptr", size: 8, align: 8, to: [ty.args[0], S, env], mut: true };
    if (it.n === "PhantomData") return VOID; if (it.n === "VaList" || it.n === "VaListImpl") return { c: "ptr", size: 8, align: 8, name: "VaList" };
    if (ATOM[it.n]) { const p = PRIM[ATOM[it.n]]; return { c: p[0], size: p[1], align: p[1], sg: p[2], name: it.n }; }
    if (it.crate === "ash" || it.segs?.includes("vk")) return ashType(it.n);
    if (/^__m128/.test(it.n)) return { c: "agg", size: 16, align: 16 };
    return UNK(`external ${it.segs?.join("::") ?? it.n}`);
  }
  if (!["struct", "union", "enum"].includes(it.k)) return UNK(`${n0} is a ${it.k}`);
  const plain = !it.gs.length; if (plain && memo.has(it)) return memo.get(it); if (plain) memo.set(it, UNK("a type inside itself"));
  const e = bind(it.gs, ty.args, S, env), r = { ...structLay(it, e, depth), name: it.name, id: it }; if (plain) memo.set(it, r); return r;
}
const bind = (gs, as, S, env) => { if (!gs.length) return null; const m = new Map(); gs.forEach((g, i) => as[i] && m.set(g, [as[i], S, env])); return m; };
function fieldsOf(ls, c, packed = 0, align = 1, union = false) {
  let o = 0, al = 1; const l = c ? ls : [...ls].sort((a, b) => b.align - a.align), at = [];
  for (const f of l) { if (f.size === null) return { ...UNK(f.why), c: "agg" }; const a = packed ? Math.min(packed, f.align) : f.align; al = Math.max(al, a); if (union) o = Math.max(o, f.size); else { o = Math.ceil(o / a) * a; at.push([o, f]); o += f.size; } }
  al = Math.max(al, align); return { c: "agg", size: Math.ceil(o / al) * al, align: al, fields: at };
}
function structLay(it, env, depth) {
  const rp = it.reprT.map((x) => [x[0].v, x[1]?.c ? evalc(x[1].c, it.S, env) : null]), has = (n) => rp.find((x) => x[0] === n);
  if (it.k === "enum") { const p = rp.find((x) => PRIM[x[0]]); if (p) { const q = PRIM[p[0]]; return { c: q[0], size: q[1], align: q[1], sg: q[2] }; } if (has("C")) return { c: "int", size: 4, align: 4, sg: 1 }; const plain = splitAt(it.body?.c ?? [], ",").every((v) => !v.some((t) => t.k === "g" && t.v !== "[")); return plain ? { c: "int", size: 1, align: 1, sg: 0 } : UNK("an enum with data"); }
  const ls = [];
  if (it.body?.k === "g") for (let x of splitAt(it.body.c, ",")) { const A = noAttr(); while (P(x[0], "#")) { addAttr(A, x[1]); x = x.slice(2); } if (!A.on || !x.length) continue; if (I(x[0], "pub")) x = x.slice(G(x[1], "(") ? 2 : 1); if (it.body.v === "{") x = x.slice(x.findIndex((t) => P(t, ":")) + 1); const l = lay(parseType(new Cur(x)), it.S, env, depth + 1); ls.push(l); }
  if (has("transparent")) return ls.find((l) => l.size !== 0) ?? VOID;
  const pk = has("packed"), al = has("align");
  return fieldsOf(ls, !!(has("C") || pk), pk ? pk[1] ?? 1 : 0, al ? al[1] ?? 1 : 1, it.k === "union");
}
function ashType(n) {
  if (n === "DeviceSize" || n === "DeviceAddress") return { c: "int", size: 8, align: 8, sg: 0, name: n };
  if (/Flags2(KHR)?$/.test(n)) return { c: "int", size: 8, align: 8, sg: 0, name: n };
  if (/(Flags(KHR|EXT)?|Bool32)$/.test(n)) return { c: "int", size: 4, align: 4, sg: 0, name: n };
  if (["Instance", "PhysicalDevice", "Device", "Queue", "CommandBuffer"].includes(n)) return { c: "ptr", size: 8, align: 8, to: null, name: n };
  if (["Image", "ImageView", "Buffer", "DeviceMemory", "Sampler", "Pipeline", "PipelineLayout", "DescriptorSet", "DescriptorSetLayout", "DescriptorPool", "Fence", "Semaphore", "SwapchainKHR", "SurfaceKHR", "CommandPool", "QueryPool", "ShaderModule", "PipelineCache", "DebugUtilsMessengerEXT"].includes(n)) return { c: "int", size: 8, align: 8, sg: 0, name: n };
  if (["Result", "Format", "ImageLayout", "PresentModeKHR", "ColorSpaceKHR", "Filter", "PrimitiveTopology"].includes(n)) return { c: "int", size: 4, align: 4, sg: 1, name: n };
  if (/^(PFN_|Pfn)/.test(n)) return { c: "ptr", size: 8, align: 8, name: n };
  if (n === "Extent2D" || n === "Offset2D") return { c: "agg", size: 8, align: 4, name: n };
  if (n === "PhysicalDeviceProperties") return { c: "agg", size: 824, align: 8, name: n };
  if (n === "PhysicalDeviceMemoryProperties") return { c: "agg", size: 520, align: 8, name: n };
  return UNK(`ash ${n}`);
}
function evalc(ts, S, env) {
  let i = 0; const prec = { "*": 6, "/": 6, "%": 6, "+": 5, "-": 5, "<<": 4, ">>": 4, "&": 3, "^": 2, "|": 1 };
  const cast = (v) => { while (I(ts[i], "as")) { i += 1; const q = new Cur(ts, i); parseType(q); i = q.i; } return v; };
  const prim = () => {
    const t = ts[i++]; if (!t) return null;
    if (P(t, "-")) { const v = prim(); return v === null ? null : -v; }
    if (t.k === "num") { const v = Number(t.v.replace(/_/g, "").replace(/^(0x[0-9a-fA-F]+?|0b[01]+|0o[0-7]+|\d+)([iu](8|16|32|64|128|size))?$/, "$1")); return Number.isNaN(v) ? null : cast(v); }
    if (t.k === "g" && (t.v === "(" || t.v === "{")) return cast(evalc(t.c, S, env));
    if (I(t)) {
      i--; const q = new Cur(ts, i), ty = parseType(q); i = q.i; if (!ty || ty.t !== "path") return null; const n = ty.segs[ty.segs.length - 1];
      if (G(ts[i], "(") && (n === "size_of" || n === "align_of")) { i++; const l = lay(ty.args[0], S, env); return cast(n === "size_of" ? l.size : l.align); }
      if (env && ty.segs.length === 1 && env.has(n)) { const e = env.get(n); return cast(e[0].t === "const" ? evalc(e[0].len, e[1], e[2]) : e[0].t === "path" ? evalc(e[0].segs.map((v) => ({ k: "id", v })).flatMap((x, j) => j ? [{ k: "p", v: "::" }, x] : [x]), e[1], e[2]) : null); }
      const it = lookup(ty.segs, S, "v:"); if (it?.k === "const") { it.val ??= [evalc(it.ex, it.S, null)]; return cast(it.val[0]); } return null;
    } return null;
  };
  const bin = (m) => { let l = prim(); while (ts[i]?.k === "p" && prec[ts[i].v] >= m) { const o = ts[i++].v, r = bin(prec[o] + 1); if (l === null || r === null) return null; l = { "*": l * r, "/": Math.trunc(l / r), "%": l % r, "+": l + r, "-": l - r, "<<": l * 2 ** r, ">>": Math.floor(l / 2 ** r), "&": l & r, "^": l ^ r, "|": l | r }[o]; } return l; };
  const v = bin(1); return i < ts.length ? null : v;
}
// The definition's exact type, spelt without this file's names, for messages and for comparing pointers.
function show(ty, S, env = null, d = 0) {
  if (!ty) return "?"; if (d > 12) return "..";
  switch (ty.t) {
    case "ptr": return `*${ty.mut ? "mut" : "const"} ${show(ty.to, S, env, d + 1)}`; case "ref": return `&${ty.mut ? "mut " : ""}${show(ty.to, S, env, d + 1)}`;
    case "arr": { const n = evalc(ty.len, S, env); return `[${show(ty.el, S, env, d + 1)}; ${n ?? text(ty.len)}]`; } case "slice": return `[${show(ty.el, S, env, d + 1)}]`; case "tup": return `(${ty.els.map((x) => show(x, S, env, d + 1)).join(", ")})`;
    case "fn": return `${ty.abi === "Rust" ? "" : `extern "${ty.abi}" `}fn(${ty.ps.map((p) => show(p.ty, S, env, d + 1)).join(", ")})${ty.ret ? ` -> ${show(ty.ret, S, env, d + 1)}` : ""}`; case "never": return "!"; case "path": break; default: return ty.t; }
  if (env && ty.segs.length === 1 && env.has(ty.segs[0])) { const e = env.get(ty.segs[0]); return show(e[0], e[1], e[2], d + 1); }
  const it = lookup(ty.segs, S, "t:"); if (it?.k === "alias" && !it.gs.length) return show(it.ty, it.S, null, d + 1);
  if (it?.k === "ext" && /^c_(?!void)/.test(it.n)) { const p = PRIM[it.n]; return p[0] === "f" ? `f${p[1] * 8}` : `${p[2] ? "i" : "u"}${p[1] * 8}`; }
  const nm = it?.name ? `${it.name}#${it.S.module.id}` : ty.segs[ty.segs.length - 1]; return nm + (ty.args.length ? `<${ty.args.map((x) => x.t === "const" ? evalc(x.len, S, env) : show(x, S, env, d + 1)).join(", ")}>` : "");
}
const bare = (s) => s.replace(/#\d+/g, "");

// ---- Comparing ---------------------------------------------------------------------------------------------------------------------------------
const cls = (l) => l.c === "agg" ? (l.size !== null && [1, 2, 4, 8].includes(l.size) ? `struct in a register (${l.size} bytes)` : l.size === 0 ? "nothing" : `struct by address`) : l.c === "int" ? `integer of ${l.size}` : l.c === "f" ? `float of ${l.size}` : l.c === "ptr" ? "pointer" : l.c;
// null when a caller with type a and a callee with type b agree; else [severity, words]
function abi(a, b) {
  if (a.c === "?" || b.c === "?") return ["unknown", a.c === "?" ? a.why : b.why];
  if (a.c === "agg" || b.c === "agg") { const r = (l) => l.c === "agg" ? ([1, 2, 4, 8].includes(l.size) ? l.size : "mem") : l.c === "f" ? "f" + l.size : l.size; if (a.size === null || b.size === null) return ["unknown", a.why ?? b.why]; const x = r(a), y = r(b); if (x !== y) return ["real", `${cls(a)} against ${cls(b)}`]; if (x === "mem" && a.size !== b.size) return ["real", `struct of ${a.size} against ${b.size} bytes`]; return null; }
  if (a.fat || b.fat) return a.fat && b.fat ? null : ["real", "a wide pointer against a plain one"];
  if (a.c === b.c && a.size === b.size) { if (a.fn && b.fn) { const w = callback(a.fn, b.fn); if (w) return ["real", `callback: ${w}`]; } if (a.to && b.to) { const w = pointee(lay(...a.to), lay(...b.to)); if (w) return ["pointee", `points to ${w}`]; } return a.c === "int" && a.sg !== b.sg ? ["harmless", "signed against unsigned"] : null; }
  const s = (l) => l.c === "bool" || l.c === "int" || l.c === "ptr"; if (s(a) && s(b) && a.size === b.size) return ["harmless", `${cls(a)} against ${cls(b)}`];
  return ["real", `${cls(a)} against ${cls(b)}`];
}
// Pointers to different things: only when both sides name a real type (not a byte or void) and it differs in kind or size.
function pointee(a, b) {
  const byte = (l) => l.opaque || l.c === "void" || l.c === "?" || l.size === null || l.size === 0 || (l.c === "int" && l.size === 1) || (l.c === "agg" && l.el && byte(l.el)); if (byte(a) || byte(b)) return null;
  const x = lead(a), y = lead(b); if (x && y && !byte(x) && !byte(y)) { const k = (l) => l.c === "f" ? "f" : "i"; if (k(x) !== k(y) || x.size !== y.size) return `${cls(x)} against ${cls(y)}`; }
  return a.c === "agg" && b.c === "agg" && !a.el && !b.el && a.size !== b.size ? `${a.size} bytes against ${b.size}` : null;
}
const RET = (f, S, env) => { const l = f.ret ? lay(f.ret, S, env) : VOID; return l; };
const conv = (a) => /^(C|system|cdecl|stdcall|win64|C-unwind|system-unwind|efiapi)$/.test(a) ? "C" : a;
function sigDiff(d, dS, dE, f, fS, fE) {                // d calls f
  const out = []; if (conv(d.abi) !== conv(f.abi)) out.push(["real", `ABI "${d.abi}" against "${f.abi}"`]);
  if (d.va !== f.va) out.push([d.ps.length === f.ps.length || f.ps.length < d.ps.length ? "real" : "real", `variable arguments on one side only`]);
  if (d.ps.length !== f.ps.length) out.push(["real", `${d.ps.length} arguments against ${f.ps.length}`]);
  for (let i = 0; i < Math.min(d.ps.length, f.ps.length); i++) { const w = abi(lay(d.ps[i].ty, dS, dE), lay(f.ps[i].ty, fS, fE)); if (w) out.push([w[0], `argument ${i + 1}${f.ps[i].n ? ` (${f.ps[i].n})` : ""}: ${w[1]}`]); }
  const a = RET(d, dS, dE), b = RET(f, fS, fE), mem = (l) => l.c === "agg" && l.size !== null && ![0, 1, 2, 4, 8].includes(l.size), none = (l) => l.c === "void" || l.c === "never" || (l.c === "agg" && l.size === 0);
  if (mem(a) !== mem(b)) out.push(["real", `returns ${cls(a)} against ${cls(b)}: every argument moves by one`]);
  else if (none(a) && none(b)) { if (a.c !== b.c) out.push(a.c === "never" ? ["real", "declared to never return"] : ["harmless", "never returns"]); }
  else if (none(b)) out.push(b.c === "never" ? ["harmless", "never returns"] : ["real", `reads ${cls(a)} from a function that returns nothing`]);
  else if (none(a)) out.push(a.c === "never" ? ["real", "declared to never return"] : ["harmless", `leaves out the result (${cls(b)})`]);
  else { const w = abi(a, b); if (w) out.push([w[0], `result: ${w[1]}`]); }
  return out;
}
function callback(a, b) { const l = sigDiff(...a, ...b).filter((x) => x[0] === "real"); return l.length ? l.map((x) => x[1]).join("; ") : null; }
const lead = (l) => { while (l && l.c === "agg") l = l.el ?? l.fields?.[0]?.[1]; return l; };   // the scalar at offset 0
function staticDiff(d, f) {
  const a = lay(d.ty, d.S), b = lay(f.ty, f.S), out = [], used = () => d.value;
  if (a.size === null || b.size === null || a.c === "?" || b.c === "?") return used() ? [["unknown", a.why ?? b.why]] : a.size === null && b.size !== null && !d.uses ? [] : [["unknown", a.why ?? b.why]];
  if (a.size > b.size && !(a.opaque && a.size === 1)) out.push(["real", `declared as ${a.size} bytes, it has ${b.size}`]);
  if (a.align > b.align) out.push(["real", `declared with alignment ${a.align}, it has ${b.align}`]);
  if (out.length) return out;
  const sc = (l) => l.c !== "agg";
  if (a.size !== b.size) {                             // a smaller declaration reads or writes a part: right when that part is what stands there
    const x = lead(a), y = lead(b), part = !x || !y || abi(x, y)?.[0] === "real";
    out.push([used() && part && !a.opaque ? "real" : "harmless", `declared as ${a.size} bytes, it has ${b.size}${!used() ? " (address only)" : part ? ", and used by value" : " (its first part)"}`]);
  }
  else if (sc(a) && sc(b)) { const w = abi(a, b); if (w) out.push([w[0] === "real" && !used() ? "harmless" : w[0], w[1]]); }
  else if (a.el && b.el && a.el.c !== "agg" && b.el.c !== "agg" && (a.el.c !== b.el.c || a.el.size !== b.el.size)) out.push(["harmless", `array of ${cls(a.el)} against ${cls(b.el)}`]);
  if (d.mut && !f.mut && b.size && !/Atomic|Cell/.test(show(f.ty, f.S))) out.push([d.written ? "real" : "harmless", `declared mut, defined constant${d.written ? ", and written" : ""}`]);
  return out;
}

// ---- The C runtime and the few system functions that windows-sys does not have --------------------------------------------------------------------------
// i = int, u = unsigned, l = 64-bit, p = pointer, s = float, d = double, v = none, . = variable arguments; result first.
const CRT = Object.fromEntries(`memcpy pppl memmove pppl memset ppil memcmp ippl memchr ppil strlen lp strcmp ipp strncmp ippl strcpy ppp strncpy pppl strcat ppp strncat pppl strchr ppi strrchr ppi strstr ppp strtok ppp strtol ippi strtoul uppi strtod dpp
 _stricmp ipp _strnicmp ippl stricmp ipp strcasecmp ipp strncasecmp ippl _strlwr pp _strupr pp strlwr pp strupr pp atoi ip atol ip atof dp _atoi64 lp isspace ii isdigit ii isalpha ii toupper ii tolower ii malloc pl calloc pll realloc ppl free vp _aligned_malloc pll _aligned_free vp
 fopen ppp _wfopen ppp _fsopen pppi freopen pppp fclose ip fread lpllp fwrite lpllp fseek ipii _fseeki64 ipli ftell ip _ftelli64 lp fflush ip feof ip ferror ip rewind vp fgets ppip fputs ipp fputc iip putc iip fgetc ip getc ip ungetc iip setvbuf ippil _fileno ip _get_osfhandle li _setmode iii _dup ii _dup2 iii
 printf ip. fprintf ipp. sprintf ipp. snprintf iplp. _snprintf iplp. sscanf ipp. fscanf ipp. __acrt_iob_func pu __iob_func p puts ip
 sin dd cos dd tan dd asin dd acos dd atan dd atan2 ddd sqrt dd pow ddd exp dd log dd log10 dd floor dd ceil dd fabs dd fmod ddd ldexp ddi frexp ddp modf ddp hypot ddd
 sinf ss cosf ss tanf ss asinf ss acosf ss atanf ss atan2f sss sqrtf ss powf sss expf ss logf ss log10f ss floorf ss ceilf ss fabsf ss fmodf sss
 rand i srand vu qsort vpllp bsearch pppllp abs ii labs ii exit xi _exit xi abort x atexit ip clock i time lp _time64 lp localtime pp _localtime64 pp gmtime pp _gmtime64 pp ctime pp _ctime64 pp mktime lp _mktime64 lp strftime lplpp asctime pp
 _open ipi. _close ii _read iipu _write iipu _lseek iiii _tell ii remove ip _unlink ip rename ipp _mkdir ip _rmdir ip _chdir ip _getcwd ppi _access ipi _stat64 ipp _findfirst64 lpp _findnext64 ilp _findclose il
 _filelength ii _findfirst64i32 lpp _findnext64i32 ilp _getdrive i _chdrive ii strcspn lpp isupper ii islower ii _stat64i32 ipp DirectSoundCreate ippp DirectInputCreateA ipupp
 _beginthreadex lpuppup _endthreadex vu _control87 uuu _controlfp uuu _clearfp u _statusfp u _fpreset v getenv pp _putenv ip _errno p _exit xi _vsnprintf iplpp vsnprintf iplpp _splitpath vppppp _makepath vppppp _fullpath pppl _itoa pipi _mm_getcsr u signal pip`.split(/\s+/).reduce((a, x, i, l) => (i % 2 ? a : [...a, [x, l[i + 1]]]), []));
const SYSDATA = { IID_IKsPropertySet: 16, IID_IDirectSound3DBuffer: 16, IID_IDirectSound3DListener: 16, GUID_SysMouse: 16, c_dfDIMouse: 32 };   // bytes
const CODE = { i: ["int", 4], u: ["int", 4], l: ["int", 8], p: ["ptr", 8], s: ["f", 4], d: ["f", 8] };
function crtDiff(d, c) {
  const out = [], va = c.endsWith("."), ps = [...c.slice(1).replace(".", "")]; if (va !== d.va) out.push(["real", "variable arguments on one side only"]); if (ps.length !== d.ps.length) return [...out, ["real", `${d.ps.length} arguments against ${ps.length}`]];
  const one = (l, k, w) => { const [cc, z] = CODE[k]; const x = abi(l, { c: cc, size: z, align: z, sg: l.sg }); if (x && x[0] !== "harmless") out.push([x[0], `${w}: ${x[1]}`]); };
  d.ps.forEach((p, i) => one(lay(p.ty, d.S), ps[i], `argument ${i + 1}`)); const r = RET(d, d.S, null);
  if (c[0] === "v") { if (r.c !== "void") out.push(["real", "reads a result from a function that returns nothing"]); } else if (c[0] === "x") { /* never returns: either form is right */ } else if (r.c === "void") out.push(["harmless", "leaves out the result"]); else one(r, c[0], "result"); return out;
}

// ---- Reading ------------------------------------------------------------------------------------------------------------------------------------
function readCrate(file, name) {
  const p = join(repo, file); if (!existsSync(p)) { problems.push(`${file} not found`); return; }
  const R = new Scope(null, true, name); crates.set(name, R); walk(parseFile(p, file), R, dirname(p));
}
readCrate("src/rust/pathfinding/src/lib.rs", "pathfinding"); readCrate("src/rust/game/src/main.rs", "summoner");
// macros used before their definition was read (macro_rules imported with `use`)
for (let n = 0; pendingMacros.length && n < 5; n++) for (const [ts, i, S, dir] of pendingMacros.splice(0)) if (macros.has(ts[i].v)) macroUse(ts, i, S, dir);
crates.delete("summoner");

// How each declared name is used: by value (called, read, written) or only as an address.
const interesting = new Map(); for (const d of decls) { d.uses = 0; d.called = 0; d.value = false; d.written = false; interesting.set(d.name, true); }
function usage(ts, S, macro, deep, depth = 0) {
  if (ts.skip && !deep) return;
  for (let i = 0; i < ts.length; i++) {
    const t = ts[i];
    if (t.k === "g") { if (deep) usage(t.c, S, null, true, depth); continue; }
    if (t.k === "id" && P(ts[i + 1], "!") && ts[i + 2]?.k === "g") {   // a macro of the game (g!(x), p!(x) ...): what counts is what it makes of the name
      const g = ts[i + 2], x = depth < 8 && macros.has(t.v) && !BUILTIN.has(t.v) ? macroBody(t, g) : null;
      if (x) usage(x, S, null, true, depth + 1); else if (deep) usage(g.c, S, t.v, true, depth); else g.c.mac = t.v;
      if (x) (function skip(l) { l.skip = true; for (const y of l) if (y.k === "g") skip(y.c); })(g.c);
      i += 2; continue;
    }
    if (t.k !== "id" || !interesting.has(t.v)) continue; const n = ts[i + 1], p = ts[i - 1];
    if (P(p, ".") || P(n, ":") || P(n, "!") || I(p, "fn")) continue;
    let segs = [t.v]; for (let j = i - 1; P(ts[j], "::") && I(ts[j - 1]); j -= 2) segs.unshift(ts[j - 1].v);
    let it = lookup(segs, S, "v:"); if (!it?.ext) continue; it.uses++; (it.at ??= []).push(t);
    if (it.k === "fn") { if (G(n, "(")) it.called++; continue; }
    const addr = (macro === "addr_of" || macro === "addr_of_mut") ? true : (I(p, "const") || I(p, "mut")) && I(ts[i - 2], "raw") || P(p, "&") || (I(p, "mut") && P(ts[i - 2], "&"));
    if (addr && !(P(n, "[") || G(n, "[") || P(n, "."))) continue; if (addr) continue;
    if (P(n, ".") && I(ts[i + 2]) && /^(as_ptr|as_mut_ptr)$/.test(ts[i + 2].v)) continue;
    it.value = true; let e = i + 1; while (G(ts[e], "[") || P(ts[e], ".") || (P(ts[e - 1], ".") && ts[e])) e++; if (ts[e]?.k === "p" && /^([-+*\/|&^%]|<<|>>)?=$/.test(ts[e].v)) it.written = true;
  }
}
for (const [ts, S] of bodies) { usage(ts, S, ts.mac); }

const res = [], count = { pointee: 0, real: 0, unknown: 0, harmless: 0 }; let same = 0, win32 = 0, crt = 0; const inexact = [], dead = [], nodef = new Map();
for (const [sym, l] of defs) if (l.length > 1) problems.push(`${sym} is defined ${l.length} times: ${l.map((x) => at(x.tok)).join(", ")}`);
for (const d of decls) {
  for (const p of d.ps ?? []) if (p.bad) problems.push(`${at(d.tok)}: ${d.name}: an argument's type is not understood`);
  const f = defs.get(d.sym)?.[0]; let w, where;
  if (f) {
    where = at(f.tok);
    if (d.k !== f.k) w = [[(d.k === "fn" ? d.called : d.value) ? "real" : "harmless", `declared as a ${d.k === "fn" ? "function" : "static"}, defined as a ${f.k === "fn" ? "function" : "static"}`]];
    else w = d.k === "fn" ? sigDiff(d, d.S, null, f, f.S, null) : staticDiff(d, f);
    if (d.k === "fn" && f.k === "fn" && d.uses && !d.called && !d.ps.length && !d.ret) w = w.map((x) => ["harmless", x[1] + " (address only)"]);
    const ex = d.k === f.k && (d.k === "fn" ? [...d.ps.map((p) => p.ty), d.ret ?? { t: "tup", els: [] }].map((t) => show(t, d.S)).join() === [...f.ps.map((p) => p.ty), f.ret ?? { t: "tup", els: [] }].map((t) => show(t, f.S)).join() : show(d.ty, d.S) === show(f.ty, f.S));
    d.def = f; d.exact = ex; if (!ex) inexact.push(d);
  } else {
    winLoad(); const x = win.fns.get(d.sym);
    if (CRT[d.sym] && d.k === "fn") { crt++; w = crtDiff(d, CRT[d.sym]); where = "C runtime"; }
    else if (x && d.k === "fn") { win32++; const q = new Cur(lex(x[1])), sig = { abi: x[0], ...parseSig(q) }; w = sigDiff(d, d.S, null, sig, win.S, null); where = "windows-sys"; }
    else if (SYSDATA[d.sym] && d.k === "static") { const a = lay(d.ty, d.S); where = "system library"; w = a.size > SYSDATA[d.sym] ? [["real", `declared as ${a.size} bytes, it has ${SYSDATA[d.sym]}`]] : []; }
    else if (!d.uses) { dead.push(d); continue; }
    else { if (!nodef.has(d.sym)) nodef.set(d.sym, []); nodef.get(d.sym).push(d); continue; }
  }
  if (!w.length) { same++; continue; }
  const sev = w.some((x) => x[0] === "real") ? "real" : w.some((x) => x[0] === "unknown") ? "unknown" : w.some((x) => x[0] === "pointee") ? "pointee" : "harmless"; count[sev]++; res.push({ sev, d, f, where, w: w.filter((x) => x[0] !== "harmless" || sev === "harmless") });
}
const one = opt("--symbol");
const sigText = (x) => x.k === "fn" ? `fn(${x.ps.map((p) => `${p.n ? p.n + ": " : ""}${bare(show(p.ty, x.S))}`).join(", ")}${x.va ? ", ..." : ""})${x.ret ? " -> " + bare(show(x.ret, x.S)) : ""}` : `static ${x.mut ? "mut " : ""}${bare(show(x.ty, x.S))}`;
if (one) { for (const f of defs.get(one) ?? []) console.log(`defined  ${at(f.tok)}  ${sigText(f)}`); for (const d of decls) if (d.sym === one) console.log(`declared ${at(d.tok)}  ${d.name}: ${sigText(d)}  (${d.uses} uses, ${d.called} calls)`); process.exit(0); }
else {
  for (const sev of args.includes("--all") ? ["harmless", "pointee", "unknown", "real"] : ["unknown", "real"]) for (const r of res) if (r.sev === sev)
    console.log(`${sev.toUpperCase()} ${r.d.sym}${r.d.name !== r.d.sym ? ` (as ${r.d.name})` : ""}: ${r.w.map((x) => x[1]).join("; ")}\n    ${at(r.d.tok)}: ${sigText(r.d)}  [${r.d.uses} uses, ${r.d.called} calls]\n    ${r.where}${r.f ? ": " + sigText(r.f) : ""}`);
  if (args.includes("--inexact")) for (const d of inexact) console.log(`inexact ${at(d.tok)} ${d.name} -> ${d.sym}\n    ${sigText(d)}\n    ${sigText(d.def)}`);
  if (args.includes("--all")) for (const d of dead) console.log(`unused, defined nowhere: ${at(d.tok)} ${d.sym}`);
  if (winLoad().there) for (const [s, l] of nodef) console.log(`NO DEFINITION ${s}: ${l.map((d) => `${at(d.tok)} ${sigText(d)}`).join(" | ")}`);
}
for (const p of problems) console.log(`NOT UNDERSTOOD ${p}`);
if (opt("--json")) writeFileSync(opt("--json"), JSON.stringify(inexact.map((d) => ({ file: files[d.tok.f].path, sym: d.sym, name: d.name, line: lineOf(d.tok), decl: sigText(d), def: sigText(d.def), defFile: files[d.def.tok.f].path }))));
console.log(`${files.length} files, ${defs.size} definitions, ${decls.length} declarations: ${same} agree (${inexact.length} not to the letter), ${count.harmless} harmless, ${count.pointee} pointee, ${count.unknown} unknown, ${count.real} real; ${win32} Win32, ${crt} C runtime, ${nodef.size} without a definition, ${dead.length} unused and defined nowhere; ${problems.length} not understood`);
// without windows-sys (the checkout before any cargo build) nothing says which names are Win32, nor what its types are
winLoad(); if (!win.there) console.log(`windows-sys is not on this machine: ${nodef.size} names without a definition here and ${count.unknown} declarations with its types were not judged`);
process.exit(count.real || (win.there && (count.unknown || nodef.size)) || problems.length ? 1 : 0);
