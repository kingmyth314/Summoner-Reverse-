// The differential test of the Rust port's ai_think module (2026-12-13, round 2; src/rust/notes/ai_think.md): all 32
// ported functions of the AI think unit on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ and answer from the world or a generator restarted at the same seed for
// both sides. See src/rust/pathfinding/src/ai_think/difftest.cpp. No game files.
//
//   node tools/rust-ai_think-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ai_think/difftest_root.rs). The unit is
// compiled with RUST_AI_THINK (its bodies become cpp_<name>), the glue modern/rust_ai_think.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a first
// link), as in tools/rust-ghost_rider-difftest.mjs (this file's model). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/ai_think-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ai_think-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_ai_think_0x4b5140.cpp");

// One deliberate change per tested function: [function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["group_assign_formation", "members[m]->ai.formation_slot = best + 1;", "members[m]->ai.formation_slot = best + 2;"],
  ["formation_slot_position", "case 4: side = 4.0f;", "case 4: side = 3.0f;"],
  ["ai_score_target", "rating *= 1.25f;", "rating *= 1.5f;"],
  ["retaliate_on_hit", "add_attack(a, 1000);", "add_attack(a, 999);"],
  ["pick_attack_target", "* 1.5f + 2.0f", "* 1.5f + 2.5f"],
  ["follow_repath", "target->size_radius() + 2.0f", "target->size_radius() + 2.5f"],
  ["follow_character", "len = 7.0f;", "len = 6.0f;"],
  ["goal_do_attack", "path_step = 0;", "path_step = 1;"],
  ["goal_do_follow", "return 1;", "return 2;"],
  ["goal_do_travel", "m->set_mode(AI_STATE_TRAVELING, AIS_TRAVEL_PATH);", "m->set_mode(AI_STATE_TRAVELING, AIS_TRAVEL_FOLLOW);"],
  ["goal_do_nothing", "return -1;", "return -2;"],
  ["goal_do_approach_party", "if (!(owner->flags & CF_COMBAT_READY))", "if (!(owner->flags & 0x400))"],
  ["goal_do_combat_mode", "emerge_move = -1;", "emerge_move = -2;"],
  ["goal_do_cast_spell", "mode_target = spell;", "mode_target = spell + 1;"],
  ["goal_do_cast_at_target", "target = target_handle;", "target = target_handle + 1;"],
  ["goal_do_cast_at_point", "cast_arg = layer;", "cast_arg = layer + 1;"],
  ["goal_do_move_to", "path_timer_a.SetTimeout(1000);", "path_timer_a.SetTimeout(1001);"],
  ["goal_do_move_to_timed", "wander_radius = arg;", "wander_radius = arg * 2.0f;"],
  ["goal_do_hide", "flags |= 2;", "flags |= 4;"],
  ["goal_do_sneak", "AIS_ENTER_SNEAKING);", "AIS_LEAVE_SNEAKING);"],
  ["goal_do_special_attack", "> 2.0f)", "> 2.5f)"],
  ["goal_do_pickup", "<= 2.25f", "<= 4.0f"],
  ["party_follow_think", "owner->set_speed_scale(t->speed_scale, false);", "owner->set_speed_scale(t->speed_scale, true);"],
  ["clear_target_and_idle", "priority = -1;", "priority = -2;"],
  ["ai_choose_attack_slot", "sign = second - best > 0 ? 1 : -1;", "sign = second - best > 0 ? -1 : 1;"],
  ["party_spread_attackers", "slot = list[i].slot + 0.75f;", "slot = list[i].slot + 0.7f;"],
  ["think_party_update", "owner->ai_add_goal9(&d, owner->layer, 5000, true);", "owner->ai_add_goal9(&d, owner->layer, 5001, true);"],
  ["think_idle", "void ai_state::think_idle() {}", "void ai_state::think_idle() { flags ^= 1; }"],
  ["think_travel_wait", "void ai_state::think_travel_wait() {}", "void ai_state::think_travel_wait() { flags ^= 1; }"],
  ["think_travel_escort", "void ai_state::think_travel_escort() {}", "void ai_state::think_travel_escort() { flags ^= 1; }"],
  ["think_combat", "void ai_state::think_combat() {}", "void ai_state::think_combat() { flags ^= 1; }"],
  ["think", "timer3c.SetTimeout(50);", "timer3c.SetTimeout(51);"],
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
const lib = join(out, "libai_think.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ai_think", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ai_think", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_AI_THINK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ai_think.cpp"), join(out, "rust_ai_think.o"));
// Every function the glue defines except the shims (rs_cb_at_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_at_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ai_think", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `ai_think-difftest${tag}.exe`);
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ai_think difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
