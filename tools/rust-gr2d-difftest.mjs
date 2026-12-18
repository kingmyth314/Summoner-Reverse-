// The differential test of the Rust port's gr2d module (2026-12-18, round 10; src/rust/notes/gr2d.md): the 63 ported
// functions of vsdk/gr.cpp (the 2D drawing layer) and vsdk/gr_font.cpp (the fonts) on random states, the C++ reference
// body against the Rust export, with stand-ins that log every call into the back ends and other C++. See
// src/rust/pathfinding/src/gr2d/difftest.cpp. No game files. Made from tools/rust-automap-difftest.mjs (round 9).
//
//   node tools/rust-gr2d-difftest.mjs [--cases N (1260000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all] [--check]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn and prints one line per mutant; exit code 0 only if every one was caught.
// --check: the check build's glue (RUST_GR2D_CHECK) on the same random calls, through the public names. Passes when
// it reports no difference, and when each planted fault ([Debug] RustGr2dFault 1 to 3) is reported by it.
//
// The Rust module is compiled alone with rustc (gr2d/difftest_root.rs). The units are compiled with RUST_GR2D (their
// bodies become cpp_<name>), and the glue modern/rust_gr2d.cpp for the Rust's shims; without --check the glue object's
// functions other than the shims are renamed (llvm-objcopy --redefine-sym), so the test's own public names, which call
// the C++ bodies, win. The window calls are renamed t_<name> by -D. What nothing here defines is generated as a stub
// (named by a first link; --stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/gr2d-difftest. It links an exe: run it through the build lock.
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
const out = join(repo, "build", "gr2d-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { gr: join(src, "vsdk", "gr.cpp"), font: join(src, "vsdk", "gr_font.cpp") };

// One deliberate change per ported function: [unit, function, text in its body, replacement, shown name]. Applied to the
// first match after the function's definition line.
const MUTANTS = [
  ["gr", "cmd_level_fog", "Gr_level_fog_multiplier = command_argument_float;", "Gr_alpha_fog_ratio = command_argument_float;"],
  ["gr", "cmd_alpha_fog", "\"%s is %f\\n\"", "\"%s is %g\\n\""],
  ["gr", "cmd_gr_show_stats", "Gr_show_stats ^= 1;", "Gr_show_stats = 1;"],
  ["gr", "cmd_antialiasing", "cmd_antialiasing_on = !cmd_antialiasing_on;", "cmd_antialiasing_on = true;"],
  ["gr", "gr_init", "gr_screen.aspect = aspect * 0.75f;", "gr_screen.aspect = aspect * 0.7f;"],
  ["gr", "gr_check_dual_monitors", "atoi(value) != 0", "atoi(value) > 1"],
  ["gr", "gr_set_vsync", "gr_screen.vsync = on;", "gr_screen.vsync = true;"],
  ["gr", "gr_screen_width", "return gr_screen.max_w;", "return gr_screen.max_h;"],
  ["gr", "gr_screen_height", "return gr_screen.max_h;", "return gr_screen.max_w;"],
  ["gr", "gr_deactivate", "gr_initialized && ", ""],
  ["gr", "gr_fade_out", "ms <= 0", "ms < 0"],
  ["gr", "gr_fade_in", "ms * 0.001f", "ms * 0.0011f"],
  ["gr", "gr_get_fade_level", "return 0.0f;", "return 0.5f;"],
  ["gr", "gr_draw_fade", "gr_fade_time <= gr_fade_duration", "gr_fade_time < gr_fade_duration"],
  ["gr", "gr_close", "gr_close_fonts();", ";"],
  ["gr", "cpp_set", "this->a = (ubyte)a;", "this->a = (ubyte)r;", "Color::set"],
  ["gr", "gr::set_clip", "gr_screen.clip_right = -gr_screen.offset_x;", "gr_screen.clip_right = 0;"],
  ["gr", "gr_get_aspect", "return gr_screen.aspect;", "return gr_screen.aspect + 0.5f;"],
  ["gr", "gr_get_clip", "*w = gr_screen.clip_width;", "*w = gr_screen.clip_right;"],
  ["gr", "gr::reset_clip", "gr_screen.max_h);", "gr_screen.max_w);"],
  ["gr", "gr_clear", "gr_opengl_clear();", "gr_opengl_zbuffer_clear();"],
  ["gr", "gr_page_in", "gr_opengl_page_in(bm, 0);", "gr_opengl_page_in(bm, flags);"],
  ["gr", "gr_flip", "gr_poly_buffer_flush();", ";"],
  ["gr", "gr_zbuffer_clear", "gr_zbuffer_enabled = false;", "gr_zbuffer_enabled = true;"],
  ["gr", "gr_set_gamma", "(gr_x87_t)pow(i * GR_INV_255, gamma)", "(float)pow(i * (1.0f / 255.0f), gamma + 0.001f)"],
  ["gr", "gr_set_color", "a == gr_screen.current_color.a)", "(ubyte)a == gr_screen.current_color.a)"],
  ["gr", "gr_set_color_ptr", "c->b, c->a", "c->a, c->b"],
  ["gr", "gr_set_alpha", "(ubyte)a;", "(ubyte)(a | 1);"],
  ["gr", "gr_set_texture", "gr_screen.current_bitmap_2 = bm2;", "gr_screen.current_bitmap_2 = bm;"],
  ["gr", "gr_mark_texture_dirty", "gr_opengl_mark_texture_dirty(bm);", "gr_opengl_mark_texture_dirty(bm + 1);"],
  ["gr", "gr_bitmap_ex", "if (w < 1)", "if (w < 2)"],
  ["gr", "gr_bitmap_stretched", "gr_opengl_bitmap(bm, x, y, w, h, sx, sy, sw, sh, mode);", "gr_opengl_bitmap(bm, x, y, w, h, sx, sy, sh, sw, mode);"],
  ["gr", "gr_bitmap", "if (dx2 > gr_screen.clip_right)", "if (dx2 > gr_screen.clip_right + 1)"],
  ["gr", "gr_bitmap_float", "(hs - wc) + x", "(float)(hs - wc) + x"],
  ["gr", "gr_line", "y1 = (clip_left - x1) * (y2 - y1) / (x2 - x1) + y1;", "y1 = (float)((clip_left - x1) * (y2 - y1) / (x2 - x1)) + y1;"],
  ["gr", "gr_rect", "if (w > 0)", "if (w >= 0)"],
  ["gr", "gr_is_mode_supported", "return true;", "return false;"],
  ["gr", "gr_get_video_memory_mb", "return 64;", "return 8;"],
  ["gr", "gr_tmapper", "gr_opengl_tmapper(nv, verts, mode);", "gr_opengl_tmapper(nv - 1, verts, mode);"],
  ["gr", "gr_tmapper_multipass", "alpha = 0xff;", "alpha = pass->a;"],
  ["gr", "gr_noop_507d20", "{\n}", "{ gr_text_pos_x = flags; }"],
  ["gr", "gr_read_backbuffer", "gr_opengl_read_backbuffer(x, y,", "gr_opengl_read_backbuffer(y, x,"],
  ["gr", "gr_set_fog", "gr_screen.fog_vertex_near = gr_screen.fog_vertex_far - range;", "gr_screen.fog_vertex_near = gr_screen.fog_vertex_far;"],
  ["gr", "gr_set_tint", "gr_screen.tint_g = g;", "gr_screen.tint_g = r;"],
  ["gr", "gr_tcache_flush", "gr_screen.current_bitmap_2 = -1;", ";"],
  ["gr", "gr_tcache_free", "gr_opengl_tcache_free(bm);", "gr_opengl_mark_texture_dirty(bm);"],
  ["gr", "rgb_to_lightened_grey", "gr_x87_t avg", "float avg"],
  ["gr", "gr_set_antialias", "if (gr_antialias_enabled)", "if (!gr_antialias_enabled)"],
  ["gr", "gr_set_alpha_test", "gr_glide_set_alpha_test(enable);", "gr_glide_set_alpha_test(!enable);"],
  ["font", "gr_close_fonts", "f->signature = 0;", ";"],
  ["font", "gr_font_is_whitespace", "c == '\\t' ||", ""],
  ["font", "gr_font_is_space", "c == '\\t'", "c == '\\n'"],
  ["font", "gr_font_french_punct", "c == '?' ||", ""],
  ["font", "gr_get_font_height", "return 16;", "return 15;"],
  ["font", "gr_get_font_height2", "gr_current_font->height2;", "gr_current_font->height;"],
  ["font", "gr_get_string_size", "if (*s)", "if (1)"],
  ["font", "gr_font_get_char", "kp->ch1 < j", "kp->ch1 <= j"],
  ["font", "gr_load_font", "height2 > -1", "height2 > 0"],
  ["font", "gr_font_create", "alpha * 255 / 14", "alpha * 254 / 14"],
  ["font", "gr_string", "cy += h;", "cy += h + 1;"],
  ["font", "gr_font_center_x", "&& *s != '\\n'", ""],
  ["font", "gr_font_fit_string", "if (!in_space)", "if (1)"],
  ["font", "gr_split_str", "if (w >= max_w) {", "if (w > max_w) {"],
];
const shown = (m) => m[4] || m[1];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index), end = t.indexOf("\n}\n", def.index) + 3;
  if (at < 0 || at >= end) throw new Error(`mutant ${fn}: "${from}" not found in the body`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}
for (const m of MUTANTS) mutate(readFileSync(units[m[0]], "utf8"), m);   // each must apply, in every run

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => {
  const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0 && what) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};
const lib = join(out, "libgr2d.a"), rustDir = join(repo, "src", "rust", "pathfinding", "src", "gr2d");
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "gr2d", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const WIN = ["AdjustWindowRect", "SystemParametersInfoA", "ShowWindow", "SetWindowLongA", "SetWindowPos", "SetActiveWindow",
  "SetForegroundWindow", "GetSystemMetrics", "GetEnvironmentVariableA"];
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GR2D"].map((d) => `-D${d}`),
  ...WIN.map((n) => `-D${n}=t_${n}`), "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "vsdk")];
const compile = (u, obj, extra = []) => (tool(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], `compile ${u}`), obj);

const built = {};
function build(files, tag, checkBuild) {
  const extra = checkBuild ? ["-DRUST_GR2D_CHECK", "-DGR2D_TEST_CHECK"] : [];
  const kind = checkBuild ? "-check" : "";
  const glueObj = join(out, `rust_gr2d${kind}.o`), testObj = join(out, `difftest${kind}.o`);
  if (!built[kind]) {
    compile(join(src, "modern", "rust_gr2d.cpp"), glueObj, extra);
    compile(join(rustDir, "difftest.cpp"), testObj, extra);
    if (!checkBuild) {
      // Every function the glue defines except the shims gets another name, so the test's public names win.
      const nm = tool(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], "llvm-nm");
      const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
        .filter((n) => !/gr2d_(cb|w)_/.test(n)).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
      tool(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], "llvm-objcopy");
    }
    built[kind] = true;
  }
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`), extra));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `gr2d-difftest${tag}.exe`);
  const link = (more, what) => tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...more, lib], what);
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  tool(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], "stubs");
  link([so], "link");
  return { exe, stubs };
}

if (args.includes("--check")) {
  const { exe } = build(units, "-check", true);
  let bad = 0;
  for (const fault of [0, 1, 2, 3]) {
    const r = spawnSync(exe, [opt("--cases", "630000"), opt("--seed", "1"), String(fault)], { encoding: "latin1", maxBuffer: 1 << 28 });
    const m = /at exit: (\d+) differences in (\d+) compared calls/.exec(r.stdout || "");
    const ok = r.status === 0 && m && Number(m[2]) > 0 && (Number(m[1]) > 0) === (fault > 0);
    if (!ok) bad++;
    console.log(`check build, fault ${fault}: exit ${r.status}, ${m ? `${m[1]} differences in ${m[2]} compared calls` : "no report"} -> ${ok ? "as expected" : "WRONG"}`);
    if (!ok || args.includes("--log")) console.log(r.stdout + r.stderr);
    else if (fault) console.log("  " + (r.stdout.split(/\r?\n/).find((l) => l.includes(" differs ")) || "").trim());
  }
  process.exit(bad ? 1 : 0);
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""}); ${MUTANTS.length} mutants apply`);
  if (args.includes("--no-run")) process.exit(0);
  const r = spawnSync(exe, [opt("--cases", "1260000"), opt("--seed", "1")], { stdio: "inherit" });
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => shown(m) === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map(shown).join(", ")}`); process.exit(2); }
let missed = 0;
for (const [mi, m] of list.entries()) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: file }, `-mutant${mi}`);
  const r = spawnSync(exe, [opt("--cases", "126000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 28 });
  const row = new RegExp(`^\\s+${shown(m)}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${shown(m)}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
