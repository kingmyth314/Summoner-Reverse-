// The differential test of the Rust port's serpent module (2026-12-14, round 3; src/rust/notes/serpent.md): all 45
// functions of the Serpent Rider unit on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ (floats as bits) and one deterministic generator for frand / rand /
// random_direction / rand_weighted_index / boss_target_list_pick. See src/rust/pathfinding/src/serpent/difftest.cpp. No
// game files.
//
//   node tools/rust-serpent-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (100,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/serpent/difftest_root.rs). The unit is
// compiled with RUST_SERPENT (its bodies become cpp_<name>), the glue modern/rust_serpent.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (named by a
// first link), as in tools/rust-phoenix-difftest.mjs; the stub list is written to the build folder, and none of the
// mocked functions may appear in it (checked). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm
// target. Output: build/serpent-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "serpent-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_serpent_0x495290.cpp");
const harness = join(repo, "src", "rust", "pathfinding", "src", "serpent");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["cmd_serpent_stage", "command_argument_int <= 3", "command_argument_int <= 2"],
  ["cmd_serpent_unlink", "c->flags |= CF_COMBAT_READY;", "c->flags |= 0;"],
  ["serpent_get_rider", "return living_from_handle(serpent_handle);", "return living_from_handle(serpent_part_handles[0]);"],
  ["cmd_serpent_solo", "serpent_set_solo(c);", "serpent_setup_anims(c);"],
  ["cmd_serpent_combat", "serpent_combat = true;", "serpent_combat = false;"],
  ["serpent_rider_set_flinch", "serpent.flinch_area[2] = serpent.flinch_area[1];", "serpent.flinch_area[2] = serpent.flinch_area[0];"],
  ["serpent_spawn_rider", "c->attachments[0].slot = 10;", "c->attachments[0].slot = 11;"],
  ["serpent_setup_anims", "\"tripped_liedown\"", "\"tripped_liedownx\""],
  ["serpent_deactivate_parts", "i < serpent_num_extra_parts + 1", "i < serpent_num_extra_parts"],
  ["serpent_boss_load", "serpent_attack_anim_f = 4;", "serpent_attack_anim_f = 5;"],
  ["serpent_check_stage", "frac < 0.5f", "frac < 0.45f"],
  ["serpent_unload", "serpent_boss_needs_setup = true;", "serpent_boss_needs_setup = false;"],
  ["serpent_anim_remap_in", "serpent.remap_slot[i] = 4;", "serpent.remap_slot[i] = 5;"],
  ["serpent_anim_remap_out", "set->weight[i] = serpent.remap_weight[i];", "set->weight[i] = 0.0f;"],
  ["serpent_seat_rider", "\"$sit\"", "\"$sat\""],
  ["serpent_ai_idle", "flags &= ~0x10;", "flags &= ~0x30;"],
  ["serpent_target_weight", "return 0.3f;", "return 0.31f;"],
  ["serpent_pick_target", "return rand_weighted_index(weights, count);", "return rand_weighted_index(weights, count - (count > 1));"],
  ["serpent_part_is_asleep", "> 10000", "> 9000"],
  ["serpent_part_is_busy", "(t->flags & SERPENT_TF_PARALYZED) || asleep", "(t->flags & SERPENT_TF_PARALYZED)"],
  ["serpent_part_is_busy_or_asleep", "(list[i].flags & SERPENT_TF_PARALYZED) || asleep", "(list[i].flags & SERPENT_TF_PARALYZED)"],
  ["serpent_timer_a_set_random", "+ lo);", "+ lo + 1);"],
  ["serpent_timer_b_set_random", "+ lo);", "+ hi);"],
  ["serpent_evaluate_target", "t->flags |= SERPENT_TF_BEHIND;", "t->flags |= SERPENT_TF_WHIP;"],
  ["serpent_choose_attack", "serpent_part_move[idx] = 0xbc;", "serpent_part_move[idx] = 0xbd;"],
  ["serpent_wander_update", "serpent_timer_b_set_random(5000, 10000);", "serpent_timer_b_set_random(5000, 10001);"],
  ["serpent_illusion_freeze_party", "g->timer.SetTimeout(0);", "g->timer.SetTimeout(1);"],
  ["serpent_illusion_start", "* 255 / 1000", "* 254 / 1000"],
  ["serpent_illusion_update", "a += (rem - 300) * a / -1000;", "a += (rem - 300) * a / -999;"],
  ["serpent_place_parts", "< 6.25f", "< 6.0f"],
  ["serpent_wander_start", "> 49.0f", "> 48.0f"],
  ["serpent_part_update_alpha", "? 230 : 255", "? 231 : 255"],
  ["serpent_ai_frame", "attack_range = 1.5f;", "attack_range = 1.6f;"],
  ["serpent_part_index", "idx = 0;", "idx = 1;"],
  ["boss_part_deactivate", "c->flags |= CF_UNTARGETABLE | CF_HIDDEN;", "c->flags |= CF_HIDDEN;"],
  ["serpent_part_check_timeout", "!(owner->flags & CF_HIDDEN)", "(owner->flags & CF_HIDDEN)"],
  ["serpent_set_foot_anims", "serpent_target_stage = 3;", "serpent_target_stage = 2;"],
  ["serpent_script_hook", "{\n}", "{\n    c->flags ^= 1;\n}"],
  ["serpent_dismount", "m->ai.target = -1;", "m->ai.target = -2;"],
  ["serpent_set_ride_anims", "serpent_has_rider = true;", "serpent_has_rider = false;"],
  ["serpent_set_cutscene_walk_anim", "c->anim_ready_hurt = anim;", "c->anim_ready_hurt = anim + 1;"],
  ["serpent_whip_test", "> serpent_attack_table[2][0].cos_max_angle", "> serpent_attack_table[2][0].cos_max_angle + 0.01f"],
  ["serpent_whip_resolve_hit", "i < serpent_whip_hit_count", "i < serpent_whip_hit_count - 1"],
  ["serpent_move_in_range", "idx < SERPENT_MAX_PARTS", "idx < 1"],
  ["serpent_set_solo", "p->obj_flags = (p->obj_flags & ~1) | 4;", "p->obj_flags = (p->obj_flags & ~1) | 5;"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Each must
  // be caught too, or the test could not see a Rust side that evaluates in f32.
  ["serpent_timer_a_set_random", "(int)(frand() * (hi - lo))", "(int)(float)(frand() * (hi - lo))"],
  ["serpent_illusion_start", "(int)(owner->instance->get_anim_length(0) * -1000.0f)",
   "(int)(float)(owner->instance->get_anim_length(0) * -1000.0f)"],
  // More of the unsure serpent_choose_attack, one per branch family, and the FIXED_BUILD G213 line.
  ["serpent_choose_attack", "asleep = serpent_part_is_asleep(list, cur);\n#else", "asleep = serpent_part_is_asleep(list, asleep);\n#else"],
  ["serpent_choose_attack", "frand() >= 0.3f", "frand() >= 0.35f"],
  ["serpent_choose_attack", "count_attackers() > 1", "count_attackers() > 2"],
  ["serpent_choose_attack", "serpent_part_move[idx] = 0xba;", "serpent_part_move[idx] = 0xbb;"],
  ["serpent_choose_attack", "n > 1 && frand() < 0.9f", "n > 2 && frand() < 0.9f"],
  ["serpent_choose_attack", "frand() >= 0.85f", "frand() >= 0.8f"],
  ["serpent_choose_attack", "serpent_part_move[idx] = serpent_attack_anim_e;", "serpent_part_move[idx] = serpent_attack_anim_a;"],
  ["serpent_choose_attack", "weights[0] = 5.0f;", "weights[0] = 4.0f;"],
  ["serpent_choose_attack", "*busy_slot = &serpent_attack_table[2][2];", "*busy_slot = &serpent_attack_table[2][1];"],
  ["serpent_choose_attack", "serpent_part_attack_count[idx] < 2 && frand() > 0.5f && serpent_part_is_busy_or_asleep",
   "serpent_part_attack_count[idx] < 3 && frand() > 0.5f && serpent_part_is_busy_or_asleep"],
];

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
const lib = join(out, "libserpent.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "serpent", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SERPENT"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_serpent.cpp"), join(out, "rust_serpent.o"));
// Every function the glue defines except the shims (rs_cb_sp_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_sp_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `serpent-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const clash = stubs.filter((s) => mocked.includes(s));
  if (clash.length) { console.error(`mocked functions left to stubs: ${clash.join(", ")}`); process.exit(1); }
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.txt`), stubs.join("\n") + "\n");
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs: stubs.length, fns: fns.length };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs, fns } = build(unitPath, "");
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/serpent-difftest/stubs.txt)`);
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
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("serpent difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
