// The differential test of the Rust port's boss_ai module (2026-12-14, round 3; src/rust/notes/boss_ai.md): the 57
// ported functions of game/boss_ai.cpp on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++ (the 171 per-boss functions generated into boss_ai/mocks.inc) and one
// deterministic generator for frand / SetRandomTimeout. See src/rust/pathfinding/src/boss_ai/difftest.cpp. No game
// files. Made from tools/rust-phoenix-difftest.mjs (the same build: the unit with RUST_BOSS_AI, the glue for the
// Rust's shims with its other functions renamed, stubs named by a first link).
//
//   node tools/rust-boss_ai-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn and prints one line per mutant; exit code 0 only if every mutant
// was caught. Output: build/boss_ai-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "boss_ai-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "boss_ai.cpp");
const harness = join(repo, "src", "rust", "pathfinding", "src", "boss_ai");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["boss_ai_unload", "tiger_unload(); break;", "serpent_unload(); break;"],
  ["boss_ai_load", "phoenix_boss_load(); break;", "ghost_rider_boss_load(); break;"],
  ["boss_ai_check_stage", "serpent_part_check_timeout();", ";"],
  ["boss_ai_idle_dispatch", "titus_ai_idle();", "pyrul_ai_idle();"],
  ["boss_ai_frame", "!= SPECIES_MACHIVAL", "!= SPECIES_TITUS"],
  ["boss_cast_special_dispatch", "return pyrul_cast_special(c, anim);", "return titus_cast_special(c, anim);"],
  ["boss_attack_trigger_dispatch", "SetTimeout(20000)", "SetTimeout(20001)"],
  ["boss_move_target_in_range", "move->range_max", "move->range_min"],
  ["boss_move_in_range_dispatch", "r > boss->distance_between_edges", "r >= boss->distance_between_edges"],
  ["boss_attack_stuns_dispatch", "return murod_oni_move_is_kick();", "return !murod_oni_move_is_kick();"],
  ["boss_attack_knocks_down_dispatch", "return giant_salamanka_move_knocks_down();", "return giant_salamanka_move_pushes();"],
  ["boss_get_threat_table", "return pyrul_threat_table;", "return titus_threat_table;"],
  ["boss_threat_decay", "* 0.1f", "* 0.11f"],
  ["boss_threat_add", "t->threat[2] += amount;", "t->threat[1] += amount;"],
  ["species_is_boss", "return true;", "return species != SPECIES_PYRUL;"],
  ["charinfo_boss_height", "return 8.0f;", "return 8.5f;"],
  ["charinfo_boss_radius", "return 1.8f;", "return 1.9f;"],
  ["boss_stage_attack_enabled_dispatch", "giant_salamanka_stage_attack_enabled(index)", "giant_salamanka_stage_attack_enabled(index + 1)"],
  ["boss_anim_remap_in", "ghost_anim_remap_in(c, anims)", "tiger_anim_remap_in(c, anims)"],
  ["boss_anim_remap_out", "phoenix_anim_remap_out(c, anims)", "ghost_anim_remap_out(c, anims)"],
  ["boss_turn_rate_override", "rate = -0.7f;", "rate = -0.75f;"],
  ["charinfo_index_from_species", "return i;", "return i + 1;"],
  ["boss_ensure_mount", "< 4.0f", "< 4.5f"],
  ["boss_mount_pick_flee_point", "if (len > best)", "if (len >= best)"],
  ["boss_release_mount", "30.0f, 0, 5000", "30.0f, 0, 5001"],
  ["boss_get_attack_move_id", "return machival_current_move->variation;", "return machival_current_move->spell;"],
  ["character_target_point_count", "if (phoenix_stage > 1)", "if (phoenix_stage > 2)"],
  ["boss_counter_hit_dispatch", "1000, NULL, NULL", "1001, NULL, NULL"],
  ["boss_set_ride_anims", "tiger_set_ride_anims(c)", "serpent_set_ride_anims(c)"],
  ["boss_script_hook_stub", "ghost_script_hook(c)", "tiger_script_hook(c)"],
  ["boss_set_foot_anims", "phoenix_set_foot_anims(c)", "ghost_set_foot_anims(c)"],
  ["boss_dismount_dispatch", "tiger_dismount(c)", "phoenix_dismount(c)"],
  ["boss_species_mounted_stage", "return ghost_stage == 1;", "return ghost_stage == 2;"],
  ["species_is_boss_b", "case SPECIES_EVIL_URATH:", "case SPECIES_LUMINAR:"],
  ["boss_ai_do_frame_hook", "tentacle_beast_frame_hook(c)", "luminar_frame_hook(c)"],
  ["boss_clear_current_move", "titus_current_move = NULL;", "pyrul_cur_move = NULL;"],
  ["boss_get_move_range", "attack_range = pyrul_move_range(owner);", "attack_range = titus_get_attack_reach(owner);"],
  ["boss_get_attack_range", "return phoenix_get_attack_range(c, out);", "return tiger_get_attack_range(c, out);"],
  ["serpent_part_on_hit", "return true;", "return false;"],
  ["character_is_serpent_part", "&& serpent_part_index(c))", "&& !serpent_part_index(c))"],
  ["boss_attack_test_dispatch", "titus_get_attack_kind(lc->owner) == 3", "titus_get_attack_kind(lc->owner) == 2"],
  ["boss_attack_resolve_dispatch", "murod_oni_get_attack_kind(lc->owner) == 4", "murod_oni_get_attack_kind(lc->owner) == 5"],
  ["character_is_not_boss", "return true;", "return false;"],
  ["boss_move_trigger_dispatch", "return tiger_move_trigger(c);", "return !tiger_move_trigger(c);"],
  ["character_uses_pathfinding", "case SPECIES_PYRUL:", "case SPECIES_MUROD:"],
  ["boss_hook_dispatch_51_c1", "return titus_hold_attack(boss, target);", "return luminar_hold_attack(boss, target);"],
  ["boss_threat_find", "return i;", "return i + 1;"],
  ["boss_target_filter_dispatch", "machival_filter_target(boss, t)", "murod_filter_target(boss, t)"],
  ["boss_target_list_build", "q._unk08 = 10;", "q._unk08 = 11;"],
  ["boss_target_list_pick", "w *= 1.2f;", "w *= 1.25f;"],
  ["rider_unlink_mount", "| 4;", "| 8;"],
  ["rand_int_range", "return lo + ", "return lo + 1 + "],
  ["rand_weighted_index", "if (r <= cum[i])", "if (r < cum[i])"],
  ["boss_rider_sound_timer_reset", "SetTimeout(0)", "SetTimeout(1)"],
  ["boss_rider_random_sound", "sound_play_3d_at(9, pos);", "sound_play_3d_at(10, pos);"],
  ["level_preload_effects", "effects_load_preload_rfx();", "effects_load_preload_rfx(); effects_load_preload_rfx();"],
  ["level_page_in_characters", "snd_load(1, 0);", "snd_load(2, 0);"],
  // Width mutants: one f64 evaluation of the 64-bit build rounded to f32 early (the trap of rust-port.md). Each must
  // be caught too, or the test could not see a Rust side that evaluates in f32.
  ["boss_threat_decay", "p->threat[0] -= owner->frametime * p->threat[0] * 0.1f;", "p->threat[0] -= (float)(owner->frametime * p->threat[0] * 0.1f);"],
  ["boss_threat_decay", "(1.0f / 60.0f)", "(float)(1.0f / 60.0f)"],
  ["boss_target_list_pick", "w = sum * 0.1f + 2.0f;", "w = (float)(sum * 0.1f) + 2.0f;"],
  ["boss_target_list_pick", "w -= table[t].threat[0] * 3.0f + table[t].threat[1];", "w -= (float)(table[t].threat[0] * 3.0f + table[t].threat[1]);"],
  ["boss_target_list_pick", "sum -= table[t].threat[1] + table[t].threat[0];", "sum -= (float)(table[t].threat[1] + table[t].threat[0]);"],
  ["rand_int_range", "(int)(frand() * (hi - lo))", "(int)(float)(frand() * (hi - lo))"],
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
const lib = join(out, "libboss_ai.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "boss_ai", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_BOSS_AI"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_boss_ai.cpp"), join(out, "rust_boss_ai.o"));
// Every function the glue defines except the shims (rs_cb_ba_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_ba_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));
// The functions the test mocks (difftest.cpp defines them): none may be left to a stub.
const mocked = (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", testObj], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `boss_ai-difftest${tag}.exe`);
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
  console.log(`built ${exe} (${stubs} stubs, ${fns} of them functions returning at once, never called by the tested code: build/boss_ai-difftest/stubs.txt)`);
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("boss_ai difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
