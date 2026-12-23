// The differential test of the Rust port of libjpeg 6b's compression path (round 14 stage 2, 2026-12-22; src/rust/notes/jpeg.md):
// random pictures and parameter sets (sizes from 1x1 to 1280x960, qualities, the three DCTs, optimised tables, smoothing, restart
// intervals, sampling factors, colour spaces, sequential multi-scan scripts, markers, row chunks, and a third of the cases exactly
// the game's jpeg_write_file) through the C library and through the Rust; the files must be byte-identical. See
// src/rust/pathfinding/src/host_jpeg/difftest.cpp. Also a layout check: every field offset of the five public structures, the C
// header's offsetof against the Rust's offset_of!.
//
//   node tools/rust-jpeg-difftest.mjs [--cases N (3000)] [--seed S (1)] [--objs DIR] [--mutate N|A-B|all] [--faults] [--no-run]
//
// The C library is compiled from third_party/jpeg6b/jpeg-6b with the 64-bit build's clang flags (link-build.mjs: clangFlags for x64,
// -ffp-eval-method=double included) and the eight public names renamed cpp_*, as link-build does under RUST_HOST_JPEG; or, with
// --objs DIR, the very objects a link build made (its out/jpeg-cpp folder). The Rust module is compiled alone with rustc
// (host_jpeg/difftest_root.rs). The game's cases also call the public names, half under RustHost=0 (they forward to the C) and half
// under 1.
// --mutate N (or A-B, or all): the negative control: the Rust module is copied into the build folder with one deliberate change (the table below;
// never in the source tree), and the test must report a difference. --mutate all runs each; exit 0 only if every one was caught.
// --faults: the three planted faults ([Debug] RustJpegFault 1..3, here set by the test), each must be reported.
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/jpeg-difftest. It links an exe:
// run it through the build lock.
import { mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync, copyFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const jsrc = join(repo, "third_party", "jpeg6b", "jpeg-6b");
if (!existsSync(join(jsrc, "jcapimin.c"))) { console.error("third_party/jpeg6b/jpeg-6b is not here (docs/reference/sources.md)"); process.exit(2); }
const out = join(repo, "build", "jpeg-difftest");
mkdirSync(out, { recursive: true });
const srcDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per part of the port: [file under src/, text, replacement]; the text must occur once.
const MUTANTS = [
  ["host_jpeg/api.rs", "200 - quality * 2", "201 - quality * 2"],                                     // jcparam quality scaling
  ["host_jpeg/api.rs", "temp = 32767;", "temp = 32766;"],                                                                               // jcparam table clamp
  ["host_jpeg/api.rs", "(*c).JFIF_minor_version = 1;", "(*c).JFIF_minor_version = 2;"],               // jcparam defaults
  ["host_jpeg/api.rs", "0x7d];", "0x7c];"],                                                            // std_huff_tables
  ["host_jpeg/marker.rs", "emit_2bytes(c, (*c).X_density as c_int);", "emit_2bytes(c, (*c).Y_density as c_int);"], // JFIF APP0
  ["host_jpeg/marker.rs", "if (*qtbl).quantval[i] > 255 {", "if (*qtbl).quantval[i] > 256 {"],         // DQT precision
  ["host_jpeg/marker.rs", "emit_2bytes(c, (*c).restart_interval as c_int);", "emit_2bytes(c, (*c).restart_interval as c_int + 1);"], // DRI
  ["host_jpeg/master.rs", "(*c).restart_interval = nominal.min(65535) as u32;", "(*c).restart_interval = nominal.min(65535) as u32 + 1;"], // per_scan_setup
  ["host_jpeg/master.rs", "tmp = (*p).MCU_width;\n", "tmp = (*p).MCU_width - 1;\n"],                  // last_col_width
  ["host_jpeg/prep.rs", "+ ONE_HALF - 1;", "+ ONE_HALF;"],                                             // jccolor Cb table
  ["host_jpeg/prep.rs", "let mut bias = 1;", "let mut bias = 2;"],                                      // h2v2 downsample
  ["host_jpeg/prep.rs", "let pixval = *ptr.offset(-1);", "let pixval = *ptr.offset(-2);"],             // expand_right_edge
  ["host_jpeg/prep.rs", "jcopy_sample_rows(image_data, input_rows - 1, image_data, row, 1, num_cols);", "jcopy_sample_rows(image_data, 0, image_data, row, 1, num_cols);"], // expand_bottom_edge
  ["host_jpeg/prep.rs", "let memberscale: i32 = 16384 - (*c).smoothing_factor * 80;", "let memberscale: i32 = 16384 - (*c).smoothing_factor * 81;"], // h2v2 smoothing
  ["host_jpeg/prep.rs", "let memberscale: i32 = 65536 - (*c).smoothing_factor * 512;", "let memberscale: i32 = 65536 - (*c).smoothing_factor * 511;"], // fullsize smoothing
  ["host_jpeg/coef.rs", "(*(*e).mcu_buffer[blkn + bi])[0] = (*(*e).mcu_buffer[blkn - 1])[0];", "(*(*e).mcu_buffer[blkn + bi])[0] = 0;"], // dummy blocks' DC
  ["host_jpeg/coef.rs", "ndummy = h_samp_factor - ndummy;", "ndummy = 0;"], // first pass dummies
  ["host_jpeg/dct.rs", "let z2 = (d(F0_541196100) * d(tmp10) + d(z5)) as f32;", "let z2 = F0_541196100 * tmp10 + z5;"], // float evaluation in double
  ["host_jpeg/dct.rs", "out[i] = ((temp as f64 + 16384.5) as i32).wrapping_sub(16384) as i16;", "out[i] = ((temp + 16384.5f32) as i32).wrapping_sub(16384) as i16;"], // float quantiser
  ["host_jpeg/dct.rs", "*fdtbl.add(i) = (1.0 / ((*qtbl).quantval[i] as f64 * AANSCALEFACTOR[row] * AANSCALEFACTOR[col] * 8.0)) as f32;", "*fdtbl.add(i) = (1.0f32 / ((*qtbl).quantval[i] as f32 * AANSCALEFACTOR[row] as f32 * AANSCALEFACTOR[col] as f32 * 8.0));"], // float divisors
  ["host_jpeg/dct.rs", "+ (1 << 10)) >> 11;", ") >> 11;"],                                             // ifast divisors
  ["host_jpeg/dct.rs", "var.wrapping_mul(k) >> 8", "var.wrapping_mul(k).wrapping_add(128) >> 8"],      // ifast DESCALE
  ["host_jpeg/dct.rs", "const FIX_1_175875602: i32 = 9633;", "const FIX_1_175875602: i32 = 9632;"],   // islow constant
  ["host_jpeg/dct.rs", "temp += qval >> 1;\n                    temp = if temp >= qval { temp / qval } else { 0 };\n                    temp = -temp;", "temp += qval >> 2;\n                    temp = if temp >= qval { temp / qval } else { 0 };\n                    temp = -temp;"], // integer quantiser
  ["host_jpeg/huff.rs", "put_buffer <<= 24 - put_bits;", "put_buffer <<= 23 - put_bits;"],             // emit_bits
  ["host_jpeg/huff.rs", "if !self.emit_bits(0x7F, 7) {", "if !self.emit_bits(0x7E, 7) {"],             // flush_bits
  ["host_jpeg/huff.rs", "(*e).next_restart_num &= 7;", "(*e).next_restart_num &= 3;"],                 // restart numbers
  ["host_jpeg/huff.rs", "if *f(i) != 0 && *f(i) <= v {", "if *f(i) != 0 && *f(i) < v {"],             // optimal table ties
  ["host_jpeg/huff.rs", "temp2 -= 1;\n        }\n        let mut nbits = 0;", "temp2 -= 0;\n        }\n        let mut nbits = 0;"], // DC magnitude bits
];

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => {
  const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0 && what) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};

// The C library: the eight names as link-build renames them under RUST_HOST_JPEG.
const RENAMES = ["jpeg_std_error", "jpeg_CreateCompress", "jpeg_destroy_compress", "jpeg_finish_compress", "jpeg_start_compress",
  "jpeg_write_scanlines", "jpeg_set_defaults", "jpeg_stdio_dest"].map((n) => `-D${n}=cpp_${n}`);
const JPEG_OBJS = ["jcomapi", "jutils", "jerror", "jmemmgr", "jmemnobs", "jcapimin", "jcapistd", "jctrans", "jcparam", "jdatadst", "jcinit",
  "jcmaster", "jcmarker", "jcmainct", "jcprepct", "jccoefct", "jccolor", "jcsample", "jchuff", "jcphuff", "jcdctmgr", "jfdctfst", "jfdctflt", "jfdctint"];
// link-build.mjs's clangFlags for x64 (the warning switches left out: they change no code).
const CFLAGS = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing", "-fno-exceptions",
  "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-w", "-D_MT", "-D_WIN32", "-DWIN32"];
writeFileSync(join(out, "jconfig.h"), readFileSync(join(jsrc, "jconfig.vc"), "latin1").replace("typedef unsigned char boolean;", "typedef int boolean;\t/* Sum.exe's libjpeg: int (link-build.mjs) */"), "latin1");
let jpegObjs;
if (opt("--objs")) {
  const d = resolve(opt("--objs"));
  jpegObjs = JPEG_OBJS.map((n) => join(d, `${n}.obj`));
  for (const o of jpegObjs) if (!existsSync(o)) { console.error(`--objs: ${o} is missing`); process.exit(2); }
  console.log(`C library: the link build's objects in ${d}`);
} else {
  // compiled again only when the flags change (the stamp) or an object is missing
  const stamp = join(out, "cflags.txt"), want = JSON.stringify([...CFLAGS, ...RENAMES]);
  const same = existsSync(stamp) && readFileSync(stamp, "utf8") === want;
  jpegObjs = JPEG_OBJS.map((n) => {
    const o = join(out, `${n}.o`);
    if (same && existsSync(o)) return o;
    tool(join(CLANG, "clang.exe"), [...CFLAGS, ...RENAMES, "-I", out, "-I", jsrc, "-c", join(jsrc, `${n}.c`), "-o", o], `libjpeg ${n}.c`);
    return o;
  });
  writeFileSync(stamp, want);
}
const testObj = join(out, "difftest.o");
tool(join(CLANG, "clang++.exe"), [...CFLAGS, "-std=c++14", "-I", out, "-I", jsrc, "-c", join(srcDir, "host_jpeg", "difftest.cpp"), "-o", testObj], "difftest.cpp");

// The Rust module alone; for a mutant, a copy of its sources with one change.
function buildRust(tag, mutant) {
  let root = join(srcDir, "host_jpeg", "difftest_root.rs");
  if (mutant) {
    const m = join(out, `src-${tag}`);
    mkdirSync(join(m, "host_jpeg"), { recursive: true });
    copyFileSync(join(srcDir, "glue.rs"), join(m, "glue.rs"));
    copyFileSync(join(srcDir, "host_jpeg.rs"), join(m, "host_jpeg.rs"));
    for (const f of readdirSync(join(srcDir, "host_jpeg"))) if (f.endsWith(".rs")) copyFileSync(join(srcDir, "host_jpeg", f), join(m, "host_jpeg", f));
    const [file, from, to] = mutant;
    const text = readFileSync(join(srcDir, file), "utf8").replace(/\r\n/g, "\n");
    const at = text.indexOf(from);
    if (at < 0 || text.indexOf(from, at + 1) >= 0) { console.error(`mutant in ${file}: "${from}" is not there exactly once`); process.exit(2); }
    writeFileSync(join(m, file), text.slice(0, at) + to + text.slice(at + from.length));
    root = join(m, "host_jpeg", "difftest_root.rs");
  }
  const lib = join(out, `libhost_jpeg-${tag}.a`);
  tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "host_jpeg", "--target", RUST_TARGET, "-C", "opt-level=2",
    "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, root], `rustc (${tag})`);
  const exe = join(out, `jpeg-difftest-${tag}.exe`);
  tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, testObj, ...jpegObjs, lib], `link (${tag})`);
  return exe;
}
// Each mutant must apply, in every run.
for (const [file, from] of MUTANTS) {
  const text = readFileSync(join(srcDir, file), "utf8").replace(/\r\n/g, "\n");
  const at = text.indexOf(from);
  if (at < 0 || text.indexOf(from, at + 1) >= 0) { console.error(`mutant in ${file}: "${from}" is not there exactly once`); process.exit(2); }
}

const run = (exe, cases, seed, fault) => spawnSync(exe, [String(cases), String(seed), String(fault)], { encoding: "latin1", maxBuffer: 1 << 28, cwd: out, timeout: 600000 });
const mut = opt("--mutate");
if (!mut) {
  const exe = buildRust("port", null);
  console.log(`built ${exe}; ${MUTANTS.length} mutants apply`);
  if (args.includes("--no-run")) process.exit(0);
  if (args.includes("--faults")) {
    let bad = 0;
    for (const f of [1, 2, 3]) {
      const r = run(exe, opt("--cases", "3000"), opt("--seed", "1"), f);
      const m = /at exit: (\d+) differences in (\d+) compared cases/.exec(r.stdout || "");
      const ok = r.status === 0 && m && Number(m[1]) > 0;
      if (!ok) bad++;
      console.log(`fault ${f}: ${m ? `a difference at case ${Number(m[2]) - 1}` : `no report (exit ${r.status})`} -> ${ok ? "caught" : "NOT CAUGHT"}`);
      if (ok) console.log("  " + (r.stdout.split(/\r?\n/).find((l) => l.includes(" differs ")) || "").trim());
      else console.log(r.stdout + r.stderr);
    }
    process.exit(bad ? 1 : 0);
  }
  const r = run(exe, opt("--cases", "3000"), opt("--seed", "1"), 0);
  process.stdout.write(r.stdout + r.stderr);
  process.exit(r.status ?? 1);
}
const range = /^(\d+)-(\d+)$/.exec(mut);
const list = mut === "all" ? MUTANTS.map((m, i) => [i, m]) : range ? MUTANTS.map((m, i) => [i, m]).filter(([i]) => i >= Number(range[1]) && i <= Number(range[2]))
  : [[Number(mut), MUTANTS[Number(mut)]]];
if (!list.length || list.some(([, m]) => !m)) { console.error(`--mutate all, a number or a range A-B in 0..${MUTANTS.length - 1}`); process.exit(2); }
let missed = 0;
for (const [i, m] of list) {
  const exe = buildRust(`mutant${i}`, m);
  const r = run(exe, opt("--cases", "1500"), opt("--seed", "1"), 0);
  const row = /^case (-?\d+) differs/m.exec(r.stdout || "") || /^(quality_scaling\(-?\d+\)) differs|^layout: (\S+) = /m.exec(r.stdout || "");
  const crashed = r.status !== 0 && r.status !== 1;
  if (!row && !crashed) missed++;
  console.log(`mutant ${i} (${m[0]}: ${m[1].split("\n")[0].slice(0, 60)}): ${row ? `a difference at ${/^-?\d+$/.test(row[1]) ? "case " + row[1] : row[1] || row[2]} -> caught` : crashed ? `the test ended (exit ${r.status}) -> caught` : "no difference -> NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
