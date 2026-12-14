// The differential test of the Rust port's objects module (2026-12-14, round 3; src/rust/notes/objects.md): the 27
// ported functions of game/objects.cpp on random fake worlds, the C++ reference body against the Rust export over one
// instance of the Rust-owned data (saved and restored between the sides), with mocks that log every call into other
// C++. See src/rust/pathfinding/src/objects/difftest.cpp. No game files.
//
//   node tools/rust-objects-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// Built as tools/rust-party_inventory-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/objects/difftest_root.rs; it defines the data); the unit with RUST_OBJECTS (its bodies
// become cpp_<name>); the glue modern/rust_objects.cpp for the Rust's shims and the pool's construction, its other
// functions renamed (llvm-objcopy --redefine-sym) so the test's public names, which call the C++ bodies, win; game
// functions and data nothing here defines generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw)
// and rustc with the x86_64-pc-windows-gnullvm target. Output: build/objects-difftest. Exit code: the test's.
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
const out = join(repo, "build", "objects-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "objects.cpp");

// One deliberate change per function: [function (as on its definition line), text in its body, replacement].
const MUTANTS = [
  ["living_entities_update_footsteps", "c->update_footsteps();", "if (c->type != 7) c->update_footsteps();"],
  ["objects_init", "obj_slots_unk_9438a8 = 0;", "obj_slots_unk_9438a8 = 1;"],
  ["obj::link_new", "num_objects++;", "num_objects += 2;"],
  ["obj_create", "o->handle : -1;", "o->handle : -2;"],
  ["obj_handle_base_next", "obj_handle_next = 1;", "obj_handle_next = 2;"],
  ["objects_free_all_thunk", "objects_free_all();", "objects_free_all(); obj_handle_next++;"],
  ["objects_free_all", "p->handle = -1;", "p->handle = -2;"],
  ["obj::is_living", "case 9:", "case 10:"],
  ["obj::is_dead_type", "case 10:", "case 9:"],
  ["item_obj_spawn", "cast.start.y += 3.0f;", "cast.start.y += 3.5f;"],
  ["level_item_spawn", "c->pos.y += 0.2f;", "c->pos.y += 0.3f;"],
  ["item_obj::is_gold", "\"gold\"", "\"gol\""],
  ["item_obj::is_in_view", "radius = item->type->mesh->radius;", "radius = item->type->mesh->radius * 2;"],
  ["container::is_in_view", "return true;", "return false;"],
  ["container::add_item", "items[0]->count += it->count;", "items[0]->count += it->count + 1;"],
  ["container::remove_item", "num_items--;", "num_items -= 2;"],
  ["container::clear", "items[i] = NULL;", "items[i] = items[0];"],
  ["container::get_item", "return items[i];", "return items[0];"],
  ["obj_from_handle", "return obj_slots[i].object;", "return obj_slots[i ^ 1].object;"],
  ["living_from_handle", "== true", "== false"],
  ["handle_to_index", "int i = handle % MAX_OBJECTS;", "int i = handle % MAX_OBJECTS + 1;"],
  ["objects_reset", "items_init_pool();", "items_init_pool(); items_init_pool();"],
  ["living_entity_level_start", "cast_effect_tracks_reset();", ";"],
  ["objects_do_frame", "character_speech[i].time_left = 0.0f;", "character_speech[i].time_left = 0.5f;"],
  ["objects_delete_marked", "if (objp->obj_flags & 4)", "if (objp->obj_flags & 2)"],
  ["living_entities_move_all", "c->move_frame();", "c->move_frame(), c->move_frame();"],
  ["objects_update_frame", "if (l->flags & 0x100)", "if (l->flags & 0x200)"],
];
// The difftest's row name of each mutant's function.
const ROW = { "obj::link_new": "obj_link_new", "obj::is_living": "obj_is_living", "obj::is_dead_type": "obj_is_dead_type",
  "item_obj::is_gold": "obj_is_gold", "item_obj::is_in_view": "item_obj_is_in_view", "container::is_in_view": "container_is_in_view",
  "container::add_item": "container_add_item", "container::remove_item": "container_remove_item", "container::clear": "container_clear",
  "container::get_item": "container_get_item" };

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
const lib = join(out, "libobjects.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "objects", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "objects", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_OBJECTS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_objects.cpp"), join(out, "rust_objects.o"));
// Every function the glue defines except the shims (rs_cb_ob_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_cb_ob_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "objects", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `objects-difftest${tag}.exe`);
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
  // container::deinit prints to stdout: the test reports on stderr.
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: ["ignore", "ignore", "inherit"] });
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
  const err = r.stderr || "";
  const name = ROW[m[0]] || m[0];
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(err);
  const total = /objects difftest: (\d+) differences/.exec(err);
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
