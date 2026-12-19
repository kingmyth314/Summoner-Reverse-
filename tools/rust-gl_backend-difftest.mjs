// The differential test of the Rust port's gl_backend module (2026-12-19, round 11; src/rust/notes/gl_backend.md): the 44
// ported functions of vsdk/gr_opengl.cpp (the OpenGL back end) on random states, the C++ reference body against the Rust
// export, with stand-ins that log every call into OpenGL and other C++. See
// src/rust/pathfinding/src/gl_backend/difftest.cpp. No game files. Made from tools/rust-gr2d-difftest.mjs (round 10).
//
//   node tools/rust-gl_backend-difftest.mjs [--cases N (440000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all] [--check]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant and prints one line per mutant; exit code 0 only if every one was caught.
// --check: the check build's glue (RUST_GL_BACKEND_CHECK) and the real recorder (modern/gl_shims.cpp) on the same random
// calls, through the public names. Passes when it reports no difference, and when each planted fault
// ([Debug] RustGlBackendFault 1 and 2) is reported by it.
//
// The Rust module is compiled alone with rustc (gl_backend/difftest_root.rs). The unit is compiled with RUST_GL_BACKEND
// (its bodies become cpp_<name>), and the glue modern/rust_gl_backend.cpp for the Rust's shims. What nothing here defines is
// generated as a stub (named by a first link; --stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/gl_backend-difftest. It links an exe: run it through the build lock.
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
const out = join(repo, "build", "gl_backend-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unit = join(src, "vsdk", "gr_opengl.cpp");

// One deliberate change per ported function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["gl_convert_a8_to_rgba8888", "| 0xffffff;", "| 0xfffffe;"],
  ["gl_convert_565_to_rgb888", "& 0x3f) * 255) / 63", "& 0x3f) * 255) / 64"],
  ["gl_convert_888_to_rgb888", "*dst++ = s[2];", "*dst++ = s[0];"],
  ["gl_convert_4444_to_rgba8888", "(*sp >> 12) * 255) / 15", "(*sp >> 12) * 255) / 16"],
  ["gl_convert_1555_to_rgba8888", "if (*sp & 0x8000)", "if (!(*sp & 0x8000))"],
  ["gl_convert_8888_to_rgba8888", "for (x = bm_w; x < tex_w; x++)", "for (x = bm_w; x < tex_w - 1; x++)"],
  ["gl_convert_4444_to_rgba4444", "(p >> 12) | (p << 4)", "(p >> 12) | (p << 3)"],
  ["gl_convert_1555_to_rgba5551", "(ushort)~p >> 15", "(ushort)p >> 15"],
  ["gl_convert_888_to_rgba5551", "s[1] == 0xff", "s[1] == 0xfe"],
  ["gl_convert_8888_to_rgba4444", "(ushort)(s[3] >> 4)", "(ushort)(s[3] >> 5)"],
  ["gl_build_mipmaps", "uint p3 = s[pw + 1];", "uint p3 = s[pw];"],
  ["gr_opengl_tcache_close", "gl_tcache_entries = NULL;", ";"],
  ["gr_opengl_texture_init", "max_size = 2048;", "max_size = 1024;"],
  ["gr_opengl_delete_texture", "gl_texture_mem_used -= e->size;", ";"],
  ["gr_opengl_tcache_flush", "gl_texture_mem_used = 0;", ";"],
  ["gr_opengl_tcache_frame", "gl_frame_count++;", ";"],
  ["gr_opengl_create_texture", "levels != 1 ? GL_LINEAR_MIPMAP_LINEAR", "levels > 1 ? GL_LINEAR_MIPMAP_LINEAR"],
  ["gr_opengl_tcache_set", "gr_opengl_bound_texture[stage] = e->bitmap;", "gr_opengl_bound_texture[stage] = bm;"],
  ["gr_opengl_mark_texture_dirty", "if (gr_opengl_bound_texture[1] == bm)", "if (gr_opengl_bound_texture[0] == bm)"],
  ["gr_opengl_tcache_free", "gl_tcache_entries[frame].bitmap = -1;", ";"],
  ["gr_opengl_get_current_mode", "return &gr_opengl_current_mode;", "return &gr_opengl_current_mode + 1;"],
  ["gr_opengl_set_mode", "glDepthFunc(GL_EQUAL);", "glDepthFunc(GL_LEQUAL);"],
  ["gr_opengl_page_in", "if (bm > -1)", "if (bm > 100)"],
  ["gr_opengl_set_bitmap", "gr_opengl_set_mode(mode);", ";"],
  ["gl_init_multitexture", "num_units < 2", "num_units < 1"],
  ["gl_extension_supported", "if (extensions == NULL)\n        return false;", "if (extensions == NULL)\n        return true;"],
  ["gr_opengl_init_context", "glCullFace(GL_FRONT);", "glCullFace(GL_BACK);"],
  ["gr_opengl_init", "\"GL_APPLE_packed_pixel\"", "\"GL_APPLE_packed_pixelz\""],
  ["gr_opengl_close", "gr_opengl_tcache_close();", ";"],
  ["gr_opengl_flip", "if (gl_context_initialized)", "if (!gl_context_initialized)"],
  ["gr_opengl_clear", "gr_screen.offset_x + 1,", "gr_screen.offset_x,"],
  ["gr_opengl_zbuffer_clear", "gr::Mode(0, 0, 0, 0, 4, 0)", "gr::Mode(0, 0, 0, 0, 3, 0)"],
  ["gr_opengl_set_viewport", "gr_screen.clip_top + gr_screen.offset_y, -1.0, 1.0);", "gr_screen.clip_top, -1.0, 1.0);"],
  ["gr_opengl_apply_tint", "rgb[1] = (ubyte)(sum * gr_tint_g);", "rgb[1] = (ubyte)(sum * gr_tint_g + 0.5f);"],
  ["gr_opengl_bitmap", "(float)(sx + sw)", "(float)(sx + sh)"],
  ["gr_opengl_set_color", "{\n}", "{ gl_frame_count++; }"],
  ["gr_opengl_line", "(int)(gr_screen.offset_y + y2)", "(int)(gr_screen.offset_y + y2 + 0.5f)"],
  ["gr_opengl_line_3d", "gr_vertex_depth(v2)", "gr_vertex_depth(v1)"],
  ["gl_setup_multitexture_state", "glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP);", "glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);"],
  ["gr_opengl_tmapper", "t[1] = t[3] * (gr_opengl_texture_v_scale * v->v);", "t[1] = t[3] * (float)(gr_opengl_texture_v_scale * v->v);"],
  ["gr_opengl_read_backbuffer", "top[3] = 0xff;", ";"],
  ["gr_opengl_set_fog", "* 1.01f;", "* 1.02f;"],
  ["gr_opengl_set_antialias", "{\n}", "{ gl_frame_count += on; }"],
  ["clamp_ubyte", "else if (*v > hi)", "else if (*v > hi + 1)"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index), end = t.indexOf("\n}\n", def.index) + 3;
  if (at < 0 || at >= end) throw new Error(`mutant ${fn}: "${from}" not found in the body`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}
for (const m of MUTANTS) mutate(readFileSync(unit, "utf8") + "\n", m);   // each must apply, in every run

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => {
  const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0 && what) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};
const lib = join(out, "libgl_backend.a"), rustDir = join(repo, "src", "rust", "pathfinding", "src", "gl_backend");
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "gl_backend", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const WIN = ["GetDC", "ReleaseDC", "GetClientRect", "ClientToScreen", "SetPixelFormat", "DescribePixelFormat", "MessageBoxA",
  "wglCreateContext", "wglDeleteContext", "wglMakeCurrent", "wglGetProcAddress", "exit"];
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_GL_BACKEND"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "vsdk")];
const WINFLAGS = WIN.map((n) => `-D${n}=t_${n}`);
const compile = (u, obj, extra = []) => (tool(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], `compile ${u}`), obj);

const built = {};
function build(file, tag, checkBuild) {
  const extra = [...WINFLAGS, ...(checkBuild ? ["-DRUST_GL_BACKEND_CHECK", "-DGLB_TEST_CHECK"] : [])];
  const kind = checkBuild ? "-check" : "";
  if (!built[kind]) {
    built[kind] = [compile(join(src, "modern", "rust_gl_backend.cpp"), join(out, `rust_gl_backend${kind}.o`), extra),
      compile(join(rustDir, "difftest.cpp"), join(out, `difftest${kind}.o`), extra)];
    if (checkBuild) built[kind].push(compile(join(src, "modern", "gl_shims.cpp"), join(out, "gl_shims.o"), extra));
  }
  const objs = [compile(file, join(out, `unit${tag}.o`), extra), ...built[kind]];
  const exe = join(out, `gl_backend-difftest${tag}.exe`);
  const link = (more, what) => tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...more, lib], what);
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t4096\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  tool(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], "stubs");
  link([so], "link");
  return { exe, stubs };
}

if (args.includes("--check")) {
  const { exe } = build(unit, "-check", true);
  let bad = 0;
  for (const fault of [0, 1, 2]) {
    const r = spawnSync(exe, [opt("--cases", "220000"), opt("--seed", "1"), String(fault)], { encoding: "latin1", maxBuffer: 1 << 28 });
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
  const { exe, stubs } = build(unit, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""}); ${MUTANTS.length} mutants apply`);
  if (args.includes("--no-run")) process.exit(0);
  const r = spawnSync(exe, [opt("--cases", "440000"), opt("--seed", "1")], { stdio: "inherit" });
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(readFileSync(unit, "utf8") + "\n", m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "44000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 28 });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
