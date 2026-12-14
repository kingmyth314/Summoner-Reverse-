// The differential test of the Rust port's gametarget module (2026-12-13, round 2; src/rust/notes/gametarget.md): all
// 23 functions of game/gametarget.cpp (the world mouse) on random fake worlds, the C++ reference body against the Rust
// export, with stand-ins that log every call into other C++ and answer from a hash of the case and the call's place.
// See src/rust/pathfinding/src/gametarget/difftest.cpp. No game files. Made from tools/rust-ghost_rider-difftest.mjs.
//
//   node tools/rust-gametarget-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/gametarget/difftest_root.rs). The unit is
// compiled with RUST_GAMETARGET (its bodies become cpp_<name>), the glue modern/rust_gametarget.cpp for the Rust's
// shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a first link), as in
// tools/rust-khosani_lab-difftest.mjs. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm
// target. Output: build/gametarget-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "gametarget-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "gametarget.cpp");

// One deliberate change per tested function: [function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["world_pick_set_skill_filter", "if (skill == 0x26)", "if (skill == 0x27)"],
  ["world_pick_clear_filter", "world_pick_filter = NULL;", "world_pick_filter = world_pick_default_filter;"],
  ["party_order_attack", "c->ai.add_attack(target, DIRECT_ORDER);", "c->ai.add_attack(target, DIRECT_ORDER - 1);"],
  ["character_can_talk_to", "< 5.0f))", "< 4.0f))"],
  ["world_tint_gold_object", "world_tint_gold[0], world_tint_gold[1], world_tint_gold[2]", "world_tint_gold[0], world_tint_gold[1], world_tint_gold[1]"],
  ["world_hover_tint_object", "(pb + 1.0f) * b * 0.5f", "(pb + 1.0f) * b * 0.25f"],
  ["object_open_pickup", "interface_set_screen(4, &open);", "interface_set_screen(5, &open);"],
  ["world_pick_lobj", "best = h.t;", "best = h.t * 2.0f;"],
  ["world_pick_reset", "world_pick_lobj_counter = 3;", "world_pick_lobj_counter = 2;"],
  ["world_pick_debug_hook", "{\n}", "{\n    world_click_handled = !world_click_handled;\n}"],
  ["world_mouse_frame", "if (++world_pick_lobj_counter >= 3) {", "if (++world_pick_lobj_counter >= 2) {"],
  ["world_hover_tint_character", "(pr + 1.0f) * r * 0.5f", "(pr + 1.0f) * r * 0.25f"],
  ["world_pick_under_mouse", "speed = dist * 0.25f;", "speed = dist * 0.5f;"],
  ["world_mouse_hover_target", "if (d.len_sq() <= 9.0f) {", "if (d.len_sq() <= 8.0f) {"],
  ["world_pick_ground_point", "scale = pick_min(pick_max(scale, 0.05f), 1.0f);", "scale = pick_min(pick_max(scale, 0.06f), 1.0f);"],
  ["world_click_move", "*pos += back * 1.5f;", "*pos += back * 1.25f;"],
  ["object_try_unlock_or_open", "sound_play_2d(6, 1.0f);", "sound_play_2d(7, 1.0f);"],
  ["container_examine", "if (lc_entries[i].gold > 1) {", "if (lc_entries[i].gold > 2) {"],
  ["player_talk_to", "game_flags |= 0x100;", "game_flags |= 0x200;"],
  ["pick_test_character", "r = 2.0f;", "r = 2.5f;"],
  ["chain_attack_select", "chain_attack_timer.SetTimeout(1000);", "chain_attack_timer.SetTimeout(999);"],
  ["object_use_container", "world_interact_kind = 0;", "world_interact_kind = 1;"],
  ["hud_set_timed_highlight", "gold_highlight_timer.SetTimeout(5000);", "gold_highlight_timer.SetTimeout(5001);"],
];

function mutate(text, [fn, from, to]) {
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(text.replace(/\r\n/g, "\n"));
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const t = text.replace(/\r\n/g, "\n");
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libgametarget.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "gametarget", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "gametarget", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GAMETARGET"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_gametarget.cpp"), join(out, "rust_gametarget.o"));
// Every function the glue defines except the shims (rs_cb_gt_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_gt_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "gametarget", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `gametarget-difftest${tag}.exe`);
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
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("gametarget difftest")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
