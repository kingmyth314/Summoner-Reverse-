// The differential test of round 14's features lane (2026-12-22; src/rust/notes/features_host.md): the pure part of the Rust features
// (src/rust/pathfinding/src/features/pure.rs: the widescreen placement decisions and shifts, the cheats' clamp and experience scaling,
// the game options' thresholds, autosave's clamps, file name match, slot choice and clock, the level reverb's flags and 14-value parse,
// the frame cap and field of view, the hi-res headers and scaling) against the C++'s formulas, copied from src/decomp/experimental/
// into features/difftest.cpp and compiled with the 64-bit game build's flags (-ffp-eval-method=double), out of the game.
//
//   node tools/rust-features-difftest.mjs [--cases N (1000000)] [--seed S (1)] [--mutate NAME|all]
//
// --mutate: the negative control; pure.rs is copied into the build folder with one deliberate change (the table below), and the test
// must report differences. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/features-difftest.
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
const out = join(repo, "build", "features-difftest");
mkdirSync(out, { recursive: true });
const dir = join(repo, "src", "rust", "pathfinding", "src", "features");
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");

// [name, text, replacement]: each must make the test report differences.
const MUTANTS = [
  ["ws-shift-half", "(w - WS_LAYOUT_WIDTH) / 2", "(w - WS_LAYOUT_WIDTH + 1) / 2"],
  ["ws-y-center-hud", "center_hud && h > WS_LAYOUT_HEIGHT", "h > WS_LAYOUT_HEIGHT"],   // (h >= 768 would be equivalent: 768 - 768 = 0)
  ["ws-call-screens", "s == 0 || s == 4 || s == 9 || s == 13 || s == 20", "s == 0 || s == 4 || s == 9 || s == 13"],
  ["ws-side-panels", "s == 3 || s == 5 || s == 6 || s == 19", "s == 3 || s == 5 || s == 6"],
  ["ws-dx-no-shift", "if self.placed() && self.no_shift == 0 { self.shift }", "if self.placed() { self.shift }"],
  ["ws-draw-dy-clip", "if self.clip_shifted != 0 { 0 } else { self.dy() }", "self.dy()"],
  ["ws-height-menus", "self.center_menus != 0 && (!self.in_game || self.full_panel())", "self.center_menus != 0 && !self.in_game"],
  ["ws-active-shift", "self.placed() && self.no_shift == 0 && self.shift > 0", "self.placed() && self.no_shift == 0"],
  ["cheat-clamp-hi", "if v < lo { lo } else if v > hi { hi } else { v }", "if v < lo { lo } else if v > hi { hi - 1 } else { v }"],
  ["cheat-xp-range", "(m as f64) > (100.0f32 as f64)", "(m as f64) >= (100.0f32 as f64)"],
  ["cheat-xp-round", "v as f64 + 0.5\n", "v as f64 + 0.49\n"],
  ["cheat-xp-negative", "v as f64 - 0.5\n", "v as f64 + 0.5\n"],
  ["gameopts-zoom-double", "v as f64 > 0.3f32 as f64", "v as f64 > 0.3f64"],
  ["autosave-minutes-max", "else if m > 600 { 600 }", "else if m > 600 { 599 }"],
  ["autosave-slots-max", "s > AUTOSAVE_MAX_SLOTS as c_int { AUTOSAVE_MAX_SLOTS as c_int }", "s > AUTOSAVE_MAX_SLOTS as c_int { 9 }"],
  ["autosave-name-slots", "&& n <= slots\n", "&& n < slots\n"],
  ["autosave-name-tail", "b\"%d%7s\\0\"", "b\"%d%3s\\0\""],
  ["autosave-pick-oldest", "if times[i] < times[slot] {", "if times[i] <= times[slot] {"],
  ["autosave-hour-noon", "        h = 12;\n", "        h = 0;\n"],
  ["reverb-flags-mask", "file_flags & !EAX_LISTENER_FLAGS_ALL != 0", "file_flags & !0x7f != 0"],
  ["reverb-parse-order", "p, p.add(1), p.add(2), p.add(3),", "p, p.add(1), p.add(3), p.add(2),"],
  ["cap-min", "let c = if cap < DISPLAY_CAP_MIN { DISPLAY_CAP_MIN }", "let c = if cap < DISPLAY_CAP_MIN { DISPLAY_CAP_MIN + 1 }"],
  ["fov-game-constant", "tan(DISPLAY_GAME_FOV as f64 * rad / 2.0)", "tan(73.74f64 * rad / 2.0)"],
  ["fov-clamp-max", "        DISPLAY_FOV_MAX\n    } else {\n        fov", "        DISPLAY_FOV_MAX - 1.0\n    } else {\n        fov"],
  ["hires-tga-width", "1 => Some(((hdr[12] as c_int) | ((hdr[13] as c_int) << 8),", "1 => Some(((hdr[12] as c_int) | ((hdr[13] as c_int) << 7),"],
  ["hires-vbm-top-byte", " | ((hdr[11] as c_int) << 24),", ","],
  ["hires-upscale-uneven", "w.wrapping_mul(nh) != h.wrapping_mul(nw)", "w.wrapping_mul(nh) < h.wrapping_mul(nw)"],   // (w < nw would be equivalent)
  ["hires-font-4x", "(w == bw.wrapping_mul(4) && h == bh.wrapping_mul(4))", "(w == bw.wrapping_mul(4))"],
  ["hires-scale-order", "v.wrapping_mul(real).wrapping_div(nominal)", "v.wrapping_div(nominal).wrapping_mul(real)"],
];

const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32", "-DMODERN_BUILD", "-DFIXED_BUILD"];
const obj = join(out, "difftest.o");
{
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", join(dir, "difftest.cpp"), "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed\n${r.stdout}${r.stderr}`); process.exit(1); }
}
function build(root, tag) {
  const lib = join(out, `libfeatures${tag}.a`), exe = join(out, `features-difftest${tag}.exe`);
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "features", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, obj, lib], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}
function run(exe, cases) {
  const r = spawnSync(exe, [String(cases), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 26 });
  const o = (r.stdout || "") + (r.stderr || "");
  const m = /features difftest: (\d+) differences/.exec(o);
  if (!m) { console.error(`no result (exit ${r.status})\n${o.slice(-2000)}`); process.exit(1); }
  return { o, total: Number(m[1]) };
}

const mut = opt("--mutate");
if (!mut) {
  const t0 = Date.now();
  const { o, total } = run(build(join(dir, "difftest_root.rs"), ""), Number(opt("--cases", "1000000")));
  process.stdout.write(o);
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total ? 1 : 0);
}
const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(dir, "pure.rs"), "utf8").replace(/\r\n/g, "\n");
let missed = 0;
for (const [name, from, to] of list) {
  if (text.split(from).length !== 2) { console.error(`mutant ${name}: text not found once`); process.exit(2); }
  const f = join(out, "mutant_pure.rs");
  writeFileSync(f, text.replace(from, to));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(dir, "difftest_root.rs"), "utf8").replace('#[path = "pure.rs"]', `#[path = "${f.replace(/\\/g, "/")}"]`)
    .replace('"../glue.rs"', `"${join(dir, "..", "glue.rs").replace(/\\/g, "/")}"`));
  const { total } = run(build(root, "-mutant"), 200000);
  if (!total) missed++;
  console.log(`mutant ${name}: ${total} differences -> ${total ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
