// The differential test of the Rust port's ai_groups module (2026-12-14, round 3; src/rust/notes/ai_groups.md): the 18
// functions of game/unnamed_ai_groups_0x492b00.cpp on random fake worlds, the C++ reference body against the Rust export over one
// instance of the Rust-owned data (saved and restored between the sides), with mocks that log every call into other
// C++. See src/rust/pathfinding/src/ai_groups/difftest.cpp. No game files.
//
//   node tools/rust-ai_groups-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// Built as tools/rust-party_inventory-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/ai_groups/difftest_root.rs; it defines the data); the unit with RUST_AI_GROUPS (its bodies
// become cpp_<name>); the glue modern/rust_ai_groups.cpp for the Rust's shims, its other
// functions renamed (llvm-objcopy --redefine-sym) so the test's public names, which call the C++ bodies, win; game
// functions and data nothing here defines generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw)
// and rustc with the x86_64-pc-windows-gnullvm target. Output: build/ai_groups-difftest. Exit code: the test's.
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "ai_groups-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_ai_groups_0x492b00.cpp");

// One deliberate change per function: [function (as on its definition line), text in its body, replacement].
const MUTANTS = [
  ["ai_groups_reset", "ai_groups[i].flags = 0;", "ai_groups[i].flags = 1;"],
  ["ai_groups_restart_timers", "ai_groups[i].timer.SetTimeout(0);", "ai_groups[i].timer.SetTimeout(1);"],
  ["ai_group_create", "g->flags |= AI_GROUP_PARTY;", "g->flags |= AI_GROUP_LOCAL;"],
  ["ai_group_add_member", "if (g->count == 6)", "if (g->count == 5)"],
  ["ai_group_remove_member", "g->members[j] = -1;", "g->members[j - 1] = -1;"],
  ["ai_groups_frame", "g->timer.SetTimeout(1000);", "g->timer.SetTimeout(1001);"],
  ["ai_group_combat_think", "ai_think_members[i]->ai.flags &= ~0x80;", "ai_think_members[i]->ai.flags &= ~0x81;"],
  ["ai_group_count_helpless", "n++;", "n += 2;"],
  ["character_is_helpless", "c->has_status(STATUS_ICE_COFFIN)", "c->has_status(STATUS_BLESS)"],
  ["ai_member_skips_group_orders", "(p->flags & 4)", "(p->flags & 2)"],
  ["ai_group_think_style0", "best_dist = d;", "best_dist = d + 1.0f;"],
  ["ai_group_order_attack", "c->ai.add_attack(target, 1000);", "c->ai.add_attack(target, 999);"],
  ["ai_group_think_style1", "if (n < 10)", "if (n < 3)"],
  ["ai_group_think_style2", "target = first;", "target = ai_think_enemies[0];"],
  ["ai_group_think_caster", "if (can_group && count > 2) {", "if (can_group && count > 1) {"],
  ["ai_group_collect_enemies", "if (dir.x * f.x + dir.z * f.z + dir.y * f.y >= 0.71f)", "if (dir.x * f.x + dir.z * f.z + dir.y * f.y >= 0.7f)"],
  ["ai_group_shuffle_enemies", "for (i = 0; i < g->num_enemies * 2; i++) {", "for (i = 0; i < g->num_enemies * 2 - 1; i++) {"],
  ["cmd_party_controller_check", "Party_controller_check ^= 1;", "Party_controller_check = 1;"],
];
const ROW = {};

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libai_groups.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ai_groups", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ai_groups", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_AI_GROUPS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ai_groups.cpp"), join(out, "rust_ai_groups.o"));
// Every function the glue defines except the shims (rs_cb_ag_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_ag_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ai_groups", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `ai_groups-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  let l = link([so]);
  // a just-written exe can be held for a moment (a scanner): "Permission denied" from lld, retried
  for (let k = 0; l.status && /Permission denied/.test((l.stdout || "") + (l.stderr || "")) && k < 5; k++) l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(unitPath, "utf8");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(text, m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 28 });
  const err = r.stdout || "";
  const name = ROW[m[0]] || m[0];
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(err);
  const total = /ai_groups difftest: (\d+) differences/.exec(err);
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
