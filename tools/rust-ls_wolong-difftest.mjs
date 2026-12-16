// The differential test of the Rust port's ls_wolong module (round 6, 2026-12-16; src/rust/notes/ls_wolong.md): the
// Wolong, Liangshan and Jade Temple level scripts (game/level_script_wolong.cpp, level_script_wolong2.cpp,
// level_script_wolong_caverns.cpp, level_script_liangshan.cpp, level_script_jadetemple.cpp) against the Rust, on
// logging mocks of every game function they call (src/rust/pathfinding/src/ls_wolong/tracetest.cpp): per case a
// random start state, one hook or cutscene end on each side with the same seeded world; the call logs (names,
// arguments, order), the return values and the end states must be equal. No game files.
//
//   node tools/rust-ls_wolong-difftest.mjs [--cases N (100000)] [--seed S (1)] [--naive] [--no-run]
//   node tools/rust-ls_wolong-difftest.mjs --mutate NAME|all [--cases N (20000)]
//
// --naive builds the Rust with `--cfg lsw_naive` (the traps' squared distance compared in double without the rounding to
// float at len_sq's return, the reading of the object's folded compare), the negative control of the one float test: it
// must report differences.
// --mutate NAME: the per-function negative control. The C++ unit is copied into the build folder with one deliberate
// one-line change in that function (never in the source tree) and the test must report differences. --mutate all runs
// every mutant in turn and prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ls_wolong/difftest_root.rs), so the test links
// none of the other modules. Game functions and data the units and the glue refer to but the test does not mock are
// generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm
// target. Output: build/ls_wolong-difftest.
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
const naive = args.includes("--naive");
const mutateArg = opt("--mutate");
const out = join(repo, "build", "ls_wolong-difftest" + (naive ? "-naive" : ""));
mkdirSync(out, { recursive: true });

const src = join(repo, "src", "decomp");
const UNITS = {
  W: join(src, "game", "level_script_wolong.cpp"),
  W2: join(src, "game", "level_script_wolong2.cpp"),
  WC: join(src, "game", "level_script_wolong_caverns.cpp"),
  LI: join(src, "game", "level_script_liangshan.cpp"),
  JT: join(src, "game", "level_script_jadetemple.cpp"),
};

// [name, unit, the function's definition line, text in its body, replacement]: the replacement goes on the first match
// after the definition line (the line followed by "{" on the next line).
const MUTANTS = [
  ["wolong_init", "W", "void ls_wolong_init()", "game_stage_set(0xa)", "game_stage_set(0xb)"],
  ["wolong_frame", "W", "void ls_wolong_frame()", "level_entry_point = 3;", "level_entry_point = 4;"],
  ["wolong_use", "W", "char ls_wolong_use(const char *name)", "5.0f)", "6.0f)"],
  ["wolong_action", "W", "void ls_wolong_action(dialogue_action *action)", "ls_wolong_place_pending = true;", "ls_wolong_place_pending = false;"],
  ["w2_fight1_won", "W2", "void lsf_wolong2_fight1_won()", "(\"Jade Temple Soldier#LT\", 2)", "(\"Jade Temple Soldier#LT\", 3)"],
  ["w2_fight2_won", "W2", "void lsf_wolong2_fight2_won()", "(\"Jade Temple Soldier#2\", 2)", "(\"Jade Temple Soldier#2\", 1)"],
  ["w2_fight3_won", "W2", "void lsf_wolong2_fight3_won()", "(\"Jade Temple Soldier#LT\", 4)", "(\"Jade Temple Soldier#LT\", 5)"],
  ["w2_fight4_won", "W2", "void lsf_wolong2_fight4_won()", "(\"Jade Temple Soldier#3\", 4)", "(\"Jade Temple Soldier#3\", 3)"],
  ["w2_reinforcements", "W2", "void ls_wolong2_reinforcements()", "(\"Jade Temple Soldier#5\", 1)", "(\"Jade Temple Soldier#5\", 2)"],
  ["w2_force_recruit", "W2", "void ls_wolong2_force_recruit()", "level_script_event_active = true;", "level_script_event_active = false;"],
  ["w2_pijian_intro", "W2", "void lsf_wolong2_pijian_intro()", "(\"Pijian\", 15.0f)", "(\"Pijian\", 16.0f)"],
  ["w2_pijian_death_cs_end", "W2", "void ls_wolong2_pijian_death_cs_end()", "(\"Aoqi#npc\", 1)", "(\"Aoqi#npc\", 2)"],
  ["w2_pijian_intro_cs_end", "W2", "void ls_wolong2_pijian_intro_cs_end()", "music_play(music, true);", "music_play(music, false);"],
  ["w2_force_alert", "W2", "void ls_wolong2_force_alert()", "(\"$npc004\", 4.0f)", "(\"$npc004\", 5.0f)"],
  ["w2_force_alert_action", "W2", "void ls_wolong2_force_alert_action(dialogue_action *action)", "\"wolong2_charge\", false", "\"wolong2_charge\", true"],
  ["w2_init", "W2", "void ls_wolong2_init()", "game_stage_set(0xc)", "game_stage_set(0xb)"],
  ["w2_frame", "W2", "void ls_wolong2_frame()", "level_entry_point = 2;", "level_entry_point = 3;"],
  ["w2_action", "W2", "void ls_wolong2_action(dialogue_action *action)", "ls_wolong2_force_alert_action(action);", ";"],
  ["w2_use", "W2", "char ls_wolong2_use(const char *name)", "563)", "561)"],
  ["wc_init", "WC", "void ls_wolongcaverns_init()", "ls_wolongcaverns_ptrap_fx = -1;", "ls_wolongcaverns_ptrap_fx = -2;"],
  ["wc_update_triggers", "WC", "void ls_wolongcaverns_update_triggers()", "level_trigger_set_exit(\"wolong2\", \"wolong2_v2\");", "level_trigger_set_exit(\"wolong2\", \"wolong2\");"],
  ["wc_frame", "WC", "void ls_wolongcaverns_frame()", "ls_wolongcaverns_demilich_sequence();", ";"],
  ["wc_trap1_frame", "WC", "void ls_wolongcaverns_trap1_frame()", "d.len_sq() < 9.0f", "d.len_sq() < 9.5f"],
  ["wc_trap1_fire", "WC", "void ls_wolongcaverns_trap1_fire()", "add_hp(-140.0f", "add_hp(-141.0f"],
  ["wc_ptrap_frame", "WC", "void ls_wolongcaverns_ptrap_frame()", "d.len_sq() < 4.0f", "d.len_sq() < 4.5f"],
  ["wc_ptrap_fire", "WC", "void ls_wolongcaverns_ptrap_fire()", "add_hp(-15.0f", "add_hp(-16.0f"],
  ["wc_demilich_sequence", "WC", "void ls_wolongcaverns_demilich_sequence()", "timer.SetTimeout(500);", "timer.SetTimeout(501);"],
  ["wc_nali_used", "WC", "void lsf_wc_nali_used()", "script_eleh_strip_party_gear(false);", "script_eleh_strip_party_gear(true);"],
  ["wc_plants_remark", "WC", "void ls_wolongcaverns_plants_remark()", "6.0f)", "7.0f)"],
  ["wc_action", "WC", "void ls_wolongcaverns_action(dialogue_action *action)", "ls_wolongcaverns_demilich_step = 2;", "ls_wolongcaverns_demilich_step = 3;"],
  ["wc_use", "WC", "char ls_wolongcaverns_use(const char *name)", "(\"Door01\", true)", "(\"Door01\", false)"],
  ["wc_trap2_fire", "WC", "void ls_wolongcaverns_trap2_fire()", "d.len_sq() < 16.0f", "d.len_sq() < 17.0f"],
  ["li_init", "LI", "void ls_liangshan_init()", "game_stage_set(0xd);", "game_stage_set(0xc);"],
  ["li_frame", "LI", "void ls_liangshan_frame()", "(\"Wounded Soldier\", 8.0f)", "(\"Wounded Soldier\", 9.0f)"],
  ["li_pit_comment", "LI", "void lsf_liangshan_flag_pit_comment()", "\"$pit\", 3.0f", "\"$pit\", 3.5f"],
  ["li_stone_comment", "LI", "void lsf_liangshan_flag_stone_comment()", "\"$stone\", 3.0f", "\"$stone\", 3.5f"],
  ["li_village_comment", "LI", "void lsf_liangshan_flag_village_comment()", "\"$village\", 3.0f", "\"$village\", 3.5f"],
  ["li_lair_comment", "LI", "void lsf_liangshan_flag_lair_comment()", "\"$lair\", 3.0f", "\"$lair\", 3.5f"],
  ["li_shrine_comment", "LI", "void lsf_liangshan_flag_shrine_comment()", "\"$shrine\", 3.0f", "\"$shrine\", 3.5f"],
  ["li_grave_comment", "LI", "void lsf_liangshan_flag_grave_comment()", "\"$grave\", 3.0f", "\"$grave\", 3.5f"],
  ["li_noise_comment", "LI", "void lsf_liangshan_flag_noise_comment()", "\"$noise\", 3.0f", "\"$noise\", 3.5f"],
  ["li_bones_comment", "LI", "void lsf_liangshan_flag_bones_comment()", "\"$bones\", 3.0f", "\"$bones\", 3.5f"],
  ["li_wave2", "LI", "void lsf_liangshan_flag_wave2()", "(\"Orenian Soldier#w2b\");", "(\"Orenian Soldier#w2x\");"],
  ["li_wave3", "LI", "void lsf_liangshan_flag_wave3()", "(\"Orenian Mage#w3\");", "(\"Orenian Mage#w4\");"],
  ["li_wave4", "LI", "void lsf_liangshan_flag_wave4()", "(\"General Wentao#w4\");", "(\"General Wentao#w5\");"],
  ["li_finished_quest", "LI", "void lsf_liangshan_flag_finished_quest()", "(\"Guardian of the Shrine\", 2)", "(\"Guardian of the Shrine\", 3)"],
  ["li_poison_check", "LI", "void ls_liangshan_poison_check()", "(\"$poison5\", 13.0f)", "(\"$poison5\", 14.0f)"],
  ["li_serp_phnx_intro_cs_end", "LI", "void ls_liangshan_serp_phnx_intro_cs_end()", "(\"Phoenix Rider#1\");", "(\"Phoenix Rider#2\");"],
  ["li_intro", "LI", "void lsf_li_intro()", "\"Liangshan-Narrative\"", "\"Liangshan-Narrative2\""],
  ["li_action", "LI", "void ls_liangshan_action(dialogue_action *action)", "(\"Piaobo#Oni\", 1)", "(\"Piaobo#Oni\", 2)"],
  ["li_start_wave1", "LI", "void ls_liangshan_start_wave1()", "(\"Orenian Soldier#w1\");", "(\"Orenian Soldier#w0\");"],
  ["li_use", "LI", "char ls_liangshan_use(const char *name)", "517)", "516)"],
  ["jt_init", "JT", "void ls_jadetemple_init()", "game_stage_set(0xe);", "game_stage_set(0xf);"],
  ["jt_frame", "JT", "void ls_jadetemple_frame()", "ls_jadetemple_place_pending = false;", "ls_jadetemple_place_pending = true;"],
  ["jt_tg_intro", "JT", "void lsf_tg_intro()", "\"$tgtrigger\", 24.0f", "\"$tgtrigger\", 25.0f"],
  ["jt_tiger_ghost_intro_cs_end", "JT", "void ls_jadetemple_tiger_ghost_intro_cs_end()", "level_script_event_active = true;", "level_script_event_active = false;"],
  ["jt_tiger2_dead", "JT", "void lsf_tiger2_dead()", "gr_fade_out(5000);", "gr_fade_out(5001);"],
  ["jt_murod_intro", "JT", "void lsf_murod_intro()", "\"$murodtrigger\", 8.0f", "\"$murodtrigger\", 9.0f"],
  ["jt_murod_intro_cs_end", "JT", "void ls_jadetemple_murod_intro_cs_end()", "script_npc_send_go(\"Murod\");", "script_npc_send_go(\"Murod2\");"],
  ["jt_murod_trans_cs_end", "JT", "void ls_jadetemple_murod_trans_cs_end()", "(\"Murod Oni\", 1)", "(\"Murod Oni\", 2)"],
  ["jt_murod_death_cs_end", "JT", "void ls_jadetemple_murod_death_cs_end()", "(\"Gongji\", 1)", "(\"Gongji\", 2)"],
  ["jt_finish", "JT", "void ls_jadetemple_finish()", "level_entry_point = 1;", "level_entry_point = 2;"],
  ["jt_action", "JT", "void ls_jadetemple_action(dialogue_action *action)", "three dragon scales.#3\", true", "three dragon scales.#3\", false"],
  ["jt_lose_item (inline in jt_action)", "JT", "static inline void jt_lose_item(const char *name, char *line)", "party_inventory[slot].count--;", "party_inventory[slot].count -= 2;"],
];

function mutate(text, [name, , def, from, to]) {
  const d = text.indexOf("\n" + def + "\n{");
  if (d < 0) throw new Error(`mutant ${name}: definition not found: ${def}`);
  const i = text.indexOf(from, d);
  const next = text.indexOf("\n}\n", d);
  if (i < 0 || i > next) throw new Error(`mutant ${name}: text not found in the function: ${from}`);
  return text.slice(0, i) + to + text.slice(i + from.length);
}

// rustc sits next to cargo.
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libls_wolong.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ls_wolong", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", ...(naive ? ["--cfg", "lsw_naive"] : []),
  "-o", lib, join(repo, "src", "rust", "pathfinding", "src", "ls_wolong", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LS_WOLONG", "RUST_LS_WOLONG_CHECK"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
function compile(u, obj) {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
}
const objFor = (u) => join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
const base = {};
for (const [k, u] of Object.entries(UNITS)) base[k] = compile(u, objFor(u));
const others = [compile(join(src, "modern", "rust_ls_wolong.cpp"), join(out, "rust_ls_wolong.o")),
  compile(join(repo, "src", "rust", "pathfinding", "src", "ls_wolong", "tracetest.cpp"), join(out, "tracetest.o"))];

// Stubs for every symbol nothing here defines: a first link without them names the undefined symbols; functions
// (_Z..) become a `ret` each, data 64 KiB of zeros each.
const exe = join(out, "ls_wolong-tracetest.exe");
const link = (objs, extra, target = exe) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", target, ...objs, ...extra, lib], { encoding: "latin1" });
const allBase = () => [...Object.values(base), ...others];
const l0 = link(allBase(), ["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
writeFileSync(join(out, "stubs.s"), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
  "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
const so = join(out, "stubs.o");
const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, "stubs.s"), "-o", so], { encoding: "latin1" });
if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
console.log(`stubs: ${fns.length} functions (${fns.join(" ") || "none"}), ${data.length} data (${data.join(" ")})`);

if (!mutateArg) {
  const l = link(allBase(), [so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

// The mutants.
const list = mutateArg === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mutateArg);
if (!list.length) { console.error(`no mutant ${mutateArg}; names: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const unit = UNITS[m[1]];
  const text = readFileSync(unit, "latin1").replace(/\r\n/g, "\n");   // some units are CRLF in the checkout
  const mutated = join(out, "mutant_" + unit.replace(/^.*[\\/]/, ""));
  writeFileSync(mutated, mutate(text, m), "latin1");
  const obj = compile(mutated, join(out, "mutant.o"));
  const objs = [...Object.entries(base).map(([k, o]) => (k === m[1] ? obj : o)), ...others];
  const mexe = join(out, "ls_wolong-mutant.exe");
  const l = link(objs, [so], mexe);
  if (l.status) { console.error(`link failed (${m[0]})\n${l.stdout}${l.stderr}`); process.exit(1); }
  const r = spawnSync(mexe, [opt("--cases", "20000"), opt("--seed", "1")], { encoding: "latin1" });
  const line = (r.stdout.match(/^ls_wolong trace test .*$/m) || ["(no summary)"])[0];
  const d = +((line.match(/: (\d+) differences/) || [0, 0])[1]);
  if (!d) missed++;
  console.log(`mutant ${m[0].padEnd(36)} ${d ? "caught" : "MISSED"}: ${d} differences`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
