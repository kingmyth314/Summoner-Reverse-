// The differential test of the Rust port's player module (2026-12-14, round 3; src/rust/notes/player.md): all 23
// ported functions of the party unit (game/player.cpp) on random fake worlds, the C++ reference body against the Rust
// export, with mocks that log every call into other C++. See src/rust/pathfinding/src/player/difftest.cpp.
// No game files.
//
//   node tools/rust-player-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--check-glue]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// Built as tools/rust-party_inventory-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/player/difftest_root.rs); the unit with RUST_PLAYER (its bodies become cpp_<name>, the
// members Player_pl_cpp::cpp_<name>); the glue modern/rust_player.cpp for the Rust's shims, its other functions
// renamed (llvm-objcopy --redefine-sym) so the test's public names, which call the C++ bodies, win; game functions
// and data nothing here defines generated as stubs (named by a first link). The unit and the glue are compiled with
// -Datexit=difftest_atexit, so the test sees party_lists_init's registration and can call the C++
// party_lists_atexit_cleanup (static in the unit) through it. Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/player-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "player-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "player.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["cmd_max_skills", "Max_skills ^= 1;", "Max_skills = 1;"],
  ["player_alloc_slot", "p->handle = -1;", "p->handle = 0;"],
  ["player_clear_handle_of", "p->handle = -1;", "p->handle = -2;"],
  ["party_remove_player", "if (delete_obj == true) {", "if (delete_obj != true) {"],
  ["party_remove_all", "mp->object = NULL;", "mp->object = mp->object;"],
  ["input_reset", "player_input[1] = 0;", "player_input[1] = 1;"],
  ["set_ai_control", "if (on)", "if (!on)"],
  ["create", "if (i > 2)", "if (i > 3)"],
  ["make_leader", "flags = (flags & ~PF_HOLD) | PF_LEADER;", "flags = flags | PF_LEADER;"],
  ["drop_leader", "flags |= PF_HOLD;", "flags |= PF_SUMMON;"],
  ["is_leader", "if (flags & PF_LEADER)", "if (flags & PF_HOLD)"],
  ["skill_unlocked", "(skill == 0x16 || skill == 0x17)", "(skill == 0x16)"],
  ["skill_unlocked_at_level", "if (skill == 2)", "if (skill == 1)"],
  ["init_from_character", "skill_points = 0;", "skill_points = 1;"],
  ["party_lists_init", "party_lists_initialized = true;", "party_lists_initialized = false;"],
  ["party_lists_atexit_cleanup", "party_remove_player(p, true);", "party_remove_player(p, false);"],
  ["party_set_leader", "hud_target_mode = -1;", "hud_target_mode = -2;"],
  ["player_from_handle", "return p;", "return p->next;"],
  ["player_start_skill_cooldown", "recovery * 1000", "recovery * 100"],
  ["party_remove_member", "c->flags |= CF_LEFT_PARTY;", "c->flags |= CF_HIDDEN;"],
  ["party_add_member", "c->ap = (short)c->get_max_stat(1);", "c->ap = (short)c->get_max_stat(0);"],
  ["party_sort_by_species", "case SPECIES_FLECE:    i = 1;", "case SPECIES_FLECE:    i = 2;"],
  ["party_count_active", "count++;", "count += 2;"],
];
// The difftest's names of the members (its report prints Player::<name>).
const REPORT = (fn) => ["input_reset", "set_ai_control", "create", "make_leader", "drop_leader", "is_leader", "skill_unlocked",
  "skill_unlocked_at_level", "init_from_character"].includes(fn) ? `Player::${fn}` : fn;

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
const lib = join(out, "libplayer.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "player", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "player", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_PLAYER"].map((d) => `-D${d}`),
  "-Datexit=difftest_atexit",
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
// --check-glue: the glue's check wrappers (RUST_PLAYER_CHECK) are linked with their public names and the test calls
// those as its "Rust side" (difftest.cpp, PL_CHECK_GLUE): each must leave the C++ result and state, and count no
// difference. The call log is not compared in that mode.
const checkGlue = args.includes("--check-glue");
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_player.cpp"), join(out, checkGlue ? "rust_player-check.o" : "rust_player.o"),
  checkGlue ? ["-DRUST_PLAYER_CHECK"] : []);
// Every function the glue defines except the shims (rs_cb_pl_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_pl_") && !checkGlue).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "player", "difftest.cpp"), join(out, checkGlue ? "difftest-check.o" : "difftest.o"),
  checkGlue ? ["-DPL_CHECK_GLUE"] : []);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `player-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const name = REPORT(m[0]).replace(/[:]/g, "\\:");
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("player difftest")) || "");
  // --check-glue: the C++ side is the mutant and so is the wrapper's result; the mutant shows as the wrappers' own count.
  const glue = /check wrappers counted (\d+) differences/.exec(r.stdout || "");
  const caught = checkGlue ? glue && Number(glue[1]) > 0 : row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${checkGlue ? `check wrappers counted ${glue ? glue[1] : "?"} differences` : row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total && !checkGlue ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
