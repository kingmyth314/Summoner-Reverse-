// The differential test of round 14's movie host (2026-12-22; src/rust/notes/movies_host.md): modern/bink.cpp's eight
// Bink calls (the C++ host, compiled as cpp_Bink*) against the Rust's (src/rust/pathfinding/src/movies/bink.rs) on every
// movie of a game folder, out of the game: each frame copied by both in both surface types (RGB565 and 24-bit BGR) and
// the whole buffers compared, the handles' public fields, the return values, the two MovieTrace files (each frame's and
// each audio block's FNV-1a hash; [Debug] MovieSilent=1, so no sound is played) and the two logs.
//
//   node tools/rust-movies-difftest.mjs [--game DIR] [--frames N (0: all)] [--fault 1|2|3|all] [--mutate NAME|all]
//                                       [--decoder rust [--bink-fault 1|2|3|all]] [--planes [--bink-fault 1|2|3|all]]
//
// --game: the folder with data\movies\*.bik (default: the main checkout's Summoner\, read only). --fault: the Rust's
// planted faults ([Debug] RustMovieFault), each must be reported. --mutate: bink.rs copied with one deliberate change
// (the table below), each must be reported. Needs CLANG_DIR, FFMPEG_DIR (headers and the five DLLs, copied into the
// build folder) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/movies-difftest.
//
// Round 15 (2026-12-23, src/rust/notes/bink_decoder.md): --decoder rust runs the Rust side with [Debug] MovieDecoder=rust (the
// Rust Bink decoder, no FFmpeg): pixels, handles, logs and the trace must match the C++ host's (FFmpeg) except the audio blocks'
// hashes (the audio differs in the last bit, below); their number and sizes must match. --planes builds the decoder alone
// (movies/bink_planes_root.rs) against FFmpeg through its API (movies/bink_planes_difftest.c): every plane, both surfaces, every
// audio sample (off by one counted apart, more than one is a difference). --bink-fault: the decoder's planted faults
// ([Debug] RustBinkFault), each must be reported.
import { mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync, copyFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR, FF = process.env.FFMPEG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
if (!FF || !existsSync(join(FF, "include", "libavformat", "avformat.h"))) { console.error("FFMPEG_DIR is not set (FFmpeg n9.0 shared)"); process.exit(2); }
const out = join(repo, "build", "movies-difftest");
mkdirSync(join(out, "agent"), { recursive: true });
for (const d of ["avutil-61.dll", "swresample-7.dll", "swscale-10.dll", "avcodec-63.dll", "avformat-63.dll"])
  if (!existsSync(join(out, d))) copyFileSync(join(FF, "bin", d), join(out, d));
// The game folder: --game, else the main checkout's (a worktree's own Summoner\ has no movies).
let game = opt("--game");
if (!game) {
  const git = spawnSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], { cwd: repo, encoding: "utf8" });
  const main = git.status === 0 ? dirname(git.stdout.trim()) : repo;
  game = join(main, "Summoner");
}
const mdir = join(game, "data", "movies");
if (!existsSync(mdir)) { console.error(`no movies in ${mdir}`); process.exit(2); }
const movies = readdirSync(mdir).filter((f) => /\.bik$/i.test(f)).sort().map((f) => join(mdir, f));
const dir = join(repo, "src", "rust", "pathfinding", "src", "movies");
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");

// [name, text in bink.rs, replacement]: each must make the test report differences. Two mutants tried on 2026-12-22 are left out
// because they change nothing on these movies (equivalent here, Observed): SWS_BILINEAR for SWS_POINT in the 565 copy (no
// scaling, so the same pixels) and BinkDoFrame without the decoder drain (Bink video has no frame delay).
const MUTANTS = [
  ["pixfmt-24", "if rgb24 { AV_PIX_FMT_BGR24 } else { AV_PIX_FMT_RGB565LE }", "if rgb24 { AV_PIX_FMT_BGR24 + 0 } else { AV_PIX_FMT_RGB565LE + 1 }"],
  ["scaler-24", "if rgb24 { SWS_BILINEAR | SWS_FULL_CHR_H_INT | SWS_ACCURATE_RND } else { SWS_POINT }", "if rgb24 { SWS_BILINEAR | SWS_ACCURATE_RND } else { SWS_POINT }"],
  ["dest-x", ".wrapping_add(destx as usize * bpp);", ".wrapping_add(destx as usize * 2);"],
  ["frame-num-start", "(*m).frame_num = 1;", "(*m).frame_num = 2;"],
  ["next-frame-limit", "if (*m).frame_num < (*m).frames {", "if (*m).frame_num <= (*m).frames {"],
  ["silent-off", "(*m).silent = true;", "(*m).silent = false;"],
  ["hash-row-width", "core::slice::from_raw_parts(row, (*fr).width as usize * bpp)", "core::slice::from_raw_parts(row, (*fr).width as usize * 2)"],
  ["audio-rate", "AV_SAMPLE_FMT_S16, rate, ctx_layout", "AV_SAMPLE_FMT_S16, rate / 2 * 2 + 1, ctx_layout"],
  ["audio-block-count", "mt_line!(\"A %d %d %016llx\", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 4)));\n        }", "mt_line!(\"A %d %d %016llx\", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 2)));\n        }"],
  ["trace-hash-seed", "const FNV0: u64 = 1469598103934665603;", "const FNV0: u64 = 1469598103934665604;"],
  ["log-fps", "frames at %.2f fps", "frames at %.3f fps"],
];

const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing", "-O2", "-std=c++14",
  "-w", "-D_MT", "-D_WIN32", "-DWIN32", "-DMODERN_BUILD", "-DFIXED_BUILD"];
const objs = [];
for (const [src, extra] of [[join(dir, "difftest.cpp"), []],
  [join(repo, "src", "decomp", "modern", "bink.cpp"), ["-DRUST_HOST_MOVIES", "-I" + join(repo, "src", "decomp", "include"), "-I" + join(FF, "include")]]]) {
  const o = join(out, src.endsWith("bink.cpp") ? "bink.o" : "difftest.o");
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", src, "-o", o], { encoding: "latin1" });
  if (r.status) { console.error(`compile ${src} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(o);
}
function build(root, tag) {
  const lib = join(out, `libmovies${tag}.a`), exe = join(out, `movies-difftest${tag}.exe`);
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "movies", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-lwinmm"], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function run(exe, fault, frames) {
  const r = spawnSync(exe, [out, String(fault), String(frames), ...movies], { encoding: "latin1", maxBuffer: 1 << 26 });
  const o = (r.stdout || "") + (r.stderr || "");
  const m = /movies difftest: (\d+) differences/.exec(o);
  if (!m) { console.error(`no result (exit ${r.status})\n${o.slice(-3000)}`); process.exit(1); }
  return { o, total: Number(m[1]) };
}

const frames = Number(opt("--frames", "0"));
const fault = opt("--fault"), mut = opt("--mutate");
const t0 = Date.now();
const bfault = opt("--bink-fault");
const bfaults = bfault ? (bfault === "all" ? [1, 2, 3] : [Number(bfault)]) : [];
// [file, name, text, replacement]: decoder mutants for --planes --mutate; each must be reported (round 15)
const BINK_MUTANTS = [
  ["bink_dec.rs", "rle-start", "let mut last = 0i32; // a run at the start of a chunk repeats 0", "let mut last = 1i32;"],
  ["bink_dec.rs", "rle-runs", "let r = [4, 8, 12, 32][(v - 12) as usize];", "let r = [4, 8, 12, 31][(v - 12) as usize];"],
  ["bink_dec.rs", "pattern-colours", "out[y * 8 + x] = if (p >> x) & 1 != 0 { c1 } else { c0 };", "out[y * 8 + x] = if (p >> x) & 1 != 0 { c0 } else { c1 };"],
  ["bink_dec.rs", "skip-copy", "0 => copy8(dst.add(o), refp.add(o), w),", "0 => copy8(dst.add(o), refp.add(o + 1), w),"],
  ["bink_dec.rs", "scaled-doubling", "*dst.add(o + y * w + x) = tmp[(y >> 1) * 8 + (x >> 1)];", "*dst.add(o + y * w + x) = tmp[(y >> 1) * 8 + (x & 7)];"],
  ["bink_dec.rs", "residue-masks", "let mut masks = b.bits(7) as i32 + 1;", "let mut masks = b.bits(7) as i32 + 2;"],
  ["bink_dec.rs", "idct-constant", "const C1414: i32 = 2896;", "const C1414: i32 = 2897;"],
  ["bink_dec.rs", "dequant-shift", "o[n] = c[k].wrapping_mul(q[n]) >> 11;", "o[n] = c[k].wrapping_mul(q[n]) >> 12;"],
  ["bink_dec.rs", "inter-dc-sign", "if m != 0 && b.bit() != 0 {\n                                -m", "if m != 0 && b.bit() == 0 {\n                                -m"],
  ["bink_rgb.rs", "dither-r", "const DR: [i32; 4] = [4, 0, 2, 6];", "const DR: [i32; 4] = [4, 0, 6, 2];"],
  ["bink_rgb.rs", "chroma-weights", "+ *b.add(nx) as i32 - 2048", "+ *b.add(nx) as i32 - 2047"],
  ["bink_audio.rs", "audio-band", "let x = v as f64 * q[k - 1];", "let x = v as f64 * q[k];"],
  ["bink_audio.rs", "audio-rle", "const RLE: [usize; 16] = [2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 32, 64];", "const RLE: [usize; 16] = [2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 32, 63];"],
  ["bink_audio.rs", "audio-overlap", "x[n] = (self.prev[n] * (OVERLAP - n) as f64 + x[n] * n as f64) / OVERLAP as f64;", "x[n] = (self.prev[n] * (OVERLAP - n) as f64 + x[n] * n as f64) / (OVERLAP / 2) as f64;"],
];
if (args.includes("--planes")) {
  const buildp = (root, tag) => {
    const lib = join(out, `libbinkplanes${tag}.a`), exe = join(out, `bink-planes-difftest${tag}.exe`);
    const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "binkplanes", "--target", RUST_TARGET,
      "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
    if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
    const l = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-O1", "-o", exe, join(dir, "bink_planes_difftest.c"), lib, "-I" + join(FF, "include"),
      "-L" + join(FF, "lib"), "-lavformat", "-lavcodec", "-lswscale", "-lswresample", "-lavutil"], { encoding: "latin1" });
    if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
    return exe;
  };
  let exe = buildp(join(dir, "bink_planes_root.rs"), "");
  const runp = (f) => { const r = spawnSync(exe, [String(f), String(frames), ...movies], { encoding: "latin1", maxBuffer: 1 << 26, cwd: out });
    const o = (r.stdout || "") + (r.stderr || ""); const m = /bink planes: (\d+) differences/.exec(o); if (!m) { console.error(`no result (exit ${r.status})\n${o.slice(-3000)}`); process.exit(1); } return { o, total: Number(m[1]) }; };
  if (mut) {
    const list = mut === "all" ? BINK_MUTANTS : BINK_MUTANTS.filter((m) => m[1] === mut);
    if (!list.length) { console.error(`no mutant ${mut}; known: ${BINK_MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
    const fwd = (x) => x.replace(/\\/g, "/"); let missed = 0;
    for (const [file, name, from, to] of list) {
      const text = readFileSync(join(dir, file), "utf8").replace(/\r\n/g, "\n"); const fromN = from.replace(/\\n/g, "\n");
      if (!text.includes(fromN)) { console.error(`mutant ${name}: text not found`); process.exit(2); }
      writeFileSync(join(out, "mutant_" + file), text.replace(fromN, to.replace(/\\n/g, "\n")));
      let root = readFileSync(join(dir, "bink_planes_root.rs"), "utf8").replace(/\r\n/g, "\n");
      for (const f of ["sys.rs", "bink_tables.rs", "bink_dec.rs", "bink_rgb_tables.rs", "bink_rgb.rs", "bink_audio.rs"])
        root = root.replace(`#[path = "${f}"]`, `#[path = "${fwd(f === file ? join(out, "mutant_" + f) : join(dir, f))}"]`);
      writeFileSync(join(out, "mutant_planes_root.rs"), root);
      exe = buildp(join(out, "mutant_planes_root.rs"), "-mutant");
      const { o, total } = runp(0); if (!total) missed++;
      const first = (o.match(/^DIFF .*$/gm) || []).slice(0, 1).join("");
      console.log(`mutant ${name}: ${total} differences${first ? " (" + first + ")" : ""} -> ${total ? "caught" : "NOT CAUGHT"}`);
    }
    console.log(`${list.length - missed} of ${list.length} caught (${((Date.now() - t0) / 1000).toFixed(1)} s)`); process.exit(missed ? 1 : 0);
  }
  if (!bfaults.length) { const { o, total } = runp(0); process.stdout.write(o); console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`); process.exit(total ? 1 : 0); }
  let missed = 0;
  for (const f of bfaults) { const { o, total } = runp(f); if (!total) missed++; const first = (o.match(/^DIFF .*$/gm) || []).slice(0, 1).join(""); console.log(`bink fault ${f}: ${total} differences${first ? " (" + first + ")" : ""} -> ${total ? "caught" : "NOT CAUGHT"}`); }
  console.log(`${bfaults.length - missed} of ${bfaults.length} caught (${((Date.now() - t0) / 1000).toFixed(1)} s)`); process.exit(missed ? 1 : 0);
}
if (opt("--decoder") === "rust") process.env.DT_DECODER = "rust";
if (bfaults.length && opt("--decoder") === "rust") {
  const exe = build(join(dir, "difftest_root.rs"), ""); let missed = 0;
  for (const f of bfaults) { process.env.DT_BINKFAULT = String(f); const { o, total } = run(exe, 0, frames || 500); if (!total) missed++;
    const first = (o.match(/^DIFF .*$/gm) || []).slice(0, 2).join("; "); console.log(`bink fault ${f} (host, MovieDecoder=rust): ${total} differences${first ? " (" + first + ")" : ""} -> ${total ? "caught" : "NOT CAUGHT"}`); }
  console.log(`${bfaults.length - missed} of ${bfaults.length} caught (${((Date.now() - t0) / 1000).toFixed(1)} s)`); process.exit(missed ? 1 : 0);
}
if (!fault && !mut) {
  const { o, total } = run(build(join(dir, "difftest_root.rs"), ""), 0, frames);
  process.stdout.write(o);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total ? 1 : 0);
}
let missed = 0, tried = 0;
if (fault) {
  const exe = build(join(dir, "difftest_root.rs"), "");
  for (const f of fault === "all" ? [1, 2, 3] : [Number(fault)]) {
    const { o, total } = run(exe, f, frames || 500);
    tried++;
    if (!total) missed++;
    const first = (o.match(/^DIFF .*$/gm) || []).slice(0, 3).join("; ");
    console.log(`fault ${f}: ${total} differences${first ? " (" + first + ")" : ""} -> ${total ? "caught" : "NOT CAUGHT"}`);
  }
}
if (mut) {
  const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
  if (!list.length) { console.error(`no mutant ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
  const text = readFileSync(join(dir, "bink.rs"), "utf8").replace(/\r\n/g, "\n");
  const rootText = readFileSync(join(dir, "difftest_root.rs"), "utf8").replace(/\r\n/g, "\n");
  const fwd = (p) => p.replace(/\\/g, "/");
  for (const [name, from, to] of list) {
    if (!text.includes(from)) { console.error(`mutant ${name}: text not found`); process.exit(2); }
    writeFileSync(join(out, "mutant_bink.rs"), text.replace(from, to));
    const root = join(out, "mutant_root.rs");
    writeFileSync(root, rootText.replace('"../glue.rs"', `"${fwd(join(dir, "..", "glue.rs"))}"`).replace('#[path = "../host_ffi/ffmpeg.rs"]', `#[path = "${fwd(join(repo, "src", "rust", "pathfinding", "src", "host_ffi", "ffmpeg.rs"))}"]`)
      .replace('#[path = "sys.rs"]', `#[path = "${fwd(join(dir, "sys.rs"))}"]`).replace('#[path = "bink.rs"]', `#[path = "${fwd(join(out, "mutant_bink.rs"))}"]`));
    const { o, total } = run(build(root, "-mutant"), 0, frames || 500);
    tried++;
    if (!total) missed++;
    const first = (o.match(/^DIFF .*$/gm) || []).slice(0, 2).join("; ");
    console.log(`mutant ${name}: ${total} differences${first ? " (" + first + ")" : ""} -> ${total ? "caught" : "NOT CAUGHT"}`);
  }
}
console.log(`${tried - missed} of ${tried} caught (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(missed ? 1 : 0);
