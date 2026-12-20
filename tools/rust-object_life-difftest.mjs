// The differential test of the Rust port's object_life module (2026-12-20, round 12; src/rust/notes/object_life.md):
// the module's ported functions on random fake worlds, the C++ reference body against the Rust export, with mocks that
// log every call into other C++. See src/rust/pathfinding/src/object_life/difftest.cpp. No game files.
//
//   node tools/rust-object_life-difftest.mjs [--cases N (20000 per function)] [--seed S (1)] [--only NAME] [--no-run]
//   node tools/rust-object_life-difftest.mjs --mutate all|NAME [--cases N (4000)]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function (run alone). --mutate all runs every mutant in turn and prints one line per mutant; exit code 0 only if
// every mutant was caught.
//
// Built as tools/rust-spells-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/object_life/difftest_root.rs); the module's units with the --rust build's defines (every
// RUST_<module>, so the bodies of other modules become cpp_<name> and their public names, undefined here, are the
// test's mocks or generated stubs), except the quaternion unit (RUST_OBJECT_LIFE alone, so quaternion::normalize is its
// C++) and the vector and matrix units (plain: the real vector maths); the glue modern/rust_object_life.cpp for the
// Rust's shims, its other functions renamed (llvm-objcopy --redefine-sym) so the test's public names win; game
// functions nothing here defines generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc
// with the x86_64-pc-windows-gnullvm target. Output: build/object_life-difftest. Exit code: the test's (0 = no
// difference).
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "object_life-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");

// The module list of the --rust build (tools/link-build.mjs).
const lb = readFileSync(join(repo, "tools", "link-build.mjs"), "utf8");
const MODULES = JSON.parse(/const RUST_MODULES = (\[[^\]]*\])/.exec(lb)[1]);
const ALL = MODULES.map((m) => "RUST_" + m);

// [unit, defines]: "all" = every RUST_<module>; "ol" = RUST_OBJECT_LIFE alone; "plain" = none.
const UNITS = [
  ["game/spells.cpp", "all"], ["game/objects.cpp", "all"], ["game/characterinfo.cpp", "all"],
  ["game/unnamed_fx_0x489c40.cpp", "all"], ["game/combat.cpp", "all"], ["vsdk/gr.cpp", "all"],
  ["game/unnamed_cutscene_camera_0x493e50.cpp", "all"], ["game/level_script_lenele2aa.cpp", "all"],
  ["vsdk/unnamed_quaternion_0x5225b0.cpp", "ol"], ["vsdk/unnamed_snd_0x5204c0.cpp", "all"], ["vsdk/unnamed_vector_0x523f30.cpp", "plain"],
  // the constructors' and destructors' units (matrix.cpp with RUST_OBJECT_LIFE alone: its other functions stay the real
  // maths the vector unit and the cast call)
  ["vsdk/matrix.cpp", "ol"],
  ...["game/ai.cpp", "game/conversation.cpp", "game/conversationctl.cpp", "game/unnamed_cutscene_0x434900.cpp",
    "game/unnamed_decals_0x4bbe80.cpp", "game/unnamed_dialogue_box_0x4d6660.cpp", "game/unnamed_goals_doors_0x475180.cpp",
    "game/unnamed_projectors_0x4c0250.cpp", "game/unnamed_tentacle_beast_0x4c6480.cpp", "vsdk/character.cpp",
    "vsdk/character_instance.cpp", "vsdk/skeleton.cpp", "vsdk/ui_container.cpp", "vsdk/unnamed_bezier_0x558a30.cpp",
    "vsdk/unnamed_checkbox_0x553ba0.cpp", "vsdk/unnamed_gadget_0x52bfe0.cpp", "vsdk/unnamed_gr_3d_0x50d9b0.cpp",
    "vsdk/unnamed_inputbox_0x5521a0.cpp", "vsdk/unnamed_ui_button_0x526940.cpp", "vsdk/unnamed_ui_element_0x542cd0.cpp",
    "vsdk/unnamed_ui_slider_0x55e040.cpp", "vsdk/unnamed_ui_static_0x527e20.cpp", "vsdk/window.cpp"].map((u) => [u, "all"]),
];

// One deliberate change per function: [difftest row, unit, the definition line starts with, text after it, replacement].
const MUTANTS = [
  ["spell_cast_execute", "game/spells.cpp", "void spell_cast_execute(", "where = t->pos;\n        break;\n\n    case 0x17", "where = caster->pos;\n        break;\n\n    case 0x17"],
  ["spell_spawn_creature", "game/spells.cpp", "void spell_spawn_creature(", "if (got_others + n_others > 0 && rand() % 8)", "if (got_others + n_others > 0 && rand() % 7)"],
  ["quat_ref", "vsdk/unnamed_quaternion_0x5225b0.cpp", "quaternion::quaternion(const matrix &m)", "z = (m.fvec.x + m.rvec.z) * s;", "z = (m.fvec.x - m.rvec.z) * s;"],
  ["quat_ptr", "vsdk/unnamed_quaternion_0x5225b0.cpp", "quaternion::quaternion(const matrix *m)", "s = (float)sqrt(m->fvec.z - (m->rvec.y + m->uvec.y) + 1.0f);", "s = (float)sqrt(m->fvec.z - (m->rvec.x + m->uvec.y) + 1.0f);"],
  ["process_anim", "game/objects.cpp", "void Character::process_anim(", "> 225.0f", "> 100.0f"],
  ["fill_locomotion_anims", "game/objects.cpp", "void Character::fill_locomotion_anims(", "anim_norm_walk_hurt = anim_walk;", "anim_norm_walk_hurt = anim_run;"],
  ["anim_lod_skip", "game/objects.cpp", "bool Character::anim_lod_skip(", "if (anim_lod_counter > 4) {", "if (anim_lod_counter > 3) {"],
  ["obj_deinit", "game/objects.cpp", "void obj::deinit(", "plist_append(obj_free_list, slot);", "plist_append(obj_used_list, slot);"],
  ["item_obj_deinit", "game/objects.cpp", "void item_obj::deinit(", "count = 0;", "count = 1;"],
  ["container_deinit", "game/objects.cpp", "void container::deinit(", "    type = 0;\n}", "    type = 1;\n}"],
  ["effect_object_deinit", "game/unnamed_fx_0x489c40.cpp", "void effect_object::deinit(", "l->character->flags |= 0x200000;", "l->character->flags |= 0x100000;"],
  ["summon_stash", "game/characterinfo.cpp", "void summon_stash_for_cutscene(", "mv->triggers[i].time -= cur_summon->move_trigger_time_left(mv->triggers[i].id) + 0.1f;\n            }", "mv->triggers[i].time -= cur_summon->move_trigger_time_left(mv->triggers[i].id) + 0.2f;\n            }"],
  ["summon_restore", "game/characterinfo.cpp", "void summon_restore_after_cutscene(", "cur_summon->flags &= ~8;", "cur_summon->flags &= ~0x88;"],
  ["create_instance", "game/characterinfo.cpp", "character_instance *charinfo_create_character_instance(", "charinfo_level_mem_used += end - start;", "charinfo_level_mem_used += end - start + 1;"],
  ["camseq_pos", "game/unnamed_cutscene_camera_0x493e50.cpp", "vector3 *cutscene_camera_sequence::get_pos(", "return &pos;", "return (vector3 *)&orient;"],
  ["camseq_orient", "game/unnamed_cutscene_camera_0x493e50.cpp", "matrix3 *cutscene_camera_sequence::get_orient(", "return &orient;", "return (matrix3 *)&pos;"],
  ["op_mul", "game/combat.cpp", "vector3 operator*(float s, const vector3 &v)", "return vector3(s * v.x, s * v.y, s * v.z);", "return vector3(s * v.x, s * v.z, s * v.z);"],
  ["color", "vsdk/gr.cpp", "Color::Color(int r, int g, int b, int a)", "this->b = (ubyte)b;", "this->b = (ubyte)g;"],
  ["gr_screenshot", "vsdk/gr.cpp", "void gr_screenshot(const char *name, int format, int path_id)", "*d++ = (ubyte)((p >> 3) & 0xfc);", "*d++ = (ubyte)((p >> 2) & 0xfc);"],
  ["snd_file_exists", "vsdk/unnamed_snd_0x5204c0.cpp", "bool snd_file_exists(const char *name)", "p ? p + 1 : name", "p ? p : name"],
  // the constructors and destructors with a body (the empty ones have nothing to change)
  ["living_combat()", "game/combat.cpp", "living_combat::living_combat()", "    reset();", "    ;"],
  ["conversation()", "game/conversation.cpp", "conversation::conversation()", "level = -1;", "level = -2;"],
  ["conversation_controller()", "game/conversationctl.cpp", "conversation_controller::conversation_controller()", "for (i = 0; i < 16; i++)", "for (i = 0; i < 15; i++)"],
  ["conversation_slot()", "game/conversationctl.cpp", "conversation_slot::conversation_slot()", "    reset();", "    ;"],
  ["cutscene_entry()", "game/unnamed_cutscene_0x434900.cpp", "cutscene_entry::cutscene_entry()", "num_fogs = 0;", "num_fogs = 1;"],
  ["cutscene()", "game/unnamed_cutscene_0x434900.cpp", "cutscene::cutscene()", "end_time = -1.0f;", "end_time = 1.0f;"],
  ["decal_record()", "game/unnamed_decals_0x4bbe80.cpp", "decal_record::decal_record()", "in_use = 0;", "in_use = 1;"],
  ["s3d_geom_block()", "game/unnamed_decals_0x4bbe80.cpp", "s3d_geom_block::s3d_geom_block()", "    clear();", "    ;"],
  ["effect_object()", "game/unnamed_fx_0x489c40.cpp", "effect_object::effect_object()", "_bits24 = -1;", "_bits24 = 1;"],
  ["lobj()", "game/unnamed_goals_doors_0x475180.cpp", "lobj::lobj()", "*(int *)layers = -1;", "*(int *)layers = -2;"],
  ["projector_record()", "game/unnamed_projectors_0x4c0250.cpp", "projector_record::projector_record()", "shadow = 0;", "shadow = 1;"],
  ["shadow_record()", "game/unnamed_projectors_0x4c0250.cpp", "shadow_record::shadow_record()", "shadow = 1;", "shadow = 0;"],
  ["character_instance(ca)", "vsdk/character_instance.cpp", "character_instance::character_instance(ca_character *ch)", "_unkc4 = 0.8f;", "_unkc4 = 0.9f;"],
  ["character_instance()", "vsdk/character_instance.cpp", "character_instance::character_instance()", "memset((void *)this, 0, sizeof(*this));", "memset((void *)this, 0, sizeof(*this) - 4);"],
  ["~character_instance", "vsdk/character_instance.cpp", "character_instance::~character_instance()", "free_buffers(1);", "free_buffers(0);"],
  ["matrix43(r,u,f,p)", "vsdk/matrix.cpp", "matrix43::matrix43(const vector3 &r, const vector3 &u, const vector3 &f, const vector3 &p)", "m[3][2] = p.z;", "m[3][2] = p.y;"],
  ["matrix43(pos,rot)", "vsdk/matrix.cpp", "matrix43::matrix43(const vector3 &pos, const matrix &rot)", "m[1][2] = rot.uvec.z;", "m[1][2] = rot.uvec.y;"],
  ["matrix(r,u,f)", "vsdk/matrix.cpp", "matrix::matrix(const vector3 &r, const vector3 &u, const vector3 &f)", "fvec = f;", "fvec = u;"],
  ["matrix(const matrix&)", "vsdk/matrix.cpp", "matrix::matrix(const matrix &m)", "sizeof(matrix));", "sizeof(matrix) - 4);"],
  ["matrix(p,b,h)", "vsdk/matrix.cpp", "matrix::matrix(float p, float b, float h)", "set_from_angles(p, b, h);", "set_from_angles(p, h, b);"],
  ["skeleton(...)", "vsdk/skeleton.cpp", "skeleton::skeleton(const char *filename, const char *name, bool is_state, int unused, bool root_rotation)", "this->root_rotation = root_rotation;", "this->root_rotation = is_state;"],
  ["~skeleton", "vsdk/skeleton.cpp", "skeleton::~skeleton()", "skeleton_mem_used -= num_pos_keys * sizeof(anim_pos_key);", "skeleton_mem_used -= num_rot_keys * sizeof(anim_pos_key);"],
  ["spline(n,pts)", "vsdk/unnamed_bezier_0x558a30.cpp", "spline::spline(int n, const vector3 *pts)", "set_points(n, pts);", "set_points(n + 1, pts);"],
  ["ui_container()", "vsdk/ui_container.cpp", "ui_container::ui_container()", "mask_bm = -1;", "mask_bm = 0;"],
  ["ui_checkbox()", "vsdk/unnamed_checkbox_0x553ba0.cpp", "ui_checkbox::ui_checkbox()", "state = 0;", "state = 1;"],
  ["ui_state_bitmap()", "vsdk/unnamed_gadget_0x52bfe0.cpp", "ui_state_bitmap::ui_state_bitmap()", "next = this;", "next = NULL;"],
  ["~ui_state_bitmap", "vsdk/unnamed_gadget_0x52bfe0.cpp", "ui_state_bitmap::~ui_state_bitmap()", "    clear();", "    ;"],
  ["gr_light_desc()", "vsdk/unnamed_gr_3d_0x50d9b0.cpp", "gr_light_desc::gr_light_desc()", "    reset();", "    ;"],
  ["ui_inputbox()", "vsdk/unnamed_inputbox_0x5521a0.cpp", "ui_inputbox::ui_inputbox()", "bm_disabled = -1;", "bm_disabled = 0;"],
  ["ui_button()", "vsdk/unnamed_ui_button_0x526940.cpp", "ui_button::ui_button()", "state_disabled.link(&state_pressed);", "state_disabled.link(&state_normal);"],
  ["~ui_element", "vsdk/unnamed_ui_element_0x542cd0.cpp", "ui_element::~ui_element()", "ui_element::dtor();", ";"],
  ["ui_slider_base()", "vsdk/unnamed_ui_slider_0x55e040.cpp", "ui_slider_base::ui_slider_base()", "inc_button = NULL;", "inc_button = (ui_button *)8;"],
  ["ui_static()", "vsdk/unnamed_ui_static_0x527e20.cpp", "ui_static::ui_static()", "text[0] = '\\0';", "text[1] = '\\0';"],
  ["ui_window()", "vsdk/window.cpp", "ui_window::ui_window()", "hidden = 0;", "hidden = 1;"],
  ["~ui_window", "vsdk/window.cpp", "ui_window::~ui_window()", "    dtor();", "    ;"],
  ["item_obj()", "game/objects.cpp", "item_obj::item_obj()", "level_item = -1;", "level_item = 0;"],
  ["container()", "game/objects.cpp", "container::container()", "mesh_item_type = -1;", "mesh_item_type = 0;"],
  ["~container", "game/objects.cpp", "container::~container()", "num_items = 0;", "num_items = 1;"],
  ["obj()", "game/objects.cpp", "obj::obj()", "handle = 0;", "handle = 1;"],
  ["obj(int)", "game/objects.cpp", "obj::obj(int type)", "link_new(type);", "link_new(type + 1);"],
];

function mutateText(text, [, , head, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const at0 = t.indexOf("\n" + head);
  if (at0 < 0) throw new Error(`mutant: definition "${head}" not found`);
  const at = t.indexOf(from, at0);
  if (at < 0) throw new Error(`mutant: "${from}" not found after "${head}"`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libobject_life.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "object_life_dt", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "object_life", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines.
const BASE = ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"];
const flags = (set) => ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...[...BASE, ...(set === "all" ? ALL : set === "ol" ? ["RUST_OBJECT_LIFE"] : [])].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game"), "-I", join(repo, "third_party", "jpeg6b")];
const compile = (u, obj, set) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags(set), "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_object_life.cpp"), join(out, "rust_object_life.o"), "all");
// Every function the glue defines except the shims (object_life_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [TDRB] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("object_life_cb_") && !n.startsWith(".")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "object_life", "difftest.cpp"), join(out, "difftest.o"), "all");

const unitObjs = new Map();
for (const [u, set] of UNITS) unitObjs.set(u, compile(join(src, u), join(out, basename(u).replace(/\.cpp$/, ".o")), set));

function build(objs, tag) {
  const exe = join(out, `object_life-difftest${tag}.exe`);
  const all = [...objs, glueObj, testObj];
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...all, ...extra, lib, "-lopengl32", "-lgdi32", "-luser32", "-lwinmm"], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  // Functions: C++ names (_Z...) and the C names the units call (rs_*, cpp_* of other modules, ...): a bare return.
  // Data: everything else the linker reports (globals of units not linked): 64 KB of zeros each.
  const isData = (s) => !s.startsWith("_Z") && !/^(rs_|cpp_|modern_|exp_|rg_|repro_|gl|wgl|__imp_|file_objects_|allocators_)/.test(s) && !/_cb_|_w_|_p_/.test(s);
  const fns = stubs.filter((s) => !isData(s)), data = stubs.filter(isData);
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl\t%eax, %eax\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${(l.stdout || "") + (l.stderr || "")}`.slice(0, 6000)); process.exit(1); }
  writeFileSync(join(out, `stubs${tag}.txt`), `functions (${fns.length}):\n${fns.join("\n")}\n\ndata (${data.length}):\n${data.join("\n")}\n`);
  return { exe, nf: fns.length, nd: data.length };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, nf, nd } = build([...unitObjs.values()], "");
  console.log(`built ${exe} (stubs: ${nf} functions, ${nd} data; list in build/object_life-difftest/stubs.txt)`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "20000"), opt("--seed", "1"), opt("--only", "all")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const [row, unit] = m;
  const file = join(out, "mutant-" + basename(unit));
  writeFileSync(file, mutateText(readFileSync(join(src, unit), "utf8"), m));
  const set = UNITS.find((x) => x[0] === unit)[1];
  const mobj = compile(file, join(out, "mutant.o"), set);
  const objs = [...unitObjs.entries()].map(([u, o]) => (u === unit ? mobj : o));
  const { exe } = build(objs, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "4000"), opt("--seed", "1"), row], { encoding: "latin1" });
  const line = ((r.stdout || "") + (r.stderr || "")).split(/\r?\n/).find((l) => l.startsWith(row + " ")) || "(no row)";
  const caught = r.status !== 0;
  if (!caught) missed++;
  console.log(`${caught ? "caught    " : "NOT CAUGHT"} ${row}: ${line.trim()}`);
}
process.exit(missed ? 1 : 0);
