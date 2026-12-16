// The differential test of the Rust port's effect_mem module (2026-12-15, round 5; src/rust/notes/effect_mem.md): the
// 37 ported functions of vsdk/effect_mem.cpp on a random, evolving world (effect bases, name tables, stream slots, the
// Effects mempool, the seven record pools, fake vfx bases), the C++ reference body against the Rust export over the
// one instance of the C++ data (saved and restored between the sides), with mocks that log every outside call and
// printf's output captured. See src/rust/pathfinding/src/effect_mem/difftest.cpp. No game files.
//
//   node tools/rust-effect_mem-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// Built as tools/rust-evil_joseph-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/effect_mem/difftest_root.rs); the unit with RUST_EFFECT_MEM (its bodies become
// cpp_<name>; it defines the data); the glue modern/rust_effect_mem.cpp for the Rust's shims, its other functions
// renamed (llvm-objcopy --redefine-sym) so the test's public names, which call the C++ bodies, win; game functions
// and data nothing here defines generated as stubs (named by a first link); image base 0x400000 and not large-address
// aware, as link-build.mjs links the game (the records' PTR32 fields). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/effect_mem-difftest. Exit code: the test's.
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
const out = join(repo, "build", "effect_mem-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "vsdk", "effect_mem.cpp");
const harness = join(repo, "src", "rust", "pathfinding", "src", "effect_mem");

// One deliberate change per function: [function (as on its definition line), text in its body, replacement].
const MUTANTS = [
  ["cmd_show_effect_mem", "effects_show_memory_usage();", "effects_init_pools();"],
  ["effect_base_alloc_stream_buffer", "limit = EFFECTS_PRELOAD_SIZE;", "limit = EFFECTS_PRELOAD_SIZE + 1;"],
  ["align_up_64", "return value - rem + 0x40;", "return value - rem + 0x41;"],
  ["effect_base_finish_stream", "b->bitmaps_pending = 1;", "b->bitmaps_pending = 0;"],
  ["vfx_preload_by_name", "return 0;", "return 1;"],
  ["vfx_find_name", "path = p + 1;", "path = p;"],
  ["rfx_preload", "effects_preload_count++;", "effects_preload_count += 2;"],
  ["effect_base_release", "b->data = NULL;", "b->data = effects_mem_buffer;"],
  ["effect_base_load", "if (b->version < 9)", "if (b->version < 8)"],
  ["effects_alloc_stream_slot", "effects_stream_slot_b_next = (slot + 1) & 5;", "effects_stream_slot_b_next = (slot + 2) & 5;"],
  ["effects_find_stream_slot", "slot = i & 7;", "slot = i & 3;"],
  ["effects_preload_slot_ptr", "slot * BIG_SLOT_SIZE", "slot * STREAM_SLOT_SIZE"],
  ["effects_stream_slot_ptr", "slot * STREAM_SLOT_SIZE", "(slot + 1) * STREAM_SLOT_SIZE"],
  ["effect_base_queue_stream", "*out_size = 0;", "*out_size = 1;"],
  ["effect_get_base", "effect_base_slot[id] = (ubyte)i;", "effect_base_slot[id] = (ubyte)(i + 1);"],
  ["effects_get_num_bases", "return effects_num_bases;", "return effects_num_bases + 1;"],
  ["effects_find_base", "return i;", "return i + 1;"],
  ["effect_base_set_info", "b->version = version;", "b->version = version + 1;"],
  ["vfx_preload", "*out_index = id;", "*out_index = id + 1;"],
  ["effect_base::relocate", "for (i = 0; i < num_nodes; i++)", "for (i = 1; i < num_nodes; i++)"],
  ["vfx_node_entry::relocate", "base->relocate_node(end, base_addr);", "base->relocate_node(base_addr, end);"],
  ["effects_parse_arr_line", "*category = EFFECT_CAT_SUMMON;", "*category = EFFECT_CAT_SPELL;"],
  ["effects_reset_level", "effect_base_stream_users[i] = 0;", "effect_base_stream_users[i] = 1;"],
  ["effects_init_pools", "r48->rec2c_list = NULL;", "r48->rec2c_list = NULL; r48->rec4c_list = NULL;"],
  ["effects_show_memory_usage", "{\n}", "{\n    effects_init_pools();\n}"],
  ["vfx_instance_create", "p->life.set(-1.0f);", "p->life.set(-0.5f);"],
  ["vfx_instance_free", "vfx_last_mesh_instance = NULL;", "vfx_last_mesh_instance = node->next;"],
  ["effects_hash_name", "sum += name[i];", "sum += name[i] + 1;"],
  ["effects_load_preload_rfx", "effects_level_mem_mark = effects_mempool.offset;", "effects_level_mem_mark = effects_mempool.offset + 1;"],
  ["effects_release_level_memory", "effects_preload_done ? effects_level_mem_mark : 0", "effects_preload_done ? effects_level_mem_mark : 64"],
  ["effects_release_range", "if (off >= 0 && off < size)", "if (off > 0 && off < size)"],
  ["effects_stub_ret1", "return 1;", "return 2;"],
  ["vfx_all_resident", "for (i = 0; i < 25; i++)", "for (i = 0; i < 24; i++)"],
  ["vfx_load", "vi->_unk3c = base->_unk54;", "vi->_unk3c = base->pos.x;"],
  ["effects_base_is_resident", "return true;", "return false;"],
  ["effect_is_cutscene_base", "bool r = effect_bases[i].cutscene;", "bool r = effect_bases[i].streamed;"],
  ["effects_release_cutscene_memory", "if (effects_preload_count)", "if (!effects_preload_count)"],
];
const ROW = { "effect_base::relocate": "effect_base_relocate", "vfx_node_entry::relocate": "vfx_node_entry_relocate" };

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn.replace(/:/g, ":")}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libeffect_mem.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "effect_mem", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_EFFECT_MEM"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_effect_mem.cpp"), join(out, "rust_effect_mem.o"));
// Every function the glue defines except the shims (rs_effect_mem_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_effect_mem_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));

// Not large-address aware, no high-entropy ASLR (as link-build.mjs patches the game's exe): everything below 4 GB.
function patchPe(exe) {
  const pe = readFileSync(exe), at = pe.readUInt32LE(0x3c);
  pe.writeUInt16LE(pe.readUInt16LE(at + 0x16) & ~0x20, at + 0x16);
  pe.writeUInt16LE(pe.readUInt16LE(at + 24 + 70) & ~0x20, at + 24 + 70);
  writeFileSync(exe, pe);
}

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `effect_mem-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z") || s === "exp_log"), data = stubs.filter((s) => !fns.includes(s));
  writeFileSync(join(out, `stubs${tag}.txt`), stubs.join("\n") + "\n");
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  let l = link([so]);
  for (let k = 0; l.status && /Permission denied/.test((l.stdout || "") + (l.stderr || "")) && k < 5; k++) l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  patchPe(exe);
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { cwd: repo, stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { cwd: repo, encoding: "latin1", maxBuffer: 1 << 28 });
  const err = r.stderr || "";
  const name = ROW[m[0]] || m[0];
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(err);
  const total = /effect_mem difftest: (\d+) differences/.exec(err);
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
