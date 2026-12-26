// The save editor's Rust engine (src/rust/pathfinding/src/save_edit) against the C engine (src/saveeditor), without the game.
//   node tools/saveedit-compare.mjs [--tables FILE.vpp] [--out DIR] [--seed N] [--saves N] [--only TEXT] [--quick] [--no-build] [--limit SECONDS]
//     --tables  the game's tables.vpp (default Summoner/tables.vpp of this checkout); --out  where the case files go (default build/saveedit-compare)
//     --saves   only the first N saves; --only  only saves whose path contains TEXT; --quick  a tenth of the random cases; --no-build  the programs of the last run
// Needs CLANG_DIR (llvm-mingw's bin) and cargo. Two small programs (tools/saveedit-compare/) run the same case file, made here with a third
// reader of saves, tools/lib/savedata.mjs; their answers must be the same line for line: the bytes changed, the log, or the reason of the refusal.
//   1. the tables and every value read from every save of testsaves/;
//   2. every field at its lowest, a middle and its highest value, and just outside; every item type, every story flag; the option texts;
//      the same on saves made up from each one: every quest in the journal, odd inventories;
//   3. long random sequences of edits, the engine's and the document's; some are written as files, which are compared whole;
//   4. damaged saves: cut at many lengths, random bytes wrong. The Rust runs with overflow checks and a time limit. A crash of the C is
//      counted, not compared;
//   5. the Rust alone: no panic may be left in the machine code of the engine built as the game builds it;
//   6. files: an existing file is refused and stays as it is.
// Where the Rust differs on purpose (src/rust/notes/r20-savecore.md) the case says what each must answer. Exit 1 on any other difference.
import { spawn, spawnSync } from "node:child_process";
import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, unlinkSync, openSync, closeSync } from "node:fs";
import { join, resolve, dirname, relative, delimiter } from "node:path";
import { fileURLToPath } from "node:url";
import { cpus } from "node:os";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";
import * as lib from "./lib/savedata.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), argv = process.argv.slice(2);
const arg = (n, d) => (argv.includes(n) ? argv[argv.indexOf(n) + 1] : d);
const tablesVpp = resolve(arg("--tables", join(repo, "Summoner", "tables.vpp"))), out = resolve(arg("--out", join(repo, "build", "saveedit-compare")));
const seed = Number(arg("--seed", 1)), some = argv.includes("--quick") ? 0.1 : 1, began = Date.now();
if (!existsSync(tablesVpp)) { console.error(`${tablesVpp} not found: give the game's tables.vpp with --tables`); process.exit(2); }
const clang = process.env.CLANG_DIR, cargo = findCargo();
if (!clang || !cargo) { console.error("CLANG_DIR (llvm-mingw's bin) and cargo are needed"); process.exit(2); }
mkdirSync(join(out, "files"), { recursive: true });

// ---- the programs ----------------------------------------------------------------------------------------------------
const here = join(repo, "tools", "saveedit-compare"), cSource = join(repo, "src", "saveeditor");
const env = { ...process.env, CARGO_TARGET_DIR: join(out, "target"), PATH: `${clang}${delimiter}${process.env.PATH}`, CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER: "x86_64-w64-mingw32-clang" };
const build = (what, cmd, args, opt = {}) => {
  if (argv.includes("--no-build")) return;
  const r = spawnSync(cmd, args, { stdio: ["ignore", "inherit", "inherit"], env, ...opt });
  if (r.status !== 0) { console.error(`${what}: build failed`); process.exit(2); }
};
const cExe = join(out, "driver-c.exe"), rustExe = join(out, "target", RUST_TARGET, "release", "saveedit-compare.exe");
build("the C program", join(clang, "i686-w64-mingw32-gcc.exe"), ["-O2", "-Wall", "-static", "-I", cSource, "-o", cExe, join(here, "driver.c"), join(cSource, "saveeditor_model.c"), join(cSource, "saveedit.c")]);
build("the Rust program", cargo, ["build", "--release", "--locked", "--offline", "--quiet", "--target", RUST_TARGET], { cwd: here });

// ---- 5. no panic in the machine code ---------------------------------------------------------------------------------------
{
  const obj = join(out, "engine.o"), root = join(out, "engine.rs"), module = join(repo, "src", "rust", "pathfinding", "src", "save_edit", "mod.rs");
  // A library keeps everything that is public.
  writeFileSync(root, `#![no_std]\nextern crate alloc;\n#[path = ${JSON.stringify(module.replaceAll("\\", "/"))}]\npub mod save_edit;\n`);
  const libs = readdirSync(join(out, "target", RUST_TARGET, "release"), { recursive: true }).filter((n) => /libwindows_(sys|link)-[0-9a-f]*\.rlib$/.test(n)).map((n) => join(out, "target", RUST_TARGET, "release", n));
  const sys = libs.find((n) => /windows_sys/.test(n));
  build("the engine alone", process.platform === "win32" ? "rustc.exe" : "rustc", ["--edition", "2021", "--crate-type", "rlib", "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "--emit", `obj=${obj}`, "--extern", `windows_sys=${sys}`, ...libs.flatMap((l) => ["-L", dirname(l)]), root], { cwd: here });
  const nm = spawnSync(join(clang, "llvm-nm.exe"), ["-u", "-C", obj], { encoding: "utf8" });
  if (nm.status !== 0) { console.error("llvm-nm failed"); process.exit(2); }
  // Running out of memory ends the game wherever it happens; every other way to panic is a fault here.
  var panics = nm.stdout.split(/\r?\n/).map((l) => l.replace(/^\s*U\s+/, "").trim()).filter((l) => /panic|unwrap_failed|expect_failed|slice_.*fail|len_mismatch|index_fail|overflow/i.test(l) && !/capacity_overflow|handle_alloc_error|raw_vec::handle_error/.test(l));
}

// ---- the saves -----------------------------------------------------------------------------------------------------------
const walk = (d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(join(d, e.name)) : e.name.toLowerCase().endsWith(".sav") ? [join(d, e.name)] : []));
let saves = walk(join(repo, "testsaves")).sort();
if (arg("--only")) saves = saves.filter((s) => s.includes(arg("--only")));
saves = saves.slice(0, Number(arg("--saves", saves.length)));
if (!saves.length) { console.error("no saves"); process.exit(2); }
const tables = lib.loadTables({ tablesVpp });

const hex = (s) => Buffer.from(String(s), "latin1").toString("hex");
const text = (h) => Buffer.from(h ?? "", "hex").toString("latin1");
const h8 = (v) => (v >>> 0).toString(16).padStart(8, "0");
const rng = (s) => { let a = s >>> 0; return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; };

const I16 = [-32768, 32767], I32 = [-2147483648, 2147483647];
const STATS = [["level", ...I16], ["xp", ...I32], ["hp"], ["maxhp"], ["ap", ...I16], ["maxap", ...I16], ["skillpoints", ...I32]];
const wholes = (lo, hi) => [lo, hi, 0, Math.trunc(hi / 2) + 1, -1, lo - 1, hi + 1];
const JUNK = ["", "-", " 5", "5 ", "+5", "1e3", "0x10", "12x", "1.5", "--1", "007", "-0", "9".repeat(30), "\u00e9"];
const REALS = ["0", "-0", "0.1", "12.5", "100", "-3.25", "3.14159265358979323846264338327950288", "340282346638528859811704183484516925440", "0.000000000000000000000000000000000000000000001", "16777217", "33554435", ".5", "5.", "1.2.3", "-", ...JUNK];
const HUGE = ["340282356779733661637539395458142568447", "340282356779733661637539395458142568448", "9".repeat(60), "-" + "9".repeat(60), "9".repeat(400)];

// Each case: the line, and for a difference on purpose what the Rust must say (rust) and what kind it is (known).
function casesOf(file, index) {
  const b = readFileSync(file), r = rng(seed * 1000003 + index), cases = [], pick = (a) => a[Math.floor(r() * a.length)], n = (k) => Math.floor(r() * k);
  const add = (line, more = {}) => cases.push({ line, ...more });
  const E = (ops, more, to = "-") => add(["E", to, ...ops.map(([k, v]) => `${k}=${hex(v)}`)].join("\t"), more);
  const D = (sets, more, to = "-") => add(["D", to, ...sets].join("\t"), more);
  const name = relative(join(repo, "testsaves"), file).replaceAll("\\", "/");
  const types = lib.itemTypes(b), inv = lib.readInventory(b), party = lib.partyMembers(b), blocks = lib.levelBlocks(b, tables).blocks;
  const itemName = (h) => tables.items.get(h), held = (h) => inv.entries.filter((e) => e.hash === h).reduce((a, e) => a + e.count, 0);
  const flags = blocks.flatMap((k, li) => k.level.flags.map((f, i) => ({ li, i, name: f, on: lib.getFlagBit(b, k, i) })));
  add(`S\t${file}`); add("P");

  // 2. description, gold
  for (const d of ["", "x", "Caf\u00e9 \u00c6\u00d8\u00c5 \u00ff", "a\tb\nc=:\"", "y".repeat(254), "y".repeat(255), "y".repeat(256), "y".repeat(400)]) { E([["desc", d]]); D([`desc:${hex(d)}`]); }
  for (const g of [...wholes(...I32), ...JUNK]) { E([["gold", g]]); D([`gold:${hex(g)}`]); }
  // the party
  party.forEach((_, m) => {
    STATS.forEach(([k, lo, hi], i) => {
      for (const v of lo === undefined ? REALS : [...wholes(lo, hi), ...JUNK]) { E([["member", m], [k, v]]); D([`stat:${m}:${i}:${hex(v)}`]); }
      if (lo === undefined) for (const v of HUGE) for (const go of [() => E([["member", m], [k, v]], { known: "infinity", rust: `--${k}: "${v}" is too large for the save` }), () => v.length < 64 && D([`stat:${m}:${i}:${hex(v)}`], { known: "infinity", rust: `--${k}: "${v}" is too large for the save` })]) go();
    });
    for (let id = 0; id < 36; id++) for (const v of [0, 1, 128, 255, 256]) { E([["member", m], ["skill", `${id}=${v}`]]); D([`skill:${m}:${id}:${v}`]); }
  });
  for (const v of ["36=1", "-1=1", "1", "=1", "1=", "1=-1", "1=2=3", "a=1", "", "99999999999999999999=1", "1=99999999999999999999", "01=007"]) E([["skill", v]]);
  for (const v of ["Joseph", "flece", "JEKHAR", "Rosalind", " Joseph", "Nobody", "", "-1", String(party.length), "99999999999", "0"]) { E([["member", v], ["level", 7]]); E([["member", v]]); }
  E([["level", 1], ["level", 2]]); E([["level", 1], ["member", "Joseph"], ["level", 2]]); E([["skill", "1=1"], ["skill", "1=1"]]); E([["skill", "1=1"], ["skill", "2=1"]]);
  E([]); E([["desc", "a"], ["desc", "b"]]); E([["gold", 1], ["gold", 1]]); E([["gold", "x"], ["gold", 1]]); D([]);
  // items: every type the save knows
  types.forEach((h, i) => {
    const nm = itemName(h), has = held(h);
    if (!nm) return;
    E([["add-item", nm]]); E([["add-item", `${nm}=2147483647`]]); E([["set-item-count", `${nm}=0`]]); E([["set-item-count", `${nm}=2147483647`]]); E([["set-item-count", `${nm.toUpperCase()}=1073741824`]]);
    D([`item:${h8(h)}:0`]); D([`item:${h8(h)}:1`]); D([`item:${h8(h)}:1073741824`]); D([`item:${h8(h)}:2147483647`]); D([`add:${h8(h)}:1`]); D([`add:${h8(h)}:2147483647`]);
    E([["remove-item", nm]]);
    if (has) for (const k of [1, has, has + 1]) E([["remove-item", `${nm}=${k}`]]);
    if (has || i % 40 === 0) {
      for (const v of ["=0", "=-1", "=2147483648", "=", "=x", "=1=2", " =2", "==2", "=1.5", "\n=2"]) for (const k of ["add-item", "remove-item", "set-item-count"]) E([[k, nm + v]]);
      for (const k of ["add-item", "remove-item", "set-item-count"]) { E([[k, `  ${nm.toLowerCase()}\t=1`]]); E([[k, nm]]); }
      E([["add-item", nm], ["add-item", `${nm}=2`], ["remove-item", `${nm}=2`]]); E([["add-item", nm], ["add-item", `${nm}=2`], ["set-item-count", `${nm}=9`]]); E([["add-item", nm], ["remove-item", nm], ["add-item", nm]]);
      D([`item:${h8(h)}:0`, `item:${h8(h)}:${has}`, `add:${h8(h)}:3`]); D([`item:${h8(h)}:2147483648`]); D([`add:${h8(h)}:0`]);
    }
  });
  for (const v of ["", "=1", "  ", "No Such Item Zz", "sword", "e", "Ring of", "\u00c9"]) for (const k of ["add-item", "remove-item", "set-item-count"]) { E([[k, v]]); E([[k, `${v}=1`]]); }
  D(["item:00000001:1"]); D(["add:deadbeef:1"]);
  E([["fix-charges", ""]]); E([["fix-charges", ""], ["desc", "fixed"]]);
  { // the inventory's limit: as many entries as there is room for, and one more
    const nm = types.map(itemName).find(Boolean), room = lib.INVT_MAX_ENTRIES - inv.entries.length, full = Array.from({ length: room }, () => ["add-item", nm]);
    E(full); E([...full, ["add-item", nm]]); D(types.filter((h) => itemName(h)).map((h) => `add:${h8(h)}:1`));
  }
  // story flags: every one, on and off
  for (const f of flags) for (const v of [0, 1]) { E([["flag", `${f.li}:${f.name}=${v}`]]); D([`flag:${f.li}:${f.i}:${v}`]); }
  D(flags.map((f) => `flag:${f.li}:${f.i}:1`)); D(flags.map((f) => `flag:${f.li}:${f.i}:0`));
  { const f = pick(flags), L = lib.LEVELS[f.li];
    for (const v of [`${L}:${f.name}=1`, `${L.toUpperCase()}:${f.name.toUpperCase()}=0`, ` ${L} : ${f.name} =1`, `${L}:${f.name}=2`, `${L}:${f.name}`, `:${f.name}=1`, `${L}:=1`, `${L}: =1`, "", "x", "51:x=1", "nolevel:x=1", `${(f.li + 1) % 51}:${f.name}=1`, `${L}:no such flag=1`, `${L}:a\nb=1`, `${L}:${f.name}=1=0`, `0${f.li}:${f.name}=1`, "99999999999999999999:x=1"]) E([["flag", v]]); }

  // 3. random sequences
  const named = types.filter((h) => itemName(h)), heldNow = inv.entries.map((e) => e.hash).filter(itemName);
  const item = () => (r() < 0.4 && heldNow.length ? pick(heldNow) : pick(named)), whole = (lo, hi) => { const k = n(4); return k === 0 ? lo : k === 1 ? hi : k === 2 ? n(300) : lo + Math.floor(r() * (hi - lo)); };
  const count = () => pick([0, 1, 1, 2, 3, 10, n(100), n(1e6), 2147483647]);
  const real = () => pick([String(n(1000)), (r() * 500).toFixed(n(10)), `-${n(50)}.${n(1000)}`, pick(REALS.slice(0, 11))]);
  const latin = () => Buffer.from(Array.from({ length: n(256) }, () => 1 + n(255))).toString("latin1");
  const sets = () => {
    const s = [];
    for (let k = 1 + n(60); k > 0; k--) {
      const c = n(10), m = n(party.length || 1), i = n(7), id = n(36), f = pick(flags);
      if (c < 1) s.push(`desc:${hex(latin())}`);
      else if (c < 2) s.push(`gold:${hex(whole(...I32))}`);
      else if (c < 4 && party.length) s.push(`stat:${m}:${i}:${hex(STATS[i][1] === undefined ? real() : whole(STATS[i][1], STATS[i][2]))}`);
      else if (c < 5 && party.length) s.push(`skill:${m}:${id}:${n(256)}`);
      else if (c < 7) s.push(`item:${h8(item())}:${count()}`);
      else if (c < 8) s.push(`add:${h8(item())}:${1 + n(1000)}`);
      else s.push(`flag:${f.li}:${f.i}:${n(2)}`);
    }
    return s;
  };
  const ops = (wrong) => {
    const o = [], once = new Set();
    for (let k = 1 + n(60); k > 0; k--) {
      const c = n(11), nm = itemName(item()), f = pick(flags);
      let e = c < 1 ? ["desc", latin()] : c < 2 ? ["gold", whole(...I32)] : c < 3 ? ["add-item", `${nm}=${1 + n(5000)}`] : c < 4 ? ["set-item-count", `${nm}=${count()}`]
        : c < 5 ? ["remove-item", itemName(pick(heldNow.length ? heldNow : named)) + (n(2) ? "=1" : "")] : c < 7 ? ["flag", `${pick([f.li, lib.LEVELS[f.li]])}:${f.name}=${n(2)}`] : c < 8 ? ["fix-charges", ""] : ["member", n(party.length || 1)];
      if (c >= 9 && party.length) { const s = pick(STATS); e = n(2) ? [s[0], s[1] === undefined ? real() : whole(s[1], s[2])] : ["skill", `${n(36)}=${n(256)}`]; }
      if (!wrong && c < 5 && c >= 4) continue; // may be gone already, which refuses the whole list
      const key = e[0] === "skill" ? e[1].split("=")[0] : e[0];
      if (!wrong && !["add-item", "set-item-count", "flag", "fix-charges"].includes(e[0])) { if (once.has(key) || e[0] === "member") continue; once.add(key); }
      o.push(e);
    }
    return o;
  };
  const to = () => join(out, "files", `${index}-${cases.length}`);
  for (let k = 0; k < 60 * some; k++) { const file = k < 2 ? to() : null; E(ops(k % 3 === 2), { file }, file ?? "-"); }
  for (let k = 0; k < 60 * some; k++) { const file = k < 2 ? to() : null; D(sets(), { file }, file ?? "-"); }

  // Saves made up from this one, for what no test save has: every quest in the journal; inventories with the same item twice, with
  // items without a name, charges 0, and counts from the lowest to the highest number.
  const off = lib.sectionOffsets(b), places = Object.values(off).filter(Number.isFinite), LENT = off.le, INVT = off.inv, ITEM = off.items;
  const lentSize = b.readInt32LE(0x1b0 + 5 * 4);
  const bytesAt = (at, ...words) => words.flatMap((w, i) => { const x = Buffer.alloc(4); x.writeInt32LE(w | 0); return [...x].map((v, q) => [at + 4 * i + q, v]); });
  const made = (faults) => { add(`B\t${b.length}\t${faults.map(([a, v]) => `${a}:${v}`).join(",")}`); add("P"); };
  made(Array.from({ length: b.readInt32LE(0x1b0 + 4 * 8) }, (_, i) => [off.quest_flag + i, 255]));
  for (const f of flags) if (n(4) === 0 || tables.quests.some((q) => q.invalidate && lib.nameHash(q.invalidate) === lib.nameHash(f.name))) { E([["flag", `${f.li}:${f.name}=1`]]); D([`flag:${f.li}:${f.i}:1`]); }
  D(flags.map((f) => `flag:${f.li}:${f.i}:1`));
  for (let k = 0; k < 6; k++) {
    const size = k === 5 ? lib.INVT_MAX_ENTRIES : 1 + n(40), few = Array.from({ length: 1 + n(size) }, () => pick(types)), kept = [];
    const entries = Array.from({ length: size }, () => { const h = n(20) === 0 ? n(4294967296) : pick(few); kept.push(h); return [h, pick([1, 1, 2, 5, 0, -1, n(1000), 2147483647, -2147483648]), pick([0, 0, -1, 1, n(50)])]; });
    made([...bytesAt(INVT + 4, pick(I32)), ...bytesAt(INVT + 8, size, ...entries.flat(), 12 * size + 16)]);
    E([["fix-charges", ""]]); E([["fix-charges", ""], ["gold", 1]]);
    for (const h of [...new Set(kept)].slice(0, 40)) {
      const nm = itemName(h);
      D([`item:${h8(h)}:3`]); D([`item:${h8(h)}:0`]); D([`add:${h8(h)}:7`]);
      if (nm) for (const [o, v] of [["add-item", ""], ["add-item", "=2147483647"], ["remove-item", ""], ["remove-item", "=1"], ["remove-item", "=6"], ["set-item-count", "=0"], ["set-item-count", "=1"], ["set-item-count", "=9"]]) E([[o, nm + v]]);
    }
  }

  // 4. damaged
  const probe = (len, faults) => {
    // What the file says, to know whether the Rust is stricter on purpose: a negative section size; living records past their section.
    const x = Buffer.from(b.subarray(0, len));
    for (const [at, v] of faults) if (at < len) x[at] = v;
    const sizes = len >= 0x200 ? Array.from({ length: 13 }, (_, i) => x.readInt32LE(0x1b0 + 4 * i)) : [];
    const more = sizes.some((s) => s < 0) ? { known: "negative size", rustStarts: "the size table is damaged" } : {};
    add(`B\t${len}\t${faults.map(([a, v]) => `${a}:${v}`).join(",")}`, { damaged: true, more });
    let past = false;
    if (sizes.length && sizes.reduce((a, s) => a + s, 0x200) === len && !more.known) {
      const o = lib.sectionOffsets(x), end = o.le + sizes[5];
      let at = o.le + 0x34;
      const c = at <= len ? x.readInt32LE(at - 4) : 0;
      for (let i = 0; i < c && at + 0x180 <= len && !past; i++) { const seven = x.readInt32LE(at + 4) === 7; if (at + (seven ? 0x188 : 0x180) > end) past = true; at += seven ? 0x188 : 0x180; }
    }
    const known = more.known ?? (past ? "records past their section" : undefined), rest = { damaged: true, known, skip: !!known };
    const nm = itemName(pick(named)), f = pick(flags);
    add("P", rest);
    E([["desc", "d"], ["gold", 5], ["add-item", nm]], rest);
    E([["level", 9], ["skill", "3=30"], ["flag", `${f.li}:${f.name}=1`]], rest);
    E([["fix-charges", ""], ["set-item-count", `${nm}=4`], ["skillpoints", 3]], rest);
    D([`stat:0:2:${hex("55.5")}`, `add:${h8(item())}:2`, `flag:${f.li}:${f.i}:${1 - f.on}`], rest);
    if (heldNow.length) E([["remove-item", itemName(pick(heldNow))]], rest);
  };
  for (const len of [0, 1, 3, 4, 7, 8, 0x1b0, 0x1e3, 0x1ff, 0x200, 0x201, b.length - 1, ...places.flatMap((p) => [p, p + 1]), ...Array.from({ length: 20 * some }, () => n(b.length))]) if (len < b.length) probe(len, []);
  // A cut save whose size table was made to fit, so that the reading goes on: one section takes up the difference.
  for (let k = 0; k < 40 * some; k++) {
    const x = Buffer.alloc(4), s = pick([3, 4, 5, 5, 6, 7, 12]), start = off[lib.SECTIONS[s]], size = b.readInt32LE(0x1b0 + 4 * s), len = Math.max(0x200, start + n(size));
    const faults = [];
    for (let i = 0; i < 13; i++) { const at = off[lib.SECTIONS[i]], old = b.readInt32LE(0x1b0 + 4 * i); x.writeInt32LE(Math.max(0, Math.min(old, len - at))); for (let q = 0; q < 4; q++) faults.push([0x1b0 + 4 * i + q, x[q]]); }
    probe(len, faults);
  }
  // One section of a negative size, the next one longer by as much: the sum still fits.
  for (let i = 0; i < 12; i++) { const at = 0x1b0 + 4 * i, one = b.readInt32LE(at), by = one + 1 + n(500); probe(b.length, bytesAt(at, one - by, b.readInt32LE(at + 4) + by)); }
  const spot = [() => n(0x200), () => 0x1b0 + n(52), () => INVT + n(64), () => INVT + 8 + n(4), () => ITEM + n(16), () => LENT + n(0x60), () => LENT + 0x30 + n(4), () => LENT + 0x34 + n(lentSize - 0x34), () => n(b.length)];
  for (let k = 0; k < 150 * some; k++) { const where = pick(spot); probe(b.length, Array.from({ length: pick([1, 1, 2, 4, 20]) }, () => [where(), pick([0, 1, 7, 0x7f, 0x80, 0xff, n(256)])])); }
  return { name, cases };
}

// ---- running -----------------------------------------------------------------------------------------------------------------
const LIMIT = 1000 * Number(arg("--limit", 240));
const run = (exe, caseFile, answers) => new Promise((done) => {
  const fd = openSync(answers, "w");
  let err = "", timedOut = false;
  const p = spawn(exe, [caseFile, tablesVpp], { stdio: ["ignore", fd, "pipe"], env });
  const timer = setTimeout(() => { timedOut = true; p.kill(); }, LIMIT);
  p.stderr.on("data", (d) => (err += d));
  p.on("close", (code) => { clearTimeout(timer); closeSync(fd); done({ code, err: err.trim(), timedOut, lines: readFileSync(answers, "latin1").split("\n").slice(0, -1).map((l) => l.replace(/\r$/, "")) }); });
});
// The C may crash on a damaged save: go on after it with a new start at the last save opened.
async function runC(lines, tag) {
  const all = [], crashed = new Set();
  let from = 0;
  while (from < lines.length) {
    const open = lines.slice(0, from).findLastIndex((l) => l.startsWith("S\t")), part = from ? [lines[open], ...lines.slice(from)] : lines, file = join(out, `cases-${tag}-c.txt`);
    writeFileSync(file, part.join("\n") + "\n", "latin1");
    const r = await run(cExe, file, join(out, `answers-${tag}-c.txt`)), got = from ? r.lines.slice(1) : r.lines;
    for (const l of got) all.push(l);
    if (r.code === 0 && got.length === lines.length - from) break;
    if (r.timedOut || crashed.size > 200) { console.error(`the C program stopped: ${r.err}`); process.exit(2); }
    // The answers since the last flush are lost with it; the case at fault is one of the edits after them: skip to the next open.
    crashed.add(all.length);
    let next = all.length + 1;
    while (next < lines.length && !/^[SB]\t/.test(lines[next])) next++;
    while (all.length < next) all.push("crashed");
    from = next;
  }
  return { all, crashes: crashed.size };
}

const perPart = Math.ceil(saves.length / Math.max(1, Math.min(4, cpus().length >> 1))), parts = [];
for (let i = 0; i < saves.length; i += perPart) parts.push(saves.slice(i, i + perPart).map((s, k) => casesOf(s, i + k)));
parts[0][0].cases.unshift({ line: "T" });
const made = Date.now(), kinds = {}, known = {}, faults = [];
let total = 0, crashes = 0, written = 0, slowest = "";
await Promise.all(parts.map(async (part, tag) => {
  const cases = part.flatMap((s) => s.cases.map((c) => Object.assign(c, { save: s.name }))), lines = cases.map((c) => c.line);
  const own = (which) => lines.map((l, i) => (cases[i].file ? l.replace(cases[i].file, `${cases[i].file}-${which}.sav`) : l));
  const file = join(out, `cases-${tag}.txt`);
  writeFileSync(file, own("rust").join("\n") + "\n", "latin1");
  for (const c of cases) if (c.file) for (const w of ["rust", "c"]) if (existsSync(`${c.file}-${w}.sav`)) unlinkSync(`${c.file}-${w}.sav`);
  const [rust, c] = await Promise.all([run(rustExe, file, join(out, `answers-${tag}.txt`)), runC(own("c"), tag)]);
  crashes += c.crashes;
  slowest += ` ${/slowest case: ([\d.]+ ms)/.exec(rust.err)?.[1] ?? "?"}`;
  if (rust.code !== 0 || rust.lines.length !== lines.length) faults.push({ why: rust.timedOut ? "the Rust ran over the time limit" : `the Rust stopped (exit ${rust.code}): ${rust.err}`, save: cases[Math.min(rust.lines.length, cases.length - 1)].save, line: lines[rust.lines.length] });
  let opened = null;
  cases.forEach((k, i) => {
    const a = rust.lines[i], b = c.all[i];
    if (a === undefined) return;
    total++;
    if (/^[SB]/.test(k.line)) opened = k.line;
    const kind = `${k.damaged ? "damaged " : ""}${k.line[0]}`, state = b === "crashed" ? "C crashed" : k.skip ? "not compared (known)" : a.startsWith("no") ? "refused" : "done";
    (kinds[kind] ??= {})[state] = (kinds[kind][state] ?? 0) + 1;
    if (b === "crashed") return;
    const more = { ...k, ...k.more };
    if (more.known) {
      const said = text(/^no\t([0-9a-f]*)/.exec(a)?.[1]), right = more.skip || (more.rust !== undefined ? said === more.rust && b.startsWith("ok") : said.startsWith(more.rustStarts) || (a === b && a.startsWith("no")));
      if (a !== b) known[more.known] = (known[more.known] ?? 0) + 1;
      if (!right) faults.push({ why: `known difference "${more.known}" came out otherwise`, save: k.save, opened, line: k.line, a, b });
    } else if (a !== b) faults.push({ why: "different answers", save: k.save, opened, line: k.line, a, b });
    if (k.file) {
      const [fa, fb] = ["rust", "c"].map((w) => `${k.file}-${w}.sav`), both = [fa, fb].filter(existsSync);
      if (both.length === 2) { written++; if (Buffer.compare(readFileSync(fa), readFileSync(fb))) faults.push({ why: "the files differ", save: k.save, line: k.line }); else both.forEach((f) => unlinkSync(f)); }
      else if (both.length === 1) faults.push({ why: `only one file was written: ${both[0]}`, save: k.save, line: k.line });
    }
  });
}));

// ---- the answer -----------------------------------------------------------------------------------------------------------
const readable = (l) => l === undefined ? "" : l.split("\t").slice(0, 12).map((f) => f.replace(/([=:]|^)((?:[0-9a-f]{2}){2,})$/, (_, p, h) => (p === "" ? text(h) : p + JSON.stringify(text(h))))).join(" ").slice(0, 400);
for (const p of panics) console.log(`FAULT a panic is left in the engine's machine code: ${p}`);
for (const f of faults.slice(0, 15)) console.log(`FAULT ${f.why}\n  save ${f.save}${f.opened?.startsWith("B") ? `, damaged: ${f.opened.slice(0, 200)}` : ""}\n  case ${readable(f.line)}\n  Rust ${readable(f.a)}\n  C    ${readable(f.b)}`);
if (faults.length > 15) console.log(`... ${faults.length - 15} more`);
console.log(`${saves.length} saves, ${total} cases, seed ${seed}; ${written} pairs of whole files compared`);
for (const [k, v] of Object.entries(kinds).sort()) console.log(`  ${{ T: "tables", S: "saves opened", P: "all values read", E: "engine edits", D: "document edits", B: "opened" }[k.at(-1)]}${k.startsWith("damaged") ? " (damaged save)" : ""}: ${Object.entries(v).map(([s, n]) => `${n} ${s}`).join(", ")}`);
console.log(`  differences on purpose: ${Object.entries(known).map(([k, n]) => `${n} ${k}`).join(", ") || "none"}; crashes of the C: ${crashes}; slowest Rust case per part:${slowest}`);
console.log(`${faults.length + panics.length ? `${faults.length + panics.length} FAULTS` : "no faults"} (${((Date.now() - began) / 1000).toFixed(0)} s, of it ${((made - began) / 1000).toFixed(0)} s building and making the cases)`);
process.exit(faults.length + panics.length ? 1 : 0);
