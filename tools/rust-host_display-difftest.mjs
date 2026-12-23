// The differential test of host_display's pure part (round 14 stage 2, 2026-12-22; src/rust/notes/display_host.md): the
// arithmetic of the Rust display, brightness and settings host (src/rust/pathfinding/src/host_display/pure.rs, cfmt.rs) against
// the C++ units' own code and the C runtime, out of the game.
//
//   node tools/rust-host_display-difftest.mjs [--cases N (200000)] [--seed S (1)] [--mutate NAME|all]
//
// The C++ side (src/rust/pathfinding/src/host_display/difftest.cpp) includes extracted.h, which this tool writes from the units'
// source: get_map's body, round_int and window_rect (modern/display.cpp), the viewport's edge mapping, the thumbnail's box
// filter, the two capture down-samplings and the BMP headers (display.cpp), modern_log's line and the address table's fscanf
// loop, qsort and look-up (modern/host.cpp), the gamma ramp's loop (modern/gamma.cpp), the FNV hash (modern/host_trace.cpp) and
// the glue's message formatting (modern/rust_host_display.cpp). It is built with the 64-bit player build's clang flags, so its
// printf and fscanf are the game's. The Rust (pure.rs and cfmt.rs alone, host_display/difftest_root.rs) is compiled with rustc.
// --mutate NAME: the negative control, pure.rs or cfmt.rs copied with one deliberate change (the table below); the named row must
// report differences. --mutate all runs each; exit 0 only if every one is caught.
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/host_display-difftest.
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
const out = join(repo, "build", "host_display-difftest");
mkdirSync(out, { recursive: true });
const modern = join(repo, "src", "decomp", "modern");
const tdir = join(repo, "src", "rust", "pathfinding", "src", "host_display");

// [name, file, text, replacement, the row that must see it]
const MUTANTS = [
  ["map-round", "pure.rs", "let off_x = ((cw as f64 - max_w as f64 * scale) / 2.0 + 0.5) as i32;", "let off_x = ((cw as f64 - max_w as f64 * scale) / 2.0) as i32;", "map"],
  ["map-shift", "pure.rs", "        m.off_y_top += d;\n        m.menu_shift = state != 4;", "        m.off_y_top += d;\n        m.menu_shift = true;", "map"],
  ["map-panel", "pure.rs", "let panel = state == 4 && full_panel();", "let panel = full_panel() && state == 4;", "map"],
  ["win-centre", "pure.rs", "let mut x = wa.left + ((wa.right - wa.left) - ww) / 2;", "let mut x = wa.left + ((wa.right - wa.left) - ww + 1) / 2;", "window_rect"],
  ["win-fit", "pure.rs", "if fit < 1.0 && fit > 0.0 {", "if fit < 0.999 && fit > 0.0 {", "window_rect"],
  ["round-neg", "pure.rs", "(if v < 0.0 { v - 0.5 } else { v + 0.5 }) as i32", "(v + 0.5) as i32", "viewport"],
  ["box-min", "pure.rs", "            sy1 = sy0 + 1;", "            sy1 = sy0;", "box"],
  ["bgra-row", "pure.rs", "(((h - 1 - y * s) as isize as usize)", "(((h - 1 - y) as isize as usize)", "capture"],
  ["bmp-size", "pure.rs", "(54u32.wrapping_add(image))", "(54u32.wrapping_add(image).wrapping_add(2))", "bmp"],
  ["scan-0x", "pure.rs", "        *i += 2;\n    }", "    }", "scan"],
  ["scan-sign", "pure.rs", "Some(if neg { v.wrapping_neg() } else { v })", "Some(v)", "scan"],
  ["sumva-size", "pure.rs", "(if r.size != 0 { r.size } else { 1 })", "(if r.size != 0 { r.size + 1 } else { 1 })", "sum_va"],
  ["log-room", "pure.rs", "let room = 1024 - t - 3;", "let room = 1024 - t - 4;", "log"],
  ["ramp-clamp", "pure.rs", "table[i].clamp(0, 255)", "table[i].clamp(0, 254)", "ramp"],
  ["fnv-prime", "pure.rs", "wrapping_mul(1099511628211)", "wrapping_mul(1099511628213)", "fnv"],
  ["hx-zero", "cfmt.rs", "        if v == 0 {\n            return self.s(b\"0\");", "        if v == 1 {\n            return self.s(b\"0\");", "fmt"],
  ["g-exp", "cfmt.rs", "if !(-4..6).contains(&x) {", "if !(-5..6).contains(&x) {", "fmt"],
  ["g-strip", "cfmt.rs", "    if *m > 0 && b[*m - 1] == b'.' {\n        *m -= 1;\n    }", "", "fmt"],
];

// ---- extracted.h: the C++ units' own code ----
const read = (f) => readFileSync(f, "latin1").replace(/\r\n/g, "\n");
function between(t, file, start, end, inclusiveEnd) {
  const a = t.indexOf(start);
  if (a < 0) throw new Error(`${file}: "${start}" not found`);
  const b = t.indexOf(end, a + start.length);
  if (b < 0) throw new Error(`${file}: "${end}" not found after "${start}"`);
  return t.slice(a, inclusiveEnd ? b + end.length : b);
}
const disp = read(join(modern, "display.cpp")), host = read(join(modern, "host.cpp")), gam = read(join(modern, "gamma.cpp"));
const ht = read(join(modern, "host_trace.cpp")), glue = read(join(modern, "rust_host_display.cpp"));
const D = (s, e, inc) => between(disp, "display.cpp", s, e, inc);
const H = (s, e, inc) => between(host, "host.cpp", s, e, inc);
writeFileSync(join(out, "extracted.h"), `// Written by tools/rust-host_display-difftest.mjs from the units' source; do not edit.
#pragma once
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
struct dt_screen { int max_w, max_h; };
static dt_screen gr_screen;
static int gameseq_state_cur;
static int dt_panel, dt_panel_calls, dt_center;
static bool exp_ws_full_panel() { dt_panel_calls++; return dt_panel != 0; }
static int modern_ini_int(const char *, const char *, int) { return dt_center; }
// modern/display.cpp
${D("struct display_map {", "};\n", true)}
static int display_center_menus = -1;
static bool cpp_map(RECT rc, display_map *m)
{
${D("    m->cw = rc.right - rc.left;", "    return true;\n}\n", true)}
${D("static int round_int(double v)", "\n", true)}
static bool display_borderless;
static int display_window_w, display_window_h;
static RECT dt_wa;
static BOOL dt_spi(UINT, UINT, PVOID p, UINT) { *(RECT *)p = dt_wa; return TRUE; }
#define SystemParametersInfoA dt_spi
${D("static void window_rect(HWND, RECT *out)\n{", "\n}\n", true)}
#undef SystemParametersInfoA
static void cpp_viewport(display_map m, int x, int y, int w, int h, int *o)
{
${D("    int x0 = m.off_x + round_int(x * m.scale), x1", "    glViewport(x0", false)}
    o[0] = x0; o[1] = y0; o[2] = x1; o[3] = y1;
}
static void cpp_box(unsigned char *src, int fw, int fh, void *data, int w, int h)
{
${D("    unsigned char *dst = (unsigned char *)data;", "    free(src);", false)}
}
static void cpp_down_bgr(const unsigned char *full, int stride, int s, int ow, int oh, int ostride, unsigned char *half)
{
${D("        for (int y = 0; y < oh; y++)\n            for (int x = 0; x < ow; x++)\n                memcpy(half + y * ostride + x * 3, full", ";\n", true)}
}
static void cpp_down_bgra(const unsigned char *bgra, int w, int h, int s, int ow, int oh, int ostride, unsigned char *half)
{
${D("        for (int y = 0; y < oh; y++)   // bottom-up rows", ";\n", true)}
}
static void cpp_bmp(int ow, int oh, int ostride, unsigned char *out)
{
${D("        BITMAPFILEHEADER fh = {", "        fh.bfSize = fh.bfOffBits + ih.biSizeImage;\n", true)}
    memcpy(out, &fh, 14);
    memcpy(out + 14, &ih, 40);
}
// modern/host.cpp
static int cpp_log_line(char *out, SYSTEMTIME t, const char *fmt, ...)
{
    char line[1024];
${H("    int n = _snprintf(line, sizeof line,", "    line[n++] = '\\n';\n", true)}
    memcpy(out, line, n);
    return n;
}
${H("struct addr_row {", "\n", true)}
static addr_row *host_rows;
static int host_num_rows;
static long long host_slide;
static void cpp_load(FILE *f)
{
    free(host_rows);
    host_rows = NULL;
    host_num_rows = 0;
${H("    int cap = 16384;", "    host_slide =", false)}
}
static void *cpp_sum_va(unsigned int sum_addr)
{
${H("    size_t lo = 0, hi = (size_t)host_num_rows;", "\n}\n", true)}
// modern/gamma.cpp
static int gr_gamma_ramp[256];
static void cpp_ramp(unsigned short *out)
{
${between(gam, "gamma.cpp", "        static WORD ramp[3][256];", "        BOOL set", false)}
    memcpy(out, ramp, sizeof ramp);
}
// modern/host_trace.cpp
${between(ht, "host_trace.cpp", "unsigned long long modern_host_trace_hash", "\n}\n", true)}
// modern/rust_host_display.cpp (the glue's modern_log)
static char glue_msg[2048];
static size_t glue_format_v(const char *fmt, ...)
{
${between(glue, "rust_host_display.cpp", "    char msg[2048];\n    va_list ap;", "    msg[r < 0 ? sizeof msg - 1 : r] = 0;\n", true)}
    memcpy(glue_msg, msg, sizeof msg);
    return strlen(glue_msg);
}
#define glue_format(s) glue_format_v("%s", s)
`);

const cargo = findCargo();
if (!cargo) { console.error("rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const r = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "host_display_dt", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (r.status) { console.error(`rustc failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return lib;
}
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  "-DFIXED_BUILD", "-DEXPERIMENTAL_BUILD", "-DMODERN_BUILD", "-I", out];
const obj = join(out, "difftest.o");
{
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(tdir, "difftest.cpp"), "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}
function link(lib, tag) {
  const exe = join(out, `host_display-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, obj, lib, "-luser32"], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function run(exe, cases) {
  const r = spawnSync(exe, [String(cases), opt("--seed", "1"), join(out, "scan.tmp")], { encoding: "latin1", maxBuffer: 1 << 26 });
  const o = (r.stdout || "") + (r.stderr || "");
  if (!/host_display difftest:/.test(o)) { console.error(`no result (exit ${r.status})\n${o.slice(-3000)}`); process.exit(1); }
  const rows = new Map();
  for (const m of o.matchAll(/^\s+(\S+)\s+(\d+) cases (\d+) differences/gm)) rows.set(m[1], [Number(m[2]), Number(m[3])]);
  return { o, rows };
}

const mut = opt("--mutate");
if (!mut) {
  const exe = link(buildRust(join(tdir, "difftest_root.rs"), join(out, "libhost_display_dt.a")), "");
  const t0 = Date.now();
  const { o, rows } = run(exe, Number(opt("--cases", "200000")));
  process.stdout.write(o);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit([...rows.values()].some((r) => r[1]) || !rows.size || [...rows.values()].some((r) => !r[0]) ? 1 : 0);
}
const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const [name, file, from, to, rowName] of list) {
  const text = readFileSync(join(tdir, file), "utf8").replace(/\r\n/g, "\n");
  if (!text.includes(from)) { console.error(`mutant ${name}: text not found in ${file}`); process.exit(2); }
  const other = file === "pure.rs" ? "cfmt.rs" : "pure.rs";
  writeFileSync(join(out, `mutant_${file}`), text.replace(from, to));
  writeFileSync(join(out, `mutant_${other}`), readFileSync(join(tdir, other), "utf8"));
  writeFileSync(join(out, "mutant_root.rs"), readFileSync(join(tdir, "difftest_root.rs"), "utf8")
    .replace('#[path = "pure.rs"]', `#[path = "${join(out, "mutant_pure.rs").replace(/\\/g, "/")}"]`)
    .replace('#[path = "cfmt.rs"]', `#[path = "${join(out, "mutant_cfmt.rs").replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(join(out, "mutant_root.rs"), join(out, "libhost_display_dt-mutant.a")), "-mutant");
  const { rows } = run(exe, 40000);
  const r = rows.get(rowName);
  const caught = r && r[1] > 0;
  if (!caught) missed++;
  console.log(`mutant ${name}: ${r ? `${r[1]} differences in ${r[0]} ${rowName} cases` : "no row"} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
