// What is still C++ in the Rust game, function by function (round 11, 2026-12-19; src/rust/notes/cpp-left.md).
// Reads the object files of a 64-bit --rust link build (and the Rust library it linked) and builds the program's call
// graph: code from llvm-objdump -d -r, inlined copies from the debug information (llvm-symbolizer), data (tables, vtables, .refptr) and the Rust from the COFF relocations. It starts
// at WinMain and the static initialisers and follows every reference, so a function pointer in a live table counts.
// Every C++ function of a game/ or vsdk/ unit then gets one automatic answer:
//   reference    cpp_* copy (or a class or prefix ending in _cpp), or a body whose hook always goes to the Rust (combat.cpp's RC_HOOK): never runs
//   ported       nothing live refers to it, but it is live in the plain build (--plain): the Rust replaced its callers
//   unreachable  nothing live refers to it, in the plain build neither: dead code of the original. (Limit: a body of
//                7 instructions or fewer may be here although a folded inline copy runs: 10 of 1,861 in the check)
//   live         reachable; "via" says when only multiplayer / editor / Direct3D, Glide / harness units lead to it
// A live function may still never run (its caller's condition): that is for the notes, and --profile adds the counts.
//
// usage: node tools/cpp-census.mjs [BUILDDIR] [--plain PLAIN.tsv] [--skip UNITS] [--list FILE.tsv] [--profile MERGED.profdata] [--answers NOTES.md] [--unit NAME] [--rest]
//   BUILDDIR: default build/link-exp-clang-x64-rust (a finished build: obj/*.obj, objs.rsp). Needs CLANG_DIR.
//   --plain: the --list of a build without Rust (plain or settled): makes "ported" a proof. Without it "ported" is a name match.
//   --list: one line per function: unit, name, instructions, kind, answer, via, count, callers (tab separated).
//   --skip: a regular expression of units to leave out of the ledger's totals and of --answers (a round's own units).
//   --answers: the notes' list (rows "| unit | `name` | n | answer | reason |"): functions without a row, rows whose answer
//              changed, rows whose function is gone.
//   --unit: prints that unit's functions.
//   --rest: also the data objects and vtables C++ still defines, and the modules' glue sorted by what it does.
//   --host-names FILE (round 14 stage 2, 2026-12-22): one line per live C++ function outside game/ and vsdk/ (the host, the
//              harness, the shims, the features, libjpeg, the glue): group, unit, name, instructions, "to port" or "behind a switch".
//   --glue FILE (with --rest; round 15 step 0, 2026-12-23): one line per live glue function: unit, class, instructions, symbol, name,
//              its Rust callers, what it refers to (each "symbol@unit", rust units as "rust"), tab separated; the rewiring tool's input.
import { readFileSync, writeFileSync, readdirSync, existsSync } from "node:fs";
import { execFileSync, spawn } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const valued = ["--skip", "--plain", "--list", "--profile", "--answers", "--unit", "--host-names", "--glue"];
const dir = resolve(args.find((a, i) => !a.startsWith("--") && !valued.includes(args[i - 1])) || join(repo, "build", "link-exp-clang-x64-rust"));
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(dir, "objs.rsp"))) { console.error("set CLANG_DIR, and name a finished --rust build folder (objs.rsp)"); process.exit(2); }
const tool = (exe, a, input) => execFileSync(join(CLANG, exe + ".exe"), a, { encoding: "latin1", maxBuffer: 1 << 30, input });

// The disassembly and the inline chains of every C++ object, three tools at a time.
const run = (exe, a, input) => new Promise((ok, bad) => { const c = spawn(join(CLANG, exe + ".exe"), a, { stdio: ["pipe", "pipe", "ignore"] }), o = [];
  c.stdout.on("data", (d) => o.push(d)); c.on("error", bad); c.stdin.on("error", () => {}); c.on("close", () => ok(Buffer.concat(o).toString("latin1"))); c.stdin.end(input || ""); });
const asm = new Map(), chains = new Map();
async function readTools(p) {
  const text = await run("llvm-objdump", ["-d", "-r", "--no-show-raw-insn", p]); asm.set(p, text);
  // Only the object's main .text: the COMDAT sections all start at address 0 and cannot be told apart by address.
  const main = text.split(/^Disassembly of section /m).find((s) => s.startsWith(".text:")); if (!main) return;
  const addrs = [...main.matchAll(/^\s+([0-9a-f]+):\s+[a-z]/gm)].map((m) => m[1]);
  const out = (await run("llvm-symbolizer", ["--obj=" + p, "--inlines", "--no-demangle", "--output-style=LLVM"], addrs.map((a) => "0x" + a).join("\n") + "\n")).split(/\r?\n\r?\n/);
  const got = new Map(); addrs.forEach((a, i) => { const l = (out[i] || "").trim().split(/\r?\n/); for (let k = 0; k + 2 < l.length; k += 2) got.set(a + " " + l[k], [parseInt(a, 16), l[k]]); });
  chains.set(p, [...got.values()]);
}

// ---- The graph -------------------------------------------------------------------------------------------------------
// A node is a symbol's range in one section of one object. refs: names (global) or node ids (file-local).
const nodes = [], globals = new Map(), roots = [];
const str = (b, o, n) => { let e = o; while (e < o + n && b[e]) e++; return b.toString("latin1", o, e); };
function readCoff(b, unit, rust) {
  let nsec = b.readUInt16LE(2), symp = b.readUInt32LE(8), nsym = b.readUInt32LE(12), hdr = 20 + b.readUInt16LE(16), big = false;
  if (b.readUInt16LE(0) === 0 && b.readUInt16LE(2) === 0xffff) { big = true; nsec = b.readUInt32LE(44); symp = b.readUInt32LE(48); nsym = b.readUInt32LE(52); hdr = 56; }
  const ss = big ? 20 : 18, strs = symp + nsym * ss;
  const secs = [null];
  for (let i = 0; i < nsec; i++) {
    const o = hdr + i * 40; let name = str(b, o, 8);
    if (name[0] === "/") name = str(b, strs + Number(name.slice(1)), 4096);
    let nrel = b.readUInt16LE(o + 32), rel = b.readUInt32LE(o + 24); const ch = b.readUInt32LE(o + 36);
    if ((ch & 0x01000000) && nrel === 0xffff) { nrel = b.readUInt32LE(rel) - 1; rel += 10; }
    secs.push({ name, raw: b.readUInt32LE(o + 20), size: b.readUInt32LE(o + 16), nrel, rel, code: !!(ch & 0x20), syms: [] });
  }
  const syms = new Array(nsym);
  for (let i = 0; i < nsym; i++) {
    const o = symp + i * ss, name = b.readUInt32LE(o) ? str(b, o, 8) : str(b, strs + b.readUInt32LE(o + 4), 1 << 16);
    const val = b.readUInt32LE(o + 8), sec = big ? b.readInt32LE(o + 12) : b.readInt16LE(o + 12), cls = b[o + ss - 2], aux = b[o + ss - 1];
    const s = (syms[i] = { name, val, sec, cls, section: cls === 3 && val === 0 && aux > 0 && sec > 0 && name === secs[sec].name, weak: cls === 105 && aux ? b.readUInt32LE(o + ss) : -1 });
    if (sec > 0 && !s.section && (cls === 2 || cls === 3) && !/^\.L|^@/.test(name)) secs[sec].syms.push(s);
    i += aux;
  }
  const mine = [];
  for (const sc of secs) {
    if (!sc || /^\.(debug|xdata|pdata|llvm|drectve|comment)/.test(sc.name)) continue;
    sc.syms.sort((x, y) => x.val - y.val);
    sc.nodes = [];
    if (!sc.syms.length || sc.syms[0].val > 0) sc.nodes.push({ name: `${unit}:${sc.name}`, at: 0, local: true, blob: /^\.rdata/.test(sc.name) });
    for (const s of sc.syms) sc.nodes.push({ name: s.name, at: s.val, local: s.cls === 3 });
    for (const n of sc.nodes) {
      { const k = sc.nodes.indexOf(n); let e = sc.size; for (let z = k + 1; z < sc.nodes.length; z++) if (sc.nodes[z].at > n.at) { e = sc.nodes[z].at; break; } n.sz = e - n.at; n.secname = sc.name; } Object.assign(n, { id: nodes.length, unit, rust, code: sc.code, refs: new Set(), ins: 0 }); nodes.push(n); mine.push(n);
      if (!n.local && !globals.has(n.name)) globals.set(n.name, n.id);
      if (/^\.(ctors|init_array|CRT)/.test(sc.name)) roots.push(n.id);
    }
    // Symbols at one address (a constructor's C1 and C2) are one body: they refer to each other; the last takes the relocations.
    for (let i = 1; i < sc.nodes.length; i++) if (sc.nodes[i].at === sc.nodes[i - 1].at) { sc.nodes[i - 1].refs.add(sc.nodes[i].id); sc.nodes[i].refs.add(sc.nodes[i - 1].id); }
  }
  const nodeAt = (sc, off) => { let lo = 0, hi = sc.nodes.length - 1; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (sc.nodes[m].at <= off) lo = m; else hi = m - 1; } return sc.nodes[lo]; };
  for (const sc of secs) {
    if (!sc || !sc.nodes) continue;
    for (let i = 0; i < sc.nrel; i++) {
      const o = sc.rel + i * 10, at = b.readUInt32LE(o), s = syms[b.readUInt32LE(o + 4)], type = b.readUInt16LE(o + 8), from = nodeAt(sc, at);
      if (!s) continue;
      if (s.sec > 0) {
        const t = secs[s.sec]; if (!t.nodes) continue;
        const add = s.section ? (type === 1 ? Number(b.readBigInt64LE(sc.raw + at)) : b.readInt32LE(sc.raw + at)) : 0;
        const to = nodeAt(t, Math.max(0, s.val + (s.section ? add : 0)));
        if (from.blob && t.code) continue;   // the unnamed constants hold the switches' jump tables: no calls
        // A COMDAT defined in several objects: the linker keeps the first, so a global name goes through the global map.
        from.refs.add(s.cls === 2 ? s.name : to.id);
      } else { from.refs.add(s.name); if (s.weak >= 0 && syms[s.weak]) from.refs.add(syms[s.weak].name); }
    }
  }
  return { secs, mine, nodeAt };
}
const objs = readFileSync(join(dir, "objs.rsp"), "latin1").split(/\r?\n/).map((l) => l.replace(/"/g, "").trim()).filter(Boolean);
{ const q = objs.filter((p) => /\.(obj|o)$/i.test(p)); await Promise.all([0, 1, 2].map(async () => { for (let p; (p = q.shift());) await readTools(p); })); }
for (const p of objs) {
  const b = readFileSync(p);
  if (b.toString("latin1", 0, 8) === "!<arch>\n") {     // the Rust library
    let o = 8, long = null;
    while (o + 60 <= b.length) {
      const name = b.toString("latin1", o, o + 16).trim(), size = Number(b.toString("latin1", o + 48, o + 58)), d = o + 60;
      if (name === "//") long = b.subarray(d, d + size);
      else if (name !== "/" && name !== "/SYM64/") {
        const n = /^\/\d+$/.test(name) ? long.toString("latin1", Number(name.slice(1))).split(/[\n\0]/)[0].replace(/\/$/, "") : name.replace(/\/$/, "");
        const m = Buffer.from(b.subarray(d, d + size)), mach = m.readUInt16LE(0);
        if (mach === 0x8664 || (mach === 0 && m.readUInt16LE(2) === 0xffff && m.readUInt16LE(4) >= 2)) readCoff(m, "rust:" + n, true);
      }
      o = d + size + (size & 1);
    }
    continue;
  }
  const unit = basename(p).replace(/\.obj$/, ""), u = readCoff(b, unit, false);
  // Instruction counts, and the direct calls the assembler resolved itself (no relocation).
  let cur = null, pend = null;
  const byName = new Map(u.mine.filter((n) => n.code).map((n) => [n.name, n]));
  const flush = () => { if (pend && cur) { const t = byName.get(pend); if (t && t !== cur) cur.refs.add(t.id); } pend = null; };
  for (const l of asm.get(p).split(/\r?\n/)) {
    let m = /^[0-9a-f]{8,} <(.+)>:/.exec(l); if (m) { flush(); cur = byName.get(m[1]) || null; continue; }
    if (/IMAGE_REL_/.test(l)) { pend = null; continue; }
    m = /^\s*[0-9a-f]+:\s+(\S+)/.exec(l); if (!m) continue;
    flush(); if (cur && !/^(nop\w*|int3)$/.test(m[1]) && !/^(cs|data16)$/.test(m[1])) cur.ins++;
    m = /<([^>+]+)(\+0x[0-9a-f]+)?>\s*$/.exec(l); pend = m ? m[1] : null;
  }
  flush();
  // An inlined copy runs its function's logic although nothing calls the body: an edge to the function.
  const text = u.secs.find((s) => s && s.name === ".text" && s.nodes);
  for (const [a, name] of chains.get(p) || []) { const from = u.nodeAt(text, a), t = byName.get(name); if (from.name !== name) from.refs.add(t ? t.id : name); }
}

// ---- What each unit is -----------------------------------------------------------------------------------------------
const MP = /multi|_net|pxo|lobby|gamelist|gamecreate|packet|(?:^|_)mp_|mpmenus|mlayout|gtrack|utrack|swi_|kick|ftp|http|inet|charselect|levelselect|itemtrade|chat/i;
const klass = (u) => u.startsWith("rust:") ? "rust" : /^modern_(agent|repro|.*trace|gr_hash|sound_log|table_image|globals_image|startup_lists)/.test(u) ? "harness" : !/^(game|vsdk)_/.test(u) ? "host"
  : /glide|direct3d|d3d_tcache/i.test(u) ? "Direct3D, Glide" : /script_editor|editor_dialogs/i.test(u) ? "script editor" : MP.test(u) ? "multiplayer" : "game";
for (const n of nodes) n.klass = klass(n.unit);
// combat.cpp's hooks: the body after rc_divert() never runs without RUST_COMBAT_CHECK (rc_divert returns true).
for (const n of nodes) if (n.code && !n.rust && n.refs.has("_Z9rc_diverti") && !/^modern_rust_/.test(n.unit)) {
  // Its alias (a constructor's other name at the same address) stays: living_combat() holds an inlined hook.
  n.hook = true; for (const r of [...n.refs]) if (typeof r === "string" ? !/^_Z\d+rc_/.test(r) : !(nodes[r].unit === n.unit && nodes[r].at === n.at && nodes[r].code)) n.refs.delete(r);
}
const target = (r) => (typeof r === "string" ? globals.get(r) : r);
function reach(block) {
  const seen = new Uint8Array(nodes.length), st = [];
  const push = (i) => { if (i !== undefined && !seen[i] && !(block && block(nodes[i]))) { seen[i] = 1; st.push(i); } };
  roots.forEach(push); for (const r of ["WinMain", "main", "wWinMain", "DllMain"]) push(globals.get(r));
  while (st.length) for (const r of nodes[st.pop()].refs) push(target(r));
  return seen;
}
const live = reach(null), callers = new Map();
for (const n of nodes) if (live[n.id]) for (const r of n.refs) { const t = target(r); if (t !== undefined && t !== n.id) (callers.get(t) || callers.set(t, new Set()).get(t)).add(n.id); }
// "via": the first class whose code and tables, taken out, makes the function unreachable (then all the dead classes together).
const vias = [["harness"], ["multiplayer"], ["script editor"], ["Direct3D, Glide"], ["harness", "multiplayer", "script editor", "Direct3D, Glide"]].map((c) => [c.length > 1 ? "several" : c[0], reach((n) => c.includes(n.klass))]);

// ---- The functions ---------------------------------------------------------------------------------------------------
const fns = nodes.filter((n) => n.code && !n.rust && /^(game|vsdk)_/.test(n.unit) && n.ins > 0 && (n.local || globals.get(n.name) === n.id) && !n.name.startsWith("."));
const dem = tool("llvm-cxxfilt", [], nodes.map((n) => n.name).join("\n")).split(/\r?\n/);
for (const n of nodes) n.d = dem[n.id] || n.name;
let counts = null;
if (opt("--profile")) {
  counts = new Map(); let cur = null;
  for (const l of tool("llvm-profdata", ["show", "--all-functions", "--counts", opt("--profile")]).split(/\r?\n/)) {
    let m = /^  (\S.*):$/.exec(l); if (m) { cur = m[1].replace(/^.*[:;](?=_Z|\w+$)/, ""); continue; }
    m = /^\s+Function count: (\d+)/.exec(l); if (m && cur) counts.set(cur, (counts.get(cur) || 0) + Number(m[1]));
  }
}
const baseOf = (d) => d.replace(/\(.*/, "").split("::").pop();
const kindOf = (n) => /^_GLOBAL__|^__cxx|^__/.test(n.name) ? "static initialiser" : /(\w+)::~?\1\(|~/.test(n.d) ? "constructor, destructor" : /operator/.test(n.d) ? "operator"
  : /^c?cmd_|::cmd_|^init_/.test(n.d) ? "console command" : n.ins <= 6 ? "trivial" : "body";
// A Rust export named after the function (rs_[module_]name): the function is ported and the C++ body kept its name.
const twins = new Set(); for (const n of nodes) if (n.rust && live[n.id] && /^rs[a-z]*_/.test(n.name)) { const w = n.name.split("_"); for (let i = 1; i < w.length; i++) twins.add(w.slice(i).join("_")); }
// --plain: the same census of a build without Rust. What is live there and has no live caller here was replaced by the Rust.
const key = (d) => d.replace(/\s+/g, "");
const plain = opt("--plain") ? new Set(readFileSync(opt("--plain"), "latin1").split("\n").map((l) => l.split("\t")).filter((r) => r[4] === "live").map((r) => key(r[1]))) : null;
const rows = fns.map((n) => {
  const isCpp = /(^|::|[ *&])cpp_|^[a-z_]+_cpp_|_cpp::/.test(n.d.replace(/\(.*/, "")), kind = kindOf(n);
  const answer = isCpp || n.hook ? "reference" : live[n.id] ? "live" : plain ? (plain.has(key(n.d)) ? "ported" : "unreachable") : twins.has(baseOf(n.d)) ? "ported" : "unreachable";
  const via = answer === "live" ? (vias.find(([, s]) => !s[n.id]) || [""])[0] : "";
  return { unit: n.unit, klass: n.klass, name: n.d.replace(/\t/g, " "), sym: n.name, ins: n.ins, kind, answer, via, hook: !!n.hook, count: counts ? counts.get(n.name) || 0 : undefined,
    callers: [...(callers.get(n.id) || [])].map((i) => `${nodes[i].unit.replace(/^rust:.*/, "rust")}:${nodes[i].d.replace(/\(.*/, "")}`) };
});
// The ledger's answer. A run measured by --profile beats the graph: the compiler folds some calls away (a tiny inlined body, a global's
// constructor turned into data), and the function still has to be ported.
for (const r of rows) r.final = r.answer === "reference" ? "reference" : r.count > 0 || (r.answer === "live" && !r.via) ? "to port" : r.answer === "ported" ? "ported" : "dead";
const T = (rs) => `${String(rs.length).padStart(5)} functions, ${String(rs.reduce((s, r) => s + r.ins, 0)).padStart(7)} instructions`;
console.log(`${objs.length} objects, ${nodes.length} symbols, ${rows.length} C++ functions in game/ and vsdk/ units`);
for (const k of ["game", "multiplayer", "script editor", "Direct3D, Glide"]) {
  const r = rows.filter((x) => x.klass === k); console.log(`\n${k} units: ${T(r)}`);
  for (const a of ["reference", "ported", "unreachable", "live"]) console.log(`  ${a.padEnd(12)}${T(r.filter((x) => x.answer === a))}`);
  const lv = r.filter((x) => x.answer === "live");
  for (const v of [...new Set(lv.map((x) => x.via))].sort()) console.log(`    ${(v ? "only via " + v : "from the game").padEnd(26)}${T(lv.filter((x) => x.via === v))}`);
  if (counts) console.log(`    run in the profile        ${T(lv.filter((x) => x.count > 0))}`);
}
const ref = rows.filter((x) => x.answer === "reference" && !x.hook && x.callers.some((c) => !/(^|:)[a-z_]*cpp_|_cpp::/.test(c.slice(c.indexOf(":") + 1))));
console.log(`\nreferences that live code still calls: ${ref.length}`); for (const x of ref) console.log(`  ${x.unit} ${x.name.replace(/\(.*/, "")} ${x.ins} <- ${x.callers.slice(0, 3).join(", ")}`);
console.log("\nlive from the game, game units, by kind:");
const lg = rows.filter((x) => x.klass === "game" && x.answer === "live" && !x.via);
for (const k of [...new Set(lg.map((x) => x.kind))]) console.log(`  ${k.padEnd(26)}${T(lg.filter((x) => x.kind === k))}`);
const per = {}; for (const r of lg) (per[r.unit] ??= []).push(r);
console.log("\nby unit:"); for (const [u, r] of Object.entries(per).sort((a, b) => b[1].reduce((s, x) => s + x.ins, 0) - a[1].reduce((s, x) => s + x.ins, 0)).slice(0, 40)) console.log(`  ${u.padEnd(44)}${T(r)}`);
// The rest of the exe: every object outside game/ and vsdk/, live functions only.
const groupOf = (u) => /^modern_rust_/.test(u) ? "glue of the Rust modules (modern/rust_*)" : /^modern_vk_/.test(u) ? "Vulkan renderer (modern/vk_*)" : /^modern_(agent|repro|screen_trace|sound_trace|file_trace|gr_trace|pix_trace|table_image|globals_image|startup_lists)/.test(u) ? "test harness and traces (modern/)"
  : /^modern_(gl|ds)_shims/.test(u) ? "shim layers (modern/gl_shims, ds_shims)" : /^modern_/.test(u) ? "host (modern/)" : /^experimental_/.test(u) ? "features (experimental/)" : /^j[a-z]+$/.test(u) ? "libjpeg 6b (C)" : "link support (src/link)";
// Round 14 (2026-12-22, src/rust/notes/round14-plan.md, step 0 item 1): the C++ behind a side switch picked at run time ([Debug]
// RustHost=0, RustHarness=0, RustTraces 0 or 2) is reference, not code to port. The rule: the C++ side's entry points outside game/ and
// vsdk/ are named cpp_* (cpp_modern_agent_init, the trace writers' and the shims' cpp_* under their RUST_* defines); a function that only
// they reach is behind the switch. Live functions are then split into "to port" and "behind a switch".
const isGate = (n) => n.code && !n.rust && !/^(game|vsdk)_/.test(n.unit) && /^cpp_/.test(n.d.replace(/\(.*/, "").split("::").pop());
const unGated = reach(isGate);
const rest = {}; const hostNames = [];
for (const n of nodes) if (n.code && !n.rust && live[n.id] && n.ins && !/^(game|vsdk)_/.test(n.unit) && (n.local || globals.get(n.name) === n.id)) {
  const g = (rest[groupOf(n.unit)] ??= { n: 0, ins: 0, units: new Set(), sn: 0, sins: 0 }); g.units.add(n.unit);
  if (unGated[n.id]) g.n++, g.ins += n.ins; else g.sn++, g.sins += n.ins;
  hostNames.push([groupOf(n.unit), n.unit, n.d || n.name, n.ins, unGated[n.id] ? "to port" : "behind a switch"]);
}
if (opt("--host-names")) writeFileSync(opt("--host-names"), hostNames.sort((a, b) => a[0].localeCompare(b[0]) || a[1].localeCompare(b[1]) || b[3] - a[3]).map((r) => r.join("\t")).join("\n") + "\n");
console.log("\noutside game/ and vsdk/, live C++ and C (to port; then the reference behind a run-time switch, RustHost=0, RustHarness=0, RustTraces):");
for (const [g, x] of Object.entries(rest).sort((a, b) => b[1].ins - a[1].ins)) console.log(`  ${g.padEnd(44)}${String(x.units.size).padStart(4)} units ${String(x.n).padStart(5)} functions, ${String(x.ins).padStart(7)} instructions; behind a switch ${String(x.sn).padStart(5)} functions, ${String(x.sins).padStart(7)} instructions`);
if (opt("--unit")) for (const r of rows.filter((x) => x.unit.includes(opt("--unit")))) console.log([r.name, r.ins, r.kind, r.answer, r.via, r.count ?? "", r.callers.slice(0, 5).join(", ")].join(" | "));
if (opt("--list")) writeFileSync(opt("--list"), rows.map((r) => [r.unit, r.name, r.ins, r.kind, r.answer, r.via, r.count ?? "", r.callers.slice(0, 12).join(","), r.sym, r.klass].join("\t")).join("\n") + "\n");
const skip = opt("--skip") ? new RegExp(opt("--skip")) : null;
const led = rows.filter((x) => x.klass === "game" && x.final !== "reference" && !(skip && skip.test(x.unit)));
console.log(`\nthe ledger's totals (game units${skip ? " without " + opt("--skip") : ""}${counts ? ", with the profile's runs" : ""}):`);
for (const a of ["to port", "ported", "dead"]) { const r = led.filter((x) => x.final === a), b = r.filter((x) => x.kind === "body"); console.log(`  ${a.padEnd(9)}${T(r)}, of them bodies ${T(b).trim()}${counts && a === "to port" ? "; never run in the profile " + r.filter((x) => !x.count && x.kind !== "static initialiser").length : ""}`); }
if (opt("--answers")) {
  const key = (u, n) => u + "|" + n.replace(/\s+/g, ""), have = new Map();
  for (const l of readFileSync(opt("--answers"), "utf8").split(/\r?\n/)) { const m = /^\| (\S+) \| `(.+?)` \| \d+ \| ([^|]+?) \| (.*) \|$/.exec(l); if (m) have.set(key(m[1], m[2].replace(/\\\|/g, "|")), [m[3], m[4]]); }
  const nk = new Map(led.map((r) => [key(r.unit, r.name), r])), miss = led.filter((r) => !have.has(key(r.unit, r.name))), gone = [...have.keys()].filter((k) => !nk.has(k));
  // Without --profile a row that rests on the coverage cannot be judged again, so it is not called changed.
  const changed = [...have].filter(([k, [a, why]]) => nk.has(k) && nk.get(k).final !== a && !(!counts && /coverage/.test(why)));
  console.log(`\n${opt("--answers")}: ${have.size} rows; ${miss.length} functions without a row; ${changed.length} rows whose answer changed; ${gone.length} rows whose function is gone or now a reference`);
  const mu = {}; for (const r of miss) mu[r.unit] = (mu[r.unit] || 0) + 1;
  for (const [u, n] of Object.entries(mu).sort((x, y) => y[1] - x[1])) console.log(`  ${String(n).padStart(4)} without a row in ${u}`);
  for (const [k, [a]] of changed) console.log(`  changed: ${k}: ${a} -> ${nk.get(k).final}`); for (const g of gone) console.log(`  gone: ${g}`);
}

// ---- --rest (round 12's planning, 2026-12-20): what the function ledger does not count ----
// Data objects and vtables still defined in C++, and the glue by what it does. The glue classes are a rule of thumb (names and callees).
if (args.includes("--rest")) {
const D = {}, big = [], perUnit = {}, gameLive = [];
const rustRefs = new Set(); for (const n of nodes) if (n.rust && live[n.id]) for (const r of n.refs) { const t = target(r); if (t !== undefined) rustRefs.add(t); }
for (const n of nodes) {
  if (n.code || n.rust || !n.unit || !(n.local || globals.get(n.name) === n.id) || n.blob) continue;
  if (!/^\.(data|bss|rdata)/.test(n.secname || "") || /^(\.refptr|\.L|__imp|__profc|_ZGV)/.test(n.name) || /^[^:]+:\./.test(n.name)) continue;
  const vt = /^_ZT[VIS]/.test(n.name) ? n.name.slice(0, 4) : null;
  const k = /^(game|vsdk)_/.test(n.unit) ? n.klass : /^modern_rust_/.test(n.unit) ? "glue" : n.klass === "harness" ? "harness" : "host/other";
  const key = `${k} | ${live[n.id] ? "live" : "dead"} | ${vt || (n.secname.startsWith(".rdata") ? "constant" : "variable")}`;
  const e = (D[key] ??= { n: 0, bytes: 0, fromRust: 0 }); e.n++; e.bytes += n.sz || 0; if (rustRefs.has(n.id)) e.fromRust++;
  if (live[n.id] && k === "game" && !vt) (perUnit[n.unit] ??= { n: 0, bytes: 0 }).n++, perUnit[n.unit].bytes += n.sz || 0;
  if (live[n.id] && k === "game") gameLive.push(n);   // round 13 (2026-12-21): every live game or engine object, by name, below
}
console.log("\n== data objects =="); for (const [k, e] of Object.entries(D).sort()) console.log(`${k.padEnd(46)} ${String(e.n).padStart(6)} objects ${String(e.bytes).padStart(11)} bytes, read by Rust ${e.fromRust}`);
console.log("\nlive game and engine data objects still defined in C++ (unit, name, section, bytes, read by Rust):");
for (const n of gameLive.sort((a, b) => (a.unit + a.name < b.unit + b.name ? -1 : 1))) console.log(`  ${n.unit.padEnd(44)} ${n.name.padEnd(56)} ${(n.secname || "").padEnd(24)} ${String(n.sz || 0).padStart(7)} ${rustRefs.has(n.id) ? "yes" : ""}`);
console.log("\nunits with live game data: " + Object.keys(perUnit).length); for (const [u, e] of Object.entries(perUnit).sort((a, b) => b[1].n - a[1].n).slice(0, 25)) console.log(`  ${u.padEnd(44)} ${e.n} ${e.bytes}`);
console.log("\n== live vtables =="); console.log(nodes.filter((n) => live[n.id] && !n.rust && /^_ZTV/.test(n.name) && globals.get(n.name) === n.id).map((n) => `${n.d.replace("vtable for ", "")}(${n.unit}, ${n.klass})`).join("; "));
// glue
const isGlue = (n) => /^modern_rust_/.test(n.unit) && n.code && n.ins > 0 && live[n.id] && (n.local || globals.get(n.name) === n.id);
const memo = new Map();
const codeRefs = (n) => [...n.refs].map(target).filter((t) => t !== undefined && nodes[t].code && t !== n.id);
const G = {}; const gl = nodes.filter(isGlue);
const toRust = (n) => codeRefs(n).some((t) => nodes[t].rust);
const isRefCpp = (n) => /(^|::|[ *&])cpp_|^[a-z_]+_cpp_|_cpp::/.test(n.d.replace(/\(.*/, ""));
const rowBy = new Map(rows.map((r) => [r.sym, r.final]));
const calledByRust = new Set(); for (const n of nodes) if (n.rust && live[n.id]) for (const r of n.refs) { const t = target(r); if (t !== undefined) calledByRust.add(t); }
const samples = {}, glueRows = [];
const rustCallers = new Map(); for (const n of nodes) if (n.rust && live[n.id]) for (const r of n.refs) { const t = target(r); if (t !== undefined) (rustCallers.get(t) || rustCallers.set(t, new Set()).get(t)).add(n.name); }
for (const n of gl) {
  const cr = codeRefs(n); let c;
  const game = cr.filter((t) => /^(game|vsdk)_/.test(nodes[t].unit) && !nodes[t].rust);
  const fw = cr.filter((t) => isGlue(nodes[t]) && toRust(nodes[t]));
  if (/_frame|_level_loaded|report|counter|GLOBAL__|^rg_|_ck_|log/i.test(n.d.replace(/\(.*/, "")) && !calledByRust.has(n.id)) c = "A reports, counters, initialisers";
  else if (toRust(n) && !calledByRust.has(n.id)) c = n.ins <= 40 ? "B forwarder C++ to Rust" : "C forwarder with work (over 40)";
  else if (calledByRust.has(n.id)) c = game.length ? (game.every((t) => rowBy.get(nodes[t].name) === "to port") ? "E callback into C++ still to port" : "F callback into other C++ (mixed)") : fw.length || toRust(n) ? "D callback whose target is Rust" : cr.length ? (cr.every((t) => isGlue(nodes[t])) ? "H callback into glue helpers" : "I callback into host, harness, CRT") : n.ins <= 12 ? "G callback: field, data or CRT only, small" : "J callback with its own work, no game call";
  else c = "K helpers inside the glue, other";
  const e = (G[c] ??= { n: 0, ins: 0 }); e.n++; e.ins += n.ins; (samples[c] ??= []).push([n.ins, n.unit + ":" + n.d.slice(0, 90)]);
  glueRows.push([n.unit, c.slice(0, 1), n.ins, n.name, n.d.slice(0, 160), [...(rustCallers.get(n.id) || [])].slice(0, 8).join(","), cr.map((t) => nodes[t].name + "@" + (nodes[t].rust ? "rust" : nodes[t].unit)).slice(0, 12).join(",")]);
}
if (opt("--glue")) writeFileSync(opt("--glue"), glueRows.map((r) => r.join("\t")).join("\n") + "\n");
console.log("\n== glue (live) =="); for (const [k, e] of Object.entries(G).sort()) { console.log(`${k.padEnd(48)} ${String(e.n).padStart(6)} ${String(e.ins).padStart(7)} instructions`); for (const s of samples[k].sort((a, b) => b[0] - a[0]).slice(0, 4)) console.log("      " + s.join(" ")); }
}
