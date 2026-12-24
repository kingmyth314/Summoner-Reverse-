// The differential test of the Rust port's mp_shared module (2026-12-23, round 15; src/rust/notes/mp_shared.md): the 14 ported
// functions of the multiplayer units on random states, the C++ reference body against the Rust export, with stand-ins that log every
// call into other C++; and mp_stub's data (src/rust/pathfinding/src/mp_stub/data.rs) against the C++ units' tables and start values.
// See src/rust/pathfinding/src/mp_shared/difftest.cpp. No game files. Made from tools/rust-console_saves-difftest.mjs (round 12).
//
//   node tools/rust-mp_shared-difftest.mjs [--cases N (280000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control: the unit copied into the build folder with one deliberate change in NAME; the test must report
// differences for that function. --mutate all: every mutant; exit code 0 only if all were caught.
//
// The Rust module and mp_stub's data are compiled alone with rustc; the units with RUST_MP_SHARED (their bodies are cpp_<name>); the
// glue modern/rust_mp_shared.cpp with MP_SHARED_DIFFTEST gives the shims. Game functions and data nothing here defines are generated
// as stubs. Needs CLANG_DIR and rustc with the x86_64-pc-windows-gnullvm target. Output: build/mp_shared-difftest. It links an exe:
// run it through the build lock.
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
const out = join(repo, "build", "mp_shared-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp"), rsrc = join(repo, "src", "rust", "pathfinding", "src");
const G = (f) => join(src, "game", f);
const units = {
  charselect: G("new_charselect.cpp"), gamecreate: G("new_gamecreate.cpp"), gamelist: G("new_gamelist.cpp"), levelselect: G("new_levelselect.cpp"),
  pxochat: G("new_pxochat.cpp"), itemtrade: G("new_itemtrade.cpp"), multichat: G("new_multichat.cpp"), multisave: G("multisave.cpp"),
  mlayout: G("unnamed_mlayout_0x43f9d0.cpp"), mpmenus: G("unnamed_mpmenus_0x43eb00.cpp"), endgame: G("multiendgame.cpp"),
};
// One deliberate change per function: [unit, function, text in its body, replacement].
const MUTANTS = [
  ["charselect", "mp_charcreate_load_bitmaps", "if (i == 0 || i == 19)", "if (i == 0 || i == 18)"],
  ["gamecreate", "gamecreate_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale);"],
  ["gamelist", "gamelist_load_bitmaps", "progress_update(0);", ";"],
  ["levelselect", "mp_levelselect_load_bitmaps", "mp_levelselect_thumb_w = (int)(mp_levelselect_thumb_w * scale);", "mp_levelselect_thumb_w = (int)(mp_levelselect_thumb_w * scale + 0.5f);"],
  ["pxochat", "pxochat_load_bitmaps", "resolution_index != 2", "resolution_index != 1"],
  ["itemtrade", "itemtrade_load_bitmaps", "if (b->bitmap >= 0) {", "if (b->bitmap >= -1) {"],
  ["multichat", "chat_reset", "chat_input_mode = 0;", "chat_input_mode = 1;"],
  ["multisave", "pxo_read_config", "pxo_cfg.flags &= ~2;", "pxo_cfg.flags |= 2;"],
  ["mlayout", "monster_layout_save", "f.write_vector(&c->pos);", "f.write_vector((vector3 *)&c->orient);"],
  ["mlayout", "monster_layout_load", "_stricmp(c->instance->character->name, name)", "strcmp(c->instance->character->name, name)"],
  ["mlayout", "cmd_load_mlayout", "game_pause(0, 0);", "game_pause(1, 0);"],
  ["mlayout", "cmd_save_mlayout", "if (monster_layout_save(filename) < 0)", "if (monster_layout_save(filename) <= 0)"],
  ["mpmenus", "cmd_all_multi_levels", "All_multi_levels ^= 1;", "All_multi_levels = 1;"],
  ["endgame", "cmd_Multi_path_type", "command_argument_int <= 2", "command_argument_int <= 3"],
];
function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n"), def = new RegExp(`^(?:void|int) ${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index), end = t.indexOf("\n}\n", def.index);
  if (at < 0 || at > end) throw new Error(`mutant ${fn}: "${from}" not found in the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => { const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 }); if (r.status) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); } return r.stdout; };
const RF = ["--edition", "2021", "--target", RUST_TARGET, "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1"];
const lib = join(out, "libmp_shared.a"), dataObj = join(out, "stub_data.o");
tool(rustc, [...RF, "--crate-type", "staticlib", "--crate-name", "mp_shared_dt", "-o", lib, join(rsrc, "mp_shared", "difftest_root.rs")], "rustc");
tool(rustc, [...RF, "--crate-type", "rlib", "--emit", "obj", "--crate-name", "mp_stub_data", "-o", dataObj, join(rsrc, "mp_shared", "data_root.rs")], "rustc (data)");
const dnames = tool(join(CLANG, "llvm-nm.exe"), ["--defined-only", "--extern-only", "--format=posix", dataObj], "llvm-nm").split(/\r?\n/).map((l) => l.split(" ")[0]).filter((n) => /^[A-Za-z]\w*$/.test(n));
tool(join(CLANG, "llvm-objcopy.exe"), [...dnames.flatMap((n) => ["--redefine-sym", `${n}=stub_${n}`]), dataObj], "llvm-objcopy");

const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_MP_SHARED"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => { tool(join(CLANG, "clang++.exe"), [...base, ...extra.map((d) => `-D${d}`), "-c", u, "-o", obj], `compile ${u}`); return obj; };
const glueObj = compile(join(src, "modern", "rust_mp_shared.cpp"), join(out, "glue.o"), ["MP_SHARED_DIFFTEST"]);
const testObj = compile(join(rsrc, "mp_shared", "difftest.cpp"), join(out, "difftest.o"));
const cache = {};
function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => f.includes("mutant-") ? compile(f, join(out, `unit-${k}-mutant.o`)) : (cache[k] ??= compile(f, join(out, `unit-${k}.o`))));
  const exe = join(out, `mp_shared-difftest${tag}.exe`);
  // The test's stand-ins come first; the units also define functions of their own under those names (none today).
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, testObj, ...unitObjs, glueObj, dataObj, ...extra, lib], { encoding: "latin1", maxBuffer: 1 << 28 });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const isFn = (s) => s.startsWith("_Z") && !/^_ZTV|^_ZTI/.test(s) || /^(__imp_|rs_|exp_|modern_|rust_|repro_)/.test(s);
  const fns = stubs.filter(isFn), data = stubs.filter((s) => !isFn(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl\t%eax, %eax\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  tool(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], "stubs");
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`.slice(0, 6000)); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs, ${dnames.length} mp_stub data objects)`);
  if (args.includes("--no-run")) process.exit(0);
  const r = spawnSync(exe, [opt("--cases", "280000"), opt("--seed", "1")], { stdio: "inherit" });
  if (r.status == null || r.status > 1) console.error(`the test ended with ${r.status} ${r.signal ?? ""}`);
  process.exit(r.status ?? 1);
}
const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: file }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "28000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /total: \d+ cases, (\d+) differences/.exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
