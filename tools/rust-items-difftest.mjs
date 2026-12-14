// The differential test of the Rust port's items module (2026-12-14, round 3; src/rust/notes/items.md): all 29 ported
// functions of game/items.cpp on random fake worlds, the C++ reference body against the Rust export, with mocks that
// log every call into other C++. See src/rust/pathfinding/src/items/difftest.cpp. No game files.
//
//   node tools/rust-items-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--check-glue]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// --check-glue: the glue compiled with RUST_ITEMS_CHECK keeps its public names and the test's "Rust side" calls them,
// so each case runs the real check wrapper (snapshot, Rust, restore, C++, compare) against the C++ body alone. With
// --mutate the C++ side is the mutant, and a mutant shows as the wrappers' own difference count (the trace-only
// functions are expected NOT CAUGHT there).
//
// Built as tools/rust-party_inventory-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/items/difftest_root.rs); the unit with RUST_ITEMS (its bodies become cpp_<name>); the glue
// modern/rust_items.cpp for the Rust's shims, its other functions renamed (llvm-objcopy --redefine-sym) so the test's
// public names, which call the C++ bodies, win; game functions nothing here calls generated as stubs (named by a
// first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/items-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "items-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "items.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["items_init", "items_table_checksum = 0;", "items_table_checksum = 1;"],
  ["item_types_free", "item_types[i].mesh = NULL;", "item_types[i].mesh = item_types[i].mesh;"],
  ["item_types_reset_identified", "item_types[i].flags &= ~ITF_NOT_IDENTIFIED;", "item_types[i].flags &= ~ITF_NO_DESTROY;"],
  ["items_init_pool", "items_num_allocated = 0;", "items_num_allocated = 1;"],
  ["item_free", "items_num_allocated--;", "items_num_allocated -= 2;"],
  ["item_create", "if (type < 0 || type >= MAX_ITEM_TYPES)", "if (type < 1 || type >= MAX_ITEM_TYPES)"],
  ["item_create_by_name", "return item_create(type);", "return item_create(type + 1);"],
  ["item_create_weapon", "item->charges = 0;", "item->charges = 1;"],
  ["item_alloc", "item->_unk0c = -1;", "item->_unk0c = -2;"],
  ["item_create_armor", "item->charges = 0;", "item->charges = 1;"],
  ["item_create_misc", "item->charges = 0;", "item->charges = 1;"],
  ["item_create_misc_by_name", "return item_create_misc(type);", "return item_create_misc(type + 1);"],
  ["item_type_find", "return i;", "return i + 1;"],
  ["item_type_find_by_hash", "return i;", "return i + 1;"],
  ["weapon_is_ranged", "w->flags & 1", "w->flags & 2"],
  ["item_type_is_stackable", "ce->max_charges > 1", "ce->max_charges > 2"],
  ["character_can_equip_item", "return character_meets_item_requirements(", "return !character_meets_item_requirements("],
  ["character_meets_item_requirements", "c->get_skill(type->weapon_skill) <= 0.0f", "c->get_skill(type->weapon_skill) < 0.0f"],
  ["item_can_destroy", "ITF_NO_DESTROY", "ITF_SHADOW"],
  ["item_is_identified", "return !(item->type->flags & ITF_NOT_IDENTIFIED);", "return !(item->type->flags & ITF_SHADOW);"],
  ["item_type_is_identified", "return !(type->flags & ITF_NOT_IDENTIFIED);", "return !(type->flags & ITF_SHADOW);"],
  ["item_has_magic_info", "charge_effect ? true : false;", "charge_effect ? false : true;"],
  ["character_species_can_use_item", "return character_species_can_use_type(", "return !character_species_can_use_type("],
  ["character_species_can_use_type", "if (!(type->restricted & 8))", "if (!(type->restricted & 4))"],
  ["ring_format_info", "protection * 100.0f + 0.5f", "protection * 100.0f + 0.4f"],
  ["items_level_load", "item_page_in(c->equipment[6]->type - item_types, slot2, 0);", "item_page_in(c->equipment[6]->type - item_types, slot1, 0);"],
  ["items_level_unload", "for (i = 0; i < MAX_ITEM_PAGE_SLOTS; i++)", "for (i = 1; i < MAX_ITEM_PAGE_SLOTS; i++)"],
  ["item_get_display_name", "strcpy(buf, hash + 1);", "strcpy(buf, hash);"],
  ["hero_model_index", "return 5;", "return 4;"],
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
const lib = join(out, "libitems.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "items", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "items", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_ITEMS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const checkGlue = args.includes("--check-glue");
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_items.cpp"), join(out, checkGlue ? "rust_items-check.o" : "rust_items.o"),
  checkGlue ? ["-DRUST_ITEMS_CHECK"] : []);
// Every function the glue defines except the shims (rs_cb_it_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_it_") && !checkGlue).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "items", "difftest.cpp"), join(out, checkGlue ? "difftest-check.o" : "difftest.o"),
  checkGlue ? ["-DIT_CHECK_GLUE"] : []);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `items-difftest${tag}.exe`);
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
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("items difftest")) || "");
  const glue = /check wrappers counted (\d+) differences/.exec(r.stdout || "");
  const caught = checkGlue ? glue && Number(glue[1]) > 0 : row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${checkGlue ? `check wrappers counted ${glue ? glue[1] : "?"} differences` : row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total && !checkGlue ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
