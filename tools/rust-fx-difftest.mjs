// The differential test of the Rust port's fx module (2026-12-15, round 5; src/rust/notes/fx.md): all 54 ported
// functions of game/unnamed_fx_0x489c40.cpp on random fake worlds, the C++ reference body against the Rust export, with
// mocks that log every call into other C++. See src/rust/pathfinding/src/fx/difftest.cpp. No game files.
//
//   node tools/rust-fx-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--check-glue]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// --check-glue: the glue compiled with RUST_FX_CHECK keeps its public names and the test's "Rust side" calls them, so
// each case runs the real check wrapper (snapshot, Rust, restore, C++, compare) against the C++ body alone. With
// --mutate the C++ side is the mutant, and a mutant shows as the wrappers' own difference count (the trace-only
// functions are expected NOT CAUGHT there).
//
// Built as tools/rust-spells-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/fx/difftest_root.rs); the unit with RUST_FX (its bodies become cpp_<name>); the glue
// modern/rust_fx.cpp for the Rust's shims, its other functions renamed (llvm-objcopy --redefine-sym) so the test's
// public names, which call the C++ bodies, win; game functions and data nothing here defines generated as stubs (named
// by a first link). Linked at image base 0x400000, as the game is: the vfx records' PTR32 fields and the int that holds
// an ItemType pointer need addresses below 2 GB. Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/fx-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "fx-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "unnamed_fx_0x489c40.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["fx_alloc", "fx_count++;", "fx_count += 2;"],
  ["obj_from_handle_b", "return obj_from_handle(handle);", "return handle % 5 == 1 ? NULL : obj_from_handle(handle);"],
  ["shadow_create_blob_bitmap", "shadow_blob_palette[i * 3 + 1] = (ubyte)i;", "shadow_blob_palette[i * 3 + 1] = (ubyte)(i + 1);"],
  ["shadows_init", "bm_load(\"Shadow01.tga\", -1, -1);", "bm_load(\"Shadow01.tga\", -1, 0);"],
  ["fx_lists_init", "for (i = 0; i < MAX_FX_CHAR_LINKS; i++)", "for (i = 1; i < MAX_FX_CHAR_LINKS; i++)"],
  ["fx_shutdown", "attached_lights_clear_slots();", "attached_lights_init_slots();"],
  ["fx_destroy_all", "vfx_active_instance = NULL;", "vfx_active_instance = (void *)1;"],
  ["fx_level_enter", "lamp_glow_load();", "lamp_glow_forget();"],
  ["fx_sky_list_clear", "fx_num_sky = 0;", "fx_num_sky = 1;"],
  ["fx_level_leave", "effects_release_level_memory();", ";"],
  ["fx_sky_list_clear_thunk", "fx_sky_list_clear();", "fx_sky_list_clear(); fx_num_sky = 3;"],
  ["fx_level_restart", "fx_lists_init();", ";"],
  ["fx_frame", "255.0f - progress * 235.0f", "255.0f - progress * 236.0f"],
  ["fx_bind_character_tags", "\"Scene Root\"", "\"Scene Roo\""],
  ["fx_update_instance", "get_time_left() != 0.0f", "get_time_left() != 1.0f"],
  ["fx_update_missile", "fx->aim.y = fx->pos.y;", "fx->aim.y = fx->pos.x;"],
  ["fx_missile_hit", "fx->fx_flags |= 0x10;", "fx->fx_flags |= 0x20;"],
  ["fx_count_spells_1a_1d_4e", "fx->spell == 0x1d", "fx->spell == 0x1e"],
  ["fx_add_effect", "fx_create_instance(effect, 0, pos, orient, flag);", "fx_create_instance(effect, 1, pos, orient, flag);"],
  ["fx_create_instance", "fx->sound = -1;", "fx->sound = -2;"],
  ["fx_attach_to_character", "fx->source = source;", "fx->source = source + 1;"],
  ["fx_create_at_camera", "fx_create_instance(effect, 3,", "fx_create_instance(effect, 2,"],
  ["fx_create_missile", "fx->radius = 0.1f;", "fx->radius = 0.2f;"],
  ["fx_new", "fx->fx_flags = 1;", "fx->fx_flags = 3;"],
  ["status_effect_update_fx", "o->kind = status;", "o->kind = status + 1;"],
  ["fx_create_ground_effect", "sound_create_emitter(11, 100, 0)", "sound_create_emitter(11, 101, 0)"],
  ["fx_create_status_effect", "fx->spell = 0xe;", "fx->spell = 0xf;"],
  ["fx_create_spell_area", "fx->timer.SetTimeout(1060);", "fx->timer.SetTimeout(1061);"],
  ["fx_create_spell_effect_near", "fx_find_spawn_point(&m, c, 4.24f);", "fx_find_spawn_point(&m, c, 4.25f);"],
  ["fx_create_spell_effect_facing", "fx->owner = target;", "fx->owner = caster;"],
  ["titus_rock_erupt_fx", "fx->source = -1;", "fx->source = -2;"],
  ["character_equip_item_fx", "if (type->slot == 5)", "if (type->slot == 4)"],
  ["fx_create_spell_effect_at", "fx->timer.SetTimeout(ms);", "fx->timer.SetTimeout(ms + 1);"],
  ["summon_spawn_effect", "d._unk28 = 0.5f;", "d._unk28 = 0.6f;"],
  ["fx_get_status_holder", "fx->timer.SetTimeout(0);", "fx->timer.SetTimeout(1);"],
  ["status_stone_fx", "o->kind = 10;", "o->kind = 11;"],
  ["fx_stop_status_effects", "(fx->fx_flags & 0x200)", "(fx->fx_flags & 0x100)"],
  ["fx_stop_status_aura", "fx->kind == 10", "fx->kind == 9"],
  ["fx_create_world", "fx->fx_flags |= 2;", "fx->fx_flags |= 6;"],
  ["fx_set_target", "((effect_object *)o)->target == 0", "((effect_object *)o)->target != 0"],
  ["fx_stop", "o->obj_flags |= 4;", "o->obj_flags |= 5;"],
  ["fx_destroy", "sound_emitter_delete(o->sound, 200);", "sound_emitter_delete(o->sound, 201);"],
  ["fx_is_finished", "fx_secs_per_frame);", "fx_secs_per_frame * 2.0f);"],
  ["fx_remove_missiles_from", "found = true;", "found = false;"],
  ["fx_end_owned", "if (!destroy)", "if (destroy)"],
  ["level_light_get", "type != -1", "type != 0"],
  ["fx_summon_hook_stub", "effect_object *o = (effect_object *)obj_from_handle_b(fx);", "effect_object *o = (effect_object *)obj_from_handle_b(fx); if (o) o->kind = 3;"],
  ["fx_link_character_obj", "l->_unk0c = 0;", "l->_unk0c = 1;"],
  ["fx_link_character", "obj *o = obj_from_handle(fx);", "obj *o = obj_from_handle(fx); if (c) c->flags ^= 1;"],
  ["fx_find_spawn_point", "out->fvec = -out->fvec;", "out->fvec = out->fvec;"],
  ["fx_disable_by_effect_name", "fx->obj_flags &= ~1;", "fx->obj_flags &= ~2;"],
  ["fx_pause_for_cutscene", "(fx->obj_flags & ~1) | 0x40;", "(fx->obj_flags & ~1) | 0x41;"],
  ["fx_destroy_spell_effects", "fx->instance->category == 2", "fx->instance->category == 1"],
  ["fx_resume_after_cutscene", "(fx->obj_flags & ~0x40) | 1;", "(fx->obj_flags & ~0x40) | 3;"],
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
const lib = join(out, "libfx.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "fx", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "fx", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_FX"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const checkGlue = args.includes("--check-glue");
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_fx.cpp"), join(out, checkGlue ? "rust_fx-check.o" : "rust_fx.o"),
  checkGlue ? ["-DRUST_FX_CHECK"] : []);
// Every function the glue defines except the shims (rs_fx_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_fx_cb_") && !checkGlue).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "fx", "difftest.cpp"), join(out, checkGlue ? "difftest-check.o" : "difftest.o"),
  checkGlue ? ["-DFX_CHECK_GLUE"] : []);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `fx-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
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
  const o = (r.stdout || "") + (r.stderr || "");
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(o);
  const total = /(\d+) differences\s*$/m.exec(o.split("\n").find((l) => l.startsWith("fx difftest")) || "");
  const glue = /check wrappers counted (\d+) differences/.exec(o);
  const caught = checkGlue ? glue && Number(glue[1]) > 0 : row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${checkGlue ? `check wrappers counted ${glue ? glue[1] : "?"} differences` : row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total && !checkGlue ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
