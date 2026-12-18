// The differential test of the Rust port's options module (2026-12-17, round 9; src/rust/notes/options.md): all 36
// functions of game/new_options.cpp (the options screen, screen 12), the C++ reference body against the Rust export,
// on random states, with stand-ins that log every call into other C++ and answer from a hash of the case and the
// call's place. See src/rust/pathfinding/src/options/difftest.cpp. No game files. Made from
// tools/rust-options-difftest.mjs (round 8).
//
//   node tools/rust-options-difftest.mjs [--cases N (360000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (36,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/options/difftest_root.rs). The unit is compiled
// with RUST_OPTIONS (its bodies become cpp_<name>), the glue modern/rust_options.cpp for the Rust's shims; the glue
// object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public names,
// which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a first link;
// --stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/options-difftest. Exit code: the test's (0 = no difference). It links an exe: run it through the build lock.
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
const out = join(repo, "build", "options-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { options: join(src, "game", "new_options.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["options", "options_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.4f);"],
  ["options", "options_init", "options_flags = 2;", "options_flags = 3;"],
  ["options", "options_set_sfx_volume", "snd_set_group_volume(0, volume);", "snd_set_group_volume(1, volume);"],
  ["options", "options_set_music_volume", "- options_buttons[2].w / 2;", "- options_buttons[2].w / 3;"],
  ["options", "options_set_camera_speed", "speed = 2.0f;", "speed = 2.1f;"],
  ["options", "options_apply_gamma", "gamma = 0.7f;", "gamma = 0.75f;"],
  ["options", "options_set_eax", "eax_mute_reverb();", "eax_restore_reverb();"],
  ["options", "options_set_solo_confirm", "options_buttons[9].flags |= 1;", "options_buttons[9].flags |= 3;"],
  ["options", "options_set_invert_camera", "options_buttons[17].flags |= 1;", "options_buttons[16].flags |= 1;"],
  ["options", "options_set_dialogue_camera", "options_buttons[24].flags |= 1;", "options_buttons[24].flags |= 5;"],
  ["options", "options_set_cfg_3c", "options_buttons[28].flags |= 1;", "options_buttons[26].flags |= 1;"],
  ["options", "options_set_combat_flag", "options_buttons[13].flags |= 1;", "options_buttons[13].flags = 1;"],
  ["options", "options_set_party_model_detail", "options_buttons[32].flags |= 1;", "options_buttons[33].flags |= 1;"],
  ["options", "options_set_model_detail", "options_buttons[38].flags |= 1;", "options_buttons[38].flags ^= 1;"],
  ["options", "options_set_texture_quality", "case 1:", "case 3:"],
  ["options", "options_set_lightmaps_off", "options_edit.lightmaps_off = true;", "options_edit.lightmaps_off = false;"],
  ["options", "options_set_cfg_21", "options_buttons[48].flags &= ~1;", "options_buttons[48].flags &= ~3;"],
  ["options", "options_set_detail_24", "options_buttons[54].flags |= 1;", "options_buttons[55].flags |= 1;"],
  ["options", "options_set_fog_quality", "options_buttons[58].flags |= 1;", "options_buttons[59].flags |= 1;"],
  ["options", "options_set_antialias", "gr_antialias_enabled ? on : false;", "gr_antialias_enabled ? on : true;"],
  ["options", "options_set_cfg_34", "options_buttons[68].flags |= 1;", "options_buttons[67].flags |= 1;"],
  ["options", "options_leave", "if (options_flags & 4)", "if (options_flags & 2)"],
  ["options", "options_mouse_in_panel", "return true;", "return x < 500;"],
  ["options", "options_apply_and_save", "(pxo_cfg_flags & ~2) | 1;", "(pxo_cfg_flags & ~2) | 3;"],
  ["options", "options_restore_volumes", "music_set_volume(Summoner_options.music_volume);", "music_set_volume(Summoner_options.sfx_volume);"],
  ["options", "options_frame", "options_buttons[i].flags &= ~2;", "options_buttons[i].flags &= ~3;"],
  ["options", "options_handle_click", "margin / 2,", "margin / 3,"],
  ["options", "options_close", "interface_set_screen(14, 0);", "interface_set_screen(13, 0);"],
  ["options", "options_update_buttons", "mouse_is_down(0)", "mouse_is_down(1)"],
  ["options", "options_button_action", "options_set_fog_quality(1);", "options_set_fog_quality(2);"],
  ["options", "options_drag_sliders", "v = v * 1.5f + 0.7f;", "v = v * 1.5f + 0.75f;"],
  ["options", "options_draw", "if (options_mouse_mode == 3)", "if (options_mouse_mode == 2)"],
  ["options", "options_draw_sfx_slider", "gr_rect(x, y, w, h, gr_rect_mode, 1.0f);", "gr_rect(x, y, w + 1, h, gr_rect_mode, 1.0f);"],
  ["options", "options_draw_music_slider", "gr_rect_mode, 1.0f);", "gr_rect_mode, 0.5f);"],
  ["options", "options_draw_camera_speed_slider", "int h = options_camera_slider_size[resolution_index][1];", "int h = options_camera_slider_size[resolution_index][0];"],
  ["options", "options_draw_gamma_slider", "if (w > 0)", "if (w >= 0)"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "liboptions.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "options", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "options", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_OPTIONS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_options.cpp"), join(out, "rust_options.o"));
// Every function the glue defines except the shims (options_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("options_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "options", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `options-difftest${tag}.exe`);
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
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "360000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: file }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "36000" : "360000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("options difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
