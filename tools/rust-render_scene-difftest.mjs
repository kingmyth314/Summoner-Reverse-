// The differential test of the Rust port's render_scene module (2026-12-18, round 10; src/rust/notes/render_scene.md): all
// 77 functions of game/unnamed_render_scene_0x481680.cpp (the scene) on random fake worlds, the C++ reference body against
// the Rust export, with stand-ins that log every call into other C++. See
// src/rust/pathfinding/src/render_scene/difftest.cpp. No game files. Made from tools/rust-hud-difftest.mjs.
//
//   node tools/rust-render_scene-difftest.mjs [--cases N (770000)] [--seed S (1)] [--only F] [--no-run] [--stubs]
//        [--check-glue] [--mutate NAME|all]
//
// --only F: the function of that index only. --check-glue: the Rust side is the check build's public name (the glue with
// RUST_RENDER_SCENE_CHECK), so the glue's own comparisons and snapshots are tested.
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (77,000 cases each); exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/render_scene/difftest_root.rs). The glue object's
// functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public names win (not with
// --check-glue). Game functions and data nothing here defines are generated as stubs, named by a first link. Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/render_scene-difftest. Exit code: the
// test's (0 = no difference).
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const checkGlue = args.includes("--check-glue");
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "render_scene-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unit = join(src, "game", "unnamed_render_scene_0x481680.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after the
// function's definition line.
const MUTANTS = [
  ["cmd_lod_dist", "Character_lod_dist = command_argument_float;", "Character_lod_dist = command_argument_float + 1;"],
  ["cmd_main_lod_dist", "process_command(ARG_FLOAT);", "process_command(ARG_NONE);"],
  ["cmd_render_level", "\"render_level\"", "\"render_leve\""],
  ["cmd_render_characters", "LR_BOOL_COMMAND(Render_characters", "LR_BOOL_COMMAND(Render_effects"],
  ["cmd_render_effects", "LR_BOOL_COMMAND(Render_effects", "LR_BOOL_COMMAND(Render_level"],
  ["cmd_set_fog", "near_dist = far_dist - 10.0f;", "near_dist = far_dist - 11.0f;"],
  ["character_draw_overhead_bitmap", "- 25, gr_bitmap_wrap_mode", "- 24, gr_bitmap_wrap_mode"],
  ["char_fog_set", "char_fog_far_sq = far_dist * far_dist;", "char_fog_far_sq = far_dist * near_dist;"],
  ["char_fog_disable", "char_fog_enabled = false;", "char_fog_enabled = true;"],
  ["char_fog_get_far", "return char_fog_far;", "return char_fog_near;"],
  ["cmd_Cull_ground", "LR_BOOL_COMMAND(Cull_ground,", "LR_BOOL_COMMAND(Cull_ground_too,"],
  ["cmd_Cull_ground_too", "LR_BOOL_COMMAND(Cull_ground_too,", "LR_BOOL_COMMAND(Cull_ground,"],
  ["levelrender_fade_out_start", "levelrender_fade_in = false;", "levelrender_fade_in = true;"],
  ["levelrender_fade_reset", "levelrender_fade_alpha = 0xff;", "levelrender_fade_alpha = 0xfe;"],
  ["hover_tint_active", "return hover_tint_obj || hover_tint_char;", "return hover_tint_obj != 0;"],
  ["hover_tint_set_object", "hover_tint_obj_g = g;", "hover_tint_obj_g = b;"],
  ["hover_tint_set_character", "hover_tint_char_b = b;", "hover_tint_char_b = g;"],
  ["level_set_current_layer", "game_camera.elevation < 4.0f", "game_camera.elevation < 3.5f"],
  ["levelrender_render_scene", "gr_set_tint(0, 0.0f, 0.0f, 0.0f);", ";"],
  ["levelrender_fog_enable", "fog_fade_amount += 0.02f;", "fog_fade_amount += 0.03f;"],
  ["levelrender_fade_occluders", "(ubyte)(t * 127 / 270 + 0x80)", "(ubyte)(t * 127 / 271 + 0x80)"],
  ["levelrender_fog_disable", "gr_set_far_clip(0.0f);", "gr_set_far_clip(1.0f);"],
  ["levelrender_setup_level_lights", "if (handle != -1)", "if (handle != 0)"],
  ["levelrender_build_draw_lists", "dist_sq < 900.0f)", "dist_sq < 800.0f)"],
  ["levelrender_add_character", "c->equipment[9]->type, 1);", "c->equipment[9]->type, 2);"],
  ["levelrender_add_bone_attachment", "if (bone == -1)", "if (bone == 0)"],
  ["levelrender_push_attachment", "e->dist = depth - radius;", "e->dist = depth + radius;"],
  ["levelrender_add_items", "(dy * dy + dz * dz) > 400.0f", "(dy * dy + dz * dz) > 250.0f"],
  ["levelrender_add_containers", "ct->obj_flags |= 8;", "ct->obj_flags |= 4;"],
  ["levelrender_add_lobjs", "base[index].flags |= 0x2000;", "base[index].flags |= 0x6000;"],
  ["levelrender_add_lobj", "d.x * d.x - radius * radius", "d.x * d.x + radius * radius"],
  ["levelrender_add_effects", "lamp_glow_fade_out(n->glow, reported_frametime);", ";"],
  ["levelrender_effect_apply_vis", "vis_flags & 0x400)", "vis_flags & 0x100)"],
  ["levelrender_add_effect_entry", "fx->kind != 4", "fx->kind != 3"],
  ["lamp_glows_draw", "gr_set_color(0xff, 0xff, 0xff, 0xff);", "gr_set_color(0xff, 0xff, 0xff, 0xfe);"],
  ["lamp_glow_update_lobjs", "if (o->lobj == occluder)", "if (o->lobj == occluder + 1)"],
  ["lamp_glow_update_effects", "if (j == i)", "if (j == i + 1)"],
  ["levelrender_sort_back_to_front", "gap /= 2) {", "gap /= 3) {"],
  ["levelrender_draw_health_bars", "v.sx = v.sx - 16.0f;", "v.sx = v.sx - 15.0f;"],
  ["overhead_label_slots_expire", "if (!overhead_label_slot_used[side][row])", "if (overhead_label_slot_used[side][row])"],
  ["levelrender_draw_speech_text", "int x_min = half * side + 10;", "int x_min = half * side + 11;"],
  ["overhead_label_place", "if (d1 > h)", "if (d1 >= h + 5)"],
  ["levelrender_draw_name_labels", "name_h + 3 + 3", "name_h + 3 + 2"],
  ["levelrender_draw_float_text", "gr_set_color(99, 139, 242", "gr_set_color(98, 139, 242"],
  ["levelrender_draw_speaker_icons", ".len_sq() < 100.0f", ".len_sq() < 90.0f"],
  ["levelrender_draw_list", "Character_lod_dist * 0.7f", "Character_lod_dist * 0.75f"],
  ["levelrender_rank_light", "if (w > weights[i])", "if (w >= weights[i] - 0.1f)"],
  ["levelrender_lobj_collect_projections", "l->flags & 0x400", "l->flags & 0x800"],
  ["levelrender_level_load", "levelrender_lobj_glow_map[i].occluder = -1;", "levelrender_lobj_glow_map[i].occluder = 0;"],
  ["detail_levels_parse_table", "d->unlock_medium = false;", "d->unlock_medium = true;"],
  ["levelrender_apply_lobj_detail_flag", "lobjs[i].flags |= 0x80000;", "lobjs[i].flags |= 0x40000;"],
  ["levelrender_level_unload", "fog_level_far_distance = 50.0f;", "fog_level_far_distance = 51.0f;"],
  ["levelrender_clear_draw_lists", "levelrender_sort_count = 0;", "levelrender_sort_count = 1;"],
  ["fog_set_distances", "fog_far_distance = fog_near_distance + 10.0f;", "fog_far_distance = fog_near_distance + 9.0f;"],
  ["fog_set_level_default", "fog_level_default_set = true;", ";"],
  ["fog_restore_level_default", "fog_far_distance = fog_level_far_distance;", "fog_far_distance = fog_level_near_distance;"],
  ["levelrender_get_flag_22fb6f7", "return levelrender_flag_22fb6f7;", "return !levelrender_flag_22fb6f7;"],
  ["fog_get_near_current", "(1.0f - fog_fade_amount)", "(0.9f - fog_fade_amount)"],
  ["fog_get_far_current", "if (15.0f > far_dist)", "if (14.0f > far_dist)"],
  ["level_vis_load", "level_rendered_layer = -1;", "level_rendered_layer = -2;"],
  ["level_vis_parse", "level_vis_set_records[level_num_vis_sets] = high;", "level_vis_set_records[level_num_vis_sets] = set;"],
  ["level_vis_reset", "v->sets_high = level_vis_set_lists;", "v->sets_high = level_vis_set_records;"],
  ["fog_set_high_camera_default", "fog_near_distance = 35.0f;", "fog_near_distance = 34.0f;"],
  ["fog_set_low_camera_default", "fog_far_distance = 30.0f;", "fog_far_distance = 31.0f;"],
  ["fog_set_color", "fog_color_g = g;", "fog_color_g = b;"],
  ["fog_set_layer", "level_layer_fog_far[layer] = b;", "level_layer_fog_far[layer] = a;"],
  ["level_vis_force_begin", "level_vis_forced = true;", "level_vis_forced = false;"],
  ["level_vis_invalidate", "level_vis_dirty = true;", "level_vis_dirty = false;"],
  ["level_vis_force_reset", "level_vis_force_count = 1;", "level_vis_force_count = 2;"],
  ["level_vis_force_add", "if (set)", "if (!set)"],
  ["level_vis_force_end", "level_vis_forced = false;", "level_vis_forced = true;"],
  ["fog_layer_set_snow", "level_layer_snow[layer] = snow;", "level_layer_snow[layer] = !snow;"],
  ["fog_layer_snow_allowed", "return level_layer_snow[layer];", "return !level_layer_snow[layer];"],
  ["fx_draw_flagged_particles", "em->flags &= ~0x10;", "em->flags &= ~0x11;"],
  ["overhead_label_slots_clear", "memset(overhead_label_slot_owner, 0, sizeof(overhead_label_slot_owner));", ";"],
  ["options_apply_detail", "lights_set_max_per_object(4);", "lights_set_max_per_object(3);"],
  ["detail_apply_level_settings", "suppressed = d->unlock_medium != 0;", "suppressed = d->unlock_high != 0;"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index), end = t.indexOf("\n}\n", def.index);
  if (at < 0 || at > end) throw new Error(`mutant ${fn}: "${from}" not found in the body`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "librender_scene.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "render_scene", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "render_scene", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_RENDER_SCENE"].map((d) => `-D${d}`),
  ...(checkGlue ? ["-DRUST_RENDER_SCENE_CHECK", "-DRS_CHECK_GLUE"] : []),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const tag0 = checkGlue ? "-cg" : "";
const glueObj = compile(join(src, "modern", "rust_render_scene.cpp"), join(out, `glue${tag0}.o`));
if (!checkGlue) {
  const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
  const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
    .filter((n) => !n.startsWith("render_scene_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
  const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
  if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
}
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "render_scene", "difftest.cpp"), join(out, `difftest${tag0}.o`));

function build(file, tag) {
  const objs = [compile(file, join(out, `unit${tag}.o`)), glueObj, testObj];
  const exe = join(out, `render_scene-difftest${tag}.exe`);
  // The image below 4 GiB: the vfx records hold 4-byte pointers.
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-Wl,--no-dynamicbase", "-Wl,--disable-high-entropy-va", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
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
  const { exe, stubs } = build(unit, tag0);
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "770000"), opt("--seed", "1"), opt("--only", "-1")], { stdio: "inherit" });
  if (r.status === null || r.status > 1) console.log(`the test ended with ${r.status} ${r.signal ?? ""}`);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(readFileSync(unit, "utf8"), m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "77000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 26 });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("render_scene difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
