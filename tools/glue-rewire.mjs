// glue-rewire.mjs: Rust calls Rust directly where the C++ glue between two modules only passes the call on (round 15 stage 1, 2026-12-23;
// design src/rust/notes/round15-rewire-design.md, use and results src/rust/notes/round15-rewire.md). glue-collapse.mjs grown up: that one
// stays as round 12's record.
//
// A module's Rust calls C++ callbacks (declared in an `extern "C"` block, defined in modern/rust_<m>.cpp). Many only lead to another
// module's Rust. The tool follows each one through the machine code of a finished --rust build, and gives every declaration a kind:
//   jmp       a chain of functions that are one `jmp` each, ending in a Rust export: the declaration can bind to the export
//   name      the same, but the Rust declares a public C++ name (a forwarder another module's glue defines): its C++ stays for the census
//   adjust    the callback sets or shifts arguments (a member's address, a constant), then jumps into such a chain: a small Rust function
//   cpp-also  as jmp, but other C++ refers to the callback: the C++ definition stays, the Rust side may be rewired (only when named in --kinds)
//   table     the Rust only takes the address (a table of functions, src/data); the chain leads to a Rust export. Only when named in --kinds: the
//             table then holds another address, which matters where C++ or Rust compares it
//   abi       as jmp, but the Rust declaration and the Rust definition do not agree in the ABI (below): never bound. Where the difference is a
//             dropped result, a bool declared as a byte or a pointer passed as an int, the row carries a Rust function that converts, written only when named in --kinds
//   hook      the chain passes a run-time switch or an instrument (HOOKS below): never written
//   field     the callback only reads memory and computes an address (a field, a table entry): a Rust body the tool proposes; it is written
//             only when named in --kinds, after a lane has read it against the C++ line in its comment
//   work      the callback does something itself, or its address is taken: a Rust body is needed, never written
//   done      the declaration already has its link_name for retired_<m>, or src/rewire/ already defines the callback in Rust (written by --apply or by hand)
// The ABI is read from the crate's own LLVM IR (unoptimised, no retired feature): the `declare` of the callback against the `define` of the
// target, so type aliases, macros and by-value structs are already lowered: argument count, each type (i1 and i8 differ: a bool), zero
// extension, sret, the result. A mismatch would also let the optimiser treat the direct call as undefined, which it cannot through C++.
//
// Every rewrite sits under the caller's cargo feature retired_<m> (Rust) and RUST_<M>_RETIRED (C++), which only link-build's --retire sets.
//   jmp, name  `#[cfg_attr(feature = "retired_<m>", link_name = "rs_<target>")]` on the declaration's own line (no line moves, so a normal build
//              stays byte for byte); jmp: the C++ definition under `#ifndef RUST_<M>_RETIRED` (all the modules that declare it, if several)
//   adjust     the C++ definition goes the same way, and src/rust/pathfinding/src/rewire/<glue>.rs defines the same symbol in Rust; the
//              declaration is not touched
//
// usage:
//   node tools/glue-rewire.mjs BUILDDIR --plan OUT/ [--glue GLUE.tsv] [--against RETIREDIR] [--ir FILE.ll] [--modules a,b|all]
//   node tools/glue-rewire.mjs --apply OUT/<m>.tsv [--kinds jmp,name,adjust]
//   node tools/glue-rewire.mjs BUILDDIR --verify [--ir FILE.ll] [--modules a,b]
//   node tools/glue-rewire.mjs --abi-check FILE.ll        (FILE.ll from --make-ir FILE.ll --retired: every retired_* feature of Cargo.toml)
//   node tools/glue-rewire.mjs --make-ir FILE.ll [--features retired_a,retired_b]
//   BUILDDIR: a finished 64-bit --rust build (never --rust-check: its chains run through the check wrappers). Needs CLANG_DIR.
//   --plan: read only; one OUT/<m>.tsv per calling module, OUT/summary.txt and OUT/sizing.tsv.
//   --glue: tools/cpp-census.mjs --rest --glue of the current --retire exe: the class and size of each glue function (and which are live).
//   --against: a finished --retire build: a chain that ends elsewhere there is not written (kind hook, "differs in the retired build").
//   --verify: every rewire in the sources against the machine code again: the bound target must be the chain's end, with the same ABI; each
//     function in src/rewire/ must read as the tool would write it now (those it cannot write are listed as by hand: --abi-check and play cover them).
//   --abi-check: in an IR made with the retired features, every direct call of a function the crate defines, against the definition.
//   --make-ir: builds that IR (cargo rustc, its own target folder build/rust-rewire-ir). --plan and --verify make their own without --ir.
import { readFileSync, writeFileSync, existsSync, readdirSync, mkdirSync, copyFileSync, statSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { join, resolve, dirname, basename, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET, INSTRUMENTS, HOST_PARTS } from "./rust-build.mjs";
import { SWITCHES } from "./data-groups.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const VALUED = ["--plan", "--glue", "--against", "--ir", "--modules", "--apply", "--kinds", "--abi-check", "--make-ir", "--features"];
const pos = args.filter((a, i) => !a.startsWith("--") && !VALUED.includes(args[i - 1]));
const CLANG = process.env.CLANG_DIR;
const die = (s) => { console.error(s); process.exit(2); };
const rustSrc = join(repo, "src/rust/pathfinding/src"), rel = (p) => relative(repo, p).replace(/\\/g, "/");
const tool = (exe, a, input) => execFileSync(join(CLANG, exe + ".exe"), a, { encoding: "latin1", maxBuffer: 1 << 30, input });

// A run-time switch or an instrument: a function that refers to one of these decides something at run time, or records a call. (Symbols.)
const HOOKS = [/sl_call|_ZL2sl|sound_trace/, /rc_divert/, /modern_rust_(traces|host|harness)|rust_harness/i, /^cpp_|_Z\d+cpp_|_ZN[\w]*?\d+cpp_/, /modern_(ft|dt|gt|st)_/, /repro/, /rg_ck|wl_pre|wl_/];
// Rust files that are not named after their module, and files several modules share (every one of them must be retired).
const FILE_MODULE = { search: "pathfinding", movies: "host_movies", features: "host_features" };
const SHARED = { editor_shared: ["editor_files", "editor_windows", "editor_world"], host_vk_shared: ["host_vk_device", "host_vk_draw"] };
const GLUE_MODULE = { features: "host_features", movies: "host_movies" };
const features = new Set([...readFileSync(join(repo, "src/rust/pathfinding/Cargo.toml"), "latin1").matchAll(/^retired_(\w+)\s*=/gm)].map((m) => m[1]));
const macroOf = (m) => `RUST_${m.toUpperCase()}_RETIRED`;
const rustCond = (ms) => ms.length === 1 ? `feature = "retired_${ms[0]}"` : `all(${ms.map((m) => `feature = "retired_${m}"`).join(", ")})`;
const cppGuard = (ms) => (ms.length === 1 ? `#ifndef ${macroOf(ms[0])}` : `#if !(${ms.map((m) => `defined(${macroOf(m)})`).join(" && ")})`) + "   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly";
const eol = (t) => t.includes("\r\n") ? "\r\n" : "\n";

// ---- The Rust side: every function declared in an extern block -------------------------------------------------------------------------
// blank(): comments and strings to spaces (same length), so braces and names can be counted. Rust and C++.
function blank(t, rust) {
  const o = t.split(""); const wipe = (a, b) => { for (let k = a; k < b; k++) if (o[k] !== "\n" && o[k] !== "\r") o[k] = " "; };
  for (let i = 0; i < t.length;) {
    const c = t[i], d = t[i + 1];
    if (c === "/" && d === "/") { let e = t.indexOf("\n", i); if (e < 0) e = t.length; wipe(i, e); i = e; }
    else if (c === "/" && d === "*") { let e = t.indexOf("*/", i + 2); e = e < 0 ? t.length : e + 2; wipe(i, e); i = e; }
    else if (rust && c === "r" && /["#]/.test(d) && !/\w/.test(t[i - 1] || " ") && /^r#*"/.test(t.slice(i, i + 8))) { const h = /^r(#*)"/.exec(t.slice(i, i + 8))[1]; let e = t.indexOf('"' + h, i + 2 + h.length); e = e < 0 ? t.length : e + 1 + h.length; wipe(i, e); i = e; }
    else if (c === '"') { let e = i + 1; while (e < t.length && t[e] !== '"') e += t[e] === "\\" ? 2 : 1; wipe(i + 1, e); i = e + 1; }
    else if (c === "'") { const m = /^'(\\.[^']*|[^'\\])'/.exec(t.slice(i, i + 14)); if (m) { wipe(i + 1, i + m[0].length - 1); i += m[0].length; } else i++; }
    else i++;
  }
  return o.join("");
}
const closing = (s, i, a = "{", b = "}") => { let n = 0; for (let k = i; k < s.length; k++) { if (s[k] === a) n++; else if (s[k] === b && --n === 0) return k; } return -1; };
function rustFiles() {
  const out = []; const walk = (d, top) => { for (const e of readdirSync(d, { withFileTypes: true })) { const p = join(d, e.name);
    if (e.isDirectory()) walk(p, top || e.name); else if (e.name.endsWith(".rs") && !/^(difftest_root|tests?|win32_check)/.test(e.name) && top !== "rewire" && e.name !== "rewire.rs") { const k = top || e.name.slice(0, -3); out.push({ p, stem: k, modules: SHARED[k] || [FILE_MODULE[k] || k] }); } } };
  walk(rustSrc, ""); return out;
}
// One row per declaration: { ident, sym (the symbol of a normal build), bound (the symbol under retired_<m>, if rewired), file, line, at (offset
// of the item's first attribute, or of its `fn`), fnAt (offset of the name's item text), text }.
function declarations() {
  const all = [];
  for (const f of rustFiles()) {
    const t = readFileSync(f.p, "latin1"), b = blank(t, true); f.text = t;
    const lineAt = (() => { const s = [0]; for (let i = 0; i < t.length; i++) if (t[i] === "\n") s.push(i + 1); return (o) => { let lo = 0, hi = s.length - 1; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (s[m] <= o) lo = m; else hi = m - 1; } return lo + 1; }; })();
    for (const m of b.matchAll(/\bextern\s+"[^"]*"\s*\{|^shims!\s*\{/gm)) {   // shims!: ls_lenele.rs, an extern block with stand-ins for cargo test
      if (!/extern\s+"(C|C-unwind|system)"|^shims!/.test(t.slice(m.index, m.index + m[0].length))) continue;
      const open = m.index + m[0].length - 1, end = closing(b, open); if (end < 0) continue;
      let i = open + 1;
      while (i < end) {
        while (i < end && /\s/.test(b[i])) i++;
        if (i >= end) break;
        const start = i; let depth = 0, k = i;
        for (; k < end; k++) { const c = b[k]; if (/[([{]/.test(c)) depth++; else if (/[)\]}]/.test(c)) depth--; else if (c === ";" && depth === 0) break; }
        const item = b.slice(start, k), raw = t.slice(start, k + 1); i = k + 1;
        const fn = /\bfn\s+(\w+)\s*\(/.exec(item); if (!fn) continue;
        let link = null, bound = null, fnAt = start, a;
        const attr = /^\s*#\s*\[/;
        while ((a = attr.exec(b.slice(fnAt, k)))) { const o = fnAt + a[0].length - 1, e = closing(b, o, "[", "]"), body = t.slice(o + 1, e);
          const ln = /link_name\s*=\s*"([^"]+)"/.exec(body);
          if (ln) { if (/^\s*cfg_attr/.test(body)) { if (/not\s*\(\s*(all\()?\s*feature\s*=\s*"retired_/.test(body)) link = ln[1]; else if (/feature\s*=\s*"retired_/.test(body)) bound = ln[1]; else link = ln[1]; } else link = ln[1]; }
          fnAt = e + 1; }
        while (/\s/.test(b[fnAt])) fnAt++;
        all.push({ ident: fn[1], sym: link || fn[1], own: link, bound, file: f, line: lineAt(start + item.search(/\bfn\s/)), at: start, fnAt, end: k + 1, text: raw.replace(/\s+/g, " ") });
      }
    }
  }
  return all;
}

// ---- The IR: declares, defines and how each declared function is used ----------------------------------------------------------------
function makeIr(file, feats) {
  const cargo = findCargo(); if (!cargo) die("cargo not found");
  const vk = !!process.env.VULKAN_SDK, list = [...INSTRUMENTS.map(([, f]) => f), ...HOST_PARTS.filter(([, , , v]) => !v || vk).map(([, f]) => f), ...SWITCHES.map((s) => "data_" + s), ...feats];
  const target = join(repo, "build", "rust-rewire-ir");
  const r = spawnSync(cargo, ["rustc", "--release", "--offline", "--lib", "--target", RUST_TARGET, "--features", list.join(","), "--crate-type", "rlib", "--", "--emit=llvm-ir", "-C", "no-prepopulate-passes"], { cwd: join(repo, "src/rust/pathfinding"), encoding: "latin1", maxBuffer: 1 << 28, env: { ...process.env, CARGO_TARGET_DIR: target, CARGO_PROFILE_RELEASE_DEBUG: "0" } });
  if (r.status) die("cargo rustc failed\n" + (r.stderr || r.error));
    // Where cargo puts it depends on its version (release/deps, or release/build/pathfinding/<hash>/out): the newest one is this build's.
  const lls = readdirSync(join(target, RUST_TARGET, "release"), { recursive: true }).filter((n) => /(^|[\\/])pathfinding[^\\/]*\.ll$/.test(n)).map((n) => join(target, RUST_TARGET, "release", n)).sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs);
  if (!lls.length) die("no .ll written"); copyFileSync(lls[0], file); return file;
}
const splitTop = (s) => { const out = []; let d = 0, k = 0; for (let i = 0; i < s.length; i++) { const c = s[i]; if (/[([{<]/.test(c)) d++; else if (/[)\]}>]/.test(c)) d--; else if (c === "," && !d) { out.push(s.slice(k, i)); k = i + 1; } } if (s.slice(k).trim()) out.push(s.slice(k)); return out.map((x) => x.trim()); };
const TYPE = /^(ptr|void|i\d+|half|float|double|\{[^}]*\}|\[[^\]]*\]|<[^>]*>|%[\w.":]+|\.\.\.)/;
// One parameter or result as written in the IR: "zeroext i1", "i32", "ptr", "sret:[12 x i8]".
function lower(s, isRet) {
  let t = s.replace(/%[\w.]+\s*$/, "").trim(), ext = "", ref = false, sret = "";
  if (isRet) { const w = []; while (t && !TYPE.test(t)) { const m = /^(\w+(?:\((?:[^()]|\([^()]*\))*\))?)\s*/.exec(t); if (!m) break; w.push(m[1]); t = t.slice(m[0].length); } if (w.includes("zeroext")) ext = "zeroext "; if (w.includes("signext")) ext = "signext "; ref = w.some((x) => /^(nonnull|dereferenceable)/.test(x)); return { type: ext + (TYPE.exec(t) || [t])[0], ref }; }
  const m = TYPE.exec(t); if (!m) return { type: "?" + t, ref: false };
  const at = t.slice(m[0].length);
  if (/\bzeroext\b/.test(at)) ext = "zeroext "; if (/\bsignext\b/.test(at)) ext = "signext ";
  const sr = /\b(sret|byval)\((\[[^\]]*\]|[^)]*)\)/.exec(at); if (sr) sret = sr[1] + ":" + sr[2] + " ";
  return { type: sret + ext + m[0], ref: /\b(nonnull|noalias|dereferenceable\()/.test(at) && !sr };
}
const headRe = /@("[^"]+"|[\w$.]+)\(/;
function parseHead(line, word) {
  const m = headRe.exec(line); if (!m) return null;
  const name = m[1].replace(/"/g, ""), o = m.index + m[0].length - 1, e = closing(line, o, "(", ")"); if (e < 0) return null;
  let pre = line.slice(line.indexOf(word) + word.length, m.index).trim();
  for (let w; (w = /^(dso_local|dllimport|dllexport|internal|private|external|hidden|protected|weak\w*|linkonce\w*|available_externally|local_unnamed_addr|unnamed_addr|fastcc|coldcc|ccc|win64cc|cc\s*\d+|fast|nnan|ninf|nsz|arcp|contract|afn|reassoc)\s+/.exec(pre));) pre = pre.slice(w[0].length);
  return { name, ret: lower(pre, true), params: splitTop(line.slice(o + 1, e)).map((p) => lower(p, false)), rest: line.slice(e + 1) };
}
function readIr(file) {
  const ir = { declares: new Map(), defines: new Map(), calls: new Map(), taken: new Set(), bad: [] }, text = readFileSync(file, "latin1");
  const lines = text.split("\n"), later = [];
  for (let n = 0; n < lines.length; n++) {
    const l = lines[n];
    if (l.startsWith("declare ")) { const h = parseHead(l, "declare"); if (h) ir.declares.set(h.name, h); }
    else if (l.startsWith("define ")) { const h = parseHead(l, "define"); if (h) { h.internal = /^define\s+(internal|private)/.test(l); ir.defines.set(h.name, h); } }
    else if (l.includes("@") && !l.startsWith("!") && !l.startsWith("attributes")) later.push(l);
  }
  for (const l of later) {
    const c = /(?:^|\s)(call|invoke)\s/.exec(l); let own = null;
    if (c && l[0] === " ") { const h = parseHead(l, c[1]); if (h) { const before = l.slice(0, l.indexOf("@" + h.name)); if (!/\(/.test(before.replace(/\([^()]*\)/g, "")) ) { own = h.name; (ir.calls.get(own) || ir.calls.set(own, []).get(own)).push(h); } } }
    for (const m of l.matchAll(/@("[^"]+"|[\w$.]+)/g)) { const nm = m[1].replace(/"/g, ""); if (nm === own) { own = null; continue; } ir.taken.add(nm); }
  }
  return ir;
}
// null when a call declared as `d` may bind to the definition `t`.
function abiDiff(d, t) {
  if (t.params.at(-1)?.type === "...") {   // a variadic target: only its named arguments have a type to agree on
    const n = t.params.length - 1; if (d.params.length < n) return `the caller passes ${d.params.length} arguments, the target takes at least ${n}`;
    return abiDiff({ ret: d.ret, params: d.params.slice(0, n) }, { ret: t.ret, params: t.params.slice(0, n) });
  }
  if (d.params.length !== t.params.length) return `the caller passes ${d.params.length} arguments, the target takes ${t.params.length}`;
  if (d.ret.type !== t.ret.type) return `result ${d.ret.type} against ${t.ret.type}`;
  for (let i = 0; i < d.params.length; i++) if (d.params[i].type !== t.params[i].type) return `argument ${i + 1}: ${d.params[i].type} against ${t.params[i].type}`;
  return null;
}
const refNote = (d, t) => { const k = t.params.map((p, i) => p.ref && !(d.params[i] || {}).ref ? i + 1 : 0).filter(Boolean); return k.length ? `the target takes a reference in argument ${k.join(", ")}` : ""; };

// ---- The machine code of a finished build ----------------------------------------------------------------------------------------------
class Build {
  constructor(dir) {
    this.dir = resolve(dir); this.asm = new Map(); this.lines = new Map();
    if (!existsSync(join(this.dir, "objs.rsp"))) die(`${dir}: not a finished link build (objs.rsp)`);
    const defs = existsSync(join(this.dir, "defines.txt")) ? readFileSync(join(this.dir, "defines.txt"), "latin1") : "";
    this.retired = /_RETIRED\b/.test(defs); if (/RUST_\w+_CHECK\b/.test(defs)) die(`${dir} is a --rust-check build: its chains run through the check wrappers`);
    // --retire's /alternatename aliases: a public name with no body of its own is the Rust export.
    this.alias = new Map(existsSync(join(this.dir, "retire.json")) ? JSON.parse(readFileSync(join(this.dir, "retire.json"), "utf8")).aliases.map(([, s, r]) => [s, r]) : []);
    this.objs = readFileSync(join(this.dir, "objs.rsp"), "latin1").split(/\r?\n/).map((l) => l.replace(/"/g, "").trim()).filter(Boolean);
    this.lib = this.objs.find((p) => /\.a$/i.test(p)); if (!this.lib) die(`${dir}: no Rust library in objs.rsp`);
    this.defIn = new Map(); this.rustDef = new Set(); this.rustUses = new Set(); this.uses = new Map();
    let cur = null;
    const parse = (out, f) => { for (const l of out.split(/\r?\n/)) { let m = /^(\S.*):$/.exec(l); if (m) { cur = m[1]; continue; } m = /^(?:[0-9a-f]+)?\s+([A-Za-z])\s+(\S+)$/.exec(l); if (m) f(m[1], m[2], cur); } };
    parse(tool("llvm-nm", ["--no-sort", this.lib]), (k, n) => { if (k === "T") this.rustDef.add(n); else if (k === "U") this.rustUses.add(n); });
    const cpp = this.objs.filter((p) => /\.(obj|o)$/i.test(p));
    for (let i = 0; i < cpp.length; i += 60) parse(tool("llvm-nm", ["--no-sort", ...cpp.slice(i, i + 60)]), (k, n, o) => {
      if (/[TW]/.test(k) && !this.defIn.has(n)) this.defIn.set(n, o); if (k === "U") (this.uses.get(n) || this.uses.set(n, new Set()).get(n)).add(basename(o)); });
  }
  functions(obj) {
    let fns = this.asm.get(obj); if (fns) return fns;
    fns = new Map(); let cur = null, sec = "";
    for (const l of tool("llvm-objdump", ["-d", "-r", "--no-show-raw-insn", obj]).split(/\r?\n/)) {
      let m = /^Disassembly of section (\S+):/.exec(l); if (m) { sec = m[1]; continue; }
      m = /^([0-9a-f]{8,}) <(.+)>:$/.exec(l); if (m) { cur = []; cur.addr = m[1]; cur.sec = sec; if (!fns.has(m[2])) fns.set(m[2], cur); continue; }
      if (!cur) continue;
      m = /^\s+[0-9a-f]+:\s+IMAGE_REL_AMD64_\w+\s+(\S+)/.exec(l); if (m) { if (cur.length) cur[cur.length - 1].rel = m[1]; continue; }
      m = /^\s+[0-9a-f]+:\s+(\S+)\s*(.*)$/.exec(l); if (m && !/^(nop|int3|cs|data16)/.test(m[1])) cur.push({ op: m[1], args: m[2].replace(/\s*# .*$/, "").trim() });
    }
    // A jump or call the assembler resolved itself (the same object): the symbol objdump prints, if it names one exactly.
    for (const b of fns.values()) for (const x of b) if (!x.rel && /^(jmp|call)/.test(x.op)) { const m = /<([^>+]+)>$/.exec(x.args); if (m && fns.has(m[1])) x.rel = m[1]; }
    this.asm.set(obj, fns); return fns;
  }
  body(sym) { const o = this.defIn.get(sym); return o ? this.functions(o).get(sym) || null : null; }
  // From a symbol through single jumps to a Rust export: { target, chain, why, at } (at: the function that stopped it, with its body).
  follow(sym) {
    const chain = [sym]; let at = sym;
    for (let hop = 0; hop < 8; hop++) {
      if (hop && this.rustDef.has(at)) return { target: at, chain };
      const b = this.body(at); if (!b && this.rustDef.has(this.alias.get(at))) return { target: this.alias.get(at), chain: [...chain, this.alias.get(at)] };
      if (!b) return { chain, why: this.rustDef.has(at) ? "the Rust defines it itself" : `${at}: no C++ body (an import, an alias or a library)`, at };
      if (b.length === 1 && b[0].op === "jmp" && b[0].rel) { at = b[0].rel; chain.push(at); continue; }
      return { chain, why: "stops", at, body: b, hop };
    }
    return { chain, why: "a loop", at };
  }
  // Which other functions of the callback's own object refer to it (the glue itself), and which other objects do.
  cppUsers(sym) {
    const own = this.defIn.get(sym), out = [...(this.uses.get(sym) || [])].filter((o) => o !== basename(own || ""));
    if (own) for (const [n, b] of this.functions(own)) if (n !== sym && b.some((x) => x.rel === sym)) out.push(`${basename(own)}:${n}`);
    return out;
  }
  // The C++ file and line where a function is declared (DW_AT_decl_line), for every function of the object.
  declLine(sym) {
    const obj = this.defIn.get(sym); if (!obj) return null;
    if (!this.lines.has(obj)) {
      const fns = [...this.functions(obj)].filter(([, b]) => b.sec === ".text"), m = new Map(); this.lines.set(obj, m);
      if (fns.length) { const out = tool("llvm-symbolizer", ["--obj=" + obj, "--output-style=JSON", "--no-demangle", "--inlines"], fns.map(([, b]) => "0x" + b.addr).join("\n") + "\n").split(/\r?\n/).filter((l) => l.startsWith("{"));
        out.forEach((l, i) => { const s = (JSON.parse(l).Symbol || []).at(-1); if (s && s.StartLine && fns[i]) m.set(fns[i][0], { file: s.StartFileName || s.FileName, line: s.StartLine }); }); }
    }
    return this.lines.get(obj).get(sym) || null;
  }
}
const hookOf = (body, sym) => { const names = [sym, ...body.map((x) => x.rel).filter(Boolean)]; for (const n of names) { const p = n.replace(/^\.refptr\./, ""); if (HOOKS.some((h) => h.test(p))) return p; } return null; };

// ---- adjust: the argument registers at the final jump, as expressions of the incoming ones ----------------------------------------------
const INT = ["rcx", "rdx", "r8", "r9"], REG = {}; // any width -> 64-bit name and width
for (const [r, e, w, b] of [["rax", "eax", "ax", "al"], ["rcx", "ecx", "cx", "cl"], ["rdx", "edx", "dx", "dl"], ["r10", "r10d", "r10w", "r10b"], ["r11", "r11d", "r11w", "r11b"], ["r8", "r8d", "r8w", "r8b"], ["r9", "r9d", "r9w", "r9b"]]) { REG[r] = [r, 8]; REG[e] = [r, 4]; REG[w] = [r, 2]; REG[b] = [r, 1]; }
const LOAD = { i8: "u8", "zeroext i8": "u8", "signext i8": "i8", i32: "i32", i64: "i64", ptr: "*mut u8" };
const imm = (s) => { const m = /^\$(-?)(0x[0-9a-f]+|\d+)$/i.exec(s); return m ? (m[1] ? -1 : 1) * Number(m[2]) : null; };
function adjusted(body) {   // null when a line is not understood
  const st = {}; INT.forEach((r, i) => { st[r] = { arg: i, off: 0 }; });
  for (const x of body.slice(0, -1)) {
    const a = splitTop(x.args), reg = (s) => REG[(s || "").replace("%", "")], dst = reg(a[a.length - 1]); if (!dst) return null;
    if (/^(add|sub)q$/.test(x.op) && imm(a[0]) !== null && dst[1] === 8) { const v = st[dst[0]]; if (!v || v.k !== undefined) return null; st[dst[0]] = { ...v, off: v.off + (x.op === "addq" ? 1 : -1) * imm(a[0]) }; continue; }
    if (/^mov(b|l|q|absq)$/.test(x.op) && imm(a[0]) !== null) { st[dst[0]] = { k: imm(a[0]), w: dst[1] }; continue; }
    if (/^xorl$/.test(x.op) && a[0] === a[1]) { st[dst[0]] = { k: 0 }; continue; }
    if (/^mov(l|q)$/.test(x.op) && reg(a[0])) { const v = st[reg(a[0])[0]]; if (!v || (x.op === "movl" && (v.off || v.sym))) return null; st[dst[0]] = { ...v }; continue; }
    // A load through an argument or a global's address: movq 0x40(%rcx), %rcx. (Nothing before the jump writes memory, so the order is free.)
    const m0 = /^mov(l|q|zbl)$/.exec(x.op) && /^(-?0x[0-9a-f]+|-?\d+)?\(%(\w+)\)$/i.exec(a[0]);
    if (m0 && m0[2] !== "rip") { const r = REG[m0[2]], v = r && r[1] === 8 && st[r[0]]; if (!v || v.k !== undefined) return null; st[dst[0]] = { load: { ...v, off: v.off + Number(m0[1] || 0) }, w: x.op === "movq" ? 8 : x.op === "movl" ? 4 : 1, off: 0 }; continue; }
    const mem = /^(-?0x[0-9a-f]+|-?\d+)?\(%(\w+)\)$/i.exec(a[0]);
    if (x.op === "leaq" && mem && mem[2] !== "rip") { const r = REG[mem[2]], v = r && r[1] === 8 && st[r[0]]; if (!v || (v.k !== undefined)) return null; st[dst[0]] = { ...v, off: v.off + Number(mem[1] || 0) }; continue; }
    if (x.op === "leaq" && mem && mem[2] === "rip" && x.rel && !/^\./.test(x.rel)) { st[dst[0]] = { sym: x.rel, off: 0 }; continue; }
    if (x.op === "movq" && mem && mem[2] === "rip" && /^\.refptr\./.test(x.rel || "")) { st[dst[0]] = { sym: x.rel.replace(/^\.refptr\./, ""), off: 0 }; continue; }
    return null;
  }
  return st;
}
// What a C++ callback in between does with a bool declared as a byte, or the other way round (0 or 1 in both).
const convert = (e, from, to) => from === to ? e : /i8$/.test(from) && to === "zeroext i1" ? `${e} != 0` : from === "zeroext i1" && /i8$/.test(to) ? `${e} as ${RUST_TYPE[to]}`
  : from === "ptr" && to === "i32" ? `${e} as usize as i32` : null;   // play_move((int)m, ..): the image and its heap are below 2 GB
const RUST_TYPE = { "zeroext i8": "u8", "signext i8": "i8", "zeroext i16": "u16", "signext i16": "i16", ptr: "*mut u8", "zeroext i1": "bool", i8: "u8", i16: "i16", i32: "i32", i64: "i64", float: "f32", double: "f64" };
// The Rust function that does what `body` does, from the declaration's and the target's lowered signatures; { rust } or { why }.
function generate(sym, body, target, decl, def, origin) {
  const st = adjusted(body); if (!st) return { why: "an instruction the tool does not translate" };
  if (![decl.ret, ...decl.params].every((p) => p.type === "void" || RUST_TYPE[p.type]) || ![def.ret, ...def.params].every((p) => p.type === "void" || RUST_TYPE[p.type])) return { why: "a type that is not one register" };
  if (def.ret.type !== "void" && decl.ret.type !== "void" && convert("", def.ret.type, decl.ret.type) === null) return { why: `abi: result ${decl.ret.type} against ${def.ret.type}` };
  if (decl.ret.type !== "void" && def.ret.type === "void") return { why: "abi: the caller reads a result the target does not give" };
  const uses = new Set(), notes = [], out = [], syms = new Set();
  for (let i = 0; i < def.params.length; i++) {
    const want = def.params[i].type, fl = /^(float|double)$/.test(want);
    if (i >= 4 || fl) { if (!decl.params[i]) return { why: `abi: the target's argument ${i + 1} is never set` }; const c = convert(`a${i}`, decl.params[i].type, want); if (c === null) return { why: `abi: argument ${i + 1}: ${decl.params[i].type} against ${want}` }; uses.add(i); out.push(c); continue; }
    const v = st[INT[i]];
    if (!v) return { why: `argument ${i + 1} is never set` };
    if (v.load) {
      const w = { "zeroext i1": 1, i8: 1, "zeroext i8": 1, "signext i8": 1, i32: 4, i64: 8, ptr: 8 }[want]; if (w !== v.w || (v.off && want !== "ptr")) return { why: `argument ${i + 1}: a ${v.w}-byte load for ${want}` };
      const e = address(v.load, decl, uses, syms); if (!e) return { why: "a load through something else than a pointer" };
      out.push(want === "zeroext i1" ? `(${e.rust}).read() != 0` : `(${e.rust}).cast::<${LOAD[want]}>().read()${v.off ? `.wrapping_offset(${hex(v.off)})` : ""}`); notes.push(`argument ${i + 1} = *(${e.note})${v.off ? " + " + hex(v.off) : ""}`); continue;
    }
    if (v.sym) { if (want !== "ptr") return { why: `argument ${i + 1}: an address for ${want}` }; syms.add(v.sym); out.push(v.off ? `(&raw mut ${v.sym}).wrapping_offset(${hex(v.off)})` : `&raw mut ${v.sym}`); notes.push(`argument ${i + 1} = &${v.sym}${v.off ? " + " + hex(v.off) : ""}`); continue; }
    if (v.k !== undefined) { if (v.w && v.w < 4 && !/i1$|i8$/.test(want)) return { why: `a byte constant for ${want}` }; if (want === "ptr") { if (v.k) return { why: "a constant address" }; out.push("core::ptr::null_mut()"); } else if (want === "zeroext i1") { if (v.k !== 0 && v.k !== 1) return { why: "a constant that is no bool" }; out.push(v.k ? "true" : "false"); } else out.push(String(want === "i32" ? v.k | 0 : want === "signext i8" ? v.k << 24 >> 24 : /i8$/.test(want) ? v.k & 255 : v.k)); notes.push(`argument ${i + 1} = ${v.k}`); continue; }
    const from = decl.params[v.arg]; if (!from) return { why: `abi: the target's argument ${i + 1} is never set` };
    if (v.off) { if (from.type !== "ptr" || want !== "ptr") return { why: `arithmetic on ${from.type}` }; out.push(`a${v.arg}.wrapping_offset(${hex(v.off)})`); notes.push(`argument ${i + 1} = argument ${v.arg + 1} + ${hex(v.off)}`); }
    else { const c = convert(`a${v.arg}`, from.type, want); if (c === null) return { why: `abi: argument ${i + 1}: ${from.type} against ${want}` }; if (c !== `a${v.arg}`) notes.push(`argument ${i + 1}: ${from.type} to ${want}`); out.push(c); if (v.arg !== i) notes.push(`argument ${i + 1} = argument ${v.arg + 1}`); }
    uses.add(v.arg);
  }
  if ([...syms].some((s) => !/^\w+$/.test(s) || /^_ZL/.test(s))) return { why: `a file-local object (${[...syms].join(", ")})` };
  const ps = (s, named) => s.params.map((p, i) => `${named && !uses.has(i) ? "_" : ""}a${i}: ${RUST_TYPE[p.type]}`).join(", "), ret = (s) => s.ret.type === "void" ? "" : ` -> ${RUST_TYPE[s.ret.type]}`;
  const ext = [...[...syms].map((s) => `static mut ${s}: u8;`), `fn ${target}(${ps(def)})${ret(def)};`].join(" ");
  return { note: notes.join("; "), rust: [`/// ${origin} ${notes.join("; ") || "the result is dropped"}.`, "#[no_mangle]", `pub unsafe extern "C" fn ${sym}(${ps(decl, true)})${ret(decl)} {`, `    extern "C" { ${ext} }`, `    ${decl.ret.type === "void" ? `${target}(${out.join(", ")})${def.ret.type !== "void" ? ";" : ""}` : convert(`${target}(${out.join(", ")})`, def.ret.type, decl.ret.type)}`, "}"] };
}
// The address a load reads: an argument or a global plus an offset, or a pointer loaded the same way.
function address(v, decl, uses, syms) {
  const add = (e) => v.off ? `${e}.wrapping_offset(${hex(v.off)})` : e;
  if (v.sym) { syms.add(v.sym); return { rust: add(`(&raw mut ${v.sym})`), note: `&${v.sym}${v.off ? " + " + hex(v.off) : ""}` }; }
  if (v.load) { if (v.w !== 8) return null; const e = address(v.load, decl, uses, syms); return e && { rust: add(`(${e.rust}).cast::<*mut u8>().read()`), note: `*(${e.note})${v.off ? " + " + hex(v.off) : ""}` }; }
  if (v.arg === undefined || !decl.params[v.arg] || decl.params[v.arg].type !== "ptr") return null;
  uses.add(v.arg); return { rust: add(`a${v.arg}`), note: `argument ${v.arg + 1}${v.off ? " + " + hex(v.off) : ""}` };
}
// field: a function without calls, branches and stores, as one Rust expression; { rust } or { why }. Registers are 64-bit integers here.
function leaf(sym, body, decl, origin) {
  if (!body.length || !/^retq?$/.test(body.at(-1).op) || body.length > 14) return { why: "not a short leaf" };
  if (![decl.ret, ...decl.params].every((p) => p.type === "void" || RUST_TYPE[p.type]) || decl.ret.type === "void") return { why: "types" };
  const st = {}, uses = new Set(), syms = new Set(), par = (e) => /^[\w.]+$|^\([^()]*\)$/.test(e) ? e : `(${e})`;
  INT.forEach((r, i) => { const p = decl.params[i]; if (p && !/float|double/.test(p.type)) st[r] = { e: p.type === "ptr" ? `a${i} as i64` : `a${i} as u32 as i64`, i, p: p.type }; });
  const get = (s) => { const r = REG[s.replace("%", "")], v = r && st[r[0]]; if (!v) return null; if (v.i !== undefined) uses.add(v.i); return v.e; };
  const addr = (x, s) => { const m = /^(-?0x[0-9a-f]+|-?\d+)?\((%\w+)?(?:,(%\w+)(?:,(\d))?)?\)$/i.exec(s); if (!m) return null;
    if (m[2] === "%rip") { if (!x.rel || Number(m[1] || 0)) return null; if (!/^\w+$/.test(x.rel) || /^_ZL/.test(x.rel)) return null; syms.add(x.rel); return `&raw const ${x.rel} as i64`; }
    const parts = []; if (m[2]) { const b = get(m[2]); if (!b) return null; parts.push(par(b)); } if (m[3]) { const i = get(m[3]); if (!i) return null; parts.push(m[4] && m[4] !== "1" ? `${par(i)} * ${m[4]}` : par(i)); }
    if (Number(m[1] || 0)) parts.push(hex(Number(m[1]))); return parts.join(" + ").replace(/\+ -/g, "- "); };
  const load = (ty, a) => `((${a}) as *const ${ty}).read()`; let xmm = null;
  for (const x of body.slice(0, -1)) {
    const a = splitTop(x.args), src = a[0], d = a.length > 1 && REG[a[1].replace("%", "")], mem = /\(/.test(src);
    const refptr = /^\.refptr\./.test(x.rel || "") && x.op === "movq" ? x.rel.replace(/^\.refptr\./, "") : null;
    if (x.op === "movss" && mem && a[1] === "%xmm0") { const e = addr(x, src); if (!e) return { why: "address" }; xmm = load("f32", e); continue; }
    if (!d) return { why: x.op };
    const set = (e) => { st[d[0]] = { e }; };
    if (refptr) { if (!/^\w+$/.test(refptr) || /^_ZL/.test(refptr)) return { why: "a file-local object" }; syms.add(refptr); set(`&raw const ${refptr} as i64`); continue; }
    if (x.op === "leaq" && mem) { const e = addr(x, src); if (!e) return { why: "address" }; set(e); continue; }
    const LD = { movq: ["i64", ""], movl: ["u32", " as i64"], movslq: ["i32", " as i64"], movzbl: ["u8", " as i64"], movzwl: ["u16", " as i64"], movsbl: ["i8", " as i32 as u32 as i64"], movswl: ["i16", " as i32 as u32 as i64"], movb: ["u8", " as i64"] }[x.op];
    if (LD && mem) { const e = addr(x, src); if (!e) return { why: "address" }; set(load(LD[0], e) + LD[1]); continue; }
    if (LD && REG[src.replace("%", "")]) { const e = get(src); if (!e) return { why: "register" }; set(x.op === "movq" ? e : `${par(e)} as ${LD[0]}${LD[1]}`); continue; }
    if (/^xorl$/.test(x.op) && src === a[1]) { set("0"); continue; }
    if (/^mov(l|b)$/.test(x.op) && imm(src) !== null) { set(String(imm(src))); continue; }
    if (x.op === "shlq" && imm(src) !== null || (x.op === "addq" && a[1] === src)) { const e = get(a[1]); if (!e) return { why: "register" }; set(x.op === "shlq" ? `${par(e)} << ${imm(src)}` : `${par(e)} * 2`); continue; }
    if (x.op === "addq") { const e = get(a[1]), s = imm(src) !== null ? hex(imm(src)) : mem ? (() => { const q = addr(x, src); return q && load("i64", q); })() : get(src); if (!e || !s) return { why: "address" }; set(`${par(e)} + ${par(s)}`); continue; }
    if (x.op === "imulq" && a.length === 3 && imm(src) !== null) { const e = get(a[1]), r = REG[a[2].replace("%", "")]; if (!e || !r) return { why: "register" }; st[r[0]] = { e: `${par(e)} * ${hex(imm(src))}` }; continue; }
    return { why: x.op };
  }
  const rt = decl.ret.type, r = /float/.test(rt) ? xmm : rt === "double" ? null : st.rax && st.rax.e; if (!r) return { why: "no result" };
  if ([...syms].some((s) => /^rs?_ZL/.test(s))) return { why: "a file-local object" };
  const val = rt === "float" ? r : rt === "zeroext i1" ? `${par(r)} as u8 != 0` : rt === "ptr" ? `${par(r)} as *mut u8` : rt === "i64" ? r : `${par(r)} as ${RUST_TYPE[rt]}`;
  const ps = decl.params.map((p, i) => `${uses.has(i) ? "" : "_"}a${i}: ${RUST_TYPE[p.type]}`).join(", ");
  return { rust: [`/// ${origin}`, "#[no_mangle]", `pub unsafe extern "C" fn ${sym}(${ps}) -> ${RUST_TYPE[rt]} {`, ...(syms.size ? [`    extern "C" { ${[...syms].map((s) => `static mut ${s}: u8;`).join(" ")} }`] : []), `    ${val}`, "}"] };
}
const hex = (n) => (n < 0 ? "-" : "") + "0x" + Math.abs(n).toString(16);

// ---- The C++ side: the lines of a definition ------------------------------------------------------------------------------------------
const cppCache = new Map();
const cppFile = (p) => { if (!cppCache.has(p)) { const t = readFileSync(p, "latin1"), b = blank(t, false); cppCache.set(p, { t, L: t.split(/\r?\n/), B: b.split(/\r?\n/) }); } return cppCache.get(p); };
// First and last line (0-based) of the definition whose name stands on line `n` (1-based), or null.
function extent(p, n) {
  const { B, L } = cppFile(p); let a = n - 1; if (!B[a]) return null;
  while (a > 0 && !/^\s*$/.test(B[a - 1]) && !/[;{}]\s*$/.test(B[a - 1]) && !/^\s*#/.test(B[a - 1]) && !/\\\s*$/.test(L[a - 1]) && /^[\w*&:<>, "]+$/.test(B[a - 1].trim())) a--;
  if (/^\s*#/.test(B[a])) return null;
  let d = 0, seen = false, par = 0, pp = 0;
  for (let i = a; i < Math.min(B.length, a + 200); i++) {
    if (/^\s*#/.test(B[i])) { if (/^\s*#\s*if/.test(B[i])) pp++; else if (/^\s*#\s*endif/.test(B[i]) && --pp < 0) return null; continue; }   // each branch closes its own braces, or the count never ends at 0
    for (const c of B[i]) { if (c === "(") par++; else if (c === ")") par--; else if (c === "{") { d++; seen = true; } else if (c === "}") { d--; if (d < 0) return null; } }
    if (seen && d === 0) return !pp && /\}\s*;?\s*$/.test(B[i]) ? [a, i] : null;
    if (!seen && par === 0 && /\)\s*;?\s*$/.test(B[i]) && i >= n - 1 && !/^\s*\{/.test(B[i + 1] || "")) return [a, i];   // a macro that writes the function
  }
  return null;
}

// ---- --plan ---------------------------------------------------------------------------------------------------------------------------------
const COLS = ["kind", "caller", "symbol", "target", "calls", "class", "ins", "rust", "cpp", "chain", "note", "generated"];
const readGlue = (f) => new Map(readFileSync(f, "latin1").split("\n").filter(Boolean).map((l) => l.split("\t")).map((r) => [r[3], { unit: r[0], klass: r[1], ins: Number(r[2]) }]));
const glueModule = (obj) => { const s = basename(obj || "").replace(/\.obj$/, "").replace(/^modern_/, "").replace(/^rust_/, ""); return GLUE_MODULE[s] || s; };
// The callbacks that src/rewire/*.rs already defines: symbol -> its file and its lines from #[no_mangle] to the closing brace.
function rewired() {
  const out = new Map(), dir = join(rustSrc, "rewire"); if (!existsSync(dir)) return out;
  for (const f of readdirSync(dir).filter((x) => x.endsWith(".rs"))) {
    const L = readFileSync(join(dir, f), "utf8").replace(/\r\n/g, "\n").split("\n");
    for (let i = 0; i < L.length; i++) { const m = /^pub unsafe extern "C" fn (\w+)\(/.exec(L[i]); if (!m) continue; let e = i; while (e < L.length && L[e] !== "}") e++; out.set(m[1], { file: f, text: L.slice(i, e + 1).join("\n") }); }
  }
  return out;
}
function plan(build, ir, against, glue) {
  const inRust = rewired();
  const decls = declarations(), rows = [], bySym = new Map();
  for (const d of decls) (bySym.get(d.sym) || bySym.set(d.sym, []).get(d.sym)).push(d);
  for (const d of decls) {
    const obj = build.defIn.get(d.sym); if (!obj || !build.rustUses.has(d.sym)) continue;   // C runtime, Windows, or not called
    const isGlue = /^modern_rust_/.test(basename(obj)), g = glue && glue.get(d.sym), calls = (ir.calls.get(d.sym) || []).length, taken = ir.taken.has(d.sym);
    const f = build.follow(d.sym), r = { d, caller: d.file.modules.join("+"), symbol: d.sym, calls, klass: g ? g.klass : glue ? "-" : "", ins: (build.body(d.sym) || []).length, obj, isGlue, chain: f.chain, note: "", target: "" };
    const decl = ir.declares.get(d.sym);
    if (d.bound) { r.kind = "done"; r.target = d.bound; rows.push(r); continue; }
    if (!decl && !ir.defines.has(d.sym)) { r.kind = "unused"; r.note = "declared in a configuration this crate build leaves out"; rows.push(r); continue; }
    const body = f.body, last = body && body[body.length - 1], hook = body && hookOf(body, f.at), setTarget = (t, chain) => { r.target = t; r.chain = chain; };
    if (f.target) { setTarget(f.target, f.chain); r.kind = d.sym.startsWith("_Z") || !isGlue || !d.file.modules.includes(glueModule(obj)) ? "name" : "jmp"; }
    else if (hook) { r.kind = "hook"; r.note = `${f.at} refers to ${hook}`; }
    else if (body && f.hop > 0 && !(last.op === "jmp" && last.rel)) { r.kind = "work"; r.note = `${f.at}: ${body.length} instructions (${basename(build.defIn.get(f.at) || "").replace(".obj", "")})`; }
    else if (body && last.op === "jmp" && last.rel && body.length <= 8 && !body.slice(0, -1).some((x) => /^(j|call|ret)/.test(x.op))) {
      const g2 = build.rustDef.has(last.rel) ? { target: last.rel, chain: [last.rel] } : build.follow(last.rel);
      if (!g2.target) { const h = g2.body && hookOf(g2.body, g2.at); r.kind = h ? "hook" : "work"; r.note = h ? `${g2.at} refers to ${h}` : `adjusts, then ${g2.at || last.rel}: ${g2.why}`; }
      else { setTarget(g2.target, [...f.chain, ...g2.chain]); r.kind = "adjust"; r.adj = body; }
    } else { r.kind = "work"; r.note = f.why && f.why !== "stops" ? f.why : `own work, ${body ? body.length : 0} instructions`; }
    if (r.target) {
      const def = ir.defines.get(r.target), users = build.cppUsers(d.sym);
      if (!def) { r.kind = "work"; r.note = `${r.target}: no definition in the IR`; }
      else if (r.kind === "adjust") {
        const G = generate(d.sym, r.adj, r.target, decl, def, "");
        if (f.hop > 0) { r.note = `${f.at} (not the callback) adjusts`; r.kind = "work"; }
        else if (G.why) { r.kind = /^abi/.test(G.why) ? "abi" : "work"; r.note = `adjusts, then ${r.target}: ${G.why}`; }
        else { r.gen = { decl, def }; r.note = G.note; if (users.length) r.note += `; C++ also calls it (${users.slice(0, 3).join(", ")}): it then calls the Rust body`; }
      } else {
        const bad = abiDiff(decl, def), ref = refNote(decl, def);
        if (taken && !calls) { r.kind = "table"; r.note = "its address is taken"; }
        else if (bad) { r.kind = "abi"; r.note = bad; if (f.hop === undefined && r.isGlue && !d.sym.startsWith("_Z") && !taken) { const jump = build.body(d.sym), G = generate(d.sym, jump, r.target, decl, def, ""); if (G.rust && !users.length) { r.adj = jump; r.gen = { decl, def }; r.note += " (a converting Rust function is proposed)"; } } }
        else if (taken) { r.note = `its address is taken${calls ? ` (and ${calls} calls)` : ""}`; r.kind = "work"; }
        else if (r.kind === "jmp" && users.length) { r.kind = "cpp-also"; r.note = users.slice(0, 4).join(", "); }
        if (!bad && ref) r.note += (r.note ? "; " : "") + ref;
      }
      if (against && ["jmp", "name", "adjust", "cpp-also", "table"].includes(r.kind) && against.defIn.has(d.sym)) {
        const start = r.kind === "adjust" ? (against.body(d.sym) || []).at(-1)?.rel : d.sym;
        const a = !start ? {} : against.rustDef.has(start) ? { target: start } : against.follow(start);
        if (a.target !== r.target) { r.note = `differs in the retired build: ${a.target || a.why || "no single jump"}`; r.kind = "hook"; }
      }
    }
    if (r.kind === "work" && body && f.hop === 0 && decl && !taken) { const G = leaf(d.sym, body, decl, ""); if (G.rust) { r.kind = "field"; r.leaf = body; r.note = r.note.replace(/^own work, /, "reads only, "); } }
    const at = build.declLine(d.sym);
    if (at && ["jmp", "adjust", "cpp-also", "field", "work", "hook", "abi"].includes(r.kind)) {
      const p = resolve(at.file), inRepo = p.startsWith(repo) && existsSync(p), e = inRepo && extent(p, at.line);
      r.cppAt = inRepo ? { p, e, line: at.line } : null; r.cpp = inRepo ? (e ? `${rel(p)}:${e[0] + 1}-${e[1] + 1}` : `${rel(p)}:${at.line}?`) : "";
      // Everything else the same lines define (a macro) must go with it.
      if (e && ["jmp", "adjust", "field", "abi"].includes(r.kind)) r.with = [...build.lines.get(obj)].filter(([n, x]) => n !== d.sym && resolve(x.file) === p && x.line - 1 >= e[0] && x.line - 1 <= e[1]).map(([n]) => n);
      if (r.kind === "abi" && r.gen) r.gen = e ? generate(d.sym, r.adj, r.target, r.gen.decl, r.gen.def, `\`${cppFile(p).L.slice(e[0], e[1] + 1).join(" ").replace(/\s+/g, " ").trim().slice(0, 200)}\`:`).rust : null;
      if (r.kind === "adjust") { if (!e) { r.kind = "work"; r.note = `by hand (the C++ definition's lines): ${r.note}`; } else { const src = cppFile(p).L.slice(e[0], e[1] + 1).join(" ").replace(/\s+/g, " ").trim(); r.gen = generate(d.sym, r.adj, r.target, r.gen.decl, r.gen.def, `\`${src.slice(0, 200)}\`:`).rust; } }
      if (r.kind === "field") { if (!e) { r.kind = "work"; r.note = `by hand (the C++ definition's lines): ${r.note}`; } else r.gen = leaf(d.sym, r.leaf, decl, `\`${cppFile(p).L.slice(e[0], e[1] + 1).join(" ").replace(/\s+/g, " ").trim().slice(0, 240)}\``).rust; }
      if (r.kind === "jmp" && !e) r.note += (r.note ? "; " : "") + "the C++ definition's lines not found: it stays";
      if (r.with && r.with.length) r.note += (r.note ? "; " : "") + `its lines also define ${r.with.slice(0, 3).join(", ")}`;
    } else if (r.kind === "adjust" || r.kind === "field") { r.kind = "work"; r.note = `by hand (no C++ line): ${r.note}`; }
    const others = [...new Set(bySym.get(d.sym).filter((x) => x !== d).map((x) => x.file.modules.join("+") + (x.bound ? " (done)" : "")))].filter((x) => x !== r.caller);
    if (others.length) r.note += (r.note ? "; " : "") + `also declared by ${others.join(", ")}`;
    const w = inRust.get(d.sym); if (w) { r.was = r.kind; r.wrote = Array.isArray(r.gen) ? r.gen.join("\n").split("\n") : null; r.kind = "done"; r.note = `${r.was}, in rewire/${w.file}`; r.gen = null; }
    rows.push(r);
  }
  return rows;
}
const cell = (s) => String(s ?? "").replace(/[\t\r\n]+/g, " ");
const toTsv = (r) => [r.kind, r.caller, r.symbol, r.target, r.calls, r.klass, r.ins, `${rel(r.d.file.p)}:${r.d.line}`, r.cpp || (r.obj ? basename(r.obj) : ""), r.chain.join(" > "), r.note, r.gen && Array.isArray(r.gen) ? r.gen.join("\\n") : ""].map(cell).join("\t");

// ---- --apply --------------------------------------------------------------------------------------------------------------------------------
function apply(tsv, kinds) {
  const rows = readFileSync(tsv, "utf8").split(/\r?\n/).filter((l) => l && !l.startsWith("kind\t")).map((l) => Object.fromEntries(l.split("\t").map((v, i) => [COLS[i], v]))).filter((r) => kinds.includes(r.kind) && (r.kind !== "abi" || r.generated));
  const decls = declarations(), edits = new Map(), report = { rust: 0, already: 0, cpp: 0, kept: [], gen: 0, missing: [] };
  const modulesOf = (r) => r.caller.split("+");
  for (const r of rows) for (const m of modulesOf(r)) if (!features.has(m)) die(`no cargo feature retired_${m}: ${r.symbol}`);
  // Rust: jmp, name, cpp-also.
  for (const r of rows.filter((x) => !GEN(x))) {
    const file = join(repo, r.rust.replace(/:\d+$/, "")), hits = decls.filter((d) => d.sym === r.symbol && resolve(d.file.p) === resolve(file) && d.file.modules.join("+") === r.caller);
    if (!hits.length) { report.missing.push(r.symbol); continue; }
    for (const d of hits) {
      if (d.bound) { if (d.bound !== r.target) die(`${r.symbol} is already bound to ${d.bound}, the plan says ${r.target}`); report.already++; continue; }
      const c = rustCond(modulesOf(r)), e = edits.get(d.file.p) || edits.set(d.file.p, []).get(d.file.p); let head = d.file.text.slice(d.at, d.fnAt);
      if (d.own) head = head.replace(/#\s*\[\s*link_name\s*=\s*"([^"]+)"\s*\]/, (_, n) => `#[cfg_attr(not(${c}), link_name = "${n}")]`);
      if (d.own && !head.includes("not(")) { report.missing.push(r.symbol + " (its link_name attribute)"); continue; }
      e.push([d.at, d.fnAt, head + `#[cfg_attr(${c}, link_name = "${r.target}")] `]); d.bound = r.target; report.rust++;
    }
  }
  for (const [p, e] of edits) { let t = readFileSync(p, "latin1"); for (const [a, b, s] of e.sort((x, y) => y[0] - x[0])) t = t.slice(0, a) + s + t.slice(b); writeFileSync(p, t, "latin1"); }
  // C++: jmp and adjust, by file; a definition goes only when every declaration of it (any module) is rewired, and everything on its lines too.
  const goes = new Map();   // symbol -> modules whose retirement removes it
  for (const r of rows) { if (GEN(r)) goes.set(r.symbol, [genModule(r)]); else if (r.kind === "jmp") { const all = decls.filter((d) => d.sym === r.symbol); if (all.every((d) => d.bound)) goes.set(r.symbol, [...new Set(all.flatMap((d) => d.file.modules))].sort()); else report.kept.push(`${r.symbol} (also declared by ${all.filter((d) => !d.bound).map((d) => d.file.stem).join(", ")})`); } }
  const byFile = new Map();
  for (const r of rows) {
    if (!goes.has(r.symbol) || r.kind === "name") continue;
    const m = /^(.*):(\d+)-(\d+)$/.exec(r.cpp); if (!m) { report.kept.push(`${r.symbol} (${r.cpp || "no line"})`); if (GEN(r)) goes.delete(r.symbol); continue; }
    const wm = /its lines also define ([^;]+)/.exec(r.note); if (wm && !wm[1].split(", ").every((s) => goes.has(s.trim()))) { report.kept.push(`${r.symbol} (its lines also define ${wm[1]})`); if (GEN(r)) goes.delete(r.symbol); continue; }
    (byFile.get(m[1]) || byFile.set(m[1], []).get(m[1])).push({ r, a: Number(m[2]) - 1, b: Number(m[3]) - 1, ms: goes.get(r.symbol) });
  }
  for (const [f, list] of byFile) {
    const p = join(repo, f), raw = readFileSync(p, "latin1"), nl = eol(raw), L = raw.split(/\r?\n/), G = new Array(L.length).fill(null);
    // The plan's line numbers move with earlier --apply runs on the same file: each definition is found again by its callback's name.
    for (const x of list) {
      const id = plainName(x.r.symbol), n = x.b - x.a, has = (i) => i >= 0 && i + n < L.length && L.slice(i, i + n + 1).some((l) => new RegExp(`\\b${id}\\b`).test(l));
      let i = -1; for (let d = 0; d < L.length; d++) { if (has(x.a + d) && wholeAt(p, x.a + d, n)) { i = x.a + d; break; } if (d && has(x.a - d) && wholeAt(p, x.a - d, n)) { i = x.a - d; break; } }
      if (i < 0) { report.kept.push(`${x.r.symbol} (its definition moved)`); if (GEN(x.r)) goes.delete(x.r.symbol); continue; }
      if (inGuard(L, i, x.ms)) { report.already++; continue; }
      for (let k = i; k <= i + n; k++) G[k] = cppGuard(x.ms); report.cpp++;
    }
    const out = []; for (let i = 0; i < L.length; i++) { if (G[i] && (i === 0 || G[i - 1] !== G[i])) out.push(G[i]); out.push(L[i]); if (G[i] && G[i + 1] !== G[i]) out.push("#endif"); }
    writeFileSync(p, out.join(nl), "latin1"); cppCache.delete(p);
  }
  // The generated functions: src/rewire/<glue module>.rs and its line in src/rewire.rs.
  for (const r of rows.filter((x) => GEN(x) && goes.has(x.symbol))) {
    const m = genModule(r), p = join(rustSrc, "rewire", m + ".rs"); mkdirSync(dirname(p), { recursive: true });
    if (!existsSync(p)) writeFileSync(p, `//! The callbacks of modern/rust_${m}.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust\n//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with \`retired_${m}\`, under which the C++\n//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the\n//! comment is the C++ line.\n`);
    const t = readFileSync(p, "utf8").replace(/\r\n/g, "\n"); if (t.includes(` fn ${r.symbol}(`)) { report.already++; continue; }
    writeFileSync(p, t + "\n" + r.generated.split("\\n").join("\n") + "\n"); report.gen++;
    const q = join(rustSrc, "rewire.rs"), u = readFileSync(q, "utf8").replace(/\r\n/g, "\n"), line = `#[cfg(feature = "retired_${m}")]\npub mod ${m};\n`; if (!u.includes(line)) writeFileSync(q, u.replace(/\n*$/, "\n") + line);
  }
  console.log(`${basename(tsv)}: ${rows.length} rows (${kinds.join(", ")}): ${report.rust} Rust declarations bound, ${report.gen} Rust functions generated, ${report.cpp} C++ definitions guarded, ${report.already} already done`);
  if (report.kept.length) console.log(`  C++ definitions kept: ${report.kept.length}\n    ${report.kept.join("\n    ")}`);
  if (report.missing.length) console.log(`  NOT FOUND in the sources (the plan is older than they are): ${report.missing.join(", ")}`);
}
const GEN = (r) => ["adjust", "field", "abi"].includes(r.kind);   // the callback becomes a Rust function of the same symbol
const genModule = (r) => { const m = /(?:^|\/)(?:rust_)?(\w+)\.cpp:/.exec(r.cpp); const s = m ? m[1] : ""; const g = GLUE_MODULE[s] || s; if (!features.has(g)) die(`${r.symbol}: no cargo feature retired_${g} (${r.cpp})`); return g; };
const plainName = (s) => { const m = /^_ZN?K?(.*)$/.exec(s); if (!m) return s; let t = m[1], last = s; for (let x; (x = /^(\d+)/.exec(t));) { const n = Number(x[1]); last = t.slice(x[1].length, x[1].length + n); t = t.slice(x[1].length + n); } return last; };
const wholeAt = (p, a, n) => { const { B } = cppFile(p); let d = 0, seen = false; for (let i = a; i <= a + n; i++) { if (B[i] === undefined) return false; if (/^\s*#/.test(B[i])) continue; for (const c of B[i]) if (c === "{") { d++; seen = true; } else if (c === "}") d--; if (d < 0) return false; if (seen && d === 0 && i < a + n) return false; } return d === 0 && !/^\s*#/.test(B[a]); };
function inGuard(L, i, ms) { const st = []; for (let k = 0; k < i; k++) { if (/^\s*#\s*if/.test(L[k])) st.push(L[k]); else if (/^\s*#\s*(else|elif)/.test(L[k])) st[st.length - 1] = "else"; else if (/^\s*#\s*endif/.test(L[k])) st.pop(); } return st.some((s) => /^\s*#\s*(ifndef|if !)/.test(s) && ms.every((m) => new RegExp(`\\b${macroOf(m)}\\b`).test(s))); }

// ---- Main ----------------------------------------------------------------------------------------------------------------------------------
if (args.includes("--make-ir")) { makeIr(resolve(opt("--make-ir")), args.includes("--retired") ? [...readFileSync(join(repo, "src/rust/pathfinding/Cargo.toml"), "utf8").matchAll(/^retired_\w+/gm)].map((m) => m[0]) : (opt("--features") || "").split(",").filter(Boolean)); process.exit(0); }
if (args.includes("--abi-check")) {
  // An IR without the retired features holds nothing of src/rewire/, and the check then passed without checking (found 2026-12-24).
  if (!/^define [^\n]*@rs_effect_mem_cb_init_nodes\(/m.test(readFileSync(opt("--abi-check"), "latin1"))) die("this IR has no body of src/rewire/: make it with --make-ir FILE --retired");
  const ir = readIr(opt("--abi-check")); let n = 0; const bad = [], stubs = new Set();
  // The multiplayer placeholders (mp_stub.rs) declare no arguments and an i64 result by design; a caller that passes arguments or drops the result is right.
  const mp = new Set([...readFileSync(join(repo, "src/rust/pathfinding/src/mp_stub.rs"), "utf8").matchAll(/"(_Z\w+)"/g)].map((m) => m[1]));
  for (const [name, calls] of ir.calls) { const t = ir.defines.get(name); if (!t || t.internal) continue; for (const c of calls) { n++; const d = abiDiff(c, t); if (d && mp.has(name) && !t.params.length && c.ret.type === "void") stubs.add(name); else if (d) bad.push(`${name}: ${d}`); } }
  const uniq = [...new Set(bad)]; console.log(`${n} direct calls of functions the crate defines and exports; ${uniq.length} disagree with the definition; ${stubs.size} multiplayer placeholders called with arguments or for no result (by design)`); for (const b of uniq) console.log("  " + b);
  process.exit(uniq.length ? 1 : 0);
}
if (args.includes("--apply")) { apply(resolve(opt("--apply")), (opt("--kinds") || "jmp,name,adjust").split(",").map((k) => { k = k.trim(); if (!["jmp", "name", "adjust", "cpp-also", "field", "table", "abi"].includes(k)) die(`--kinds: ${k} is never written`); return k; })); process.exit(0); }
if (!pos[0] || !CLANG || !(args.includes("--plan") || args.includes("--verify"))) die("usage: node tools/glue-rewire.mjs BUILDDIR --plan OUT [--glue TSV] [--against RETIREDIR] [--ir FILE] [--modules a,b] | --apply TSV [--kinds ...] | BUILDDIR --verify | --abi-check FILE.ll | --make-ir FILE.ll [--features ...] (needs CLANG_DIR)");
const build = new Build(pos[0]); if (build.retired) die(`${pos[0]} is a --retire build: the chains are read from a --rust build (--against takes the retired one)`);
const irFile = opt("--ir") ? resolve(opt("--ir")) : makeIr(join(repo, "build", "rewire.ll"), []), ir = readIr(irFile);
const only = opt("--modules") && opt("--modules") !== "all" ? new Set(opt("--modules").split(",")) : null, wanted = (c) => !only || c.split("+").some((m) => only.has(m));
if (args.includes("--verify")) {
  let ok = 0, open = 0, wrong = 0;
  for (const d of declarations()) {
    if (!d.bound || !wanted(d.file.modules.join("+"))) continue;
    const f = build.follow(d.sym), decl = ir.declares.get(d.sym), def = ir.defines.get(d.bound), where = `${rel(d.file.p)}:${d.line} ${d.sym}`;
    if (!build.defIn.has(d.sym) || !decl) { open++; console.log(`  not in this build: ${where} -> ${d.bound}`); continue; }
    if (!def) { wrong++; console.log(`  WRONG ${where}: the crate defines no ${d.bound}`); continue; }
    const abi = abiDiff(decl, def); if (abi) { wrong++; console.log(`  WRONG ${where} -> ${d.bound}: ${abi}`); continue; }
    if (f.target === d.bound) ok++; else if (f.target) { wrong++; console.log(`  WRONG ${where}: bound to ${d.bound}, the C++ leads to ${f.target}`); } else { open++; console.log(`  by hand: ${where} -> ${d.bound} (${f.at}: ${f.why})`); }
  }
  const seen = new Set(), inRust = rewired();
  for (const r of plan(build, ir, null, null)) {
    if (!r.was || !wanted(r.caller) || seen.has(r.symbol)) continue; seen.add(r.symbol);
    const w = inRust.get(r.symbol), where = `src/rewire/${w.file} ${r.symbol}`;
    if (!r.wrote) { open++; console.log(`  by hand: ${where} (the plan's kind ${r.was})`); }
    else if (r.wrote.slice(r.wrote.findIndex((l) => l.startsWith("pub unsafe"))).join("\n") === w.text) ok++;
    else { wrong++; console.log(`  WRONG ${where}: not what the machine code says (${r.was} -> ${r.target || "a read"})`); }
  }
  for (const [s, w] of inRust) if (!seen.has(s) && !only) { open++; console.log(`  not a callback of this build: src/rewire/${w.file} ${s}`); }
  console.log(`${ok} rewires as the machine code says, ${open} it cannot decide, ${wrong} wrong`); process.exit(wrong ? 1 : 0);
}
const glue = opt("--glue") ? readGlue(opt("--glue")) : null, against = opt("--against") ? new Build(opt("--against")) : null;
const rows = plan(build, ir, against, glue).filter((r) => wanted(r.caller)), out = resolve(opt("--plan")); mkdirSync(out, { recursive: true });
const KINDS = ["jmp", "name", "adjust", "cpp-also", "field", "table", "abi", "hook", "work", "done", "unused"], per = new Map();
for (const r of rows) (per.get(r.caller) || per.set(r.caller, []).get(r.caller)).push(r);
for (const [m, rs] of per) writeFileSync(join(out, m + ".tsv"), [COLS.join("\t"), ...rs.sort((a, b) => KINDS.indexOf(a.kind) - KINDS.indexOf(b.kind) || (a.symbol < b.symbol ? -1 : 1)).map(toTsv)].join("\n") + "\n");
const S = [], say = (s) => { S.push(s); console.log(s); }, count = (rs, k) => rs.filter((r) => r.kind === k).length;
say(`${rows.length} declarations of ${new Set(rows.map((r) => r.symbol)).size} C++ functions in ${per.size} modules' Rust`);
for (const k of KINDS) { const rs = rows.filter((r) => r.kind === k); say(`  ${k.padEnd(9)}${String(rs.length).padStart(6)} declarations ${String(new Set(rs.map((r) => r.symbol)).size).padStart(6)} functions`); }
if (glue) {
  const D = [...glue].filter(([, g]) => g.klass === "D").map(([s]) => s), kindOf = new Map(); for (const r of rows) { const o = kindOf.get(r.symbol); if (o === undefined || KINDS.indexOf(r.kind) > KINDS.indexOf(o)) kindOf.set(r.symbol, r.kind); }
  const c = {}; const miss = []; for (const s of D) { const k = kindOf.get(s); if (k) c[k] = (c[k] || 0) + 1; else miss.push(s); }
  if (!only) { say(`class D of the census: ${D.length} functions: ${KINDS.filter((k) => c[k]).map((k) => `${k} ${c[k]}`).join(", ")}; without a declaration here ${miss.length}`); writeFileSync(join(out, "class-d-without-row.txt"), miss.join("\n") + "\n"); }
}
const table = [["module", ...KINDS, "work instructions"].join("\t")]; for (const [m, rs] of [...per].sort()) table.push([m, ...KINDS.map((k) => count(rs, k)), rs.filter((r) => r.kind === "work" || r.kind === "abi").reduce((s, r) => s + r.ins, 0)].join("\t"));
writeFileSync(join(out, "sizing.tsv"), table.join("\n") + "\n"); writeFileSync(join(out, "summary.txt"), S.join("\n") + "\n");
console.log(`-> ${out}`);
