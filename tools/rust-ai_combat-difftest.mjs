// The differential test of the Rust port's ai_combat module (2026-12-14, round 3; src/rust/notes/ai_combat.md): all 28
// ported functions of the AI combat unit on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ and answer from the world or a generator restarted at the same seed for
// both sides. See src/rust/pathfinding/src/ai_combat/difftest.cpp. No game files.
//
//   node tools/rust-ai_combat-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ai_combat/difftest_root.rs). The unit is
// compiled with RUST_AI_COMBAT (its bodies become cpp_<name>), the glue modern/rust_ai_combat.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a first
// link), as in tools/rust-ghost_rider-difftest.mjs (this file's model). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/ai_combat-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ai_combat-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_ai_combat_0x4bce60.cpp");

// One deliberate change per tested function: [function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["within_attack_radius", "if (dist < attack_range + 0.2f)", "if (dist < attack_range + 0.25f)"],
  ["approach_random_offset", "frand_range(0.5f, 1.0f)", "frand_range(0.5f, 0.9f)"],
  ["approach_target_point", "if (best < 0.0f || d < best) {", "if (best < 0.0f || d < best - 0.5f) {"],
  ["approach_attack_slot", "best * 0.3f < 2.5f", "best * 0.3f < 2.4f"],
  ["combat_start_approach", "timer30.SetTimeout(500);", "timer30.SetTimeout(501);"],
  ["combat_approach", "dist > owner->info->fov_range", "dist > owner->info->fov_range * 0.5f"],
  ["combat_toggle_ready_stance", "owner->play_move((int)m, 1.0f, true, true, false)", "owner->play_move((int)m, 1.5f, true, true, false)"],
  ["chase_target_until_in_range", "return 1;", "return 2;"],
  ["combat_close_in", "min_range = attack_range * 0.5f;", "min_range = attack_range * 0.4f;"],
  ["combat_face_target", "r = turn_towards(&centre, true);", "r = turn_towards(&centre, false);"],
  ["combat_melee_attack", "dist *= 0.44444445f;", "dist *= 0.5f;"],
  ["combat_ranged_attack", "too_near = attack_range * 0.5f;", "too_near = attack_range * 0.6f;"],
  ["combat_follow_and_strike", "owner->combat.update(0);", "owner->combat.update(1);"],
  ["combat_close_strike", "add_attack(target, 1000);", "add_attack(target, 999);"],
  ["ai_score_support_targets", "score = 50.0f - frac * 100.0f;", "score = 60.0f - frac * 100.0f;"],
  ["choose_support_spell", "if (vitalize && hurt > 2)", "if (vitalize && hurt > 1)"],
  ["rate_spell_targets", "weight = 15.0f;", "weight = 16.0f;"],
  ["consider_blind_or_silence", "if (frand() < 0.7f)", "if (frand() < 0.6f)"],
  ["consider_area_spell", "if (r >= 0.9f)", "if (r >= 0.8f)"],
  ["consider_power_leech", "if (r < 0.9f)", "if (r < 0.8f)"],
  ["consider_death", "rating *= 1.5f;", "rating *= 1.6f;"],
  ["consider_poison", "if (r < 0.9f)", "if (r < 0.8f)"],
  ["consider_jade_beam", "if (frac > 0.25f) {", "if (frac > 0.3f) {"],
  ["consider_life_drain", "_unk690 + 1.0f) * 0.5f;", "_unk690 + 1.0f) * 0.6f;"],
  ["choose_offensive_spell", "if (fx_count_spells_1a_1d_4e() < 1)", "if (fx_count_spells_1a_1d_4e() < 2)"],
  ["combat_cast_frame", "if (elapsed > 7000) {", "if (elapsed > 6000) {"],
  ["alert_guards_of_target", "c->ai.add_attack(attacker, 2000);", "c->ai.add_attack(attacker, 2001);"],
  ["mode_combat_frame", "timer.GetElapsedTime() > 2500", "timer.GetElapsedTime() > 2400"],
];

// The four one-line think hooks have no definition line of their own (their body is on it): their text is searched
// from the top.
function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  const at = t.indexOf(from, def ? def.index : 0);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found${def ? " after the definition" : ""}`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libai_combat.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ai_combat", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ai_combat", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_AI_COMBAT"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ai_combat.cpp"), join(out, "rust_ai_combat.o"));
// Every function the glue defines except the shims (rs_cb_ac_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_ac_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ai_combat", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `ai_combat-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs: stubs.length };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs} stubs)`);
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ai_combat difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
